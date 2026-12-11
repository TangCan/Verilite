# 内部扩展点与 Crate 边界

<cite>
**本文档引用的文件**
- [lib.rs](file://verilite-core/src/lib.rs)
- [graph.rs](file://verilite-core/src/graph.rs)
- [netlist.rs](file://verilite-core/src/netlist.rs)
- [lower.rs](file://verilite-core/src/lower.rs)
- [validate.rs](file://verilite-core/src/validate.rs)
- [editor.rs](file://verilite-core/src/editor.rs)
- [naming.rs](file://verilite-core/src/naming.rs)
- [lib.rs](file://verilite-emit/src/lib.rs)
- [emit.rs](file://verilite-emit/src/emit.rs)
- [naming.rs](file://verilite-emit/src/naming.rs)
- [prim.rs](file://verilite-sim/src/prim.rs)
- [lib.rs](file://verilite-sim/src/lib.rs)
- [bridge.rs](file://verilite-app/src/bridge.rs)
- [app.rs](file://verilite-app/src/app.rs)
- [lib.rs](file://verilite-app/src/lib.rs)
- [b2_b3.rs](file://verilite-tests/benches/b2_b3.rs)
</cite>

## 目录
1. [简介](#简介)
2. [项目结构与依赖边界](#项目结构与依赖边界)
3. [核心组件总览](#核心组件总览)
4. [架构总览图](#架构总览图)
5. [节点类型扩展四步法](#节点类型扩展四步法)
6. [导出格式扩展](#导出格式扩展)
7. [UI 面板扩展](#ui-面板扩展)
8. [校验规则扩展](#校验规则扩展)
9. [基准测试用例扩展](#基准测试用例扩展)
10. [依赖边界约束与反向引用排查](#依赖边界约束与反向引用排查)
11. [新增一项自动化检查的完整接入模板](#新增一项自动化检查的完整接入模板)
12. [故障排查指南](#故障排查指南)
13. [结论](#结论)

## 简介

Verilite 是一个自研的硬件设计 IDE 内核，围绕「编辑期图模型 → 降级期扁平网表 → 仿真内核」这条数据管线展开。本文面向希望向内核贡献新能力的开发者，系统梳理 **六个扩展点**：新增节点类型、导出格式、UI 面板、校验规则、基准测试用例，以及贯穿全工程的一条硬性约束——**依赖方向**。

理解这些扩展点的共同特征是高效参与本项目的前提：几乎每一个改动都会同时牵动 `core`、`sim`、`frontend`/`emit`、`app` 多个 crate 中的枚举匹配分支（`match kind`）。任何一个分支遗漏都会导致编译通过但运行时静默退化（例如求值返回 `Undelivered`），因此必须配合单元测试与 round-trip fixture 一起提交。

## 项目结构与依赖边界

整个仓库由五个内核 crate 加上应用层组成，它们之间的单向依赖如下：

```mermaid
graph TB
    subgraph "应用层"
        app["verilite-app<br/>GUI / 交互 / 诊断汇聚"]
    end

    subgraph "工具与验证"
        tests["verilite-tests<br/>基准 / roundtrip / 验收"]
        tools["tools/*<br/>CI / compliance 脚本"]
    end

    subgraph "内核层"
        core["verilite-core<br/>数据模型 / GraphEditor / 校验 / 降级"]
        sim["verilite-sim<br/>事件调度 / 原语求值 / 仿真器"]
        emit["verilite-emit<br/>CircuitGraph → Verilog"]
        frontend["verilite-frontend<br/>Verilog 解析 → CircuitGraph"]
    end

    app --> core
    app --> emit
    app --> sim

    core --> sim
    core --> frontend
    core --> emit

    emit --> core
    sim --> core
    frontend --> core

    tests --> core
    tests --> sim
    tests --> emit
    tools --> app
```

**图表来源**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)
- [lib.rs:1-6](file://verilite-emit/src/lib.rs#L1-L6)
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)
- [lib.rs:1-20](file://verilite-app/src/lib.rs#L1-L20)

### 边界解读

| 层次 | 职责 | 被谁依赖 |
| --- | --- | --- |
| `verilite-core` | 图数据模型 `CircuitGraph`、`Command`/`Change` 编辑 API、不变量校验、`lower_to_flat` 降级 | 无内核级依赖；被 `sim`、`emit`、`app`、`tests` 使用 |
| `verilite-sim` | 基于 `FlatNetlist` 的事件驱动调度与原语求值 | 仅依赖 `core` |
| `verilite-emit` | 把 `CircuitGraph` 结构化成 Verilog 文本 | 仅依赖 `core` |
| `verilite-frontend` | Verilog 词法/语法分析，输出 `Project` / `CircuitGraph` | 仅依赖 `core` |
| `verilite-app` | eframe GUI、命令派发、`SimHandle` 分片推进 | 依赖 `core` + `emit` + `sim` |
| `verilite-tests` | criterion 基准、roundtrip fixture、验收测试 | 依赖 `core` + `sim` + `emit` |

**本节来源**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)
- [lib.rs:1-6](file://verilite-emit/src/lib.rs#L1-L6)
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)
- [lib.rs:1-20](file://verilite-app/src/lib.rs#L1-L20)

## 核心组件总览

内核对外暴露的关键入口可归纳为三类：

1. **编辑接口**：`verilite_core::GraphEditor`，提供 `add_node`、`connect`、`set_params`、`create_subgraph`、`instantiate_submodule`、`undo`/`redo` 等方法，所有变更都包装为 `Command` 并进入 `CommandHistory`（默认深度 100），供撤销栈使用。
2. **降级接口**：`lower_to_flat(project, root)` 产出唯一的仿真输入 `FlatNetlist`；另有 `clock_boundary_warnings` 在降级后补充时钟边界未连接的警告。
3. **导出接口**：`verilite_emit::emit(project, graph_id)` 返回结构化的 Verilog 文本，并在内部调用 `reject_enable_boundaries`、`validate_boundary_kinds`、`used_stubs` 等守卫函数。

**本节来源**
- [editor.rs:1-60](file://verilite-core/src/editor.rs#L1-L60)
- [lower.rs:30-56](file://verilite-core/src/lower.rs#L30-L56)
- [emit.rs:27-42](file://verilite-emit/src/emit.rs#L27-L42)

## 架构总览图

下图展示一次「用户拖拽添加节点 → 连线 → 应用修改 → 仿真步进」的完整调用链，以及各 crate 的分工：

```mermaid
sequenceDiagram
    participant UI as "UI 面板<br/>verilite-app"
    participant BH as "EditorHandle<br/>verilite-app"
    participant GE as "GraphEditor<br/>verilite-core"
    participant LM as "lower_to_flat<br/>verilite-core"
    participant SIM as "Simulator<br/>verilite-sim"
    participant PRIM as "evaluate/dff_next<br/>verilite-sim"

    UI->>BH: 用户拖入自定义节点
    BH->>GE: add_node / connect / set_params
    GE-->>BH: push(Command) + revision++
    UI->>BH: apply()
    BH->>LM: lower_to_flat(&project, root)
    LM-->>BH: FlatNetlist
    UI->>SIM: Simulator::new(netlist, SimConfig)
    SIM-->>UI: ok
    UI->>SIM: step_cycle()
    SIM->>PRIM: evaluate(kind, params, ins, width)
    PRIM-->>SIM: Outcome(Value|NotEvaluable|Undelivered)
    SIM-->>UI: StepOutcome
```

**图表来源**
- [bridge.rs:40-100](file://verilite-app/src/bridge.rs#L40-L100)
- [lower.rs:30-56](file://verilite-core/src/lower.rs#L30-L56)
- [prim.rs:340-410](file://verilite-sim/src/prim.rs#L340-L410)

## 节点类型扩展四步法

新增一个节点类型是本次文档中耦合面最广的改动。以下以「从 `Dff` 派生一个自定义边沿检测节点 `EdgeDetect`」为例，列出完整的四个步骤及每个步骤需要改动的函数签名位置。

### 第一步：定义 `NodeKind` 变体与参数形状

在 `verilite-core/src/graph.rs` 的 `NodeKind` 枚举中添加变体，并在 `PrimitiveParams` 中声明对应的参数结构。这两个枚举是所有扩展点的共同基础：一旦遗漏，`match` 分支就会漏掉该类型。

`NodeKind` 的定义集中在 [graph.rs:70-110](file://verilite-core/src/graph.rs#L70-L110)，其中 `Dff` 已经存在；`PrimitiveParams` 紧随其后，已包含 `Dff { edge, reset, enable, init, reset_value }` 等变体。新增节点时应参照 `Resize` / `Lut` 的做法——需要额外元数据的节点才定义专用 `PrimitiveParams` 子变体。

### 第二步：注册到 `GraphEditor` 的拖拽面板与连接规则

编辑期的注册位于 `verilite-core/src/editor.rs`。关键位置包括：

- `port_specs(graph, node_kind)` —— 决定该节点可用端口集合与默认宽度，[editor.rs:413-...](file://verilite-core/src/editor.rs#L413)。
- `Slot` 枚举及其匹配分支 —— 若节点引入新的控制槽位（如 `Clock`/`Reset`/`Enable`），需在此扩展。
- `update_node` / `set_params` —— 参数写入路径，影响撤销语义。
- 节点名生成默认值（通常走命名模块）。

此外，`Change` 枚举描述增量变更语义（[editor.rs:60-100](file://verilite-core/src/editor.rs#L60-L100)），新增节点类型的 `Change::ParamsSet { .. }` 会触发增量校验，见 `incremental_scope` 的匹配分支。

### 第三步：在 `lower_to_flat` 中映射为 `FlatNetlist` 节点

降级期不需要做特殊处理——`flat_node` 直接透传 `kind` 与 `params`（[lower.rs:289-312](file://verilite-core/src/lower.rs#L289-L312)），只要 `NodeKind` 和 `PrimitiveParams` 都已定义，`FlatNode` 便自动支持新节点。真正需要做的是**连接语义**：如果该节点有特殊的端口顺序或行为约定，需在 `lower.rs` 的相关逻辑中补充说明（目前所有节点一律按 `ports` 数组顺序对齐）。

### 第四步：在仿真侧（prim）增加求值逻辑

这是最容易遗漏的一步。在 `verilite-sim/src/prim.rs` 中，`evaluate` 函数是组合原语的总入口，其 `match kind` 分支决定了求值结果：

- 源节点与状态节点（`Input`/`Output`/`Const`/`Clock`/`Reset`/`Enable`/`Dff`）立即返回 `NotEvaluable`；
- `Bram`/`Submodule` 返回 `Undelivered`；
- 其余全部走 `Outcome::Value(value)`。

新增节点必须在 `evaluate` 的 `match` 中补充分支，否则返回值永远是 `Undelivered`，不会 panic 也不会报错，属于典型的「静默退化」。

`prim.rs` 中已有的辅助算子是复用重点：`align`、`bitwise`、`arithmetic`、`slide`、`multiply`、`xvec`、`map_bits`、`bit_at`、`has_unknown`。若新节点的求值只涉及位运算，可直接组合这些函数而非手写位循环。

### 扩展流程流程图

```mermaid
flowchart TD
    Start(["开始：新增自定义节点"]) --> K1["step 1：在 graph.rs<br/>NodeKind 与 PrimitiveParams 中添加变体"]
    K1 --> K2["step 2：在 editor.rs 注册<br/>port_specs / Slot / update_node / set_params"]
    K2 --> K3["step 3：lower_to_flat 自动透传<br/>确认 flat_node 不拦截该类型"]
    K3 --> K4["step 4：在 prim.rs 的 evaluate<br/>match NodeKind 补充求值分支"]
    K4 --> Check{"是否需要导出？"}
    Check -->|否| Test["补充单元测试"]
    Check -->|是| E1["在 emit.rs 的 emit/render 补充<br/>对应模块实例化代码"]
    E1 --> E2["在 emit.rs naming.rs<br/>确认 module_ports / emission_order 不排斥"]
    Test --> V1["在 validate.rs 补充规则<br/>并接入 check_all / check_incremental_all"]
    V1 --> V2["在 frontend import 回归<br/>确保 import/export 互逆"]
    V2 --> Bench["参考 b2_b3.rs<br/>补充 benchmark fixture"]
    Bench --> End(["完成"])
```

**图表来源**
- [graph.rs:70-160](file://verilite-core/src/graph.rs#L70-L160)
- [editor.rs:60-100](file://verilite-core/src/editor.rs#L60-L100)
- [lower.rs:289-312](file://verilite-core/src/lower.rs#L289-L312)
- [prim.rs:340-410](file://verilite-sim/src/prim.rs#L340-L410)

**本节来源**
- [graph.rs:70-160](file://verilite-core/src/graph.rs#L70-L160)
- [editor.rs:60-100](file://verilite-core/src/editor.rs#L60-L100)
- [lower.rs:289-312](file://verilite-core/src/lower.rs#L289-L312)
- [prim.rs:340-410](file://verilite-sim/src/prim.rs#L340-L410)

## 导出格式扩展

导出路径的扩展点集中在 `verilite-emit` crate。`emit()` 是该 crate 的唯一公开函数，它在入口阶段依次做三件事：

1. `collect_graphs` 收集根图及所有被间接引用的子图；
2. `reject_enable_boundaries` 拒绝 Enable 边界导出；
3. `validate_boundary_kinds` 推断并校验边界端口的 `PortKind`。

随后对每个图调用 `Emitter` 渲染，并追加 `used_stubs` 生成的 stub 模块（当前只有 `Bram`、`Dsp`，见 `StubKind` 枚举，[emit.rs:140-...](file://verilite-emit/src/emit.rs#L140)）。

### 命名规则复用

导出侧不应自行实现端口命名。命名规则统一收敛在两个位置：

- `verilite_core::naming` 暴露 `node_port_name`、`root_source_port_name`、`boundary_port_name`、`emission_order`、`is_legal_identifier`、`is_reserved`；
- `verilite_emit::naming::module_ports` 负责收集模块端口清单，并校验：非根图中出现 Clock/Reset/Enable 源节点时报错、边界端口必须有且仅有一个端口且方向正确、端口名不允许重复。

新增节点类型时，若它的端口需要通过 `node_port_name` 生成名称，请确认 `naming.rs` 中对应 `(kind, direction, index)` 的匹配分支已被覆盖；若不需要特殊命名，就使用默认模式 `{kind:?}.{role}`。

### 与前端导入互逆

`frontend::import()` 把 Verilog 文本还原为 `Project`，而 `emit()` 把 `Project` 写回 Verilog。二者构成一对互逆操作，round-trip 测试用 fixtures 保存于 `verilite-tests/fixtures/export_roundtrip/`（每个节点类一份 JSON），验收断言为「导出后再导入再导出应等价」。新增节点时，务必同步补充一份 `.json` fixture，否则 round-trip suite 会在下游失败而难以定位。

**本节来源**
- [emit.rs:27-42](file://verilite-emit/src/emit.rs#L27-L42)
- [emit.rs:140-160](file://verilite-emit/src/emit.rs#L140-L160)
- [naming.rs:1-151](file://verilite-emit/src/naming.rs#L1-L151)
- [naming.rs:1-120](file://verilite-core/src/naming.rs#L1-L120)

## UI 面板扩展

### `VeriliteApp` 聚合新面板

应用主状态在 `VeriliteApp` 结构体中聚合全部面板字段，见 [app.rs:120-170](file://verilite-app/src/app.rs#L120-L170)。新增面板的常规做法是：

1. 在 `ui/` 目录下新建模块（例如 `stages.rs`），遵循现有 `Canvas`、`Stimulus`、`Wave` 的轻量 stateful struct 风格；
2. 在 `VeriliteApp` 上增加字段；
3. 在 `VeriliteApp::new()` 中初始化默认值；
4. 在 `ui()` 方法中把面板加入面板树（`egui::Panel` + `tabs_like` 或顶部栏逻辑）。

### 通过 `bridge.rs` 访问内核

UI 层**不得直接依赖 `verilite_sim`**。这一约束由 `bridge.rs` 承担：它把内核错误类型重新导出为 `RebuildError`、`StepError`（见 [bridge.rs:1-30](file://verilite-app/src/bridge.rs#L1-L30)），并提供 `EditorHandle` 与 `SimHandle` 两个 handle。

`handle` 的核心语义可以概括为「持有所有权 + 允许临时借用可变上下文」：

- `EditorHandle` 持有 `Project`、`CommandHistory`、`revision`/`applied_revision` 双版本号、以及 `applied_snapshot` 快照。`apply()` 只做降级而不提交；`mark_applied()` 把快照与 `applied_revision` 追平；`discard()` 恢复快照并清空历史。这保证了「降级失败时旧网表状态不会被破坏」（[bridge.rs:60-100](file://verilite-app/src/bridge.rs#L60-L100)）。
- `SimHandle` 封装 `Simulator` 与帧预算/最大步数上限，并把 `step_event`、`step_delta`、`step_cycle`、`run_cycles`、`advance_run` 暴露给 UI。`run_cycles(n)` 在推进前先做准入校验（超过 `run_cycles_max` 直接返回 `StepError::RunCyclesLimitExceeded`，**不做钳制也不合并剩余步数**），这是避免 GUI 显示步数与实际不一致的关键设计。

### 命令派发方式

UI 面板并不直接构造 `GraphEditor` 的命令对象，而是通过 `EditorHandle::editor()` 获得一个 `GraphEditor<'_>` 引用，然后调用高层便捷 API（如 `set_input`、`set_clock`），由 `GraphEditor` 内部构造 `Box<dyn Command>` 并提交到 `CommandHistory`。这种「上层只提供高层语义、底层负责 undo/redo」的派发方式使得 UI 无需了解撤销细节。

```mermaid
classDiagram
    class VeriliteApp {
        +EditorHandle editor
        +Option~SimHandle~ sim
        +DiagnosticSink sink
        +Canvas canvas
        +Control control
        +Wave wave
        +Properties properties
        +Graphs graphs
        +Stimulus stimulus
        +Inspector inspector
        +Nav nav
    }

    class EditorHandle {
        -Project project
        -CommandHistory history
        -u64 revision
        -u64 applied_revision
        -Project applied_snapshot
        -Vec~Diagnostic~ diagnostics
        +editor() GraphEditor
        +apply() Result~FlatNetlist~
        +mark_applied()
        +discard()
        +open_project(project)
        +take_diagnostics() Vec~Diagnostic~
    }

    class SimHandle {
        -Simulator sim
        -u64 run_cycles_max
        -u32 frame_budget
        -Option~u64~ pending_remaining
        +new(...)
        +with_defaults(...)
        +step_event()
        +step_delta()
        +step_cycle()
        +run_cycles(n)
        +advance_run()
    }

    class GraphEditor {
        +add_node(...)
        +connect(...)
        +set_params(...)
        +undo()
        +redo()
    }

    VeriliteApp --> EditorHandle : "持有"
    VeriliteApp --> SimHandle : "可选持有"
    EditorHandle --> GraphEditor : "borrow_mut()"
```

**图表来源**
- [app.rs:120-200](file://verilite-app/src/app.rs#L120-L200)
- [bridge.rs:40-200](file://verilite-app/src/bridge.rs#L40-L200)

**本节来源**
- [app.rs:120-200](file://verilite-app/src/app.rs#L120-L200)
- [bridge.rs:1-200](file://verilite-app/src/bridge.rs#L1-L200)

## 校验规则扩展

`verilite-core/src/validate.rs` 集中管理编辑期不变量校验。`check_all(project)` 是对全图的广播入口，它会遍历 `project.graphs` 的每个 `GraphId` 调 `check_graph`，最后调用 `check_project`。`check(project)` 是其过滤包装——只要有任何 `Severity::Error` 的诊断就返回 `Err(Vec<Diagnostic>)`。

对于增量场景，`check_incremental_all(project, change)` 与 `check_incremental(project, change)` 根据 `Change` 的具体变体计算重算范围（`incremental_scope`），避免每次编辑都全量扫描全工程。

新增校验规则的通用写法是：编写一个返回 `Result<(), Diagnostic>` 的函数（命名惯例如 `check_root_boundary`、`check_submodule_port`），在其内部遇到违反情形时通过 `Diagnostic::error(DiagCode::ParamInvalid, msg)` 构造诊断。然后在 `check_graph` 或 `check_project` 的适当位置调用它。

需要注意的两个要点：

1. **不要用 `panic!`**：校验函数的契约是返回 `Diagnostic`，任何 panic 都会让 UI 诊断流崩溃。
2. **区分 Error 与 Warning**：只有 `Severity::Error` 才会让 `check()` 判定失败；纯提示信息请用 `Diagnostic::warning`，否则会阻断用户正常使用。

**本节来源**
- [validate.rs:1-120](file://verilite-core/src/validate.rs#L1-L120)

## 基准测试用例扩展

基准测试位于 `verilite-tests/benches/`，采用 criterion 框架。`b2_b3.rs` 是当前唯一的基准样例，其写法可以概括为三个要素：

1. **fixture 构造与加载分离**：项目从 `verilite_tests::benchmark::b2_project()` 构建，stimulus 从 `b2_stimulus()` 获取；静态二进制内容用 `include_str!("data/b2.json")` 内嵌，供 `Project::from_json` 解析。
2. **两次独立的 benchmark**：`B2 simulation/10000 cycles` 测量仿真吞吐量，`B3 project load` 测量 JSON 反序列化耗时。前者使用 `iter_batched(..., BatchSize::SmallInput)` 以保证 netlist/stimulus 的 clone 成本不计入单次迭代，后者使用 `iter`。
3. **黑盒屏障**：频繁调用处使用 `std::hint::black_box` 包裹，防止编译器优化掉读/写。

新增基准的推荐方式是新建 `benches/xxx.rs`，复制 `criterion_group!` 与 `criterion_main!` 宏骨架，然后按上述模式编写 `benchmark(c: &mut Criterion)` 函数。若基准会创建较大的 `Project`，建议把构造放入 `iter_batched` 的闭包中，让被测主体聚焦真实开销。

**本节来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)

## 依赖边界约束与反向引用排查

### 硬约束

```mermaid
graph LR
    Core["verilite-core"]
    Sim["verilite-sim"]
    Frontend["verilite-frontend"]
    Emit["verilite-emit"]
    App["verilite-app"]
    Tests["verilite-tests"]

    Core --> Sim
    Core --> Frontend
    Core --> Emit
    App --> Core
    App --> Sim
    App --> Emit
    Tests --> Core
    Tests --> Sim
    Tests --> Emit
```

由此得到两条不可违背的结论：

- **禁止 `core → app`**：`verilite-core` 不能引用任何 `verilite-app`、`eframe` 或 `egui` 符号。常见表现为「为了显示更友好的错误信息而在 core 里 println 调试输出」——正确做法是把错误消息留在 `core`，仅在 `app` 层选择如何渲染。
- **禁止 `sim/emit/frontend → app/tests`**：仿真器、导出器和前端都不应依赖应用层或测试层。测试代码只能通过 `crate::lib` 暴露的稳定 API 进入内核。

### 常见错误与解决方案

| 常见错误 | 现象 | 解决方案 |
| --- | --- | --- |
| 在 `prim.rs` 新增求值分支却忘记 `match` 覆盖 | 编译通过，但仿真结果恒为 `X` 或不推进 | 在所有 `match kind` 分支中添加新类型；必要时返回 `Undelivered` 并补单测 |
| 在 `evaluate` 中写了 `fallthrough` 式 `return` | 某一路径永远拿不到值 | 参照 `Resize { SignExtend }` 的处理显式 `return Outcome::Undelivered` |
| 在 `validate.rs` 新增规则但忘记接入 `check_all` | 编辑器能创建非法电路但不提示 | 在 `check_graph` 或 `check_project` 中加入调用 |
| 在 `editor.rs` 加了新 `Slot` 但没处理 `StimulusEntry::slot()` | 面板无法设置激励 | 补齐 `StimulusEntry::slot()` 的匹配分支 |
| 在 `Bridge` 之外直接使用 `Simulator` | 编译期报循环依赖或运行时资源泄漏 | 全部走 `SimHandle` 暴露的方法 |
| UI 面板中直接 new `Project` | 与 `EditorHandle.applied_snapshot` 语义冲突 | 通过 `EditorHandle::project()` 读取，通过 `editor()` 修改 |
| 导出新节点但未在 `used_stubs` 中登记 | 生成的 Verilog 缺少外部依赖模块 | 在 `used_stubs` 中收集新类型所需的 stub |

**本节来源**
- [prim.rs:340-410](file://verilite-sim/src/prim.rs#L340-L410)
- [validate.rs:1-60](file://verilite-core/src/validate.rs#L1-L60)
- [editor.rs:60-100](file://verilite-core/src/editor.rs#L60-L100)
- [emit.rs:140-160](file://verilite-emit/src/emit.rs#L140-L160)

## 新增一项自动化检查的完整接入模板

下面给出一套可直接照搬的接入步骤模板。以「在新增节点时自动检查端口位宽一致性」为例。

### 步骤 1：在 `validate.rs` 中编写检查函数

新建一个私有函数，签名形如 `fn check_xxx(project: &Project, graph: GraphId, node: &Node) -> Result<(), Diagnostic>`，内部通过 `Diagnostic::error(DiagCode::ParamInvalid, ...)` 上报错误。若该规则与具体节点强相关，也可以把它挂到 `check_graph` 的节点遍历分支下。

### 步骤 2：接入 `check_all` 的执行路径

在 `check_graph` 中调用你的检查函数。如果是跨图的全局规则（如「不能有悬空 wire」），则放在 `check_project` 里。注意不要重复收集 `Diagnostic`——`check_all` 已经做了去重汇总。

### 步骤 3：接入增量路径（可选但推荐）

如果该检查只受单一图变动影响，应在 `check_incremental_all` 的 `incremental_scope` 分支下保持正确的 `graphs` 集合与 `project_level` 标记。错误的 scope 会让某些编辑路径绕开检查，造成「全量检查通过但增量检查未覆盖」的隐患。

### 步骤 4：补充单测

在 `validate.rs` 的 `#[cfg(test)]` 模块中编写最小可复现的 `CircuitGraph`（可复用现有的 `Builder` 模式，参见 `lower.rs` 测试中的 builder），断言合法输入返回 `Ok(())`、非法输入返回带预期 `DiagCode` 的 `Diagnostic`。

### 步骤 5：回归测试

- 若规则涉及导出，把对应 fixture 加入 `verilite-tests/fixtures/export_roundtrip/` 并运行 roundtrip suite；
- 若在 `frontend::import` 中要支持该结构，确保 import → emit → import 的往返等价。

### 步骤 6：基准（如涉及性能敏感路径）

若检查需要在每帧高频执行（例如画布上的连线预览校验），请为其补充 criterion 基准，参考 `b2_b3.rs` 的 `iter_batched` 写法，确保 measured 区间不包含构造 fixture 的成本。

### 验收清单

- [ ] `cargo test` 通过，含新增单测
- [ ] `cargo test --all` 通过，含 roundtrip suite
- [ ] 增量路径已覆盖（`Check::ParamsSet` 等）
- [ ] 错误使用 `Diagnostic::error` 而非 `panic!`
- [ ] 若影响 UI 提示文案，已在 `app` 层适配渲染
- [ ] 若有基准需求，已补充 benchmark

**本节来源**
- [validate.rs:1-120](file://verilite-core/src/validate.rs#L1-L120)
- [editor.rs:60-100](file://verilite-core/src/editor.rs#L60-L100)
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)

## 故障排查指南

以下是扩展过程中最常遇到的几类问题及其定位路径。

### 「仿真完全不推进」

检查链路自上而下：`lower_to_flat` 是否成功产出 `FlatNetlist` → `Simulator::new` 是否报 `SimInitError` → `step_cycle` 返回的 `StepOutcome` 是否为空。最常见的原因是新节点在 `prim.rs` 的 `evaluate` 中漏了分支，导致返回 `NotEvaluable` 或被误当成源节点跳过。

### 「导出的 Verilog 缺少端口」

核对两件事：`emission_order` 是否在 `verilite_core::naming` 中正确排进了你的节点类型；`verilite_emit::naming::module_ports` 是否在收集 `ModulePort` 时跳过该类型。

### 「取消编辑后电路恢复异常」

问题通常在 `applied_snapshot` 的维护时机。记住 `mark_applied()` 才是把快照写回的地方，而 `apply()` 只是「预览」不提交。若在 `apply()` 之前改了 `applied_snapshot`，`discard()` 就会恢复到错误快照。

### 「增量校验绕开了我的规则」

检查 `incremental_scope` 的匹配分支是否正确判断了该 `Change` 变体。尤其是 `Change::ParamsSet { .. }`，它会把自身 `graph` 加入 `graphs`，但 `project_level = false`——这意味着跨图的全局规则不会被执行，除非你在分支里显式置 `true`。

### 「roundtrip 回归失败」

优先比对 `verilite-tests/fixtures/export_roundtrip/<NodeType>/<name>.json` 中期望产物与真实产出的差异；差异往往来自 `node_port_name` 或 `boundary_port_name` 的命名变更。

**本节来源**
- [bridge.rs:60-100](file://verilite-app/src/bridge.rs#L60-L100)
- [lower.rs:289-312](file://verilite-core/src/lower.rs#L289-L312)
- [validate.rs:60-120](file://verilite-core/src/validate.rs#L60-L120)
- [naming.rs:1-151](file://verilite-emit/src/naming.rs#L1-L151)

## 结论

Verilite 的扩展点高度分散在 `match kind` 的各个分支中，这是 Rust 枚举驱动设计的天然特性，也是本项目最主要的维护风险。本文给出的六类扩展路径（节点类型、导出、UI 面板、校验、基准、依赖边界）共享同一套约束：**`core ← {sim, frontend, emit} → app/tests` 的单向依赖必须守住，任何新增能力都必须同步补齐求值、导出、校验、roundtrip 四条分支**。

实践中最稳妥的工作方式是「先小步增量」：先在 `graph.rs` 加一个占位 `NodeKind` 与占位 `evaluate` 分支（返回 `Undelivered`），跑通编译与最小单测；再补齐求值逻辑、导出与校验；最后完善基准与回归 fixture。每一步都让编译器帮你发现缺失的分支，从而把「静默退化」的风险降到最低。