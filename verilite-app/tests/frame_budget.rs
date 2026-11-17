//! T0-12 帧预算自测（FR-GUI-06 阶段 0 口径：500 节点图帧时间 ≤ 33ms；设计 §11.2、§11.5）。
//!
//! 计时用的是 app 里那个生产 `FrameMeter`，不是测试自带的秒表：§11.5 要求 B1 由内建
//! 计时器给出，口径必须和真实运行时一致。
//! 无头环境没有 GPU，量到的是 egui 的 UI pass（布局 + 形状生成）CPU 耗时，
//! 不含 tessellation 与呈现，因此这是 B1 的下界代理，不能当端到端帧时间报。

mod common;

use common::*;
use std::time::Instant;
use verilite_app::app::FrameMeter;
use verilite_app::SimHandle;
use verilite_core::{Direction, NodeId, NodeKind, PortId, PrimitiveParams, Project};

const NODES: usize = 500;
/// 需求验收线：500 节点 ≤ 33ms。
const BUDGET_MS: f32 = 33.0;
const FRAMES: usize = 30;
/// 画布近似中心：左两栏（调色板 140 + 子图管理 210）与右检视器 280 之间的中部。
const CENTER: Pos2 = Pos2::new(590.0, 400.0);

/// 与 `app::VeriliteApp::ui` 同构的一帧，喂给生产计时器：三栏布局 + 画布。
/// 口径是 egui 的 UI pass（布局 + 形状生成），不含 tessellation 与 GPU 呈现。
fn metered_frames(g: &mut Gui, frames: usize) -> FrameMeter {
    let mut meter = FrameMeter::default();
    for _ in 0..frames {
        let t0 = Instant::now();
        let out = g.settle();
        std::hint::black_box(&out.shapes);
        meter.observe(t0.elapsed());
    }
    meter
}

/// 500 个 Const 铺成网格，间距远大于视口，保证裁剪有活可干。
fn five_hundred() -> Gui {
    let mut g = Gui::new(project());
    g.scatter(25, 20, 900.0);
    g.settle();
    g
}

#[test]
fn five_hundred_nodes_fit_the_stage_zero_frame_budget() {
    let mut g = five_hundred();
    let meter = metered_frames(&mut g, FRAMES);

    eprintln!(
        "500 节点无头帧时间：均值 {:.2}ms，峰值 {:.2}ms，掉帧 {}，挂载 {}/{NODES}，缩放 {:.3}",
        meter.mean_ms(),
        meter.peak_ms(),
        meter.dropped(),
        g.canvas.node_count(),
        g.canvas.scale()
    );

    if cfg!(debug_assertions) {
        // debug 构建不作验收证据：只确认测量本身有效，具体数值打印出来供对照。
        assert_eq!(meter.frames() as usize, FRAMES, "计时器没有记满帧");
        assert!(
            meter.mean_ms() > 0.0,
            "帧时间量出来是 0，说明计时没包住这一帧"
        );
    } else {
        assert!(
            meter.mean_ms() <= BUDGET_MS,
            "FR-GUI-06 阶段 0 自测未达标：500 节点均值 {:.2}ms > {BUDGET_MS}ms",
            meter.mean_ms()
        );
        assert!(
            meter.peak_ms() <= BUDGET_MS,
            "500 节点峰值帧时间 {:.2}ms > {BUDGET_MS}ms",
            meter.peak_ms()
        );
    }
}

/// 视口裁剪必须真的省下每帧工作量：近档只挂视口内那一小片。
#[test]
fn culling_is_what_keeps_the_budget() {
    let mut g = five_hundred();
    for _ in 0..80 {
        g.frame(wheel_at(CENTER, 3.0));
    }
    g.settle_transform();
    let mounted = g.canvas.node_count();
    assert!(
        mounted < NODES / 4,
        "放大到近档后仍挂载 {mounted}/{NODES}，视口裁剪没生效（缩放 {:.3}）",
        g.canvas.scale()
    );
    assert_eq!(
        g.canvas.rendered_node_count(),
        mounted,
        "渲染集合应等于挂载集合"
    );

    let culled = metered_frames(&mut g, FRAMES);
    let full = metered_frames(&mut five_hundred(), FRAMES);
    eprintln!(
        "近档裁剪均值 {:.2}ms（挂载 {mounted}） vs 首帧全量均值 {:.2}ms（挂载 {}）",
        culled.mean_ms(),
        full.mean_ms(),
        full_frames_mounted(&mut five_hundred())
    );
    if !cfg!(debug_assertions) {
        assert!(
            culled.mean_ms() < full.mean_ms(),
            "裁剪没有转化为帧时间：{:.2}ms ≥ {:.2}ms",
            culled.mean_ms(),
            full.mean_ms()
        );
    }
}

fn full_frames_mounted(g: &mut Gui) -> usize {
    g.settle();
    g.canvas.node_count()
}

/// 500 节点两两连线 + 仿真句柄：取值片叠层与波形迹线都进入计时，
/// 这才覆盖 1a 新增的那部分每帧绘制量（`five_hundred` 没有连线，也没有 net）。
fn wired_and_simulating(pairs: usize) -> Gui {
    let mut g = Gui::new(project());
    let ids: Vec<(NodeId, NodeId)> = {
        let mut e = g.editor.editor();
        (0..pairs)
            .map(|i| {
                let src = e
                    .add_node(0, NodeKind::Const, &format!("c{i}"), PrimitiveParams::None)
                    .unwrap();
                let dst = e
                    .add_node(0, NodeKind::Not, &format!("n{i}"), PrimitiveParams::None)
                    .unwrap();
                let x = (i % 25) as f32 * 40.0;
                let y = (i / 25) as f32 * 40.0;
                e.move_node(0, src, [x, y]).unwrap();
                e.move_node(0, dst, [x + 18.0, y + 18.0]).unwrap();
                (src, dst)
            })
            .collect()
    };
    for (src, dst) in ids {
        let (sp, dp) = {
            let p = g.editor.project();
            (port(p, src, Direction::Out), port(p, dst, Direction::In))
        };
        g.editor.editor().connect(0, (src, sp), (dst, dp)).unwrap();
    }
    let netlist = g.editor.apply().unwrap();
    g.sim = Some(SimHandle::with_defaults(netlist).unwrap());
    g.settle();
    // 远档不画取值片（§7.7 LOD 三档）：停在能画出片的档位上计时。
    for _ in 0..80 {
        if g.canvas.echo_chip_count() > 0 {
            break;
        }
        g.frame(wheel_at(CENTER, 3.0));
    }
    g.settle_transform();
    for _ in 0..4 {
        g.sim.as_mut().unwrap().step_event().unwrap();
    }
    g.settle();
    g
}

fn port(p: &Project, node: NodeId, dir: Direction) -> PortId {
    let g = &p.graphs[&0];
    *g.nodes[&node]
        .ports
        .iter()
        .find(|pid| g.ports[pid].direction == dir)
        .unwrap_or_else(|| panic!("{node:?} 上没有 {dir:?} 端口"))
}

/// 回显叠层与波形是 1a 新增的每帧绘制量：两者同时在场时仍须落在同一预算内。
#[test]
fn echo_chips_and_wave_traces_stay_inside_the_budget() {
    let mut g = wired_and_simulating(NODES / 2);
    let chips = g.canvas.echo_chip_count();
    let traces = g.wave.traces().len();
    assert!(chips > 0, "视口内一张取值片都没画，夹具没测到回显叠层");
    assert!(traces > 0, "波形一条迹线都没画，夹具没测到波形面板");

    let meter = metered_frames(&mut g, FRAMES);
    eprintln!(
        "500 节点 + 连线仿真：均值 {:.2}ms，峰值 {:.2}ms，掉帧 {}，挂载 {}/{NODES}，缩放 {:.3}，取值片 {chips}，迹线 {traces}",
        meter.mean_ms(),
        meter.peak_ms(),
        meter.dropped(),
        g.canvas.node_count(),
        g.canvas.scale()
    );
    if !cfg!(debug_assertions) {
        assert!(
            meter.mean_ms() <= BUDGET_MS,
            "含回显与波形的 500 节点均值 {:.2}ms > {BUDGET_MS}ms",
            meter.mean_ms()
        );
        assert!(
            meter.peak_ms() <= BUDGET_MS,
            "含回显与波形的 500 节点峰值 {:.2}ms > {BUDGET_MS}ms",
            meter.peak_ms()
        );
    }
}
