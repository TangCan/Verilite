# 数据模型：graph / netlist / logic

<cite>
**本文档引用的文件**
- [lib.rs](file://verilite-core/src/lib.rs)
- [graph.rs](file://verilite-core/src/graph.rs)
- [netlist.rs](file://verilite-core/src/netlist.rs)
- [logic.rs](file://verilite-core/src/logic.rs)
- [editor.rs](file://verilite-core/src/editor.rs)
- [lower.rs](file://verilite-core/src/lower.rs)
- [project.rs](file://verilite-core/src/project.rs)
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

本节文档面向"第一次接触 Verilite 内核"的读者，也服务于需要精确记忆字段语义的高级开发者。它聚焦于 `verilite-core` 的三层数据模型：

- **`graph.rs`**：编辑期电路图（编辑层）。`CircuitGraph` 由节点、端口、线网和布局组成，用户通过 `GraphEditor::add_node` / `connect` / `disconnect` 等命令进行可撤销编辑。
- **`netlist.rs`**：降级后的扁平化仿真视图。`FlatNetlist` 是仿真内核的唯一输入，与编辑期的 ID 完全分离。
- **`logic.rs`**：四态位与位向量。`Logic4` 表示 0/1/X/Z，`LogicVec` 提供逐位运算及逻辑非（输出恒 1 bit）。

整体数据流：**导入 → 编辑（`graph`）→ 降级（`lower`）→ 仿真（`FlatNetlist`）→ 导出**。理解这三层的边界，就能看懂整个库的运作方式。

[本节不直接分析具体源码文件，故不提供"Section sources"]

## 项目结构

`verilite-core` 位于仓库根目录下的 `verilite-core/`，其核心源码集中在 `src/` 下。本章节关心的三个文件及其相互关系如下。

```mermaid
graph TB
    subgraph "编辑层（Editable）"
        G["graph.rs<br/>CircuitGraph / Node / Port / Wire"]
        E["editor.rs<br/>GraphEditor.add_node / connect"]
    end

    subgraph "降级层（Lowering）"
        L["lower.rs<br/>lower_to_flat / FlatNodeStimulus"]
    end

    subgraph "仿真层（Flat / Read-Only）"
        N["netlist.rs<br/>FlatNetlist / Signal / FlatEndpoint"]
        S["simulator.rs（外部 crate）"]
    end

    subgraph "公共原语"
        O["logic.rs<br/>Logic4 / LogicVec"]
    end

    E --> G
    L --> G
    L --> N
    N --> O
    S --> N
    S --> O
```

**图表来源**
- [graph.rs:11-17](file://verilite-core/src/graph.rs#L11-L17)
- [netlist.rs:1-15](file://verilite-core/src/netlist.rs#L1-L15)
- [logic.rs:1-8](file://verilite-core/src/logic.rs#L1-L8)
- [lower.rs:23-36](file://verilite-core/src/lower.rs#L23-L36)
- [editor.rs:1489-1510](file://verilite-core/src/editor.rs#L1489-L1510)

### 模块导出清单

所有对外暴露的类型都通过 `lib.rs` 重新导出，调用方通常从 `verilite_core` 包名导入。

| 导出项 | 所属文件 | 用途 |
| --- | --- | --- |
| `GraphId`, `NodeId`, `WireId`, `PortId`, `FlatNodeId`, `SignalId` | graph.rs | 各类 ID 别名类型 |
| `NodeKind` | graph.rs | 节点种类枚举（31 个分支） |
| `PortKind`, `Direction`, `Edge`, `ResetKind`, `ResizeMode` | graph.rs | 端口/方向/触发沿/复位/扩展模式 |
| `PrimitiveParams` | graph.rs | 原始节点的参数载体 |
| `Node`, `Port`, `Wire` | graph.rs | 图的基本构件 |
| `CircuitGraph` | graph.rs | 单个图的容器 |
| `SubmoduleRef` | graph.rs | 子模块引用（仅含目标 GraphId） |
| `FlatNetlist`, `FlatNode`, `FlatPort`, `FlatEndpoint`, `Signal`, `NodeStimulus` | netlist.rs | 扁平仿真视图 |
| `Logic4`, `LogicVec` | logic.rs | 四态位与位向量 |
| `ClockStimulus`, `EnableStimulus`, `ResetStimulus`, `InstancePath` | stimulus.rs | 激励配置 |
| `StimulusVector` | stimulus_vector.rs | 时序激励序列 |

**章节来源**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)

## 核心组件

本节按"编辑层 → 转换层 → 仿真层"的顺序说明三套数据结构的设计意图。

### 第一层：`CircuitGraph`（编辑期图）

`CircuitGraph` 是一个**可编辑**的电路描述容器。它维护四个表：节点、端口、线和布局，以及若干自增的 ID 计数器。

关键要点：

- **ID 类型全部为无符号整型**：`GraphId`/`NodeId`/`WireId`/`PortId` 为 `u64`，`FlatNodeId`/`SignalId` 为 `u32`（见 `id_aliases_are_unsigned` 测试）。
- **名称索引不参与序列化**：`name_index` 带有 `#[serde(skip)]`，反序列化后为空，必须在加载后显式调用 `rebuild_name_index()`。
- **布局数据独立存储**：`LayoutData` 单独持有节点位置与视口缩放，便于渲染与交互。

构建图的标准三步：

1. **加节点**：`add_node(graph_id, kind, name, params)`，返回 `NodeId`。内部会按 `port_specs` 自动为该节点生成端口。
2. **连线**：`connect(graph_id, from_port, to_port)`，返回 `WireId`。`from_port` 必须是 `Out`，`to_port` 必须是 `In`；两侧宽度必须一致。
3. **断开**：`disconnect(graph_id, wire_id)`，移除某条线。

`CircuitGraph` 本身还暴露了 `new(id, name)`、`rebuild_name_index()`，以及测试中使用的内部构造辅助 `Builder`（仅测试可见）。

**章节来源**
- [graph.rs:11-17](file://verilite-core/src/graph.rs#L11-L17)
- [graph.rs:98-167](file://verilite-core/src/graph.rs#L98-L167)
- [graph.rs:169-192](file://verilite-core/src/graph.rs#L169-L192)
- [editor.rs:1489-1510](file://verilite-core/src/editor.rs#L1489-L1510)
- [editor.rs:1808-1855](file://verilite-core/src/editor.rs#L1808-L1855)

### 第二层：`FlatNetlist`（仿真消费视图）

`FlatNetlist` 是 `CircuitGraph` 经过**降级（lowering）** 后的产物，是仿真内核的唯一输入。它与编辑期图有本质区别：

| 对比维度 | `CircuitGraph`（编辑层） | `FlatNetlist`（内核层） |
| --- | --- | --- |
| ID 域 | 64 位整数，随编辑递增 | 32 位整数，由降级阶段分配 |
| 连接描述 | `HashMap<WireId, Wire>`（显式边表） | `drivers`/`loads`/`ends` 三个索引（隐式 net） |
| 是否可编辑 | 是 | 否（只读视图） |
| 信号定义 | 没有信号对象，靠线串联 | `Signal` 仅有 `width` 字段 |
| 层次信息 | `nodes` + `SubmoduleRef` | `instance_paths: HashMap<FlatNodeId, InstancePath>` |

设计动机（见注释⑦③）：**`Signal` 不含驱动信息**，驱动关系集中保存在 `drivers`（登记驱动侧节点，多驱动判据依据）、`loads`（登记被驱动端口，传播入口）和 `ends`（输出端口到 net 的正查）。这样做避免了在每次求值时重复扫描边表，也让"多驱动 = Z"的判断变得简单（`drivers.len() == 0` 表示该 net 为 Z）。

`FlatNetlist` 提供两个公开接口：`new()` 与 `has_primary_clock()`（判断是否存在 `primary: true` 的 Clock 激励）。

**章节来源**
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)

### 第三层：`Logic4` 与 `LogicVec`（四态位与向量）

`Logic4` 表示一个四位（four-state）位：`Zero`、`One`、`X`、`Z`。它实现四类布尔运算，规则来自 IEEE 1364：

- `and`：查 `AND` 查表；`Zero & X == Zero`（短路特性）。
- `or`：查 `OR` 查表；`One or X == One`。
- `xor`：查 `XOR` 查表；任何含 `X` 或 `Z` 的结果均为 `X`。
- `not`：按位取反；IEEE 1364 规定 `~Z = X`。
- `is_known()`：仅在值为 `Zero`/`One` 时为真。

`LogicVec` 是按 LSB 优先（`bits[0]` 为最低位）的四态位向量，内部用 `SmallVec<[Logic4; 64]>` 存储：小向量存栈上，大于 64 位自动 spill 到堆。

提供的方法族：

| 方法 | 参数 | 返回值 | 行为 |
| --- | --- | --- | --- |
| `from_bits(bits)` | `SmallVec<[Logic4; 64]>` | `Self` | 以传入长度作为 width |
| `from_slice(bits)` | `&[Logic4]` | `Self` | 便捷包装 |
| `filled(width, bit)` | `u32`, `Logic4` | `Self` | 填充同值向量 |
| `and(other)` | `&Self` | `Self` | 逐位与，宽度不等时 panic |
| `or(other)` | `&Self` | `Self` | 逐位或，宽度不等时 panic |
| `xor(other)` | `&Self` | `Self` | 逐位异或，宽度不等时 panic |
| `not()` | — | `Self` | 逐位取反 |
| `logic_not()` | — | `Self` | **逻辑非**，输出恒 1 bit：确定为零→1，确定非零→0，否则 x |

注意：`resize`、`slice`、`shl`、`shr`、`equals`、`get`、`set` 这些名字在当前代码库中**并不存在**于 `LogicVec` 上——它们对应的是图节点 `Resize`、`Slice`、`Shl`、`Shr`、`Eq`/`Neq` 在图中的表达，以及编辑器中的 `set_input`。这是初学者最容易混淆的点，详见后文"常见错误"。

**章节来源**
- [logic.rs:1-170](file://verilite-core/src/logic.rs#L1-L170)
- [logic.rs:249-266](file://verilite-core/src/logic.rs#L249-L266)

## 架构总览

下图展示数据模型在整个生命周期中的流转，以及各层的职责边界。

```mermaid
flowchart LR
    A["Verilog 源 / JSON 工程"] --> B["frontend/import<br/>AST 构建"]
    B --> C["Project 加载<br/>多个 CircuitGraph"]
    C --> D["GraphEditor<br/>add_node / connect / disconnect"]
    D --> E["validate.rs<br/>约束校验"]
    E --> F["lower.rs<br/>lower_to_flat"]
    F --> G["FlatNetlist<br/>drivers / loads / ends"]
    G --> H["simulator 调度<br/>per-cycle 求值"]
    H --> I["波形导出 VCD / CSV"]
    I --> J["emit.rs<br/>Verilog 导出"]

    style C fill:#fff,stroke:#333
    style G fill:#eee,stroke:#333
    style H fill:#f9f9f9,stroke:#333
```

**图表来源**
- [lower.rs:23-36](file://verilite-core/src/lower.rs#L23-L36)
- [netlist.rs:1-15](file://verilite-core/src/netlist.rs#L1-L15)

### 降级的关键约束

`lower_to_flat(project, root)` 的签名要求两个入参：完整的 `Project`（包含全部 `CircuitGraph`）与根图 ID。它的核心流程是：

1. 遍历实例图并建立路径映射（`instance_paths`）。
2. 将每个 `CircuitGraph` 折叠成 `FlatNode`（`flat_node`），并把子模块边界转换为 `Boundary` 类型的 `PrimitiveParams`。
3. 用 `union` 把相连端点归到同一个 net（带并查集式的查找压缩 `find`）。
4. 填充 `drivers`/`loads`/`ends` 三个索引。
5. 根据 `StimulusConfig` 回填 `stimulus`（`fill_stimulus`）。
6. 检测时钟边界未连线并产生 `ClockBoundaryUnconnected` 诊断。
7. 拒绝循环实例化与未知根节点。

**章节来源**
- [lower.rs:23-36](file://verilite-core/src/lower.rs#L23-L36)
- [lower.rs:78-136](file://verilite-core/src/lower.rs#L78-L136)
- [lower.rs:232-289](file://verilite-core/src/lower.rs#L232-L289)

## 详细组件分析

### `graph.rs`：图数据模型

#### 类型体系

```mermaid
classDiagram
    class CircuitGraph {
        +GraphId id
        +String name
        +HashMap~NodeId,Node~ nodes
        +HashMap~WireId,Wire~ wires
        +HashMap~PortId,Port~ ports
        +LayoutData layout
        +HashMap~String,NodeId~ name_index
        +u64 next_node_id
        +u64 next_wire_id
        +u64 next_port_id
        +new(id, name) Self
        +rebuild_name_index() void
    }

    class Node {
        +NodeKind kind
        +String name
        +SmallVec~[PortId,8]~ ports
        +PrimitiveParams params
    }

    class Port {
        +NodeId node
        +String name
        +Direction direction
        +u32 width
        +PortKind kind
    }

    class Wire {
        +(NodeId,PortId) from
        +(NodeId,PortId) to
        +u32 width
    }

    class PrimitiveParams {
        <<enum>>
        None
        Const(LogicVec)
        Lut{n_inputs, table}
        Dff{edge, reset, enable, init, reset_value}
        Boundary{port_kind}
        Slice{msb, lsb}
        Concat{widths}
        Resize{target_width, mode}
        Bram{depth, width}
        Dsp{width}
    }

    class SubmoduleRef {
        +GraphId graph
    }

    CircuitGraph --> Node : "拥有"
    CircuitGraph --> Wire : "拥有"
    CircuitGraph --> Port : "拥有"
    Node --> Port : "端口列表"
    Node --> PrimitiveParams : "参数"
    Node --> SubmoduleRef : "子模块引用"
```

**图表来源**
- [graph.rs:98-167](file://verilite-core/src/graph.rs#L98-L167)

#### `NodeKind` 分支一览

`NodeKind` 共 **31 个变体**，分为几组：

| 类别 | 成员 |
| --- | --- |
| 特殊节点 | `Input`, `Output`, `Const`, `Clock`, `Reset`, `Enable` |
| 存储 | `Dff`, `Bram`, `Dsp` |
| 查找表 | `Lut` |
| 算术 | `Add`, `Sub`, `Mul` |
| 逻辑门 | `And`, `Or`, `Xor`, `Not`, `LogicNot` |
| 数据通路 | `Mux`, `Slice`, `Concat`, `Resize`, `Shl`, `Shr` |
| 比较 | `Eq`, `Neq`, `Lt`, `Le`, `Gt`, `Ge` |
| 层次 | `Submodule(SubmoduleRef)` |

值得注意的是，`Not`（按位非）与 `LogicNot`（逻辑非，输出 1 bit）是两个不同节点——这恰好对应 `LogicVec::not()` 与 `LogicVec::logic_not()` 的差异。

#### 构建图的实战路径

真正的图构建发生在 `GraphEditor` 上。以下是典型的顺序调用链。

```mermaid
sequenceDiagram
    participant User as "调用方"
    participant Editor as "GraphEditor"
    participant Project as "Project"
    participant Graph as "CircuitGraph"

    User->>Editor: add_node(graph, kind, name, params)
    Editor->>Editor: port_specs(...) 生成端口规格
    Editor->>Editor: make_ports(...) 生成 Port + 分配 PortId
    Editor->>Project: commit(EditCommand::AddNode)
    Project->>Graph: 写入 nodes + ports + 更新 next_*_id
    Editor-->>User: Ok(NodeId)

    User->>Editor: connect(graph, (a, pa), (b, pb))
    Editor->>Graph: 校验 pa.node == a
    Editor->>Editor: 记录 EditCommand::Connect
    Editor->>Graph: 写入 wires
    Editor-->>User: Ok(WireId)

    User->>Editor: disconnect(graph, wire_id)
    Editor->>Graph: 写入 wires 删除
```

**图表来源**
- [editor.rs:1489-1510](file://verilite-core/src/editor.rs#L1489-L1510)
- [editor.rs:1808-1855](file://verilite-core/src/editor.rs#L1808-L1855)

**章节来源**
- [graph.rs:98-167](file://verilite-core/src/graph.rs#L98-L167)
- [graph.rs:254-328](file://verilite-core/src/graph.rs#L254-L328)
- [editor.rs:1489-1510](file://verilite-core/src/editor.rs#L1489-L1510)
- [editor.rs:1808-1855](file://verilite-core/src/editor.rs#L1808-L1855)

### `netlist.rs`：扁平化网表

#### 数据结构一览

```mermaid
classDiagram
    class FlatNetlist {
        +HashMap~FlatNodeId,FlatNode~ nodes
        +HashMap~SignalId,Signal~ signals
        +HashMap~SignalId,Vec~FlatNodeId~~ drivers
        +HashMap~SignalId,Vec~FlatEndpoint~~ loads
        +HashMap~FlatEndpoint,SignalId~ ends
        +HashMap~FlatNodeId,InstancePath~ instance_paths
        +HashMap~InstancePath,NodeStimulus~ stimulus
        +new() Self
        +has_primary_clock() bool
    }

    class FlatNode {
        +NodeKind kind
        +PrimitiveParams params
        +Vec~FlatPort~ ports
    }

    class FlatPort {
        +String name
        +u32 width
        +PortKind kind
        +Direction direction
    }

    class FlatEndpoint {
        +FlatNodeId node
        +u8 port
    }

    class Signal {
        +u32 width
    }

    class NodeStimulus {
        <<enum>>
        Clock{period_cycles, primary, running}
        Reset{active_low, value}
        Enable{value}
        Input(LogicVec)
    }

    FlatNetlist --> FlatNode : "按节点 ID 索引"
    FlatNetlist --> Signal : "按 net ID 索引"
    FlatNetlist --> FlatEndpoint : "正查端点所在 net"
    FlatNetlist --> NodeStimulus : "按实例路径索引"
    FlatNode --> FlatPort : "端口列表"
```

**图表来源**
- [netlist.rs:16-84](file://verilite-core/src/netlist.rs#L16-L84)

#### 与 `CircuitGraph` 的转换契约

| 维度 | `CircuitGraph` | `FlatNetlist` |
| --- | --- | --- |
| 节点条目 | `HashMap<NodeId, Node>` | `HashMap<FlatNodeId, FlatNode>` |
| 端口条目 | `HashMap<PortId, Port>` | 内嵌于 `FlatNode.ports` |
| 连接 | `HashMap<WireId, Wire>` | 由 `drivers`/`loads`/`ends` 三者组合描述 |
| 子模块 | `SubmoduleRef.graph` | 拆成 `Boundary` + 顶层 net 合并 |
| 信号 | 无 | `HashMap<SignalId, Signal>`（仅 width） |
| 层次 | 无（需自行遍历） | `instance_paths` 给出每个节点的实例路径 |

**转换约束**：

1. **ID 域隔离**：`FlatNodeId` 与 `NodeId` 互不兼容，防止误用。
2. **Signal 不含驱动**：驱动信息仅存在于 `drivers`（§7.5 多驱动判据）。
3. **传播入口唯一**：`loads` 是 `propagate_downstream` 的唯一入口。
4. **端点正查**：`ends` 用于输出端口写回。
5. **边界净网处理**：未连线的时钟边界会产生 `ClockBoundaryUnconnected` 警告。

**章节来源**
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)
- [lower.rs:78-136](file://verilite-core/src/lower.rs#L78-L136)

### `logic.rs`：四态位与向量

#### `Logic4` 运算表

```mermaid
flowchart TD
    Start([Logic4 运算]) --> Select{"操作数?"}
    Select -->|"Zero 行"| ZeroRow["AND=Zero<br/>OR=Zero/One/X/Z<br/>XOR=Zero/One/X/Z"]
    Select -->|"One 行"| OneRow["AND=Zero/One/X/Z<br/>OR=One(恒定)<br/>XOR=Zero/One/X/Z"]
    Select -->|"X 行"| XRow["AND=Zero/X(恒定)<br/>OR=One/X(恒定)<br/>XOR=X(恒定)"]
    Select -->|"Z 行"| ZRow["AND=Zero(恒定)<br/>OR=One/X(恒定)<br/>XOR=X(恒定)"]
    ZeroRow --> End([结果])
    OneRow --> End
    XRow --> End
    ZRow --> End
```

**图表来源**
- [logic.rs:22-57](file://verilite-core/src/logic.rs#L22-L57)

#### `LogicVec` 方法速查

| 方法 | 签名要点 | 副作用 / 前置条件 |
| --- | --- | --- |
| `from_bits` | `(SmallVec<[Logic4; 64]>) -> Self` | 以 `bits.len()` 推导 width |
| `from_slice` | `(&[Logic4]) -> Self` | 便捷封装 |
| `filled` | `(u32, Logic4) -> Self` | 生成全同值向量 |
| `and` | `(&Self) -> Self` | width 不等则 `assert_eq!` 失败 |
| `or` | `(&Self) -> Self` | 同上 |
| `xor` | `(&Self) -> Self` | 同上 |
| `not` | `() -> Self` | 逐位取反 |
| `logic_not` | `() -> Self` | 输出恒 1 bit：全零 → One，有确定非零 → Zero，否则 X |

**重要约定**：`bits[0]` 是最低位（LSB），`bits[width - 1]` 是最高位。这一约定贯穿所有切片、移位与 resize 的语义。

**章节来源**
- [logic.rs:1-170](file://verilite-core/src/logic.rs#L1-L170)
- [logic.rs:221-266](file://verilite-core/src/logic.rs#L221-L266)

## 依赖关系分析

```mermaid
graph LR
    lib["lib.rs<br/>pub use 聚合"] --> g["graph.rs"]
    lib --> n["netlist.rs"]
    lib --> l["logic.rs"]
    lib --> e["editor.rs"]
    lib --> low["lower.rs"]

    e --> g
    e --> project["project.rs"]
    low --> g
    low --> n
    low --> project
    n --> l
    n --> g
    g --> l
```

**图表来源**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)
- [graph.rs:5-7](file://verilite-core/src/graph.rs#L5-L7)
- [netlist.rs:11-14](file://verilite-core/src/netlist.rs#L11-L14)
- [editor.rs:1-5](file://verilite-core/src/editor.rs#L1-L5)

### 依赖方向解析

- **单向依赖**：`editor.rs` 依赖 `graph.rs` 与 `project.rs`，从不反向依赖 `netlist.rs`。
- **降级桥梁**：`lower.rs` 同时读取 `graph.rs` 的输出并写入 `netlist.rs`，是唯一跨两层的通道。
- **公共原语下沉**：`logic.rs` 被 `graph.rs`、`netlist.rs`、`editor.rs` 共同使用，处于依赖树的底部。
- **无环结构**：各模块之间不存在循环 import。

**章节来源**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)

## 性能考量

- **`SmallVec<[Logic4; 64]>` 的栈上短向量优化**：小于等于 64 位的向量直接存放在 `LogicVec` 对象内，避免堆分配；超过阈值才 spill 到堆（`wide_vec_spills_to_heap` 测试覆盖）。对仿真主循环而言，这意味着绝大多数小向量不会产生额外堆开销。
- **`FlatNetlist` 的三个索引替代边表扫描**：将驱动/负载/端点的查找从 `O(E)` 降到 `O(1)`，使得每 cycle 的传播只在 `loads` 上迭代，代价是降低阶段的多份冗余拷贝。
- **`CircuitGraph::rebuild_name_index` 为 `O(N)`**：应在批量修改节点后再调用一次，而不是每次查询都重建。
- **`CircuitGraph` 的 `name_index` 不参与序列化**：反序列化后为空，加载后必须手动重建，否则会丢失名称到 ID 的反向查找能力。

[本节为通用指导，不直接分析具体源码片段，故不提供"Section sources"]

## 故障排查指南

### 常见问题一：误把 `resize`/`slice`/`shl`/`shr` 当作 `LogicVec` 方法

**现象**：代码编译报错 `no method named 'resize' found for struct 'LogicVec'`。

**原因**：这三个名字对应的是图中 `NodeKind::Resize`、`Slice`、`Shl`、`Shr` 节点，而非向量上的运算符。

**正确做法**：
- 若要在**运行时**改变位宽，插入 `Resize` / `Slice` / `Shl` / `Shr` 节点并用 `connect` 连线。
- 若在**编辑期**只需 `LogicVec` 的位级运算，使用 `and`/`or`/`xor`/`not`/`logic_not`。

**相关测试**：`t2_06_resize.rs`、`t3_20_roundtrip_suite.rs` 展示了通过图节点表达 resize/slice/shl/shr 的完整写法。

**章节来源**
- [logic.rs:105-133](file://verilite-core/src/logic.rs#L105-L133)
- [graph.rs:56-97](file://verilite-core/src/graph.rs#L56-L97)

### 常见问题二：`LogicVec` 宽度不匹配导致 panic

**现象**：运行期断言失败，消息为 `LogicVec operand width mismatch`。

**原因**：`and`/`or`/`xor` 的 `binary` 辅助使用 `assert_eq!(self.width, other.width, ...)`，宽度不等即 panic。

**修复建议**：
1. 在运算前用 `Resize` 节点统一宽度（`ResizeMode::ZeroExtend` / `SignExtend` / `Truncate`）。
2. 或用 `filled` 生成对齐的常量向量。
3. 用 `assert` 或单元测试先验证书宽度。

**相关测试**：`and_rejects_unequal_width`、`or_rejects_unequal_width`、`xor_rejects_unequal_width`。

**章节来源**
- [logic.rs:105-109](file://verilite-core/src/logic.rs#L105-L109)
- [logic.rs:268-282](file://verilite-core/src/logic.rs#L268-L282)

### 常见问题三：`logic_not` 与 `not` 混淆

**现象**：期望得到单比特结果，却得到与原向量等长的结果。

**原因**：`not()` 是**按位取反**（宽度不变），而 `logic_not()` 才是 **IEEE 逻辑非**（输出恒 1 bit：全零 → One，有确定非零 → Zero，否则 X）。

**判定要点**：若后续接比较运算，应使用 `logic_not()`；若要逐位翻转，应使用 `not()`。

**章节来源**
- [logic.rs:128-150](file://verilite-core/src/logic.rs#L128-L150)
- [logic.rs:249-258](file://verilite-core/src/logic.rs#L249-L258)

### 常见问题四：`connect` 报 "port does not belong to node"

**现象**：`connect` 返回 `EditError`，提示某个端口不属于指定节点。

**原因**：传入的 `(node_id, port_id)` 元组中，`port_id` 对应的 `Port.node` 不等于 `node_id`。`connect` 会做这一自洽校验。

**排查步骤**：
1. 确认端口是用 `add_node` 自动生成的（`port_specs` 决定端口名），而非手工拼字符串。
2. 确认 `from` 端口的 `Direction` 为 `Out`，`to` 端口的 `Direction` 为 `In`。
3. 若调用了 `update_node` 修改了端口规格，旧端口的 `PortId` 可能已失效，需重新取得。

**章节来源**
- [editor.rs:1808-1836](file://verilite-core/src/editor.rs#L1808-L1836)
- [editor.rs:2797-2838](file://verilite-core/src/editor.rs#L2797-L2838)

### 常见问题五：反序列化后 `name_index` 为空

**现象**：从 JSON 恢复 `CircuitGraph` 后，通过名称查找节点失败。

**原因**：`name_index` 标注了 `#[serde(skip)]`，不参与序列化与反序列化。

**修复**：反序列化后调用 `rebuild_name_index()`。`rebuild_name_index_after_load` 测试覆盖了这一流程。

**章节来源**
- [graph.rs:169-192](file://verilite-core/src/graph.rs#L169-L192)
- [graph.rs:410-417](file://verilite-core/src/graph.rs#L410-L417)

### 常见问题六：`LogicVec` JSON 反序列化失败

**现象**：`from_str::<LogicVec>(...)` 返回错误，消息为 `LogicVec: width does not match bits length`。

**原因**：`TryFrom<LogicVecRaw>` 要求 `raw.bits.len() == raw.width`，两者不等时报错。空向量但 `width > 0` 同样报错。

**修复**：保证 `bits` 数组长度与 `width` 严格一致；JSON 载荷可通过 `serde_json` 序列化/反序列化双向往返验证（`logicvec_json_form` 测试）。

**章节来源**
- [logic.rs:70-83](file://verilite-core/src/logic.rs#L70-L83)
- [logic.rs:313-318](file://verilite-core/src/logic.rs#L313-L318)

### 常见问题七：X/Z 传播误用

**现象**：仿真结果出现大量 `X`，但设计本身应当输出确定值。

**根源机制**：
- `XOR` 表中只要任一操作数为 `X`/`Z`，结果就是 `X`（`XOR` 表全 `X` 行）。
- `NOT` 对 `X`/`Z` 都返回 `X`。
- `AND` 的 `Zero & X == Zero`（短路），`OR` 的 `One or X == One`（短路）——**短路特性不能滥用**，`X` 在某些位置会被"提前吞掉"。

**排查建议**：
1. 先用 `is_known()` 打印参与运算的各比特的确定性，定位首个变为 `X` 的位置。
2. 检查是否有悬空的三态线：`FlatNetlist.drivers` 为空（`len() == 0`）的 net 语义为 `Z`，会被下游视为高阻。
3. 检查时钟边界是否未连线——降级阶段会发出 `ClockBoundaryUnconnected` 诊断。

**章节来源**
- [logic.rs:22-57](file://verilite-core/src/logic.rs#L22-L57)
- [netlist.rs:52-56](file://verilite-core/src/netlist.rs#L52-L56)
- [lower.rs:56-77](file://verilite-core/src/lower.rs#L56-L77)

## 结论

`verilite-core` 的数据模型围绕"编辑不可变、仿真不可写"这一明确分层展开：

- `CircuitGraph` 是可编辑的编辑期图，通过 `GraphEditor` 的命令式 API（`add_node`/`connect`/`disconnect`）安全地变更，配合 `EditCommand` 历史实现撤销重放。
- `FlatNetlist` 是降级阶段的只读快照，用 `drivers`/`loads`/`ends` 三个索引替代边表扫描，把连接成本摊平到降低阶段。
- `Logic4`/`LogicVec` 是贯穿全栈的四态原语，其按位/逻辑非的差异与短路特性决定了仿真结果的确定性。

对初学者的建议：**先掌握 `Logic4` 的查表规则与 `LogicVec` 的 LSB 约定，再理解 `CircuitGraph` 的三步构建法，最后看 `lower_to_flat` 如何把这两者合并成仿真视图**。对高级开发者的提醒：**不要把 `resize`/`slice`/`shl`/`shr`/`equals` 当成 `LogicVec` 的方法**——它们是 `NodeKind` 分支，必须通过图节点建模。

[本节为总结性内容，不直接分析具体源码，故不提供"Section sources"]