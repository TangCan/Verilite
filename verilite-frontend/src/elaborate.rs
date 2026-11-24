//! 展开：`Ast → Project`（需求 FR-VF-03 / FR-VF-11 / §4.6.8 / §4.6.10 / §4.6.11，设计 §5.2 / §7.6）。
//!
//! 一个模块实例化环境（`ModKey`）对应一张图：参数特化后同环境的实例共用子图，不同环境各建一张。
//! 图内建节点分两遍——先按声明与语句把**驱动关系**记进线网表（每 bit 一组源），再把所有待连
//! 端口一次性解析成连线。分两遍的理由：`assign` 与实例语句可以前向引用后文才声明驱动的线网，
//! 一遍建线会迫使源码按拓扑序书写。
//!
//! root 的保留名输入端口按 FR-VF-11 识别为 Clock/Reset/Enable **源节点**而不是边界：需求 §4.6.11
//! 规定 root 边界恒 Data、子图内不得有源节点，故时钟/复位/使能语义在 root 只能由源节点表达。
//!
//! 子图边界按用法推断 `PortKind`（需求 §4.6.11 / FR-VF-11）：`always` 敏感列表里的信号 → Clock，
//! `if (p) q <= 常量; else q <= d;` 的条件 → Reset，Output 由驱动它的边界 Input 纯直通传递。
//! 推断在整张图建完后一次定稿，故父图 `Submodule` 的端口形状读到的已是子图的最终 kind。
//! root 边界恒 Data，不参与推断。
//!
//! 位宽适配按需求 §4.6.4 / FR-VF-10 插入 `Resize`：源窄于目标取 `ZeroExtend`、源宽于目标取
//! `Truncate`。P0 无 signed，故永不取 `SignExtend`（P1）。无位宽字面量与参数名取上下文位宽，
//! 不需要 Resize；`assign` 的目标位宽就是 RHS 的上下文位宽（LHS→RHS 回传）。
//!
//! 本阶段不做的事（各有归属任务，见 003）：自动布局（T2-08）。

use std::collections::{BTreeMap, HashMap, HashSet};

use verilite_core::{
    is_reserved, port_specs, CircuitGraph, ClockStimulus, DiagCode, Diagnostic, Direction,
    EnableStimulus, GraphId, InstancePath, Logic4, LogicVec, Node, NodeId, NodeKind, Port, PortId,
    PortKind, PortSpec, PrimitiveParams, Project, ResetKind, ResetStimulus, ResizeMode, SmallVec,
    StimulusConfig, SubmoduleRef, Wire,
};

use crate::ast::{
    Always, AlwaysBody, Assign, Ast, BinOp, Callee, Conn, Dir, Expr, GateKind, Ident, Instance,
    Item, Lhs, Lvalue, Module, NetKind, ParamDecl, PortDecl, PortList, Range, Sel, UnOp,
};
use crate::lex::{Base, Num};
use crate::span::{Source, Span};

/// 展开入口。失败时只带第一条诊断（与 `parse` 同口径：不做错误恢复）。
pub fn elaborate(ast: &Ast, source: &Source) -> Result<Project, Vec<Diagnostic>> {
    Ctx::new(ast, source).run().map_err(|d| vec![d])
}

pub(crate) fn async_reset_diagnostic(ast: &Ast, source: &Source) -> Option<Diagnostic> {
    ast.modules.iter().find_map(|module| {
        module.items.iter().find_map(|item| match item {
            Item::Always(always) => unsupported_async_reset(always, source),
            _ => None,
        })
    })
}

fn unsupported_async_reset(always: &Always, source: &Source) -> Option<Diagnostic> {
    let reset = always.async_reset.as_ref()?;
    let loc = source.locate(reset.span.start);
    let mut message = format!(
        "异步复位 `always @(... or posedge {})` 的 P0 导入未交付（需求 §4.6.10）（{}:{}:{}）",
        reset.text, loc.file, loc.line, loc.column
    );
    let snippet = source.snippet(reset.span.start).trim();
    if !snippet.is_empty() {
        message.push('：');
        message.push_str(snippet);
    }
    let mut diagnostic = Diagnostic::error(DiagCode::ParamInvalid, message);
    diagnostic.source = Some(loc);
    Some(diagnostic)
}

/// 从 root 深度优先列出全部子模块实例的路径与所指子图。路径是 `Node.name` 链，
/// 与 `lower_to_flat` 的 `InstancePath` 同口径（root 层节点即单段路径）。
/// 收口后生产代码暂无消费方，只由判据测试使用。
#[cfg(test)]
pub fn instance_paths(project: &Project) -> Vec<(InstancePath, GraphId)> {
    let mut out = Vec::new();
    walk(
        project,
        project.root,
        &mut Vec::new(),
        &mut Vec::new(),
        &mut out,
    );
    out
}

#[cfg(test)]
fn walk(
    project: &Project,
    graph: GraphId,
    prefix: &mut Vec<String>,
    stack: &mut Vec<GraphId>,
    out: &mut Vec<(InstancePath, GraphId)>,
) {
    let Some(g) = project.graphs.get(&graph) else {
        return;
    };
    if stack.contains(&graph) {
        return;
    }
    stack.push(graph);
    let mut ids: Vec<NodeId> = g.nodes.keys().copied().collect();
    ids.sort_unstable();
    for id in ids {
        let n = &g.nodes[&id];
        let NodeKind::Submodule(r) = n.kind else {
            continue;
        };
        prefix.push(n.name.clone());
        out.push((InstancePath(prefix.clone()), r.graph));
        walk(project, r.graph, prefix, stack, out);
        prefix.pop();
    }
    stack.pop();
}

type Env = BTreeMap<String, i64>;
type Ep = (NodeId, PortId);

/// 图的身份：模块名 + 特化环境。环境只存**与默认值不同**的参数，故默认实例化的图名就是模块名。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ModKey {
    module: String,
    env: Env,
}

/// 一个 bit 的驱动源：`Ep` 是图内某输出端口的第 `bit` 位，`Net` 是零节点直连（`buf`）留下的别名。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Src {
    src: SrcRef,
    bit: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum SrcRef {
    Ep(Ep),
    Net(String),
}

/// 表达式求值结果：某个源的第 `lsb` 位起、共 `width` 位的一段视图。
#[derive(Debug, Clone)]
struct Val {
    src: SrcRef,
    lsb: u32,
    width: u32,
}

impl Val {
    fn bits(&self) -> Vec<Src> {
        (0..self.width)
            .map(|i| Src {
                src: self.src.clone(),
                bit: self.lsb + i,
            })
            .collect()
    }

    fn at(&self, i: u32) -> Src {
        Src {
            src: self.src.clone(),
            bit: self.lsb + i,
        }
    }
}

/// 线网：位宽 + 每 bit 的驱动源列表（多驱动保留为多个源，交由 validate 出 `MultiDriver` Warning）
/// + 声明初值（`reg q = 0`，供 DFF 的 `init` 用）。
struct Net {
    width: u32,
    drive: Vec<Vec<Src>>,
    init: Option<LogicVec>,
}

/// 待连端口：`bits` 按 LSB→MSB 排列，`dst` 是本图内某个输入端口。
struct Pending {
    bits: Vec<Src>,
    dst: Ep,
    span: Span,
}

struct PortInfo {
    name: String,
    dir: Dir,
    width: u32,
    init: Option<LogicVec>,
    span: Span,
}

/// 边界 PortKind 推断的一条用法证据。`why` 是识别提示，拒收时逐条回显给使用者。
#[derive(Debug, Clone, PartialEq, Eq)]
struct KindUse {
    kind: PortKind,
    why: &'static str,
    span: Span,
}

/// 建图期登记的边界节点。推断按**端口名**找用法证据：`Node.name` 经 `fresh` 可能被改写过，
/// 而线网表与 `always` 里的信号名都是端口名。
struct BoundaryRef {
    name: String,
    node: NodeId,
    dir: Dir,
    span: Span,
}

const CLOCK_USE: &str = "出现在 always 敏感列表";
const RESET_USE: &str = "用作 `if (p) q <= 常量; else q <= d;` 的复位条件";

struct Ctx<'a> {
    source: &'a Source,
    modules: HashMap<String, &'a Module>,
    order: Vec<&'a Module>,
}

impl<'a> Ctx<'a> {
    fn new(ast: &'a Ast, source: &'a Source) -> Self {
        let mut modules = HashMap::new();
        let mut order = Vec::new();
        for m in &ast.modules {
            modules.insert(m.name.text.clone(), m);
            order.push(m);
        }
        Self {
            source,
            modules,
            order,
        }
    }

    fn diag(&self, code: DiagCode, msg: impl Into<String>, span: Span) -> Diagnostic {
        let loc = self.source.locate(span.start);
        let mut message = format!("{}（{}:{}:{}）", msg.into(), loc.file, loc.line, loc.column);
        let snippet = self.source.snippet(span.start).trim();
        if !snippet.is_empty() {
            message.push('：');
            message.push_str(snippet);
        }
        let mut d = Diagnostic::error(code, message);
        d.source = Some(loc);
        d
    }

    fn run(&self) -> Result<Project, Diagnostic> {
        let mut seen: HashSet<&str> = HashSet::new();
        for m in &self.order {
            if !seen.insert(m.name.text.as_str()) {
                return Err(self.diag(
                    DiagCode::Other,
                    format!("模块 `{}` 重复定义", m.name.text),
                    m.name.span,
                ));
            }
        }
        let root_mod = self.pick_root()?;
        let key = ModKey {
            module: root_mod.name.text.clone(),
            env: Env::new(),
        };
        let mut shared = Shared {
            root_key: Some(key.clone()),
            ..Shared::default()
        };
        let root = shared.module_graph(self, key)?;
        let stimulus = root_stimulus(&shared);
        Ok(Project {
            graphs: shared.graphs,
            root,
            next_graph_id: shared.next_graph_id,
            stimulus,
            ..Project::default()
        })
    }

    /// 顶层 = 从未被任何模块实例化过的模块。多于一个即多顶层，P0 不支持。
    fn pick_root(&self) -> Result<&'a Module, Diagnostic> {
        let first = self
            .order
            .first()
            .ok_or_else(|| self.diag(DiagCode::Other, "文件里没有模块", Span::new(0, 0)))?;
        let mut referenced: HashSet<&str> = HashSet::new();
        for m in &self.order {
            for item in &m.items {
                if let Item::Instance(inst) = item {
                    if let Callee::Module(id) = &inst.callee {
                        referenced.insert(id.text.as_str());
                    }
                }
            }
        }
        let tops: Vec<&Module> = self
            .order
            .iter()
            .copied()
            .filter(|m| !referenced.contains(m.name.text.as_str()))
            .collect();
        match tops.len() {
            1 => Ok(tops[0]),
            0 => Err(self.diag(
                DiagCode::Other,
                "每个模块都被实例化，找不到顶层：模块实例化之间存在环",
                first.name.span,
            )),
            _ => {
                let names: Vec<&str> = tops.iter().map(|m| m.name.text.as_str()).collect();
                Err(self.diag(
                    DiagCode::Other,
                    format!(
                        "存在多个未被实例化的顶层模块（{}）；P0 只支持单顶层",
                        names.join("、")
                    ),
                    tops[1].name.span,
                ))
            }
        }
    }
}

#[derive(Default)]
struct Shared {
    graphs: HashMap<GraphId, CircuitGraph>,
    keys: HashMap<ModKey, GraphId>,
    stack: Vec<ModKey>,
    next_graph_id: GraphId,
    /// root 的图身份。root 从不被实例化（`pick_root` 保证），故该 key 只命中 root 那一次建图。
    root_key: Option<ModKey>,
    /// root 识别出的源节点名，按模块端口声明顺序（FR-VF-11 / OQ-61）。
    root_clocks: Vec<String>,
    root_resets: Vec<String>,
    root_enables: Vec<String>,
}

/// 激励默认值（需求 §4.6.7 / §4.6.9）：主时钟 `period_cycles = 1` 且运行中；Reset 默认高有效、
/// 停在非激活电平 0；Enable 默认 1。primary 只给声明顺序里的第一个 Clock。
fn root_stimulus(shared: &Shared) -> StimulusConfig {
    let mut s = StimulusConfig::default();
    for (i, name) in shared.root_clocks.iter().enumerate() {
        s.clock.insert(
            InstancePath::root(name.clone()),
            ClockStimulus {
                period_cycles: 1,
                primary: i == 0,
                running: true,
            },
        );
    }
    for name in &shared.root_resets {
        s.reset.insert(
            InstancePath::root(name.clone()),
            ResetStimulus {
                active_low: false,
                value: Logic4::Zero,
            },
        );
    }
    for name in &shared.root_enables {
        s.enable.insert(
            InstancePath::root(name.clone()),
            EnableStimulus { value: Logic4::One },
        );
    }
    s
}

impl Shared {
    fn module_graph<'c, 'a>(
        &mut self,
        ctx: &'c Ctx<'a>,
        key: ModKey,
    ) -> Result<GraphId, Diagnostic> {
        if let Some(&id) = self.keys.get(&key) {
            return Ok(id);
        }
        let m = ctx.modules[key.module.as_str()];
        if self.stack.contains(&key) {
            let chain: Vec<&str> = self.stack.iter().map(|k| k.module.as_str()).collect();
            return Err(ctx.diag(
                DiagCode::Other,
                format!("模块实例化出现环：{} → {}", chain.join(" → "), key.module),
                m.name.span,
            ));
        }
        let id = self.next_graph_id;
        self.next_graph_id += 1;
        let is_root = self.root_key.as_ref() == Some(&key);
        self.stack.push(key.clone());
        let built = Build::new(ctx, self, id, m, &key.env, is_root).run();
        self.stack.pop();
        let g = built?;
        self.graphs.insert(id, g);
        self.keys.insert(key, id);
        Ok(id)
    }
}

/// 一张图在建期间的全部状态。`g` 独立于 `shared.graphs`：子图建完才并入，故建图期间
/// `port_specs` 读到的图集只含已完成的子图，不会读到半成品。
struct Build<'a, 'c, 's> {
    ctx: &'c Ctx<'a>,
    shared: &'s mut Shared,
    m: &'a Module,
    g: CircuitGraph,
    env: Env,
    nets: HashMap<String, Net>,
    pending: Vec<Pending>,
    used: HashSet<String>,
    is_root: bool,
    /// 子图边界推断的用法证据，键为端口名。root 不收集（边界恒 Data）。
    uses: HashMap<String, Vec<KindUse>>,
    boundaries: Vec<BoundaryRef>,
}

impl<'a, 'c, 's> Build<'a, 'c, 's> {
    fn new(
        ctx: &'c Ctx<'a>,
        shared: &'s mut Shared,
        id: GraphId,
        m: &'a Module,
        overrides: &Env,
        is_root: bool,
    ) -> Self {
        Self {
            ctx,
            shared,
            m,
            g: CircuitGraph::new(id, graph_name(&m.name.text, overrides)),
            env: overrides.clone(),
            nets: HashMap::new(),
            pending: Vec::new(),
            used: HashSet::new(),
            is_root,
            uses: HashMap::new(),
            boundaries: Vec::new(),
        }
    }

    fn run(mut self) -> Result<CircuitGraph, Diagnostic> {
        self.eval_params()?;
        let ports = self.collect_ports()?;
        self.declare_nets(&ports)?;
        for p in &ports {
            if self.is_root && p.dir == Dir::Input {
                if let Some(kind) = root_source_kind(&p.name) {
                    self.source(p, kind)?;
                    continue;
                }
            }
            self.boundary(p)?;
        }
        let items: &'a [Item] = &self.m.items;
        for item in items {
            match item {
                Item::Assign(a) => self.assign(a)?,
                Item::Instance(i) => self.instance(i)?,
                Item::Always(a) => self.always(a)?,
                Item::Port(_) | Item::Net(_) | Item::Param(_) => {}
            }
        }
        self.connect_pending()?;
        self.infer_boundary_kinds()?;
        self.g.rebuild_name_index();
        Ok(self.g)
    }

    // ---------- 参数与声明 ----------

    /// 默认值按声明顺序求值，已被实例覆盖的名字不再取默认；默认值可引用在前的参数与覆盖值。
    fn eval_params(&mut self) -> Result<(), Diagnostic> {
        for p in &self.m.params {
            self.decl_param(p)?;
        }
        let items: &'a [Item] = &self.m.items;
        for item in items {
            if let Item::Param(p) = item {
                self.decl_param(p)?;
            }
        }
        Ok(())
    }

    fn decl_param(&mut self, p: &ParamDecl) -> Result<(), Diagnostic> {
        if self.env.contains_key(&p.name.text) {
            return Ok(());
        }
        let env = self.env.clone();
        let v = self.int(&p.value, &env)?;
        self.env.insert(p.name.text.clone(), v);
        Ok(())
    }

    fn collect_ports(&mut self) -> Result<Vec<PortInfo>, Diagnostic> {
        let m: &'a Module = self.m;
        let mut out: Vec<PortInfo> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut push = |b: &mut Self, d: &PortDecl| -> Result<(), Diagnostic> {
            if !seen.insert(d.name.text.clone()) {
                return Err(b.ctx.diag(
                    DiagCode::ParamInvalid,
                    format!("端口 `{}` 重复声明", d.name.text),
                    d.name.span,
                ));
            }
            let width = b.range_width(d.range.as_ref())?;
            let init = match &d.init {
                Some(e) => Some(b.literal(e, width)?),
                None => None,
            };
            out.push(PortInfo {
                name: d.name.text.clone(),
                dir: d.dir,
                width,
                init,
                span: d.span,
            });
            Ok(())
        };
        match &m.ports {
            PortList::Ansi(decls) => {
                for d in decls {
                    push(self, d)?;
                }
            }
            PortList::Names(names) => {
                let mut decls: HashMap<&str, &PortDecl> = HashMap::new();
                let items: &'a [Item] = &m.items;
                for item in items {
                    if let Item::Port(d) = item {
                        decls.insert(d.name.text.as_str(), d);
                    }
                }
                for n in names {
                    let d = decls.get(n.text.as_str()).ok_or_else(|| {
                        self.ctx.diag(
                            DiagCode::ParamInvalid,
                            format!(
                                "端口 `{}` 缺方向声明（非 ANSI 端口表须在模块体内给 input/output）",
                                n.text
                            ),
                            n.span,
                        )
                    })?;
                    push(self, d)?;
                }
            }
        }
        Ok(out)
    }

    /// 体内 `wire` / `reg` 声明。端口此时还没建边界节点，故端口位宽从 `ports` 取，
    /// 与同名声明不一致即报 `WidthMismatch`（V4 的 `output [7:0] q;` + `reg [7:0] q` 是合法同宽）。
    fn declare_nets(&mut self, ports: &[PortInfo]) -> Result<(), Diagnostic> {
        let port_width: HashMap<&str, u32> =
            ports.iter().map(|p| (p.name.as_str(), p.width)).collect();
        let items: &'a [Item] = &self.m.items;
        for item in items {
            let Item::Net(nd) = item else { continue };
            for n in &nd.nets {
                let width = self.range_width(n.range.as_ref())?;
                let init = match &n.init {
                    Some(e) => Some(self.literal(e, width)?),
                    None => None,
                };
                // 端口同名再声明 `reg`/`wire`（V4 的 `output [7:0] q;` + `reg [7:0] q = 0;`）：
                // 位宽以端口为准，声明只补初值。
                let want = match port_width.get(n.name.text.as_str()) {
                    Some(&pw) => {
                        if pw != width {
                            return Err(self.ctx.diag(
                                DiagCode::WidthMismatch,
                                format!(
                                    "`{}` 的端口位宽 {pw} 与 {} 声明位宽 {width} 不一致",
                                    n.name.text,
                                    net_kind_word(nd.kind)
                                ),
                                n.name.span,
                            ));
                        }
                        pw
                    }
                    None => width,
                };
                match self.nets.get_mut(&n.name.text) {
                    Some(net) => {
                        if net.width != want {
                            return Err(self.ctx.diag(
                                DiagCode::WidthMismatch,
                                format!(
                                    "`{}` 重复声明且位宽不一致：先前 {} 位、这次 {want} 位",
                                    n.name.text, net.width
                                ),
                                n.name.span,
                            ));
                        }
                        if init.is_some() {
                            net.init = init;
                        }
                    }
                    None => {
                        self.nets.insert(
                            n.name.text.clone(),
                            Net {
                                width: want,
                                drive: vec![Vec::new(); want as usize],
                                init,
                            },
                        );
                    }
                }
            }
        }
        Ok(())
    }

    /// root 保留名输入端口 → 源节点（FR-VF-11）。源节点只有一个 1 位 Out 端口，
    /// 故同名线网恒 1 位；激励值不落在节点参数上，由 `root_stimulus` 写进 `StimulusConfig`。
    fn source(&mut self, p: &PortInfo, kind: NodeKind) -> Result<(), Diagnostic> {
        if p.width != 1 {
            return Err(self.ctx.diag(
                DiagCode::ParamInvalid,
                format!(
                    "root 端口 `{}` 按 FR-VF-11 识别为 {kind:?} 源，但声明为 {} 位；源节点恒 1 位",
                    p.name, p.width
                ),
                p.span,
            ));
        }
        let specs = self.specs(kind, &PrimitiveParams::None);
        let node = self.make(kind, &p.name, PrimitiveParams::None, specs);
        let ep = self.pin(node, 0);
        self.nets.insert(
            p.name.clone(),
            Net {
                width: 1,
                drive: vec![vec![Src {
                    src: SrcRef::Ep(ep),
                    bit: 0,
                }]],
                init: None,
            },
        );
        let slot = match kind {
            NodeKind::Clock => &mut self.shared.root_clocks,
            NodeKind::Reset => &mut self.shared.root_resets,
            _ => &mut self.shared.root_enables,
        };
        slot.push(p.name.clone());
        Ok(())
    }

    /// 边界一律先落 `Data`：子图的真实 kind 要等语句读完才有证据，由 [`Build::infer_boundary_kinds`]
    /// 在整张图定稿前改写。
    fn boundary(&mut self, p: &PortInfo) -> Result<(), Diagnostic> {
        let kind = if p.dir == Dir::Input {
            NodeKind::Input
        } else {
            NodeKind::Output
        };
        let params = PrimitiveParams::Boundary {
            port_kind: PortKind::Data,
        };
        let mut specs = self.specs(kind, &params);
        for s in &mut specs {
            s.width = p.width;
        }
        let node = self.make(kind, &p.name, params, specs);
        self.boundaries.push(BoundaryRef {
            name: p.name.clone(),
            node,
            dir: p.dir,
            span: p.span,
        });
        let ep = self.pin(node, 0);
        let drive = if p.dir == Dir::Input {
            (0..p.width)
                .map(|i| {
                    vec![Src {
                        src: SrcRef::Ep(ep),
                        bit: i,
                    }]
                })
                .collect()
        } else {
            vec![Vec::new(); p.width as usize]
        };
        // 端口声明可能不带初值而模块体内的 `reg` 声明带（V4），故初值取两者的并。
        let init = p
            .init
            .clone()
            .or_else(|| self.nets.get(&p.name).and_then(|n| n.init.clone()));
        self.nets.insert(
            p.name.clone(),
            Net {
                width: p.width,
                drive,
                init,
            },
        );
        if p.dir == Dir::Output {
            self.pending.push(Pending {
                bits: (0..p.width)
                    .map(|i| Src {
                        src: SrcRef::Net(p.name.clone()),
                        bit: i,
                    })
                    .collect(),
                dst: ep,
                span: p.span,
            });
        }
        Ok(())
    }

    // ---------- 子图边界 PortKind 推断 ----------

    /// 记一条用法证据。root 边界恒 Data（需求 §4.6.11），故 root 不收集。
    fn note_use(&mut self, name: &str, kind: PortKind, why: &'static str, span: Span) {
        if self.is_root {
            return;
        }
        self.uses
            .entry(name.to_owned())
            .or_default()
            .push(KindUse { kind, why, span });
    }

    /// 需求 §4.6.11 / FR-VF-11 的推断算法，只作用于子图边界。必须在 `connect_pending` 之后、
    /// 本图并入 `shared.graphs` 之前跑完：父图 `Submodule` 的端口形状由 `port_specs` 从子图边界读，
    /// 子图先定稿，父图才不会把 `Data` 的旧值焊进实例端口。
    fn infer_boundary_kinds(&mut self) -> Result<(), Diagnostic> {
        if self.is_root {
            return Ok(());
        }
        let mut input_kinds: HashMap<NodeId, PortKind> = HashMap::new();
        for b in self.boundaries.iter().filter(|b| b.dir == Dir::Input) {
            let uses = self.boundary_uses(b);
            let uses = uses.as_slice();
            let mut seen: Vec<PortKind> = Vec::new();
            for u in uses {
                if !seen.contains(&u.kind) {
                    seen.push(u.kind);
                }
            }
            let kind = match seen.as_slice() {
                [] => PortKind::Data,
                [one] => *one,
                _ => return Err(self.ambiguous(b, uses)),
            };
            input_kinds.insert(b.node, kind);
        }
        let mut kinds: Vec<(NodeId, PortKind)> = Vec::new();
        for b in &self.boundaries {
            let kind = if b.dir == Dir::Input {
                input_kinds[&b.node]
            } else {
                self.passthrough_kind(b, &input_kinds)
                    .unwrap_or(PortKind::Data)
            };
            kinds.push((b.node, kind));
        }
        for (node, kind) in kinds {
            if kind == PortKind::Data {
                continue;
            }
            let ports = self.g.nodes[&node].ports.clone();
            self.g.nodes.get_mut(&node).unwrap().params =
                PrimitiveParams::Boundary { port_kind: kind };
            for pid in ports {
                self.g.ports.get_mut(&pid).unwrap().kind = kind;
            }
        }
        Ok(())
    }

    /// 连续赋值别名也带回边界用法：结构化导出会把 Clock/Reset 边界接到内部网上，
    /// `always` 因而不再直接写边界名。按源码顺序汇总，避免诊断证据顺序随机。
    fn boundary_uses(&self, b: &BoundaryRef) -> Vec<KindUse> {
        let mut uses = Vec::new();
        for (name, evidence) in &self.uses {
            let aliases_boundary = self
                .resolve(
                    Src {
                        src: SrcRef::Net(name.clone()),
                        bit: 0,
                    },
                    Span::new(0, 0),
                )
                .ok()
                .is_some_and(
                    |src| matches!(src.src, SrcRef::Ep(ep) if ep.0 == b.node && src.bit == 0),
                );
            if name == &b.name || aliases_boundary {
                uses.extend(evidence.iter().cloned());
            }
        }
        uses.sort_by_key(|usage| usage.span.start);
        uses
    }

    /// Output 的「纯直通」：每 bit 恰一个驱动、全部来自同一个边界 Input、且位号逐位对齐。
    /// 任一条件不满足即落 `Data`（需求 §4.6.11 的「否则 Data」），多驱动与位序重排都在此排除。
    /// 驱动记的是线网引用（`assign` 允许前向引用），故先经 `resolve` 走到真实端口——
    /// 与 `connect_pending` 建线时同一条解析路径，`buf` 别名因此也算直通。
    fn passthrough_kind(
        &self,
        b: &BoundaryRef,
        input_kinds: &HashMap<NodeId, PortKind>,
    ) -> Option<PortKind> {
        let net = self.nets.get(&b.name)?;
        let mut from: Option<NodeId> = None;
        for (i, drivers) in net.drive.iter().enumerate() {
            let [only] = drivers.as_slice() else {
                return None;
            };
            let resolved = self.resolve(only.clone(), b.span).ok()?;
            let SrcRef::Ep(ep) = resolved.src else {
                return None;
            };
            if resolved.bit != i as u32 || self.g.nodes[&ep.0].kind != NodeKind::Input {
                return None;
            }
            match from {
                None => from = Some(ep.0),
                Some(prev) if prev == ep.0 => {}
                _ => return None,
            }
        }
        input_kinds.get(&from?).copied()
    }

    /// 竞争推断的拒收：逐条回显识别提示与源码位置，不静默落 Data（需求 §4.6.11）。
    fn ambiguous(&self, b: &BoundaryRef, uses: &[KindUse]) -> Diagnostic {
        let evidence: Vec<String> = uses
            .iter()
            .map(|u| {
                let loc = self.ctx.source.locate(u.span.start);
                format!(
                    "{} ⇒ {:?}（{}:{}:{}）",
                    u.why, u.kind, loc.file, loc.line, loc.column
                )
            })
            .collect();
        self.ctx.diag(
            DiagCode::ParamInvalid,
            format!(
                "子图 `{}` 的边界端口 `{}` 无法唯一推断 PortKind（需求 §4.6.11 / FR-VF-11）：{}",
                self.g.name,
                b.name,
                evidence.join("；")
            ),
            b.span,
        )
    }

    // ---------- 建节点 ----------

    fn specs(&self, kind: NodeKind, params: &PrimitiveParams) -> Vec<PortSpec> {
        port_specs(&self.shared.graphs, kind, params)
    }

    fn make(
        &mut self,
        kind: NodeKind,
        hint: &str,
        params: PrimitiveParams,
        specs: Vec<PortSpec>,
    ) -> NodeId {
        let id = self.g.next_node_id;
        self.g.next_node_id += 1;
        let name = self.fresh(hint);
        let mut ports = SmallVec::new();
        for s in specs {
            let pid = self.g.next_port_id;
            self.g.next_port_id += 1;
            self.g.ports.insert(
                pid,
                Port {
                    node: id,
                    name: s.name,
                    direction: s.direction,
                    width: s.width,
                    kind: s.kind,
                },
            );
            ports.push(pid);
        }
        self.g.nodes.insert(
            id,
            Node {
                kind,
                name,
                ports,
                params,
            },
        );
        id
    }

    fn fresh(&mut self, hint: &str) -> String {
        let base = if hint.is_empty() { "n" } else { hint };
        let mut name = base.to_owned();
        let mut k = 2;
        while self.used.contains(&name) {
            name = format!("{base}_{k}");
            k += 1;
        }
        self.used.insert(name.clone());
        name
    }

    fn pin(&self, node: NodeId, i: usize) -> Ep {
        (node, self.g.nodes[&node].ports[i])
    }

    fn port_width(&self, ep: Ep) -> u32 {
        self.g.ports[&ep.1].width
    }

    /// 等位宽运算节点：全部数据端口取 `w`。
    fn op(&mut self, kind: NodeKind, w: u32, hint: &str) -> NodeId {
        let mut specs = self.specs(kind, &PrimitiveParams::None);
        for s in &mut specs {
            s.width = w;
        }
        let hint = if hint.is_empty() {
            format!("{kind:?}")
        } else {
            hint.to_owned()
        };
        self.make(kind, &hint, PrimitiveParams::None, specs)
    }

    /// 比较节点：输入取操作数位宽，输出恒 1 位。
    fn cmp(&mut self, kind: NodeKind, iw: u32) -> NodeId {
        let mut specs = self.specs(kind, &PrimitiveParams::None);
        for s in &mut specs {
            s.width = if s.direction == Direction::Out { 1 } else { iw };
        }
        self.make(kind, &format!("{kind:?}"), PrimitiveParams::None, specs)
    }

    fn konst(&mut self, v: LogicVec) -> Val {
        let w = v.width;
        let params = PrimitiveParams::Const(v);
        let specs = self.specs(NodeKind::Const, &params);
        let node = self.make(NodeKind::Const, "Const", params, specs);
        Val {
            src: SrcRef::Ep(self.pin(node, 0)),
            lsb: 0,
            width: w,
        }
    }

    fn wire(&mut self, from: Ep, to: Ep, width: u32) {
        let id = self.g.next_wire_id;
        self.g.next_wire_id += 1;
        self.g.wires.insert(id, Wire { from, to, width });
    }

    // ---------- 线网 ----------

    /// 读一个信号名：未声明即按 IEEE 默认隐式 1 位 `wire`。
    fn touch(&mut self, name: &str) -> u32 {
        if let Some(n) = self.nets.get(name) {
            return n.width;
        }
        self.nets.insert(
            name.to_owned(),
            Net {
                width: 1,
                drive: vec![Vec::new()],
                init: None,
            },
        );
        1
    }

    fn drive(&mut self, name: &str, bit: u32, src: Src, span: Span) -> Result<(), Diagnostic> {
        let width = self.touch(name);
        if bit >= width {
            return Err(self.ctx.diag(
                DiagCode::ParamInvalid,
                format!("位选 `{name}[{bit}]` 越界：`{name}` 只有 {width} 位"),
                span,
            ));
        }
        self.nets.get_mut(name).unwrap().drive[bit as usize].push(src);
        Ok(())
    }

    fn push_pending(&mut self, v: &Val, dst: Ep, span: Span) -> Result<(), Diagnostic> {
        let want = self.port_width(dst);
        if v.width != want {
            return Err(self.width_err(v.width, want, span));
        }
        self.pending.push(Pending {
            bits: v.bits(),
            dst,
            span,
        });
        Ok(())
    }

    fn width_err(&self, got: u32, want: u32, span: Span) -> Diagnostic {
        self.ctx.diag(
            DiagCode::WidthMismatch,
            format!("位宽不一致：源 {got} 位、目标 {want} 位"),
            span,
        )
    }

    // ---------- 常量与整数求值 ----------

    fn range_width(&mut self, r: Option<&Range>) -> Result<u32, Diagnostic> {
        let Some(r) = r else { return Ok(1) };
        let env = self.env.clone();
        let msb = self.int(&r.msb, &env)?;
        let lsb = self.int(&r.lsb, &env)?;
        if msb < lsb || msb - lsb + 1 > u32::MAX as i64 {
            return Err(self.ctx.diag(
                DiagCode::ParamInvalid,
                format!("位区间 [{msb}:{lsb}] 非法：本子集只接受 0 ≤ msb-lsb+1 ≤ 2^32-1"),
                r.span,
            ));
        }
        Ok((msb - lsb + 1) as u32)
    }

    /// 字面量 → 上下文位宽的 `LogicVec`。无位宽十进制整数取上下文位宽，故常量永不需要 Resize。
    fn literal(&mut self, e: &Expr, want: u32) -> Result<LogicVec, Diagnostic> {
        let Expr::Num { lit, span } = e else {
            return Err(self.ctx.diag(
                DiagCode::ParamInvalid,
                "声明初值必须是数字字面量",
                e.span(),
            ));
        };
        lit_vec(lit, want).map_err(|m| self.ctx.diag(DiagCode::ParamInvalid, m, *span))
    }

    fn int(&self, e: &Expr, env: &Env) -> Result<i64, Diagnostic> {
        match e {
            Expr::Num { lit, span } => {
                num_int(lit).map_err(|m| self.ctx.diag(DiagCode::ParamInvalid, m, *span))
            }
            Expr::Name(id) => env.get(&id.text).copied().ok_or_else(|| {
                self.ctx.diag(
                    DiagCode::ParamInvalid,
                    format!("`{}` 不是已求值的参数", id.text),
                    id.span,
                )
            }),
            Expr::Unary { op, arg, .. } => {
                let v = self.int(arg, env)?;
                Ok(match op {
                    UnOp::Plus => v,
                    UnOp::Minus => -v,
                    UnOp::BitNot => !v,
                    UnOp::Not => (v == 0) as i64,
                })
            }
            Expr::Binary { op, lhs, rhs, span } => {
                let a = self.int(lhs, env)?;
                let b = self.int(rhs, env)?;
                let v = match op {
                    BinOp::Add => a.checked_add(b),
                    BinOp::Sub => a.checked_sub(b),
                    BinOp::Mul => a.checked_mul(b),
                    BinOp::Band => Some(a & b),
                    BinOp::Bor => Some(a | b),
                    BinOp::Bxor => Some(a ^ b),
                    BinOp::Shl => Some(a.wrapping_shl(b as u32)),
                    BinOp::Shr => Some(a.wrapping_shr(b as u32)),
                    BinOp::Eq => Some((a == b) as i64),
                    BinOp::Ne => Some((a != b) as i64),
                    BinOp::Lt => Some((a < b) as i64),
                    BinOp::Le => Some((a <= b) as i64),
                    BinOp::Gt => Some((a > b) as i64),
                    BinOp::Ge => Some((a >= b) as i64),
                };
                v.ok_or_else(|| {
                    self.ctx
                        .diag(DiagCode::ParamInvalid, "参数常量表达式求值溢出", *span)
                })
            }
            Expr::Ternary { cond, yes, no, .. } => {
                let c = self.int(cond, env)?;
                self.int(if c != 0 { yes } else { no }, env)
            }
            Expr::Select { span, .. } | Expr::Concat { span, .. } => Err(self.ctx.diag(
                DiagCode::UnsupportedSyntax,
                "位选 / 拼接不能出现在参数或位宽这类常量表达式里",
                *span,
            )),
        }
    }

    // ---------- 表达式 ----------

    /// 上下文位宽传播：无位宽字面量取 `want`，比较与逻辑非恒 1 位，其余取操作数与 `want` 的最大值。
    fn width_of(&mut self, e: &Expr, want: u32) -> Result<u32, Diagnostic> {
        match e {
            Expr::Num { lit, .. } => Ok(lit.width.unwrap_or(want.max(1))),
            // 参数名与无位宽整数同口径：取上下文位宽，故永不需要 Resize。
            Expr::Name(id) if self.env.contains_key(&id.text) => Ok(want.max(1)),
            Expr::Name(id) => Ok(self.touch(&id.text)),
            Expr::Select { base, sel, span } => {
                self.touch(&base.text);
                match sel {
                    Sel::Bit(_) => Ok(1),
                    Sel::Part { msb, lsb } => {
                        let env = self.env.clone();
                        let m = self.int(msb, &env)?;
                        let l = self.int(lsb, &env)?;
                        if m < l {
                            return Err(self.ctx.diag(
                                DiagCode::ParamInvalid,
                                format!("位区间 [{m}:{l}] 反向"),
                                *span,
                            ));
                        }
                        Ok((m - l + 1) as u32)
                    }
                }
            }
            Expr::Concat { items, .. } => {
                let mut total = 0u32;
                for it in items {
                    total = total.saturating_add(self.width_of(it, 0)?);
                }
                Ok(total)
            }
            Expr::Unary { op, arg, .. } => match op {
                UnOp::Not => Ok(1),
                _ => self.width_of(arg, want),
            },
            Expr::Binary { op, lhs, rhs, .. } => {
                if is_compare(*op) {
                    return Ok(1);
                }
                let a = self.width_of(lhs, want)?;
                let b = self.width_of(rhs, want)?;
                Ok(a.max(b).max(want))
            }
            Expr::Ternary { yes, no, .. } => {
                let a = self.width_of(yes, want)?;
                let b = self.width_of(no, want)?;
                Ok(a.max(b).max(want))
            }
        }
    }

    fn lower(&mut self, e: &Expr, want: u32) -> Result<Val, Diagnostic> {
        let span = e.span();
        match e {
            Expr::Num { lit, .. } => {
                let w = lit.width.unwrap_or(want.max(1));
                let v =
                    lit_vec(lit, w).map_err(|m| self.ctx.diag(DiagCode::ParamInvalid, m, span))?;
                Ok(self.konst(v))
            }
            Expr::Name(id) => {
                if let Some(&v) = self.env.get(&id.text) {
                    let w = want.max(1);
                    return Ok(self.konst(int_vec(v, w)));
                }
                let w = self.touch(&id.text);
                Ok(Val {
                    src: SrcRef::Net(id.text.clone()),
                    lsb: 0,
                    width: w,
                })
            }
            Expr::Select { base, sel, .. } => {
                let w = self.touch(&base.text);
                let (lsb, width) = self.sel_range(sel, span)?;
                if lsb + width > w {
                    return Err(self.ctx.diag(
                        DiagCode::ParamInvalid,
                        format!(
                            "位选越界：`{}` 只有 {w} 位，取到第 {} 位",
                            base.text,
                            lsb + width - 1
                        ),
                        span,
                    ));
                }
                Ok(Val {
                    src: SrcRef::Net(base.text.clone()),
                    lsb,
                    width,
                })
            }
            Expr::Concat { items, .. } => {
                let mut vals = Vec::new();
                for it in items {
                    vals.push(self.lower(it, 0)?);
                }
                let widths: SmallVec<[u32; 8]> = vals.iter().map(|v| v.width).collect();
                let total: u32 = widths.iter().sum();
                let params = PrimitiveParams::Concat { widths };
                let specs = self.specs(NodeKind::Concat, &params);
                let node = self.make(NodeKind::Concat, "Concat", params, specs);
                for (k, v) in vals.iter().enumerate() {
                    let dst = self.pin(node, k);
                    self.push_pending(v, dst, span)?;
                }
                let out = self.pin(node, vals.len());
                Ok(Val {
                    src: SrcRef::Ep(out),
                    lsb: 0,
                    width: total,
                })
            }
            Expr::Unary { op, arg, .. } => {
                let w = self.width_of(e, want)?;
                match op {
                    UnOp::Plus => self.lower(arg, w),
                    UnOp::Not => {
                        let a = self.lower(arg, 0)?;
                        let mut specs = self.specs(NodeKind::LogicNot, &PrimitiveParams::None);
                        specs[0].width = a.width;
                        let node =
                            self.make(NodeKind::LogicNot, "LogicNot", PrimitiveParams::None, specs);
                        self.push_pending(&a, self.pin(node, 0), span)?;
                        Ok(Val {
                            src: SrcRef::Ep(self.pin(node, 1)),
                            lsb: 0,
                            width: 1,
                        })
                    }
                    UnOp::BitNot => {
                        let a = self.operand(arg, w, span)?;
                        let node = self.op(NodeKind::Not, w, "");
                        self.push_pending(&a, self.pin(node, 0), span)?;
                        Ok(Val {
                            src: SrcRef::Ep(self.pin(node, 1)),
                            lsb: 0,
                            width: w,
                        })
                    }
                    UnOp::Minus => {
                        let a = self.operand(arg, w, span)?;
                        let zero = self.konst(LogicVec::filled(w, Logic4::Zero));
                        let node = self.op(NodeKind::Sub, w, "");
                        self.push_pending(&zero, self.pin(node, 0), span)?;
                        self.push_pending(&a, self.pin(node, 1), span)?;
                        Ok(Val {
                            src: SrcRef::Ep(self.pin(node, 2)),
                            lsb: 0,
                            width: w,
                        })
                    }
                }
            }
            Expr::Binary { op, lhs, rhs, .. } => {
                let kind = bin_kind(*op);
                if is_compare(*op) {
                    let iw = self.width_of(lhs, 0)?.max(self.width_of(rhs, 0)?);
                    let a = self.operand(lhs, iw, span)?;
                    let b = self.operand(rhs, iw, span)?;
                    let node = self.cmp(kind, iw);
                    self.push_pending(&a, self.pin(node, 0), span)?;
                    self.push_pending(&b, self.pin(node, 1), span)?;
                    return Ok(Val {
                        src: SrcRef::Ep(self.pin(node, 2)),
                        lsb: 0,
                        width: 1,
                    });
                }
                let w = self.width_of(e, want)?;
                let a = self.operand(lhs, w, span)?;
                let b = self.operand(rhs, w, span)?;
                let node = self.op(kind, w, "");
                self.push_pending(&a, self.pin(node, 0), span)?;
                self.push_pending(&b, self.pin(node, 1), span)?;
                Ok(Val {
                    src: SrcRef::Ep(self.pin(node, 2)),
                    lsb: 0,
                    width: w,
                })
            }
            Expr::Ternary { cond, yes, no, .. } => {
                let w = self.width_of(e, want)?;
                let c = self.operand(cond, 1, span)?;
                let y = self.operand(yes, w, span)?;
                let n = self.operand(no, w, span)?;
                let mut specs = self.specs(NodeKind::Mux, &PrimitiveParams::None);
                for (i, s) in specs.iter_mut().enumerate() {
                    s.width = if i == 2 { 1 } else { w };
                }
                let node = self.make(NodeKind::Mux, "Mux", PrimitiveParams::None, specs);
                // Mux 语义是 `sel ? in1 : in0`，故 `yes` 接 in1、`no` 接 in0。
                self.push_pending(&n, self.pin(node, 0), span)?;
                self.push_pending(&y, self.pin(node, 1), span)?;
                self.push_pending(&c, self.pin(node, 2), span)?;
                Ok(Val {
                    src: SrcRef::Ep(self.pin(node, 3)),
                    lsb: 0,
                    width: w,
                })
            }
        }
    }

    fn sel_range(&self, sel: &Sel, span: Span) -> Result<(u32, u32), Diagnostic> {
        let env = self.env.clone();
        let (lsb, msb) = match sel {
            Sel::Bit(i) => {
                let v = self.int(i, &env)?;
                (v, v)
            }
            Sel::Part { msb, lsb } => (self.int(lsb, &env)?, self.int(msb, &env)?),
        };
        if msb < lsb || lsb < 0 || msb >= u32::MAX as i64 {
            return Err(self.ctx.diag(
                DiagCode::ParamInvalid,
                format!("位区间 [{msb}:{lsb}] 非法"),
                span,
            ));
        }
        Ok((lsb as u32, (msb - lsb + 1) as u32))
    }

    /// 操作数：按上下文位宽求值，位宽不等即插入 `Resize`（需求 §4.6.4 / FR-VF-10）。
    fn operand(&mut self, e: &Expr, w: u32, span: Span) -> Result<Val, Diagnostic> {
        let v = self.lower(e, w)?;
        self.resize(&v, w, span)
    }

    /// 宽度适配：把一段视图接到 `Resize` 节点上，返回其输出视图。
    ///
    /// 源可能是线网别名或位选视图，故走 `push_pending` 而不是直接建线——第二遍的 `wire_runs`
    /// 会先按需插 `Slice` 取出那一段，再喂进 Resize 的输入端口。
    fn resize(&mut self, v: &Val, want: u32, span: Span) -> Result<Val, Diagnostic> {
        if v.width == want {
            return Ok(v.clone());
        }
        let mode = if v.width < want {
            ResizeMode::ZeroExtend
        } else {
            ResizeMode::Truncate
        };
        let params = PrimitiveParams::Resize {
            target_width: want,
            mode,
        };
        let mut specs = self.specs(NodeKind::Resize, &params);
        // 表里 Resize 输入默认 1 位；按真实源位宽改写，否则 check_wire 判不匹配。
        specs[0].width = v.width;
        let node = self.make(NodeKind::Resize, "Resize", params, specs);
        self.push_pending(v, self.pin(node, 0), span)?;
        Ok(Val {
            src: SrcRef::Ep(self.pin(node, 1)),
            lsb: 0,
            width: want,
        })
    }

    // ---------- 赋值 ----------

    /// 赋值左侧的目标 bit 槽，按 LSB→MSB 排列。
    fn lhs_slots(&mut self, lhs: &Lhs) -> Result<Vec<(String, u32)>, Diagnostic> {
        match lhs {
            Lhs::One(lv) => self.lvalue_slots(lv),
            Lhs::Concat { items, span } => {
                if items.is_empty() {
                    return Err(self.ctx.diag(DiagCode::ParamInvalid, "空拼接", *span));
                }
                let mut groups = Vec::new();
                for it in items {
                    groups.push(self.lhs_slots(it)?);
                }
                // 拼接书写序是 MSB→LSB，槽序是 LSB→MSB，故按组逆序摊平。
                Ok(groups.into_iter().rev().flatten().collect())
            }
        }
    }

    fn lvalue_slots(&mut self, lv: &Lvalue) -> Result<Vec<(String, u32)>, Diagnostic> {
        if self.env.contains_key(&lv.base.text) {
            return Err(self.ctx.diag(
                DiagCode::ParamInvalid,
                format!("`{}` 是参数，不能作为赋值目标", lv.base.text),
                lv.span,
            ));
        }
        let w = self.touch(&lv.base.text);
        let (lsb, width) = match &lv.sel {
            None => (0, w),
            Some(sel) => self.sel_range(sel, lv.span)?,
        };
        if lsb + width > w {
            return Err(self.ctx.diag(
                DiagCode::ParamInvalid,
                format!("赋值目标越界：`{}` 只有 {w} 位", lv.base.text),
                lv.span,
            ));
        }
        Ok((0..width)
            .map(|i| (lv.base.text.clone(), lsb + i))
            .collect())
    }

    fn assign(&mut self, a: &Assign) -> Result<(), Diagnostic> {
        let slots = self.lhs_slots(&a.lhs)?;
        let want = slots.len() as u32;
        let v = self.lower(&a.rhs, want)?;
        let v = self.resize(&v, want, a.span)?;
        for (i, (name, bit)) in slots.iter().enumerate() {
            self.drive(name, *bit, v.at(i as u32), a.span)?;
        }
        Ok(())
    }

    // ---------- 实例 ----------

    fn instance(&mut self, inst: &Instance) -> Result<(), Diagnostic> {
        match &inst.callee {
            Callee::Gate(g) => self.gate(*g, inst),
            Callee::Module(id) => self.submodule(id, inst),
        }
    }

    /// 门级原语降级（需求 §4.6.8）：`buf` 零节点直连，`nand`/`nor`/`xnor` 两节点。
    fn gate(&mut self, g: GateKind, inst: &Instance) -> Result<(), Diagnostic> {
        let arity = match g {
            GateKind::Not | GateKind::Buf => 1,
            _ => 2,
        };
        if inst.conns.len() != arity + 1 {
            return Err(self.ctx.diag(
                DiagCode::UnsupportedSyntax,
                format!(
                    "`{}` 门只支持 {arity} 个输入（需求 §4.6.8 的降级表按二输入定义），这里给了 {} 个连接",
                    g.word(),
                    inst.conns.len().saturating_sub(1)
                ),
                inst.span,
            ));
        }
        let out_expr = conn_expr(&inst.conns[0]).ok_or_else(|| {
            self.ctx
                .diag(DiagCode::ParamInvalid, "门的输出不能是空连接", inst.span)
        })?;
        let out_lhs = expr_lhs(out_expr).ok_or_else(|| {
            self.ctx.diag(
                DiagCode::ParamInvalid,
                "门的输出必须是信号名或位选",
                out_expr.span(),
            )
        })?;
        let slots = self.lhs_slots(&out_lhs)?;
        let w = slots.len() as u32;
        let mut ins = Vec::new();
        for c in &inst.conns[1..] {
            let e = conn_expr(c).ok_or_else(|| {
                self.ctx
                    .diag(DiagCode::ParamInvalid, "门的输入不能是空连接", inst.span)
            })?;
            ins.push(self.operand(e, w, inst.span)?);
        }
        let hint = inst.name.as_ref().map(|n| n.text.as_str()).unwrap_or("");
        let out = match g {
            GateKind::Buf => ins.remove(0),
            GateKind::Not => {
                let node = self.op(NodeKind::Not, w, hint);
                self.push_pending(&ins[0], self.pin(node, 0), inst.span)?;
                Val {
                    src: SrcRef::Ep(self.pin(node, 1)),
                    lsb: 0,
                    width: w,
                }
            }
            GateKind::And | GateKind::Or | GateKind::Xor => {
                let node = self.op(bin_gate_kind(g), w, hint);
                self.push_pending(&ins[0], self.pin(node, 0), inst.span)?;
                self.push_pending(&ins[1], self.pin(node, 1), inst.span)?;
                Val {
                    src: SrcRef::Ep(self.pin(node, 2)),
                    lsb: 0,
                    width: w,
                }
            }
            GateKind::Nand | GateKind::Nor | GateKind::Xnor => {
                let inner = self.op(bin_gate_kind(g), w, hint);
                self.push_pending(&ins[0], self.pin(inner, 0), inst.span)?;
                self.push_pending(&ins[1], self.pin(inner, 1), inst.span)?;
                let mid = Val {
                    src: SrcRef::Ep(self.pin(inner, 2)),
                    lsb: 0,
                    width: w,
                };
                let node = self.op(NodeKind::Not, w, "");
                self.push_pending(&mid, self.pin(node, 0), inst.span)?;
                Val {
                    src: SrcRef::Ep(self.pin(node, 1)),
                    lsb: 0,
                    width: w,
                }
            }
        };
        for (i, (name, bit)) in slots.iter().enumerate() {
            self.drive(name, *bit, out.at(i as u32), inst.span)?;
        }
        Ok(())
    }

    fn submodule(&mut self, id: &Ident, inst: &Instance) -> Result<(), Diagnostic> {
        let m = self.ctx.modules.get(id.text.as_str()).ok_or_else(|| {
            self.ctx.diag(
                DiagCode::Other,
                format!("实例化了未定义的模块 `{}`", id.text),
                id.span,
            )
        })?;
        let mut overrides = Env::new();
        for (i, c) in inst.params.iter().enumerate() {
            let (name, e) = match c {
                Conn::Named { port, expr } => (
                    port.text.clone(),
                    expr.as_ref().ok_or_else(|| {
                        self.ctx
                            .diag(DiagCode::ParamInvalid, "参数覆盖不能为空", inst.span)
                    })?,
                ),
                Conn::Positional(e) => {
                    let p = m.params.get(i).ok_or_else(|| {
                        self.ctx.diag(
                            DiagCode::ParamInvalid,
                            format!("模块 `{}` 只有 {} 个参数", id.text, m.params.len()),
                            inst.span,
                        )
                    })?;
                    (p.name.text.clone(), e)
                }
            };
            let env = self.env.clone();
            let v = self.int(e, &env)?;
            overrides.insert(name, v);
        }
        // 与默认值相同的覆盖不进 key：默认实例化的图名就是模块名，同环境实例共用一张子图。
        let defaults = self.defaults(m)?;
        overrides.retain(|k, v| defaults.get(k) != Some(v));
        let key = ModKey {
            module: id.text.clone(),
            env: overrides,
        };
        let sub = self.shared.module_graph(self.ctx, key)?;
        let kind = NodeKind::Submodule(SubmoduleRef { graph: sub });
        let specs = self.specs(kind, &PrimitiveParams::None);
        let hint = inst.name.as_ref().map(|n| n.text.as_str()).unwrap_or("u");
        let node = self.make(kind, hint, PrimitiveParams::None, specs.clone());

        let mut slots: Vec<Option<&Conn>> = vec![None; inst.conns.len().max(specs.len())];
        for (i, c) in inst.conns.iter().enumerate() {
            match c {
                Conn::Positional(_) => {
                    if i >= specs.len() {
                        return Err(self.ctx.diag(
                            DiagCode::ParamInvalid,
                            format!("实例 `{hint}` 的位置式连接多于子模块端口数"),
                            inst.span,
                        ));
                    }
                    slots[i] = Some(c);
                }
                Conn::Named { port, .. } => {
                    let k = specs
                        .iter()
                        .position(|s| s.name == port.text)
                        .ok_or_else(|| {
                            self.ctx.diag(
                                DiagCode::ParamInvalid,
                                format!("子模块 `{}` 没有端口 `{}`", id.text, port.text),
                                port.span,
                            )
                        })?;
                    if slots[k].is_some() {
                        return Err(self.ctx.diag(
                            DiagCode::ParamInvalid,
                            format!("端口 `{}` 被重复连接", port.text),
                            port.span,
                        ));
                    }
                    slots[k] = Some(c);
                }
            }
        }
        for (k, s) in specs.iter().enumerate() {
            let Some(c) = slots.get(k).copied().flatten() else {
                continue;
            };
            let Some(e) = conn_expr(c) else { continue };
            let ep = self.pin(node, k);
            if s.direction == Direction::In {
                let v = self.operand(e, s.width, inst.span)?;
                self.push_pending(&v, ep, inst.span)?;
            } else {
                let lhs = expr_lhs(e).ok_or_else(|| {
                    self.ctx.diag(
                        DiagCode::ParamInvalid,
                        format!("子模块输出端口 `{}` 必须接到信号名或位选", s.name),
                        e.span(),
                    )
                })?;
                let targets = self.lhs_slots(&lhs)?;
                if targets.len() as u32 != s.width {
                    // 适配只作用于表达式源；输出端口接的是赋值目标，两侧位宽都由声明定死。
                    return Err(self.ctx.diag(
                        DiagCode::WidthMismatch,
                        format!(
                            "子模块输出端口 `{}` 为 {} 位、接到的目标为 {} 位；输出侧不做宽度适配",
                            s.name,
                            s.width,
                            targets.len()
                        ),
                        inst.span,
                    ));
                }
                for (i, (name, bit)) in targets.iter().enumerate() {
                    self.drive(
                        name,
                        *bit,
                        Src {
                            src: SrcRef::Ep(ep),
                            bit: i as u32,
                        },
                        inst.span,
                    )?;
                }
            }
        }
        Ok(())
    }

    /// 模块自身的默认参数环境，求值顺序与 [`Build::eval_params`] 一致（头参数表在前、体内
    /// `parameter` 声明在后）。只用于判断实例覆盖是否等于默认值，故不带任何覆盖。
    fn defaults(&self, m: &Module) -> Result<Env, Diagnostic> {
        let mut env = Env::new();
        for p in &m.params {
            let v = self.int(&p.value, &env)?;
            env.insert(p.name.text.clone(), v);
        }
        for item in &m.items {
            if let Item::Param(p) = item {
                if env.contains_key(&p.name.text) {
                    continue;
                }
                let v = self.int(&p.value, &env)?;
                env.insert(p.name.text.clone(), v);
            }
        }
        Ok(env)
    }

    // ---------- 时序 ----------

    fn always(&mut self, a: &Always) -> Result<(), Diagnostic> {
        if let Some(diagnostic) = unsupported_async_reset(a, self.ctx.source) {
            return Err(diagnostic);
        }
        let (nba, reset) = match &a.body {
            AlwaysBody::Plain(n) => (n, None),
            AlwaysBody::Cond(c) => {
                let (Some(taken), Some(update)) = (&c.taken, &c.update) else {
                    return Err(self.ctx.diag(
                        DiagCode::UnsupportedSyntax,
                        "`if` 缺少配对的 `else` 更新分支：这是使能形状，P0 不支持 enable 导入（需求 §4.6.10）",
                        c.span,
                    ));
                };
                let (Some(tb), Some(ub)) = (lhs_base(&taken.lhs), lhs_base(&update.lhs)) else {
                    return Err(self.ctx.diag(
                        DiagCode::UnsupportedSyntax,
                        "`always` 的赋值目标必须是单个信号（不接受拼接左值）",
                        c.span,
                    ));
                };
                if tb.text != ub.text {
                    return Err(self.ctx.diag(
                        DiagCode::UnsupportedSyntax,
                        "`if` / `else` 两支赋给了不同信号，不是复位形状",
                        c.span,
                    ));
                }
                if !matches!(taken.rhs, Expr::Num { .. }) {
                    return Err(self.ctx.diag(
                        DiagCode::UnsupportedSyntax,
                        "`if` 分支的右值不是常量：无法判定为复位（需求 FR-VF-11 的 Reset 条件）",
                        taken.rhs.span(),
                    ));
                }
                (update, Some((&c.cond, taken)))
            }
        };
        let slots = self.lhs_slots(&nba.lhs)?;
        let w = slots.len() as u32;
        let init = self.init_of(&slots);
        let mut reset_value = None;
        let mut rst_net = None;
        if let Some((cond, taken)) = &reset {
            let Expr::Num { lit, .. } = &taken.rhs else {
                unreachable!()
            };
            let rv = lit_vec(lit, w)
                .map_err(|m| self.ctx.diag(DiagCode::ParamInvalid, m, taken.rhs.span()))?;
            // §4.6.10 归一化：复位常量与声明初值相同即不带独立复位值。
            if rv != init {
                reset_value = Some(rv);
            }
            let Expr::Name(id) = cond else {
                return Err(self.ctx.diag(
                    DiagCode::UnsupportedSyntax,
                    "复位条件必须是单个信号名",
                    cond.span(),
                ));
            };
            self.touch(&id.text);
            self.note_use(&id.text, PortKind::Reset, RESET_USE, id.span);
            rst_net = Some(id.text.clone());
        }
        let params = PrimitiveParams::Dff {
            edge: a.edge,
            reset: if rst_net.is_some() {
                ResetKind::Sync
            } else {
                ResetKind::None
            },
            enable: false,
            init,
            reset_value,
        };
        let hint = format!(
            "{}_q",
            lhs_base(&nba.lhs).map(|i| i.text.as_str()).unwrap_or("reg")
        );
        let specs = self.specs(NodeKind::Dff, &params);
        let node = self.make(NodeKind::Dff, &hint, params, specs);
        let n_pins = self.g.nodes[&node].ports.len();
        let d = self.operand(&nba.rhs, w, a.span)?;
        self.push_pending(&d, self.pin(node, 0), a.span)?;
        self.touch(&a.clock.text);
        self.note_use(&a.clock.text, PortKind::Clock, CLOCK_USE, a.clock.span);
        self.pending.push(Pending {
            bits: vec![Src {
                src: SrcRef::Net(a.clock.text.clone()),
                bit: 0,
            }],
            dst: self.pin(node, 1),
            span: a.span,
        });
        if let Some(r) = &rst_net {
            self.pending.push(Pending {
                bits: vec![Src {
                    src: SrcRef::Net(r.clone()),
                    bit: 0,
                }],
                dst: self.pin(node, 2),
                span: a.span,
            });
        }
        let q = self.pin(node, n_pins - 1);
        for (i, (name, bit)) in slots.iter().enumerate() {
            self.drive(
                name,
                *bit,
                Src {
                    src: SrcRef::Ep(q),
                    bit: i as u32,
                },
                a.span,
            )?;
        }
        Ok(())
    }

    fn init_of(&self, slots: &[(String, u32)]) -> LogicVec {
        let bits: Vec<Logic4> = slots
            .iter()
            .map(|(name, bit)| {
                self.nets
                    .get(name)
                    .and_then(|n| n.init.as_ref())
                    .and_then(|v| v.bits.get(*bit as usize))
                    .copied()
                    .unwrap_or(Logic4::X)
            })
            .collect();
        LogicVec::from_slice(&bits)
    }

    // ---------- 待连端口 → 连线 ----------

    fn connect_pending(&mut self) -> Result<(), Diagnostic> {
        let pending = std::mem::take(&mut self.pending);
        for p in pending {
            let want = self.port_width(p.dst);
            if p.bits.len() as u32 != want {
                return Err(self.width_err(p.bits.len() as u32, want, p.span));
            }
            let mut per_bit: Vec<Vec<Src>> = Vec::with_capacity(p.bits.len());
            for s in &p.bits {
                let drivers = self.drivers_of(s, p.span)?;
                let mut eps = Vec::with_capacity(drivers.len());
                for d in drivers {
                    eps.push(self.resolve(d, p.span)?);
                }
                per_bit.push(eps);
            }
            let layers = per_bit.iter().map(|v| v.len()).max().unwrap_or(0);
            // 多驱动保留为同一端口的多条连线：validate 按端口计数出 `MultiDriver` Warning，
            // 导入侧不做仲裁，也不静默丢弃后来的驱动。
            for k in 0..layers {
                let seq: Vec<Src> = per_bit
                    .iter()
                    .map(|v| v.get(k).unwrap_or(&v[0]).clone())
                    .collect();
                self.wire_runs(&seq, p.dst, p.span)?;
            }
        }
        Ok(())
    }

    fn drivers_of(&mut self, s: &Src, span: Span) -> Result<Vec<Src>, Diagnostic> {
        match &s.src {
            SrcRef::Ep(_) => Ok(vec![s.clone()]),
            SrcRef::Net(n) => {
                let net = self.nets.get(n).ok_or_else(|| {
                    self.ctx
                        .diag(DiagCode::ParamInvalid, format!("未知信号 `{n}`"), span)
                })?;
                let d = net.drive.get(s.bit as usize).ok_or_else(|| {
                    self.ctx.diag(
                        DiagCode::ParamInvalid,
                        format!("位选 `{n}[{}]` 越界", s.bit),
                        span,
                    )
                })?;
                if d.is_empty() {
                    return Err(self.ctx.diag(
                        DiagCode::ParamInvalid,
                        format!("`{n}[{}]` 无驱动却被读取", s.bit),
                        span,
                    ));
                }
                Ok(d.clone())
            }
        }
    }

    /// 别名（`buf` 直连）解析到真实端口；`resolving` 挡别名环。
    fn resolve(&self, s: Src, span: Span) -> Result<Src, Diagnostic> {
        let mut cur = s;
        let mut resolving: HashSet<Src> = HashSet::new();
        loop {
            let next = match &cur.src {
                SrcRef::Ep(_) => return Ok(cur),
                SrcRef::Net(n) => {
                    if !resolving.insert(cur.clone()) {
                        return Err(self.ctx.diag(
                            DiagCode::Other,
                            format!("信号 `{n}` 的直连别名成环"),
                            span,
                        ));
                    }
                    let net = self.nets.get(n).ok_or_else(|| {
                        self.ctx
                            .diag(DiagCode::ParamInvalid, format!("未知信号 `{n}`"), span)
                    })?;
                    let d = net
                        .drive
                        .get(cur.bit as usize)
                        .and_then(|v| v.first())
                        .ok_or_else(|| {
                            self.ctx.diag(
                                DiagCode::ParamInvalid,
                                format!("`{n}[{}]` 无驱动却被读取", cur.bit),
                                span,
                            )
                        })?;
                    d.clone()
                }
            };
            cur = next;
        }
    }

    /// 把一串按 LSB→MSB 排列的源位接到 `dst`：先按「同源且位号连续」归并成段，
    /// 一段直连或经 `Slice`，多段经 `Concat`（`in0` 在最高位侧）。
    fn wire_runs(&mut self, seq: &[Src], dst: Ep, span: Span) -> Result<(), Diagnostic> {
        if seq.is_empty() {
            return Ok(());
        }
        let mut runs: Vec<(Ep, u32, u32)> = Vec::new();
        for s in seq.iter().rev() {
            let SrcRef::Ep(ep) = s.src else {
                return Err(self.ctx.diag(DiagCode::Other, "别名未解析", span));
            };
            match runs.last_mut() {
                Some((e, lo, _)) if *e == ep && s.bit + 1 == *lo => *lo = s.bit,
                _ => runs.push((ep, s.bit, s.bit)),
            }
        }
        let mut srcs: Vec<Ep> = Vec::new();
        let mut widths: Vec<u32> = Vec::new();
        for (ep, lo, hi) in runs {
            let len = hi - lo + 1;
            let full = self.port_width(ep);
            if lo == 0 && len == full {
                srcs.push(ep);
            } else {
                let params = PrimitiveParams::Slice { msb: hi, lsb: lo };
                let mut specs = self.specs(NodeKind::Slice, &params);
                // 表里 Slice 输入默认 `msb+1`；导入侧按真实源位宽改写，否则 check_wire 判不匹配。
                specs[0].width = full;
                let node = self.make(NodeKind::Slice, "Slice", params, specs);
                self.wire(ep, self.pin(node, 0), full);
                srcs.push(self.pin(node, 1));
            }
            widths.push(len);
        }
        let total: u32 = widths.iter().sum();
        if srcs.len() == 1 {
            self.wire(srcs[0], dst, total);
            return Ok(());
        }
        let params = PrimitiveParams::Concat {
            widths: SmallVec::from_slice(&widths),
        };
        let specs = self.specs(NodeKind::Concat, &params);
        let node = self.make(NodeKind::Concat, "Concat", params, specs);
        for (k, s) in srcs.iter().enumerate() {
            self.wire(*s, self.pin(node, k), widths[k]);
        }
        let out = self.pin(node, srcs.len());
        self.wire(out, dst, total);
        Ok(())
    }
}

// ---------- 自由函数 ----------

/// FR-VF-11 识别集。与 `naming::is_reserved` 的保留名集是同一批名字（需求 §7.7 规则三），
/// 故先用它做门禁再分类，避免两处各写一份名单。
fn root_source_kind(name: &str) -> Option<NodeKind> {
    if !is_reserved(name) {
        return None;
    }
    Some(if name.starts_with("clk") || name == "clock" {
        NodeKind::Clock
    } else if name.starts_with("en") || name == "ce" {
        NodeKind::Enable
    } else {
        NodeKind::Reset
    })
}

/// 图名：默认环境就是模块名；参数特化后追加 `#名=值`（按参数名排序）。
/// `#` 与 `=` 不是合法标识符字符，故特化名不可能与任何模块名相撞——`validate::check_project`
/// 把重名图判 Error，而同一模块的不同特化必须各占一张图。
fn graph_name(module: &str, env: &Env) -> String {
    if env.is_empty() {
        return module.to_owned();
    }
    let parts: Vec<String> = env.iter().map(|(k, v)| format!("{k}={v}")).collect();
    format!("{module}#{}", parts.join(","))
}

fn net_kind_word(k: NetKind) -> &'static str {
    match k {
        NetKind::Wire => "wire",
        NetKind::Reg => "reg",
    }
}

fn is_compare(op: BinOp) -> bool {
    matches!(
        op,
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge
    )
}

fn bin_kind(op: BinOp) -> NodeKind {
    match op {
        BinOp::Add => NodeKind::Add,
        BinOp::Sub => NodeKind::Sub,
        BinOp::Mul => NodeKind::Mul,
        BinOp::Band => NodeKind::And,
        BinOp::Bor => NodeKind::Or,
        BinOp::Bxor => NodeKind::Xor,
        BinOp::Shl => NodeKind::Shl,
        BinOp::Shr => NodeKind::Shr,
        BinOp::Eq => NodeKind::Eq,
        BinOp::Ne => NodeKind::Neq,
        BinOp::Lt => NodeKind::Lt,
        BinOp::Le => NodeKind::Le,
        BinOp::Gt => NodeKind::Gt,
        BinOp::Ge => NodeKind::Ge,
    }
}

fn bin_gate_kind(g: GateKind) -> NodeKind {
    match g {
        GateKind::Or | GateKind::Nor => NodeKind::Or,
        GateKind::Xor | GateKind::Xnor => NodeKind::Xor,
        _ => NodeKind::And,
    }
}

fn lhs_base(l: &Lhs) -> Option<&Ident> {
    match l {
        Lhs::One(lv) => Some(&lv.base),
        Lhs::Concat { .. } => None,
    }
}

fn conn_expr(c: &Conn) -> Option<&Expr> {
    match c {
        Conn::Positional(e) => Some(e),
        Conn::Named { expr, .. } => expr.as_ref(),
    }
}

/// 表达式当左值用：只接受信号名与位选（门输出、子模块输出端口都只能接这两种）。
fn expr_lhs(e: &Expr) -> Option<Lhs> {
    match e {
        Expr::Name(id) => Some(Lhs::One(Lvalue {
            base: id.clone(),
            sel: None,
            span: id.span,
        })),
        Expr::Select { base, sel, span } => Some(Lhs::One(Lvalue {
            base: base.clone(),
            sel: Some(sel.clone()),
            span: *span,
        })),
        _ => None,
    }
}

fn radix(base: Base) -> u32 {
    match base {
        Base::Bin => 2,
        Base::Oct => 8,
        Base::Dec => 10,
        Base::Hex => 16,
    }
}

fn is_x(c: char) -> bool {
    matches!(c, 'x' | 'X')
}

fn is_z(c: char) -> bool {
    matches!(c, 'z' | 'Z' | '?')
}

fn num_int(lit: &Num) -> Result<i64, String> {
    if lit.digits.chars().any(|c| is_x(c) || is_z(c)) {
        return Err(format!(
            "字面量 `{}` 含 x/z，不能用于参数或位宽",
            lit.digits
        ));
    }
    i64::from_str_radix(&lit.digits, radix(lit.base)).map_err(|_| {
        format!(
            "字面量 `{}` 不是合法的 {} 进制整数",
            lit.digits,
            radix(lit.base)
        )
    })
}

/// 字面量 → `LogicVec`（`bits[0]` 是最低位）。非十进制按位展开，十进制按整数展开；
/// 不足位宽按 IEEE 补 0（最高位数字是 x/z 时补 x/z），超出截断。
/// 参数值 → 上下文位宽的补码位串（LSB 在前）。超出 64 位的高位按符号位延展。
fn int_vec(v: i64, w: u32) -> LogicVec {
    let bits: Vec<Logic4> = (0..w)
        .map(|i| {
            let one = if i < 64 { (v >> i) & 1 == 1 } else { v < 0 };
            if one {
                Logic4::One
            } else {
                Logic4::Zero
            }
        })
        .collect();
    LogicVec::from_slice(&bits)
}

fn lit_vec(lit: &Num, want: u32) -> Result<LogicVec, String> {
    let w = lit.width.unwrap_or(want.max(1));
    if w == 0 {
        return Err("字面量位宽为 0".to_owned());
    }
    if lit.base == Base::Dec {
        if lit.digits.chars().any(|c| is_x(c) || is_z(c)) {
            let fill = if lit.digits.chars().any(is_z) {
                Logic4::Z
            } else {
                Logic4::X
            };
            return Ok(LogicVec::filled(w, fill));
        }
        let mut u = num_int(lit)? as u64;
        let mut bits = Vec::with_capacity(w as usize);
        for _ in 0..w {
            bits.push(if u & 1 == 1 {
                Logic4::One
            } else {
                Logic4::Zero
            });
            u >>= 1;
        }
        return Ok(LogicVec::from_slice(&bits));
    }
    let per = match lit.base {
        Base::Bin => 1,
        Base::Oct => 3,
        Base::Hex => 4,
        Base::Dec => unreachable!(),
    };
    let mut bits: Vec<Logic4> = Vec::new();
    let mut pad = Logic4::Zero;
    let n = lit.digits.chars().count();
    for (i, ch) in lit.digits.chars().rev().enumerate() {
        let group: Vec<Logic4> = if is_x(ch) {
            vec![Logic4::X; per]
        } else if is_z(ch) {
            vec![Logic4::Z; per]
        } else {
            let d = ch
                .to_digit(radix(lit.base))
                .ok_or_else(|| format!("字面量 `{}` 含非法数字 `{ch}`", lit.digits))?;
            (0..per)
                .map(|k| {
                    if (d >> k) & 1 == 1 {
                        Logic4::One
                    } else {
                        Logic4::Zero
                    }
                })
                .collect()
        };
        if i == n - 1 {
            pad = group[per - 1];
        }
        bits.extend(group);
    }
    bits.resize(w as usize, pad);
    Ok(LogicVec::from_slice(&bits))
}

#[cfg(test)]
#[path = "elaborate_tests.rs"]
mod tests;
