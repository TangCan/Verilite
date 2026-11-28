//! T1a-08 验收（需求 FR-GUI-08 / FR-GUI-09 / FR-GUI-11、设计 §7.7）：
//! 控制栏步进、连线取值回显与波形聚焦。
//!
//! T1a-10 验收（需求 §4.6.2、设计 §5.7）在同一份面板上跑：pending 即暂停、「应用修改」后的状态
//! 延续与断点标记、rebuild 被拒时旧网表与 pending 一起留下。
//!
//! T1a-11 补上「丢弃修改」的入口验收（§13.2 的 `discard` 恢复快照）：置灰门 + 丢弃只回退编辑。
//!
//! T1b-03 验收（需求 FR-GUI-21、设计 §13.3）在同一份面板上跑 9 种 P1 运算节点：走「应用修改」
//! 的降级→内核路径取值，而不是直接构造网表。
//!
//! 夹具是 root 图上的 `clk`（主时钟）+ `c0`（常量）→ `b1`（反相器）：常量到反相器的那根
//! 连线给出一个可点中的取值片，时钟给出一条会自己变化的迹线。
//! 落点一律从上一帧画出来的形状里取，控件文本没有固定像素偏移。

mod common;

use common::*;
use verilite_app::ui::canvas::ACTIVE_TINT;
use verilite_app::ui::echo;
use verilite_core::{
    ClockStimulus, Direction, Edge, InstancePath, Logic4, LogicVec, NodeId, NodeKind, PortId,
    PrimitiveParams, Project, ResetKind, Severity, SignalId,
};

/// 点控制栏的按钮：按下帧 + 释放帧，返回释放帧输出（运行态的读数只在那里才作数）。
fn click_bar(g: &mut Gui, label: &str) -> egui::FullOutput {
    let at = find_text(&g.settle(), label) + egui::vec2(4.0, 4.0);
    g.frame(vec![Event::PointerMoved(at), press(at, true)]);
    g.frame(vec![Event::PointerMoved(at), press(at, false)])
}

fn fixture() -> Gui {
    let mut g = Gui::new(project());
    let ids = {
        let mut e = g.editor.editor();
        let clk = e
            .add_node(0, NodeKind::Clock, "clk", PrimitiveParams::None)
            .unwrap();
        let c0 = e
            .add_node(0, NodeKind::Const, "c0", PrimitiveParams::None)
            .unwrap();
        let b1 = e
            .add_node(0, NodeKind::Not, "b1", PrimitiveParams::None)
            .unwrap();
        e.set_clock(
            InstancePath::root("clk"),
            ClockStimulus {
                period_cycles: 1,
                primary: true,
                running: true,
            },
        )
        .unwrap();
        (clk, c0, b1)
    };
    let (c0_out, b1_in) = {
        let p = g.editor.project();
        (drive_port(p, ids.1), recv_port(p, ids.2))
    };
    g.editor
        .editor()
        .connect(0, (ids.1, c0_out), (ids.2, b1_in))
        .unwrap();
    {
        let mut e = g.editor.editor();
        e.move_node(0, ids.0, [-400.0, -200.0]).unwrap();
        e.move_node(0, ids.1, [0.0, 0.0]).unwrap();
        e.move_node(0, ids.2, [300.0, 120.0]).unwrap();
    }
    g
}

fn drive_port(p: &Project, node: NodeId) -> PortId {
    port_dir(p, node, Direction::Out)
}

fn recv_port(p: &Project, node: NodeId) -> PortId {
    port_dir(p, node, Direction::In)
}

fn port_dir(p: &Project, node: NodeId, dir: Direction) -> PortId {
    let g = &p.graphs[&0];
    *g.nodes[&node]
        .ports
        .iter()
        .find(|pid| g.ports[pid].direction == dir)
        .unwrap_or_else(|| panic!("{node:?} 上没有 {dir:?} 端口"))
}

/// 常量 `c0` 的驱动 net 与迹线名。
fn const_trace(g: &Gui) -> (SignalId, String) {
    let t = g
        .wave
        .traces()
        .iter()
        .find(|t| t.name.starts_with("c0"))
        .expect("c0 的驱动 net 应有迹线");
    (t.signal, t.name.clone())
}

/// 点中常量连线上的取值片：落点由两端引脚位置推出，返回点击帧结束时画布上的聚焦。
fn click_c0_chip(g: &mut Gui) -> Option<SignalId> {
    let out = g.settle();
    let signal = const_trace(g).0;
    let value = g.sim.as_ref().unwrap().query_signal(signal).clone();
    let mid = pin(&out, "Const.out", Direction::Out).lerp(pin(&out, "Not.in0", Direction::In), 0.5);
    let at = nearest_text(&out, &echo::label(&value), mid) + egui::vec2(4.0, 4.0);
    g.frame(vec![Event::PointerMoved(at), press(at, true)]);
    g.frame(vec![Event::PointerMoved(at), press(at, false)]);
    g.canvas.focus()
}

fn clock_points(g: &Gui) -> Vec<[f64; 2]> {
    g.wave
        .traces()
        .iter()
        .find(|t| t.name.starts_with("clk"))
        .expect("clk 的驱动 net 应有迹线")
        .points
        .clone()
}

/// 与 `mid` 最近的同字文本：取值片就画在连线中点附近，据此把别处的同字（坐标轴刻度）排除掉。
fn nearest_text(out: &egui::FullOutput, text: &str, mid: egui::Pos2) -> egui::Pos2 {
    let at = find_all(out, text)
        .into_iter()
        .min_by(|a, b| a.distance(mid).total_cmp(&b.distance(mid)))
        .unwrap_or_else(|| panic!("未渲染出 {text:?}，实得 {:?}", all_texts(out)));
    assert!(
        at.distance(mid) < 120.0,
        "{text:?} 离连线中点 {mid:?} 有 {:.1}px，不像取值片",
        at.distance(mid)
    );
    at
}

/// 以 `color` 着色、整条文本为 `text` 的文字是否存在（取值片的颜色证据）。
fn has_colored_text(out: &egui::FullOutput, text: &str, color: egui::Color32) -> bool {
    fn walk(s: &egui::epaint::Shape, text: &str, color: egui::Color32) -> bool {
        match s {
            egui::epaint::Shape::Text(t)
                if t.galley.text() == text
                    && t.galley
                        .job
                        .sections
                        .first()
                        .is_some_and(|sec| sec.format.color == color) =>
            {
                true
            }
            egui::epaint::Shape::Vec(v) => v.iter().any(|c| walk(c, text, color)),
            _ => false,
        }
    }
    out.shapes.iter().any(|cs| walk(&cs.shape, text, color))
}

/// 活跃高亮描边的矩形个数（FR-GUI-08 活跃节点高亮）。
fn active_strokes(out: &egui::FullOutput) -> usize {
    fn walk(s: &egui::epaint::Shape, hit: &mut usize) {
        match s {
            egui::epaint::Shape::Rect(r) if r.stroke.color == ACTIVE_TINT => *hit += 1,
            egui::epaint::Shape::Vec(v) => {
                for c in v {
                    walk(c, hit);
                }
            }
            _ => {}
        }
    }
    let mut n = 0;
    for cs in &out.shapes {
        walk(&cs.shape, &mut n);
    }
    n
}

#[test]
fn opening_another_project_discards_old_simulation_marks() {
    let mut g = fixture();
    click_bar(&mut g, "应用修改");
    click_bar(&mut g, "单步");
    click_bar(&mut g, "复位");
    assert!(g.control.reset_at().is_some(), "夹具先留下旧工程复位标记");
    let moved = g.ids()[1];
    g.editor.editor().move_node(0, moved, [20.0, 20.0]).unwrap();
    click_bar(&mut g, "应用修改");
    assert!(g.control.break_at().is_some(), "夹具再留下旧工程断点标记");
    click_bar(&mut g, "复位");
    click_bar(&mut g, "单步");
    assert!(!g.control.active().is_empty(), "夹具还留下活跃路径");
    assert!(g.control.readout().is_some());
    let reset_at = g.control.reset_at();
    let break_at = g.control.break_at();

    let before = g.editor.project().clone();
    let missing = std::env::temp_dir().join(format!(
        "verilite-sim-project-missing-{}.json",
        std::process::id()
    ));
    g.paths.project = missing.to_string_lossy().into_owned();
    let out = g.settle();
    g.click(find_text(&out, "打开工程") + egui::vec2(4.0, 4.0));
    g.settle();
    assert_eq!(g.editor.project(), &before, "打不开就不能换掉当前工程");
    assert!(g.sim.is_some(), "打开失败必须保留旧仿真句柄");
    assert_eq!(g.control.reset_at(), reset_at, "打开失败必须保留复位标记");
    assert_eq!(g.control.break_at(), break_at, "打开失败必须保留断点标记");

    let path = std::env::temp_dir().join(format!(
        "verilite-sim-project-reset-{}.json",
        std::process::id()
    ));
    std::fs::write(&path, fixture().editor.project().to_json().unwrap()).unwrap();
    g.paths.project = path.to_string_lossy().into_owned();
    let out = g.settle();
    g.click(find_text(&out, "打开工程") + egui::vec2(4.0, 4.0));
    g.settle();
    assert!(g.sim.is_none(), "成功换工程必须作废旧仿真句柄");
    assert_eq!(g.control.reset_at(), None, "新工程不得继承旧复位标记");
    assert_eq!(g.control.break_at(), None, "新工程不得继承旧断点标记");
    assert!(g.control.active().is_empty(), "新工程不得继承旧活跃路径");
    assert_eq!(g.control.readout(), None, "新工程不得继承旧读数");

    click_bar(&mut g, "应用修改");
    assert_eq!(g.wave.marks().reset_at, None);
    assert_eq!(g.wave.marks().break_at, None, "新波形不得画出旧工程断点");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn applying_builds_the_netlist_and_the_waveform_traces() {
    let mut g = fixture();
    let out = g.settle();
    assert!(g.sim.is_none(), "未应用前没有仿真网表");
    assert!(
        has_text(&out, "无仿真网表：先「应用修改」"),
        "{:?}",
        all_texts(&out)
    );
    assert!(has_text(&out, "波形：无仿真网表，先「应用修改」"));

    click_bar(&mut g, "应用修改");
    assert!(g.sim.is_some(), "应用即建句柄（§7.7）");
    assert!(!g.editor.is_pending());
    assert_eq!(g.control.readout(), None, "换网表 = 旧时间轴作废");
    assert!(
        g.wave.traces().len() >= 3,
        "clk / c0 / b1 三个驱动 net 都该有迹线，实得 {:?}",
        g.wave
            .traces()
            .iter()
            .map(|t| t.name.as_str())
            .collect::<Vec<_>>()
    );
}

#[test]
fn single_step_advances_a_clock_cycle_and_marks_feedback() {
    let mut g = fixture();
    click_bar(&mut g, "应用修改");
    let before = g.control.readout();
    assert_eq!(before, None);

    click_bar(&mut g, "单步");
    let r = g.control.readout().expect("步进后有读数");
    assert_eq!(
        r.tick, 2,
        "主时钟 period 1 ⇒ 一步 = 一个周期 = 2 tick（§4.6.7）"
    );
    assert_eq!(r.cycle, Some(1));
    assert!(g.control.shows_feedback(), "FR-GUI-08 单步有短暂反馈");
    assert_eq!(
        g.canvas.echo_chip_count(),
        1,
        "常量到反相器的那根连线要真的画出取值片"
    );
}

#[test]
fn a_stepped_node_gets_the_active_highlight() {
    let mut g = fixture();
    click_bar(&mut g, "应用修改");
    assert!(g.control.active().is_empty(), "没步进就没有活跃节点");

    let out = click_bar(&mut g, "单步");
    assert!(
        g.control.active().contains(&InstancePath::root("clk")),
        "时钟沿事件的路径进活跃集合，实得 {:?}",
        g.control.active()
    );
    assert!(
        active_strokes(&out) > 0,
        "活跃高亮要画在节点框上（FR-GUI-08）"
    );

    // 活跃集合按帧收口：不再步进的那一帧就该全部褪掉。
    let out = g.settle();
    assert!(g.control.active().is_empty());
    assert_eq!(active_strokes(&out), 0, "高亮不跨帧累积");
}

#[test]
fn the_wire_chip_shows_the_net_value_in_its_state_color() {
    let mut g = fixture();
    let out = click_bar(&mut g, "应用修改");
    let (signal, name) = const_trace(&g);
    let value = g.sim.as_ref().unwrap().query_signal(signal).clone();
    let (glyph, state) = (echo::label(&value), echo::state_of(&value));
    assert!(
        has_colored_text(&out, &glyph, state.color()),
        "{name} 的取值片应以 {state:?} 的色画出 {glyph:?}，实得 {:?}",
        all_texts(&out)
    );
}

#[test]
fn the_clock_trace_grows_as_the_simulation_advances() {
    let mut g = fixture();
    click_bar(&mut g, "应用修改");
    let before = clock_points(&g);

    click_bar(&mut g, "单步");
    let after = clock_points(&g);
    assert!(
        after.len() > before.len(),
        "一步之后时钟 net 的阶梯点要变多：{} → {}",
        before.len(),
        after.len()
    );
    assert_eq!(
        after.last().unwrap()[0],
        g.control.readout().unwrap().tick as f64,
        "阶梯线的最后时刻就是当前 tick"
    );
}

#[test]
fn a_run_slices_across_frames_and_pause_stops_immediately() {
    let mut g = fixture();
    click_bar(&mut g, "应用修改");
    // 2000 ≫ 每帧预算 256 ⇒ 一帧跑不完，必须留在运行态续跑。
    g.control.n = 2000;
    let out = click_bar(&mut g, "运行");
    assert!(g.control.running, "还剩步数就该保持在运行态");
    assert_eq!(g.sim.as_ref().unwrap().pending_cycles(), Some(1744));
    assert!(has_text(&out, "运行中 剩 1744"), "{:?}", all_texts(&out));
    assert_eq!(g.control.readout().unwrap().tick, 512, "256 步 = 512 tick");

    // 暂停：续跑发生在每帧顶部，故「运行」落下到「暂停」落下之间的每一帧各推进一片
    // （click_bar 取落点的那一帧也算一帧）。按下前必须先有一帧让按钮从灰变亮，
    // 否则 egui 的悬停判定还停在上一帧的禁用矩形上，这一次点击不会被认领。
    click_bar(&mut g, "暂停");
    assert!(!g.control.running, "暂停即停（§6.6）");
    assert_eq!(
        g.sim.as_ref().unwrap().pending_cycles(),
        Some(976),
        "剩余步数留在句柄里"
    );

    let stopped = g.control.readout().unwrap().tick;
    assert_eq!(stopped, 2048, "四片 = 4 × 256 步 = 4 × 512 tick");
    for _ in 0..3 {
        g.settle();
    }
    assert_eq!(
        g.control.readout().unwrap().tick,
        stopped,
        "退出运行态后一帧也不推进"
    );
}

#[test]
fn a_finished_run_leaves_the_bar_ready_for_the_next_step() {
    let mut g = fixture();
    click_bar(&mut g, "应用修改");
    g.control.n = 300;
    click_bar(&mut g, "运行");
    assert!(g.control.running, "256 步一片，还剩 44 步");

    g.settle();
    assert!(!g.control.running, "跑完自动退出运行态，否则单步永远灰着");
    assert_eq!(g.sim.as_ref().unwrap().pending_cycles(), None);

    let tick = g.control.readout().unwrap().tick;
    click_bar(&mut g, "单步");
    assert_eq!(
        g.control.readout().unwrap().tick,
        tick + 2,
        "运行结束后单步仍可用"
    );
}

#[test]
fn reset_marks_the_press_tick_and_keeps_the_timeline() {
    let mut g = fixture();
    click_bar(&mut g, "应用修改");
    click_bar(&mut g, "单步");
    let before = g.control.readout().unwrap().tick;

    let out = click_bar(&mut g, "复位");
    assert_eq!(g.control.reset_at(), Some(before), "按下时刻就是竖线时刻");
    assert_eq!(
        g.control.readout().unwrap().tick,
        before + 2,
        "复位不重置 tick，序列自己推进一个周期（需求 §4.6.6）"
    );
    assert!(
        has_text(&out, &format!("复位 @ {before}")),
        "波形栏标出复位时刻，实得 {:?}",
        all_texts(&out)
    );
}

#[test]
fn clicking_the_wire_chip_focuses_its_trace_the_next_frame() {
    let mut g = fixture();
    click_bar(&mut g, "应用修改");
    let (signal, name) = const_trace(&g);
    assert_eq!(g.canvas.focus(), None, "没点过连线就没有聚焦");
    assert_eq!(
        click_c0_chip(&mut g),
        Some(signal),
        "点中的连线驱动 net 写回画布"
    );

    // 波形声明在画布之前，故聚焦晚一帧生效（§7.7 同诊断的口径）。
    let out = g.settle();
    assert_eq!(g.wave.focus(), Some(signal));
    assert_eq!(g.wave.focus_name(), name);
    assert!(
        has_text(&out, &format!("聚焦 {name}")),
        "聚焦的是高亮不是过滤，实得 {:?}",
        all_texts(&out)
    );
    let focused: Vec<&str> = g
        .wave
        .traces()
        .iter()
        .filter(|t| t.focused)
        .map(|t| t.name.as_str())
        .collect();
    assert_eq!(focused, [name.as_str()], "只有点中的那根标成聚焦");
    assert!(
        g.wave.traces().iter().any(|t| !t.focused),
        "其余迹线照旧画着"
    );
}

#[test]
fn changing_graph_drops_the_wave_focus() {
    let mut g = fixture();
    let sub = g.editor.editor().create_subgraph("sub").unwrap();
    click_bar(&mut g, "应用修改");
    let signal = const_trace(&g).0;
    click_c0_chip(&mut g);
    assert_eq!(g.canvas.focus(), Some(signal), "先让聚焦落上去");

    g.graph = sub;
    g.settle();
    assert_eq!(
        g.canvas.focus(),
        None,
        "换图后同一 net ID 属于另一张网表，聚焦必须作废"
    );
    g.settle();
    assert_eq!(g.wave.focus(), None, "画布清掉的聚焦在下一帧传给波形");
}

// ---- T1a-10：rebuild 的 pending 推导、状态延续与失败保留（需求 §4.6.2 / 设计 §5.7）----

/// `clk` + `hi`(常量 1) → `ff`（DFF，init=0）。留着 `q` 是为了给「应用修改」一个只有状态延续才保得住
/// 的读数：新建句柄会退回 init 的 0，就地 rebuild 才是被采到的 1。
fn dff_fixture() -> Gui {
    let mut g = Gui::new(project());
    let ids = {
        let mut e = g.editor.editor();
        let clk = e
            .add_node(0, NodeKind::Clock, "clk", PrimitiveParams::None)
            .unwrap();
        let hi = e
            .add_node(
                0,
                NodeKind::Const,
                "hi",
                PrimitiveParams::Const(LogicVec::from_slice(&[Logic4::One])),
            )
            .unwrap();
        let ff = e
            .add_node(
                0,
                NodeKind::Dff,
                "ff",
                PrimitiveParams::Dff {
                    edge: Edge::Posedge,
                    reset: ResetKind::None,
                    enable: false,
                    init: LogicVec::from_slice(&[Logic4::Zero]),
                    reset_value: None,
                },
            )
            .unwrap();
        e.set_clock(
            InstancePath::root("clk"),
            ClockStimulus {
                period_cycles: 1,
                primary: true,
                running: true,
            },
        )
        .unwrap();
        (clk, hi, ff)
    };
    let (hi_out, clk_out, ff_d, ff_clk) = {
        let p = g.editor.project();
        // 默认参数的 DFF 编辑期端口是 `[d, clk, q]`（naming 的 Dff 口径），故按下标取 clk。
        let ff_ports = &p.graphs[&0].nodes[&ids.2].ports;
        (
            drive_port(p, ids.1),
            drive_port(p, ids.0),
            ff_ports[0],
            ff_ports[1],
        )
    };
    {
        let mut e = g.editor.editor();
        e.connect(0, (ids.1, hi_out), (ids.2, ff_d)).unwrap();
        e.connect(0, (ids.0, clk_out), (ids.2, ff_clk)).unwrap();
    }
    g
}

/// `ff.q` 所在的 net：slot 2 = 输出 `q`。
fn q_net(g: &Gui) -> SignalId {
    g.sim
        .as_ref()
        .expect("已应用")
        .signal_of_port(&InstancePath::root("ff"), 2)
        .expect("ff.q 应落在某个 net 上")
}

fn q_value(g: &Gui) -> LogicVec {
    let id = q_net(g);
    g.sim.as_ref().unwrap().query_signal(id).clone()
}

#[test]
fn an_edit_while_running_pauses_without_another_step() {
    let mut g = dff_fixture();
    click_bar(&mut g, "应用修改");
    g.control.n = 2000;
    click_bar(&mut g, "运行");
    assert!(g.control.running, "还剩步数就该在运行态");
    let tick = g.sim.as_ref().unwrap().time().tick;

    g.editor
        .editor()
        .add_node(0, NodeKind::Const, "spare", PrimitiveParams::None)
        .unwrap();
    assert!(g.editor.is_pending());

    for _ in 0..3 {
        g.settle();
    }
    assert!(
        !g.control.running,
        "pending 一出现就退出运行态（§5.7 的暂停点）"
    );
    assert_eq!(
        g.sim.as_ref().unwrap().time().tick,
        tick,
        "暂停期间跑的是旧网表，一格都不该再推进"
    );
}

#[test]
fn applying_an_edit_continues_the_dff_state_and_marks_the_break() {
    let mut g = dff_fixture();
    click_bar(&mut g, "应用修改");
    click_bar(&mut g, "单步");
    let (tick, q) = (g.sim.as_ref().unwrap().time().tick, q_value(&g));
    assert_eq!(q, LogicVec::from_slice(&[Logic4::One]), "上升沿把 d 采进 q");

    g.editor
        .editor()
        .add_node(0, NodeKind::Const, "spare", PrimitiveParams::None)
        .unwrap();
    let out = click_bar(&mut g, "应用修改");

    assert!(!g.editor.is_pending(), "延续成功才算应用完");
    assert_eq!(
        g.sim.as_ref().unwrap().time().tick,
        tick,
        "换网表不回滚仿真时间（需求 §4.6.2）"
    );
    assert_eq!(
        q_value(&g),
        LogicVec::from_slice(&[Logic4::One]),
        "匹配上的 DFF 保留状态，不是退回初值 X"
    );
    let signal = q_net(&g);
    let changes = g
        .sim
        .as_mut()
        .unwrap()
        .query_waveform(signal)
        .changes
        .to_vec();
    assert_eq!(
        changes,
        vec![(tick, LogicVec::from_slice(&[Logic4::One]))],
        "历史整块作废后从当前 tick 重新起记，旧记录一条不留"
    );
    assert_eq!(g.control.break_at(), Some(tick));
    assert!(
        has_text(&out, &format!("断点 @ {tick}")),
        "波形栏标出断开时刻，实得 {:?}",
        all_texts(&out)
    );
    assert_eq!(g.control.readout(), None, "旧时间轴的读数随历史一起作废");
}

/// 空网表：降级能过（lower 不校验结构），但内核初始化拒收——正是「失败保留旧网表」的入口。
#[test]
fn a_refused_rebuild_keeps_the_running_netlist_and_the_pending() {
    let mut g = dff_fixture();
    click_bar(&mut g, "应用修改");
    click_bar(&mut g, "单步");
    let (tick, q) = (g.sim.as_ref().unwrap().time().tick, q_value(&g));
    let nodes: Vec<NodeId> = g.editor.project().graphs[&0]
        .nodes
        .keys()
        .copied()
        .collect();
    {
        let mut e = g.editor.editor();
        for id in nodes {
            e.remove_node(0, id).unwrap();
        }
    }

    let out = click_bar(&mut g, "应用修改");

    assert!(
        g.editor.is_pending(),
        "rebuild 被拒不提交：pending 留在顶栏（§9.3）"
    );
    assert!(g.sim.is_some(), "旧句柄放回原位，旧网表继续在跑");
    assert_eq!(g.sim.as_ref().unwrap().time().tick, tick);
    assert_eq!(q_value(&g), q, "失败后状态一字未动");
    assert_eq!(g.control.break_at(), None, "没清空历史就不标断点");
    assert!(
        g.sink
            .iter()
            .any(|d| d.severity == Severity::Error && d.message.contains("incompatible netlist")),
        "拒绝要有可读的诊断，实得 {:?}",
        all_texts(&out)
    );
}

/// 「丢弃修改」：只回退编辑，句柄、仿真时间与断点标记都属于已应用的那张网表，一概不动（需求 §4.6.2）。
///
/// 置灰那一半用撤销栈当探针——`discard` 会清栈，所以栈还在就等于按钮没被点着；
/// 未 pending 时丢弃在模型上本就无副作用，别处找不出可观测的差异。
#[test]
fn discarding_restores_the_applied_project_and_leaves_the_sim_alone() {
    let mut g = dff_fixture();
    click_bar(&mut g, "应用修改");
    click_bar(&mut g, "单步");
    let (tick, q) = (g.sim.as_ref().unwrap().time().tick, q_value(&g));

    assert!(!g.editor.is_pending());
    assert!(g.editor.editor().can_undo(), "夹具的编辑还留在撤销栈里");
    click_bar(&mut g, "丢弃修改");
    assert!(
        g.editor.editor().can_undo(),
        "没有 pending 时按钮置灰，点下去不动已应用的状态"
    );
    assert_eq!(g.sim.as_ref().unwrap().time().tick, tick);

    let applied = g.editor.project().graphs[&0].nodes.len();
    g.editor
        .editor()
        .add_node(0, NodeKind::Const, "spare", PrimitiveParams::None)
        .unwrap();
    assert!(g.editor.is_pending());

    let out = click_bar(&mut g, "丢弃修改");

    assert_eq!(
        g.editor.project().graphs[&0].nodes.len(),
        applied,
        "画布回到已应用的那张图，多出来的节点没了"
    );
    assert_eq!(
        g.editor.revision(),
        g.editor.applied_revision(),
        "revision 退回 applied_revision，才算真的不 pending"
    );
    assert!(
        !has_text(&out, "模型已改，未应用"),
        "顶栏提示同帧消失，实得 {:?}",
        all_texts(&out)
    );
    assert!(!g.editor.editor().can_undo(), "撤销栈随丢弃一起清空");
    assert_eq!(
        g.sim.as_ref().unwrap().time().tick,
        tick,
        "丢弃不回滚仿真时间，句柄一直跑的是已应用网表"
    );
    assert_eq!(q_value(&g), q, "DFF 状态不因丢弃而复位");
    assert_eq!(g.control.break_at(), None, "没有换网表就不该标断点");
}

// ---- T1b-03：阶段 1b 验收（需求 FR-GUI-21 / 设计 §13.3）----

/// 9 个 P1 运算节点的接法：`(实例名, 类型, in1 接哪个常量源)`。
/// 两个移位节点把 `hi` 也接到移位量端口——移位量为 0 是恒等，那样就分不出「真移了」与「没动」。
const P1_ROWS: [(&str, NodeKind, &str); 9] = [
    ("mul", NodeKind::Mul, "lo"),
    ("shl", NodeKind::Shl, "hi"),
    ("shr", NodeKind::Shr, "hi"),
    ("eq", NodeKind::Eq, "lo"),
    ("neq", NodeKind::Neq, "lo"),
    ("lt", NodeKind::Lt, "lo"),
    ("le", NodeKind::Le, "lo"),
    ("gt", NodeKind::Gt, "lo"),
    ("ge", NodeKind::Ge, "lo"),
];

/// `clk`（主时钟）+ `hi`=1'b1 / `lo`=1'b0 两个常量源，各自扇出到 9 个 P1 节点。
///
/// 编辑期端口一律 1 位（§6.2.1 还没有端口位宽的编辑入口），故 net 位宽由降级并查集取最大值仍是 1。
fn p1_fixture() -> Gui {
    let mut g = Gui::new(project());
    let (hi, lo, ops) = {
        let mut e = g.editor.editor();
        e.add_node(0, NodeKind::Clock, "clk", PrimitiveParams::None)
            .unwrap();
        e.set_clock(
            InstancePath::root("clk"),
            ClockStimulus {
                period_cycles: 1,
                primary: true,
                running: true,
            },
        )
        .unwrap();
        let one = |bit| PrimitiveParams::Const(LogicVec::from_slice(&[bit]));
        let hi = e
            .add_node(0, NodeKind::Const, "hi", one(Logic4::One))
            .unwrap();
        let lo = e
            .add_node(0, NodeKind::Const, "lo", one(Logic4::Zero))
            .unwrap();
        let ops = P1_ROWS
            .iter()
            .map(|(name, kind, _)| {
                (
                    *name,
                    e.add_node(0, *kind, name, PrimitiveParams::None).unwrap(),
                )
            })
            .collect::<Vec<_>>();
        (hi, lo, ops)
    };
    let (hi_out, lo_out, feeds) = {
        let p = g.editor.project();
        let graph = &p.graphs[&0];
        let feeds = ops
            .iter()
            .map(|(name, id)| {
                let ports = &graph.nodes[id].ports;
                (*id, ports[0], ports[1], *name)
            })
            .collect::<Vec<_>>();
        (
            port_dir(p, hi, Direction::Out),
            port_dir(p, lo, Direction::Out),
            feeds,
        )
    };
    {
        let mut e = g.editor.editor();
        for (i, (op, in0, in1, name)) in feeds.iter().enumerate() {
            let second = if P1_ROWS[i].2 == "hi" {
                (hi, hi_out)
            } else {
                (lo, lo_out)
            };
            e.connect(0, (hi, hi_out), (*op, *in0))
                .unwrap_or_else(|err| panic!("连线到 {name}.in0 失败：{err:?}"));
            e.connect(0, second, (*op, *in1))
                .unwrap_or_else(|err| panic!("连线到 {name}.in1 失败：{err:?}"));
        }
    }
    g
}

/// 某个 P1 节点输出端口的 net：输出端口恒是 slot 2（端口顺序 `[in0, in1, out]`）。
fn p1_net(g: &Gui, name: &str) -> SignalId {
    g.sim
        .as_ref()
        .expect("已应用")
        .signal_of_port(&InstancePath::root(name), 2)
        .unwrap_or_else(|| panic!("{name} 的输出端口应落在某个 net 上"))
}

fn p1_value(g: &Gui, name: &str) -> LogicVec {
    let signal = p1_net(g, name);
    g.sim.as_ref().unwrap().query_signal(signal).clone()
}

#[test]
fn every_p1_operator_simulates_through_the_apply_path() {
    let want = [
        ("mul", Logic4::Zero), // 1 × 0
        ("shl", Logic4::Zero), // 1 << 1：1 位目标里全部移出
        ("shr", Logic4::Zero), // 1 >> 1
        ("eq", Logic4::Zero),  // 1 == 0
        ("neq", Logic4::One),
        ("lt", Logic4::Zero), // 1 < 0
        ("le", Logic4::Zero),
        ("gt", Logic4::One),
        ("ge", Logic4::One),
    ];
    let mut g = p1_fixture();
    click_bar(&mut g, "应用修改");

    for (name, bit) in want {
        let value = p1_value(&g, name);
        assert_eq!(
            value,
            LogicVec::from_slice(&[bit]),
            "{name} 的输出 net 取值不对"
        );
        assert_eq!(value.width, 1, "{name} 的输出 net 该是 1 位");
    }
    assert!(
        g.sink
            .iter()
            .all(|d| !d.message.contains("not delivered yet")),
        "9 种 P1 原语都已交付，不该再报未交付，实得 {:?}",
        g.sink
            .iter()
            .map(|d| d.message.as_str())
            .collect::<Vec<_>>()
    );

    let traces: Vec<&str> = g.wave.traces().iter().map(|t| t.name.as_str()).collect();
    for (name, _) in want {
        assert!(
            traces.iter().any(|t| t.starts_with(name)),
            "{name} 的输出 net 该有一条迹线，实得 {traces:?}"
        );
    }

    click_bar(&mut g, "单步");
    assert_eq!(g.control.readout().unwrap().tick, 2);
    for (name, bit) in want {
        assert_eq!(
            p1_value(&g, name),
            LogicVec::from_slice(&[bit]),
            "{name} 是纯组合输出，一个主时钟周期后该稳住"
        );
    }
}
