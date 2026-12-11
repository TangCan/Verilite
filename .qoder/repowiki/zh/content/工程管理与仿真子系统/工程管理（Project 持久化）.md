# 工程管理（Project 持久化）

<cite>
**本文档引用的文件**
- [project.rs](file://verilite-core/src/project.rs)
- [graph.rs](file://verilite-core/src/graph.rs)
- [layout.rs](file://verilite-core/src/layout.rs)
- [stimulus.rs](file://verilite-core/src/stimulus.rs)
- [error.rs](file://verilite-core/src/error.rs)
- [diag.rs](file://verilite-core/src/diag.rs)
- [validate.rs](file://verilite-core/src/validate.rs)
- [bridge.rs](file://verilite-app/src/bridge.rs)
- [project.rs](file://verilite-app/src/ui/project.rs)
</cite>

## 目录

1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖分析](#依赖分析)
7. [性能考量](#性能考量)
8. [故障排除指南](#故障排除指南)
9. [结论](#结论)
10. [附录](#附录)

## 简介

本工程持久化子功能负责把内存中的电路工程对象序列化为磁盘上的 `.vlproj` JSON 文件，并支持从该文件重新载入。其核心实现位于 `verilite-core` 的 `Project` / `LoadedProject` 结构体与 `to_json` / `from_json` 方法；应用层通过 `verilite-app` 的桥接模块 `bridge` 暴露 `save_project_file` / `load_project_file` 两个接口供 UI 调用。

本文件围绕以下主题展开：

- `Project`、`LoadedProject` 的职责划分（编辑层数据 vs 加载后绑定 ID）
- `.vlproj` JSON 字段约定（字符串标识符 vs 整数 ID）
- 新建工程与首次打开文件的自动创建行为
- 保存流程（遍历 circuit graph 收集节点/端口/边/信号 + 忽略的运行时字段）
- 加载流程（解析路径、`LoadError` 错误类型、UI 降级回退）
- 子模块实例化数据的存储方式
- 常见问题与最小可用示例代码

## 项目结构

持久化相关代码主要分布在 `verilite-core`（数据模型 + JSON 序列化）与 `verilite-app`（文件 I/O + UI 入口）两层。

```mermaid
graph TB
    subgraph "应用层 verlitе-app"
        UI["ui/project.rs<br/>工程面板路径输入框"]
        Bridge["bridge.rs<br/>save_project_file / load_project_file"]
    end

    subgraph "内核 verlite-core"
        P["project.rs<br/>Project / LoadedProject"]
        G["graph.rs<br/>CircuitGraph / Node / Wire / Port"]
        L["layout.rs<br/>LayoutData / Viewport"]
        S["stimulus.rs<br/>StimulusConfig / InstancePath"]
        V["validate.rs<br/>check_all"]
        E["error.rs<br/>LoadError"]
        D["diag.rs<br/>DiagCode / Diagnostic"]
    end

    UI --> Bridge
    Bridge --> P
    P --> G
    P --> S
    G --> L
    P --> V
    P --> E
    E --> D
```

**图表来源**
- [project.rs:1-200](file://verilite-core/src/project.rs#L1-L200)
- [bridge.rs:280-450](file://verilite-app/src/bridge.rs#L280-L450)
- [graph.rs:1-200](file://verilite-core/src/graph.rs#L1-L200)

## 核心组件

### Project 结构体

`Project` 是工程的完整内存表示，通过 `Serialize` / `Deserialize` 直接派生到 JSON，因此其每个公共字段都会成为 `.vlproj` 顶层键。

| 字段名 | 类型 | 职责 | 是否参与序列化 |
| --- | --- | --- | --- |
| `graphs` | `HashMap<GraphId, CircuitGraph>` | 多图容器，`GraphId → 图` 的映射，根图为其中之一 | 是 |
| `root` | `GraphId` | 当前工程的根图标识 | 是 |
| `stimulus` | `StimulusConfig` | 时钟 / 复位 / 使能 / 输入激励配置 | 是 |
| `version` | `u32` | 文件格式版本，由常量 `CURRENT_VERSION`（当前为 2）写入 | 是 |
| `next_graph_id` | `u64` | 下次分配图 ID 的游标，避免覆盖已有 ID | 是 |

`Default` 实现会构造一个空 `graphs`、`root = 0`、`version = CURRENT_VERSION`、`next_graph_id = 0` 的工程对象，这是「从零创建工程」的基准模板。

### LoadedProject 结构体

`LoadedProject` 是一个「成功载荷」包装：它同时持有已加载的 `Project` 以及 `check_all` 的全量诊断结果（包含 Warning 与 Info）。这种设计的意图是让加载结果既可用于替换当前工程，也可被 UI 原样展示给用户。

| 字段名 | 类型 | 说明 |
| --- | --- | --- |
| `project` | `Project` | 经校验后的工程对象 |
| `diagnostics` | `Vec<Diagnostic>` | 全量诊断，含非 Error 的提示级信息 |

### CircuitGraph 与内部字段

`CircuitGraph` 通过 `#[derive(Serialize, Deserialize)]` 完成序列化，但其中 `name_index` 字段使用 `#[serde(skip)]` 跳过，因为它是从 `nodes.name` 重建出的辅助索引，不应当进入磁盘。其余参与持久化的字段包括：

| 字段名 | 类型 | 说明 |
| --- | --- | --- |
| `id` | `GraphId` (`u64`) | 图的唯一标识 |
| `name` | `String` | 图名称 |
| `nodes` | `HashMap<NodeId, Node>` | 节点表 |
| `wires` | `HashMap<WireId, Wire>` | 连线表 |
| `ports` | `HashMap<PortId, Port>` | 端口表 |
| `layout` | `LayoutData` | 布局（位置、视口、折叠标记、书签） |
| `next_node_id` | `u64` | 下次节点 ID 游标 |
| `next_wire_id` | `u64` | 下次线 ID 游标 |
| `next_port_id` | `u64` | 下次端口 ID 游标 |

值得注意的是，布局数据（坐标、缩放、折叠标记）也会被一并写出，测试断言了「`wire` 与 `layout` 往返一致」这一属性。这属于可恢复的用户界面状态，而非纯仿真语义数据。

**本节源**
- [project.rs:1-100](file://verilite-core/src/project.rs#L1-L100)
- [graph.rs:175-205](file://verilite-core/src/graph.rs#L175-L205)
- [layout.rs:17-40](file://verilite-core/src/layout.rs#L17-L40)

## 架构总览

下图展示了从 UI 点击按钮到磁盘落盘的完整调用链，以及加载时的反向流程。

```mermaid
sequenceDiagram
    participant UI as "UI 工程面板"
    participant BR as "bridge.rs"
    participant PROJ as "project.rs (Project)"
    participant FS as "文件系统"
    participant VAL as "validate.rs"

    Note over UI,BR: 保存路径
    UI->>BR: save_project_file(project, path, sink)
    BR->>PROJ: project.to_json()
    PROJ->>PROJ: sort_keys(value)
    PROJ-->>BR: Json 字符串
    BR->>FS: std::fs::write(path, json)
    FS-->>BR: 成功/失败
    BR-->>UI: bool + Diagnostic

    Note over UI,BR: 加载路径
    UI->>BR: load_project_file(path, sink)
    BR->>FS: std::fs::read_to_string
    FS-->>BR: Json 文本
    BR->>BR: load_project(json, sink)
    BR->>PROJ: Project::from_json(json)
    PROJ->>PROJ: project_version(&value)
    PROJ->>VAL: crate::validate::check_all(&project)
    VAL-->>PROJ: diagnostics
    PROJ-->>BR: LoadedProject
    BR-->>UI: Option<Project> + DiagnosticSink
```

**图表来源**
- [project.rs:44-120](file://verilite-core/src/project.rs#L44-L120)
- [bridge.rs:378-450](file://verilite-app/src/bridge.rs#L378-L450)
- [validate.rs:15-35](file://verilite-core/src/validate.rs#L15-L35)

## 详细组件分析

### 保存流程

保存的核心逻辑在 `bridge::save_project_file` 中：先把 `Project` 序列化，再把字符串写入目标路径；任何一步失败都以 `Diagnostic::error(DiagCode::Other, ...)` 的形式推入诊断队列，返回 `false` 供 UI 决定是否继续。

JSON 序列化走 `Project::to_json`：

1. 用 `serde_json::to_value` 把 `Project` 转成 `Value`；
2. 调用 `sort_keys` 对所有 `Map` 的键做字典序排序；
3. 用 `to_string_pretty` 输出带缩进的 JSON。

`sort_keys` 是递归的——它不仅对顶层键排序，还递归处理数组内元素的对象。这样做的目的是保证「保存 → 加载 → 再保存」产生的字节完全一致（FR-PRJ-01），从而消除 `HashMap` 迭代顺序不确定带来的 diff 噪音。

关于「遍历 circuit graph 收集信息」：实际上并不需要手工遍历收集，因为 `Project` 通过 `serde` 派生的 `Serialize` 会自动递归 `graphs` 哈希表里的每一张 `CircuitGraph`，再由 `CircuitGraph` 派生的 `Serialize` 依次写出 `nodes`、`wires`、`ports`、`layout` 等字段。节点、端口、边和信号的 ID 均作为哈希表的键被保留，因此整个图结构在 JSON 中是一一对应还原的。

需要特别留意的是**会被忽略的内部字段**：`CircuitGraph.name_index` 带有 `#[serde(skip)]`，不会出现在 JSON 中；它在加载后由 `load_value` 统一重建。此外，`Project.next_graph_id` / 各 `next_*_id` 游标在读写时保持一致性，但并非必需语义字段。

### 加载流程

加载入口是 `Project::from_json`，其步骤如下：

1. 用 `serde_json::from_str` 解析为 `serde_json::Value`（原始 JSON）；
2. 调用 `project_version` 读取顶层 `version` 字段；
3. 与 `Project::current_version()`（`CURRENT_VERSION = 2`）比较，不一致则返回 `LoadError::VersionMismatch { found, expected }`；
4. 交给 `load_value`，把 `Value` 反序列化为 `Project`；
5. 遍历所有图，逐个调用 `rebuild_name_index`；
6. 调用 `crate::validate::check_all` 做全量不变量检查；
7. 若诊断中存在任意 `Severity::Error`，返回 `LoadError::InvalidProject(diagnostics)`；否则返回 `LoadedProject { project, diagnostics }`。

在 `bridge::load_project_file` 中，先 `std::fs::read_to_string`，再调用 `bridge::load_project`，后者会把 `LoadedProject.diagnostics` 全部推入 Sink，并把 `Err` 转为 `None` 返回给 UI。

`load_error_diagnostics` 把 `LoadError` 的三个分支翻译成 `Diagnostic`：

| `LoadError` 变体 | 生成诊断的 `DiagCode` | 消息内容 |
| --- | --- | --- |
| `InvalidProject(ds)` | 透传 ds 中每条诊断 | — |
| `Json(err)` | `ParseError` | `err.to_string()` |
| `VersionMismatch { found, expected }` | `VersionMismatch` | `"project version X does not match expected Y"` |

### UI 侧的降级回退行为

`ui::project::show` 中的「打开工程」按钮实现了明确的降级策略：

- 先用 `DiagnosticSink::with_capacity(usize::MAX)` 收集诊断（无裁剪）；
- 若 `load_project_file` 返回 `Some(p)`：清空旧诊断、推送新诊断，然后调用 `open` 替换工程、重置仿真句柄、重设画布视图、清除激励与图视图状态；
- 若返回 `None`：**不做任何状态替换**，只把收集到的诊断追加到原来的 `sink` 中，用户仍停留在上一个工程中。

这意味着「加载失败」不会影响未保存的工作区；同时在换工程时 `control.forget_project()` 会让编辑器撤销栈归零，避免新工程误读到旧命令。

`open` 函数的职责是「换工程 = 旧网表与工程专属编辑状态作废」，它会刷新 `editor.open_project`、`sim = None`、`canvas.reset_view`、`stimulus.forget_project`、`graphs.forget_project`，并把 `current_graph` 设为新工程的 `root`。

```mermaid
flowchart TD
    Start(["点击 打开工程"]) --> Read["读取 JSON 文件"]
    Read --> ParseOK{"解析成功?"}
    ParseOK -->|否| PushErr["push 诊断到原有 sink<br/>不清空"]
    ParseOK -->|是| Validate["check_all 全量校验"]
    Validate --> HasErr{"存在 Error?"}
    HasErr -->|是| ReturnNone["返回 None"]
    HasErr -->|否| ClearSink["清空旧诊断"]
    ClearSink --> Replace["open(project)<br/>重置编辑/仿真/视图状态"]
    ReturnNone --> PushErr
    PushErr --> End(["保持上一工程"])
    Replace --> End
```

**图表来源**
- [project.rs:44-120](file://verilite-core/src/project.rs#L44-L120)
- [bridge.rs:378-450](file://verilite-app/src/bridge.rs#L378-L450)
- [project.rs:95-123](file://verilite-app/src/ui/project.rs#L95-L123)

### 新建工程与首次打开行为

新建工程在 `verilite-core` 层由 `Project::default()` 提供基准模板，包含空图集合、`root = 0`、`next_graph_id = 0`、`version = CURRENT_VERSION`、`stimulus = StimulusConfig::default()`。真正的工程对象由编辑器 API（如 `add_root_graph` 等）或 Verilog 导入流程填充。

关于「首次打开文件时自动创建工程对象」的行为：`load_project_file` 在无法读取文件或解析失败时会返回 `None`，而 UI 端只有在成功时才调用 `open` 替换工程；若用户手动清空路径或未选择任何工程，工作区保持当前项目。因此「自动创建」体现在：只要有一个合法的 `.vlproj` 文件被成功加载，就会立即构建完整的 `Project` 并接管编辑上下文。

**本节源**
- [project.rs:20-40](file://verilite-core/src/project.rs#L20-L40)
- [bridge.rs:400-450](file://verilite-app/src/bridge.rs#L400-L450)
- [project.rs:70-92](file://verilite-app/src/ui/project.rs#L70-L92)

### `.vlproj` 文件格式规范

#### 顶层键名

`.vlproj` 是标准 JSON 文档，键名与 `Project` 的 `pub` 字段一一对应：

| 顶层键 | 类型 | 说明 |
| --- | --- | --- |
| `graphs` | 对象（键为 `GraphId` 整数） | 图映射 |
| `root` | 整数 | 根图 ID |
| `stimulus` | 对象 | 激励配置 |
| `version` | 整数 | 当前固定为 `2` |
| `next_graph_id` | 整数 | 次图 ID 游标 |

#### JSON Schema 约束与字段类型约定

- **字符串标识符 vs 整数 ID**：图中节点的 ID 使用 `NodeId`（`u64`）、线的 ID 使用 `WireId`（`u64`）、端口 ID 使用 `PortId`（`u64`）、图 ID 使用 `GraphId`（`u64`），它们在 JSON 中一律表示为**非负整数**。而节点的 `name`、端口 `name`、图的 `name`、子模块引用名等才是**字符串**。
- `InstancePath` 使用特殊的括号斜杠格式，例如 `[counter/d]`，序列化与反序列化均由自定义 `Serialize`/`Deserialize` 实现处理，不支持裸形如 `outer/inner/node`。
- `stimulus` 下的 `clock` / `reset` / `enable` / `inputs` 均以 `InstancePath` 为键值映射；`removed_instance_keys` 是 `RemovedInstanceKey` 数组，每项含 `path` 与 `graph`。
- `layout.positions` 的键是 `NodeId`（整数），值是 `[x, y]` 浮点数组。
- `NodeKind` 的每个变体都直接作为字符串标签（如 `"Input"`、`"Submodule"` 等），`Submodule` 变体携带 `{ "graph": GraphId }` 的子模块引用。
- `PrimitiveParams` 的变体同样按标签区分，例如 `Dff` 带 `edge` / `reset` / `enable` / `init` / `reset_value` 等字段。

```mermaid
erDiagram
    PROJECT {
        object graphs
        integer root
        object stimulus
        integer version
        integer next_graph_id
    }

    CIRCUIT_GRAPH {
        integer id
        string name
        object nodes
        object wires
        object ports
        object layout
        integer next_node_id
        integer next_wire_id
        integer next_port_id
    }

    NODE {
        enum kind
        string name
        array ports
        params params
    }

    PORT {
        integer node
        string name
        enum direction
        integer width
        enum kind
    }

    WIRE {
        tuple from
        tuple to
        integer width
    }

    STIMULUS_CONFIG {
        map clock
        map reset
        map enable
        map inputs
        array removed_instance_keys
    }

    REMOVED_INSTANCE_KEY {
        instance_path path
        integer graph
    }

    LAYOUT_DATA {
        map positions
        set collapsed
        object viewport
        array bookmarks
    }

    VIEWPORT {
        float center_x
        float center_y
        float scale
    }

    BOOKMARK {
        string name
        integer node
        object viewport
    }

    PROJECT ||--o{ CIRCUIT_GRAPH : "graphs 以 GraphId 为键"
    CIRCUIT_GRAPH ||--o{ NODE : "nodes"
    CIRCUIT_GRAPH ||--o{ PORT : "ports"
    CIRCUIT_GRAPH ||--o{ WIRE : "wires"
    CIRCUIT_GRAPH ||--o{ LAYOUT_DATA : "layout"
    NODE ||--o{ PORT : "ports 引用"
    STIMULUS_CONFIG ||--o{ REMOVED_INSTANCE_KEY : "removed_instance_keys"
    LAYOUT_DATA ||--o{ BOOKMARK : "bookmarks"
```

**图表来源**
- [graph.rs:175-205](file://verilite-core/src/graph.rs#L175-L205)
- [stimulus.rs:90-125](file://verilite-core/src/stimulus.rs#L90-L125)
- [layout.rs:17-40](file://verilite-core/src/layout.rs#L17-L40)
- [project.rs:12-30](file://verilite-core/src/project.rs#L12-L30)

**本节源**
- [project.rs:12-30](file://verilite-core/src/project.rs#L12-L30)
- [graph.rs:1-200](file://verilite-core/src/graph.rs#L1-L200)
- [stimulus.rs:1-125](file://verilite-core/src/stimulus.rs#L1-L125)
- [layout.rs:17-40](file://verilite-core/src/layout.rs#L17-L40)

### 子模块实例化数据的存储方式

子模块引用由 `NodeKind::Submodule(SubmoduleRef)` 表达，其中 `SubmoduleRef` 仅含 `graph: GraphId` 这一个字段，表示「该子模块节点所指向的图 ID」。因此在 JSON 中，子模块表现为一个 `kind` 值为 `"Submodule"` 的对象，并嵌套 `{ "graph": <图ID> }`。

实例化层次关系并不以独立的数据结构存在，而是隐式地由「子模块节点的 `graph` 指向哪张图」来体现：根图中的某个节点若是 `Submodule`，其 `graph` 字段即指向一张子图，子图再通过自己的 `Submodule` 节点向下延伸，形成树状层级。加载路径上，`resolve_path` 正是按这条隐式层次逐段推进，遇到中间段不是 `Submodule` 则返回 `None`。

对于「被移除的子模块实例」，工程中会保留 `StimulusConfig.removed_instance_keys` 列表，每项记录 `path`（`InstancePath`，如 `[counter]`）与其 `graph`，用于在删除后不再冲突。

```mermaid
graph LR
    ROOT["root 图(顶)"] --> SUB["子模块节点<br/>kind=Submodule(graph=1)"]
    SUB --> CHILD["图 1 子图"]
    CHILD --> N1["输入节点 d"]
    CHILD --> N2["输出节点 q"]
```

**图表来源**
- [graph.rs:66-72](file://verilite-core/src/graph.rs#L66-L72)
- [project.rs:121-140](file://verilite-core/src/project.rs#L121-L140)
- [stimulus.rs:90-105](file://verilite-core/src/stimulus.rs#L90-L105)

**本节源**
- [graph.rs:66-72](file://verilite-core/src/graph.rs#L66-L72)
- [project.rs:121-140](file://verilite-core/src/project.rs#L121-L140)

### 迁移机制（v1 → v2）

`PROJECT` 定义了 `migrate_v1_to_v2(s: &str)`：它先解析 JSON，要求 `version` 必须严格等于 1，然后原地改写 `"version"` 为当前版本，再走 `load_value`。这意味着 v1/v2 的字段结构暂时相同，首轮迁移只做版本号升级，而加载路径仍分别严格检查来源版本。测试覆盖了「v1 文件可通过迁移函数加载且不改变结构」「除 1 之外的其他来源版本都被拒绝」以及「迁移后同样执行校验、名称索引重建」。

**本节源**
- [project.rs:62-80](file://verilite-core/src/project.rs#L62-L80)

## 依赖分析

```mermaid
graph TD
    P["project.rs<br/>Project / LoadedProject"]
    G["graph.rs<br/>CircuitGraph / Node / Wire / Port / SubmoduleRef"]
    L["layout.rs<br/>LayoutData"]
    S["stimulus.rs<br/>StimulusConfig / InstancePath"]
    V["validate.rs<br/>check_all"]
    E["error.rs<br/>LoadError"]
    D["diag.rs<br/>DiagCode / Diagnostic"]
    B["bridge.rs<br/>load/save_project_file"]
    U["ui/project.rs<br/>Paths 与 open"]

    P --> G
    P --> S
    G --> L
    P --> V
    P --> E
    E --> D
    B --> P
    B --> E
    B --> D
    U --> B
    U --> P
```

**图表来源**
- [project.rs:1-20](file://verilite-core/src/project.rs#L1-L20)
- [bridge.rs:1-12](file://verilite-app/src/bridge.rs#L1-L12)
- [project.rs:1-10](file://verilite-app/src/ui/project.rs#L1-L10)

从依赖方向看，`verilite-core` 自成一棵单向 DAG：`project` 依赖 `graph`、`layout`、`stimulus`、`validate`、`error`、`diag`；`verilite-app` 在包之外再依赖 `verilite-core`，并且通过 `bridge` 间接依赖 `validate`。不存在环依赖；`name_index` 被 `skip` 切断了由 `layout` 反向回到 `project` 的任何潜在依赖。

## 性能考量

- **序列化确定性开销**：`sort_keys` 会对整个 JSON 值的 Map 做深度拷贝与排序，时间复杂度约为 O(n log n)（n 为键总数）。由于每次保存都走一遍 `to_json`，对超大工程而言这是一次线性以上的额外成本。代价换来的是 `a == b` 的可判定等价（FR-PRJ-01），这对 diff、测试与 CI 至关重要。
- **图 ID 增长**：`next_graph_id` / `next_*_id` 游标随编辑不断递增，在长期编辑场景下可能增长到较大数值，但作为 `u64` 不会溢出，也不影响序列化大小（ID 本身只是数字键）。
- **布局数据体积**：`layout.positions` 对每个节点存一份二维浮点坐标，当节点数量极大时会显著增加 JSON 体积；但由于测试断言其与 `nodes` 往返一致，说明它是有意保留的状态。
- **增量检查**：`check_incremental_all` 与 `check_incremental` 针对单条 `Change` 缩小作用域，避免每次编辑都全量扫描整张工程图，适合高频交互场景。`save` 走全量 `check_all`，属于低频保守路径。

[本节为通用指导，不直接分析具体文件，故不提供节源]

## 故障排除指南

### 常见问题一：JSON 格式不兼容旧版本

现象：解析成功后，`from_json` 在 `project_version` 处抛出 `LoadError::VersionMismatch { found, expected }`。排查要点：确认文件中的 `version` 是否为 2；若确实是旧版（`1`），应改用 `migrate_v1_to_v2` 进行迁移，而不是直接 `from_json`。

参考定位：`project.rs` 中的 `project_version` 与 `from_json` 分支。

### 常见问题二：字段缺失导致加载失败

现象：缺少顶层 `version` 时，`project_version` 返回 `LoadError::Json(...)`，消息为 `missing field 'version'`。排查要点：确保文件至少包含 `version` 字段；空字符串或非法 JSON（如 `{`）也会落在 `Json` 分支。

参考定位：`project.rs` 中的 `project_version` 与对应测试。

### 常见问题三：验证失败返回 LoadError

现象：加载成功但 `version` 正确且 JSON 合法后，`check_all` 产生带 `Severity::Error` 的诊断，最终返回 `LoadError::InvalidProject(Vec<Diagnostic>)`。常见原因是节点不在根图中（`SourceNodeNotRoot`）。排查要点：检查 `root` 是否正确，或子图是否真的被某子模块节点引用。

参考定位：`project.rs` 的 `load_value` 与 `validate.rs` 的 `check_all` / `check_root_boundary`。

### 常见问题四：大工程序列化性能问题

现象：保存耗时随节点数明显上升。缓解思路：减少布局字段体积（必要时清理不必要的 `positions`），利用增量检查缩短编辑反馈路径，仅在保存时触发全量校验。

参考定位：`project.rs` 的 `to_json` / `sort_keys` 与 `validate.rs` 的 `check_incremental`。

### 最小可用工程创建与保存示例

以下示例描述如何使用现有公开 API 创建一个最小可用工程对象并保存到文件（不粘贴代码正文，仅列出涉及的路径与关键调用）：

1. 创建一个基本图：调用 `CircuitGraph::new(id, name)` 得到一张图，然后通过 `GraphEditor` 提供的编辑 API 添加节点、端口与连线（`editor().add_node(...)` / `add_port(...)` / `wire(...)` 等），并在完成后调用 `g.rebuild_name_index()` 重建名称索引。
2. 组装 `Project`：把图放入 `graphs` 哈希表，设置 `root` 为根图的 ID，设置 `version = Project::current_version()`，设置 `next_graph_id` 为已用最大 ID + 1。
3. 序列化：调用 `project.to_json()`，拿到 JSON 字符串；若需要稳定 byte-for-byte 对比，依赖内置的 `sort_keys`。
4. 落盘：调用 `bridge::save_project_file(project, path, &mut sink)`；成功返回 `true`，失败则在 `sink` 中获得 `DiagCode::Other` 的错误诊断。

参考定位：`project.rs` 中的 `Default`、`current_version`、`to_json` 与 `sample()` 构造方式；`bridge.rs` 中的 `save_project_file`。

**本节源**
- [project.rs:20-40](file://verilite-core/src/project.rs#L20-L40)
- [project.rs:44-120](file://verilite-core/src/project.rs#L44-L120)
- [bridge.rs:378-450](file://verilite-app/src/bridge.rs#L378-L450)
- [error.rs:24-36](file://verilite-core/src/error.rs#L24-L36)

## 结论

本项目持久化方案的核心特征有三点：其一，`Project` 采用 `serde` 派生序列化，使得 `.vlproj` 是纯粹的 JSON 镜像，数据结构一目了然；其二，加载路径始终执行全量校验，把 `VersionMismatch` / `Json` / `InvalidProject` 三类错误以统一形式上报；其三，UI 层对加载失败采取「保留未保存变更、提示用户」的降级回退策略，保障编辑安全性。`name_index` 通过 `#[serde(skip)]` 与加载后重建的组合，避免了冗余状态；而 `sort_keys` 确保了序列化结果的幂等与可比对性。

## 附录

### 关键类型速查表

| 类型 | 定义位置 | 用途 |
| --- | --- | --- |
| `Project` | `project.rs` | 工程根对象，驱动保存/加载 |
| `LoadedProject` | `project.rs` | 成功载荷 + 诊断 |
| `CircuitGraph` | `graph.rs` | 单张图（节点/端口/边/布局） |
| `Node` / `Port` / `Wire` | `graph.rs` | 基本图元素 |
| `NodeKind::Submodule` | `graph.rs` | 子模块引用 |
| `SubmoduleRef` | `graph.rs` | 子模块 `graph` ID |
| `InstancePath` | `stimulus.rs` | 实例路径（`[a/b]` 格式） |
| `StimulusConfig` | `stimulus.rs` | 激励配置 |
| `LoadError` | `error.rs` | 加载期错误联合体 |
| `LayoutData` | `layout.rs` | 布局状态（位置/视口/折叠/书签） |
| `check_all` | `validate.rs` | 全量不变量检查 |
| `DiagCode` | `diag.rs` | 诊断分类码 |

### 最小工程 JSON 示意骨架

以下仅列出键结构示意（不含实际值，具体示例请参见源码中的测试构造方式）：

```json
{
  "graphs": {
    "<图ID>": {
      "id": <图ID>,
      "name": "<图名>",
      "nodes": {},
      "wires": {},
      "ports": {},
      "layout": {
        "positions": {},
        "collapsed": [],
        "viewport": { "center": [0.0, 0.0], "scale": 1.0 },
        "bookmarks": []
      },
      "next_node_id": 0,
      "next_wire_id": 0,
      "next_port_id": 0
    }
  },
  "root": 0,
  "stimulus": {
    "clock": {},
    "reset": {},
    "enable": {},
    "inputs": {},
    "removed_instance_keys": []
  },
  "version": 2,
  "next_graph_id": 1
}
```

**本节源**
- [project.rs:12-30](file://verilite-core/src/project.rs#L12-L30)
- [graph.rs:175-205](file://verilite-core/src/graph.rs#L175-L205)
- [layout.rs:17-40](file://verilite-core/src/layout.rs#L17-L40)
- [stimulus.rs:90-125](file://verilite-core/src/stimulus.rs#L90-L125)