//! T2-11 判据（需求 FR-SIM-13、§8.2「两输出连同一输入，警告出现且连接保留」，
//! 设计 §7.5 编辑期条）：冲突时连接一根都不少，`MultiDriver` Warning 经
//! `EditorHandle::take_diagnostics` 进诊断面板，画布把被抢的那一头标出来。
//!
//! 夹具把四个节点钉在同一包围盒里（实测 auto-fit 后 scale≈0.44）：§7.7 的 LOD 口径
//! 下端口名只在 0.4 以上渲染，包围盒一放大就掉进远档，判据要读的标签一个字都不画。

mod common;

use common::*;
use egui::Key;
use verilite_app::ui::canvas::{Lod, MULTI_DRIVER_MARK, MULTI_DRIVER_TINT};
use verilite_core::{DiagCode, Direction, NodeKind, PrimitiveParams, Severity};

/// 被两根线抢的那个目的端口。
const TARGET: &str = "Not.in0";

/// `And a` / `Or b` / `Xor c` 三个输出源，`Not n` 一个单输入目标。
/// 三种运算的端口标签各不相同，`pin()` 才不会因为重名抓到隔壁的引脚。
fn fixture() -> Gui {
    let mut g = Gui::new(project());
    {
        let mut e = g.editor.editor();
        for (kind, name, pos) in [
            (NodeKind::And, "a", [0.0, -150.0]),
            (NodeKind::Or, "b", [0.0, 0.0]),
            (NodeKind::Xor, "c", [0.0, 150.0]),
            (NodeKind::Not, "n", [330.0, 0.0]),
        ] {
            let id = e.add_node(0, kind, name, PrimitiveParams::None).unwrap();
            e.move_node(0, id, pos).unwrap();
        }
    }
    g.settle();
    assert!(
        g.canvas.lod() != Lod::Far,
        "夹具包围盒把 auto-fit 压到远档（scale={}），端口名不渲染，判据无从读起",
        g.canvas.scale()
    );
    g
}

/// 两输出连同一输入的现成冲突状态。
fn conflicted() -> Gui {
    let mut g = fixture();
    let out = g.settle();
    wire(&mut g, &out, "And.out", TARGET);
    let out = g.settle();
    wire(&mut g, &out, "Or.out", TARGET);
    g.settle();
    g
}

/// 一次真实拖拽：从 `from` 输出引脚拉到 `to` 输入引脚。
fn wire(g: &mut Gui, out: &egui::FullOutput, from: &str, to: &str) {
    let a = pin(out, from, Direction::Out);
    let b = pin(out, to, Direction::In);
    g.drag(a, b);
}

/// 冲突端口的标签带标记后缀，而 `pin()` 精确匹配：取被标的引脚要把后缀一起给。
fn marked(port: &str) -> String {
    format!("{port}{MULTI_DRIVER_MARK}")
}

/// 画布上染成警示色的引脚圆点，即被标出的端口。
fn tinted(out: &egui::FullOutput) -> Vec<Pos2> {
    circles_with_fill(out, MULTI_DRIVER_TINT)
}

/// 用警示色画出的线/贝塞尔/路径段。引脚圆点的描边不算，冲突高亮不能把线也染了。
fn warning_strokes(out: &egui::FullOutput) -> usize {
    fn walk(shape: &egui::epaint::Shape, count: &mut usize) {
        match shape {
            egui::epaint::Shape::CubicBezier(s)
                if s.stroke.color == egui::epaint::ColorMode::Solid(MULTI_DRIVER_TINT) =>
            {
                *count += 1
            }
            egui::epaint::Shape::Path(s)
                if s.stroke.color == egui::epaint::ColorMode::Solid(MULTI_DRIVER_TINT) =>
            {
                *count += 1
            }
            egui::epaint::Shape::Vec(v) => {
                for s in v {
                    walk(s, count);
                }
            }
            _ => {}
        }
    }
    let mut count = 0;
    for clipped in &out.shapes {
        walk(&clipped.shape, &mut count);
    }
    count
}

/// 本帧渲染出的冲突标签。
fn marks(out: &egui::FullOutput) -> Vec<String> {
    let mut v: Vec<String> = all_texts(out)
        .into_iter()
        .filter(|t| t.ends_with(MULTI_DRIVER_MARK))
        .collect();
    v.sort();
    v
}

/// 模型侧：接进某个端口的连线根数（按端口标签找，不硬编码 ID）。
fn driven_by(g: &Gui, port: &str) -> usize {
    let gr = &g.editor.project().graphs[&0];
    let pid = gr
        .ports
        .iter()
        .find(|(_, p)| p.name == port)
        .map(|(pid, _)| *pid)
        .unwrap_or_else(|| panic!("夹具里没有 {port:?} 这个端口"));
    gr.wires.values().filter(|w| w.to.1 == pid).count()
}

// ---------- 连接保留 + 诊断面板 ----------

/// §8.2 判据与 FR-SIM-13 的「不阻止连接」：两根线都留在模型与画布上，
/// 编辑只出一条 Warning，诊断面板把它呈现出来，全程不出 Error。
#[test]
fn two_outputs_on_one_input_keep_both_wires_and_warn_once() {
    let mut g = fixture();
    let out = g.settle();
    wire(&mut g, &out, "And.out", TARGET);
    let base = g.codes().len();
    let out = g.settle();
    wire(&mut g, &out, "Or.out", TARGET);
    let out = g.settle();

    let new: Vec<DiagCode> = g.codes()[base..].to_vec();
    assert_eq!(
        new,
        vec![DiagCode::MultiDriver],
        "第二次连接只该多出一条 MultiDriver"
    );
    assert_eq!(driven_by(&g, TARGET), 2, "两根线都该接在同一头上");
    assert_eq!(
        g.editor.project().graphs[&0].wires.len(),
        2,
        "连接被阻止了：FR-SIM-13 要求保留"
    );
    assert_eq!(g.canvas.wire_count(), 2, "画布也得把两根线都画出来");
    assert!(
        !g.sink
            .iter()
            .any(|d| d.severity == Severity::Error || d.severity == Severity::Info),
        "编辑期多驱动只给 Warning，实得 {:?}",
        g.sink
            .iter()
            .map(|d| (d.code, d.severity))
            .collect::<Vec<_>>()
    );
    assert!(
        has_text(&out, "MultiDriver"),
        "诊断面板没把这条警告呈现出来"
    );
}

// ---------- 画布高亮 ----------

/// 标的是端口，不是线：单驱动的端口哪怕已经接上线也不亮，亮的恰好是被抢的那一头。
#[test]
fn only_the_conflicting_port_is_highlighted() {
    let mut g = fixture();
    let out = g.settle();
    wire(&mut g, &out, "And.out", "Or.in0");
    let out = g.settle();
    wire(&mut g, &out, "And.out", TARGET);
    let out = g.settle();

    assert_eq!(g.canvas.wire_count(), 2, "夹具没把两根线连出来");
    assert!(
        marks(&out).is_empty() && tinted(&out).is_empty() && g.canvas.conflict_count() == 0,
        "每个目的端口都只有一根线，不该有任何冲突读数：marks={:?} tinted={}",
        marks(&out),
        tinted(&out).len()
    );

    let out = g.settle();
    wire(&mut g, &out, "Or.out", TARGET);
    let out = g.settle();

    assert_eq!(marks(&out), vec![marked(TARGET)]);
    assert_eq!(tinted(&out).len(), 1, "亮起的引脚数要与冲突端口数一致");
    assert_eq!(
        warning_strokes(&out),
        0,
        "只染冲突引脚，不能把接在上面的线也染成警示色"
    );
    assert_eq!(g.canvas.conflict_count(), 1);
    assert_eq!(
        tinted(&out)[0],
        pin(&out, &marked(TARGET), Direction::In),
        "染色的不是被标的那个端口"
    );
    assert!(has_text(&out, "Or.in0"), "单驱动端口的标签仍要在");
    assert!(
        !has_text(&out, &marked("Or.in0")),
        "只有一根线的 Or.in0 不该被标出来"
    );
}

/// 三根线挤同一头仍是「一个冲突端口」：一次编辑出一条警告，画布只亮一处。
#[test]
fn a_third_driver_still_marks_one_port_and_warns_once() {
    let mut g = fixture();
    let out = g.settle();
    wire(&mut g, &out, "And.out", TARGET);
    let out = g.settle();
    wire(&mut g, &out, "Or.out", TARGET);
    let out = g.settle();
    assert_eq!(marks(&out), vec![marked(TARGET)]);

    let base = g.codes().len();
    wire(&mut g, &out, "Xor.out", &marked(TARGET));
    let out = g.settle();

    let new: Vec<DiagCode> = g.codes()[base..].to_vec();
    assert_eq!(
        new,
        vec![DiagCode::MultiDriver],
        "第三根线又出一条警告，但端口只有一个"
    );
    assert_eq!(driven_by(&g, TARGET), 3);
    assert_eq!(
        marks(&out),
        vec![marked(TARGET)],
        "高亮按端口计数，不按线计数"
    );
    assert_eq!(tinted(&out).len(), 1);
    assert_eq!(g.canvas.conflict_count(), 1);
}

/// 两个目的端口各被两根线抢：两处高亮、两条警告，按端口而不是按图计数。
#[test]
fn two_conflicting_ports_mark_two_pins_and_warn_twice() {
    let mut g = conflicted();
    let out = g.settle();
    wire(&mut g, &out, "Or.out", "Xor.in0");
    let out = g.settle();
    assert_eq!(
        (driven_by(&g, "Xor.in0"), driven_by(&g, "Xor.in1")),
        (1, 0),
        "夹具拖拽的落点得是 Xor.in0，不能落到隔壁输入上"
    );
    let base = g.codes().len();
    wire(&mut g, &out, "Not.out", "Xor.in0");
    let out = g.settle();

    assert_eq!(driven_by(&g, "Xor.in0"), 2);
    assert_eq!(
        marks(&out),
        vec![marked(TARGET), marked("Xor.in0")],
        "两个冲突端口都要标出来"
    );
    assert_eq!(tinted(&out).len(), 2);
    assert_eq!(g.canvas.conflict_count(), 2);
    let new: Vec<DiagCode> = g.codes()[base..].to_vec();
    assert_eq!(
        new,
        vec![DiagCode::MultiDriver, DiagCode::MultiDriver],
        "最后一次编辑的整图校验该报两条，各冲突端口一条"
    );
}

// ---------- 冲突的消解 ----------

/// 右键断掉其中一根：线少一根、标记撤掉，剩下的那根连接完好。
#[test]
fn disconnecting_one_wire_clears_the_highlight() {
    let mut g = conflicted();
    let out = g.settle();
    assert_eq!(g.canvas.conflict_count(), 1, "断连前该是冲突状态");

    g.right_click(pin(&out, &marked(TARGET), Direction::In));
    let out = g.settle();

    assert_eq!(driven_by(&g, TARGET), 1, "断连未写回内核");
    assert_eq!(g.canvas.wire_count(), 1);
    assert!(marks(&out).is_empty(), "断掉一根线后标记文本要撤掉");
    assert!(tinted(&out).is_empty(), "断掉一根线后引脚色要撤掉");
    assert_eq!(g.canvas.conflict_count(), 0);
}

/// 撤销第二次连接同样撤掉标记：高亮是每帧按模型重算的读数，不是另一份状态。
#[test]
fn undo_clears_the_highlight() {
    let mut g = conflicted();
    let out = g.settle();
    assert_eq!(marks(&out), vec![marked(TARGET)]);

    g.frame(vec![ctrl(Key::Z)]);
    let out = g.settle();

    assert_eq!(driven_by(&g, TARGET), 1, "Ctrl+Z 撤掉的正是第二次连接");
    assert!(marks(&out).is_empty() && tinted(&out).is_empty());
    assert_eq!(g.canvas.conflict_count(), 0);
}

/// 远档不画端口名（§7.7 LOD 三档），所以这一档只有引脚色、没有标记文本——
/// 但判定本身与档位无关。
#[test]
fn the_far_lod_keeps_the_pin_tint_and_drops_the_text_marker() {
    let mut g = conflicted();
    let mut out = g.settle();
    for _ in 0..200 {
        if g.canvas.lod() == Lod::Far {
            break;
        }
        out = g.zoom_at(content_center(&g), -3.0, 1);
    }
    assert_eq!(g.canvas.lod(), Lod::Far, "缩不到远档就判不了这一档的读数");

    assert!(
        all_texts(&out)
            .into_iter()
            .all(|t| !t.contains(MULTI_DRIVER_MARK)),
        "远档不画端口名，标记文本不该出现：{:?}",
        all_texts(&out)
    );
    assert_eq!(tinted(&out).len(), 1, "远档仍要把冲突引脚染成警示色");
    assert_eq!(g.canvas.conflict_count(), 1, "档位不改判定");
    assert_eq!(driven_by(&g, TARGET), 2, "缩放不改模型");
}
