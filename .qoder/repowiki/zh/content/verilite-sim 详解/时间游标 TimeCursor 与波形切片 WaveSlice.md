# 时间游标 TimeCursor 与波形切片 WaveSlice

<cite>
**本文引用的文件**
- [time.rs](file://verilite-sim/src/time.rs)
- [lib.rs](file://verilite-sim/src/lib.rs)
- [config.rs](file://verilite-sim/src/config.rs)
- [outcome.rs](file://verilite-sim/src/outcome.rs)
- [simulator.rs](file://verilite-sim/src/simulator.rs)
- [bridge.rs](file://verilite-app/src/bridge.rs)
- [wave.rs](file://verilite-app/src/ui/wave.rs)
</cite>

## 目录
1. [引言](#引言)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能要点](#性能要点)
8. [故障排查](#故障排查)
9. [结论](#结论)
10. [附录：在区间内采样信号值并画折线图](#附录在区间内采样信号值并画折线图)

## 引言

本文件聚焦 Verilite 仿真内核中与「时间」和「波形观测」直接相关的两条公共类型，以及它们如何从内核一路传到 UI 的波形面板。`TimeCursor` 描述「现在是什么时刻」，`WaveSlice` 描述「某条 net 在历史中发生过哪些 `(tick, value)` 变化」。二者都不负责持有所有权，而是以零拷贝引用对外暴露 `Simulator` 内部数据，从而在高频绘图调用下避免额外分配。

设计目标很明确：UI 每帧都会取波形数据，因此访问路径必须尽可能廉价；但模拟器又需要自行决定何时写入历史、写入多少条，以避免内存随仿真时间无限增长。文档后面的章节会把这一权衡逐层讲清楚。

[本节为概念性说明，不直接分析具体源文件]

## 项目结构

时间与波形相关代码横跨三层：

- **内核层（`verilite-sim`）**：`TimeCursor`、`WaveSlice` 定义在 `time.rs`，被 `lib.rs` 重新导出；`Simulator::query_waveform` 与历史写入逻辑位于 `simulator.rs`；容量等配置位于 `config.rs`；步进结果位于 `outcome.rs`。
- **桥接层（`verilite-app/src/bridge.rs`）**：`SimHandle` 只转发调用，把 `SignalId` 换成 `WaveSlice`。
- **UI 层（`verilite-app/src/ui/wave.rs`）**：波形面板按 net ID 升序遍历迹线，把 `WaveSlice::changes` 转成 `egui_plot` 的阶梯点。

```mermaid
graph TB
    subgraph "内核"
        Sim["Simulator<br/>history: IdStore&lt;VecDeque&gt;"]
        Config["SimConfig<br/>history_capacity"]
        Time["TimeCursor / WaveSlice"]
        Outcome["StepOutcome"]
    end

    subgraph "桥接层"
        Handle["SimHandle<br/>query_waveform / query_signal"]
    end

    subgraph "UI 层"
        Wave["Wave 面板<br/>staircase + egui_plot"]
    end

    Sim --> Time
    Sim --> Outcome
    Sim --> Config
    Handle --> Sim
    Wave --> Handle
    Wave --> Time
```

**图表来源**
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)
- [simulator.rs:100-215](file://verilite-sim/src/simulator.rs#L100-L215)
- [bridge.rs:180-350](file://verilite-app/src/bridge.rs#L180-L350)
- [wave.rs:1-200](file://verilite-app/src/ui/wave.rs#L1-L200)

**章节来源**
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)

## 核心组件

### `TimeCursor`：当前时间的四元描述

`TimeCursor` 有四个公开字段，含义如下：

| 字段 | 类型 | 含义 | 约定 |
| --- | --- | --- | --- |
| `tick` | `u64` | 绝对 tick，是「时间轴」的统一刻度。一次主时钟周期包含若干 tick，同一次 delta 增量内的所有事件共享同一个 `tick` | 递增；初始为 0 |
| `cycle` | `Option<u64>` | 第几个主时钟周期 | 无主时钟时恒为 `None`，这是需求 §4.6.7 的硬性约束 |
| `phase` | `Phase` | `Phase::Rising` 或 `Phase::Falling` | 初始为上升沿 |
| `delta` | `u32` | 同一 tick 内的增量层级 | 同 tick 内单调递增，初始为 0 |

需要注意两点：

1. `cycle` 不是 `sim.time.cycle` 永远可用，它的取值由 `Simulator` 构造阶段根据是否存在主时钟决定是否改写；若图里没有 Clock 原语，则必须保持 `None`。
2. `Default` 返回的是 `tick=0`、`cycle=None`、`phase=Rising`、`delta=0`。这只是一个空状态占位，实际运行时的游标总是通过 `Simulator::time()` 取出。

**章节来源**
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)

### `WaveSlice`：对历史变化的零拷贝引用

`WaveSlice` 结构体只有一个字段：

| 字段 | 类型 | 含义 |
| --- | --- | --- |
| `changes` | `&'a [(u64, LogicVec)]` | 该信号从建网表起至今的所有 `(tick, value)` 变更记录，其中 `value` 是该 tick 生效后的新值 |

关键点在于：

- 它**不拥有任何数据**，生命周期 `'a` 绑定到 `Simulator` 上的历史容器。
- `changes` 是切片而非 `Vec`，也不克隆 `LogicVec`——每次绘图只需一个指针加长度，开销固定且极小。
- 返回值是临时对象，不会延长 `Simulator` 的生命期，也不会阻止模拟推进。

内核不暴露所有权的原因很直接：如果让面板拥有历史记录，就会形成多所有者竞争，同时难以解释「记录应该写到哪一段历史」。把它定义为只读视图后，`Simulator` 可以自由管理容量、清空、换表续跑等全部写语义，UI 只关心“我此刻看到什么”。

**章节来源**
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)

### `SimConfig::history_capacity`：历史长度的上限

| 字段 | 类型 | 默认值 | 作用 |
| --- | --- | --- | --- |
| `delta_limit` | `u32` | 1000 | 单个 delta 周期的迭代上限，超出报 `StepError::DeltaLimitExceeded` |
| `history_capacity` | `usize` | 10000 | 每个信号最多保留的历史条目数 |

`history_capacity` 是控制波形内存占用与可回放跨度之间的调节阀：容量越小，越早的历史越容易被丢；容量越大，长仿真或大量信号的内存压力越高。

**章节来源**
- [config.rs:1-18](file://verilite-sim/src/config.rs#L1-L18)

### `StepOutcome`：步进结果的骨架

`StepOutcome` 只有两个向量：

| 字段 | 类型 | 含义 |
| --- | --- | --- |
| `events` | `Vec<SimEvent>` | 本次步进产生的可见事件 |
| `diagnostics` | `Vec<Diagnostic>` | 本次步进的诊断快照 |

它的设计意图是「本帧副本 + 一次性取走」：文档注释明确指出累积队列由 `Simulator::drain_diagnostics` 取走，应用侧只能 push `take_diagnostics()` 的结果，不能重复 push 本字段内容。这与 `query_signal` / `query_waveform` 这类纯查询接口是分开的两条通道——步进失败走错误码，波形查询永不 panic。

**章节来源**
- [outcome.rs:1-18](file://verilite-sim/src/outcome.rs#L1-L18)

## 架构总览

下面的时序图描述一次完整的数据流：从 UI 请求波形，到内核返回切片，再到面板绘制。

```mermaid
sequenceDiagram
    participant W as "Wave 面板"
    participant H as "SimHandle"
    participant S as "Simulator"
    participant D as "History"
    participant C as "SimConfig"

    W->>H: query_waveform(signal_id)
    H->>S: query_waveform(id)
    S->>D: get_mut(id).make_contiguous()
    Note over D: 保证 VecDeque 底层连续以便 as_slices
    S->>C: config.history_capacity
    S-->>W: WaveSlice { changes }
    W->>W: staircase(changes)
    W->>W: egui_plot 阶梯折线
```

**图表来源**
- [bridge.rs:180-350](file://verilite-app/src/bridge.rs#L180-L350)
- [simulator.rs:739-746](file://verilite-sim/src/simulator.rs#L739-L746)
- [wave.rs:1-200](file://verilite-app/src/ui/wave.rs#L1-L200)

## 详细组件分析

### 历史记录何时写入

历史记录只在「net 的解析值确实发生变化」时追加。对应逻辑集中在 `record_history`：它会先确保该信号的历史槽已存在（不存在则插入空 `VecDeque`），再把 `(self.time.tick, value.clone())` 推到队尾，随后用循环把超出 `config.history_capacity` 的最旧条目从队首弹出。

写入点有两个：

1. **初始化阶段**：`bootstrap` 在求完组合不动点后，遍历按 signal ID 升序排列的 net，把各自初始值写入历史，然后才安排第一个上升沿。这意味着初始化阶段的值是历史的起点，但不会发出 `SimEvent`——注释特别强调这次只写历史、不发事件。
2. **运行时阶段**：当某个 net 的求值结果相比当前生效值发生变化时才写入。这一判断发生在 net 解析流程内部，而不是每步无条件 push。

注意 `record_history` 中的 `value.clone()`：`LogicVec` 可能较长，这里的克隆成本属于「发生真实跳变时的一次性开销」，由 UI 每帧只读取、不复写的消费模型对冲。

**章节来源**
- [simulator.rs:1448-1458](file://verilite-sim/src/simulator.rs#L1448-L1458)
- [simulator.rs:350-420](file://verilite-sim/src/simulator.rs#L350-L420)

### `query_signal` 与未登记信号的约定

`query_signal` 的签名不接受 `Option`，因此不能在找不到信号时返回 `None`。实现方式是：在 `Simulator` 上维护一个 `no_signal: LogicVec` 作为兜底，`values.get(id).unwrap_or(&self.no_signal)` 找不到时返回这个公共的空宽度对象。

这意味着：

- 面板对任意 `SignalId` 都安全，不会因为 UI 元素残留的脏 id 导致整个界面崩溃。
- 返回的是一个宽度为 0 的对象，UI 在画电平区间时可以据此跳过该迹线，而不是出现误对齐。

这一点由测试用例直接断言：`query_signal(999).width == 0` 表示未登记信号不应 panic。

**章节来源**
- [simulator.rs:725-729](file://verilite-sim/src/simulator.rs#L725-L729)
- [simulator.rs:100-215](file://verilite-sim/src/simulator.rs#L100-L215)

### 从 `SimHandle` 到波形面板的链路

`SimHandle` 是 GUI 与内核的唯一通道。它把 `Simulator::query_waveform` 透传给上层，并把 `Simulator::query_signal`、`time()`、`take_events()`、`take_diagnostics()` 等也一并暴露。

UI 侧 `Wave::show` 的取数顺序为：

1. 调用 `driven_nets(handle, ...)` 得到 root 图中已连接 net 的 `(signal, name)` 列表，再按 signal ID 排序；
2. 如果用户设置了焦点迹线但该迹线不在列表中，补一条名为 `"net {id}"` 的虚迹线，以保证高亮可读；
3. 对每条迹线（最多 `MAX_TRACES = 64` 条）调用 `handle.query_waveform(signal)`，把得到的 `changes` 交给 `staircase(...)` 转成 `[f64; 2]` 点列；
4. 把点列放进 `Trace.points`，最后由 `egui_plot::Plot` 绘制。

这里有一个容易误解的细节：`wave.rs` 文档字符串指出，迹线来源于「已应用网表」的 root 已连接 net，命名口径与内核的事件排序一致，因此面板**不再自行重排**。这保证了波形横轴上的相对次序与事件产生次序相同。

另外，面板还实现了两件事：一是按 net ID 升序取前若干条来封顶（NFR-03 B1），二是焦点迹线即使在计数超限时也始终保留。

**章节来源**
- [bridge.rs:180-350](file://verilite-app/src/bridge.rs#L180-L350)
- [wave.rs:1-200](file://verilite-app/src/ui/wave.rs#L1-L200)

### 写入 — 查询 — 绘制的整体流程图

```mermaid
flowchart TD
    Start(["仿真推进"]) --> CheckChange{"net 值是否真变化"}
    CheckChange -->|否| Skip["不写历史"]
    CheckChange -->|是| EnsureSlot["history.contains_key -> insert(VecDeque)"]
    EnsureSlot --> Push["push_back((tick, value.clone()))"]
    Push --> Trim{"len > history_capacity ?"}
    Trim -->|是| PopFront["pop_front() 丢弃最旧"]
    Trim -->|否| Continue["结束"]
    PopFront --> Continue
    Skip --> Continue

    Query(["UI 请求波形"]) --> Contiguous["history.make_contiguous()"]
    Contiguous --> Slice["as_slices().0 -> &[(u64, LogicVec)]"]
    Slice --> Return["返回 WaveSlice"]
    Return --> Steps["staircase 生成阶梯点"]
    Steps --> Plot["egui_plot 绘制折线"]
```

**图表来源**
- [simulator.rs:1448-1458](file://verilite-sim/src/simulator.rs#L1448-L1458)
- [simulator.rs:739-746](file://verilite-sim/src/simulator.rs#L739-L746)
- [wave.rs:1-200](file://verilite-app/src/ui/wave.rs#L1-L200)

## 依赖关系分析

`WaveSlice` 的依赖关系非常浅，但理解它对编译器所有权模型的影响很重要。

```mermaid
classDiagram
    class SimConfig {
        +u32 delta_limit
        +usize history_capacity
    }

    class TimeCursor {
        +u64 tick
        +Option~u64~ cycle
        +Phase phase
        +u32 delta
    }

    class WaveSlice {
        +&'a [(u64, LogicVec)] changes
    }

    class Simulator {
        +SimConfig config
        +TimeCursor time
        +IdStore~VecDeque~ history
        +NoSignal no_signal
        +query_signal(id) LogicVec
        +query_waveform(id) WaveSlice
        +rebuild(netlist) RebuildError
        +record_history(signal, value)
    }

    class SimHandle {
        +Simulator sim
        +query_waveform(id) WaveSlice
        +query_signal(id) LogicVec
        +time() TimeCursor
    }

    class Wave {
        +traces() Trace[]
        +focus_name() str
        +marks() Marks
    }

    Wave --> SimHandle : "获取 WaveSlice"
    SimHandle --> Simulator : "封装转发"
    Simulator --> SimConfig : "读取 capacity"
    Simulator --> TimeCursor : "读取当前时间"
    WaveSlice ..|> Wave : "生命周期由其持有"
```

**图表来源**
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)
- [simulator.rs:100-215](file://verilite-sim/src/simulator.rs#L100-L215)
- [simulator.rs:739-746](file://verilite-sim/src/simulator.rs#L739-L746)
- [bridge.rs:180-350](file://verilite-app/src/bridge.rs#L180-L350)
- [wave.rs:1-200](file://verilite-app/src/ui/wave.rs#L1-L200)

### 关键依赖方向

- `WaveSlice` 反向依赖 `Simulator`，而非相反。因此可以安全地在单次帧内把切片借给 `egui_plot`，无需克隆整条迹线。
- `SimHandle` 只做薄转发，把 `crate::time::WaveSlice` 暴露出去，使 UI 不必直接依赖 `verilite_sim`，满足桥接层设计。
- `Simulator` 同时持有 `config`、`time`、`history` 三个写端，是唯一有权修改这些数据的实体。
- UI 对 `history_capacity` 的感知来自 `SimHandle::config()` 的转发通道（若有需求可在 UI 层调整）。

## 性能要点

### `IdStore` 的 dense/sparse 切换阈值

`IdStore<T>` 内部用两种结构保存同一个映射：

| 策略 | 存储形态 | 查找复杂度 |
| --- | --- | --- |
| dense | `Vec<Option<T>>`，索引即 key | O(1)，直接取索引 |
| sparse | `AHashMap<u32, T>` | 平均 O(1)，哈希开销更高 |

阈值判断放在 `with_keys(keys)` 中：先求出所有 key 的最大值 `max`，若 `max < keys.len().saturating_mul(4).saturating_add(1024)`，就使用 dense 布局，否则退化为 sparse。

这个阈值的直觉是：dense 数组的构建成本与 `max` 成正比，sparse 的成本与 `keys.len()` 成正比。当 key 分布密集、最大值不大时，dense 更快；key 稀疏且范围很大时，`Vec<Option<T>>` 会浪费大量 `None` 插槽，不如哈希表划算。构建完成后 `get`、`get_mut`、`insert`、`contains_key` 都以「先试 dense、回退到 sparse」的方式执行，读写两端共享同一份逻辑。

`Simulator` 用它存 `values`、`signal_widths`、`drivers`、`loads`、`src`，以及最重要的 `history: IdStore<VecDeque<(u64, LogicVec)>>`。由于 `new` 与 `rebuild` 都传入 `netlist.signals.keys()`，阈值在网表规模确定时就固定下来，不会在运行态漂移。

### `AHashMap` 在高频查询下的取舍

除 `IdStore` 之外，`Simulator` 还直接使用多个 `AHashMap`：

| 字段 | 用途 |
| --- | --- |
| `reset_active_low` | 重置源 → 当前有效极性 |
| `brams` | 节点 → 存储器状态 |
| `pending` | Input 待生效值排队区 |
| `by_path` / `paths` | 实例路径 ↔ 节点的双向索引 |
| `port_nets` / `input_nets` / `data_inputs` / `control_nets` | 端口/输入侧索引 |
| `output_nets` / `output_widths` | 输出侧索引 |
| `consumed_vector_events` | 去重激励事件 |

选择 `AHashMap` 的理由是：键的类型多样（`FlatNodeId`、`InstancePath`、`NodeKind`），无法共用整数索引；而 `ahash` 提供稳定的单线程哈希表，适合内核这一非多线程场景。代价是比原生 `HashMap` 略多的哈希计算，但由于这些表的变更频率远低于查频，收益更大。

`history` 之所以不用 `AHashMap`，是因为历史本身就是一个按 `SignalId` 分组、但**内部有序**的序列——`VecDeque` 能高效 `push_back` / `pop_front`，并且 `as_slices()` 能提供跨缓冲区的连续切片，这正是 `QueryWaveform` 需要的。

### 与波形绘制的综合影响

- 每帧 `query_waveform` 调 N 次（N ≈ 迹线数 ≤ 64），每次是两次 `IdStore::get` 加上一次 `VecDeque::as_slices`，不分配堆内存。
- 真正的大对象分配只发生在 `record_history` 推送 `(tick, value.clone())` 时，且仅在信号电平跳变时发生。
- `staircase` 会为每条迹线新建 `[f64; 2]` 点列，这是绘图层不可省略的转换成本，也是面板限制最多 64 条迹线的原因之一。

**章节来源**
- [simulator.rs:100-215](file://verilite-sim/src/simulator.rs#L100-L215)
- [simulator.rs:739-746](file://verilite-sim/src/simulator.rs#L739-L746)
- [config.rs:1-18](file://verilite-sim/src/config.rs#L1-L18)
- [wave.rs:1-200](file://verilite-app/src/ui/wave.rs#L1-L200)

## 故障排查

### 波形数据丢失的典型原因

历史容量不足是最常见的「波形看起来不完整」的原因。排查思路如下：

| 现象 | 可能原因 | 定位方式 |
| --- | --- | --- |
| 向前缩放后发现最早波形缺失 | `history_capacity` 过小，早期事件已被 `pop_front` 丢弃 | 查看 `SimConfig.history_capacity` 的实际值 |
| 某一信号突然有一段空白 | 该信号在该段时间内没有变化，因此原本就没有写入记录 | 对比 `query_signal` 的时间戳，确认是否真的跳变 |
| 「应用修改」之后波形回到起点 | `rebuild` 会重新建网表，历史容器按新信号集合重建 | 这是预期行为，符合需求 §4.6.2 |
| 长时间仿真后波形越来越短 | 历史窗口整体滑动，老事件不断被挤出 | 增大 `history_capacity` 观察变化 |
| 未关注信号消失 | 该信号从未被驱动过，或在刷新时被过滤 | 检查 `driven_nets` 的筛选条件 |

### 排查步骤建议

1. 先用 `sim.time()` 确认 `tick`、`cycle`、`phase`、`delta` 是否与预期一致；特别确认无主时钟模式下 `cycle == None`。
2. 对问题信号调用 `query_waveform`，拿到 `changes` 的长度，并与 `history_capacity` 比较。
3. 观察 `changes` 中相邻项的 `tick`：同一 tick 的多项表示 delta 层内的多次变化；若只有首项，则说明后续没再跳变。
4. 若怀疑容量问题，调大 `history_capacity` 再跑一次，看缺失段是否补齐。
5. 若波形在「应用修改」后断开，确认断点是面板标记还是历史被清空——前者只是视觉分界，后者才是数据分段。

### 未登记信号不会 panic

由于 `query_signal` 返回兜底的空宽度对象，面板若因缓存过期读到旧 `SignalId`，只会绘制出宽度为 0 的迹线。排查时应先看返回宽度，而不是直接认为「信号没更新」。同样地，`query_waveform` 对未登记信号返回空切片，不会抛错。

**章节来源**
- [simulator.rs:1448-1458](file://verilite-sim/src/simulator.rs#L1448-L1458)
- [simulator.rs:725-746](file://verilite-sim/src/simulator.rs#L725-L746)
- [simulator.rs:350-420](file://verilite-sim/src/simulator.rs#L350-L420)

## 结论

`TimeCursor` 和 `WaveSlice` 共同构成了 Verilite 时间与波形观测的基础契约：前者以四个无符号字段精确描述位置，后者以零拷贝切面暴露变化序列。二者的边界划分清晰——`Simulator` 独占所有权与写语义，UI 只消费只读视图。

这种设计的核心价值有三：

1. **确定性**：历史仅在真实跳变时写入，并按 signal ID 升序初始化，使仿真与诊断顺序可复现。
2. **安全性**：`query_signal` 与 `query_waveform` 均不 panic，空信号走兜底值，使面板容错。
3. **性能可控**：`IdStore` 在 dense 与 sparse 间自动切换；`WaveSlice::changes` 不分配；面板限制迹线数量，避免把帧预算花在绘制上。

选型代价也很直观：容量是一个显式的开关，必须由使用者根据「想回放的跨度 × 信号宽度 × 信号数量」来决定。容量太小会静默丢弃老数据，容量太大会放大长期仿真的内存峰值。实践中建议以典型工程的信号规模做基准，分别测 1000、10000、100000 三种容量的曲线长度，再按 UI 的可接受滚动长度反推容量。

[本节为总结性内容，不直接分析具体源文件]

## 附录：在区间内采样信号值并画折线图

下面给出完整的操作思路与源码参考位置。为避免直接粘贴实现代码，本节以步骤清单和源码定位替代。

### 操作步骤

1. **准备网表与句柄**  
   通过 `SimHandle::with_defaults(netlist)` 或 `SimHandle::new(netlist, SimConfig::default(), DEFAULT_RUN_CYCLES_MAX, DEFAULT_FRAME_BUDGET)` 取得句柄；若要自定义容量，改用显式 `SimConfig`。

2. **选定信号与区间**  
   从 `SimHandle::signal_of_port(path, slot)` 得到 `SignalId`；若只想看 root 网表，可沿用波形面板的做法，从 `driven_nets` 拿到的 `(signal, name)` 列表里挑目标信号。区间由起始 `tick_start` 与终止 `tick_end` 限定。

3. **推进仿真并采集历史**  
   - 若网表含主时钟：调用 `step_cycle` 推进；  
   - 若无主时钟：调用 `step_delta` 推进；  
   - 也可直接调用 `run_cycles(n)`，其内部由 `advance` 按是否有主时钟选线并合并 `StepOutcome`。
   - 每帧结束时调用 `query_waveform(signal_id)` 取得 `WaveSlice`，再从 `changes` 中筛出 `tick ∈ [tick_start, tick_end]` 的记录。

4. **转成折线点列**  
   对筛选出的每项 `(tick, value)`，先按 bit 位展开为一串整数电平，再用「上一个 tick 的值 → 当前 tick 的新值」的方式写出左右两点，即可拼出阶梯形状。

5. **交给绘图库渲染**  
   波形面板的实现方式是把点列放入 `egui_plot::Plot`，坐标轴单位与一次 `step_*` 调用等价。

### 源码参考定位

| 步骤 | 参考位置 |
| --- | --- |
| `TimeCursor` 定义与默认约定 | [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29) |
| `WaveSlice` 定义 | [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29) |
| `query_waveform` 实现 | [simulator.rs:739-746](file://verilite-sim/src/simulator.rs#L739-L746) |
| `query_signal` 与未信号兜底 | [simulator.rs:725-729](file://verilite-sim/src/simulator.rs#L725-L729) |
| 历史写入与容量裁剪 | [simulator.rs:1448-1458](file://verilite-sim/src/simulator.rs#L1448-L1458) |
| 初始化时写入历史 | [simulator.rs:350-420](file://verilite-sim/src/simulator.rs#L350-L420) |
| 容量与默认值 | [config.rs:1-18](file://verilite-sim/src/config.rs#L1-L18) |
| `SimHandle::query_waveform` 转发 | [bridge.rs:180-350](file://verilite-app/src/bridge.rs#L180-L350) |
| 迹线收集、排序与采样入口 | [wave.rs:1-200](file://verilite-app/src/ui/wave.rs#L1-L200) |
| 阶跃点转换与 `egui_plot` | [wave.rs:1-200](file://verilite-app/src/ui/wave.rs#L1-L200) |

### 容量过小的风险与排查摘要

- 风险：超过 `history_capacity` 的历史从队首逐条删除，表现为向左滚动时波形消失。这不是 bug，而是受控的环形缓冲区语义。
- 排查优先级：**先看容量 → 再看信号是否跳变 → 再看是否为「应用修改」造成的数据段重置**。
- 验证方法：把 `history_capacity` 调到远大于观测区间所需的大小，重新拉取 `changes` 长度，即可确认是否由容量截断引起。