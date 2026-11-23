//! T0-12 验收：LOD 三档、视口裁剪、快捷键，以及「缩放后编辑不错位 / 连线命中准确」。

mod common;

use common::*;
use egui::Key;
use verilite_app::ui::canvas::Lod;
use verilite_core::{Direction, NodeKind, PrimitiveParams};

// 画布面板的中心见 `common::canvas_center`：左调色板 140 / 左子图 210 / 右检视器 280，
// 底栏波形与诊断还占掉一截，屏幕正中并不落在画布里。缩放与平移都以画布内为锚。

/// 朝目标档位缩放，到了就停；返回变换收敛后的那一帧。
/// 先一路缩到远档再往回走：LOD 随缩放单调，单向逼近才是确定的。
/// 每一步都要等变换落定再判档：滚轮后的缩放比还会漂好几帧（§14.1 C-8），
/// 不等就会一路漂过目标档。
fn zoom_until(g: &mut Gui, want: Lod) -> egui::FullOutput {
    fn rank(l: Lod) -> u8 {
        match l {
            Lod::Far => 0,
            Lod::Mid => 1,
            Lod::Near => 2,
        }
    }
    // 锚点要靠上一帧的变换与画布矩形才算得出：首帧之前两者都没有。
    let mut out = g.settle();
    let at = content_center(g);
    for _ in 0..200 {
        let prev = g.canvas.scale();
        out = g.zoom_at(at, -3.0, 1);
        // 远档是开区间：目标就是远档时要缩到缩放比不再动（min_scale 底），
        // 刚跨过 0.4 那一档并没有把整张图收回视口。
        let parked = (g.canvas.scale() - prev).abs() < 1e-6;
        if parked || (g.canvas.lod() == Lod::Far && want != Lod::Far) {
            break;
        }
    }
    if want != Lod::Far {
        for _ in 0..600 {
            if g.canvas.lod() == want {
                break;
            }
            let step = if rank(g.canvas.lod()) < rank(want) {
                0.5
            } else {
                -0.5
            };
            out = g.zoom_at(at, step, 1);
        }
    }
    assert_eq!(g.canvas.lod(), want, "缩放没能到达档位 {want:?}");
    out
}

fn pair() -> Gui {
    let mut g = Gui::new(project());
    {
        let mut e = g.editor.editor();
        let a = e
            .add_node(0, NodeKind::Const, "a", palette_default())
            .unwrap();
        let b = e
            .add_node(0, NodeKind::Not, "b", PrimitiveParams::None)
            .unwrap();
        e.move_node(0, a, [0.0, 0.0]).unwrap();
        e.move_node(0, b, [320.0, 60.0]).unwrap();
    }
    g.settle();
    g
}

// ---------- LOD 三档（§7.7） ----------

#[test]
fn the_far_tier_shows_only_outlines() {
    let mut g = pair();
    let out = zoom_until(&mut g, Lod::Far);
    for label in ["Const  a", "Not  b", "Const.out", "Not.in0", "Not.out"] {
        assert!(!has_text(&out, label), "远档不得渲染节点文本 {label:?}");
    }
    assert_eq!(
        g.canvas.rendered_node_count(),
        2,
        "远档仍要挂载节点，只是不画内容"
    );
}

#[test]
fn the_mid_tier_adds_port_names_but_no_body() {
    let mut g = pair();
    zoom_until(&mut g, Lod::Far);
    let out = zoom_until(&mut g, Lod::Mid);
    assert!(
        has_text(&out, "Const  a"),
        "中档缺标题：{:?}",
        all_texts(&out)
    );
    assert!(
        has_text(&out, "Not.in0"),
        "中档缺端口名：{:?}",
        all_texts(&out)
    );
    assert!(
        !has_text(&out, "= 1'b0"),
        "中档不应出现参数摘要（近档专属）"
    );
}

#[test]
fn the_near_tier_adds_the_parameter_summary() {
    let mut g = pair();
    let out = zoom_until(&mut g, Lod::Near);
    assert!(has_text(&out, "Const  a"));
    assert!(has_text(&out, "Not.in0"));
    assert!(
        has_text(&out, "= 1'b0"),
        "近档缺真值/常量摘要：{:?}",
        all_texts(&out)
    );
}

// ---------- 视口裁剪（§11.2 B1） ----------

/// 只统计画布上真正画出来的节点标题：挂载但未进入屏幕的节点不会画出标题。
fn drawn_titles(out: &egui::FullOutput) -> Vec<String> {
    all_texts(out)
        .into_iter()
        .filter(|s| s.starts_with("Const  c"))
        .collect()
}

#[test]
fn the_first_frame_of_a_graph_mounts_every_node() {
    let mut g = Gui::new(project());
    g.scatter(6, 6, 900.0);
    g.frame(vec![]);
    assert_eq!(
        g.canvas.node_count(),
        36,
        "首帧还没有变换，必须全量挂载，否则 snarl 的 auto-fit 只看得到局部"
    );
}

#[test]
fn zooming_in_culls_nodes_outside_the_viewport() {
    let mut g = Gui::new(project());
    g.scatter(6, 6, 900.0);
    g.settle();
    let out = zoom_until(&mut g, Lod::Near);

    let mounted = g.canvas.node_count();
    assert!(
        mounted < 36,
        "放大到近档后仍挂载全部 36 个节点：视口裁剪没生效"
    );
    assert!(mounted > 0, "近档至少要画出处在视口里的节点");
    assert_eq!(
        g.canvas.rendered_node_count(),
        mounted,
        "渲染集合必须等于挂载集合"
    );
    let drawn = drawn_titles(&out);
    assert!(
        drawn.len() <= mounted,
        "画出的标题不该多于挂载数：{drawn:?} / {mounted}"
    );
}

#[test]
fn panning_swaps_the_mounted_set() {
    let mut g = Gui::new(project());
    g.scatter(6, 6, 900.0);
    zoom_until(&mut g, Lod::Near);
    let before = g.canvas.mounted_ids();
    assert!(
        !before.is_empty() && before.len() < 36,
        "夹具应先处于部分裁剪：{before:?}"
    );

    // 平移远超「外扩一屏」的余量，挂载集合必须整块换掉。
    let at = canvas_center(&g);
    g.drag(at, at + egui::vec2(6000.0, 6000.0));
    let after = g.canvas.mounted_ids();
    assert!(!after.is_empty(), "平移到别处后应当仍有节点挂载");
    assert!(
        after.iter().all(|id| !before.contains(id)),
        "平移后挂载集合没换：{before:?} → {after:?}"
    );
}

#[test]
fn culling_does_not_disconnect_unmounted_wires() {
    let mut g = Gui::new(project());
    let (a, b) = {
        let mut e = g.editor.editor();
        let a = e
            .add_node(0, NodeKind::Const, "a", PrimitiveParams::None)
            .unwrap();
        let b = e
            .add_node(0, NodeKind::Not, "b", PrimitiveParams::None)
            .unwrap();
        e.move_node(0, a, [0.0, 0.0]).unwrap();
        e.move_node(0, b, [5000.0, 4000.0]).unwrap();
        (a, b)
    };
    {
        let g0 = &g.editor.project().graphs[&0];
        let ap = g0.nodes[&a].ports[0];
        let bp = *g0.nodes[&b]
            .ports
            .iter()
            .find(|p| g0.ports[p].name == "Not.in0")
            .unwrap();
        g.editor.editor().connect(0, (a, ap), (b, bp)).unwrap();
    }
    g.settle();
    assert_eq!(g.canvas.wire_count(), 1);

    zoom_until(&mut g, Lod::Near);
    assert_eq!(g.canvas.node_count(), 1, "夹具未发生裁剪，无法验证连线保留");
    assert_eq!(g.wire_count(), 1, "裁剪不得把未挂载的连线写回删除");
    assert_eq!(g.canvas.wire_count(), 0);

    zoom_until(&mut g, Lod::Far);
    assert_eq!(g.canvas.node_count(), 2, "缩小回去两端节点要重新挂载");
    assert_eq!(g.canvas.wire_count(), 1, "重新挂载后连线要重新出现");
}

// ---------- 缩放后的编辑 ----------

#[test]
fn a_drop_while_zoomed_lands_where_the_pointer_is() {
    let mut g = pair();
    zoom_until(&mut g, Lod::Near);
    let before = g.ids();

    let out = g.settle();
    let btn = palette_button(&out, NodeKind::Not);
    let at = Pos2::new(560.0, 460.0);
    g.drag(btn, at);

    let fresh = g
        .ids()
        .into_iter()
        .find(|id| !before.contains(id))
        .expect("拖出未建节点");
    let want = g.canvas.world_at(at);
    let got = g.position(fresh);
    assert!(
        (got - want).length() < 0.5,
        "缩放后落点错位：期望世界 {want:?}，实得 {got:?}（scale={}）",
        g.canvas.scale()
    );

    let name = g.editor.project().graphs[&0].nodes[&fresh].name.clone();
    let out = g.settle();
    let title = find_text_containing(&out, &name);
    assert!(
        (title - at).length() < 120.0,
        "标题没画在落点附近：{title:?} vs {at:?}"
    );
}

#[test]
fn clicking_a_node_while_zoomed_selects_that_node() {
    let mut g = pair();
    let out = zoom_until(&mut g, Lod::Near);
    let (a, b) = (g.ids()[0], g.ids()[1]);
    let title_b = find_text(&out, "Not  b") + egui::vec2(4.0, 4.0);

    g.click(title_b);
    g.settle();
    assert_eq!(
        g.canvas.selected(),
        Some(b),
        "缩放下点 b 选中了 {:?}",
        g.canvas.selected()
    );

    let out = g.settle();
    g.click(find_text(&out, "Const  a") + egui::vec2(4.0, 4.0));
    g.settle();
    assert_eq!(
        g.canvas.selected(),
        Some(a),
        "缩放下点 a 选中了 {:?}",
        g.canvas.selected()
    );
    assert_ne!(a, b);
}

#[test]
fn wiring_pins_while_zoomed_creates_a_core_wire() {
    let mut g = pair();
    let out = zoom_until(&mut g, Lod::Mid);
    let from = pin(&out, "Const.out", Direction::Out);
    let to = pin(&out, "Not.in0", Direction::In);
    g.drag(from, to);
    assert_eq!(
        g.wire_count(),
        1,
        "缩放下引脚拖拽未建连线，诊断 {:?}",
        g.codes()
    );
    assert_eq!(g.canvas.wire_count(), 1);
}

// ---------- 撤销/重做快捷键（FR-GUI-17） ----------

#[test]
fn ctrl_z_undoes_and_ctrl_y_redoes_through_the_gui() {
    let mut g = Gui::new(project());
    let id = g
        .editor
        .editor()
        .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
        .unwrap();
    g.settle();
    assert_eq!(g.node_count(), 1);

    g.frame(vec![ctrl(Key::Z)]);
    g.settle();
    assert_eq!(g.node_count(), 0, "Ctrl+Z 未撤销建节点");

    g.frame(vec![ctrl(Key::Y)]);
    g.settle();
    assert_eq!(g.node_count(), 1, "Ctrl+Y 未重做");
    assert_eq!(g.ids()[0], id, "重做必须按原 ID 插回");
}

#[test]
fn ctrl_shift_z_is_the_second_redo_binding() {
    let mut g = Gui::new(project());
    g.editor
        .editor()
        .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
        .unwrap();
    g.settle();
    g.frame(vec![ctrl(Key::Z)]);
    g.settle();
    assert_eq!(g.node_count(), 0);

    g.frame(vec![ctrl_shift(Key::Z)]);
    g.settle();
    assert_eq!(g.node_count(), 1, "Ctrl+Shift+Z 未重做");
}

#[test]
fn the_undo_shortcut_is_ignored_while_a_text_field_has_focus() {
    let mut g = Gui::new(project());
    let id = g
        .editor
        .editor()
        .add_node(0, NodeKind::Const, "c", palette_default())
        .unwrap();
    g.settle();
    g.canvas.select(Some(id));
    let out = g.settle();
    g.click(find_text(&out, "0"));
    assert!(
        g.ctx.memory(|m| m.focused().is_some()),
        "夹具未让文本框获得焦点"
    );

    let rev = g.editor.revision();
    g.frame(vec![ctrl(Key::Z)]);
    g.settle();
    assert_eq!(
        g.node_count(),
        1,
        "焦点在文本框时，撤销快捷键不得冒泡到图编辑"
    );
    assert_eq!(g.editor.revision(), rev, "被忽略的快捷键不得推进 revision");
}

fn palette_default() -> PrimitiveParams {
    verilite_app::ui::palette::default_params(NodeKind::Const)
}
