//! T0-15 编辑 API 校验集成：三类拒绝各有单测（设计 §6.2.1 / §6.2.2，FR-CG-15）。

use verilite_core::{
    ClockStimulus, CommandHistory, DiagCode, Diagnostic, EditError, GraphEditor, InstancePath,
    NodeKind, PortKind, PrimitiveParams, Project, Severity,
};

struct Harness {
    project: Project,
    history: CommandHistory,
    revision: u64,
    diagnostics: Vec<Diagnostic>,
}

impl Harness {
    fn new() -> Self {
        let mut project = Project::default();
        project
            .graphs
            .insert(0, verilite_core::CircuitGraph::new(0, "top"));
        project.root = 0;
        project.next_graph_id = 1;
        Self {
            project,
            history: CommandHistory::new(100),
            revision: 0,
            diagnostics: Vec::new(),
        }
    }

    fn editor(&mut self) -> GraphEditor<'_> {
        GraphEditor::new(
            &mut self.project,
            &mut self.history,
            &mut self.revision,
            &mut self.diagnostics,
        )
    }
}

fn boundary(kind: PortKind) -> PrimitiveParams {
    PrimitiveParams::Boundary { port_kind: kind }
}

fn rejected_code(err: EditError) -> DiagCode {
    match err {
        EditError::Diagnostic(d) => {
            assert_eq!(d.severity, Severity::Error);
            d.code
        }
        other => panic!("expected EditError::Diagnostic, got {other:?}"),
    }
}

#[test]
fn subgraph_rejects_clock_reset_enable_sources() {
    let mut h = Harness::new();
    let sub = h.editor().create_subgraph("child").unwrap();
    for kind in [NodeKind::Clock, NodeKind::Reset, NodeKind::Enable] {
        let before = h.project.clone();
        let rev = h.revision;
        let err = h
            .editor()
            .add_node(sub, kind, "src", PrimitiveParams::None)
            .unwrap_err();
        assert_eq!(rejected_code(err), DiagCode::SourceNodeNotRoot, "{kind:?}");
        assert_eq!(h.project, before, "{kind:?} rolled back");
        assert_eq!(h.revision, rev, "{kind:?} did not bump revision");
    }
    assert!(h.project.graphs[&sub].nodes.is_empty());
}

#[test]
fn root_accepts_the_same_three_source_kinds() {
    let mut h = Harness::new();
    for (kind, name) in [
        (NodeKind::Clock, "clk"),
        (NodeKind::Reset, "rst"),
        (NodeKind::Enable, "en"),
    ] {
        h.editor()
            .add_node(0, kind, name, PrimitiveParams::None)
            .unwrap();
    }
    assert_eq!(h.project.graphs[&0].nodes.len(), 3);
    assert_eq!(h.revision, 3);
}

#[test]
fn root_rejects_a_second_primary_clock() {
    let mut h = Harness::new();
    {
        let mut e = h.editor();
        e.add_node(0, NodeKind::Clock, "a", PrimitiveParams::None)
            .unwrap();
        e.add_node(0, NodeKind::Clock, "b", PrimitiveParams::None)
            .unwrap();
        e.set_clock(
            InstancePath::root("a"),
            ClockStimulus {
                period_cycles: 1,
                primary: true,
                running: true,
            },
        )
        .unwrap();
    }
    let before = h.project.clone();
    let rev = h.revision;
    let err = h
        .editor()
        .set_clock(
            InstancePath::root("b"),
            ClockStimulus {
                period_cycles: 2,
                primary: true,
                running: true,
            },
        )
        .unwrap_err();
    assert_eq!(rejected_code(err), DiagCode::PrimaryClockConflict);
    assert_eq!(h.project, before);
    assert_eq!(h.revision, rev);

    h.editor()
        .set_clock(
            InstancePath::root("b"),
            ClockStimulus {
                period_cycles: 2,
                primary: false,
                running: true,
            },
        )
        .unwrap();
    assert_eq!(h.revision, rev + 1);
}

#[test]
fn root_boundary_rejects_non_data_port_kind() {
    let mut h = Harness::new();
    for node_kind in [NodeKind::Input, NodeKind::Output] {
        for port_kind in [PortKind::Clock, PortKind::Reset, PortKind::Enable] {
            let before = h.project.clone();
            let err = h
                .editor()
                .add_node(0, node_kind, "port", boundary(port_kind))
                .unwrap_err();
            assert_eq!(
                rejected_code(err),
                DiagCode::ParamInvalid,
                "{node_kind:?}/{port_kind:?}"
            );
            assert_eq!(h.project, before);
        }
    }
    assert!(h.project.graphs[&0].nodes.is_empty());
}

#[test]
fn root_boundary_rejects_reserved_names() {
    let mut h = Harness::new();
    for name in [
        "clk", "clock", "rst", "reset", "nrst", "resetn", "en", "enable", "ce", "clk_1", "rst_2",
        "en_3",
    ] {
        let before = h.project.clone();
        let err = h
            .editor()
            .add_node(0, NodeKind::Input, name, boundary(PortKind::Data))
            .unwrap_err();
        assert_eq!(rejected_code(err), DiagCode::ParamInvalid, "{name}");
        assert_eq!(h.project, before);
    }
    h.editor()
        .add_node(0, NodeKind::Input, "data_in", boundary(PortKind::Data))
        .unwrap();
    assert_eq!(h.project.graphs[&0].nodes.len(), 1);
}

#[test]
fn subgraph_boundary_may_be_non_data_and_reserved_named() {
    let mut h = Harness::new();
    let sub = h.editor().create_subgraph("child").unwrap();
    for (kind, name) in [
        (NodeKind::Input, "clk"),
        (NodeKind::Output, "rst"),
        (NodeKind::Input, "en"),
    ] {
        let port_kind = match name {
            "clk" => PortKind::Clock,
            "rst" => PortKind::Reset,
            _ => PortKind::Enable,
        };
        h.editor()
            .add_node(sub, kind, name, boundary(port_kind))
            .unwrap();
    }
    assert_eq!(h.project.graphs[&sub].nodes.len(), 3);
}

#[test]
fn every_rejection_is_staged_for_the_diagnostic_sink() {
    let mut h = Harness::new();
    let sub = h.editor().create_subgraph("child").unwrap();
    assert!(h
        .editor()
        .add_node(sub, NodeKind::Clock, "c", PrimitiveParams::None)
        .is_err());
    assert!(h
        .editor()
        .add_node(0, NodeKind::Input, "clk", boundary(PortKind::Data))
        .is_err());
    assert!(h
        .editor()
        .add_node(0, NodeKind::Output, "q", boundary(PortKind::Clock))
        .is_err());

    let staged: Vec<DiagCode> = h.diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(
        staged,
        [
            DiagCode::SourceNodeNotRoot,
            DiagCode::ParamInvalid,
            DiagCode::ParamInvalid
        ]
    );
    assert!(h.diagnostics.iter().all(|d| d.severity == Severity::Error));
}
