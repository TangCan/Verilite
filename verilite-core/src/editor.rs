//! 图编辑 API、命令与撤销/重做（设计 §6.2.1 / §6.2.6 / §6.8 / §7.1）。

use std::collections::{HashMap, HashSet, VecDeque};

use smallvec::SmallVec;

use crate::diag::{DiagCode, Diagnostic, Severity};
use crate::error::EditError;
use crate::graph::{
    CircuitGraph, Direction, GraphId, Node, NodeId, NodeKind, Port, PortId, PortKind,
    PrimitiveParams, ResetKind, Wire, WireId,
};
use crate::logic::LogicVec;
use crate::naming;
use crate::project::Project;
use crate::stimulus::{
    ClockStimulus, EnableStimulus, InstancePath, RemovedInstanceKey, ResetStimulus,
};
use crate::validate;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntityRef {
    Node(NodeId),
    Wire(WireId),
    Port(PortId),
    Graph(GraphId),
}

/// `Command` 去掉 undo 快照的轻量描述，只用于增量校验。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    NodeAdded {
        graph: GraphId,
        id: NodeId,
    },
    NodeRemoved {
        graph: GraphId,
        id: NodeId,
    },
    NodeRenamed {
        graph: GraphId,
        id: NodeId,
        new_name: String,
    },
    ParamsSet {
        graph: GraphId,
        id: NodeId,
    },
    NodeMoved {
        graph: GraphId,
        id: NodeId,
    },
    WireAdded {
        graph: GraphId,
        id: WireId,
    },
    WireRemoved {
        graph: GraphId,
        id: WireId,
    },
    SubgraphCreated {
        graph: GraphId,
    },
    SubgraphDeleted {
        graph: GraphId,
    },
    SubmoduleInstantiated {
        parent: GraphId,
        id: NodeId,
    },
    Encapsulated {
        parent: GraphId,
        child: GraphId,
    },
    StimulusSet {
        path: InstancePath,
    },
}

pub trait Command {
    fn apply(&self, project: &mut Project);
    fn undo(&self, project: &mut Project);
    fn changed_ids(&self) -> Vec<EntityRef>;
}

pub struct CommandHistory {
    undo: VecDeque<Box<dyn Command>>,
    redo: VecDeque<Box<dyn Command>>,
    max_depth: usize,
}

impl CommandHistory {
    pub fn new(max_depth: usize) -> Self {
        Self {
            undo: VecDeque::new(),
            redo: VecDeque::new(),
            max_depth,
        }
    }

    pub fn push(&mut self, cmd: Box<dyn Command>) {
        self.redo.clear();
        self.undo.push_back(cmd);
        while self.undo.len() > self.max_depth {
            self.undo.pop_front();
        }
    }

    pub fn undo(&mut self, project: &mut Project) -> Result<(), EditError> {
        let cmd = self.undo.pop_back().ok_or(EditError::HistoryEmpty)?;
        cmd.undo(project);
        self.redo.push_back(cmd);
        Ok(())
    }

    pub fn redo(&mut self, project: &mut Project) -> Result<(), EditError> {
        let cmd = self.redo.pop_back().ok_or(EditError::HistoryEmpty)?;
        cmd.apply(project);
        self.undo.push_back(cmd);
        Ok(())
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    /// undo 栈深度，不含 redo。
    pub fn len(&self) -> usize {
        self.undo.len()
    }

    pub fn is_empty(&self) -> bool {
        self.undo.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Slot {
    Clock,
    Reset,
    Enable,
    Input,
    Removed,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StimulusEntry {
    Clock(ClockStimulus),
    Reset(ResetStimulus),
    Enable(EnableStimulus),
    Input(LogicVec),
}

impl StimulusEntry {
    fn slot(&self) -> Slot {
        match self {
            Self::Clock(_) => Slot::Clock,
            Self::Reset(_) => Slot::Reset,
            Self::Enable(_) => Slot::Enable,
            Self::Input(_) => Slot::Input,
        }
    }

    fn insert(&self, project: &mut Project, path: &InstancePath) {
        let s = &mut project.stimulus;
        match self {
            Self::Clock(v) => {
                s.clock.insert(path.clone(), v.clone());
            }
            Self::Reset(v) => {
                s.reset.insert(path.clone(), v.clone());
            }
            Self::Enable(v) => {
                s.enable.insert(path.clone(), v.clone());
            }
            Self::Input(v) => {
                s.inputs.insert(path.clone(), v.clone());
            }
        }
    }

    fn remove(&self, project: &mut Project, path: &InstancePath) {
        let s = &mut project.stimulus;
        match self {
            Self::Clock(_) => {
                s.clock.remove(path);
            }
            Self::Reset(_) => {
                s.reset.remove(path);
            }
            Self::Enable(_) => {
                s.enable.remove(path);
            }
            Self::Input(_) => {
                s.inputs.remove(path);
            }
        }
    }
}

/// 被删除激励的完整快照；`removed` 带原下标，undo 后 `Vec` 顺序也严格等价。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StimulusSnapshot {
    clock: Vec<(InstancePath, ClockStimulus)>,
    reset: Vec<(InstancePath, ResetStimulus)>,
    enable: Vec<(InstancePath, EnableStimulus)>,
    inputs: Vec<(InstancePath, LogicVec)>,
    removed: Vec<(usize, RemovedInstanceKey)>,
}

impl StimulusSnapshot {
    fn remove(&self, project: &mut Project) {
        let s = &mut project.stimulus;
        for (k, _) in &self.clock {
            s.clock.remove(k);
        }
        for (k, _) in &self.reset {
            s.reset.remove(k);
        }
        for (k, _) in &self.enable {
            s.enable.remove(k);
        }
        for (k, _) in &self.inputs {
            s.inputs.remove(k);
        }
        for (_, key) in self.removed.iter().rev() {
            s.removed_instance_keys.retain(|k| k != key);
        }
    }

    fn restore(&self, project: &mut Project) {
        let s = &mut project.stimulus;
        for (k, v) in &self.clock {
            s.clock.insert(k.clone(), v.clone());
        }
        for (k, v) in &self.reset {
            s.reset.insert(k.clone(), v.clone());
        }
        for (k, v) in &self.enable {
            s.enable.insert(k.clone(), v.clone());
        }
        for (k, v) in &self.inputs {
            s.inputs.insert(k.clone(), v.clone());
        }
        for (i, key) in &self.removed {
            s.removed_instance_keys.insert(*i, key.clone());
        }
    }
}

fn has_prefix(path: &InstancePath, prefix: &InstancePath) -> bool {
    path.0.len() >= prefix.0.len() && path.0[..prefix.0.len()] == prefix.0[..]
}

fn snapshot_stimulus(project: &Project, prefixes: &[InstancePath]) -> StimulusSnapshot {
    let s = &project.stimulus;
    let hit = |k: &InstancePath| prefixes.iter().any(|p| has_prefix(k, p));
    StimulusSnapshot {
        clock: s
            .clock
            .iter()
            .filter(|(k, _)| hit(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
        reset: s
            .reset
            .iter()
            .filter(|(k, _)| hit(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
        enable: s
            .enable
            .iter()
            .filter(|(k, _)| hit(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
        inputs: s
            .inputs
            .iter()
            .filter(|(k, _)| hit(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
        removed: s
            .removed_instance_keys
            .iter()
            .enumerate()
            .filter(|(_, k)| hit(&k.path))
            .map(|(i, k)| (i, k.clone()))
            .collect(),
    }
}

fn graph_prefixes(project: &Project, graph: GraphId, stack: &mut Vec<GraphId>) -> Vec<Vec<String>> {
    if graph == project.root {
        return vec![Vec::new()];
    }
    if stack.contains(&graph) {
        return Vec::new();
    }
    stack.push(graph);
    let mut out = Vec::new();
    let mut gids: Vec<GraphId> = project.graphs.keys().copied().collect();
    gids.sort_unstable();
    for gid in gids {
        let g = &project.graphs[&gid];
        let mut nids: Vec<NodeId> = g.nodes.keys().copied().collect();
        nids.sort_unstable();
        for nid in nids {
            let n = &g.nodes[&nid];
            if matches!(n.kind, NodeKind::Submodule(r) if r.graph == graph) {
                for mut prefix in graph_prefixes(project, gid, stack) {
                    prefix.push(n.name.clone());
                    out.push(prefix);
                }
            }
        }
    }
    stack.pop();
    out
}

/// 该节点在 root 视角下的全部实例路径（同一子图可被多次实例化）。
fn instance_paths(project: &Project, graph: GraphId, name: &str) -> Vec<InstancePath> {
    let mut stack = Vec::new();
    graph_prefixes(project, graph, &mut stack)
        .into_iter()
        .map(|mut p| {
            p.push(name.to_owned());
            InstancePath(p)
        })
        .collect()
}

fn migrate(project: &mut Project, pairs: &[(Slot, InstancePath, InstancePath)], reverse: bool) {
    for (slot, a, b) in pairs {
        let (from, to) = if reverse { (b, a) } else { (a, b) };
        let s = &mut project.stimulus;
        match slot {
            Slot::Clock => {
                if let Some(v) = s.clock.remove(from) {
                    s.clock.insert(to.clone(), v);
                }
            }
            Slot::Reset => {
                if let Some(v) = s.reset.remove(from) {
                    s.reset.insert(to.clone(), v);
                }
            }
            Slot::Enable => {
                if let Some(v) = s.enable.remove(from) {
                    s.enable.insert(to.clone(), v);
                }
            }
            Slot::Input => {
                if let Some(v) = s.inputs.remove(from) {
                    s.inputs.insert(to.clone(), v);
                }
            }
            Slot::Removed => {
                for k in &mut s.removed_instance_keys {
                    if k.path == *from {
                        k.path = to.clone();
                    }
                }
            }
        }
    }
}

/// 端口形状：[`port_specs`] 的输出。编辑 API 与导入侧（`verilite-frontend::elaborate`）共用，
/// 导入侧只按源码位宽改写 `width`，名称 / 方向 / 槽位顺序一律以本表为准。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortSpec {
    pub name: String,
    pub direction: Direction,
    pub width: u32,
    pub kind: PortKind,
}

fn spec(kind: NodeKind, dir: Direction, idx: u8, width: u32, pk: PortKind) -> PortSpec {
    PortSpec {
        name: naming::node_port_name(kind, dir, idx),
        direction: dir,
        width,
        kind: pk,
    }
}

fn boundary_kind(params: &PrimitiveParams) -> PortKind {
    match params {
        PrimitiveParams::Boundary { port_kind } => *port_kind,
        _ => PortKind::Data,
    }
}

pub fn bram_address_width(depth: usize) -> u32 {
    (usize::BITS - depth.saturating_sub(1).leading_zeros()).max(1)
}

/// 端口形状的唯一定义处：给定 `kind` 与 `params`，出端口名 / 方向 / 槽位 / 默认位宽 / PortKind。
///
/// 取图集而非 `&Project`：`Submodule` 的端口来自子图边界，导入侧在子图尚未并入 `Project` 时
/// 就要按同一张表建实例端口，故这里只依赖它真正读的那一份数据。
pub fn port_specs(
    graphs: &HashMap<GraphId, CircuitGraph>,
    kind: NodeKind,
    params: &PrimitiveParams,
) -> Vec<PortSpec> {
    use NodeKind::*;
    let mut v = Vec::new();
    match kind {
        Input | Output => {
            let dir = if kind == Input {
                Direction::Out
            } else {
                Direction::In
            };
            v.push(spec(kind, dir, 0, 1, boundary_kind(params)));
        }
        Const => {
            let w = match params {
                PrimitiveParams::Const(value) => value.width,
                _ => 1,
            };
            v.push(spec(kind, Direction::Out, 0, w, PortKind::Data));
        }
        Clock => v.push(spec(kind, Direction::Out, 0, 1, PortKind::Clock)),
        Reset => v.push(spec(kind, Direction::Out, 0, 1, PortKind::Reset)),
        Enable => v.push(spec(kind, Direction::Out, 0, 1, PortKind::Enable)),
        Dff => {
            let (w, reset, enable) = match params {
                PrimitiveParams::Dff {
                    init,
                    reset,
                    enable,
                    ..
                } => (init.width, *reset, *enable),
                _ => (1, ResetKind::None, false),
            };
            v.push(spec(kind, Direction::In, 0, w, PortKind::Data));
            v.push(spec(kind, Direction::In, 1, 1, PortKind::Clock));
            if reset != ResetKind::None {
                v.push(spec(kind, Direction::In, 2, 1, PortKind::Reset));
            }
            if enable {
                v.push(spec(kind, Direction::In, 3, 1, PortKind::Enable));
            }
            v.push(spec(kind, Direction::Out, 0, w, PortKind::Data));
        }
        Lut => {
            let n = match params {
                PrimitiveParams::Lut { n_inputs, .. } => *n_inputs,
                _ => 1,
            };
            for i in 0..n {
                v.push(spec(kind, Direction::In, i, 1, PortKind::Data));
            }
            v.push(spec(kind, Direction::Out, 0, 1, PortKind::Data));
        }
        Mux => {
            for i in 0..3u8 {
                v.push(spec(kind, Direction::In, i, 1, PortKind::Data));
            }
            v.push(spec(kind, Direction::Out, 0, 1, PortKind::Data));
        }
        Not | LogicNot | Slice | Resize => {
            let (iw, ow) = match params {
                PrimitiveParams::Slice { msb, lsb } => (
                    msb.saturating_add(1),
                    msb.saturating_sub(*lsb).saturating_add(1),
                ),
                PrimitiveParams::Resize { target_width, .. } => (1, *target_width),
                _ => (1, 1),
            };
            v.push(spec(kind, Direction::In, 0, iw, PortKind::Data));
            v.push(spec(kind, Direction::Out, 0, ow, PortKind::Data));
        }
        Concat => {
            let widths = match params {
                PrimitiveParams::Concat { widths } => widths.clone(),
                _ => SmallVec::from_slice(&[1, 1]),
            };
            let mut total = 0u32;
            for (i, w) in widths.iter().enumerate() {
                v.push(spec(kind, Direction::In, i as u8, *w, PortKind::Data));
                total = total.saturating_add(*w);
            }
            v.push(spec(kind, Direction::Out, 0, total, PortKind::Data));
        }
        Submodule(r) => {
            if let Some(sub) = graphs.get(&r.graph) {
                let mut bids: Vec<NodeId> = sub.nodes.keys().copied().collect();
                bids.sort_unstable();
                for bid in bids {
                    let b = &sub.nodes[&bid];
                    if !matches!(b.kind, Input | Output) {
                        continue;
                    }
                    let dir = if b.kind == Input {
                        Direction::In
                    } else {
                        Direction::Out
                    };
                    let width = sub
                        .ports
                        .values()
                        .find(|p| p.node == bid)
                        .map_or(1, |p| p.width);
                    v.push(PortSpec {
                        name: naming::boundary_port_name(b).to_owned(),
                        direction: dir,
                        width,
                        kind: boundary_kind(&b.params),
                    });
                }
            }
        }
        Bram => {
            let (depth, width) = match params {
                PrimitiveParams::Bram { depth, width } => (*depth, *width),
                _ => (1, 1),
            };
            let address_width = bram_address_width(depth);
            for (index, port_width) in [1, 1, address_width, width, address_width]
                .into_iter()
                .enumerate()
            {
                v.push(spec(
                    kind,
                    Direction::In,
                    index as u8,
                    port_width,
                    PortKind::Data,
                ));
            }
            v.push(spec(kind, Direction::Out, 0, width, PortKind::Data));
        }
        Dsp => {
            let width = match params {
                PrimitiveParams::Dsp { width } => *width,
                _ => 1,
            };
            for index in 0..3u8 {
                v.push(spec(kind, Direction::In, index, width, PortKind::Data));
            }
            v.push(spec(kind, Direction::Out, 0, width, PortKind::Data));
        }
        _ => {
            v.push(spec(kind, Direction::In, 0, 1, PortKind::Data));
            v.push(spec(kind, Direction::In, 1, 1, PortKind::Data));
            v.push(spec(kind, Direction::Out, 0, 1, PortKind::Data));
        }
    }
    v
}

fn make_ports(specs: Vec<PortSpec>, node: NodeId, start: PortId) -> Vec<(PortId, Port)> {
    specs
        .into_iter()
        .enumerate()
        .map(|(i, s)| {
            (
                start + i as u64,
                Port {
                    node,
                    name: s.name,
                    direction: s.direction,
                    width: s.width,
                    kind: s.kind,
                },
            )
        })
        .collect()
}

/// `reset_value == init` 归一化为 `None`（需求 §4.6.10）。
fn normalize_params(params: PrimitiveParams) -> PrimitiveParams {
    match params {
        PrimitiveParams::Dff {
            edge,
            reset,
            enable,
            init,
            reset_value,
        } => {
            let reset_value = reset_value.filter(|v| *v != init);
            PrimitiveParams::Dff {
                edge,
                reset,
                enable,
                init,
                reset_value,
            }
        }
        other => other,
    }
}

#[derive(Debug, Clone)]
pub enum EditCommand {
    AddNode {
        graph: GraphId,
        id: NodeId,
        node: Node,
        ports: Vec<(PortId, Port)>,
        prev_next_node: u64,
        prev_next_port: u64,
    },
    RemoveNode {
        graph: GraphId,
        id: NodeId,
        node: Node,
        ports: Vec<(PortId, Port)>,
        wires: Vec<(WireId, Wire)>,
        pos: Option<[f32; 2]>,
        collapsed: bool,
        stimulus: StimulusSnapshot,
        added_removed_keys: Vec<RemovedInstanceKey>,
    },
    RenameNode {
        graph: GraphId,
        id: NodeId,
        old_name: String,
        new_name: String,
        migrated: Vec<(Slot, InstancePath, InstancePath)>,
    },
    SetParams {
        graph: GraphId,
        id: NodeId,
        old_params: PrimitiveParams,
        new_params: PrimitiveParams,
        old_ports: Vec<(PortId, Port)>,
        new_ports: Vec<(PortId, Port)>,
        removed_wires: Vec<(WireId, Wire)>,
        prev_next_port: u64,
        new_next_port: u64,
    },
    UpdateNode {
        graph: GraphId,
        id: NodeId,
        old_name: String,
        new_name: String,
        migrated: Vec<(Slot, InstancePath, InstancePath)>,
        old_params: PrimitiveParams,
        new_params: PrimitiveParams,
        old_ports: Vec<(PortId, Port)>,
        new_ports: Vec<(PortId, Port)>,
        removed_wires: Vec<(WireId, Wire)>,
        prev_next_port: u64,
        new_next_port: u64,
    },
    MoveNode {
        graph: GraphId,
        id: NodeId,
        old: Option<[f32; 2]>,
        new: [f32; 2],
    },
    Connect {
        graph: GraphId,
        id: WireId,
        wire: Wire,
        prev_next_wire: u64,
    },
    Disconnect {
        graph: GraphId,
        id: WireId,
        wire: Wire,
    },
    CreateSubgraph {
        graph: GraphId,
        snapshot: CircuitGraph,
        prev_next_graph: u64,
    },
    DeleteSubgraph {
        graph: GraphId,
        snapshot: CircuitGraph,
        stimulus: StimulusSnapshot,
    },
    InstantiateSubmodule {
        graph: GraphId,
        id: NodeId,
        node: Node,
        ports: Vec<(PortId, Port)>,
        prev_next_node: u64,
        prev_next_port: u64,
        consumed_keys: Vec<(usize, RemovedInstanceKey)>,
    },
    Encapsulate {
        parent: GraphId,
        child: GraphId,
        prev_parent: Box<CircuitGraph>,
        next_parent: Box<CircuitGraph>,
        next_child: Box<CircuitGraph>,
        prev_next_graph: u64,
        migrated: Vec<(Slot, InstancePath, InstancePath)>,
    },
    SetStimulus {
        path: InstancePath,
        old: Option<StimulusEntry>,
        new: StimulusEntry,
    },
    DropRemovedKey {
        index: usize,
        key: RemovedInstanceKey,
    },
}

fn insert_node(g: &mut CircuitGraph, id: NodeId, node: &Node, ports: &[(PortId, Port)]) {
    g.nodes.insert(id, node.clone());
    for (pid, p) in ports {
        g.ports.insert(*pid, p.clone());
    }
    g.rebuild_name_index();
}

fn erase_node(g: &mut CircuitGraph, id: NodeId, ports: &[(PortId, Port)]) {
    g.nodes.remove(&id);
    for (pid, _) in ports {
        g.ports.remove(pid);
    }
    g.layout.positions.remove(&id);
    g.layout.collapsed.remove(&id);
    g.rebuild_name_index();
}

fn apply_rename(
    project: &mut Project,
    graph: GraphId,
    id: NodeId,
    new_name: &str,
    migrated: &[(Slot, InstancePath, InstancePath)],
) {
    let g = project.graphs.get_mut(&graph).expect("graph exists");
    g.nodes.get_mut(&id).expect("node exists").name = new_name.to_owned();
    g.rebuild_name_index();
    migrate(project, migrated, false);
}

fn apply_params(
    g: &mut CircuitGraph,
    id: NodeId,
    new_params: &PrimitiveParams,
    old_ports: &[(PortId, Port)],
    new_ports: &[(PortId, Port)],
    removed_wires: &[(WireId, Wire)],
    new_next_port: u64,
) {
    for (pid, _) in old_ports {
        g.ports.remove(pid);
    }
    for (pid, p) in new_ports {
        g.ports.insert(*pid, p.clone());
    }
    for (wid, _) in removed_wires {
        g.wires.remove(wid);
    }
    let n = g.nodes.get_mut(&id).expect("node exists");
    n.params = new_params.clone();
    n.ports = new_ports.iter().map(|(pid, _)| *pid).collect();
    g.next_port_id = new_next_port;
}

fn undo_params(
    g: &mut CircuitGraph,
    id: NodeId,
    old_params: &PrimitiveParams,
    old_ports: &[(PortId, Port)],
    new_ports: &[(PortId, Port)],
    removed_wires: &[(WireId, Wire)],
    prev_next_port: u64,
) {
    for (pid, _) in new_ports {
        g.ports.remove(pid);
    }
    for (pid, p) in old_ports {
        g.ports.insert(*pid, p.clone());
    }
    for (wid, w) in removed_wires {
        g.wires.insert(*wid, w.clone());
    }
    let n = g.nodes.get_mut(&id).expect("node exists");
    n.params = old_params.clone();
    n.ports = old_ports.iter().map(|(pid, _)| *pid).collect();
    g.next_port_id = prev_next_port;
}

impl Command for EditCommand {
    fn apply(&self, project: &mut Project) {
        match self {
            Self::AddNode {
                graph,
                id,
                node,
                ports,
                prev_next_port,
                ..
            } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                insert_node(g, *id, node, ports);
                g.next_node_id = id + 1;
                g.next_port_id = ports.last().map_or(*prev_next_port, |(pid, _)| pid + 1);
            }
            Self::RemoveNode {
                graph,
                id,
                ports,
                wires,
                stimulus,
                added_removed_keys,
                ..
            } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                erase_node(g, *id, ports);
                for (wid, _) in wires {
                    g.wires.remove(wid);
                }
                stimulus.remove(project);
                project
                    .stimulus
                    .removed_instance_keys
                    .extend(added_removed_keys.iter().cloned());
            }
            Self::RenameNode {
                graph,
                id,
                new_name,
                migrated,
                ..
            } => {
                apply_rename(project, *graph, *id, new_name, migrated);
            }
            Self::SetParams {
                graph,
                id,
                new_params,
                old_ports,
                new_ports,
                removed_wires,
                new_next_port,
                ..
            } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                apply_params(
                    g,
                    *id,
                    new_params,
                    old_ports,
                    new_ports,
                    removed_wires,
                    *new_next_port,
                );
            }
            Self::UpdateNode {
                graph,
                id,
                new_name,
                migrated,
                new_params,
                old_ports,
                new_ports,
                removed_wires,
                new_next_port,
                ..
            } => {
                apply_rename(project, *graph, *id, new_name, migrated);
                let g = project.graphs.get_mut(graph).expect("graph exists");
                apply_params(
                    g,
                    *id,
                    new_params,
                    old_ports,
                    new_ports,
                    removed_wires,
                    *new_next_port,
                );
            }
            Self::MoveNode { graph, id, new, .. } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                g.layout.positions.insert(*id, *new);
            }
            Self::Connect {
                graph, id, wire, ..
            } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                g.wires.insert(*id, wire.clone());
                g.next_wire_id = id + 1;
            }
            Self::Disconnect { graph, id, .. } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                g.wires.remove(id);
            }
            Self::CreateSubgraph {
                graph, snapshot, ..
            } => {
                project.graphs.insert(*graph, snapshot.clone());
                project.next_graph_id = graph + 1;
            }
            Self::DeleteSubgraph {
                graph, stimulus, ..
            } => {
                project.graphs.remove(graph);
                stimulus.remove(project);
            }
            Self::InstantiateSubmodule {
                graph,
                id,
                node,
                ports,
                prev_next_port,
                consumed_keys,
                ..
            } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                insert_node(g, *id, node, ports);
                g.next_node_id = id + 1;
                g.next_port_id = ports.last().map_or(*prev_next_port, |(pid, _)| pid + 1);
                for (_, key) in consumed_keys.iter().rev() {
                    project.stimulus.removed_instance_keys.retain(|k| k != key);
                }
            }
            Self::Encapsulate {
                parent,
                child,
                next_parent,
                next_child,
                migrated,
                ..
            } => {
                project.graphs.insert(*child, next_child.as_ref().clone());
                let g = project.graphs.get_mut(parent).expect("graph exists");
                *g = next_parent.as_ref().clone();
                project.next_graph_id = child + 1;
                migrate(project, migrated, false);
            }
            Self::SetStimulus { path, old, new } => {
                if let Some(old) = old {
                    old.remove(project, path);
                }
                new.insert(project, path);
            }
            Self::DropRemovedKey { index, .. } => {
                project.stimulus.removed_instance_keys.remove(*index);
            }
        }
    }

    fn undo(&self, project: &mut Project) {
        match self {
            Self::AddNode {
                graph,
                id,
                ports,
                prev_next_node,
                prev_next_port,
                ..
            } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                erase_node(g, *id, ports);
                g.next_node_id = *prev_next_node;
                g.next_port_id = *prev_next_port;
            }
            Self::RemoveNode {
                graph,
                id,
                node,
                ports,
                wires,
                pos,
                collapsed,
                stimulus,
                added_removed_keys,
            } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                insert_node(g, *id, node, ports);
                for (wid, w) in wires {
                    g.wires.insert(*wid, w.clone());
                }
                if let Some(p) = pos {
                    g.layout.positions.insert(*id, *p);
                }
                if *collapsed {
                    g.layout.collapsed.insert(*id);
                }
                for key in added_removed_keys {
                    project.stimulus.removed_instance_keys.retain(|k| k != key);
                }
                stimulus.restore(project);
            }
            Self::RenameNode {
                graph,
                id,
                old_name,
                migrated,
                ..
            } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                g.nodes.get_mut(id).expect("node exists").name = old_name.clone();
                g.rebuild_name_index();
                migrate(project, migrated, true);
            }
            Self::SetParams {
                graph,
                id,
                old_params,
                old_ports,
                new_ports,
                removed_wires,
                prev_next_port,
                ..
            } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                undo_params(
                    g,
                    *id,
                    old_params,
                    old_ports,
                    new_ports,
                    removed_wires,
                    *prev_next_port,
                );
            }
            Self::UpdateNode {
                graph,
                id,
                old_name,
                migrated,
                old_params,
                old_ports,
                new_ports,
                removed_wires,
                prev_next_port,
                ..
            } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                undo_params(
                    g,
                    *id,
                    old_params,
                    old_ports,
                    new_ports,
                    removed_wires,
                    *prev_next_port,
                );
                let g = project.graphs.get_mut(graph).expect("graph exists");
                g.nodes.get_mut(id).expect("node exists").name = old_name.clone();
                g.rebuild_name_index();
                migrate(project, migrated, true);
            }
            Self::MoveNode { graph, id, old, .. } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                match old {
                    Some(p) => {
                        g.layout.positions.insert(*id, *p);
                    }
                    None => {
                        g.layout.positions.remove(id);
                    }
                }
            }
            Self::Connect {
                graph,
                id,
                prev_next_wire,
                ..
            } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                g.wires.remove(id);
                g.next_wire_id = *prev_next_wire;
            }
            Self::Disconnect { graph, id, wire } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                g.wires.insert(*id, wire.clone());
            }
            Self::CreateSubgraph {
                graph,
                prev_next_graph,
                ..
            } => {
                project.graphs.remove(graph);
                project.next_graph_id = *prev_next_graph;
            }
            Self::DeleteSubgraph {
                graph,
                snapshot,
                stimulus,
            } => {
                project.graphs.insert(*graph, snapshot.clone());
                stimulus.restore(project);
            }
            Self::InstantiateSubmodule {
                graph,
                id,
                ports,
                prev_next_node,
                prev_next_port,
                consumed_keys,
                ..
            } => {
                let g = project.graphs.get_mut(graph).expect("graph exists");
                erase_node(g, *id, ports);
                g.next_node_id = *prev_next_node;
                g.next_port_id = *prev_next_port;
                for (i, key) in consumed_keys {
                    project
                        .stimulus
                        .removed_instance_keys
                        .insert(*i, key.clone());
                }
            }
            Self::Encapsulate {
                parent,
                child,
                prev_parent,
                prev_next_graph,
                migrated,
                ..
            } => {
                project.graphs.remove(child);
                let g = project.graphs.get_mut(parent).expect("graph exists");
                *g = prev_parent.as_ref().clone();
                project.next_graph_id = *prev_next_graph;
                migrate(project, migrated, true);
            }
            Self::SetStimulus { path, old, new } => {
                new.remove(project, path);
                if let Some(old) = old {
                    old.insert(project, path);
                }
            }
            Self::DropRemovedKey { index, key } => {
                project
                    .stimulus
                    .removed_instance_keys
                    .insert(*index, key.clone());
            }
        }
    }

    fn changed_ids(&self) -> Vec<EntityRef> {
        match self {
            Self::AddNode {
                graph, id, ports, ..
            }
            | Self::InstantiateSubmodule {
                graph, id, ports, ..
            } => {
                let mut v = vec![EntityRef::Graph(*graph), EntityRef::Node(*id)];
                v.extend(ports.iter().map(|(pid, _)| EntityRef::Port(*pid)));
                v
            }
            Self::RemoveNode {
                graph,
                id,
                ports,
                wires,
                ..
            } => {
                let mut v = vec![EntityRef::Graph(*graph), EntityRef::Node(*id)];
                v.extend(ports.iter().map(|(pid, _)| EntityRef::Port(*pid)));
                v.extend(wires.iter().map(|(wid, _)| EntityRef::Wire(*wid)));
                v
            }
            Self::RenameNode { graph, id, .. }
            | Self::SetParams { graph, id, .. }
            | Self::UpdateNode { graph, id, .. }
            | Self::MoveNode { graph, id, .. } => {
                vec![EntityRef::Graph(*graph), EntityRef::Node(*id)]
            }
            Self::Connect { graph, id, .. } | Self::Disconnect { graph, id, .. } => {
                vec![EntityRef::Graph(*graph), EntityRef::Wire(*id)]
            }
            Self::CreateSubgraph { graph, .. } | Self::DeleteSubgraph { graph, .. } => {
                vec![EntityRef::Graph(*graph)]
            }
            Self::Encapsulate { parent, child, .. } => {
                vec![EntityRef::Graph(*parent), EntityRef::Graph(*child)]
            }
            Self::SetStimulus { .. } | Self::DropRemovedKey { .. } => Vec::new(),
        }
    }
}

/// 一次封装要落进 `CommandHistory` 的全部数据：两份父图快照、新子图、新实例 id、激励键迁移表。
///
/// 用整图快照而不是逐条增量，是为了让 §7.1 的「严格等价」由构造保证——`undo` 就是把快照换回去。
struct Encapsulation {
    inst: NodeId,
    prev_parent: CircuitGraph,
    next_parent: CircuitGraph,
    next_child: CircuitGraph,
    migrated: Vec<(Slot, InstancePath, InstancePath)>,
}

/// 封装时新边界节点的落点间距：横向让开被迁入的节点，纵向按槽位铺开。
const ENC_GAP_X: f32 = 140.0;
const ENC_STEP_Y: f32 = 60.0;

/// 一条跨界连线：`inside` 是组内那一端的 `(节点, 端口)`，`leaves` 表示信号离开组。
struct Crossing {
    wire: WireId,
    inside: (NodeId, PortId),
    leaves: bool,
    width: u32,
    port_kind: PortKind,
    counterpart: String,
    boundary: String,
}

impl Encapsulation {
    fn build(
        project: &Project,
        parent: GraphId,
        picked: &[NodeId],
        child: GraphId,
        name: &str,
    ) -> Self {
        let g = &project.graphs[&parent];
        let set: HashSet<NodeId> = picked.iter().copied().collect();
        let prev_parent = g.clone();
        let mut sub = CircuitGraph::new(child, name);
        for id in picked {
            let n = &g.nodes[id];
            sub.nodes.insert(*id, n.clone());
            for pid in &n.ports {
                if let Some(p) = g.ports.get(pid) {
                    sub.ports.insert(*pid, p.clone());
                }
            }
            if let Some(pos) = g.layout.positions.get(id) {
                sub.layout.positions.insert(*id, *pos);
            }
            if g.layout.collapsed.contains(id) {
                sub.layout.collapsed.insert(*id);
            }
        }

        let mut crossings: Vec<Crossing> = Vec::new();
        let mut moved_wires: Vec<WireId> = Vec::new();
        for (wid, w) in sorted_wires(g, |_| true) {
            let fin = set.contains(&w.from.0);
            let tin = set.contains(&w.to.0);
            if fin && tin {
                sub.wires.insert(wid, w.clone());
                moved_wires.push(wid);
            } else if fin != tin {
                let (inside, leaves) = if fin { (w.from, true) } else { (w.to, false) };
                let outside = if leaves { w.to.0 } else { w.from.0 };
                crossings.push(Crossing {
                    wire: wid,
                    inside,
                    leaves,
                    width: w.width,
                    port_kind: g.ports[&inside.1].kind,
                    counterpart: g.nodes[&outside].name.clone(),
                    boundary: String::new(),
                });
            }
        }
        bump_ids(&mut sub);

        let (min_x, min_y, max_x, max_y) = extent(g, picked);
        let mut taken: HashSet<String> = sub.nodes.values().map(|n| n.name.clone()).collect();
        for (slot, c) in crossings.iter_mut().enumerate() {
            let kind = if c.leaves {
                NodeKind::Output
            } else {
                NodeKind::Input
            };
            let params = PrimitiveParams::Boundary {
                port_kind: c.port_kind,
            };
            let bid = sub.next_node_id;
            // 只改默认位宽，名字 / 方向 / 槽位顺序一律以 §6.2.1 的形状表为准。
            let mut specs = port_specs(&HashMap::new(), kind, &params);
            specs[0].width = c.width;
            let ports = make_ports(specs, bid, sub.next_port_id);
            let bp = ports[0].0;
            sub.next_node_id += 1;
            sub.next_port_id += 1;
            c.boundary = unique_name(&mut taken, &c.counterpart);
            insert_node(
                &mut sub,
                bid,
                &Node {
                    kind,
                    name: c.boundary.clone(),
                    ports: SmallVec::from_vec(vec![bp]),
                    params,
                },
                &ports,
            );
            let inner = if c.leaves {
                Wire {
                    from: c.inside,
                    to: (bid, bp),
                    width: c.width,
                }
            } else {
                Wire {
                    from: (bid, bp),
                    to: c.inside,
                    width: c.width,
                }
            };
            sub.wires.insert(sub.next_wire_id, inner);
            sub.next_wire_id += 1;
            let x = if c.leaves {
                max_x + ENC_GAP_X
            } else {
                min_x - ENC_GAP_X
            };
            sub.layout
                .positions
                .insert(bid, [x, min_y + slot as f32 * ENC_STEP_Y]);
        }

        let mut next_parent = prev_parent.clone();
        for wid in &moved_wires {
            next_parent.wires.remove(wid);
        }
        for id in picked {
            let ports: Vec<PortId> = next_parent.nodes[id].ports.iter().copied().collect();
            next_parent.nodes.remove(id);
            for pid in ports {
                next_parent.ports.remove(&pid);
            }
            next_parent.layout.positions.remove(id);
            next_parent.layout.collapsed.remove(id);
        }

        let specs = {
            let mut graphs = HashMap::new();
            graphs.insert(child, sub.clone());
            port_specs(
                &graphs,
                NodeKind::Submodule(crate::graph::SubmoduleRef { graph: child }),
                &PrimitiveParams::None,
            )
        };
        let inst = next_parent.next_node_id;
        let ports = make_ports(specs, inst, next_parent.next_port_id);
        let by_name: HashMap<String, PortId> = ports
            .iter()
            .map(|(pid, p)| (p.name.clone(), *pid))
            .collect();
        for c in &crossings {
            let ip = by_name[&c.boundary];
            let w = next_parent.wires.get_mut(&c.wire).expect("wire exists");
            if c.leaves {
                w.from = (inst, ip);
            } else {
                w.to = (inst, ip);
            }
        }
        next_parent.next_node_id = inst + 1;
        next_parent.next_port_id = ports
            .last()
            .map_or(prev_parent.next_port_id, |(p, _)| p + 1);
        insert_node(
            &mut next_parent,
            inst,
            &Node {
                kind: NodeKind::Submodule(crate::graph::SubmoduleRef { graph: child }),
                name: name.into(),
                ports: ports.iter().map(|(pid, _)| *pid).collect(),
                params: PrimitiveParams::None,
            },
            &ports,
        );
        next_parent
            .layout
            .positions
            .insert(inst, [(min_x + max_x) / 2.0, (min_y + max_y) / 2.0]);

        let mut migrated: Vec<(Slot, InstancePath, InstancePath)> = Vec::new();
        for (slot, key) in stimulus_keys(project) {
            for id in picked {
                for p in instance_paths(project, parent, &g.nodes[id].name) {
                    if has_prefix(&key, &p) {
                        let mut to = key.clone();
                        to.0.insert(p.0.len() - 1, name.to_owned());
                        migrated.push((slot, key.clone(), to));
                    }
                }
            }
        }
        migrated.sort_by_key(|a| (a.0, a.1.to_string()));

        Self {
            inst,
            prev_parent,
            next_parent,
            next_child: sub,
            migrated,
        }
    }
}

/// 图上现有的最大 id 抬到计数器之上，新建实体才不会撞上进来的节点。
fn bump_ids(g: &mut CircuitGraph) {
    if let Some(m) = g.nodes.keys().max() {
        g.next_node_id = g.next_node_id.max(m + 1);
    }
    if let Some(m) = g.ports.keys().max() {
        g.next_port_id = g.next_port_id.max(m + 1);
    }
    if let Some(m) = g.wires.keys().max() {
        g.next_wire_id = g.next_wire_id.max(m + 1);
    }
    g.rebuild_name_index();
}

/// 被选中那组节点在布局上的外接矩形；没有布局数据时退化成原点。
fn extent(g: &CircuitGraph, picked: &[NodeId]) -> (f32, f32, f32, f32) {
    let pos: Vec<[f32; 2]> = picked
        .iter()
        .filter_map(|id| g.layout.positions.get(id).copied())
        .collect();
    if pos.is_empty() {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let at = |col: usize, max: bool| {
        let (init, fold): (f32, fn(f32, f32) -> f32) = if max {
            (f32::NEG_INFINITY, f32::max)
        } else {
            (f32::INFINITY, f32::min)
        };
        pos.iter().fold(init, |acc, p| fold(acc, p[col]))
    };
    (at(0, false), at(1, false), at(0, true), at(1, true))
}

/// 基名撞车时加 `_2`、`_3`……直到在本图内唯一（同图重名会撞 §7.6 的 duplicate node name）。
fn unique_name(taken: &mut HashSet<String>, base: &str) -> String {
    let mut cand = base.to_owned();
    let mut n = 2;
    while !taken.insert(cand.clone()) {
        cand = format!("{base}_{n}");
        n += 1;
    }
    cand
}

struct RenameParts {
    old_name: String,
    new_name: String,
    migrated: Vec<(Slot, InstancePath, InstancePath)>,
}

struct ParamsParts {
    old_params: PrimitiveParams,
    new_params: PrimitiveParams,
    old_ports: Vec<(PortId, Port)>,
    new_ports: Vec<(PortId, Port)>,
    removed_wires: Vec<(WireId, Wire)>,
    prev_next_port: u64,
    new_next_port: u64,
}

pub struct GraphEditor<'a> {
    project: &'a mut Project,
    history: &'a mut CommandHistory,
    revision: &'a mut u64,
    diagnostics: &'a mut Vec<Diagnostic>,
}

impl<'a> GraphEditor<'a> {
    pub fn new(
        project: &'a mut Project,
        history: &'a mut CommandHistory,
        revision: &'a mut u64,
        diagnostics: &'a mut Vec<Diagnostic>,
    ) -> Self {
        Self {
            project,
            history,
            revision,
            diagnostics,
        }
    }

    pub fn add_node(
        &mut self,
        graph: GraphId,
        kind: NodeKind,
        name: &str,
        params: PrimitiveParams,
    ) -> Result<NodeId, EditError> {
        let (id, prev_next_port) = {
            let g = self
                .project
                .graphs
                .get(&graph)
                .ok_or(EditError::UnknownGraph(graph))?;
            (g.next_node_id, g.next_port_id)
        };
        let ports = make_ports(
            port_specs(&self.project.graphs, kind, &params),
            id,
            prev_next_port,
        );
        let node = Node {
            kind,
            name: name.into(),
            ports: ports.iter().map(|(pid, _)| *pid).collect(),
            params,
        };
        let cmd = EditCommand::AddNode {
            graph,
            id,
            node,
            ports,
            prev_next_node: id,
            prev_next_port,
        };
        self.commit(cmd, Change::NodeAdded { graph, id })?;
        Ok(id)
    }

    pub fn remove_node(&mut self, graph: GraphId, id: NodeId) -> Result<(), EditError> {
        let (node, ports, wires, pos, collapsed) = {
            let g = self
                .project
                .graphs
                .get(&graph)
                .ok_or(EditError::UnknownGraph(graph))?;
            let node = g.nodes.get(&id).ok_or(EditError::UnknownNode(id))?.clone();
            let ports = node
                .ports
                .iter()
                .filter_map(|pid| g.ports.get(pid).map(|p| (*pid, p.clone())))
                .collect();
            let wires = sorted_wires(g, |w| w.from.0 == id || w.to.0 == id);
            (
                node,
                ports,
                wires,
                g.layout.positions.get(&id).copied(),
                g.layout.collapsed.contains(&id),
            )
        };
        let paths = instance_paths(self.project, graph, &node.name);
        let stimulus = snapshot_stimulus(self.project, &paths);
        let added_removed_keys = match node.kind {
            NodeKind::Submodule(r) => paths
                .iter()
                .map(|p| RemovedInstanceKey {
                    path: p.clone(),
                    graph: r.graph,
                })
                .collect(),
            _ => Vec::new(),
        };
        let cmd = EditCommand::RemoveNode {
            graph,
            id,
            node,
            ports,
            wires,
            pos,
            collapsed,
            stimulus,
            added_removed_keys,
        };
        self.commit(cmd, Change::NodeRemoved { graph, id })
    }

    pub fn rename_node(
        &mut self,
        graph: GraphId,
        id: NodeId,
        new_name: &str,
    ) -> Result<(), EditError> {
        let Some(parts) = self.prepare_rename(graph, id, new_name)? else {
            return Ok(());
        };
        let cmd = EditCommand::RenameNode {
            graph,
            id,
            old_name: parts.old_name,
            new_name: parts.new_name.clone(),
            migrated: parts.migrated,
        };
        self.commit(
            cmd,
            Change::NodeRenamed {
                graph,
                id,
                new_name: parts.new_name,
            },
        )
    }

    pub fn update_node(
        &mut self,
        graph: GraphId,
        id: NodeId,
        new_name: &str,
        params: PrimitiveParams,
    ) -> Result<(), EditError> {
        let Some(rename) = self.prepare_rename(graph, id, new_name)? else {
            return self.set_params(graph, id, params);
        };
        let ParamsParts {
            old_params,
            new_params,
            old_ports,
            new_ports,
            removed_wires,
            prev_next_port,
            new_next_port,
        } = self.prepare_params(graph, id, params)?;
        let cmd = EditCommand::UpdateNode {
            graph,
            id,
            old_name: rename.old_name,
            new_name: rename.new_name.clone(),
            migrated: rename.migrated,
            old_params,
            new_params,
            old_ports,
            new_ports,
            removed_wires,
            prev_next_port,
            new_next_port,
        };
        self.commit(
            cmd,
            Change::NodeRenamed {
                graph,
                id,
                new_name: rename.new_name,
            },
        )
    }

    pub fn set_params(
        &mut self,
        graph: GraphId,
        id: NodeId,
        params: PrimitiveParams,
    ) -> Result<(), EditError> {
        let ParamsParts {
            old_params,
            new_params,
            old_ports,
            new_ports,
            removed_wires,
            prev_next_port,
            new_next_port,
        } = self.prepare_params(graph, id, params)?;
        let cmd = EditCommand::SetParams {
            graph,
            id,
            old_params,
            new_params,
            old_ports,
            new_ports,
            removed_wires,
            prev_next_port,
            new_next_port,
        };
        self.commit(cmd, Change::ParamsSet { graph, id })
    }

    fn prepare_rename(
        &mut self,
        graph: GraphId,
        id: NodeId,
        new_name: &str,
    ) -> Result<Option<RenameParts>, EditError> {
        let old_name = {
            let g = self
                .project
                .graphs
                .get(&graph)
                .ok_or(EditError::UnknownGraph(graph))?;
            g.nodes
                .get(&id)
                .ok_or(EditError::UnknownNode(id))?
                .name
                .clone()
        };
        if old_name == new_name {
            return Ok(None);
        }
        let paths = instance_paths(self.project, graph, &old_name);
        let mut migrated: Vec<(Slot, InstancePath, InstancePath)> = Vec::new();
        for (slot, key) in stimulus_keys(self.project) {
            if let Some(prefix) = paths.iter().find(|p| has_prefix(&key, p)) {
                let mut to = key.clone();
                to.0[prefix.0.len() - 1] = new_name.to_owned();
                migrated.push((slot, key, to));
            }
        }
        migrated.sort_by_key(|a| (a.0, a.1.to_string()));
        if let Some(d) = migration_conflict(self.project, &migrated) {
            return Err(self.reject(d));
        }
        Ok(Some(RenameParts {
            old_name,
            new_name: new_name.into(),
            migrated,
        }))
    }

    fn prepare_params(
        &self,
        graph: GraphId,
        id: NodeId,
        params: PrimitiveParams,
    ) -> Result<ParamsParts, EditError> {
        let params = normalize_params(params);
        let (kind, old_params, old_ports, prev_next_port) = {
            let g = self
                .project
                .graphs
                .get(&graph)
                .ok_or(EditError::UnknownGraph(graph))?;
            let node = g.nodes.get(&id).ok_or(EditError::UnknownNode(id))?;
            let old_ports: Vec<(PortId, Port)> = node
                .ports
                .iter()
                .filter_map(|pid| g.ports.get(pid).map(|p| (*pid, p.clone())))
                .collect();
            (node.kind, node.params.clone(), old_ports, g.next_port_id)
        };
        let specs = port_specs(&self.project.graphs, kind, &params);
        let mut new_ports: Vec<(PortId, Port)> = Vec::new();
        let mut next = prev_next_port;
        for s in specs {
            let pid = match old_ports.iter().find(|(_, p)| p.name == s.name) {
                Some((pid, _)) => *pid,
                None => {
                    let pid = next;
                    next += 1;
                    pid
                }
            };
            new_ports.push((
                pid,
                Port {
                    node: id,
                    name: s.name,
                    direction: s.direction,
                    width: s.width,
                    kind: s.kind,
                },
            ));
        }
        let removed_wires = {
            let g = &self.project.graphs[&graph];
            let dropped: Vec<PortId> = old_ports
                .iter()
                .map(|(pid, _)| *pid)
                .filter(|pid| !new_ports.iter().any(|(np, _)| np == pid))
                .collect();
            sorted_wires(g, |w| {
                dropped.contains(&w.from.1) || dropped.contains(&w.to.1)
            })
        };
        Ok(ParamsParts {
            old_params,
            new_params: params,
            old_ports,
            new_ports,
            removed_wires,
            prev_next_port,
            new_next_port: next,
        })
    }

    pub fn move_node(
        &mut self,
        graph: GraphId,
        id: NodeId,
        pos: [f32; 2],
    ) -> Result<(), EditError> {
        let old = {
            let g = self
                .project
                .graphs
                .get(&graph)
                .ok_or(EditError::UnknownGraph(graph))?;
            if !g.nodes.contains_key(&id) {
                return Err(EditError::UnknownNode(id));
            }
            g.layout.positions.get(&id).copied()
        };
        let cmd = EditCommand::MoveNode {
            graph,
            id,
            old,
            new: pos,
        };
        self.commit(cmd, Change::NodeMoved { graph, id })
    }

    pub fn connect(
        &mut self,
        graph: GraphId,
        from: (NodeId, PortId),
        to: (NodeId, PortId),
    ) -> Result<WireId, EditError> {
        let (id, prev_next_wire, width) = {
            let g = self
                .project
                .graphs
                .get(&graph)
                .ok_or(EditError::UnknownGraph(graph))?;
            for (nid, pid) in [from, to] {
                match g.ports.get(&pid) {
                    Some(p) if p.node == nid => {}
                    _ => {
                        return Err(self.reject(Diagnostic::error(
                            DiagCode::Other,
                            format!("port {pid} does not belong to node {nid} in graph {graph}"),
                        )));
                    }
                }
            }
            (g.next_wire_id, g.next_wire_id, g.ports[&from.1].width)
        };
        let cmd = EditCommand::Connect {
            graph,
            id,
            wire: Wire { from, to, width },
            prev_next_wire,
        };
        self.commit(cmd, Change::WireAdded { graph, id })?;
        Ok(id)
    }

    pub fn disconnect(&mut self, graph: GraphId, wire: WireId) -> Result<(), EditError> {
        let w = {
            let g = self
                .project
                .graphs
                .get(&graph)
                .ok_or(EditError::UnknownGraph(graph))?;
            g.wires
                .get(&wire)
                .ok_or(EditError::UnknownWire(wire))?
                .clone()
        };
        let cmd = EditCommand::Disconnect {
            graph,
            id: wire,
            wire: w,
        };
        self.commit(cmd, Change::WireRemoved { graph, id: wire })
    }

    pub fn create_subgraph(&mut self, name: &str) -> Result<GraphId, EditError> {
        let id = self.project.next_graph_id;
        let cmd = EditCommand::CreateSubgraph {
            graph: id,
            snapshot: CircuitGraph::new(id, name),
            prev_next_graph: id,
        };
        self.commit(cmd, Change::SubgraphCreated { graph: id })?;
        Ok(id)
    }

    pub fn delete_subgraph(&mut self, graph: GraphId) -> Result<(), EditError> {
        if graph == self.project.root {
            return Err(self.reject(Diagnostic::error(
                DiagCode::ParamInvalid,
                "the root graph cannot be deleted",
            )));
        }
        let snapshot = self
            .project
            .graphs
            .get(&graph)
            .ok_or(EditError::UnknownGraph(graph))?
            .clone();
        let mut stimulus =
            snapshot_stimulus(self.project, &instance_paths_of_graph(self.project, graph));
        stimulus.removed = self
            .project
            .stimulus
            .removed_instance_keys
            .iter()
            .enumerate()
            .filter(|(_, k)| k.graph == graph)
            .map(|(i, k)| (i, k.clone()))
            .collect();
        let cmd = EditCommand::DeleteSubgraph {
            graph,
            snapshot,
            stimulus,
        };
        self.commit(cmd, Change::SubgraphDeleted { graph })
    }

    pub fn instantiate_submodule(
        &mut self,
        parent: GraphId,
        child: GraphId,
        name: &str,
    ) -> Result<NodeId, EditError> {
        if !self.project.graphs.contains_key(&parent) {
            return Err(EditError::UnknownGraph(parent));
        }
        if !self.project.graphs.contains_key(&child) {
            return Err(EditError::UnknownGraph(child));
        }
        let kind = NodeKind::Submodule(crate::graph::SubmoduleRef { graph: child });
        let (id, prev_next_port) = {
            let g = &self.project.graphs[&parent];
            (g.next_node_id, g.next_port_id)
        };
        let ports = make_ports(
            port_specs(&self.project.graphs, kind, &PrimitiveParams::None),
            id,
            prev_next_port,
        );
        let node = Node {
            kind,
            name: name.into(),
            ports: ports.iter().map(|(pid, _)| *pid).collect(),
            params: PrimitiveParams::None,
        };
        let paths = instance_paths(self.project, parent, name);
        let consumed_keys = self
            .project
            .stimulus
            .removed_instance_keys
            .iter()
            .enumerate()
            .filter(|(_, k)| k.graph == child && paths.iter().any(|p| p == &k.path))
            .map(|(i, k)| (i, k.clone()))
            .collect();
        let cmd = EditCommand::InstantiateSubmodule {
            graph: parent,
            id,
            node,
            ports,
            prev_next_node: id,
            prev_next_port,
            consumed_keys,
        };
        self.commit(cmd, Change::SubmoduleInstantiated { parent, id })?;
        Ok(id)
    }

    /// FR-GUI-18「封装子模块」：把 `ids` 那组节点切到新子图，父图原地留一个 `Submodule` 实例。
    ///
    /// 跨界连线的归属：连线**留在父图且 `WireId` 不变**，组内那一端改接新实例的对应端口，
    /// 腾出的位置由新建的边界 `Input` / `Output` 节点接管，并在子图内补一条连线。
    /// 完全落在组内的连线随节点迁入子图，`WireId` 同样不变。口径见 §6.2.1。
    pub fn encapsulate(
        &mut self,
        parent: GraphId,
        ids: &[NodeId],
        name: &str,
    ) -> Result<(GraphId, NodeId), EditError> {
        let mut picked: Vec<NodeId> = ids.to_vec();
        picked.sort_unstable();
        picked.dedup();
        if picked.is_empty() {
            return Err(self.reject(Diagnostic::error(
                DiagCode::ParamInvalid,
                "encapsulation needs at least one node",
            )));
        }
        let (missing, movable) = {
            let g = self
                .project
                .graphs
                .get(&parent)
                .ok_or(EditError::UnknownGraph(parent))?;
            (
                picked.iter().copied().find(|id| !g.nodes.contains_key(id)),
                picked.iter().find_map(|id| {
                    let n = g.nodes.get(id)?;
                    matches!(
                        n.kind,
                        NodeKind::Input
                            | NodeKind::Output
                            | NodeKind::Clock
                            | NodeKind::Reset
                            | NodeKind::Enable
                    )
                    .then(|| n.name.clone())
                }),
            )
        };
        if let Some(id) = missing {
            return Err(EditError::UnknownNode(id));
        }
        if let Some(node) = movable {
            return Err(self.reject(Diagnostic::error(
                DiagCode::ParamInvalid,
                format!("boundary and root-source node `{node}` cannot be encapsulated"),
            )));
        }

        let child = self.project.next_graph_id;
        let plan = Encapsulation::build(self.project, parent, &picked, child, name);
        if let Some(d) = migration_conflict(self.project, &plan.migrated) {
            return Err(self.reject(d));
        }
        let inst = plan.inst;
        let cmd = EditCommand::Encapsulate {
            parent,
            child,
            prev_parent: Box::new(plan.prev_parent),
            next_parent: Box::new(plan.next_parent),
            next_child: Box::new(plan.next_child),
            prev_next_graph: child,
            migrated: plan.migrated,
        };
        self.commit(cmd, Change::Encapsulated { parent, child })?;
        Ok((child, inst))
    }

    pub fn set_clock(&mut self, path: InstancePath, s: ClockStimulus) -> Result<(), EditError> {
        self.set_stimulus(path, StimulusEntry::Clock(s))
    }

    pub fn set_reset(&mut self, path: InstancePath, s: ResetStimulus) -> Result<(), EditError> {
        self.set_stimulus(path, StimulusEntry::Reset(s))
    }

    pub fn set_enable(&mut self, path: InstancePath, s: EnableStimulus) -> Result<(), EditError> {
        self.set_stimulus(path, StimulusEntry::Enable(s))
    }

    pub fn set_input(&mut self, path: InstancePath, value: LogicVec) -> Result<(), EditError> {
        self.set_stimulus(path, StimulusEntry::Input(value))
    }

    /// FR-GUI-24「恢复」：路径当前确实指向 `key.graph` 的实例时丢弃标记。
    /// 激励值不回填——删除时已随快照移除，恢复只表示「不再视为已删除」。
    pub fn recover_removed_key(&mut self, key: &RemovedInstanceKey) -> Result<(), EditError> {
        self.drop_removed_key(key, true)
    }

    /// FR-GUI-24「清理」：无条件丢弃标记。
    pub fn clear_removed_key(&mut self, key: &RemovedInstanceKey) -> Result<(), EditError> {
        self.drop_removed_key(key, false)
    }

    pub fn undo(&mut self) -> Result<(), EditError> {
        self.history.undo(self.project)?;
        *self.revision += 1;
        Ok(())
    }

    pub fn redo(&mut self) -> Result<(), EditError> {
        self.history.redo(self.project)?;
        *self.revision += 1;
        Ok(())
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    fn set_stimulus(&mut self, path: InstancePath, new: StimulusEntry) -> Result<(), EditError> {
        let old = {
            let s = &self.project.stimulus;
            match new.slot() {
                Slot::Clock => s.clock.get(&path).map(|v| StimulusEntry::Clock(v.clone())),
                Slot::Reset => s.reset.get(&path).map(|v| StimulusEntry::Reset(v.clone())),
                Slot::Enable => s
                    .enable
                    .get(&path)
                    .map(|v| StimulusEntry::Enable(v.clone())),
                Slot::Input => s.inputs.get(&path).map(|v| StimulusEntry::Input(v.clone())),
                Slot::Removed => None,
            }
        };
        let cmd = EditCommand::SetStimulus {
            path: path.clone(),
            old,
            new,
        };
        self.commit(cmd, Change::StimulusSet { path })
    }

    fn drop_removed_key(
        &mut self,
        key: &RemovedInstanceKey,
        require_instance: bool,
    ) -> Result<(), EditError> {
        let found = self
            .project
            .stimulus
            .removed_instance_keys
            .iter()
            .position(|k| k == key);
        let Some(index) = found else {
            return Err(self.reject(Diagnostic::error(
                DiagCode::ParamInvalid,
                format!("no removed instance key {} (graph {})", key.path, key.graph),
            )));
        };
        if require_instance && !self.has_matching_instance(key) {
            return Err(self.reject(Diagnostic::error(
                DiagCode::ParamInvalid,
                format!(
                    "removed instance key {} (graph {}) has no matching instance to recover",
                    key.path, key.graph
                ),
            )));
        }
        let cmd = EditCommand::DropRemovedKey {
            index,
            key: key.clone(),
        };
        self.commit(
            cmd,
            Change::StimulusSet {
                path: key.path.clone(),
            },
        )
    }

    /// §7.8 的匹配口径：路径解析到的节点必须是指向 `key.graph` 的 Submodule 实例。
    fn has_matching_instance(&self, key: &RemovedInstanceKey) -> bool {
        let Some((parent, id)) = self.project.resolve_path(&key.path) else {
            return false;
        };
        let Some(node) = self
            .project
            .graphs
            .get(&parent)
            .and_then(|g| g.nodes.get(&id))
        else {
            return false;
        };
        matches!(node.kind, NodeKind::Submodule(r) if r.graph == key.graph)
    }

    /// 先 apply 再校验，含 Error 时按快照回滚：对外等价于「校验通过才 apply」，
    /// 且让 `check_incremental_all` 能看到变更后的真实状态。
    fn commit(&mut self, cmd: EditCommand, change: Change) -> Result<(), EditError> {
        cmd.apply(self.project);
        let diags = validate::check_incremental_all(self.project, &change);
        let first_error = diags
            .iter()
            .find(|d| d.severity == Severity::Error)
            .cloned();
        self.diagnostics.extend(diags);
        match first_error {
            Some(d) => {
                cmd.undo(self.project);
                Err(EditError::Diagnostic(d))
            }
            None => {
                self.history.push(Box::new(cmd));
                *self.revision += 1;
                Ok(())
            }
        }
    }

    fn reject(&mut self, d: Diagnostic) -> EditError {
        self.diagnostics.push(d.clone());
        EditError::Diagnostic(d)
    }
}

fn sorted_wires(g: &CircuitGraph, keep: impl Fn(&Wire) -> bool) -> Vec<(WireId, Wire)> {
    let mut ids: Vec<WireId> = g.wires.keys().copied().collect();
    ids.sort_unstable();
    ids.into_iter()
        .filter(|id| keep(&g.wires[id]))
        .map(|id| (id, g.wires[&id].clone()))
        .collect()
}

fn stimulus_keys(project: &Project) -> Vec<(Slot, InstancePath)> {
    let s = &project.stimulus;
    let mut out: Vec<(Slot, InstancePath)> = s
        .clock
        .keys()
        .map(|k| (Slot::Clock, k.clone()))
        .chain(s.reset.keys().map(|k| (Slot::Reset, k.clone())))
        .chain(s.enable.keys().map(|k| (Slot::Enable, k.clone())))
        .chain(s.inputs.keys().map(|k| (Slot::Input, k.clone())))
        .chain(
            s.removed_instance_keys
                .iter()
                .map(|k| (Slot::Removed, k.path.clone())),
        )
        .collect();
    out.sort_by_key(|a| (a.0, a.1.to_string()));
    out
}

fn migration_conflict(
    project: &Project,
    migrated: &[(Slot, InstancePath, InstancePath)],
) -> Option<Diagnostic> {
    let sources: Vec<&InstancePath> = migrated.iter().map(|(_, from, _)| from).collect();
    for (slot, from, to) in migrated {
        if from == to || sources.contains(&to) {
            continue;
        }
        let s = &project.stimulus;
        let occupied = match slot {
            Slot::Clock => s.clock.contains_key(to),
            Slot::Reset => s.reset.contains_key(to),
            Slot::Enable => s.enable.contains_key(to),
            Slot::Input => s.inputs.contains_key(to),
            Slot::Removed => s.removed_instance_keys.iter().any(|k| k.path == *to),
        };
        if occupied {
            return Some(Diagnostic::error(
                DiagCode::ParamInvalid,
                format!("renaming to {to} collides with an existing stimulus key"),
            ));
        }
    }
    None
}

fn instance_paths_of_graph(project: &Project, graph: GraphId) -> Vec<InstancePath> {
    let mut stack = Vec::new();
    graph_prefixes(project, graph, &mut stack)
        .into_iter()
        .map(InstancePath)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::{Edge, SubmoduleRef};
    use crate::logic::Logic4;

    fn fixture() -> (Project, CommandHistory, u64, Vec<Diagnostic>) {
        let mut p = Project::default();
        p.graphs.insert(0, CircuitGraph::new(0, "top"));
        p.next_graph_id = 1;
        (p, CommandHistory::new(100), 0, Vec::new())
    }

    fn editor<'a>(
        p: &'a mut Project,
        h: &'a mut CommandHistory,
        r: &'a mut u64,
        d: &'a mut Vec<Diagnostic>,
    ) -> GraphEditor<'a> {
        GraphEditor::new(p, h, r, d)
    }

    fn boundary(pk: PortKind) -> PrimitiveParams {
        PrimitiveParams::Boundary { port_kind: pk }
    }

    fn dff_params(enable: bool) -> PrimitiveParams {
        PrimitiveParams::Dff {
            edge: Edge::Posedge,
            reset: ResetKind::None,
            enable,
            init: LogicVec::from_slice(&[Logic4::Zero]),
            reset_value: None,
        }
    }

    #[test]
    fn history_push_clears_redo_and_caps_depth() {
        let (mut p, mut h, mut r, mut d) = fixture();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            for i in 0..3 {
                e.add_node(0, NodeKind::Const, &format!("c{i}"), PrimitiveParams::None)
                    .unwrap();
            }
            e.undo().unwrap();
            assert!(e.can_redo());
            e.add_node(0, NodeKind::Const, "fresh", PrimitiveParams::None)
                .unwrap();
            assert!(!e.can_redo());
        }
        assert_eq!(h.len(), 3);
    }

    #[test]
    fn history_drops_oldest_beyond_max_depth() {
        let (mut p, _, mut r, mut d) = fixture();
        let mut h = CommandHistory::new(3);
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            for i in 0..10 {
                e.add_node(0, NodeKind::Const, &format!("c{i}"), PrimitiveParams::None)
                    .unwrap();
            }
        }
        assert_eq!(h.len(), 3);
        assert_eq!(p.graphs[&0].nodes.len(), 10);
        assert!(matches!(h.redo(&mut p), Err(EditError::HistoryEmpty)));
        for _ in 0..3 {
            h.undo(&mut p).unwrap();
        }
        assert_eq!(p.graphs[&0].nodes.len(), 7);
        assert!(matches!(h.undo(&mut p), Err(EditError::HistoryEmpty)));
        h.clear();
        assert!(!h.can_undo() && !h.can_redo() && h.is_empty());
    }

    #[test]
    fn empty_history_undo_redo_is_history_empty() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let mut e = editor(&mut p, &mut h, &mut r, &mut d);
        assert!(matches!(e.undo(), Err(EditError::HistoryEmpty)));
        assert!(matches!(e.redo(), Err(EditError::HistoryEmpty)));
        assert_eq!(r, 0);
    }

    #[test]
    fn revision_increments_on_apply_undo_and_redo() {
        let (mut p, mut h, mut r, mut d) = fixture();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
                .unwrap();
            assert_eq!(*e.revision, 1);
            e.undo().unwrap();
            assert_eq!(*e.revision, 2);
            e.redo().unwrap();
            assert_eq!(*e.revision, 3);
        }
    }

    #[test]
    fn rejected_edit_does_not_apply_or_bump_revision() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let sub = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.create_subgraph("sub").unwrap()
        };
        let before = p.clone();
        let err = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.add_node(sub, NodeKind::Clock, "c", PrimitiveParams::None)
                .unwrap_err()
        };
        assert!(
            matches!(err, EditError::Diagnostic(ref dg) if dg.code == DiagCode::SourceNodeNotRoot)
        );
        assert_eq!(p, before);
        assert_eq!(r, 1);
        assert_eq!(h.len(), 1);
        assert!(d.iter().any(|x| x.code == DiagCode::SourceNodeNotRoot));
    }

    #[test]
    fn add_node_creates_named_ports() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let id = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.add_node(0, NodeKind::Add, "sum", PrimitiveParams::None)
                .unwrap()
        };
        let g = &p.graphs[&0];
        let names: Vec<&str> = g.nodes[&id]
            .ports
            .iter()
            .map(|pid| g.ports[pid].name.as_str())
            .collect();
        assert_eq!(names, ["Add.in0", "Add.in1", "Add.out"]);
        assert_eq!(g.next_node_id, id + 1);
        assert_eq!(g.next_port_id, 3);
    }

    #[test]
    fn add_remove_node_is_strictly_equivalent() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let (a, b) = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let a = e
                .add_node(
                    0,
                    NodeKind::Const,
                    "a",
                    PrimitiveParams::Const(LogicVec::from_slice(&[Logic4::One])),
                )
                .unwrap();
            let b = e
                .add_node(0, NodeKind::Not, "n", PrimitiveParams::None)
                .unwrap();
            let ao = e.project.graphs[&0].nodes[&a].ports[0];
            let bi = e.project.graphs[&0].nodes[&b].ports[0];
            e.connect(0, (a, ao), (b, bi)).unwrap();
            e.move_node(0, b, [3.0, 4.0]).unwrap();
            (a, b)
        };
        let before = p.clone();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.remove_node(0, b).unwrap();
        }
        assert!(!p.graphs[&0].nodes.contains_key(&b));
        assert!(p.graphs[&0].wires.is_empty());
        assert!(!p.graphs[&0].layout.positions.contains_key(&b));
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.undo().unwrap();
        }
        assert_eq!(p, before);
        let _ = a;
    }

    #[test]
    fn remove_submodule_instance_keeps_child_graph() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let (sub, inst) = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let sub = e.create_subgraph("child").unwrap();
            e.add_node(sub, NodeKind::Input, "d", boundary(PortKind::Data))
                .unwrap();
            let inst = e.instantiate_submodule(0, sub, "u0").unwrap();
            (sub, inst)
        };
        assert_eq!(p.graphs[&0].nodes[&inst].ports.len(), 1);
        let before = p.clone();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.remove_node(0, inst).unwrap();
        }
        assert!(p.graphs.contains_key(&sub));
        assert_eq!(
            p.stimulus.removed_instance_keys,
            vec![RemovedInstanceKey {
                path: InstancePath::root("u0"),
                graph: sub
            }]
        );
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.undo().unwrap();
        }
        assert_eq!(p, before);
        assert!(p.stimulus.removed_instance_keys.is_empty());
    }

    #[test]
    fn re_instantiating_consumes_matching_removed_key() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let sub = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let sub = e.create_subgraph("child").unwrap();
            let inst = e.instantiate_submodule(0, sub, "u0").unwrap();
            e.remove_node(0, inst).unwrap();
            sub
        };
        assert_eq!(p.stimulus.removed_instance_keys.len(), 1);
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.instantiate_submodule(0, sub, "u0").unwrap();
        }
        assert!(p.stimulus.removed_instance_keys.is_empty());
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.instantiate_submodule(0, sub, "other").unwrap();
        }
        assert!(p.stimulus.removed_instance_keys.is_empty());
    }

    #[test]
    fn recovering_a_removed_key_needs_a_matching_instance() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let (sub, key) = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let sub = e.create_subgraph("child").unwrap();
            e.add_node(sub, NodeKind::Input, "d", boundary(PortKind::Data))
                .unwrap();
            let inst = e.instantiate_submodule(0, sub, "u0").unwrap();
            e.remove_node(0, inst).unwrap();
            (sub, p.stimulus.removed_instance_keys[0].clone())
        };
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            assert!(matches!(
                e.recover_removed_key(&key),
                Err(EditError::Diagnostic(_))
            ));
        }
        assert_eq!(p.stimulus.removed_instance_keys.len(), 1);
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            // add_node 不自动消费键：「恢复」就是为这条路径准备的入口。
            e.add_node(
                0,
                NodeKind::Submodule(SubmoduleRef { graph: sub }),
                "u0",
                PrimitiveParams::None,
            )
            .unwrap();
            e.recover_removed_key(&key).unwrap();
        }
        assert!(p.stimulus.removed_instance_keys.is_empty());
    }

    #[test]
    fn recovery_matches_graph_not_only_the_path() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let key = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let a = e.create_subgraph("a").unwrap();
            e.add_node(a, NodeKind::Input, "d", boundary(PortKind::Data))
                .unwrap();
            let inst = e.instantiate_submodule(0, a, "u0").unwrap();
            e.remove_node(0, inst).unwrap();
            let b = e.create_subgraph("b").unwrap();
            e.add_node(b, NodeKind::Input, "d", boundary(PortKind::Data))
                .unwrap();
            e.add_node(
                0,
                NodeKind::Submodule(SubmoduleRef { graph: b }),
                "u0",
                PrimitiveParams::None,
            )
            .unwrap();
            p.stimulus.removed_instance_keys[0].clone()
        };
        assert_eq!(key.graph, 1, "key 记录的是子图 a");
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            assert!(matches!(
                e.recover_removed_key(&key),
                Err(EditError::Diagnostic(_))
            ));
        }
        assert_eq!(p.stimulus.removed_instance_keys.len(), 1);
    }

    #[test]
    fn clearing_a_removed_key_is_unconditional_and_undoable() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let key = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let sub = e.create_subgraph("child").unwrap();
            let inst = e.instantiate_submodule(0, sub, "u0").unwrap();
            e.remove_node(0, inst).unwrap();
            p.stimulus.removed_instance_keys[0].clone()
        };
        let before = p.clone();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.clear_removed_key(&key).unwrap();
        }
        assert!(p.stimulus.removed_instance_keys.is_empty());
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.undo().unwrap();
        }
        assert_eq!(p, before);
        assert_eq!(p.stimulus.removed_instance_keys, vec![key]);
    }

    #[test]
    fn dropping_an_unrecorded_key_is_rejected() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let key = RemovedInstanceKey {
            path: InstancePath::root("u0"),
            graph: 7,
        };
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            assert!(matches!(
                e.clear_removed_key(&key),
                Err(EditError::Diagnostic(_))
            ));
            assert!(matches!(
                e.recover_removed_key(&key),
                Err(EditError::Diagnostic(_))
            ));
        }
        assert!(p.stimulus.removed_instance_keys.is_empty());
    }

    #[test]
    fn rename_migrates_stimulus_keys_and_undo_restores() {
        let (mut p, mut h, mut r, mut d) = fixture();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.add_node(0, NodeKind::Clock, "c", PrimitiveParams::None)
                .unwrap();
            e.set_clock(
                InstancePath::root("c"),
                ClockStimulus {
                    period_cycles: 2,
                    primary: true,
                    running: true,
                },
            )
            .unwrap();
        }
        let before = p.clone();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.rename_node(0, 0, "clk_src").unwrap();
        }
        assert!(p
            .stimulus
            .clock
            .contains_key(&InstancePath::root("clk_src")));
        assert!(!p.stimulus.clock.contains_key(&InstancePath::root("c")));
        assert_eq!(p.graphs[&0].name_index["clk_src"], 0);
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.undo().unwrap();
        }
        assert_eq!(p, before);
    }

    #[test]
    fn rejected_update_restores_name_params_and_stimulus() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let id = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let id = e
                .add_node(0, NodeKind::Input, "d", boundary(PortKind::Data))
                .unwrap();
            e.set_input(
                InstancePath::root("d"),
                LogicVec::from_slice(&[Logic4::One]),
            )
            .unwrap();
            id
        };
        let before = p.clone();
        let revision = r;
        let history_len = h.len();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let err = e
                .update_node(0, id, "renamed", boundary(PortKind::Clock))
                .unwrap_err();
            assert!(matches!(
                err,
                EditError::Diagnostic(ref diag) if diag.code == DiagCode::ParamInvalid
            ));
        }
        assert_eq!(p, before, "校验失败须回滚改名、参数和激励键迁移");
        assert_eq!(r, revision);
        assert_eq!(h.len(), history_len);
    }

    #[test]
    fn submodule_rename_migrates_whole_subtree() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let sub = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let sub = e.create_subgraph("child").unwrap();
            let din = e
                .add_node(sub, NodeKind::Input, "d", boundary(PortKind::Data))
                .unwrap();
            e.instantiate_submodule(0, sub, "u0").unwrap();
            let _ = din;
            e.set_input(
                InstancePath(vec!["u0".into(), "d".into()]),
                LogicVec::from_slice(&[Logic4::One]),
            )
            .unwrap();
            sub
        };
        let before = p.clone();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let inst = e.project.graphs[&0].name_index["u0"];
            e.rename_node(0, inst, "u1").unwrap();
        }
        assert!(p
            .stimulus
            .inputs
            .contains_key(&InstancePath(vec!["u1".into(), "d".into()])));
        assert!(!p
            .stimulus
            .inputs
            .contains_key(&InstancePath(vec!["u0".into(), "d".into()])));
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.undo().unwrap();
        }
        assert_eq!(p, before);
        let _ = sub;
    }

    #[test]
    fn rename_to_existing_name_is_rejected() {
        let (mut p, mut h, mut r, mut d) = fixture();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.add_node(0, NodeKind::Const, "a", PrimitiveParams::None)
                .unwrap();
            e.add_node(0, NodeKind::Const, "b", PrimitiveParams::None)
                .unwrap();
        }
        let before = p.clone();
        let err = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.rename_node(0, 0, "b").unwrap_err()
        };
        assert!(matches!(err, EditError::Diagnostic(_)));
        assert_eq!(p, before);
    }

    #[test]
    fn set_params_normalizes_and_resizes_dff_ports() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let id = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.add_node(0, NodeKind::Dff, "f", dff_params(false))
                .unwrap()
        };
        assert_eq!(p.graphs[&0].nodes[&id].ports.len(), 3);
        let before = p.clone();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.set_params(
                0,
                id,
                PrimitiveParams::Dff {
                    edge: Edge::Posedge,
                    reset: ResetKind::Sync,
                    enable: false,
                    init: LogicVec::from_slice(&[Logic4::Zero, Logic4::Zero]),
                    reset_value: Some(LogicVec::from_slice(&[Logic4::Zero, Logic4::Zero])),
                },
            )
            .unwrap();
        }
        let g = &p.graphs[&0];
        assert_eq!(g.nodes[&id].ports.len(), 4);
        assert!(matches!(
            &g.nodes[&id].params,
            PrimitiveParams::Dff {
                reset_value: None,
                ..
            }
        ));
        assert_eq!(g.ports[&g.nodes[&id].ports[0]].width, 2);
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.undo().unwrap();
        }
        assert_eq!(p, before);
    }

    #[test]
    fn set_params_rejects_x_lut_table() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let id = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.add_node(
                0,
                NodeKind::Lut,
                "t",
                PrimitiveParams::Lut {
                    n_inputs: 1,
                    table: vec![Logic4::Zero, Logic4::One],
                },
            )
            .unwrap()
        };
        let before = p.clone();
        let err = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.set_params(
                0,
                id,
                PrimitiveParams::Lut {
                    n_inputs: 1,
                    table: vec![Logic4::Zero, Logic4::X],
                },
            )
            .unwrap_err()
        };
        assert!(
            matches!(err, EditError::Diagnostic(ref dg) if dg.code == DiagCode::LutXTableUnsupported)
        );
        assert_eq!(p, before);
    }

    #[test]
    fn connect_enforces_width_and_kind_matrix() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let (c, n, wide) = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let c = e
                .add_node(
                    0,
                    NodeKind::Const,
                    "c",
                    PrimitiveParams::Const(LogicVec::from_slice(&[Logic4::One])),
                )
                .unwrap();
            let n = e
                .add_node(0, NodeKind::Not, "n", PrimitiveParams::None)
                .unwrap();
            let wide = e
                .add_node(
                    0,
                    NodeKind::Const,
                    "w",
                    PrimitiveParams::Const(LogicVec::from_slice(&[Logic4::One, Logic4::Zero])),
                )
                .unwrap();
            (c, n, wide)
        };
        let g = &p.graphs[&0];
        let co = g.nodes[&c].ports[0];
        let ni = g.nodes[&n].ports[0];
        let wo = g.nodes[&wide].ports[0];
        let before = p.clone();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let err = e.connect(0, (wide, wo), (n, ni)).unwrap_err();
            assert!(
                matches!(err, EditError::Diagnostic(ref dg) if dg.code == DiagCode::WidthMismatch)
            );
        }
        assert_eq!(p, before);
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.connect(0, (c, co), (n, ni)).unwrap();
            e.disconnect(0, 0).unwrap();
            e.undo().unwrap();
            e.undo().unwrap();
        }
        assert_eq!(p, before);
    }

    #[test]
    fn clock_to_data_only_allowed_for_observers() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let (clk, not, out) = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let clk = e
                .add_node(0, NodeKind::Clock, "c", PrimitiveParams::None)
                .unwrap();
            let not = e
                .add_node(0, NodeKind::Not, "n", PrimitiveParams::None)
                .unwrap();
            let out = e
                .add_node(0, NodeKind::Output, "q", boundary(PortKind::Data))
                .unwrap();
            (clk, not, out)
        };
        let g = &p.graphs[&0];
        let co = g.nodes[&clk].ports[0];
        let ni = g.nodes[&not].ports[0];
        let oi = g.nodes[&out].ports[0];
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let err = e.connect(0, (clk, co), (not, ni)).unwrap_err();
            assert!(
                matches!(err, EditError::Diagnostic(ref dg) if dg.code == DiagCode::ParamInvalid)
            );
            e.connect(0, (clk, co), (out, oi)).unwrap();
        }
    }

    #[test]
    fn delete_subgraph_rejected_while_referenced() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let sub = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let sub = e.create_subgraph("child").unwrap();
            e.instantiate_submodule(0, sub, "u0").unwrap();
            sub
        };
        let before = p.clone();
        let err = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.delete_subgraph(sub).unwrap_err()
        };
        assert!(
            matches!(err, EditError::Diagnostic(ref dg) if dg.code == DiagCode::SubgraphReferenced)
        );
        assert!(err.to_string().contains("u0"));
        assert_eq!(p, before);
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let inst = e.project.graphs[&0].name_index["u0"];
            e.remove_node(0, inst).unwrap();
            e.delete_subgraph(sub).unwrap();
            e.undo().unwrap();
        }
        assert!(p.graphs.contains_key(&sub));
    }

    #[test]
    fn delete_subgraph_cascades_removed_keys() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let sub = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let sub = e.create_subgraph("child").unwrap();
            let inst = e.instantiate_submodule(0, sub, "u0").unwrap();
            e.remove_node(0, inst).unwrap();
            sub
        };
        assert_eq!(p.stimulus.removed_instance_keys.len(), 1);
        let before = p.clone();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.delete_subgraph(sub).unwrap();
        }
        assert!(p.stimulus.removed_instance_keys.is_empty());
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.undo().unwrap();
        }
        assert_eq!(p, before);
    }

    #[test]
    fn second_primary_clock_is_rejected() {
        let (mut p, mut h, mut r, mut d) = fixture();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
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
        let before = p.clone();
        let err = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.set_clock(
                InstancePath::root("b"),
                ClockStimulus {
                    period_cycles: 1,
                    primary: true,
                    running: true,
                },
            )
            .unwrap_err()
        };
        assert!(
            matches!(err, EditError::Diagnostic(ref dg) if dg.code == DiagCode::PrimaryClockConflict)
        );
        assert_eq!(p, before);
    }

    #[test]
    fn root_boundary_reserved_name_is_rejected() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let before = p.clone();
        let err = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.add_node(0, NodeKind::Input, "clk", boundary(PortKind::Data))
                .unwrap_err()
        };
        assert!(matches!(err, EditError::Diagnostic(ref dg) if dg.code == DiagCode::ParamInvalid));
        assert_eq!(p, before);
    }

    #[test]
    fn stimulus_set_undo_restores_previous_value() {
        let (mut p, mut h, mut r, mut d) = fixture();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.add_node(0, NodeKind::Input, "d", boundary(PortKind::Data))
                .unwrap();
            e.set_input(
                InstancePath::root("d"),
                LogicVec::from_slice(&[Logic4::Zero]),
            )
            .unwrap();
        }
        let before = p.clone();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.set_input(
                InstancePath::root("d"),
                LogicVec::from_slice(&[Logic4::One]),
            )
            .unwrap();
            e.undo().unwrap();
        }
        assert_eq!(p, before);
    }

    #[test]
    fn unknown_ids_are_reported() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let mut e = editor(&mut p, &mut h, &mut r, &mut d);
        assert!(matches!(
            e.add_node(9, NodeKind::Const, "c", PrimitiveParams::None),
            Err(EditError::UnknownGraph(9))
        ));
        assert!(matches!(
            e.remove_node(0, 9),
            Err(EditError::UnknownNode(9))
        ));
        assert!(matches!(e.disconnect(0, 9), Err(EditError::UnknownWire(9))));
        assert!(matches!(
            e.instantiate_submodule(0, 9, "u"),
            Err(EditError::UnknownGraph(9))
        ));
        assert_eq!(r, 0);
    }

    #[test]
    fn changed_ids_cover_touched_entities() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let mut e = editor(&mut p, &mut h, &mut r, &mut d);
        let id = e
            .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
            .unwrap();
        let cmd = EditCommand::AddNode {
            graph: 0,
            id,
            node: e.project.graphs[&0].nodes[&id].clone(),
            ports: vec![(0, e.project.graphs[&0].ports[&0].clone())],
            prev_next_node: 0,
            prev_next_port: 0,
        };
        assert_eq!(
            cmd.changed_ids(),
            vec![EntityRef::Graph(0), EntityRef::Node(id), EntityRef::Port(0)]
        );
        assert!(EditCommand::SetStimulus {
            path: InstancePath::root("x"),
            old: None,
            new: StimulusEntry::Enable(EnableStimulus { value: Logic4::One }),
        }
        .changed_ids()
        .is_empty());
        let _ = SubmoduleRef { graph: 0 };
    }

    #[test]
    fn hundred_step_undo_restores_original_project() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let original = p.clone();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            for i in 0..120 {
                e.add_node(0, NodeKind::Const, &format!("c{i}"), PrimitiveParams::None)
                    .unwrap();
            }
        }
        assert_eq!(h.len(), 100);
        for _ in 0..100 {
            h.undo(&mut p).unwrap();
        }
        assert_eq!(p.graphs[&0].nodes.len(), 20);
        assert!(!h.can_undo());
        for _ in 0..100 {
            h.redo(&mut p).unwrap();
        }
        assert_eq!(p.graphs[&0].nodes.len(), 120);
        assert_eq!(r, 120);
        let _ = original;
    }

    /// root：`Input a → And g → Not n → Output z`；封装 `{g, n}` 时 `g → n` 落在组内，另两根跨界。
    fn chain(e: &mut GraphEditor<'_>) -> [NodeId; 4] {
        let a = e
            .add_node(0, NodeKind::Input, "a", boundary(PortKind::Data))
            .unwrap();
        let g = e
            .add_node(0, NodeKind::And, "g", PrimitiveParams::None)
            .unwrap();
        let n = e
            .add_node(0, NodeKind::Not, "n", PrimitiveParams::None)
            .unwrap();
        let z = e
            .add_node(0, NodeKind::Output, "z", boundary(PortKind::Data))
            .unwrap();
        let ends = {
            let gr = &e.project.graphs[&0];
            [
                (a, gr.nodes[&a].ports[0], g, gr.nodes[&g].ports[0]),
                (g, gr.nodes[&g].ports[2], n, gr.nodes[&n].ports[0]),
                (n, gr.nodes[&n].ports[1], z, gr.nodes[&z].ports[0]),
            ]
        };
        for (fid, fp, tid, tp) in ends {
            e.connect(0, (fid, fp), (tid, tp)).unwrap();
        }
        [a, g, n, z]
    }

    fn sorted_ids<T: Ord + Copy, C: IntoIterator<Item = T>>(v: C) -> Vec<T> {
        let mut out: Vec<T> = v.into_iter().collect();
        out.sort_unstable();
        out
    }

    fn names(g: &CircuitGraph) -> Vec<String> {
        let mut v: Vec<String> = g.nodes.values().map(|n| n.name.clone()).collect();
        v.sort();
        v
    }

    #[test]
    fn encapsulate_moves_the_group_and_keeps_crossing_wires_in_the_parent() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let [_, g, n, _] = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            chain(&mut e)
        };
        let before = sorted_ids(p.graphs[&0].wires.keys().copied());
        let (sub, _) = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.encapsulate(0, &[g, n], "block").unwrap()
        };
        assert_eq!(sub, 1);
        assert_eq!(p.next_graph_id, 2);
        let parent = &p.graphs[&0];
        let child = &p.graphs[&sub];
        assert_eq!(before, vec![0, 1, 2]);
        assert_eq!(names(parent), ["a", "block", "z"]);
        assert_eq!(names(child), ["a", "g", "n", "z"]);
        // 跨界的两根连线留在父图，`WireId` 不变。
        assert_eq!(sorted_ids(parent.wires.keys().copied()), vec![0, 2]);
        // 组内那根随节点迁入子图，`WireId` 同样不变；子图再补上跨界那两端的内部连线。
        assert_eq!(sorted_ids(child.wires.keys().copied()), vec![1, 2, 3]);
        assert_eq!(
            validate::check_all(&p)
                .iter()
                .filter(|x| x.severity == Severity::Error)
                .count(),
            0
        );
    }

    #[test]
    fn boundary_ports_are_named_after_the_node_on_the_far_side() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let (sub, inst) = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let [_, g, n, _] = chain(&mut e);
            e.encapsulate(0, &[g, n], "block").unwrap()
        };
        let child = &p.graphs[&sub];
        let parent = &p.graphs[&0];
        // 边界节点名 = 对端节点名（§6.2.5 规则三），实例端口名再由边界节点名得出。
        let bid = child.name_index["a"];
        let b = &child.nodes[&bid];
        assert_eq!(b.kind, NodeKind::Input);
        assert_eq!(b.params, boundary(PortKind::Data));
        assert_eq!(child.ports[&b.ports[0]].direction, Direction::Out);
        assert_eq!(child.ports[&b.ports[0]].width, 1);
        let zod = child.name_index["z"];
        assert_eq!(child.nodes[&zod].kind, NodeKind::Output);
        assert_eq!(
            child.ports[&child.nodes[&zod].ports[0]].direction,
            Direction::In
        );
        let ip: Vec<String> = parent.nodes[&inst]
            .ports
            .iter()
            .map(|pid| parent.ports[pid].name.clone())
            .collect();
        assert_eq!(ip, ["a", "z"]);
    }

    #[test]
    fn crossing_wires_now_run_to_the_instance_ports() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let (a, z, inst) = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let [a, g, n, z] = chain(&mut e);
            let (_, inst) = e.encapsulate(0, &[g, n], "block").unwrap();
            (a, z, inst)
        };
        let parent = &p.graphs[&0];
        let w_in = &parent.wires[&0];
        assert_eq!((w_in.from.0, w_in.to.0), (a, inst));
        assert_eq!(parent.ports[&w_in.to.1].name, "a");
        assert_eq!(parent.ports[&w_in.to.1].direction, Direction::In);
        let w_out = &parent.wires[&2];
        assert_eq!((w_out.from.0, w_out.to.0), (inst, z));
        assert_eq!(parent.ports[&w_out.from.1].name, "z");
        assert_eq!(parent.ports[&w_out.from.1].direction, Direction::Out);
    }

    #[test]
    fn encapsulate_fanout_of_one_driver_gets_distinct_boundaries() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let sub = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let c = e
                .add_node(
                    0,
                    NodeKind::Const,
                    "c",
                    PrimitiveParams::Const(LogicVec::from_slice(&[Logic4::One])),
                )
                .unwrap();
            let g = e
                .add_node(0, NodeKind::And, "g", PrimitiveParams::None)
                .unwrap();
            let co = e.project.graphs[&0].nodes[&c].ports[0];
            let ports: Vec<PortId> = e.project.graphs[&0].nodes[&g].ports[..2].to_vec();
            for pid in ports {
                e.connect(0, (c, co), (g, pid)).unwrap();
            }
            e.encapsulate(0, &[g], "block").unwrap().0
        };
        assert_eq!(names(&p.graphs[&sub]), ["c", "c_2", "g"]);
        assert!(validate::check_all(&p)
            .iter()
            .all(|x| x.severity != Severity::Error));
    }

    #[test]
    fn encapsulate_undoes_and_redoes_without_drift() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let (g, n) = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let [_, g, n, _] = chain(&mut e);
            (g, n)
        };
        let before = p.clone();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.encapsulate(0, &[g, n], "block").unwrap();
        }
        let after = p.clone();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.undo().unwrap();
        }
        assert_eq!(p, before);
        assert!(!p.graphs.contains_key(&1));
        assert_eq!(p.next_graph_id, 1);
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.redo().unwrap();
        }
        assert_eq!(p, after);
    }

    #[test]
    fn encapsulate_refuses_boundary_and_root_source_nodes() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let a = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let [a, ..] = chain(&mut e);
            a
        };
        let before = p.clone();
        let (hist, rev) = (h.len(), r);
        let err = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.encapsulate(0, &[a, 1], "block").unwrap_err()
        };
        assert!(
            matches!(err, EditError::Diagnostic(ref dg) if dg.code == DiagCode::ParamInvalid),
            "{err}"
        );
        assert_eq!(p, before);
        assert_eq!(h.len(), hist);
        assert_eq!(r, rev);
        let err = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.encapsulate(0, &[], "block").unwrap_err()
        };
        assert!(matches!(err, EditError::Diagnostic(_)));
        assert_eq!(p, before);
    }

    #[test]
    fn encapsulated_boundary_keeps_the_clock_port_kind() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let sub = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let c = e
                .add_node(0, NodeKind::Clock, "c", PrimitiveParams::None)
                .unwrap();
            let f = e
                .add_node(0, NodeKind::Dff, "f", dff_params(false))
                .unwrap();
            let co = e.project.graphs[&0].nodes[&c].ports[0];
            let ck = e.project.graphs[&0].nodes[&f].ports[1];
            e.connect(0, (c, co), (f, ck)).unwrap();
            e.encapsulate(0, &[f], "stage").unwrap().0
        };
        let child = &p.graphs[&sub];
        let bid = child.name_index["c"];
        assert_eq!(child.nodes[&bid].params, boundary(PortKind::Clock));
        let b = &child.ports[&child.nodes[&bid].ports[0]];
        assert_eq!((b.direction, b.kind), (Direction::Out, PortKind::Clock));
        assert!(validate::check_all(&p)
            .iter()
            .all(|x| x.severity != Severity::Error));
    }

    #[test]
    fn encapsulate_moves_stimulus_keys_under_the_new_instance() {
        let (mut p, mut h, mut r, mut d) = fixture();
        let u0 = {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            let leaf = e.create_subgraph("leaf").unwrap();
            e.add_node(leaf, NodeKind::Input, "a", boundary(PortKind::Data))
                .unwrap();
            let u0 = e.instantiate_submodule(0, leaf, "u0").unwrap();
            e.set_input(
                InstancePath(vec!["u0".to_owned(), "a".to_owned()]),
                LogicVec::from_slice(&[Logic4::One]),
            )
            .unwrap();
            u0
        };
        assert_eq!(
            p.stimulus.inputs.keys().collect::<Vec<_>>(),
            vec![&InstancePath(vec!["u0".to_owned(), "a".to_owned()])]
        );
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.encapsulate(0, &[u0], "block").unwrap();
        }
        assert_eq!(
            p.stimulus.inputs.keys().collect::<Vec<_>>(),
            vec![&InstancePath(vec![
                "block".to_owned(),
                "u0".to_owned(),
                "a".to_owned()
            ])]
        );
        let after = p.clone();
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.undo().unwrap();
        }
        assert_eq!(
            p.stimulus.inputs.keys().collect::<Vec<_>>(),
            vec![&InstancePath(vec!["u0".to_owned(), "a".to_owned()])]
        );
        {
            let mut e = editor(&mut p, &mut h, &mut r, &mut d);
            e.redo().unwrap();
        }
        assert_eq!(p, after);
    }
}
