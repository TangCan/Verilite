# 公共 API 索引与错误类型参考

<cite>
**本文档引用的文件 **
- [lib.rs](file://verilite-core/src/lib.rs)
- [graph.rs](file://verilite-core/src/graph.rs)
- [error.rs](file://verilite-core/src/error.rs)
- [editor.rs](file://verilite-core/src/editor.rs)
- [lower.rs](file://verilite-core/src/lower.rs)
- [netlist.rs](file://verilite-core/src/netlist.rs)
- [project.rs](file://verilite-core/src/project.rs)
- [logic.rs](file://verilite-core/src/logic.rs)
- [stimulus.rs](file://verilite-core/src/stimulus.rs)
- [stimulus_vector.rs](file://verilite-core/src/stimulus_vector.rs)
- [validate.rs](file://verilite-core/src/validate.rs)
- [Cargo.toml](file://verilite-core/Cargo.toml)
</cite>

## 目录
1. [引言](#引言)
2. [项目结构与 crate 暴露面](#项目结构与-crate-暴露面)
3. [对外符号总览](#对外符号总览)
4. [错误类型总表](#错误类型总表)
5. [核心数据模型](#核心数据模型)
6. [图编辑 API](#图编辑-api)
7. [降级、仿真激励与位向量 API](#降级仿真激励与位向量-api)
8. [架构与依赖方向](#架构与依赖方向)
9. [扩展指南：新增节点类型必须补齐的位置](#扩展指南新增节点类型必须补齐的位置)
10. [相邻 crate 的互操作边界](#相邻-crate-的互操作边界)
11. [故障排查](#故障排查)
12. [结论](#结论)

## 引言

`verilite-core` 是 Verilite 工具链的共享内核，负责电路图数据结构、端口形状规则、增量图编辑与撤销重做、设计不变量校验、层次图到平铺网表的降级，以及项目文件持久化。上层 `verilite-frontend`（Verilog 解析与 elaboration）、`verilite-sim`（仿真内核）和 `verilite-emit`（导出）都通过本 crate 的稳定公共 API 与其交互；`verilite-app` 及测试套件位于最上层。

本文逐条梳理 `lib.rs` 的 `pub use` 暴露符号，给出参数、返回值、副作用与典型用法说明，汇总 `EditError`、`LoadError`、`LowerError`、`VectorError` 等错误的变体、抛出时机与向上包装建议，并列出新增节点类型时必须同步更新的全部位置清单。

## 项目结构与 crate 暴露面

`verilite-core` 是一个纯 Rust crate，由 `lib.rs` 显式打开所有模块并将关键类型再暴露到 crate 根命名空间：

| 模块 | 主要职责 |
|---|---|
| `graph` | 图标识域、`NodeKind`、`PortKind`、`PrimitiveParams`、`CircuitGraph`、`Node`、`Port`、`Wire` |
| `editor` | `CommandHistory`、`StimulusSnapshot`、`EditCommand`、`Change`、`GraphEditor`、`port_specs` |
| `error` | `EditError`、`LoadError`、`LowerError` |
| `event` | `Phase`、`EventKind`、`SimEvent`、`SharedInstancePath` |
| `layout` | `LayoutData`、`Viewport`、`Bookmark`、`auto_layout` |
| `logic` | `Logic4`、`LogicVec` |
| `lower` | `lower_to_flat`、`clock_boundary_warnings` |
| `naming` | `is_legal_identifier`、`is_reserved`、端口命名与发射序 |
| `netlist` | `FlatNetlist`、`FlatNode`、`FlatEndpoint`、`Signal`、`NodeStimulus` |
| `project` | `Project`、`LoadedProject`、JSON 序列化与版本迁移 |
| `stimulus` | `InstancePath`、`ClockStimulus`、`ResetStimulus`、`EnableStimulus`、`StimulusConfig` |
| `stimulus_vector` | `StimulusVector`、`StimulusEvent`、`VectorError` |
| `validate` | `check_all`、`check`、`check_incremental_*`、`check_root_boundary`、`check_submodule_port` |
| `diag` | `Severity`、`DiagCode`、`SourceLoc`、`Diagnostic` |

```mermaid
graph TB
    Core["verilite-core"] --> Graph["graph：图模型"]
    Core --> Editor["editor：命令与编辑器"]
    Core --> Error["error：错误类型"]
    Core --> Logic["logic：四态逻辑值"]
    Core --> Lower["lower：图→网表降级"]
    Core --> Netlist["netlist：FlatNetlist"]
    Core --> Project["project：多图容器与持久化"]
    Core --> Stimulus["stimulus：实例激励配置"]
    Core --> Vector["stimulus_vector：UTF-8 向量"]
    Core --> Validate["validate：不变量检查"]
```

**章节来源**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)
- [Cargo.toml:1-12](file://verilite-core/Cargo.toml#L1-L12)

## 对外符号总览

以下按 `pub use` 分组说明核心符号。未列出的内部函数仅在本 crate 内使用；跨 crate 使用者应依赖根命名空间再导出的符号。

### 数据建模与图类型

| 符号 | 所属 | 用途 |
|---|---|---|
| `CircuitGraph` | `graph::CircuitGraph` | 单张图的容器，持有 `nodes`、`wires`、`ports`、`layout`、ID 分配器 |
| `Node` | `graph::Node` | 一个逻辑原语或输入输出端 |
| `Port` | `graph::Port` | 节点上的具名、具方向、具位宽的 I/O 端点 |
| `Wire` | `graph::Wire` | 连接两个 `(NodeId, PortId)` 的连线 |
| `NodeKind` | `graph::NodeKind` | 节点种类枚举，定义全部已知原语 |
| `PortKind` | `graph::PortKind` | `Data`、`Clock`、`Reset`、`Enable` |
| `Direction` | `graph::Direction` | `In`、`Out` |
| `Edge` | `graph::Edge` | `Posedge`、`Negedge`，用于 DFF 时钟沿 |
| `ResetKind` | `graph::ResetKind` | `None`、`Sync`、`Async` |
| `ResizeMode` | `graph::ResizeMode` | `ZeroExtend`、`SignExtend`、`Truncate` |
| `SubmoduleRef` | `graph::SubmoduleRef` | 引用另一个 `GraphId` 的子图 |
| `PrimitiveParams` | `graph::PrimitiveParams` | 按 `NodeKind` 分支存储的参数 |
| `GraphId`、`NodeId`、`WireId`、`PortId`、`FlatNodeId`、`SignalId` | `graph` 中的 type alias | 各 ID 域的无语义整数类型 |

构造方法摘要：

- `CircuitGraph::new(id, name)`：新建图，名称采用 `Into<String>` 转换，初始化为空 map 并把 `next_node_id`、`next_wire_id`、`next_port_id` 归零。
- `CircuitGraph::rebuild_name_index()`：以当前所有节点的 `name` 重建名字到 `NodeId` 的反向索引；编辑后必须重新调用。

最小使用思路：

1. 用 `CircuitGraph::new(0, "top")` 创建顶层图。
2. 通过 `g.next_node_id` 取下一个节点 id 并自增，写入 `g.nodes`。
3. 为新节点建立 `Port` 并插入 `g.ports`。
4. 把端口 id 填入 `Node.ports`，然后调用 `rebuild_name_index()`。

**章节来源**
- [graph.rs:15-200](file://verilite-core/src/graph.rs#L15-L200)
- [lib.rs:20-24](file://verilite-core/src/lib.rs#L20-L24)

### 项目持久化

| 符号 | 签名要点 | 行为与返回值 |
|---|---|---|
| `Project` | 结构体，含 `graphs`、`root`、`stimulus`、`version`、`next_graph_id` | 多图容器；默认版本为 `CURRENT_VERSION`，初始 root 为 0 |
| `Project::current_version()` | 返回 `u32` | 稳定访问当前项目文件格式版本号 |
| `Project::to_json()` | `(&self) -> Result<String, serde_json::Error>` | 排序 key 后 pretty-print；保证保存 → 加载 → 保存字节一致 |
| `Project::from_json(s)` | `(&str) -> Result<LoadedProject, LoadError>` | 解析 JSON → 检查版本 → 严格反序列化 → 重建名字索引 → `check_all` |
| `Project::migrate_v1_to_v2(s)` | `(&str) -> Result<LoadedProject, LoadError>` | 只接受来源版本 1，升级 version 字段后走 `load_value` |
| `Project::resolve_path(path)` | `(&InstancePath) -> Option<(GraphId, NodeId)>` | 按路径逐级跟随 `Submodule` 到达目标图与节点，任一环节失败返回 `None` |

`Project::from_json` 的副作用：

- 修改临时 `value` 完成严格反序列化。
- 遍历 `project.graphs` 调用 `rebuild_name_index()`。
- 收集全量诊断；若存在 `Severity::Error`，返回 `LoadError::InvalidProject`。

注意：诊断集合本身仍会放入返回结果中，因此即便成功也应当读取 `LoadedProject.diagnostics`。

**章节来源**
- [project.rs:1-200](file://verilite-core/src/project.rs#L1-L200)
- [lib.rs:27-27](file://verilite-core/src/lib.rs#L27-L27)

### 图编辑 API

`GraphEditor` 是上层唯一推荐的数据修改入口，所有修改都封装为 `EditCommand` 并进入 `CommandHistory`。

构造方式：

- `GraphEditor::new(project, history, revision, diagnostics)`：借用可变引用，不拥有 Project。

公开方法与主要行为：

| 方法 | 参数与返回值 | 主要副作用 |
|---|---|---|
| `add_node(graph, kind, name, params)` | `Result<NodeId, EditError>` | 通过 `port_specs` 生成端口序列，构造 `AddNode` 并提交 |
| `remove_node(graph, id)` | `Result<(), EditError>` | 快照节点、端口、连线、布局、激励与 removed instance keys，提交移除命令 |
| `rename_node(graph, id, new_name)` | `Result<(), EditError>` | 计算激励迁移对，检测冲突，提交重命名 |
| `update_node(graph, id, new_name, params)` | `Result<(), EditError>` | 同时处理重命名与参数变更，可能退化为只改参数 |
| `set_params(graph, id, params)` | `Result<(), EditError>` | 对比 old/new ports，记录被删连线，更新节点参数与端口元信息 |
| `move_node(graph, id, pos)` | `Result<(), EditError>` | 修改布局位置 |
| `connect(graph, from, to)` | `Result<WireId, EditError>` | 校验两个端口属于指定节点，按左端 width 写连线宽 |
| `disconnect(graph, wire)` | `Result<(), EditError>` | 删除连线并记录 Change |
| `create_subgraph(name)` | `Result<GraphId, EditError>` | 使用 `next_graph_id` 作为新图 id 并提交 |
| `delete_subgraph(graph)` | `Result<(), EditError>` | 禁止删除 root；快照图与受影响激励 |
| `instantiate_submodule(parent, child, name)` | `Result<NodeId, EditError>` | 消费对应 removed instance keys，生成 Submodule 节点及其边界端口 |
| `encapsulate(parent, ids, name)` | `Result<(GraphId, NodeId), EditError>` | 切出子图，在父图保留连线与 Submodule，补 boundary 节点与连线 |
| `set_clock/reset/enable/input` | 接收 `InstancePath` 与具体激励 | 替换旧激励、提交 `SetStimulus` |
| `recover_removed_key(key)` / `clear_removed_key(key)` | `Result<(), EditError>` | 恢复或删除 removed instance 键 |
| `undo()` / `redo()` | `Result<(), EditError>` | 委托 `CommandHistory`，可能返回 `HistoryEmpty` |
| `can_undo()` / `can_redo()` | `bool` | 只读历史状态 |

提交机制：

内部通过 `commit(cmd, change)` 把对象追加进 `history`，随后触发 `check_incremental`；若有错误则转为 `EditError::Diagnostic` 并通过 `reject` 注入 caller 提供的 `diagnostics` 收集器。

**章节来源**
- [editor.rs:86-141](file://verilite-core/src/editor.rs#L86-L141)
- [editor.rs:695-1074](file://verilite-core/src/editor.rs#L695-L1074)
- [editor.rs:1470-1976](file://verilite-core/src/editor.rs#L1470-L1976)
- [editor.rs:2028-2071](file://verilite-core/src/editor.rs#L2028-L2071)
- [lib.rs:15-19](file://verilite-core/src/lib.rs#L15-L19)

### 四态逻辑与位向量

| 符号 | 类型 | 关键行为 |
|---|---|---|
| `Logic4` | `enum` | `Zero`、`One`、`X`、`Z`，实现查表版 `and`、`or`、`xor`、`not` 与 `is_known` |
| `LogicVec` | `struct { width, bits }` | LSB 在前；提供 `from_bits`、`from_slice`、`filled`、`and`、`or`、`xor`、`not`、`logic_not` |
| `LogicVec` deserialization | `try_from = "LogicVecRaw"` | `width` 必须等于 `bits.len()`，否则反序列化失败 |

注意：

- `LogicVec::binary(op)` 在宽度不一致时调用 `assert_eq!`，因此生产路径应在外层做好位宽验证。
- `LogicVec::logic_not` 的输出恒为 1 bit，遵循 “确定非零 → 0、确定为零 → 1、存在 X/Z → X” 的规则。

**章节来源**
- [logic.rs:1-150](file://verilite-core/src/logic.rs#L1-L150)
- [lib.rs:26-26](file://verilite-core/src/lib.rs#L26-L26)

### 激励向量

| 符号 | 作用 |
|---|---|
| `StimulusVector` | UTF-8 文本解析后的激励事件集合 |
| `StimulusEvent` | `{ tick, path, value, line }` |
| `VectorError` | `{ line, column, message }`，实现 `Display` 与 `std::error::Error` |

`StimulusVector::parse(text)`：

- 去掉 `#` 注释行，要求每行正好三个字段。
- 校验 `@tick`、`[path]`、4 态位串。
- 不允许同 tick + 同路径重复写入。
- 空文件返回错误。
- 返回前按 `tick` 升序排序。

`StimulusVector::validate(project)`：

- 通过 `Project::resolve_path` 定位节点；不是 `Input`、位宽不匹配、找不到图或节点均返回错误。
- 要求 Input 至少有一个 `Direction::Out` 端口来提供位宽。

**章节来源**
- [stimulus_vector.rs:1-200](file://verilite-core/src/stimulus_vector.rs#L1-L200)
- [lib.rs:29-29](file://verilite-core/src/lib.rs#L29-L29)

## 错误类型总表

### `EditError`

表示 `GraphEditor` 相关操作失败。除首条诊断外其余均为可精确匹配的结构性错误。

| 变体 | 含义 | 抛出时机 |
|---|---|---|
| `EditError::Diagnostic(Diagnostic)` | 携带校验失败的 `Diagnostic` | 任何 `commit` 阶段检测到 `Severity::Error` |
| `EditError::UnknownGraph(GraphId)` | 目标图不存在 | `add_node`、`remove_node`、`rename_node`、`connect` 等查 `project.graphs` 失败 |
| `EditError::UnknownNode(NodeId)` | 节点不在图中 | `remove_node`、`rename_node`、`set_params`、`move_node` |
| `EditError::UnknownWire(WireId)` | 连线不存在 | `disconnect` |
| `EditError::HistoryEmpty` | undo/redo 栈为空 | `CommandHistory::undo`、`redo` |

向上包装建议：

- UI 层不应直接显示 `EditError::Diagnostic` 的原始结构体；应先提取 `Diagnostic.message`，并结合 `source_loc.path` 渲染上下文。
- `Unknown*` 错误通常是前端状态错乱所致，适合转为用户可见的错误提示并要求刷新图资源。

**章节来源**
- [error.rs:1-40](file://verilite-core/src/error.rs#L1-L40)

### `LoadError`

表示项目文件加载失败。

| 变体 | 含义 | 抛出时机 |
|---|---|---|
| `LoadError::Json(serde_json::Error)` | JSON 语法/字段错误 | `from_json`、`migrate_v1_to_v2` 的 `serde_json` 调用 |
| `LoadError::VersionMismatch { found, expected }` | 项目版本与期望不符 | 版本解析失败或迁移入口发现来源版本不为 1 |
| `LoadError::InvalidProject(Vec<Diagnostic>)` | 全量校验包含 Error | `load_value` 中 `check_all` 有 Error 条目 |

向上包装建议：

- UI 通常应合并 `VersionMismatch` 与 `InvalidProject` 的消息，再弹出“项目无法打开”对话框。
- 如果业务希望降级展示，可以在捕获 `InvalidProject` 后丢弃部分诊断并回退到只读模式。

**章节来源**
- [error.rs:22-32](file://verilite-core/src/error.rs#L22-L32)
- [project.rs:55-92](file://verilite-core/src/project.rs#L55-L92)

### `LowerError`

表示从 `Project` 展开为 `FlatNetlist` 失败。

| 变体 | 含义 | 抛出时机 |
|---|---|---|
| `LowerError::UnknownGraph(GraphId)` | 子图引用不在线性遍历范围内 | 边展开时 `project.graphs.get` 失败 |
| `LowerError::CycleDetected(Vec<GraphId>)` | 按“同一张图在一条展开路径上第二次出现”判定成环 | DFS 入栈检测命中 |
| `LowerError::InvalidGraph(Diagnostic)` | 图内诊断失败 | 内部图校验失败 |

关键约定：

- 该函数不会返回半截网表。遇到循环时会直接报错。
- 子图被多处实例化不构成循环——只有展开栈中出现同一 `GraphId` 才算循环。

**章节来源**
- [error.rs:33-40](file://verilite-core/src/error.rs#L33-L40)
- [lower.rs:23-135](file://verilite-core/src/lower.rs#L23-L135)

### `ValidateError` 与增量错误约定

当前 `validate.rs` 没有名为 `ValidateError` 的独立 enum；校验失败通过以下两种方式表达：

| 名称 | 类型 | 语义 |
|---|---|---|
| `check_all` | 返回 `Vec<Diagnostic>` | 永不失败，收集全部 Warning/Info/Error |
| `check` | `Result<(), Vec<Diagnostic>>` | 只要存在 Error 就返回错误集 |
| `check_incremental` | `Result<(), Diagnostic>` | 只返回第一条 Error |
| `check_incremental_all` | `Vec<Diagnostic>` | 仅针对变更影响范围重新检查 |
| `EditError::Diagnostic` | `Diagnostic` | 编辑命令在 commit 阶段收到的首个 Error |

因此，“`ValidateError`” 在实际代码中表现为 `EditError::Diagnostic` 或 `check` / `check_incremental` 的 Error 分支。文档引用时应优先写明上述真实类型。

**章节来源**
- [validate.rs:1-130](file://verilite-core/src/validate.rs#L1-L130)

### 错误关系与流向

```mermaid
flowchart TD
    User["上层调用方"] --> Editor["GraphEditor"]
    Editor --> Commit{"提交命令<br/>执行 check_incremental"}
    Commit --> OK{"是否出现 Error？"}
    OK -->|否| Apply["应用 EditCommand"]
    OK -->|是| Reject["转为 EditError::Diagnostic<br/>写入 caller 收集器"]

    Project["Project"] --> FromJson["from_json / migrate_v1_to_v2"]
    FromJson --> ParseOk{"JSON 能否解析"}
    ParseOk -->|否| JsonError["LoadError::Json"]
    ParseOk -->|是| Version{"版本是否匹配"}
    Version -->|否| VersionError["LoadError::VersionMismatch"]
    Version -->|是| ValidateAll{"check_all 是否有 Error"}
    ValidateAll -->|是| InvalidProject["LoadError::InvalidProject"]
    ValidateAll -->|否| Loaded["返回 LoadedProject + 全量诊断"]

    Lower["lower_to_flat"] --> Cycle{"DFS 是否成环"}
    Cycle -->|是| CycleError["LowerError::CycleDetected"]
    Cycle -->|否| Netlist["返回 FlatNetlist"]
```

**图表来源**
- [editor.rs:1470-1495](file://verilite-core/src/editor.rs#L1470-L1495)
- [project.rs:55-92](file://verilite-core/src/project.rs#L55-L92)
- [lower.rs:23-135](file://verilite-core/src/lower.rs#L23-L135)
- [validate.rs:1-70](file://verilite-core/src/validate.rs#L1-L70)

## 核心数据模型

### `CircuitGraph` 与 `Node`、`Port`、`Wire` 的关系

```mermaid
classDiagram
    class CircuitGraph {
        +u64 id
        +String name
        +HashMap~NodeId, Node~ nodes
        +HashMap~WireId, Wire~ wires
        +HashMap~PortId, Port~ ports
        +LayoutData layout
        +HashMap~String, NodeId~ name_index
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
        +(NodeId, PortId) from
        +(NodeId, PortId) to
        +u32 width
    }

    class PrimitiveParams {
        <<枚举>>
    }

    class NodeKind {
        <<枚举>>
    }

    CircuitGraph *-- Node : "持有"
    CircuitGraph *-- Wire : "持有"
    CircuitGraph *-- Port : "持有"
    Node *-- Port : "ports 下标"
    Node --> NodeKind : "kind"
    Node --> PrimitiveParams : "params"
    Wire --> Node : "from / to"
```

**图表来源**
- [graph.rs:58-200](file://verilite-core/src/graph.rs#L58-L200)

### `PrimitiveParams` 与 `NodeKind` 的对应关系

`PrimitiveParams` 是参数分发中心，`port_specs` 与仿真原语共同依赖它的结构。下表描述设计契约而非具体源码内容：

| `NodeKind` | `PrimitiveParams` 变体 | 典型端口角色 |
|---|---|---|
| `Input` / `Output` | `Boundary { port_kind }` | 单端口，方向由节点决定 |
| `Const` | `Const(LogicVec)` | 单一 Data out |
| `Clock` / `Reset` / `Enable` | `None` | 单 Data out，但 `PortKind` 不同 |
| `Dff` | `Dff { edge, reset, enable, init, reset_value }` | data in、clock in、可选 reset、可选 enable、data out |
| `Lut` | `Lut { n_inputs, table }` | n 个 data in、1 个 data out |
| `Mux` | `None` | 3 个 data in、1 个 data out |
| `Not` / `LogicNot` / `Slice` / `Resize` | 对应参数 | 1 or k 个 data in、1 个 data out |
| `Concat` | `Concat { widths }` | 多个数据输入拼接 |
| `Bram` | `Bram { depth, width }` | 地址与数据口 |
| `Dsp` | `Dsp { width }` | 算术多输入 |
| `Add`、`Sub`、`Mul`、移位、比较等 | `None` | 两个以上操作数加结果 |
| `Submodule(SubmoduleRef)` | `None` | 从子图边界映射 |
| 其他未覆盖原语 | `port_specs` 最后通配分支 | 退化为 2 in / 1 out |

**章节来源**
- [graph.rs:58-130](file://verilite-core/src/graph.rs#L58-L130)
- [editor.rs:413-600](file://verilite-core/src/editor.rs#L413-L600)

## 图编辑 API

### 命令与撤销重做

`CommandHistory` 维护两个 `VecDeque`：`undo` 与 `redo`。

| 成员 | 语义 |
|---|---|
| `max_depth` | 最大 undo 深度，超出时从队首丢弃 |
| `push(Box<dyn Command>)` | 清空 redo，压入 undo，并裁剪长度 |
| `undo(project)` | 弹出并执行 `undo`，再把命令移入 redo |
| `redo(project)` | 弹出 redo 命令并 `apply` |
| `len()` / `is_empty()` | 只观察 undo 侧 |
| `clear()` | 清空两侧 |

`Change` 是轻量变更事件，供增量校验缩小检查范围：

```mermaid
stateDiagram-v2
    [*] --> Empty
    Empty --> HasUndo : "push(command)"
    HasUndo --> HasRedo : "undo()"
    HasRedo --> HasUndo : "redo()"
    HasUndo --> HasUndo : "push(new command)"
    HasUndo --> Empty : "clear()"
```

**图表来源**
- [editor.rs:86-141](file://verilite-core/src/editor.rs#L86-L141)

### 编辑命令的生命周期

```mermaid
sequenceDiagram
    participant Caller as "上层调用方"
    participant Editor as "GraphEditor"
    participant History as "CommandHistory"
    participant Project as "Project"
    participant Validate as "validate"

    Caller->>Editor: add_node / connect / instantiate_submodule
    Editor->>Editor: prepare 旧状态并构造 EditCommand
    Editor->>History: push(cmd)
    History->>Project: apply 实际修改
    Editor->>Validate: check_incremental(project, Change)
    alt 没有 Severity::Error
        Editor-->>Caller: Ok(新的 id / ())
    else 出现错误
        Editor-->>Caller: Err(EditError::Diagnostic)
    end
```

**图表来源**
- [editor.rs:1470-1529](file://verilite-core/src/editor.rs#L1470-L1529)
- [editor.rs:1808-1843](file://verilite-core/src/editor.rs#L1808-L1843)
- [editor.rs:695-760](file://verilite-core/src/editor.rs#L695-L760)

## 降级、仿真激励与位向量 API

### 图到网表降级

`lower_to_flat(project, root)` 是 `FlatNetlist` 的唯一合法构造入口。

流程要点：

1. 初始化 `Lowering`。
2. `expand(project, root, &InstancePath::default())` 深度优先展开，分配 `FlatNodeId` 与 `instance_paths`。
3. 将 `Submodule` 的父图端口与子图边界节点的端口建立端点映射，使父子之间的连线最终落入同一段 net。
4. 用并查集聚合同一 net 的所有端点。
5. 返回前调用 `finish()` 构建 `drivers`、`loads`、`ends`、`signals`。
6. `fill_stimulus` 回填 `NodeStimulus`。
7. `drop_unstimulated_boundaries` 剔除未受激励且非根层的 pure boundary Input。

辅助函数：

- `clock_boundary_warnings(netlist)`：扫描 `Clock` kind 边界，统计其所在 net 是否只有它自己一个驱动；若无，则产生警告，语义是“该实例时序逻辑不会推进”。

**章节来源**
- [lower.rs:23-135](file://verilite-core/src/lower.rs#L23-L135)
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)

### 仿真激励结构

`StimulusConfig` 是激励的全局容器，key 统一为 `InstancePath`：

| 字段 | 含义 |
|---|---|
| `clock` | `InstancePath` → `ClockStimulus { period_cycles, primary, running }` |
| `reset` | `InstancePath` → `ResetStimulus { active_low, value }` |
| `enable` | `InstancePath` → `EnableStimulus { value }` |
| `inputs` | `InstancePath` → `LogicVec` |
| `removed_instance_keys` | 删除实例时留下的 `(graph, path)` 快照，防止激励悬挂 |

`InstancePath` 序列化形式为 `[outer/inner/node]`，反序列化时拒绝不带括号或非字母段。

`FlatNetlist` 内部的 `NodeStimulus` 是把高层激励降维到扁平网表的结果：`Clock`、`Reset`、`Enable`、`Input(LogicVec)`。

**章节来源**
- [stimulus.rs:1-165](file://verilite-core/src/stimulus.rs#L1-L165)
- [netlist.rs:43-58](file://verilite-core/src/netlist.rs#L43-L58)

### `FlatNetlist` 的设计约束

| 字段 | 设计目的 |
|---|---|
| `nodes` | 扁平节点与端口的唯一定义 |
| `signals` | 只有位宽，不含连接 |
| `drivers` | net → 驱动侧节点；空 vec 表示 Z |
| `loads` | net → 被驱动端口；传播唯一入口 |
| `ends` | 输出端点 → net；求值后写回 |
| `instance_paths` | 节点 → 层级路径，供激励回填与告警定位 |
| `stimulus` | 按实例生效的低层激励 |

关键不变量：

- 驱动关系不在 `Signal` 上，而由三个索引共同承载。
- Submodule 的端口必须直通到子图边界，否则 `drivers` 永远为 1，两层嵌套场景的多驱动判据永不成立。

**章节来源**
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)

## 架构与依赖方向

crate 级依赖：

- `thiserror`：为 `EditError`、`LoadError`、`LowerError` 派生 `Debug` 与 `Error`，提供格式化错误消息。
- `serde`、`serde_json`：`Project`、`CircuitGraph`、`Node`、`Port`、`Wire`、`Logic4`、`LogicVec`、`InstancePath`、`StimulusConfig` 等都参与持久化。
- `smallvec`：`Node.ports`、`LogicVec.bits`、`PrimitiveParams::Concat.widths` 都用 SmallVec 避免堆分配。

crate 依赖方向如下：

```mermaid
graph LR
    App["verilite-app"]
    Tests["verilite-tests"]
    Frontend["verilite-frontend"]
    Sim["verilite-sim"]
    Emit["verilite-emit"]
    Core["verilite-core"]

    App --> Core
    Tests --> Core
    Tests --> Frontend
    Tests --> Sim
    Tests --> Emit
    Frontend --> Core
    Sim --> Core
    Emit --> Core
```

**图表来源**
- [Cargo.toml:1-12](file://verilite-core/Cargo.toml#L1-L12)

上层调用约定：

- `verilite-frontend`：调用 `Project::from_json`、`migrate_v1_to_v2` 加载项目，再通过 `GraphEditor` 构建 `CircuitGraph`。
- `verilite-sim`：读取 `FlatNetlist`、`SignalId`、`NodeStimulus` 与 `NodeKind`，不再接触编辑期 `NodeId`。
- `verilite-emit`：依据 `Project`、`NodeKind`、`PrimitiveParams`、`naming` 生成外部文本。
- `verilite-app`：编排上述组件，并把错误转换为 UI 提示。

`core ← {sim, frontend, emit}` 并非单向静态 rustc 图，而是运行时调用与公共类型契约的方向：`core` 不依赖 `frontend`、`sim`、`emit`；这些 crate 又依赖 `core` 的公共符号。

**章节来源**
- [Cargo.toml:1-12](file://verilite-core/Cargo.toml#L1-L12)
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)

## 扩展指南：新增节点类型必须补齐的位置

新增 `NodeKind` 不是一个文件改动问题，而是一个贯穿六个阶段的联动改动。遗漏任何一处都会导致编译错误或运行时静默退化为默认端口。

### 阶段一：在 `NodeKind` 添加变体

必须在 `graph.rs` 的 `NodeKind` 枚举中添加新分支。同时确认是否需要扩展 `PrimitiveParams`，还是使用 `None`。

### 阶段二：在 `PrimitiveParams` 添加参数结构

若原语需要额外常量，例如输入数量、查找表、位宽、初始值、复位值或门延时时，应新增对应的 `PrimitiveParams` 变体。现有常见分支已覆盖 `None`、`Const`、`Lut`、`Dff`、`Boundary`、`Slice`、`Concat`、`Resize`、`Bram`、`Dsp`。

### 阶段三：在 `port_specs` 注册端口形状

`port_specs(graphs, kind, params)` 是所有图形编辑器与导入路径的共同事实源。新增分支必须返回正确的：

1. 端口数量；
2. `Direction`；
3. 槽位顺序；
4. `naming::node_port_name(kind, direction, index)` 生成的端口名；
5. 位宽，尤其是从 `PrimitiveParams` 推导出的位宽；
6. `PortKind`，输入输出边界要使用 `boundary_kind(params)`。

若新增分支漏写，`port_specs` 的通配分支会为它生成“两进一出”的 Data 端口，这是最容易忽略的退避行为。

### 阶段四：在 `lower`、`simulate`、`emit` 三类消费者中注册

| 消费位置 | 责任 |
|---|---|
| `lower_to_flat` 与 `flat_node` | 把图内 `Node` 转成 `FlatNode`，并为 Input / Output 边界正确选择 outer port |
| `prims.*` 对应的仿真原语 | 解释 `PrimitiveParams`，计算 `values` |
| `emit` 的节点导出器 | 生成外部文本格式 |

`lower.rs` 当前通过 `flat_node(source_node, source)` 对普通节点进行扁平化；子图节点会被跳过并递归展开。新增原语的端口展开逻辑必须保证 slot 与 `port_specs` 的顺序一致。

### 阶段五：修正命名、发射序与参数规范化

- `naming::node_port_name`：若新端口名不能由既有规则生成，需在此处扩展。
- `naming::emission_order`：影响导出与某些评估器的遍历顺序，新增节点若在导出中被固定位置，应纳入有序列表。
- `normalize_params`：当前专门把 `Dff.reset_value == init` 归一为 `None`；新增带初始值的原语如仍有等价化需求，应补充到此处。

### 阶段六：校验、测试与调试出口

| 位置 | 必做项 |
|---|---|
| `validate.rs` | 为新原语添加边界检查，例如 `check_root_boundary`、`check_submodule_port`、`multi_driven_ports` |
| 测试 fixture | 在 `verilite-tests/fixtures/export_roundtrip` 下增加 JSON 用例 |
| 波形 golden | 如影响时序行为，增加 waveform 测试 |
| 日志与诊断 | 如需在编辑或降级过程发出诊断，使用 `Diagnostic::warning` / `error` 与已有 `DiagCode` |

### 新增节点类型检查清单

```mermaid
flowchart TD
    Start(["开始：新增节点类型"]) --> Kind["修改 NodeKind 枚举"]
    Kind --> Params["必要时新增 PrimitiveParams 分支"]
    Params --> PortSpec["修改 port_specs 注册端口形状"]
    PortSpec --> Naming["必要时扩展 node_port_name"]
    Naming --> Lower["在 lower/flat_node 中扁平化"]
    Lower --> Sim["在仿真原语中实现语义"]
    Sim --> Emit["在 emit 中支持导出"]
    Emit --> Validate["在 validate 中添加不变量检查"]
    Validate --> Normalize["必要时更新 normalize_params"]
    Normalize --> Order["必要时更新 emission_order"]
    Order --> Test["添加 roundtrip 与波形测试"]
    Test --> Done(["结束"])
```

**图表来源**
- [graph.rs:58-130](file://verilite-core/src/graph.rs#L58-L130)
- [editor.rs:413-600](file://verilite-core/src/editor.rs#L413-L600)
- [lower.rs:23-135](file://verilite-core/src/lower.rs#L23-L135)
- [validate.rs:128-174](file://verilite-core/src/validate.rs#L128-L174)

**章节来源**
- [graph.rs:58-130](file://verilite-core/src/graph.rs#L58-L130)
- [editor.rs:413-600](file://verilite-core/src/editor.rs#L413-L600)
- [lower.rs:1-135](file://verilite-core/src/lower.rs#L1-L135)
- [validate.rs:128-174](file://verilite-core/src/validate.rs#L128-L174)

## 相邻 crate 的互操作边界

### 与 `verilite-frontend` 的边界

- 前端解析 Verilog AST 后进行 elaboration，构建 `CircuitGraph`，然后通过 `GraphEditor::add_node`、`connect`、`instantiate_submodule` 等方式写入。
- 端口形状由 `port_specs` 与 `naming` 决定，前端不应自行硬编码端口名或槽位。
- 对 `Submodule` 建端口时，即使子图尚未加入 `Project` 也要调用 `port_specs`；因此 `port_specs` 只依赖传入的 `HashMap<GraphId, CircuitGraph>`，而不是完整 `&Project`。

### 与 `verilite-sim` 的边界

仿真内核的合法输入是 `FlatNetlist`，不是 `Project`：

| 接口 | 方向 |
|---|---|
| `lower_to_flat` | core → sim（单向数据产出） |
| `FlatNetlist.drivers` | sim 只读，用作多驱动判据 |
| `FlatNetlist.loads` | sim 的传播入口 |
| `FlatNetlist.ends` | sim 写回输出 |
| `FlatNetlist.stimulus` | sim 读取 `Clock`、`Reset`、`Enable`、`Input` |
| `has_primary_clock` | 上层决策是否需要主时钟 |

仿真期不得触碰编辑期的 `NodeId`、`WireId`、`PortId`，这些只在 `Project` 与 `CircuitGraph` 生命周期中存在。

### 与 `verilite-emit` 的边界

导出器依赖：

- `Project` 的图拓扑；
- `naming::emission_order`、`is_reserved`、`is_legal_identifier`、`root_source_port_name`、`boundary_port_name`；
- `NodeKind` 与 `PrimitiveParams`，以决定输出原语、常数、LUT 表与位宽；
- `validate` 的诊断，以确定导出前是否存在 Error。

### 与 `verilite-app` 的边界

app 层负责：

- 用户操作到 `GraphEditor` 调用的映射；
- `CommandHistory` 的按钮绑定；
- 把 `EditError`、`LoadError`、`VectorError` 显示为界面提示；
- 把 `Diagnostic` 推入 `diagnostics` 面板；
- 把 `StimulusVector` 载入并同步为 `StimulusConfig`。

**章节来源**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)
- [editor.rs:413-600](file://verilite-core/src/editor.rs#L413-L600)
- [lower.rs:1-35](file://verilite-core/src/lower.rs#L1-L35)
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)
- [stimulus.rs:1-165](file://verilite-core/src/stimulus.rs#L1-L165)

## 故障排查

| 症状 | 可能原因 | 排查建议 |
|---|---|---|
| `EditError::UnknownGraph` | 图已删除，或被移除的 Submodule 还在引用 | 先确认 `Project::graphs` 中仍存在该 `GraphId`；删除图前先清除 `removed_instance_keys` |
| `EditError::UnknownNode` | 节点已移出，或图/节点 id 来自另一份副本 | 确保使用同一次 `GraphEditor` 实例获得的 id |
| `EditError::UnknownWire` | 连线已被断开，或使用了旧副本 | 在 disconnect 前保持 wire 由 `connect` 返回或从 graph 查询 |
| `LoadError::VersionMismatch` | 磁盘文件或测试 fixture 的版本号不是当前 `CURRENT_VERSION` | 检查 `Project::current_version()`，或使用 `migrate_v1_to_v2` 过渡 |
| `LoadError::InvalidProject` | JSON 反序列化成功但包含 Error | 打印 `InvalidProject` 内的 `Diagnostic` 列表，找到首条 Error |
| `LowerError::CycleDetected` | `Project::graphs` 存在以 Submodule 形成的环 | 检查哪张图引用了自身或其祖先 |
| `LowerError::UnknownGraph` | Submodule 的 `SubmoduleRef.graph` 不在 `project.graphs` | 确保 instatiate_submodule 后子图仍在图中 |
| 波形中某信号恒 Z | 对应 net 无有效驱动 | 检查 `FlatNetlist.drivers` 是否为空；对时钟看 `clock_boundary_warnings` |
| `StimulusVector::validate` 报位宽不匹配 | 激励比特数与 Input 输出端口 width 不相等 | 检查向量字符串位数，以及与导入/编辑阶段 `port_specs` 的结果 |
| 新增原语端口数量异常 | 未修改 `port_specs` | 搜索 `NodeKind::` 分支，确认新 case 已返回预期数量 |
| rename 后激励丢失 | 路径段未迁移 | 检查 `prepare_rename` 产生的 `migrated` 是否为空，并确认路径前缀匹配 |

**章节来源**
- [error.rs:1-40](file://verilite-core/src/error.rs#L1-L40)
- [project.rs:55-92](file://verilite-core/src/project.rs#L55-L92)
- [editor.rs:1470-1976](file://verilite-core/src/editor.rs#L1470-L1976)
- [lower.rs:23-135](file://verilite-core/src/lower.rs#L23-L135)
- [stimulus_vector.rs:45-150](file://verilite-core/src/stimulus_vector.rs#L45-L150)

## 结论

`verilite-core` 的公共契约围绕四条主线组织：

1. **图模型**：`CircuitGraph`、`Node`、`Port`、`Wire`、`NodeKind`、`PrimitiveParams`。
2. **编辑契约**：`GraphEditor` + `EditCommand` + `CommandHistory` + `Change`，所有修改都必须经历不可变命令提交与增量校验。
3. **降级契约**：`lower_to_flat` 是 `FlatNetlist` 的唯一入口，`drivers`、`loads`、`ends` 共同承担连接语义，仿真不再依赖 `Project`。
4. **错误契约**：`EditError`、`LoadError`、`LowerError`、`VectorError` 分别承担编辑、加载、降级与激励向量四类失败；设计层面的无效性主要通过 `Diagnostic` 传递。

扩展现有功能时，应以 `NodeKind` → `PrimitiveParams` → `port_specs` → `lower` → 仿真 → `emit` → `validate` → 测试这条链路为准绳逐项补齐，并在每次破坏性变更后回归 `Project::to_json` 往返一致性与 `check_all` / `check_incremental`。