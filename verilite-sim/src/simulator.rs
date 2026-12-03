//! 事件驱动内核主循环（设计 §6.3 / §7.2）。
//!
//! 三条步进线共用同一个调度器：`step_event` 取一个事件、`step_delta` 消费当前 tick 剩下的
//! delta 层、`step_cycle` 消费一个主时钟周期内的全部事件。节点的驱动值存在 `src`，net 的生效值
//! 存在 `values`；后者只在解析结果真的变化时才写入并记事件（§7.5 多驱动判据）。
//!
//! 求值分两条路：组合原语在负载 net 变化时由 `prim::evaluate` 重算，DFF 只由 `clk` 端口的敏感沿
//! 与异步 `rst` 端口的有效电平改写（`prim::dff_next`）。两者的结果都写进 `src`，再按 `delta + 1`
//! 把 net 的新解析值排进同 tick 的桶里。

use ahash::{AHashMap, AHashSet};
use std::collections::VecDeque;
use std::sync::Arc;

use verilite_core::{
    DiagCode, Diagnostic, Direction, EventKind, FlatEndpoint, FlatNetlist, FlatNode, FlatNodeId,
    InstancePath, Logic4, LogicVec, NodeKind, NodeStimulus, Phase, PortKind, PrimitiveParams,
    SignalId, SimEvent, StimulusVector,
};

use crate::config::SimConfig;
use crate::error::{RebuildError, SimInitError, StepError, StimulusVectorError};
use crate::eval::{self, Seed};
use crate::outcome::StepOutcome;
use crate::prim::{self, DffEvent};
use crate::scheduler::{BucketEvent, Scheduler};
use crate::time::TimeCursor;

/// 每个运行中 Clock 源的调度参数。`half_ticks` = `period_cycles`（需求 §4.6.7：半周期 =
/// `period_cycles` tick，P0 主时钟 `period_cycles = 1`，故 1 主周期 = 2 tick）。
///
/// 多时钟口径（002 §7.2）：所有运行中的 Clock 都在 tick 0 同相上升，之后按各自半周期翻转；
/// 同一 tick 的沿按「主时钟在前、其余按实例路径」排定，主时钟上升沿先提交排队 Input。
#[derive(Debug, Clone, PartialEq, Eq)]
struct ClockPlan {
    /// 激励登记的实例路径；同名路径的运行时激励用来原位更新这条计划。
    path: InstancePath,
    /// 时钟激励登记的实例在网表里找不到时为 `None`：沿照常推进，但不驱动任何 net。
    node: Option<FlatNodeId>,
    half_ticks: u64,
    running: bool,
    primary: bool,
    /// 下一条待排产的沿；`running == false` 或已消费完时为 `None`。
    next: Option<(u64, Phase)>,
    /// 运行时激励改动会加一代，桶里的旧沿据此作废。
    generation: u64,
}

impl ClockPlan {
    fn cycle_ticks(&self) -> u64 {
        self.half_ticks * 2
    }

    fn reschedule(&mut self, first_edge: u64) {
        self.next = if self.running {
            Some((first_edge, Phase::Rising))
        } else {
            None
        };
    }
}

#[derive(Debug, Clone)]
struct BramState {
    depth: usize,
    width: u32,
    words: AHashMap<u64, LogicVec>,
}

#[derive(Debug, Clone)]
struct LoadedStimulusVector {
    id: u64,
    base_tick: u64,
    vector: StimulusVector,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StimulusVectorStatus {
    pub base_tick: u64,
    pub end_tick: u64,
    pub total: usize,
    pub remaining: usize,
}

#[derive(Debug, Default)]
struct ControlNets {
    reset: Option<SignalId>,
    enable: Option<SignalId>,
}

#[derive(Debug)]
struct IdStore<T> {
    dense: Vec<Option<T>>,
    sparse: AHashMap<u32, T>,
}

impl<T> IdStore<T> {
    fn with_keys(keys: impl IntoIterator<Item = u32>) -> Self {
        let keys: Vec<u32> = keys.into_iter().collect();
        let Some(max) = keys.iter().copied().max() else {
            return Self {
                dense: Vec::new(),
                sparse: AHashMap::new(),
            };
        };
        let dense = (max as usize) < keys.len().saturating_mul(4).saturating_add(1024);
        Self {
            dense: if dense {
                (0..=max as usize).map(|_| None).collect()
            } else {
                Vec::new()
            },
            sparse: AHashMap::new(),
        }
    }

    fn from_map(
        map: impl IntoIterator<Item = (u32, T)>,
        keys: impl IntoIterator<Item = u32>,
    ) -> Self {
        let mut store = Self::with_keys(keys);
        for (id, value) in map {
            store.insert(id, value);
        }
        store
    }

    fn get(&self, id: u32) -> Option<&T> {
        self.dense
            .get(id as usize)
            .and_then(Option::as_ref)
            .or_else(|| self.sparse.get(&id))
    }

    fn get_mut(&mut self, id: u32) -> Option<&mut T> {
        if let Some(slot) = self.dense.get_mut(id as usize) {
            return slot.as_mut();
        }
        self.sparse.get_mut(&id)
    }

    fn insert(&mut self, id: u32, value: T) -> Option<T> {
        if let Some(slot) = self.dense.get_mut(id as usize) {
            return slot.replace(value);
        }
        self.sparse.insert(id, value)
    }

    fn contains_key(&self, id: u32) -> bool {
        self.get(id).is_some()
    }
}

#[derive(Debug)]
pub struct Simulator {
    netlist: FlatNetlist,
    config: SimConfig,
    time: TimeCursor,
    /// 全部 Clock 源的计划，主时钟在前、其余按实例路径排定（同一 tick 的沿据此定序）。
    clocks: Vec<ClockPlan>,
    scheduler: Scheduler,
    stimulus_vector: Option<LoadedStimulusVector>,
    consumed_vector_events: AHashSet<(u64, InstancePath)>,
    next_vector_id: u64,
    /// net 的生效值；未被驱动的信号初始为 Z（设计 §7.5）。
    values: IdStore<LogicVec>,
    signal_widths: IdStore<u32>,
    drivers: IdStore<Vec<FlatNodeId>>,
    loads: IdStore<Vec<FlatEndpoint>>,
    /// 各 Reset 源当前生效的极性：运行时激励可改写，`netlist.stimulus` 只代表建网表时的配置。
    reset_active_low: AHashMap<FlatNodeId, bool>,
    /// 节点当前驱动值。P0 的交付原语恒为单输出（需求 §7.3），故按节点键控；
    /// 子模块的多输出端口随 T1a-05 降级改按 `FlatEndpoint` 键控。
    src: IdStore<LogicVec>,
    brams: AHashMap<FlatNodeId, BramState>,
    /// Input 的配置值排队区：有主时钟时等下一个上升沿落地（需求 §4.6.1）。
    pending: AHashMap<FlatNodeId, LogicVec>,
    by_path: AHashMap<InstancePath, FlatNodeId>,
    paths: AHashMap<FlatNodeId, Arc<InstancePath>>,
    /// 端口 → 所在 net 的只读正向索引。
    ///
    /// `FlatNetlist.ends` 只登记输出侧（节点求值后写回用），输入侧的 net 藏在 `loads` 的键里；
    /// 求值要按端口取输入值，故在 `new` 里把两半合成一份。
    port_nets: AHashMap<FlatEndpoint, SignalId>,
    input_nets: AHashMap<FlatNodeId, Vec<Option<SignalId>>>,
    data_inputs: AHashMap<FlatNodeId, Vec<(usize, u32)>>,
    control_nets: AHashMap<FlatNodeId, ControlNets>,
    output_nets: AHashMap<FlatNodeId, Vec<SignalId>>,
    output_widths: AHashMap<FlatNodeId, u32>,
    load_scratch: Vec<FlatEndpoint>,
    input_scratch: Vec<LogicVec>,
    output_scratch: Vec<SignalId>,
    /// 每信号 `(tick, 值)` 变化历史，容量 `config.history_capacity`。
    history: IdStore<VecDeque<(u64, LogicVec)>>,
    /// 已就同一问题报过一次诊断的集合：初始化与步进中都可能反复命中同一 net / 同一原语类别。
    warned_seeds: AHashSet<NodeKind>,
    warned_multi: AHashSet<SignalId>,
    events: Vec<SimEvent>,
    diagnostics: Vec<Diagnostic>,
    /// `query_signal` 对未登记信号的返回值：接口签名不带 `Option`，内核不能因面板画错而 panic。
    no_signal: LogicVec,
}

impl Simulator {
    pub fn new(netlist: FlatNetlist, config: SimConfig) -> Result<Self, SimInitError> {
        init_check(&netlist)?;
        let layout = Layout::of(&netlist);
        let brams = new_brams(&netlist);
        let (src, pending) = seeds(&netlist);
        let values = IdStore::with_keys(netlist.signals.keys().copied());
        let signal_widths = IdStore::from_map(
            netlist
                .signals
                .iter()
                .map(|(id, signal)| (*id, signal.width)),
            netlist.signals.keys().copied(),
        );
        let drivers = IdStore::from_map(netlist.drivers.clone(), netlist.signals.keys().copied());
        let loads = IdStore::from_map(netlist.loads.clone(), netlist.signals.keys().copied());
        let src = IdStore::from_map(src, netlist.nodes.keys().copied());
        let reset_active_low = reset_polarities(&netlist);
        let history = IdStore::with_keys(netlist.signals.keys().copied());
        let time = TimeCursor {
            cycle: if netlist.has_primary_clock() {
                Some(0)
            } else {
                None
            },
            ..TimeCursor::default()
        };
        let mut sim = Self {
            netlist,
            config,
            time,
            clocks: layout.clocks,
            scheduler: Scheduler::new(),
            stimulus_vector: None,
            consumed_vector_events: AHashSet::new(),
            next_vector_id: 0,
            values,
            signal_widths,
            drivers,
            loads,
            reset_active_low,
            src,
            brams,
            pending,
            by_path: layout.by_path,
            paths: layout.paths,
            port_nets: layout.port_nets,
            input_nets: layout.input_nets,
            data_inputs: layout.data_inputs,
            control_nets: layout.control_nets,
            output_nets: layout.output_nets,
            output_widths: layout.output_widths,
            load_scratch: Vec::new(),
            input_scratch: Vec::new(),
            output_scratch: Vec::new(),
            history,
            warned_seeds: AHashSet::new(),
            warned_multi: AHashSet::new(),
            events: Vec::new(),
            diagnostics: Vec::new(),
            no_signal: LogicVec::from_slice(&[]),
        };
        sim.bootstrap(0);
        Ok(sim)
    }

    /// 「应用修改」的状态延续（需求 §4.6.2 / 设计 §5.7）：换网表，但不换时间。
    ///
    /// 匹配键是 `InstancePath`。匹配上的 DFF 保留 `q`；匹配不上（含位宽变了、旧状态本就取不到值）
    /// 初值为 **X** 而不是 `init`——`init` 是上电初值，「新网表里没有这个实例」不等于「它从没上过电」。
    /// Const / Input / Clock / Reset / Enable 由 `eval::seed` 按新网表的 `stimulus` 重新播种，运算
    /// 节点交给组合收敛重算。Input 的待生效值就取自这里：排队区只是激励的衍生物，面板写的每个值
    /// 都先落在 `Project.stimulus` 上，所以重新播种既是延续，也不会把用户刚改完又应用的那个值盖掉。
    ///
    /// 波形历史整块清空（P0 口径；断点由 app 在清空时刻画竖线），时间游标一格都不回滚。桶里排着的
    /// 是旧 net 的 delta 事件与旧激励写入，换网表后一条都不该再落地，故整块作废重排。
    ///
    /// 结构不合法即整次拒绝：校验全在任何改动之前，失败后旧状态一字未动（§9.3「rebuild 失败保留旧网表」）。
    pub fn rebuild(&mut self, netlist: FlatNetlist) -> Result<(), RebuildError> {
        init_check(&netlist).map_err(|e| RebuildError::IncompatibleNetlist(e.to_string()))?;
        if let Some(loaded) = &self.stimulus_vector {
            Self::validate_vector_targets(&netlist, &loaded.vector)
                .map_err(|error| RebuildError::IncompatibleNetlist(error.to_string()))?;
        }
        let held = self.held_dff_states();
        let held_brams: AHashMap<_, _> = self
            .netlist
            .instance_paths
            .iter()
            .filter_map(|(node, path)| {
                self.brams
                    .get(node)
                    .map(|state| (path.clone(), state.clone()))
            })
            .collect();
        let layout = Layout::of(&netlist);
        let tick = self.time.tick;
        let (src, pending) = seeds(&netlist);
        let src = carry_dff_state(&netlist, &held, src);
        let values = IdStore::with_keys(netlist.signals.keys().copied());
        let signal_widths = IdStore::from_map(
            netlist
                .signals
                .iter()
                .map(|(id, signal)| (*id, signal.width)),
            netlist.signals.keys().copied(),
        );
        let drivers = IdStore::from_map(netlist.drivers.clone(), netlist.signals.keys().copied());
        let loads = IdStore::from_map(netlist.loads.clone(), netlist.signals.keys().copied());
        let src = IdStore::from_map(src, netlist.nodes.keys().copied());
        let history = IdStore::with_keys(netlist.signals.keys().copied());
        self.netlist = netlist;
        self.reset_active_low = reset_polarities(&self.netlist);
        self.src = src;
        self.brams = carry_bram_states(&self.netlist, &held_brams, new_brams(&self.netlist));
        self.pending = pending;
        self.by_path = layout.by_path;
        self.paths = layout.paths;
        self.clocks = layout.clocks;
        self.port_nets = layout.port_nets;
        self.input_nets = layout.input_nets;
        self.data_inputs = layout.data_inputs;
        self.control_nets = layout.control_nets;
        self.output_nets = layout.output_nets;
        self.output_widths = layout.output_widths;
        self.load_scratch.clear();
        self.input_scratch.clear();
        self.output_scratch.clear();
        // net ID 由降级重新编号：旧生效值、旧的多驱动告警集合与旧的原语类别去重集合对新网表都没有
        // 意义，留着会把冲突或「求值未交付」报漏。
        self.values = values;
        self.signal_widths = signal_widths;
        self.drivers = drivers;
        self.loads = loads;
        self.history = history;
        self.warned_multi.clear();
        self.warned_seeds.clear();
        self.scheduler = Scheduler::new();
        // 时钟重新播种成低电平，故恢复点与初始化同口径：下一个沿就是上升沿，只是锚在当前 tick。
        self.bootstrap(tick);
        self.arm_stimulus_vector();
        Ok(())
    }

    /// 旧网表里可按 `InstancePath` 延续的 DFF 状态：换网表时唯一能带走的时序状态。
    ///
    /// Input 的待生效值不在其中——它由 `eval::seed` 从新网表的 `stimulus` 重新播种得到，那才是
    /// 面板写入的那一份。
    fn held_dff_states(&self) -> AHashMap<InstancePath, LogicVec> {
        let mut dff = AHashMap::new();
        for (node, path) in &self.netlist.instance_paths {
            if self
                .netlist
                .nodes
                .get(node)
                .is_some_and(|flat| flat.kind == NodeKind::Dff)
            {
                if let Some(value) = self.src.get(*node) {
                    dff.insert(path.clone(), value.clone());
                }
            }
        }
        dff
    }

    /// 初始化：把 net 解析与节点求值推到不动点，再记历史、发可见诊断，
    /// 并把每个运行中 Clock 的第一个上升沿挂在 `first_edge`。
    ///
    /// 初始化只写历史、不发事件：事件表示「一次变化」，而这里的值是仿真的起点而非跳变（需求 §7.4）。
    /// `new` 传 0；`rebuild` 传当前 tick——延续状态不是重新计时（需求 §4.6.2「撤销不回滚仿真时间」）。
    fn bootstrap(&mut self, first_edge: u64) {
        self.resolve_nets();
        if !self.converge() {
            self.warn_nonconvergence();
        }
        for net in self.sorted_nets() {
            let width = self.net_width(net);
            let value = self
                .values
                .get(net)
                .cloned()
                .unwrap_or_else(|| LogicVec::filled(width, Logic4::Z));
            self.record_history(net, &value);
        }
        let mut unevaluated: Vec<(FlatNodeId, NodeKind)> = self
            .netlist
            .nodes
            .iter()
            .filter(|(node, _)| {
                self.output_widths.contains_key(node) && !self.src.contains_key(**node)
            })
            .map(|(node, flat)| (*node, flat.kind))
            .collect();
        unevaluated.sort_unstable_by_key(|(node, _)| *node);
        for (_, kind) in unevaluated {
            self.warn_unevaluated(kind);
        }
        for plan in &mut self.clocks {
            plan.reschedule(first_edge);
        }
    }

    /// net ID 升序：不动点迭代与诊断顺序都要可复现（设计 §14.1 R-04）。
    fn sorted_nets(&self) -> Vec<SignalId> {
        let mut nets: Vec<SignalId> = self.netlist.signals.keys().copied().collect();
        nets.sort_unstable();
        nets
    }

    /// 需要求值的节点，按 ID 升序。源节点也在其中：`prim::evaluate` 对它们返回
    /// `NotEvaluable`，不会覆盖激励写入的驱动值。
    fn evaluable_nodes(&self) -> Vec<FlatNodeId> {
        let mut nodes: Vec<FlatNodeId> = self.output_widths.keys().copied().collect();
        nodes.sort_unstable();
        nodes
    }

    /// 按 §7.5 重新解析所有 net 的生效值，返回是否有 net 变化。
    fn resolve_nets(&mut self) -> bool {
        let mut changed = false;
        for net in self.sorted_nets() {
            let value = self.resolve_net(net);
            if self.values.get(net) != Some(&value) {
                self.values.insert(net, value);
                changed = true;
            }
        }
        changed
    }

    /// 初始化用的组合不动点：节点求值与 net 解析互相依赖（异步复位已有效的 DFF 要靠组合值定
    /// `q`），按 ID 升序反复求到两边都不再变化。
    ///
    /// 迭代上限取节点数 + 1：无环网表每轮至少把一条链推进一级，而链长不超过节点数。
    ///
    /// P0 门对 X 是吸收态、初始化又把所有未驱动 net 起点定为 X/Z，所以真组合环在这里通常直接停在
    /// X；不收敛只可能是新增原语带来的，报一条诊断后带最后一轮的值继续仿真——静默返回一个未定值比
    /// 报错更难查。步进期的振荡由 `delta_limit` 收口（设计 §7.2）。
    fn converge(&mut self) -> bool {
        let nodes = self.evaluable_nodes();
        for _ in 0..=nodes.len() {
            let mut changed = false;
            for node in &nodes {
                changed |= self.evaluate_node(*node);
            }
            changed |= self.resolve_nets();
            if !changed {
                return true;
            }
        }
        false
    }

    /// 求一个节点并把结果登记进 `src`，返回驱动值是否变化。
    ///
    /// 未登记的情况有三种，都不动 `src`：源节点的值来自激励、DFF 本次不改状态、求值还没写。
    /// 最后一种让 net 解析不出驱动值，按 X 走，并由 `bootstrap` 按原语类别发一条可见诊断。
    fn evaluate_node(&mut self, node: FlatNodeId) -> bool {
        let Some(&width) = self.output_widths.get(&node) else {
            return false;
        };
        let next = {
            let Some(flat) = self.netlist.nodes.get(&node) else {
                return false;
            };
            if flat.kind == NodeKind::Dff {
                self.dff_initial_state(node, &flat.params, width)
            } else if flat.kind == NodeKind::Bram {
                Some(self.bram_read(node, width))
            } else {
                let mut ins = std::mem::take(&mut self.input_scratch);
                ins.clear();
                if let Some(inputs) = self.data_inputs.get(&node) {
                    ins.extend(
                        inputs
                            .iter()
                            .map(|(index, width)| self.port_value(node, *index, *width)),
                    );
                }
                let outcome = prim::evaluate(flat.kind, &flat.params, &ins, width);
                self.input_scratch = ins;
                match outcome {
                    prim::Outcome::Value(value) => Some(value),
                    prim::Outcome::NotEvaluable | prim::Outcome::Undelivered => None,
                }
            }
        };
        let Some(value) = next else { return false };
        if self.src.get(node).is_some_and(|held| *held == value) {
            return false;
        }
        self.src.insert(node, value);
        true
    }

    /// 初始化时 DFF 的异步复位若已处于有效电平，立即写复位值：`init` 只是上电初值，
    /// 异步复位压过它（需求 §4.6.6 步骤 1、3）。其余情况保留 `eval::seed` 写入的 `init`。
    fn dff_initial_state(
        &self,
        node: FlatNodeId,
        params: &PrimitiveParams,
        width: u32,
    ) -> Option<LogicVec> {
        if !self.is_reset_asserted(self.port_net(node, PortKind::Reset)?) {
            return None;
        }
        let hold = LogicVec::filled(width, Logic4::Zero);
        prim::dff_next(params, DffEvent::Reset, &hold, true, true, width)
    }

    fn bram_port(&self, node: FlatNodeId, role: &str) -> Option<(usize, u32)> {
        self.netlist
            .nodes
            .get(&node)?
            .ports
            .iter()
            .enumerate()
            .find_map(|(index, port)| {
                (port.direction == Direction::In
                    && port.kind == PortKind::Data
                    && port.name.ends_with(&format!(".{role}")))
                .then_some((index, port.width))
            })
    }

    fn bram_input(&self, node: FlatNodeId, role: &str) -> LogicVec {
        let (index, width) = self
            .bram_port(node, role)
            .unwrap_or((0, prim::output_width(&self.netlist.nodes[&node])));
        self.port_value(node, index, width)
    }

    fn bram_read(&self, node: FlatNodeId, width: u32) -> LogicVec {
        let unknown = LogicVec::filled(width, Logic4::X);
        let (Some(state), Some(address)) = (
            self.brams.get(&node),
            bram_address(&self.bram_input(node, "raddr")),
        ) else {
            return unknown;
        };
        usize::try_from(address)
            .ok()
            .filter(|address| *address < state.depth)
            .and_then(|address| state.words.get(&(address as u64)))
            .cloned()
            .unwrap_or(unknown)
    }

    fn write_bram(&mut self, node: FlatNodeId) {
        if low_bit(&self.bram_input(node, "we")) != Logic4::One {
            return;
        }
        let Some(address) = bram_address(&self.bram_input(node, "waddr")) else {
            return;
        };
        let value = self.bram_input(node, "wdata");
        let Some(state) = self.brams.get_mut(&node) else {
            return;
        };
        let Ok(address) = usize::try_from(address) else {
            return;
        };
        if address >= state.depth {
            return;
        }
        state.words.insert(address as u64, value);
    }

    fn is_bram_posedge(
        &self,
        node: FlatNodeId,
        port: u8,
        signal: SignalId,
        old: &LogicVec,
    ) -> bool {
        self.bram_port(node, "clk")
            .is_some_and(|(index, _)| index as u8 == port)
            && low_bit(old) == Logic4::Zero
            && low_bit(&self.net_value(signal)) == Logic4::One
    }

    /// 按时序节点的端口顺序取第 `index` 个数据输入（`Dff.d`）；没有数据端口是畸形网表，取 X。
    fn first_data_input(&self, node: FlatNodeId, width: u32) -> LogicVec {
        self.data_inputs
            .get(&node)
            .and_then(|inputs| inputs.first())
            .map(|(index, width)| self.port_value(node, *index, *width))
            .unwrap_or_else(|| LogicVec::filled(width, Logic4::X))
    }

    /// 按端口类型取该节点输入端口所在的 net。
    ///
    /// 槽位会随 DFF 的 `reset` / `enable` 关闭而增删（naming 规则一），故按 `PortKind` 找而不按
    /// 下标；`ends` 缺项即该端口未连线。
    fn port_net(&self, node: FlatNodeId, kind: PortKind) -> Option<SignalId> {
        let controls = self.control_nets.get(&node)?;
        match kind {
            PortKind::Reset => controls.reset,
            PortKind::Enable => controls.enable,
            _ => self
                .port_index(node, Direction::In, kind)
                .and_then(|index| {
                    self.net_at(FlatEndpoint {
                        node,
                        port: index as u8,
                    })
                }),
        }
    }

    fn net_at(&self, endpoint: FlatEndpoint) -> Option<SignalId> {
        self.port_nets.get(&endpoint).copied()
    }

    fn port_index(&self, node: FlatNodeId, direction: Direction, kind: PortKind) -> Option<usize> {
        self.netlist
            .nodes
            .get(&node)?
            .ports
            .iter()
            .position(|port| port.direction == direction && port.kind == kind)
    }

    fn port_value(&self, node: FlatNodeId, index: usize, width: u32) -> LogicVec {
        match self
            .input_nets
            .get(&node)
            .and_then(|ports| ports.get(index))
            .copied()
            .flatten()
        {
            Some(net) => self.net_value(net),
            None => LogicVec::filled(width, Logic4::Z),
        }
    }

    /// net 的当前生效值；`values` 缺项按 Z 取，只在初始化期出现。
    fn net_value(&self, net: SignalId) -> LogicVec {
        let width = self.net_width(net);
        self.values
            .get(net)
            .cloned()
            .unwrap_or_else(|| LogicVec::filled(width, Logic4::Z))
    }

    /// 复位有效电平由**驱动该 net 的 Reset 源**决定：`active_low` 挂在源实例的激励上
    /// （需求 §4.6.9），DFF 参数里没有极性。组合逻辑或子图边界驱动的复位网络按高有效。
    fn is_reset_asserted(&self, net: SignalId) -> bool {
        let active = self
            .drivers
            .get(net)
            .and_then(|drivers| {
                drivers
                    .iter()
                    .find_map(|driver| self.reset_active_low.get(driver).copied())
            })
            .map(active_level)
            .unwrap_or(Logic4::One);
        low_bit(&self.net_value(net)) == active
    }

    /// 使能端口：没有该端口即恒使能（`enable: false` 时槽位不存在）；有则只认 1，
    /// X/Z 按不使能处理（Verilog `if (ce)` 的假分支）。
    fn is_enabled(&self, node: FlatNodeId) -> bool {
        match self.port_net(node, PortKind::Enable) {
            None => true,
            Some(net) => low_bit(&self.net_value(net)) == Logic4::One,
        }
    }

    /// DFF 在一次端口变化后的新状态；`None` = 保持当前 `q`。
    ///
    /// 只有 `clk` 端口的敏感沿与 `rst` 端口的变化能改状态：数据与使能端口的变化只是等下一个沿
    /// 采样的输入（需求 §4.6.9：Enable 下一上升沿生效）。
    fn dff_state_after(
        &self,
        node: FlatNodeId,
        port: u8,
        signal: SignalId,
        old: &LogicVec,
    ) -> Option<LogicVec> {
        let flat = self.netlist.nodes.get(&node)?;
        let params = match &flat.params {
            params @ PrimitiveParams::Dff { .. } => params,
            _ => return None,
        };
        let width = prim::output_width(flat);
        let kind = flat.ports.get(port as usize)?.kind;
        let event = match kind {
            PortKind::Clock => DffEvent::Clock {
                old: low_bit(old),
                new: low_bit(&self.net_value(signal)),
            },
            PortKind::Reset => DffEvent::Reset,
            _ => return None,
        };
        let d = self.first_data_input(node, width);
        let rst_active = self
            .port_net(node, PortKind::Reset)
            .is_some_and(|net| self.is_reset_asserted(net));
        let en_active = self.is_enabled(node);
        prim::dff_next(params, event, &d, rst_active, en_active, width)
    }

    pub fn has_primary_clock(&self) -> bool {
        self.netlist.has_primary_clock()
    }

    /// 主时钟计划：全表第一条 `primary`（`clock_plans` 已把主时钟排在最前）。
    fn primary_plan(&self) -> Option<&ClockPlan> {
        self.clocks.iter().find(|plan| plan.primary)
    }

    pub fn time(&self) -> TimeCursor {
        self.time
    }

    pub fn config(&self) -> SimConfig {
        self.config
    }

    pub fn query_signal(&self, id: SignalId) -> &LogicVec {
        self.values.get(id).unwrap_or(&self.no_signal)
    }

    /// 某实例的某端口落在哪个 net 上：GUI 连线着色与波形取迹的读数入口（设计 §7.7）。
    ///
    /// `slot` 是编辑期 `Node.ports` 的下标，与降级期 `endpoint_of` 同一口径（§4.6）；实例路径由
    /// 节点名拼成，故改名后要重新降级才取得到值。取不到 = 该端口不属于本次降级的网表。
    pub fn signal_of_port(&self, path: &InstancePath, slot: u8) -> Option<SignalId> {
        let node = *self.by_path.get(path)?;
        self.net_at(FlatEndpoint { node, port: slot })
    }

    pub fn query_waveform(&mut self, id: SignalId) -> crate::time::WaveSlice<'_> {
        if let Some(history) = self.history.get_mut(id) {
            history.make_contiguous();
        }
        crate::time::WaveSlice {
            changes: self.history.get(id).map(|h| h.as_slices().0).unwrap_or(&[]),
        }
    }

    pub fn drain_events(&mut self) -> Vec<SimEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn drain_diagnostics(&mut self) -> Vec<Diagnostic> {
        std::mem::take(&mut self.diagnostics)
    }

    /// 把面板激励排到下一个 tick，由事件循环按既有 Input / Clock / Reset 规则生效。
    pub fn schedule_stimulus(&mut self, path: InstancePath, value: NodeStimulus) {
        self.scheduler.push(
            self.time.tick + 1,
            BucketEvent::StimulusApply {
                path,
                value,
                sequence_id: None,
                before_anchors: false,
            },
        );
    }

    /// 原子替换当前向量，并以当前 tick 为相对零点。向量事件排在同 tick 的时钟沿之前。
    pub fn load_stimulus_vector(
        &mut self,
        vector: StimulusVector,
    ) -> Result<(), StimulusVectorError> {
        if vector.events.is_empty() {
            return Err(StimulusVectorError::NoEvents);
        }
        let base_tick = self.time.tick;
        let mut keys = AHashSet::new();
        for event in &vector.events {
            base_tick
                .checked_add(event.tick)
                .ok_or(StimulusVectorError::TickOverflow { tick: event.tick })?;
            if !keys.insert((event.tick, event.path.clone())) {
                return Err(StimulusVectorError::DuplicateEvent {
                    path: event.path.clone(),
                    tick: event.tick,
                });
            }
        }
        Self::validate_vector_targets(&self.netlist, &vector)?;

        let id = self.next_vector_id.wrapping_add(1);
        if let Some(old) = self.stimulus_vector.take() {
            self.scheduler.remove_sequence(old.id);
        }
        self.consumed_vector_events.clear();
        self.next_vector_id = id;
        self.stimulus_vector = Some(LoadedStimulusVector {
            id,
            base_tick,
            vector,
        });
        self.arm_stimulus_vector();
        Ok(())
    }

    pub fn stimulus_vector_status(&self) -> Option<StimulusVectorStatus> {
        let loaded = self.stimulus_vector.as_ref()?;
        let end_tick = loaded
            .vector
            .events
            .iter()
            .filter_map(|event| loaded.base_tick.checked_add(event.tick))
            .max()
            .unwrap_or(loaded.base_tick);
        Some(StimulusVectorStatus {
            base_tick: loaded.base_tick,
            end_tick,
            total: loaded.vector.events.len(),
            remaining: self.scheduler.sequence_remaining(loaded.id),
        })
    }

    fn validate_vector_targets(
        netlist: &FlatNetlist,
        vector: &StimulusVector,
    ) -> Result<(), StimulusVectorError> {
        let by_path: AHashMap<_, _> = netlist
            .instance_paths
            .iter()
            .map(|(node, path)| (path, node))
            .collect();
        for event in &vector.events {
            let Some(node) = by_path.get(&event.path) else {
                return Err(StimulusVectorError::InvalidTarget {
                    path: event.path.clone(),
                    reason: "网表中没有该实例路径".into(),
                });
            };
            let Some(flat) = netlist.nodes.get(node) else {
                return Err(StimulusVectorError::InvalidTarget {
                    path: event.path.clone(),
                    reason: "网表中没有该节点".into(),
                });
            };
            if flat.kind != NodeKind::Input {
                return Err(StimulusVectorError::InvalidTarget {
                    path: event.path.clone(),
                    reason: "目标不是 Input".into(),
                });
            }
            let width = flat
                .ports
                .iter()
                .find(|port| port.direction == Direction::Out)
                .map(|port| port.width);
            let Some(width) = width else {
                return Err(StimulusVectorError::InvalidTarget {
                    path: event.path.clone(),
                    reason: "Input 没有输出端口".into(),
                });
            };
            if event.value.bits.len() != width as usize {
                return Err(StimulusVectorError::InvalidTarget {
                    path: event.path.clone(),
                    reason: format!("需要 {width} 位，文件给出 {} 位", event.value.bits.len()),
                });
            }
        }
        Ok(())
    }

    fn arm_stimulus_vector(&mut self) {
        let Some(loaded) = self.stimulus_vector.clone() else {
            return;
        };
        for event in loaded.vector.events {
            let Some(tick) = loaded.base_tick.checked_add(event.tick) else {
                continue;
            };
            if tick < self.time.tick
                || self
                    .consumed_vector_events
                    .contains(&(tick, event.path.clone()))
            {
                continue;
            }
            self.scheduler.push(
                tick,
                BucketEvent::StimulusApply {
                    path: event.path,
                    value: NodeStimulus::Input(event.value),
                    sequence_id: Some(loaded.id),
                    before_anchors: true,
                },
            );
        }
    }

    /// 取下一个事件（设计 §7.2 主循环）。空队列是需求 §4.6.4 的正常静止态，返回空 outcome 而不报错。
    pub fn step_event(&mut self) -> Result<StepOutcome, StepError> {
        let starts = self.marks();
        let Some((tick, event)) = self.pop_next_event() else {
            return Ok(StepOutcome::empty());
        };
        self.run_event(tick, event)?;
        Ok(self.outcome_since(starts))
    }

    /// 消费当前 tick 内剩下的 delta 层；更晚 tick 的事件留在桶里（设计 §6.3）。
    pub fn step_delta(&mut self) -> Result<StepOutcome, StepError> {
        let starts = self.marks();
        let tick = self.time.tick;
        loop {
            self.materialize_edges(tick);
            let Some((at, event)) = self.scheduler.pop_until(tick) else {
                break;
            };
            self.run_event(at, event)?;
        }
        self.time.delta = 0;
        Ok(self.outcome_since(starts))
    }

    /// 推进一个主时钟周期（`2 * period_cycles` tick），消费该窗口内的全部事件。
    ///
    /// 停止的主时钟同样报 `NoPrimaryClock`：需求 §4.6.5 规定 tick 由事件推进，空转不算周期。
    /// 窗口内其它 Clock 的沿照常消费。
    pub fn step_cycle(&mut self) -> Result<StepOutcome, StepError> {
        let Some(plan) = self.primary_plan().filter(|plan| plan.running).cloned() else {
            return Err(StepError::NoPrimaryClock);
        };
        let starts = self.marks();
        self.advance_ticks(plan.cycle_ticks())?;
        Ok(self.outcome_since(starts))
    }

    /// 控制栏「复位」：需求 §4.6.6 的五步序列（设计 §7.2）。
    ///
    /// 不重置 tick 计数。步骤 2/4 的复位电平按「源写入」立即落地，所以异步复位不等时钟沿就把 `q`
    /// 拉成 `reset_value`，同步复位只在步骤 3 的上升沿改写 `q`；无主时钟时跳过步骤 3，同步复位
    /// 因此不生效。任一步 delta 超限立即 `Err`，已落地的状态保留（暂停仿真由 app 层做）。
    pub fn run_reset_sequence(&mut self) -> Result<StepOutcome, StepError> {
        let starts = self.marks();
        self.write_dff_init();
        self.apply_reset_levels(true);
        if let Some(plan) = self.primary_plan().filter(|plan| plan.running).cloned() {
            // 需求 §4.6.6 写作「推进 2 tick（一个主时钟周期）」：P0 主时钟 `period_cycles = 1`，
            // 两者等价；按周期推进可保证序列结束时时钟相位与开始时一致。
            self.advance_ticks(plan.cycle_ticks())?;
        }
        self.apply_reset_levels(false);
        self.drain_tick()?;
        Ok(self.outcome_since(starts))
    }

    /// 步骤 1 的写入目标：按节点 ID 升序，避免 `AHashMap` 的迭代顺序进入事件流（设计 §7.2）。
    fn dff_init_targets(&self) -> Vec<(FlatNodeId, LogicVec)> {
        let mut inits: Vec<(FlatNodeId, LogicVec)> = self
            .netlist
            .nodes
            .iter()
            .filter(|(_, flat)| flat.kind == NodeKind::Dff)
            .filter_map(|(node, flat)| {
                prim::dff_init(&flat.params, prim::output_width(flat)).map(|init| (*node, init))
            })
            .collect();
        inits.sort_unstable_by_key(|(node, _)| *node);
        inits
    }

    /// 步骤 1：把每个 DFF 的 `init` 重新写成上电初值。
    ///
    /// 走 `drive_source` 而不是排事件：init 是状态的起点，写下去就要立刻惊动下游组合逻辑。
    fn write_dff_init(&mut self) {
        for (node, init) in self.dff_init_targets() {
            self.drive_source(node, init, EventKind::SignalChange);
        }
    }

    /// 推进 `ticks` 个 tick 并消费该窗口内的全部事件；`step_cycle` 与复位序列步骤 3 共用。
    fn advance_ticks(&mut self, ticks: u64) -> Result<(), StepError> {
        let limit = self.time.tick + ticks;
        loop {
            self.materialize_edges(limit);
            let Some((tick, event)) = self.scheduler.pop_until(limit) else {
                break;
            };
            self.run_event(tick, event)?;
        }
        self.time.tick = limit;
        self.time.delta = 0;
        Ok(())
    }

    /// 排空当前 tick 剩下的 delta 层，不再具象化新的时钟沿（复位序列步骤 5 的「delta 收敛」）。
    fn drain_tick(&mut self) -> Result<(), StepError> {
        let tick = self.time.tick;
        loop {
            let Some((at, event)) = self.scheduler.pop_until(tick) else {
                break;
            };
            self.run_event(at, event)?;
        }
        self.time.delta = 0;
        Ok(())
    }

    fn marks(&self) -> (usize, usize) {
        (self.events.len(), self.diagnostics.len())
    }

    /// 先把不晚于最近待办时刻的时钟沿具象化进桶，再按 `(tick, delta)` 升序取最早的一个事件。
    fn pop_next_event(&mut self) -> Option<(u64, BucketEvent)> {
        let horizon = match (self.scheduler.peek_tick(), self.next_clock_tick()) {
            (Some(tick), Some(edge)) => tick.min(edge),
            (Some(tick), None) => tick,
            (None, Some(edge)) => edge,
            (None, None) => return None,
        };
        self.materialize_edges(horizon);
        self.scheduler.pop_earliest()
    }

    /// 全部 Clock 计划里最早一条待排沿的 tick。
    fn next_clock_tick(&self) -> Option<u64> {
        self.clocks
            .iter()
            .filter_map(|plan| plan.next.map(|(tick, _)| tick))
            .min()
    }

    /// 把各 Clock 计划里不晚于 `up_to` 的沿落成桶事件并推进各自的锚点。
    ///
    /// 计划按「主时钟在前、其余按实例路径」排序，故同一 tick 的沿按该顺序入桶；主时钟上升沿
    /// 的调度 `rank` 更高（见 `BucketEvent::rank`），先提交排队 Input。
    fn materialize_edges(&mut self, up_to: u64) {
        for (index, plan) in self.clocks.iter_mut().enumerate() {
            while let Some((tick, phase)) = plan.next {
                if tick > up_to {
                    break;
                }
                let event = BucketEvent::ClockEdge {
                    clock: index,
                    generation: plan.generation,
                    phase,
                    primary: plan.primary,
                };
                plan.next = Some((tick + plan.half_ticks, phase.opposite()));
                self.scheduler.push(tick, event);
            }
        }
    }

    fn run_event(&mut self, tick: u64, event: BucketEvent) -> Result<(), StepError> {
        let delta = event.delta();
        if delta >= self.config.delta_limit {
            return Err(StepError::DeltaLimitExceeded { tick });
        }
        self.time.tick = tick;
        self.time.delta = delta;
        match event {
            BucketEvent::SignalChange { signal, .. } => {
                // 同 tick 后续输入可能已重算该驱动，排队的快照必须按当前驱动重新解析。
                let new = self.resolve_net(signal);
                if let Some(old) = self.apply_signal_change(signal, new, EventKind::SignalChange) {
                    self.propagate_downstream(signal, &old, delta);
                }
            }
            BucketEvent::StimulusApply {
                path,
                value,
                sequence_id,
                ..
            } => {
                if sequence_id.is_some() {
                    self.consumed_vector_events.insert((tick, path.clone()));
                }
                self.apply_stimulus(&path, &value)
            }
            BucketEvent::ClockEdge {
                clock,
                generation,
                phase,
                primary: _,
            } => self.apply_clock_edge(clock, generation, phase)?,
            BucketEvent::ResetAssert => self.apply_reset_levels(true),
            BucketEvent::ResetRelease => self.apply_reset_levels(false),
        }
        Ok(())
    }

    /// 写入 net 并记录事件。返回变化前的值；同值写入返回 `None`，既不记事件也不惊动负载
    /// （组合收敛的判据）。
    fn apply_signal_change(
        &mut self,
        signal: SignalId,
        new: LogicVec,
        kind: EventKind,
    ) -> Option<LogicVec> {
        let width = self.net_width(signal);
        let old = self
            .values
            .insert(signal, new.clone())
            .unwrap_or_else(|| LogicVec::filled(width, Logic4::Z));
        if old == new {
            return None;
        }
        self.record_history(signal, &new);
        self.events.push(SimEvent {
            time: self.time.tick,
            cycle: self.time.cycle,
            delta: self.time.delta,
            phase: phase_of(&new),
            signal,
            old: old.clone(),
            new,
            kind,
            path: self.driver_path(signal),
        });
        Some(old)
    }

    /// net 变化后处理它的负载：组合节点重求值，DFF 只在敏感沿与异步复位下改状态，
    /// 变化结果以 `delta + 1` 排进同 tick 的桶（设计 §7.2）。
    fn propagate_downstream(&mut self, signal: SignalId, old: &LogicVec, delta: u32) {
        let Some(loads) = self.loads.get(signal) else {
            return;
        };
        let mut scratch = std::mem::take(&mut self.load_scratch);
        scratch.clear();
        scratch.extend_from_slice(loads);
        for load in scratch.drain(..) {
            let Some(kind) = self.netlist.nodes.get(&load.node).map(|flat| flat.kind) else {
                continue;
            };
            if !self.output_widths.contains_key(&load.node) {
                continue;
            }
            if kind == NodeKind::Dff {
                let next = self.dff_state_after(load.node, load.port, signal, old);
                let Some(value) = next else { continue };
                if self.src.get(load.node).is_some_and(|held| *held == value) {
                    continue;
                }
                self.src.insert(load.node, value);
            } else {
                if kind == NodeKind::Bram && self.is_bram_posedge(load.node, load.port, signal, old)
                {
                    self.write_bram(load.node);
                }
                self.evaluate_node(load.node);
            }
            self.push_outputs(load.node, delta);
        }
        self.load_scratch = scratch;
    }

    /// 把节点每个输出 net 的新解析值排到 `delta + 1`；同值不排。
    fn push_outputs(&mut self, node: FlatNodeId, delta: u32) {
        let Some(outputs) = self.output_nets.get(&node) else {
            return;
        };
        let mut scratch = std::mem::take(&mut self.output_scratch);
        scratch.clear();
        scratch.extend_from_slice(outputs);
        let tick = self.time.tick;
        let next = delta + 1;
        for net in scratch.drain(..) {
            let value = self.resolve_net(net);
            if self.values.get(net) == Some(&value) {
                continue;
            }
            self.scheduler.push(
                tick,
                BucketEvent::SignalChange {
                    delta: next,
                    signal: net,
                    new: value,
                },
            );
        }
        self.output_scratch = scratch;
    }

    /// 源节点写入驱动值，并把它每个输出 net 的解析结果立即落地（源写入不是组合链的一环）。
    fn drive_source(&mut self, node: FlatNodeId, value: LogicVec, kind: EventKind) {
        self.src.insert(node, value);
        let Some(outputs) = self.output_nets.get(&node) else {
            return;
        };
        let mut scratch = std::mem::take(&mut self.output_scratch);
        scratch.clear();
        scratch.extend_from_slice(outputs);
        let delta = self.time.delta;
        for net in scratch.drain(..) {
            let resolved = self.resolve_net(net);
            if let Some(old) = self.apply_signal_change(net, resolved, kind) {
                self.propagate_downstream(net, &old, delta);
            }
        }
        self.output_scratch = scratch;
    }

    /// 时钟沿：主时钟上升沿提交 Input 的排队值、收敛组合逻辑并推进周期数，然后按相位驱动
    /// 该时钟 net（需求 §4.6.1 / §4.6.7）。其它 Clock 的沿只翻转自己的 net，不改周期数。
    fn apply_clock_edge(
        &mut self,
        clock: usize,
        generation: u64,
        phase: Phase,
    ) -> Result<(), StepError> {
        let Some(plan) = self.clocks.get(clock) else {
            return Ok(());
        };
        // 运行时激励改过这条计划：桶里的旧沿按代际作废（不动相位），新沿已由改动的入口重排。
        if plan.generation != generation {
            return Ok(());
        }
        self.time.phase = phase;
        let (node, primary, cycle_ticks) = (plan.node, plan.primary, plan.cycle_ticks());
        if phase == Phase::Rising && primary {
            self.time.cycle = Some(self.time.tick / cycle_ticks);
            self.commit_pending_inputs();
            self.settle_signals_at_current_tick()?;
        }
        let bit = match phase {
            Phase::Rising => Logic4::One,
            Phase::Falling => Logic4::Zero,
        };
        if let Some(node) = node {
            self.drive_source(node, LogicVec::from_slice(&[bit]), EventKind::ClockEdge);
        }
        Ok(())
    }

    /// Input 在同沿生效后，先让它的组合下游收敛，DFF 才采样时钟沿前的数据。
    fn settle_signals_at_current_tick(&mut self) -> Result<(), StepError> {
        let tick = self.time.tick;
        while let Some((at, event)) = self.scheduler.pop_signal_until(tick) {
            self.run_event(at, event)?;
        }
        Ok(())
    }

    /// 排队值按节点 ID 升序落地，保证同沿多输入时事件顺序可复现。
    fn commit_pending_inputs(&mut self) {
        let mut nodes: Vec<FlatNodeId> = self.pending.keys().copied().collect();
        nodes.sort_unstable();
        for node in nodes {
            let Some(value) = self.pending.remove(&node) else {
                continue;
            };
            self.drive_source(node, value, EventKind::ClockEdge);
        }
    }

    /// 面板写入的激励。实例不存在（画错或已删除）静默忽略：内核不因 UI 状态 panic。
    fn apply_stimulus(&mut self, path: &InstancePath, value: &NodeStimulus) {
        let Some(node) = self.by_path.get(path).copied() else {
            return;
        };
        let Some(kind) = self.netlist.nodes.get(&node).map(|flat| flat.kind) else {
            return;
        };
        match (kind, value) {
            // 有主时钟时 Input 的改动待生效至下一个上升沿（需求 §4.6.1）。
            (NodeKind::Input, NodeStimulus::Input(bits)) => {
                if self.primary_plan().is_some() {
                    self.pending.insert(node, bits.clone());
                } else {
                    self.drive_source(node, bits.clone(), EventKind::SignalChange);
                }
            }
            (NodeKind::Reset, NodeStimulus::Reset { active_low, value }) => {
                self.reset_active_low.insert(node, *active_low);
                let active = *value == active_level(*active_low);
                let kind = if active {
                    EventKind::ResetAssert
                } else {
                    EventKind::ResetRelease
                };
                self.drive_source(node, LogicVec::from_slice(&[*value]), kind);
            }
            (NodeKind::Enable, NodeStimulus::Enable { value }) => self.drive_source(
                node,
                LogicVec::from_slice(&[*value]),
                EventKind::SignalChange,
            ),
            (
                NodeKind::Clock,
                NodeStimulus::Clock {
                    period_cycles,
                    primary,
                    running,
                },
            ) => self.update_clock_stimulus(path, node, *period_cycles, *primary, *running),
            // 激励形状与节点类别不符：validate 在编辑期拦下，这里不改驱动值。
            _ => {}
        }
    }

    /// 运行时更新一条 Clock 计划：同路径原位更新，新路径追加。
    ///
    /// 已具象化的旧沿靠 `generation` 作废；新计划从当前 tick 重新起相位，与 rebuild 同口径。
    fn update_clock_stimulus(
        &mut self,
        path: &InstancePath,
        node: FlatNodeId,
        period_cycles: u64,
        primary: bool,
        running: bool,
    ) {
        let half_ticks = period_cycles.max(1);
        let index = match self.clocks.iter().position(|plan| plan.path == *path) {
            Some(index) => index,
            None => {
                self.clocks.push(ClockPlan {
                    path: path.clone(),
                    node: Some(node),
                    half_ticks,
                    running,
                    primary,
                    next: None,
                    generation: 0,
                });
                self.clocks.len() - 1
            }
        };
        if primary {
            for (other, plan) in self.clocks.iter_mut().enumerate() {
                if other != index {
                    plan.primary = false;
                }
            }
        }
        let plan = &mut self.clocks[index];
        plan.generation = plan.generation.wrapping_add(1);
        plan.node = Some(node);
        plan.half_ticks = half_ticks;
        plan.running = running;
        plan.primary = primary;
        plan.next = if running {
            Some((self.time.tick + half_ticks, Phase::Rising))
        } else {
            None
        };
        let idle = if running { Logic4::Zero } else { Logic4::Z };
        self.drive_source(node, LogicVec::from_slice(&[idle]), EventKind::SignalChange);
    }

    /// 复位沿：按极性把所有 Reset 源推到目标电平（需求 §4.6.9）。
    fn apply_reset_levels(&mut self, assert_active: bool) {
        let kind = if assert_active {
            EventKind::ResetAssert
        } else {
            EventKind::ResetRelease
        };
        for (node, active_low) in self.reset_sources() {
            let level = if assert_active {
                active_level(active_low)
            } else {
                inactive_level(active_low)
            };
            let level = LogicVec::from_slice(&[level]);
            let already_active =
                assert_active && self.src.get(node).is_some_and(|held| *held == level);
            self.drive_source(node, level, kind);
            if already_active {
                self.refresh_source_loads(node);
            }
        }
    }

    /// 复位序列的置位步即使电平已在有效值，也要让负载看到一次复位事件：否则步骤 1 写入的
    /// `init` 在无主时钟图里没有后续沿把它覆盖成 `reset_value`（需求 §4.6.6：无主时钟时
    /// 异步复位立即生效）。
    fn refresh_source_loads(&mut self, node: FlatNodeId) {
        let Some(outputs) = self.output_nets.get(&node).cloned() else {
            return;
        };
        let delta = self.time.delta;
        for net in outputs {
            let value = self.resolve_net(net);
            self.propagate_downstream(net, &value, delta);
        }
    }

    fn reset_sources(&self) -> Vec<(FlatNodeId, bool)> {
        let mut sources: Vec<FlatNodeId> = self
            .netlist
            .nodes
            .iter()
            .filter(|(_, flat)| flat.kind == NodeKind::Reset)
            .map(|(node, _)| *node)
            .collect();
        sources.sort_unstable();
        sources
            .into_iter()
            .map(|node| (node, self.is_active_low(node)))
            .collect()
    }

    fn is_active_low(&self, node: FlatNodeId) -> bool {
        self.reset_active_low.get(&node).copied().unwrap_or(false)
    }

    /// §7.5 多驱动判据：无驱动 → Z，驱动一致 → 该值，冲突 → X 并就该 net 报一次 Warning。
    fn resolve_net(&mut self, net: SignalId) -> LogicVec {
        let width = self.net_width(net);
        let drivers = match self.drivers.get(net) {
            Some(drivers) if !drivers.is_empty() => drivers.as_slice(),
            _ => return LogicVec::filled(width, Logic4::Z),
        };
        let first = drivers[0];
        let value = self.driver_value(first, width);
        if drivers[1..]
            .iter()
            .any(|node| self.driver_value(*node, width) != value)
        {
            let drivers = drivers.to_vec();
            self.warn_multi_driver(net, &drivers);
            return LogicVec::filled(width, Logic4::X);
        }
        value
    }

    /// 未登记驱动值的节点按 X 参与解析：求值未交付不能伪装成确定值。
    fn driver_value(&self, node: FlatNodeId, width: u32) -> LogicVec {
        match self.src.get(node) {
            Some(value) if value.width == width => value.clone(),
            _ => LogicVec::filled(width, Logic4::X),
        }
    }

    fn net_width(&self, net: SignalId) -> u32 {
        self.signal_widths.get(net).copied().unwrap_or(0)
    }

    /// 事件归属的实例路径取首个驱动节点登记的路径（`SimEvent::path` 仅供面板定位）。
    fn driver_path(&self, net: SignalId) -> Option<Arc<InstancePath>> {
        self.drivers
            .get(net)?
            .first()
            .and_then(|node| self.paths.get(node))
            .cloned()
    }

    fn record_history(&mut self, signal: SignalId, value: &LogicVec) {
        let capacity = self.config.history_capacity;
        if !self.history.contains_key(signal) {
            self.history.insert(signal, VecDeque::new());
        }
        let history = self.history.get_mut(signal).expect("history entry");
        history.push_back((self.time.tick, value.clone()));
        while history.len() > capacity {
            history.pop_front();
        }
    }

    /// 「求值未交付」按原语类别各报一次：未实现必须是可见诊断，不能静默降级成 X。
    fn warn_unevaluated(&mut self, kind: NodeKind) {
        if !self.warned_seeds.insert(kind) {
            return;
        }
        self.diagnostics.push(Diagnostic::warning(
            DiagCode::Other,
            format!("primitive evaluation is not delivered yet: {kind:?}"),
        ));
    }

    /// 组合不动点不收敛 = 网表里有环。带着最后一轮的值继续仿真，但必须把「这里没有稳定解」说出来。
    fn warn_nonconvergence(&mut self) {
        self.diagnostics.push(Diagnostic::warning(
            DiagCode::DeltaLimit,
            "logic did not settle at initialization: the netlist has a combinational loop",
        ));
    }

    fn warn_multi_driver(&mut self, net: SignalId, drivers: &[FlatNodeId]) {
        if !self.warned_multi.insert(net) {
            return;
        }
        let nodes = drivers
            .iter()
            .map(|node| node.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let mut diagnostic = Diagnostic::warning(
            DiagCode::MultiDriver,
            format!("net {net} is driven by conflicting sources: [{nodes}]"),
        );
        diagnostic.path = self.driver_path(net).map(|path| (*path).clone());
        self.diagnostics.push(diagnostic);
    }

    /// `StepOutcome` 只带本次步进的副本；累积队列留给 `drain_events` / `drain_diagnostics`（§6.3）。
    fn outcome_since(&mut self, starts: (usize, usize)) -> StepOutcome {
        StepOutcome {
            events: self.events[starts.0..].to_vec(),
            diagnostics: self.diagnostics[starts.1..].to_vec(),
        }
    }
}

/// 网表结构自检：`new` 与 `rebuild` 用同一判据，`rebuild` 把失败转成 `IncompatibleNetlist`。
fn init_check(netlist: &FlatNetlist) -> Result<(), SimInitError> {
    if netlist.nodes.is_empty() {
        return Err(SimInitError::NoNodes);
    }
    let mut signals: Vec<SignalId> = netlist.drivers.keys().copied().collect();
    signals.sort_unstable();
    for signal in signals {
        if first_duplicate(&netlist.drivers[&signal]).is_some() {
            return Err(SimInitError::DuplicateSignal(signal));
        }
    }
    Ok(())
}

/// 只由网表导出的三张索引，`new` 与 `rebuild` 共用一份建法。
struct Layout {
    by_path: AHashMap<InstancePath, FlatNodeId>,
    paths: AHashMap<FlatNodeId, Arc<InstancePath>>,
    clocks: Vec<ClockPlan>,
    port_nets: AHashMap<FlatEndpoint, SignalId>,
    input_nets: AHashMap<FlatNodeId, Vec<Option<SignalId>>>,
    data_inputs: AHashMap<FlatNodeId, Vec<(usize, u32)>>,
    control_nets: AHashMap<FlatNodeId, ControlNets>,
    output_nets: AHashMap<FlatNodeId, Vec<SignalId>>,
    output_widths: AHashMap<FlatNodeId, u32>,
}

impl Layout {
    fn of(netlist: &FlatNetlist) -> Self {
        let by_path: AHashMap<InstancePath, FlatNodeId> = netlist
            .instance_paths
            .iter()
            .map(|(node, path)| (path.clone(), *node))
            .collect();
        let paths = netlist
            .instance_paths
            .iter()
            .map(|(node, path)| (*node, Arc::new(path.clone())))
            .collect();
        let clocks = clock_plans(netlist, &by_path);
        // `ends` 只登记输出侧，输入侧的 net 藏在 `loads` 的键里，两半合成一份才够用。
        let mut port_nets: AHashMap<FlatEndpoint, SignalId> = netlist
            .ends
            .iter()
            .map(|(endpoint, net)| (*endpoint, *net))
            .collect();
        for (net, loads) in &netlist.loads {
            for endpoint in loads {
                port_nets.insert(*endpoint, *net);
            }
        }
        let mut input_nets = AHashMap::new();
        let mut data_inputs = AHashMap::new();
        let mut control_nets = AHashMap::new();
        let mut output_nets = AHashMap::new();
        let mut output_widths = AHashMap::new();
        for (node, flat) in &netlist.nodes {
            let mut inputs = Vec::with_capacity(flat.ports.len());
            let mut data = Vec::new();
            let mut controls = ControlNets::default();
            let mut width = None;
            let mut outputs = Vec::new();
            for (index, port) in flat.ports.iter().enumerate() {
                let net = port_nets
                    .get(&FlatEndpoint {
                        node: *node,
                        port: index as u8,
                    })
                    .copied();
                inputs.push(net);
                match (port.direction, port.kind) {
                    (Direction::In, PortKind::Data) => data.push((index, port.width)),
                    (Direction::In, PortKind::Reset) => controls.reset = net,
                    (Direction::In, PortKind::Enable) => controls.enable = net,
                    _ => {}
                }
                if port.direction != Direction::Out {
                    continue;
                }
                width.get_or_insert(port.width);
                if let Some(net) = net {
                    outputs.push(net);
                }
            }
            input_nets.insert(*node, inputs);
            if !data.is_empty() {
                data_inputs.insert(*node, data);
            }
            control_nets.insert(*node, controls);
            if let Some(width) = width {
                output_widths.insert(*node, width);
                output_nets.insert(*node, outputs);
            }
        }
        Self {
            by_path,
            paths,
            clocks,
            port_nets,
            input_nets,
            data_inputs,
            control_nets,
            output_nets,
            output_widths,
        }
    }
}

/// 按激励与 `init` 给每个节点播种驱动值，顺带收集 Input 的待生效排队值。
fn seeds(
    netlist: &FlatNetlist,
) -> (
    AHashMap<FlatNodeId, LogicVec>,
    AHashMap<FlatNodeId, LogicVec>,
) {
    let has_primary_clock = netlist.has_primary_clock();
    let mut src = AHashMap::new();
    let mut pending = AHashMap::new();
    for (node, flat) in &netlist.nodes {
        let stimulus = netlist
            .instance_paths
            .get(node)
            .and_then(|path| netlist.stimulus.get(path));
        match eval::seed(flat, stimulus, has_primary_clock) {
            Seed::Live(value) => {
                src.insert(*node, value);
            }
            Seed::AwaitRisingEdge { current, value } => {
                src.insert(*node, current);
                pending.insert(*node, value);
            }
            Seed::Unevaluated => {}
        }
    }
    (src, pending)
}

/// DFF 的延续：匹配上就沿用旧 `q`，匹配不上写 X。
///
/// X 是显式写进去的，不能靠「`src` 缺项按 X 解析」顺带得到：缺项还会让 `bootstrap` 把它报成
/// 「求值未交付」，那是另一回事（原语没实现），混在一起就查不下去了。
fn carry_dff_state(
    netlist: &FlatNetlist,
    held: &AHashMap<InstancePath, LogicVec>,
    mut src: AHashMap<FlatNodeId, LogicVec>,
) -> AHashMap<FlatNodeId, LogicVec> {
    for (node, flat) in &netlist.nodes {
        if flat.kind != NodeKind::Dff {
            continue;
        }
        let width = prim::output_width(flat);
        let kept = netlist
            .instance_paths
            .get(node)
            .and_then(|path| held.get(path))
            // 位宽变了就沿用不了：截断或补零都是凭空造出来的值，不如 X。
            .filter(|value| value.width == width)
            .cloned();
        src.insert(
            *node,
            kept.unwrap_or_else(|| LogicVec::filled(width, Logic4::X)),
        );
    }
    src
}

/// 收集全部 Clock 源的调度计划：主时钟在前，其余按实例路径字典序。
///
/// P0 主时钟唯一性由 FR-CG-15 在编辑期保证；「万一出现两个」时仍按路径字典序取第一个作为
/// 周期计数与排队 Input 的主时钟，第二个按普通时钟排产，使结果仍可复现。
fn clock_plans(
    netlist: &FlatNetlist,
    by_path: &AHashMap<InstancePath, FlatNodeId>,
) -> Vec<ClockPlan> {
    let mut plans = Vec::new();
    for (path, stimulus) in &netlist.stimulus {
        let NodeStimulus::Clock {
            period_cycles,
            running,
            primary,
        } = stimulus
        else {
            continue;
        };
        plans.push(ClockPlan {
            path: path.clone(),
            node: by_path.get(path).copied(),
            half_ticks: (*period_cycles).max(1),
            running: *running,
            primary: *primary,
            next: None,
            generation: 0,
        });
    }
    plans.sort_by(|a, b| {
        b.primary
            .cmp(&a.primary)
            .then_with(|| a.path.0.cmp(&b.path.0))
    });
    // 非法输入可能带多个 primary：排序后只保留第一条，其余按普通时钟排产，避免它们各自改写 cycle。
    for plan in plans.iter_mut().skip(1) {
        plan.primary = false;
    }
    plans
}

fn bram_params(flat: &FlatNode) -> Option<(usize, u32)> {
    match flat.params {
        PrimitiveParams::Bram { depth, width } if depth != 0 && width != 0 => Some((depth, width)),
        _ => None,
    }
}

/// 各 Reset 源的派生根极性：建网表时取激励配置，运行时由 `apply_stimulus` 跟随激励改写。
fn reset_polarities(netlist: &FlatNetlist) -> AHashMap<FlatNodeId, bool> {
    netlist
        .nodes
        .iter()
        .filter(|(_, flat)| flat.kind == NodeKind::Reset)
        .map(|(node, _)| {
            let active_low = netlist
                .instance_paths
                .get(node)
                .and_then(|path| netlist.stimulus.get(path))
                .is_some_and(|stimulus| {
                    matches!(
                        stimulus,
                        NodeStimulus::Reset {
                            active_low: true,
                            ..
                        }
                    )
                });
            (*node, active_low)
        })
        .collect()
}

fn new_brams(netlist: &FlatNetlist) -> AHashMap<FlatNodeId, BramState> {
    netlist
        .nodes
        .iter()
        .filter_map(|(node, flat)| {
            bram_params(flat).map(|(depth, width)| {
                (
                    *node,
                    BramState {
                        depth,
                        width,
                        words: AHashMap::new(),
                    },
                )
            })
        })
        .collect()
}

fn carry_bram_states(
    netlist: &FlatNetlist,
    held: &AHashMap<InstancePath, BramState>,
    mut states: AHashMap<FlatNodeId, BramState>,
) -> AHashMap<FlatNodeId, BramState> {
    for (node, flat) in &netlist.nodes {
        let Some(path) = netlist.instance_paths.get(node) else {
            continue;
        };
        let Some((depth, width)) = bram_params(flat) else {
            continue;
        };
        if let Some(old) = held
            .get(path)
            .filter(|state| state.depth == depth && state.width == width)
        {
            states.insert(*node, old.clone());
        }
    }
    states
}

fn bram_address(value: &LogicVec) -> Option<u64> {
    if value.bits.iter().any(|bit| !bit.is_known()) {
        return None;
    }
    value.bits.iter().rev().try_fold(0u64, |address, bit| {
        address
            .checked_mul(2)?
            .checked_add(u64::from(*bit == Logic4::One))
    })
}

/// 控制端口只看最低位；空向量按 X（不产生沿、不算有效电平）。
fn low_bit(value: &LogicVec) -> Logic4 {
    value.bits.first().copied().unwrap_or(Logic4::X)
}

/// 事件相位由 net 的最低位定义；空向量按下降处理（未登记信号不该 panic）。
fn phase_of(new: &LogicVec) -> Phase {
    if new.bits.first() == Some(&Logic4::One) {
        Phase::Rising
    } else {
        Phase::Falling
    }
}

fn active_level(active_low: bool) -> Logic4 {
    if active_low {
        Logic4::Zero
    } else {
        Logic4::One
    }
}

fn inactive_level(active_low: bool) -> Logic4 {
    if active_low {
        Logic4::One
    } else {
        Logic4::Zero
    }
}

/// §9.2 的「信号 ID 冲突」在 `signals` 映射里不可观测（键唯一），能观测的是驱动表：
/// 同一节点在同一个信号的驱动列表里出现两次，即降级把一条连线登记了两遍。
fn first_duplicate(drivers: &[FlatNodeId]) -> Option<FlatNodeId> {
    let mut seen = AHashSet::new();
    for id in drivers {
        if !seen.insert(*id) {
            return Some(*id);
        }
    }
    None
}

#[cfg(test)]
impl Simulator {
    /// 测试缝：直接往桶里塞事件，用来构造正常步进到不了的 delta / tick 排布。
    fn push(&mut self, tick: u64, event: BucketEvent) {
        self.scheduler.push(tick, event);
    }

    /// 测试缝：把激励写入排在下一个 tick，模拟 app 在步进中途改激励。
    fn apply_now(&mut self, name: &str, value: NodeStimulus) {
        let tick = self.time.tick + 1;
        self.scheduler.push(
            tick,
            BucketEvent::StimulusApply {
                path: InstancePath::root(name),
                value,
                sequence_id: None,
                before_anchors: false,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use verilite_core::{Edge, FlatPort, PortKind, PrimitiveParams, ResetKind, Signal};

    fn one(width: u32) -> LogicVec {
        LogicVec::filled(width, Logic4::One)
    }

    fn zero(width: u32) -> LogicVec {
        LogicVec::filled(width, Logic4::Zero)
    }

    fn undriven(width: u32) -> LogicVec {
        LogicVec::filled(width, Logic4::Z)
    }

    fn unknown(width: u32) -> LogicVec {
        LogicVec::filled(width, Logic4::X)
    }

    fn running_clock(period_cycles: u64) -> NodeStimulus {
        NodeStimulus::Clock {
            period_cycles,
            primary: true,
            running: true,
        }
    }

    fn stopped_clock() -> NodeStimulus {
        NodeStimulus::Clock {
            period_cycles: 1,
            primary: true,
            running: false,
        }
    }

    #[test]
    fn id_store_uses_dense_slots_and_sparse_fallback_without_losing_entries() {
        let mut dense = IdStore::from_map([(2, "two"), (5, "five")], [2, 5]);
        assert_eq!(dense.get(2), Some(&"two"));
        assert_eq!(dense.get(5), Some(&"five"));
        assert_eq!(dense.get(3), None);
        *dense.get_mut(2).unwrap() = "updated";
        assert_eq!(dense.insert(6, "outside dense"), None);
        assert_eq!(dense.get(6), Some(&"outside dense"));

        let mut sparse = IdStore::from_map([(2, "low"), (1_000_000, "high")], [2, 1_000_000]);
        assert!(sparse.dense.is_empty());
        assert_eq!(sparse.get(2), Some(&"low"));
        assert_eq!(sparse.get(1_000_000), Some(&"high"));
        assert!(!sparse.contains_key(999_999));
        assert_eq!(sparse.insert(1_000_000, "replaced"), Some("high"));
        assert_eq!(sparse.get(1_000_000), Some(&"replaced"));
    }

    /// 一个节点的建图意图：源节点没有输入 net，负载节点的输入 net 由别的节点驱动。
    /// 输入端口按 `naming` 规则一的顺序登记（`d` / `in0..` 在前，clk / rst / en 在后），
    /// 输出端口恒为最后一个。
    struct NodeSpec {
        name: &'static str,
        kind: NodeKind,
        params: PrimitiveParams,
        inputs: Vec<(PortKind, SignalId)>,
        output: SignalId,
        width: u32,
    }

    impl NodeSpec {
        fn source(
            name: &'static str,
            kind: NodeKind,
            params: PrimitiveParams,
            output: SignalId,
            width: u32,
        ) -> Self {
            Self {
                name,
                kind,
                params,
                inputs: Vec::new(),
                output,
                width,
            }
        }

        fn load(
            name: &'static str,
            kind: NodeKind,
            params: PrimitiveParams,
            input: SignalId,
            output: SignalId,
            width: u32,
        ) -> Self {
            Self {
                inputs: vec![(PortKind::Data, input)],
                ..Self::source(name, kind, params, output, width)
            }
        }

        /// 再加一个输入端口及其所在 net：多元运算补第二个数据输入，时序节点补 clk / rst / en。
        fn with_input(mut self, kind: PortKind, net: SignalId) -> Self {
            self.inputs.push((kind, net));
            self
        }
    }

    fn fixture(specs: &[NodeSpec], stimulus: &[(&str, NodeStimulus)]) -> FlatNetlist {
        let mut netlist = FlatNetlist::default();
        for (index, spec) in specs.iter().enumerate() {
            let node = index as FlatNodeId;
            // 端口名不参与求值（内核按 `PortKind` 找槽位），这里只为读测试输出时方便。
            let mut ports: Vec<FlatPort> = spec
                .inputs
                .iter()
                .map(|(kind, _)| FlatPort {
                    name: format!("{kind:?}"),
                    width: if *kind == PortKind::Data {
                        spec.width
                    } else {
                        1
                    },
                    kind: *kind,
                    direction: Direction::In,
                })
                .collect();
            let out_port = ports.len() as u8;
            ports.push(FlatPort {
                name: "q".into(),
                width: spec.width,
                kind: PortKind::Data,
                direction: Direction::Out,
            });
            netlist.nodes.insert(
                node,
                FlatNode {
                    kind: spec.kind,
                    params: spec.params.clone(),
                    ports,
                },
            );
            netlist
                .signals
                .insert(spec.output, Signal { width: spec.width });
            netlist.drivers.entry(spec.output).or_default().push(node);
            netlist.ends.insert(
                FlatEndpoint {
                    node,
                    port: out_port,
                },
                spec.output,
            );
            for (port, (_, net)) in (0u8..).zip(&spec.inputs) {
                netlist
                    .loads
                    .entry(*net)
                    .or_default()
                    .push(FlatEndpoint { node, port });
            }
            netlist
                .instance_paths
                .insert(node, InstancePath::root(spec.name));
        }
        for (name, value) in stimulus {
            netlist
                .stimulus
                .insert(InstancePath::root(*name), value.clone());
        }
        netlist
    }

    /// 一个 Const 驱动一个 1 位 net 的最小网表。
    fn one_net() -> FlatNetlist {
        fixture(
            &[NodeSpec::source(
                "c0",
                NodeKind::Const,
                PrimitiveParams::Const(one(1)),
                1,
                1,
            )],
            &[],
        )
    }

    /// 主时钟 + 一个求值未交付的 Submodule：既跑时序又留一条可见诊断。
    /// P0 / P1 / 阶段 4 运算均已交付，不能拿来当「未交付」的探针。
    fn clocked() -> FlatNetlist {
        fixture(
            &[
                NodeSpec::source("clk", NodeKind::Clock, PrimitiveParams::None, 3, 1),
                NodeSpec::load(
                    "b0",
                    NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 1 }),
                    PrimitiveParams::None,
                    3,
                    9,
                    2,
                ),
            ],
            &[("clk", running_clock(1))],
        )
    }

    fn sim(netlist: FlatNetlist) -> Simulator {
        Simulator::new(netlist, SimConfig::default()).unwrap()
    }

    fn sim_with(netlist: FlatNetlist, config: SimConfig) -> Simulator {
        Simulator::new(netlist, config).unwrap()
    }

    fn bram_fixture(stimulus: &[(&str, NodeStimulus)]) -> FlatNetlist {
        let mut netlist = fixture(
            &[
                NodeSpec::source("clk", NodeKind::Input, PrimitiveParams::None, 1, 1),
                NodeSpec::source("we", NodeKind::Input, PrimitiveParams::None, 2, 1),
                NodeSpec::source("waddr", NodeKind::Input, PrimitiveParams::None, 3, 2),
                NodeSpec::source("wdata", NodeKind::Input, PrimitiveParams::None, 4, 4),
                NodeSpec::source("raddr", NodeKind::Input, PrimitiveParams::None, 5, 2),
                NodeSpec::source(
                    "mem",
                    NodeKind::Bram,
                    PrimitiveParams::Bram { depth: 4, width: 4 },
                    6,
                    4,
                )
                .with_input(PortKind::Data, 1)
                .with_input(PortKind::Data, 2)
                .with_input(PortKind::Data, 3)
                .with_input(PortKind::Data, 4)
                .with_input(PortKind::Data, 5),
            ],
            stimulus,
        );
        let ports = &mut netlist.nodes.get_mut(&5).unwrap().ports;
        for (port, (name, width)) in ports.iter_mut().zip([
            ("Bram.clk", 1),
            ("Bram.we", 1),
            ("Bram.waddr", 2),
            ("Bram.wdata", 4),
            ("Bram.raddr", 2),
            ("q", 4),
        ]) {
            port.name = name.into();
            port.width = width;
        }
        netlist
    }

    fn settle(sim: &mut Simulator) {
        for _ in 0..32 {
            if sim.step_event().unwrap() == StepOutcome::empty() {
                return;
            }
        }
        panic!("test fixture did not settle");
    }

    fn set_and_settle(sim: &mut Simulator, name: &str, value: LogicVec) {
        sim.apply_now(name, NodeStimulus::Input(value));
        settle(sim);
    }

    #[test]
    fn bram_writes_on_rising_edges_and_reads_combinationally_with_x_gaps() {
        let mut sim = sim(bram_fixture(&[
            ("clk", NodeStimulus::Input(zero(1))),
            ("we", NodeStimulus::Input(zero(1))),
            ("waddr", NodeStimulus::Input(zero(2))),
            (
                "wdata",
                NodeStimulus::Input(LogicVec::filled(4, Logic4::One)),
            ),
            ("raddr", NodeStimulus::Input(zero(2))),
        ]));
        assert_eq!(sim.query_signal(6), &unknown(4));
        set_and_settle(&mut sim, "we", one(1));
        set_and_settle(&mut sim, "clk", one(1));
        assert_eq!(sim.brams[&5].words.len(), 1, "{:?}", sim.brams[&5]);
        assert_eq!(sim.bram_input(5, "raddr"), zero(2));
        assert_eq!(sim.bram_input(5, "wdata"), LogicVec::filled(4, Logic4::One));
        assert_eq!(sim.query_signal(6), &LogicVec::filled(4, Logic4::One));
        set_and_settle(&mut sim, "wdata", unknown(4));
        assert_eq!(sim.query_signal(6), &LogicVec::filled(4, Logic4::One));
        set_and_settle(&mut sim, "clk", zero(1));
        set_and_settle(&mut sim, "clk", one(1));
        assert_eq!(sim.query_signal(6), &unknown(4));
        set_and_settle(&mut sim, "raddr", LogicVec::from_slice(&[Logic4::One]));
        assert_eq!(sim.query_signal(6), &unknown(4));
    }

    #[test]
    fn bram_uses_write_first_on_a_same_address_edge_and_ignores_bad_writes() {
        let mut sim = sim(bram_fixture(&[
            ("clk", NodeStimulus::Input(zero(1))),
            ("we", NodeStimulus::Input(one(1))),
            (
                "waddr",
                NodeStimulus::Input(LogicVec::from_slice(&[Logic4::One, Logic4::Zero])),
            ),
            (
                "wdata",
                NodeStimulus::Input(LogicVec::filled(4, Logic4::One)),
            ),
            (
                "raddr",
                NodeStimulus::Input(LogicVec::from_slice(&[Logic4::One, Logic4::Zero])),
            ),
        ]));
        set_and_settle(&mut sim, "clk", one(1));
        assert_eq!(sim.query_signal(6), &one(4));
        set_and_settle(
            &mut sim,
            "waddr",
            LogicVec::from_slice(&[Logic4::X, Logic4::Zero]),
        );
        set_and_settle(&mut sim, "clk", zero(1));
        set_and_settle(&mut sim, "clk", one(1));
        assert_eq!(sim.query_signal(6), &one(4));
    }

    #[test]
    fn bram_rebuild_retains_only_shape_compatible_memory_by_instance_path() {
        let netlist = bram_fixture(&[
            ("clk", NodeStimulus::Input(zero(1))),
            ("we", NodeStimulus::Input(one(1))),
            ("waddr", NodeStimulus::Input(zero(2))),
            (
                "wdata",
                NodeStimulus::Input(LogicVec::filled(4, Logic4::One)),
            ),
            ("raddr", NodeStimulus::Input(zero(2))),
        ]);
        let mut sim = sim(netlist.clone());
        set_and_settle(&mut sim, "clk", one(1));
        assert_eq!(sim.query_signal(6), &one(4));
        sim.rebuild(netlist.clone()).unwrap();
        assert_eq!(sim.query_signal(6), &one(4));
        let mut incompatible = netlist;
        incompatible.nodes.get_mut(&5).unwrap().params =
            PrimitiveParams::Bram { depth: 8, width: 4 };
        sim.rebuild(incompatible).unwrap();
        assert_eq!(sim.query_signal(6), &unknown(4));
    }

    #[test]
    fn an_empty_netlist_is_refused() {
        assert_eq!(
            Simulator::new(FlatNetlist::new(), SimConfig::default()).unwrap_err(),
            SimInitError::NoNodes
        );
    }

    #[test]
    fn a_signal_driven_twice_by_the_same_node_is_refused() {
        let mut netlist = one_net();
        netlist.drivers.insert(1, vec![0, 0]);
        assert_eq!(
            Simulator::new(netlist, SimConfig::default()).unwrap_err(),
            SimInitError::DuplicateSignal(1)
        );
    }

    #[test]
    fn duplicate_driver_errors_follow_signal_id_order_not_map_iteration() {
        let mut netlist = one_net();
        for signal in 1..=8 {
            netlist.drivers.insert(signal, vec![0, 0]);
        }
        assert_eq!(
            Simulator::new(netlist, SimConfig::default()).unwrap_err(),
            SimInitError::DuplicateSignal(1),
            "多个信号都重复驱动时固定报最小信号 ID"
        );
    }

    #[test]
    fn both_limits_are_configurable_and_defaulted() {
        assert_eq!(
            SimConfig::default(),
            SimConfig {
                delta_limit: 1000,
                history_capacity: 10000
            },
            "默认值锚在设计 §6.3 的注释上"
        );
        let custom = SimConfig {
            delta_limit: 7,
            history_capacity: 3,
        };
        assert_eq!(Simulator::new(one_net(), custom).unwrap().config(), custom);
    }

    #[test]
    fn a_quiet_netlist_steps_to_an_empty_outcome_without_error() {
        let mut sim = sim(one_net());
        assert_eq!(
            sim.step_event().unwrap(),
            StepOutcome::empty(),
            "空队列是需求 §4.6.4 的正常静止态"
        );
        assert_eq!(sim.time(), TimeCursor::default());
    }

    #[test]
    fn an_undriven_net_starts_at_z_and_a_driven_net_at_its_driver_value() {
        let mut netlist = one_net();
        netlist.signals.insert(5, Signal { width: 2 });
        let mut sim = sim(netlist);
        assert_eq!(sim.query_signal(1), &one(1));
        assert_eq!(sim.query_signal(5), &undriven(2), "无驱动 net 取 Z");
        assert_eq!(sim.query_signal(999).width, 0, "未登记信号不该 panic");
        assert!(
            sim.drain_events().is_empty(),
            "初始化是起点不是跳变，不发事件"
        );
    }

    #[test]
    fn a_conflicting_net_resolves_to_x_and_warns_once_with_its_sources() {
        let netlist = fixture(
            &[
                NodeSpec::source("c0", NodeKind::Const, PrimitiveParams::Const(one(1)), 1, 1),
                NodeSpec::source("c1", NodeKind::Const, PrimitiveParams::Const(zero(1)), 1, 1),
            ],
            &[],
        );
        let mut sim = sim(netlist);
        assert_eq!(sim.query_signal(1), &unknown(1));
        let diags = sim.drain_diagnostics();
        assert_eq!(diags.len(), 1, "同一 net 的冲突只报一次");
        assert_eq!(diags[0].code, DiagCode::MultiDriver);
        assert_eq!(diags[0].path, Some(InstancePath::root("c0")));
        assert!(sim.drain_events().is_empty());
    }

    #[test]
    fn an_unevaluated_primitive_warns_once_and_reads_x() {
        let netlist = fixture(
            &[
                NodeSpec::source("c0", NodeKind::Const, PrimitiveParams::Const(one(1)), 1, 1),
                NodeSpec::load(
                    "b0",
                    NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 1 }),
                    PrimitiveParams::None,
                    1,
                    9,
                    1,
                ),
                NodeSpec::load(
                    "b1",
                    NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 1 }),
                    PrimitiveParams::None,
                    1,
                    8,
                    1,
                ),
            ],
            &[],
        );
        let mut sim = sim(netlist);
        assert_eq!(sim.query_signal(9), &unknown(1));
        assert_eq!(sim.query_signal(8), &unknown(1));
        let diags = sim.drain_diagnostics();
        assert_eq!(
            diags.iter().map(|d| d.code).collect::<Vec<_>>(),
            vec![DiagCode::Other],
            "按原语类别去重：两个 Submodule 只报一条"
        );
    }

    #[test]
    fn rebuild_reports_unevaluated_warnings_for_the_new_netlist_again() {
        let submodule = || NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 1 });
        let before = fixture(
            &[
                NodeSpec::source("c0", NodeKind::Const, PrimitiveParams::Const(one(1)), 1, 1),
                NodeSpec::load("b0", submodule(), PrimitiveParams::None, 1, 2, 1),
            ],
            &[],
        );
        let after = fixture(
            &[
                NodeSpec::source("c0", NodeKind::Const, PrimitiveParams::Const(one(1)), 1, 1),
                NodeSpec::load("b1", submodule(), PrimitiveParams::None, 1, 3, 1),
            ],
            &[],
        );
        let mut sim = sim(before);
        assert_eq!(sim.drain_diagnostics().len(), 1, "旧网表按类别先报一条");
        sim.rebuild(after).unwrap();
        let diagnostics = sim.drain_diagnostics();
        assert_eq!(
            diagnostics.len(),
            1,
            "rebuild 换网表后，新网表里同类未交付原语必须重新可见"
        );
        assert_eq!(diagnostics[0].code, DiagCode::Other);
    }

    /// 初始化诊断同样按节点 ID 升序：`AHashMap` 的迭代顺序不得决定「未交付」警告的先后。
    #[test]
    fn initialization_warnings_follow_node_id_order_not_map_iteration() {
        let resize = || PrimitiveParams::Resize {
            target_width: 2,
            mode: verilite_core::ResizeMode::SignExtend,
        };
        let submodule = || NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 1 });
        let netlist = fixture(
            &[
                NodeSpec::source("c0", NodeKind::Const, PrimitiveParams::Const(one(1)), 1, 1),
                NodeSpec::load("r0", NodeKind::Resize, resize(), 1, 2, 2),
                NodeSpec::load("b0", submodule(), PrimitiveParams::None, 1, 3, 2),
                NodeSpec::load("r1", NodeKind::Resize, resize(), 1, 4, 2),
                NodeSpec::load("b1", submodule(), PrimitiveParams::None, 1, 5, 2),
                NodeSpec::load("r2", NodeKind::Resize, resize(), 1, 6, 2),
            ],
            &[],
        );
        let mut sim = sim(netlist);
        let messages: Vec<String> = sim
            .drain_diagnostics()
            .into_iter()
            .map(|diagnostic| diagnostic.message)
            .collect();
        assert_eq!(messages.len(), 2, "两种未交付原语各报一条");
        assert!(
            messages[0].contains("Resize"),
            "先报 ID 最小的 Resize：{messages:?}"
        );
        assert!(
            messages[1].contains("Submodule"),
            "再报 ID 更大的 Submodule：{messages:?}"
        );
    }

    /// P1 运算已交付的对偶判据：输出 net 的值由操作数算出，且不产生「未交付」诊断。
    ///
    /// 三个代表原语分别验位宽回传（`Mul` 截到目标位宽）、补 0（`Shl`）与 1 bit 输出（`Lt`）。
    #[test]
    fn the_p1_operators_drive_their_output_net() {
        let bits = |value: &[Logic4]| LogicVec::from_slice(value);
        let netlist = fixture(
            &[
                NodeSpec::source("a", NodeKind::Input, PrimitiveParams::None, 1, 4),
                NodeSpec::source("b", NodeKind::Input, PrimitiveParams::None, 2, 4),
                NodeSpec::source("s", NodeKind::Input, PrimitiveParams::None, 3, 1),
                NodeSpec::load("mul", NodeKind::Mul, PrimitiveParams::None, 1, 20, 4)
                    .with_input(PortKind::Data, 2),
                NodeSpec::load("shl", NodeKind::Shl, PrimitiveParams::None, 1, 21, 4)
                    .with_input(PortKind::Data, 3),
                NodeSpec::load("lt", NodeKind::Lt, PrimitiveParams::None, 1, 22, 1)
                    .with_input(PortKind::Data, 2),
            ],
            &[
                (
                    "a",
                    NodeStimulus::Input(bits(&[
                        Logic4::One,
                        Logic4::One,
                        Logic4::Zero,
                        Logic4::Zero,
                    ])),
                ),
                (
                    "b",
                    NodeStimulus::Input(bits(&[
                        Logic4::One,
                        Logic4::Zero,
                        Logic4::One,
                        Logic4::Zero,
                    ])),
                ),
                ("s", NodeStimulus::Input(bits(&[Logic4::One]))),
            ],
        );
        let mut sim = sim(netlist);
        assert_eq!(
            sim.query_signal(20),
            &one(4),
            "3 × 5 = 15，4 位目标刚好装满"
        );
        assert_eq!(
            sim.query_signal(21),
            &bits(&[Logic4::Zero, Logic4::One, Logic4::One, Logic4::Zero]),
            "3 << 1 = 6，空出的低位补 0"
        );
        assert_eq!(
            sim.query_signal(22),
            &one(1),
            "3 < 5 恒 1 bit（需求 §4.6.4）"
        );
        assert!(
            sim.drain_diagnostics().is_empty(),
            "已交付的原语不该报未交付"
        );
    }

    #[test]
    fn step_cycle_without_a_primary_clock_is_refused() {
        let mut sim = sim(one_net());
        assert_eq!(
            sim.step_cycle().unwrap_err(),
            StepError::NoPrimaryClock,
            "无主时钟不能按周期推进（需求 §4.6.5）"
        );
        assert_eq!(sim.time().cycle, None, "无主时钟图 cycle 必须是 None");
    }

    #[test]
    fn one_step_cycle_spans_two_ticks_and_counts_the_rising_edge() {
        let mut sim = sim(clocked());
        assert!(sim.has_primary_clock());
        assert_eq!(sim.time().cycle, Some(0));
        sim.step_cycle().unwrap();
        assert_eq!(sim.time().tick, 2);
        assert_eq!(sim.time().cycle, Some(1));
        assert_eq!(sim.time().phase, Phase::Rising);
    }

    #[test]
    fn clock_edges_are_recorded_as_clock_events_on_its_net() {
        let mut sim = sim(clocked());
        sim.step_cycle().unwrap();
        let seen: Vec<(u64, Option<u64>, Logic4, EventKind)> = sim
            .drain_events()
            .iter()
            .map(|e| (e.time, e.cycle, e.new.bits[0], e.kind))
            .collect();
        assert_eq!(
            seen,
            vec![
                (0, Some(0), Logic4::One, EventKind::ClockEdge),
                (1, Some(0), Logic4::Zero, EventKind::ClockEdge),
                (2, Some(1), Logic4::One, EventKind::ClockEdge),
            ],
            "1 主周期 = 2 tick，上升沿才计数（需求 §4.6.7）"
        );
    }

    #[test]
    fn a_stopped_primary_clock_holds_z_and_stays_quiet() {
        let netlist = fixture(
            &[NodeSpec::source(
                "clk",
                NodeKind::Clock,
                PrimitiveParams::None,
                3,
                1,
            )],
            &[("clk", stopped_clock())],
        );
        let mut sim = sim(netlist);
        assert_eq!(
            sim.query_signal(3),
            &undriven(1),
            "停止的时钟没有可推进的沿，clk 恒 Z"
        );
        assert_eq!(sim.step_event().unwrap(), StepOutcome::empty());
        assert_eq!(sim.step_cycle().unwrap_err(), StepError::NoPrimaryClock);
        assert_eq!(sim.time().tick, 0, "没有沿就没有 tick 推进");
    }

    #[test]
    fn delta_at_the_limit_errors_at_the_pop() {
        let mut sim = sim_with(
            one_net(),
            SimConfig {
                delta_limit: 2,
                history_capacity: 10,
            },
        );
        sim.push(
            0,
            BucketEvent::SignalChange {
                delta: 2,
                signal: 1,
                new: zero(1),
            },
        );
        assert_eq!(
            sim.step_event().unwrap_err(),
            StepError::DeltaLimitExceeded { tick: 0 }
        );
    }

    #[test]
    fn step_delta_stays_inside_the_current_tick() {
        let mut sim = sim(one_net());
        sim.src.insert(0, zero(1));
        sim.push(
            0,
            BucketEvent::SignalChange {
                delta: 1,
                signal: 1,
                new: zero(1),
            },
        );
        sim.push(
            5,
            BucketEvent::SignalChange {
                delta: 0,
                signal: 1,
                new: one(1),
            },
        );
        let outcome = sim.step_delta().unwrap();
        assert_eq!(outcome.events.len(), 1, "只消费当前 tick");
        assert_eq!(outcome.events[0].time, 0);
        assert_eq!(sim.time().tick, 0);
        sim.src.insert(0, one(1));
        sim.step_event().unwrap();
        assert_eq!(sim.time().tick, 5, "更晚的事件留在桶里");
    }

    #[test]
    fn step_delta_drains_every_delta_layer_of_the_current_tick() {
        // d -> n0 -> n1 -> n2 三级反相链：每级把下游排到 delta + 1。
        let netlist = fixture(
            &[
                NodeSpec::source("d", NodeKind::Input, PrimitiveParams::None, 1, 1),
                NodeSpec::load("n0", NodeKind::Not, PrimitiveParams::None, 1, 2, 1),
                NodeSpec::load("n1", NodeKind::Not, PrimitiveParams::None, 2, 3, 1),
                NodeSpec::load("n2", NodeKind::Not, PrimitiveParams::None, 3, 4, 1),
            ],
            &[("d", NodeStimulus::Input(one(1)))],
        );
        let mut sim = sim(netlist);
        assert_eq!(sim.query_signal(4), &zero(1), "初始化时整条链已收敛");

        sim.apply_now("d", NodeStimulus::Input(zero(1)));
        let first = sim.step_event().unwrap();
        assert_eq!(first.events.len(), 1, "先只落地 Input 自身");

        let outcome = sim.step_delta().unwrap();
        let layers: Vec<(u32, SignalId)> = outcome
            .events
            .iter()
            .map(|event| (event.delta, event.signal))
            .collect();
        assert_eq!(
            layers,
            vec![(1, 2), (2, 3), (3, 4)],
            "一次 step_delta 排空当前 tick 的全部 delta 层"
        );
        assert_eq!(sim.query_signal(2), &one(1));
        assert_eq!(sim.query_signal(3), &zero(1));
        assert_eq!(sim.query_signal(4), &one(1));
        assert_eq!(sim.time().tick, 1, "只消费当前 tick");
        assert_eq!(sim.time().delta, 0, "收敛后 delta 归零");
        assert!(sim.step_delta().unwrap().events.is_empty(), "已静止");
    }

    #[test]
    fn an_input_toggle_waits_for_the_next_rising_edge_when_a_clock_runs() {
        let netlist = fixture(
            &[
                NodeSpec::source("clk", NodeKind::Clock, PrimitiveParams::None, 3, 1),
                NodeSpec::source("d", NodeKind::Input, PrimitiveParams::None, 5, 1),
            ],
            &[
                ("clk", running_clock(1)),
                ("d", NodeStimulus::Input(one(1))),
            ],
        );
        let mut sim = sim(netlist);
        assert_eq!(
            sim.query_signal(5),
            &undriven(1),
            "排队期间没有已知驱动（需求 §4.6.1）"
        );
        sim.step_cycle().unwrap();
        assert_eq!(sim.query_signal(5), &one(1), "上升沿才写入配置值");

        sim.apply_now("d", NodeStimulus::Input(zero(1)));
        assert_eq!(sim.query_signal(5), &one(1), "改动在下个上升沿前不生效");
        sim.step_cycle().unwrap();
        assert_eq!(sim.query_signal(5), &zero(1));
    }

    #[test]
    fn an_input_toggle_applies_immediately_without_a_clock() {
        let netlist = fixture(
            &[NodeSpec::source(
                "d",
                NodeKind::Input,
                PrimitiveParams::None,
                5,
                1,
            )],
            &[("d", NodeStimulus::Input(one(1)))],
        );
        let mut sim = sim(netlist);
        assert_eq!(sim.query_signal(5), &one(1), "无时钟时配置值立即生效");
        sim.apply_now("d", NodeStimulus::Input(zero(1)));
        let outcome = sim.step_event().unwrap();
        assert_eq!(outcome.events.len(), 1);
        assert_eq!(outcome.events[0].kind, EventKind::SignalChange);
        assert_eq!(sim.query_signal(5), &zero(1));
    }

    #[test]
    fn reset_assert_and_release_drive_every_reset_source_by_polarity() {
        let netlist = fixture(
            &[
                NodeSpec::source("rst0", NodeKind::Reset, PrimitiveParams::None, 11, 1),
                NodeSpec::source("rst1", NodeKind::Reset, PrimitiveParams::None, 12, 1),
            ],
            &[(
                "rst1",
                NodeStimulus::Reset {
                    active_low: true,
                    value: Logic4::One,
                },
            )],
        );
        let mut sim = sim(netlist);
        assert_eq!(
            sim.query_signal(11),
            &zero(1),
            "高有效复位缺省为非激活电平（需求 §4.6.9）"
        );
        assert_eq!(sim.query_signal(12), &one(1));

        sim.push(1, BucketEvent::ResetAssert);
        let asserted: Vec<(SignalId, Logic4, EventKind)> = sim
            .step_event()
            .unwrap()
            .events
            .iter()
            .map(|e| (e.signal, e.new.bits[0], e.kind))
            .collect();
        assert_eq!(
            asserted,
            vec![
                (11, Logic4::One, EventKind::ResetAssert),
                (12, Logic4::Zero, EventKind::ResetAssert),
            ],
            "低有效源在置位时取 0"
        );

        sim.push(2, BucketEvent::ResetRelease);
        let released: Vec<(SignalId, Logic4, EventKind)> = sim
            .step_event()
            .unwrap()
            .events
            .iter()
            .map(|e| (e.signal, e.new.bits[0], e.kind))
            .collect();
        assert_eq!(
            released,
            vec![
                (11, Logic4::Zero, EventKind::ResetRelease),
                (12, Logic4::One, EventKind::ResetRelease),
            ]
        );
    }

    #[test]
    fn an_unevaluated_load_produces_no_follow_up_event() {
        let netlist = fixture(
            &[
                NodeSpec::source("d", NodeKind::Input, PrimitiveParams::None, 1, 1),
                NodeSpec::load(
                    "b0",
                    NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 1 }),
                    PrimitiveParams::None,
                    1,
                    9,
                    1,
                ),
            ],
            &[("d", NodeStimulus::Input(one(1)))],
        );
        let mut sim = sim(netlist);
        sim.drain_diagnostics();

        sim.apply_now("d", NodeStimulus::Input(zero(1)));
        let outcome = sim.step_event().unwrap();
        assert_eq!(
            outcome.events.len(),
            1,
            "未交付原语的输出恒 X，不该排进后继事件"
        );
        assert!(outcome.diagnostics.is_empty());
        assert_eq!(sim.step_event().unwrap(), StepOutcome::empty());
    }

    #[test]
    fn a_combinational_chain_settles_at_initialization() {
        // Const(1) -> Not -> And(Const 1) -> net 7：整条链在 `new` 里就应稳定。
        let netlist = fixture(
            &[
                NodeSpec::source("c1", NodeKind::Const, PrimitiveParams::Const(one(1)), 1, 1),
                NodeSpec::source("c0", NodeKind::Const, PrimitiveParams::Const(zero(1)), 2, 1),
                NodeSpec::load("n0", NodeKind::Not, PrimitiveParams::None, 1, 3, 1),
                NodeSpec::load("a0", NodeKind::And, PrimitiveParams::None, 3, 7, 1)
                    .with_input(PortKind::Data, 2),
            ],
            &[],
        );
        let mut sim = sim(netlist);
        assert_eq!(sim.query_signal(3), &zero(1), "非门在初始化期就求值");
        assert_eq!(sim.query_signal(7), &zero(1), "两级链靠不动点迭代一次到位");
        assert!(sim.drain_events().is_empty(), "初始化只记历史，不发事件");
        assert!(sim.drain_diagnostics().is_empty(), "P0 运算不该报未交付");
    }

    #[test]
    fn a_combinational_loop_settles_at_x_without_a_diagnostic() {
        // net 1 <-> net 2 互相驱动：初始化期环上的值全是 X，而 P0 门对 X 是吸收态（`~X = X`、
        // `X & 1 = X`），第一遍就不动了——环要靠「同值即停」在步进期才暴露，见下面的振荡用例。
        let netlist = fixture(
            &[
                NodeSpec::load("n0", NodeKind::Not, PrimitiveParams::None, 2, 1, 1),
                NodeSpec::load("n1", NodeKind::Not, PrimitiveParams::None, 1, 2, 1),
            ],
            &[],
        );
        let mut sim = sim(netlist);
        assert!(sim.drain_diagnostics().is_empty(), "停在 X 不是不收敛");
        assert_eq!(sim.query_signal(1), &unknown(1));
        assert_eq!(sim.query_signal(2), &unknown(1));
        assert_eq!(sim.step_event().unwrap(), StepOutcome::empty());
    }

    #[test]
    fn an_oscillating_combinational_loop_hits_the_delta_limit() {
        // net1 = net2 & g，net2 = ~net1。g=0 时反相被常量 0 钉住（`0 & X = 0`）有稳定解；
        // g 改成 1 后环变成奇数反相环，没有稳定解，只能由 delta_limit 收口（设计 §7.2）。
        let netlist = fixture(
            &[
                NodeSpec::source("g", NodeKind::Input, PrimitiveParams::None, 3, 1),
                NodeSpec::load("a0", NodeKind::And, PrimitiveParams::None, 2, 1, 1)
                    .with_input(PortKind::Data, 3),
                NodeSpec::load("n0", NodeKind::Not, PrimitiveParams::None, 1, 2, 1),
            ],
            &[("g", NodeStimulus::Input(zero(1)))],
        );
        let mut sim = sim_with(
            netlist,
            SimConfig {
                delta_limit: 6,
                history_capacity: 64,
            },
        );
        assert_eq!(sim.query_signal(1), &zero(1), "0 把环钉住");
        assert_eq!(sim.query_signal(2), &one(1));
        sim.apply_now("g", NodeStimulus::Input(one(1)));
        // 一路步进到报错：队列先静下去就说明环有稳定解，那才是要防的回归。
        let mut error = None;
        for _ in 0..32 {
            match sim.step_event() {
                Ok(outcome) => assert!(!outcome.events.is_empty(), "振荡环上每一步都该有新跳变"),
                Err(err) => {
                    error = Some(err);
                    break;
                }
            }
        }
        assert_eq!(
            error,
            Some(StepError::DeltaLimitExceeded { tick: 1 }),
            "没有稳定解的环必须停在 delta 上限上"
        );
    }

    #[test]
    fn an_input_change_repropagates_through_delivered_logic() {
        let netlist = fixture(
            &[
                NodeSpec::source("d", NodeKind::Input, PrimitiveParams::None, 1, 1),
                NodeSpec::load("n0", NodeKind::Not, PrimitiveParams::None, 1, 4, 1),
            ],
            &[("d", NodeStimulus::Input(one(1)))],
        );
        let mut sim = sim(netlist);
        assert_eq!(sim.query_signal(4), &zero(1));
        sim.apply_now("d", NodeStimulus::Input(zero(1)));
        let outcome = sim.step_event().unwrap();
        assert_eq!(outcome.events.len(), 1, "Input 自身的跳变");
        assert_eq!(sim.query_signal(4), &zero(1), "组合值排在 delta 1");
        let next = sim.step_event().unwrap();
        assert_eq!(next.events.len(), 1);
        assert_eq!(next.events[0].delta, 1);
        assert_eq!(next.events[0].signal, 4);
        assert_eq!(sim.query_signal(4), &one(1));
    }

    #[test]
    fn waveform_history_keeps_only_the_last_capacity_changes() {
        let mut sim = sim_with(
            one_net(),
            SimConfig {
                delta_limit: 1000,
                history_capacity: 3,
            },
        );
        for (tick, value) in [(6, zero(1)), (7, one(1)), (8, zero(1))] {
            sim.src.insert(0, value.clone());
            sim.push(
                tick,
                BucketEvent::SignalChange {
                    delta: 0,
                    signal: 1,
                    new: value,
                },
            );
            sim.step_event().unwrap();
        }
        assert_eq!(
            sim.history
                .get(1)
                .unwrap()
                .iter()
                .map(|c| c.0)
                .collect::<Vec<_>>(),
            vec![6, 7, 8],
            "容量外的旧变化被丢弃"
        );
        sim.history.get_mut(1).unwrap().rotate_left(1);
        let (first, second) = sim.history.get(1).unwrap().as_slices();
        assert!(
            !first.is_empty() && !second.is_empty(),
            "历史已跨过 VecDeque 环边界"
        );
        let seen: Vec<u64> = sim.query_waveform(1).changes.iter().map(|c| c.0).collect();
        assert_eq!(seen, vec![7, 8, 6], "切片视图连续且保持队列逻辑顺序");
    }

    #[test]
    fn step_outcomes_copy_this_step_and_leave_the_queue_for_the_app() {
        let mut sim = sim(clocked());
        assert_eq!(sim.step_cycle().unwrap().events.len(), 3);
        assert_eq!(
            sim.step_cycle().unwrap().events.len(),
            2,
            "outcome 只带本次步进"
        );
        assert_eq!(sim.drain_events().len(), 5, "累积队列由 app 取走一次");
    }

    #[test]
    fn stimulus_for_an_unknown_instance_is_ignored() {
        let mut sim = sim(one_net());
        sim.apply_now("ghost", NodeStimulus::Input(one(1)));
        assert_eq!(sim.step_event().unwrap(), StepOutcome::empty());
        assert_eq!(sim.query_signal(1), &one(1));
    }

    #[test]
    fn only_an_explicit_primary_stimulus_makes_a_primary_clock() {
        let netlist = fixture(
            &[NodeSpec::source(
                "clk",
                NodeKind::Clock,
                PrimitiveParams::None,
                3,
                1,
            )],
            &[("clk", running_clock(4))],
        );
        let sim = sim(netlist);
        assert!(sim.has_primary_clock());
        assert_eq!(sim.time().cycle, Some(0));
    }

    #[test]
    fn a_non_primary_clock_is_scheduled_without_counting_cycles() {
        let netlist = fixture(
            &[NodeSpec::source(
                "clk_1",
                NodeKind::Clock,
                PrimitiveParams::None,
                3,
                1,
            )],
            &[(
                "clk_1",
                NodeStimulus::Clock {
                    period_cycles: 4,
                    primary: false,
                    running: true,
                },
            )],
        );
        let mut sim = sim(netlist);
        assert!(!sim.has_primary_clock());
        assert_eq!(sim.time().cycle, None, "非 primary Clock 不推进主周期数");
        assert_eq!(sim.query_signal(3), &zero(1), "运行中的 Clock 从低电平起");
        sim.step_event().unwrap();
        assert_eq!(sim.query_signal(3), &one(1), "tick 0 的上升沿照常排产");
        assert_eq!(sim.time().tick, 0);
        assert_eq!(sim.time().phase, Phase::Rising);
        sim.step_event().unwrap();
        assert_eq!(sim.time().tick, 4, "半周期 = period_cycles = 4 tick");
        assert_eq!(sim.query_signal(3), &zero(1));
        assert_eq!(sim.time().cycle, None);
        assert_eq!(sim.step_cycle().unwrap_err(), StepError::NoPrimaryClock);
    }

    #[test]
    fn running_clocks_align_on_tick_zero_and_keep_their_own_periods() {
        let netlist = fixture(
            &[
                clock_source(),
                NodeSpec::source("clk_1", NodeKind::Clock, PrimitiveParams::None, 4, 1),
            ],
            &[
                ("clk", running_clock(1)),
                (
                    "clk_1",
                    NodeStimulus::Clock {
                        period_cycles: 2,
                        primary: false,
                        running: true,
                    },
                ),
            ],
        );
        let mut sim = sim(netlist);
        assert_eq!(sim.query_signal(3), &zero(1));
        assert_eq!(sim.query_signal(4), &zero(1));

        let outcome = sim.step_cycle().unwrap();
        assert_eq!(sim.time().tick, 2);
        assert_eq!(sim.time().cycle, Some(1));
        assert_eq!(sim.query_signal(3), &one(1), "主时钟 2 tick 后回到高电平");
        assert_eq!(
            sim.query_signal(4),
            &zero(1),
            "period 2 的时钟在 tick 2 落沿"
        );
        let seen: Vec<(u64, SignalId)> = outcome
            .events
            .iter()
            .filter(|e| e.kind == EventKind::ClockEdge)
            .map(|e| (e.time, e.signal))
            .collect();
        assert_eq!(
            seen,
            vec![(0, 3), (0, 4), (1, 3), (2, 3), (2, 4)],
            "两个时钟都在 tick 0 上升；同 tick 主时钟沿先于其余时钟"
        );

        sim.step_cycle().unwrap();
        assert_eq!(sim.time().tick, 4);
        assert_eq!(sim.time().cycle, Some(2));
        assert_eq!(sim.query_signal(4), &one(1), "tick 4 两个时钟再次同相上升");
    }

    #[test]
    fn a_second_primary_clock_is_scheduled_as_an_ordinary_clock() {
        let netlist = fixture(
            &[
                clock_source(),
                NodeSpec::source("clk_1", NodeKind::Clock, PrimitiveParams::None, 4, 1),
            ],
            &[
                ("clk", running_clock(2)),
                (
                    "clk_1",
                    NodeStimulus::Clock {
                        period_cycles: 1,
                        primary: true,
                        running: true,
                    },
                ),
            ],
        );
        let mut sim = sim(netlist);
        sim.step_cycle().unwrap();
        assert_eq!(sim.time().tick, 4);
        assert_eq!(
            sim.time().cycle,
            Some(1),
            "第二个 primary 只作普通时钟，不能按自己的周期改写 cycle"
        );
    }

    #[test]
    fn a_runtime_clock_change_invalidates_already_materialized_edges() {
        let netlist = fixture(
            &[NodeSpec::source(
                "clk_1",
                NodeKind::Clock,
                PrimitiveParams::None,
                3,
                1,
            )],
            &[(
                "clk_1",
                NodeStimulus::Clock {
                    period_cycles: 2,
                    primary: false,
                    running: true,
                },
            )],
        );
        let mut sim = sim(netlist);
        // 先把旧计划的沿整段具象化进桶，再改激励：桶里的旧沿必须按代际作废。
        sim.materialize_edges(10);
        sim.update_clock_stimulus(&InstancePath::root("clk_1"), 0, 1, true, true);

        sim.step_event().unwrap();
        assert_eq!(sim.query_signal(3), &zero(1), "旧上升沿已作废");
        assert_eq!(sim.time().tick, 0);
        assert_eq!(sim.time().phase, Phase::Rising, "作废的沿不动相位");

        sim.step_event().unwrap();
        assert_eq!(sim.time().tick, 1, "新计划从当前 tick 重新起相位");
        assert_eq!(sim.query_signal(3), &one(1));
        assert_eq!(sim.time().cycle, Some(0), "更新为 primary 后开始计数");

        sim.step_event().unwrap();
        assert_eq!(sim.time().tick, 2);
        assert_eq!(
            sim.query_signal(3),
            &one(1),
            "tick 2 的旧下降沿先弹出且作废"
        );
        sim.step_event().unwrap();
        assert_eq!(sim.query_signal(3), &zero(1));
        assert_eq!(sim.time().phase, Phase::Falling);
        let seen: Vec<u64> = sim
            .drain_events()
            .iter()
            .filter(|e| e.kind == EventKind::ClockEdge)
            .map(|e| e.time)
            .collect();
        assert_eq!(seen, vec![1, 2], "作废的旧沿不产生任何事件");
    }

    #[test]
    fn restarting_a_running_high_clock_drives_it_low_before_the_next_rising_edge() {
        let netlist = fixture(
            &[NodeSpec::source(
                "clk_1",
                NodeKind::Clock,
                PrimitiveParams::None,
                3,
                1,
            )],
            &[(
                "clk_1",
                NodeStimulus::Clock {
                    period_cycles: 2,
                    primary: false,
                    running: true,
                },
            )],
        );
        let mut sim = sim(netlist);
        sim.step_event().unwrap();
        assert_eq!(sim.query_signal(3), &one(1), "tick 0 上升");

        // 高电平期间改周期并重启：新计划从当前 tick 以低电平起相位，不能把旧高电平留到下一沿。
        sim.update_clock_stimulus(&InstancePath::root("clk_1"), 0, 3, false, true);
        assert_eq!(sim.query_signal(3), &zero(1), "重启后立即回到低电平");

        sim.step_event().unwrap();
        assert_eq!(sim.time().tick, 3, "新半周期从当前 tick 起算");
        assert_eq!(sim.query_signal(3), &one(1), "tick 3 才再次上升");
    }

    #[test]
    fn stopping_a_non_primary_clock_clears_its_future_edges() {
        let netlist = fixture(
            &[NodeSpec::source(
                "clk_1",
                NodeKind::Clock,
                PrimitiveParams::None,
                3,
                1,
            )],
            &[(
                "clk_1",
                NodeStimulus::Clock {
                    period_cycles: 2,
                    primary: false,
                    running: true,
                },
            )],
        );
        let mut sim = sim(netlist);
        sim.step_event().unwrap();
        assert_eq!(sim.query_signal(3), &one(1));

        sim.update_clock_stimulus(&InstancePath::root("clk_1"), 0, 2, false, false);
        assert_eq!(sim.query_signal(3), &undriven(1), "停止即回 Z");
        assert_eq!(sim.step_event().unwrap(), StepOutcome::empty());
        assert_eq!(sim.time().tick, 0, "没有沿就没有 tick 推进");
        assert_eq!(sim.time().cycle, None);
    }

    /// 2 位向量，`low` 是最低位（`LogicVec.bits[0]`）。
    fn pair(low: Logic4, high: Logic4) -> LogicVec {
        LogicVec::from_slice(&[low, high])
    }

    fn dff_params(
        edge: Edge,
        reset: ResetKind,
        enable: bool,
        init: LogicVec,
        reset_value: Option<LogicVec>,
    ) -> PrimitiveParams {
        PrimitiveParams::Dff {
            edge,
            reset,
            enable,
            init,
            reset_value,
        }
    }

    /// `d` = 2'b01、`q` 落在 `output` 的 DFF，`clk` 接 net 3、`rst` 接 net 11、`en` 接 net 13。
    fn dff(
        params: PrimitiveParams,
        clk: Option<SignalId>,
        rst: Option<SignalId>,
        en: Option<SignalId>,
        output: SignalId,
    ) -> NodeSpec {
        let mut spec = NodeSpec::load("ff", NodeKind::Dff, params, 5, output, 2);
        for (kind, net) in [
            (PortKind::Clock, clk),
            (PortKind::Reset, rst),
            (PortKind::Enable, en),
        ] {
            if let Some(net) = net {
                spec = spec.with_input(kind, net);
            }
        }
        spec
    }

    fn clock_source() -> NodeSpec {
        NodeSpec::source("clk", NodeKind::Clock, PrimitiveParams::None, 3, 1)
    }

    fn data(value: LogicVec) -> NodeSpec {
        NodeSpec::source("d", NodeKind::Const, PrimitiveParams::Const(value), 5, 2)
    }

    fn reset_source(name: &'static str) -> NodeSpec {
        NodeSpec::source(name, NodeKind::Reset, PrimitiveParams::None, 11, 1)
    }

    #[test]
    fn a_dff_starts_at_init_and_samples_d_on_the_rising_edge() {
        let netlist = fixture(
            &[
                clock_source(),
                data(one(2)),
                dff(
                    dff_params(Edge::Posedge, ResetKind::None, false, zero(2), None),
                    Some(3),
                    None,
                    None,
                    6,
                ),
            ],
            &[("clk", running_clock(1))],
        );
        let mut sim = sim(netlist);
        assert_eq!(
            sim.query_signal(6),
            &zero(2),
            "上电取 init，不在初始化期采样（需求 §4.6.6 步骤 1）"
        );
        let outcome = sim.step_cycle().unwrap();
        assert_eq!(sim.query_signal(6), &one(2), "上升沿采样 d");
        let seen: Vec<(u64, u32)> = outcome
            .events
            .iter()
            .filter(|e| e.signal == 6)
            .map(|e| (e.time, e.delta))
            .collect();
        assert_eq!(seen, vec![(0, 1)], "q 的变化排在时钟沿之后的 delta 1");
        assert!(
            sim.step_cycle()
                .unwrap()
                .events
                .iter()
                .all(|e| e.signal != 6),
            "d 不变就没有新的跳变"
        );
    }

    #[test]
    fn a_committed_input_settles_through_logic_before_the_dff_samples_it() {
        let netlist = fixture(
            &[
                clock_source(),
                NodeSpec::source("d", NodeKind::Input, PrimitiveParams::None, 5, 2),
                NodeSpec::load("n", NodeKind::Not, PrimitiveParams::None, 5, 7, 2),
                NodeSpec::load(
                    "ff",
                    NodeKind::Dff,
                    dff_params(Edge::Posedge, ResetKind::None, false, one(2), None),
                    7,
                    9,
                    2,
                )
                .with_input(PortKind::Clock, 3),
            ],
            &[
                ("clk", running_clock(1)),
                ("d", NodeStimulus::Input(one(2))),
            ],
        );
        let mut sim = sim(netlist);
        let outcome = sim.step_cycle().unwrap();
        assert_eq!(sim.query_signal(7), &zero(2), "同沿输入先经过组合逻辑");
        assert_eq!(sim.query_signal(9), &zero(2), "DFF 采样收敛后的数据");
        let seen: Vec<(u64, u32)> = outcome
            .events
            .iter()
            .filter(|e| e.signal == 9)
            .map(|e| (e.time, e.delta))
            .collect();
        assert_eq!(seen, vec![(0, 2)], "q 在组合收敛后的下一 delta 更新");
    }

    #[test]
    fn a_runtime_promoted_primary_clock_commits_before_other_same_tick_edges() {
        let netlist = fixture(
            &[
                NodeSpec::source("clk_a", NodeKind::Clock, PrimitiveParams::None, 3, 1),
                NodeSpec::source("clk_b", NodeKind::Clock, PrimitiveParams::None, 4, 1),
            ],
            &[
                (
                    "clk_a",
                    NodeStimulus::Clock {
                        period_cycles: 2,
                        primary: false,
                        running: true,
                    },
                ),
                (
                    "clk_b",
                    NodeStimulus::Clock {
                        period_cycles: 2,
                        primary: false,
                        running: true,
                    },
                ),
            ],
        );
        let mut sim = sim(netlist);
        // 先把两条非主时钟在 tick 2 的沿整段具象化进桶，再运行时提升 `clk_b`：
        // 它的旧沿按代际作废，但 `clk_a` 已入桶的沿仍在。主时钟上升沿必须排在它之前。
        sim.materialize_edges(2);
        sim.update_clock_stimulus(&InstancePath::root("clk_b"), 1, 2, true, true);

        let outcome = sim.step_cycle().unwrap();
        assert_eq!(sim.time().tick, 4);
        let seen: Vec<(u64, SignalId)> = outcome
            .events
            .iter()
            .filter(|e| e.time == 2 && e.kind == EventKind::ClockEdge)
            .map(|e| (e.time, e.signal))
            .collect();
        assert_eq!(
            seen,
            vec![(2, 4), (2, 3)],
            "运行时提升的 primary 上升沿先提交排队 Input，再轮到非 primary 沿"
        );
    }

    #[test]
    fn a_non_primary_clock_samples_inputs_committed_by_the_primary_rising_edge() {
        let netlist = fixture(
            &[
                clock_source(),
                NodeSpec::source("clk_1", NodeKind::Clock, PrimitiveParams::None, 4, 1),
                NodeSpec::source("d", NodeKind::Input, PrimitiveParams::None, 5, 2),
                dff(
                    dff_params(Edge::Posedge, ResetKind::None, false, zero(2), None),
                    Some(4),
                    None,
                    None,
                    6,
                ),
            ],
            &[
                ("clk", running_clock(1)),
                (
                    "clk_1",
                    NodeStimulus::Clock {
                        period_cycles: 2,
                        primary: false,
                        running: true,
                    },
                ),
                ("d", NodeStimulus::Input(one(2))),
            ],
        );
        let mut sim = sim(netlist);
        sim.step_cycle().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &one(2),
            "同 tick 主时钟先提交 Input，非 primary 上升沿再采样"
        );

        sim.apply_now("d", NodeStimulus::Input(zero(2)));
        assert_eq!(sim.query_signal(6), &one(2), "排队值在下一主上升沿前不落地");
        sim.step_cycle().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &zero(2),
            "tick 4 主时钟先提交 0，非 primary 沿再采样"
        );
    }

    #[test]
    fn a_negedge_dff_holds_through_the_rising_edge() {
        let netlist = fixture(
            &[
                clock_source(),
                data(one(2)),
                dff(
                    dff_params(Edge::Negedge, ResetKind::None, false, zero(2), None),
                    Some(3),
                    None,
                    None,
                    6,
                ),
            ],
            &[("clk", running_clock(1))],
        );
        let mut sim = sim(netlist);
        let outcome = sim.step_cycle().unwrap();
        let seen: Vec<u64> = outcome
            .events
            .iter()
            .filter(|e| e.signal == 6)
            .map(|e| e.time)
            .collect();
        assert_eq!(seen, vec![1], "negedge 只在 tick 1 的下降沿采样");
        assert_eq!(sim.query_signal(6), &one(2));
    }

    #[test]
    fn a_dff_holds_while_its_clock_never_edges() {
        let netlist = fixture(
            &[
                clock_source(),
                data(one(2)),
                dff(
                    dff_params(Edge::Posedge, ResetKind::None, false, zero(2), None),
                    Some(3),
                    None,
                    None,
                    6,
                ),
            ],
            &[("clk", stopped_clock())],
        );
        let mut sim = sim(netlist);
        assert_eq!(sim.query_signal(3), &undriven(1), "停止的时钟把 clk 留在 Z");
        assert_eq!(sim.step_event().unwrap(), StepOutcome::empty());
        assert_eq!(
            sim.query_signal(6),
            &zero(2),
            "clk 恒 Z 则时序逻辑不推进（需求 §4.6.5）"
        );
    }

    #[test]
    fn a_dff_holds_while_enable_is_low() {
        let netlist = fixture(
            &[
                clock_source(),
                data(one(2)),
                NodeSpec::source("en", NodeKind::Enable, PrimitiveParams::None, 13, 1),
                dff(
                    dff_params(Edge::Posedge, ResetKind::None, true, zero(2), None),
                    Some(3),
                    None,
                    Some(13),
                    6,
                ),
            ],
            &[
                ("clk", running_clock(1)),
                (
                    "en",
                    NodeStimulus::Enable {
                        value: Logic4::Zero,
                    },
                ),
            ],
        );
        let mut sim = sim(netlist);
        sim.step_cycle().unwrap();
        assert_eq!(sim.query_signal(6), &zero(2), "使能取 0 时沿不采样 d");
        sim.apply_now("en", NodeStimulus::Enable { value: Logic4::One });
        sim.step_cycle().unwrap();
        assert_eq!(sim.query_signal(6), &one(2), "使能起来后的沿才写入");
    }

    #[test]
    fn sync_reset_waits_for_the_edge_and_release_restores_sampling() {
        let netlist = fixture(
            &[
                clock_source(),
                data(one(2)),
                reset_source("rst"),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Sync,
                        false,
                        zero(2),
                        Some(pair(Logic4::One, Logic4::One)),
                    ),
                    Some(3),
                    Some(11),
                    None,
                    6,
                ),
            ],
            &[
                ("clk", running_clock(1)),
                (
                    "rst",
                    NodeStimulus::Reset {
                        active_low: false,
                        value: Logic4::One,
                    },
                ),
            ],
        );
        let mut sim = sim(netlist);
        assert_eq!(
            sim.query_signal(6),
            &zero(2),
            "同步复位不受电平影响，初始化仍是 init（需求 §4.6.9）"
        );
        sim.step_cycle().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &pair(Logic4::One, Logic4::One),
            "复位有效时沿上写 reset_value"
        );

        sim.apply_now(
            "rst",
            NodeStimulus::Reset {
                active_low: false,
                value: Logic4::Zero,
            },
        );
        sim.step_cycle().unwrap();
        assert_eq!(sim.query_signal(6), &one(2), "释放复位后的沿改回采样 d");
    }

    #[test]
    fn async_reset_holds_without_a_clock_edge() {
        let netlist = fixture(
            &[
                data(zero(2)),
                reset_source("rst"),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Async,
                        false,
                        zero(2),
                        Some(pair(Logic4::One, Logic4::One)),
                    ),
                    None,
                    Some(11),
                    None,
                    6,
                ),
            ],
            &[],
        );
        let mut sim = sim(netlist);
        assert_eq!(sim.query_signal(6), &zero(2), "非激活电平不写复位值");
        sim.apply_now(
            "rst",
            NodeStimulus::Reset {
                active_low: false,
                value: Logic4::One,
            },
        );
        sim.step_event().unwrap();
        sim.step_event().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &pair(Logic4::One, Logic4::One),
            "异步复位不等时钟沿，delta 收敛即生效（需求 §4.6.9）"
        );
    }

    #[test]
    fn an_async_reset_already_active_at_zero_takes_effect_at_init() {
        let netlist = fixture(
            &[
                data(zero(2)),
                reset_source("rst"),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Async,
                        false,
                        zero(2),
                        Some(pair(Logic4::One, Logic4::One)),
                    ),
                    None,
                    Some(11),
                    None,
                    6,
                ),
            ],
            &[(
                "rst",
                NodeStimulus::Reset {
                    active_low: false,
                    value: Logic4::One,
                },
            )],
        );
        let sim = sim(netlist);
        assert_eq!(
            sim.query_signal(6),
            &pair(Logic4::One, Logic4::One),
            "异步复位压过上电初值（需求 §4.6.6 步骤 1、3）"
        );
    }

    #[test]
    fn an_active_low_reset_asserts_at_zero() {
        let netlist = fixture(
            &[
                data(zero(2)),
                reset_source("rst_n"),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Async,
                        false,
                        zero(2),
                        Some(pair(Logic4::One, Logic4::One)),
                    ),
                    None,
                    Some(11),
                    None,
                    6,
                ),
            ],
            &[(
                "rst_n",
                NodeStimulus::Reset {
                    active_low: true,
                    value: Logic4::One,
                },
            )],
        );
        let mut sim = sim(netlist);
        assert_eq!(sim.query_signal(11), &one(1), "低有效复位缺省取 1");
        assert_eq!(sim.query_signal(6), &zero(2), "1 是低有效复位的非激活电平");
        sim.push(1, BucketEvent::ResetAssert);
        sim.step_event().unwrap();
        sim.step_event().unwrap();
        assert_eq!(sim.query_signal(11), &zero(1), "置位把低有效源推到 0");
        assert_eq!(
            sim.query_signal(6),
            &pair(Logic4::One, Logic4::One),
            "有效电平由驱动该 net 的 Reset 源决定（需求 §4.6.9）"
        );
    }

    #[test]
    fn a_reset_release_at_an_edge_tick_waits_for_the_following_edge() {
        let netlist = fixture(
            &[
                clock_source(),
                data(one(2)),
                reset_source("rst_n"),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Async,
                        false,
                        zero(2),
                        Some(pair(Logic4::One, Logic4::One)),
                    ),
                    Some(3),
                    Some(11),
                    None,
                    6,
                ),
            ],
            &[
                ("clk", running_clock(1)),
                (
                    "rst_n",
                    NodeStimulus::Reset {
                        active_low: true,
                        value: Logic4::One,
                    },
                ),
            ],
        );
        let mut sim = sim(netlist);
        assert_eq!(sim.query_signal(6), &zero(2), "复位未置位时保持 init");
        sim.schedule_stimulus(
            InstancePath::root("rst_n"),
            NodeStimulus::Reset {
                active_low: true,
                value: Logic4::Zero,
            },
        );
        sim.step_cycle().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &pair(Logic4::One, Logic4::One),
            "tick 1 上升沿前完成低有效异步置位"
        );
        sim.schedule_stimulus(
            InstancePath::root("rst_n"),
            NodeStimulus::Reset {
                active_low: true,
                value: Logic4::One,
            },
        );
        sim.step_cycle().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &pair(Logic4::One, Logic4::One),
            "tick 3 的释放与上升沿同 tick，该沿仍按复位有效处理"
        );
        sim.step_cycle().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &one(2),
            "释放后的下一个上升沿才恢复采样 d"
        );
    }

    #[test]
    fn a_runtime_high_to_low_switch_releases_the_reset_after_the_edge() {
        let netlist = fixture(
            &[
                clock_source(),
                data(pair(Logic4::One, Logic4::Zero)),
                reset_source("rst"),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Async,
                        false,
                        zero(2),
                        Some(pair(Logic4::Zero, Logic4::One)),
                    ),
                    Some(3),
                    Some(11),
                    None,
                    6,
                ),
            ],
            &[
                ("clk", running_clock(1)),
                (
                    "rst",
                    NodeStimulus::Reset {
                        active_low: false,
                        value: Logic4::One,
                    },
                ),
            ],
        );
        let mut sim = sim(netlist);
        sim.apply_now(
            "rst",
            NodeStimulus::Reset {
                active_low: true,
                value: Logic4::One,
            },
        );
        sim.step_cycle().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &pair(Logic4::One, Logic4::Zero),
            "改极性按释放口径排在沿后，释放后的下一个上升沿恢复采样 d"
        );
        sim.step_cycle().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &pair(Logic4::One, Logic4::Zero),
            "新极性持续生效，后续沿不再写 reset_value"
        );
    }

    #[test]
    fn a_runtime_low_to_high_switch_asserts_before_the_same_tick_edge() {
        let netlist = fixture(
            &[
                clock_source(),
                data(pair(Logic4::One, Logic4::Zero)),
                reset_source("rst"),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Async,
                        false,
                        zero(2),
                        Some(pair(Logic4::Zero, Logic4::One)),
                    ),
                    Some(3),
                    Some(11),
                    None,
                    6,
                ),
            ],
            &[
                ("clk", running_clock(1)),
                (
                    "rst",
                    NodeStimulus::Reset {
                        active_low: true,
                        value: Logic4::One,
                    },
                ),
            ],
        );
        let mut sim = sim(netlist);
        sim.apply_now(
            "rst",
            NodeStimulus::Reset {
                active_low: false,
                value: Logic4::One,
            },
        );
        sim.step_cycle().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &pair(Logic4::Zero, Logic4::One),
            "新极性下电平 1 是复位有效，先于同 tick 的沿写入 reset_value"
        );
    }

    #[test]
    fn the_reset_sequence_uses_the_runtime_switched_polarity() {
        let netlist = fixture(
            &[
                data(pair(Logic4::One, Logic4::Zero)),
                reset_source("rst"),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Async,
                        false,
                        zero(2),
                        Some(pair(Logic4::Zero, Logic4::One)),
                    ),
                    None,
                    Some(11),
                    None,
                    6,
                ),
            ],
            &[(
                "rst",
                NodeStimulus::Reset {
                    active_low: false,
                    value: Logic4::One,
                },
            )],
        );
        let mut sim = sim(netlist);
        sim.apply_now(
            "rst",
            NodeStimulus::Reset {
                active_low: true,
                value: Logic4::One,
            },
        );
        while sim.step_event().unwrap() != StepOutcome::empty() {}
        assert_eq!(sim.query_signal(11), &one(1), "切换极性本身不改变电平");
        sim.run_reset_sequence().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &pair(Logic4::Zero, Logic4::One),
            "低有效复位的置位电平是 0，异步 DFF 立即写入 reset_value"
        );
        assert_eq!(
            sim.query_signal(11),
            &one(1),
            "序列结束按新极性回到非激活电平 1"
        );
    }

    #[test]
    fn a_polarity_only_switch_keeps_the_async_dff_until_the_reset_sequence() {
        // 需求与设计只规定运行时极性的判定口径，未把「仅切极性」定义为一次异步置位事件：
        // 切换后 is_reset_asserted 立即按新极性判定，但 q 要到复位序列或下一个时钟沿才动作。
        let netlist = fixture(
            &[
                data(pair(Logic4::One, Logic4::Zero)),
                reset_source("rst"),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Async,
                        false,
                        zero(2),
                        Some(pair(Logic4::Zero, Logic4::One)),
                    ),
                    None,
                    Some(11),
                    None,
                    6,
                ),
            ],
            &[(
                "rst",
                NodeStimulus::Reset {
                    active_low: false,
                    value: Logic4::Zero,
                },
            )],
        );
        let mut sim = sim(netlist);
        assert!(!sim.is_reset_asserted(11), "高有效电平 0 是释放");
        sim.apply_now(
            "rst",
            NodeStimulus::Reset {
                active_low: true,
                value: Logic4::Zero,
            },
        );
        while sim.step_event().unwrap() != StepOutcome::empty() {}
        assert_eq!(sim.query_signal(11), &zero(1), "切换极性本身不改变电平");
        assert!(sim.is_reset_asserted(11), "低有效电平 0 是复位有效");
        assert_eq!(
            sim.query_signal(6),
            &zero(2),
            "仅切极性不立即改 q，q 保持 init 而不是 reset_value"
        );
        sim.run_reset_sequence().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &pair(Logic4::Zero, Logic4::One),
            "复位序列按新极性置位，异步 DFF 写入 reset_value"
        );
    }

    #[test]
    fn a_missing_reset_port_leaves_the_dff_at_init() {
        // `reset: None` 时 rst 槽位不存在，复位网络上的跳动不该惊动 DFF。
        let netlist = fixture(
            &[
                data(zero(2)),
                reset_source("rst"),
                dff(
                    dff_params(Edge::Posedge, ResetKind::None, false, zero(2), None),
                    None,
                    Some(11),
                    None,
                    6,
                ),
            ],
            &[],
        );
        let mut sim = sim(netlist);
        sim.apply_now(
            "rst",
            NodeStimulus::Reset {
                active_low: false,
                value: Logic4::One,
            },
        );
        while sim.step_event().unwrap() != StepOutcome::empty() {}
        assert_eq!(sim.query_signal(6), &zero(2));
    }

    #[test]
    fn a_reset_net_without_a_direct_reset_source_defaults_to_high_active() {
        // 复位有效电平只认直接驱动该 net 的 Reset 源；组合逻辑与子图边界输入都没有源极性，
        // 一律按高有效。低有效信号要先反相，反相后的高电平才会被当作复位有效（DEC-11）。
        let netlist = fixture(
            &[
                data(zero(2)),
                reset_source("rst"),
                NodeSpec::load("inv", NodeKind::Not, PrimitiveParams::None, 11, 12, 1),
                NodeSpec::source("rst_b", NodeKind::Input, PrimitiveParams::None, 13, 1),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Async,
                        false,
                        zero(2),
                        Some(pair(Logic4::One, Logic4::Zero)),
                    ),
                    None,
                    Some(12),
                    None,
                    6,
                ),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Async,
                        false,
                        zero(2),
                        Some(pair(Logic4::One, Logic4::Zero)),
                    ),
                    None,
                    Some(13),
                    None,
                    7,
                ),
            ],
            &[
                (
                    "rst",
                    NodeStimulus::Reset {
                        active_low: true,
                        value: Logic4::One,
                    },
                ),
                ("rst_b", NodeStimulus::Input(zero(1))),
            ],
        );
        let mut sim = sim(netlist);
        assert!(!sim.is_reset_asserted(12), "反相后的 0 按高有效是释放");
        assert!(!sim.is_reset_asserted(13), "边界输入的 0 按高有效是释放");
        assert_eq!(sim.query_signal(6), &zero(2));
        assert_eq!(sim.query_signal(7), &zero(2));

        sim.apply_now("rst_b", NodeStimulus::Input(one(1)));
        while sim.step_event().unwrap() != StepOutcome::empty() {}
        assert!(
            sim.is_reset_asserted(13),
            "边界输入没有 Reset 源，1 按高有效置位"
        );
        assert_eq!(sim.query_signal(7), &pair(Logic4::One, Logic4::Zero));

        sim.apply_now(
            "rst",
            NodeStimulus::Reset {
                active_low: true,
                value: Logic4::Zero,
            },
        );
        while sim.step_event().unwrap() != StepOutcome::empty() {}
        assert!(sim.is_reset_asserted(12), "低有效源反相后的 1 按高有效置位");
        assert_eq!(sim.query_signal(6), &pair(Logic4::One, Logic4::Zero));
        assert_eq!(
            sim.query_signal(7),
            &pair(Logic4::One, Logic4::Zero),
            "已置位的另一路保持复位值"
        );
    }

    #[test]
    fn the_reset_sequence_runs_the_five_documented_steps() {
        // init = 00、d = 01、reset_value = 10：三个值互不相同，才能看出每一步写的是哪一个。
        let netlist = fixture(
            &[
                clock_source(),
                data(pair(Logic4::One, Logic4::Zero)),
                reset_source("rst"),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Sync,
                        false,
                        zero(2),
                        Some(pair(Logic4::Zero, Logic4::One)),
                    ),
                    Some(3),
                    Some(11),
                    None,
                    6,
                ),
            ],
            &[
                ("clk", running_clock(1)),
                (
                    "rst",
                    NodeStimulus::Reset {
                        active_low: false,
                        value: Logic4::Zero,
                    },
                ),
            ],
        );
        let mut sim = sim(netlist);
        sim.step_cycle().unwrap();
        assert_eq!(sim.query_signal(6), &pair(Logic4::One, Logic4::Zero));
        assert_eq!(sim.time().tick, 2);

        let outcome = sim.run_reset_sequence().unwrap();
        let q_steps: Vec<(u64, LogicVec)> = outcome
            .events
            .iter()
            .filter(|e| e.signal == 6)
            .map(|e| (e.time, e.new.clone()))
            .collect();
        assert_eq!(
            q_steps,
            vec![(2, zero(2)), (4, pair(Logic4::Zero, Logic4::One)),],
            "步骤 1 先写 init，步骤 3 的上升沿才把复位值盖上去"
        );
        assert_eq!(
            sim.query_signal(11),
            &zero(1),
            "步骤 4 把复位源放回非激活电平"
        );
        assert_eq!(sim.time().tick, 4, "复位只推进一个周期，不重置 tick 计数");
    }

    #[test]
    fn dff_init_targets_follow_node_id_order_not_map_iteration() {
        let mut netlist = FlatNetlist::default();
        for node in [9u32, 5, 3] {
            netlist.nodes.insert(
                node,
                FlatNode {
                    kind: NodeKind::Dff,
                    params: dff_params(Edge::Posedge, ResetKind::None, false, zero(1), None),
                    ports: vec![FlatPort {
                        name: "q".into(),
                        width: 1,
                        kind: PortKind::Data,
                        direction: Direction::Out,
                    }],
                },
            );
            let out = node * 10;
            netlist.signals.insert(out, Signal { width: 1 });
            netlist.drivers.entry(out).or_default().push(node);
            netlist.ends.insert(FlatEndpoint { node, port: 0 }, out);
            netlist
                .instance_paths
                .insert(node, InstancePath::root(format!("ff{node}")));
        }

        let sim = sim(netlist);
        let targets: Vec<FlatNodeId> = sim
            .dff_init_targets()
            .into_iter()
            .map(|(node, _)| node)
            .collect();
        assert_eq!(
            targets,
            vec![3, 5, 9],
            "步骤 1 的写入顺序不随哈希迭代漂移（设计 §7.2）"
        );
    }

    #[test]
    fn a_reset_sequence_without_a_primary_clock_skips_the_edge_step() {
        // 需求 §4.6.6：无主时钟时执行 1、2、4、5——异步复位立即生效，同步复位不生效。
        let netlist = fixture(
            &[
                data(pair(Logic4::One, Logic4::Zero)),
                reset_source("rst"),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Async,
                        false,
                        zero(2),
                        Some(pair(Logic4::Zero, Logic4::One)),
                    ),
                    None,
                    Some(11),
                    None,
                    6,
                ),
                dff(
                    dff_params(
                        Edge::Posedge,
                        ResetKind::Sync,
                        false,
                        zero(2),
                        Some(pair(Logic4::Zero, Logic4::One)),
                    ),
                    None,
                    Some(11),
                    None,
                    7,
                ),
            ],
            &[],
        );
        let mut sim = sim(netlist);
        let outcome = sim.run_reset_sequence().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &pair(Logic4::Zero, Logic4::One),
            "异步复位不等时钟沿就覆盖 init"
        );
        assert_eq!(
            sim.query_signal(7),
            &zero(2),
            "没有沿，同步复位停留在步骤 1 的 init"
        );
        assert_eq!(sim.query_signal(11), &zero(1));
        assert_eq!(sim.time().tick, 0, "跳过步骤 3 就没有 tick 推进");
        assert!(outcome.events.iter().any(|e| e.signal == 6));
    }

    #[test]
    fn the_reset_sequence_reports_the_delta_limit_it_stirs_up() {
        // net1 = net2 & rst、net2 = ~net1：rst=0 时被常量 0 钉住，步骤 2 置起复位后环没有稳定解，
        // 只能由 delta_limit 收口（设计 §7.2「复位中 delta 超限 → Err 并保留状态」）。
        let netlist = fixture(
            &[
                clock_source(),
                reset_source("rst"),
                NodeSpec::load("a0", NodeKind::And, PrimitiveParams::None, 2, 1, 1)
                    .with_input(PortKind::Data, 11),
                NodeSpec::load("n0", NodeKind::Not, PrimitiveParams::None, 1, 2, 1),
            ],
            &[
                ("clk", running_clock(1)),
                (
                    "rst",
                    NodeStimulus::Reset {
                        active_low: false,
                        value: Logic4::Zero,
                    },
                ),
            ],
        );
        let mut sim = sim_with(
            netlist,
            SimConfig {
                delta_limit: 6,
                history_capacity: 64,
            },
        );
        assert_eq!(sim.query_signal(1), &zero(1), "复位非激活时环有稳定解");
        assert_eq!(
            sim.run_reset_sequence().unwrap_err(),
            StepError::DeltaLimitExceeded { tick: 0 }
        );
        assert_eq!(
            sim.query_signal(11),
            &one(1),
            "报错时已落地的复位电平不回滚"
        );
    }

    #[test]
    fn add_truncates_to_the_output_port_width() {
        let netlist = fixture(
            &[
                NodeSpec::source(
                    "c3",
                    NodeKind::Const,
                    PrimitiveParams::Const(pair(Logic4::One, Logic4::One)),
                    1,
                    2,
                ),
                NodeSpec::source("c1", NodeKind::Const, PrimitiveParams::Const(one(1)), 2, 1),
                NodeSpec::load("a0", NodeKind::Add, PrimitiveParams::None, 1, 7, 2)
                    .with_input(PortKind::Data, 2),
            ],
            &[],
        );
        let sim = sim(netlist);
        assert_eq!(
            sim.query_signal(7),
            &zero(2),
            "3 + 1 = 4 在 2 位目标下丢弃进位（需求 §4.6.4）"
        );
    }

    #[test]
    fn a_port_slot_resolves_to_the_net_it_sits_on() {
        let netlist = fixture(
            &[
                NodeSpec::source("c1", NodeKind::Const, PrimitiveParams::Const(one(1)), 2, 1),
                NodeSpec::source("c2", NodeKind::Const, PrimitiveParams::Const(one(1)), 5, 1),
                NodeSpec::load("a0", NodeKind::Add, PrimitiveParams::None, 2, 7, 1)
                    .with_input(PortKind::Data, 5),
            ],
            &[],
        );
        let sim = sim(netlist);
        // 输入侧的 net 只登记在 `loads` 里，输出侧只在 `ends` 里：读数入口必须两半都认。
        assert_eq!(sim.signal_of_port(&InstancePath::root("a0"), 0), Some(2));
        assert_eq!(sim.signal_of_port(&InstancePath::root("a0"), 1), Some(5));
        assert_eq!(sim.signal_of_port(&InstancePath::root("a0"), 2), Some(7));
        assert_eq!(sim.signal_of_port(&InstancePath::root("c1"), 0), Some(2));
        assert_eq!(
            sim.signal_of_port(&InstancePath(vec!["nope".into()]), 0),
            None,
            "不在本次降级网表里的实例不 panic"
        );
        assert_eq!(sim.signal_of_port(&InstancePath::root("c1"), 9), None);
    }

    /// 一张带 DFF 的时钟图：`init` 是 2'b00、`d` 接常量 `value`、`q` 落在 net 6。
    fn dff_netlist(value: LogicVec) -> FlatNetlist {
        fixture(
            &[
                clock_source(),
                data(value),
                dff(
                    dff_params(Edge::Posedge, ResetKind::None, false, zero(2), None),
                    Some(3),
                    None,
                    None,
                    6,
                ),
            ],
            &[("clk", running_clock(1))],
        )
    }

    /// 把 `dff_netlist` 里那个 DFF 换个名或换个位宽，用来构造「匹配不上」的两种形态。
    fn dff_as(name: &'static str, width: u32) -> FlatNetlist {
        let params = dff_params(Edge::Posedge, ResetKind::None, false, zero(width), None);
        let ff = NodeSpec {
            name,
            width,
            ..dff(params, Some(3), None, None, 6)
        };
        fixture(
            &[clock_source(), data(one(2)), ff],
            &[("clk", running_clock(1))],
        )
    }

    #[test]
    fn a_rebuild_keeps_the_dff_state_and_the_time_cursor_and_restarts_history() {
        let mut sim = sim(dff_netlist(one(2)));
        sim.step_cycle().unwrap();
        assert_eq!(sim.query_signal(6), &one(2), "上升沿把 q 采成 d");
        assert!(!sim.query_waveform(6).changes.is_empty());

        // 新网表把 d 换成 0：q 仍该是延续下来的 1，要等下一个上升沿才采到新 d。
        sim.rebuild(dff_netlist(zero(2))).unwrap();
        assert_eq!(
            sim.query_signal(6),
            &one(2),
            "匹配上的 DFF 保留状态（需求 §4.6.2）"
        );
        assert_eq!(
            sim.query_signal(5),
            &zero(2),
            "运算节点按新网表重算，不受延续影响"
        );
        assert_eq!(sim.time().tick, 2, "换网表不回滚仿真时间");
        assert_eq!(
            sim.query_waveform(6).changes,
            &[(2u64, one(2))][..],
            "历史整块清空后从当前 tick 重新起记，旧记录一条都不留"
        );

        sim.step_cycle().unwrap();
        assert_eq!(
            sim.query_signal(6),
            &zero(2),
            "延续下来的是状态，不是「从此不再采样」"
        );
        let fresh = Simulator::new(dff_netlist(zero(2)), SimConfig::default()).unwrap();
        assert_eq!(
            fresh.query_signal(6),
            &zero(2),
            "对照：新建才取 init，rebuild 不是重新上电"
        );
    }

    #[test]
    fn a_dff_the_new_netlist_does_not_have_resolves_to_x_not_its_init() {
        let mut sim = sim(dff_netlist(one(2)));
        sim.step_cycle().unwrap();
        assert_eq!(sim.query_signal(6), &one(2));

        // 匹配键是 InstancePath（末段即节点名）：改名等同删旧插新，旧状态无处可挂。
        sim.rebuild(dff_as("ff2", 2)).unwrap();
        assert_eq!(
            sim.query_signal(6),
            &unknown(2),
            "匹配不上的 DFF 初值为 X，不是 `init`（需求 §4.6.2）"
        );
        assert!(
            sim.drain_diagnostics().is_empty(),
            "X 是「这个实例没状态可延续」，不能报成原语未交付"
        );
    }

    #[test]
    fn a_widened_dff_cannot_carry_its_old_state_so_it_starts_at_x() {
        let mut sim = sim(dff_netlist(one(2)));
        sim.step_cycle().unwrap();

        sim.rebuild(dff_as("ff", 4)).unwrap();
        assert_eq!(
            sim.query_signal(6),
            &unknown(4),
            "位宽变了就沿用不了：截断与补零都是凭空造出来的值"
        );
    }

    #[test]
    fn a_rebuild_re_seeds_the_clock_from_the_new_stimulus() {
        let mut sim = sim(dff_netlist(one(2)));
        sim.step_cycle().unwrap();

        let mut stopped = dff_netlist(one(2));
        stopped
            .stimulus
            .insert(InstancePath::root("clk"), stopped_clock());
        sim.rebuild(stopped).unwrap();
        assert_eq!(
            sim.query_signal(3),
            &undriven(1),
            "Clock 从 `StimulusConfig` 恢复：停下的时钟恒 Z"
        );
        assert_eq!(
            sim.step_cycle().unwrap_err(),
            StepError::NoPrimaryClock,
            "恢复成停止态后时序不再推进（需求 §4.6.5）"
        );
    }

    #[test]
    fn a_rebuild_reschedules_every_running_clock_from_the_current_tick() {
        fn two_clocks() -> FlatNetlist {
            fixture(
                &[
                    clock_source(),
                    NodeSpec::source("clk_1", NodeKind::Clock, PrimitiveParams::None, 4, 1),
                ],
                &[
                    ("clk", running_clock(1)),
                    (
                        "clk_1",
                        NodeStimulus::Clock {
                            period_cycles: 2,
                            primary: false,
                            running: true,
                        },
                    ),
                ],
            )
        }
        let mut sim = sim(two_clocks());
        sim.step_cycle().unwrap();
        assert_eq!(sim.time().tick, 2);

        sim.rebuild(two_clocks()).unwrap();
        assert_eq!(sim.time().tick, 2, "换网表不回滚时间");
        assert_eq!(sim.query_signal(3), &zero(1));
        assert_eq!(
            sim.query_signal(4),
            &zero(1),
            "时钟按新网表重新播种成低电平"
        );
        sim.step_event().unwrap();
        assert_eq!(sim.query_signal(3), &one(1), "主时钟从当前 tick 重新起相位");
        sim.step_event().unwrap();
        assert_eq!(sim.query_signal(4), &one(1), "非 primary 时钟同样重排");
    }

    #[test]
    fn an_incompatible_netlist_is_refused_without_touching_the_running_state() {
        let mut sim = sim(dff_netlist(one(2)));
        sim.step_cycle().unwrap();
        let (tick, q) = (sim.time().tick, sim.query_signal(6).clone());

        assert_eq!(
            sim.rebuild(FlatNetlist::new()),
            Err(RebuildError::IncompatibleNetlist(
                "netlist has no nodes".into()
            )),
            "rebuild 的拒绝面只有 `IncompatibleNetlist`，文案取初始化自检的同一条（§4.10）"
        );
        assert_eq!(sim.time().tick, tick, "被拒的 rebuild 一字不改");
        assert_eq!(sim.query_signal(6), &q);
        assert_eq!(
            sim.query_waveform(6).changes.len(),
            2,
            "历史也没被清空：调用方留着旧网表继续跑"
        );
    }
}
