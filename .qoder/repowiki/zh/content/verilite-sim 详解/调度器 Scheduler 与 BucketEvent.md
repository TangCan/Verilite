# 调度器 Scheduler 与 BucketEvent

<cite>
**本文档引用的文件**
- [scheduler.rs](file://verilite-sim/src/scheduler.rs)
- [simulator.rs](file://verilite-sim/src/simulator.rs)
- [lib.rs](file://verilite-sim/src/lib.rs)
- [time.rs](file://verilite-sim/src/time.rs)
- [Cargo.toml](file://verilite-sim/Cargo.toml)
</cite>

## 目录
1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能考量](#性能考量)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)

## 简介
本节文档面向设计 §7.2，系统化说明 Verilite 仿真内核中的事件调度器：它以“按 tick 分桶 + 同桶内 BinaryHeap 优先级队列”的形式对信号变化、时钟沿、复位和输入激励等事件排序。目标是让同一 delta 层的所有组合更新有序落地，同时保证锚点型事件（时钟沿、重置、序列化输入写入）在同 tick 中先于信号被处理，从而避免消费者观察到中间状态。

## 项目结构
调度相关代码集中在 `verilite-sim` 包中：`Scheduler` 与 `BucketEvent` 定义在 `scheduler.rs`，由 `simulator.rs` 的主循环通过 `push` / `pop_earliest` / `pop_signal_until` 调用；`time.rs` 提供时间游标字段（tick、cycle、phase、delta），供外部消费每次调度结果时记录当前时间语义。

```mermaid
graph TB
    subgraph "verilite-sim"
        S["调度器<br/>scheduler.rs"]
        SIM["仿真主循环<br/>simulator.rs"]
        TIME["时间游标<br/>time.rs"]
        CORE["核心类型导出<br/>lib.rs"]
    end
    SIM --> S
    SIM --> TIME
    CORE --> S
    CORE --> SIM
```

**图表来源**
- [scheduler.rs:1-200](file://verilite-sim/src/scheduler.rs#L1-L200)
- [simulator.rs:1-200](file://verilite-sim/src/simulator.rs#L1-L200)
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)

**章节来源**
- [scheduler.rs:1-200](file://verilite-sim/src/scheduler.rs#L1-L200)
- [simulator.rs:1-200](file://verilite-sim/src/simulator.rs#L1-L200)
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)

## 核心组件
- `BucketEvent`：枚举表示单条入队事件，区分信号变化、激励应用、时钟沿、复位断言和复位释放。其三个判序方法构成同 tick 内的完整排序键。
- `QueuedEvent`：内部包装，携带 `(delta, priority, rank, sequence)` 四元排序键及原始事件。
- `Bucket`：单 tick 的优先队列，用两个 `BinaryHeap` 分开保存信号队列与锚点队列，使“锚点优先于信号”成为实现约束，而非仅靠判序。
- `Scheduler`：`BTreeMap<u64, Bucket>` 按 tick 从小到大排列；提供 push、弹最早、只弹出信号、按 limit 截取窗口以及按 sequence_id 移除等操作。

**章节来源**
- [scheduler.rs:1-200](file://verilite-sim/src/scheduler.rs#L1-L200)
- [scheduler.rs:200-399](file://verilite-sim/src/scheduler.rs#L200-L399)

## 架构总览
下图展示了调度器的静态结构与关键交互边界：

```mermaid
classDiagram
    class BucketEvent {
        <<enum>>
        +delta() u32
        +priority() u8
        +rank() u8
    }
    class QueuedEvent {
        +order : (u32,u8,u8,u64)
        +event : BucketEvent
    }
    class Bucket {
        +signals : BinaryHeap
        +anchors : BinaryHeap
        +next_sequence : u64
        +push(event) void
        +peek(signals_only) &Event
        +pop(signals_only) Event
        +remove_sequence(id) void
        +sequence_remaining(id) usize
    }
    class Scheduler {
        +buckets : BTreeMap~u64,Bucket~
        +push(tick,event) void
        +pop_earliest() (tick,event)
        +pop_until(limit) (tick,event)
        +pop_signal_until(limit) (tick,event)
        +remove_sequence(id) void
        +sequence_remaining(id) usize
    }

    BucketEvent <.. QueuedEvent : "计算 order"
    Bucket --> QueuedEvent : "存入两个堆"
    Scheduler --> Bucket : "按 tick 索引"
```

**图表来源**
- [scheduler.rs:20-140](file://verilite-sim/src/scheduler.rs#L20-L140)
- [scheduler.rs:140-200](file://verilite-sim/src/scheduler.rs#L140-L200)
- [scheduler.rs:200-320](file://verilite-sim/src/scheduler.rs#L200-L320)

## 详细组件分析

### 1. `Scheduler` 结构与时片桶
`Scheduler` 只有一个公开字段映射：
- `buckets: BTreeMap<u64, Bucket>`：tick → 该 tick 待办。
- 所有弹取接口都先读取 `peek_tick()`，若目标 tick 晚于传入的 `limit`，则直接返回空；因此 `pop_until`/`pop_signal_until` 天然支持“只消费当前周期窗口”。

重要接口职责：
- `push(tick, event)`：无桶时自动创建，再委托给 `Bucket::push`。
- `remove_sequence(sequence_id)`：遍历所有桶，移除属于该 sequence 的事件，并回收空桶。
- `pop_earliest()`：等价 `pop_until(u64::MAX)`。
- `pop_until(limit)` / `pop_signal_until(limit)`：前者可跨信号与锚点取最早；后者 `signals_only=true`，用于 `step_delta` 场景中只消费当前 tick 内已排队的组合变化。
- `is_empty()`：对外暴露队列静止态判断，被上层视为空闲收敛标志。

```mermaid
flowchart TD
    Start(["进入 pop_where"]) --> PeekTick["peek_tick 取最小区间"]
    PeekTick --> HasTick{"是否命中桶且未越界?"}
    HasTick -- "否" --> Empty["返回空"]
    HasTick -- "是" --> PeekBucket["bucket.peek(signals_only)"]
    PeekBucket --> TakeSignal{"should_take_signal ?"}
    TakeSignal -- "信号更少或只取信号" --> PopSig["从 signals 出队"]
    TakeSignal -- "锚点更优先" --> PopAnc["从 anchors 出队"]
    PopSig --> Done(["返回 (tick, event)"])
    PopAnc --> Done
    Empty --> End(["结束"])
    Done --> End
```

**图表来源**
- [scheduler.rs:200-320](file://verilite-sim/src/scheduler.rs#L200-L320)

**章节来源**
- [scheduler.rs:200-320](file://verilite-sim/src/scheduler.rs#L200-L320)

### 2. `BucketEvent` 与三元判序
`BucketEvent` 的三种判序方法共同形成四元排序键 `(delta, priority, rank, sequence)`：

- `delta()`
  - `SignalChange` 保留自身插入代际 `u32`；
  - 非组合事件统一返回 `0`，使得它们在同 tick 内排在所有 `SignalChange` 之前。
- `priority()`
  - 满足“sequence 锚点 before_anchors=true”的事件记为 `0`；其余为 `1`。
  - 这保证带有 `before_anchors` 标志且携带 `sequence_id` 的序列写先于普通锚点和信号。
- `rank()`
  - 复位释放 `ResetRelease` 排名最高，确保它排在同 tick 末尾；
  - 复位断言中“与实际有效电平不符”的非激活翻转也排在末尾，避免误触发；
  - 主时钟上升沿 `primary=true && phase=Rising` 排名 `1`，使其最先执行；
  - 其它时钟沿排名 `2`；
  - `SignalChange` 排名 `3`，使其落后于同 delta 的锚点；
  - 其它情况归一为 `0`。

由于四个字段按 `(u32, u8, u8, u64)` 升序比较、`BinaryHeap` 使用逆序，最终效果是：
1. 小 delta 更早；
2. delta 相同时，sequence anchor (`priority=0`) 早于普通锚点；
3. 同优先级锚点按 `rank`：主时钟上升沿 → 其他时钟沿 → `SignalChange`；
4. 完全相同的键按入队顺序稳定打破。

```mermaid
flowchart TD
    A["插入 BucketEvent"] --> D["计算 delta"]
    D --> P["计算 priority"]
    P --> R["计算 rank"]
    R --> K["合并为 order=(delta,priority,rank,sequence)"]
    K --> Split{"是否为 SignalChange ?"}
    Split -- "是" --> SigHeap["推入 signals 堆"]
    Split -- "否" --> AncHeap["推入 anchors 堆"]
```

**图表来源**
- [scheduler.rs:20-120](file://verilite-sim/src/scheduler.rs#L20-L120)
- [scheduler.rs:120-180](file://verilite-sim/src/scheduler.rs#L120-L180)

**章节来源**
- [scheduler.rs:20-120](file://verilite-sim/src/scheduler.rs#L20-L120)
- [scheduler.rs:120-180](file://verilite-sim/src/scheduler.rs#L120-L180)

### 3. 队列接口与 `signals_only` 含义
- `push(tick, event)`：把事件放入对应 tick 桶，内部由 `Bucket::push` 决定落入哪个堆。
- `peek(&self, bucket, signals_only)`：不取出元素，仅返回两个堆头部中更早的那个。`signals_only=true` 时只看 `signals`。
- `pop(&mut self, bucket, signals_only)`：根据 `peek` 的结果弹出实际元素，并把空桶从 `BTreeMap` 中删除，保持数据结构紧凑。
- `remove_sequence(sequence_id)`：按 `StimulusApply` 上的 `sequence_id` 过滤并 `retain`，再收缩空桶。
- `sequence_remaining(sequence_id)`：统计所有桶中该 sequence 剩余事件总数，便于上层报告进度。

`signals_only` 的关键用途：
- `step_delta` 场景已经完成了本 tick 的锚点阶段，只需要继续消费仍在传播的组合变化。此时传入 `true`，保证不会误取锚点（例如再次进入时钟边沿）。
- `pop_earliest` 与 `pop_until` 默认传 `false`，让时钟沿、复位、输入写入有机会优先落地。

**章节来源**
- [scheduler.rs:180-320](file://verilite-sim/src/scheduler.rs#L180-L320)

### 4. 事件入桶与取出的时序
整体时序由三层组成：
1. **组合节点输出**：求值后得到 net 的新解析值，以 `delta + 1` 打包成 `SignalChange` 入桶。这样同一 delta 内的多次组合重算会聚拢到相同 delta 槽位，并按 `SignalChange.rank=3` 排在锚点后，避免观测者看到中间状态。
2. **锚点先于信号弹出**：`Bucket::peek/pop` 的比较逻辑保证了“同 tick 内 `anchor <= signal` 时取锚点”，配合 `rank` 实现复位释放最后、主时钟沿最先、其它时钟沿居中。
3. **主时钟提交 Input**：主时钟上升沿优先级最高，使其在其它时钟沿与复位非活动翻转之前执行，先把排队 Input 上交给后续组合求值。

下表给出常见事件的排序键示例：

| 事件 | delta | priority | rank | 相对次序 |
|---|---|---|---|---|
| Sequence input write (`before_anchors`, has id) | 0 | 0 | 0 | 本 tick 最先 |
| 主时钟上升沿 | 0 | 1 | 1 | 紧随其后 |
| 其它时钟沿 | 0 | 1 | 2 | 主时钟之后 |
| 普通 input/stimulus 写入 | 0 | 1 | 0 | 与普通锚点同优先级，按入栈序稳定 |
| `SignalChange(delta=k)` | k≥0 | — | 3 | 落在全部分支锚点后 |
| 复位非激活翻转 | 0 | 1 | 4 | 靠近末尾 |
| `ResetRelease` | 0 | — | 4 | 最后 |

注意：`priority` 对纯 `StimulusApply` 的判断还要求 `sequence_id.is_some()`，因此不带 `sequence_id` 的普通写仍走普通锚点分支。

**章节来源**
- [scheduler.rs:20-120](file://verilite-sim/src/scheduler.rs#L20-L120)
- [scheduler.rs:180-320](file://verilite-sim/src/scheduler.rs#L180-L320)
- [simulator.rs:1-120](file://verilite-sim/src/simulator.rs#L1-L120)

### 5. 插入并依次弹出三种事件的测试式示例
基于调度器现有行为，可以构造一次 push，然后按 `pop_earliest` 依次观察。下面的表格描述预期的 pop 顺序，而不是代码片段；具体实现可参考测试文件中对 `change`、`clock_edge`、`StimulusApply` 的使用方式。

| 步骤 | 操作 | 预期下一个弹出的事件特征 |
|---|---|---|
| 1 | 插入一个 `ClockEdge(primary=false)` | 如果同 tick 还有 `priority=0` 的 sequence anchor，应先到 anchor；否则该时钟沿因 rank=2 仍可能让位于 `SignalChange(0)` |
| 2 | 插入一个 `SignalChange{delta=1, ...}` | delta=0 的锚点应先于它弹出 |
| 3 | 插入一个带 `before_anchors=true` 且 `sequence_id=Some(x)` 的 `StimulusApply` | 该项优先级最低数字为 0，应在同 tick 第一个弹出，早于时钟沿与信号 |

若要强制观察“主时钟沿先于其它锚点”的效果，可使用 `ClockEdge{primary=true, phase=Rising}`；它 rank=1，高于其它时钟沿和普通锚点。

**章节来源**
- [scheduler.rs:320-450](file://verilite-sim/src/scheduler.rs#L320-L450)

### 6. Reset 有效电平换算
`active_level(active_low)` 是转换函数：
- `active_low = true` → `Logic4::Zero`；
- 否则 → `Logic4::One`。

`rank` 方法中对该值的比对用于判定复位断言是否为“真正激活”的翻转：当 `NodeStimulus::Reset { active_low, value }` 对应的 value 不等于实际有效电平时，该项被标记为秩 4，推迟到复位释放之前，避免在非激活极性期间误发 reset 副作用。上层在运行时激励可改写 `reset_active_low` 的情况下，这一换算保证了同一 tick 内的复位语义一致。

```mermaid
flowchart TD
    Start["active_level(active_low)"] --> Check{"active_low ?"}
    Check -- "是" --> Zero["返回 Logic4::Zero"]
    Check -- "否" --> One["返回 Logic4::One"]
    Zero --> Compare["与 NodeStimulus::Reset.value 比较"]
    One --> Compare
    Compare --> Active{"等于有效电平 ?"}
    Active -- "否" --> Rank4["rank=4，推迟"]
    Active -- "是" --> Normal["走正常锚点优先级"]
```

**图表来源**
- [scheduler.rs:1-40](file://verilite-sim/src/scheduler.rs#L1-L40)
- [scheduler.rs:40-100](file://verilite-sim/src/scheduler.rs#L40-L100)

**章节来源**
- [scheduler.rs:1-40](file://verilite-sim/src/scheduler.rs#L1-L40)
- [scheduler.rs:40-100](file://verilite-sim/src/scheduler.rs#L40-L100)

## 依赖关系分析
- `Scheduler` 依赖标准库 `BTreeMap`（按 tick 顺序）与 `BinaryHeap`（倒序实现最小堆语义）；
- 通过 `verilite_core` 引入 `SignalId`、`LogicVec`、`Phase`、`InstancePath`、`NodeStimulus` 等类型；
- 包导出 `BucketEvent`、`Scheduler`、`Simulator` 等核心 API，供 UI 与基准程序调用。

```mermaid
graph LR
    Core["verilite-core 类型"] --> Sched["Scheduler/BucketEvent"]
    Std["std::collections"] --> Sched
    Sched --> Sim["Simulator"]
    Lib["verilite-sim lib"] --> Sched
    Lib --> Sim
```

**图表来源**
- [scheduler.rs:1-20](file://verilite-sim/src/scheduler.rs#L1-L20)
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)
- [Cargo.toml:1-11](file://verilite-sim/Cargo.toml#L1-L11)

**章节来源**
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)
- [Cargo.toml:1-11](file://verilite-sim/Cargo.toml#L1-L11)

## 性能考量
- 分桶复杂度：`BTreeMap` 按 tick 查找/删除为 `O(log N_t)`；`N_t` 为不同 tick 数量。
- 同 tick 排序：`BinaryHeap` 推送为 `O(log M)`，其中 `M` 为该 tick 内信号或锚点数量。
- 双堆策略把“锚点优先”的实现成本从通用比较下推到 `peek/pop` 的两分支选择，减少每帧比较开销。
- `remove_sequence` 使用 `retain` 对两堆做线性筛选，随后收缩空桶，适合“停止/取消激励序列”的场景。

[本节为一般性指导，不直接分析具体代码]

## 故障排查指南
遇到 “delta limit exceeded” 时，推荐按以下步骤定位：

1. **确认当前窗口**：检查最近一次 `TimeCursor.tick/delta` 与调用的 `pop_until(limit)` / `pop_signal_until(limit)`；若 delta 层无法收敛，通常意味着组合环路持续产生新的 `SignalChange`。
2. **识别高频触发的信号**：
   - 使用 `sequence_remaining(sequence_id)` 排除尚未结束的序列；
   - 在压测入口处对关键 `SignalId` 打点，统计同一 tick、同一 delta 内被重复写入的次数；
   - 通过 `values` 多驱动判据侧的日志，查看是否有多个驱动不断改写同一 net。
3. **核对锚点与信号次序**：
   - 若在复位附近发生过多 delta，重点检查 `NodeStimulus::Reset` 与 `ResetRelease` 是否出现在同 tick，以及 `value != active_level(active_low)` 是否导致该断言被推迟；
   - 主时钟沿是否被其它时钟沿延迟，进而影响 Input 提交时机。
4. **缩小范围**：
   - 先用 `pop_signal_until` 隔离信号传播路径；
   - 再放开 `pop_until` 加入时钟/复位锚点；
   - 逐步注释掉可能的自激链路，观察 delta 上限是否在某个信号被截断后立即恢复。

**章节来源**
- [simulator.rs:1-120](file://verilite-sim/src/simulator.rs#L1-L120)
- [scheduler.rs:200-320](file://verilite-sim/src/scheduler.rs#L200-L320)
- [time.rs:1-29](file://verilite-sim/src/time.rs#L1-L29)

## 结论
`Scheduler` 通过 tick 分桶与 `BinaryHeap` 优先级队列实现了可证明的调度顺序：组合输出总是延迟一代、锚点总先于信号落地，并在锚点之间通过 `priority` 与 `rank` 明确主次关系。配合 `signals_only` 接口，上层可以在 `step_event`、`step_delta`、`step_cycle` 三条步进线中精准地控制弹取范围。复位有效电平换算与 sequence 优先写入进一步保障了复杂激励组合下的确定性行为。