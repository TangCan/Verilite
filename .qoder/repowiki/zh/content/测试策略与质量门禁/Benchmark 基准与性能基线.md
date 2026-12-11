# Benchmark 基准与性能基线

<cite>
**本文档引用的文件**
- [benchmark.rs](file://verilite-tests/src/benchmark.rs)
- [fixture.rs](file://verilite-tests/src/fixture.rs)
- [b2_b3.rs](file://verilite-tests/benches/b2_b3.rs)
- [lib.rs](file://verilite-tests/src/lib.rs)
- [Cargo.toml（verilite-tests）](file://verilite-tests/Cargo.toml)
- [nightly-performance.yml](file://.github/workflows/nightly-performance.yml)
- [measure_windows_startup.py](file://tools/measure_windows_startup.py)
- [b1.json](file://verilite-tests/benches/data/b1.json)
- [b2.json](file://verilite-tests/benches/data/b2.json)
</cite>

## 目录

1. [引言](#引言)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能注意事项](#性能注意事项)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)

## 引言

本文档面向 Verilite 项目的基准采集与性能基线管理，系统性说明五个基准用例（B1–B5）的设计目标、输入模型、统计口径、Criterion harness 配置、Windows 启动测量脚本以及 nightly 自动化采集流水线。文档同时给出结果解读方法、回归判定准则、新增基准的接入步骤和结果抖动排查方向，帮助开发者与维护者稳定地追踪 `verilite-core`、`verilite-sim`、主进程启动路径与内存占用的演化趋势。

本仓库的 benchmark 实现位于 `verilite-tests` crate 内：源码基准逻辑在 `src/benchmark.rs`，Criterion harness 在 `benches/b2_b3.rs`，基准所需的固化工程快照放在 `benches/data/`；夜间基线采集由 GitHub Actions 工作流 `.github/workflows/nightly-performance.yml` 调度；Windows 主进程首次 UI 启动时间的精确采样由 Python 脚本 `tools/measure_windows_startup.py` 负责。

## 项目结构

基准相关的代码组织遵循“基准定义 + harness + 数据固化”的分层方式：

```mermaid
graph TB
    subgraph "verilite-tests"
        BSR["src/benchmark.rs<br/>常量尺寸与模型构造"]
        FIX["src/fixture.rs<br/>FixtureBuilder 图构建器"]
        LBR["src/lib.rs<br/>模块导出 benchmark / fixture / roundtrip"]
        CARGO["Cargo.toml<br/>dev-dependencies: criterion"]
    end

    subgraph "verilite-tests/benches"
        BENCH["b2_b3.rs<br/>Criterion harness"]
        DATA["data/b1.json<br/>B1 固化快照"]
        DATA2["data/b2.json<br/>B2 固化快照"]
    end

    subgraph "GitHub Actions"
        WF["nightly-performance.yml<br/>环境录制 + 5 个基准"]
    end

    subgraph "tools"
        PY["measure_windows_startup.py<br/>Windows 启动分位统计"]
    end

    CORE["verilite-core Project / Graph"]
    SIM["verilite-sim Simulator"]

    BSR --> CORE
    BSR --> FIX
    FIX --> CORE
    LBR --> BSR
    LBR --> FIX
    BENCH --> BSR
    BENCH --> CORE
    BENCH --> SIM
    DATA2 --> BENCH
    WF --> BSR
    WF --> BENCH
    WF --> PY
```

**图表来源**
- [benchmark.rs:1-20](file://verilite-tests/src/benchmark.rs#L1-L20)
- [fixture.rs:1-20](file://verilite-tests/src/fixture.rs#L1-L20)
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)

**Section sources**
- [benchmark.rs:1-20](file://verilite-tests/src/benchmark.rs#L1-L20)
- [fixture.rs:1-20](file://verilite-tests/src/fixture.rs#L1-L20)
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)

## 核心组件

### 常量尺寸定义

`verilite-tests/src/benchmark.rs` 顶部集中定义了全部基准的尺寸常量，它们是所有模型构造的约束入口：

| 常量 | 类型 | 取值 | 含义 |
| --- | --- | --- | --- |
| `B1_NODES` | `usize` | 1000 | B1 节点总数断言目标 |
| `B1_WIRES` | `usize` | 2000 | B1 连线总数断言目标 |
| `B1_FRAMES_PER_PHASE` | `usize` | 300 | B1 headless UI-pass 单阶段的帧数 |
| `B2_LUTS` | `usize` | 200 | B2 管道中 LUT 节点数量 |
| `B2_DFFS` | `usize` | 200 | B2 管道中 DFF 寄存器数量 |
| `B2_OPS` | `usize` | 600 | B2 运算节点（Add/Xor/And）总量 |
| `B2_INPUTS` | `usize` | 10 | B2 边接口 Input 数量 |
| `B2_CYCLES` | `u64` | 10000 | B2/Benchmark 模拟推进的周期数 |

其中 `B1_NODES`、`B1_WIRES`、`B1_FRAMES_PER_PHASE` 用于 B1 的形状断言与 UI-pass 长度，而 `B2_*` 系列常量被 `b2_project()`、`b2_stimulus()` 与基准测试共同使用，保证“模型 = 基线”一致性。

**Section sources**
- [benchmark.rs:1-20](file://verilite-tests/src/benchmark.rs#L1-L20)

### BenchmarkCounts：按 NodeKind 枚举统计

`BenchmarkCounts` 是衡量一次工程构建结果的标量视图，它通过遍历 `project.graphs[&project.root]` 下的 `graph.nodes.values()`，按 `NodeKind` 分支累加各字段：

| 字段 | 统计来源 | 说明 |
| --- | --- | --- |
| `luts` | `NodeKind::Lut` | 查找表节点 |
| `dffs` | `NodeKind::Dff` | 时序寄存器 |
| `p0_ops` | `Add/Sub/And/Or/Xor/Not/LogicNot/Mux/Slice/Concat/Resize` | 一级运算原语计数 |
| `inputs` | `NodeKind::Input` | 输入端口 |
| `outputs` | `NodeKind::Output` | 输出端口 |
| `constants` | `NodeKind::Const` | 常量驱动 |
| `submodules` | `NodeKind::Submodule(_)` | 子模块实例 |
| `clocks` | `NodeKind::Clock` | 时钟驱动 |
| `nodes` | `graph.nodes.len()` | 所有节点数（提前赋值） |
| `wires` | `graph.wires.len()` | 所有连线数（提前赋值） |

注意 `Reset`、`Enable`、`Mul`、`Shl`、`Shr`、`Eq`、`Neq`、`Lt`、`Le`、`Gt`、`Ge`、`Bram`、`Dsp` 等分支显式不计数，即它们既不计入 `p0_ops` 也不计入任何其它专用字段——这是当前统计口径的重要约束。遍历本身为 O(N)（N 为根图的节点个数），属于线性代价。

```mermaid
flowchart TD
    Start(["BenchmarkCounts::of(project)"]) --> GetRoot["读取 project.graphs[root] 得到 graph"]
    GetRoot --> Init["初始化 counts：nodes=graph.nodes.len()<br/>wires=graph.wires.len()"]
    Init --> Loop{"对每个 node in graph.nodes.values()"}
    Loop -->|匹配 Lut| IncLuts["luts += 1"]
    Loop -->|匹配 Dff| IncDffs["dffs += 1"]
    Loop -->|匹配 Input| IncIns["inputs += 1"]
    Loop -->|匹配 Output| IncOuts["outputs += 1"]
    Loop -->|匹配 Const| IncCons["constants += 1"]
    Loop -->|匹配 Submodule| IncSubs["submodules += 1"]
    Loop -->|匹配 Clock| IncClocks["clocks += 1"]
    Loop -->|匹配 p0 ops 分支| IncOps["p0_ops += 1"]
    Loop -->|其余分支| Skip["不做任何累加"]
    IncLugs["无此标签"] --> Done(["返回 counts"])
    IncDffs --> Done
    IncIns --> Done
    IncOuts --> Done
    IncCons --> Done
    IncSubs --> Done
    IncClocks --> Done
    IncOps --> Done
    Skip --> Done
    IncLuts --> Loop
```

**图表来源**
- [benchmark.rs:21-68](file://verilite-tests/src/benchmark.rs#L21-L68)

**Section sources**
- [benchmark.rs:21-68](file://verilite-tests/src/benchmark.rs#L21-L68)

### b1_project：纯 headless UI-pass 路径

`b1_project()` 使用 `FixtureBuilder` 构造一个不含实际仿真语义、但具备大量节点与连线的“工程骨架”，用于压测 headless UI-pass 相关路径（布局定位、name index 重建、图形遍历等）。它包含以下子图元素：

- 1 个子图 child，含 1 input `d`、1 output `q` 并在 child 内部自连；
- 100 个顶层 Input、100 个顶层 Output；
- 100 个 `Const` 驱动；
- 200 个 `Lut`（2 输入，真值表 `[0,1,1,0]`）；
- 200 个 `Dff`（正沿沿触发，无复位，enable=false）；
- 200 个 `Mux`（作为运算/多路通道的占位节点）；
- 100 个指向 child 的 `Submodule` 实例。

随后将所有源节点放入 `sources`，把 `Lut` 的两个输入端、`Dff` 的数据端、每个 `Mux` 的三个端口、所有 Output 与所有 Submodule 的首端口列为 `destinations`，共计 1400 条连接；再额外用模随机化（`(i * 17 + 3) % sources.len()`）补齐至 `B1_WIRES=2000` 条 wire。最后为每个节点写入固定网格坐标并调用 `rebuild_name_index()`。该构造的目标形状被 `b1_has_the_required_shape` 断言为 `luts=200`、`dffs=200`、`p0_ops=200`、`inputs=100`、`outputs=100`、`constants=100`、`submodules=100`、`nodes=B1_NODES`、`wires=B1_WIRES`、`clocks=0`。

**Section sources**
- [benchmark.rs:70-225](file://verilite-tests/src/benchmark.rs#L70-L225)

### b2_project：带时序管道的工程

`b2_project()` 由 `FixtureBuilder` 逐步搭建一条由 Add → Xor → And → Lut → Dff 级联而成的环形管道，循环 `B2_DFFS=200` 次，每次取不同 input 参与加法。因此：

- LUT = 200，DFF = 200，运算节点 = 200×3 = 600（Add/Xor/And），满足 `B2_OPS`；
- Input = 10，Output = 1；
- Clock = 1（顶层 `clk` 节点）；
- Wire 数固定为 2001（每级约 10 条连接 + 尾部输出）。

构造完成后将 `clk` 注入 `project.stimulus.clock`（period_cycles=1, primary=true, running=true），并为所有节点写入行列网格布局后重建 name index。对应的刺激向量 `b2_stimulus()` 产生 `B2_CYCLES=10000` 条事件，tick 按 `cycle*2` 递增，值在 Zero/One 之间以两个 cycle 为一组交替，避免单一状态导致优化去重。

```mermaid
flowchart LR
    CLK["Clock 'clk'"] --> DFF0["DFF (stage 0)"]
    IN0["Input in[(stage) mod 10]"] --> ADD0["Add (stage 0)"]
    PREV["previous stage DFF"] --> ADD0
    ADD0 --> XOR0["Xor (stage 0)"]
    PREV --> XOR0
    XOR0 --> AND0["And (stage 0)"]
    PREV --> AND0
    XOR0 --> LUT0["Lut (stage 0)"]
    AND0 --> LUT0
    LUT0 --> DFF0
    DFF0 --> OUT["Output 'out'"]
```

**图表来源**
- [benchmark.rs:227-315](file://verilite-tests/src/benchmark.rs#L227-L315)

**Section sources**
- [benchmark.rs:227-315](file://verilite-tests/src/benchmark.rs#L227-L315)

### FixtureBuilder：统一图构建入口

`fixture.rs` 中的 `FixtureBuilder` 提供 `new`、`add_graph`、`node`、`node_with_widths`、`boundary`、`connect`、`build` 等 API，封装了端口规格推导（`port_specs`）、`Port`/`Wire`/`Node` 创建与 name index 重建。B1 与 B2 均通过它完成工程构造，因此修改底层图语义时应优先检查 `node_with_widths` 与 `connect` 的行为稳定性。

**Section sources**
- [fixture.rs:1-200](file://verilite-tests/src/fixture.rs#L1-L200)

## 架构总览

五个基准的用例划分与数据来源如下：

```mermaid
graph TB
    subgraph "基准用例"
        B1["B1<br/>headless UI-pass 路径<br/>b1_project() -> BenchmarkCounts"]
        B2["B2<br/>Criterion 仿真 10000 cycles<br/>lower_to_flat + Simulator"]
        B3["B3<br/>Criterion 工程加载<br/>Project::from_json(B2_JSON)"]
        B4["B4<br/>主进程启动到首次 UI proxy<br/>startuptime_ms"]
        B5["B5<br/>进程 RSS 测量<br/>sysinfo"]
    end

    subgraph "工具链"
        HARNESS["b2_b3.rs<br/>Criterion harness"]
        PYSTART["measure_windows_startup.py<br/>median / 分位"]
        CI[".github/workflows/nightly-performance.yml<br/>顺序采集 + artifact"]
    end

    subgraph "数据固化的契约"
        J1["benches/data/b1.json"]
        J2["benches/data/b2.json"]
    end

    HARNESS --> B2
    HARNESS --> B3
    B2 --> J2
    B3 --> J2
    B1 --> J1
    PYSTART --> B4
    CI --> B1
    CI --> HARNESS
    CI --> B4
    CI --> B5
```

**图表来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [nightly-performance.yml:38-66](file://.github/workflows/nightly-performance.yml#L38-L66)

**Section sources**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)

## 详细组件分析

### Criterion Harness：b2_b3.rs（零跑配置）

`b2_b3.rs` 是本仓库唯一的 Criterion harness，其关键特征包括：

- **`harness = false`**：不使用默认的riterion harness，由手动调用的 `criterion_main!` 控制，从而可插入 `black_box` 与批处理控制逻辑；
- **`include_str!("data/b2.json")`**：直接内嵌固化 JSON，使 B3 的工程加载基准与运行时模型解耦；
- **B2 函数 `run_b2`**：新建 `Simulator`、载入 `StimulusVector`，在循环体内依次执行 `sim.step_cycle()` 与 `sim.drain_events()`，外层循环 `B2_CYCLES` 次并返回 `sim.time()`；
- **`b.iter_batched(... BatchSize::SmallInput)`**：将 netlist 与 stimulus 作为批输入在迭代间复用克隆，避免重复 lower 带来的噪声；
- **B3 函数**：逐次 `Project::from_json(B2_JSON)`，衡量从 JSON 字符串恢复工程的开销；
- **`bench_function` 命名**：`"B2 simulation/10000 cycles"` 与 `"B3 project load"` 直接决定了报告中的指标名，也决定了 artifact 中目录名。

**Section sources**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)

### 度量时间参数：--measurement-time / --warm-up-time / --sample-size

Nightly 流程中以 `cargo bench -p verilite-tests --bench b2_b3 -- --measurement-time 5 --warm-up-time 1 --sample-size 10` 运行。三个参数的作用分别是：

| 参数 | 取值 | 作用 |
| --- | --- | --- |
| `--measurement-time` | 5 秒 | Criterion 对一个函数的单次测量窗口时长，窗口越长越能平滑系统抖动 |
| `--warm-up-time` | 1 秒 | 预热期，使 JIT/对象缓存/I/O 冷启动影响收敛后再正式采样 |
| `--sample-size` | 10 | 正式采样的独立样本数，用于估计分布与计算 p-value |

三者组合意味着每个 Criterion 基准至少经历 1 秒预热 + 多次 5 秒测量区间，并产出 10 个观测值供变化检测。这解释了 B2/B3 报告的方差通常远小于纯系统噪声的原因。

**Section sources**
- [nightly-performance.yml:48-50](file://.github/workflows/nightly-performance.yml#L48-L50)
- [b2_b3.rs:16-41](file://verilite-tests/benches/b2_b3.rs#L16-L41)

### Windows 启动测量：measure_windows_startup.py

该脚本的职责是把“主进程启动到首次 UI proxy”这一粗粒度耗时拆解为可复现的中位数与分位：

- **命令行解析**：接收被测程序路径、采样数、超时、时间上限 `limit_ms` 等参数；默认最少 5 个样本（`DEFAULT_SAMPLES`），默认预算 2000 ms；
- **进程生命周期管理**：通过 `CreateToolhelp32Snapshot` + `Process32FirstW/NextW` 枚举 `verilite.exe` 进程，再以 `OpenProcess`、`WaitForSingleObject`、`TerminateProcess` 确保退出；关闭失败时回退到强制终止；
- **窗口可见性判定**：调用 `user32.EnumWindows` + `GetWindowThreadProcessId` + `IsWindowVisible` + `GetWindowTextW` + `GetWindowRect`，仅当可见窗口标题为 `Verilite` 时记录 `visible_at_utc` 与窗口几何信息；
- **样本校验**：`validate_sample_count` / `validate_limit` / `validate_sample` 校验 `elapsed_ms`、`width`、`height`、`window_title` 与 `within_budget` 的一致性；
- **汇总输出**：`summarize_samples` 给出 `sample_count`、`min_ms`、`max_ms`、`mean_ms`、`within_budget`、`all_within_budget`；`write_csv` 输出完整样本 CSV；`write_checksums` 生成 SHA256SUMS；
- **错误类型**：统一抛出 `MeasurementError`，便于上层区分“未达标”与“异常崩溃”。

```mermaid
sequenceDiagram
    participant CI as "nightly-performance.yml"
    participant RustExe as "verilite.exe"
    participant Py as "measure_windows_startup.py"
    participant OS as "Windows API"

    CI->>Py: python measure_windows_startup.py target/release/verilite.exe --samples N
    Py->>OS: CreateToolhelp32Snapshot(PROCESS_LIST)
    loop 直到出现 "Verilite" 可见窗口
        Py->>OS: EnumWindows + IsWindowVisible + GetWindowTextW
        Py->>OS: PostMessageW(WM_CLOSE)
        Py->>OS: WaitForSingleObject(pid, timeout)
    end
    Py->>Py: validate_sample / summarize_samples
    Py-->>CI: 写入 startuptime_ms / within_budget / CSV / checksums
```

**图表来源**
- [measure_windows_startup.py:1-200](file://tools/measure_windows_startup.py#L1-L200)

**Section sources**
- [measure_windows_startup.py:1-200](file://tools/measure_windows_startup.py#L1-L200)

### 工程加载基准：b3

B3 的输入模型是一个已被固化在 `benches/data/b2.json` 中的 `Project` JSON 文本，通过 `include_str!` 编译期载入，再由 `Project::from_json` 解码还原。它刻意避开工程构造与 lower 阶段，只衡量 JSON 反序列化与 `Project` 重建的成本。由于 `b2_project().to_json()` 的结果与仓内 `data/b2.json` 存在 `committed_json_matches_the_generators` 测试断言，因此 B3 的输入模型被严格锁定，不会随 `b2_project()` 的实现漂移而变化。

**Section sources**
- [b2_b3.rs:10-36](file://verilite-tests/benches/b2_b3.rs#L10-L36)
- [benchmark.rs:336-352](file://verilite-tests/src/benchmark.rs#L336-L352)

### 仿真基准：b2

B2 的输入模型由三部分构成：工程 `b2_project()`、展开后的扁平网表 `lower_to_flat(&project, root)`、激励向量 `b2_stimulus()`。Criterion 层以 `BatchSize::SmallInput` 批量复用克隆后的 netlist 与 stimulus，每次迭代执行 10000 次 `step_cycle()` 与 `drain_events()`。该设计使基准重点落在仿真内核循环（调度、事件派发、时间推进）而非 lower 成本上。

**Section sources**
- [b2_b3.rs:12-29](file://verilite-tests/benches/b2_b3.rs#L12-L29)
- [benchmark.rs:227-315](file://verilite-tests/src/benchmark.rs#L227-L315)

### 头尾辅助基准：b1 与 b5

- **B1** 走 `target/release/examples/runtime_bench.exe b1 target/b1.json` 路径，先构造 `b1_project()` 并通过 `BenchmarkCounts::of` 校验形状，然后以 `Project::to_json` 写出基准结果到 `target/b1.json`。
- **B5** 走 `runtime_bench.exe b5 target/b5.json` 路径，使用 `sysinfo` 测量自身进程的 RSS 驻留集大小。两者都通过 `if: always()` 进入 nightly 流程，保证即使前面的 Criterion 基准失败也不会中断采集。

**Section sources**
- [nightly-performance.yml:41-57](file://.github/workflows/nightly-performance.yml#L41-L57)

## 依赖关系分析

基准之间的依赖并非串行耦合，而是分层依赖：**harness 依赖 core 与 sim**，**模型构造依赖 FixtureBuilder**，**nightly 流程顺序串行执行**。下图展示这一结构。

```mermaid
graph TD
    NIGHTLY["nightly-performance.yml"]
    RUST_EXE["runtime_bench.exe"]
    CRITERION_BENCH["cargo bench b2_b3"]
    STARTUP_PY["measure_windows_startup.py"]
    BENCHMARK_RS["benchmark.rs<br/>B1/B2 模型 + BenchmarkCounts"]
    FIXTURE_RS["fixture.rs<br/>FixtureBuilder"]
    LIB_RS["lib.rs"]
    CORE["verilite-core"]
    SIM["verilite-sim"]
    BENCH_RS["benches/b2_b3.rs"]

    NIGHTLY --> RUST_EXE
    NIGHTLY --> CRITERION_BENCH
    NIGHTLY --> STARTUP_PY
    RUST_EXE --> BENCHMARK_RS
    BENCHMARK_RS --> LIB_RS
    BENCHMARK_RS --> FIXTURE_RS
    FIXTURE_RS --> CORE
    BENCHMARK_RS --> CORE
    CRITERION_BENCH --> BENCH_RS
    BENCH_RS --> BENCHMARK_RS
    BENCH_RS --> CORE
    BENCH_RS --> SIM
```

**图表来源**
- [nightly-performance.yml:24-66](file://.github/workflows/nightly-performance.yml#L24-L66)
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [lib.rs:1-5](file://verilite-tests/src/lib.rs#L1-L5)

**Section sources**
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)
- [lib.rs:1-5](file://verilite-tests/src/lib.rs#L1-L5)

## 性能注意事项

基准的可比较性依赖于**环境录制与采样策略的一致**，请牢记以下几点：

1. **环境必须随基线归档**：nightly 流程第一步就执行 `rustc --version`、`cargo --version`、CPU 名称/核数/线程数、物理内存总量并写入 `target/benchmark-environment.txt`，artifact 上传时一并保留。比对基线时必须先看环境是否匹配，否则 `change%` 不可信。
2. **预热不可省略**：`--warm-up-time 1` 是消除对象分配缓存与 JIT 冷启动抖动的必要设置；若本地缩短预热，会观察到 B2/B3 波动明显增大。
3. **B2 的批处理优于逐迭代 clone**：`BatchSize::SmallInput` 已在 harness 中固定，不要改为 `iter` 以免引入 extra clone 噪声。
4. **B3 使用固化 JSON**：不应在运行时重新生成 `b2.json` 来“凑”基线；若确实需要更新，应先运行对应 generator 并使 `committed_json_matches_the_generators` 测试通过。
5. **B4 依赖 GUI 消息泵**：由于需要等待可见 `Verilite` 窗口与 `WM_CLOSE` 成功派发，脚本内置了 10 秒进程超时与 5 秒关闭超时，在受限环境（无桌面会话）下可能失败。
6. **B5 受操作系统分页策略影响**：RSS 在不同 OS 内存压力下差异较大，适合做相对趋势观察而非绝对门限。
7. **Criterion 样本数为 10**：小样本分布估计偏宽，`change%` 小于 2%~5% 且 p-value 未达显著阈值时应视为“未确认的波动”，而非回归。

[无需来源，本节为通用指导]

## 故障排查指南

### 结果抖动常见原因与排查方向

| 现象 | 可能原因 | 排查动作 |
| --- | --- | --- |
| B2 单次间隔跨多个标准差 | 未预热或系统后台抢占 | 保持 `--warm-up-time 1`；确保没有其他进程持续占用磁盘/网络 |
| B3 抖动小于 B2 | B3 只有 JSON 反序列化，I/O 主导 | 关注磁盘缓存命中情况，必要时更换 SSD |
| B4 时间远高于 2000 ms | 首帧 UI 渲染延迟 / 字体加载慢 | 检查 `b4-windows-startup.csv` 中 `window_title` 与 `visible_at_utc` 是否一致；确认没有动画/主题初始化 |
| B5 RSS 跳变 | 页面回收率变化 | 查看同次 `environment.json` 的可用内存，做相对百分比变化而非绝对门限 |
| Criterion 报告 “no samples collected” | Criterion 二进制未构建或被忽略 | 确认 `cargo build --release -p verilite-tests --example runtime_bench` 与 `cargo bench ... --bench b2_b3 --no-run` 均已执行 |
| `committed_json_matches_the_generators` 失败 | 基准数据未同步 | 用 generator 重新生成 `data/b1.json`、`data/b2.json` 并提交 |
| B4 采样不足报 `MeasurementError` | `--samples < 5` 或未找到 `Verilite` 窗口 | 增加采样数并确认 GUI 环境变量已设置 |

### 回归判定规则

- **Change%**：`compare-to-base` 报告中同一指标的 change%，正值代表退化（更慢/更大）。
- **p-value**：Criterion 基于双尾检验评估“新均值与 base 均值来自同一分布”的原假设是否被拒绝；通常 p-value 小于 0.01 才认为回归显著，p 值介于 0.01～0.05 时为可疑，p 值大于 0.05 应视为无显著回归。
- **置信区间交叉**：base 与 new 的估计区间若无重叠，则基本可认定为真实变化。
- **综合决策建议**：只有 change% 超过业务门限（例如 5%）**且** p-value 足够小，才标记为需介入的回归；反之应归入噪声类别并在后续 nightly 中继续观测。

[无需来源，本节为通用解读原则]

### 常用命令与准则报告片段

- **本地预跑 B2/B3**：
  ```
  cargo bench -p verilite-tests --bench b2_b3 -- --measurement-time 5 --warm-up-time 1 --sample-size 10
  ```
  报告输出位于 `target/criterion/b2 simulation_10000 cycles/` 与 `target/criterion/b3 project load/` 目录下。

- **本地运行 B1/B5**：
  ```
  cargo run --release -p verilite-tests --example runtime_bench -- b1 target/b1.json
  cargo run --release -p verilite-tests --example runtime_bench -- b5 target/b5.json
  ```

- **本地启动 B4 测量（PowerShell）**：
  ```
  $env:VERILITE_STARTUP_OUTPUT = "$PWD\target\b4.json"
  .\target\release\verilite.exe
  ```

- **提交前的基准契约检查**：
  ```
  cargo test --package verilite-tests -- benches
  ```
  该分组会执行 `b1_has_the_required_shape`、`b2_has_the_required_pipeline_and_input_rate`、`committed_json_matches_the_generators`、`b2_lowers_and_advances`。

- **Nightly 完整流水线**：
  ```
  gh workflow run nightly-performance.yml
  ```
  成功后可从 Actions → Nightly performance 的 Artifact `nightly-performance-baselines` 下载 `b1.json`、`b4.json`、`b5.json`、`benchmark-environment.txt` 以及 `criterion/` 完整报告。

- **示例准则报告片段**（来自参考证据 `environment.json` / `summary.json` 同目录产物）：
  - `environment.json`：保存 rustc、cargo、CPU 与内存信息，用于判断基线可比性；
  - `summary.json`：汇总各基准的峰值与中位数，是回归判定的一手依据；
  - `commands.txt`：记录本次采集执行的原始命令序列，便于复现；
  - `b1-proxy.json`、`b3-proxy.json`、`b4-proxy.json`、`b5.json`：分别对应四个非 Criterion 基准的 JSON 结果。

**Section sources**
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)
- [benchmark.rs:317-410](file://verilite-tests/src/benchmark.rs#L317-L410)

## 结论

本项目的基准体系以 `verilite-tests` 为核心载体：`benchmark.rs` 通过一组稳定的常量尺寸构造 B1/B2 工程并用 `BenchmarkCounts::of` 建立可断言的拓扑不变式；`benches/b2_b3.rs` 作为 `harness = false` 的 Criterion harness，用 `BatchSize::SmallInput`、预热与 5 秒采样窗口固定测量范式；`tools/measure_windows_startup.py` 用 Windows API 精确捕捉可见窗口的到达时刻并输出中位数与分位。Nightly 流水线按“环境录制 → 构建 → B1 JSON → Criterion B2/B3 → B5 JSON → B4 JSON → 上传 artifact”的顺序串行执行，并以 `continue-on-error: true` 保证即便某一步失败仍能留存已有产物。

要判断一次变化是否为显著回归，应同时观察 `change%`、p-value 与估计区间的重叠情况；仅在 change% 超过业务门限且统计检验拒绝原假设时才采取行动。若结果出现抖动，优先检查预热时长、样本数量、环境记录、JSON 固化契约与 GUI 消息泵是否可达。新增基准时，只需在 `benchmark.rs` 补充模型与形状断言，在 `benches/b2_b3.rs` 注册 `bench_function`，并把 JSON 输入纳入 `committed_json_matches_the_generators` 的对比检查，即可自动被 nightly 流程采集归档。

[无需来源，本节为总结性内容]

## 附录

### 基准速查表

| 基准 | 入口 | 主要输入模型 | 输出产物 | 统计维度 |
| --- | --- | --- | --- | --- |
| B1 | `runtime_bench.exe b1` | `b1_project()`：100 Input / 100 Output / 100 Const / 200 Lut / 200 Dff / 200 Mux / 100 Submodule，2000 wires | `target/b1.json` | `BenchmarkCounts` + 节点/连线数 |
| B2 | `cargo bench b2_b3` | `lower_to_flat(b2_project())` + `b2_stimulus()` | `target/criterion/**/estimates.json` | 10000 cycles 仿真耗时 |
| B3 | `cargo bench b2_b3` | 固化 JSON `data/b2.json` | `target/criterion/**/estimates.json` | `Project::from_json` 耗时 |
| B4 | `runtime_bench.exe` + `VERILITE_STARTUP_OUTPUT` | 真实 `verilite.exe` 启动过程 | `target/b4.json` + CSV | 首次 UI 可见时间（中位数/分位） |
| B5 | `runtime_bench.exe b5` | 本机进程 | `target/b5.json` | RSS 驻留集大小 |

### 新增基准的接入清单

1. 在 `verilite-tests/src/benchmark.rs` 中新增尺寸常量与模型构造函数；
2. 用 `FixtureBuilder` 编写模型，并加入形状断言（如 `assert_eq!(BenchmarkCounts::of(&project), expected)`）；
3. 如需 JSON 输入，将其固化到 `benches/data/` 并由 `committed_json_matches_the_generators` 维护一致性；
4. 在 `benches/b2_b3.rs` 的 `benchmark(c: &mut Criterion)` 中用 `bench_function` 注册新基准；
5. 在 `.github/workflows/nightly-performance.yml` 中加入 `Measure ...` step 并将输出路径列入 `upload-artifact` 的 `path`；
6. 确认 `Cargo.toml` 的 `[dev-dependencies]` 仍包含 `criterion`，且 `[[bench]]` 条目已包含该文件。

[无需来源，本节为操作指引]