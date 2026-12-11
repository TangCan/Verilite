# 仿真内核 Simulator

<cite>
**本文引用的文件**
- [simulator.rs](file://verilite-sim/src/simulator.rs)
- [scheduler.rs](file://verilite-sim/src/scheduler.rs)
- [prim.rs](file://verilite-sim/src/prim.rs)
- [time.rs](file://verilite-sim/src/time.rs)
- [outcome.rs](file://verilite-sim/src/outcome.rs)
- [error.rs](file://verilite-sim/src/error.rs)
- [lib.rs](file://verilite-sim/src/lib.rs)
- [netlist.rs](file://verilite-core/src/netlist.rs)
- [bridge.rs](file://verilite-app/src/bridge.rs)
</cite>

## 目录
1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [关键组件分析](#关键组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能考虑](#性能考虑)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)

## 简介

`Simulator` 是 Verilite 四态事件驱动仿真的内核。它接收 `verilite_core::FlatNetlist` 作为唯一模型输入，把节点驱动值、信号生效值、时钟计划与事件调度统一维护在一个对象里；外部应用通过 `step_event`、`step_delta`、`step_cycle` 三条步进线推进仿真，并通过只读的事件与诊断副本获取观测结果。

该对象主要承担以下职责：

1. 从 `FlatNetlist` 构建所有 IdStore，按信号宽度选择 dense 或 sparse 存储；
2. 维护组合逻辑求值路径和 DFF 更新路径，并把两者结果写回 src 后重新排入调度器；
3. 维护主时钟与各运行中 Clock 计划的沿序列，保证多时钟同相上升和主时钟上升沿优先提交 Input；
4. 使用同一个 Scheduler 调度 tick、delta 层与各类锚点事件；
5. 记录历史波形、事件和诊断，并把本次步进的只读副本上报给应用侧；
6. 提供 `rebuild` 状态延续、激励向量加载、复位序列执行以及 `WaveSlice` 查询能力。

设计文档 §6.3 和 §7.2 描述的“取一个事件、消费剩余 delta、消费一个周期”的三层抽象，都在这个类型上实现。

## 项目结构

内核位于 `verilite-sim/src`，顶层通过 `lib.rs` 暴露 `Simulator`、`StepOutcome`、`Scheduler`、`TimeCursor`、`WaveSlice`、`SimConfig`、错误类型以及 `seed`。`bridge.rs` 是 GUI 与应用逻辑与内核的唯一通道，负责“运行 N”的准入、分片和 `StepError` 的诊断映射。

```mermaid
graph TB
    App["应用侧 SimHandle"] --> Bridge["bridge.rs"]
    Bridge --> Kernel["Simulator（内核）"]
    Kernel --> Netlist["FlatNetlist"]
    Kernel --> Scheduler["Scheduler"]
    Kernel --> Prim["prim.rs 原语求值"]
    Kernel --> TimeCursor["TimeCursor / WaveSlice"]
    Kernel --> Outcome["StepOutcome"]
    Kernel --> ErrorType["SimInitError / StepError"]
```

**图示来源**
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)
- [bridge.rs:1-50](file://verilite-app/src/bridge.rs#L1-L50)
- [simulator.rs:1-40](file://verilite-sim/src/simulator.rs#L1-L40)
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)

**本节来源**
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)

## 核心组件

### Simulator 字段分组

| 字段组 | 作用 | 数据来源 |
|---|---|---|
| 网表与配置 | `netlist`、`config` | `new` 与 `rebuild` 输入 |
| 时间 | `time` | 初始由 `has_primary_clock` 决定是否设置 `cycle` |
| 时钟 | `clocks` | `Layout::of(netlist)` 中的 `clock_plans` |
| 调度器 | `scheduler` | 三者共用同一实例 |
| 激励 | `stimulus_vector`、`consumed_vector_events`、`next_vector_id` | 运行时向量载入 |
| 生效值 | `values` | net 解析后的有效值，变化才写入并记事件 |
| 驱动值 | `src` | 各原语或 DFF/Bram 的计算结果 |
| 信号宽度 | `signal_widths` | `FlatNetlist.signals.width` |
| 驱动与负载表 | `drivers`、`loads` | `FlatNetlist.drivers`、`FlatNetlist.loads` |
| 端口索引 | `port_nets`、`input_nets`、`output_nets`、`output_widths` | `Layout` |
| 控制信号 | `reset_active_low`、`control_nets` | `FlatNetlist.stimulus` 与端口方向 |
| Input 待生效值 | `pending` | `eval::seed` 的 `AwaitRisingEdge` |
| BRAM | `brams` | 降级期构造，`rebuild` 按路径续存 |
| 路径索引 | `by_path`、`paths` | `instance_paths` |
| 历史记录 | `history` | 随 `apply_signal_change` 追加 |
| 诊断去重 | `warned_seeds`、`warned_multi` | 每轮重建时清空 |
| 观测数据 | `events`、`diagnostics` | 步进期间追加 |

IdStore 内部用 `dense` 和 `sparse` 两张后端保存值：若最大 ID 小于 `keys.len() × 4 + 1024`，就分配连续数组，否则退回哈希表。建表时先收集 keys，再根据 max 决定策略。

**本节来源**
- [simulator.rs:40-200](file://verilite-sim/src/simulator.rs#L40-L200)
- [simulator.rs:201-285](file://verilite-sim/src/simulator.rs#L201-L285)

### 建网表过程

`Simulator::new` 依次完成初始化检查、布局推导、BRAM 状态与激励播种、全部 IdStore 创建、索引填充、初值历史记录，最后调用 `bootstrap(0)`。

1. `init_check(&netlist)` 要求至少存在节点，且同一信号的驱动列表不能包含同一个节点两次。
2. `Layout::of(&netlist)` 产出 `by_path`、`paths`、`clocks`、`port_nets`、`input_nets`、`data_inputs`、`control_nets`、`output_nets`、`output_widths`。
3. `new_brams(&netlist)` 建立 BRAM 槽位。
4. `seeds(&netlist)` 返回 `(src, pending)`：源节点的驱动值与需等待主时钟上升沿的 Input 快照。
5. 为每个 SignalId 建立 `values`、`signal_widths`、`drivers`、`loads`、`history`。
6. `reset_polarities(&netlist)` 得到各 Reset 源的当前极性。
7. `time.cycle` 只在网表含 `primary: true` 的 Clock 时为 `Some(0)`。
8. `bootstrap(0)` 解析净、走到不动点、记录所有信号初值、诊断未求值的输出端，并让每个运行中 Clock 的第一个上升沿挂在 tick 0。

IdStore 的关键判断位于 `IdStore::with_keys`：当键集合为空时直接返回空 dense 和空 sparse；否则比较 `max` 与 `len() × 4 + 1024` 来选择密集或稀疏后端。之后 `from_map` 用同样的 key 集合作为 dense 容量上限，再把键值对逐条插入。

```mermaid
flowchart TD
    Start(["Simulator::new"]) --> Check["init_check"]
    Check --> Layout["Layout::of"]
    Layout --> Brams["new_brams"]
    Layout --> Seeds["seeds"]
    Seeds --> Stores["建立 values / signal_widths / drivers / loads / history"]
    Stores --> Polarity["reset_polarities"]
    Polarity --> Cursor["time.cycle = has_primary_clock ? Some(0) : None"]
    Cursor --> Bootstrap["bootstrap(0)"]
    Bootstrap --> End(["返回 Simulator"])
```

**图示来源**
- [simulator.rs:201-285](file://verilite-sim/src/simulator.rs#L201-L285)
- [netlist.rs:72-84](file://verilite-core/src/netlist.rs#L72-L84)

**本节来源**
- [simulator.rs:201-285](file://verilite-sim/src/simulator.rs#L201-L285)

### 步进线三兄弟

三条方法共享同一个 `scheduler`，区别在于取事件的范围。

| 方法 | 目的 | 时间约束 | 停止条件 |
|---|---|---|---|
| `step_event` | 取出并处理一个最早事件 | 不限制 tick | 调度器为空时返回空 `StepOutcome` |
| `step_delta` | 消费当前 tick 内剩余的 delta 层 | 只取 `≤ time.tick` 的事件 | 没有更多 ≤ tick 的事件后重置 `time.delta` |
| `step_cycle` | 推进一个主时钟周期 | 窗口为 `plan.cycle_ticks()` | 窗口耗尽后仍可能遗留事件供后续帧继续推进 |

`step_event` 先用 `marks()` 记下事件与诊断长度，调用 `pop_next_event()` 取一个事件并 `run_event`，最后只切出本步新增部分。

`step_delta` 重复做 `materialize_edges(time.tick)`，直到 `scheduler.pop_until(tick)` 返回空，然后重置 `time.delta`。

`step_cycle` 先取 `primary_plan().filter(|p| p.running)`。若不存在运行中的主时钟，直接返回 `StepError::NoPrimaryClock`。随后以 `plan.cycle_ticks()` 调 `advance_ticks`，最终也只汇报本次增量。

`pop_next_event` 的窗口下界是调度器已有最早 tick 与下一个时钟沿中的较小值，因此时钟不会超前于已有待办事件产生。`advance_ticks(limit)` 会反复 `materialize_edges(limit)` 并弹出 `≤ limit` 的事件，最后把 `time.tick` 调到 `limit` 并清零 `time.delta`。

```mermaid
sequenceDiagram
    participant App as "应用"
    participant Sim as "Simulator"
    participant Sch as "Scheduler"
    participant Prim as "prim"

    App->>Sim: step_cycle()
    Sim->>Sim: primary_plan().filter(running)
    alt 无运行主时钟
        Sim-->>App: Err(NoPrimaryClock)
    else 有主时钟
        Sim->>Sim: advance_ticks(cycle_ticks())
        loop 窗口内
            Sim->>Sch: pop_until(limit)
            Sch-->>Sim: event
            Sim->>Sim: run_event()
            Sim->>Prim: 组合求值或 dff_next
            Prim-->>Sim: 新驱动值
            Sim->>Sch: push(next_tick, delta + 1)
        end
        Sim-->>App: Ok(outcome)
    end
```

**图示来源**
- [simulator.rs:900-1020](file://verilite-sim/src/simulator.rs#L900-L1020)
- [scheduler.rs:200-260](file://verilite-sim/src/scheduler.rs#L200-L260)

**本节来源**
- [simulator.rs:900-1020](file://verilite-sim/src/simulator.rs#L900-L1020)

### 循环计数与步数上限

`StepError::RunCyclesLimitExceeded` 表示一次“运行 N”请求超过了内核外的允许上限。它的注释明确说明：该变体不在内核里产出，申请入口在 app 的 `SimHandle::run_cycles`。

`bridge.rs` 中的默认上限是 `DEFAULT_RUN_CYCLES_MAX = 1_000_000`。`run_cycles(n)` 的行为如下：

1. 若 `n > run_cycles_max`，直接返回超限错误；不裁剪成上限，也不修改 `pending_remaining`。
2. 若 `n == 0`，清掉既有剩余并返回空结果。
3. 否则用 `n` 覆盖上一次未跑完的剩余步数，然后调用 `advance_run()`。
4. `advance_run()` 每次取 `min(frame_budget, remaining)` 步，再回到循环边界计算新剩余；`None` 时仅返回空结果，不做暂停报错。

这样做的语义是：N 圈准入在应用侧判定，既可以让 GUI 显示准确的 `RunCyclesLimitExceeded`，也能保证已经成功的分片不会被一次被拒绝的新请求打断。

`advance(steps)` 会根据是否检测到主时钟选择 `step_cycle` 或 `step_delta`，合并多次调用的事件和诊断；遇到任一步进错误就把 `pending_remaining` 置为 `None` 立即返回。

```mermaid
flowchart TD
    Entry(["run_cycles(n)"]) --> Compare{"n > run_cycles_max ?"}
    Compare -->|是| LimitErr["返回 RunCyclesLimitExceeded"]
    Compare -->|否| Zero{"n == 0 ?"}
    Zero -->|是| Empty["pending_remaining = None<br/>返回空 StepOutcome"]
    Zero -->|否| Assign["pending_remaining = Some(n)"]
    Assign --> Advance["advance_run()"]
    Advance --> Loop["每帧取 min(frame_budget, remaining)"]
    Loop --> More{"remaining > 0 ?"}
    More -->|是| Loop
    More -->|否| Done(["清理 pending_remaining"])
```

**图示来源**
- [bridge.rs:1-60](file://verilite-app/src/bridge.rs#L1-L60)
- [bridge.rs:130-220](file://verilite-app/src/bridge.rs#L130-L220)
- [bridge.rs:240-290](file://verilite-app/src/bridge.rs#L240-L290)
- [error.rs:20-30](file://verilite-sim/src/error.rs#L20-L30)

**本节来源**
- [bridge.rs:130-290](file://verilite-app/src/bridge.rs#L130-L290)
- [error.rs:18-32](file://verilite-sim/src/error.rs#L18-L32)

### 组合逻辑求值与 DFF 更新两条路径

**路径一：组合原语重算。**  
当某 net 生效值发生变化时，`propagate_downstream` 遍历该 net 上的负载端点。普通输出原语由 `prim::evaluate` 读取端口值并求出新 `LogicVec`，再进入 `evaluate_node` 的流程。`evaluate_node` 对非 DFF、非 Bram 的节点取 data inputs 的 `(index, width)` 列表，逐个调用 `port_value` 取得对应端口的生效值，然后交给 `prim::evaluate(kind, params, &ins, width)`。

只有 `Outcome::Value(value)` 才会进入后续比较与写入；`NotEvaluable` 与 `Undelivered` 均返回假，表示不覆盖已有驱动值，也不触发下游传播。

**路径二：DFF 更新。**  
DFF 不在组合收敛时改写 `q`，而是在 `propagate_downstream` 分支走 `dff_state_after(load.node, load.port, signal, old)`。该方法判断这条端口是否构成敏感边：`clk` 的跳变必须匹配 `posedge`/`negedge`，并且 `rst` 必须不在有效电平。若不匹配，返回值 `None`，DFF 保持旧 `src`。若匹配，则调用 `prim::dff_next(params, event, current_q, is_posedge, rst_asserted, width)` 得到目标值；若新值与 `src[load.node]` 相同则跳过，否则写入 `src`。

异步复位也走 DFF 路径：`drive_source(node, init, SignalChange)` 直接写入驱动值并进入 `propagate_downstream`，此时 `is_reset_asserted` 为真，`prim::dff_next` 可把复位值落进 `q`。

**结果排回同 tick。**  
无论是哪条路径，一旦 `src` 改变，都通过 `drive_source` 写入并再次 `propagate_downstream(signal, &old, new_delta)`。负载处理中会按 `delta + 1` 把新的 net 变化推入当前 tick 桶。这保证了组合传播始终保持在同一个 delta 层，而 DFF 产生的新值在下一个 delta 才被其他逻辑看到。

```mermaid
flowchart TD
    Change["net 生效值变化"] --> Loads["遍历负载端口"]
    Loads --> IsNode{"node 有输出宽度？"}
    IsNode -->|否| Skip["跳过"]
    IsNode -->|是| Kind{"NodeKind"}
    Kind -->|普通原语| ReadInput["port_value 读端口值"]
    ReadInput --> Evaluate["prim::evaluate"]
    Evaluate --> HasValue{"Outcome::Value ?"}
    HasValue -->|否| EvalSkip["保留现有 src"]
    HasValue -->|是| CompareSrc["与现有 src 比较"]
    CompareSrc --> Changed{"变化？"}
    Changed -->|是| WriteSrc["写入 src"]
    Changed -->|否| Skip
    WriteSrc --> Propagate["propagate_downstream"]
    Kind -->|Dff| NextState["dff_state_after"]
    NextState --> ValidEdge{"敏感沿且 rst 无效？"}
    ValidEdge -->|否| KeepOld["保持 q"]
    ValidEdge -->|是| DffNext["prim::dff_next"]
    DffNext --> CompareSrc
    Propagate --> Bucket["按 delta + 1 排回当前 tick 桶"]
```

**图示来源**
- [simulator.rs:1060-1200](file://verilite-sim/src/simulator.rs#L1060-L1200)
- [simulator.rs:1280-1380](file://verilite-sim/src/simulator.rs#L1280-L1380)
- [prim.rs:1-100](file://verilite-sim/src/prim.rs#L1-L100)

**本节来源**
- [simulator.rs:1060-1380](file://verilite-sim/src/simulator.rs#L1060-L1380)
- [prim.rs:1-100](file://verilite-sim/src/prim.rs#L1-L100)

### 主时钟与激励时序

#### ClockPlan

`ClockPlan` 保存一条时钟激励的计划：

| 字段 | 含义 |
|---|---|
| `path` | 激励登记的实例路径 |
| `node` | 若路径找不到网表节点则为 `None`，沿仍会推进但不驱动 net |
| `half_ticks` | 半周期 tick 数，等于 `period_cycles` |
| `running` | 是否处于运行状态 |
| `primary` | 是否为主时钟 |
| `next` | 下一条待排产沿，运行结束或未激活时为 `None` |
| `generation` | 运行时激励更新后的代际号 |

`cycle_ticks()` 返回 `half_ticks × 2`。`reschedule(first_edge)` 在 `running` 时为 `Some((first_edge, Rising))`，否则为 `None`。

#### 同相与主时钟优先

`materialize_edges(up_to)` 按 `self.clocks` 顺序扫描，先把 `≤ up_to` 的沿落成 `BucketEvent::ClockEdge`，并把 `next` 推到 `tick + half_ticks`。因为 `Layout::of` 中 `clocks` 先于其它路径建立，且主时钟排在第一个，所以同一 tick 中主时钟上升沿最先入桶。

`BucketEvent::rank` 给出锚点次序：

- 复位释放及释放方向的 Reset 激励为最高编号；
- 主时钟上升沿为次高；
- 其余时钟沿；
- 组合变化更低；
- 信号变化优先级最低。

`priority()` 使带 `before_anchors: true` 且携带 `sequence_id` 的激励写入拥有更高优先级。因此激励写入先于同 tick 的所有时钟锚点，而主时钟上升沿又先于其它锚点，从而满足“主时钟上升沿优先提交排队 Input”的需求。

#### 激励作废

`BucketEvent::ClockEdge.generation` 在入桶时被写入。若运行时更换激励导致 `plan.generation` 递增，则桶中残留的旧沿仍可被调度，但会在被消费前被上层按 generation 校验作废；已消费的激励则在 `consumed_vector_events` 中以 `(tick, path)` 标记，防止同一向量的相对 tick 重复命中。

#### 运行时激励

`StimulusApply` 进入 `run_event` 后被转交 `apply_stimulus`，其中带 `sequence_id` 的事件会加入 `consumed_vector_events`。对于向量写入，`BucketEvent.priority()` 与 `before_anchors` 一起决定它是否早于同 tick 的时钟沿。

**本节来源**
- [simulator.rs:30-90](file://verilite-sim/src/simulator.rs#L30-L90)
- [simulator.rs:990-1060](file://verilite-sim/src/simulator.rs#L990-L1060)
- [scheduler.rs:1-90](file://verilite-sim/src/scheduler.rs#L1-L90)

### 诊断与事件上报

`Simulator` 内部维护两个可变队列：

- `events: Vec<SimEvent>`
- `diagnostics: Vec<Diagnostic>`

`StepOutcome` 不是引用这两个字段，而是拷贝本次步进新增的内容：

```rust
fn outcome_since(&mut self, starts: (usize, usize)) -> StepOutcome {
    StepOutcome {
        events: self.events[starts.0..].to_vec(),
        diagnostics: self.diagnostics[starts.1..].to_vec(),
    }
}
```

`marks()` 在步进开始处保存 `(events.len(), diagnostics.len())`。每条步进线都以 `marks()` 作为起点：

- `step_event` 取一个事件；
- `step_delta` 消费当前 tick 内所有事件；
- `step_cycle` 消费整个主时钟周期；
- `run_reset_sequence` 走完复位五步序列；
- `advance` 在一次应用请求中合并多次步进的结果。

累积队列则通过 `drain_events` 和 `drain_diagnostics` 由应用侧拉走，避免 UI 重复 push `StepOutcome` 的同一段数据。`warned_multi` 与 `warned_seeds` 用于去重：`warn_nonconvergence`、`warn_unevaluated`、`warn_multi_driver` 都用 `AHashSet` 阻止同一 tick 或同一问题被反复输出。`warned_seeds` 与 `warned_multi` 在 `rebuild` 时清空，因为 ID 在降级后已重新编号。

**本节来源**
- [simulator.rs:730-760](file://verilite-sim/src/simulator.rs#L730-L760)
- [simulator.rs:1460-1515](file://verilite-sim/src/simulator.rs#L1460-L1515)
- [outcome.rs:1-18](file://verilite-sim/src/outcome.rs#L1-L18)

## 架构总览

下面的图展示典型调用链如何从应用层进入内核，再落到调度器和原语。

```mermaid
classDiagram
    class Simulator {
        +new(netlist, config) Result
        +rebuild(netlist) Result
        +step_event() Result
        +step_delta() Result
        +step_cycle() Result
        +run_reset_sequence() Result
        -bootstrap(first_edge) void
        -run_event(tick, event) Result
        -propagate_downstream(signal, old, delta) void
        -evaluate_node(node) bool
        -outcome_since(starts) StepOutcome
        +query_waveform(id) WaveSlice
    }

    class Scheduler {
        +push(tick, event) void
        +pop_earliest() Option
        +pop_until(limit) Option
        +pop_signal_until(limit) Option
    }

    class Primitive {
        +evaluate(kind, params, ins, width) Outcome
        +dff_init(params, width) Option
        +dff_next(params, event, q, pos, rst, width) Option
    }

    class StepOutcome {
        +events Vec
        +diagnostics Vec
    }

    class FlatNetlist {
        +nodes HashMap
        +signals HashMap
        +drivers HashMap
        +loads HashMap
        +stimulus HashMap
    }

    Simulator --> Scheduler : "共享调度桶"
    Simulator --> Primitive : "组合与原语"
    Simulator --> FlatNetlist : "唯一模型输入"
    Simulator --> StepOutcome : "产出只读副本"
```

**图示来源**
- [simulator.rs:201-300](file://verilite-sim/src/simulator.rs#L201-L300)
- [simulator.rs:900-1020](file://verilite-sim/src/simulator.rs#L900-L1020)
- [scheduler.rs:200-260](file://verilite-sim/src/scheduler.rs#L200-L260)
- [prim.rs:1-60](file://verilite-sim/src/prim.rs#L1-L60)
- [outcome.rs:1-18](file://verilite-sim/src/outcome.rs#L1-L18)
- [netlist.rs:40-84](file://verilite-core/src/netlist.rs#L40-L84)

## 关键组件分析

### 从零构造 Simulator 的典型流程

典型应用侧用法并不直接构造 `Simulator`，而是通过 `SimHandle`：

1. `EditorHandle::apply()` 把 `Project` 降级为 `FlatNetlist`；
2. `SimHandle::with_defaults(netlist)` 以 `SimConfig::default()`、`DEFAULT_RUN_CYCLES_MAX`、`DEFAULT_FRAME_BUDGET` 构造句柄；
3. 若有 UI 自定义参数，则调用 `SimHandle::new(netlist, sim_config, run_cycles_max, frame_budget)`；
4. 通过 `query_signal(id)` 或直接 `query_waveform(id)` 读取信号；
5. 通过 `run_cycles(n)` 申请 N 圈；
6. 通过 `take_events()` 与 `take_diagnostics()` 拉出只读事件与诊断。

如果绕过应用层直接操作内核，最小必要步骤是：

- 获得 `FlatNetlist`；
- 准备合法 `SimConfig`；
- `Simulator::new(netlist, config)`；
- 使用 `step_event()` 直到返回空 outcome；
- 需要完整周期时改调 `step_cycle()`；
- 通过 `TimeCursor`、`WaveSlice`、`drain_events` 获取轨迹。

```mermaid
sequenceDiagram
    participant App as "应用 / test"
    participant Handle as "SimHandle"
    participant Sim as "Simulator"
    participant Sch as "Scheduler"
    participant Out as "StepOutcome"

    App->>Handle: with_defaults(netlist)
    Handle->>Sim: new(netlist, default_config)
    Sim->>Sch: new()
    Sim->>Sim: bootstrap(0)
    Sim-->>Handle: Ok(Simulator)
    App->>Handle: run_cycles(n)
    Handle->>Handle: 比较 n 与 run_cycles_max
    Handle->>Sim: step_cycle() 或 step_delta()
    Sim->>Sch: pop_until(limit)
    Sch-->>Sim: event
    Sim->>Sim: run_event / propagate / evaluate
    Sim->>Out: outcome_since(starts)
    Out-->>App: events / diagnostics
```

**图示来源**
- [bridge.rs:130-220](file://verilite-app/src/bridge.rs#L130-L220)
- [simulator.rs:201-285](file://verilite-sim/src/simulator.rs#L201-L285)
- [simulator.rs:900-960](file://verilite-sim/src/simulator.rs#L900-L960)

### 为什么运行 N 圈的准入判定放在应用侧

核心原因有三点：

1. **界面可读性。** `run_cycles` 的注释说明：把超限请求裁剪成上限会导致 GUI 显示的“运行 N”与实际推进步数不一致。因此超限必须原样上报，而不是静默降级。
2. **分片不受拒单干扰。** `run_cycles_max` 判定只看本次 `n`，不改变已有的 `pending_remaining`。若已在跑的分片被中途请求打断，UI 会出现运行态与剩余步数不一致的问题。
3. **步进选择本身是应用契约。** `lib.rs` 明确写出：`run_cycles` 不在内核接口里，由 app 的 `SimHandle` 组合 `step_cycle` 和 `step_delta` 实现。步进单位是“步”，即一次 `step_*` 调用；有主时钟一步等于一个周期，没有主时钟一步等于一个 delta。这个语义在 bridge 层解释清楚后，应用才能正确翻译图形界面的按钮行为。

内核自身仍然承担 `StepError::DeltaLimitExceeded`，因为它描述的是“当前 tick 内组合传播层数超过安全预算”，属于仿真稳定性保护。而 `RunCyclesLimitExceeded` 是业务准入错误，不参与内核的确定性语义。

**本节来源**
- [bridge.rs:1-60](file://verilite-app/src/bridge.rs#L1-L60)
- [bridge.rs:130-220](file://verilite-app/src/bridge.rs#L130-L220)
- [error.rs:18-32](file://verilite-sim/src/error.rs#L18-L32)
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)

## 依赖关系分析

```mermaid
graph LR
    Netlist["verilite-core/netlist.rs<br/>FlatNetlist"] --> Core["verilite-core/logic.rs<br/>LogicVec / Logic4"]
    Core --> Sim["verilite-sim/simulator.rs"]
    Config["config.rs"] --> Sim
    Error["error.rs"] --> Sim
    Primeval["prim.rs"] --> Sim
    Sched["scheduler.rs"] --> Sim
    TimeModule["time.rs"] --> Sim
    Outcome["outcome.rs"] --> Sim
    Bridge["app/bridge.rs"] --> Sim
    Bridge --> Outcome
    Bridge --> Error
```

**图示来源**
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)
- [bridge.rs:1-15](file://verilite-app/src/bridge.rs#L1-L15)
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)

`Simulator` 对外部 crate 的直接依赖集中在：

- `verilite_core` 提供网表、信号、节点、激励、阶段、诊断、事件等基础类型；
- `config.rs` 提供 `delta_limit`、`history_capacity` 等模拟预算；
- `error.rs` 提供 `StepError`、`SimInitError`、`RebuildError`；
- `prim.rs` 提供纯函数式原语求值和 DFF 状态转移；
- `scheduler.rs` 提供 tick 与 delta 分层事件堆；
- `time.rs` 提供 `TimeCursor` 与 `WaveSlice`；
- `outcome.rs` 提供步进结果的只读视图；
- `bridge.rs` 提供应用侧运行 N 的包装。

`IdStore` 是 `Simulator` 的内部优化，不暴露给其他模块；`Layout`、`ClockPlan`、`ControlNets`、`BramState` 等辅助结构体同样仅在 `simulator.rs` 内使用。

## 性能考虑

`IdStore` 的选择条件是最大信号 ID 小于 `keys.len() × 4 + 1024`。这意味着在信号密度较高、ID 分布接近 `[0, n-1]` 的情况下，`values`、`src`、`signal_widths`、`drivers`、`loads`、`history` 都走连续内存访问，适合大规模信号矩阵。

SPARSE 后备路径使用 `ahash::AHashMap`，能够吸收 ID 不连续的情况，代价是增加哈希开销。`get`、`get_mut`、`insert` 都会先查 dense slot，未命中才查 hash 表，因此常见热点仍然在 dense 路径上。

事件调度采用按 tick 分片的 `BTreeMap` 加上每个桶内的两个 `BinaryHeap`。anchor 事件与 signal change 分开存放，`peek` 和 `pop` 能根据 `signals_only` 决定是否跳过锚点。这使 `pop_signal_until` 能够在不移除时钟沿的情况下消费当前 tick 的组合传播。

组合传播的增量传播是 O(loads) 级别：只遍历受影响的 net 上的负载端点，不再全量重算网表。组合不动点迭代在初始化时发生，上限为节点数加一；步进期的振荡则由 `delta_limit` 拦截。

历史波形由 `IdStore<VecDeque<(u64, LogicVec)>>` 承载，容量由 `config.history_capacity` 控制；每次有效变化追加一行，面板查询通过 `WaveSlice` 以共享切片形式返回，避免每帧复制整张波形表。

**本节来源**
- [simulator.rs:40-160](file://verilite-sim/src/simulator.rs#L40-L160)
- [scheduler.rs:1-260](file://verilite-sim/src/scheduler.rs#L1-L260)
- [simulator.rs:1060-1200](file://verilite-sim/src/simulator.rs#L1060-L1200)

## 故障排查指南

| 现象 | 可能原因 | 排查位置 |
|---|---|---|
| 启动即失败，提示没有节点 | `FlatNetlist.nodes` 为空 | `init_check` |
| 启动报错同一信号被同一节点驱动两次 | 网表索引异常 | `SimInitError::DuplicateSignal` |
| 运行 N 报超限 | 应用侧请求 `n > run_cycles_max` | `bridge.rs` 的 `run_cycles` |
| 主时钟缺失 | 无运行中主时钟 | `StepError::NoPrimaryClock` |
| 当前 tick 内组合传播过多 | 组合环或振荡 | `StepError::DeltaLimitExceeded` |
| 波形没有历史 | 变化值为 X 或 Z、或历史容量耗尽 | `apply_signal_change` |
| 换网表后出现大量未求值警告 | 输出端口所在 node 无驱动值 | `warn_unevaluated` |
| 同一 net 反复报冲突 | `warned_multi` 未清空或 ID 重新编号 | `rebuild` 应清空去重集合 |
| 运行中激励未生效 | 旧 generation 的 ClockEdge 仍未消费 | `ClockPlan.generation` |

`StepError::DeltaLimitExceeded` 的 diagnostic 代码是 `DiagCode::DeltaLimit`，其余步进错误走 `Other`。`bridge.rs` 的 `step_error_diagnostic` 负责把内核错误翻译为面向用户的诊断信息；三类错误都会清空 `pending_remaining` 并终止本次运行。

**本节来源**
- [simulator.rs:260-300](file://verilite-sim/src/simulator.rs#L260-L300)
- [simulator.rs:1460-1515](file://verilite-sim/src/simulator.rs#L1460-L1515)
- [bridge.rs:260-340](file://verilite-app/src/bridge.rs#L260-L340)
- [error.rs:8-32](file://verilite-sim/src/error.rs#L8-L32)

## 结论

`Simulator` 把四态事件驱动的仿真语义收敛到一组清晰的边界：

- 网络拓扑一次性从 `FlatNetlist` 转为 `Layout` 与若干 IdStore；
- 驱动值与生效值严格分离，变化后才写 `values` 并派发负载；
- 组合原语在 net 变化时由 `prim::evaluate` 重算，DFF 只在 clk 沿与有效 async rst 时由 `prim::dff_next` 改写，新值按 `delta + 1` 排回当前 tick；
- 三条步进线只在选择范围和时间窗口上不同，共享同一个 Scheduler；
- 主时钟与运行中 Clock 都由 `ClockPlan` 管理，首沿同相、后续按半周期翻转，主时钟上升沿优先提交排队 Input；
- “运行 N”的准入在应用侧判定，以保证错误可见、分片不被中断，并让 GUI 显示的值与实际推进一致；
- `StepOutcome` 只提供本次步进的只读副本，累计事件和诊断通过 drain 接口由应用集中消费。

这套设计让调试者可以在不关心 tick/delta 细节的情况下推进仿真，也让内核在不修改 `flatnetlist` 的前提下支持编辑期状态延续。