# UI 面板扩展与 Handle 通信

<cite>
**本文引用的文件**
- [verilite-app/src/app.rs](file://verilite-app/src/app.rs)
- [verilite-app/src/bridge.rs](file://verilite-app/src/bridge.rs)
- [verilite-app/src/lib.rs](file://verilite-app/src/lib.rs)
- [verilite-app/src/performance.rs](file://verilite-app/src/performance.rs)
- [verilite-app/src/ui/mod.rs](file://verilite-app/src/ui/mod.rs)
- [verilite-app/src/ui/project.rs](file://verilite-app/src/ui/project.rs)
- [verilite-app/src/ui/control.rs](file://verilite-app/src/ui/control.rs)
- [verilite-app/src/ui/graphs.rs](file://verilite-app/src/ui/graphs.rs)
- [verilite-app/src/ui/properties.rs](file://verilite-app/src/ui/properties.rs)
- [verilite-core/src/editor.rs](file://verilite-core/src/editor.rs)
- [verilite-sim/src/lib.rs](file://verilite-sim/src/lib.rs)
</cite>

## 目录

1. [文档目标](#文档目标)
2. [应用聚合结构：`VeriliteApp`](#应用聚合结构verbatimiteapp)
3. [唯一通道机制：`bridge.rs` 与两类句柄](#唯一通道机制bridgers-与两类句柄)
4. [`Handle` 语义：为什么 UI 不直接持有 `Project` 与 `Simulator`](#handle-语义为什么-ui-不直接持有-project-与-simulator)
5. [命令派发与诊断流水线](#命令派发与诊断流水线)
6. [内核类型再导出边界](#内核类型再导出边界)
7. [最小面板骨架示例](#最小面板骨架示例)
8. [运行时性能注意事项](#运行时性能注意事项)
9. [常见问题排查](#常见问题排查)
10. [结论](#结论)

### 文档目标

本文说明如何在 `verilite-app` 中新增一个 UI 面板，并把它的读取和写入约束到唯一通道 `bridge.rs`。面向两类读者：刚接触 Verilite 的编辑器用户可以只看第 1、4、7、9 节；需要实现真实功能的开发者需要按顺序阅读全部章节。

`VeriliteApp` 是 egui 主循环里唯一的长期状态对象，它同时承担三项职责：聚合所有面板字段、维护编辑期工程与仿真期网表的关系、记录帧计时与空闲降频策略。任何新面板都必须通过这条既有通道访问数据，而不能自己构造 `Project`、`GraphEditor`、`Simulator` 或 `FlatNetlist`。

### 应用聚合结构：`VeriliteApp`

#### 面板在结构体中的位置

`VeriliteApp` 定义在 [verilite-app/src/app.rs:96-124](file://verilite-app/src/app.rs#L96-L124)，可划分为四组：

| 分组 | 字段 | 职责 |
| --- | --- | --- |
| 内核访问层 | `editor`、`sim`、`sink`、`diag` | 编辑模型、仿真内核与诊断入口，是所有面板的共同依赖 |
| 画布与控件 | `canvas`、`control` | 顶层图形视图与控制栏，位于中央区域之上 |
| 波形与属性页签 | `wave`、`properties`、`graphs`、`stimulus`、`inspector` | 观察层与右侧编辑器 |
| 工程与导航 | `paths`、`current_graph`、`nav`、`frames`、`last_input_at` | 项目路径框、当前图、面包屑、帧计数与空闲节流 |

面板字段本身没有“层级”，但 `run()` 内 egui 面板的绘制顺序决定了 UI 层次、选中状态传播顺序以及诊断取出的顺序。新增面板时应优先加入 `ui::mod.rs` 的模块声明，并在 `VeriliteApp::new()` 初始化之后，把实例字段注册进 `ui()`。

#### `ui()` 绘制与更新顺序

[verilite-app/src/app.rs:126-365](file://verilite-app/src/app.rs#L126-L365) 中每个 egui 调用都是一个确定的阶段，理解顺序能解释很多状态问题：

1. 开始计时并刷新 `last_input_at`；F9 复位帧计数器。
2. `self.nav.sync(self.current_graph)` 对齐面包屑；随后顶部菜单栏加载项目、导入导出与保存。
3. `control.show` 处理应用修改、丢弃修改、单步、运行 N 与复位，并主动请求下一帧重绘。
4. 诊断面板读取 `project()` 作为模型，并把 `sink` 交给 `Diag::show`。
5. palette、`graphs`、`properties`、`keys`、`stimulus` 依次读取 `editor` 与 `sink`。
6. 底部 wave 面板先构建 `Marks`，再以 `self.sim.as_mut()` 查询波形。
7. 中央 `Canvas::show` 绘制图形、收集双击进入子图的意图。
8. 画布之后的分支用 `self.nav.enter` + `self.current_graph = child` 完成本帧换图。
9. `diag.take_locate()` 的选中放在最后，避免换图时清空选中。
10. 从 `editor.take_diagnostics()` 与 `sim.take_diagnostics()` 汇入统一 `sink`，然后度量本帧耗时。
11. `now - last_input_at > IDLE_THRESHOLD_S` 后只请求 100ms 重绘，不再继续完整布局。

新增面板若希望看到最新提交结果，应放在 `diag` 或 `graphs` 所在行之后；若会触发 `current_graph` 变化，则不要插入到面包屑判断之前。

```mermaid
flowchart TD
    Start["ui() 起点"] --> Input["读取时间<br/>has_input / last_input_at"]
    Input --> NavSync["nav.sync(current_graph)"]
    NavSync --> Menu["菜单：项目/导入/保存"]
    Menu --> Control["控制栏：应用/丢弃/步进/运行/复位"]
    Control --> Diag["诊断面板"]
    Diag --> Palette["左侧 palette"]
    Palette --> Graphs["左侧 graphs"]
    Graphs --> Inspector["右侧 inspector 页签"]
    Inspector --> Wave["底部 wave"]
    Wave --> Canvas["中央 canvas"]
    Canvas --> Enter{"双击进入子图？"}
    Enter -->|是| UpdateGraph["进入子图<br/>更新 current_graph"]
    Enter -->|否| Locate
    UpdateGraph --> Locate["diag.locate 选中放置"]
    Locate --> SinkMerge["合并 editor/sim 诊断到 sink"]
    SinkMerge --> Frame["记录帧耗时"]
    Frame --> IdleCheck{"连续 2s 无输入？"}
    IdleCheck -->|是| Slow["每 100ms 重绘"]
    IdleCheck -->|否| End["等待正常渲染"]
    Slow --> End
```

**图表来源**
- [verilite-app/src/app.rs:126-365](file://verilite-app/src/app.rs#L126-L365)

**本节来源**
- [verilite-app/src/app.rs:96-124](file://verilite-app/src/app.rs#L96-L124)
- [verilite-app/src/app.rs:126-365](file://verilite-app/src/app.rs#L126-L365)

### 唯一通道机制：`bridge.rs` 与两类句柄

`bridge.rs` 是整个 GUI 与内核之间的单向门户。UI 只能消费它暴露的函数与类型，不能 import `verilite_core` 中的 `Project`/`GraphEditor`，也不能 import `verilite_sim` 的 `Simulator`。这样做的理由是：`lower_to_flat`、撤销栈、`RebuildError`、`StepError`、`DEFAULT_RUN_CYCLES_MAX`、分片续跑等策略都集中在这里，一旦新增限制只需改一处。

#### `EditorHandle`：编辑期的所有权

`EditorHandle` 位于 [verilite-app/src/bridge.rs:36-55](file://verilite-app/src/bridge.rs#L36-L55)，不是单纯的 `Project` 包装器：

| 字段 | 含义 |
| --- | --- |
| `project` | 当前编辑期模型，包含未验证的子图、指令、节点关系与激励快照 |
| `history` | 最大容量为 100 的 `CommandHistory`，由 `core` 层提供 `push`/`undo`/`redo`/`clear` |
| `revision` | 每次 `GraphEditor` 方法成功后递增；等于当前已确认的状态版本号 |
| `applied_revision` | 上一次成功 `mark_applied()` 时的版本 |
| `applied_snapshot` | `mark_applied()` 时克隆的 `Project`，供 `discard()` 恢复 |
| `diagnostics` | 本次编辑周期内产生的诊断，每帧由 `take_diagnostics()` 一次取走 |

`new()` 先克隆初始 `project` 作为 `applied_snapshot`，这一细节很关键：若初值是默认空模型，首次 `discard()` 会把真实工程清空。

#### 三类快照相关操作

| 操作 | 生效范围 | 是否改变 undo 栈 | 适用场景 |
| --- | --- | --- | --- |
| `apply()` | 返回 `Result<FlatNetlist, ApplyError>` | 否 | 预览网表、检查降级错误、为 `rebuild` 准备输入 |
| `mark_applied()` | 保存 `project` 副本，`applied_revision = revision` | 否 | 网表延续成功后提交 |
| `discard()` | `project`、`history`、`revision`、`diagnostics` 全部回滚 | 是 | 用户在未提交前放弃草稿 |

注意：`apply()` 内部只调用 `lower_to_flat(&self.project, self.project.root)`，不会修改 `applied_revision`，因此 `is_pending()` 在 `apply` 成功后仍然可能为真——这正是测试 `apply_loweres_the_project_and_mark_applied_clears_pending` 断言的内容。

`open_project(project)` 是打开工程的清理点：它按顺序清空 `revision`、`applied_revision`、`diagnostics`，重新分配长度为 `HISTORY_DEPTH` 的 `CommandHistory`，然后把传入工程设为 `applied_snapshot`，最后赋值给 `project`。旧工程的撤销命令自然无法应用到新工程，因为历史已经整体替换。

#### `SimHandle`：仿真期的唯一句柄

`SimHandle` 位于 [verilite-app/src/bridge.rs:150-181](file://verilite-app/src/bridge.rs#L150-L181)，组合 `Simulator`、`SimConfig`、`run_cycles_max`、`frame_budget` 和 `pending_remaining`。

| 成员 | 默认值 | 用途 |
| --- | --- | --- |
| `sim` | `Simulator::new(netlist, config)?` | 事件调度与门级评估 |
| `run_cycles_max` | 构造函数参数 | 准入上限，对应 `DEFAULT_RUN_CYCLES_MAX = 1_000_000` |
| `frame_budget` | 构造函数参数 | 对应 `DEFAULT_FRAME_BUDGET = 256` 步/帧 |
| `pending_remaining` | `None` | `Some(n)` 表示跨帧续跑，`None` 表示暂停且已输出空 outcome |

重要设计约定有三条：

1. `run_cycles(n)` 的准入只检查 `n > run_cycles_max`，不钳制为上限。源码注释明确指出，若改成 `min`，GUI 显示的 “运行 N” 就与实际推进步数不一致（FR-GUI-09）。失败也不清 `pending_remaining`，因此被拒的一次请求不会中断正在运行的分片。
2. `n == 0` 清除待运行目标并立即返回空 outcome，不产生误差日志。
3. 已有 `pending_remaining` 时被新的 `run_cycles` 调用覆盖，不是累加。

`advance_run()` 每帧调用一次，步数计算为 `remaining.min(frame_budget as u64)`。若内核返回错误，会在退出前置 `pending_remaining = None`；这使“暂停即停”的语义变得简单：GUI 停止调用就不再推进一步，`running` 标志也应在外部据此清零。

`SimHandle::with_defaults` 是「尚未有仿真网表」时的默认入口；当已经存在 `SimHandle` 时，必须走 `rebuild(netlist)`，否则仿真 DFF 状态与时间游标不会迁移。

```mermaid
stateDiagram-v2
    [*] --> 空闲 : pending_remaining = None
    空闲 --> 运行中 : run_cycles(n ≤ max)
    空闲 --> 空闲 : n = 0 立即结束
    运行中 --> 运行中 : advance_run 推送 min(budget, remaining)
    运行中 --> 空闲 : remaining 减到 0
    运行中 --> 空闲 : step 抛出 StepError
    空闲 --> 空闲 : run_cycles 超限直接报错不清除
    空闲 --> 运行中 : 再次 run_cycles 覆盖上次目标
```

**图表来源**
- [verilite-app/src/bridge.rs:182-289](file://verilite-app/src/bridge.rs#L182-L289)

**本节来源**
- [verilite-app/src/bridge.rs:36-55](file://verilite-app/src/bridge.rs#L36-L55)
- [verilite-app/src/bridge.rs:56-149](file://verilite-app/src/bridge.rs#L56-L149)
- [verilite-app/src/bridge.rs:150-289](file://verilite-app/src/bridge.rs#L150-L289)

### `Handle` 语义：为什么 UI 不直接持有 `Project` 与 `Simulator`

#### 编辑期：`EditorHandle` 是唯一写入口

`Project` 是一个全局图容器，`GraphId`、`NodeId`、`WireId` 都是局部下标。如果多个面板各持一份 `&mut Project`，会出现三种难以调试的分歧：

- 某个面板改了 `nodes`，另一个面板仍读旧 `HashMap`；
- `GraphEditor` 在 `Revision` 递增和 `CommandHistory::push` 之间产生副作用，若不在正确位置提交，undo 行为不可预测；
- `check_all` 可能在多次 `&mut Project` 之间执行，重复校验且诊断重复入栈。

`EditorHandle::editor()` 在 [verilite-app/src/bridge.rs:74-82](file://verilite-app/src/bridge.rs#L74-L82) 一次性绑定 `&mut project`、`&mut history`、`&mut revision`、`&mut diagnostics`，并返回一个 `GraphEditor<'_>`。此后面板只能通过 `GraphEditor` 的方法修改 `Project`。

`GraphEditor` 的核心契约由 [verilite-core/src/editor.rs:67-87](file://verilite-core/src/editor.rs#L67-L87) 的 `Command` trait 体现：每个编辑方法最终都要提交一个实现 `apply`/`undo`/`changed_ids` 的结构体。`CommandHistory::push` 在新增命令时先清空 `redo` 队列，再追加到 `undo`，并截断超过 `max_depth` 的前端命令。这就是「撤销 100 步验收」的工程基础。

#### 仿真期：`SimHandle` 隐藏调度复杂度

`Simulator` 暴露的是原语步接口。应用侧还要回答以下问题：

| 问题 | 答案存放位置 |
| --- | --- |
| 一步到底是一个周期还是一个 delta？ | `SimHandle::step_cycle` / `step_delta` / `step_event` |
| “运行 N” 跑完是否自动暂停？ | 由 `SimHandle::run_cycles` + `SimHandle::advance_run` 协作决定 |
| 单次请求超过一帧怎么办？ | `pending_remaining` |
| 超出 100 万步要报错还是降级？ | `RunCyclesLimitExceeded` |
| 换网表要不要保留 DFF 值？ | 只有 `rebuild` 会迁移 |

因此面板不应持有 `Simulator`，而应使用 `Option<SimHandle>`。`Option` 的三个值语义明确：

- `None`：尚无应用网表，或工程刚被 `open_project` 清空；
- `Some(handle)`：已有网表，可能处于运行、暂停或剩余步数为 0 的状态；
- `Some(handle).pending_cycles().is_none()`：上一轮“运行 N”已结束。

#### `is_pending()` 判定未应用的编辑

[verilite-app/src/bridge.rs:94-98](file://verilite-app/src/bridge.rs#L94-L98) 的定义是 `revision != applied_revision`。这是一个 O(1) 整数比较，适合放进每帧的条件判断和按钮 enable 逻辑。

它回答的问题包括：

- 能否点击“丢弃修改”：[verilite-app/src/ui/control.rs:186-189](file://verilite-app/src/ui/control.rs#L186-L189) 使用该结果作为 `add_enabled` 条件。
- 能否加载激励向量：[verilite-app/src/bridge.rs:303-307](file://verilite-app/src/bridge.rs#L303-L307) 中 `load_stimulus_vector_file` 在未应用时直接给出 “模型有未应用修改：先应用修改，再加载向量”。
- 控制栏为何强制关闭 `running`：[verilite-app/src/ui/control.rs:147-150](file://verilite-app/src/ui/control.rs#L147-L150) 注释说明，pending 期间 push 的仍是旧网表，此时继续步进会造成画布与仿真状态错位。

### 命令派发与诊断流水线

#### 面板如何取得编辑器

标准写法是从面板方法的参数中获得 `&mut EditorHandle`，再调用 `editor.editor()`。现有范例如下：

| 面板 | 代码位置 | 典型动作 |
| --- | --- | --- |
| graphs | [verilite-app/src/ui/graphs.rs:117-129](file://verilite-app/src/ui/graphs.rs#L117-L129) | `create_subgraph`、`encapsulate`、`instantiate_submodule`、`delete_subgraph` |
| properties | [verilite-app/src/ui/properties.rs](file://verilite-app/src/ui/properties.rs) | 解析 `Draft → PrimitiveParams` 后提交变更 |
| control | [verilite-app/src/ui/control.rs:185-199](file://verilite-app/src/ui/control.rs#L185-L199) | `apply`、`discard`、步进 |
| project | [verilite-app/src/ui/project.rs:37-68](file://verilite-app/src/ui/project.rs#L37-L68) | `save_project_file`、`load_project_file`、`import_verilog_file` |
| app | [verilite-app/src/app.rs:174-184](file://verilite-app/src/app.rs#L174-L184) | 菜单项把 `editor`、`sim`、`paths`、`sink` 一起注入各视图 |

`GraphEditor` 的公共方法通常遵循同一模式：

1. 把用户输入转换成 `EditCommand`。
2. 调用 `apply`。
3. 成功时 `CommandHistory::push(cmd)`、`revision += 1`。
4. 调用 `check_all` 产生 `Diagnostic` 写入 `diagnostics`。
5. 返回 `Result<_, EditError>`。

这意味着 UI 只需对返回 `Err` 做提示；对 `Ok` 即可认为命令已进入撤销栈。

#### 诊断的产生与汇聚

诊断有两道入口：

- 编辑期：`GraphEditor` 内部累积到 `EditorHandle.diagnostics`，由 [verilite-app/src/app.rs:354-355](file://verilite-app/src/app.rs#L354-L355) 取出并入 `sink`。
- 仿真期：内核通过 `take_diagnostics` 产出，`SimHandle` 再经 [verilite-app/src/app.rs:356-359](file://verilite-app/src/app.rs#L356-L359) 汇出。

此外，`bridge` 层的 I/O 函数直接把诊断写入 `DiagnosticSink`，如 [verilite-app/src/bridge.rs:290-301](file://verilite-app/src/bridge.rs#L290-L301)、[verilite-app/src/bridge.rs:359-381](file://verilite-app/src/bridge.rs#L359-L381)、[verilite-app/src/bridge.rs:389-403](file://verilite-app/src/bridge.rs#L389-L403)。因此面板只要拿到相同的 `sink` 引用，就能看到同级错误。

需要注意：步骤错误已由控制栏通过 `step_error_diagnostic` 转换为 `Diagnostic`，见 [verilite-app/src/bridge.rs:332-347](file://verilite-app/src/bridge.rs#L332-L347)。其中 `DeltaLimitExceeded` 使用 `DiagCode::DeltaLimit`，其余使用 `DiagCode::Other`，两者都表示这次运行终止。

```mermaid
sequenceDiagram
    participant Panel as "新面板"
    participant Handle as "EditorHandle"
    participant Core as "GraphEditor / CommandHistory"
    let Project as "Project"
    participant Sink as "DiagnosticSink"

    Panel->>Handle: editor()
    Handle->>Core: 创建 GraphEditor<'_>
    Panel->>Core: 提交 EditCommand
    Core->>Core: apply(project)
    Core->>Core: history.push(cmd)
    Core->>Core: revision += 1
    Core->>Core: check_all(project)
    Core-->>Handle: Ok 或 EditError
    Handle-->>Panel: Result
    Panel->>Handle: take_diagnostics()
    Handle-->>Panel: Vec<Diagnostic>
    Panel->>Sink: push_many(diagnostics)
```

**图表来源**
- [verilite-app/src/bridge.rs:56-149](file://verilite-app/src/bridge.rs#L56-L149)
- [verilite-core/src/editor.rs:88-140](file://verilite-core/src/editor.rs#L88-L140)

**本节来源**
- [verilite-app/src/ui/graphs.rs:110-174](file://verilite-app/src/ui/graphs.rs#L110-L174)
- [verilite-app/src/ui/control.rs:143-260](file://verilite-app/src/ui/control.rs#L143-L260)
- [verilite-app/src/bridge.rs:290-403](file://verilite-app/src/bridge.rs#L290-L403)
- [verilite-core/src/editor.rs:67-140](file://verilite-core/src/editor.rs#L67-L140)

### 内核类型再导出边界

`bridge.rs` 顶部从 `verilite_sim` 引入大量类型，并在同一文件用 `pub use` 只暴露两个错误类型：

- `RebuildError`：`rebuild` 重建失败时使用；
- `StepError`：单步、运行 N、复位序列、`advance` 都可能返回的错误。

[verilite-app/src/lib.rs:12-17](file://verilite-app/src/lib.rs#L12-L17) 把这两类及常量一并外抛，面板的正确引用方式是 `use crate::bridge::{EditorHandle, SimHandle, DEFAULT_FRAME_BUDGET, DEFAULT_RUN_CYCLES_MAX}`，而不是 `use verilite_sim::...`。

`Bridge` 层额外提供的常量与工具包括：

| 名称 | 类型 | 默认值 | 含义 |
| --- | --- | --- | --- |
| `DEFAULT_RUN_CYCLES_MAX` | `u64` | `1_000_000` | “运行 N” 准入上界 |
| `DEFAULT_FRAME_BUDGET` | `u32` | `256` | 单帧推进步数上限 |
| `load_project` | 函数 | — | JSON 反序列化并将 `LoadError` 转为诊断 |
| `load_project_file` | 函数 | — | 文件 IO + `load_project` |
| `save_project_file` | 函数 | — | JSON 序列化 + 写入 |
| `load_stimulus_vector_file` | 函数 | — | 读向量、校验、加载到 `SimHandle` |
| `import_verilog_file` | 函数 | — | 前端导入并汇集诊断 |
| `export_verilog_file` | 函数 | — | 生成 Verilog 文本并落盘 |
| `step_error_diagnostic` | 函数 | — | `StepError → Diagnostic` |

`verilite-sim/src/lib.rs` 导出的真正类型包括 `SimConfig`、`RebuildError`、`SimInitError`、`StepError`、`StimulusVectorError`、`Seed`、`BucketEvent`、`Scheduler`、`Simulator`、`StimulusVectorStatus`、`TimeCursor`、`WaveSlice`。其中大部分不应被 UI 面板直接使用，例如 `TimeCursor` 只在 `Control::Readout` 中被复制为 tick/cycle/delta 三字段；`WaveSlice` 只经 `SimHandle::query_waveform` 传回给 wave 面板。

这种“内核公开 API 过薄、窗口层按需扩列”的策略使 `bridge` 成为稳定边界：未来调整 `Simulator` 内部调度只影响这里，不影响 panel 签名。

**本节来源**
- [verilite-app/src/bridge.rs:1-18](file://verilite-app/src/bridge.rs#L1-L18)
- [verilite-app/src/lib.rs:1-20](file://verilite-app/src/lib.rs#L1-L20)
- [verilite-sim/src/lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)

### 最小面板骨架示例

#### 新增面板的步骤

假设新增名为 `my_panel` 的面板，推荐流程如下：

1. 在 `src/ui/my_panel.rs` 定义结构体与 `new()`，必要时定义 `Default`。
2. 在 `src/ui/mod.rs` 添加 `pub mod my_panel;`。
3. 在 `app.rs` 的 `VeriliteApp` 中增加 `pub my_panel: MyPanel` 字段。
4. 在 `VeriliteApp::new()` 中 `MyPanel::new()` 初始化。
5. 选择挂载位置：
   - 独立面板：`egui::Panel::left/right/top/bottom("my_panel")`；
   - inspector 页签：参照 `Inspector` enum 与 `inspector::tab_bar`；
   - 诊断辅助视图：放入底部诊断栏之后、wave 之前，或随 `sink` 显示。
6. 在 `show()` 中接收 `&mut EditorHandle`、`&mut DiagnosticSink`，必要时接收 `&Option<SimHandle>`。
7. 通过 `editor.editor()` 提交命令，并通过 `sink.push_many(editor.take_diagnostics())` 输出结果。

#### 生命周期绑定的原则

UI 面板方法常见的参数形式是：

- 面板自身：`&mut Self`；
- 编辑器：`&mut EditorHandle`；
- 仿真句柄：`&mut Option<SimHandle>`；
- 当前图：`&mut GraphId` 或只读引用；
- 选区：参考 graphs 的 `picked: &[NodeId]`；
- 诊断：`&mut DiagnosticSink`。

不要把 `Project` 作为可变参数传入面板：所有写操作必须经过 `EditorHandle`，因为 `revision` 与 `CommandHistory` 不在 `Project` 里。

#### 与 `Bridge::update()` 的配合方式

当前仓库中不存在名为 `Bridge::update()` 的方法。桥层的职责集中在 [verilite-app/src/bridge.rs:290-403](file://verilite-app/src/bridge.rs#L290-L403) 的各个函数中，真正的 UI 更新调度由 [verilite-app/src/app.rs:126-365](file://verilite-app/src/app.rs#L126-L365) 承担。因此“与 bridge 协作”在实际工程中表现为三条路径：

1. **只读模型**：`editor.project()` 返回 `&Project`，可用于列表、统计和只读表单。
2. **写模型**：`editor.editor()` 获取 `GraphEditor`，提交后由 core 负责 `revision` 与诊断。
3. **仿真能力**：`Option<SimHandle>` 上的 `step_*`、`run_cycles`、`time()`、`query_signal`、`query_waveform`、`signal_of_port`、`rebuild`。

#### 示例结构示意

由于仓库不包含名为 `MyPanel` 的实际文件，以下用概念流程图描述一个合规的最小面板的生命周期。该图仅表达约定，不对应单独源文件：

```mermaid
classDiagram
    class MyPanel {
        +new() MyPanel
        +show(ui, editor, sink) void
    }

    class VeriliteApp {
        +editor EditorHandle
        +sim Option~SimHandle~
        +my_panel MyPanel
        +ui(ui) void
    }

    class EditorHandle {
        +editor() GraphEditor
        +project() &Project
        +is_pending() bool
        +take_diagnostics() Vec
    }

    class GraphEditor {
        +created_node()
        +removed_node()
    }

    class DiagnosticSink {
        +push_many(Vec) void
    }

    VeriliteApp --> MyPanel : "持有"
    MyPanel --> EditorHandle : "申请 GraphEditor"
    MyPanel --> DiagnosticSink : "汇出诊断"
    EditorHandle --> GraphEditor : "生命周期绑定"
```

**图表来源**
- [verilite-app/src/app.rs:96-124](file://verilite-app/src/app.rs#L96-L124)
- [verilite-app/src/bridge.rs:36-149](file://verilite-app/src/bridge.rs#L36-L149)

**本节来源**
- [verilite-app/src/ui/mod.rs:1-17](file://verilite-app/src/ui/mod.rs#L1-L17)
- [verilite-app/src/ui/graphs.rs:100-174](file://verilite-app/src/ui/graphs.rs#L100-L174)
- [verilite-app/src/ui/control.rs:143-260](file://verilite-app/src/ui/control.rs#L143-L260)

### 运行时性能注意事项

#### 帧预算 `DEFAULT_FRAME_BUDGET`

`DEFAULT_FRAME_BUDGET` 是 `SimHandle` 每帧最多推进的步数，默认为 256。它必须与 `run_cycles` 的 `n` 使用同一单位——一次 `step_cycle`、`step_delta` 或 `step_event` 都算一步。`advance_run()` 内部只做 `remaining.min(frame_budget as u64)`，因此 UI 不需要自行切分大任务。

面板在渲染中应尽量避免每帧遍历整个网表。若确实需要全图扫描，应缓存结果或使用增量更新的 `ChangedIds` 集合，而非在 `egui::Ui` 回调内反复调用 `lower_to_flat` 或全图遍历。

#### EMA 掉帧告警

`FrameMeter` 在 [verilite-app/src/app.rs:32-88](file://verilite-app/src/app.rs#L32-L88) 中维护三个指标：指数移动平均、均值、峰值和超阈值计数。

| 常量 | 值 | 作用 |
| --- | --- | --- |
| `EMA_TAU_MS` | `1.0` ms | EMA 的时间常数，让近期帧占更高权重 |
| `DROP_THRESHOLD_MS` | `10.0` ms | 单帧超过 10 ms 计一次掉帧 |
| `IDLE_THRESHOLD_S` | `2.0` s | 连续 2s 无输入后启用空闲降频 |
| `IDLE_REDRAW_MS` | `100` ms | 空闲时 10 Hz 重绘 |

`observe(t0.elapsed())` 接收的是面板构建 + tessellation 的 CPU 耗时，不含 GPU 呈现，这一点在注释 [verilite-app/src/app.rs:44-48](file://verilite-app/src/app.rs#L44-L48) 中有明确限定。B4 验收使用 `first_frame_ms`、`ema_ms`、`mean_ms`、`peak_ms`、`dropped`、`frames`，因此新面板如果阻塞某一段 UI 构建，会被这些指标直接反映出来。

#### 空闲降频

[verilite-app/src/app.rs:359-364](file://verilite-app/src/app.rs#L359-L364) 在 `now - last_input_at > IDLE_THRESHOLD_S` 时调用 `ctx.request_repaint_after(Duration::from_millis(IDLE_REDRAW_MS))`。注释强调：空闲降频只会减少重绘，不会增加卡顿风险，代价是 2 秒无输入后变为约 10 Hz。

但要注意：控制栏在运行期会显式调用 `ui.ctx().request_repaint()`，见 [verilite-app/src/ui/control.rs:253-256](file://verilite-app/src/ui/control.rs#L253-L256)。因此仿真期间的运行态不会停留在 10 Hz。

#### RssSampler 与内存采样

[verilite-app/src/performance.rs:1-28](file://verilite-app/src/performance.rs#L1-L28) 提供了一个 `RssSampler`，通过 `sysinfo` 刷新当前进程 RSS。它是独立测量组件，不参与主渲染路径；若在面板中频繁采样，反而会成为新增的性能热点。建议只在基准或诊断模式下使用。

#### 面板渲染顺序导致的延迟

面板间还有一条隐式延迟链：

- graphs 在读 `self.canvas.selected_set()` 时读到的是上一帧选集；
- properties 接收的是同一帧前 `canvas.selected()` 的值；
- `draw` 之后才用 `nav.back_to` 或 `canvas.take_enter()` 修改视图；
- 诊断定位在最后才调用 `canvas.select(Some(id))`。

新增面板如果既读又写当前图，应遵循“先读、再提交、最后写入视图状态”的顺序，并像 `graphs` 那样把 diagnostic 留在末尾汇出。

**本节来源**
- [verilite-app/src/app.rs:32-88](file://verilite-app/src/app.rs#L32-L88)
- [verilite-app/src/app.rs:350-388](file://verilite-app/src/app.rs#L350-L388)
- [verilite-app/src/ui/control.rs:243-260](file://verilite-app/src/ui/control.rs#L243-L260)
- [verilite-app/src/performance.rs:1-28](file://verilite-app/src/performance.rs#L1-L28)

### 常见问题排查

#### 面板重复渲染

症状：面板内容闪烁、点击抖动、同一按钮两次执行。

原因通常是：

1. 在 `egui::Ui` 闭包之外调用了副作用函数；
2. 每帧执行了网络级 I/O、JSON 解析或 `lower_to_flat`；
3. 没有把长耗时结果缓存到面板结构体中；
4. 修改了 `current_graph` 但没有在 `ui()` 指定位置修改，导致下一帧再次命中同一路径。

修复建议：把纯 UI 状态放入面板字段；把持久化 I/O 委托给 `bridge` 函数；把 `current_graph` 修改集中在 `app.rs` 中已确认的路径上。

#### 撤销失效

症状：点了 Undo 回到更早的版本，或换工程后还能撤销旧工程的操作。

检查清单：

1. 是否通过 `editor.editor()` 修改，而不是直接 `&mut Project`；
2. 编辑方法返回 `Ok` 后才应认为命令入栈；
3. `open_project` 会新建 `CommandHistory`，这是预期行为；
4. `discard()` 会显式 `history.clear()`；
5. 若 `apply()` 成功但未 `mark_applied()`，`is_pending()` 依然为真，这是“未提交”的正常状态，不代表 undo 丢失。

特别容易误判的是 `apply()`：它会降低为网表，但不会更新 `applied_revision`，因此 `is_pending()` 仍为真，直到 `mark_applied()` 成功。

#### 刷新后状态丢失

症状：重启或载入工程后，仿真时间、DFF 值、波形断点、运行态消失。

这是设计行为。`open_project` 只负责 `EditorHandle`；仿真句柄的销毁和重置发生在 [verilite-app/src/ui/project.rs:106-119](file://verilite-app/src/ui/project.rs#L106-L119) 的 `open(...)` 中：

- `*sim = None`；
- `canvas.reset_view()`；
- `stimulus.forget_project()`；
- `graphs.forget_project()`；
- `*current_graph = root`。

`Control::forget_project()` 会进一步清空活跃节点集合、读数值、`reset_at`、`break_at` 和 `feedback`，见 [verilite-app/src/ui/control.rs:128-138](file://verilite-app/src/ui/control.rs#L128-L138)。如果新面板也有“与项目相关的视图状态”，应当实现类似的 `forget_project`，并在 `ui::project::open` 中调用。

#### 仿真步数上限超限

症状：点击“运行”后立即出现“运行周期数超过上限”。

原因是在 [verilite-app/src/bridge.rs:213-231](file://verilite-app/src/bridge.rs#L213-L231) 中，`n > run_cycles_max` 直接返回 `StepError::RunCyclesLimitExceeded { requested, max }`。默认上限为：

- `DEFAULT_RUN_CYCLES_MAX = 1_000_000`；
- `Control` 侧暴露的上界 `RUN_N_MAX` 取自同一个常量。

常见陷阱有三个：

1. 界面输入框允许大于 100 万的值，但句柄不会将其裁剪为 100 万；
2. 被拒绝的请求不会设置 `pending_remaining`，也不会取消正在进行的其他分片；
3. 如果用户输入 `0`，函数直接视为结束，不会报上限错误。

当遇到 `StepError::DeltaLimitExceeded` 时，应该把它当作独立的诊断分类展示，因为它表示组合逻辑中存在 delta 死循环，而不是用户设定的周期过多。

#### 仿真状态与画布不同步

症状：步进后画布不变、波形显示旧值，或运行中画面静止。

检查：

1. `is_pending()` 为真时，控制栏已强制把 `running` 置 false；
2. 没有调用 `handle.advance_run()`，或者 `Option<SimHandle>` 已被换成 `None`；
3. 运行结束后忘记判断 `pending_cycles().is_none()` 而继续显示“运行中”；
4. 读数是按帧请求的，若 UI 框架没有收到 `request_repaint()`，旧读数会保持到下一帧。

#### 诊断重复

症状：同一个错误在诊断面板出现多次。

可能来源：

- 面板与 `bridge` 函数分别向同一个 `sink` 写入了相同上下文；
- 步进错误由 `step_error_diagnostic` 转换后，上层又再次转换；
- 面板每次 `show()` 都重新 parse 并 validate，而没有缓存最后一次有效结果。

`bridge` 层已经刻意避免重复推送内核诊断：`take_diagnostics()` 返回的是内核 drain 后的累积队列，应由 app 侧每帧取走一次。

**本节来源**
- [verilite-app/src/bridge.rs:213-231](file://verilite-app/src/bridge.rs#L213-L231)
- [verilite-app/src/bridge.rs:290-403](file://verilite-app/src/bridge.rs#L290-L403)
- [verilite-app/src/ui/project.rs:69-123](file://verilite-app/src/ui/project.rs#L69-L123)
- [verilite-app/src/ui/control.rs:128-260](file://verilite-app/src/ui/control.rs#L128-L260)

### 结论

在 `verilite-app` 中添加面板并不是单纯新增一个渲染块，而是接受一套双向约束：

- **读模型**通过 `EditorHandle::project()`，但**写模型**必须经 `EditorHandle::editor()`；
- **读仿真**通过 `Option<SimHandle>`，**写仿真**必须经 `step_*`、`run_cycles`、`rebuild`、`load_stimulus_vector`；
- **所有诊断**统一经 `DiagnosticSink`，编辑侧由 `take_diagnostics()` 汇聚，仿真侧由 `take_diagnostics()` 汇聚，I/O 函数直接写入；
- **所有内核错误**通过 `bridge` 再导出的 `RebuildError` 与 `StepError` 进入 UI，面板不要自行 import `verilite_sim`；
- **撤销语义**以 `mark_applied()` 为界，`apply()` 只是降级，`discard()` 还原 `project` + `history` + `revision` + `diagnostics`；
- **性能口径**以 `FrameMeter` 为主，面板不得每帧做重量级计算，不得妨碍 `DEFAULT_FRAME_BUDGET` 控制的帧内分片推进。

面板的稳定性不取决于它自己多快，而取决于它是否严格遵守这条单一通道：把编辑、诊断、仿真和错误类型都收敛在 `bridge` 和 `VeriliteApp` 之间，新增的功能才能继承已有的撤销、诊断、帧计量和空闲降频策略。