//! 不变量校验（设计 §6.2.2）。`check_all` 不判定成败；`check` 是其 Error 过滤包装。

use std::collections::HashMap;

use crate::diag::{DiagCode, Diagnostic, Severity};
use crate::editor::Change;
use crate::graph::{
    CircuitGraph, Direction, GraphId, Node, NodeId, NodeKind, Port, PortId, PortKind,
    PrimitiveParams, Wire, WireId,
};
use crate::naming;
use crate::project::Project;
use crate::stimulus::InstancePath;

pub fn check_all(project: &Project) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut ids: Vec<GraphId> = project.graphs.keys().copied().collect();
    ids.sort_unstable();
    for id in ids {
        check_graph(project, id, &project.graphs[&id], &mut out);
    }
    check_project(project, &mut out);
    out
}

pub fn check(project: &Project) -> Result<(), Vec<Diagnostic>> {
    let all = check_all(project);
    if all.iter().any(|d| d.severity == Severity::Error) {
        Err(all)
    } else {
        Ok(())
    }
}

pub fn check_incremental_all(project: &Project, change: &Change) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let (graphs, project_level) = incremental_scope(project, change);
    for id in graphs {
        if let Some(g) = project.graphs.get(&id) {
            check_graph(project, id, g, &mut out);
        }
    }
    if let Change::SubgraphDeleted { graph } = change {
        let mut refs: Vec<String> = Vec::new();
        let mut gids: Vec<GraphId> = project.graphs.keys().copied().collect();
        gids.sort_unstable();
        for gid in gids {
            for (nid, node) in sorted_nodes(&project.graphs[&gid]) {
                if matches!(node.kind, NodeKind::Submodule(r) if r.graph == *graph) {
                    refs.push(format!(
                        "{}:{nid}({})",
                        project.graphs[&gid].name, node.name
                    ));
                }
            }
        }
        if !refs.is_empty() {
            out.push(Diagnostic::error(
                DiagCode::SubgraphReferenced,
                format!("graph {graph} is still referenced by {}", refs.join(", ")),
            ));
        }
    }
    if project_level {
        check_project(project, &mut out);
    }
    out
}

pub fn check_incremental(project: &Project, change: &Change) -> Result<(), Diagnostic> {
    match check_incremental_all(project, change)
        .into_iter()
        .find(|d| d.severity == Severity::Error)
    {
        Some(d) => Err(d),
        None => Ok(()),
    }
}

fn incremental_scope(project: &Project, change: &Change) -> (Vec<GraphId>, bool) {
    let mut graphs: Vec<GraphId> = Vec::new();
    let project_level = match change {
        Change::NodeMoved { .. } => false,
        Change::NodeAdded { graph, .. }
        | Change::ParamsSet { graph, .. }
        | Change::WireAdded { graph, .. }
        | Change::WireRemoved { graph, .. }
        | Change::SubgraphCreated { graph } => {
            graphs.push(*graph);
            matches!(change, Change::SubgraphCreated { .. })
        }
        Change::NodeRemoved { graph, .. } | Change::NodeRenamed { graph, .. } => {
            graphs.push(*graph);
            graphs.extend(instantiating_graphs(project, *graph));
            true
        }
        Change::SubmoduleInstantiated { parent, .. } => {
            graphs.push(*parent);
            false
        }
        Change::Encapsulated { parent, child } => {
            graphs.push(*parent);
            graphs.push(*child);
            true
        }
        Change::SubgraphDeleted { .. } | Change::StimulusSet { .. } => true,
    };
    graphs.sort_unstable();
    graphs.dedup();
    (graphs, project_level)
}

fn instantiating_graphs(project: &Project, child: GraphId) -> Vec<GraphId> {
    let mut out: Vec<GraphId> = project
        .graphs
        .iter()
        .filter(|(_, g)| {
            g.nodes
                .values()
                .any(|n| matches!(n.kind, NodeKind::Submodule(r) if r.graph == child))
        })
        .map(|(id, _)| *id)
        .collect();
    out.sort_unstable();
    out
}

pub fn check_root_boundary(
    project: &Project,
    graph: GraphId,
    node: &Node,
) -> Result<(), Diagnostic> {
    if !matches!(node.kind, NodeKind::Input | NodeKind::Output) {
        return Ok(());
    }
    let port_kind = match &node.params {
        PrimitiveParams::Boundary { port_kind } => *port_kind,
        _ => {
            return Err(Diagnostic::error(
                DiagCode::ParamInvalid,
                format!("boundary node `{}` must carry Boundary params", node.name),
            ))
        }
    };
    if !naming::is_legal_identifier(&node.name) {
        return Err(Diagnostic::error(
            DiagCode::ParamInvalid,
            format!(
                "boundary name `{}` is not a legal Verilog identifier",
                node.name
            ),
        ));
    }
    if graph == project.root {
        if port_kind != PortKind::Data {
            return Err(Diagnostic::error(
                DiagCode::ParamInvalid,
                format!(
                    "root boundary `{}` must be Data, got {port_kind:?}",
                    node.name
                ),
            ));
        }
        if naming::is_reserved(&node.name) {
            return Err(Diagnostic::error(
                DiagCode::ParamInvalid,
                format!("root boundary `{}` uses a reserved name", node.name),
            ));
        }
    }
    Ok(())
}

pub fn check_submodule_port(
    project: &Project,
    parent: GraphId,
    node: &Node,
) -> Result<(), Diagnostic> {
    let sub_id = match node.kind {
        NodeKind::Submodule(r) => r.graph,
        _ => return Ok(()),
    };
    let invalid = |msg: String| Diagnostic::error(DiagCode::ParamInvalid, msg);
    let sub = project.graphs.get(&sub_id).ok_or_else(|| {
        invalid(format!(
            "submodule `{}` references unknown graph {sub_id}",
            node.name
        ))
    })?;
    let parent_graph = project.graphs.get(&parent).ok_or_else(|| {
        invalid(format!(
            "submodule `{}` sits in unknown graph {parent}",
            node.name
        ))
    })?;

    let mut boundaries: Vec<(NodeId, &Node)> = sub
        .nodes
        .iter()
        .filter(|(_, n)| matches!(n.kind, NodeKind::Input | NodeKind::Output))
        .map(|(id, n)| (*id, n))
        .collect();
    boundaries.sort_by_key(|(id, _)| *id);

    let mut ports: Vec<(PortId, &Port)> = node
        .ports
        .iter()
        .filter_map(|p| parent_graph.ports.get(p).map(|pt| (*p, pt)))
        .collect();
    ports.sort_by_key(|(id, _)| *id);

    if boundaries.len() != ports.len() {
        return Err(invalid(format!(
            "submodule `{}` has {} port(s) but graph `{}` has {} boundary node(s)",
            node.name,
            ports.len(),
            sub.name,
            boundaries.len()
        )));
    }
    for ((bid, b), (_, p)) in boundaries.iter().zip(&ports) {
        let want_dir = if b.kind == NodeKind::Input {
            Direction::In
        } else {
            Direction::Out
        };
        let want_kind = match &b.params {
            PrimitiveParams::Boundary { port_kind } => *port_kind,
            _ => {
                return Err(invalid(format!(
                    "subgraph boundary `{}` must carry Boundary params",
                    b.name
                )))
            }
        };
        let bport = sub
            .ports
            .values()
            .find(|pt| pt.node == *bid)
            .ok_or_else(|| invalid(format!("subgraph boundary `{}` has no port", b.name)))?;
        if p.name != b.name
            || p.direction != want_dir
            || p.kind != want_kind
            || p.width != bport.width
        {
            return Err(invalid(format!(
                "submodule `{}` port `{}` does not match subgraph boundary `{}`",
                node.name, p.name, b.name
            )));
        }
    }
    Ok(())
}

fn sorted_nodes(g: &CircuitGraph) -> Vec<(NodeId, &Node)> {
    let mut v: Vec<(NodeId, &Node)> = g.nodes.iter().map(|(id, n)| (*id, n)).collect();
    v.sort_by_key(|(id, _)| *id);
    v
}

fn check_graph(project: &Project, id: GraphId, g: &CircuitGraph, out: &mut Vec<Diagnostic>) {
    let is_root = id == project.root;
    let nodes = sorted_nodes(g);

    let mut seen: HashMap<&str, NodeId> = HashMap::new();
    for (nid, node) in &nodes {
        if !is_root
            && matches!(
                node.kind,
                NodeKind::Clock | NodeKind::Reset | NodeKind::Enable
            )
        {
            out.push(Diagnostic::error(
                DiagCode::SourceNodeNotRoot,
                format!(
                    "source node `{}` is only allowed in the root graph",
                    node.name
                ),
            ));
        }
        if let Some(prev) = seen.insert(node.name.as_str(), *nid) {
            out.push(Diagnostic::error(
                DiagCode::Other,
                format!(
                    "duplicate node name `{}` in graph `{}` (nodes {prev} and {nid})",
                    node.name, g.name
                ),
            ));
        }
        if let Err(d) = check_root_boundary(project, id, node) {
            out.push(d);
        }
        if let Err(d) = check_submodule_port(project, id, node) {
            out.push(d);
        }
        check_params(g, *nid, node, out);
    }

    for (label, next, max) in [
        (
            "next_node_id",
            g.next_node_id,
            g.nodes.keys().max().copied(),
        ),
        (
            "next_wire_id",
            g.next_wire_id,
            g.wires.keys().max().copied(),
        ),
        (
            "next_port_id",
            g.next_port_id,
            g.ports.keys().max().copied(),
        ),
    ] {
        if let Some(max) = max {
            if max >= next {
                out.push(Diagnostic::error(
                    DiagCode::Other,
                    format!(
                        "graph `{}` {label} = {next} does not exceed existing id {max}",
                        g.name
                    ),
                ));
            }
        }
    }

    let mut wids: Vec<WireId> = g.wires.keys().copied().collect();
    wids.sort_unstable();
    for wid in wids {
        let w = &g.wires[&wid];
        check_wire(g, wid, w, out);
    }
    for (nid, pid) in multi_driven_ports(g) {
        out.push(Diagnostic::warning(
            DiagCode::MultiDriver,
            format!("port {pid} of node {nid} has multiple drivers"),
        ));
    }
}

/// 多驱动目的端口集合，按 `(NodeId, PortId)` 升序（§7.5 编辑期口径的唯一判定处）。
///
/// 判据是**按目的端口数连线**，不看方向也不看端口是否存在：`check_wire` 已经把畸形端点
/// 报成 Error，这里只回答「这一头接了几根」。画布的冲突端口高亮与 `check_graph` 的
/// `MultiDriver` Warning 共用这一份，否则「面板报了警告而画布不高亮」这种漂移只能靠人
/// 记住两边规则一样。
pub fn multi_driven_ports(g: &CircuitGraph) -> Vec<(NodeId, PortId)> {
    let mut driven: HashMap<(NodeId, PortId), u32> = HashMap::new();
    for w in g.wires.values() {
        *driven.entry(w.to).or_default() += 1;
    }
    let mut multi: Vec<(NodeId, PortId)> = driven
        .into_iter()
        .filter(|(_, n)| *n > 1)
        .map(|(k, _)| k)
        .collect();
    multi.sort_unstable();
    multi
}

fn check_wire(g: &CircuitGraph, wid: WireId, w: &Wire, out: &mut Vec<Diagnostic>) {
    let mut ends: [Option<(PortKind, Option<NodeKind>)>; 2] = [None, None];
    for (slot, ((nid, pid), want_dir)) in [(w.from, Direction::Out), (w.to, Direction::In)]
        .into_iter()
        .enumerate()
    {
        let Some(p) = g.ports.get(&pid) else {
            out.push(Diagnostic::error(
                DiagCode::WidthMismatch,
                format!("wire {wid} references unknown port {pid}"),
            ));
            continue;
        };
        if p.node != nid {
            out.push(Diagnostic::error(
                DiagCode::WidthMismatch,
                format!(
                    "wire {wid} endpoint node {nid} does not own port `{}`",
                    p.name
                ),
            ));
        }
        if p.width != w.width {
            out.push(Diagnostic::error(
                DiagCode::WidthMismatch,
                format!(
                    "wire {wid} width {} does not match port `{}` width {}",
                    w.width, p.name, p.width
                ),
            ));
        }
        if p.direction != want_dir {
            out.push(Diagnostic::error(
                DiagCode::ParamInvalid,
                format!("wire {wid} endpoint `{}` must be {want_dir:?}", p.name),
            ));
        }
        ends[slot] = Some((p.kind, g.nodes.get(&nid).map(|n| n.kind)));
    }
    if let (Some((src, _)), Some((dst, dst_node))) = (ends[0], ends[1]) {
        if !port_kind_compatible(src, dst, dst_node) {
            out.push(Diagnostic::error(
                DiagCode::ParamInvalid,
                format!("wire {wid} connects {src:?} to {dst:?}, which the compatibility matrix forbids"),
            ));
        }
    }
}

/// 需求 §7.5.2 兼容矩阵；非 Data 源接入 Data 目标仅限「仅观察」（Output / Submodule）。
fn port_kind_compatible(src: PortKind, dst: PortKind, dst_node: Option<NodeKind>) -> bool {
    match (src, dst) {
        (PortKind::Data, PortKind::Data)
        | (PortKind::Clock, PortKind::Clock)
        | (PortKind::Reset, PortKind::Reset)
        | (PortKind::Enable, PortKind::Enable) => true,
        (PortKind::Clock, PortKind::Data)
        | (PortKind::Reset, PortKind::Data)
        | (PortKind::Enable, PortKind::Data) => {
            matches!(
                dst_node,
                Some(NodeKind::Output) | Some(NodeKind::Submodule(_))
            )
        }
        _ => false,
    }
}

fn data_width(g: &CircuitGraph, node: &Node) -> Option<u32> {
    let ports: Vec<&Port> = node.ports.iter().filter_map(|p| g.ports.get(p)).collect();
    ports
        .iter()
        .find(|p| p.direction == Direction::In && p.kind == PortKind::Data)
        .or_else(|| ports.iter().find(|p| p.kind == PortKind::Data))
        .map(|p| p.width)
}

fn check_behavior_ports(g: &CircuitGraph, nid: NodeId, node: &Node, out: &mut Vec<Diagnostic>) {
    let expected = crate::editor::port_specs(&HashMap::new(), node.kind, &node.params);
    let valid = node.ports.len() == expected.len()
        && node.ports.iter().zip(&expected).all(|(port_id, spec)| {
            g.ports.get(port_id).is_some_and(|port| {
                port.node == nid
                    && port.name == spec.name
                    && port.direction == spec.direction
                    && port.width == spec.width
                    && port.kind == spec.kind
            })
        });
    if !valid {
        out.push(Diagnostic::error(
            DiagCode::ParamInvalid,
            format!(
                "{:?} `{}` ports do not match its behavioral contract",
                node.kind, node.name
            ),
        ));
    }
}

fn check_params(g: &CircuitGraph, nid: NodeId, node: &Node, out: &mut Vec<Diagnostic>) {
    if matches!(node.kind, NodeKind::Bram | NodeKind::Dsp)
        && !matches!(
            (node.kind, &node.params),
            (NodeKind::Bram, PrimitiveParams::Bram { .. })
                | (NodeKind::Dsp, PrimitiveParams::Dsp { .. })
        )
    {
        out.push(Diagnostic::error(
            DiagCode::ParamInvalid,
            format!(
                "{:?} `{}` requires matching behavioral params",
                node.kind, node.name
            ),
        ));
        check_behavior_ports(g, nid, node, out);
    }
    match &node.params {
        PrimitiveParams::Lut { table, .. } => {
            if table.contains(&crate::logic::Logic4::X) {
                out.push(Diagnostic::error(
                    DiagCode::LutXTableUnsupported,
                    format!("LUT `{}` truth table contains X", node.name),
                ));
            }
        }
        PrimitiveParams::Dff {
            reset,
            enable,
            init,
            reset_value,
            ..
        } => {
            let mut bad =
                |msg: String| out.push(Diagnostic::error(DiagCode::DffParamsInvalid, msg));
            if *reset == crate::graph::ResetKind::None && reset_value.is_some() {
                bad(format!(
                    "DFF `{}` has reset_value but reset is None",
                    node.name
                ));
            }
            if reset_value.as_ref() == Some(init) {
                bad(format!(
                    "DFF `{}` reset_value equals init and must be normalized to None",
                    node.name
                ));
            }
            if let Some(w) = data_width(g, node) {
                if init.width != w {
                    bad(format!(
                        "DFF `{}` init width {} != data width {w}",
                        node.name, init.width
                    ));
                }
                if let Some(rv) = reset_value {
                    if rv.width != w {
                        bad(format!(
                            "DFF `{}` reset_value width {} != data width {w}",
                            node.name, rv.width
                        ));
                    }
                }
            }
            // 图内可判定的子集：使能端口必须存在且有驱动。跨层级 Enable 源追踪在阶段 1a 补齐。
            if *enable {
                let driven = node
                    .ports
                    .iter()
                    .filter_map(|pid| g.ports.get(pid).map(|p| (*pid, p)))
                    .filter(|(_, p)| p.direction == Direction::In && p.kind == PortKind::Enable)
                    .any(|(pid, _)| g.wires.values().any(|w| w.to == (nid, pid)));
                if !driven {
                    out.push(Diagnostic::error(
                        DiagCode::ParamInvalid,
                        format!(
                            "DFF `{}` has enable=true but no driven Enable port",
                            node.name
                        ),
                    ));
                }
            }
        }
        PrimitiveParams::Bram { depth, width } if node.kind == NodeKind::Bram => {
            if *depth == 0 || *width == 0 {
                out.push(Diagnostic::error(
                    DiagCode::ParamInvalid,
                    format!("Bram `{}` depth and width must be nonzero", node.name),
                ));
            }
            check_behavior_ports(g, nid, node, out);
        }
        PrimitiveParams::Dsp { width } if node.kind == NodeKind::Dsp => {
            if *width == 0 {
                out.push(Diagnostic::error(
                    DiagCode::ParamInvalid,
                    format!("Dsp `{}` width must be nonzero", node.name),
                ));
            }
            check_behavior_ports(g, nid, node, out);
        }
        PrimitiveParams::None
        | PrimitiveParams::Const(_)
        | PrimitiveParams::Boundary { .. }
        | PrimitiveParams::Slice { .. }
        | PrimitiveParams::Concat { .. }
        | PrimitiveParams::Resize { .. }
        | PrimitiveParams::Bram { .. }
        | PrimitiveParams::Dsp { .. } => {}
    }
}

fn check_project(project: &Project, out: &mut Vec<Diagnostic>) {
    let mut ids: Vec<GraphId> = project.graphs.keys().copied().collect();
    ids.sort_unstable();

    let mut names: HashMap<&str, GraphId> = HashMap::new();
    for id in &ids {
        let g = &project.graphs[id];
        if let Some(prev) = names.insert(g.name.as_str(), *id) {
            out.push(Diagnostic::error(
                DiagCode::Other,
                format!("duplicate graph name `{}` (graphs {prev} and {id})", g.name),
            ));
        }
    }
    if let Some(max) = ids.last() {
        if *max >= project.next_graph_id {
            out.push(Diagnostic::error(
                DiagCode::Other,
                format!(
                    "next_graph_id = {} does not exceed existing id {max}",
                    project.next_graph_id
                ),
            ));
        }
    }

    let primary = project
        .stimulus
        .clock
        .values()
        .filter(|c| c.primary)
        .count();
    if primary > 1 {
        out.push(Diagnostic::error(
            DiagCode::PrimaryClockConflict,
            format!("root graph has {primary} primary clocks, at most one is allowed"),
        ));
    }

    let s = &project.stimulus;
    let mut keys: Vec<&InstancePath> = s
        .clock
        .keys()
        .chain(s.reset.keys())
        .chain(s.enable.keys())
        .chain(s.inputs.keys())
        .collect();
    keys.sort_by_key(|p| p.to_string());
    keys.dedup();

    let mut owners: HashMap<&InstancePath, u32> = HashMap::new();
    for p in &keys {
        let n = u32::from(s.clock.contains_key(*p))
            + u32::from(s.reset.contains_key(*p))
            + u32::from(s.enable.contains_key(*p))
            + u32::from(s.inputs.contains_key(*p));
        owners.insert(*p, n);
    }

    for p in &keys {
        if p.0.is_empty() || p.0.iter().any(|c| c.is_empty() || c.contains(['[', ']'])) {
            out.push(
                Diagnostic::error(
                    DiagCode::ParamInvalid,
                    format!("instance path {p} is empty or contains a forbidden character"),
                )
                .at((*p).clone()),
            );
        }
        if owners[p] > 1 {
            out.push(
                Diagnostic::error(
                    DiagCode::ParamInvalid,
                    format!("instance path {p} is used by more than one stimulus kind"),
                )
                .at((*p).clone()),
            );
        }
        if project.resolve_path(p).is_none() {
            out.push(
                Diagnostic::info(
                    DiagCode::StimulusKeyOrphaned,
                    format!("stimulus key {p} has no matching instance"),
                )
                .at((*p).clone()),
            );
        }
    }

    for k in &s.removed_instance_keys {
        if project.resolve_path(&k.path).is_none() {
            out.push(
                Diagnostic::info(
                    DiagCode::StimulusKeyOrphaned,
                    format!(
                        "removed instance key {} (graph {}) has no matching instance",
                        k.path, k.graph
                    ),
                )
                .at(k.path.clone()),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::SubmoduleRef;
    use crate::logic::{Logic4, LogicVec};
    use smallvec::SmallVec;

    fn project() -> Project {
        let mut p = Project::default();
        let mut g = CircuitGraph::new(0, "top");
        g.rebuild_name_index();
        p.graphs.insert(0, g);
        p.next_graph_id = 1;
        p
    }

    fn add_node(
        p: &mut Project,
        gid: GraphId,
        kind: NodeKind,
        name: &str,
        params: PrimitiveParams,
    ) -> NodeId {
        let g = p.graphs.get_mut(&gid).unwrap();
        let id = g.next_node_id;
        g.next_node_id += 1;
        g.nodes.insert(
            id,
            Node {
                kind,
                name: name.into(),
                ports: SmallVec::new(),
                params,
            },
        );
        g.rebuild_name_index();
        id
    }

    fn add_port(
        p: &mut Project,
        gid: GraphId,
        node: NodeId,
        name: &str,
        dir: Direction,
        width: u32,
        kind: PortKind,
    ) -> PortId {
        let g = p.graphs.get_mut(&gid).unwrap();
        let id = g.next_port_id;
        g.next_port_id += 1;
        g.ports.insert(
            id,
            Port {
                node,
                name: name.into(),
                direction: dir,
                width,
                kind,
            },
        );
        g.nodes.get_mut(&node).unwrap().ports.push(id);
        id
    }

    fn codes(p: &Project) -> Vec<DiagCode> {
        check_all(p).iter().map(|d| d.code).collect()
    }

    fn boundary(kind: PortKind) -> PrimitiveParams {
        PrimitiveParams::Boundary { port_kind: kind }
    }

    #[test]
    fn clean_project_has_no_diagnostics() {
        assert!(check_all(&project()).is_empty());
        assert!(check(&project()).is_ok());
    }

    #[test]
    fn source_node_outside_root() {
        let mut p = project();
        let mut sub = CircuitGraph::new(1, "sub");
        sub.rebuild_name_index();
        p.graphs.insert(1, sub);
        p.next_graph_id = 2;
        add_node(&mut p, 1, NodeKind::Clock, "c", PrimitiveParams::None);
        assert!(codes(&p).contains(&DiagCode::SourceNodeNotRoot));
        assert!(check(&p).is_err());
    }

    #[test]
    fn second_primary_clock() {
        let mut p = project();
        for n in ["a", "b"] {
            add_node(&mut p, 0, NodeKind::Clock, n, PrimitiveParams::None);
            p.stimulus.clock.insert(
                InstancePath::root(n),
                crate::stimulus::ClockStimulus {
                    period_cycles: 1,
                    primary: true,
                    running: true,
                },
            );
        }
        assert!(codes(&p).contains(&DiagCode::PrimaryClockConflict));
    }

    #[test]
    fn root_boundary_must_be_data_and_unreserved() {
        let mut p = project();
        add_node(&mut p, 0, NodeKind::Input, "clk", boundary(PortKind::Data));
        assert!(codes(&p).contains(&DiagCode::ParamInvalid));
        let mut p2 = project();
        add_node(&mut p2, 0, NodeKind::Input, "d", boundary(PortKind::Clock));
        assert!(codes(&p2).contains(&DiagCode::ParamInvalid));
        let mut p3 = project();
        add_node(&mut p3, 0, NodeKind::Input, "d", boundary(PortKind::Data));
        assert!(check_all(&p3).is_empty());
    }

    #[test]
    fn subgraph_boundary_may_be_non_data() {
        let mut p = project();
        let mut sub = CircuitGraph::new(1, "sub");
        sub.rebuild_name_index();
        p.graphs.insert(1, sub);
        p.next_graph_id = 2;
        add_node(&mut p, 1, NodeKind::Input, "c", boundary(PortKind::Clock));
        assert!(check_all(&p).is_empty());
    }

    #[test]
    fn lut_table_with_x() {
        let mut p = project();
        add_node(
            &mut p,
            0,
            NodeKind::Lut,
            "t",
            PrimitiveParams::Lut {
                n_inputs: 1,
                table: vec![Logic4::Zero, Logic4::X],
            },
        );
        assert!(codes(&p).contains(&DiagCode::LutXTableUnsupported));
    }

    fn dff(
        init: LogicVec,
        reset_value: Option<LogicVec>,
        reset: crate::graph::ResetKind,
    ) -> PrimitiveParams {
        PrimitiveParams::Dff {
            edge: crate::graph::Edge::Posedge,
            reset,
            enable: false,
            init,
            reset_value,
        }
    }

    #[test]
    fn dff_reset_value_requires_reset() {
        let mut p = project();
        let n = add_node(
            &mut p,
            0,
            NodeKind::Dff,
            "f",
            dff(
                LogicVec::from_slice(&[Logic4::Zero]),
                Some(LogicVec::from_slice(&[Logic4::One])),
                crate::graph::ResetKind::None,
            ),
        );
        add_port(&mut p, 0, n, "Dff.d", Direction::In, 1, PortKind::Data);
        assert!(codes(&p).contains(&DiagCode::DffParamsInvalid));
    }

    #[test]
    fn dff_reset_value_must_be_normalized() {
        let mut p = project();
        let z = LogicVec::from_slice(&[Logic4::Zero]);
        let n = add_node(
            &mut p,
            0,
            NodeKind::Dff,
            "f",
            dff(z.clone(), Some(z), crate::graph::ResetKind::Sync),
        );
        add_port(&mut p, 0, n, "Dff.d", Direction::In, 1, PortKind::Data);
        assert!(codes(&p).contains(&DiagCode::DffParamsInvalid));
    }

    #[test]
    fn dff_init_width_must_match_data_width() {
        let mut p = project();
        let n = add_node(
            &mut p,
            0,
            NodeKind::Dff,
            "f",
            dff(
                LogicVec::from_slice(&[Logic4::Zero, Logic4::Zero]),
                None,
                crate::graph::ResetKind::Sync,
            ),
        );
        add_port(&mut p, 0, n, "Dff.d", Direction::In, 1, PortKind::Data);
        assert!(codes(&p).contains(&DiagCode::DffParamsInvalid));
    }

    #[test]
    fn dff_reset_value_width_must_match_data_width() {
        let mut p = project();
        let n = add_node(
            &mut p,
            0,
            NodeKind::Dff,
            "f",
            dff(
                LogicVec::from_slice(&[Logic4::Zero]),
                Some(LogicVec::from_slice(&[Logic4::One, Logic4::One])),
                crate::graph::ResetKind::Sync,
            ),
        );
        add_port(&mut p, 0, n, "Dff.d", Direction::In, 1, PortKind::Data);
        assert!(codes(&p).contains(&DiagCode::DffParamsInvalid));
    }

    #[test]
    fn valid_dff_passes() {
        let mut p = project();
        let n = add_node(
            &mut p,
            0,
            NodeKind::Dff,
            "f",
            dff(
                LogicVec::from_slice(&[Logic4::Zero]),
                Some(LogicVec::from_slice(&[Logic4::One])),
                crate::graph::ResetKind::Sync,
            ),
        );
        add_port(&mut p, 0, n, "Dff.d", Direction::In, 1, PortKind::Data);
        add_port(&mut p, 0, n, "Dff.q", Direction::Out, 1, PortKind::Data);
        assert!(check_all(&p).is_empty());
    }

    #[test]
    fn wire_width_mismatch() {
        let mut p = project();
        let a = add_node(
            &mut p,
            0,
            NodeKind::Const,
            "c",
            PrimitiveParams::Const(LogicVec::from_slice(&[Logic4::One])),
        );
        let b = add_node(&mut p, 0, NodeKind::Not, "n", PrimitiveParams::None);
        let pa = add_port(&mut p, 0, a, "Const.out", Direction::Out, 4, PortKind::Data);
        let pb = add_port(&mut p, 0, b, "Not.in0", Direction::In, 1, PortKind::Data);
        let g = p.graphs.get_mut(&0).unwrap();
        g.wires.insert(
            0,
            Wire {
                from: (a, pa),
                to: (b, pb),
                width: 4,
            },
        );
        g.next_wire_id = 1;
        assert!(codes(&p).contains(&DiagCode::WidthMismatch));
    }

    #[test]
    fn multi_driver_is_warning_only() {
        let mut p = project();
        let a = add_node(&mut p, 0, NodeKind::Const, "a", PrimitiveParams::None);
        let b = add_node(&mut p, 0, NodeKind::Const, "b", PrimitiveParams::None);
        let t = add_node(&mut p, 0, NodeKind::Not, "t", PrimitiveParams::None);
        let pa = add_port(&mut p, 0, a, "Const.out", Direction::Out, 1, PortKind::Data);
        let pb = add_port(&mut p, 0, b, "Const.out", Direction::Out, 1, PortKind::Data);
        let pt = add_port(&mut p, 0, t, "Not.in0", Direction::In, 1, PortKind::Data);
        let g = p.graphs.get_mut(&0).unwrap();
        g.wires.insert(
            0,
            Wire {
                from: (a, pa),
                to: (t, pt),
                width: 1,
            },
        );
        g.wires.insert(
            1,
            Wire {
                from: (b, pb),
                to: (t, pt),
                width: 1,
            },
        );
        g.next_wire_id = 2;
        let all = check_all(&p);
        assert!(all
            .iter()
            .any(|d| d.code == DiagCode::MultiDriver && d.severity == Severity::Warning));
        assert!(!all.iter().any(|d| d.severity == Severity::Error));
        assert!(check(&p).is_ok());
    }

    #[test]
    fn duplicate_node_and_graph_names() {
        let mut p = project();
        add_node(&mut p, 0, NodeKind::Const, "same", PrimitiveParams::None);
        add_node(&mut p, 0, NodeKind::Const, "same", PrimitiveParams::None);
        assert!(codes(&p).contains(&DiagCode::Other));
        let mut sub = CircuitGraph::new(1, "top");
        sub.rebuild_name_index();
        p.graphs.insert(1, sub);
        p.next_graph_id = 2;
        let all = check_all(&p);
        assert!(all.iter().filter(|d| d.code == DiagCode::Other).count() >= 2);
    }

    #[test]
    fn next_id_must_exceed_existing() {
        let mut p = project();
        add_node(&mut p, 0, NodeKind::Const, "c", PrimitiveParams::None);
        p.graphs.get_mut(&0).unwrap().next_node_id = 0;
        assert!(codes(&p).contains(&DiagCode::Other));
        let mut p2 = project();
        p2.next_graph_id = 0;
        assert!(codes(&p2).contains(&DiagCode::Other));
    }

    #[test]
    fn forbidden_instance_path_characters() {
        let mut p = project();
        p.stimulus.inputs.insert(
            InstancePath(vec!["a[b]".into()]),
            LogicVec::from_slice(&[Logic4::Zero]),
        );
        let all = check_all(&p);
        assert!(all
            .iter()
            .any(|d| d.code == DiagCode::ParamInvalid && d.severity == Severity::Error));
    }

    #[test]
    fn empty_instance_path_is_rejected() {
        let mut p = project();
        p.stimulus.inputs.insert(
            InstancePath::default(),
            LogicVec::from_slice(&[Logic4::Zero]),
        );
        assert!(codes(&p).contains(&DiagCode::ParamInvalid));
    }

    #[test]
    fn stimulus_key_conflict_across_kinds() {
        let mut p = project();
        add_node(&mut p, 0, NodeKind::Clock, "c", PrimitiveParams::None);
        let path = InstancePath::root("c");
        p.stimulus.clock.insert(
            path.clone(),
            crate::stimulus::ClockStimulus {
                period_cycles: 1,
                primary: true,
                running: true,
            },
        );
        p.stimulus.reset.insert(
            path,
            crate::stimulus::ResetStimulus {
                active_low: false,
                value: Logic4::Zero,
            },
        );
        assert!(codes(&p).contains(&DiagCode::ParamInvalid));
    }

    #[test]
    fn orphan_keys_are_info_and_do_not_reject() {
        let mut p = project();
        p.stimulus.inputs.insert(
            InstancePath::root("gone"),
            LogicVec::from_slice(&[Logic4::Zero]),
        );
        p.stimulus
            .removed_instance_keys
            .push(crate::stimulus::RemovedInstanceKey {
                path: InstancePath::root("old"),
                graph: 0,
            });
        let all = check_all(&p);
        let orphans: Vec<_> = all
            .iter()
            .filter(|d| d.code == DiagCode::StimulusKeyOrphaned)
            .collect();
        assert_eq!(orphans.len(), 2);
        assert!(orphans.iter().all(|d| d.severity == Severity::Info));
        assert!(check(&p).is_ok());
    }

    #[test]
    fn matched_keys_are_not_orphaned() {
        let mut p = project();
        add_node(&mut p, 0, NodeKind::Clock, "c", PrimitiveParams::None);
        p.stimulus.clock.insert(
            InstancePath::root("c"),
            crate::stimulus::ClockStimulus {
                period_cycles: 1,
                primary: true,
                running: true,
            },
        );
        assert!(check_all(&p).is_empty());
    }

    #[test]
    fn submodule_ports_must_match_subgraph_boundaries() {
        let mut p = project();
        let mut sub = CircuitGraph::new(1, "sub");
        sub.rebuild_name_index();
        p.graphs.insert(1, sub);
        p.next_graph_id = 2;
        let bin = add_node(&mut p, 1, NodeKind::Input, "d", boundary(PortKind::Data));
        add_port(&mut p, 1, bin, "d", Direction::In, 4, PortKind::Data);
        let bout = add_node(&mut p, 1, NodeKind::Output, "q", boundary(PortKind::Data));
        add_port(&mut p, 1, bout, "q", Direction::Out, 4, PortKind::Data);

        let sm = add_node(
            &mut p,
            0,
            NodeKind::Submodule(SubmoduleRef { graph: 1 }),
            "inst",
            PrimitiveParams::None,
        );
        assert!(codes(&p).contains(&DiagCode::ParamInvalid));

        add_port(&mut p, 0, sm, "d", Direction::In, 4, PortKind::Data);
        add_port(&mut p, 0, sm, "q", Direction::Out, 4, PortKind::Data);
        assert!(check_all(&p).is_empty());
    }

    #[test]
    fn submodule_port_kind_must_match() {
        let mut p = project();
        let mut sub = CircuitGraph::new(1, "sub");
        sub.rebuild_name_index();
        p.graphs.insert(1, sub);
        p.next_graph_id = 2;
        let bin = add_node(&mut p, 1, NodeKind::Input, "c", boundary(PortKind::Clock));
        add_port(&mut p, 1, bin, "c", Direction::In, 1, PortKind::Clock);
        let sm = add_node(
            &mut p,
            0,
            NodeKind::Submodule(SubmoduleRef { graph: 1 }),
            "inst",
            PrimitiveParams::None,
        );
        add_port(&mut p, 0, sm, "c", Direction::In, 1, PortKind::Data);
        assert!(codes(&p).contains(&DiagCode::ParamInvalid));
    }

    #[test]
    fn check_err_carries_all_diagnostics() {
        let mut p = project();
        add_node(&mut p, 0, NodeKind::Input, "clk", boundary(PortKind::Data));
        p.stimulus.inputs.insert(
            InstancePath::root("gone"),
            LogicVec::from_slice(&[Logic4::Zero]),
        );
        let err = check(&p).unwrap_err();
        assert!(err.iter().any(|d| d.severity == Severity::Error));
        assert!(err.iter().any(|d| d.severity == Severity::Info));
    }

    fn with_subgraph() -> (Project, NodeId) {
        let mut p = project();
        let mut sub = CircuitGraph::new(1, "sub");
        sub.rebuild_name_index();
        p.graphs.insert(1, sub);
        p.next_graph_id = 2;
        let sm = add_node(
            &mut p,
            0,
            NodeKind::Submodule(SubmoduleRef { graph: 1 }),
            "inst",
            PrimitiveParams::None,
        );
        (p, sm)
    }

    #[test]
    fn incremental_node_added_checks_source_position() {
        let (p, _) = with_subgraph();
        let mut p = p;
        let c = add_node(&mut p, 1, NodeKind::Clock, "c", PrimitiveParams::None);
        let all = check_incremental_all(&p, &Change::NodeAdded { graph: 1, id: c });
        assert!(all.iter().any(|d| d.code == DiagCode::SourceNodeNotRoot));
        assert!(check_incremental(&p, &Change::NodeAdded { graph: 1, id: c }).is_err());
    }

    #[test]
    fn incremental_subgraph_deleted_lists_references() {
        let (mut p, _) = with_subgraph();
        p.graphs.remove(&1);
        let all = check_incremental_all(&p, &Change::SubgraphDeleted { graph: 1 });
        let d = all
            .iter()
            .find(|d| d.code == DiagCode::SubgraphReferenced)
            .unwrap();
        assert_eq!(d.severity, Severity::Error);
        assert!(d.message.contains("inst"));
    }

    #[test]
    fn incremental_unreferenced_subgraph_deleted_is_clean() {
        let (mut p, sm) = with_subgraph();
        p.graphs.get_mut(&0).unwrap().nodes.remove(&sm);
        p.graphs.get_mut(&0).unwrap().rebuild_name_index();
        p.graphs.remove(&1);
        assert!(check_incremental(&p, &Change::SubgraphDeleted { graph: 1 }).is_ok());
    }

    #[test]
    fn incremental_node_moved_produces_nothing() {
        let mut p = project();
        let n = add_node(&mut p, 0, NodeKind::Const, "c", PrimitiveParams::None);
        assert!(check_incremental_all(&p, &Change::NodeMoved { graph: 0, id: n }).is_empty());
    }

    #[test]
    fn incremental_warnings_and_info_do_not_fail() {
        let mut p = project();
        let a = add_node(&mut p, 0, NodeKind::Const, "a", PrimitiveParams::None);
        let b = add_node(&mut p, 0, NodeKind::Const, "b", PrimitiveParams::None);
        let t = add_node(&mut p, 0, NodeKind::Not, "t", PrimitiveParams::None);
        let pa = add_port(&mut p, 0, a, "Const.out", Direction::Out, 1, PortKind::Data);
        let pb = add_port(&mut p, 0, b, "Const.out", Direction::Out, 1, PortKind::Data);
        let pt = add_port(&mut p, 0, t, "Not.in0", Direction::In, 1, PortKind::Data);
        let g = p.graphs.get_mut(&0).unwrap();
        g.wires.insert(
            0,
            Wire {
                from: (a, pa),
                to: (t, pt),
                width: 1,
            },
        );
        g.wires.insert(
            1,
            Wire {
                from: (b, pb),
                to: (t, pt),
                width: 1,
            },
        );
        g.next_wire_id = 2;
        p.stimulus.inputs.insert(
            InstancePath::root("gone"),
            LogicVec::from_slice(&[Logic4::Zero]),
        );
        let change = Change::WireAdded { graph: 0, id: 1 };
        let all = check_incremental_all(&p, &change);
        assert!(all.iter().any(|d| d.code == DiagCode::MultiDriver));
        assert!(check_incremental(&p, &change).is_ok());
    }

    #[test]
    fn incremental_stimulus_set_checks_primary_uniqueness() {
        let mut p = project();
        for n in ["a", "b"] {
            add_node(&mut p, 0, NodeKind::Clock, n, PrimitiveParams::None);
            p.stimulus.clock.insert(
                InstancePath::root(n),
                crate::stimulus::ClockStimulus {
                    period_cycles: 1,
                    primary: true,
                    running: true,
                },
            );
        }
        let err = check_incremental(
            &p,
            &Change::StimulusSet {
                path: InstancePath::root("b"),
            },
        )
        .unwrap_err();
        assert_eq!(err.code, DiagCode::PrimaryClockConflict);
    }

    #[test]
    fn wire_kind_matrix_and_direction() {
        let mut p = project();
        let clk = add_node(&mut p, 0, NodeKind::Clock, "c", PrimitiveParams::None);
        let not = add_node(&mut p, 0, NodeKind::Not, "n", PrimitiveParams::None);
        let co = add_port(
            &mut p,
            0,
            clk,
            "Clock.out",
            Direction::Out,
            1,
            PortKind::Clock,
        );
        let ni = add_port(&mut p, 0, not, "Not.in0", Direction::In, 1, PortKind::Data);
        let g = p.graphs.get_mut(&0).unwrap();
        g.wires.insert(
            0,
            Wire {
                from: (clk, co),
                to: (not, ni),
                width: 1,
            },
        );
        g.next_wire_id = 1;
        assert!(codes(&p).contains(&DiagCode::ParamInvalid));

        let mut p2 = project();
        let clk = add_node(&mut p2, 0, NodeKind::Clock, "c", PrimitiveParams::None);
        let out = add_node(&mut p2, 0, NodeKind::Output, "q", boundary(PortKind::Data));
        let co = add_port(
            &mut p2,
            0,
            clk,
            "Clock.out",
            Direction::Out,
            1,
            PortKind::Clock,
        );
        let oi = add_port(
            &mut p2,
            0,
            out,
            "Output.in0",
            Direction::In,
            1,
            PortKind::Data,
        );
        let g = p2.graphs.get_mut(&0).unwrap();
        g.wires.insert(
            0,
            Wire {
                from: (clk, co),
                to: (out, oi),
                width: 1,
            },
        );
        g.next_wire_id = 1;
        assert!(check_all(&p2).is_empty());

        let mut p3 = project();
        let a = add_node(&mut p3, 0, NodeKind::Const, "a", PrimitiveParams::None);
        let b = add_node(&mut p3, 0, NodeKind::Const, "b", PrimitiveParams::None);
        let pa = add_port(
            &mut p3,
            0,
            a,
            "Const.out",
            Direction::Out,
            1,
            PortKind::Data,
        );
        let pb = add_port(
            &mut p3,
            0,
            b,
            "Const.out",
            Direction::Out,
            1,
            PortKind::Data,
        );
        let g = p3.graphs.get_mut(&0).unwrap();
        g.wires.insert(
            0,
            Wire {
                from: (a, pa),
                to: (b, pb),
                width: 1,
            },
        );
        g.next_wire_id = 1;
        assert!(codes(&p3).contains(&DiagCode::ParamInvalid));
    }

    #[test]
    fn dff_enable_needs_a_driven_enable_port() {
        let mut p = project();
        let f = add_node(
            &mut p,
            0,
            NodeKind::Dff,
            "f",
            PrimitiveParams::Dff {
                edge: crate::graph::Edge::Posedge,
                reset: crate::graph::ResetKind::None,
                enable: true,
                init: LogicVec::from_slice(&[Logic4::Zero]),
                reset_value: None,
            },
        );
        add_port(&mut p, 0, f, "Dff.d", Direction::In, 1, PortKind::Data);
        add_port(&mut p, 0, f, "Dff.clk", Direction::In, 1, PortKind::Clock);
        let en = add_port(&mut p, 0, f, "Dff.en", Direction::In, 1, PortKind::Enable);
        add_port(&mut p, 0, f, "Dff.q", Direction::Out, 1, PortKind::Data);
        assert!(codes(&p).contains(&DiagCode::ParamInvalid));

        let src = add_node(&mut p, 0, NodeKind::Enable, "e", PrimitiveParams::None);
        let eo = add_port(
            &mut p,
            0,
            src,
            "Enable.out",
            Direction::Out,
            1,
            PortKind::Enable,
        );
        let g = p.graphs.get_mut(&0).unwrap();
        g.wires.insert(
            0,
            Wire {
                from: (src, eo),
                to: (f, en),
                width: 1,
            },
        );
        g.next_wire_id = 1;
        assert!(check_all(&p).is_empty());
    }

    /// 两根线接同一个目的端口、第三根接另一目的端口：只有前者进集合。
    #[test]
    fn multi_driven_ports_counts_by_destination_port() {
        let mut p = project();
        let a = add_node(&mut p, 0, NodeKind::Const, "a", PrimitiveParams::None);
        let b = add_node(&mut p, 0, NodeKind::Const, "b", PrimitiveParams::None);
        let t = add_node(&mut p, 0, NodeKind::And, "t", PrimitiveParams::None);
        let pa = add_port(&mut p, 0, a, "Const.out", Direction::Out, 1, PortKind::Data);
        let pb = add_port(&mut p, 0, b, "Const.out", Direction::Out, 1, PortKind::Data);
        let t0 = add_port(&mut p, 0, t, "And.in0", Direction::In, 1, PortKind::Data);
        let t1 = add_port(&mut p, 0, t, "And.in1", Direction::In, 1, PortKind::Data);
        let g = p.graphs.get_mut(&0).unwrap();
        g.wires.insert(
            0,
            Wire {
                from: (a, pa),
                to: (t, t0),
                width: 1,
            },
        );
        g.wires.insert(
            1,
            Wire {
                from: (b, pb),
                to: (t, t0),
                width: 1,
            },
        );
        g.wires.insert(
            2,
            Wire {
                from: (a, pa),
                to: (t, t1),
                width: 1,
            },
        );
        g.next_wire_id = 3;
        let g = p.graphs.get(&0).unwrap();
        assert_eq!(
            multi_driven_ports(g),
            vec![(t, t0)],
            "只有被两根线接住的目的端口该进集合"
        );
    }

    #[test]
    fn multi_driven_ports_is_empty_when_every_input_takes_one_wire() {
        let mut p = project();
        let a = add_node(&mut p, 0, NodeKind::Const, "a", PrimitiveParams::None);
        let b = add_node(&mut p, 0, NodeKind::Const, "b", PrimitiveParams::None);
        let t = add_node(&mut p, 0, NodeKind::And, "t", PrimitiveParams::None);
        let pa = add_port(&mut p, 0, a, "Const.out", Direction::Out, 1, PortKind::Data);
        let pb = add_port(&mut p, 0, b, "Const.out", Direction::Out, 1, PortKind::Data);
        let t0 = add_port(&mut p, 0, t, "And.in0", Direction::In, 1, PortKind::Data);
        let t1 = add_port(&mut p, 0, t, "And.in1", Direction::In, 1, PortKind::Data);
        let g = p.graphs.get_mut(&0).unwrap();
        g.wires.insert(
            0,
            Wire {
                from: (a, pa),
                to: (t, t0),
                width: 1,
            },
        );
        g.wires.insert(
            1,
            Wire {
                from: (b, pb),
                to: (t, t1),
                width: 1,
            },
        );
        g.next_wire_id = 2;
        assert!(multi_driven_ports(p.graphs.get(&0).unwrap()).is_empty());
    }

    /// 画布高亮用的集合与 `check_all` 报出的 Warning 必须逐条对得上，
    /// 否则会出现「画布标了两个端口、诊断面板只报一条」。
    #[test]
    fn multi_driven_ports_matches_the_multi_driver_warnings() {
        let mut p = project();
        let a = add_node(&mut p, 0, NodeKind::Const, "a", PrimitiveParams::None);
        let b = add_node(&mut p, 0, NodeKind::Const, "b", PrimitiveParams::None);
        let t = add_node(&mut p, 0, NodeKind::And, "t", PrimitiveParams::None);
        let u = add_node(&mut p, 0, NodeKind::Or, "u", PrimitiveParams::None);
        let pa = add_port(&mut p, 0, a, "Const.out", Direction::Out, 1, PortKind::Data);
        let pb = add_port(&mut p, 0, b, "Const.out", Direction::Out, 1, PortKind::Data);
        let t0 = add_port(&mut p, 0, t, "And.in0", Direction::In, 1, PortKind::Data);
        let u0 = add_port(&mut p, 0, u, "Or.in0", Direction::In, 1, PortKind::Data);
        let u1 = add_port(&mut p, 0, u, "Or.in1", Direction::In, 1, PortKind::Data);
        {
            let g = p.graphs.get_mut(&0).unwrap();
            for (id, (from, to)) in [
                (0, ((a, pa), (t, t0))),
                (1, ((b, pb), (t, t0))),
                (2, ((a, pa), (u, u0))),
                (3, ((b, pb), (u, u0))),
                (4, ((a, pa), (u, u1))),
            ] {
                g.wires.insert(id, Wire { from, to, width: 1 });
            }
            g.next_wire_id = 5;
        }
        let ports = multi_driven_ports(p.graphs.get(&0).unwrap());
        assert_eq!(ports, vec![(t, t0), (u, u0)], "两个冲突端口按升序进集合");
        let all = check_all(&p);
        let warnings: Vec<&str> = all
            .iter()
            .filter(|d| d.code == DiagCode::MultiDriver)
            .map(|d| d.message.as_str())
            .collect();
        assert_eq!(
            warnings.len(),
            ports.len(),
            "Warning 条数与集合不等：{:?}",
            warnings
        );
        for (nid, pid) in &ports {
            let want = format!("port {pid} of node {nid} has multiple drivers");
            assert!(
                warnings.contains(&want.as_str()),
                "集合里有 {want} 却没有对应诊断"
            );
        }
    }
}
