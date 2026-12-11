# 图形编辑器：editor 与撤销语义

<cite>
**本文档引用的文件**
- [verilite-core/src/editor.rs](file://verilite-core/src/editor.rs)
- [verilite-core/src/validate.rs](file://verilite-core/src/validate.rs)
- [verilite-core/src/error.rs](file://verilite-core/src/error.rs)
- [verilite-core/src/project.rs](file://verilite-core/src/project.rs)
- [verilite-core/src/graph.rs](file://verilite-core/src/graph.rs)
- [verilite-core/src/lib.rs](file://verilite-core/src/lib.rs)
</cite>

## 目录
1. [引言](#引言)
2. [项目结构与模块关系](#项目结构与模块关系)
3. [核心组件概览](#核心组件概览)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖与校验链](#依赖与校验链)
7. [性能特征与容量限制](#性能特征与容量限制)
8. [最小使用示例流程](#最小使用示例流程)
9. [常见陷阱与排查建议](#常见陷阱与排查建议)
10. [结论](#结论)

## 引言

`editor.rs` 是 Verilite 的核心编辑层，负责对外暴露图编辑 API、维护命令历史，并把每次编辑包装成可执行、可回滚的命令。它并不直接决定电路是否合法；合法性的判定委托给 `validate.rs`，错误类型集中在 `error.rs` 中。

理解这个模块的关键点有三个：

- `GraphEditor` 只是一个操作视图：它持有可变的项目引用、命令历史、修订计数器和诊断收集缓冲区。
- 实际状态变更发生在 `EditCommand::apply` 中；失败时调用对应的 `undo` 实现原状态还原。
- 提交入口统一为 `commit`：先应用、再增量校验、有错误则立即回滚并记录首个错误诊断，否则把命令压入历史栈。

## 项目结构与模块关系

```mermaid
graph TB
    Lib["库出口<br/>lib.rs"] --> Editor["编辑器层<br/>editor.rs"]
    Editor --> Graph["数据模型<br/>graph.rs"]
    Editor --> Project["多图容器<br/>project.rs"]
    Editor --> Validate["不变量校验<br/>validate.rs"]
    Editor --> Error["错误类型<br/>error.rs"]
    Editor --> Naming["命名工具<br/>naming.rs"]
    Editor --> Logic["逻辑位向量<br/>logic.rs"]
    Editor --> Stimulus["激励配置<br/>stimulus.rs"]
```

**图表来源**
- [verilite-core/src/lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)
- [verilite-core/src/editor.rs:1-24](file://verilite-core/src/editor.rs#L1-L24)

编辑器通过 `crate::error::{EditError, LoadError, LowerError}`、`crate::validate`、`crate::graph`、`crate::project` 等内部模块建立依赖关系。对外仅暴露 `GraphEditor`、`CommandHistory`、`Command`、`Change`、`EntityRef`、`PortSpec`、`port_specs`、`bram_address_width` 等符号。

**本节来源**
- [verilite-core/src/lib.rs:15-44](file://verilite-core/src/lib.rs#L15-L44)
- [verilite-core/src/editor.rs:1-24](file://verilite-core/src/editor.rs#L1-L24)

## 核心组件概览

### `GraphEditor`：编辑期视图

| 字段 | 类型 | 作用 |
|---|---|---|
| `project` | `&'a mut Project` | 当前编辑的目标项目，包括所有子图和根图。 |
| `history` | `&'a mut CommandHistory` | 撤销栈与重做栈的管理者。 |
| `revision` | `&'a mut u64` | 编辑器视角的“当前版本号”或“可见状态快照号”。 |
| `diagnostics` | `&'a mut Vec<Diagnostic>` | 向调用方返回的诊断信息累积缓冲区。 |

构造函数只接收上述四个可变引用，不保存自身对象的生命周期以外的引用。这意味着一个 `Project` 在同一时刻只能被一个活跃的 `GraphEditor` 访问；如果需要在同一项目中并行编辑，应使用独立的历史、修订和诊断缓冲区。

`GraphEditor` 提供以下公共编辑方法：

| 方法 | 主要行为 | 典型失败原因 |
|---|---|---|
| `add_node` | 按节点形状创建端口、节点并提交命令 | 未知图、校验报错 |
| `remove_node` | 保存节点、端口、连线、布局及关联激励快照后删除 | 未知图、未知节点 |
| `rename_node` | 检查名称迁移冲突，仅当名称确实变化时才提交 | 未知图、未知节点、激励键冲突 |
| `update_node` | 同时准备改名与参数更新，必要时退化为仅参数更新 | 同名情况、非法参数形状变化 |
| `set_params` | 替换节点参数并重新计算旧端口到新端口的映射 | 端口形状发生破坏性变化时的连接清理 |
| `move_node` | 在布局数据中移动节点位置 | 未知节点 |
| `connect` | 创建信号，校验两个端口同属对应节点 | 端口不属于该节点、未知图 |
| `disconnect` | 根据 `WireId` 移除信号 | 未知图、未知信号 |
| `create_subgraph` | 创建空子图 | 名称或 ID 策略由编辑器管理 |
| `delete_subgraph` | 保存子图快照和受影响的激励标记后删除 | 尝试删除根图、未知图 |
| `instantiate_submodule` | 实例化子图边界，并消费匹配的已删除键 | 父图或子图不存在 |
| `encapsulate` | 选区封装为子图，自动生成边界节点与跨界连线 | 选区为空、包含输入输出等边界节点、未知节点 |
| `set_clock / set_reset / set_enable / set_input` | 修改指定实例路径的激励 | 无 |
| `recover_removed_key / clear_removed_key` | 处理已删除实例恢复与无条件清理 | 不存在对应键或缺少匹配实例 |
| `undo / redo` | 调用历史栈并递增修订号 | 历史为空 |

此外还有私有辅助方法：

- `prepare_rename`：读取旧名、构造激励迁移表、做冲突检测。
- `prepare_params`：规范化参数、生成新端口、找出被删掉的旧端口所牵连的信号。
- `set_stimulus`：比较新旧激励值，构造 `SetStimulus` 命令。
- `drop_removed_key`：查找索引，可选要求仍指向目标图的实例。
- `commit`：应用命令、增量校验、失败回滚、成功压栈并递增 `revision`。
- `reject`：记录诊断并返回带错误码的 `EditError`。

**本节来源**
- [verilite-core/src/editor.rs:1509-1523](file://verilite-core/src/editor.rs#L1509-L1523)
- [verilite-core/src/editor.rs:1525-1625](file://verilite-core/src/editor.rs#L1525-L1625)
- [verilite-core/src/editor.rs:1627-1720](file://verilite-core/src/editor.rs#L1627-L1720)
- [verilite-core/src/editor.rs:1721-1870](file://verilite-core/src/editor.rs#L1721-L1870)
- [verilite-core/src/editor.rs:1872-1935](file://verilite-core/src/editor.rs#L1872-L1935)
- [verilite-core/src/editor.rs:1937-1987](file://verilite-core/src/editor.rs#L1937-L1987)
- [verilite-core/src/editor.rs:1989-2030](file://verilite-core/src/editor.rs#L1989-L2030)
- [verilite-core/src/editor.rs:2032-2070](file://verilite-core/src/editor.rs#L2032-L2070)
- [verilite-core/src/editor.rs:2072-2120](file://verilite-core/src/editor.rs#L2072-L2120)
- [verilite-core/src/editor.rs:2121-2175](file://verilite-core/src/editor.rs#L2121-L2175)
- [verilite-core/src/editor.rs:2177-2220](file://verilite-core/src/editor.rs#L2177-L2220)
- [verilite-core/src/editor.rs:2222-2280](file://verilite-core/src/editor.rs#L2222-L2280)
- [verilite-core/src/editor.rs:2282-2315](file://verilite-core/src/editor.rs#L2282-L2315)

### 数据结构与结构关系

```mermaid
classDiagram
    class GraphEditor {
        +project Project
        +history CommandHistory
        +revision u64
        +diagnostics Vec~Diagnostic~
        +add_node(...)
        +remove_node(...)
        +rename_node(...)
        +update_node(...)
        +set_params(...)
        +connect(...)
        +disconnect(...)
        +create_subgraph(...)
        +delete_subgraph(...)
        +instantiate_submodule(...)
        +encapsulate(...)
        +undo()
        +redo()
        -commit(...)
        -reject(...)
    }

    class CommandHistory {
        -undo VecDeque~Command~
        -redo VecDeque~Command~
        -max_depth usize
        +push(...)
        +undo(...)
        +redo(...)
        +clear()
        +len()
        +can_undo()
        +can_redo()
    }

    class EditCommand {
        <<trait-like data enum>>
        +apply(Project)
        +undo(Project)
        +changed_ids() Vec~EntityRef~
    }

    class Change {
        <<data enum>>
        NodeAdded
        NodeRemoved
        NodeRenamed
        ParamsSet
        NodeMoved
        WireAdded
        WireRemoved
        SubgraphCreated
        SubgraphDeleted
        SubmoduleInstantiated
        Encapsulated
        StimulusSet
    }

    class Project {
        +graphs HashMap
        +root GraphId
        +stimulus StimulusConfig
        +version u32
        +next_graph_id u64
        +resolve_path(...)
    }

    class CircuitGraph {
        +id GraphId
        +name String
        +nodes HashMap
        +wires HashMap
        +ports HashMap
        +layout LayoutData
        +next_node_id u64
        +next_wire_id u64
        +next_port_id u64
    }

    GraphEditor --> CommandHistory : "调用撤销重做"
    CommandHistory --> EditCommand : "存放与反向执行"
    EditCommand --> Project : "修改状态"
    EditCommand --> CircuitGraph : "写入节点、端口、信号"
    GraphEditor --> Change : "提交时构造轻量描述"
    GraphEditor --> Project : "通过指针访问全部子图"
```

**图表来源**
- [verilite-core/src/editor.rs:1509-1523](file://verilite-core/src/editor.rs#L1509-L1523)
- [verilite-core/src/editor.rs:40-120](file://verilite-core/src/editor.rs#L40-L120)
- [verilite-core/src/editor.rs:40-70](file://verilite-core/src/editor.rs#L40-L70)
- [verilite-core/src/editor.rs:560-740](file://verilite-core/src/editor.rs#L560-L740)
- [verilite-core/src/project.rs:15-30](file://verilite-core/src/project.rs#L15-L30)
- [verilite-core/src/graph.rs:140-175](file://verilite-core/src/graph.rs#L140-L175)

### `CommandHistory` 与默认深度

| 成员 | 类型 | 含义 |
|---|---|---|
| `undo` | `VecDeque<Box<dyn Command>>` | 自顶向下出栈用于回滚的命令队列。 |
| `redo` | `VecDeque<Box<dyn Command>>` | 保存待重做的命令。 |
| `max_depth` | `usize` | 最大历史记录条数；超出时从队首丢弃最老命令。 |

新增命令的行为要点：

1. 清空重做队列。
2. 将命令推入 `undo` 队尾。
3. 若 `undo.len() > max_depth`，从队头弹出。

`Undo` 从队尾弹出命令、执行 `undo`，再把命令压入 `redo`。  
`Redo` 从 `redo` 弹出命令、执行 `apply`，再把命令压回 `undo`。

默认的 100 深度并非硬编码常量，而是由调用方在构建 `CommandHistory` 时传入；测试代码中的默认示例值为 100。因此文档应表述为“默认示例深度为 100”，而不是“API 强制 100”。

**本节来源**
- [verilite-core/src/editor.rs:40-120](file://verilite-core/src/editor.rs#L40-L120)
- [verilite-core/src/editor.rs:2410-2417](file://verilite-core/src/editor.rs#L2410-L2417)

### `Change`：增量校验的轻量描述

`Change` 不包含完整前镜像或后镜像，仅告诉校验器哪些图可能受影响。例如：

- `NodeAdded` / `NodeRemoved` / `ParamsSet` / `NodeMoved` / `WireAdded` / `WireRemoved` 指定所属图。
- `SubgraphCreated` / `SubgraphDeleted` 触发全局范围校验。
- `Encapsulated` 同时影响父图与子图。
- `StimulusSet` 也触发更宽范围，因为激励路径可能与图层级相关。
- `NodeRenamed` / `NodeRemoved` 需要重新计算所有使用该图作为子模块实例的其他父图。

`validate.rs` 中的 `incremental_scope` 把这些语义转换成需重新检查的图列表，以及是否要运行项目级校验。

**本节来源**
- [verilite-core/src/editor.rs:26-70](file://verilite-core/src/editor.rs#L26-L70)
- [verilite-core/src/validate.rs:46-95](file://verilite-core/src/validate.rs#L46-L95)

## 架构总览

编辑器整体遵循“应用 → 校验 → 回滚或持久化”的统一流水线。

```mermaid
flowchart TD
    Call["调用 add_node / connect / encapsulate 等"] --> Prepare["准备命令所需的前镜像与副作用信息"]
    Prepare --> Commit["commit(cmd, change)"]
    Commit --> Apply["cmd.apply(project)"]
    Apply --> Check["validate::check_incremental_all"]
    Check --> HasError{"存在 Severity::Error ?"}
    HasError -->|是| Undo["cmd.undo(project)"]
    Undo --> Reject["记录诊断并返回 EditError::Diagnostic"]
    HasError -->|否| Push["history.push(cmd)"]
    Push --> Bump["revision 自增"]
    Bump --> ReturnOk["返回成功"]
```

**图表来源**
- [verilite-core/src/editor.rs:2282-2315](file://verilite-core/src/editor.rs#L2282-L2315)

## 详细组件分析

### 编辑操作 API

#### 节点创建与删除

`add_node` 从目标图的 `next_node_id` 与 `next_port_id` 取得实体编号，然后按 `port_specs` 生成端口，构造 `AddNode` 命令，并以 `Change::NodeAdded` 提交。

`remove_node` 会收集四部分内容：

1. 节点副本。
2. 节点的已有端口副本。
3. 与该节点相连的所有信号副本。
4. 布局中的位置和折叠状态。

如果是子模块实例，还会构造关联的 `RemovedInstanceKey`。删除成功后，`removed_instance_keys` 会被扩展，以便后续恢复逻辑或验证规则识别这是“用户显式删除的实例”。

#### 连边与断开

`connect` 会：

1. 检查两个端口是否存在且属于对应节点。
2. 复用信号宽度。
3. 构造 `Connect` 命令并以 `Change::WireAdded` 提交。

`disconnect` 从图中找到信号，克隆后以 `Change::WireRemoved` 提交。由于采用“先应用、再校验、失败回滚”的策略，`connect` 真正落图的信号若在后续校验阶段被发现非法，也会被 `undo` 撤回。

需要注意的是：`connect` 只做端口归属校验；多驱动、端口方向、边界规则等更多不变量由 `validate.rs` 负责。

#### 端口绑定与形状变更

`set_params` 与 `update_node` 都调用 `prepare_params`。该方法：

1. 对参数做归一化。
2. 读取旧节点、旧参数、旧端口。
3. 用 `port_specs` 生成新端口规范。
4. 对相同名称的端口尽量复用 `PortId`，为新端口分配新 id。
5. 找出不再存在的旧端口所牵涉的信号，放入 `removed_wires`。

`Apply` 时按顺序删除旧端口、插入新端口、删除被遗弃信号、写回节点端口 id 列表并更新 `next_port_id`。`Undo` 执行逆序恢复。

对于普通加法器等算子，没有显式的“绑定端口” API；端口绑定通过 `connect` 完成。子模块实例的端口则由 `port_specs(Submodule)` 从子图边界生成，并通过 `encapsulate` 或 `instantiate_submodule` 自动填充。

#### 复制粘贴与多选

仓库的 `GraphEditor` 当前没有暴露名为 `copy` / `paste` 的方法。但它的抽象为这些功能提供了基础能力：

- `changed_ids()` 会把命令涉及的所有节点、端口、信号、图标识列出，可作为 UI 选中集。
- `CircuitGraph` 支持克隆。
- 子图可以通过 `create_subgraph` + `encapsulate` 间接实现“打包到子图”的操作。

如果需要真正的“跨图复制粘贴”，上层 UI 或前端需要自行遍历节点、端口、信号、布局和激励信息；编辑器本身不提供顶层 `copy_paste`。

#### 封装为子图

`encapsulate` 是编辑器中最复杂的单点操作之一，其关键语义如下：

```mermaid
flowchart TD
    Start(["选择一组节点"]) --> Sort["去重排序"]
    Sort --> Empty{"是否至少一个节点?"}
    Empty -->|否| Error["返回参数无效错误"]
    Empty -->|是| CheckMissing{"是否存在不在图中的节点?"}
    CheckMissing -->|是| Unknown["返回未知节点错误"]
    CheckMissing -->|否| CheckBoundary{"是否选择输入输出等边界节点?"}
    CheckBoundary -->|是| BoundaryErr["禁止封装边界节点"]
    CheckBoundary -->|否| Build["Encapsulation::build 构建子图与跨界方案"]
    Build --> Conflict{"激励路径迁移是否冲突?"}
    Conflict -->|是| MigrationErr["返回激励冲突错误"]
    Conflict -->|否| Plan["生成 prev_parent / next_parent / next_child / migrated"]
    Plan --> Submit["提交 Encapsulate 命令"]
    Submit --> Success(["返回子图与实例节点 id"])
```

**图表来源**
- [verilite-core/src/editor.rs:2072-2175](file://verilite-core/src/editor.rs#L2072-L2175)
- [verilite-core/src/editor.rs:1281-1320](file://verilite-core/src/editor.rs#L1281-L1320)

封装过程中，`Encapsulation::build` 会：

- 复制到子图：选区节点及其端口、位置、折叠状态。
- 扫描所有信号：组内信号保留在子图；跨界信号在父图保留并改为接入新的边界节点，子图内部补接一条同源信号。
- 生成唯一名称：避免与已有节点名冲突。
- 新建边界 Input / Output 节点，并用 `unique_name` 避免重复。
- 生成父图上的 `Submodule` 节点。
- 计算激励路径迁移映射，使得位于该节点下的激励在重命名后仍指向正确实例。

#### 选择、平移缩放与撤销调用点

编辑器没有直接暴露 `select` / `deselect` / `pan` / `zoom` 方法。这类信息一般由 UI 侧维护，并在拖动时调用 `move_node`。

`move_node` 是当前唯一公开修改布局位置的方法；它在命令中记录旧的布局坐标或 `None`。如果节点原本没有位置，回滚时会删除位置条目。

撤销与重做的调用点是统一的：

| 用户动作 | 编辑器回调 | 结果 |
|---|---|---|
| 提交成功编辑 | `commit` 内部 `history.push` | 加入 undo 栈 |
| 用户点击撤销 | `undo` | 弹出命令执行 `undo`，`revision` 自增 |
| 用户点击重做 | `redo` | 弹出命令执行 `apply`，`revision` 自增 |
| 编辑失败 | 不调用 `push`，也不修改 `revision` | 保持调用前状态 |
| 历史溢出 | `push` 自动丢弃最老命令 | 最早命令无法继续回滚 |

**本节来源**
- [verilite-core/src/editor.rs:1525-1567](file://verilite-core/src/editor.rs#L1525-L1567)
- [verilite-core/src/editor.rs:1627-1667](file://verilite-core/src/editor.rs#L1627-L1667)
- [verilite-core/src/editor.rs:1671-1720](file://verilite-core/src/editor.rs#L1671-L1720)
- [verilite-core/src/editor.rs:1721-1835](file://verilite-core/src/editor.rs#L1721-L1835)
- [verilite-core/src/editor.rs:1837-1935](file://verilite-core/src/editor.rs#L1837-L1935)
- [verilite-core/src/editor.rs:1989-2030](file://verilite-core/src/editor.rs#L1989-L2030)
- [verilite-core/src/editor.rs:2121-2175](file://verilite-core/src/editor.rs#L2121-L2175)
- [verilite-core/src/editor.rs:2177-2220](file://verilite-core/src/editor.rs#L2177-L2220)
- [verilite-core/src/editor.rs:2282-2295](file://verilite-core/src/editor.rs#L2282-L2295)

### 撤销栈的完整语义

```mermaid
stateDiagram-v2
    [*] --> 空闲
    空闲 --> 已应用 : "提交 edit_command"
    已应用 --> 已回滚 : "调用 history.undo"
    已回滚 --> 已应用 : "调用 history.redo"
    已应用 --> 已截断 : "再次提交编辑"
    已回滚 --> 已截断 : "再次提交编辑"
    已截断 --> 已应用 : "历史未耗尽时继续撤销"
    已截断 --> 不可回滚 : "最多 100 步后被丢弃"
```

**图表来源**
- [verilite-core/src/editor.rs:72-120](file://verilite-core/src/editor.rs#L72-L120)
- [verilite-core/src/editor.rs:2282-2315](file://verilite-core/src/editor.rs#L2282-L2315)

#### `mark_applied()` 与 `discard()` 的差异

`editor.rs` 中没有叫 `mark_applied()` 或 `discard()` 的公共 API。更接近这两个语义的实现是：

- “应用”语义体现在 `commit` 的分支成功路径：把命令压入历史、递增 `revision`。
- “丢弃”语义体现在两处：
  1. `CommandHistory::push` 在队列长度超过 `max_depth` 时丢弃队首命令，这使最早的状态不可回滚。
  2. `discard()` 在语义上接近 `GraphEditor` 构造函数的外部所有者主动重置历史，例如清除历史缓冲、创建新编辑器；仓库中 `command_history.clear()` 会清空 `undo` 与 `redo`，但不会回滚已经应用的命令。

调用方的真实时机应当理解为：

| 场景 | 推荐动作 | 理由 |
|---|---|---|
| 用户确认保存项目 | 保持现有历史，但可以把 `revision` 视为保存前的可见版本 | 用户通常希望继续撤销到最近一次保存前的状态 |
| 加载新项目 | 清空历史并重置 `revision` | 旧命令不再能回滚到另一个项目 |
| 放弃临时编辑 | 不要直接丢弃历史，应先判断是否需要回滚到某个已知状态 | 简单 `clear()` 会让已应用的编辑变得无法回溯 |
| 批量批注或导出阶段 | 可考虑暂停日志收集，但不必丢弃有效命令 | 命令数量受 `max_depth` 限制 |

**本节来源**
- [verilite-core/src/editor.rs:72-120](file://verilite-core/src/editor.rs#L72-L120)
- [verilite-core/src/editor.rs:103-110](file://verilite-core/src/editor.rs#L103-L110)
- [verilite-core/src/editor.rs:2282-2315](file://verilite-core/src/editor.rs#L2282-L2315)

### 编辑期校验

校验不是由编辑器硬编码，而是通过 `validate.rs` 提供的函数族调用。

| 函数 | 用途 |
|---|---|
| `check_all` | 检查所有图及项目级别规则，返回全量诊断。 |
| `check` | 只要出现 `Severity::Error` 就返回错误集合。 |
| `check_incremental_all` | 根据 `Change` 缩小检查范围。 |
| `check_incremental` | 返回首个错误诊断或成功。 |

`commit` 实际使用的是 `check_incremental_all`，并把所有诊断追加到编辑器持有的 `diagnostics` 缓冲区，而把首个错误转为 `EditError::Diagnostic`。

`validate.rs` 中还定义了若干具体规则，例如：

- `check_root_boundary`：检查根图边界节点必须携带 `Boundary` 参数、名字必须合法、根边界必须是 `PortKind::Data` 且不能使用保留字。
- `check_submodule_port`：检查子模块参考的图是否存在、父图是否存在、子图端口是否与父图期望一致。

这些规则共同构成“多驱动冲突高亮”的基础：`validate.rs` 产出的诊断数组含 `DiagCode`、`Severity`、消息文本；编辑器负责把其中第一个错误挑出来，转换为失败，并保留全部诊断供 UI 展示。

```mermaid
sequenceDiagram
    participant UI as "界面或上层调用者"
    participant Editor as "GraphEditor"
    participant Cmd as "EditCommand"
    participant Project as "Project"
    participant Validate as "validate.rs"

    UI->>Editor: "add_node / connect / encapsulate"
    Editor->>Cmd: "构造命令"
    Editor->>Editor: "commit(cmd, change)"
    Editor->>Project: "cmd.apply"
    Project-->>Editor: "项目已修改"
    Editor->>Validate: "check_incremental_all(project, change)"
    Validate-->>Editor: "全量增量诊断"
    alt 存在错误
        Editor->>Project: "cmd.undo"
        Editor-->>UI: "EditError::Diagnostic"
    else 通过
        Editor->>Editor: "history.push"
        Editor-->>UI: "Ok"
    end
```

**图表来源**
- [verilite-core/src/editor.rs:2282-2315](file://verilite-core/src/editor.rs#L2282-L2315)
- [verilite-core/src/validate.rs:10-45](file://verilite-core/src/validate.rs#L10-L45)

**本节来源**
- [verilite-core/src/editor.rs:2282-2315](file://verilite-core/src/editor.rs#L2282-L2315)
- [verilite-core/src/validate.rs:1-95](file://verilite-core/src/validate.rs#L1-L95)
- [verilite-core/src/validate.rs:97-140](file://verilite-core/src/validate.rs#L97-L140)
- [verilite-core/src/validate.rs:142-200](file://verilite-core/src/validate.rs#L142-L200)

### 错误类型与抛出场景

`error.rs` 定义三类核心错误：

| 错误类型 | 说明 | 常见触发点 |
|---|---|---|
| `EditError` | 编辑器操作失败 | 图不存在、节点不存在、信号不存在、历史为空、校验失败 |
| `LoadError` | 项目加载失败 | JSON 解析失败、版本不匹配、项目校验失败 |
| `LowerError` | 扁平化过程失败 | 未知图、子图循环、无效图 |

`EditError` 中与本编辑器最直接相关的是：

- `UnknownGraph`
- `UnknownNode`
- `UnknownWire`
- `HistoryEmpty`
- `Diagnostic`

其中 `Diagnostic` 是最容易被忽略的类型：多数“看起来合理”的编辑失败不会返回结构错误，而是携带 `validate` 产出的诊断，例如根节点端口种类不合法、源节点不在根、重复实例名或激励冲突。

| 调用点 | 典型错误 |
|---|---|
| `add_node` 时目标图不存在 | `UnknownGraph` |
| `remove_node` 时节点不存在 | `UnknownNode` |
| `connect` 中端口不属于该节点 | `Diagnostic`，消息中包含端口与节点 |
| `disconnect` 中信号不存在 | `UnknownWire` |
| `undo / redo` 时栈为空 | `HistoryEmpty` |
| 提交后违反不变量 | `Diagnostic` |
| `rename_node` / `encapsulate` 激励路径冲突 | `Diagnostic` |
| `recover_removed_key` 无匹配实例 | `Diagnostic` |

**本节来源**
- [verilite-core/src/error.rs:1-40](file://verilite-core/src/error.rs#L1-L40)
- [verilite-core/src/editor.rs:1989-2030](file://verilite-core/src/editor.rs#L1989-L2030)
- [verilite-core/src/editor.rs:2121-2175](file://verilite-core/src/editor.rs#L2121-L2175)
- [verilite-core/src/editor.rs:2222-2280](file://verilite-core/src/editor.rs#L2222-L2280)

### `Command` 与 `EditCommand` 的关系

`Command` 是一个 trait，只声明三个方法：

| 方法 | 行为 |
|---|---|
| `apply(&self, project: &mut Project)` | 正向写入 `Project` 内部结构。 |
| `undo(&self, project: &mut Project)` | 恢复到 apply 前的状态。 |
| `changed_ids(&self) -> Vec<EntityRef>` | 列出本次操作影响的可观察实体。 |

`EditCommand` 是所有具体编辑操作的枚举。它把前后镜像集中存储：

- `prev_next_node` / `prev_next_port` / `prev_next_wire` / `prev_next_graph`
- `old_params` / `new_params`
- `old_ports` / `new_ports`
- `removed_wires`
- `node` / `ports` / `wire` / `snapshot`

这种设计使每次编辑都可以精确回滚，而不需要额外快照整张图，除了 `Encapsulate` 这类复杂重构选择直接复制整图。

**本节来源**
- [verilite-core/src/editor.rs:22-34](file://verilite-core/src/editor.rs#L22-L34)
- [verilite-core/src/editor.rs:560-740](file://verilite-core/src/editor.rs#L560-L740)
- [verilite-core/src/editor.rs:742-1280](file://verilite-core/src/editor.rs#L742-L1280)
- [verilite-core/src/editor.rs:1282-1320](file://verilite-core/src/editor.rs#L1282-L1320)

## 依赖与校验链

```mermaid
graph LR
    Editor["GraphEditor"] --> Command["EditCommand"]
    Command --> History["CommandHistory"]
    Command --> Validate["validate"]
    Command --> Project["Project"]
    Command --> Graph["CircuitGraph"]
    Command --> Name["naming"]
    Command --> Stimulus["stimulus"]
    Editor --> Diagnostics["diagnostics 缓冲区"]
```

**图表来源**
- [verilite-core/src/editor.rs:1-24](file://verilite-core/src/editor.rs#L1-L24)
- [verilite-core/src/editor.rs:742-1280](file://verilite-core/src/editor.rs#L742-L1280)
- [verilite-core/src/editor.rs:2282-2315](file://verilite-core/src/editor.rs#L2282-L2315)

关键依赖方向是单向的：编辑器依赖数据模型、校验器、命名工具和激励系统，但不反过来被它们调用。这样可以避免循环依赖，也使命令可以脱离编辑器单独测试 `apply` / `undo`。

## 性能特征与容量限制

| 维度 | 表现 |
|---|---|
| 历史空间复杂度 | O(max_depth)，每条命令保存必要镜像，`encapsulate` 除外会保存整图副本。 |
| 单次节点添加 | 生成端口为常数开销；哈希表插入为均摊 O(1)。 |
| 删除节点 | 需收集相关信号；信号过滤基于线性扫描。 |
| 封装 | 需要扫描所有信号、重建子图、重新计算名称、扫描所有图寻找激励路径。这是编辑器中较重的操作。 |
| 校验 | `check_all` 对所有图线性扫描；增量路径只检查受影响图。 |
| 撤销成本 | O(1) 出栈，但 `apply` / `undo` 对哈希表的读写次数取决于命令类型。 |
| 内存 | `Encapsulation` 同时持有 `prev_parent` 和 `next_parent`，因此提交瞬间可能出现双份父图快照；命令进入历史后即被历史栈持有。 |

由于 `validate` 先被 `check_incremental_all` 调用，编辑器提交后会产生完整的增量诊断清单。对大型工程，频繁调用会导致诊断组装耗时增加。生产环境通常应在 UI 层对诊断聚合与渲染做节流。

[本节为一般性分析，不直接分析具体源代码行]

## 最小使用示例流程

下面的流程不展示具体源码行，而是描述调用序列与返回值语义。

1. **创建项目与编辑器**
   - 初始化 `Project`。
   - 初始化 `CommandHistory`，示例默认深度 100。
   - 准备 `revision` 计数器与 `diagnostics` 缓冲区。
   - 调用 `GraphEditor::new`。

2. **创建子图**
   - 调用 `create_subgraph` 得到子图 ID。
   - 如需根图边界节点，可在子图中创建带 `Boundary` 参数的输入或输出节点。

3. **添加节点**
   - 调用 `add_node`。
   - 成功返回节点 ID；失败返回 `EditError`，并把诊断写入 `diagnostics`。

4. **连接信号**
   - 从节点的 `ports` 中找到输入端口 id。
   - 调用 `connect` 把输出端口连接到输入端口。
   - 成功返回 `WireId`。

5. **移动布局**
   - 调用 `move_node` 设置节点二维位置。

6. **封装为子图**
   - 取已创建的若干节点 id 数组。
   - 调用 `encapsulate`，得到 `(child_graph_id, instance_node_id)`。

7. **提交或回滚**
   - 所有成功编辑都会进入撤销栈，`revision` 递增。
   - 调用 `undo` 回退最后一步。
   - 调用 `redo` 重放最后一步。
   - 如果历史为空，`undo` / `redo` 返回 `HistoryEmpty`。

8. **查看诊断**
   - 无论成功或失败，`diagnostics` 都可能包含警告与信息。
   - UI 应优先展示其中的错误项。

```mermaid
sequenceDiagram
    participant Main as "主流程"
    participant Editor as "GraphEditor"
    participant Project as "Project"
    participant History as "CommandHistory"

    Main->>Editor: "create_subgraph(name)"
    Editor->>Project: "写入子图"
    Editor->>History: "push CreateSubgraph"
    Main->>Editor: "add_node(graph, kind, name, params)"
    Editor->>Project: "写入节点与端口"
    Editor->>History: "push AddNode"
    Main->>Editor: "connect(graph, out, in)"
    Editor->>Project: "写入信号"
    Editor->>History: "push Connect"
    Main->>Editor: "undo()"
    Editor->>History: "pop undo"
    Editor->>Project: "exec undo"
    Main->>Editor: "redo()"
    Editor->>History: "pop redo"
    Editor->>Project: "exec apply"
```

**图表来源**
- [verilite-core/src/editor.rs:2282-2315](file://verilite-core/src/editor.rs#L2282-L2315)
- [verilite-core/src/editor.rs:1937-1987](file://verilite-core/src/editor.rs#L1937-L1987)
- [verilite-core/src/editor.rs:1525-1667](file://verilite-core/src/editor.rs#L1525-L1667)
- [verilite-core/src/editor.rs:2177-2220](file://verilite-core/src/editor.rs#L2177-L2220)

## 常见陷阱与排查建议

### 重复节点 ID 与 ID 自增

节点、端口、信号、子图 id 都来自各容器的 `next_*_id`。封装等操作会使用 `bump_ids` 把子图计数器抬升到现有最大值之上，以避免合并时撞车。

排查建议：

- 不要手写 `next_node_id`；始终通过 `add_node` / `instantiate_submodule` 获取 id。
- 如果手动构造图并直接赋值 `next_*_id`，必须在 `insert` 后调用 `rebuild_name_index`。
- 封装前选区中的节点 id 必须由同一个 `GraphEditor` 或同一项目状态给出，不要把来自其他项目状态的 id 混进这次编辑。

**本节来源**
- [verilite-core/src/editor.rs:1360-1380](file://verilite-core/src/editor.rs#L1360-L1380)
- [verilite-core/src/graph.rs:155-175](file://verilite-core/src/graph.rs#L155-L175)

### 悬空信号与端口错位

`connect` 只校验端口归属，不校验两端的端口方向是否“对称”。如果一端是 `Direction::Out`，另一端误配成 `Direction::In` 或其他不匹配端口，最终会在 `validate` 或 `lower` 阶段暴露。

排查建议：

- 打印 `from` 与 `to` 所在节点的 `kind`。
- 使用 `port_specs` 的输出名称和方向来对照，不要硬编码字符串。
- 若 `connect` 返回 `Diagnostic`，先看消息中是否提示端口不属于该节点。
- 若 `disconnect` 返回 `UnknownWire`，说明信号已被删除或未在此图中创建。

**本节来源**
- [verilite-core/src/editor.rs:1872-1935](file://verilite-core/src/editor.rs#L1872-L1935)
- [verilite-core/src/editor.rs:1989-2030](file://verilite-core/src/editor.rs#L1989-L2030)

### 撤销后再编辑导致历史失效

`CommandHistory::push` 总是先清空 `redo`。这意味着：

- 撤销到一半后，如果再提交新命令，之后所有“之前跳过的重做路径”都会被丢弃。
- 不能假定“撤销后仍可重做”。

排查建议：

- 把 `revision` 视为“当前已验证的可见版本”，而不是绝对时间戳。
- UI 的“前进”按钮只在 `can_redo()` 为真时启用。
- 如果要保留多个编辑轨迹，应在不同会话中使用独立的 `GraphEditor` / `CommandHistory`。

**本节来源**
- [verilite-core/src/editor.rs:82-95](file://verilite-core/src/editor.rs#L82-L95)
- [verilite-core/src/editor.rs:2177-2190](file://verilite-core/src/editor.rs#L2177-L2190)

### 名称变更与激励路径冲突

`rename_node` 和 `encapsulate` 都会迁移激励路径。若目标路径已经被别的激励占用，则会返回激励冲突诊断。

排查建议：

- 先读 `diagnostics` 中是否有 `"collides with an existing stimulus key"`。
- 注意 `update_node` 在名称未变化时会退化为只改参数，不产生 `RenameNode` 命令。
- 激励迁移基于实例路径前缀，不要假设重命名一定改变路径。

**本节来源**
- [verilite-core/src/editor.rs:1671-1720](file://verilite-core/src/editor.rs#L1671-L1720)
- [verilite-core/src/editor.rs:1721-1795](file://verilite-core/src/editor.rs#L1721-L1795)
- [verilite-core/src/editor.rs:2317-2355](file://verilite-core/src/editor.rs#L2317-L2355)

### 已删除实例键与恢复条件不一致

删除子模块实例时不会销毁子图，而是把对应实例加入 `removed_instance_keys`。恢复时必须满足“路径解析到的节点确实是指向该图的子模块实例”这一条件。

排查建议：

- `recover_removed_key` 失败时会提示不存在匹配实例。
- `has_matching_instance` 会先查 `Project::resolve_path`，再判断是否为目标子图的实例。
- 如果只是创建了任意同名节点，不足以自动消费或删除标记；`add_node` 也不会隐式消费已删除键。

**本节来源**
- [verilite-core/src/editor.rs:2121-2175](file://verilite-core/src/editor.rs#L2121-L2175)
- [verilite-core/src/project.rs:90-110](file://verilite-core/src/project.rs#L90-L110)

### 忘记读取 `diagnostics`

编辑器即使成功也会把诊断追加到 `diagnostics`；失败时也会记录首个错误。如果 UI 只显示返回的 `Result`，会漏掉大量 Warning、Info 以及首次失败的详细信息。

排查建议：

- 每个编辑批次结束后统一检查 `diagnostics`。
- 优先过滤 `Severity::Error`。
- 对成功分支也保留 Info 级别诊断，便于用户发现潜在命名或规格问题。

**本节来源**
- [verilite-core/src/editor.rs:2282-2315](file://verilite-core/src/editor.rs#L2282-L2315)
- [verilite-core/src/error.rs:1-20](file://verilite-core/src/error.rs#L1-L20)

## 结论

`editor.rs` 的核心价值是把一系列“可能对图结构产生副作用”的操作收敛成一个可审计、可回滚、可增量校验的接口。`GraphEditor` 负责采集前镜像、构造命令、委派验证、控制历史；`EditCommand` 负责正向改写与精确还原；`CommandHistory` 负责生命周期与深度上限；`validate.rs` 负责不变量与错误诊断；`error.rs` 承担跨模块失败信息的结构化表达。

在实际使用中，最需要注意的四点是：

1. 不要直接改动 `Project` 的内部容器；应走 `GraphEditor` 的公开方法以保证撤销语义正确。
2. 失败不代表状态改变，但成功的失败诊断仍需由调用方消费。
3. 撤销后新增编辑会清空重做路径，这不是 bug，而是命令栈的一致性约束。
4. 复杂重构如封装会同时保存多个大图快照；应避免在未校验的情况下反复调用高代价操作。