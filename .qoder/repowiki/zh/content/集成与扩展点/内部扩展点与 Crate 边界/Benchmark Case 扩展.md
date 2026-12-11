# Benchmark Case 扩展

<cite>
**本文档引用的文件**
- [b2_b3.rs](file://verilite-tests/benches/b2_b3.rs)
- [Cargo.toml（verilite-tests）](file://verilite-tests/Cargo.toml)
- [lib.rs（verilite-tests）](file://verilite-tests/src/lib.rs)
- [benchmark.rs（verilite-tests）](file://verilite-tests/src/benchmark.rs)
- [fixture.rs（verilite-tests）](file://verilite-tests/src/fixture.rs)
- [nightly-performance.yml](file://.github/workflows/nightly-performance.yml)
- [run_reference_acceptance.ps1](file://tools/run_reference_acceptance.ps1)
- [check_reference_evidence.py](file://tools/check_reference_evidence.py)
- [environment.json](file://evidence/reference/5ac3f81/environment.json)
- [summary.json](file://evidence/reference/5ac3f81/summary.json)
</cite>

## 目录
1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能注意事项](#性能注意事项)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)

## 简介

本文档面向希望在 `criterion` 基准套件中新增用例的开发者，给出从现有布局、基准函数参数含义、新建用例完整模板，到纳入 CI 以及结果归档与回归体系关系的端到端说明。仓库中已有的基准位于 `verilite-tests/benches/b2_b3.rs`，它同时覆盖 **B2 仿真（10000 周期）** 与 **B3 工程加载** 两条指标。所有基准由 `criterion_group!` / `criterion_main!` 宏注册，并通过 `verilite-tests/Cargo.toml` 中的 `[[bench]]` 段以 `harness = false` 暴露为可执行基准目标。

本文件的每一项设计决策均基于仓库源码直接证据：基准名称来源于 `.github/workflows/nightly-performance.yml` 与 `evidence/reference/*/criterion/` 下生成的报告目录名；激励加载来自 `simulator.rs` 提供的 `load_stimulus_vector` 接口（由 `SimConfig::default()` 配合使用）；证据归档路径来自 `nightly-performance.yml` 的 artifact 上传步骤与 `run_reference_acceptance.ps1` 的复制步骤；回归体系判定来自 `tools/check_reference_evidence.py` 对 `SHA256SUMS.txt` 的逐文件校验。

[无需来源标注：本节为总体介绍，不分析具体代码行]

## 项目结构

基准套件在 `verilite-tests` 包内部组织，采用 Rust 原生的“代码 + fixture 数据”分离风格：

| 路径 | 角色 | 关键内容 |
| --- | --- | --- |
| `verilite-tests/benches/b2_b3.rs` | 基准主程序 | 含 `Criterion::bench_function`、`iter_batched`、`black_box`、`criterion_group!` |
| `verilite-tests/benches/data/` | fixture 数据目录 | `data/b2.json`（由 `include_str!` 编译期嵌入） |
| `verilite-tests/src/benchmark.rs` | 基准工程与激励构造 | `b2_project()`、`b2_stimulus()`、`B2_CYCLES` 等常量 |
| `verilite-tests/src/fixture.rs` | 工程构建器 | `FixtureBuilder` 及辅助读写 fixture |
| `verilite-tests/Cargo.toml` | 基准目标声明 | `[[bench]] name = "b2_b3" harness = false` |
| `.github/workflows/nightly-performance.yml` | CI 入口 | 测量并上传 `target/criterion/` |
| `tools/run_reference_acceptance.ps1` | 参考机基准命令 | 执行 `cargo bench -p verilite-tests --bench b2_b3` |
| `evidence/reference/*/criterion/` | 基准报告存档 | `b2 simulation_10000 cycles/`、`b3 project load/` |

```mermaid
graph TB
    subgraph "基准源代码"
        BENCH["benches/b2_b3.rs<br/>基准入口"]
        BENCHMARK_RS["src/benchmark.rs<br/>b2_project / b2_stimulus / B2_CYCLES"]
        FIXTURE_RS["src/fixture.rs<br/>FixtureBuilder"]
    end

    subgraph "夹具数据"
        DATA_B2["benches/data/b2.json<br/>include_str 嵌入"]
        FIXEDIR["fixtures/export_roundtrip/*<br/>golden 夹具"]
    end

    subgraph "仿真核心"
        CORE["verilite-core<br/>Project / FlatNetlist / lower_to_flat"]
        SIM["verilite-sim<br/>Simulator / SimConfig / TimeCursor"]
    end

    subgraph "CI 与证据"
        NIGHTLY[".github/workflows/nightly-performance.yml"]
        POWERSHELL["tools/run_reference_acceptance.ps1"]
        CHECKER["tools/check_reference_evidence.py"]
        EVID["evidence/reference/*/criterion/"]
    end

    BENCH --> BENCHMARK_RS
    BENCH --> SIM
    BENCH --> CORE
    BENCHMARK_RS --> FIXTURE_RS
    BENCH --> DATA_B2
    NIGHTLY --> BENCH
    POWERSHELL --> BENCH
    BENCH --> EVID
    EVID --> CHECKER
```

**图表来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [benchmark.rs:1-410](file://verilite-tests/src/benchmark.rs#L1-L410)
- [Cargo.toml（verilite-tests）:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)

**节来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [Cargo.toml（verilite-tests）:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [lib.rs（verilite-tests）:1-5](file://verilite-tests/src/lib.rs#L1-L5)

## 核心组件

### 现有基准布局（`b2_b3.rs`）

`b2_b3.rs` 是整个基准套件的单一可执行入口，其职责清晰分层：

1. **顶层常量**：`const B2_JSON: &str = include_str!("data/b2.json");` 在编译期把 `benches/data/b2.json` 的内容嵌入二进制，用于 B3 项目加载基准，避免 I/O 抖动。
2. **`run_b2(...)` 工作函数**：接收一个扁平化的 netlist 与一份 StimulusVector，调用 `Simulator::new(netlist, SimConfig::default())` 启动仿真、`sim.load_stimulus_vector(stimulus)` 加载激励，然后按 `B2_CYCLES` 循环执行 `step_cycle()` 与 `drain_events()`，最终返回 `sim.time()` 作为本次迭代的度量值。
3. **`benchmark(c: &mut Criterion)`**：构造 `project` → `lower_to_flat(&project, project.root)` 得到 netlist → `b2_stimulus()` 得到激励；随后注册两个基准项：
   - `"B2 simulation/10000 cycles"`：使用 `iter_batched`，`setup` 闭包返回 `(netlist.clone(), stimulus.clone())`，并在 body 中通过 `black_box(run_b2(...))` 驱动步进。
   - `"B3 project load"`：使用 `iter` 直接对 `Project::from_json(B2_JSON).unwrap()` 计时。
4. **组与入口**：末尾调用 `criterion_group!(benches, benchmark);` 与 `criterion_main!(benches);` 完成注册与 `main` 生成。

`verilite-tests/src/lib.rs` 仅做模块聚合，将 `benchmark`、`fixture`、`roundtrip` 三个子模块公开，使基准可以直接 `use verilite_tests::benchmark::{...}` 引用 `b2_project` / `b2_stimulus` / `B2_CYCLES`。

**节来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [lib.rs（verilite-tests）:1-5](file://verilite-tests/src/lib.rs#L1-L5)

### `Criterion::bench_function` 参数详解

| 参数 | 取值示例 | 含义与作用 |
| --- | --- | --- |
| 基准名称 | `"B2 simulation/10000 cycles"`、`"B3 project load"` | 作为报告目录名与 JSON 键出现于 `target/criterion/<name>/`，同时也是 `summary.json` 中指标的命名字典前缀 |
| `iter_batched` | `b.iter_batched(setup, iter, BatchSize::SmallInput)` | `setup` 闭包负责准备被计时的输入。这里返回 `(netlist.clone(), stimulus.clone())`，确保每批迭代拿到各自独立的克隆对象，从而模拟真实调用方的持有语义。`BatchSize::SmallInput` 表示这些对象会被反复复用，避免 criterion 误判为“超大输入”而改变调度策略 |
| `BatchSize::SmallInput` | 同上 | 告知 criterion 该批输入体量小、生命周期内应重复使用，从而减少重复分配带来的噪声 |
| `iter` | `b.iter(|| black_box(Project::from_json(black_box(B2_JSON)).unwrap()))` | 直接对 `Project::from_json` 单次解析耗时计时；外层包裹 `black_box` 防止编译器将整个表达式优化掉 |

关键细节：**`Setup` 返回的是 tuple**。在 `(netlist.clone(), stimulus.clone())` 形式下，body 接收的解构形参是 `(netlist, stimulus)`，二者都是 `clone()` 产物，因此每个批次内不会被共享可变状态污染。这与只读 `iter`（如 B3）形成对比——后者不需要 `setup`，因为要计时的只是 `Project::from_json` 本身，JSON 字节已经在编译期嵌入。

**节来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [benchmark.rs:1-18](file://verilite-tests/src/benchmark.rs#L1-L18)

### 为什么需要对 `step_cycle()` / `drain_events()` 使用 `std::hint::black_box`

`run_b2` 中的循环体写成：

```
for _ in 0..B2_CYCLES {
    black_box(sim.step_cycle().unwrap());
    black_box(sim.drain_events());
}
```

原因有三：

1. **防止返回值被优化丢弃**。`step_cycle()` 的返回类型与 `drain_events()` 的返回值都不被 `run_b2` 消费（只有最外层的 `sim.time()` 被读取）。若不加 `black_box`，编译器可能认为循环体是“无副作用且结果未用”的死代码而整体消除或大幅缩减。
2. **防止循环被上提或重排**。criterion 会在不同配置间切换比较，`black_box` 向编译器传递“该表达式的求值是必要的边界点”这一信号，从而保证每次迭代都真正执行一次完整的 `step_cycle()` 与一次 `drain_events()`。
3. **保持两次调用的先后语义**。`step_cycle()` 必须先在 `drain_events()` 之前，否则事件队列的状态顺序将被破坏，基准虽然仍能跑通但测出的不再是正确的仿真步代价。

值得注意的是，`black_box` 的作用域严格限定在每个语句级别，而不是整个 for 块——这意味着 `run_b2` 自身的主体仍然会被 criterion 反复调用，循环展开与否由 `BlackBox` 的稳定性边界控制。

**节来源**
- [b2_b3.rs:11-20](file://verilite-tests/benches/b2_b3.rs#L11-L20)

## 架构总览

下图展示一次基准运行的完整链路：从 CI 触发，到 Cargo 构建基准二进制，再到 criterion 输出 HTML 报告与 JSON 估算数据，最后被归档到 `evidence/reference/` 供 `check_reference_evidence.py` 校验。

```mermaid
sequenceDiagram
    participant Human as "开发者"
    participant Cron as "nightly-performance.yml"
    participant Cargo as "cargo bench"
    participant Bench as "b2_b3 基准进程"
    participant Core as "verilite-core"
    participant Sim as "verilite-sim"
    participant FS as "文件系统 target/criterion/"
    participant Artifact as "GitHub Actions artifact"
    participant Checker as "check_reference_evidence.py"

    Human->>Cron: 提交 PR 或触发夜间任务
    Cron->>Cargo: cargo build --release -p verilite-tests --example runtime_bench
    Cron->>Cargo: cargo bench -p verilite-tests --bench b2_b3 --no-run
    Cron->>Cargo: cargo bench -p verilite-tests --bench b2_b3 -- --measurement-time 5 --warm-up-time 1 --sample-size 10
    Cargo->>Bench: 可执行基准进程
    Bench->>Core: lower_to_flat(&project, root)
    Bench->>Core: Project::from_json(B2_JSON)
    Bench->>Sim: Simulator::new(netlist, SimConfig::default())
    Bench->>Sim: load_stimulus_vector(stimulus)
    loop B2_CYCLES
        Bench->>Sim: step_cycle()
        Bench->>Sim: drain_events()
    end
    Bench->>Sim: time()
    Sim-->>Bench: TimeCursor
    Bench-->>FS: criterion JSON + index.html
    FS-->>Artifact: upload-artifact nightly-performance-baselines
    Artifact-->>Checker: evidence/reference/*/criterion/*
    Checker->>Checker: 校验 SHA256SUMS.txt 全部匹配
```

**图表来源**
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [check_reference_evidence.py:1-112](file://tools/check_reference_evidence.py#L1-L112)

**节来源**
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)
- [run_reference_acceptance.ps1:85-86](file://tools/run_reference_acceptance.ps1#L85-L86)
- [run_reference_acceptance.ps1:207-230](file://tools/run_reference_acceptance.ps1#L207-L230)

## 详细组件分析

### 基准函数参数与工作负载映射

```mermaid
flowchart TD
    Start(["benchmark(c) 入口"]) --> BuildProject["构建 Project<br/>b2_project()"]
    BuildProject --> Lower["lower_to_flat(project, root)"]
    BuildProject --> GenStimulus["b2_stimulus()"]
    Lower --> Netlist["FlatNetlist"]
    GenStimulus --> Stimulus["StimulusVector"]

    Netlist --> RegB2["注册基准项<br/>\"B2 simulation/10000 cycles\""]
    Stimulus --> RegB2
    Netlist --> RegB3["注册基准项<br/>\"B3 project load\""]

    RegB2 --> IterBatched["iter_batched<br/>setup 返回 (netlist, stimulus)<br/>BatchSize::SmallInput"]
    RegB3 --> IterFn["iter<br/>Project::from_json(B2_JSON)"]

    IterBatched --> RunB2["run_b2<br/>Simulator::new + load_stimulus_vector<br/>循环 step_cycle/drain_events"]
    RunB2 --> ReadTime["sim.time()"]

    IterFn --> LoadJson["Project::from_json<br/>包含编译期嵌入的 JSON"]

    ReadTime --> Report["写入 target/criterion/<name>/"]
    LoadJson --> Report
```

**图表来源**
- [b2_b3.rs:21-41](file://verilite-tests/benches/b2_b3.rs#L21-L41)

**节来源**
- [b2_b3.rs:21-41](file://verilite-tests/benches/b2_b3.rs#L21-L41)
- [benchmark.rs:10-18](file://verilite-tests/src/benchmark.rs#L10-L18)

### `run_b2` 时序

```mermaid
sequenceDiagram
    participant C as "criterion body"
    participant R as "run_b2"
    participant S as "Simulator"
    participant T as "TimeCursor"

    C->>R: 传入 (netlist, stimulus)
    R->>S: Simulator::new(netlist, SimConfig::default())
    S-->>R: Simulator
    R->>S: load_stimulus_vector(stimulus)
    loop i = 0 .. B2_CYCLES
        R->>S: step_cycle()
        R->>S: drain_events()
    end
    R->>S: time()
    S-->>T: TimeCursor
    T-->>C: 度量值
```

**图表来源**
- [b2_b3.rs:11-20](file://verilite-tests/benches/b2_b3.rs#L11-L20)

**节来源**
- [b2_b3.rs:11-20](file://verilite-tests/benches/b2_b3.rs#L11-L20)

### 工程与激励的生成机制

`verilite-tests/src/benchmark.rs` 定义了两条关键流水线：

| 组件 | 作用 | 关键符号 |
| --- | --- | --- |
| `BenchmarkCounts::of(&project)` | 统计 LUT/DFF/input/output/constant/submodule/clock 等节点数与 wire 数，用于断言“基准工程形状固定” | `B2_LUTS=200`、`B2_DFFS=200`、`B2_OPS=600`、`B2_INPUTS=10`、`B2_CYCLES=10_000` |
| `b2_project()` | 构造一个具有固定数量的 LUT/DFF/Mux/Submodule/Input/Output/Const 的工程，并写入位置布局 | `FixtureBuilder`、`PrimitiveParams` |
| `b2_stimulus()` | 生成长度为 `B2_CYCLES` 的 `StimulusVector`，每个事件的 `tick = cycle * 2`，端口轮询 `in0..in9` | `StimulusEvent`、`InstancePath` |

`b2_has_the_required_pipeline_and_input_rate` 单元测试会断言：`counts.luts == 200`、`counts.dffs == 200`、`counts.inputs == 10`、`counts.outputs == 1`、`counts.clocks == 1`，且 `vector.events.len() == B2_CYCLES`、`vector.events[cycle].tick == cycle * 2`。这保证了基准输入规模不变，从而使跨次测量的性能差异归因于实现变更而非工程抖动。

另外，`committed_json_matches_the_generators` 单元测试要求 `benches/data/b2.json` 与 `b2_project().to_json()` 的输出完全一致（忽略 `\r\n`），这正是 `include_str!("data/b2.json")` 能够稳定复现的原因。新增 fixture 时必须同步更新对应的 JSON 副本，否则该测试会失败。

**节来源**
- [benchmark.rs:1-410](file://verilite-tests/src/benchmark.rs#L1-L410)
- [fixture.rs:1-200](file://verilite-tests/src/fixture.rs#L1-L200)

### 新建用例的完整模板

按照仓库既定约定，新增基准用例请遵循以下步骤：

**第 1 步：目录与 fixture 约定**

- 基准代码放在 `verilite-tests/benches/` 下的 `.rs` 文件，文件名即基准目标名（`Cargo.toml` 中 `[[bench]] name` 与之对应）。
- 大型固定 JSON fixture 放入同目录的 `data/` 子目录（例如 `benches/data/b2.json`），由 `include_str!` 在编译期嵌入。
- 若在 `src/benchmark.rs` 中新增长工程构造函数，请在 `src/benchmark.rs` 的 `[cfg(test)]` 小节补充“形状断言”测试，并确保 `committed_json_matches_the_generators` 也覆盖该 fixture。

**第 2 步：基准目标注册**

在 `verilite-tests/Cargo.toml` 的 `[dev-dependencies]` 下确认 `criterion = "0.5"` 已存在，并添加/编辑：

```
[[bench]]
name = "b2_b3"       # 新用例时使用唯一名称，如 "my_case"
harness = false
```

`harness = false` 表示不使用 `cargo test` 自带测试 harness，而是直接使用 `criterion_main!` 提供的 `main`。这是基准二进制能被 `cargo bench` 直接定位的前提。

**第 3 步：基准代码骨架**

新增基准文件应遵循以下结构（给出占位形式，具体内容以现有 `b2_b3.rs` 为准）：

1. `use std::hint::black_box;`
2. 引入 `criterion::{criterion_group, criterion_main, BatchSize, Criterion}`；
3. 引入 `verilite_core::{lower_to_flat, Project}` 与 `verilite_sim::{SimConfig, Simulator, TimeCursor}`；
4. 若需要固定工程数据，用 `const FIXTURE_JSON: &str = include_str!("data/xxx.json");` 嵌入；
5. 编写工作函数，接受 `(netlist, stimulus)`，依次调用：
   - `Simulator::new(netlist, SimConfig::default()).unwrap()`
   - `sim.load_stimulus_vector(stimulus).unwrap()`
   - `for _ in 0..CYCLES { black_box(sim.step_cycle().unwrap()); black_box(sim.drain_events()); }`
   - `sim.time()` 作为返回值
6. 在 `benchmark(c: &mut Criterion)` 中先完成一次性的项目/网表/激励构造（不在循环内），再用 `c.bench_function("你的基准名", |b| ...)` 注册。
7. 使用 `iter_batched` 时，`setup` 返回 `|(netlist, stimulus)|`，body 中对返回值使用 `black_box`。
8. 使用 `iter` 时对裸表达式加 `black_box`，例如 `black_box(Project::from_json(FIXTURE_JSON).unwrap())`。
9. 末尾添加 `criterion_group!(benches, benchmark);` 与 `criterion_main!(benches);`。

**第 4 步：命名约定**

基准名称建议使用“场景描述/规模信息”的形式，例如：
- `"B2 simulation/10000 cycles"` —— 明确场景与周期数；
- `"B3 project load"` —— 明确操作类型。

该名称会直接变成 `target/criterion/<name>/base/`、`change/`、`new/` 目录以及 `report/index.html` 中的标签，因此不应包含特殊字符（斜杠 `/` 在当前实现中可作为分目录分隔出现，但建议优先保持可读性，避免过长）。

**节来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [Cargo.toml（verilite-tests）:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [benchmark.rs:340-410](file://verilite-tests/src/benchmark.rs#L340-L410)

### 纳入 CI：夜间性能任务

`.github/workflows/nightly-performance.yml` 定义了 `schedule: cron: "0 20 * * *"`（UTC 每日 20:00）与 `workflow_dispatch` 两种触发方式，运行矩阵为 `windows-latest`，超时 45 分钟，并启用 `continue-on-error: true` 以保证即使某个指标失败也不会中断后续指标采集。

关键步骤序列如下：

| 步骤 | 命令要点 | 产出 |
| --- | --- | --- |
| Record benchmark environment | `rustc --version`、`cargo --version`、CPU/内存信息查询 | `target/benchmark-environment.txt` |
| Build release application and runtime benchmarks | `cargo build --release --workspace`、`cargo build --release -p verilite-tests --example runtime_bench` | 发布版二进制与 `runtime_bench` |
| Build criterion benchmarks | `cargo bench -p verlite-tests --bench b2_b3 --no-run` | 预编译基准二进制（仅校验） |
| Measure B1 headless UI-pass proxy | `target/release/examples/runtime_bench.exe b1 target/b1.json` | `target/b1.json` |
| Measure B2 and B3 with criterion | `cargo bench -p verilite-tests --bench b2_b3 -- --measurement-time 5 --warm-up-time 1 --sample-size 10` | `target/criterion/` 目录 |
| Measure B5 process RSS | `target/release/examples/runtime_bench.exe b5 target/b5.json` | `target/b5.json` |
| Measure B4 main-to-first-UI proxy | 设置 `VERILITE_STARTUP_OUTPUT=target/b4.json` 后执行 `verilite.exe` | `target/b4.json` |
| Upload performance baselines | `actions/upload-artifact@v4`，`path` 包含 `target/b1.json`、`target/b4.json`、`target/b5.json`、`target/benchmark-environment.txt`、`target/criterion/` | GitHub Actions artifact `nightly-performance-baselines` |

注意其中三项指标（B1/B4/B5）通过 `runtime_bench` 可执行文件记录到 `target/*.json`，而 B2/B3 才走 criterion 的 `--bench b2_b3` 路径。所有产物在同一份 artifact 中打包上传。

**节来源**
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)

### 证据归档与回归校验

基准运行产生的 `target/criterion/` 目录会被上传为 artifact；在参考机上，`tools/run_reference_acceptance.ps1` 执行与夜间任务相同的基准命令，并将 `target/criterion` 递归复制到输出目录下，供下游脚本读取估算值：

- 第 85 行：`Copy-Item -LiteralPath target/criterion -Destination "$OutputDir/criterion" -Recurse`
- 第 207 行：`Invoke-Logged "cargo" @("bench", "-p", "verilite-tests", "--bench", "b2_b3", "--", "--measurement-time", "5", "--warm-up-time", "1", "--sample-size", "10")`
- 第 208 行：再次 `Copy-Item -LiteralPath (Join-Path $root "target/criterion") -Destination (Join-Path $output "criterion") -Recurse`
- 第 229–230 行：从 `<输出>/criterion/b2 simulation_10000 cycles/new/estimates.json` 与 `<输出>/criterion/b3 project load/new/estimates.json` 读取 JSON 并解析出基准估算值。

归档到 `evidence/reference/<commit>/criterion/` 后的基准报告需通过 `tools/check_reference_evidence.py` 校验。该脚本行为要点：

- 根目录常量 `REFERENCE = Path("evidence/reference")`；
- 搜索 `SHA256SUMS.txt` 清单，逐行用正则 `([0-9a-f]{64}) ([ *])(.+)` 解析条目；
- 要求清单不得包含 `\r`，必须为 ASCII；
- 检查路径安全（非绝对、不含 `..`、不含反斜杠、非空）；
- 去重校验同一 `name` 不得重复出现；
- 校验清单中每个条目指向的目标文件存在且 SHA-256 完全一致；
- 最后断言 `evidence/reference` 下**没有遗漏**任何未被 `SHA256SUMS.txt` 覆盖的文件（uncovered check）。

这意味着：任何新增的基准报告目录都必须加入该目录层级下的 `SHA256SUMS.txt`，否则 `check_reference_evidence.py` 会以 “holds files outside every SHA256SUMS.txt” 失败。

环境信息则统一收敛到 `evidence/reference/<commit>/environment.json`，其中记录了 `commit`、`os`、`cpu`（`Name`、`NumberOfCores`、`NumberOfLogicalProcessors`）、`total_physical_memory_gb`、`gpu`、`rustc`、`cargo`、`powershell`，以及布尔位 `matches_i5_12400` / `matches_16gb_class` / `matches_nfr_03` / `is_reference_machine` / `reference_basis`。

```mermaid
flowchart TD
    A["evidence/reference/<commit>/"] --> B["environment.json"]
    A --> C["summary.json"]
    A --> D["criterion/"]
    D --> D1["b2 simulation_10000 cycles/"]
    D --> D2["b3 project load/"]
    D1 --> D1a["base/estimates.json"]
    D1 --> D1b["new/estimates.json"]
    D1 --> D1c["report/index.html"]
    D2 --> D2a["base/estimates.json"]
    D2 --> D2b["new/estimates.json"]
    D2 --> D2c["report/index.html"]
    A --> E["SHA256SUMS.txt"]
    E --> V["check_reference_evidence.py<br/>逐项校验 hash、路径安全、无遗漏"]
    C --> H["human_signoff_complete / acceptance"]
```

**图表来源**
- [check_reference_evidence.py:1-112](file://tools/check_reference_evidence.py#L1-L112)
- [run_reference_acceptance.ps1:85-86](file://tools/run_reference_acceptance.ps1#L85-L86)
- [run_reference_acceptance.ps1:207-230](file://tools/run_reference_acceptance.ps1#L207-L230)
- [environment.json:1-26](file://evidence/reference/5ac3f81/environment.json#L1-L26)
- [summary.json:1-20](file://evidence/reference/5ac3f81/summary.json#L1-L20)

**节来源**
- [run_reference_acceptance.ps1:85-86](file://tools/run_reference_acceptance.ps1#L85-L86)
- [run_reference_acceptance.ps1:207-230](file://tools/run_reference_acceptance.ps1#L207-L230)
- [check_reference_evidence.py:1-112](file://tools/check_reference_evidence.py#L1-L112)
- [environment.json:1-26](file://evidence/reference/5ac3f81/environment.json#L1-L26)
- [summary.json:1-20](file://evidence/reference/5ac3f81/summary.json#L1-L20)

### 与回归/golden 体系的关系

基准套件与 `verilite-tests/tests/` 下的回归测试是两回事，分工明确：

| 维度 | 回归测试（`tests/`） | 基准套件（`benches/`） |
| --- | --- | --- |
| 目标 | 正确性：断言等价、golden 文本对齐、波形 CSV/VCD 比对 | 趋势：衡量性能是否恶化 |
| 断言方式 | `assert_eq!` / `assert!`，失败即 CI 失败 | 统计中位数/均值/置信区间，默认不阻断 |
| 典型数据 | `fixtures/waveform/*.golden.txt`、`*.verilite.csv`、`fixtures/export_roundtrip/**/xxx.json` | `benches/data/b2.json`、`B2_CYCLES` 常量 |
| 失败语义 | 功能缺陷，必须修复 | 回归告警，需判断是否为预期波动 |
| 相关工具 | `tools/check_golden.py`、`tools/check_waveform.py` | `tools/check_reference_evidence.py`（只校验证据一致性） |
| CI 入口 | `ci.yml` 中的常规 job | `nightly-performance.yml` 单独 job |

此外，`verilite-tests/src/benchmark.rs` 内的 `[cfg(test)] mod tests` 仍使用 `assert_eq!` 对基准工程的**拓扑形状**做确定性断言（LUT/DFF/inputs/outputs 数量、wire 数量、事件 tick 值、`Project::from_json` 往返一致性），这是把“工程规模不可变”这一事实当作回归测试的一部分，而不是让基准去判断数值对错。基准的“数字”只做观测，不做硬性阈值断言。

**节来源**
- [benchmark.rs:1-410](file://verilite-tests/src/benchmark.rs#L1-L410)
- [check_reference_evidence.py:1-112](file://tools/check_reference_evidence.py#L1-L112)

## 依赖关系分析

```mermaid
graph LR
    B2B3["benches/b2_b3.rs"] --> CR["Criterion"]
    B2B3 --> VC["verilite-core"]
    B2B3 --> VS["verilite-sim"]
    B2B3 --> VT["verilite-tests/benchmark"]
    B2B3 --> DATA["benches/data/b2.json"]
    VT --> FB["verilite-tests/fixture"]
    VT --> VC
    VT --> VS
    VT --> SERDE["serde_json"]
    CFG["verilite-tests/Cargo.toml"] --> B2B3
    CFG --> CR
    CI[".github/workflows/nightly-performance.yml"] --> B2B3
```

**图表来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [Cargo.toml（verilite-tests）:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)

耦合特征总结：

- **低层依赖集中**。基准程序自身非常薄，逻辑集中在 `verilite-core`（工程与扁平化）和 `verilite-sim`（仿真器、配置、时间游标）两处，符合单一责任原则。
- **夹具数据零 I/O**。`include_str!` 让 `b2.json` 成为二进制的一部分，规避了运行时路径问题与文件系统差异，这对跨机器的可重复度量至关重要。
- **基准与测试共用工厂**。`b2_project()` 与 `b2_stimulus()` 同时被基准程序和单元测试使用，保证基准输入与回归输入同源，降低“测的不是同一个东西”的风险。
- **CI 与参考机脚本双通道**。`nightly-performance.yml` 侧重采集与归档，`run_reference_acceptance.ps1` 侧重在参考机上重放并产出可直接对比的估算值。两者都走 `cargo bench -p verilite-tests --bench b2_b3` 这一条路，新增基准只需改一处。

**节来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [Cargo.toml（verilite-tests）:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)
- [run_reference_acceptance.ps1:207-230](file://tools/run_reference_acceptance.ps1#L207-L230)

## 性能注意事项

- **基准目标应足够重**。`B2_CYCLES = 10_000` 提供了足够的样本量。如果新基准的循环体过轻（例如只执行 1 次 `step_cycle`），criterion 的热身与采样噪声会被放大，导致结果抖动大。请参考 `--measurement-time`、`--warm-up-time`、`--sample-size` 这些 CLI 参数，在 `nightly-performance.yml` 中统一设定，不要为局部调试随意增大——否则与参考机上的基线不可比。
- **`small input` 语义必须准确**。`BatchSize::SmallInput` 只在输入确实小且应在批次内复用时才成立。如果你把一个巨型 netlist 放进 `setup` 并重复 clone，应改用 `BatchSize::LargeInput`，否则会误导 criterion 的调度。
- **`black_box` 粒度要精准**。只包装确有必要保活的部分。对 `step_cycle()` 与 `drain_events()` 的逐语句包裹能保证循环不被删除；不要把整段 `for` 整体包进 `black_box`，那样会损失 criterion 对每次迭代的粒度计量。
- **不要在基准里打印日志或做随机初始化**。它们会混入测量窗口，造成显著抖动。
- **硬件环境差异会被记录**。`environment.json` 的 CPU、内存、GPU 字段与 `summary.json` 中的 `within_budget` 标记共同决定某次偏差是否可解释。遇到结果漂移，先看 `environment.json` 再下结论。

[无需来源标注：本节为通用指导]

## 故障排查指南

| 症状 | 可能原因 | 排查方向 |
| --- | --- | --- |
| 结果抖动大 | 循环过轻、系统后台负载高、热身不足 | 增大 `B2_CYCLES` 级规模；核对 `--measurement-time/--warm-up-time/--sample-size` 是否与参考机一致 |
| 基准无意义/结果为 0 或被优化掉 | `black_box` 误用或未使用，导致 `step_cycle()` 返回值被丢弃 | 确认 `step_cycle()` 与 `drain_events()` 的调用都被 `black_box` 包裹；确认 `run_b2` 的返回值被 `black_box(run_b2(...))` 读取 |
| fixture 缺失 | `benches/data/b2.json` 未随修改提交 | 检查 `committed_json_matches_the_generators` 是否报出哈希不一致；重新生成 fixture 并同步 JSON |
| `cargo bench` 找不到目标 | 未在 `Cargo.toml` 中注册 `[[bench]]`，或 `harness` 不是 `false` | 核对 `[[bench]] name` 与 `harness = false` |
| 夜间任务失败 | CPU 资源不足、timeout 45 分钟超限、某个指标抛错但 `continue-on-error: true` 继续收集其他指标 | 查看 `target/benchmark-environment.txt` 中的 `NumberOfCores`/`NumberOfLogicalProcessors`，并逐个步骤日志定位失败的 stage |
| 证据校验失败 | 新增了基准报告目录但未更新 `SHA256SUMS.txt`，或换行符使用了 CRLF | `check_reference_evidence.py` 会报 “must use LF line endings” 或 “holds files outside every SHA256SUMS.txt” |
| `environment.json` 与历史不一致 | 机器规格变化（CPU/GPU/内存） | 对照 `environment.json` 中 `matches_i5_12400`、`is_reference_machine`、`po_approved_reference_deviation` 字段；参考机需满足 `PO-approved deviation` 前提才可作为正式基准 |

**节来源**
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)
- [benchmark.rs:1-18](file://verilite-tests/src/benchmark.rs#L1-L18)
- [benchmark.rs:340-410](file://verilite-tests/src/benchmark.rs#L340-L410)
- [check_reference_evidence.py:1-112](file://tools/check_reference_evidence.py#L1-L112)
- [environment.json:1-26](file://evidence/reference/5ac3f81/environment.json#L1-L26)

## 结论

`verilite-tests` 的基准套件遵循一条清晰的可扩展路径：**代码与 fixture 分离、`include_str!` 嵌入固定数据、`Simulator::new + load_stimulus_vector + step_cycle/drain_events` 的标准三步、`criterion_group!` 宏注册、`cargo bench` 单入口进入 CI**。新增用例的核心动作是四点：在 `benches/` 下建立文件、在 `benches/data/` 下放置 fixture、用 `IterBatched` 正确传递 `(netlist, stimulus)` 并以 `black_box` 保活、在 `Cargo.toml` 中注册 `harness = false` 的基准目标。

理解这一点后，其余事项都可按图索骥：基准名称决定 `evidence/reference/*/criterion/<name>/` 的结构；`nightly-performance.yml` 的测量命令行决定了报告粒度；`run_reference_acceptance.ps1` 决定参考机上的重放流程；`check_reference_evidence.py` 决定归档内容如何被强制校验。基准本身承担**性能趋势跟踪**的角色，而正确性与 golden 对齐仍由 `tests/` 与 `check_golden.py` / `check_waveform.py` 负责，两者互补但不互相替代。

[无需来源标注：本节为总结性陈述]