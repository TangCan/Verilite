# verilite-tests crate 总览与职责边界

<cite>
**本文引用的文件**
- [Cargo.toml](file://Cargo.toml)
- [verilite-tests/Cargo.toml](file://verilite-tests/Cargo.toml)
- [verilite-tests/src/lib.rs](file://verilite-tests/src/lib.rs)
- [verilite-tests/src/benchmark.rs](file://verilite-tests/src/benchmark.rs)
- [verilite-tests/src/fixture.rs](file://verilite-tests/src/fixture.rs)
- [verilite-tests/src/roundtrip.rs](file://verilite-tests/src/roundtrip.rs)
- [verilite-tests/benches/b2_b3.rs](file://verilite-tests/benches/b2_b3.rs)
- [verilite-tests/examples/runtime_bench.rs](file://verilite-tests/examples/runtime_bench.rs)
- [verilite-tests/tests/t3_17_roundtrip.rs](file://verilite-tests/tests/t3_17_roundtrip.rs)
- [verilite-tests/tests/t3_20_roundtrip_suite.rs](file://verilite-tests/tests/t3_20_roundtrip_suite.rs)
- [verilite-tests/fixtures/export_roundtrip/Input/pass_through.json](file://verilite-tests/fixtures/export_roundtrip/Input/pass_through.json)
- [verilite-tests/fixtures/export_roundtrip/Output/pass_through.json](file://verilite-tests/fixtures/export_roundtrip/Output/pass_through.json)
</cite>

## 目录

1. [引言：这个 crate 解决什么问题](#引言这个-crate-解决什么问题)
2. [项目结构](#项目结构)
3. [核心公开接口](#核心公开接口)
4. [架构概览](#架构概览)
5. [组件详解](#组件详解)
6. [消费方与调用关系](#消费方与调用关系)
7. [本地构建与基准命令](#本地构建与基准命令)
8. [证据产物对应关系](#证据产物对应关系)
9. [性能与正确性特征](#性能与正确性特征)
10. [常见问题排查](#常见问题排查)
11. [结论](#结论)

## 引言：这个 crate 解决什么问题

`verilite-tests` 是一个 `publish = false` 的测试专用 crate，不参与发布包，也不应被外部第三方依赖。它的核心职责是把 Verilite 不同组件之间的“黄金事实”集中管理起来，包括：

- **Golden fixture**：以 JSON 保存电路图、输入输出、波形等确定性结果，使后续回归能够比较字节级或结构级差异。
- **波形回归**：把模拟器的行为输出与 golden 文本对照，避免时序、事件或信号变化被无声引入。
- **互逆等价性验证**：将项目导出为 Verilog，再重新导入，断言结构等价、诊断不升级为错误，从而保护前端解析器、发射器与 core 数据结构之间的一致性。
- **Criterion 基准**：提供可重复的 B1、B2、B3 项目构造函数，以及固定规模仿真循环。
- **fuzz 驱动**：通过二进制入口提供模糊测试运行环境。
- **内部测试公共模块**：向 `verilite-app` 暴露用于 UI 性能采样、GUI 帧测量等的测试基础设施。

对初学者来说，可以把这个 crate 理解为 Verilite 的“标准答案仓库”与“统一度量工具库”；对高级开发者来说，它的关键价值在于 `benchmark`、`fixture`、`roundtrip` 三条清晰边界，以及 `harness = false` 自定义 Criterion harness 所带来的可观测基线。

**本节无具体源码分析，因此不提供来源。**

## 项目结构

crate 采用“src 暴露公共测试 API，tests 存放用例，fixtures 保存 golden 数据，benches 放置自定义基准，examples 支持运行时性能示例”的分层组织方式：

```mermaid
graph TB
    Workspace["Verilite workspace<br/>workspace members"] --> Core["verilite-core"]
    Workspace --> Frontend["verilite-frontend"]
    Workspace --> Emit["verilite-emit"]
    Workspace --> Sim["verilite-sim"]
    Workspace --> App["verilite-app"]
    Workspace --> Tests["verilite-tests"]

    Tests --> BenchmarkMod["src/benchmark.rs<br/>基准工程常量与构造"]
    Tests --> FixtureMod["src/fixture.rs<br/>FixtureBuilder、fixture_path、structural_fixtures"]
    Tests --> RoundtripMod["src/roundtrip.rs<br/>export_and_import、assert_round_trip"]
    Tests --> TestsDir["tests/<br/>golden、roundtrip、acceptance 用例"]
    Tests --> Benches["benches/<br/>b2_b3.rs"]
    Tests --> Examples["examples/<br/>runtime_bench.rs"]
    Tests --> Fixtures["fixtures/<br/>export_roundtrip、verilog、waveform"]

    BenchmarkMod --> Core
    FixtureMod --> Core
    RoundtripMod --> Core
    RoundtripMod --> Frontend
    RoundtripMod --> Emit
    Benches --> Core
    Benches --> Sim
    Benches --> BenchmarkMod
    TestsDir --> FixtureMod
    TestsDir --> RoundtripMod
    Examples --> App
    Examples --> Core
    Examples --> BenchmarkMod
```

**图表来源**
- [Cargo.toml:1-10](file://Cargo.toml#L1-L10)
- [verilite-tests/Cargo.toml:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [verilite-tests/src/lib.rs:1-5](file://verilite-tests/src/lib.rs#L1-L5)
- [verilite-tests/src/benchmark.rs:1-20](file://verilite-tests/src/benchmark.rs#L1-L20)
- [verilite-tests/src/fixture.rs:1-20](file://verilite-tests/src/fixture.rs#L1-L20)
- [verilite-tests/src/roundtrip.rs:1-20](file://verilite-tests/src/roundtrip.rs#L1-L20)
- [verilite-tests/benches/b2_b3.rs:1-20](file://verilite-tests/benches/b2_b3.rs#L1-L20)
- [verilite-tests/examples/runtime_bench.rs:1-20](file://verilite-tests/examples/runtime_bench.rs#L1-L20)

`Cargo.toml` 中 `publish = false` 是这条边界的第一条约束：即使 `verilite-app`、`verilite-core`、`verilite-sim`、`verilite-frontend`、`verilite-emit` 处于同一工作区，其他 crate 也没有理由引用 `verilite-tests`。真正的反向依赖只应来自工作区内的测试、基准和示例。

**章节来源**
- [Cargo.toml:1-10](file://Cargo.toml#L1-L10)
- [Cargo.toml:22-28](file://Cargo.toml#L22-L28)
- [verilite-tests/Cargo.toml:1-23](file://verilite-tests/Cargo.toml#L1-L23)

## 核心公开接口

该 crate 仅对外导出三个测试辅助模块：

| 公开模块 | 主要职责 | 主要消费者 |
|---|---|---|
| `verilite_tests::benchmark` | 基准工程尺寸常量、`BenchmarkCounts`、`b2_project()`、`b2_stimulus()`、`B2_CYCLES` 等 | benches/runtime_bench、benches/b2_b3.rs |
| `verilite_tests::fixture` | `FixtureBuilder`、`pass_through_project()`、`fixture_path()`、`write_fixture()`、`structural_fixtures()`、`lut_fixtures()` | 所有 `tests/`、`t3_17_roundtrip`、`t3_20_roundtrip_suite`、roundtrip 辅助逻辑 |
| `verilite_tests::roundtrip` | `load_fixture()`、`assert_output_copy()`、`assert_round_trip()`、`assert_projects_equivalent()`、`projects_equivalent()`、`graphs_equivalent()`、`export_and_import()` | `t3_17_roundtrip.rs`、`t3_20_roundtrip_suite.rs` 及同主题测试 |

`lib.rs` 本身不做业务逻辑，只是显式列出三条 public 边界。这种设计让使用者从 `verilite_tests::benchmark`、`verilite_tests::fixture`、`verilite_tests::roundtrip` 三个命名空间就能分辨用途，而不必猜测哪些实现可以复用。

**章节来源**
- [verilite-tests/src/lib.rs:1-5](file://verilite-tests/src/lib.rs#L1-L5)
- [verilite-tests/src/benchmark.rs:1-20](file://verilite-tests/src/benchmark.rs#L1-L20)
- [verilite-tests/src/fixture.rs:220-245](file://verilite-tests/src/fixture.rs#L220-L245)
- [verilite-tests/src/roundtrip.rs:20-90](file://verilite-tests/src/roundtrip.rs#L20-L90)

## 架构概览

下图展示了 `verilite-tests` 在工作区中的位置以及各依赖方向。注意：只有 `benchmark`、`fixture`、`roundtrip` 三者向上暴露；其余内容属于 crate 内部组织。

```mermaid
graph TB
    subgraph "对外公开"
        LibRs["verilite-tests/src/lib.rs<br/>pub benchmark / fixture / roundtrip"]
    end

    subgraph "测试辅助层"
        Benchmark["src/benchmark.rs<br/>B2_CYCLES<br/>b2_project<br/>b2_stimulus<br/>BenchmarkCounts"]
        Fixture["src/fixture.rs<br/>FixtureBuilder<br/>fixture_path<br/>structural_fixtures"]
        Roundtrip["src/roundtrip.rs<br/>export_and_import<br/>assert_round_trip<br/>projects_equivalent"]
    end

    subgraph "被测基础 crate"
        Core["verilite-core"]
        Frontend["verilite-frontend"]
        Emit["verilite-emit"]
        Sim["verilite-sim"]
        App["verilite-app"]
    end

    LibRs --> Benchmark
    LibRs --> Fixture
    LibRs --> Roundtrip

    Benchmark --> Fixture
    Benchmark --> Core
    Roundtrip --> Fixture
    Roundtrip --> Emit
    Roundtrip --> Frontend
    Roundtrip --> Core
    Sim --> Core
    App --> Core
```

**图表来源**
- [verilite-tests/src/lib.rs:1-5](file://verilite-tests/src/lib.rs#L1-L5)
- [verilite-tests/src/benchmark.rs:1-20](file://verilite-tests/src/benchmark.rs#L1-L20)
- [verilite-tests/src/fixture.rs:1-20](file://verilite-tests/src/fixture.rs#L1-L20)
- [verilite-tests/src/roundtrip.rs:1-20](file://verilite-tests/src/roundtrip.rs#L1-L20)

## 组件详解

### `benchmark` 模块

`benchmark.rs` 提供的是基准工程中可复用的描述能力，而不是直接输出报告。它在模块级别声明了关键规模常量，例如：

- `B1_NODES`、`B1_WIRES`、`B1_FRAMES_PER_PHASE`：描述 B1 规模的节点、连线与每阶段帧数预算。
- `B2_LUTS`、`B2_DFFS`、`B2_OPS`、`B2_INPUTS`、`B2_CYCLES`：描述 B2 项目的 LUT、DFF、运算节点、输入和固定仿真周期数。
- `BENCHMARK_COUNTS` 相关字段：记录 LUT、DFF、P0 运算、Input、Output、Const、Submodule、Clock、Node、Wire 等数量。

`BenchmarkCounts::of(&Project)` 会遍历根图的节点并按 `NodeKind` 分类计数，这为基准提供了比“网络列表大小”更贴近语义的指标：它知道 DFF 和 LUT 的数量，也区分了加法类运算与其他非目标节点。

在 `fixture` 之上，`benchmark` 用 `FixtureBuilder` 组装节点、端口、连接、子模块和常量源，再通过 `b2_project()` 生成一个可被 Criterion 重复执行的项目构造器。这样，同一个项目在每次迭代前都能以相同语义重建，避免随机噪声掩盖真实差异。

**章节来源**
- [verilite-tests/src/benchmark.rs:1-20](file://verilite-tests/src/benchmark.rs#L1-L20)
- [verilite-tests/src/benchmark.rs:20-105](file://verilite-tests/src/benchmark.rs#L20-L105)

### `fixture` 模块

`fixture.rs` 同时承担两类角色：

1. **程序化 fixture 构造器**：`FixtureBuilder` 封装了 `Project`、`CircuitGraph`、`Node`、`Port`、`Wire` 的创建流程，并提供 `boundary`、`node_with_widths`、`connect_ports`、`connect`、`out_port`、`input_port`、`build` 等稳定方法。这意味着测试不必手写图 id、下一个 node id、下一个 port id，而是以“添加输入输出 → 添加节点 → 连接端口”的自然顺序构建电路。

2. **golden fixture 磁盘契约**：`fixture_path(kind, name)` 基于 `CARGO_MANIFEST_DIR` 指向 `fixtures/export_roundtrip/<kind>/<name>.json`，保证路径与工作区布局绑定而不是绝对路径；`write_fixture` 负责创建目录并写入序列化后的 `Project`；`structural_fixtures` 与 `lut_fixtures` 则声明结构性 fixture 清单，供 `t3_20_roundtrip_suite` 做数量与集合一致性校验。

由于 `test` 与 `bench` 编译时均可访问 `fixture`，golden 文件既能作为“期望输出”，也能作为“已知合法输入”。例如 `Input/pass_through.json` 和 `Output/pass_through.json` 是字节级一致的对端，`t3_20_roundtrip_suite` 会通过读取这两个路径来确认 fixture 清单没有遗漏。

**章节来源**
- [verilite-tests/src/fixture.rs:1-20](file://verilite-tests/src/fixture.rs#L1-L20)
- [verilite-tests/src/fixture.rs:20-190](file://verilite-tests/src/fixture.rs#L20-L190)
- [verilite-tests/src/fixture.rs:190-245](file://verilite-tests/src/fixture.rs#L190-L245)
- [verilite-tests/fixtures/export_roundtrip/Input/pass_through.json:1-40](file://verilite-tests/fixtures/export_roundtrip/Input/pass_through.json#L1-L40)
- [verilite-tests/fixtures/export_roundtrip/Output/pass_through.json:1-40](file://verilite-tests/fixtures/export_roundtrip/Output/pass_through.json#L1-L40)

### `roundtrip` 模块

`roundtrip.rs` 定义了“导出后再导入是否保持含义不变”的判定层，其关键语义是：

| 函数 | 语义 | 关键断言 |
|---|---|---|
| `load_fixture(kind, name)` | 读取 golden fixture 并反序列化为 `Project` | 失败时应附带明确路径与解析错误信息 |
| `assert_output_copy(input_kind, output_kind, name)` | 比较输入与输出 fixture 字节一致性 | 两个 `.json` 必须逐字节相等 |
| `assert_project_json_stable(project)` | save → load → save 后仍完全相等 | 防止 JSON 序列化产生稳定性漂移 |
| `export_and_import(project)` | emit → 写临时 .v → import → 清理 → 断言无错误诊断 | 失败信息需包含 import 原始错误 |
| `assert_round_trip(project)` | export and import + 结构等价 | 成功返回 `LoadedProject` |
| `projects_equivalent(left, right)` | 先检查可达图数量，再递归按图名匹配 | 避免空指针和索引错位提前误判 |
| `graphs_equivalent(...)` | 栈上比较左右图结构 | 需要记录已对比图对以防环 |
| `GraphComparison::run()` | 先比对名称，再用栈去重判断是否已有子图 | 避免无限递归 |
| `GraphComparison::compare()` | 比较节点、端口、wire 数量，并为每个左节点收集候选右节点 | 若候选为空则立即失败 |
| `GraphComparison::match_nodes(...)` | 增量建立 node 映射后校验 wire | 最终必须完成完整双射 |

这套设计的价值在于：**Round trip 不只看导入成功，还要求项目结构等价**。即使两个电路最终仿真结果看似接近，只要节点类型、端口宽度或 wire 拓扑存在差异，`projects_equivalent` 也应拒绝通过。这对前端 parser/AST、core netlist/emitter 三方对齐非常重要。

`reachable_graphs` 先做一次可达遍历，并把图中 `Submodule` 引用展开为待对比图，最后排序以保证结果稳定。这对测试的可重现性很关键：如果遍历顺序不稳定，那么集合长度或字典顺序可能随构建变化而波动。

```mermaid
flowchart TD
    Start["开始 assert_round_trip"] --> Load["从 fixture 加载 Project"]
    Load --> Export["发射为 Verilog 文本"]
    Export --> RepeatCheck{"重复发射结果相同?"}
    RepeatCheck -->|"否"| FailRepeat["断言失败"]
    RepeatCheck -->|"是"| TempFile["写入临时 .v 文件"]
    TempFile --> Import["import 恢复 LoadedProject"]
    Import --> Cleanup["删除临时文件"]
    Cleanup --> Diagnostics{"是否存在 Error 诊断"}
    Diagnostics -->|"是"| FailDiag["导入失败"]
    Diagnostics -->|"否"| Equivalent["执行 projects_equivalent"]
    Equivalent --> Success["获得结构等价 LoadedProject"]
```

**图表来源**
- [verilite-tests/src/roundtrip.rs:30-90](file://verilite-tests/src/roundtrip.rs#L30-L90)

**章节来源**
- [verilite-tests/src/roundtrip.rs:1-20](file://verilite-tests/src/roundtrip.rs#L1-L20)
- [verilite-tests/src/roundtrip.rs:20-160](file://verilite-tests/src/roundtrip.rs#L20-L160)
- [verilite-tests/src/roundtrip.rs:160-230](file://verilite-tests/src/roundtrip.rs#L160-L230)

### 自定义 Criterion harness：`harness = false` 的意义

`[[bench]] harness = false` 表示 Cargo 不会自动注入默认的 Criterion harness。也就是说，`benches/b2_b3.rs` 必须自行定义 `criterion_group!` 与 `criterion_main!`，并手动调用 Criterion 接口注册 benchmark。

这样做带来几个实际收益：

1. **单一入口可读性更强**。`b2_b3.rs` 顶部能直接说明本基准的目标，而不是让读者在 Cargo 表与自动生成代码之间跳转。
2. **可以在 bench 内共享一次 `lower_to_flat` 或 `StimulusVector` 预处理状态**。例如 `benchmark` 函数先把 `project` 降平、再克隆进 `BatchSize::SmallInput` 闭包，避免每次迭代重复解析 golden JSON 或重构工程。
3. **便于未来扩展为多个 criterion group**。当前文件使用 `criterion_group!(benches, benchmark)`，将来可继续加入图形渲染、UI 初始化或其他独立分组。
4. **适合把基准拆解成“工程构造”“仿真步数”“项目加载”三类场景**。`b2_b3.rs` 已经分别注册 `"B2 simulation/10000 cycles"` 与 `"B3 project load"`，前者走 `Simulator::step_cycle`，后者直接解析 `b2.json`。

```mermaid
sequenceDiagram
    participant User as "本地终端"
    participant Cargo as "Cargo bench runner"
    participant Bench as "benches/b2_b3.rs"
    participant Crate as "verilite_tests::benchmark"
    participant Core as "verilite-core"
    participant Sim as "verilite-sim"

    User->>Cargo: cargo bench -p verilite-tests --bench b2_b3
    Cargo->>Bench: 执行自定义 harness main
    Bench->>Crate: b2_project()
    Crate-->>Bench: Project
    Bench->>Core: lower_to_flat(project, root)
    Core-->>Bench: FlatNetlist
    Bench->>Crate: b2_stimulus()
    Crate-->>Bench: StimulusVector
    Bench->>Sim: Simulator::new(netlist, SimConfig)
    Sim-->>Bench: Simulator
    loop B2_CYCLES
        Bench->>Sim: step_cycle()
        Bench->>Sim: drain_events()
    end
    Bench-->>User: Criterion 统计报告
```

**图表来源**
- [verilite-tests/Cargo.toml:18-23](file://verilite-tests/Cargo.toml#L18-L23)
- [verilite-tests/benches/b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [verilite-tests/src/benchmark.rs:1-20](file://verilite-tests/src/benchmark.rs#L1-L20)

**章节来源**
- [verilite-tests/Cargo.toml:18-23](file://verilite-tests/Cargo.toml#L18-L23)
- [verilite-tests/benches/b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)

## 消费方与调用关系

### `benchmark` 的消费点

| 消费者 | 如何使用 |
|---|---|
| `benches/b2_b3.rs` | 导入 `b2_project`、`b2_stimulus`、`B2_CYCLES`，并在 criterion benchmark 中构造仿真环境 |
| `examples/runtime_bench.rs` | 使用 `b2_stimulus`、`B1_FRAMES_PER_PHASE`、`B2_CYCLES` 作为 GUI 与内存采样的输入规模参数 |

`examples/runtime_bench.rs` 虽然不在 crates.io 发布范围内，但它使用 `verilite_app` 的 `EditorHandle`、`SimHandle`、`FrameMeter` 和 `RssSampler`，配合 `black_box` 抑制编译器优化，把真实 UI 与模拟器的交互压进可报告的 JSON 产出。这与 `benches/b2_b3.rs` 的区别是：前者是“运行时 proxy 基准”，后者是“纯 Rust 仿真与项目加载基准”。

**章节来源**
- [verilite-tests/benches/b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [verilite-tests/examples/runtime_bench.rs:1-20](file://verilite-tests/examples/runtime_bench.rs#L1-L20)
- [verilite-tests/examples/runtime_bench.rs:20-90](file://verilite-tests/examples/runtime_bench.rs#L20-L90)

### `fixture` 的消费点

- `tests/` 下几乎所有与 golden 相关的测试都使用 `FixtureBuilder` 或 `pass_through_project` 构建确定性的 `Project`。
- `t3_17_roundtrip.rs` 调用 `pass_through_project()`，并用 `assert_round_trip`、`assert_projects_equivalent`、`assert_project_json_stable` 进行多层次的 fixture 正确性验证。
- `t3_20_roundtrip_suite.rs` 通过 `fixture::fixture_path`、`structural_fixtures`、`lut_fixtures` 建立 fixture 清单，核对 disk fixture 数量、source 种类数量和 Output 一致性。

`fixture.rs` 中的 `fixture_path` 依赖 `CARGO_MANIFEST_DIR`，这一点值得特别注意：若用户从工作区之外的路径运行 `cargo test`，不应假设 fixture 路径仍是相对当前目录的文件。Workspace 内通过 `cargo test -p verilite-tests` 执行时，Cargo 会正确设置环境变量。

**章节来源**
- [verilite-tests/tests/t3_17_roundtrip.rs:1-40](file://verilite-tests/tests/t3_17_roundtrip.rs#L1-L40)
- [verilite-tests/tests/t3_20_roundtrip_suite.rs:1-40](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L1-L40)
- [verilite-tests/src/fixture.rs:190-245](file://verilite-tests/src/fixture.rs#L190-L245)

### `roundtrip` 的消费点

`roundtrip` 由 round trip 主题测试直接消费。`t3_17_roundtrip.rs` 覆盖：

- 确定性构造：同一段 `pass_through_project()` 序列化为 JSON 应稳定。
- Input 与 Output fixture 字节一致。
- `Input/pass_through.json` 经过 round trip 后节点数与 wire 数保持不变。
- save/load/save 后 JSON 字节稳定。
- 图等价忽略 ID、名称、布局偏移，但拒绝端口宽度、参数、wire 宽度变化。
- 子模块名称改变会使等价判断失败。

`assert_projects_equivalent` 与 `projects_equivalent` 分层分离，使得调用方可以在测试中只断言“完全等价”，也可以在下层使用 `projects_equivalent` 打印更精确的差异。

**章节来源**
- [verilite-tests/tests/t3_17_roundtrip.rs:1-191](file://verilite-tests/tests/t3_17_roundtrip.rs#L1-L191)

### 三条公开导出的统一调用关系

```mermaid
graph LR
    ConsumerA["benches/runtime_bench.rs"] --> BM["verilite_tests::benchmark"]
    ConsumerB["benches/b2_b3.rs"] --> BM
    ConsumerC["tests/*golden*"] --> FX["verilite_tests::fixture"]
    ConsumerD["tests/t3_17_roundtrip.rs"] --> FX
    ConsumerE["tests/t3_17_roundtrip.rs"] --> RT["verilite_tests::roundtrip"]
    ConsumerF["tests/t3_20_roundtrip_suite.rs"] --> FX
    ConsumerG["tests/t3_20_roundtrip_suite.rs"] --> RT
    FX --> Core["verilite-core Project"]
    RT --> Core
    RT --> FE["verilite-frontend import"]
    RT --> EM["verilite-emit emit"]
```

**图表来源**
- [verilite-tests/src/lib.rs:1-5](file://verilite-tests/src/lib.rs#L1-L5)
- [verilite-tests/src/fixture.rs:190-245](file://verilite-tests/src/fixture.rs#L190-L245)
- [verilite-tests/src/roundtrip.rs:1-20](file://verilite-tests/src/roundtrip.rs#L1-L20)
- [verilite-tests/benches/b2_b3.rs:1-20](file://verilite-tests/benches/b2_b3.rs#L1-L20)
- [verilite-tests/examples/runtime_bench.rs:1-20](file://verilite-tests/examples/runtime_bench.rs#L1-L20)

## 本地构建与基准命令

以下为典型工作流。所有命令均以仓库根目录为基础目录。

| 任务 | 命令 | 说明 |
|---|---|---|
| 运行该 crate 的全部 test 目标 | `cargo test -p verilite-tests` | 包含 `tests/` 中单元测试、golden 检查与 round trip |
| 单独运行 round trip 主用例 | `cargo test -p verilite-tests --test t3_17_roundtrip` | 快速验证 fixture 构造、JSON 稳定性与结构等价 |
| 运行自定义 Criterion 基准 | `cargo bench -p verilite-tests --bench b2_b3` | 触发 `b2_b3.rs` 中 `B2 simulation/10000 cycles` 与 `B3 project load` |
| 查看 Criterion HTML 报告 | `target/criterion/<bench>/report/index.html` | `<bench>` 应为 Cargo 基准名，例如 `b2 simulation_10000 cycles` 或 `b3 project load` |
| 运行运行时基准示例 | `cargo run -p verilite-tests --example runtime_bench` | 依赖 `egui` 与 `verilite-app`，主要用于 headless proxy 指标收集 |

需要注意两点：

1. `benchmark` 与 `fixture` 只在 `dependencies` 中保留 `serde_json` 以及四个核心 crate；基准运行时依赖的 `criterion` 和 `egui` 位于 `dev-dependencies`。
2. `harness = false` 的情况下，`cargo bench -p verilite-tests` 必须显式指定 `--bench b2_b3`，否则 Cargo 找不到默认 harness。若将来新增 `[[bench]]`，也应遵循同样约定。

`target/criterion/<bench>/report/index.html` 是 Criterion 生成的 HTML 聚合页面，其中 `<bench>/base/estimates.json`、`<bench>/change/estimates.json`、`<bench>/new/estimates.json` 以及 `tukey.json`、`sample.json`、`benchmark.json` 共同构成统计摘要。提交证据到 `evidence/reference/.../criterion/` 时，应保持与这些文件名一致的产物结构，以便 CI 证据校验脚本能够定位基线与增量。

**章节来源**
- [verilite-tests/Cargo.toml:11-23](file://verilite-tests/Cargo.toml#L11-L23)
- [verilite-tests/benches/b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)

## 证据产物对应关系

`verilite-tests` 的基准与测试会生成两类证据：开发期本地 `target/criterion/...`，以及长期存档进仓库的 `evidence/` 目录。

```mermaid
graph TB
    subgraph "本地构建产物"
        Target["target/criterion/<bench>/report/index.html"]
        TargetBase["base/estimates.json / tukey.json / sample.json"]
        TargetNew["new/estimates.json"]
        TargetChange["change/estimates.json"]
    end

    subgraph "仓库证据"
        EvidenceRef["evidence/reference/<commit>/criterion/"]
        EvidenceCi["evidence/ci/<ci-run>/"]
    end

    subgraph "verilite-tests 基准"
        B2B3["benches/b2_b3.rs"]
        RuntimeBench["examples/runtime_bench.rs"]
    end

    B2B3 --> Target
    RuntimeBench --> Target
    Target --> EvidenceRef
    B2B3 --> EvidenceRef
    RuntimeBench --> EvidenceCi
```

| 证据位置 | 对应 crate 组件 | 用途 |
|---|---|---|
| `target/criterion/b2 simulation_10000 cycles/report/index.html` | `benches/b2_b3.rs` | 本地调试 B2 仿真吞吐与波动 |
| `target/criterion/b3 project load/report/index.html` | `benches/b2_b3.rs` | 观察 `Project::from_json(b2.json)` 耗时 |
| `evidence/reference/<commit>/criterion/<bench>/report/index.html` | `benches/b2_b3.rs` | 基准报告参考快照 |
| `evidence/reference/<commit>/criterion/<bench>/base/estimates.json` | Criterion 基线 | 基线估计，供 change 比较 |
| `evidence/reference/<commit>/criterion/<bench>/new/estimates.json` | Criterion 新运行 | 新运行估计值 |
| `evidence/reference/<commit>/criterion/<bench>/change/estimates.json` | Criterion 对比 | 与基线变化的统计估计 |
| `evidence/ci/<ci-id>/` | 自动化证据 | CI 运行产生的可审计产物，便于追溯某次 CI 而非仅某个 commit |

两者的关系可以概括为：

- `target/criterion/...` 是开发者本机产物，体积大且频繁变化，通常不应直接检入版本库。
- `evidence/reference/` 是选定 commit 下的长期基准参考；`evidence/ci/` 是 CI 运行编号与产物集合。
- `check_reference_evidence.py` 等工具通过 SHA256SUMS 与 manifest 验证这些文件的完整性，因此一旦基准 JSON 发生变化，应当同步更新证据集。

**章节来源**
- [verilite-tests/benches/b2_b3.rs:25-41](file://verilite-tests/benches/b2_b3.rs#L25-L41)
- [verilite-tests/Cargo.toml:18-23](file://verilite-tests/Cargo.toml#L18-L23)

## 性能与正确性特征

可以从两个维度理解本 crate 的设计取舍。

### 正确性优先的特征

- **JSON 双重身份**：`fixture.rs` 既写入 golden fixture，又通过 `Project::to_json()` / `from_json()` 提供反序列化能力。`roundtrip.rs` 再用 `assert_project_json_stable` 保证序列化不漂移。
- **结构等价深于语法等价**：`GraphComparison` 不仅检查节点数量，还会建立候选映射、最终校验 wire 两端是否与映射保持一致。这可以避免“节点集合相同但互联错误”的假阳性。
- **子模块递归保护**：`reachable_graphs` 先把子图展开为稳定顺序，`GraphComparison::run` 用栈记录已对比 `(left, right)` 对，防止含环引用导致无限递归。
- **导入诊断强制降级**：`export_and_import` 要求 `diagnostics` 中没有 `Severity::Error`，避免“导入成功但包含错误”的静默退化。

### 性能优先的特征

- **`black_box` 抑制优化**：`b2_b3.rs` 与 `runtime_bench.rs` 都用 `std::hint::black_box` 包裹 CPU 密集调用，防止编译器消除循环或合并计算。
- **`BatchSize::SmallInput`**：把 `(netlist, stimulus)` 作为批次输入传入，避免 Criterion 因输入过大而产生额外开销。
- **`B2_CYCLES` 固定仿真步数**：仿真次数是常量，使 `B2 simulation/10000 cycles` 在不同机器间仍有可比性。
- **一次性构造工程**：`benchmark` 函数先建好 `FlatNetlist` 与 `StimulusVector`，再把副本交给闭包；真正的高频工作是 `sim.step_cycle()` 和 `sim.drain_events()`。

**本节综合了多个模块的实现特征，不再重复列出单行来源。**

## 常见问题排查

| 现象 | 可能原因 | 处理建议 |
|---|---|---|
| `cargo test -p verilite-tests` 报 fixture 文件找不到 | `CARGO_MANIFEST_DIR` 未被正确设置，或工作区外调用了命令 | 始终在项目根目录下执行 cargo 命令 |
| JSON stable 测试失败 | `Project` 序列化顺序、layout 顺序或字段写入顺序发生变动 | 检查 serde 推导顺序和 `rebuild_name_index` 等索引重建逻辑 |
| round trip 报结构不等价 | 节点名、端口宽度、wire 宽度、子模块图名发生变化 | 优先使用 `projects_equivalent` 的细分路径查找变更点 |
| Criterion 无法找到基准 | 未使用 `harness = false` 时 Cargo 仍会报错 | 确认 `[[bench]]` 中的 `harness = false` 与 `criterion_main!` 配对 |
| `cargo bench` 报告 HTML 不存在 | 基准尚未成功运行，或路径拼写错误 | 先执行 `cargo bench -p verilite-tests --bench b2_b3`，再打开 `target/criterion` 下对应 benchmark 名 |
| 基准结果波动较大 | 机器负载、CPU 频率或基准组数不足 | 建议在安静环境中运行，并增加统计轮数 |
| `t3_20_roundtrip_suite` 报 fixture 清单不一致 | `structural_fixtures` 或 `lut_fixtures` 变更后未同步磁盘 fixture | 重新生成并核对 `Output/pass_through.json` 与磁盘文件集合 |

**章节来源**
- [verilite-tests/src/fixture.rs:190-245](file://verilite-tests/src/fixture.rs#L190-L245)
- [verilite-tests/src/roundtrip.rs:30-120](file://verilite-tests/src/roundtrip.rs#L30-L120)
- [verilite-tests/tests/t3_20_roundtrip_suite.rs:1-80](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L1-L80)
- [verilite-tests/Cargo.toml:18-23](file://verilite-tests/Cargo.toml#L18-L23)

## 结论

`verilite-tests` 不是一个普通的库，而是一个面向 Verilite 自身质量的测试基础设施 crate。它的边界可以用一句话总结：**用 `pub = false` 阻止外部扩散，用 `benchmark`、`fixture`、`roundtrip` 三条 public 通道支撑测试、基准与 golden 回归，用 `harness = false` 保持 Criterion 入口的透明可控。**

对于初学者，最重要的是记住三件事：

1. Golden fixture 是“标准答案”，不能随意改动，改前先确认是否影响结构等价判定。
2. 所有与 golden、波形、round trip 相关的测试都应通过 `fixture` 与 `roundtrip` 辅助函数参与，而不是各自拼接路径。
3. 基准不是普通测试，需要用 `cargo bench -p verilite-tests --bench b2_b3` 并查看 `target/criterion/<bench>/report/index.html`。

对于高级开发者，最值得留意的实现细节是：

- `fixture_path` 依赖 `CARGO_MANIFEST_DIR`，因此应在工作区环境下运行相关命令。
- `roundtrip.rs` 的结构等价算法同时承担“正确性门”与“回归敏感门”的职责：任何 node/port/wire 实质性变更都应能通过该门检测。
- `BenchmarkCounts::of` 对 `NodeKind` 的分类体现了基准从“大小增长”转向“语义规模”的趋势：它关心 DFF 和 LUT 数量，也明确区分 P0 运算与其他无关节点。
- `[dev-dependencies]` 中的 `verilite-app`、`criterion`、`egui` 只出现在测试与基准编译单元中，确保发布侧依赖尽可能小。

当未来新增基准或 fixture 时，建议保持以下顺序：先在 `fixture.rs` 或 `benchmark.rs` 中定义确定性构造，再用 `roundtrip.rs` 的公共函数验证 round trip 等价，最后用 `tests/` 或 `benches/` 中的用例完成断言与报告。这样，三条公开导出将继续承担清晰的职责，而仓库外的使用者也不会意外拿到一个仅供内部测试使用的 crate。

**本节为总结性内容，不包含新的源码分析。**