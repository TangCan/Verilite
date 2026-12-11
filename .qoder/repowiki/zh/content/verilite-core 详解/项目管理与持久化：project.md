# 项目管理与持久化：project

<cite>
**本文档引用的文件**
- [verilite-core/src/project.rs](file://verilite-core/src/project.rs)
- [verilite-core/src/lib.rs](file://verilite-core/src/lib.rs)
- [verilite-core/src/error.rs](file://verilite-core/src/error.rs)
- [verilite-core/src/graph.rs](file://verilite-core/src/graph.rs)
- [verilite-core/src/stimulus.rs](file://verilite-core/src/stimulus.rs)
- [verilite-app/src/bridge.rs](file://verilite-app/src/bridge.rs)
- [verilite-app/src/ui/project.rs](file://verilite-app/src/ui/project.rs)
</cite>

## 目录

1. [引言](#引言)
2. [工程结构与职责](#工程结构与职责)
3. [核心数据结构](#核心数据结构)
4. [加载态与可编辑态的区分](#加载态与可编辑态的区分)
5. [JSON 序列化、反序列化与版本兼容](#json-序列化反序列化与版本兼容)
6. [工程 API](#工程-api)
7. [子模块实例在持久化中的表示](#子模块实例在持久化中的表示)
8. [从磁盘 .vlproj 到 Project 的最小流程](#从磁盘-vlproj-到-project-的最小流程)
9. [依赖关系分析](#依赖关系分析)
10. [性能考虑](#性能考虑)
11. [故障排查](#故障排查)
12. [结论](#结论)

## 引言

`verilite-core/src/project.rs` 是 Verilite 项目的数据模型、导入导出与持久化边界。它把“内存中的图容器”和“磁盘上的 `.vlproj` JSON”联系起来，同时承担版本校验、名称索引重建、全量验证以及 `LoadedProject` / `Project` 的状态分工。

对外暴露的类型只有 `Project` 与 `LoadedProject`，其余如 `GraphId`、`CircuitGraph`、`SubmoduleRef`、`StimulusConfig`、`LoadError` 都由同一 crate 或同层模块提供。UI 不直接调用 JSON 解析函数，而是通过 `verilite-app` 中的桥接函数完成文件读写、诊断汇集与错误映射。

**Section sources**
- [verilite-core/src/project.rs:1-45](file://verilite-core/src/project.rs#L1-L45)
- [verilite-core/src/lib.rs:22-44](file://verilite-core/src/lib.rs#L22-L44)
- [verilite-app/src/bridge.rs:1-25](file://verilite-app/src/bridge.rs#L1-L25)

## 工程结构与职责

### 顶层职责

| 层次 | 位置 | 职责 |
|---|---|---|
| 持久化契约 | `project.rs` | 定义当前版本号、`Project` 字段结构、`to_json`、`from_json`、`migrate_v1_to_v2` |
| 加载失败分类 | `error.rs` | 定义 `LoadError::Json`、`VersionMismatch`、`InvalidProject` |
| 网表结构 | `graph.rs` | 定义 `GraphId`、`CircuitGraph`、`NodeKind::Submodule`、`SubmoduleRef` |
| 激励配置 | `stimulus.rs` | 定义 `StimulusConfig` 及以 `InstancePath` 为键的时钟、复位、使能、输入映射 |
| 编辑器引用 | 由 `lib.rs` 重新导出 | `Project`、`LoadedProject`、`LoadError`、`GraphId` |
| UI 入口 | `ui/project.rs`、`bridge.rs` | 读取路径框、写入磁盘、汇聚诊断、切换工程视图 |

```mermaid
graph TB
    project_rs["verilite-core/src/project.rs"]
    error_rs["verilite-core/src/error.rs"]
    graph_rs["verilite-core/src/graph.rs"]
    stimulus_rs["verilite-core/src/stimulus.rs"]
    lib_rs["verilite-core/src/lib.rs"]
    bridge_rs["verilite-app/src/bridge.rs"]
    ui_project_rs["verilite-app/src/ui/project.rs"]

    lib_rs --> project_rs
    lib_rs --> graph_rs
    lib_rs --> stimulus_rs
    project_rs --> error_rs
    project_rs --> graph_rs
    project_rs --> stimulus_rs
    bridge_rs --> project_rs
    bridge_rs --> lib_rs
    ui_project_rs --> bridge_rs
```

**Diagram sources**
- [verilite-core/src/project.rs:1-40](file://verilite-core/src/project.rs#L1-L40)
- [verilite-core/src/graph.rs:45-90](file://verilite-core/src/graph.rs#L45-L90)
- [verilite-core/src/stimulus.rs:1-20](file://verilite-core/src/stimulus.rs#L1-L20)
- [verilite-core/src/lib.rs:22-44](file://verilite-core/src/lib.rs#L22-L44)
- [verilite-app/src/bridge.rs:1-25](file://verilite-app/src/bridge.rs#L1-L25)
- [verilite-app/src/ui/project.rs:1-20](file://verilite-app/src/ui/project.rs#L1-L20)

**Section sources**
- [verilite-core/src/project.rs:1-40](file://verilite-core/src/project.rs#L1-L40)
- [verilite-core/Cargo.toml:1-12](file://verilite-core/Cargo.toml#L1-L12)

## 核心数据结构

### Project

`Project` 是一个不可变数据容器的快照表达，用于持久化和编辑器内部共享状态。

| 字段 | 类型 | 含义 | 默认值 |
|---|---|---|---|
| `graphs` | `HashMap<GraphId, CircuitGraph>` | 所有子图实例；包含节点、端口、边、布局与名称索引 | 空映射 |
| `root` | `GraphId` | 根图编号，即工程启动时展示的顶层电路 | `0` |
| `stimulus` | `StimulusConfig` | 时钟、复位、使能与输入激励映射 | `StimulusConfig::default()` |
| `version` | `u32` | 工程文件格式版本，由 `CURRENT_VERSION` 决定 | `CURRENT_VERSION = 2` |
| `next_graph_id` | `u64` | 新增子图时使用的下一个 ID，避免重复分配 | `0` |

常量 `CURRENT_VERSION` 是当前代码所能接受的最新格式版本。新版本发布后，旧工程应通过迁移函数升级，而不是让 `from_json` 静默接受。

### LoadedProject

`LoadedProject` 只增加两个字段：

| 字段 | 类型 | 含义 |
|---|---|---|
| `project` | `Project` | 实际项目数据 |
| `diagnostics` | `Vec<Diagnostic>` | 全量诊断，可能包含 `Warning` 与 `Info` |

`LoadedProject` 没有实现 `Serialize` / `Deserialize`，因此它是“已加载后的中间载体”，不是 JSON 对象本身。诊断信息只有在加载成功之后才存在；若发生 `VersionMismatch` 或 `Json` 错误，则不会构造 `LoadedProject`。

```mermaid
classDiagram
    class Project {
        +graphs "HashMap"
        +root "GraphId"
        +stimulus "StimulusConfig"
        +version "u32"
        +next_graph_id "u64"
        +current_version() u32
        +to_json() Result
        +from_json(json) LoadedProject
        +migrate_v1_to_v2(json) LoadedProject
        +resolve_path(path) Option
    }

    class LoadedProject {
        +project "Project"
        +diagnostics "Vec~Diagnostic~"
    }

    Project --> CircuitGraph : "持有多个"
    Project --> StimulusConfig : "持有"
    LoadedProject --> Project : "包含"
```

**Diagram sources**
- [verilite-core/src/project.rs:16-39](file://verilite-core/src/project.rs#L16-L39)
- [verilite-core/src/stimulus.rs:118-135](file://verilite-core/src/stimulus.rs#L118-L135)

`Project::current_version()` 是外部判断当前协议版本的主要入口，测试通过该函数比较 `found` 与 `expected`。`Default` 的实现保证新建工程拥有合法初始状态，而测试则显式构造含时钟、子图与 `next_graph_id` 的样例，从而覆盖图 ID 自增语义。

**Section sources**
- [verilite-core/src/project.rs:16-76](file://verilite-core/src/project.rs#L16-L76)
- [verilite-core/src/stimulus.rs:118-135](file://verilite-core/src/stimulus.rs#L118-L135)
- [verilite-core/src/project.rs:120-180](file://verilite-core/src/project.rs#L120-L180)

## 加载态与可编辑态的区分

| 阶段 | 数据类型 | 来源 | 是否可编辑 |
|---|---|---|---|
| 文件刚读完 | `String` | `std::fs::read_to_string` | 否 |
| 解析并校验 | `Result<Project, LoadError>` | `Project::from_json` 或 `Project::migrate_v1_to_v2` | 是 |
| 携带全量诊断的中间结果 | `LoadedProject` | `load_value` | 是，但诊断位于外圈 |
| UI 显示、撤销栈、仿真构建 | `Project` | `EditorHandle::project` | 是 |
| 写回磁盘 | `String` | `to_json` | 否 |

`LoadedProject` 的关键作用是让调用方区分两类结果：

1. **纯结构化加载成功，但存在警告或提示。**
   此时仍返回 `Ok(LoadedProject)`，诊断可作为用户提示信息呈现。

2. **出现任何错误级别的诊断。**
   `load_value` 会遍历所有图、先重建名称索引，再执行 `check_all`；只要其中存在 `Severity::Error`，就返回 `LoadError::InvalidProject(Vec<Diagnostic>)`，不构造 `LoadedProject`。

这种设计带来一个重要约束：**可以构造出合法的 `Project`，但把它当作“可安全保存和再加载”的工程仍需通过一次完整检查**。当前实现的加载路径会在解析完成后统一校验，因此正常 `from_json` 返回的 `project` 已经满足全部一致性规则；但手动修改 `Project` 后再次保存前，上层仍可额外调用验证逻辑，确保不产生悬挂引用。

```mermaid
flowchart TD
    Start(["读取 JSON"]) --> Parse["serde_json 解析到 Value"]
    Parse --> Version["提取 version"]
    Version --> ValidVersion{"字段存在且可转为 u32"}
    ValidVersion -->|否| JsonError["LoadError::Json"]
    ValidVersion -->|是| Compare{"与期望版本一致"}
    Compare -->|否| Mismatch["LoadError::VersionMismatch"]
    Compare -->|是| Deserialize["序列化为 Project"]
    Deserialize --> Rebuild["各图重建名称索引"]
    Rebuild --> Validate["全量 check_all"]
    Validate --> HasError{"存在错误级别诊断"}
    HasError -->|是| InvalidProject["LoadError::InvalidProject"]
    HasError -->|否| Loaded["返回 LoadedProject"]
```

**Diagram sources**
- [verilite-core/src/project.rs:60-105](file://verilite-core/src/project.rs#L60-L105)
- [verilite-core/src/error.rs:22-36](file://verilite-core/src/error.rs#L22-L36)

**Section sources**
- [verilite-core/src/project.rs:40-105](file://verilite-core/src/project.rs#L40-L105)
- [verilite-core/src/error.rs:22-36](file://verilite-core/src/error.rs#L22-L36)

## JSON 序列化、反序列化与版本兼容

### 字段约定

`Project` 使用 serde 派生属性进行序列化。除 `GraphId`、`NodeKind`、`StimulusConfig` 等类型也各自实现了序列化之外，`Project` 的 JSON 大致包含以下顶层字段：

| JSON 字段 | 来源字段 | 用途 |
|---|---|---|
| `version` | `Project::version` | 工程格式版本 |
| `graphs` | `Project::graphs` | 图 ID 到 `CircuitGraph` 的映射 |
| `root` | `Project::root` | 根图 ID |
| `stimulus` | `Project::stimulus` | 激励配置 |
| `next_graph_id` | `Project::next_graph_id` | 下次图编号 |

需要特别注意：**`CircuitGraph` 的 `name_index` 不在持久化中**，只在加载后重建。`project.rs` 的测试明确断言生成的 JSON 不包含 `"name_index"`，而加载后的项目可以按名称查找节点。这样设计避免了冗余存储，也让图名到节点 ID 的映射在每次加载时都能保持正确。

`sort_keys` 会把对象键递归排序，因此无论 `HashMap` 插入顺序如何，输出字节顺序都稳定。这一点对于回归测试、金文件比较和确定性构建非常关键；测试还断言图 ID 会被从小到大输出。

### 版本策略

| 情形 | 函数 | 行为 |
|---|---|---|
| 正常加载当前格式 | `Project::from_json` | 校验 `version == CURRENT_VERSION`，解析后重建索引、全量校验 |
| 加载 v1 工程 | `Project::migrate_v1_to_v2` | 仅当来源版本为 `1` 时，把 `version` 改写为当前版本，再通过 `load_value` |
| 未知来源版本 | `migrate_v1_to_v2` | 返回 `LoadError::VersionMismatch { found, expected: 1 }` |
| 未来新格式 | `from_json` | 返回 `LoadError::VersionMismatch`，禁止静默降级 |
| 缺少 `version` | 两者 | 返回 `LoadError::Json`，附带缺失字段的 JSON 错误 |

当前 v1 与 v2 尚未引入字段差异，因此首轮迁移只是版本号更新。文档上这是刻意的最小改动：迁移函数仍必须对 JSON 语法、来源版本和最终校验都严格处理，以保持与通用加载路径一致的失败语义。

```mermaid
flowchart LR
    A[".vlproj JSON"] --> B{"source version"}
    B -->|"= 1"| C["migrate_v1_to_v2"]
    B -->|"= 当前版本"| D["from_json"]
    B -->|"其他值"| E["LoadError::VersionMismatch"]
    C --> F["重写 version"]
    F --> G["load_value"]
    D --> H["load_value"]
    G --> I["LoadedProject"]
    H --> I
    I --> J["Project + 全量诊断"]
```

**Diagram sources**
- [verilite-core/src/project.rs:48-76](file://verilite-core/src/project.rs#L48-L76)
- [verilite-core/src/project.rs:88-105](file://verilite-core/src/project.rs#L88-L105)

**Section sources**
- [verilite-core/src/project.rs:48-105](file://verilite-core/src/project.rs#L48-L105)
- [verilite-core/src/project.rs:107-120](file://verilite-core/src/project.rs#L107-L120)

## 工程 API

### to_json

**用途：** 把 `Project` 序列化为人类可读的多行字符串，便于保存调试、比对和金文件生成。

| 项目 | 说明 |
|---|---|
| 参数 | 无，隐式借用 `&self` |
| 返回值 | `Ok(String)` 或 `serde_json::Error` |
| 副作用 | 无，只是构建 `serde_json::Value` 并按键排序 |
| 确定语义 | map 键排序后，连续保存两次可得到相同字节 |

测试验证了三点：

1. 保存 → 加载 → 保存前后字节完全一致。
2. 多次循环保存仍然稳定。
3. 子图中追加不同 ID 的 `CircuitGraph` 后，输出的 `graphs` 键仍按数字排序。

### from_json

**用途：** 标准加载路径，接受任意 `.vlproj` 或等价 JSON。

| 参数 | 类型 | 说明 |
|---|---|---|
| `s` | `&str` | 待解析的 JSON 文本 |

| 返回值 | 分支条件 |
|---|---|
| `Ok(LoadedProject)` | 版本匹配、解析成功、无错误级别诊断 |
| `Err(LoadError::Json)` | 非法 JSON、`version` 缺失或无法转为 `u32` |
| `Err(LoadError::VersionMismatch { found, expected })` | `version` 不是 `CURRENT_VERSION` |
| `Err(LoadError::InvalidProject(diagnostics))` | 某条图级或网表级检查报告错误 |

注意：即使 `project.graphs` 是空映射且 `root = 0`，只要后续 `check_all` 判定图不存在或不满足不变式，也可能返回 `InvalidProject`。测试把 `root = 0`、`graphs = {}` 作为非法工程的一部分来验证校验结果，而不是把它当成空项目。

### migrate_v1_to_v2

| 参数 | 类型 | 说明 |
|---|---|---|
| `s` | `&str` | 声称来自 v1 工程的 JSON |

| 返回值 | 分支条件 |
|---|---|
| `Ok(LoadedProject)` | 来源版本恰好为 `1`，`version` 被提升为当前版本，且最终校验通过 |
| `Err(LoadError::Json(_))` | JSON 语法错误或缺少必要字段 |
| `Err(LoadError::VersionMismatch { found, expected: 1 })` | 来源版本为 `0`、当前版本或更高版本 |
| `Err(LoadError::InvalidProject(diagnostics))` | 提升版本后仍存在错误诊断 |

迁移后 `loaded.project` 必须与创建时得到的当前版本项目相等；这是测试中的主要断言之一，意味着迁移不得改变业务结构。

### save_project_file

该函数位于应用层的 `bridge.rs`，是 UI 真正调用的保存入口。

| 参数 | 类型 | 说明 |
|---|---|---|
| `project` | `&Project` | 要落盘的项目 |
| `path` | `&str` | 目标文件路径 |
| `sink` | `&mut DiagnosticSink` | 诊断收集器 |

| 返回值 | 行为 |
|---|---|
| `true` | `to_json` 成功且文件写入成功 |
| `false` | 序列化失败或 `write` 失败，并通过 `sink` 返回一条 `DiagCode::Other` 诊断 |

失败时不抛出 Rust 错误给调用链，而是让 UI 继续停留在当前工程。这是 UI 层的一贯约定：文件操作错误转成用户可见的诊断。

### load_project_file

| 参数 | 类型 | 说明 |
|---|---|---|
| `path` | `&str` | `.vlproj` 路径 |
| `sink` | `&mut DiagnosticSink` | 读取失败、解析失败与校验失败的诊断目的地 |

| 返回值 | 行为 |
|---|---|
| `Some(Project)` | 读盘与 `Project::from_json` 成功；`sink` 中还保留了诊断 |
| `None` | 读盘失败或加载失败；`sink` 中含有对应诊断 |

内部先调用 `load_project`，后者会把 `LoadError` 转换为一组诊断后再上抛；`load_error_diagnostics` 分别处理三种 `LoadError` 分支，其中 `InvalidProject` 原样带出所有诊断。

**Section sources**
- [verilite-core/src/project.rs:48-105](file://verilite-core/src/project.rs#L48-L105)
- [verilite-core/src/project.rs:120-180](file://verilite-core/src/project.rs#L120-L180)
- [verilite-app/src/bridge.rs:282-370](file://verilite-app/src/bridge.rs#L282-L370)

## 子模块实例在持久化中的表示

子模块通过图的节点表示，而不是独立的工程条目。

| 层级 | 表示 |
|---|---|
| 子模块引用 | `NodeKind::Submodule(SubmoduleRef { graph })` |
| 引用目标 | `SubmoduleRef.graph`，类型为 `GraphId` |
| 被引用电路 | `Project::graphs[SubmoduleRef.graph]` 对应的 `CircuitGraph` |
| 运行时遍历 | `Project::resolve_path` 遇到 `NodeKind::Submodule` 时切换到其 `graph` |

`resolve_path` 的参数是 `InstancePath`，语义是按 `[顶层名/外层名/…/末端子名]` 逐段查找：

1. 从 `project.root` 开始。
2. 用 `graph.name_index` 找名称；若找不到则返回 `None`。
3. 若已到达 `InstancePath` 最后一段，返回 `(所在图, 节点)`。
4. 否则要求当前节点是 `NodeKind::Submodule(r)`；取 `r.graph` 继续。
5. 若不是子模块节点，返回 `None`。

这意味着：**`SubmoduleRef.graph` 必须是 `graphs` 中的有效 `GraphId`，且路径中段必须由子模块节点连接。** 如果 JSON 中包含已删除子图对应的 `graph`，或路径中段指向普通 IO、常量、算术节点，则 `resolve_path` 只返回 `None`，不会 panic。

在序列化层，`NodeKind::Submodule`、`SubmoduleRef` 与 `GraphId` 均实现 `Serialize`/`Deserialize`，因此子图连接自然保留在 `graphs` 映射中。激励侧的 `InstancePath` 也以独立序列化方式记录为形如 `"[outer/inner/node]"` 的字符串，可用于 `clock`、`reset`、`enable`、`inputs` 与 `removed_instance_keys`。测试覆盖了 `InstancePath` 往返一致性，包括多段路径与 `RemovedInstanceKey`。

```mermaid
graph LR
    Top["top 图<br/>root = 0"] --> SubRef["Submodule( SubmoduleRef{graph=1} )"]
    Sub["counter 图<br/>graph = 1"] --> D["Input d"]
    Stim["StimulusConfig"] --> InstKey["InstancePath 键"]
    InstKey --> D
    Resolver["resolve_path"] --> SubRef
    Resolver --> Sub
```

**Diagram sources**
- [verilite-core/src/graph.rs:53-90](file://verilite-core/src/graph.rs#L53-L90)
- [verilite-core/src/project.rs:88-105](file://verilite-core/src/project.rs#L88-L105)
- [verilite-core/src/stimulus.rs:10-70](file://verilite-core/src/stimulus.rs#L10-L70)
- [verilite-app/src/bridge.rs:1-25](file://verilite-app/src/bridge.rs#L1-L25)

**Section sources**
- [verilite-core/src/graph.rs:53-90](file://verilite-core/src/graph.rs#L53-L90)
- [verilite-core/src/project.rs:88-105](file://verilite-core/src/project.rs#L88-L105)
- [verilite-core/src/stimulus.rs:10-70](file://verilite-core/src/stimulus.rs#L10-L70)
- [verilite-core/src/project.rs:380-477](file://verilite-core/src/project.rs#L380-L477)

## 从磁盘 .vlproj 到 Project 的最小流程

最简路径不需要手写 JSON 操作，而是调用应用层桥接函数。

| 步骤 | 函数或表达式 | 作用 |
|---|---|---|
| 1 | `std::fs::read_to_string(path)` | 读取 `.vlproj` 内容 |
| 2 | `bridge::load_project_file(path, &mut sink)` | 统一处理读取、解析、版本、校验与诊断 |
| 3 | 判断是否为 `Some(project)` | 成功则得到 `Project` |
| 4 | 从 `sink` 取出诊断 | 显示给用户 |
| 5 | `EditorHandle::open_project(project)` | 替换编辑器内工程并重置撤销状态 |
| 6 | UI 重置绘图、激励与子图视图 | 避免显示上一工程状态 |

`ui/project.rs` 中的按钮处理遵循这一约定：打开工程前先用 `DiagnosticSink::with_capacity(usize::MAX)` 暂存诊断；成功后清空全局诊断并推送新诊断；失败则把暂存诊断追加到原有诊断队列。随后调用 `open`，其职责是把 `EditorHandle`、仿真句柄、画布、当前图、激励与子图面板一起刷新。

若必须直接使用 core API，等价的最小调用链是：

1. `Project::from_json(&json_text)` 获取 `LoadedProject`。
2. 检查是否 `Err(LoadError::InvalidProject(...))`。
3. 取 `loaded.project` 得到可编辑的 `Project`。
4. 可选调用 `project.resolve_path(&path)` 解析子模块路径。

**Section sources**
- [verilite-app/src/ui/project.rs:44-123](file://verilite-app/src/ui/project.rs#L44-L123)
- [verilite-app/src/bridge.rs:323-370](file://verilite-app/src/bridge.rs#L323-L370)
- [verilite-core/src/project.rs:60-105](file://verilite-core/src/project.rs#L60-L105)

## 依赖关系分析

`project.rs` 依赖较少，耦合方向清晰：

```mermaid
graph TB
    project_rs["project.rs"]
    diag_rs["diag.rs"]
    error_rs["error.rs"]
    graph_rs["graph.rs"]
    stimulus_rs["stimulus.rs"]
    validate_rs["validate.rs"]

    project_rs --> diag_rs
    project_rs --> error_rs
    project_rs --> graph_rs
    project_rs --> stimulus_rs
    project_rs --> validate_rs
    graph_rs --> error_rs
```

`project.rs` 自身不持有任何可变全局状态，也不直接读写文件系统。它与 `validate` 的交互只在加载阶段的 `load_value` 中出现一次，这降低了主文件长度，并把网表不变式集中在 `validate.rs`。

对外可见类型由 `lib.rs` 统一重导出，使得 `verilite-app`、`verilite-emit`、`verilite-sim` 和 `verilite-tests` 都能访问 `Project`、`LoadedProject` 与 `LoadError`，而不必直接 import `project` 模块。

**Diagram sources**
- [verilite-core/src/project.rs:1-16](file://verilite-core/src/project.rs#L1-L16)
- [verilite-core/src/lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)

**Section sources**
- [verilite-core/src/lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)
- [verilite-core/src/project.rs:1-16](file://verilite-core/src/project.rs#L1-L16)

## 性能考虑

| 场景 | 复杂度特征 | 实践建议 |
|---|---|---|
| 保存工程 | 与 `graphs` 规模成线性比例 | 大型工程中不应频繁触发完整保存 |
| 加载工程 | `O(graphs)` 次调用 `rebuild_name_index` | 大工程首次加载时间可能明显；应一次性完成，不要逐帧加载 |
| JSON 排序 | 按对象节点数递归排序 | 这是稳定性保障，不应去掉；可在 UI 层缓存结果 |
| 名称解析 | 每段按 `name_index` 哈希查找 | 适合运行期反复查询，但前提是已在加载后重建 |
| 全量校验 | 一次加载只做一次 `check_all` | 不应在每次修改回调中重复做完整校验，除非确需即时报错 |

`sort_keys` 会临时复制 `Map` 条目，再逐个递归排序。对于仅有少量子图的常见工程代价很小，但对超大工程而言，应避免因调试日志或测试目的而序列化整个工程。

`name_index` 在反序列化中被重建，因此反序列化成本与图数量、节点数量和端口数量成正比，而与文件体积近似线性。

**Section sources**
- [verilite-core/src/project.rs:48-66](file://verilite-core/src/project.rs#L48-L66)
- [verilite-core/src/project.rs:78-86](file://verilite-core/src/project.rs#L78-L86)

## 故障排查

### JSON 结构变更导致反序列化失败

如果将来向 `CircuitGraph`、`NodeKind` 或 `StimulusConfig` 增加字段，默认行为通常是“新增字段允许出现在 JSON 中”，但删除或改名已有字段仍会导致 `serde_json::Error`。

| 现象 | 典型原因 | 处理方式 |
|---|---|---|
| `LoadError::Json` | JSON 语法错误、字段缺失或字段类型变化 | 把错误消息作为诊断展示，不要静默忽略 |
| 旧项目突然报 `VersionMismatch` | 未通过 `migrate_v1_to_v2` 迁移 | 按来源版本选择迁移或拒绝加载 |
| 新增字段未出现在老 JSON 中 | 默认值未被声明 | 使用合适的 serde 默认值或迁移函数 |

目前缺失 `version` 字段会落入 `LoadError::Json`，而不是单独的“缺少工程版本”错误。这意味着现有 callers 不能假设 `VersionMismatch` 代表所有字段错误。

### 工程版本不匹配

| 情况 | 期望行为 |
|---|---|
| 来源版本等于 `CURRENT_VERSION` | `from_json` 直接加载 |
| 来源版本等于 `1` | 使用 `migrate_v1_to_v2` |
| 来源版本为其他数字 | 返回 `VersionMismatch`，由 `load_error_diagnostics` 转换为一条诊断 |
| 未来新格式 | 保持拒绝，不得静默降级 |

迁移函数的失败分支也必须返回 `LoadError`，测试明确验证：非法 source、非法 JSON、非法结构都会走同一错误族。

### 子模块引用失效

| 症状 | 可能原因 | 推荐处理 |
|---|---|---|
| `resolve_path` 返回 `None` | 子模块已被删除、图号漂移、中间节点不是 `Submodule` | 恢复用户界面，标记相关激励不可用，但不要 panic |
| 激励中仍有被删除实例 | 用户删除过子图 | 由 `StimulusConfig::removed_instance_keys` 配合校验处理 |
| 保存后加载失败 | `root` 指向的图不存在 | 让 `check_all` 返回错误诊断 |

`remove_instance_key` 记录的是被删除实例的路径及其原 `GraphId`，目的是在激励校验和重构过程中识别孤立引用。由于 `SubmoduleRef.graph` 只是一个编号，JSON 层面的图号漂移不会自动传播，因此依赖 `validate` 与 `resolve_path` 的组合来暴露问题。

### 保存后内容不稳定

如果保存产物在不同机器或不同 `HashMap` 插入顺序下发生变化，首先检查是否仍在使用 `to_json`。自定义 `HashMap` 序列化、省略 `sort_keys` 或绕过 `Project` 直接写入 JSON 都可能破坏确定性。

```mermaid
flowchart TD
    Save["调用保存"] --> ToJson["Project::to_json"]
    ToJson --> Sort["sort_keys 递归排序"]
    Sort --> Write["写入文件"]
    Write --> Ok{"写入成功"}
    Ok -->|是| Done["返回 true"]
    Ok -->|否| ErrDiag["sink.push Diagnostic"]
    ErrDiag --> Fail["返回 false"]
```

**Diagram sources**
- [verilite-app/src/bridge.rs:336-360](file://verilite-app/src/bridge.rs#L336-L360)

**Section sources**
- [verilite-core/src/project.rs:60-86](file://verilite-core/src/project.rs#L60-L86)
- [verilite-core/src/project.rs:107-180](file://verilite-core/src/project.rs#L107-L180)
- [verilite-core/src/error.rs:22-36](file://verilite-core/src/error.rs#L22-L36)
- [verilite-app/src/bridge.rs:323-370](file://verilite-app/src/bridge.rs#L323-L370)

## 结论

`project.rs` 是 Verilite 项目中“可编辑数据模型 ↔ 磁盘 JSON”的单一可信锚点。它通过 `PROJECT::current_version` 控制协议边界，通过 `LoadedProject` 把诊断从数据结构中分离，通过 `sort_keys` 保证保存产物稳定，通过 `load_value` 在加载阶段重建名称索引并强制全量校验。

设计上的几个约束值得在后续扩展时继续保持：

1. **不要绕过 `Project::to_json` 和 `Project::from_json` 直接读写 `Project`。**
2. **新增文件格式时只改版本号和迁移函数，不要把“兼容旧字段”逻辑散落在解析树各处。**
3. **子模块始终由 `NodeKind::Submodule` 加 `SubmoduleRef.graph` 表示；不要在 JSON 中维护额外的图索引或子模块列表。**
4. **`.vlproj` 只存储结构；`name_index`、`Simulation` 状态与编辑器历史应在加载或应用时重建。**
5. **任何影响结构的字段移除都必须考虑激励中的 `InstancePath` 键和 `RemovedInstanceKey`。**

**Section sources**
- [verilite-core/src/project.rs:1-180](file://verilite-core/src/project.rs#L1-L180)
- [verilite-core/src/stimulus.rs:10-70](file://verilite-core/src/stimulus.rs#L10-L70)
- [verilite-app/src/ui/project.rs:1-123](file://verilite-app/src/ui/project.rs#L1-L123)