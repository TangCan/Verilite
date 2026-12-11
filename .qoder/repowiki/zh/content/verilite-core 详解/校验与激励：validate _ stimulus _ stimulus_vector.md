# 校验与激励：validate / stimulus / stimulus_vector

<cite>
**本文档引用的文件**   
- [validate.rs](file://verilite-core/src/validate.rs)
- [stimulus.rs](file://verilite-core/src/stimulus.rs)
- [stimulus_vector.rs](file://verilite-core/src/stimulus_vector.rs)
- [simulator.rs](file://verilite-sim/src/simulator.rs)
- [scheduler.rs](file://verilite-sim/src/scheduler.rs)
- [eval.rs](file://verilite-sim/src/eval.rs)
- [prim.rs](file://verilite-sim/src/prim.rs)
- [error.rs](file://verilite-sim/src/error.rs)
- [lib.rs](file://verilite-sim/src/lib.rs)
- [bridge.rs](file://verilite-app/src/bridge.rs)
- [stimulus_panel.rs](file://verilite-app/src/ui/stimulus.rs)
</cite>

## 目录

1. [文档目的与适用范围](#文档目的与适用范围)
2. [项目结构与模块边界](#项目结构与模块边界)
3. [校验子系统：validate.rs](#校验子系统validaterS)
4. [激励配置子系统：stimulus.rs](#激励配置子系统stimulusrS)
5. [激励向量子系统：stimulus_vector.rs](#激励向量子系统stimulus_vectorsR)
6. [与仿真器的集成链路](#与仿真器的集成链路)
7. [最小加载示例](#最小加载示例)
8. [依赖关系分析](#依赖关系分析)
9. [性能与复杂度特征](#性能与复杂度特征)
10. [常见问题排查](#常见问题排查)
11. [扩展规则与向量化实现建议](#扩展规则与向量化实现建议)
12. [总结](#总结)

---

## 文档目的与适用范围

本文件围绕三个紧密配合的核心模块展开：**设计校验**、**静态激励配置**、**时序激励向量**。它们分别位于 `verilite-core` 的三个源文件中，并通过 `verilite-sim` 的仿真器最终驱动电路执行。

| 文件 | 职责 | 主要消费者 |
|---|---|---|
| `validate.rs` | 对网表运行不变量检查，返回诊断集合；增量变更场景提供范围化检查入口 | 编辑器、测试、构建流程 |
| `stimulus.rs` | 以实例路径为键组织时钟、复位、使能及输入激励配置 | 图形界面、仿真器初始化 |
| `stimulus_vector.rs` | 解析“tick + 路径 + bit 串”形式的文本激励向量，并在加载前校验路径与位宽 | 前端 GUI、仿真器调度层 |

需要特别注意的是，**校验模块本身并不直接消费激励向量**；它只负责保证网表与激励配置在结构上合法。真正的向量执行发生在仿真器侧，由 `StimulusVectorStatus`、`load_stimulus_vector` 和调度桶事件完成。

[本节不直接分析具体代码行，因此不列出 Section sources]

---

## 项目结构与模块边界

```mermaid
graph TB
    subgraph Core["verilite-core"]
        Validate["validate.rs<br/>设计不变量校验"]
        Stimulus["stimulus.rs<br/>InstancePath 与 StimulusConfig"]
        Vector["stimulus_vector.rs<br/>StimulusVector 解析与 validate"]
    end

    subgraph Sim["verilite-sim"]
        Simulator["simulator.rs<br/>Simulator 与向量生命周期"]
        Scheduler["scheduler.rs<br/>BucketEvent 优先级"]
        Eval["eval.rs<br/>seed 播种"]
        Prim["prim.rs<br/>Clock/Reset/Enable 端口"]
        ErrorLib["error.rs<br/>StimulusVectorError"]
    end

    subgraph App["verilite-app"]
        Bridge["bridge.rs<br/>load_stimulus_vector_file"]
        UiStimulus["ui/stimulus.rs<br/>Stimulus 面板"]
    end

    UI["用户操作"] --> UiStimulus
    UiStimulus --> Bridge
    Bridge --> Vector
    Bridge --> Simulator
    Simulator --> Scheduler
    Simulator --> Eval
    Simulator --> Prim
    Validate --> Core
    Vector --> Simulator
    Stimulus --> Simulator
```

**图示来源**
- [validate.rs:1-90](file://verilite-core/src/validate.rs#L1-L90)
- [stimulus.rs:1-95](file://verilite-core/src/stimulus.rs#L1-L95)
- [stimulus_vector.rs:1-70](file://verilite-core/src/stimulus_vector.rs#L1-L70)
- [simulator.rs:160-172](file://verilite-sim/src/simulator.rs#L160-L172)
- [simulator.rs:769-815](file://verilite-sim/src/simulator.rs#L769-L815)
- [bridge.rs:234-360](file://verilite-app/src/bridge.rs#L234-L360)

核心边界可归纳为三层：

1. **Core 数据模型层**：`validate.rs`、`stimulus.rs`、`stimulus_vector.rs` 定义数据结构与纯解析逻辑，不包含仿真时间推进。
2. **Sim 执行层**：仿真器保存向量状态并按 tick 派发事件，`eval::seed` 决定初始值排队策略，`scheduler.rs` 确定 tick 内事件顺序。
3. **App 交互层**：UI 读取向量路径并调用桥接函数，最终把结果通过 `StimulusVectorStatus` 反馈给面板。

**Section sources**
- [validate.rs:1-90](file://verilite-core/src/validate.rs#L1-L90)
- [stimulus.rs:1-95](file://verilite-core/src/stimulus.rs#L1-L95)
- [stimulus_vector.rs:1-70](file://verilite-core/src/stimulus_vector.rs#L1-L70)
- [bridge.rs:234-360](file://verilite-app/src/bridge.rs#L234-L360)

---

## 校验子系统：validate.rs

### 公开 API 总览

该模块暴露四个级别更高的 API：

| 函数或类型 | 作用 | 返回语义 |
|---|---|---|
| `check_all(project)` | 扫描项目全部图，收集所有诊断 | `Vec<Diagnostic>`，不含成功分支 |
| `check(project)` | `check_all` 的错误包装器 | `Ok(())` 表示无错误，否则携带完整诊断集合 |
| `check_incremental_all(project, change)` | 按 `Change` 决定重新检查哪些图 | `Vec<Diagnostic>` |
| `check_incremental(project, change)` | 增量版本，找到第一个错误即返回 | `Result<(), Diagnostic>` |

`check` 的关键约束是：**只要存在 `Severity::Error`，就把整个诊断集合作为错误返回**。测试已经明确验证这一点——即使只有一个错误，也可能同时携带信息级警告。这是排查问题的重要前提：不能只取首个诊断，而应消费整个列表。

**Section sources**
- [validate.rs:13-25](file://verilite-core/src/validate.rs#L13-L25)
- [validate.rs:61-70](file://verilite-core/src/validate.rs#L61-L70)
- [validate.rs:1099-1116](file://verilite-core/src/validate.rs#L1099-L1116)

### 多驱动冲突检测

多驱动检测不是由 `check_graph` 统一处理，而是通过独立的 `multi_driven_ports` 辅助函数完成，并产生 `DiagCode::MultiDriver` 诊断。其语义是：同一接收端口的多条线若写入同一网络位置，则该端口具有多个驱动者，属于 Warning 级别问题。

当前实现使用升序排序后的集合去重输出，保证：

- 相同端口只出现一次；
- 诊断消息中的节点编号和端口编号顺序稳定；
- 画布高亮集合与诊断数量逐条对齐。

这一“实现与可视化双向一致”的行为有专门测试覆盖，说明它是被外部界面依赖的稳定契约，而不是内部实现细节。

```mermaid
flowchart TD
    Start(["检查单张图"]) --> IterateWires["遍历图中全部 Wire"]
    IterateWires --> BuildMap{"累积目标到驱动者映射"}
    BuildMap --> HasMultiple{"某个目标有多条驱动？"}
    HasMultiple -->|是| MakeWarning["生成 MultiDriver 警告"]
    HasMultiple -->|否| NextWire["继续下一条线"]
    MakeWarning --> NextWire
    NextWire --> Done(["返回诊断集合"])
```

**图示来源**
- [validate.rs:1485-1538](file://verilite-core/src/validate.rs#L1485-L1538)

**Section sources**
- [validate.rs:1485-1538](file://verilite-core/src/validate.rs#L1485-L1538)

### 子模块端口匹配与悬空类检查

子模块端口校验入口为 `check_submodule_port`。其行为是：

1. 仅当节点是 `Submodule` 时参与检查，否则快速返回；
2. 从工程查找子模块图，找不到则报错；
3. 从父图查找到节点所在图；
4. 收集子图的全部边界节点与端口；
5. 将子图的 Input/Output 边界与父图同名端口进行匹配。

配套测试至少覆盖了三种错误形态：缺少对应端口、端口方向不匹配、端口种类不匹配。其中“种类不匹配”表现为子图要求 `Clock` 而父图声明为 `Data`，这正是“端口方向与种类不一致”这类问题的典型来源。

边界校验还包含根图专用约束：

- 根边界必须携带 `Boundary` 参数；
- 名称必须是合法标识符；
- 根边界方向必须是 `Data`；
- 根名称不得是保留关键字。

`check_root_boundary` 把这些约束收敛为一个统一入口，便于在其他检查中复用。

**Section sources**
- [validate.rs:71-113](file://verilite-core/src/validate.rs#L71-L113)
- [validate.rs:112-189](file://verilite-core/src/validate.rs#L112-L189)
- [validate.rs:1099-1140](file://verilite-core/src/validate.rs#L1099-L1140)

### 增量的影响范围计算

`incremental_scope` 决定了编辑变更后应重新检查的范围。判断依据包括：

| 变更类型 | 重新检查的图 | 是否提升到项目级 |
|---|---|---|
| `NodeMoved` | 无 | 否 |
| `NodeAdded` / `ParamsSet` / `WireAdded` / `WireRemoved` / `SubgraphCreated` | 变更涉及的图 | 仅创建子图时是 |
| `NodeRemoved` / `NodeRenamed` | 变更图 + 引用该子图的所有父图 | 是 |
| `SubmoduleInstantiated` | 父图 | 否 |
| `Encapsulated` | 父图 + 子图 | 是 |
| `SubgraphDeleted` / `StimulusSet` | 提升项目级检查 | 是 |

删除子图时的额外行为值得单独注意：如果仍有实例引用被删除的子图，会追加 `DiagCode::SubgraphReferenced` 错误，并把引用点拼接成可读列表。这与 `removed_instance_keys` 的概念相呼应，但作用域更偏向“尚未完全解耦”的工程编辑期状态。

**Section sources**
- [validate.rs:25-59](file://verilite-core/src/validate.rs#L25-L59)
- [validate.rs:88-107](file://verilite-core/src/validate.rs#L88-L107)

### 扩展新规则的推荐方式

如果要新增一条设计不变量，推荐遵循以下模式，保持与现有风格一致：

1. 新建形如 `pub fn check_xxx(project, graph, node) -> Result<(), Diagnostic>` 的函数，失败时返回单一诊断；
2. 由 `check_graph` 或 `check_project` 根据 `NodeKind` 分发调用；
3. 只在真正无法构成合法电路时报 `Error`，其余情况报 `Warning` 或 `Info`；
4. 若需修改增量范围，调整 `incremental_scope`；
5. 用测试同时覆盖正常路径、边缘路径以及“错误消息中包含节点名或端口 ID”的可读性约束。

需要注意的风险点是：由于 `check` 会把全部诊断打包进错误，新规则即使只产生 Info 或 Warning，也不会导致 `check` 失败；只有显式设置 `Severity::Error` 才会中断流程。

**Section sources**
- [validate.rs:13-25](file://verilite-core/src/validate.rs#L13-L25)
- [validate.rs:25-59](file://verilite-core/src/validate.rs#L25-L59)
- [validate.rs:71-113](file://verilite-core/src/validate.rs#L71-L113)

---

## 激励配置子系统：stimulus.rs

### InstancePath 的层级语义

`InstancePath` 是一个字符串片段向量，用于唯一描述一个激励目标实例。它的序列化形式为方括号包围、斜杠分隔的路径；反序列化必须带方括号，否则抛出错误。

| 字段或方法 | 含义 |
|---|---|
| `Vec<String>` 内部字段 | 顶层图为 `[name]`，嵌套图为 `[outer/inner/node]` |
| `root(name)` | 构造仅含顶层名的路径 |
| `is_empty()` | 支持空路径，供上层判定为“非法或待拒绝” |
| `Display` 实现 | `[a/b/c]` 形式 |
| 序列化 | 转换为字符串键，可直接用于 JSON |
| 反序列化 | 必须先去掉外层方括号，再按 `/` 切分 |

空路径不会在 JSON 层面被拒绝，测试明确要求它保留为空向量。这意味着合法性检查应在项目解析阶段完成，而不是默认反序列化阶段。

**Section sources**
- [stimulus.rs:14-64](file://verilite-core/src/stimulus.rs#L14-L64)
- [stimulus.rs:66-94](file://verilite-core/src/stimulus.rs#L66-L94)

### StimulusConfig 字段语义

`StimulusConfig` 由五个字段组成：

| 字段 | 类型 | 用途 |
|---|---|---|
| `clock` | `HashMap<InstancePath, ClockStimulus>` | 每个时钟实例的周期、主时钟标记及运行状态 |
| `reset` | `HashMap<InstancePath, ResetStimulus>` | 复位源的极性与有效电平 |
| `enable` | `HashMap<InstancePath, EnableStimulus>` | 使能信号值 |
| `inputs` | `HashMap<InstancePath, LogicVec>` | 静态输入向量初值 |
| `removed_instance_keys` | `Vec<RemovedInstanceKey>` | 已删除但仍出现在旧激励键中的实例记录 |

`ClockStimulus` 的三字段含义如下：

| 字段 | 类型 | 仿真语义 |
|---|---|---|
| `period_cycles` | `u64` | 时钟每多少个仿真周期翻转一次 |
| `primary` | `bool` | 是否为主时钟，决定是否推进全局主周期计数 |
| `running` | `bool` | 时钟是否处于运行状态 |

`ResetStimulus` 的 `active_low` 表示低电平有效，`value` 是使能电平；`EnableStimulus` 只保存一位逻辑值。

**Section sources**
- [stimulus.rs:66-94](file://verilite-core/src/stimulus.rs#L66-L94)

### 与仿真器的对接方式

激励配置的对接不是由 `stimulus.rs` 自己推进仿真，而是通过两个层次完成：

1. **建网表时的静态注入**：仿真器根据 `netlist.stimulus` 中的 `NodeStimulus` 调用 `eval::seed`，决定 Input 和时钟是在 tick 0 立即生效，还是排队等到下一个上升沿生效。
2. **运行期的动态调度**：仿真器提供 `schedule_stimulus(path, value)` 和 `update_clock_stimulus(...)`，把运行时修改写回 `reset_active_low`、`clocks` 等实际调度状态。

对于 Clock，仿真器还会根据路径匹配已有计划或新增计划；对于 Reset，会更新派生根节点的极性；对于未知实例，则静默忽略，不会抛错。

```mermaid
sequenceDiagram
    participant App as "应用层"
    participant Simulator as "Simulator"
    participant Seed as "eval::seed"
    participant Sched as "scheduler"
    participant Prim as "prim.rs"

    App->>Simulator: "schedule_stimulus(path, value)"
    Simulator->>Sched: "按 tick 插入 BucketEvent"
    Note over Sched: "Input 排在同 tick 的普通时钟沿之前"
    Simulator->>Seed: "rebuild 后按 netlist.stimulus 播种"
    Seed-->>Simulator: "AwaitRisingEdge 或 Live 初值"
    Simulator->>Prim: "按 Clock/Reset/Enable 端口求下一状态"
    Prim-->>Simulator: "DffEvent 或 None"
```

**图示来源**
- [eval.rs:24-57](file://verilite-sim/src/eval.rs#L24-L57)
- [simulator.rs:756-768](file://verilite-sim/src/simulator.rs#L756-L768)
- [simulator.rs:1258-1340](file://verilite-sim/src/simulator.rs#L1258-L1340)
- [scheduler.rs:25-81](file://verilite-sim/src/scheduler.rs#L25-L81)

**Section sources**
- [stimulus.rs:66-94](file://verilite-core/src/stimulus.rs#L66-L94)
- [eval.rs:24-57](file://verilite-sim/src/eval.rs#L24-L57)
- [simulator.rs:1258-1340](file://verilite-sim/src/simulator.rs#L1258-L1340)

---

## 激励向量子系统：stimulus_vector.rs

### 数据结构

| 类型 | 字段 | 语义 |
|---|---|---|
| `StimulusEvent` | `tick` | 相对基线的仿真时间步 |
| | `path` | 目标实例路径 |
| | `value` | 按位排列的 `LogicVec` |
| | `line` | 来源文件的行号 |
| `StimulusVector` | `events` | 解析并排序后的事件序列 |
| `VectorError` | `line`, `column`, `message` | 定位到具体列的错误对象 |

**Section sources**
- [stimulus_vector.rs:14-51](file://verilite-core/src/stimulus_vector.rs#L14-L51)

### 支持的文本格式

每行代表一条激励记录，语法为三字段：

1. **Tick**：必须以 `@` 开头，后面是纯十进制数字；不支持负数。
2. **路径**：必须以方括号包围，中间用 `/` 连接多级实例名。
3. **位串**：只能包含 `0`、`1`、`x`、`X`、`z`、`Z`。

除注释外，还支持以下行为：

| 规则 | 说明 |
|---|---|
| 行注释 | `#` 之后的内容被视为注释，不参与解析 |
| 空行 | 跳过 |
| 重复 tick 同路径 | 视为错误，报告“重复写入” |
| 排序 | 解析完成后按 `tick` 升序排序 |
| 无事件 | 返回错误，“向量文件没有激励记录” |

位串采用高位优先写法，但存储前会被反转，因此最左字符对应最高位。测试中 `10` 被解释为高位零、低位一，这正是多数硬件描述语言中最自然的高位在左的直觉。

**Section sources**
- [stimulus_vector.rs:53-105](file://verilite-core/src/stimulus_vector.rs#L53-L105)
- [stimulus_vector.rs:180-203](file://verilite-core/src/stimulus_vector.rs#L180-L203)

### 校验规则与位宽匹配

`validate` 在加载进入仿真循环之前执行完整校验，任何一条事件失败都不会让部分事件进入仿真。校验依次检查：

1. 路径能否通过 `project.resolve_path` 解析；
2. 解析出的图是否存在；
3. 图中的节点是否存在；
4. 节点种类是否为 `Input`；
5. 该 Input 是否有对应的输出端口；
6. 输入位串长度是否与输出端口宽度严格相等。

第 6 条是最容易出问题的约束：**不允许自动截断或零填充**。如果向量给出 4 位而端口需要 1 位，会直接拒绝。

错误定位使用事件自身的 `line`，列始终固定为 1，因为行内字段解析成功后才构造事件；解析阶段仍会记录原始列号。

**Section sources**
- [stimulus_vector.rs:106-162](file://verilite-core/src/stimulus_vector.rs#L106-L162)

### 向量长度与超出长度规则

当前实现不存在“按需截断”的执行阶段，而是采用**全量严格匹配**的策略。因此可以明确回答需求中的两项关键问题：

| 问题 | 当前行为 |
|---|---|
| 向量比端口宽 | `validate` 报位宽错误 |
| 端口比向量宽 | `validate` 报位宽错误 |
| 向量长于仿真时间 | 只执行存在的 tick；超出部分不参与后续仿真，除非仿真器另有“未写完自动停止”的状态控制 |
| 同 tick 同路径写两次 | 解析时提前失败 |

这种设计的优点是行为确定性更强：用户能在启动仿真的那一刻看到所有路径与位宽问题，而不是在仿真中途才发现某一位始终处于不确定态。

**Section sources**
- [stimulus_vector.rs:106-162](file://verilite-core/src/stimulus_vector.rs#L106-L162)
- [stimulus_vector.rs:314-354](file://verilite-core/src/stimulus_vector.rs#L314-L354)

### 时序语义

`StimulusVector` 的时间语义是**相对于基线 tick 的相对时间**。基线由仿真器的 `StimulusVectorStatus.base_tick` 提供，加载时由 `arm_stimulus_vector` 与 `load_stimulus_vector` 共同维护。

在 tick 内的执行顺序由调度层决定：

1. 同 tick 的向量写入先于普通时钟事件；
2. 主时钟上升沿排在其它时钟沿之前；
3. 复位拉高早于 clock edge；
4. 复位释放排在最后。

因此，可以把向量写成复位拉高 → 输入稳定 → 时钟沿 → 采样观察的典型顺序。测试也明确覆盖过“向量写先于时钟锚点”的顺序要求。

```mermaid
stateDiagram-v2
    [*] --> 解析
    解析 --> 校验 : "三条字段且非空"
    解析 --> 解析失败 : "字段数、tick 或路径错误"
    校验 --> 载入 : "路径、种类、位宽均通过"
    校验 --> 校验失败 : "路径无效或位宽不等"
    载入 --> 等待基线 : "arm_stimulus_vector"
    等待基线 --> 执行事件 : "调度按 tick 弹出"
    执行事件 --> 等待基线 : "仍有剩余事件"
    执行事件 --> 已完成 : "向量耗尽"
```

**图示来源**
- [stimulus_vector.rs:53-105](file://verilite-core/src/stimulus_vector.rs#L53-L105)
- [simulator.rs:769-815](file://verilite-sim/src/simulator.rs#L769-L815)
- [simulator.rs:872-910](file://verilite-sim/src/simulator.rs#L872-L910)

**Section sources**
- [stimulus_vector.rs:53-105](file://verilite-core/src/stimulus_vector.rs#L53-L105)
- [stimulus_vector.rs:106-162](file://verilite-core/src/stimulus_vector.rs#L106-L162)
- [simulator.rs:769-815](file://verilite-sim/src/simulator.rs#L769-L815)

---

## 与仿真器的集成链路

### 加载流程

从界面到仿真器的大致调用链如下：

```mermaid
sequenceDiagram
    participant UI as "Stimulus 面板"
    participant Bridge as "load_stimulus_vector_file"
    participant Parser as "StimulusVector::parse"
    participant Validator as "StimulusVector::validate"
    participant Sim as "Simulator"

    UI->>Bridge: "传入向量文件路径"
    Bridge->>Parser: "读取并解析文本"
    Parser-->>Bridge: "StimulusVector 或 VectorError"
    Bridge->>Validator: "传入工程进行验证"
    Validator-->>Bridge: "错误或 ok"
    Bridge->>Sim: "load_stimulus_vector(vector)"
    Sim-->>UI: "StimulusVectorStatus"
```

**图示来源**
- [bridge.rs:234-360](file://verilite-app/src/bridge.rs#L234-L360)
- [stimulus_vector.rs:53-105](file://verilite-core/src/stimulus_vector.rs#L53-L105)
- [simulator.rs:769-815](file://verilite-sim/src/simulator.rs#L769-L815)

### 向量状态暴露

`StimulusVectorStatus` 至少包含向量的基本信息及复位、使能信号 ID，使得 UI 可以在面板中显示当前向量处于“加载中”还是“已就绪”。它通过 `stimulus_vector_status()` 获取，返回值为可选类型，意味着在没有加载向量时不应假定其存在。

```mermaid
classDiagram
    class StimulusVector {
        +Vec~StimulusEvent~ events
        +parse(text) Result
        +validate(project) Result
    }
    class StimulusEvent {
        +u64 tick
        +InstancePath path
        +LogicVec value
        +usize line
    }
    class StimulusVectorStatus {
        +base_tick
        +reset
        +enable
    }
    class LoadedStimulusVector {
        +持有事件和仿真进度
    }
    StimulusVector --> StimulusEvent : "包含"
    LoadedStimulusVector --> StimulusEvent : "消耗"
    StimulusVectorStatus --> LoadedStimulusVector : "快照"
```

**图示来源**
- [stimulus_vector.rs:14-30](file://verilite-core/src/stimulus_vector.rs#L14-L30)
- [simulator.rs:78-90](file://verilite-sim/src/simulator.rs#L78-L90)
- [simulator.rs:769-815](file://verilite-sim/src/simulator.rs#L769-L815)

**Section sources**
- [simulator.rs:769-815](file://verilite-sim/src/simulator.rs#L769-L815)
- [simulator.rs:872-910](file://verilite-sim/src/simulator.rs#L872-L910)
- [bridge.rs:234-360](file://verilite-app/src/bridge.rs#L234-L360)

---

## 最小加载示例

下面给出一种不展示具体代码、仅描述步骤的最小加载方式，适用于只想把一份 `StimulusVector` 应用到指定输入并参与仿真的用户。

### 前置条件

1. 工程中至少存在一个可以被解析的目标 Input 节点；
2. 向量中该路径必须可被 `project.resolve_path` 解析；
3. 向量位宽必须等于 Input 对应输出端口的宽度；
4. 如果希望时钟自动翻转，需通过 `StimulusConfig` 或运行时接口设置时钟周期；
5. 如果希望复位按预期动作，需在 `StimulusConfig` 中设置 `active_low` 与 `value`。

### 步骤

1. 准备一份合法向量文本，每一行采用 `@tick [路径] 位串` 的形式。
2. 调用 `StimulusVector::parse` 得到向量对象；失败时直接展示 `line/column/message`。
3. 用当前工程调用 `vector.validate(&project)`，确保路径与位宽合法。
4. 将向量交给仿真器 `load_stimulus_vector`。
5. 通过 `stimulus_vector_status()` 取得 `base_tick`，确认向量已注册。
6. 开始步进或运行仿真，让调度器按 tick 提交 Input 写入。
7. 若要切换目标输入，先停止或重新加载向量，避免新旧事件在同一 tick 产生冲突。

如果需要把 `StimulusConfig` 里的时钟、复位、使能一起应用，应在加载向量之前写入 `project.stimulus`，再由 `rebuild` 触发 `eval::seed` 重新播种。仿真器注释明确要求：Input 的有效值来自 `Project.stimulus`，因此手动修改后必须重建才能反映到新的 `NodeStimulus` 上。

**Section sources**
- [bridge.rs:234-360](file://verilite-app/src/bridge.rs#L234-L360)
- [stimulus_vector.rs:53-162](file://verilite-core/src/stimulus_vector.rs#L53-L162)
- [simulator.rs:274-285](file://verilite-sim/src/simulator.rs#L274-L285)
- [stimulus.rs:66-94](file://verilite-core/src/stimulus.rs#L66-L94)

---

## 依赖关系分析

```mermaid
graph LR
    CoreValidate["validate.rs"] --> CoreDiag["diag.rs"]
    CoreValidate --> CoreGraph["graph.rs"]
    CoreValidate --> CoreNaming["naming.rs"]
    CoreValidate --> CoreProject["project.rs"]
    CoreValidate --> CoreStimulus["stimulus.rs"]

    CoreVector["stimulus_vector.rs"] --> CoreGraph
    CoreVector --> CoreLogic["logic.rs"]
    CoreVector --> CoreNaming
    CoreVector --> CoreProject
    CoreVector --> CoreStimulus

    SimEvaluator["simulator.rs"] --> SimScheduler["scheduler.rs"]
    SimEvaluator --> SimEval["eval.rs"]
    SimEvaluator --> SimPrim["prim.rs"]
    SimEvaluator --> SimError["error.rs"]
    SimEvaluator --> CoreStimulus
    SimEvaluator --> CoreStimulusVector["stimulus_vector.rs"]

    AppBridge["bridge.rs"] --> CoreVector
    AppBridge --> SimEvaluator
    AppUi["ui/stimulus.rs"] --> AppBridge
```

**图示来源**
- [validate.rs:1-14](file://verilite-core/src/validate.rs#L1-L14)
- [stimulus_vector.rs:1-13](file://verilite-core/src/stimulus_vector.rs#L1-L13)
- [simulator.rs:78-90](file://verilite-sim/src/simulator.rs#L78-L90)
- [bridge.rs:5-9](file://verilite-app/src/bridge.rs#L5-L9)

### 耦合关系解读

- `validate.rs` 与 `stimulus.rs` 存在单向依赖：增量删除子图时需要知道 `InstancePath` 的存在，以便拼接引用信息；但校验逻辑并不消费向量内容。
- `stimulus_vector.rs` 同时依赖 `graph.rs`、`project.rs`、`stimulus.rs` 和 `logic.rs`，是核心层中依赖最密集的文件之一。
- 仿真器同时依赖三个核心模块：`StimulusConfig` 用于播种与运行时调度，`StimulusVector` 用于向量生命周期，`Project` 与 `graph` 用于路径解析。
- 应用层只依赖 `StimulusVector` 与仿真器的公开抽象，不直接进入核心内部数据结构。

**Section sources**
- [validate.rs:1-14](file://verilite-core/src/validate.rs#L1-L14)
- [stimulus_vector.rs:1-13](file://verilite-core/src/stimulus_vector.rs#L1-L13)
- [simulator.rs:78-90](file://verilite-sim/src/simulator.rs#L78-L90)
- [bridge.rs:5-9](file://verilite-app/src/bridge.rs#L5-L9)

---

## 性能与复杂度特征

| 操作 | 复杂度 | 说明 |
|---|---|---|
| `StimulusVector::parse` | 线性于行数 | 逐行切割、去重、排序；排序为 O(m log m)，m 为有效事件数 |
| `StimulusVector::validate` | 线性于事件数 × 路径查找成本 | 每条事件做一次路径解析与图查找 |
| `multi_driven_ports` | 线性于边数加上去重开销 | 使用目标到驱动者的聚合映射 |
| `check_all` | 线性于图和节点总数 | 逐个图执行 `check_graph` |
| `incremental_scope` | 线性于图数和节点数 | 删除或命名变化可能扫描引用者 |
| 仿真器按 tick 派发 | 近似线性于事件数加上 bucket 堆操作 | 同一 tick 批量处理，减少时间步搜索成本 |

需要特别注意的性能陷阱是 `duplicate_writes` 检查使用了 `(tick, path)` 组成的集合去重。如果向量中存在大量不同 tick，但路径非常集中，哈希集合仍能稳定工作；而如果开发者未来改为按时间区间做批处理，应避免每次插入时进行 O(n) 的全表扫描。

另一个容易忽视的成本点在 `validate` 中：它会在**每次调用都重新做路径解析**。如果 UI 在每次按键时都触发 validate，就会反复做字符串切片、路径解析和项目图谱查询。建议对较大项目引入缓存或在文件变化时才校验。

[本节提供的是从可见实现推断出的整体特征，不再重复添加详细源码行范围]

---

## 常见问题排查

### 激励向量与波形宽度不一致

**现象**：仿真从未启动，或加载后立即报错；错误消息指出路径位宽不匹配。

**原因**

- 向量位串长度不等于 Input 输出端口的宽度；
- 端口方向或种类不匹配，导致 `validate` 找不到有效宽度；
- 路径指向了非 Input 节点；
- 路径中间段不是 `Submodule`，`resolve_path` 返回空。

**排查顺序**

1. 先看 `VectorError.line` 与 `VectorError.message`，确认是哪一行、哪个路径失败；
2. 核对路径书写是否符合 `[outer/inner/input]` 格式；
3. 检查路径末尾节点是不是 `NodeKind::Input`；
4. 找到该 Input 的输出端口，确认 `width`；
5. 比较向量位串长度与端口宽度是否完全一致。

若只是希望扩展宽位数据，不要试图通过补零或截断绕过，应回到上游网表或端口定义进行修改。

**Section sources**
- [stimulus_vector.rs:106-162](file://verilite-core/src/stimulus_vector.rs#L106-L162)
- [stimulus_vector.rs:298-314](file://verilite-core/src/stimulus_vector.rs#L298-L314)

### 时钟频率设置不当导致仿真过快或过慢

**现象**：

- 仿真看起来瞬间跑完，看不到输入变化；
- 或者每个时钟沿之间间隔过多仿真步；
- 甚至因缺少主时钟而遇到仿真错误。

**原因**

- `ClockStimulus.period_cycles` 过小，导致时钟在很少的仿真步内翻转；
- `ClockStimulus.primary` 设置不正确，使主周期推进行为不符合预期；
- 没有任何 `primary: true` 的时钟，仿真器可能认为不存在主时钟；
- 时钟 `running` 为 false 时，不会作为运行中的时钟推进。

此外，仿真器对时钟的语义还有两条重要约定：

- 运行中的 Clock 从低电平起，第一个沿落在 tick 0 的上升沿；
- 非 primary 时钟同样排产，但不推进主周期数。

**排查顺序**

1. 确认是否设置了 `primary` 的 Clock；
2. 检查 `period_cycles` 是否与期望的时钟频率相对应；
3. 区分“仿真步数过多”和“时钟太短”两种情况：前者通常由周期过大造成，后者通常由周期过小或 tick 粒度不匹配造成；
4. 若复位序列中没有主时钟，同步复位相关步骤会跳过，此时不要把复位行为误判为时钟失效。

**Section sources**
- [stimulus.rs:53-64](file://verilite-core/src/stimulus.rs#L53-L64)
- [eval.rs:41-57](file://verilite-sim/src/eval.rs#L41-L57)
- [simulator.rs:1305-1340](file://verilite-sim/src/simulator.rs#L1305-L1340)
- [error.rs:16-42](file://verilite-sim/src/error.rs#L16-L42)

### 同 tick 出现重复写入

**现象**：解析阶段失败，错误消息包含“重复写入”和具体 tick、路径。

**原因**：同一 tick 对同一个 `InstancePath` 写入了超过一条事件。

**处理方式**

合并为一条更高优先级的写入，或拆分到不同 tick。需要注意的是，“允许重新触发”的意思是不同 tick 可以重复访问同一路径，但同 tick 内仍然禁止并发写出。

**Section sources**
- [stimulus_vector.rs:53-105](file://verilite-core/src/stimulus_vector.rs#L53-L105)
- [stimulus_vector.rs:314-324](file://verilite-core/src/stimulus_vector.rs#L314-L324)

### 多端口被多处连线驱动

**现象**：`check_all` 产生 `MultiDriver` Warning，画布上对应端口高亮。

**排查方式**：

1. 查看诊断消息中的节点 ID 和端口 ID；
2. 对比 `multi_driven_ports` 生成的集合条目；
3. 找出所有指向同一接收端口的 `Wire`；
4. 修正连线路径，使每条端口只有一条驱动线。

由于该集合与诊断数量有一致性测试保障，如果界面高亮与诊断面板不一致，应优先怀疑自定义视图或过滤逻辑，而非底层一致性实现。

**Section sources**
- [validate.rs:1485-1538](file://verilite-core/src/validate.rs#L1485-L1538)

### 激励配置修改后没有生效

**现象**：界面已经改完时钟或复位，但下一次仿真仍使用旧值。

**原因**：仿真器在 `rebuild` 后才从 `Project.stimulus` 重新播种，而 Input 的待生效值不在旧的种子缓存中。

**处理方式**：

1. 修改 `StimulusConfig`；
2. 调用 `Simulator::rebuild`；
3. 让 `eval::seed` 重新计算 Input 与 Clock 的初值；
4. 随后再读取 `stimulus_vector_status()`，确认状态已更新。

**Section sources**
- [simulator.rs:274-285](file://verilite-sim/src/simulator.rs#L274-L285)
- [simulator.rs:316-350](file://verilite-sim/src/simulator.rs#L316-L350)

---

## 扩展规则与向量化实现建议

### 向 StimulusVector 增加执行阶段

当前 `validate` 只做加载前静态校验。如果要按 tick 自动生成时钟、复位、使能 toggle，推荐引入一个新的执行阶段，而不破坏现有的严格验证契约：

1. 新增形如 `apply_until(tick_limit)` 的方法；
2. 从 `events` 中取出 `tick <= tick_limit` 的事件；
3. 对于缺少的时钟或复位，生成默认 toggle；
4. 将生成的 `NodeStimulus` 通过仿真器已有的 `schedule_stimulus` 或内部队列下发；
5. 保留 `validate` 的严格位宽校验，防止执行阶段产生静默截断。

这样可以维持“解析严格、执行灵活”的分层清晰性。

### 改进超出长度的兼容性

如果业务确实需要自动补齐，建议新增一个显式选项而不是默认行为。例如：

- `truncate_to_width`：丢弃向量右侧多余的位；
- `zero_extend_to_width`：左侧补零；
- `pad_left`：允许位串短于端口宽度时自动补齐。

默认值应保持严格模式，避免掩盖上游端口宽度设计问题。

### 新增校验规则的实践建议

若要在现有 `validate.rs` 基础上加入面向激励或路径的新约束，推荐顺序是：

1. 先在 `check_project` 或 `check_graph` 中新增分发分支；
2. 抽取为独立 `Result<(), Diagnostic>` 函数；
3. 用诊断码与带位置的描述文字表达问题；
4. 补充“正常图通过、错误图拒绝”的双路径测试；
5. 若会影响增量性能，更新 `incremental_scope`。

**Section sources**
- [validate.rs:13-70](file://verilite-core/src/validate.rs#L13-L70)
- [validate.rs:88-107](file://verilite-core/src/validate.rs#L88-L107)
- [stimulus_vector.rs:106-162](file://verilite-core/src/stimulus_vector.rs#L106-L162)

---

## 总结

校验、激励配置与激励向量在这个仓库中承担三种不同性质的职责：

- `validate.rs` 保证网表结构合理。它不判定成败本身，而是返回完整诊断集合；只有在出现错误时，`check` 才向外表现为失败。多驱动检测和子模块端口匹配是其最贴近“常见布局缺陷”的两项能力。
- `stimulus.rs` 用实例路径统一描述时钟、复位、使能和输入的静态配置，并以可序列化结构支撑项目持久化。
- `stimulus_vector.rs` 提供面向调试和验收的人工友好向量语法，但在加载前采取严格的位宽与路径校验，不隐藏设计不一致。

与仿真器的结合集中在三个方面：**静态播种**决定 Input 和 Clock 的初始排队策略，**调度桶**决定同 tick 内 Input、Clock、Reset 的执行先后，**向量状态**为 UI 提供基准时间与信号参考。

在实际使用中，最常见的两类问题都可以回溯到这条主线：要么向量与端口宽度不一致，要么时钟、复位与仿真时间步之间的关系不符合 `eval` 与调度器的既定语义。排查时应优先看错误对象的行列信息，再对照 `InstancePath` 的方括号斜杠格式，最后核对 `period_cycles`、`primary` 和 `active_low` 三个最容易误设的参数。

[本节为总结性内容，不直接分析具体代码行，因此不列出 Section sources]