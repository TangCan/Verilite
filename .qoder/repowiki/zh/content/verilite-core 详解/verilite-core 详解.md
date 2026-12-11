# verilite-core 详解

<cite>
**本文档引用的文件**
- [lib.rs](file://verilite-core/src/lib.rs)
- [Cargo.toml](file://verilite-core/Cargo.toml)
- [graph.rs](file://verilite-core/src/graph.rs)
- [logic.rs](file://verilite-core/src/logic.rs)
- [netlist.rs](file://verilite-core/src/netlist.rs)
- [editor.rs](file://verilite-core/src/editor.rs)
- [project.rs](file://verilite-core/src/project.rs)
- [lower.rs](file://verilite-core/src/lower.rs)
- [naming.rs](file://verilite-core/src/naming.rs)
- [validate.rs](file://verilite-core/src/validate.rs)
- [stimulus.rs](file://verilite-core/src/stimulus.rs)
- [stimulus_vector.rs](file://verilite-core/src/stimulus_vector.rs)
- [diag.rs](file://verilite-core/src/diag.rs)
- [layout.rs](file://verilite-core/src/layout.rs)
- [error.rs](file://verilite-core/src/error.rs)
</cite>

## 目录

1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [组件详细分析](#组件详细分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能考量](#性能考量)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)
10. [附录](#附录)

## 简介

`verilite-core` 是整个 Verilite 项目的“数据模型内核”：它定义了电路图的节点、端口、边、信号、子模块引用，提供图编辑 API（含撤销/重做）、将设计降级为仿真内核可消费的扁平网表、工程保存与 JSON 加载、激励配置、名称与标识符规则，以及不变量校验。它是 `verilite-frontend`（前端词法/语法/展开）、`verilite-sim`（仿真器）、`verilite-emit`（Verilog 导出）、`verilite-app`（桌面 UI）共同依赖的唯一共享基础层。

本 crate 通过 `Cargo.toml` 暴露的依赖极其克制——仅 `thiserror`、`serde`、`serde_json`、`smallvec`——这意味着上层必须通过本 crate 提供的类型与 API 进行交互，而不直接访问内部结构，从而保证了跨 crate 的类型契约稳定。

**Section sources**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)
- [Cargo.toml:1-12](file://verilite-core/Cargo.toml#L1-L12)

## 项目结构

crate 采用按职责划分的扁平模块组织方式，每个 `.rs` 文件承担一个清晰语义领域：

```mermaid
graph TB
    subgraph "公开对外层 (lib.rs)"
        REEXPORT["pub use 重导出<br/>统一 API 面"]
    end

    subgraph "数据建模层"
        GRAPH["graph.rs<br/>CircuitGraph / Node / Port / Wire<br/>NodeKind / PrimitiveParams"]
        LOGIC["logic.rs<br/>Logic4 / LogicVec"]
        NETLIST["netlist.rs<br/>FlatNetlist / FlatNode / Signal"]
        STIMULUS["stimulus.rs<br/>StimulusConfig / InstancePath"]
        STIMV["stimulus_vector.rs<br/>StimulusVector"]
        LAYOUT["layout.rs<br/>LayoutData / auto_layout"]
    end

    subgraph "编辑与项目管理层"
        EDITOR["editor.rs<br/>GraphEditor / CommandHistory"]
        PROJECT["project.rs<br/>Project / LoadedProject"]
        NAME["naming.rs<br/>命名规则"]
    end

    subgraph "降级与校验层"
        LOWER["lower.rs<br/>lower_to_flat"]
        VALIDATE["validate.rs<br/>check_all / check"]
    end

    subgraph "错误与诊断"
        ERROR["error.rs<br/>LoadError / LowerError / EditError"]
        DIAG["diag.rs<br/>Diagnostic / Severity / DiagCode"]
    end

    REEXPORT --> GRAPH
    REEXPORT --> LOGIC
    REEXPORT --> NETLIST
    REEXPORT --> EDITOR
    REEXPORT --> PROJECT
    REEXPORT --> LOWER
    REEXPORT --> NAME
    REEXPORT --> VALIDATE
    REEXPORT --> STIMULUS
    REEXPORT --> STIMV
    EDITOR --> PROJECT
    EDITOR --> VALIDATE
    LOWER --> NETLIST
    LOWER --> STIMULUS
    PROJECT --> VALIDATE
```

**图表来源**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)
- [editor.rs:1-30](file://verilite-core/src/editor.rs#L1-L30)
- [lower.rs:1-30](file://verilite-core/src/lower.rs#L1-L30)

**Section sources**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)
- [Cargo.toml:1-12](file://verilite-core/Cargo.toml#L1-L12)

## 核心组件

本节对公共 API 面做索引式说明。所有对外符号均在 `lib.rs` 中通过 `pub use` 集中重导出，调用方应始终从 crate 根导入。

| 模块 | 公开符号 | 用途 |
| --- | --- | --- |
| `graph` | `CircuitGraph`, `Node`, `Port`, `Wire`, `SubmoduleRef` | 有向图、节点、端口、连线、子模块引用 |
| `graph` | `GraphId`, `NodeId`, `PortId`, `WireId`, `SignalId`, `FlatNodeId` | ID 类型 |
| `graph` | `NodeKind`, `PortKind`, `Direction`, `Edge`, `ResetKind`, `ResizeMode` | 枚举常量 |
| `graph` | `PrimitiveParams` | 节点参数代数 |
| `logic` | `Logic4`, `LogicVec` | 四态位与位向量 |
| `netlist` | `FlatNetlist`, `FlatNode`, `FlatPort`, `FlatEndpoint`, `Signal`, `NodeStimulus` | 仿真平面视图 |
| `editor` | `GraphEditor`, `CommandHistory`, `Change`, `EntityRef`, `EditCommand`, `PortSpec` | 编辑与撤销栈 |
| `project` | `Project`, `LoadedProject` | 多图容器与持久化结果 |
| `lower` | `lower_to_flat`, `clock_boundary_warnings` | 降级入口与边界警告 |
| `naming` | `node_port_name`, `root_source_port_name`, `boundary_port_name`, `emission_order`, `is_legal_identifier`, `is_reserved` | 命名规则 |
| `stimulus` | `StimulusConfig`, `ClockStimulus`, `ResetStimulus`, `EnableStimulus`, `InstancePath`, `RemovedInstanceKey` | 激励配置 |
| `stimulus_vector` | `StimulusVector`, `StimulusEvent`, `VectorError` | UTF-8 激励向量 |
| `layout` | `auto_layout`, `Viewport`, `Bookmark`, `LayoutData`, `LAYOUT_COLUMN_SPACING`, `LAYOUT_ROW_SPACING` | 布局 |
| `diag` | `Diagnostic`, `Severity`, `DiagCode`, `SourceLoc` | 诊断 |
| `error` | `EditError`, `LoadError`, `LowerError` | 错误类型 |

**Section sources**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)

## 架构总览

下图展示了从用户工程到仿真运行的完整数据流转，`core` 位于中心枢纽位置。

```mermaid
flowchart LR
    FE["verilite-frontend<br/>解析 / 展开 elaborate"]
    CORE["verilite-core<br/>graph / editor / lower / project"]
    SIM["verilite-sim<br/>scheduler / prim / simulator"]
    EMIT["verilite-emit<br/>emit_verilog"]
    APP["verilite-app<br/>UI / bridge"]

    FE --> CORE
    APP --> CORE
    CORE --> SIM
    CORE --> EMIT
    APP --> SIM
```

**图表来源**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)
- [editor.rs:1-30](file://verilite-core/src/editor.rs#L1-L30)
- [lower.rs:1-30](file://verilite-core/src/lower.rs#L1-L30)

### 层级职责

- **frontend**：负责 Verilog 词法/语法解析与高层 AST 展开，产出顶层图；不包含图编辑或降级逻辑。
- **core**：唯一维护电路图的权威形式（`CircuitGraph`），提供编辑 API、不变量校验、JSON 持久化、降级为 `FlatNetlist`。
- **sim**：消费 `FlatNetlist`，驱动事件调度与原语求值；不反向持有 `CircuitGraph`。
- **emit**：从 `Project` 生成 Verilog 文本，复用 `naming` 的端口/源命名顺序。
- **app**：把 UI 手势映射为 `GraphEditor` 命令，并通过桥接层与 `sim` 交互。

**Section sources**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)

## 组件详细分析

### 数据模型：graph.rs（CircuitGraph 及其组成）

`graph.rs` 定义了整个系统的“事实真相”。它是一个有向多图，每张图包含若干节点、连线和端口，并附带布局数据。

```mermaid
classDiagram
    class CircuitGraph {
        +u64 id
        +String name
        +HashMap~NodeId,Node~ nodes
        +HashMap~WireId,Wire~ wires
        +HashMap~PortId,Port~ ports
        +LayoutData layout
        +HashMap~String,NodeId~ name_index
        +u64 next_node_id
        +u64 next_wire_id
        +u64 next_port_id
        +new(id, name)
        +rebuild_name_index()
    }

    class Node {
        +NodeKind kind
        +String name
        +SmallVec~PortId~ ports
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

    class SubmoduleRef {
        +GraphId graph
    }

    class NodeKind {
        Input
        Output
        Const
        Clock
        Reset
        Enable
        Dff
        Bram
        Dsp
        Lut
        Add
        Sub
        And
        Or
        Xor
        Not
        LogicNot
        Mux
        Slice
        Concat
        Resize
        Mul
        Shl
        Shr
        Eq
        Neq
        Lt
        Le
        Gt
        Ge
        Submodule(ref)
    }

    class PrimitiveParams {
        None
        Const(LogicVec)
        Lut(n_inputs, table)
        Dff(edge, reset, enable, init, reset_value)
        Boundary(port_kind)
        Slice(msb, lsb)
        Concat(widths)
        Resize(target_width, mode)
        Bram(depth, width)
        Dsp(width)
    }

    CircuitGraph --> Node : contains
    CircuitGraph --> Wire : contains
    CircuitGraph --> Port : contains
    Node --> NodeKind : has
    Node --> PrimitiveParams : has
    NodeKind --> SubmoduleRef : Submodule(ref)
```

**图表来源**
- [graph.rs:1-200](file://verilite-core/src/graph.rs#L1-L200)
- [graph.rs:200-260](file://verilite-core/src/graph.rs#L200-L260)

#### 关键类型说明

- **ID 类型**：`GraphId`、`NodeId`、`WireId`、`PortId` 均为 `u64`，在编辑期有效；`SignalId`、`FlatNodeId` 为 `u32`，由降级阶段分配，二者**不在同一域**。
- **`NodeKind`**：节点种类枚举，是新增节点类型时最先需要补齐的位置之一。
- **`PrimitiveParams`**：节点参数的代数，`None`/`Const`/`Lut`/`Dff`/`Boundary`/`Slice`/`Concat`/`Resize`/`Bram`/`Dsp`。新增节点时若需要额外状态则需在此扩展。
- **`CircuitGraph`**：图本身。`name_index` 带 `#[serde(skip)]`，仅内存索引，每次加载后由 `rebuild_name_index()` 重建；`next_*_id` 是自增分配器。
- **`SubmoduleRef`**：子模块仅引用目标 `GraphId`，真实图在 `Project.graphs` 中按 ID 查找。

**Section sources**
- [graph.rs:1-260](file://verilite-core/src/graph.rs#L1-L260)

### 数据模型：logic.rs（四态位与位向量）

四态值是数字设计的核心抽象：`Zero`、`One`、`X`、`Z`。运算通过查表实现，遵循 IEEE 1364 语义。

```mermaid
flowchart TD
    Start(["Logic4::and/or/xor/not"]) --> Table["查表 AND/OR/XOR/NOT"]
    Table --> Result{"输入确定?"}
    Result -->|"全 0/1"| Known["返回确定值 Zero/One"]
    Result -->|"出现 X/Z"| Unknown["返回 X"]
    Result -->|"Z 参与且非 not"| Zout["返回 Z"]
    Known --> End(["结束"])
    Unknown --> End
    Zout --> End
```

**图表来源**
- [logic.rs:1-120](file://verilite-core/src/logic.rs#L1-L120)

#### `Logic4` 与 `LogicVec`

- `Logic4`：`and`/`or`/`xor`/`not`/`is_known`。注意 `not` 的行为与 `&` 不同——`~z = x`。
- `LogicVec`：位串以 LSB 在前存储（`bits[0]` 为最低位），宽度固定。`from_bits`/`from_slice`/`filled` 构造；`and`/`or`/`xor`/`not`/`logic_not` 运算。
- `logic_not` 语义：输出恒 1 bit；逻辑非零 → `0`，逻辑为零 → `1`，否则 → `x`。
- 序列化带有 `try_from = "LogicVecRaw"` 保护，`width != bits.len()` 时反序列化失败。

**Section sources**
- [logic.rs:1-200](file://verilite-core/src/logic.rs#L1-L200)

### 数据模型：netlist.rs（供仿真内核消费的扁平视图）

降级产物 `FlatNetlist` 是仿真内核的**唯一输入**。它丢弃了原始图的层次与 ID，只保留拓扑关系。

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
        +new()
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

    class Signal {
        +u32 width
    }

    class FlatEndpoint {
        +FlatNodeId node
        +u8 port
    }

    class NodeStimulus {
        <<union>>
        Clock(period_cycles, primary, running)
        Reset(active_low, value)
        Enable(value)
        Input(LogicVec)
    }

    FlatNetlist --> FlatNode : holds
    FlatNetlist --> Signal : holds
    FlatNetlist --> FlatEndpoint : indexes
    FlatNetlist --> NodeStimulus : holds
    FlatNode --> FlatPort : lists
```

**图表来源**
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)

#### 设计要点

- `drivers`：`len() == 0` 表示该 net 悬空为 Z；`len() > 1` 即为**多驱动冲突**（需求 §7.5）。
- `loads`：传播唯一入口（`propagate_downstream`）。
- `ends`：输出端点 → 所在 net，供节点求值后写回。
- `instance_paths`：节点实例路径，与 `StimulusConfig` 的键同域。
- `has_primary_clock`：是否存在 `primary: true` 的 Clock 激励，决定时钟是否产生沿。

**Section sources**
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)

### 编辑器：editor.rs（GraphEditor、CommandHistory、撤销栈深度）

编辑器提供面向用户的图修改能力，并自动维护撤销/重做历史。

```mermaid
sequenceDiagram
    participant App as "应用层"
    participant Editor as "GraphEditor"
    participant History as "CommandHistory"
    participant Project as "Project"
    participant Validate as "validate"

    App->>Editor: add_node(graph, kind, name, params)
    Editor->>Editor: make_ports(port_specs(...))
    Editor->>Editor: commit(EditCommand::AddNode, Change::NodeAdded)
    Editor->>Validate: check_incremental(project, change)
    Validate-->>Editor: diagnostics
    Editor->>History: push(Box<dyn Command>)
    History->>History: undo.pop_front(max_depth)
    Editor-->>App: Ok(node_id)
```

**图表来源**
- [editor.rs:90-160](file://verilite-core/src/editor.rs#L90-L160)
- [editor.rs:1500-1545](file://verilite-core/src/editor.rs#L1500-L1545)

#### 关键成员

- **`GraphEditor`**：对 `Project` 的借用可变引用，外加对撤销栈、当前 revision 编号与诊断向量的借用。
- **`CommandHistory`**：双向队列 `(undo, redo)`。`push` 时会清空 redo 栈，并把 `undo` 长度截断到 `max_depth`——这是撤销栈深度限制的实现处（默认 100 层）。
- **`Change`**：轻量增量变更描述，用于**增量校验**（不调用全量 `check_all`），例如 `NodeAdded`、`WireRemoved`、`SubgraphDeleted`、`Encapsulated` 等。
- **`EntityRef`**：撤销操作定位实体的句柄（Node/Wire/Port/Graph）。
- **`Command` trait**：`apply` / `undo` / `changed_ids` 三方法契约，所有具体命令（`EditCommand::*`）均实现之。
- **端口形状**：`port_specs` 是唯一声明各原语端口名、方向、槽位、默认位宽的函数；`make_ports` 据此批量建端口。
- **撤销期多驱动高亮**：撤销/重做过程中会重新计算增量诊断，使多驱动冲突在 UI 中高亮提示。

**Section sources**
- [editor.rs:1-160](file://verilite-core/src/editor.rs#L1-L160)
- [editor.rs:450-720](file://verilite-core/src/editor.rs#L450-L720)
- [editor.rs:1460-1530](file://verilite-core/src/editor.rs#L1460-L1530)

### 项目管理：project.rs（Project / LoadedProject 的保存与 JSON 加载）

`Project` 是多图容器，持有全部 `CircuitGraph`、根图、激励、版本号与下一个图 ID 分配器。

```mermaid
flowchart TD
    Start(["to_json() / from_json()"]) --> SortKeys["sort_keys 递归排序键"]
    SortKeys --> Serialize["serde_json::to_string_pretty"]
    Deserialize["from_json(s)"] --> Parse["serde_json::from_str(Value)"]
    Parse --> VersionCheck{"found == expected?"}
    VersionCheck -->|"否"| ErrVersion["LoadError::VersionMismatch"]
    VersionCheck -->|"是"| LoadValue["load_value(value)"]
    LoadValue --> Rebuild["rebuild_name_index 每图"]
    Rebuild --> CheckAll["validate::check_all(project)"]
    CheckAll --> HasErr{"存在 Error?"}
    HasErr -->|"是"| ErrInvalid["LoadError::InvalidProject(Vec<Diagnostic>)"]
    HasErr -->|"否"| Ok["LoadedProject{project, diagnostics}"]
```

**图表来源**
- [project.rs:1-140](file://verilite-core/src/project.rs#L1-L140)

#### 关键行为

- **`CURRENT_VERSION = 2`**：`Project::current_version()` 返回它；`migrate_v1_to_v2` 处理版本迁移。
- **`to_json()`**：先序列化再**排序所有 key**，保证 `保存 → 加载 → 保存` 字节完全一致（FR-PRJ-01）。
- **`from_json()`**：反序列化为 `Value` 后校验版本，再由 `load_value` 构建 `Project`。
- **`resolve_path(&path)`**：按实例路径逐级查找，中间段不是 `Submodule` 时回退为 `None`。
- **`LoadedProject`**：同时携带 `Project` 与**全量诊断**（含 Warning/Info），供 UI 展示。

**Section sources**
- [project.rs:1-160](file://verilite-core/src/project.rs#L1-L160)

### 降级与命名：lower.rs 与 naming.rs

#### lower.rs：`lower_to_flat` 统一降级入口

`lower_to_flat(project, root)` 是唯一的降级入口。其流程：

```mermaid
flowchart TD
    Start(["lower_to_flat(project, root)"]) --> Expand["Lowering::expand(root, path=default)"]
    Expand --> CycleCheck{"stack 含目标图?"}
    CycleCheck -->|"是"| ErrCycle["LowerError::CycleDetected(cycle)"]
    CycleCheck -->|"否"| VisitNodes["遍历图内节点"]
    VisitNodes --> IsSub{"NodeKind::Submodule?"}
    IsSub -->|"是"| Recurse["expand(child, child_path)"]
    IsSub -->|"否"| EmitFlat["flat_node + allocate"]
    Recurse --> JoinEndpoints["endpoint_of 建立子图别名映射"]
    JoinEndpoints --> CollectWires["收集 wires，合并 net"]
    CollectWires --> Finish["finish() 产出 FlatNetlist"]
    Finish --> FillStimulus["fill_stimulus"]
    FillStimulus --> DropPure["drop_unstimulated_boundaries"]
    DropPure --> End(["返回 FlatNetlist"])
```

**图表来源**
- [lower.rs:1-200](file://verilite-core/src/lower.rs#L1-L200)

- **循环检测**：`stack` 记录展开路径；同一图在同一路径上出现两次即判定环，返回 `CycleDetected`，**不产出半截网表**。
- **子图边界别名**：父图 `Submodule` 的第 i 个端口直接指向子图边界节点的端口，因此父图的一条连线可合成到子图内部的同一 `SignalId`——否则 `drivers[net]` 恒为 1，多驱动判据永不成立（需求 FR-SIM-12）。
- **`clock_boundary_warnings(netlist)`**：查询级接口，对未连接的时钟边界输出警告。判据是该边界 Input 的输出 net 上没有其他驱动——此时子图时序逻辑不会推进。
- **`drop_unstimulated_boundaries`**：子图边界 Input 是“纯连接”，只在 UI 显式给了激励时才升格成驱动源；否则应从 `drivers` 剔除，避免每条连上的边界都变成多驱动冲突。

#### naming.rs：命名规则

| 函数 | 作用 |
| --- | --- |
| `node_port_name(kind, direction, index)` | 规则一：`Kind.role`，固定槽位（如 `Dff.d/clk/rst/en`、`Mux.sel`） |
| `root_source_port_name(node, nth)` | 规则二：primary 用基名，否则 `基名_n` |
| `boundary_port_name(node)` | 规则三：边界端口名 = 节点名 |
| `emission_order(project, graph)` | 导出端口顺序：root 源 → 非 Data 边界 → Data 边界 |
| `is_reserved(name)` | 保留名集：`clk/clock/rst/reset/nrst/resetn/en/enable/ce` 及带后缀序号 |
| `is_legal_identifier(name)` | 合法 Verilog 标识符 `[A-Za-z_][A-Za-z0-9_$]*` |

**Section sources**
- [lower.rs:1-200](file://verilite-core/src/lower.rs#L1-L200)
- [naming.rs:1-200](file://verilite-core/src/naming.rs#L1-L200)

### 校验：validate.rs（新增验证规则的扩展点）

校验模块负责保持图的不变量。**新增一条验证规则时应优先补充此处的函数集合**。

- **`check_all(project)`**：逐图 `check_graph`，最后 `check_project`，返回**全量诊断**（含 Info/Warning/Error）。
- **`check(project)`**：`check_all` 的包装，一旦有 Error 即返回 `Err(Vec<Diagnostic>)`。
- **`check_incremental_all(project, change)`**：依据 `Change` 精确缩小受影响图，并在 `SubgraphDeleted` 场景检查是否仍有 `Submodule` 引用。
- **`check_incremental(project, change)`**：取首个 Error 的诊断，作为编辑命令前置校验。
- **`check_root_boundary(project, graph, node)`**：根图边界必须是 `Data`，且名称合法、非保留名。
- **`check_submodule_port(...)`**：子图节点必须与目标子图边界端口匹配。

**Section sources**
- [validate.rs:1-200](file://verilite-core/src/validate.rs#L1-L200)

### 激励：stimulus.rs 与 stimulus_vector.rs

#### stimulus.rs：`StimulusConfig`

激励按实例路径生效，独立于图形结构：

- **`InstancePath`**：顶层为 `[name]`，子图为 `[outer/inner/..., node]`，自带 JSON 序列化/反序列化（形如 `"[a/b/c]"`）。
- **`ClockStimulus`**：`period_cycles`、`primary`、`running`。
- **`ResetStimulus`**：`active_low`、`value`。
- **`EnableStimulus`**：`value`。
- **`RemovedInstanceKey`**：实例删除后保留的键，用于撤销恢复。
- **`StimulusConfig`**：`clock/reset/enable/inputs` 四个哈希表 + `removed_instance_keys`。

#### stimulus_vector.rs：`StimulusVector`

UTF-8 激励向量，相对 tick 的 Input 写入序列（设计 §7.12）：

- **`StimulusEvent`**：`tick`、`path`、`value`、`line`。
- **`StimulusVector::parse(text)`**：按行解析，字段形如 `@0 [input] 01xz`；去注释 `#`；禁止重复 `(tick, path)`；为空时返回错误。
- **`StimulusVector::validate(&self, project)`**：**整份校验通过后才允许加载**，要求路径可解析为 `Input`，位宽精确匹配。

**Section sources**
- [stimulus.rs:1-165](file://verilite-core/src/stimulus.rs#L1-L165)
- [stimulus_vector.rs:1-200](file://verilite-core/src/stimulus_vector.rs#L1-L200)

### 公共 API 索引（pub use）

`lib.rs` 将所有对外符号从内部模块重导出到 crate 根，构成统一的公共 API 面：

| 从哪个模块导出 | 导出的符号 |
| --- | --- |
| `diag` | `DiagCode`, `Diagnostic`, `Severity`, `SourceLoc` |
| `editor` | `bram_address_width`, `port_specs`, `Change`, `Command`, `CommandHistory`, `EditCommand`, `EntityRef`, `GraphEditor`, `PortSpec` |
| `error` | `EditError`, `LoadError`, `LowerError` |
| `event` | `EventKind`, `Phase`, `SharedInstancePath`, `SimEvent` |
| `graph` | `CircuitGraph`, `Direction`, `Edge`, `FlatNodeId`, `GraphId`, `Node`, `NodeId`, `NodeKind`, `Port`, `PortId`, `PortKind`, `PrimitiveParams`, `ResetKind`, `ResizeMode`, `SignalId`, `SubmoduleRef`, `Wire`, `WireId` |
| `layout` | `auto_layout`, `Bookmark`, `LayoutData`, `Viewport`, `LAYOUT_COLUMN_SPACING`, `LAYOUT_ROW_SPACING` |
| `logic` | `Logic4`, `LogicVec` |
| `lower` | `clock_boundary_warnings`, `lower_to_flat` |
| `naming` | `boundary_port_name`, `emission_order`, `is_legal_identifier`, `is_reserved`, `node_port_name`, `root_source_port_name` |
| `netlist` | `FlatEndpoint`, `FlatNetlist`, `FlatNode`, `FlatPort`, `NodeStimulus`, `Signal` |
| `project` | `LoadedProject`, `Project` |
| `stimulus` | `ClockStimulus`, `EnableStimulus`, `InstancePath`, `RemovedInstanceKey`, `ResetStimulus`, `StimulusConfig` |
| `stimulus_vector` | `StimulusEvent`, `StimulusVector`, `VectorError` |
| 外部库 | `smallvec::SmallVec` |

**Section sources**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)

### 错误类型

| 类型 | 含义 |
| --- | --- |
| `EditError` | 编辑失败：`Diagnostic`（首条 Error）、`UnknownGraph`、`UnknownNode`、`UnknownWire`、`HistoryEmpty` |
| `LoadError` | 加载失败：`Json(serde_json::Error)`、`VersionMismatch { found, expected }`、`InvalidProject(Vec<Diagnostic>)` |
| `LowerError` | 降级失败：`UnknownGraph`、`CycleDetected(Vec<GraphId>)`、`InvalidGraph(Diagnostic)` |
| `VectorError` | 激励向量解析/校验失败，含 `line`、`column`、`message` |

**Section sources**
- [error.rs:1-40](file://verilite-core/src/error.rs#L1-L40)
- [stimulus_vector.rs:20-60](file://verilite-core/src/stimulus_vector.rs#L20-L60)

## 依赖关系分析

core 对其它 crate 的关系：

```mermaid
graph TB
    CORE["verilite-core"]
    FE["verilite-frontend"]
    SIM["verilite-sim"]
    EMIT["verilite-emit"]
    APP["verilite-app"]

    FE --> CORE
    SIM --> CORE
    EMIT --> CORE
    APP --> CORE
    CORE -.no reverse .-> FE
    CORE -.no reverse .-> SIM
    CORE -.no reverse .-> EMIT
    CORE -.no reverse .-> APP
```

**图表来源**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)
- [Cargo.toml:1-12](file://verilite-core/Cargo.toml#L1-L12)

核心内部的模块耦合度如下：

```mermaid
graph LR
    DIAG["diag"]
    ERROR["error"]
    GRAPH["graph"]
    LOGIC["logic"]
    NETLIST["netlist"]
    PROJECT["project"]
    EDITOR["editor"]
    LOWER["lower"]
    NAMING["naming"]
    VALIDATE["validate"]
    STIMULUS["stimulus"]
    STIMV["stimulus_vector"]
    LAYOUT["layout"]

    EDITOR --> GRAPH
    EDITOR --> LOGIC
    EDITOR --> NAMING
    EDITOR --> PROJECT
    EDITOR --> VALIDATE
    EDITOR --> STIMULUS
    EDITOR --> DIAG
    EDITOR --> ERROR

    LOWER --> GRAPH
    LOWER --> NETLIST
    LOWER --> PROJECT
    LOWER --> STIMULUS
    LOWER --> DIAG
    LOWER --> ERROR

    PROJECT --> GRAPH
    PROJECT --> DIAG
    PROJECT --> STIMULUS
    PROJECT --> VALIDATE
    PROJECT --> ERROR

    NETLIST --> GRAPH
    NETLIST --> LOGIC
    NETLIST --> STIMULUS

    VALIDATE --> DIAG
    VALIDATE --> EDITOR
    VALIDATE --> GRAPH
    VALIDATE --> NAMING
    VALIDATE --> PROJECT
    VALIDATE --> STIMULUS

    STIMV --> GRAPH
    STIMV --> LOGIC
    STIMV --> NAMING
    STIMV --> PROJECT

    LAYOUT --> GRAPH
```

**图表来源**
- [editor.rs:1-30](file://verilite-core/src/editor.rs#L1-L30)
- [lower.rs:1-30](file://verilite-core/src/lower.rs#L1-L30)
- [project.rs:1-20](file://verilite-core/src/project.rs#L1-L20)
- [netlist.rs:1-15](file://verilite-core/src/netlist.rs#L1-L15)
- [validate.rs:1-20](file://verilite-core/src/validate.rs#L1-L20)
- [stimulus_vector.rs:1-15](file://verilite-core/src/stimulus_vector.rs#L1-L15)

### 无循环依赖

- `graph` 只依赖 `layout` 与 `logic`。
- `logic` 无任何 core 内部依赖。
- `netlist` 被 `lower` 独占消费。
- `diagnostic` 被几乎所有模块依赖但不被任何模块反向依赖，处于依赖底端。

**Section sources**
- [graph.rs:1-20](file://verilite-core/src/graph.rs#L1-L20)
- [logic.rs:1-10](file://verilite-core/src/logic.rs#L1-L10)

## 性能考量

- **`SmallVec<[Logic4; 64]>`**：`LogicVec` 使用 `SmallVec`，短位串不分配堆内存，高频位运算开销低。
- **`SmallVec<[PortId; 8]>`**：大多数节点端口数少，避免频繁分配。
- **ID 类型为 `u64`/`u32`**：直接用作 `HashMap`/`HashSet` 键，O(1) 查找。
- **`LogicalVec` 运算为 O(w)**：逐位 zip+map，宽度 w 次操作。
- **布局算法 `layering` 三档退让**：第①档仅断边界入边，第②档再断指向 `Dff` 的入边，兜底档强制收敛；整体复杂度受节点数线性影响。
- **`auto_layout`** 输出按 `NodeId` 升序，保证确定性，有利于缓存命中与测试可比性。
- **`CommandHistory`**：`max_depth` 截断，`pop_front` 移除最旧条目，空间上限恒定。

[本节为通用指导，不涉及具体源码行]

## 故障排查指南

### 常见问题与诊断码

| 症状 | 可能原因 | 相关诊断码 |
| --- | --- | --- |
| 加载工程抛出版本异常 | JSON 中 `version` 缺失或与 `CURRENT_VERSION` 不符 | `LoadError::VersionMismatch` / `VersionMismatch` |
| 加载时报“project failed validation” | 图中存在 `Severity::Error` 的诊断 | `LoadError::InvalidProject` |
| 多驱动冲突 | 同一 net 有多个驱动 | `MultiDriver` |
| 时钟边界未连接 | 子图时钟 Input 无上级驱动 | `ClockBoundaryUnconnected` |
| 根边界名称非法 | 使用了保留名或非合法标识符 | `ParamInvalid` |
| DFF 参数非法 | `init`/`reset_value` 不一致等 | `DffParamsInvalid` |
| 激励向量解析失败 | 字段数量、tick 前缀、路径格式、位字符非法 | `VectorError` |

### 调试建议

- 使用 `Project::to_json()` 后再 `from_json()` 复现实例，确认字节一致性（FR-PRJ-01）。
- 编辑命令失败时先查看 `check_incremental` 返回的 `Diagnostic`，而非笼统地怀疑图结构。
- 遇到时序逻辑“不推进”时，调用 `clock_boundary_warnings` 检查时钟边界。
- 激励向量先走 `validate`，再交由仿真器，以获得完整的 `line`/`column` 定位。

**Section sources**
- [diag.rs:1-75](file://verilite-core/src/diag.rs#L1-L75)
- [error.rs:1-40](file://verilite-core/src/error.rs#L1-L40)
- [validate.rs:1-200](file://verilite-core/src/validate.rs#L1-L200)

## 结论

`verilite-core` 以极小的外部依赖和高度内聚的模块划分，构成了整个工程的数据与算法中枢。它的关键设计取舍包括：**编辑期 ID 与仿真期 ID 分域**、**子图边界端口直接别名以实现 net 合并**、**JSON 键排序保证幂等持久化**、**三档容错布局**，以及**增量校验驱动的撤销安全**。

对二次开发者而言，最核心的三条扩展点已在正文中明确列出，见下方“新增节点类型清单”。

[本节为总结性内容，不涉及具体源码行]

## 附录

### 新增节点类型需要补齐的位置

新增一个节点类型（例如新的算术单元或自定义原语）时，需要在以下位置逐一补充：

| 位置 | 文件 | 需补充内容 |
| --- | --- | --- |
| 节点种类 | [graph.rs:NodeKind](file://verilite-core/src/graph.rs) | 在 `NodeKind` 枚举中添加分支；如有参数则在 `PrimitiveParams` 添加变体 |
| 端口形状 | [editor.rs:port_specs](file://verilite-core/src/editor.rs) | `port_specs` 中为该 `kind` 生成正确的 `PortSpec` 列表 |
| 节点端口命名 | [naming.rs:node_port_name](file://verilite-core/src/naming.rs) | 若端口名需特殊规则（如 `sel`/`d`），加入匹配分支 |
| 导出顺序 | [naming.rs:emission_order](file://verilite-core/src/naming.rs) | 若新节点参与顶层端口排序，调整判断 |
| 降级 | [lower.rs:lower_to_flat](file://verilite-core/src/lower.rs) | `flat_node` 分支产出一个 `FlatNode`，接入 `drivers/loads/ends` 索引 |
| 仿真原语 | 各后端原语表 | 仿真侧需实现对应的求值行为 |
| 校验 | [validate.rs:check_submodule_port / check_root_boundary](file://verilite-core/src/validate.rs) | 如需约束该节点的使用形态 |
| 导出 | `verilite-emit` | 在 `emit.rs` 中增加对应 Verilog 语句 |
| 前端展开 | `verilite-frontend::elaborate` | 解析输入时产出新节点 |

### 最小使用示例（以行为描述）

以下为使用模式的文字化示例（实际代码请参考对应模块的测试或上层 crate）：

- **创建一个图并添加节点**：调用 `CircuitGraph::new(id, name)` 建图，再通过 `GraphEditor::add_node(graph, kind, name, params)` 注册节点；成功后拿到 `NodeId`。
- **保存工程**：`Project::to_json()` 写出格式化 JSON，文件名约定由应用层管理。
- **加载工程**：`Project::from_json(s)` 返回 `LoadedProject`，其中 `diagnostics` 可直接交给 UI 渲染；若有 Error 抛出 `LoadError::InvalidProject`。
- **生成仿真网表**：`lower_to_flat(&project, root)` 得到 `FlatNetlist`；随后 `lower::clock_boundary_warnings(&netlist)` 收集时钟警告。
- **解析激励向量**：`StimulusVector::parse(text)` 得到事件流；`validate(&project)` 确保路径可解析且位宽正确。

[本节为模式说明，不涉及具体源码行]