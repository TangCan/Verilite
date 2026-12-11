# Fuzz 模糊测试与辅助工具

<cite>
**本文档引用的文件**
- [fuzz.rs](file://verilite-tests/src/bin/fuzz.rs)
- [generate_benchmarks.rs](file://verilite-tests/src/bin/generate_benchmarks.rs)
- [nightly-fuzz.yml](file://.github/workflows/nightly-fuzz.yml)
- [ci.yml](file://.github/workflows/ci.yml)
- [Cargo.toml](file://verilite-tests/Cargo.toml)
- [lib.rs](file://verilite-tests/src/lib.rs)
- [test_check_doc.py](file://tools/test_check_doc.py)
- [test_check_ci_evidence.py](file://tools/test_check_ci_evidence.py)
- [test_check_compliance.py](file://tools/test_check_compliance.py)
- [test_check_reference_evidence.py](file://tools/test_check_reference_evidence.py)
- [test_check_release_evidence.py](file://tools/test_check_release_evidence.py)
- [test_check_waveform.py](file://tools/test_check_waveform.py)
- [test_measure_windows_startup.py](file://tools/test_measure_windows_startup.py)
- [check_doc.py](file://tools/check_doc.py)
- [check_waveform.py](file://tools/check_waveform.py)
</cite>

## 目录
1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能考量](#性能考量)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)

## 简介

本文档围绕 Verilite 项目的 **Fuzz（模糊测试）** 与 **辅助工具（证据检查脚本及其 Python 单元测试）** 两部分展开，目标是帮助读者：

- 理解 `verilite-tests/src/bin/fuzz.rs` 的模糊测试逻辑：对解析器（parser）和图编辑器（graph editor）进行随机输入轮询、60 秒超时自动退出、遇到 panic 时输出并定位崩溃输入。
- 掌握模糊测试入口命令 `cargo run -p verilite-tests --bin fuzz` 以及其与 `.github/workflows/nightly-fuzz.yml` 夜间任务的关系。
- 理解 `src/bin/generate_benchmarks.rs` 批量生成基准数据 / fixture 数据的功能。
- 了解 `tools/test_check_*.py` 系列脚本作为 **纯 Python 单元测试** 的用途、运行方式以及被 CI 调用的方式。
- 给出排查思路：fuzz 报 panic 时如何利用重放输入快速定位；日志级别与环境变量配置。

该文档面向具有一定 Rust/Python 基础但希望快速上手本项目测试机制的开发者与维护者。

## 项目结构

与本文档相关的代码分布在三个主要区域：

| 区域 | 路径 | 职责 |
| --- | --- | --- |
| Fuzz 驱动 | `verilite-tests/src/bin/fuzz.rs` | 为 parser/editor 生成随机输入并轮询执行，写入当前案例到 `target/fuzz-current.txt` |
| 基准数据生成器 | `verilite-tests/src/bin/generate_benchmarks.rs` | 批量序列化 `b1_project()` 与 `b2_project()` 为 JSON 文件放入 `benches/data` |
| 证据检查脚本 | `tools/check_*.py` | 校验文档、CI 证据、合规性、参考机结果、发布包摘要、波形等 |
| 证据检查脚本的单元测 | `tools/test_check_*.py` | 保证上述校验逻辑本身正确 |
| CI 编排 | `.github/workflows/ci.yml`、`.github/workflows/nightly-fuzz.yml` | 在 PR 合并前与每日定时触发 fuzzy 与证据检查 |

```mermaid
graph TB
    subgraph "Verilite 工作区"
        FUZZ["verilite-tests/src/bin/fuzz.rs"]
        GENBENCH["verilite-tests/src/bin/generate_benchmarks.rs"]
        LIBTESTS["verilite-tests/src/lib.rs"]
    end

    subgraph "工具目录"
        CHECKDOC["tools/check_doc.py"]
        CHECKWAVE["tools/check_waveform.py"]
        CHECKCI["tools/check_ci_evidence.py"]
        CHECKCOMP["tools/check_compliance.py"]
        CHECKREF["tools/check_reference_evidence.py"]
        CHECKREL["tools/check_release_evidence.py"]
    end

    subgraph "测试覆盖"
        TDOC["tools/test_check_doc.py"]
        TWAVE["tools/test_check_waveform.py"]
        TCI["tools/test_check_ci_evidence.py"]
        TCOMP["tools/test_check_compliance.py"]
        TREF["tools/test_check_reference_evidence.py"]
        TREL["tools/test_check_release_evidence.py"]
        TMEAS["tools/test_measure_windows_startup.py"]
    end

    subgraph "CI"
        CICFG[".github/workflows/ci.yml"]
        NIGHTLY[".github/workflows/nightly-fuzz.yml"]
    end

    FUZZ --> LIBTESTS
    GENBENCH --> LIBTESTS
    CHECKDOC --> CICFG
    CHECKWAVE --> CICFG
    CHECKCI --> CICFG
    CHECKCOMP --> CICFG
    CHECKREF --> CICFG
    CHECKREL --> CICFG
    TDOC --> CHECKDOC
    TCI --> CHECKCI
    TCOMP --> CHECKCOMP
    TREF --> CHECKREF
    TREL --> CHECKREL
    TWAVE --> CHECKWAVE
    TMEAS --> CHECKWAVE
    CICFG --> FUZZ
    NIGHTLY --> FUZZ
```

**图表来源**
- [ci.yml:32-60](file://.github/workflows/ci.yml#L32-L60)
- [nightly-fuzz.yml:17-36](file://.github/workflows/nightly-fuzz.yml#L17-L36)

**章节来源**
- [fuzz.rs:1-25](file://verilite-tests/src/bin/fuzz.rs#L1-L25)
- [generate_benchmarks.rs:1-17](file://verilite-tests/src/bin/generate_benchmarks.rs#L1-L17)

## 核心组件

本节从整体角度梳理本文涉及的四大构件：**模糊测试驱动**、**基准数据生成器**、**证据检查脚本族**、**对应的 Python 单元测试**。

### 模糊测试驱动（fuzz.rs）

`fuzz.rs` 是本次文档的重点。它实现了一个“有界黑盒模糊测试驱动器”，用于对 Verilite 公共 API 中的解析器和图编辑器做随机压力测试。其核心特点包括：

- **两种目标**：`Target::Parser` 针对前端解析器，`Target::Graph` 针对图编辑器，`--target both` 会交替执行两者。
- **可配置参数**：通过 `std::env::args().skip(1)` 解析命令行参数，支持 `--seed N`、`--seconds N`、`--iterations N`、`--target parser|graph|both` 以及 `-h/--help`。
- **确定性 PRNG**：内置基于 xorshift64* 风格的 `Rng` 结构体；当 seed 为 0 时回退到一个固定常量，从而保证 `--seed` 可复现实验序列。
- **超时与迭代双出口**：主循环在 `started.elapsed() >= duration` 或达到 `iterations` 上限时退出，同时始终受外层 `timeout` 保护。
- **持久化当前案例**：每次迭代开始前将 `seed=`、`iteration=`、`target=` 写入 `target/fuzz-current.txt`；CI 失败时上传该文件以方便回溯。
- **两类案例生成器**：
  - `run_parser_case`：用 `parser_input` 生成字节序列后调用 `import(path)`。
  - `run_graph_case`：按最多 48 步构造 `Project` + `CommandHistory` 序列，反复调用 `GraphEditor` 的增删改连等 API。
- **周期性完整性检查**：每 8 步对 `project` 调用 `validate::check_all` 并 `serde_json::to_vec` 序列化，尽早暴露状态不一致。
- **内建测试**：模块末尾包含 PRNG 确定性、解析器变异上限、种子词汇集导入不 panic、图编辑冒烟用例四个测试。

**章节来源**
- [fuzz.rs:1-25](file://verilite-tests/src/bin/fuzz.rs#L1-L25)
- [fuzz.rs:26-90](file://verilite-tests/src/bin/fuzz.rs#L26-L90)
- [fuzz.rs:700-767](file://verilite-tests/src/bin/fuzz.rs#L700-L767)

### 基准数据生成器（generate_benchmarks.rs）

该生成器非常精简：读取 `verilite_tests::benchmark` 提供的 `b1_project()` 与 `b2_project()`，把它们 `to_json()` 序列化并写入 `<CARGO_MANIFEST_DIR>/benches/data/` 下的 `b1.json` 与 `b2.json`，目录不存在则自动创建。它是“批量化 fixture”的标准做法，避免手工维护大型基准数据。

**章节来源**
- [generate_benchmarks.rs:1-17](file://verilite-tests/src/bin/generate_benchmarks.rs#L1-L17)

### 证据检查脚本族（tools/check_*.py）

每个 `check_xxx.py` 都是一个可独立运行的程序，负责把仓库中已归档的证据材料重新计算、对比、报告失败。典型行为模式包括：

- 使用 `Path`、`json`、`hashlib`、`subprocess` 等标准库完成检查。
- 定义一个 `validate(root)` 函数，失败时抛出带有明确语义的异常（如 `ComplianceError`、`ReferenceEvidenceError`、`ReleaseEvidenceError`）。
- 提供一个 `main()` 入口，返回整数退出码：成功为 0，失败为 1，并输出人类可读的 FAIL/PASS 报告。
- 统一拒绝“不安全证据路径”（例如 `../manifest.json`），防止符号链接越权。

**章节来源**
- [check_doc.py:1-10](file://tools/check_doc.py#L1-L10)
- [test_check_ci_evidence.py:1-30](file://tools/test_check_ci_evidence.py#L1-L30)

### 证据检查脚本的单元测试（tools/test_check_*.py）

每个 `test_check_xxx.py` 是一个纯 `unittest` 套件，用来 **反自我验证**：在临时目录里构造合法的 fixture、注入错误数据（篡改文件、缺失条目、CRLF、UTF-8 非法等），断言 `validate()` 抛出预期的异常且 `main()` 返回正确的退出码且不输出 Traceback。这样可以保证“校验逻辑本身”不会退化。

**章节来源**
- [test_check_doc.py:1-30](file://tools/test_check_doc.py#L1-L30)
- [test_check_compliance.py:1-30](file://tools/test_check_compliance.py#L1-L30)

## 架构总览

下图展示模糊测试驱动、CI 与证据检查三者的协作关系。

```mermaid
sequenceDiagram
    participant Dev as "开发者"
    participant CI as "GitHub Actions CI"
    participant Nightly as "Nightly Fuzz"
    participant Runner as "Ubuntu runner"
    participant Fuzz as "target/release/fuzz"
    import_mod as "verilite_frontend::import"
    Editor as "verilite_core::GraphEditor"

    Dev->>CI: 推送或提交 PR
    CI->>Runner: 构建并执行 cargo test
    CI->>Runner: timeout ... fuzz --seconds 60
    Note over CI,Runner: 失败时上传 target/fuzz-current.txt

    Nightly->>Runner: cron 每日 19:00 UTC 触发
    Nightly->>Runner: timeout ... fuzz --seconds 3600 --seed "$GITHUB_RUN_NUMBER"
    Note over Nightly,Runner: 更长时间 + 可复现 seed

    Runner->>Fuzz: main(args)
    Fuzz->>import_mod: 解析随机 Verilog 输入
    Fuzz->>Editor: 构造节点/连接/子图/刺激
    Fuzz-->>Runner: 打印总结并退出
    Runner-->>Dev: 产物 artifact
```

**图表来源**
- [nightly-fuzz.yml:17-36](file://.github/workflows/nightly-fuzz.yml#L17-L36)
- [ci.yml:32-51](file://.github/workflows/ci.yml#L32-L51)
- [fuzz.rs:700-748](file://verilite-tests/src/bin/fuzz.rs#L700-L748)

## 详细组件分析

### 模糊测试驱动（fuzz.rs）深度分析

#### 配置与参数解析

`Config::parse()` 使用 `env::args().skip(1)` 逐项匹配 `--seed`、`--seconds`、`--iterations`、`--target` 与帮助选项；默认值是 `seed = 0x4e495246_5a495449`、`seconds = 60`、`iterations = None`、`target = Both`。若传入未知参数则返回错误。

| 参数 | 类型 | 默认值 | 含义 |
| --- | --- | --- | --- |
| `--seed` | u64 | `0x4e495246_5a495449` | PRNG 起始种子 |
| `--seconds` | u64 | 60 | 最大运行时长（秒） |
| `--iterations` | u64 | None | 最大迭代次数 |
| `--target` | enum | both | 目标：`parser` / `graph` / `both` |

**章节来源**
- [fuzz.rs:26-90](file://verilite-tests/src/bin/fuzz.rs#L26-L90)

#### 确定性伪随机数生成器

`Rng` 通过异或移位混合再乘以 `0x2545f4914f6cdd1d` 产生 64 位流；提供 `next_u64`、`below(limit)`、`chance(denominator)` 等常用原语。`below(0)` 特判返回 0，避免除零。内部测试 `prng_is_reproducible` 保证同 seed 下连续 100 次取值一致。

**章节来源**
- [fuzz.rs:92-140](file://verilite-tests/src/bin/fuzz.rs#L92-L140)
- [fuzz.rs:718-724](file://verilite-tests/src/bin/fuzz.rs#L718-L724)

#### 解析器输入生成（parser 目标）

`parser_input` 有两种分支：

1. **随机字节串**：长度 0~1024，按 1/3 概率取预置 token 的首字节，否则取随机字节。
2. **基于种子语料的变异**：从 `PARSER_SEEDS` 中选择一个合法/不完整片段，再进行插入 token、删除区间、随机改写字节、复制片段等操作，最后 `truncate(4096)` 截断。

`run_parser_case` 先用 `(seed ^ iteration * 常数)` 恢复 deterministic 序列，再写文件并通过 `import(path)` 调用解析器，返回值作为是否成功的依据。

**章节来源**
- [fuzz.rs:142-220](file://verilite-tests/src/bin/fuzz.rs#L142-L220)

#### 图编辑输入生成（graph 目标）

`run_graph_case` 先构造空的 `Project`（含一个 root graph 编号 0）、`CommandHistory` 与诊断缓冲。然后进入最多 48 步的循环，随机选择 0~16 号操作之一：

| 操作号 | 行为 |
| --- | --- |
| 0 | 添加节点（`add_node`），受节点数上限 32 限制 |
| 1 | 删除节点（`remove_node`） |
| 2 | 重命名节点（`rename_node`） |
| 3 | 设置参数（`set_params`） |
| 4 | 移动节点坐标（`move_node`） |
| 5 | 端口连接（`connect`） |
| 6 | 断开连线（`disconnect`） |
| 7 | 创建子图（`create_subgraph`） |
| 8 | 删除子图（`delete_subgraph`） |
| 9 | 实例化子模块（`instantiate_submodule`） |
| 10 | 封装节点为子图（`encapsulate`） |
| 11 | 设置时钟刺激（`set_clock`） |
| 12 | 设置复位刺激（`set_reset`） |
| 13 | 使能刺激（`set_enable`） |
| 14 | 设置输入值（`set_input`） |
| 15 | 撤销（`undo`） |
| 16 | 重做（`redo`） |

每一步都会新建 `GraphEditor` 包装共享的 `project` / `history` / `revision` / `diagnostics`。此外，每隔 8 步做一次 `validate::check_all` 和 JSON 序列化，最终再执行若干次 undo/redo 与终态校验与序列化。

**章节来源**
- [fuzz.rs:240-480](file://verilite-tests/src/bin/fuzz.rs#L240-L480)
- [fuzz.rs:501-700](file://verilite-tests/src/bin/fuzz.rs#L501-L700)

#### 主循环与输出

主循环在 `config.iterations` 或 `config.seconds` 到达上限时退出。`Target::Both` 会在解析与图编辑之间交替，因此分派层不会出现 `unreachable!("both is resolved before dispatch")`。每个案例开始前写入 `target/fuzz-current.txt`，结束阶段清理临时 `.v` 文件并按格式打印 `fuzz complete:` 统计信息。

```mermaid
flowchart TD
    Start(["启动 main()"]) --> ParseCfg["解析命令行参数 Config"]
    ParseCfg --> ValidCfg{"seconds == 0 且未指定 iterations?"}
    ValidCfg -->|是| FailArg["返回错误提示"]
    ValidCfg -->|否| Init["记录开始时间<br/>初始化 target 目录<br/>准备临时 .v 路径"]
    Init --> Loop{"是否满足继续条件"}
    Loop -->|否| Report["打印汇总并退出"]
    Loop -->|是| SelectTarget["确定目标: parser/graph"]
    SelectTarget --> WriteMeta["写入 target/fuzz-current.txt"]
    WriteMeta --> RunCase{"目标类型"}
    RunCase -->|parser| ParseCase["run_parser_case(seed, iteration, path)"]
    RunCase -->|graph| GraphCase["run_graph_case(seed, iteration)"]
    ParseCase --> IncIter["iteration += 1"]
    GraphCase --> IncIter
    IncIter --> Loop
    FailArg --> End(["结束"])
    Report --> End
```

**图表来源**
- [fuzz.rs:700-748](file://verilite-tests/src/bin/fuzz.rs#L700-L748)

### 基准数据生成器（generate_benchmarks.rs）

该二进制程序流程如下：

1. 定义 `write(name, project)`，把 `<CARGO_MANIFEST_DIR>/benches/data/<name>` 序列化写入。
2. `main` 分别生成 `b1.json` 和 `b2.json`。

```mermaid
flowchart TD
    Entry(["运行 generate_benchmarks"]) --> ReadB1["载入 b1_project()"]
    ReadB1 --> SerializeB1["project.to_json()"]
    SerializeB1 --> WriteB1["写入 benches/data/b1.json"]
    WriteB1 --> ReadB2["载入 b2_project()"]
    ReadB2 --> SerializeB2["project.to_json()"]
    SerializeB2 --> WriteB2["写入 benches/data/b2.json"]
    WriteB2 --> Exit(["退出 0"])
```

**图表来源**
- [generate_benchmarks.rs:1-17](file://verilite-tests/src/bin/generate_benchmarks.rs#L1-L17)

### 证据检查脚本与测试的关系

```mermaid
graph LR
    subgraph "运行时检查脚本"
        CD["check_doc.py"]
        CC["check_ci_evidence.py"]
        CMP["check_compliance.py"]
        CR["check_reference_evidence.py"]
        CRL["check_release_evidence.py"]
        CW["check_waveform.py"]
    end

    subgraph "自测套件"
        TCD["test_check_doc.py"]
        TCC["test_check_ci_evidence.py"]
        TCMP["test_check_compliance.py"]
        TCR["test_check_reference_evidence.py"]
        TCRL["test_check_release_evidence.py"]
        TCW["test_check_waveform.py"]
    end

    TCD --> CD
    TCC --> CC
    TCMP --> CMP
    TCR --> CR
    TCRL --> CRL
    TCW --> CW
```

**图表来源**
- [test_check_doc.py:1-10](file://tools/test_check_doc.py#L1-L10)
- [test_check_ci_evidence.py:1-10](file://tools/test_check_ci_evidence.py#L1-L10)
- [test_check_compliance.py:1-10](file://tools/test_check_compliance.py#L1-L10)
- [test_check_reference_evidence.py:1-10](file://tools/test_check_reference_evidence.py#L1-L10)
- [test_check_release_evidence.py:1-10](file://tools/test_check_release_evidence.py#L1-L10)
- [test_check_waveform.py:1-10](file://tools/test_check_waveform.py#L1-L10)

**章节来源**
- [test_check_doc.py:1-30](file://tools/test_check_doc.py#L1-L30)

## 依赖关系分析

模糊测试驱动对外部模块的依赖集中在两条路径上：

- **解析路径**：`verilite_frontend::import` —— 把 `.v` 文件读入并解析成 AST。
- **图编辑路径**：`verilite_core` 中的 `Project`、`GraphEditor`、`CommandHistory`、`NodeKind`、`PrimitiveParams`、`LogicVec`、`Logic4`、`ClockStimulus`、`ResetStimulus`、`EnableStimulus`、`Edge`、`ResizeMode` 等类型。

`generate_benchmarks.rs` 则依赖 `verilite_tests::benchmark::{b1_project, b2_project}`。

```mermaid
graph TD
    FUZZ["fuzz.rs"]
    GEN["generate_benchmarks.rs"]
    LTEST["verilite-tests/src/lib.rs"]
    FRONT["verilite-frontend/import"]
    CORE["verilite-core (GraphEditor, Project, validate)"]
    BENCHMOD["verilite-tests::benchmark"]

    FUZZ --> FRONT
    FUZZ --> CORE
    GEN --> LTEST
    LTEST --> BENCHMOD
```

**图表来源**
- [fuzz.rs:6-10](file://verilite-tests/src/bin/fuzz.rs#L6-L10)
- [generate_benchmarks.rs:4-5](file://verilite-tests/src/bin/generate_benchmarks.rs#L4-L5)

**章节来源**
- [fuzz.rs:1-10](file://verilite-tests/src/bin/fuzz.rs#L1-L10)
- [generate_benchmarks.rs:1-17](file://verilite-tests/src/bin/generate_benchmarks.rs#L1-L17)

## 性能考量

关于本项目的模糊测试与辅助工具，可以从以下方面评估性能特征：

- **时间边界**：fuzz 主循环有两个退出条件——`seconds` 与 `iterations`。CI 默认 `--seconds 60`，Nightly 使用 `--seconds 3600` 并通过外部 `timeout --signal=INT --kill-after=Ns Mss` 强制兜底（CI 为 70s，Nightly 为 3610s）。这意味着即使内部循环出现意外停滞，也会被外层进程终止。
- **内存与文件大小**：解析器输入被显式 `truncate(4096)`，防止无界增长；图编辑最多 48 步，节点最多 32，子图最多 8，构成硬上限。
- **CPU 密度**：`run_graph_case` 每步都重建 `GraphEditor` 包裹可变状态，避免了跨步骤共享可变状态的竞态风险；代价是每个案例开销更大，但这是刻意换取确定性。
- **序列化开销**：每 8 步执行一次 `validate::check_all` 与 JSON 序列化，既作为稳定性探针，也可能成为瓶颈；可在本地调试时通过 `--seconds` 缩短观察窗口来平衡。
- **证据检查脚本**：全部使用标准库，不引入第三方依赖，便于在任何环境中直接运行；其中 `check_doc.py` 会调用 git，并在不可用时回退为非阻断错误（由测试 `test_git_reports_missing_binary_as_nonzero` 覆盖）。

[无需来源说明：本节为一般性指导]

## 故障排查指南

### 如何定位 fuzz 导致的 panic

当模糊测试检测到 panic 时，可按以下步骤快速定位脆弱点：

1. **确认失败入口**：查看 CI 上 `failure()` 分支上传的 artifact `target/fuzz-current.txt`，它会记录最近一个失败的 `seed`、`iteration`、`target`。
2. **复现实例**：用相同的 seed 与 iteration 再次运行：
   ```bash
   cargo run -p verilite-tests --bin fuzz --seed <SEED> --iterations <ITER> --target <TARGET>
   ```
   由于 PRNG 完全确定，同一 seed+iteration 总能重现相同随机决策序列，从而稳定复现崩溃。
3. **查看输入**：对于 `Target::Parser`，解析输入还会被写入临时目录中的 `verilite-fuzz-<pid>.v`；你可以直接用编辑器查看该文件的最后一行或对应位置，定位导致解析器崩溃的语句片段。
4. **缩小范围**：若 crash 发生在图编辑路径，可改用 `--target graph` 并结合 `--iterations` 让单次运行只跑有限步数，逐步缩小是哪一操作触发了问题。
5. **回归验证**：修复后务必补充一个单元测试，把最小触发序列固化下来（参见 `parser_seed_corpus_imports_without_panicking`、`graph_smoke_has_no_panics` 的风格），避免回归。

**章节来源**
- [fuzz.rs:700-748](file://verilite-tests/src/bin/fuzz.rs#L700-L748)
- [fuzz.rs:726-767](file://verilite-tests/src/bin/fuzz.rs#L726-L767)

### 日志级别与环境变量配置

本项目没有使用统一的日志框架（未找到 `env_logger` / `tracing` / `log::` 相关引用），因此“日志级别”主要通过两种方式体现：

- **stdout/stderr 输出**：fuzz 在结束时通过 `eprintln!` 输出 `fuzz complete: seed=... parser_cases=... graph_cases=... iterations=... elapsed=...s`；Nightly 失败时会上传 `target/fuzz-current.txt`。这是目前唯一可直接看到的运行期追踪手段。
- **环境变量约定**：
  - `CARGO_TERM_COLOR=always` 已在 `.github/workflows/ci.yml` 与 `.github/workflows/nightly-fuzz.yml` 顶部设置，确保构建/测试输出带颜色。
  - `VERILITE_STARTUP_OUTPUT` 由 nightly-performance 在 Windows 上使用 PowerShell 设置以记录应用启动过程（非 fuzz 路径），见工作区知识文档。

**章节来源**
- [ci.yml:10-12](file://.github/workflows/ci.yml#L10-L12)
- [nightly-fuzz.yml:15-16](file://.github/workflows/nightly-fuzz.yml#L15-L16)
- [fuzz.rs:740-747](file://verilite-tests/src/bin/fuzz.rs#L740-L747)

### 各测试的运行命令示例

下面列出 `tools/test_check_*.py` 系列的常见运行命令。所有脚本均以 `python -m unittest` 的形式组织，也可直接以脚本名运行。

| 脚本 | 推荐命令 | 主要检查内容 |
| --- | --- | --- |
| `test_check_doc.py` | `python tools/test_check_doc.py` | 文档前置校验、git 历史可用性、额外项阻塞/跳过、源码 UTF-8 与权限异常处理 |
| `test_check_ci_evidence.py` | `python tools/test_check_ci_evidence.py` | CI 归档证据清单、logs.zip 中 failure marker、SHA-256 一致性、作业遗漏 |
| `test_check_compliance.py` | `python tools/test_check_compliance.py` | 合规证据 input/output hash、git blob 来源、CRLF 归一化、非 UTF-8 报告 |
| `test_check_reference_evidence.py` | `python tools/test_check_reference_evidence.py` | 参考机档案 SHA-256SUMS.txt 一致性、重复/越界/不安全路径、LF 换行 |
| `test_check_release_evidence.py` | `python tools/test_check_release_evidence.py` | 发布包摘要记录合法性、顶层压缩包约束、签核页面存在性 |
| `test_check_waveform.py` | `python tools/test_check_waveform.py` | Icarus VCD 解析、与 CSV/Golden 一致性、多行声明与空行容忍 |
| `test_measure_windows_startup.py` | `python tools/test_measure_windows_startup.py` | 样本统计、预算判定、CSV 输出、SHA-256 校验 |

此外，`tools/` 目录下还有 `test_check_golden.py`、`test_check_doc_evidence.py`、`test_reference_acceptance.py` 等其他自测套件，可参照 `python -m unittest discover -s tools -p "test_*.py"` 的方式一并运行。

**章节来源**
- [test_check_doc.py:1-20](file://tools/test_check_doc.py#L1-L20)
- [test_check_ci_evidence.py:1-15](file://tools/test_check_ci_evidence.py#L1-L15)
- [test_check_compliance.py:1-15](file://tools/test_check_compliance.py#L1-L15)
- [test_check_reference_evidence.py:1-15](file://tools/test_check_reference_evidence.py#L1-L15)
- [test_check_release_evidence.py:1-15](file://tools/test_check_release_evidence.py#L1-L15)
- [test_check_waveform.py:1-15](file://tools/test_check_waveform.py#L1-L15)
- [test_measure_windows_startup.py:1-20](file://tools/test_measure_windows_startup.py#L1-L20)

### CI 如何调用这些测试

- **PR 与 master 推送**：`.github/workflows/ci.yml` 的 golden job 使用 `python -m unittest discover -s tools -p "test_*.py"` 一次性发现并运行 `tools/` 下所有以 `test_` 开头的测试；doc-check job 则依次运行 `check_doc.py`、`check_ci_evidence.py`、`check_reference_evidence.py`、`check_release_evidence.py`。
- **fuzz 任务**：同一个 CI 的 `fuzz` job 构建 fuzz 驱动，并以 `timeout --signal=INT --kill-after=5s 70s` 包裹运行 60 秒；失败时上传 `target/fuzz-current.txt`。
- **每日定时任务**：`.github/workflows/nightly-fuzz.yml` 通过 cron `0 19 * * *` 每日触发，使用 `--seconds 3600 --seed "$GITHUB_RUN_NUMBER"` 运行更长时间的可复现模糊测试；失败时上传 artifact `nightly-fuzz-current-case` 指向 `target/fuzz-current.txt`。

```mermaid
flowchart TD
    Push["push/pull_request"] --> CIDef["ci.yml"]
    Push --> TestJob["cargo test --workspace"]
    Push --> FuzzJob["timeout 70s fuzz --seconds 60"]
    Push --> GoldenJob["unittest discover test_*.py"]
    Push --> DocCheck["python tools/check_*.py x4"]
    Cron["cron 19:00 UTC"] --> Nightly["nightly-fuzz.yml"]
    Nightly --> LongFuzz["timeout 3610s fuzz --seconds 3600 --seed GITHUB_RUN_NUMBER"]
    FuzzJob --> Artifact["上传 target/fuzz-current.txt"]
    LongFuzz --> NArtifact["上传 nightly-fuzz-current-case"]
```

**图表来源**
- [ci.yml:32-103](file://.github/workflows/ci.yml#L32-L103)
- [nightly-fuzz.yml:17-36](file://.github/workflows/nightly-fuzz.yml#L17-L36)

**章节来源**
- [ci.yml:32-103](file://.github/workflows/ci.yml#L32-L103)
- [nightly-fuzz.yml:1-36](file://.github/workflows/nightly-fuzz.yml#L1-L36)

## 结论

本文档梳理了 Verilite 项目中与“质量保障自动化”紧密相关的四类构件：

- **模糊测试驱动**提供了对解析器与图编辑器的确定性随机压力测试能力，通过 `--seed`、`--seconds`、`--iterations`、`--target` 四项可控参数，结合 `timeout` 与 `target/fuzz-current.txt` 实现了“长时间运行 + 失败可复现”的工程闭环。
- **基准数据生成器**把复杂的项目对象序列化落地为 JSON fixture，使得后续 benchmark 不再需要手写重型数据。
- **证据检查脚本族**通过严格的 manifest / SUMS / 签名文档交叉验证，确保归档产物不被静默篡改。
- **配套的 Python 单元测试**保证了这些检查逻辑自身的正确性与鲁棒性，并通过 CI 与 Nightly 流水线持续守护。

在实践中，遇到 fuzz panic 时应优先根据 `target/fuzz-current.txt` 中的 seed/iteration/target 复现，再借助 `--iterations` 做局部精调；而对于日常变更，建议同步更新对应的 `test_check_*.py` 用例，以保证证据检查行为与预期一致。

[无需来源说明：本节为总结性内容]