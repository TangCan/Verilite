//! T0-17 验收：§13.1 阶段 0 出口条件的端到端串演。
//!
//! 出口条件原文：拼出 20 种 P0 核心节点、保存/加载、撤销 100 步、子图实例化、
//! 多实例独立激励、加载成功与失败路径的诊断全部进入 `DiagnosticSink`。
//! 这里一律走无头 GUI 的真实控件（顶栏工程路径 + 打开/保存、调色板拖出、
//! 子图面板实例化、Ctrl+Z），断言只看画出来的文本与内核模型。
//! 500 节点帧时间在 `frame_budget.rs`（release 口径，§14.1 实测段）。

mod common;

use common::*;
use egui::Key;
use verilite_app::ui::palette::P0_KINDS;
use verilite_app::ui::stimulus::{self, Group};
use verilite_core::{
    CommandHistory, DiagCode, GraphEditor, InstancePath, Logic4, LogicVec, NodeKind, PortKind,
    PrimitiveParams, Project, Severity,
};

fn tmp(tag: &str) -> String {
    let mut p = std::env::temp_dir();
    p.push(format!("verilite-t017-{tag}-{}.json", std::process::id()));
    let s = p.to_string_lossy().to_string();
    let _ = std::fs::remove_file(&s);
    s
}

/// 顶栏工程路径字段：空字段画的是 ghost 提示，位置即字段位置。
fn set_path(g: &mut Gui, path: &str) {
    let at = find_text(&g.settle(), "project path") + egui::vec2(4.0, 4.0);
    g.click(at);
    g.frame(vec![ctrl(egui::Key::A)]);
    for ch in path.chars() {
        g.frame(vec![Event::Text(ch.to_string())]);
    }
    g.settle();
}

fn tap(g: &mut Gui, text: &str) -> egui::FullOutput {
    let out = g.settle();
    g.click(find_text(&out, text) + egui::vec2(6.0, 6.0));
    g.settle()
}

/// 20 种 P0 节点全部拖出 + 面板再实例化一个子图 + 两份互不相干的实例激励。
fn assembled() -> Gui {
    let mut g = Gui::with_sub();
    for (i, kind) in P0_KINDS.into_iter().enumerate() {
        let out = g.settle();
        let btn = palette_button(&out, kind);
        let target = Pos2::new(
            420.0 + (i % 5) as f32 * 70.0,
            220.0 + (i / 5) as f32 * 120.0,
        );
        g.drag(btn, target);
        assert_eq!(g.node_count(), i + 1, "{kind:?} 拖出失败");
    }
    let out = g.settle();
    g.click(find_text(&out, "实例化 sub") + egui::vec2(6.0, 6.0));
    g.settle();

    let mut data: Vec<InstancePath> = stimulus::rows(g.editor.project())
        .iter()
        .filter(|r| r.group == Group::SubInput && r.path.0.last().map(String::as_str) == Some("d"))
        .map(|r| r.path.clone())
        .collect();
    // InstancePath 只到 Eq/Hash，确定性次序按路径分段的连接串取，与激励面板的分组排序同源。
    data.sort_by_key(|p| p.0.join("/"));
    assert!(
        data.len() >= 2,
        "两个实例的边界输入要都在激励表里，实得 {data:?}"
    );
    {
        let mut e = g.editor.editor();
        e.set_input(data[0].clone(), LogicVec::from_slice(&[Logic4::One]))
            .unwrap();
        e.set_input(data[1].clone(), LogicVec::from_slice(&[Logic4::Zero]))
            .unwrap();
    }
    g
}

#[test]
fn saving_then_opening_the_file_restores_the_whole_model() {
    let mut g = assembled();
    let path = tmp("roundtrip");
    set_path(&mut g, &path);
    tap(&mut g, "保存工程");
    let on_disk = std::fs::read_to_string(&path).expect("保存工程要落下文件");
    assert_eq!(
        on_disk,
        g.editor.project().to_json().unwrap(),
        "落盘字节即确定性序列化"
    );

    let before = g.editor.project().clone();
    let mut h = Gui::new(project());
    set_path(&mut h, &path);
    tap(&mut h, "打开工程");

    assert_eq!(*h.editor.project(), before, "保存→打开后模型要逐字段相等");
    assert_eq!(h.node_count(), before.graphs[&0].nodes.len());
    assert!(
        h.sink.iter().all(|d| d.severity != Severity::Error),
        "合法工程的加载路径不得报 Error：{:?}",
        h.sink
            .iter()
            .map(|d| (d.code, d.message.clone()))
            .collect::<Vec<_>>()
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn the_two_instance_stimulus_survives_the_file_round_trip_independently() {
    let mut g = assembled();
    let before = g.editor.project().stimulus.inputs.clone();
    assert_eq!(before.len(), 2, "夹具应留下两份独立实例激励");

    let path = tmp("stimulus");
    set_path(&mut g, &path);
    tap(&mut g, "保存工程");

    let mut h = Gui::new(project());
    set_path(&mut h, &path);
    tap(&mut h, "打开工程");
    assert_eq!(
        h.editor.project().stimulus.inputs,
        before,
        "多实例激励要按实例路径各自还原"
    );

    let _ = std::fs::remove_file(&path);
}

#[test]
fn opening_a_file_that_is_not_a_project_reports_parse_error_and_keeps_the_model() {
    let mut g = assembled();
    let n = g.node_count();
    let before = g.editor.project().clone();

    let path = tmp("badjson");
    std::fs::write(&path, "{ this is not a project").unwrap();
    set_path(&mut g, &path);
    tap(&mut g, "打开工程");

    assert!(
        g.codes().contains(&DiagCode::ParseError),
        "诊断 {:?}",
        g.codes()
    );
    assert_eq!(*g.editor.project(), before, "打不开就不能换掉模型");
    assert_eq!(g.node_count(), n);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn opening_a_file_from_another_version_reports_the_mismatch_and_keeps_the_model() {
    let mut g = assembled();
    let before = g.editor.project().clone();

    let path = tmp("version");
    let json = g.editor.project().to_json().unwrap().replace(
        &format!("\"version\": {}", Project::current_version()),
        "\"version\": 7",
    );
    assert!(json.contains("\"version\": 7"), "夹具没能改出版本号");
    std::fs::write(&path, json).unwrap();

    set_path(&mut g, &path);
    tap(&mut g, "打开工程");

    assert!(
        g.codes().contains(&DiagCode::VersionMismatch),
        "诊断 {:?}",
        g.codes()
    );
    assert_eq!(*g.editor.project(), before, "版本不符也不能换掉模型");
    let _ = std::fs::remove_file(&path);
}

/// root 边界写成 Clock-kind：编辑 API 会拒（`root_boundary_non_data`），
/// 而损坏的工程文件正是绕过校验进来的那条路。
fn damaged() -> Project {
    let mut p = project();
    let mut hist = CommandHistory::new(100);
    let mut rev = 0u64;
    let mut diags = Vec::new();
    let id = {
        let mut e = GraphEditor::new(&mut p, &mut hist, &mut rev, &mut diags);
        e.add_node(
            0,
            NodeKind::Input,
            "d0",
            PrimitiveParams::Boundary {
                port_kind: PortKind::Data,
            },
        )
        .unwrap()
    };
    let g0 = p.graphs.get_mut(&0).unwrap();
    g0.nodes.get_mut(&id).unwrap().params = PrimitiveParams::Boundary {
        port_kind: PortKind::Clock,
    };
    p
}

#[test]
fn opening_an_invalid_project_pushes_every_carried_diagnostic_into_the_sink() {
    let path = tmp("invalid");
    std::fs::write(&path, damaged().to_json().unwrap()).unwrap();

    let mut g = Gui::new(project());
    set_path(&mut g, &path);
    tap(&mut g, "打开工程");

    assert!(
        g.codes().contains(&DiagCode::ParamInvalid),
        "InvalidProject 携带的诊断要全部落到 Sink，实得 {:?}",
        g.codes()
    );
    assert_eq!(g.node_count(), 0, "非法工程不能换进模型");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn one_hundred_undos_via_the_shortcut_walk_the_graph_back_to_empty() {
    let mut g = Gui::new(project());
    for i in 0..100 {
        let mut e = g.editor.editor();
        e.add_node(0, NodeKind::Const, &format!("c{i}"), PrimitiveParams::None)
            .unwrap();
    }
    assert_eq!(g.node_count(), 100);

    for _ in 0..100 {
        g.frame(vec![ctrl(Key::Z)]);
    }
    g.settle();
    assert_eq!(g.node_count(), 0, "撤销 100 步要把图清空");

    // 栈空后再撤：不接受编辑既不报错也不改模型（§9.3）。
    let before = g.editor.project().clone();
    g.frame(vec![ctrl(Key::Z)]);
    g.settle();
    assert_eq!(*g.editor.project(), before, "撤过头不得改坏模型");
}

#[test]
fn the_saved_file_is_reloaded_into_the_canvas_it_was_drawn_from() {
    let mut g = assembled();
    let before_nodes = g.node_count();
    let path = tmp("canvas");
    set_path(&mut g, &path);
    tap(&mut g, "保存工程");

    let mut h = Gui::new(project());
    set_path(&mut h, &path);
    tap(&mut h, "打开工程");

    let out = h.settle();
    let titles = all_texts(&out)
        .into_iter()
        .filter(|s| s.starts_with("Const") || s.starts_with("Not"))
        .count();
    assert!(
        titles > 0,
        "打开后画布要把节点标题画出来，实得 {:?}",
        all_texts(&out)
    );
    // 换工程即重建视图：snarl 索引若残留旧图，节点数就对不上（§14.1 C-9 / C-11）。
    assert_eq!(
        h.canvas.node_count(),
        before_nodes,
        "打开后的画布要按新工程重绘"
    );
    let _ = std::fs::remove_file(&path);
}
