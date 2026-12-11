# verilite-tests 详解

<cite>
**本文档引用的文件**
- [Cargo.toml](file://verilite-tests/Cargo.toml)
- [lib.rs](file://verilite-tests/src/lib.rs)
- [fixture.rs](file://verilite-tests/src/fixture.rs)
- [benchmark.rs](file://verilite-tests/src/benchmark.rs)
- [roundtrip.rs](file://verilite-tests/src/roundtrip.rs)
- [b2_b3.rs](file://verilite-tests/benches/b2_b3.rs)
- [runtime_bench.rs](file://verilite-tests/examples/runtime_bench.rs)
- [generate_roundtrip_fixtures.rs](file://verilite-tests/examples/generate_roundtrip_fixtures.rs)
- [fuzz.rs](file://verilite-tests/src/bin/fuzz.rs)
- [generate_benchmarks.rs](file://verilite-tests/src/bin/generate_benchmarks.rs)
- [t3_20_roundtrip_suite.rs](file://verilite-tests/tests/t3_20_roundtrip_suite.rs)
- [phase1a_counter.rs](file://verilite-tests/tests/phase1a_counter.rs)
- [t3_17_roundtrip.rs](file://verilite-tests/tests/t3_17_roundtrip.rs)
- [t4_05_golden.rs](file://verilite-tests/tests/t4_05_golden.rs)
</cite>

## 目录

1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心-components)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能考量](#性能考量)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)
10. [附录：本地复现与新增夹具步骤](#附录本地复现与新增夹具步骤)

## 简介

`verilite-tests` 是一个不对外发布的测试 crate，只通过 workspace 的 `path` 依赖被同级 crate 引用。它的职责是把 Verilite 的工程建模能力、导出能力、前端导入能力和仿真能力串起来，形成三类证据：

1. **回归套件**：从 `Project` 图或外部 `.v` / `.json` 出发，验证降级、仿真、波形和结构等价性。
2. **互逆验证**：把 `fixtures/export_roundtrip` 下的电路 JSON 重新导入并导出，断言两次导入得到的工程结构等价。
3. **基准与模糊测试**：生成 B1–B5 规模工程，采集仿真、UI 帧率和 RSS 等指标，并对 parser 与编辑器 API 做有界模糊驱动。

它不是运行时依赖，而是“测试工具 + 固定用例 + 证据产物”的统一仓库。

## 项目结构

crate 的目录组织遵循“源层按职责分文件、用例按任务阶段命名、golden 数据按用途分目录”的模式：

| 路径 | 作用 |
|---|---|
| `src/lib.rs` | 暴露 `benchmark`、`fixture`、`roundtrip` 三个公共模块，不暴露二进制。 |
| `src/fixture.rs` | `FixtureBuilder` 建图函数、`StructuralFixture`、`structural_fixtures`、`lut_fixtures`、JSON fixture 读写。 |
| `src/benchmark.rs` | B1–B5 工程构造器和规模常量。 |
| `src/roundtrip.rs` | “导入 → 导出 → 回导入 → 结构比对”互逆协议。 |
| `tests/` | phase0、phase1a、t2/t3/t4 系列回归用例。 |
| `benches/` | Criterion benchmark，当前为 b2_b3。 |
| `examples/` | 运行时基准 `runtime_bench.rs` 与 fixture 生成器入口。 |
| `src/bin/` | fuzz 驱动与 json 固定工程生成命令。 |
| `fixtures/export_roundtrip` | roundtrip 用的 30+ 组 JSON。 |
| `fixtures/waveform` 与 `fixtures/verilog` | golden 波形表、激励、被测 verilog。 |

```mermaid
graph TB
    A["verilite-core<br/>Project / CircuitGraph"]
    B["verilite-sim<br/>Simulator"]
    C["verilite-frontend<br/>import"]
    D["verilite-emit<br/>emit"]
    E["verilite-tests<br/>fixture / benchmark / roundtrip"]
    F["tests/<br/>phase0 ~ t4"]
    G["benches/b2_b3"]
    H["examples/runtime_bench"]
    I["src/bin/fuzz"]
    J["src/bin/generate_benchmarks"]
    K["fixtures/export_roundtrip/*.json"]

    A --> E
    B --> E
    C --> E
    D --> E
    E --> F
    E --> G
    E --> H
    E --> I
    E --> J
    E --> K
```

**图表来源**
- [lib.rs:1-5](file://verilite-tests/src/lib.rs#L1-L5)
- [Cargo.toml:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [runtime_bench.rs:1-20](file://verilite-tests/examples/runtime_bench.rs#L1-L20)
- [fuzz.rs:1-20](file://verilite-tests/src/bin/fuzz.rs#L1-L20)
- [generate_benchmarks.rs:1-17](file://verilite-tests/src/bin/generate_benchmarks.rs#L1-L17)

**章节来源**
- [Cargo.toml:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [lib.rs:1-5](file://verilite-tests/src/lib.rs#L1-L5)

## 核心组件

### lib.rs 门面

`lib.rs` 只做三件事：声明包描述、设置 `publish = false`、把内部模块提升为 `pub mod`。所有测试代码都通过 `verilite_tests::fixture`、`verilite_tests::benchmark`、`verilite_tests::roundtrip` 使用，而不是直接引用 `src/` 下文件。

**章节来源**
- [lib.rs:1-5](file://verilite-tests/src/lib.rs#L1-L5)

### FixtureBuilder：程序化电路脚手架

`FixtureBuilder` 是大部分 golden circuit 的共同起点。它维护一个 `Project`，并提供：

- `new(root_name)` 创建根图。
- `add_graph(name)` 注册子图并返回 `GraphId`。
- `node(node_kind, name, params)` 建立带端口 spec 的节点。
- `node_with_widths(...)` 在端口规格生成后修改位宽。
- `boundary(kind, name, port_kind, width)` 建立 input/output 边界。
- `out_port(...)` / `input_port(...)` 查端点。
- `connect_ports(...)` / `connect(...)` 连线。
- `build()` 输出不可变 `Project`。

这种设计让每个 golden circuit 只需声明“有哪些节点、连到哪些输入”，而不用手工维护 `next_node_id`、`next_port_id`、`next_wire_id` 和 name index。

**章节来源**
- [fixture.rs:1-150](file://verilite-tests/src/fixture.rs#L1-L150)

### fixture_path、write_fixture 与 StructuralFixture

- `fixture_path(kind, name)` 基于 `CARGO_MANIFEST_DIR` 定位 `fixtures/export_roundtrip/<kind>/<name>.json`。
- `write_fixture(kind, name, project)` 用于手动写入 fixture。
- `StructuralFixture { kind, name, project }` 表示一组“行为主题 + 具体实例”。
- `structural_fixtures()` 输出 Add、Sub、And、Or、Xor、Not、LogicNot、Mux、Slice、Concat、Resize（zero extend / truncate）、Mul、Shl、Shr、Eq、Neq、Lt、Le、Gt、Ge、Dff（6 种），以及 Input、Output、Const、Submodule 等。
- `lut_fixtures()` 输出 3 个 LUT 场景。
- `write_structural_fixtures()` 与 `write_lut_fixtures()` 会把当前内存 project 序列化为磁盘 fixture。

**章节来源**
- [fixture.rs:150-177](file://verilite-tests/src/fixture.rs#L150-L177)
- [fixture.rs:177-288](file://verilite-tests/src/fixture.rs#L177-L288)
- [fixture.rs:288-329](file://verilite-tests/src/fixture.rs#L288-L329)
- [fixture.rs:329-430](file://verilite-tests/src/fixture.rs#L329-L430)
- [fixture.rs:430-552](file://verilite-tests/src/fixture.rs#L430-L552)

### BenchmarkCounts：工程指标统计

`BenchmarkCounts::of(project)` 只扫描 root graph 的 nodes，按 `NodeKind` 分类累加：

| 字段 | 计数对象 |
|---|---|
| `nodes` | 根图节点数 |
| `wires` | 根图网线数 |
| `inputs` / `outputs` / `constants` / `clocks` | Input / Output / Const / Clock |
| `submodules` | Submodule |
| `luts` | Lut |
| `dffs` | Dff |
| `p0_ops` | Add、Sub、And、Or、Xor、Not、LogicNot、Mux、Slice、Concat、Resize |

`Mul`、`Shl`、`Shr`、Eq/Neq/Lt/Le/Gt/Ge、Bram、Dsp、Reset、Enable 属于 p0 之后或独立操作数，不计入 `p0_ops`。这是理解 B2 规模参数的关键：`B2_LUTS=200`、`B2_DFFS=200`、`B2_OPS=600`、`B2_INPUTS=10`。

**章节来源**
- [benchmark.rs:1-80](file://verilite-tests/src/benchmark.rs#L1-L80)

## 架构总览

下面这张图把 crate 内的主要数据流与校验点串起来。

```mermaid
flowchart TD
    A["fixture.rs<br/>FixtureBuilder / fixtures()"]
    B["benchmark.rs<br/>b1_project / b2_project"]
    C["export_roundtrip/*.json"]
    D["roundtrip.rs<br/>load_fixture / export_and_import"]
    E["emit<br/>Project → Verilog"]
    F["import<br/>Verilog → LoadedProject"]
    G["graphs_equivalent<br/>结构比对"]
    H["Phase0 / Phase1a / T2-T4 tests"]
    I["benches/b2_b3.rs"]
    J["examples/runtime_bench.rs"]

    A --> H
    B --> I
    B --> J
    C --> D
    A --> C
    D --> E
    E --> F
    F --> G
    G --> H
    G --> I
```

**图表来源**
- [fixture.rs:177-288](file://verilite-tests/src/fixture.rs#L177-L288)
- [benchmark.rs:1-80](file://verilite-tests/src/benchmark.rs#L1-L80)
- [roundtrip.rs:1-80](file://verilite-tests/src/roundtrip.rs#L1-L80)
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)
- [runtime_bench.rs:1-20](file://verilite-tests/examples/runtime_bench.rs#L1-L20)

## 详细组件分析

### Golden fixture 加载方式

`fixture.rs` 中的 golden fixture 有两套加载入口：

1. **JSON fixture**：`fixture_path(kind, name)` 拼接 `fixtures/export_roundtrip/<kind>/<name>.json`。`roundtrip::load_fixture` 负责读文件、`Project::from_json`、错误时打印路径；`assert_output_copy` 则用字节比较保证 Input 与 Output 的 `pass_through.json` 完全一致。
2. **结构性 fixture**：`structural_fixtures()` 和 `lut_fixtures()` 直接在内存中构建 `Project`，并通过 `StructuralFixture` 暴露 `(kind, name, project)` 三元组。

`StructuralFixture` 的三个字段都是 stable 引用 + 值类型拷贝，因此可以被 `t3_20_roundtrip_suite` 安全地收集、去重、序列化。

```mermaid
classDiagram
    class FixtureBuilder {
        -project Project
        +new(root_name)
        +add_graph(name) GraphId
        +node(graph, kind, name, params) NodeId
        +node_with_widths(graph, kind, name, params, adjust) NodeId
        +boundary(graph, kind, name, port_kind, width) NodeId
        +out_port(graph, node) PortId
        +input_port(graph, node, index) PortId
        +connect_ports(graph, from, to) WireId
        +connect(graph, from, to, input_index) WireId
        +build() Project
    }

    class StructuralFixture {
        +kind str
        +name str
        +project Project
    }

    class RoundtripLoader {
        +load_fixture(kind, name) Project
        +assert_output_copy(input_kind, output_kind, name)
        +assert_project_json_stable(project)
        +export_and_import(project) LoadedProject
        +assert_round_trip(project) LoadedProject
        +assert_projects_equivalent(left, right)
        +projects_equivalent(left, right) bool
    }

    FixtureBuilder --> Project : "构建"
    RoundtripLoader --> FixtureBuilder : "可选使用"
    RoundtripLoader --> StructuralFixture : "可遍历"
```

**图表来源**
- [fixture.rs:1-150](file://verilite-tests/src/fixture.rs#L1-L150)
- [fixture.rs:150-288](file://verilite-tests/src/fixture.rs#L150-L288)
- [roundtrip.rs:1-80](file://verilite-tests/src/roundtrip.rs#L1-L80)

**章节来源**
- [fixture.rs:150-177](file://verilite-tests/src/fixture.rs#L150-L177)
- [roundtrip.rs:1-80](file://verilite-tests/src/roundtrip.rs#L1-L80)

### 回归套件：T2/T3/T4 命名约定

`tests/` 下的用例使用明确的前缀表达任务阶段：

| 前缀 | 含义 | 示例 |
|---|---|---|
| `phase1a_counter.rs` | 阶段 1a 验收，计数器端到端仿真 | 4 位加法计数器、双实例、异步复位 |
| `t2_XX_*.rs` | T2 阶段：resize、import 等 | `t2_06_resize.rs`、`t2_07_import.rs` |
| `t3_01_emit.rs` | T3 第一阶段：emit 输出稳定性 | emit 重复性、结构等价 |
| `t3_10_acceptance.rs` | T3 验收 | acceptance 用例集合 |
| `t3_14_dff.rs` | T3 DFF 阶段 | 时钟沿、复位初值 |
| `t3_16_submodule.rs` | T3 submodule | 子图连通与层级 |
| `t3_17_roundtrip.rs` | T3 单组 roundtrip 验证 | Input pass through |
| `t3_18_structural.rs` | T3 structural | 全结构 fixture |
| `t3_19_lut.rs` | T3 lut | LUT table 等价 |
| `t3_20_roundtrip_suite.rs` | T3 清单对账 | 34 个 source、35 个 disk file、26 个 subject kind |
| `t4_01_behavior.rs` | T4 behavior | bram、延迟等 |
| `t4_03_stimulus_vector.rs` | T4 stimulus vector | vvec 解析 |
| `t4_05_behavior.rs` | T4 波形行为用例 | 共享 stimuli 的行为 suite |
| `t4_05_golden.rs` | T4 golden regression | V1–V5 与 golden.txt 对齐 |

命名要点：

- 文件名用小写英文短横线。
- `tN_MM_*` 中 N 是任务，MM 是序号。
- 测试用例本身用自然语言名字，例如 `v1_half_adder_matches_golden_table`。
- `phase1a_counter` 没有 `t` 前缀，因为它位于 T1/T1a 的早期验收位置。

`phase1a_counter.rs` 最典型地体现了“只验跨 crate 契约”的设计意图：它不复制 `verilite-sim` 内核契约测试，而是从图开始走 `lower_to_flat`，重点验证降级后的实例路径、多实例状态隔离、Clock 边界降效范围和复位归零。期望值来自 `fixtures/waveform/counter4.golden.txt`，与同目录 `counter4.v` 的 testbench 行对应。

**章节来源**
- [t3_20_roundtrip_suite.rs:1-100](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L1-L100)
- [phase1a_counter.rs:1-130](file://verilite-tests/tests/phase1a_counter.rs#L1-L130)
- [t4_05_golden.rs:1-60](file://verilite-tests/tests/t4_05_golden.rs#L1-L60)

### 互逆验证 roundtrip.rs

`roundtrip.rs` 的核心流程是：

```mermaid
sequenceDiagram
    participant Test as "t3_20_roundtrip_suite / t3_17_roundtrip"
    participant Loader as "roundtrip::load_fixture"
    participant Export as "verilite_emit::emit"
    participant Disk as "临时 .v"
    participant Import as "verilite_frontend::import"
    participant Eq as "graphs_equivalent"

    Test->>Loader: load_fixture("Input", "pass_through")
    Loader-->>Test: Project
    Test->>Export: emit(project, root)
    Export-->>Disk: Verilog 文本
    Test->>Import: import(临时 .v)
    Import-->>Test: LoadedProject
    Test->>Eq: assert_projects_equivalent(original, loaded.project)
    Eq-->>Test: true or panic
```

该模块提供的关键函数如下：

| 函数 | 行为 |
|---|---|
| `load_fixture` | 读取 fixture JSON 并反序列化为 `Project`，失败时携带路径。 |
| `assert_output_copy` | 字节级比较输入和输出 fixture。 |
| `assert_project_json_stable` | save/load/save 三次结果字节一致。 |
| `export_and_import` | emit → 临时文件 → import → 删除临时文件；要求无 `Severity::Error`。 |
| `assert_round_trip` | 包装 `export_and_import` 并调用结构等价判断。 |
| `projects_equivalent` | 先对比可达图数量，再逐图匹配名称。 |
| `graphs_equivalent` | 深度优先匹配节点候选，然后回溯选择使 wires_match 成立的双射。 |
| `reachable_graphs` | 自根图 BFS 收集 Submodule 引用的子图。 |

需要注意实现细节：`export_and_import` 使用原子计数器生成 `/tmp/verilite-roundtrip-<id>-<pid>.v`，并用 `Ordering::Relaxed`；每次运行结束后会 `std::fs::remove_file`，但异常分支可能留下残留。`graphs_equivalent` 使用 `(GraphId, GraphId)` 栈避免循环比较，并在节点数、端口数、网线数不一致时快速判否。

`load_fixture` 的 `panic!` 会在 fixture 缺失时立即失败；这有利于 CI 尽早发现 `cargo run --example generate_roundtrip_fixtures` 漏写的 fixture。

**章节来源**
- [roundtrip.rs:1-80](file://verilite-tests/src/roundtrip.rs#L1-L80)
- [roundtrip.rs:80-200](file://verilite-tests/src/roundtrip.rs#L80-L200)
- [t3_20_roundtrip_suite.rs:1-150](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L1-L150)

### roundtrip JSON 清单：26 个主体与 35 个磁盘条目

`t3_20_roundtrip_suite` 中的 `catalog_has_exactly_34_distinct_sources_and_35_disk_files` 是整个 roundtrip 套件最重要的元数据守卫：

| 维度 | 断言 |
|---|---|
| `structural_fixtures()` 长度 | 31 |
| `lut_fixtures()` 长度 | 3 |
| 合起来 fixtures 数量 | 34 |
| 唯一 `(kind, name)` 二元组 | 34 |
| 唯一 `to_json()` 字符串 | 34 |
| Input/pass_through ↔ Output/pass_through | 字节相同 |
| 磁盘 `.json` 总数 | 35 |
| 不含 Count 的主题 | Clock / Reset / Enable / Bram / Dsp |
| 应存在的 26 个主体 | Add、Sub、And、Or、Xor、Not、LogicNot、Mux、Slice、Concat、Resize(2)、Mul、Shl、Shr、Eq、Neq、Lt、Le、Gt、Ge、Dff(6)、Input、Output、Const、Submodule(2)、Lut(3)、Xor |

其中 Input/Output 共用 `pass_through`，Lut 有 3 个 JSON，Resize 有 `resize_zero_extend` 和 `resize_truncate`，Dff 有 6 个组合，Submodule 有 `submodule_basic` 和 `submodule_clock`。因此源码 fixture 是 34，加上 `Output/pass_through.json` 共 35 个磁盘文件。

如果新增一个 JSON，必须同时更新 `structural_fixtures()`（或 `lut_fixtures()`）及其对数量、subject set 与磁盘集合的断言；否则这条测试会最先失败。

**章节来源**
- [t3_20_roundtrip_suite.rs:100-200](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L100-L200)
- [fixture.rs:177-288](file://verilite-tests/src/fixture.rs#L177-L288)

### 基准：B1–B5 指标与 Criterion

#### 基准工厂

`benchmark.rs` 定义 B1–B5 的参数和构造器：

- B1：约 1000 节点、2000 网线的 UI proxy 负载。
- B2：200 个 LUT、200 个 DFF、600 个 p0 级 ops、10 个输入、10000 周期。
- B3：以 B2 JSON 作为项目载入基准。
- B4、B5：由 `examples/runtime_bench.rs` 与 `RssSampler` 覆盖。

`b2_project()` 构造了一个包含子图 child、100 inputs、100 outputs、100 constants、200 luts、200 dffs、200 muxs 和 100 submodules 的顶层工程，并把 sources 依次连接到 destinations，最后用 `assert_eq!(destinations.len(), 1400)` 兜住连接数。

**章节来源**
- [benchmark.rs:1-80](file://verilite-tests/src/benchmark.rs#L1-L80)
- [benchmark.rs:80-200](file://verilite-tests/src/benchmark.rs#L80-L200)

#### benches/b2_b3.rs

b2_b3 使用 Criterion 0.5，开启 `harness = false`，主 benchmark 注册两个项：

| 基准名 | 内容 |
|---|---|
| `B2 simulation/10000 cycles` | 从 `b2_project` 得到 `FlatNetlist`，加载 `b2_stimulus`，循环 10000 次 `step_cycle` + `drain_events`，使用 `BatchSize::SmallInput`。 |
| `B3 project load` | 从 `include_str!("data/b2.json")` 反复执行 `Project::from_json`。 |

`.json` 文件通过 `benches/data/b2.json` 提供，由 `src/bin/generate_benchmarks.rs` 写出。`black_box` 用来阻断编译器对返回值及中间变量的过度优化。

```mermaid
flowchart TD
    Start(["cargo bench --bench b2_b3"]) --> Gen["Project::from_json<br/>或 b2_project + lower_to_flat"]
    Gen --> Sim["Simulator::new / step_cycle"]
    Sim --> Drain["drain_events"]
    Drain --> Cycle{"10000 周期完成?"}
    Cycle -->|否| Sim
    Cycle -->|是| Report["Criterion 输出 estimates / sample / tukey"]
```

**图表来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)

**章节来源**
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)

#### examples/runtime_bench.rs

这个 example 面向实际 Rust application runtime，接收参数 `<b1>|<b3>|<b5>` 和可选输出路径，默认写入 `target/runtime-b1.json` 等。

| 模式 | 关键指标 |
|---|---|
| `b1` | `FrameMeter` 均值/指数移动平均/峰值、16ms 预算、drop over 10ms、LOD at 100%/50%、滚动帧率。 |
| `b3` | project JSON parse ms、gui construct ms、first frame ms、second frame ms、1000ms 预算。 |
| `b5` | baseline RSS、RSS after load、RSS after run、peak sampled RSS、500 MiB limit、connected signals、signals at capacity、max changes、total change points、final cycle。 |

`run_b1` 先 `settle` 60 帧，再用 1000 步 wheel zoom 收敛到目标 scale；随后在无滚动、zoom to 0.5、scroll 三种条件下各测 `B1_FRAMES_PER_PHASE` 帧。`run_b5` 用 `RssSampler` 采样系统进程 RSS，`history_stats` 对 netlist 的 ports → signals 去重后查 waveform history，并断言至少有一个信号达到 10000 点容量。

命令行用法形如：

- `cargo run --example runtime_bench b1 target/my-b1.json`
- `cargo run --example runtime_bench b3`
- `cargo run --example runtime_bench b5 target/runtime-b5.json`

未知基准名会 panic。

**章节来源**
- [runtime_bench.rs:1-200](file://verilite-tests/examples/runtime_bench.rs#L1-L200)
- [runtime_bench.rs:200-254](file://verilite-tests/examples/runtime_bench.rs#L200-L254)

### Fuzz：parser/editor 60s 轮询

`src/bin/fuzz.rs` 是一个 bounded black-box driver，支持两个目标：

- `Target::Parser`：向 `verilite_frontend::import` 喂随机或种子变异后的 Verilog。
- `Target::Graph`：对 `GraphEditor` / `Project` API 施加随机编辑操作。
- `Target::Both`：奇偶迭代交替执行 parser 与 graph case。

配置解析逻辑：

| 参数 | 默认值 | 说明 |
|---|---|---|
| `--seed` | `0x4e495246_5a495449` | PRNG seed |
| `--seconds` | `60` | 最大轮询秒数 |
| `--iterations` | `None` | 可选上限迭代次数 |
| `--target` | `both` | `parser` / `graph` / `both` |
| `--help` / `-h` | 显示用法 |

PRNG 使用 xorshift + mul 组合，`below(limit)` 对 limit=0 特判返回 0；`chance(denominator)` 使用 `is_multiple_of` 做 1/denominator 概率。`parser_input` 以四分之一概率复用 `PARSER_SEEDS`，再以字符插入/随机 byte 的方式变异，最长不超过 4096 byte。Fuzzer 每轮都会写 `current_fuzz_case` 记录最新种子、迭代号和 target，结束时清理并打印 summary。

```mermaid
flowchart TD
    Parse(["解析命令行"]) --> Loop{"seconds > 0 且 iterations 未达上限?"}
    Loop -->|否| Summary(["输出 summary 并退出"])
    Loop -->|是| Select["选定 parser/graph/both"]
    Select --> Write["写入 current_fuzz_case"]
    Write --> Run{"target"}
    Run -->|parser| ParserCase["run_parser_case"]
    Run -->|graph| GraphCase["run_graph_case"]
    ParserCase --> Next["iteration++"]
    GraphCase --> Next
    Next --> Loop
```

**图表来源**
- [fuzz.rs:1-120](file://verilite-tests/src/bin/fuzz.rs#L1-L120)
- [fuzz.rs:690-767](file://verilite-tests/src/bin/fuzz.rs#L690-L767)

**章节来源**
- [fuzz.rs:1-120](file://verilite-tests/src/bin/fuzz.rs#L1-L120)
- [fuzz.rs:690-767](file://verilite-tests/src/bin/fuzz.rs#L690-L767)

### generate_benchmarks.rs

这是一个小工具 binary，仅做一件事：调用 `b1_project()` 与 `b2_project()`，用 `Project::to_json()` 写出 `benches/data/b1.json` 和 `benches/data/b2.json`。它通过 `env!("CARGO_MANIFEST_DIR")` 确定 `benches/data` 的路径。

因此 Criterion 与 runtime bench 使用的 `.json` 都是“二次产物”，不应手工编辑。新增 B1/B2 结构变化时应先改 `benchmark.rs`，再重新生成 fixture。

**章节来源**
- [generate_benchmarks.rs:1-17](file://verilite-tests/src/bin/generate_benchmarks.rs#L1-L17)

### Cargo.toml dev-dependency 声明

| 节 | 包 | 用途 |
|---|---|---|
| `dependencies` | `verilite-core`、`verilite-sim`、`verilite-frontend`、`verilite-emit`、`serde_json` | 测试库运行必需。 |
| `dev-dependencies` | `verilite-app` | runtime bench 引用 UI/frame/simulator handle。 |
| `dev-dependencies` | `criterion = "0.5"` | criterion benchmark harness。 |
| `dev-dependencies` | `egui = "0.36"` | runtime bench 鼠标事件构造。 |
| `[[bench]]` | `name = "b2_b3"`，`harness = false` | 自定义 main 式 benchmark。 |
| `package.publish` | `false` | 本 crate 不发布到 crates.io。 |

**章节来源**
- [Cargo.toml:1-23](file://verilite-tests/Cargo.toml#L1-L23)

## 依赖关系分析

```mermaid
graph LR
    Core["verilite-core"]
    Frontend["verilite-frontend"]
    Emit["verilite-emit"]
    Sim["verilite-sim"]
    Tests["verilite-tests"]
    App["verilite-app"]
    Criterion["criterion"]
    Json["serde_json"]

    Core --> Tests
    Frontend --> Tests
    Emit --> Tests
    Sim --> Tests
    Json --> Tests
    App -. dev: runtime_bench.rs .-> Tests
    Criterion -. dev: benches .-> Tests
```

**图表来源**
- [Cargo.toml:1-23](file://verilite-tests/Cargo.toml#L1-L23)

耦合特点：

- 测试 crate 对四个主 crate 是强耦合，因为 golden circuit、netlist 降级、import/emit、simulation 都是同一组事实的不同视图。
- `verilite-app` 只在 dev-dependencies 中被 `examples/runtime_bench.rs` 使用，不会影响发布态（本 crate 也未发布）。
- `t3_20_roundtrip_suite` 同时依赖 fixture、roundtrip 与 emit/import error 类型，因此它是 fixture 清单变更的首选检查点。
- `benchmark.rs` 不依赖任何测试模块，只依赖 `crate::fixture::FixtureBuilder`，可以独立用于其他 bench。

**章节来源**
- [Cargo.toml:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [t3_20_roundtrip_suite.rs:1-30](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L1-L30)

## 性能考量

以下建议基于当前实现的数据结构和控制流，不改动具体文件：

1. `graphs_equivalent` 是 O(V·C) 级别节点匹配，其中 C 是每个左节点的候选右节点数。当子图很多或节点名/端口/参数重复度高时，候选集会变大；若怀疑等价比较慢，应优先减少同名同类型的节点密度。
2. `match_nodes` 使用回溯法尝试满足 `wires_match`，最坏情况下复杂度较高。因此对包含多个同名 Submodule 的大型工程，应尽量保持节点 ID 稳定，避免引入更多候选冲突。
3. `export_and_import` 会为每条 roundtrip 写入一次 `/tmp/*.v`，并发或高频用例会增加临时目录 IO；批量 runner 应考虑合并或直接传递内存 string。
4. Criterion bench 使用 `BatchSize::SmallInput` 配合 `iter_batched`，意味着每次 batch 重新克隆 netlist 和 stimulus；这对 10000 cycle loop 是可接受的，但若增加新的 long-running bench，也应避免把整个 Simulator 放入 iter。
5. `runtime_bench.rs` 的 `zoom_to` 用最多 1000 步 wheel 逼近目标 scale，失败时会 panic。对于不稳定环境，这个断言比软退让更适合 CI，因为它能立刻暴露 GUI settlement 问题。
6. `benchmark.rs` 中 B1/B2 的连接目标数是 hard-coded 断言，任何新节点加入都需要同步修改 `destinations` 与 `assert_eq!(destinations.len(), ...)”，否则会早于 benchmark 阶段失败。

[本节为通用性能建议，未直接分析特定源代码行，故不附章节来源]

## 故障排查指南

| 现象 | 最可能的根因 | 处理方向 |
|---|---|---|
| roundtrip 报 `Read failed` 或 `read_to_string` panic | `fixtures/export_roundtrip/<kind>/<name>.json` 不存在 | 运行 `cargo run --bin generate_benchmarks` 或 `cargo run --example generate_roundtrip_fixtures`。 |
| `catalog_has_exactly_34_distinct_sources_and_35_disk_files` 失败 | 新增 fixture 但未更新 `structural_fixtures()` 或数量断言 | 更新 fixture list 并对 34/35/subject set 断言做一次完整检查。 |
| `async reset import must fail validation` 失败 | 预期报错的 emit/import 分支发生了变化 | 检查 emit 是否仍输出 `posedge`/`negedge` 相关校验，以及 `ImportError::Validate` 的诊断码。 |
| `repeated export must be byte-identical` | emit 含非确定性字段 | 修复 emit 顺序或浮点/时间相关输出。 |
| project JSON save/load/save 不等价 | `from_json` 重建结构时丢失或改变默认值 | 检查 `assert_project_json_stable` 涉及的对象字段。 |
| Criterion 报告缺失 `base/estimates.json` | 未使用 cargo bench 的正常产物路径 | 在 `verilite-tests` 目录执行 `cargo bench --bench b2_b3`。 |
| runtime bench panic `unknown benchmark` | 参数不是 `b1`、`b3`、`b5` | 检查 first argument。 |
| fuzz 没有 60s 轮询 | 误传了 `--seconds` 以外的未知参数 | 查看 `--help` 输出；注意只有 `seed`、`seconds`、`iterations`、`target`、`help` 合法。 |
| golden row missing tick / unknown signal | `t4_05_golden.rs` 的 golden.txt 与 case 输出的 signal/width 不一致 | 先改 case 或 golden.txt 注释，再重新生成本机 golden。 |

**章节来源**
- [roundtrip.rs:1-80](file://verilite-tests/src/roundtrip.rs#L1-L80)
- [t3_20_roundtrip_suite.rs:100-200](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L100-L200)
- [t4_05_golden.rs:60-140](file://verilite-tests/tests/t4_05_golden.rs#L60-L140)
- [fuzz.rs:1-120](file://verilite-tests/src/bin/fuzz.rs#L1-L120)
- [runtime_bench.rs:200-254](file://verilite-tests/examples/runtime_bench.rs#L200-L254)

## 结论

`verilite-tests` 是一个围绕 Verilite 多 crate 边界设计的证据 crate：它以 `fixture.rs` 统一 golden circuit 的来源，以 `roundtrip.rs` 约束导入导出环路的结构性不变量，以 `benchmark.rs` 承载 B1–B5 规模工程，并以 `benches/`、`examples/`、`src/bin/` 分别服务 Criterion、运行时度量与模糊测试。其最关键的设计特征是：**golden fixture 既是数据，也是测试**。`t3_20_roundtrip_suite` 的数量与 subject 断言使得 fixture 清单变更无法静默混入，而 `load_fixture` 的直接 panic 也让 CI 能够第一时间发现 fixture 缺失。

新增任何电路行为、golden 输出、benchmark 指标或 fuzz target，都应先在 fixture 或 fixture list 上提交最小变更，再跑相应 suite；这样既能保留历史证据，也能让下一次回归检测出偏离。

[本节为总结性内容，不附章节来源]

## 附录：本地复现与新增夹具步骤

### 第一步：准备基准 JSON 固定工程

1. 进入 `verilite-tests` 目录。
2. 生成基准工程 JSON：
   ```bash
   cargo run --bin generate_benchmarks
   ```
3. 确认写入 `benches/data/b1.json` 与 `benches/data/b2.json`。

这两个文件是 b2_b3 和 runtime bench 的二进制输入，不应手工编辑。

### 第二步：生成 roundtrip fixture

1. 运行生成器：
   ```bash
   cargo run --example generate_roundtrip_fixtures
   ```
2. 它会依次调用 `write_structural_fixtures()` 和 `write_lut_fixtures()`，输出到 `fixtures/export_roundtrip` 下对应 `<kind>/<name>.json`。
3. 运行 roundtrip 清单测试：
   ```bash
   cargo test --test t3_20_roundtrip_suite catalog_has_exactly_34_distinct_sources_and_35_disk_files
   ```

### 第三步：新增一条 roundtrip golden fixture

1. 在 `fixture.rs` 中找到合适的 builder helper：
   - 二元数据算子用 `binary_project`。
   - 一元算子用 `unary_project`。
   - DFF 用 `dff_project(edge, reset, init, reset_value)`。
   - Resize 用 `resize_project(name, input_width, target_width, mode)`。
   - Submodule 用 `basic_submodule_project()` 或 `clock_submodule_project()`。
   - 其它用 `FixtureBuilder` 直接构造。
2. 在 `structural_fixtures()` 中添加一行 `structural("KIND", "name", builder())`。
3. 如果新 kind 不在现有 26 个 subject 之内，需要：
   - 确认它不应计入支持节点排除集 `Clock`/`Reset`/`Enable`/`Bram`/`Dsp`。
   - 更新 `t3_20_roundtrip_suite` 中的 count map。
   - 更新 `subjects` 断言。
4. 运行：
   ```bash
   cargo test --test t3_20_roundtrip_suite
   cargo test --test t3_17_roundtrip
   cargo test --test t3_18_structural
   ```
5. 如果期望 Input/Output 镜像，确保同时存在 `Input/<name>.json` 或 `Output/<name>.json`，并使用 `assert_output_copy` 验证。

### 第四步：新增 golden waveform fixture

1. 在 `fixtures/verilog/` 加入被测 `.v`。
2. 在 `fixtures/waveform/` 加入：
   - `<name>.golden.txt`：严格递增的 `tick out=bits ...` 表。
   - `<name>.vvec`：可选激励向量。
   - `<name>_tb.v`：可选 Icarus testbench 对照。
3. 在 `t4_05_golden.rs` 中增加 `check_case(Case{...})` 调用，声明 verilog、stimulus、output names、widths、clocked 和 `final_tick`。
4. 本地先用 Icarus 产生期望波形，再运行：
   ```bash
   cargo test --test t4_05_golden
   ```

### 第五步：复现 Criterion 报告

1. 生成 data：
   ```bash
   cargo run --bin generate_benchmarks
   ```
2. 执行 benchmark：
   ```bash
   cargo bench --bench b2_b3
   ```
3. Criterion 0.5 会生成类似以下结构：
   - `target/criterion/<benchmark>/base/estimates.json`
   - `target/criterion/<benchmark>/base/sample.json`
   - `target/criterion/<benchmark>/base/tukey.json`
   - `target/criterion/<benchmark>/change/estimates.json`
   - `target/criterion/<benchmark>/new/...`
   - `target/criterion/<benchmark>/report/index.html`

当前仓库 commit `5ac3f81` 与 `cc273b7` 的 `evidence/reference/*/criterion/` 保存的是同一布局的历史产物，包含 `b2 simulation_10000 cycles/` 与 `b3 project load/` 两组结果。CI 可用 `check_reference_evidence.py` 与 `check_release_evidence.py` 核对 SHA256SUMS 与 manifest。

### 第六步：复现 runtime bench

1. 默认输出：
   ```bash
   cargo run --example runtime_bench b1
   ```
2. 指定输出路径：
   ```bash
   cargo run --example runtime_bench b3 target/runtime-b3.json
   cargo run --example runtime_bench b5 target/runtime-b5.json
   ```
3. 产出为 JSON，包含 `frames`、`mean_ms`、`ema_ms`、`peak_ms`、`dropped_over_10ms`、`rss_after_run_bytes`、`within_rss_budget`、`connected_signals` 等键。
4. B1/B3 的 acceptance 字段已明确标注“proxy only; requires physical-window human sign-off”，因此这些指标更适合作为趋势观测而非自动放行条件。

### 第七步：运行 fuzz

1. 默认 60s、seed 固定、交替执行 parser 与 graph：
   ```bash
   cargo run --bin verilite-fuzz
   ```
2. 指定 target 和时间：
   ```bash
   cargo run --bin verilite-fuzz -- --target parser --seconds 30 --seed 12345
   ```
3. 结束时会输出 `seed=... parser_cases=... graph_cases=... iterations=... elapsed=...s`。
4. 内部自带测试会校验 PRNG 可再现、parser 输入上界 4096、seed corpus 导入不 panic。

### 第八步：常见验证命令汇总

| 目的 | 命令 |
|---|---|
| 所有回归测试 | `cargo test` |
| golden waveform | `cargo test --test t4_05_golden` |
| counter 行为 | `cargo test --test t4_01_behavior` |
| roundtrip suite | `cargo test --test t3_20_roundtrip_suite` |
| 单组 roundtrip | `cargo test --test t3_17_roundtrip` |
| Criterion | `cargo bench --bench b2_b3` |
| runtime bench | `cargo run --example runtime_bench b1 target/runtime-b1.json` |
| generate JSON | `cargo run --bin generate_benchmarks` |
| generate fixture | `cargo run --example generate_roundtrip_fixtures` |
| fuzz | `cargo run --bin verilite-fuzz -- --seconds 60` |

**章节来源**
- [Cargo.toml:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [generate_roundtrip_fixtures.rs:1-6](file://verilite-tests/examples/generate_roundtrip_fixtures.rs#L1-L6)
- [generate_benchmarks.rs:1-17](file://verilite-tests/src/bin/generate_benchmarks.rs#L1-L17)
- [t3_20_roundtrip_suite.rs:1-200](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L1-L200)
- [t4_05_golden.rs:1-200](file://verilite-tests/tests/t4_05_golden.rs#L1-L200)
- [runtime_bench.rs:1-254](file://verilite-tests/examples/runtime_bench.rs#L1-L254)
- [fuzz.rs:1-120](file://verilite-tests/src/bin/fuzz.rs#L1-L120)