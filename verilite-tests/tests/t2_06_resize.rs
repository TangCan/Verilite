//! T2-06 验收（003 T2-06 判据 / 需求 §4.6.4 / FR-VF-09 / FR-VF-10）：导入侧插入的 Resize
//! 在仿真里真的把值补零扩展或截断，DFF 归一化后的计数器第 0 周期从 0 起跑。
//!
//! 与 `verilite-frontend/src/elaborate_tests.rs` 的分工：那里断言图结构（Resize 的 mode、端口位宽、
//! 接线），这里从夹具与内联源码出发走 `lower_to_flat` + `Simulator`，取的是只有跨 crate 才能验的
//! 三件事——V2 的 4 位和零扩展进 8 位端口、9 位加法的进位真的落到 bit 8、V3 上电即 0 且逐沿加一。
//!
//! 三个组合电路都没有时钟源，故 Input 激励按 `eval::seed` 直接 Live 生效，上电收敛后即可读值；
//! 换激励就重建一台 Simulator，不依赖排队区语义（那属 FR-SIM-09，由阶段 1a 判据覆盖）。
//!
//! T2-07 收口后 frontend 对外只有 `import(&Path)`，故内联形状也落一份临时 `.v` 再走同一入口。

use std::path::{Path, PathBuf};

use verilite_core::{lower_to_flat, InstancePath, Logic4, LogicVec, Project};
use verilite_frontend::import;
use verilite_sim::{SimConfig, Simulator};

fn imported(path: &Path) -> Project {
    import(path)
        .unwrap_or_else(|e| panic!("{} 导入失败：{e:?}", path.display()))
        .project
}

fn fixture(name: &str) -> Project {
    imported(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/verilog")
            .join(name),
    )
}

/// 临时文件名由调用方给死，故并行跑测试不会互相覆盖。
fn inline(name: &str, text: &str) -> Project {
    let dir = std::env::temp_dir().join("verilite-tests");
    std::fs::create_dir_all(&dir).expect("临时目录应可建");
    let path = dir.join(format!("{name}.v"));
    std::fs::write(&path, text).expect("临时夹具应可写");
    imported(&path)
}

fn sim(project: &Project) -> Simulator {
    let flat = lower_to_flat(project, project.root).expect("导入的 Project 应可降级");
    Simulator::new(flat, SimConfig::default()).expect("降级网表应被内核接受")
}

fn lv(width: u32, value: u32) -> LogicVec {
    LogicVec::from_bits(
        (0..width)
            .map(|i| {
                if (value >> i) & 1 == 1 {
                    Logic4::One
                } else {
                    Logic4::Zero
                }
            })
            .collect(),
    )
}

/// net 取值按 LSB→MSB 转整数；出现 X/Z 即失败。
fn to_int(v: &LogicVec, at: &str) -> u32 {
    v.bits
        .iter()
        .enumerate()
        .map(|(i, b)| match b {
            Logic4::Zero => 0,
            Logic4::One => 1 << i,
            other => panic!("{at} bit {i} 是 {other:?}，应为已知电平"),
        })
        .sum()
}

/// root 边界端口所在 net 的当前值。
fn value(sim: &Simulator, port: &str, width: u32) -> u32 {
    let v = sim.query_signal(net_of(sim, port));
    assert_eq!(v.bits.len(), width as usize, "`{port}` 位宽应为 {width}");
    to_int(v, port)
}

fn net_of(sim: &Simulator, port: &str) -> verilite_core::SignalId {
    sim.signal_of_port(&InstancePath::root(port), 0)
        .unwrap_or_else(|| panic!("root 边界 `{port}` 没有 net"))
}

/// 给两个 4/8 位输入赋值后读一个输出端口。
fn combinational(name: &str, source: &str, a: u32, b: u32, aw: u32, out: &str, ow: u32) -> u32 {
    let mut p = inline(name, source);
    p.stimulus.inputs.insert(InstancePath::root("a"), lv(aw, a));
    p.stimulus.inputs.insert(InstancePath::root("b"), lv(aw, b));
    value(&sim(&p), out, ow)
}

#[test]
fn v2_zero_extends_the_four_bit_sum_into_the_eight_bit_port() {
    let base = fixture("V2_ripple_adder.v");
    for (a, b) in [(3u32, 4u32), (5, 6), (15, 0), (9, 7)] {
        let mut p = base.clone();
        p.stimulus.inputs.insert(InstancePath::root("a"), lv(4, a));
        p.stimulus.inputs.insert(InstancePath::root("b"), lv(4, b));
        let got = value(&sim(&p), "wide", 8);
        let sum = (a + b) & 0xF;
        assert_eq!(got, sum, "a={a} b={b}：4 位和应零扩展进 8 位端口");
        assert!(got < 16, "高 4 位必须是补出来的零，实得 {got}");
    }
}

#[test]
fn nine_bit_addition_carries_into_bit_eight() {
    // FR-VF-10 验收列点名的形状：`assign c[8:0] = a[7:0] + b[7:0]`。
    let src = "module top(input [7:0] a, b, output [8:0] c);\n\
               \x20 assign c[8:0] = a[7:0] + b[7:0];\nendmodule\n";
    for (a, b, want) in [
        (255u32, 1u32, 256u32),
        (255, 255, 510),
        (128, 128, 256),
        (1, 2, 3),
        (0, 0, 0),
    ] {
        assert_eq!(
            combinational("t2_06_carry9", src, a, b, 8, "c", 9),
            want,
            "a={a} b={b}：进位应落到 bit 8 而不是被截掉"
        );
    }
}

#[test]
fn truncation_drops_the_high_bits() {
    let src = "module top(input [7:0] a, output [3:0] y);\n\
               \x20 assign y[3:0] = a[7:0];\nendmodule\n";
    for (a, want) in [(0xABu32, 0xBu32), (0xFF, 0xF), (0x10, 0), (0, 0)] {
        let mut p = inline("t2_06_truncate4", src);
        p.stimulus.inputs.insert(InstancePath::root("a"), lv(8, a));
        assert_eq!(
            value(&sim(&p), "y", 4),
            want,
            "a={a:#04x}：Truncate 只留低 4 位"
        );
    }
}

#[test]
fn v3_starts_at_zero_and_counts_up() {
    let p = fixture("V3_counter4.v");
    let mut s = sim(&p);
    // FR-VF-09：第 0 周期 q=0。归一化后 reset_value == init ⇒ ResetKind::None，
    // 上电值直接取 init，不需要复位序列把它拉回 0。
    assert_eq!(value(&s, "q", 4), 0, "V3 第 0 周期应为 0");

    // 一次 step_cycle = 2 tick；第一次步进连带吃掉 bootstrap 留在 tick 0 的那个上升沿，
    // 故 16 个沿只需 15 次步进（与 phase1a_counter 的 golden 口径一致）：q 走 1..15 再回 0。
    for _ in 0..15 {
        s.step_cycle().expect("主时钟应可推进");
    }
    let seq: Vec<u32> = s
        .query_waveform(net_of(&s, "q"))
        .changes
        .iter()
        .map(|(tick, v)| to_int(v, &format!("q @ tick {tick}")))
        .collect();
    let want: Vec<u32> = (0..=16).map(|n| n & 0xF).collect();
    assert_eq!(seq, want, "上电 0 之后应逐沿加一并回卷");
}
