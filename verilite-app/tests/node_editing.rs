//! T0-11 验收：调色板 20 种、参数面板同步与五类诊断分派（FR-GUI-01/02/04）；
//! T1b-02 补 P1 运算 9 种进清单（FR-GUI-21）。

use verilite_app::diag::DiagnosticSink;
use verilite_app::ui::palette::{self, BEHAVIOR_KINDS, P0_KINDS, P1_KINDS};
use verilite_app::ui::properties::{self, Draft, Fields};
use verilite_app::EditorHandle;
use verilite_core::{
    CircuitGraph, DiagCode, Edge, GraphId, Logic4, LogicVec, NodeId, NodeKind, PortKind,
    PrimitiveParams, Project, ResetKind, ResizeMode, SubmoduleRef,
};

fn project() -> Project {
    let mut p = Project::default();
    p.graphs.insert(0, CircuitGraph::new(0, "top"));
    p.root = 0;
    p.next_graph_id = 1;
    p
}

/// Submodule 的端口来自子图的 Input/Output 边界节点，空子图实例化后无端口。
fn handle_with_sub() -> EditorHandle {
    let mut p = project();
    p.graphs.insert(1, CircuitGraph::new(1, "sub"));
    p.next_graph_id = 2;
    let mut e = EditorHandle::new(p);
    let data = PrimitiveParams::Boundary {
        port_kind: PortKind::Data,
    };
    e.editor()
        .add_node(1, NodeKind::Input, "d", data.clone())
        .unwrap();
    e.editor().add_node(1, NodeKind::Output, "q", data).unwrap();
    e
}

fn handle() -> EditorHandle {
    EditorHandle::new(project())
}

fn add(e: &mut EditorHandle, kind: NodeKind, name: &str, params: PrimitiveParams) -> NodeId {
    e.editor().add_node(0, kind, name, params).unwrap()
}

fn codes(sink: &DiagnosticSink) -> Vec<DiagCode> {
    sink.iter().map(|d| d.code).collect()
}

fn apply_draft(e: &mut EditorHandle, sink: &mut DiagnosticSink, id: NodeId, draft: &Draft) {
    properties::apply(e, sink, 0, id, draft);
}

fn draft_of(e: &EditorHandle, id: NodeId) -> Draft {
    Draft::from_node(&e.project().graphs[&0].nodes[&id])
}

// ---------- 调色板清单 ----------

#[test]
fn palette_is_exactly_the_twenty_p0_kinds() {
    let expected = [
        NodeKind::Input,
        NodeKind::Output,
        NodeKind::Const,
        NodeKind::Dff,
        NodeKind::Lut,
        NodeKind::Clock,
        NodeKind::Reset,
        NodeKind::Enable,
        NodeKind::Add,
        NodeKind::Sub,
        NodeKind::And,
        NodeKind::Or,
        NodeKind::Xor,
        NodeKind::Not,
        NodeKind::LogicNot,
        NodeKind::Mux,
        NodeKind::Slice,
        NodeKind::Concat,
        NodeKind::Resize,
        NodeKind::Submodule(SubmoduleRef { graph: 0 }),
    ];
    assert_eq!(P0_KINDS.len(), 20);
    assert_eq!(P0_KINDS, expected, "必须与需求 §7.9 唯一清单逐项一致");
}

#[test]
fn subgraph_palette_drops_the_three_source_kinds() {
    let mut p = project();
    p.graphs.insert(1, CircuitGraph::new(1, "sub"));
    p.next_graph_id = 2;

    let root = palette::kinds_for(&p, 0);
    let sub = palette::kinds_for(&p, 1);
    // 20 种 P0 + 9 种 P1（FR-GUI-21）+ 2 种阶段 4 行为节点；子图少 Clock/Reset/Enable 三个源。
    assert_eq!(root.len(), 31);
    assert_eq!(sub.len(), 28);
    for k in [NodeKind::Clock, NodeKind::Reset, NodeKind::Enable] {
        assert!(root.contains(&k));
        assert!(!sub.contains(&k), "子图不得提供 {k:?}");
    }
    for k in P1_KINDS {
        assert!(root.contains(&k), "FR-GUI-21：root 清单要含 {k:?}");
        assert!(
            sub.contains(&k),
            "FR-GUI-21：{k:?} 不是源节点，子图也须提供"
        );
    }
    for k in BEHAVIOR_KINDS {
        assert!(root.contains(&k), "root 清单要含阶段 4 节点 {k:?}");
        assert!(sub.contains(&k), "子图清单要含阶段 4 节点 {k:?}");
    }
}

#[test]
fn every_p0_kind_has_self_consistent_default_params() {
    let mut e = handle_with_sub();

    for kind in P0_KINDS {
        let kind = match kind {
            NodeKind::Submodule(_) => NodeKind::Submodule(SubmoduleRef { graph: 1 }),
            other => other,
        };
        let name = palette::fresh_name(e.project(), 0, kind);
        let params = palette::default_params(kind);
        let id = e
            .editor()
            .add_node(0, kind, &name, params)
            .unwrap_or_else(|err| panic!("{kind:?} 默认参数拖出即失败: {err:?}"));
        assert!(
            !e.project().graphs[&0].nodes[&id].ports.is_empty(),
            "{kind:?} 无端口"
        );
    }
    assert_eq!(e.project().graphs[&0].nodes.len(), 20);
}

/// FR-GUI-21 的「参数可编辑」判据落到 9 种 P1 运算上是三件事：默认参数能建出三个端口、
/// 属性面板给的就是 `Fields::None`（它们确实没有参数），且改名走同一条 `set_params` 通路。
#[test]
fn every_p1_kind_has_self_consistent_default_params() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    for kind in P1_KINDS {
        let name = palette::fresh_name(e.project(), 0, kind);
        let id = e
            .editor()
            .add_node(0, kind, &name, palette::default_params(kind))
            .unwrap_or_else(|err| panic!("{kind:?} 默认参数拖出即失败: {err:?}"));
        let node = &e.project().graphs[&0].nodes[&id];
        assert_eq!(
            node.ports.len(),
            3,
            "{kind:?} 应有 in0 / in1 / out 三个端口"
        );
        let draft = Draft::from_node(node);
        assert!(
            matches!(draft.fields, Fields::None),
            "{kind:?} 的属性面板不该出现参数字段"
        );

        let mut renamed = draft.clone();
        renamed.name = format!("{name}_x");
        apply_draft(&mut e, &mut sink, id, &renamed);
        assert_eq!(
            e.project().graphs[&0].nodes[&id].name,
            renamed.name,
            "{kind:?} 改名未落到模型"
        );
    }
    assert_eq!(e.project().graphs[&0].nodes.len(), 9);
    assert_eq!(codes(&sink), vec![], "9 种 P1 运算的编辑不该产生诊断");
}

#[test]
fn behavior_node_rename_preserves_params_without_diagnostics() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    for kind in BEHAVIOR_KINDS {
        let name = palette::fresh_name(e.project(), 0, kind);
        let params = palette::default_params(kind);
        let id = add(&mut e, kind, &name, params.clone());
        let mut draft = draft_of(&e, id);
        draft.name = format!("{name}_renamed");
        apply_draft(&mut e, &mut sink, id, &draft);

        let node = &e.project().graphs[&0].nodes[&id];
        assert_eq!(node.name, draft.name);
        assert_eq!(node.params, params, "{kind:?} 改名不得丢掉行为参数");
    }
    assert_eq!(codes(&sink), vec![], "合法改名不得产生伪 ParamInvalid");
}

#[test]
fn behavior_node_parameters_rebuild_ports() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let bram = add(
        &mut e,
        NodeKind::Bram,
        "mem",
        palette::default_params(NodeKind::Bram),
    );
    let mut draft = draft_of(&e, bram);
    draft.fields = Fields::Bram {
        depth: "256".into(),
        width: "16".into(),
    };
    apply_draft(&mut e, &mut sink, bram, &draft);
    assert_eq!(
        e.project().graphs[&0].nodes[&bram].params,
        PrimitiveParams::Bram {
            depth: 256,
            width: 16
        }
    );
    {
        let graph = &e.project().graphs[&0];
        let widths: Vec<u32> = graph.nodes[&bram]
            .ports
            .iter()
            .map(|pid| graph.ports[pid].width)
            .collect();
        assert_eq!(widths, vec![1, 1, 8, 16, 8, 16]);
    }

    let dsp = add(
        &mut e,
        NodeKind::Dsp,
        "mac",
        palette::default_params(NodeKind::Dsp),
    );
    let mut draft = draft_of(&e, dsp);
    draft.fields = Fields::Dsp { width: "12".into() };
    apply_draft(&mut e, &mut sink, dsp, &draft);
    assert_eq!(
        e.project().graphs[&0].nodes[&dsp].params,
        PrimitiveParams::Dsp { width: 12 }
    );
    {
        let graph = &e.project().graphs[&0];
        let widths: Vec<u32> = graph.nodes[&dsp]
            .ports
            .iter()
            .map(|pid| graph.ports[pid].width)
            .collect();
        assert_eq!(widths, vec![12, 12, 12, 12]);
    }
    assert_eq!(codes(&sink), vec![]);
}

#[test]
fn zero_behavior_parameters_are_rejected_atomically() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    for (kind, fields) in [
        (
            NodeKind::Bram,
            Fields::Bram {
                depth: "0".into(),
                width: "8".into(),
            },
        ),
        (NodeKind::Dsp, Fields::Dsp { width: "0".into() }),
    ] {
        let name = palette::fresh_name(e.project(), 0, kind);
        let params = palette::default_params(kind);
        let id = add(&mut e, kind, &name, params.clone());
        let ports = e.project().graphs[&0].nodes[&id].ports.clone();
        let revision = e.revision();
        sink.clear();
        let mut draft = draft_of(&e, id);
        draft.fields = fields;
        apply_draft(&mut e, &mut sink, id, &draft);

        assert_eq!(e.revision(), revision, "{kind:?} 非法参数不得推进 revision");
        assert_eq!(e.project().graphs[&0].nodes[&id].params, params);
        assert_eq!(e.project().graphs[&0].nodes[&id].ports, ports);
        assert_eq!(codes(&sink), vec![DiagCode::ParamInvalid]);
    }
}

#[test]
fn invalid_params_roll_back_the_whole_draft() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Dsp,
        "mac",
        palette::default_params(NodeKind::Dsp),
    );
    let before = e.project().clone();
    let revision = e.revision();
    let pending = e.is_pending();
    let mut d = draft_of(&e, id);
    d.name = "renamed".into();
    d.fields = Fields::Dsp { width: "0".into() };
    apply_draft(&mut e, &mut sink, id, &d);

    assert_eq!(e.project(), &before, "非法参数不得留下部分改名");
    assert_eq!(e.revision(), revision);
    assert_eq!(e.is_pending(), pending);
    assert_eq!(codes(&sink), vec![DiagCode::ParamInvalid]);
}

#[test]
fn duplicate_name_rolls_back_parameter_changes() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Dsp,
        "mac",
        palette::default_params(NodeKind::Dsp),
    );
    add(&mut e, NodeKind::Not, "taken", PrimitiveParams::None);
    let before = e.project().clone();
    let revision = e.revision();
    let pending = e.is_pending();
    let mut d = draft_of(&e, id);
    d.name = "taken".into();
    d.fields = Fields::Dsp { width: "12".into() };
    apply_draft(&mut e, &mut sink, id, &d);

    assert_eq!(e.project(), &before, "冲突改名不得留下部分参数修改");
    assert_eq!(e.revision(), revision);
    assert_eq!(e.is_pending(), pending);
    assert_eq!(codes(&sink), vec![DiagCode::Other]);
}

#[test]
fn accepted_draft_is_one_undoable_command() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Dsp,
        "mac",
        palette::default_params(NodeKind::Dsp),
    );
    let before = e.project().clone();
    let revision = e.revision();
    let mut d = draft_of(&e, id);
    d.name = "multiplier".into();
    d.fields = Fields::Dsp { width: "12".into() };
    apply_draft(&mut e, &mut sink, id, &d);
    let after = e.project().clone();

    assert_eq!(codes(&sink), vec![]);
    assert_eq!(e.revision(), revision + 1, "一次草稿只能提交一个命令");
    e.editor().undo().unwrap();
    assert_eq!(e.project(), &before, "一次撤销须同时回退改名和参数");
    e.editor().redo().unwrap();
    assert_eq!(e.project(), &after, "一次重做须同时恢复改名和参数");
}

#[test]
fn fresh_names_never_collide() {
    let mut e = handle();
    let a = palette::fresh_name(e.project(), 0, NodeKind::Not);
    add(&mut e, NodeKind::Not, &a, PrimitiveParams::None);
    let b = palette::fresh_name(e.project(), 0, NodeKind::Not);
    assert_ne!(a, b);
}

// ---------- 参数同步 ----------

#[test]
fn const_edit_widens_the_output_port() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Const,
        "c",
        palette::default_params(NodeKind::Const),
    );

    let mut d = draft_of(&e, id);
    d.fields = Fields::Const {
        bits: "1010".into(),
    };
    apply_draft(&mut e, &mut sink, id, &d);

    let g = &e.project().graphs[&0];
    let pid = g.nodes[&id].ports[0];
    assert_eq!(g.ports[&pid].width, 4);
    assert_eq!(codes(&sink), vec![], "合法编辑不应产生诊断");
}

#[test]
fn lut_edit_rebuilds_the_input_pins() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Lut,
        "l",
        palette::default_params(NodeKind::Lut),
    );

    let mut d = draft_of(&e, id);
    d.fields = Fields::Lut {
        n_inputs: "3".into(),
        table: "01010101".into(),
    };
    apply_draft(&mut e, &mut sink, id, &d);

    let g = &e.project().graphs[&0];
    assert_eq!(g.nodes[&id].ports.len(), 4, "3 输入 + 1 输出");
    assert_eq!(codes(&sink), vec![]);
}

#[test]
fn dff_edit_adds_reset_and_enable_pins() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Dff,
        "f",
        palette::default_params(NodeKind::Dff),
    );

    let mut d = draft_of(&e, id);
    d.fields = Fields::Dff {
        edge: Edge::Negedge,
        reset: ResetKind::Async,
        enable: false,
        init: "0".into(),
        reset_value: "1".into(),
    };
    apply_draft(&mut e, &mut sink, id, &d);

    let g = &e.project().graphs[&0];
    let kinds: Vec<PortKind> = g.nodes[&id].ports.iter().map(|p| g.ports[p].kind).collect();
    assert!(kinds.contains(&PortKind::Reset));
    assert_eq!(codes(&sink), vec![]);
}

#[test]
fn boundary_port_kind_edit_syncs_the_model() {
    let mut p = project();
    p.graphs.insert(1, CircuitGraph::new(1, "sub"));
    p.next_graph_id = 2;
    let mut e = EditorHandle::new(p);
    let mut sink = DiagnosticSink::new();
    let id = e
        .editor()
        .add_node(
            1,
            NodeKind::Input,
            "clk",
            PrimitiveParams::Boundary {
                port_kind: PortKind::Data,
            },
        )
        .unwrap();

    let mut d = Draft::from_node(&e.project().graphs[&1].nodes[&id]);
    d.fields = Fields::Boundary {
        port_kind: PortKind::Clock,
    };
    properties::apply(&mut e, &mut sink, 1, id, &d);

    let g = &e.project().graphs[&1];
    assert_eq!(g.ports[&g.nodes[&id].ports[0]].kind, PortKind::Clock);
    assert_eq!(codes(&sink), vec![]);
}

#[test]
fn slice_and_resize_and_concat_edits_sync() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();

    let s = add(
        &mut e,
        NodeKind::Slice,
        "s",
        palette::default_params(NodeKind::Slice),
    );
    let mut d = draft_of(&e, s);
    d.fields = Fields::Slice {
        msb: "7".into(),
        lsb: "2".into(),
    };
    apply_draft(&mut e, &mut sink, s, &d);
    assert_eq!(
        e.project().graphs[&0].nodes[&s].params,
        PrimitiveParams::Slice { msb: 7, lsb: 2 }
    );

    let r = add(
        &mut e,
        NodeKind::Resize,
        "r",
        palette::default_params(NodeKind::Resize),
    );
    let mut d = draft_of(&e, r);
    d.fields = Fields::Resize {
        target_width: "8".into(),
        mode: ResizeMode::Truncate,
    };
    apply_draft(&mut e, &mut sink, r, &d);
    assert_eq!(
        e.project().graphs[&0].nodes[&r].params,
        PrimitiveParams::Resize {
            target_width: 8,
            mode: ResizeMode::Truncate
        }
    );

    let c = add(
        &mut e,
        NodeKind::Concat,
        "c",
        palette::default_params(NodeKind::Concat),
    );
    let mut d = draft_of(&e, c);
    d.fields = Fields::Concat {
        widths: "2,3,1".into(),
    };
    apply_draft(&mut e, &mut sink, c, &d);
    let g = &e.project().graphs[&0];
    let out = g.nodes[&c]
        .ports
        .iter()
        .map(|p| &g.ports[p])
        .find(|p| p.width == 6);
    assert!(out.is_some(), "Concat 输出位宽应为 2+3+1=6");
    assert_eq!(codes(&sink), vec![]);
}

#[test]
fn rename_via_the_panel_persists() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(&mut e, NodeKind::Not, "n0", PrimitiveParams::None);
    let mut d = draft_of(&e, id);
    d.name = "inverter".into();
    apply_draft(&mut e, &mut sink, id, &d);
    assert_eq!(e.project().graphs[&0].nodes[&id].name, "inverter");
}

// ---------- 五类诊断分派 ----------

#[test]
fn lut_table_with_x_dispatches_lut_x_table_unsupported() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Lut,
        "l",
        palette::default_params(NodeKind::Lut),
    );
    let mut d = draft_of(&e, id);
    d.fields = Fields::Lut {
        n_inputs: "2".into(),
        table: "01x0".into(),
    };
    apply_draft(&mut e, &mut sink, id, &d);
    assert!(
        codes(&sink).contains(&DiagCode::LutXTableUnsupported),
        "{:?}",
        codes(&sink)
    );
}

#[test]
fn dff_reset_value_without_reset_dispatches_dff_params_invalid() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Dff,
        "f",
        palette::default_params(NodeKind::Dff),
    );
    let mut d = draft_of(&e, id);
    d.fields = Fields::Dff {
        edge: Edge::Posedge,
        reset: ResetKind::None,
        enable: false,
        init: "0".into(),
        reset_value: "1".into(),
    };
    apply_draft(&mut e, &mut sink, id, &d);
    assert!(
        codes(&sink).contains(&DiagCode::DffParamsInvalid),
        "{:?}",
        codes(&sink)
    );
}

#[test]
fn dff_reset_value_width_mismatch_dispatches_dff_params_invalid() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Dff,
        "f",
        palette::default_params(NodeKind::Dff),
    );
    // 数据位宽由 init 派生，故只有 reset_value 能与数据位宽脱钩。
    let mut d = draft_of(&e, id);
    d.fields = Fields::Dff {
        edge: Edge::Posedge,
        reset: ResetKind::Sync,
        enable: false,
        init: "0000".into(),
        reset_value: "1".into(),
    };
    apply_draft(&mut e, &mut sink, id, &d);
    assert!(
        codes(&sink).contains(&DiagCode::DffParamsInvalid),
        "{:?}",
        codes(&sink)
    );
    assert_eq!(
        e.project().graphs[&0].nodes[&id].params,
        palette::default_params(NodeKind::Dff),
        "被拒绝的编辑不得改动模型"
    );
}

#[test]
fn dff_reset_value_equal_to_init_is_normalized_not_rejected() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Dff,
        "f",
        palette::default_params(NodeKind::Dff),
    );
    let mut d = draft_of(&e, id);
    d.fields = Fields::Dff {
        edge: Edge::Posedge,
        reset: ResetKind::Async,
        enable: false,
        init: "0".into(),
        reset_value: "0".into(),
    };
    apply_draft(&mut e, &mut sink, id, &d);
    assert!(codes(&sink).is_empty(), "{:?}", codes(&sink));
    let PrimitiveParams::Dff { reset_value, .. } = &e.project().graphs[&0].nodes[&id].params else {
        panic!("DFF 参数被改成了别的变体");
    };
    assert_eq!(*reset_value, None, "reset_value == init 必须归一为 None");
}

#[test]
fn widening_a_wired_const_dispatches_width_mismatch() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let c = add(
        &mut e,
        NodeKind::Const,
        "c",
        palette::default_params(NodeKind::Const),
    );
    let n = add(&mut e, NodeKind::Not, "n", PrimitiveParams::None);
    {
        let g = &e.project().graphs[&0];
        let from = (c, g.nodes[&c].ports[0]);
        let to = (n, g.nodes[&n].ports[0]);
        e.editor().connect(0, from, to).unwrap();
    }
    sink.clear();

    let mut d = draft_of(&e, c);
    d.fields = Fields::Const {
        bits: "1010".into(),
    };
    apply_draft(&mut e, &mut sink, c, &d);
    assert!(
        codes(&sink).contains(&DiagCode::WidthMismatch),
        "{:?}",
        codes(&sink)
    );
}

#[test]
fn root_boundary_non_data_dispatches_param_invalid() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Input,
        "d",
        PrimitiveParams::Boundary {
            port_kind: PortKind::Data,
        },
    );
    let mut d = draft_of(&e, id);
    d.fields = Fields::Boundary {
        port_kind: PortKind::Clock,
    };
    apply_draft(&mut e, &mut sink, id, &d);
    assert!(
        codes(&sink).contains(&DiagCode::ParamInvalid),
        "{:?}",
        codes(&sink)
    );
    assert_eq!(
        e.project().graphs[&0].nodes[&id].params,
        PrimitiveParams::Boundary {
            port_kind: PortKind::Data
        },
        "被拒绝的编辑不得改动模型"
    );
}

#[test]
fn unparseable_number_dispatches_param_invalid() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Slice,
        "s",
        palette::default_params(NodeKind::Slice),
    );
    let mut d = draft_of(&e, id);
    d.fields = Fields::Slice {
        msb: "abc".into(),
        lsb: "0".into(),
    };
    apply_draft(&mut e, &mut sink, id, &d);
    assert_eq!(codes(&sink), vec![DiagCode::ParamInvalid]);
}

#[test]
fn malformed_bit_string_dispatches_param_invalid() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Const,
        "c",
        palette::default_params(NodeKind::Const),
    );
    let mut d = draft_of(&e, id);
    d.fields = Fields::Const { bits: "12q".into() };
    apply_draft(&mut e, &mut sink, id, &d);
    assert_eq!(codes(&sink), vec![DiagCode::ParamInvalid]);
}

#[test]
fn lut_table_length_mismatch_dispatches_param_invalid() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Lut,
        "l",
        palette::default_params(NodeKind::Lut),
    );
    let mut d = draft_of(&e, id);
    d.fields = Fields::Lut {
        n_inputs: "3".into(),
        table: "0101".into(),
    };
    apply_draft(&mut e, &mut sink, id, &d);
    assert_eq!(codes(&sink), vec![DiagCode::ParamInvalid]);
}

// ---------- 位串往返 ----------

#[test]
fn bit_strings_round_trip_msb_first() {
    let v = properties::parse_bits("1x0z").unwrap();
    assert_eq!(v.width, 4);
    assert_eq!(v.bits[0], Logic4::Z, "bits[0] 是 LSB");
    assert_eq!(v.bits[3], Logic4::One);
    assert_eq!(properties::format_bits(&v), "1x0z");
    assert_eq!(
        properties::format_bits(&LogicVec::filled(3, Logic4::One)),
        "111"
    );
}

#[test]
fn draft_round_trips_every_param_variant() {
    let mut e = handle();
    let kinds = [
        NodeKind::Const,
        NodeKind::Lut,
        NodeKind::Dff,
        NodeKind::Input,
        NodeKind::Slice,
        NodeKind::Concat,
        NodeKind::Resize,
        NodeKind::Bram,
        NodeKind::Dsp,
        NodeKind::Not,
    ];
    for (i, k) in kinds.into_iter().enumerate() {
        let id = add(&mut e, k, &format!("n{i}"), palette::default_params(k));
        let before = e.project().graphs[&0].nodes[&id].params.clone();
        let d = draft_of(&e, id);
        assert_eq!(d.to_params().unwrap(), before, "{k:?} 草稿往返不等价");
    }
}

#[test]
fn summary_is_non_empty_for_parameterised_kinds() {
    for k in [
        NodeKind::Const,
        NodeKind::Lut,
        NodeKind::Dff,
        NodeKind::Slice,
        NodeKind::Concat,
        NodeKind::Resize,
    ] {
        let s = properties::summary(k, &palette::default_params(k));
        assert!(!s.is_empty(), "{k:?} 摘要为空");
    }
    let sub = NodeKind::Submodule(SubmoduleRef { graph: 7 });
    assert_eq!(properties::summary(sub, &PrimitiveParams::None), "graph 7");
}

#[test]
fn editing_a_submodule_instance_keeps_its_reference() {
    let mut p = project();
    p.graphs.insert(1, CircuitGraph::new(1, "sub"));
    p.next_graph_id = 2;
    let mut e = EditorHandle::new(p);
    let mut sink = DiagnosticSink::new();
    let id = e
        .editor()
        .add_node(
            0,
            NodeKind::Submodule(SubmoduleRef { graph: 1 }),
            "u0",
            PrimitiveParams::None,
        )
        .unwrap();
    let mut d = Draft::from_node(&e.project().graphs[&0].nodes[&id]);
    d.name = "u1".into();
    properties::apply(&mut e, &mut sink, 0, id, &d);
    assert_eq!(
        e.project().graphs[&0].nodes[&id].kind,
        NodeKind::Submodule(SubmoduleRef { graph: 1 })
    );
    assert_eq!(e.project().graphs[&0].nodes[&id].name, "u1");
}

#[test]
fn rejected_edit_leaves_the_revision_untouched() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Input,
        "d",
        PrimitiveParams::Boundary {
            port_kind: PortKind::Data,
        },
    );
    let rev = e.revision();
    let pending = e.is_pending();
    let mut d = draft_of(&e, id);
    d.fields = Fields::Boundary {
        port_kind: PortKind::Reset,
    };
    apply_draft(&mut e, &mut sink, id, &d);
    assert_eq!(e.revision(), rev, "含 Error 的编辑不得推进 revision");
    assert_eq!(e.is_pending(), pending, "被拒绝的编辑不得改变待应用状态");
}

#[test]
fn accepted_edit_advances_the_revision() {
    let mut e = handle();
    let mut sink = DiagnosticSink::new();
    let id = add(
        &mut e,
        NodeKind::Const,
        "c",
        palette::default_params(NodeKind::Const),
    );
    let rev = e.revision();
    let mut d = draft_of(&e, id);
    d.fields = Fields::Const { bits: "11".into() };
    apply_draft(&mut e, &mut sink, id, &d);
    assert!(e.revision() > rev);
    assert!(e.is_pending());
}

#[test]
fn graph_id_zero_is_the_root_in_every_fixture() {
    let e = handle();
    assert_eq!(e.project().root, 0 as GraphId);
}
