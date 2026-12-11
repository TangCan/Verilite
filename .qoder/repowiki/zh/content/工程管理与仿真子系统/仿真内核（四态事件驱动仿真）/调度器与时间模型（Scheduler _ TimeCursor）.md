# 调度器与时间模型（Scheduler / TimeCursor）

<cite>
**本文引用的文件**   
- [scheduler.rs](file://verilite-sim/src/scheduler.rs)
- [time.rs](file://verilite-sim/src/time.rs)
- [simulator.rs](file://verilite-sim/src/simulator.rs)
- [lib.rs](file://verilite-sim/src/lib.rs)
- [core lib.rs](file://verilite-core/src/lib.rs)
</cite>

## 目录

1. [引言](#引言)
2. [项目结构与模块边界](#项目结构与模块边界)
3. [核心数据结构](#核心数据结构)
4. [优先级与排序链](#优先级与排序链)
5. [分桶调度与全局弹出](#分桶调度与全局弹出)
6. [时间游标与波形切片](#时间游标与波形切片)
7. [执行顺序验证与最小示例](#执行顺序验证与最小示例)
8. [依赖关系分析](#依赖关系分析)
9. [性能要点](#性能要点)
10. [故障排查指南](#故障排查指南)
11. [结论](#结论)

## 引言

`verilite-sim` 是事件驱动仿真内核。它把电路求值拆成「事件入队 → 按时间推进 → 逐事件执行」三段：组合逻辑通过 `prim::evaluate` 重算，触发新的 `SignalChange`；寄存器只在时钟沿或复位有效电平被修改。所有这些后续变化不是立即生效，而是带上一个「第几代 delta」重新入队到桶里，从而形成同一 tick 内的组合收敛层。

文档聚焦实现细节中的调度部分：

- `BucketEvent` 四种变体如何表达信号变化、激励写入、时钟边沿和复位翻转；
- `priority()` / `rank()` 三级排序链如何保证输入先于时钟沿、时钟沿先于组合传播、释放晚于全部沿；
- `Scheduler::buckets` 为什么用 `BTreeMap<u64, Bucket>` 而非全局堆；
- `Bucket` 的双 `BinaryHeap` 设计及其对同 tick 事件的稳定有序弹出；
- `TimeCursor` 中 `cycle: Option<u64>` 的语义约束；
- `WaveSlice` 如何用只读生命周期切片避免历史数据拷贝；
- bucket 数量随 tick 增长带来的内存特征、tick 溢出风险，以及同一 delta 多次 `SignalChange` 引发的抖动现象。

## 项目结构与模块边界

`verilite-sim` 把调度器单独放在 `scheduler.rs`，时间游标和波形切片放在 `time.rs`，主循环在 `simulator.rs`，并通过 `lib.rs` 重新导出公共类型。调用方（例如 UI、测试、基准程序）不直接操作 `BTreeMap` 或 `BinaryHeap`，只能通过 `Scheduler::push` / `pop_earliest` / `pop_signal_until` 暴露的最小接口。

```mermaid
graph TB
    Core["verilite_core<br/>实例路径、信号编号、阶段、逻辑向量"] --> SimLib["simulator.rs<br/>状态机与原语求值桥接"]
    Core --> Scheduler["scheduler.rs<br/>事件分桶与排序"]
    Core --> Time["time.rs<br/>时间游标与波形切片"]
    SimLib --> Scheduler
    SimLib --> Time
    SimLib --> Prim["prim.rs<br/>DFF 与时钟计划"]
    Scheduler --> SimLib
    Time --> SimLib
```

**图源**  
- [scheduler.rs:1-20](file://verilite-sim/src/scheduler.rs#L1-L20)
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)
- [simulator.rs:1-27](file://verilite-sim/src/simulator.rs#L1-L27)
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)

### 主要模块职责

| 模块 | 职责 | 对外导出 |
|---|---|---|
| `scheduler.rs` | 事件分类、排序键计算、跨 tick 分桶、同 tick 双堆维护、已作废激励清理 | `BucketEvent`、`Scheduler` |
| `time.rs` | 当前时间坐标、周期计数约束、无主时钟下的时间不变量 | `TimeCursor`、`WaveSlice` |
| `simulator.rs` | 网表装配、时钟计划演进、事件消费、`step_event` / `step_delta` / `step_cycle` 三条步进线 | `Simulator`、`StimulusVectorStatus` |
| `lib.rs` | 将内部模块类型再导出为仿真 API | `Scheduler`、`BucketEvent`、`Simulator`、`TimeCursor`、`WaveSlice`、`StepOutcome` |

**节来源**  
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)
- [scheduler.rs:1-20](file://verilite-sim/src/scheduler.rs#L1-L20)
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)

## 核心数据结构

### `BucketEvent` 四种变体

`BucketEvent` 描述一次待执行的调度项，它既是事件也是锚点：信号变化参与同 tick 内组合收敛，而时钟沿、激励写入、复位翻转会改变时序上下文。

| 变体 | 关键字段 | 语义 |
|---|---|---|
| `SignalChange { delta, signal, new }` | `delta: u32`、`signal: SignalId`、`new: LogicVec` | 某个 net 的新解析结果要在当前 tick 的第 `delta` 代执行并落盘 |
| `StimulusApply { path, value, sequence_id, before_anchors }` | `path: InstancePath`、`value: NodeStimulus`、`sequence_id: Option<u64>`、`before_anchors: bool` | 由外部注入的激励写入；`sequence_id` 允许整条向量被整体作废 |
| `ClockEdge { clock, generation, phase, primary }` | `clock: usize`、`generation: u64`、`phase: Phase`、`primary: bool` | 时钟源在下个半周期应翻转；运行时激励改写时钟后需提高 `generation` 来作废旧条目 |
| `ResetAssert` / `ResetRelease` | 无额外数据 | 表示复位置位或复位释放这两个跨 tick 的锚点 |

`delta` 用于区分同 tick 内的组合求值代际。一个原始输入变化会在 delta 0 触发组合树求值，产生下一代 delta 1 的输出变化；若输出又成为下游输入，则可能继续推到 delta 2。所有非信号变化的事件统一视为 delta 0，因为它们是 tick 级边界，不属于组合传播链路。

`InstancePath` + `sequence_id` 的组合解决了激励事件的可追踪性：`path` 定位具体激励端口，`sequence_id` 标识一条向量写。当上层取消或替换激励时，可以按 `sequence_id` 一次性清掉调度器中尚未执行的全部条目，而不必扫描整个时间轴。

```mermaid
classDiagram
    class BucketEvent {
        <<枚举>>
        SignalChange(delta, signal, new)
        StimulusApply(path, value, sequence_id, before_anchors)
        ClockEdge(clock, generation, phase, primary)
        ResetAssert()
        ResetRelease()
        delta() u32
        priority() u8
        rank() u8
    }

    class QueuedEvent {
        order : tuple
        event : BucketEvent
    }

    class Bucket {
        signals : BinaryHeap
        anchors : BinaryHeap
        next_sequence : u64
        push(event) void
        peek(signals_only) QueuedEvent
        pop(signals_only) BucketEvent
        remove_sequence(sequence_id) void
        sequence_remaining(sequence_id) usize
        is_empty() bool
    }

    class Scheduler {
        buckets : BTreeMap
        push(tick, event) void
        remove_sequence(sequence_id) void
        sequence_remaining(sequence_id) usize
        peek_tick() u64
        pop_earliest() tuple
        pop_until(limit) tuple
        pop_signal_until(limit) tuple
        is_empty() bool
    }

    Bucket --> BucketEvent : "持有"
    Bucket --> QueuedEvent : "比较与弹出"
    Scheduler --> Bucket : "按 tick 索引"
```

**图源**  
- [scheduler.rs:20-95](file://verilite-sim/src/scheduler.rs#L20-L95)
- [scheduler.rs:97-200](file://verilite-sim/src/scheduler.rs#L97-L200)
- [scheduler.rs:201-243](file://verilite-sim/src/scheduler.rs#L201-L243)

### `QueuedEvent.order` 四元组

每个队列项都带一个 `order: (u32, u8, u8, u64)`，从大到小比较并放进最大堆。四个字段依次是：

| 字段 | 含义 | 作用 |
|---|---|---|
| `delta: u32` | 同 tick 内的组合代际 | 先按代际升序弹出，使更早完成收敛的值先落地 |
| `priority: u8` | 激励写入是否早于锚点 | 0 表示携带 `sequence_id` 的向量化写入；1 是普通锚点类事件 |
| `rank: u8` | 同级锚点的精确次序 | 保证复位置位、主时钟上升沿、其它沿、信号变化、释放的稳定顺序 |
| `sequence: u64` | 插入递增序号 | 同一优先级与同一排位的两个事件保持 FIFO |

由于 `std::collections::BinaryHeap` 是最大堆，而期望顺序从小到大，`Ord::cmp` 反向比较了 `other.order` 与 `self.order`，从而让较小的值排在前面。

### `Bucket` 的双堆设计

`Bucket` 并不是单一堆，而是维护 `signals` 和 `anchors` 两个 `BinaryHeap`。原因是两者的可取条件不同：

- `pop_signal_until` 必须跳过时钟沿、激励写入和复位翻转，只弹出组合信号变化；
- `pop_earliest` 必须允许弹出锚点；
- 两者都要保证「同 priority 下 anchor ≤ signal」这一断言成立时，才选择锚点。

如果只用单个堆，就必须在 `peek` 上实现复杂的条件过滤，或者弹出后再放回去。双堆把条件判断集中在 `peek` 与 `pop` 中，代价是多一次堆顶比较。

`next_sequence` 在整个 bucket 内递增，因此即使两条事件的 `delta`、`priority`、`rank` 完全相同，也一定能够分出先后。

```mermaid
flowchart TD
    Push["入队 BucketEvent"] --> Classify{"是否为 SignalChange"}
    Classify -->|是| AddSignals["signals 堆顶部比较"]
    Classify -->|否| AddAnchors["anchors 堆顶部比较"]
    AddSignals --> NextSeq["分配递增 sequence_id"]
    AddAnchors --> NextSeq
    NextSeq --> Done["按 delta、priority、rank、sequence 组织"]
```

**图源**  
- [scheduler.rs:121-190](file://verilite-sim/src/scheduler.rs#L121-L190)

## 优先级与排序链

`priority()` 与 `rank()` 构成两级分类，再与 `delta` 拼接成完整排序键。三级链的顺序决定了时序正确性。

### 第一级：`priority` 锚点隔离

`StimulusApply { before_anchors: true, sequence_id: Some(_), .. }` 得到优先级 0，其他全部为 1。这条规则的意义是：同一 tick 内由向量写入产生的“提交到 Input 队列”的行为要最先处理，使这些输入在接下来时钟沿采样前就已就位；没有 `sequence_id` 但设置了 `before_anchors` 的写入不享受该特权，否则无法区分“带顺序的向量写”和普通的早于锚点标记。

### 第二级：`rank` 锚点内精排

`rank()` 的匹配顺序本身也有语义：

| 返回值 | 对应事件 | 语义 |
|---|---|---|
| 0 | 复位置位、`ResetAssert`、普通激励写入 | 复位与常规锚点早于时钟沿与组合变化 |
| 1 | `ClockEdge { primary: true, phase: Rising }` | 主时钟上升沿最先落地，使其先提交排队 Input |
| 2 | 其它时钟沿 | 主时钟下降沿、次时钟上升沿/下降沿都在其列 |
| 3 | `SignalChange` | 组合传播晚于全部时序锚点 |
| 4 | `ResetRelease`、复位方向的激励写入 | 复位释放排在本 tick 的所有沿之后 |

这里有一个需要特别注意的细节：复位置位的 `rank` 返回 0，而不是小于 1。因此真正的排序是先以 `priority` 分组，再在分组内以 `rank` 精排，最后以 `sequence` 收尾。这样复位置位才能稳定地位于主时钟上升沿之前。

```mermaid
flowchart TD
    Event["BucketEvent"] --> PriorityCheck{"before_anchors 为真且携带 sequence_id?"}
    PriorityCheck -->|是| P0["priority = 0"]
    PriorityCheck -->|否| P1["priority = 1"]
    P0 --> Rank0["rank = 0"]
    P1 --> ResetPriorityCheck{"复位赋值且不等于有效电平?"}
    ResetPriorityCheck -->|是| Rank4["rank = 4"]
    ResetPriorityCheck -->|否| PrimaryRising{"主时钟且为上升沿?"}
    PrimaryRising -->|是| Rank1["rank = 1"]
    PrimaryRising -->|否| ClockCheck{"为时钟沿?"}
    ClockCheck -->|是| Rank2["rank = 2"]
    ClockCheck -->|否| SignalCheck{"为 SignalChange?"}
    SignalCheck -->|是| Rank3["rank = 3"]
    SignalCheck -->|否| ResetReleaseCheck{"为 ResetRelease?"}
    ResetReleaseCheck -->|是| Rank4
    ResetReleaseCheck -->|否| Rank0Default["rank = 0"]
```

**图源**  
- [scheduler.rs:33-96](file://verilite-sim/src/scheduler.rs#L33-L96)

### 排序链的最终效果

`priority` 在前意味着：一组 `StimulusApply { before_anchors: true }` 一定在普通锚点之前；同优先级之下才是 `rank`。于是典型 tick 内的弹出顺序为：

1. 已排队的 Input 激励；
2. 复位置位；
3. 主时钟上升沿；
4. 其余时钟沿；
5. 同 tick 内按 delta 升序的组合变化；
6. 复位释放。

这个顺序保证了 DFF 采样的是本轮稳态之后的输入，复位释放不会过早改变下一代的组合逻辑分支。

**节来源**  
- [scheduler.rs:33-96](file://verilite-sim/src/scheduler.rs#L33-L96)

## 分桶调度与全局弹出

### 为什么按 tick 分桶

`Scheduler` 把事件放在 `BTreeMap<u64, Bucket>` 中，键是当前 tick。这带来三项收益：

1. **避免全局排序**：不需要把所有 tick 的事件放进同一个大堆。tick 之间天然有偏序，只有同一个 tick 内才需要完整比较。
2. **窗口化消费**：`pop_until` 接受一个 `limit`，任何 `tick > limit` 的事件直接留在桶中，供下一个周期再尝试弹出。
3. **自然收缩**：一个桶被弹空后直接从 map 中删除，空 tick 不会产生常驻结构。

如果没有这一步分桶，随着运行时间增长，全局堆元素会随 tick 线性膨胀，每次弹出的代价也会升高。分桶后的复杂度近似为 O(log M + log N)，其中 M 是当前 tick 内的队列大小，N 是仍非空的 tick 数量。

### 三类弹出入口

| 方法 | 限制 | 是否允许锚点 | 用途 |
|---|---|---|---|
| `pop_earliest` | `limit = u64::MAX` | 允许 | 单事件步进 `step_event` |
| `pop_until` | `limit` | 允许 | 推进固定 tick 范围，例如一个主时钟周期 |
| `pop_signal_until` | `limit` | 不允许 | 仅消费组合层，为 `step_delta` 提供窗口 |

内部 `pop_where` 负责公共逻辑：先看最早 tick 是否超界，再从对应 bucket 取队首事件；弹出后若 bucket 为空则移除该键。

```mermaid
flowchart TD
    Enter["调用 pop_where"] --> PeekTick["peek_tick 取最早 tick"]
    PeekTick --> TickExists{"是否存在桶?"}
    TickExists -->|否| None["返回 None"]
    TickExists -->|是| LimitCheck{"tick <= limit ?"}
    LimitCheck -->|否| Stay["留在桶中，返回 None"]
    LimitCheck -->|是| BucketPeek["bucket.peek(signals_only)"]
    BucketPeek --> Pick["比较 anchors 与 signals 头部"]
    Pick --> TakeAnchor{"是否取 anchor?"}
    TakeAnchor -->|是| PopAnchor["anchors.pop"]
    TakeAnchor -->|否| PopSignal["signals.pop"]
    PopAnchor --> MaybeRemove{"bucket 是否空?"}
    PopSignal --> MaybeRemove
    MaybeRemove -->|是| RemoveKey["bTreeMap 删除该 tick"]
    MaybeRemove -->|否| KeepKey["保留桶"]
    RemoveKey --> Return[(tick, event)]
    KeepKey --> Return
```

**图源**  
- [scheduler.rs:201-243](file://verilite-sim/src/scheduler.rs#L201-L243)

### 已作废激励清理

`remove_sequence` 对 map 中的所有 bucket 逐个调用 `Bucket::remove_sequence`，然后保留仍然非空的桶。bucket 内部先用 `retain` 丢弃匹配的队列项；`remove_sequence` 还能统计 `sequence_remaining`，便于上层决定何时真正结束一条向量。

需要注意的是，`SequenceId` 只存在于 `StimulusApply` 的 `Option<u64>` 中，因此 `SignalChange`、`ClockEdge` 和复位锚点不会被误删。

**节来源**  
- [scheduler.rs:121-190](file://verilite-sim/src/scheduler.rs#L121-L190)
- [scheduler.rs:201-243](file://verilite-sim/src/scheduler.rs#L201-L243)

## 时间游标与波形切片

### `TimeCursor` 的四个字段

| 字段 | 类型 | 含义 |
|---|---|---|
| `tick` | `u64` | 当前仿真时间粒度 |
| `cycle` | `Option<u64>` | 主时钟周期号；无主时钟图必须恒为 `None` |
| `phase` | `Phase` | 当前时钟相态 |
| `delta` | `u32` | 当前 tick 内的组合代数 |

初始化时，如果 `FlatNetlist::has_primary_clock()` 为真，`cycle` 设为 `Some(0)`；否则保留默认 `None`。这意味着无主时钟电路中，UI 不能把 `cycle` 当作可显示的周期数，否则会一直看到 `None` 或误判当前轮次。

`Phase::Rising` 与 `Phase::Falling` 用于时钟边沿语义。同一 tick 的主时钟上升沿拥有最高的 `rank`，从而先于其余时钟沿与 reset 释放。`CyclePlan` 中的 `half_ticks` 表示半周期 tick 数，主时钟周期由 `cycle_ticks = half_ticks * 2` 得到。仿真过程中，主时钟上升沿落地时才更新 `time.cycle = Some(self.time.tick / cycle_ticks)`，因此 `cycle` 是向上取整的周期编号。

无主时钟时的特殊规则是：`step_cycle_without_a_primary_clock_is_refused` 表明在没有主时钟的情况下不应调用周期步进；此时时间只能靠显式 tick 推进，一步通常退化为单次 delta 消费，直到队列为空。

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Processing : "step_event 取出事件"
    Processing --> DeltaLayer : "step_delta 消费当前 tick"
    DeltaLayer --> DeltaLayer : "仍有未收敛信号"
    DeltaLayer --> CycleBoundary : "step_cycle 推进主时钟周期"
    CycleBoundary --> CycleBoundary : "按 half_ticks 推进 tick"
    CycleBoundary --> Processing : "进入下一个 tick"
    Processing --> Idle : "队列为空"
```

**图源**  
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)
- [simulator.rs:1220-1224](file://verilite-sim/src/simulator.rs#L1220-L1224)
- [simulator.rs:2460-2470](file://verilite-sim/src/simulator.rs#L2460-L2470)

### `WaveSlice` 的生命周期绑定

`WaveSlice<'a>` 只包含一个只读引用 `changes: &'a [(u64, LogicVec)]`，指向某一信号的变化历史。它的构造过程不复制向量，而是根据 `Simulator::time` 计算的起始位置，从 `history` 中切出所需区间。

这样设计的动机是：仿真历史总量随运行长度增长，如果每次画波形都克隆 `(tick, value)` 对，会出现明显的 GC 压力与峰值内存上涨。只传引用可以把波形数据留在 `IdStore<VecDeque<(u64, LogicVec)>>` 中，由 `Simulator` 的生命周期负责保管；只有调用方拿到一个视图。

生命周期注解 `'a` 表示切片与宿主模拟器强绑定，调用方不能延长切片超过其所有权。

| 设计要素 | 实现方式 | 成本特征 |
|---|---|---|
| 起始位置 | 由当前时间或查询参数推导 | O(1) 索引 |
| 历史存储 | `IdStore<VecDeque<(u64, LogicVec)>>` | 按信号 id 密集/稀疏混合存储 |
| 容量控制 | `config.history_capacity` | 超限前不再追加，避免无限增长 |
| 数据复制 | 无，只取引用 | 适合频繁 UI 轮询 |

**节来源**  
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)

## 执行顺序验证与最小示例

### 已有行为断言

`scheduler.rs` 中的测试覆盖了文档目标要求的大部分顺序性质，可以直接作为行为契约：

| 测试名 | 断言 |
|---|---|
| `an_empty_scheduler_has_nothing_to_pop` | 空调度器的 `is_empty` 为真且 `pop_earliest` 为 `None` |
| `earlier_ticks_pop_first` | tick 3 的事件在 tick 7 之前弹出 |
| `same_tick_pops_clock_anchor_then_ascending_delta` | 时钟沿和 delta 0 先出，随后按 delta 升序 |
| `vector_writes_precede_clock_anchors_and_keep_insertion_order` | 两条带 `sequence_id` 的写入先于时钟与组合变化，并保持插入顺序 |
| `reset_assert_precedes_and_release_follows_same_tick_clock_edges` | 复位置位 → 时钟 → 复位方向写入 → 裸复位释放 |
| `scheduler_keys_pin_the_documented_priority_and_rank_table` | 逐项检查 priority 与 rank 数值 |
| `a_before_anchors_write_without_a_sequence_keeps_priority_one` | 缺少 `sequence_id` 时 priority 仍是 1 |
| `signal_only_pop_leaves_anchors_and_later_ticks_in_place` | `pop_signal_until` 不扰动 anchor 和后续 tick |
| `same_tick_clock_edges_put_the_primary_edge_first` | 主时钟上升沿先于其它时钟沿 |

### 手动最小示例步骤

下面给出构造顺序，不展开具体代码内容。

1. 创建空 `FlatNetlist`。
2. 调用 `Scheduler::new` 初始化调度器。
3. 创建一个 `ClockEdge { primary: true, phase: Phase::Rising, generation: 0, clock: 0 }`，压入 tick 5。
4. 再次压入一个 `ClockEdge { primary: false, ... }`，同样位于 tick 5。
5. 压入多个 `SignalChange`，使用递增 delta。
6. 依次调用 `pop_earliest`，确认返回顺序是：主时钟上升沿、次时钟沿、delta 0 的信号变化、delta 1、delta 2……

这套序列直接对应 `test/same_tick_clock_edges_put_the_primary_edge_first` 与 `test/normal ordering` 所覆盖的逻辑。

**节来源**  
- [scheduler.rs:244-505](file://verilite-sim/src/scheduler.rs#L244-L505)

## 依赖关系分析

`Scheduler` 不直接依赖仿真器状态，只依赖核心数据模型。`Simulator` 则是调度器与网表求值之间的粘合层。

```mermaid
graph LR
    FlatNetlist["FlatNetlist"] --> Simulator
    InstancePath["InstancePath"] --> Scheduler
    SignalId["SignalId"] --> Scheduler
    LogicVec["LogicVec"] --> Scheduler
    Phase["Phase"] --> Scheduler
    NodeStimulus["NodeStimulus"] --> Scheduler
    SimConfig["SimConfig"] --> Simulator
    TimeCursor["TimeCursor"] --> Simulator
    Simulator --> Scheduler
    Simulator --> Time
```

**图源**  
- [scheduler.rs:1-20](file://verilite-sim/src/scheduler.rs#L1-L20)
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)
- [simulator.rs:1-27](file://verilite-sim/src/simulator.rs#L1-L27)
- [core lib.rs:17-44](file://verilite-core/src/lib.rs#L17-L44)

### 关键依赖关系表

| 上游类型 | 来源模块 | 使用位置 | 影响 |
|---|---|---|---|
| `BucketEvent` | `scheduler.rs` | 全部队列操作 | 决定事件分类 |
| `QueuedEvent.order` | `scheduler.rs` | `BinaryHeap` 比较 | 决定确定性顺序 |
| `InstancePath` | `verilite_core` | `StimulusApply` | 激励路径追踪 |
| `sequence_id` | `scheduler.rs` | `remove_sequence` | 作废整条激励 |
| `TimeCursor` | `time.rs` | `simulator.rs` | 时间推进和周期记录 |
| `Phase` | `verilite_core` | `ClockEdge`、`TimeCursor` | 边沿语义 |
| `BTreeMap<u64, Bucket>` | `scheduler.rs` | `Scheduler` | 按 tick 分桶 |
| `BinaryHeap<QueuedEvent>` | `scheduler.rs` | `Bucket` | 同 tick 堆排序 |

**节来源**  
- [scheduler.rs:97-243](file://verilite-sim/src/scheduler.rs#L97-L243)
- [simulator.rs:106-159](file://verilite-sim/src/simulator.rs#L106-L159)

## 性能要点

### 分桶数量与 tick 范围

`BTreeMap<u64, Bucket>` 的大小等于仍有待办事件的 tick 数量。在最坏情况下，每次事件产生一个新 tick，bucket 数量会随 tick 线性增长；实际使用中，只要 delta 收敛发生在有限代数内，bucket 数量就主要取决于活跃的时间窗口宽度，而不是累计事件数。

| 场景 | 时间复杂度 | 说明 |
|---|---|---|
| 单 tick 内多次组合收敛 | O(log N) | N 是当前 bucket 的队列长度 |
| 新 tick 入队 | O(log T) | T 是非空 tick 数量 |
| 清除废弃激励 | O(T × L) | T 个 bucket，L 为 bucket 中队列项平均数 |
| 单事件弹出 | O(log N) | 最多做一次 bucket 堆弹出 |
| 全量遍历 `sequence_remaining` | O(T × L) | 通常只用于调试或停止判定 |

### `history_capacity` 与 tick 范围

波形历史存储在 `history: IdStore<VecDeque<(u64, LogicVec)>>`，容量来自 `config.history_capacity`。如果 tick 跨度很大，而 `history_capacity` 相对较小，历史会被截断，UI 回拉较早波形可能出现空白。大电路下应当：

1. 提高 `history_capacity`，尤其是做长序列验收测试时；
2. 关注 `tick` 增长与 UI 滚动窗口的配合；
3. 避免长时间只做 `step_delta` 而不推进 `tick`，否则 `cycle` 不会变化，但历史仍可能在同一 tick 内堆积。

### 常见开销热点

- 大量不同 `tick` 的入队会使 `BTreeMap` 节点增多；尽量在同一 tick 内批量入队可减少平衡次数。
- `remove_sequence` 会遍历所有 bucket；高频率取消激励时应控制激励条目的总规模。
- `BinarryHeap` 的比较只比较 `order`，不比较 `event`，因此 `Clone` 成本低于按原事件全等比较。

[本节提供通用指导，不直接分析源码行]

## 故障排查指南

### tick 溢出

`tick` 的类型是 `u64`，理论上可以支撑很长的仿真。但如果测试以 `tick + 1` 连续推进且没有正常消费事件，极端情况可能产生接近上限的值。排查建议：

1. 检查是否有事件不断产生比当前 tick 更大的 tick，却没有被 `pop_until` 消费；
2. 确认 `advance_ticks` 与 `limit` 计算没有走负数路径；
3. 在超长回归中打印当前 `tick` 和 bucket 数量。

### `cycle` 为 `None` 导致 UI 误判周期数

需求 §4.6.7 要求无主时钟图中 `cycle` 恒为 `None`。UI 如果直接把 `cycle` 显示为整数，会得到空值或错误数字。排查建议：

1. 先通过 `has_primary_clock()` 判断；
2. 对无主时钟电路改用 `tick` 作为时间单位；
3. 不要假设 `cycle` 一定会单调增加——它只在主时钟上升沿落地时被 `Some(...)` 改写。

### 同一 delta 内多次 `SignalChange` 导致抖动

同一 tick 中，多个组合变化可能共享相同 `delta`。它们的最终顺序由 `priority`、`rank`、`sequence` 决定。如果用户观察到输出不稳定，可能的原因是：

1. 多驱动信号未被正确处理，应在 `src` / `values` / `drivers` / `loads` 一致性检查失败处查诊断；
2. 激励写入没有携带 `sequence_id`，从而失去 priority 0 的位置；
3. 同一个输入在同一 tick 被多次写入，后写入未必先落地，顺序由插入顺序决定；
4. 复位与信号变化混在同一 delta，必须依靠 `rank` 而非 delta 本身区分。

### 锚点未被弹出

如果 `pop_signal_until` 总是返回 `None`，检查：

1. 当前 bucket 是否为空；
2. `limit` 是否小于当前 earliest `tick`；
3. 调用方是否误用 `pop_signal_until` 去读取 `ClockEdge`；
4. bucket 中是否只剩 anchor 而 `signals_only` 为真。

**节来源**  
- [scheduler.rs:121-190](file://verilite-sim/src/scheduler.rs#L121-L190)
- [simulator.rs:2460-2470](file://verilite-sim/src/simulator.rs#L2460-L2470)
- [time.rs:5-29](file://verilite-sim/src/time.rs#L5-L29)

## 结论

`verilite-sim` 的调度器把“时间分区”和“同时间粒度内的严格排序”解耦：`BTreeMap<u64, Bucket>` 解决 tick 间偏序，`QueuedEvent.order` 的四元组解决 tick 内确定性，`signals` 与 `anchors` 两个堆解决不同类型的窗口化弹出。`BucketEvent` 的四种变体覆盖了信号变化、激励写入、时钟边沿和复位翻转；`priority()` 与 `rank()` 则实现了「先排队 Input → 复位置位 → 主时钟上升沿 → 其它时钟沿 → 组合收敛 → 复位释放」的稳定语义。

时间模型的关键在于 `cycle: Option<u64>` 的语义契约：有主时钟时按周期计数，无主时钟时必须保持 `None`。`WaveSlice` 用生命周期引用的历史切片避免了每次波形绘制都复制向量。在大电路上，应同时关注 bucket 数量、`history_capacity` 和激励 `sequence_id` 的生命周期，以避免内存和确定性方面的问题。