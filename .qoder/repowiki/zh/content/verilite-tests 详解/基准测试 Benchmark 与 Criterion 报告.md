# 基准测试 Benchmark 与 Criterion 报告

<cite>
**本文档引用的文件**
- [benchmark.rs](file://verilite-tests/src/benchmark.rs)
- [b2_b3.rs](file://verilite-tests/benches/b2_b3.rs)
- [runtime_bench.rs](file://verilite-tests/examples/runtime_bench.rs)
- [generate_benchmarks.rs](file://verilite-tests/src/bin/generate_benchmarks.rs)
- [Cargo.toml](file://verilite-tests/Cargo.toml)
- [Cargo.toml（工作区）](file://Cargo.toml)
- [nightly-performance.yml](file://.github/workflows/nightly-performance.yml)
- [summary.json](file://evidence/reference/5ac3f81/summary.json)
</cite>

## 目录

1. [引言](#引言)
2. [项目结构与基准入口](#项目结构与基准入口)
3. [核心基准指标 B1–B5](#核心基准指标-b1b5)
4. [架构总览](#架构总览)
5. [组件详细分析](#组件详细分析)
6. [依赖关系分析](#依赖关系分析)
7. [完整复现流程](#完整复现流程)
8. [Criterion 报告归档格式](#criterion-报告归档格式)
9. [性能告警与调优建议](#性能告警与调优建议)
10. [结论](#结论)

## 引言

本项目在 `verilite-tests` crate 中集中维护了面向 Verilog 编译、仿真、UI 构建及 Windows 启动的基准测试资产。基准测试的目标不是证明功能正确性，而是记录以下关键性能边界：

- **B1**：无 GUI 窗口的 egui UI pass 代理，测量首帧、缩放、垂直滚动场景的平均耗时与峰值耗时。
- **B2**：对 10000 个周期的低层仿真进行平均耗时、吞吐量和标准差估算。
- **B3**：从 JSON 重新加载项目的解析和 GUI 初始化开销。
- **B4**：Windows 上从主程序到首帧的启动时序。
- **B5**：运行期进程的 RSS 内存占用变化，以及波形数据增长情况。

这些基准共同构成性能证据的一部分：Criterion 输出结构化统计数据；运行时示例输出 JSON 观测结果；CI 流水线将它们收集为归档证据，并可与其历史基线进行比较。

## 项目结构与基准入口

基准代码分布在三个位置：

| 路径 | 职责 |
|---:|---|
| `verilite-tests/src/benchmark.rs` | 提供 `b1_project`、`b2_project`、`b2_stimulus`、`BenchmarkCounts`、B1/B2 常量及内部校验测试。 |
| `verilite-tests/benches/b2_b3.rs` | 手动 Criterion 生命周期，实现 B2 仿真基准和 B3 项目加载基准。 |
| `verilite-tests/examples/runtime_bench.rs` | 在 `release` 模式下运行 B1、B3、B5 观测，并输出 JSON。 |
| `verilite-tests/src/bin/generate_benchmarks.rs` | 将项目构造器序列化为 `benches/data` 下的 JSON 基准资产。 |
| `verilite-tests/Cargo.toml` | 声明 `b2_b3` 基准、Criterion 依赖和 `harness = false`。 |

```mermaid
graph TB
    Bench["verilite-tests/benches/b2_b3.rs"]
    BenchmarkMod["verilite-tests/src/benchmark.rs"]
    RuntimeExample["verilite-tests/examples/runtime_bench.rs"]
    Generator["verilite-tests/src/bin/generate_benchmarks.rs"]
    CrateTOML["verilite-tests/Cargo.toml"]
    JsonB2["benches/data/b2.json"]
    JsonB1["benches/data/b1.json"]

    Generator --> JsonB1
    Generator --> JsonB2
    BenchmarkMod --> JsonB1
    BenchmarkMod --> JsonB2
    Bench --> BenchmarkMod
    Bench --> JsonB2
    RuntimeExample --> BenchmarkMod
    RuntimeExample --> JsonB1
    RuntimeExample --> JsonB2
    Bench --> CrateTOML
    Generator --> CrateTOML
```

**图表来源**
- [benchmark.rs:1-45](file://verilite-tests/src/benchmark.rs#L1-L45)
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [runtime_bench.rs:1-35](file://verilite-tests/examples/runtime_bench.rs#L1-L35)
- [generate_benchmarks.rs:1-17](file://verilite-tests/src/bin/generate_benchmarks.rs#L1-L17)
- [Cargo.toml](file://verilite-tests/Cargo.toml)

**本节来源**
- [benchmark.rs:1-45](file://verilite-tests/src/benchmark.rs#L1-L45)
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [runtime_bench.rs:1-35](file://verilite-tests/examples/runtime_bench.rs#L1-L35)
- [generate_benchmarks.rs:1-17](file://verilite-tests/src/bin/generate_benchmarks.rs#L1-L17)
- [Cargo.toml:1-23](file://verilite-tests/Cargo.toml#L1-L23)

## 核心基准指标 B1–B5

### 指标分类与目标

| 指标 | 衡量内容 | 主要指标口径 |
|---:|---|---|
| **B1** | Headless egui UI pass 代理 | 每相固定帧数内的平均耗时、指数移动平均、峰值耗时、掉帧数量，以及整体预算通过率。 |
| **B2** | 10000 周期低层仿真 | 平均耗时、标准差、吞吐量估计值，以及置信区间收敛状态。 |
| **B3** | 项目加载与 GUI 首帧 | JSON 解析耗时、GUI 构造耗时、首帧耗时和第二帧就绪耗时。 |
| **B4** | Windows 主进程启动 | 主函数到首帧或启动完成的时间，同时保留 CSV 轨迹和 JSON 摘要。 |
| **B5** | 运行期内存与波形规模 | 起始与结束 RSS 字节数、被观察信号数量、最大变更次数和变更总量。 |

### B1 代理基准

B1 没有单独的 Criterion 基准条目，而是在运行时示例中以固定数量的 UI frame 作为“相”，通过 `FrameMeter` 采集指标：

- `FRAME_BUDGET_MS` 为 16 毫秒，用于判断单帧是否仍满足预算。
- `B1_FRAMES_PER_PHASE` 指定每类场景采集的帧数。
- 三类场景分别为缩放至 100%、缩放至 50% 以及垂直滚动。
- 输出包含各类场景的 `frames`、`mean_ms`、`ema_ms`、`peak_ms`、`dropped_over_10ms` 字段，以及全局汇总和 `proxy_within_budget` 布尔结果。

B1 接受标准是“代理模式下的平均值与峰值均不超过 16 毫秒”。但报告中明确说明物理窗口和人工验收仍需单独确认。

### B2 仿真基准

B2 由 `b2_b3.rs` 中的 `bench_function("B2 simulation/10000 cycles")` 驱动。它的测量对象是已降低的扁平网表和已加载刺激向量在执行 10000 次时钟步进过程中的表现：

- 每个迭代使用 `BatchSize::SmallInput`。
- 每次迭代前准备一次 `(netlist, stimulus)` 元组，并通过 `black_box` 防止编译器优化掉关键操作。
- 仿真循环中使用 `step_cycle()` 和 `drain_events()`，最后返回 `TimeCursor`。

Criterion 会为这个分组生成平均耗时估计、标准差、置信区间和吞吐量估计。吞吐量通常以每秒周期或每秒迭代为单位表达。

### B3 项目加载基准

B3 在同一 Criterion 分组中注册 `"B3 project load"`。其测量目标是 `Project::from_json` 的反序列化成本，输入是直接嵌入字符串常量的预生成 JSON。它适合反映项目结构大小带来的解析开销，而不是磁盘 IO 路径。

### B4 Windows 启动基准

B4 不在 `cargo bench` 中直接执行，而由 CI 调用已发布的 `verilite.exe`，并设置环境变量输出路径。CI 步骤说明其目标是主函数到首 UI 的启动过程。归档证据中包含 `b4-windows-startup.csv` 和 `b4-windows-startup.json`，因此该指标既提供数值摘要，也提供时间序列样本。

### B5 运行期仿真基准

B5 在运行时示例中创建 `RssSampler`，在工程构造、应用设计变更、仿真实例化和激励加载前后多次采样 RSS。它还遍历端口信号并记录：

- 被观察的唯一信号数量。
- 已达上限变更计数（例如固定缓冲区）的信号数量。
- 最大单次变更次数。
- 总变更次数。

这些指标共同回答“仿真持续运行后进程内存和波形缓存是否出现不受控增长”的问题。

**本节来源**
- [runtime_bench.rs:10-65](file://verilite-tests/examples/runtime_bench.rs#L10-L65)
- [runtime_bench.rs:85-150](file://verilite-tests/examples/runtime_bench.rs#L85-L150)
- [runtime_bench.rs:150-200](file://verilite-tests/examples/runtime_bench.rs#L150-L200)
- [b2_b3.rs:9-41](file://verilite-tests/benches/b2_b3.rs#L9-L41)
- [nightly-performance.yml:45-66](file://.github/workflows/nightly-performance.yml#L45-L66)

## 架构总览

下图展示基准数据如何从测试模块、基准文件和运行时示例流向报告和证据目录。

```mermaid
graph TB
    subgraph "基准定义"
        BenchmarkRs["benchmark.rs<br/>构造 b1、b2 项目和刺激"]
        BenchFile["b2_b3.rs<br/>Criterion 基准"]
    end

    subgraph "基准执行"
        CargoBench["cargo bench"]
        RuntimeExe["runtime_bench.exe"]
        WinApp["verilite.exe"]
    end

    subgraph "产出数据"
        CriterionReport["target/criterion/<bench>/report/index.html"]
        CriterionData["estimate / sample / tukey JSON"]
        B1Json["b1.json"]
        B5Json["b5.json"]
        B4Json["b4.json"]
    end

    subgraph "证据归档"
        EvidenceRef["evidence/reference/<commit>/criterion"]
        Summary["summary.json"]
    end

    BenchmarkRs --> BenchFile
    BenchFile --> CargoBench
    CargoBench --> CriterionReport
    CargoBench --> CriterionData
    BenchmarkRs --> RuntimeExe
    RuntimeExe --> B1Json
    RuntimeExe --> B5Json
    WinApp --> B4Json
    CriterionData --> EvidenceRef
    B1Json --> Summary
    B4Json --> Summary
    B5Json --> Summary
```

**图表来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [benchmark.rs:1-45](file://verilite-tests/src/benchmark.rs#L1-L45)
- [runtime_bench.rs:1-35](file://verilite-tests/examples/runtime_bench.rs#L1-L35)
- [nightly-performance.yml:45-66](file://.github/workflows/nightly-performance.yml#L45-L66)
- [summary.json:1-20](file://evidence/reference/5ac3f81/summary.json#L1-L20)

## 组件详细分析

### benchmark.rs：基准资产与形状断言

该文件承担两类职责。

其一，提供可重复构造的基准工程：

- `b1_project` 构造大量输入、输出、常量、LUT、DFF、基础运算节点、子模块，再按固定规则连接约 2000 条导线，并把节点坐标排列成网格布局。
- `b2_project` 构造 B2_INPUTS 个输入、一级加法/XOR/AND/LUT/DFF 反馈链、一个输出和一个时钟。
- `b2_stimulus` 生成 B2_CYCLES 条周期性激励事件，tick 间隔为两个时钟周期。

其二，维护基准资产的一致性。文件中包含多个测试，要求：

- B1 图形的 LUT、DFF、P0 操作、输入、输出、常量、子模块数量和边数与预期一致。
- B2 图的 LUT、DFF、P0 操作、输入、输出、时钟数量与边数符合预期。
- 提交树中预生成的 `b1.json` 和 `b2.json` 与当前生成器输出完全相同。
- B2 项目可以成功降低为低层网表，并连续步进至少 32 个周期得到正确循环计数。

```mermaid
classDiagram
    class BenchmarkCounts {
        +usize luts
        +usize dffs
        +usize p0_ops
        +usize inputs
        +usize outputs
        +usize constants
        +usize submodules
        +usize clocks
        +usize nodes
        +usize wires
        +of(project) BenchmarkCounts
    }

    class ProjectGenerator {
        +b1_project() Project
        +b2_project() Project
        +b2_stimulus() StimulusVector
    }

    class FixtureBuilder {
        +add_graph(name) uint
        +boundary(graph, kind, name, port_kind, width) Node
        +node(graph, kind, name, params) Node
        +connect(graph, from, to, input) void
        +build() Project
    }

    ProjectGenerator --> FixtureBuilder : "构造图节点和连线"
    BenchmarkCounts --> Project : "统计图形特征"
```

**图表来源**
- [benchmark.rs:12-60](file://verilite-tests/src/benchmark.rs#L12-L60)
- [benchmark.rs:60-200](file://verilite-tests/src/benchmark.rs#L60-L200)
- [benchmark.rs:220-300](file://verilite-tests/src/benchmark.rs#L220-L300)

**本节来源**
- [benchmark.rs:12-60](file://verilite-tests/src/benchmark.rs#L12-L60)
- [benchmark.rs:60-200](file://verilite-tests/src/benchmark.rs#L60-L200)
- [benchmark.rs:220-410](file://verilite-tests/src/benchmark.rs#L220-L410)

### b2_b3.rs：手动控制的 Criterion 生命周期

Criterion 默认会在用户基准函数前后插入自己的 setup 和 teardown，这会引入进程启动、库加载和线程池初始化成本。该基准文件通过以下方式控制生命周期：

1. `Cargo.toml` 中声明 `[[bench]]` 条目，名称为 `b2_b3`，并设置 `harness = false`。
2. 模块内显式调用 `criterion_group!(benches, benchmark)`。
3. 模块末尾调用 `criterion_main!(benches)` 作为真正入口。

由于 `harness = false`，Criterion 不再自动包装 `main`，用户必须自己提供 `criterion_main` 宏。这也意味着不能直接使用普通 Rust test `#[test]` 风格进入 Criterion 流程。

基准函数内部分为两段：

```mermaid
flowchart TD
    Start(["进入 benchmark"]) --> BuildB2["构建 b2 项目"]
    BuildB2 --> LowerNetlist["lower_to_flat 生成 FlatNetlist"]
    LowerNetlist --> CreateStimulus["读取 b2_stimulus 刺激向量"]
    CreateStimulus --> RegisterB2["注册 B2 仿真基准"]
    RegisterB2 --> RegisterB3["注册 B3 JSON 加载基准"]
    RegisterB3 --> RunCriterion["Criterion 驱动迭代"]
    RunCriterion --> B2Iter["小批次 netlist 克隆和仿真步进"]
    RunCriterion --> B3Iter["逐迭代 Project::from_json"]
    B2Iter --> Report["写入 estimate / sample / tukey"]
    B3Iter --> Report
```

**图表来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [Cargo.toml:19-23](file://verilite-tests/Cargo.toml#L19-L23)

**本节来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [Cargo.toml:19-23](file://verilite-tests/Cargo.toml#L19-L23)

### runtime_bench.rs：运行期 CPU 与 RSS 指标采集

运行时示例把真实应用的 `EditorHandle`、`SimHandle`、`FrameMeter` 和 `RssSampler` 纳入基准流程，目的是让度量接近实际 release 构建的行为。

B1 的流程要点：

- 从 `b1.json` 加载工程。
- 多次调用 `gui.settle()` 使界面稳定。
- 在缩放 100%、缩放 50%、垂直滚动三种条件下分别执行 `measure_frames`。
- 将各阶段耗时样本合并为 `overall` 计量器。
- 检查所有分场景和整体指标是否满足 16 毫秒预算。
- 输出带有 `benchmark`、`mode`、`frames_per_phase`、`nodes`、`wires`、`at_100`、`at_50`、`vertical_scroll`、`overall` 字段的 JSON。

B3 的流程要点：

- 记录项目 JSON 解析耗时。
- 记录 GUI 构造耗时。
- 记录首帧和第二帧就绪耗时。
- 判断 `time_to_first_frame` 是否在 1000 毫秒预算内。
- 输出 `b3-proxy` 模式摘要。

B5 的流程要点：

- 初始化 `RssSampler` 并在构造前采样基线 RSS。
- 从 `b2.json` 加载项目。
- 构造 `EditorHandle` 并应用设计。
- 创建 `SimHandle` 并加载激励。
- 采样再次运行的 RSS。
- 扫描端口对应信号，记录唯一信号数量、超限信号数量、最大变更和总变更。

```mermaid
sequenceDiagram
    participant User as "调用方"
    participant Example as "runtime_bench"
    participant App as "verilite-app"
    participant Sim as "verilite-sim"
    participant File as "JSON 输出文件"

    User->>Example: "b1 或 b5 输出路径"
    Example->>App: "构建 EditorHandle 或 Gui"
    App-->>Example: "EditorHandle 或 Gui 句柄"
    Example->>App: "settle 或 frame"
    App->>App: "计算 FrameMeter"
    Example->>Sim: "load_stimulus_vector"
    Sim-->>Example: "SimHandle 或 TimeCursor"
    Example->>Example: "采样 RssSampler"
    Example->>File: "写入 JSON 摘要"
```

**图表来源**
- [runtime_bench.rs:10-65](file://verilite-tests/examples/runtime_bench.rs#L10-L65)
- [runtime_bench.rs:85-150](file://verilite-tests/examples/runtime_bench.rs#L85-L150)
- [runtime_bench.rs:150-200](file://verilite-tests/examples/runtime_bench.rs#L150-L200)

**本节来源**
- [runtime_bench.rs:10-65](file://verilite-tests/examples/runtime_bench.rs#L10-L65)
- [runtime_bench.rs:85-150](file://verilite-tests/examples/runtime_bench.rs#L85-L150)
- [runtime_bench.rs:150-200](file://verilite-tests/examples/runtime_bench.rs#L150-L200)

### generate_benchmarks.rs：批量生成基准资产

该二进制工具的职责非常单一：将 `b1_project()` 和 `b2_project()` 序列化为 JSON，并写入 `benches/data` 目录。这样做带来两点好处：

1. 基准不再每次从头构造图结构，可以稳定比较解析和运行期的性能。
2. 提交的 JSON 可作为静态黄金数据集，便于回归验证。

```mermaid
flowchart TD
    Main(["generate_benchmarks 主函数"]) --> GenB1["调用 b1_project"]
    GenB1 --> WriteB1["写入 benches/data/b1.json"]
    Main --> GenB2["调用 b2_project"]
    GenB2 --> WriteB2["写入 benches/data/b2.json"]
```

**图表来源**
- [generate_benchmarks.rs:1-17](file://verilite-tests/src/bin/generate_benchmarks.rs#L1-L17)

**本节来源**
- [generate_benchmarks.rs:1-17](file://verilite-tests/src/bin/generate_benchmarks.rs#L1-L17)

## 依赖关系分析

Criterion 只依赖 `verilite-core`、`verilite-sim` 和 `verilite-tests::benchmark`。运行时示例额外依赖 `verilite-app` 的真实 UI 和性能组件，并使用 path 版本引入本地应用包。

```mermaid
graph LR
    Bench["b2_b3.rs"]
    BenchMod["verilite-tests/src/benchmark.rs"]
    Core["verilite-core"]
    Sim["verilite-sim"]
    Runtime["runtime_bench.rs"]
    App["verilite-app"]
    TOML["verilite-tests/Cargo.toml"]
    WorkspaceTOML["Cargo.toml（工作区）"]

    Bench --> BenchMod
    Bench --> Core
    Bench --> Sim
    Runtime --> App
    Runtime --> BenchMod
    TOML --> Bench
    TOML --> Runtime
    TOML --> WorkspaceTOML
```

**图表来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [runtime_bench.rs:1-35](file://verilite-tests/examples/runtime_bench.rs#L1-L35)
- [Cargo.toml:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [Cargo.toml（工作区）:1-11](file://Cargo.toml#L1-L11)

**本节来源**
- [Cargo.toml:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [Cargo.toml（工作区）:1-11](file://Cargo.toml#L1-L11)

## 完整复现流程

### 首次执行 criterion 基准

命令行如下：

```text
cargo bench -p verilite-tests --bench b2_b3
```

CI 还传递了更具体的采样参数，便于在短时间内获得可对比的报告：

```text
cargo bench -p verilite-tests --bench b2_b3 -- --measurement-time 5 --warm-up-time 1 --sample-size 10
```

这些参数含义是：

| 参数 | 作用 |
|---:|---|
| `--measurement-time` | 每次基准的最小测量时间。 |
| `--warm-up-time` | 预热时间，帮助 CPU 调度器和 JIT 相关行为先稳定。 |
| `--sample-size` | 目标样本数量，使报告中的 `sample.json` 更易阅读且更快输出。 |

如果只需要构建而不执行，CI 中还使用了 `--no-run` 形式来提前发现编译问题。

### 查看报告

Criterion 会把 HTML 报告写入：

```text
target/criterion/<bench名>/report/index.html
```

对于本仓库，基准名为 `"B2 simulation/10000 cycles"` 和 `"B3 project load"`。HTML 页面包含每个基准的基本统计、分布图和趋势信息。Criterion 同时会生成以下数据文件：

| 文件 | 用途 |
|---:|---|
| `benchmark.json` | 基准元信息和统计摘要。 |
| `estimates.json` | 均值、中位数、标准差、置信区间等估计值。 |
| `sample.json` | 原始采样点列表。 |
| `tukey.json` | Tukey 五数概括，用于识别异常值和偏态。 |

### 生成运行时观测数据

B1 和 B5 由 release 模式的可执行样例生成：

```text
cargo build --release --workspace
cargo build --release -p verilite-tests --example runtime_bench
target/release/examples/runtime_bench.exe b1 target/b1.json
target/release/examples/runtime_bench.exe b5 target/b5.json
```

B4 由 CI 以 PowerShell shell 方式执行发布应用，并将输出写入 `target/b4.json`。它不需要在本机交互式输入的情况下反复测量，更适合在工作流环境中归档。

**本节来源**
- [nightly-performance.yml:38-66](file://.github/workflows/nightly-performance.yml#L38-L66)
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [runtime_bench.rs:85-150](file://verilite-tests/examples/runtime_bench.rs#L85-L150)

## Criterion 报告归档格式

CI 会将 `target/criterion/`、`b1.json`、`b4.json`、`b5.json` 和基准环境文本一起上传为工件。参考证据目录采用 `<commit>` 哈希作为归档目录名，例如 `evidence/reference/5ac3f81/`。

归档结构中应包含：

| 路径 | 含义 |
|---:|---:|
| `criterion/<基准名>/report/index.html` | 浏览器可读基准报告。 |
| `criterion/<基准名>/base/benchmark.json` | 基线运行时的基准元数据和摘要。 |
| `criterion/<基准名>/base/estimates.json` | 基线估计值。 |
| `criterion/<基准名>/base/sample.json` | 基线采样。 |
| `criterion/<基准名>/base/tukey.json` | 基线 Tukey 五数概括。 |
| `criterion/<基准名>/change/estimates.json` | 相对于基线的估计值变化。 |
| `criterion/<基准名>/new/benchmark.json` | 新运行时的基准元数据。 |
| `criterion/<基准名>/new/estimates.json` | 新运行时的估计值。 |
| `criterion/<基准名>/new/sample.json` | 新运行时的采样。 |
| `criterion/<基准名>/new/tukey.json` | 新运行时的 Tukey 五数概括。 |

除 Criterion 数据外，顶层还有汇总信息：

| 字段 | 含义 |
|---:|---|
| `commit` | 产生证据的工作树提交。 |
| `dirty_worktree` | 工作树是否为脏状态。 |
| `reference_machine` | 是否在受控参考机器上运行。 |
| `b1_proxy_mean_ms` / `b1_proxy_peak_ms` | B1 代理的平均和峰值帧耗时。 |
| `b2_median_ms` | B2 仿真的中位数耗时。 |
| `b3_core_median_ms` / `b3_gui_first_frame_ms` | B3 核心与 GUI 首帧耗时。 |
| `b4_proxy_ms` | B4 启动代理耗时。 |
| `b5_rss_bytes` | B5 的 RSS 字节数。 |
| `acceptance` | 人工验收状态提示。 |

参考证据目录中的每个 `SHA256SUMS.txt` 都必须与对应文件的 SHA-256 一致，且不允许出现不在清单中的多余文件或路径不安全的情况。

```mermaid
flowchart TD
    BenchRun["cargo bench 输出"]
    RuntimeRuns["runtime_bench 输出"]
    ArtifactStep["action upload-artifact"]
    ArchiveDir["evidence/reference/<commit>"]
    CriterionArchive["criterion 归档"]
    SummaryArchive["summary.json"]
    SumsList["SHA256SUMS.txt"]

    BenchRun --> ArtifactStep
    RuntimeRuns --> ArtifactStep
    ArtifactStep --> ArchiveDir
    ArchiveDir --> CriterionArchive
    ArchiveDir --> SummaryArchive
    ArchiveDir --> SumsList
```

**图表来源**
- [nightly-performance.yml:55-66](file://.github/workflows/nightly-performance.yml#L55-L66)
- [summary.json:1-20](file://evidence/reference/5ac3f81/summary.json#L1-L20)

**本节来源**
- [nightly-performance.yml:55-66](file://.github/workflows/nightly-performance.yml#L55-L66)
- [summary.json:1-20](file://evidence/reference/5ac3f81/summary.json#L1-L20)

## 性能告警与调优建议

### Change X% 超阈值

Criterion 默认会对新运行与基线运行进行假设检验，并输出相对百分比变化。当 `Change: X%` 超过默认阈值时，表示这次改动很可能带来了统计学意义上的性能变化。该项目使用的默认阈值为正负 10%。

解读时应区分三类情况：

| 情况 | 建议处理 |
|---:|---|
| `X%` 略高于阈值但绝对值很小 | 检查 `stddev`、`tukey.json` 和数据分布，优先关注标准差和离群值，而不是只看百分比。 |
| `X%` 显著上升且标准差大 | 检查 CPU 频率调节、后台任务、虚拟机负载和 warm-up 时间是否足够。 |
| `X%` 显著下降且业务逻辑未变 | 视为需要人工审查的性能回归。 |

### 跳过基线比较

如果当前机器不具备参考机器条件，或只想快速评估新改动的绝对耗时，可通过 `--no-baseline` 跳过基线比较。注意这不会改变 `measurement-time`、`warm-up-time`、`sample-size` 等采样策略，因此仍可能因硬件波动而产生较大标准差。

### 减少基准重复次数

Criterion 默认会尝试多次测量直到统计收敛。在生产环境中，可以通过缩小 `--sample-size`、缩短 `--measurement-time` 和 `--warm-up-time` 来加快执行。CI 已经为 nightly 任务设置了较小采样，但仍保留 45 分钟超时和 `continue-on-error: true`，避免性能任务阻塞常规交付。

### 避免 UI 初始化开销混入基准

Criterion 基准应尽量只对“被测核心路径”计时。本项目中的注意事项包括：

- B2 基准将项目降低为扁平网表的准备工作放在 `bench_function` 外部，只把仿真步进放入迭代体。
- B3 基准仅将 `Project::from_json` 作为待测表达式。
- B1 和 B3 运行时示例在统计帧耗时前会先执行多轮 `settle()`，避免因首帧渲染差异造成初始采样失真。
- 使用 `black_box` 阻止编译器消除看似“未使用”的计算结果。

不过要注意，B1 和 B3 的“头显代理”只能替代部分性能验证。文档中的 `acceptance` 字段明确要求后续完成物理窗口性能和人工验收。

### 典型诊断顺序

| 症状 | 首先检查 |
|---:|---|
| 标准差远大于均值 | CPU 频率、电源计划、虚拟化、冷却降频或系统任务。 |
| 第一次迭代特别慢 | 增大 `--warm-up-time`。 |
| 报告看起来干净但没有统计意义 | 增大 `--sample-size`。 |
| 基线比较频繁告警 | 核对机器配置、更新 `benchmark-environment.txt`、改用 `-no-baseline` 先定位绝对退化。 |

**本节来源**
- [nightly-performance.yml:38-66](file://.github/workflows/nightly-performance.yml#L38-L66)
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [runtime_bench.rs:85-150](file://verilite-tests/examples/runtime_bench.rs#L85-L150)

## 结论

Verilite 的基准体系把“纯算法与低层仿真”和“运行时进程资源”分开测量。`b2_b3.rs` 通过 `harness = false` 精确控制 Criterion 生命周期，使 B2 仿真和 B3 项目加载成为可比较、可报告的统计数据。`benchmark.rs` 保证基准图结构具有稳定拓扑，`generate_benchmarks.rs` 则把这一结构固化到 JSON 资产中。`runtime_bench.rs` 进一步把真实应用组件拉入测量范围，补充 CPU、RSS 和波形增长指标。最终，这些产出通过 CI 统一归档为 commit 级证据，配合 `summary.json`、Criterion JSON 和 SHA-256 清单，形成可追溯的性能基线。

使用时应按“先复现、后解读、再归档”的顺序：先用 `cargo bench` 或 release 运行产出最新数据，再结合 `Change`、标准差、吞吐量和 RSS 解释性能变化，最后在提交哈希目录下归档完整的 Criterion 报告、JSON 摘要和环境记录。