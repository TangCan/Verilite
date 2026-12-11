# verilite-sim 详解

<cite>
**本文引用的文件 **
- [lib.rs](file://verilite-sim/src/lib.rs)
- [Cargo.toml](file://verilite-sim/Cargo.toml)
- [simulator.rs](file://verilite-sim/src/simulator.rs)
- [scheduler.rs](file://verilite-sim/src/scheduler.rs)
- [prim.rs](file://verilite-sim/src/prim.rs)
- [time.rs](file://verilite-sim/src/time.rs)
- [config.rs](file://verilite-sim/src/config.rs)
- [outcome.rs](file://verilite-sim/src/outcome.rs)
- [error.rs](file://verilite-sim/src/error.rs)
</cite>

## 目录
1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能考虑](#性能考虑)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)
10. [附录：公共 API 与典型用法](#附录：公共-api-与典型用法)

## 简介

`verilite-sim` 是 Verilite 的**无图形界面四态事件驱动仿真内核**。它不渲染、不采集用户点击；其唯一职责是把 `FlatNetlist` 按 Verilog 语义推进到下一个可确定状态，并输出仿真事件与诊断信息。

核心调度模型分为两个时间尺度：

| 概念 | 含义 | 推进方式 |
|---|---|---|
| `tick` | 绝对仿真时间刻度 | 由主时钟周期或事件窗口的边界决定 |
| `delta` | 同一 `tick` 内组合逻辑的迭代层 | 从 `step_delta` 消费到空，再重置为 0 |

`Simulator::step_cycle` 负责推进完整主时钟周期（P0 下为一个主周期对应 2 个 tick）；它内部可能多次消费该窗口内的全部 delta 层。`step_event` 每次只取一个事件，`step_delta` 则清空当前 tick 内剩余的组合变化。组合原语在 net 值改变时被重新求值；DFF 只在时钟沿或异步复位有效时更新。

bridge 侧通常使用 `step_cycle`，并在每步后读取信号波形；桥接层的循环上限默认约 1,000,000 圈，以避免应用层长时间阻塞内核。

## 项目结构

`verilite-sim` 采用单 crate、模块化组织方式：每个职责放在独立模块中，顶层通过 `pub mod` + `pub use` 暴露稳定接口。

```mermaid
graph TB
    A["lib.rs<br/>模块注册与公共类型出口"] --> B["simulator.rs<br/>仿真器与步进入口"]
    A --> C["scheduler.rs<br/>桶式事件调度器"]
    A --> D["prim.rs<br/>P0/P1 原语求值"]
    A --> E["time.rs<br/>时间游标与波形切片"]
    A --> F["config.rs<br/>SimConfig / 采样容量"]
    A --> G["outcome.rs<br/>StepOutcome"]
    A --> H["error.rs<br/>初始化、步进与激励错误"]

    B --> C
    B --> D
    B --> E
    B --> F
    B --> G
    B --> H
```

**图表来源 **
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)
- [simulator.rs:1-60](file://verilite-sim/src/simulator.rs#L1-L60)
- [scheduler.rs:1-40](file://verilite-sim/src/scheduler.rs#L1-L40)
- [prim.rs:1-35](file://verilite-sim/src/prim.rs#L1-L35)
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)
- [config.rs:1-18](file://verilite-sim/src/config.rs#L1-L18)
- [outcome.rs:1-18](file://verilite-sim/src/outcome.rs#L1-L18)
- [error.rs:1-15](file://verilite-sim/src/error.rs#L1-L15)

### 关键模块职责

| 模块 | 主要职责 | 对外暴露的关键项 |
|---|---|---|
| `simulator` | 网表装配、时序计划、步进循环、波形历史记录 | `Simulator`、`StimulusVectorStatus` |
| `scheduler` | 按 `tick` 分桶、按 delta 与优先级弹出事件 | `Scheduler`、`BucketEvent` |
| `prim` | 无状态原语与触发器边沿更新 | `evaluate`、`dff_init`、`dff_next` |
| `time` | 时间游标与 `WaveSlice` 切片视图 | `TimeCursor`、`WaveSlice` |
| `config` | delta 上限与波形历史容量 | `SimConfig` |
| `outcome` | 单步结果容器 | `StepOutcome` |
| `error` | 初始化、步进、重建、激励向量错误 | `SimInitError`、`StepError`、`RebuildError`、`StimulusVectorError` |

**章节来源 **
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)

## 核心组件

### 仿真器 `Simulator`

`Simulator` 是内核的中心对象。它同时持有：

- `netlist`：只读设计描述；
- `values`：各 net 当前生效值，未驱动的起点为 Z；
- `src`：节点求值结果；
- `history`：`(tick, value)` 变化历史，用于 `query_waveform`；
- `clocks`：运行中的时钟计划，含主时钟优先排序；
- `scheduler`：事件投递与弹出终端；
- `pending`：需等主时钟上升沿落地的 Input；
- `brams`：BRAM 内容。

构造函数完成布局构建、激励播种、时钟首沿排产，然后调用 `bootstrap(0)` 把 net 解析与节点求值推到不动点。`bootstrap` 只写入历史，**不发出事件**，因为这些值是仿真的起点而不是跳变。

步进入口主要有三个：

| 方法 | 语义 | 适用场景 |
|---|---|---|
| `step_event` | 弹出一个事件并执行 | 外部完全控制节拍 |
| `step_delta` | 清空当前 tick 内剩余 delta | GUI 回放、调试、步进面板 |
| `step_cycle` | 推进一个主时钟周期 | bridge 主循环 |

`step_cycle` 若主时钟已停止或不存在，返回 `StepError::NoPrimaryClock`。这保证 P0 仿真仍由事件推进，而不是因空转而误报“周期”。

**章节来源 **
- [simulator.rs:60-135](file://verilite-sim/src/simulator.rs#L60-L135)
- [simulator.rs:201-360](file://verilite-sim/src/simulator.rs#L201-L360)
- [simulator.rs:910-1030](file://verilite-sim/src/simulator.rs#L910-L1030)

### 调度器 `Scheduler`

调度器用 `BTreeMap<u64, Bucket>` 保存事件，键是 tick。同一个 tick 内有两个堆：

| 队列 | 作用 |
|---|---|
| `signals` | 组合信号变化，按 delta 升序 |
| `anchors` | 时钟沿、激励写入、复位翻转等 tick 级锚点 |

弹出时遵循以下规则：

1. 更早的 tick 优先；
2. 同 tick 内 anchor 优先于普通信号变化；
3. anchor 内部由 `priority` 和 `rank` 定序；
4. anchor 相同时先稳定序列号，使同一批量激励的插入顺序可复现。

`pop_signal_until(limit)` 专门供 `step_delta` 使用，它只取出当前 tick 内的组合变化，不消费时钟沿或更晚的 tick 事件。这样 `step_delta` 可以反复调用，直到组合收敛。

**章节来源 **
- [scheduler.rs:1-60](file://verilite-sim/src/scheduler.rs#L1-L60)
- [scheduler.rs:200-275](file://verilite-sim/src/scheduler.rs#L200-L275)

### 原语求值 `prim`

`prim::evaluate` 把 `NodeKind` 与端口值转换为 `Outcome`：

| 返回值 | 含义 |
|---|---|
| `Value(value)` | 已求出的 LogicVec，位宽等于调用方传入目标宽度 |
| `NotEvaluable` | 源节点、Output 等不由组合器计算 |
| `Undelivered` | Submodule 或 SignExtend Resize 等尚未实现的原语 |

四态语义要点：

- P0 门 `And` / `Or` / `Xor` / `Not` / `LogicNot` 与 Z 一起走四态真值表，Z 被视作与 X 等价的未知输入；
- `Add`、`Sub`、`Mul` 先把操作数对齐到目标位宽；任一操作数含 X 或 Z 时整结果取 X；
- 算术运算采用行波进位/借位，溢出结果截断为目标位宽；
- `Shl` / `Shr` 的移位量若含未知数会整体返回 X；移满位宽时数据全部移出，输出全 0；
- 比较运算以两输入的最大位宽对齐，任一操作数含未知即返回 `1'bx`；
- `Mux` 选择位为 X/Z 时，若两路数据相同则输出该值，否则输出 X；
- `Slice`、`Concat`、`Resize.ZeroExtend` / `Truncate`、`Lut` 按端口形状解析参数，畸形参数统一返回 X。

DFF 的状态更新不在 `evaluate` 中，而是由 `dff_init` 提供上电初值、`dff_next` 处理复位与时钟沿。异步复位有效电平到达时立即改写 `q`；同步复位与时钟沿仅在沿判据成立且启用信号有效时采样 `d`。

**章节来源 **
- [prim.rs:1-35](file://verilite-sim/src/prim.rs#L1-L35)
- [prim.rs:200-310](file://verilite-sim/src/prim.rs#L200-L310)
- [prim.rs:310-460](file://verilite-sim/src/prim.rs#L310-L460)
- [prim.rs:460-515](file://verilite-sim/src/prim.rs#L460-L515)

### 时间与波形切片 `time`

`TimeCursor` 提供稳定可读的时间快照：

| 字段 | 含义 |
|---|---|
| `tick` | 绝对仿真时刻 |
| `cycle` | 主时钟周期编号，无主时钟时为 `None` |
| `phase` | 当前时钟相位 |
| `delta` | 当前 tick 内已消费的 delta 层 |

`WaveSlice` 是只读视图：

| 字段 | 含义 |
|---|---|
| `changes` | 该信号 `(tick, LogicVec)` 变化列表切片 |

它本身不含生命周期管理，由 `Simulator::query_waveform` 借用历史的连续片段。调用前内核会把可变历史转为连续存储，避免跨引用悬垂。

**章节来源 **
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)

### 配置、结果与错误

`SimConfig` 只有两项可调参数：

| 字段 | 默认值 | 作用 |
|---|---:|---|
| `delta_limit` | 1000 | 单步内 delta 层上限 |
| `history_capacity` | 10000 | 每信号的 `(tick, value)` 历史容量 |

`StepOutcome` 携带一次步进的 `SimEvent` 与 `Diagnostic` 副本；累积队列由 `drain_diagnostics` 与 `drain_events` 取走，应用侧不应重复压入同一份诊断。

`StepError` 包含：

| 变体 | 触发条件 |
|---|---|
| `NoPrimaryClock` | 调用 `step_cycle` 但无运行中的主时钟 |
| `DeltaLimitExceeded { tick }` | 达到 `delta_limit`，本次请求整体拒绝 |
| `RunCyclesLimitExceeded { requested, max }` | bridge 层运行步数超过上限 |

此外还有 `SimInitError`、`RebuildError`、`StimulusVectorError`，分别覆盖建网、换网与激励向量校验错误。

**章节来源 **
- [config.rs:1-18](file://verilite-sim/src/config.rs#L1-L18)
- [outcome.rs:1-18](file://verilite-sim/src/outcome.rs#L1-L18)
- [error.rs:1-43](file://verilite-sim/src/error.rs#L1-L43)

## 架构总览

下图展示了 bridge 调用内核的一次周期步进流程，以及事件在各组件间的流转。

```mermaid
sequenceDiagram
    participant Bridge as "Bridge 主循环"
    participant Sim as "Simulator"
    participant Sched as "Scheduler"
    participant Prim as "prims::evaluate"
    participant Hist as "History / WaveSlice"

    Bridge->>Sim: step_cycle()
    Sim->>Sim: advance_ticks(主时钟周期)
    Sim->>Sched: pop_until(horizon)
    Sched-->>Sim: (tick, BucketEvent)
    Sim->>Sim: run_event(tick, event)
    Sim->>Prim: evaluate(kind, params, ins, width)
    Prim-->>Sim: Value / NotEvaluable / Undelivered
    Sim->>Hist: record_history(signal, value)
    Sim-->>Bridge: StepOutcome
    Bridge->>Sim: query_waveform(id)
    Sim-->>Bridge: WaveSlice{ changes }
```

**图表来源 **
- [simulator.rs:928-990](file://verilite-sim/src/simulator.rs#L928-L990)
- [simulator.rs:1010-1025](file://verilite-sim/src/simulator.rs#L1010-L1025)
- [scheduler.rs:240-275](file://verilite-sim/src/scheduler.rs#L240-L275)
- [prim.rs:380-455](file://verilite-sim/src/prim.rs#L380-L455)
- [time.rs:20-29](file://verilite-sim/src/time.rs#L20-L29)

## 详细组件分析

### cycle 与 delta 调度机制

P0 主时钟 `period_cycles = 1`，因此半周期等于 1 个 tick，一个主周期等于 2 个 tick。所有运行中的 Clock 在 tick 0 同相上升；同一 tick 的沿按主时钟在前、其余按实例路径排定。

```mermaid
flowchart TD
    Start["step_cycle 进入"] --> Check["检查运行中的主时钟计划"]
    Check --> Has{"存在主时钟？"}
    Has -->|否| Err["返回 NoPrimaryClock"]
    Has -->|是| Advance["advance_ticks(主周期)"]
    Advance --> Materialize["materialize_edges(limit)"]
    Materialize --> Pop{"还能弹出事件？"}
    Pop -->|是| Run["run_event(tick, event)"]
    Run --> Record["记录 history 并发出事件"]
    Record --> Pop
    Pop -->|否| Finish["提交 tick、reset delta 为 0"]
    Finish --> Return["返回 StepOutcome"]
```

**图表来源 **
- [simulator.rs:928-990](file://verilite-sim/src/simulator.rs#L928-L990)
- [simulator.rs:1030-1050](file://verilite-sim/src/simulator.rs#L1030-L1050)
- [scheduler.rs:260-275](file://verilite-sim/src/scheduler.rs#L260-L275)

delta 层的作用是消化同 tick 内的组合传播。`step_delta` 首先具象化当前 tick 之前已登记的时钟沿，然后不断调用 `pop_until(tick)`。一旦没有不超过当前 tick 的事件就退出循环，并把 `delta` 重置为 0。

组合求值不会直接修改 `values`；新驱动值先写进 `src`，再由 net 解析写出 `values`。只有真正变化的 net 才会产生 `SignalChange` 事件，形成下一次重算。

**章节来源 **
- [simulator.rs:80-90](file://verilite-sim/src/simulator.rs#L80-L90)
- [simulator.rs:910-926](file://verilite-sim/src/simulator.rs#L910-L926)
- [simulator.rs:1030-1050](file://verilite-sim/src/simulator.rs#L1030-L1050)

### 多驱动与 net 解析

net 的生效值保存在 `values` 中，`resolve_nets` 按信号 ID 升序扫描每个驱动节点，根据需求 §7.5 的多驱动规则合并驱动结果。未被驱动的 net 初始为 Z，组合环中未收敛的部分在初始化期会被记录为 X 并通过诊断告警，步进期的振荡则由 `delta_limit` 收口。

这一设计让 GUI 不必重新遍历整张网表就能得到某个信号的当前值：`query_signal` 直接读取 `values`，找不到时回退到空的 `no_signal`，从而避免面板画错导致 panic。

**章节来源 **
- [simulator.rs:330-395](file://verilite-sim/src/simulator.rs#L330-L395)
- [simulator.rs:710-730](file://verilite-sim/src/simulator.rs#L710-L730)

### BRAM 与激励

BRAM 由 `BramState` 维护深度、宽度与字表。`id_store` 使用“稠密数组 + 稀疏哈希”的两级缓存，按最大索引与密钥数量阈值自动选择布局，适合 Netlist 中 `u32` ID 多数集中在小范围内的实际情况。

运行时激励有两种入口：

| 入口 | 排入位置 | 说明 |
|---|---|---|
| `schedule_stimulus` | `tick + 1` | 面板写的单个激励，经正常 Input/Clock/Reset 规则落地 |
| `load_stimulus_vector` | 按向量相对 tick 批量排产 | 支持原子替换、去重、无效目标校验、序列取消 |

向量加载时会校验目标实例路径必须是 `Input`，位宽必须匹配，且不允许同 tick 对同一路径重复写入。

**章节来源 **
- [simulator.rs:120-180](file://verilite-sim/src/simulator.rs#L120-L180)
- [simulator.rs:760-900](file://verilite-sim/src/simulator.rs#L760-L900)

### 原语四态语义分类

| 原语类别 | 代表 | 四态行为 |
|---|---|---|
| P0 逻辑 | `And` / `Or` / `Xor` / `Not` / `LogicNot` | 遵循四态真值表，Z 在门中按 X 处理 |
| P1 算术 | `Add` / `Sub` / `Mul` / `Dsp` | 操作数含未知时结果全 X；溢出不扩展位宽 |
| P1 移位 | `Shl` / `Shr` | 移位量未知返回全 X；超出位宽结果按 0 填充 |
| P1 比较 | `Eq` / `Neq` / `Lt` / `Le` / `Gt` / `Ge` | 任一操作数含未知时比较结果为 `1'bx` |
| 结构拼接 | `Mux` / `Slice` / `Concat` / `Resize` / `Lut` | 越界与未知按 X 兜底 |

对于比较运算，位宽以两输入最大值为准，不是输出端口的 1 bit；这能保留“两输入宽度不一致”的不可判定性。`Compare` 的结果再通过 `flag` 铺成 `width` 位，高位自然填 X。

**章节来源 **
- [prim.rs:200-460](file://verilite-sim/src/prim.rs#L200-L460)

### 触发器与时钟沿

`DffEvent` 区分两种事件：

| 事件 | 何时产生 |
|---|---|
| `Clock { old, new }` | `clk` 所在 net 的值发生变化 |
| `Reset` | Reset 端口 net 发生变化 |

沿判据要求旧值为非目标极性、新值为目标极性；恒 Z 或未连接的 clk 不会产生沿。复位优先于数据：

- 异步复位在有效电平到达时立即更新 `q`；
- 同步复位与沿一样在满足敏感边时才采样，且复位有效时不采集 `d`；
- 使能关闭时保持上一状态。

**章节来源 **
- [prim.rs:460-515](file://verilite-sim/src/prim.rs#L460-L515)
- [simulator.rs:680-720](file://verilite-sim/src/simulator.rs#L680-L720)

### 波形观测与切片

通过 `query_waveform` 取得某信号的 `WaveSlice`，其 `changes` 是从内核历史中借用的连续切片。示例阅读方式如下：

1. 调用 `step_cycle`；
2. 通过 `signal_of_port` 或测试中已知的 `SignalId` 获得信号；
3. 调用 `query_waveform`；
4. 遍历 `changes`，第一个元素通常是 `(0, 初值)`；
5. 每次值不同时追加一条 `(tick, value)`；
6. 如需对比多个信号，可在每次步进后各自取一次切片。

如果某个信号从未进入历史记录，`changes` 会是空切片，而不是报错——这使得波形面板可以在未连线时也安全显示。

```mermaid
flowchart LR
    A["步骤完成后"] --> B["query_waveform(id)"]
    B --> C["history.make_contiguous()"]
    C --> D["从 IdStore 读取 deque"]
    D --> E["as_slices().0"]
    E --> F["WaveSlice.changes"]
    F --> G["按时间顺序显示"]
```

**图表来源 **
- [simulator.rs:740-750](file://verilite-sim/src/simulator.rs#L740-L750)
- [time.rs:20-29](file://verilite-sim/src/time.rs#L20-L29)

**章节来源 **
- [simulator.rs:740-755](file://verilite-sim/src/simulator.rs#L740-L755)
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)

## 依赖关系分析

`verilite-sim` 的 cargo 依赖非常克制，体现“无 GUI”的设计原则：

| 依赖 | 用途 |
|---|---|
| `verilite-core` | `FlatNetlist`、`Logic4`、`LogicVec`、`StimulusVector`、端口方向与诊断等基础类型 |
| `ahash` | 无状态的快速哈希容器，默认特性被关闭 |
| `thiserror` | 错误枚举的显示格式 |

没有 GUI crate 的直接依赖，也没有 tokio、winit、egui、tracing 等外部运行时。GUI 与桥接逻辑放在 `verilite-app`，通过 `Simulator` 公开 API 组合 `step_cycle`、`step_delta`、`query_signal`、`query_waveform`。

```mermaid
graph LR
    App["verilite-app"] --> Sim["verilite-sim"]
    Sim --> Core["verilite-core"]
    Sim --> Ahash["ahash"]
    Sim --> Error["thiserror"]
```

**图表来源 **
- [Cargo.toml:1-11](file://verilite-sim/Cargo.toml#L1-L11)
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)

**章节来源 **
- [Cargo.toml:1-11](file://verilite-sim/Cargo.toml#L1-L11)

## 性能考虑

内核的性能重点在以下几处：

1. **双堆调度**：`Bucket` 用两个 `BinaryHeap` 分离 anchor 与信号变化，避免把两类事件混在一起排序。anchor 总是早于 delta，delta 之间只需按 delta 递增弹出。
2. **`IdStore` 密度检测**：`IdStore::with_keys` 依据最大 ID 与密钥数量比较，决定是否使用稠密数组。这对信号较多的网表可减少哈希分配。
3. **原地复用缓冲区**：`input_scratch`、`load_scratch`、`output_scratch` 在求值与端口聚合间复用，降低逐节点申请成本。
4. **历史切片**：`history` 是 `VecDeque`，通过 `make_contiguous` 与 `as_slices` 提供零拷贝 `WaveSlice` 视图。
5. **`delta_limit` 作为保护**：组合环或异常网表不会无限推进，而是在 `converge` 和 `drain_tick` 附近被拦截。
6. **`warned_seeds` / `warned_multi`**：避免对同一类诊断重复报告，减少重复格式化与输出。

bridge 层默认的约 1,000,000 圈上限是面向应用的限制，不是内核内置常量。内核自身只提供 `delta_limit` 与 `RunCyclesLimitExceeded` 的错误契约。

[本节不提供代码引用，因为属于通用性能指导]

## 故障排查指南

| 现象 | 可能原因 | 建议处理方式 |
|---|---|---|
| `StepError::NoPrimaryClock` | 调用 `step_cycle` 但没有运行中的主时钟 | 改用 `step_event` 或 `step_delta`，或在 bridge 判断 `has_primary_clock()` |
| `DeltaLimitExceeded { tick }` | 当前 tick 内组合链未收敛 | 检查网表是否存在未解决的组合环；查看诊断中未评估的原语类别 |
| `RebuildError::IncompatibleNetlist(...)` | 刷新网表失败 | 换网表前先校验激励目标与原始网表的一致性 |
| `StimulusVectorError::InvalidTarget` | 激励路径不是 Input 或位宽不符 | 在加载向量前先做目标校验 |
| `StimulusVectorError::TickOverflow` | 相对 tick 加基线超过 u64 | 减小基线或拆分为多个向量 |
| `StimulusVectorError::DuplicateEvent` | 同 tick 对同一路径写入两次 | 调整激励顺序或去重 |
| 波形只显示零点 | 信号没有被任何 net 驱动，或 `change` 未记录 | 确认信号已在 `values` 中写入并变化，而非仅停留在 `src` |
| 换网表后部分 DFF 初值为 X | 新网表没有同名实例路径 | 这是预期行为：继承不到旧状态时保留 X，不等于重新上电 |

`run_reset_sequence` 在任一步遇到 delta 超限时会立即返回错误，但已经落地的复位状态仍然保留。暂停仿真由 bridge 层负责，不要自行假定返回错误后整个状态被撤销。

**章节来源 **
- [error.rs:1-43](file://verilite-sim/src/error.rs#L1-L43)
- [simulator.rs:928-1005](file://verilite-sim/src/simulator.rs#L928-L1005)
- [simulator.rs:360-420](file://verilite-sim/src/simulator.rs#L360-L420)

## 结论

`verilite-sim` 以极简的外部依赖实现了完整的四态事件驱动内核。它把调度、原语、时间和结果分成清晰模块：

- `Scheduler` 用 tick 分桶与双堆策略保证 clock anchor、复位、激励与 delta 组合变更的顺序可预测；
- `Simulator` 把主周期、delta 收敛、网表重组、BRAM、激励向量与诊断统一纳入同一事件流；
- `prim` 明确区分 P0 与 P1 语义，并以 X 作为未定义与未知输入的保守值；
- `TimeCursor` 与 `WaveSlice` 提供稳定的时间点与只读波形视图；
- `SimConfig` 与错误类型给出清晰的性能与失效边界。

对于无 GUI 使用者，推荐的标准节奏是：建立 `Simulator` → 循环调用 `step_cycle` → 从 `step_cycle` 返回的 `StepOutcome` 取事件和诊断 → 通过 `query_signal` 与 `query_waveform` 观察结果。若需要逐层调试，则在相同 tick 内插入 `step_delta`，直到 delta 归零后再继续推进主周期。

## 附录：公共 API 与典型用法

### 通过 lib.rs 可见的 API

| 导出项 | 所属模块 | 用途 |
|---|---|---|
| `SimConfig` | `config` | delta 上限与历史容量 |
| `Seed`、`seed` | `eval` | 源节点随机播种种子 |
| `StepOutcome` | `outcome` | 单步步进输出 |
| `BucketEvent`、`Scheduler` | `scheduler` | 事件类型与调度容器 |
| `Simulator`、`StimulusVectorStatus` | `simulator` | 仿真器与向量进度 |
| `TimeCursor`、`WaveSlice` | `time` | 时间状态与波形视图 |
| `SimInitError`、`StepError`、`RebuildError`、`StimulusVectorError` | `error` | 各类错误枚举 |

### 典型 bridge 调用序列

```mermaid
sequenceDiagram
    participant App as "Bridge / App"
    participant Sim as "Simulator"
    participant Sched as "Scheduler"

    App->>Sim: Simulator::new(netlist, config)
    Sim-->>App: Ok(simulator)
    loop 最多约 1,000,000 次
        App->>Sim: step_cycle()
        alt 有可用事件
            Sim->>Sched: pop_earliest()
            Sched-->>Sim: BucketEvent
            Sim->>Sim: run_event 并记录波形
            Sim-->>App: StepOutcome
        else 静止
            Sim-->>App: StepOutcome.empty()
        end
        App->>Sim: has_primary_clock() 或 time()
        App->>Sim: signal_of_port(path, slot)
        App->>Sim: query_waveform(signal_id)
    end
```

### 通过 `WaveSlice` 观测信号片段的步骤

1. 从 `signal_of_port(path, port_slot)` 取得 `SignalId`；
2. 执行若干步 `step_cycle`；
3. 对同一 `SignalId` 多次调用 `query_waveform`；
4. 比较相邻 `(tick, LogicVec)` 是否相等；
5. 当发现变化时，即可绘制该片段在该 tick 的新值。

如果需要定位某个信号是否处于未驱动状态，可以额外检查 `query_signal(id)` 是否返回内核准备的 `no_signal`；但这只是 UI 保护回退值，不应作为业务逻辑分支的主要依据。

**章节来源 **
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)
- [simulator.rs:710-755](file://verilite-sim/src/simulator.rs#L710-L755)
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)