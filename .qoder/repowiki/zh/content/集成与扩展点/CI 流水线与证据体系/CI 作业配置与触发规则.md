# CI 作业配置与触发规则

<cite>
**本文引用的文件**   
- [ci.yml](file://.github/workflows/ci.yml)
- [nightly-fuzz.yml](file://.github/workflows/nightly-fuzz.yml)
- [nightly-performance.yml](file://.github/workflows/nightly-performance.yml)
- [.gitattributes](file://.gitattributes)
- [check_ci_evidence.py](file://tools/check_ci_evidence.py)
- [test_check_ci_evidence.py](file://tools/test_check_ci_evidence.py)
- [test_gitattributes.py](file://tools/test_gitattributes.py)
- [check_golden.py](file://tools/check_golden.py)
- [check_waveform.py](file://tools/check_waveform.py)
- [measure_windows_startup.py](file://tools/measure_windows_startup.py)
- [manifest.json](file://evidence/ci/manifest.json)
- [fuzz.rs](file://verilite-tests/src/bin/fuzz.rs)
- [b2_b3.rs](file://verilite-tests/benches/b2_b3.rs)
- [Cargo.toml:verilite-tests](file://verilite-tests/Cargo.toml)
</cite>

## 目录

1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [文件行尾归一化契约](#文件行尾归一化契约)
6. [详细作业分析](#详细作业分析)
7. [依赖顺序与环境变量](#依赖顺序与环境变量)
8. [本地复现方法](#本地复现方法)
9. [性能基准与产物结构](#性能基准与产物结构)
10. [常见问题与排查](#常见问题与排查)
11. [新增 CI job 最小模板](#新增-ci-job-最小模板)
12. [结论](#结论)

## 简介

Verilite 仓库使用 GitHub Actions 维护一条以 `master` push 和 pull request 为主线的 CI，并额外提供两个由定时或手动触发的夜间任务。本文件的职责是把 `.github/workflows/` 中的触发规则、命令序列、产物路径和失败策略翻译为可执行、可复现的工程文档，使不熟悉工作流细节的开发者也能理解每个 job 要验证什么、为什么这样运行、失败后应该查看哪些证据。

CI 主线包含五个并列 job：测试、golden、模糊测试、文档检查和许可证检查。夜间模糊任务负责长时压力探索解析器与图编辑器边界；夜间性能任务在 Windows runner 上采集启动时序和 Criterion 基准，并把指标归档到 `evidence/reference`。所有长期证据均以 run id 作为目录名，便于审计和版本回溯。

此外，`.gitattributes` 通过 `eol=lf` 与 `-text` 两条路径族约束提交与检出时的行尾行为，确保 LF 口径不会因 `core.autocrlf=true` 而改变，同时让二进制证据文件保持原样。这个契约与 `check_ci_evidence.py` 中“SHA256SUMS.txt 必须为 LF 行尾”的断言共同构成工具链对 LF 一致性的硬性保证。

## 项目结构

工作流定义位于 `.github/workflows/`，证据输出位于 `evidence/`，测试和基准代码位于 `verilite-tests/`，Python 校验脚本位于 `tools/`。`evidence/ci/` 中按 `run_id-commit` 建立子目录，并维护 `manifest.json`、`SHA256SUMS.txt` 以及每个历史运行的归档元数据。

```mermaid
graph TB
    Workflow["GitHub Actions 工作流"] --> MainCI["ci.yml<br/>test / golden / fuzz / doc-check / licenses"]
    Workflow --> NightlyFuzz["nightly-fuzz.yml<br/>长时模糊测试"]
    Workflow --> NightlyPerf["nightly-performance.yml<br/>Windows 性能基准"]

    MainCI --> Test["Rust 构建、测试"]
    MainCI --> Golden["Icarus golden 表校验"]
    MainCI --> Fuzz["60 秒模糊驱动"]
    MainCI --> DocCheck["文档与归档一致性检查"]
    MainCI --> Licenses["许可证与安全清单检查"]

    NightlyPerf --> Bench["Criterion 基准 B1–B5"]
    Bench --> Artifact["target/criterion 与 JSON 产物"]
    BenchmarkOutput["evidence/reference/*<br/>criterion 报告 / JSON / SHA256SUMS"]
    NightlyPerf --> BenchmarkOutput

    GitAttrs[".gitattributes<br/>LF 口径 + -text"] --> Evidence["evidence/* 不转换"]
    GitAttrs --> LFPaths["docs/blog/**、tools/**、.github/workflows/**、.qoder/repowiki/** 强制 LF"]
```

**图表来源** 
- [ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [nightly-fuzz.yml:1-36](file://.github/workflows/nightly-fuzz.yml#L1-L36)
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)
- [.gitattributes:1-9](file://.gitattributes#L1-L9)

## 核心组件

| 组件 | 位置 | 主要职责 |
|---|---|---|
| `ci.yml` | [.github/workflows/ci.yml](file://.github/workflows/ci.yml) | 在 `master` 推送和所有 pull request 上并行执行测试、golden、模糊、文档与许可证检查 |
| `nightly-fuzz.yml` | [.github/workflows/nightly-fuzz.yml](file://.github/workflows/nightly-fuzz.yml) | 每天 UTC 19:00 或手动触发一次一小时模糊测试，产出失败用例 |
| `nightly-performance.yml` | [.github/workflows/nightly-performance.yml](file://.github/workflows/nightly-performance.yml) | 每天 UTC 20:00 或手动触发一次 Windows 性能基线采集 |
| `.gitattributes` | [.gitattributes](file://.gitattributes) | 声明 LF 口径路径族与证据路径族的行尾转换语义 |
| `check_golden.py` | [tools/check_golden.py](file://tools/check_golden.py) | 调用 Icarus Verilog 生成 testbench，再把输出与固化 golden 表比较 |
| `check_waveform.py` | [tools/check_waveform.py](file://tools/check_waveform.py) | 解析 golden 采样点，比较 Icarus VCD 与 Verilite VCD、CSV 的信号变化 |
| `check_ci_evidence.py` | [tools/check_ci_evidence.py](file://tools/check_ci_evidence.py) | 验证 `evidence/ci` 的 manifest、日志归档、summary 与 `SHA256SUMS.txt` |
| `fuzz.rs` | [verilite-tests/src/bin/fuzz.rs](file://verilite-tests/src/bin/fuzz.rs) | 对解析器和图形编辑 API 生成随机 Verilog 与操作，支持时间、迭代和目标选择 |
| `b2_b3.rs` | [verilite-tests/benches/b2_b3.rs](file://verilite-tests/benches/b2_b3.rs) | Criterion 基准，对应名称 `B2 simulation/10000 cycles` 与 `B3 project load` |
| `manifest.json` | [evidence/ci/manifest.json](file://evidence/ci/manifest.json) | 记录预期 job 列表、历史 run id、提交号和证据摘要 |

### 主 CI 工作流

`ci.yml` 只声明 `push.master` 和 `pull_request` 两种触发方式，未单独监听 tag。工作流根作用域设置 `CARGO_TERM_COLOR=always`，各 job 独立设置自己的操作系统；因此没有跨 job 共享环境变量，也没有显式 `needs` 声明。

| Job | 操作系统 | 触发范围 | 关键步骤 | 失败语义 |
|---|---|---|---|---|
| `test` | `windows-latest` | push master、pull request | format、clippy、build、test | 任一阶段失败即阻断合并 |
| `fuzz` | `ubuntu-latest` | 同上 | 构建 `fuzz` binary，再以 `timeout 70s` 运行 `--seconds 60` | 失败不阻断，但上传 `target/fuzz-current.txt` |
| `golden` | `ubuntu-latest` | 同上 | Python 单元测试、安装 Icarus、执行 golden、waveform 和 `t4_05_golden` 等测试 | 失败阻断 |
| `doc-check` | `ubuntu-latest` | 同上 | 检查文档、CI 证据、参考证据、发布证据 | 失败阻断 |
| `licenses` | `ubuntu-latest` | 同上 | `cargo-deny check`，再检查合规证据 | 失败阻断 |

**本节来源** 
- [ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [manifest.json:1-20](file://evidence/ci/manifest.json#L1-L20)

### 夜间模糊任务

`nightly-fuzz.yml` 由 `cron "0 19 * * *"` 调度，同时保留 `workflow_dispatch`。并发组命名为 `nightly-fuzz`，且 `cancel-in-progress` 为 `false`，这意味着同一队列内新任务不会取消仍在运行的旧任务，从而降低历史结果被覆盖的风险。

该 job 在 `ubuntu-latest` 上以 `timeout-minutes: 75` 保护整个 job。外部超时 3610 秒，内部 `fuzz` 程序使用 `--seconds 3600` 进行一次完整小时探测；种子来自 `$GITHUB_RUN_NUMBER`，便于不同 run 之间保持可区分性。模糊驱动编译选项为 `--release -p verilite-tests --bin fuzz`。

失败处理策略是“只上传，不视为阻断”的典型做法：upload artifact step 带有 `if: failure()`，artifact 名为 `nightly-fuzz-current-case`，源文件是 `target/fuzz-current.txt`，并且当文件不存在时使用 `if-no-files-found: ignore`，避免因写入时机问题导致 upload 步骤本身失败。

需要注意的是，当前 YAML 并没有直接把产物同步进 `evidence/ci/<run id>/`；运行时日志中的 run id 通常作为后续归档脚本的前缀依据。若要求严格归档到 `evidence/ci/<run id>/`，应在当前 upload 之外增加一个基于 `${{ github.run_id }}-${{ github.sha }}` 的复制步骤。

**本节来源** 
- [nightly-fuzz.yml:1-36](file://.github/workflows/nightly-fuzz.yml#L1-L36)
- [fuzz.rs:1-70](file://verilite-tests/src/bin/fuzz.rs#L1-L70)

### 夜间性能任务

`nightly-performance.yml` 由 `cron "0 20 * * *"` 调度，同样支持手动触发。它使用独立的 `nightly-performance` 并发组，且不允许取消正在进行的任务。job 名为 `performance`，运行在 `windows-latest` 上，全局超时 45 分钟，并设置了 `continue-on-error: true`。

`continue-on-error` 表示单个 measurement step 失败不会自动把 job 标记为失败；这属于容错设计，因为启动测量可能受桌面环境、图形会话或进程状态影响。真正需要人工关注的是 artifact 内容是否完整。

```mermaid
flowchart TD
    Start(["Nightly performance job"]) --> Env["记录 rustc、cargo、CPU 核数、内存信息"]
    Env --> BuildAll["构建 release workspace 与 runtime_bench example"]
    BuildAll --> BuildBench["编译 criterion 基准 b2_b3"]
    BuildBench --> B1["运行 b1：<br/>target/release/examples/runtime_bench.exe b1 target/b1.json"]
    BuildBench --> B2B3["运行 criterion b2_b3：<br/>--measurement-time 5<br/>--warm-up-time 1<br/>--sample-size 10"]
    BuildBench --> B5["运行 b5：<br/>target/release/examples/runtime_bench.exe b5 target/b5.json"]
    BuildAll --> B4["运行 main：<br/>VERILITE_STARTUP_OUTPUT=target/b4.json"]
    B1 --> Upload["上传 nightly-performance-baselines"]
    B2B3 --> Upload
    B5 --> Upload
    B4 --> Upload
```

**图表来源** 
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)
- [b2_b3.rs:1-41](file://verilite-tests/benches/b2_b3.rs#L1-L41)

**本节来源** 
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)

## 文件行尾归一化契约

`.gitattributes` 是整个仓库文本与二进制路径的切换开关。它在第 4~9 行定义了两类互斥的规则，使 `core.autocrlf` 的行为只作用于未被显式声明的路径：

| 路径模式 | 属性 | 提交时行为 | 检出时行为 | 适用对象 |
|---|---|---|---|---|
| `evidence/ci/**` | `-text -diff whitespace=-cr-at-eol` | 不做任何转换 | 保持字节原样 | 已归档 CI 运行快照 |
| `evidence/compliance/**` | `-text` | 不做任何转换 | 保持字节原样 | 第三方许可证清单 |
| `evidence/reference/**` | `-text -diff` | 不做任何转换 | 保持字节原样 | 基准与启动时序 JSON、CSV |
| `evidence/release/**` | `-text -diff` | 不做任何转换 | 保持字节原样 | 发布产物校验记录 |
| `docs/blog/**` | `text eol=lf` | LF 归一 | LF 写入磁盘 | 博客汇总与增量总结 |
| `tools/**` | `text eol=lf` | LF 归一 | LF 写入磁盘 | 全部校验脚本及其单测 |
| `.github/workflows/**` | `text eol=lf` | LF 归一 | LF 写入磁盘 | 所有 GitHub Actions 定义 |
| `.qoder/repowiki/**` | `text eol=lf` | LF 归一 | LF 写入磁盘 | RepoWiki 生成物 |

前四行针对 `evidence/` 下四个归档目录都加了 `-text`，其中 ci 与 reference/release 还追加了 `-diff`，因为 diff 会破坏带换行符的证据哈希；ci 目录额外使用 `-diff whitespace=-cr-at-eol`，允许末尾 CRLF 差异参与 diff，但不做内容转换。后四行的注释已经说明意图：这些路径的提交与检出都强制 LF，不受 `core.autocrlf=true` 影响。

### 引入背景与风险隔离

在默认 `core.autocrlf=true` 的环境中，`git clone` 会把未声明 `eol` 的 UTF-8 文本按 CRLF 写出；如果某个仓库维护了“LF 口径”的文字约定，clean clone 得到的就是 CRLF，形成约定与实际检出的矛盾。仓库中多个路径族正是为解决这个矛盾而声明：博客、工具脚本、CI 工作流定义与 RepoWiki 都被纳入 `text eol=lf`，使它们在任意平台检出后始终是 LF。

这一约束的价值不仅在于“读起来一致”，更在于它会直接改变 `git diff` 与 `git hash-object` 的结果。`check_ci_evidence.py` 读取 `SHA256SUMS.txt` 的第一个字节便要求 `b"\r" not in raw`，否则抛出：

```
evidence/ci/SHA256SUMS.txt must use LF line endings
```

换言之，LF 口径不是纯约定，而是通过三层机制锁死的：

1. 提交层面：`.gitattributes` 把 LF 口径路径族的 eol 固定为 `lf`。
2. 工具层面：`check_ci_evidence.py::checksum_entries` 拒绝含 CR 的 `SHA256SUMS.txt`。
3. 测试层面：`tools/test_check_ci_evidence.py` 用仅含 `\n` 的 ASCII 文本生成 fixture，并以 `write_sums()` 产生相同风格的内容，确保回归不退回 CRLF。

`tools/test_gitattributes.py` 则从另一个方向验证属性自身正确：它通过 `git check-attr text eol` 查询真实仓库，断言 LF 口径路径返回 `{"text": "set", "eol": "lf"}`，证据路径返回 `"text": "unset"`，而普通文档保持 `"text": "unspecified"`。需要注意的是，该测试中使用的样例文件名只是示意（例如 `docs/blog/2026-01-01-summary.md`），真正的匹配依赖 `glob` 通配而非字面量；实际应使用仓库中存在的路径来避免误报。

### 对 CI 产物的影响

由于 `check_ci_evidence.py` 要求 `SHA256SUMS.txt` 为 LF 行尾，而该文件又位于 `evidence/ci/`，其自身既不属于 `-text` 列出的四条模式，也会被父级规则 `evidence/ci/**` 的 `-text -diff ...` 接管：它不参与文本转换，也不参与 diff，从而保持提交时的原始哈希。这带来一个重要的实践结论：**生成 `SHA256SUMS.txt` 的工具必须在 LF 环境中写盘，或在写入后用 `tr -d '\r'` 清理**。否则即使 `.gitattributes` 生效，也会因 `SHA256SUMS.txt` 内部残留 CR 而被校验器拒绝。

对于非 LF 口径路径，应保持 `-text` 不变。新增证据类型时不应简单地把它加进 `evidence/ci/**`，除非它确实由 CI 流水线生成并接受相同的 LF 口径契约；否则应沿用已有 `-text` 类别，并在 `check_*_evidence.py` 中显式注册路径。

**本节来源** 
- [.gitattributes:1-9](file://.gitattributes#L1-L9)
- [check_ci_evidence.py:52-90](file://tools/check_ci_evidence.py#L52-L90)
- [test_gitattributes.py:1-60](file://tools/test_gitattributes.py#L1-L60)

## 详细作业分析

### test job

`test` 是唯一运行在 `windows-latest` 的主线 job，其目的是保证图形应用、core、frontend、emit 和 sim 模块在 Windows 环境下能够格式化通过、lint 通过、构建通过并通过全部集成测试。

命令序列如下：

1. 检出仓库。
2. 使用 `dtolnay/rust-toolchain@stable`，附加 `rustfmt` 和 `clippy` 组件。
3. 使用 `Swatinem/rust-cache@v2` 恢复 Rust crate cache。
4. 执行 `cargo fmt --all --check`。
5. 执行 `cargo clippy --workspace --all-targets -- -D warnings`。
6. 执行 `cargo build --workspace`。
7. 执行 `cargo test --workspace`。

这一步没有自定义 artifact 上传。任何 step 返回非零退出码都会标记 job 失败。由于它是第一个被人类看到的 CI 结果，其稳定性最直接影响开发体验，因此不应添加 `continue-on-error`。

**本节来源** 
- [ci.yml:9-23](file://.github/workflows/ci.yml#L9-L23)

### golden job

`golden` job 的关键约束是 `fetch-depth: 0`，因为它需要完整的 git history 给证据检查脚本计算 commit。它会先运行 `python -m unittest discover -s tools -p "test_*.py"`，用于断言所有 `tools/test_check_*.py` 所期望的行为契约自身成立。

随后安装 Icarus Verilog，并依次执行三个检查器：

| 命令 | 入口脚本 | 校验内容 |
|---|---|---|
| `python tools/check_golden.py` | [tools/check_golden.py](file://tools/check_golden.py) | 用 `iverilog` 编译 waveform fixture 中的 tb 及 verilog 源码，再用 `vvp` 执行，将归一化输出与 `*.golden.txt` 对比 |
| `python tools/check_waveform.py` | [tools/check_waveform.py](file://tools/check_waveform.py) | 从 `T4_05_behavior.golden.txt` 提取带编号 tick，分别解析 Icarus 生成的 VCD 和 Verilite 输出的 VCD、CSV，比较 `q` 与 `result` |
| `cargo test -p verilite-tests --test t4_05_golden --test t4_05_behavior --test phase1a_counter` | Cargo test | 直接验证 Verilite 自身的 golden 行为与计数器接受标准 |

`check_golden.py` 中定义了多个 case，包括 `counter4`、`T4_05_behavior`、`V1_half_adder`、`V2_ripple_adder`、`V3_counter4`、`V4_shift8`、`V5_two_level`。当 `iverilog` 或 `vvp` 缺失时，脚本明确报错并返回非零码，这是 golden 被跳过而非静默通过的典型防御。

**本节来源** 
- [ci.yml:41-61](file://.github/workflows/ci.yml#L41-L61)
- [check_golden.py:1-90](file://tools/check_golden.py#L1-L90)
- [check_waveform.py:1-60](file://tools/check_waveform.py#L1-L60)

### fuzz job

`fuzz` job 在 `ubuntu-latest` 上限定 `timeout-minutes: 15`。它的输入不是真实用户输入，而是 `verilite-tests/src/bin/fuzz.rs` 中的 `Config::parse()` 参数集合：

| 参数 | 默认值 | 用途 |
|---|---:|---|
| `--seed` | `0x4e495246_5a4956495449` | 确定性随机种子 |
| `--seconds` | `60` | 最大模糊时长 |
| `--iterations` | 未设置 | 可选最大迭代次数 |
| `--target` | `both` | `parser`、`graph` 或 `both` |
| `--help` | — | 打印用法后返回 `Ok(None)` |

已知非法入参会触发 `invalid seed`、`invalid seconds`、`invalid iterations`、`unknown argument` 等错误消息；未知 target 字符串也会报错。因此 `fuzz` 的失败既可能来自被测代码 panic，也可能来自命令行解析。

CI 的命令实际分为两步：

1. `cargo build --release -p verilite-tests --bin fuzz`
2. `timeout --signal=INT --kill-after=5s 70s target/release/fuzz --seconds 60`

外层 `timeout` 提供硬上限 70 秒；`fuzz` 收到 SIGINT 后最多等待 5 秒退出，从而让 `failure()` 条件仍有机会触发上传。artifacts 名字是 `fuzz-current-case`，路径是 `target/fuzz-current.txt`。

注意：当前脚本没有自动把 fuzz 产出写回 `evidence/ci/<run id>/` 子目录，也没有生成 `SHA256SUMS.txt`。若需要与 release 规范一致，应补充以 `${{ github.run_id }}-${{ github.sha }}` 命名目录并计算哈希的步骤。

**本节来源** 
- [ci.yml:24-40](file://.github/workflows/ci.yml#L24-L40)
- [fuzz.rs:15-70](file://verilite-tests/src/bin/fuzz.rs#L15-L70)

### doc-check job

`doc-check` 不安装 Rust，也不需要 Python 3.12 以外的运行时之外的系统工具。它按顺序执行：

| 序号 | 命令 | 目的 |
|---|---|---|
| 1 | `python tools/check_doc.py` | 检查项目文档条目的一致性 |
| 2 | `python tools/check_ci_evidence.py` | 确认 `evidence/ci` 中的 run 元数据可被 manifest 索引 |
| 3 | `python tools/check_reference_evidence.py` | 确认 `evidence/reference` 的基准、JSON 和报告可审计 |
| 4 | `python tools/check_release_evidence.py` | 确认发布证据结构完整 |

这些检查都是幂等的文本比对，适合放入高频触发的合并前流程。它们不会重新执行昂贵任务，因此即使频繁运行也不应成为瓶颈。

`check_ci_evidence.py` 中内置了一组期望 job 名称常量：`EXPECTED_JOBS = ("doc-check", "fuzz", "golden", "licenses", "test")`，并且要求 manifest 的 `expected_jobs` 与之完全相等。新增或删除 job 时需要同步这里和 `ci.yml`，否则会直接报：

```
manifest expected_jobs differs from the five-job CI workflow
```

**本节来源** 
- [ci.yml:62-78](file://.github/workflows/ci.yml#L62-L78)
- [check_ci_evidence.py:15-20](file://tools/check_ci_evidence.py#L15-L20)

### licenses job

`licenses` job 使用 `EmbarkStudios/cargo-deny-action@v2`，命令为 `check`，参数为 `--all-features`，附加参数为 `licenses bans sources advisories`。它检查三类内容：许可证合法性、许可证禁用清单、来源信息与潜在安全建议。随后 `check_compliance.py` 再次核对已归档的第三方许可证清单。

这意味着 CI 中的许可证检查存在两层契约：cargo metadata 层和证据快照层。后者防止 `evidence/compliance/` 长期停滞。

**本节来源** 
- [ci.yml:79-103](file://.github/workflows/ci.yml#L79-L103)

## 依赖顺序与环境变量

### Job 级关系

`ci.yml` 中五个 job 没有声明 `needs`，因此它们是**完全并行**执行的。这一点非常重要：

- `golden` 依赖的 `iverilog` 安装失败不会影响 `test` 成功。
- `fuzz` 耗时最长，但由于独立执行，不会延迟其他 quick fail job。
- `doc-check` 与 `licenses` 只依赖代码快照，可在并行池中最快反馈。

如果希望新增 job 必须等待 golden，则需要显式添加 `needs: [golden]`，否则会退化为“仅提示失败而不在分支保护中阻塞”。

### Nightly 任务关系

夜间任务之间也没有依赖。`nightly-fuzz.yml` 的 `concurrency.group` 是 `nightly-fuzz`，`nightly-performance.yml` 是 `nightly-performance`，二者互不取消。取消行为由 `cancel-in-progress: false` 统一决定：新任务加入队列，现有任务继续运行。这种设置适合“保留每次夜间样本”的需求，但代价是 runner 队列可能被旧任务持续占用。

### 共享环境变量与缓存

| 名称 | 定义位置 | 作用 |
|---|---|---|
| `CARGO_TERM_COLOR=always` | 三个工作流的 env | 保证终端颜色始终输出，便于日志可读性 |
| `actions/checkout@v4` | 所有 job | 仓库快照 |
| `dtolnay/rust-toolchain@stable` | 所有 Rust job | 安装稳定版 toolchain |
| `Swatinem/rust-cache@v2` | 所有 Rust job | 缓存 cargo registry 和 target |
| `actions/setup-python@v5` | golden、doc-check、licenses | 安装 Python 3.12 |
| `VERILITE_STARTUP_OUTPUT` | [nightly-performance.yml](file://.github/workflows/nightly-performance.yml) | 传给 `verilite.exe`，写入启动阶段观测结果 |
| `pwsh` shell | [nightly-performance.yml](file://.github/workflows/nightly-performance.yml) | B4 步骤明确要求 PowerShell Core |

`cargo` 缓存 key 由 `Swatinem/rust-cache` 根据平台、toolchain、`Cargo.lock` 和工作区 `Cargo.toml` 自动生成。当前 YML 未指定自定义 `key`，因此不要假设固定 hash；修改依赖树后缓存会自动失效。

**本节来源** 
- [ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [nightly-fuzz.yml:1-36](file://.github/workflows/nightly-fuzz.yml#L1-L36)
- [nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)

## 本地复现方法

以下命令应在仓库根目录执行。除非另有说明，否则均不修改代码。

### 复现 test job

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace
```

### 复现 golden job

```text
python -m unittest discover -s tools -p "test_*.py"
sudo apt-get update && sudo apt-get install -y iverilog
python tools/check_golden.py
python tools/check_waveform.py
cargo test -p verilite-tests --test t4_05_golden --test t4_05_behavior --test phase1a_counter
```

如果本地没有 `iverilog`，应先安装；脚本会查找 `iverilog` 与 `vvp`，任一缺失均会导致退出码非零。

### 复现 fuzz job

```text
cargo build --release -p verilite-tests --bin fuzz
timeout --signal=INT --kill-after=5s 70s target/release/fuzz --seconds 60
```

如需调试某类解析器错误，可用 `--target parser`、`--target graph` 或 `--seed <整数>` 固定种子；`fuzz.rs` 中 `--help` 会打印所有合法参数。

### 复现 doc-check job

```text
python tools/check_doc.py
python tools/check_ci_evidence.py
python tools/check_reference_evidence.py
python tools/check_release_evidence.py
```

### 复现 licenses job

```text
cargo deny check --all-features licenses bans sources advisories
python tools/check_compliance.py
```

### 复现夜间模糊任务

将 CI 中的 `--seconds 3600 --seed "$GITHUB_RUN_NUMBER"` 替换为本地确定值：

```text
cargo build --release -p verilite-tests --bin fuzz
timeout --signal=INT --kill-after=10s 3610s target/release/fuzz --seconds 3600 --seed 42
```

### 复现夜间性能任务

在支持 desktop session 的 Windows 机器上：

```text
New-Item -ItemType Directory -Force target
rustc --version | Out-File -FilePath target/benchmark-environment.txt
cargo --version | Out-File -FilePath target/benchmark-environment.txt -Append
Get-CimInstance Win32_Processor | Select-Object Name, NumberOfCores, NumberOfLogicalProcessors | Format-List | Out-File -FilePath target/benchmark-environment.txt -Append
Get-CimInstance Win32_ComputerSystem | Select-Object TotalPhysicalMemory | Format-List | Out-File -FilePath target/benchmark-environment.txt -Append
cargo build --release --workspace
cargo build --release -p verilite-tests --example runtime_bench
cargo bench -p verilite-tests --bench b2_b3 --no-run
target/release/examples/runtime_bench.exe b1 target/b1.json
cargo bench -p verilite-tests --bench b2_b3 -- --measurement-time 5 --warm-up-time 1 --sample-size 10
target/release/examples/runtime_bench.exe b5 target/b5.json
$env:VERILITE_STARTUP_OUTPUT="$PWD/target/b4.json"
& target/release/verilite.exe
```

### 复现行尾归一化契约

用 `git check-attr` 逐项核对四类路径，确认它们落在预期区间：

```text
git check-attr text eol -- docs/blog/2026-11-16-summary.md
git check-attr text eol -- tools/check_ci_evidence.py
git check-attr text eol -- .github/workflows/ci.yml
git check-attr text eol -- evidence/ci/manifest.json
git check-attr text eol -- evidence/reference/summary.json
git check-attr text eol -- docs/001_requirement.md
```

对应输出应该是：前三条显示 `text: set` 与 `eol: lf`，第四条显示 `text: unset`，最后一条显示 `text: unspecified`。若要执行自动化复核，可调用：

```text
python -m unittest tests.test_gitattributes -v
```

`test_gitattributes.py` 在未找到 `git` 时会主动跳过整个套件，因此缺少 git 不构成 CI 级别的失败，但会掩盖属性漂移。

### 校验 SHA256SUMS.txt 的 LF 约束

由于 `check_ci_evidence.py` 会在读取首个字节时排除 CR，可在 Linux 或 WSL 上复现同样的拒绝对：

```text
python -c "
import sys
from pathlib import Path
data = Path('evidence/ci/SHA256SUMS.txt').read_bytes()
assert b'\r' not in data, 'rejected by checksum_entries'
print('LF OK')
"
```

生产验证应改用 `python tools/check_ci_evidence.py`，它还会同时校验 manifest 结构、`runs` 计数、`directory` 命名、`sha256` 字段集合、日志归档 CRC、日志成员中的失败标记，以及最终路径集是否与 manifest 期望一致。

## 性能基准与产物结构

### Criterion 基准定义

[verilite-tests/Cargo.toml](file://verilite-tests/Cargo.toml) 声明了一个 `harness = false` 的 `[bench]`，name 为 `b2_b3`。对应的实现位于 [b2_b3.rs](file://verilite-tests/benches/b2_b3.rs)。

| 基准函数 | Criterion 名称 | 含义 |
|---|---|---|
| `run_b2` | `B2 simulation/10000 cycles` | 对展平 netlist 反复执行 `step_cycle` 与 `drain_events` |
| `benchmark` 中的 `Project::from_json` | `B3 project load` | 把预加载的 `data/b2.json` 反序列化为项目 |

`b2_b3.rs` 使用 `BatchSize::SmallInput` 和 `black_box` 防止编译器优化掉仿真循环，同时基准函数名称中的斜杠会被 Criterion 转换为报告目录名。因此输出目录中包含 `b2 simulation_10000 cycles` 与 `b3 project load`。

### 其他测量项

| 标识 | 目标 | 产物 |
|---|---|---|
| B1 | headless UI pass proxy | `target/b1.json` |
| B2 | Criterion simulation | `target/criterion/.../b2 simulation_10000 cycles/` |
| B3 | Criterion project load | `target/criterion/.../b3 project load/` |
| B4 | main 到首个 UI 渲染代理 | `target/b4.json`，由 `VERILITE_STARTUP_OUTPUT` 控制 |
| B5 | 进程 RSS | `target/b5.json` |

### Criterion 报告目录结构

```mermaid
graph TB
    Root["target/criterion"] --> Summary["summary.json（由 Criterion 写入）"]
    Root --> B2["b2 simulation_10000 cycles"]
    Root --> B3["b3 project load"]
    B2 --> B2Base["base"]
    B2 --> B2Change["change"]
    B2 --> B2New["new"]
    B2 --> B2Report["report/index.html"]
    B3 --> B3Base["base"]
    B3 --> B3Change["change"]
    B3 --> B3New["new"]
    B3 --> B3Report["report/index.html"]
```

**图表来源** 
- [b2_b3.rs:26-41](file://verilite-tests/benches/b2_b3.rs#L26-L41)
- [nightly-performance.yml:44-65](file://.github/workflows/nightly-performance.yml#L44-L65)

### artifact 内容

性能 job 的 `actions/upload-artifact@v4` 包含：

| 路径 | 类型 | 用途 |
|---|---|---|
| `target/b1.json` | 结构化测量 | B1 代理测量 |
| `target/b4.json` | 结构化测量 | B4 启动到首帧代理测量 |
| `target/b5.json` | 结构化测量 | B5 内存驻留大小 |
| `target/benchmark-environment.txt` | 环境清单 | rustc、cargo、CPU 核数、物理内存 |
| `target/criterion/` | 整目录 | Criterion base/new/change 报告 |

CI 没有上传 `commands.txt`、`environment.json`、`summary.json` 中其余字段；那些更偏向 `tools/measure_windows_startup.py` 与手动归档流程的产物。若要让夜间性能 job 与 `evidence/reference/<sha>/` 完全一致，需要新增一个把 JSON 和 `target/criterion` 复制到 `evidence/reference/${{ github.sha }}/` 的步骤，并按已有习惯生成 `SHA256SUMS.txt`。

## 常见问题与排查

### Icarus Verilog 缺失导致 golden 或 waveform 检查跳过

现象：golden job 在 `Install Icarus Verilog` 之前失败，或者日志出现 `FAIL: missing iverrilog, vvp`。

原因：[tools/check_golden.py](file://tools/check_golden.py) 通过 `shutil.which("iverilog")` 与 `shutil.which("vvp")` 寻找工具。若找不到，则立即返回非零码。此外，`check_golden.py` 的超时是 120 秒，超出后返回 `None`，会累计一次失败计数。

排查步骤：

1. 确认 job 已经执行 `apt-get install -y iverilog`。
2. 在 CI 日志中搜索 `FAIL: missing`。
3. 在 Ubuntu runner 上直接执行 `which iverilog` 和 `which vvp`。
4. 如果只缺 `vvp`，检查 `verilator-tools` 或 `iverilog` 安装包是否提供了 `vvp` 可执行文件。

### Windows 启动时序测量失败

`nightly-performance.yml` 的 B4 步骤使用 `pwsh` shell，并且依赖 `VERILITE_STARTUP_OUTPUT` 环境变量。当前 job 设置了 `continue-on-error: true`，所以单次 Windows 启动测量失败不会立刻让整个 job 失败，但 artifact 中可能缺少 `target/b4.json`。

常见原因是：

- 桌面会话不可交互，无法创建窗口。
- `VERILITE_STARTUP_OUTPUT` 的路径不能被被测进程写出。
- `verilite.exe` 因缺少字体或资源提前退出。
- 首次启动超时时，PowerShell 脚本未捕获异常而中断后续步骤。

排查方式：先在本地以相同 shell 复跑 B4 命令，观察是否能生成 `target/b4.json`；再检查 `evidence/reference/<sha>/b4-windows/` 中是否存在 `SHA256SUMS.txt`、`b4-windows-startup.csv`、`b4-windows-startup.json`。若本地有 `measure_windows_startup.py`，可用于读取 CSV、校验窗口标题、尺寸、超时与预算标志，并将 `within_budget` 与统计摘要输出到一致性报告中。

### Criterion 报告版本差异

Criterion 0.5 的 `base`、`new` 和 `change` 目录可能随版本微调 schema。当前 CI 只执行 `cargo bench ... --no-run`，然后执行两次不同参数的测量，最后将整个 `target/criterion/` 作为 artifact 上传。如果 diff 工具直接比较 `estimates.json` 或 `tukey.json`，版本号或数值精度变化都可能表现为“报告不一致”。

建议的区分方式：

| 情况 | 判断 |
|---|---|
| benchmark name、case count、输出文件名改变 | 代码或基准函数变更，属于有效 diff |
| `base/tukey.json`、`new/tukey.json` 数值量级发生系统性偏移 | 可能来自 runner CPU 频率、热机或 Criterion 版本变化 |
| `estimate.json` 中的置信区间明显扩大 | 样本数太小或 runner 抖动 |
| `index.html` 结构改变 | 仅说明 `criterion` 二进制版本更新 |

当前 `b2_b3.rs` 固定了 `--measurement-time 5 --warm-up-time 1 --sample-size 10`，这使得三次 run 之间的可比性高于默认值，但不能消除硬件差异。若要严格回归，应当锁定 Criterion 与 Rust toolchain，并在 `benchmark-environment.txt` 中加入 `rustc --version` 和 `cargo --version`，当前性能 job 已满足该要求。

### Fuzz 结果不稳定

`fuzz.rs` 默认 `--seconds 60`，而 CI 使用 `timeout 70s`。如果模糊驱动没有响应 SIGINT，外层 timeout 会以 `--kill-after=5s` 强制终止，此时 `target/fuzz-current.txt` 可能尚未刷新。这就是上传 step 使用 `if-no-files-found: ignore` 的原因。

若需要稳定复现，使用 `--seed` 传入与 CI 相同的运行号，或在本地改用 `--target parser` 缩小搜索空间。若问题发生在 `graph` target，优先检查图节点 ID、端口 ID 与实例路径的边界条件。

### doc-check 与 licenses 误报

`doc-check` 失败通常意味着 `evidence/ci/manifest.json` 与实际归档不匹配；`licenses` 失败可能是新增依赖出现在 `deny.toml` 的黑名单，或 `third-party-licenses.tsv` 与 cargo metadata 不符。请先重跑：

```text
python tools/check_ci_evidence.py
python tools/check_reference_evidence.py
python tools/check_release_evidence.py
cargo deny check --all-features licenses bans sources advisories
python tools/check_compliance.py
```

其中 `check_release_evidence.py` 和 `check_reference_evidence.py` 都不需要网络连接，适合在离线仓库中进行最终核验。

### `.gitattributes` 与 LF 口径导致的校验失败

如果 `SHA256SUMS.txt` 在 Windows 上被写成 CRLF，`check_ci_evidence.py` 会在 `checksum_entries` 的第一个 byte check 处抛错，而不是走后面的哈希比对流程。典型告警：

```
evidence/ci/SHA256SUMS.txt must use LF line endings
```

常见成因有三类：

1. 用 Windows 记事本或某些 IDE 插件保存了 `evidence/ci/SHA256SUMS.txt`；该行虽然匹配 `-text`，但它不在任何 `eol=` 声明中，因此不受 `text eol=lf` 保护，也不会得到 LF 修复。
2. 新增证据文件直接落到 `evidence/ci/` 下而未经过正确的生成脚本，脚本内部使用了 CRLF 换行。
3. 有人试图用 `git add -f` 绕过属性，但 `SHA256SUMS.txt` 的内容已经变成 CRLF。

排查思路：先确认文件所在目录的实际属性归属，再区分是 `.gitattributes` 遗漏还是文件内容本身不合法。

```text
git check-attr text eol evidence/ci/SHA256SUMS.txt
hexdump -C evidence/ci/SHA256SUMS.txt | head -3
python -m unittest tools.test_check_ci_evidence -v
```

对 `doc-check` 而言，只要 `check_ci_evidence.py` 在 `verify archived CI evidence` 步骤通过，就足以证明本次 checkout 产生的 LF 口径与 snapshot 兼容；不需要单独解释每个 `eol=lf` 行的存在价值。

**本节来源** 
- [check_golden.py:90-180](file://tools/check_golden.py#L90-L180)
- [check_waveform.py:60-140](file://tools/check_waveform.py#L60-L140)
- [measure_windows_startup.py:1-100](file://tools/measure_windows_startup.py#L1-L100)
- [nightly-performance.yml:20-65](file://.github/workflows/nightly-performance.yml#L20-L65)
- [check_ci_evidence.py:52-90](file://tools/check_ci_evidence.py#L52-L90)

## 新增 CI job 最小模板

下面给出新增一个 lint 类 job 的最小结构。YAML 需添加到 `jobs:` 下，并保持与其他 job 一致的缩进。

### Yaml snippet

```yaml
  lint-extra:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - name: Run extra lint
        run: cargo check --workspace
      - name: Upload logs on failure
        if: failure()
        uses: actions/upload-artifact@v4
        with:
          name: lint-extra-logs
          path: target/
          if-no-files-found: ignore
```

配套 script 应放在 `tools/`，配套测试应放在相应 crate 的 `tests/`。对于可执行工具，建议按如下模式组织：

| 层级 | 示例 | 职责 |
|---|---|---|
| YAML | `jobs.lint-extra.steps[*].run` | 触发命令、设置超时、上传 artifact |
| Script | `tools/check_extra.py` | 读仓库路径、扫描文件、打印 PASS/FAIL 与非零退出码 |
| Test | `tools/test_check_extra.py` | 用已知 good、bad、missing 输入验证 checker 断言 |
| Evidence | `evidence/ci/<run id>-<commit>/extra.json` | 供 `check_*_evidence.py` 索引和哈希 |

如果该 job 需要复用 golden 环境，应从 `actions/setup-python@v5` 开始，并考虑加入 `fetch-depth: 0`，因为多数证据验证脚本会通过 git 命令取得提交哈希。

### 新增 job 的检查清单

| 检查项 | 说明 |
|---|---|
| 触发范围 | 是否在 `pull_request` 和 `push.master` 中重复执行成本过高 |
| 超时 | 长时间 task 必须设置 `timeout-minutes` |
| 失败策略 | 合并门禁应失败即阻断；夜间探索类任务才适合 `continue-on-error` |
| 缓存 | 是否复用 `Swatinem/rust-cache@v2` |
| 依赖 order | 是否需要 `needs: [golden | doc-check]` |
| artifact | 是否定义 `name`、`path` 和 `if-no-files-found: ignore` |
| 本地可复现 | README 或本文件中是否有等效命令行 |
| 证据归档 | 是否应有 `evidence/<scope>/<run id>-<sha>/` 目录和 `SHA256SUMS.txt` |
| LF 契约 | 产物是否落盘 LF；是否会被 `.gitattributes` 错误地转换成 CRLF |
| 期望 job 集合 | 是否需要同步 `check_ci_evidence.py::EXPECTED_JOBS` 与 manifest |

## 结论

Verilite 的 CI 把快速门禁、形式化 golden 校验、边界模糊测试、文档一致性检查和许可证合规分成了职责清晰的五个并行 job，并用两个独立的 nightly 工作流承担耗时较长的探索性工作。`ci.yml` 没有显式 job 依赖，因此并行度最高、失败可见性最好；夜间任务则以确定性 cron 时间和不可取消并发群保护历史样本。

实际落地中最容易出错的位置有三个：第一，golden 和 waveform 检查强依赖 `iverilog`/`vvp`，缺失时应看到明确的 `FAIL: missing ...` 而不是静默通过；第二，`nightly-performance` 启用 `continue-on-error`，不能只看 job 颜色，必须检查 `nightly-performance-baselines` 中 JSON 与 criterion 目录是否完整；第三，`manifest.json` 中记录的 expected jobs 是未来自动化核查的合约，新增或删除 job 时应同步更新相关证据校验逻辑。

`.gitattributes` 补充了另一层容易被忽视的硬性契约：LF 口径路径族在提交与检出两端都保持 LF，而证据目录统一走 `-text` 保持不变，再由 `check_ci_evidence.py` 用字节级检查把 CRLF 挡在 `SHA256SUMS.txt` 之外。这三者叠加，才能把“LF 口径”从个人开发习惯提升为可审计、可回归的工程属性。

建议在后续迭代中：为夜间模糊和性能任务补充基于 run id 的归档步骤，把 `target/criterion`、`b1.json`、`b4.json`、`b5.json` 与 `benchmark-environment.txt` 一并落盘到 `evidence/`；在 fuzz 输出稳定后可再生成 `SHA256SUMS.txt`；对新增 job 始终遵循 script + test pair 的结构，避免只添加 YAML 而无法本地复现；新增证据类型时明确它应归属 `-text` 还是 `text eol=lf`，并在 `tools/test_gitattributes.py` 中补上一句路径断言。