# CI 流水线与证据体系

<cite>
**本文引用的文件**
- [.github/workflows/ci.yml](file://.github/workflows/ci.yml)
- [.github/workflows/nightly-fuzz.yml](file://.github/workflows/nightly-fuzz.yml)
- [.github/workflows/nightly-performance.yml](file://.github/workflows/nightly-performance.yml)
- [deny.toml](file://deny.toml)
- [tools/check_ci_evidence.py](file://tools/check_ci_evidence.py)
- [tools/test_check_ci_evidence.py](file://tools/test_check_ci_evidence.py)
- [tools/check_compliance.py](file://tools/check_compliance.py)
- [tools/test_check_compliance.py](file://tools/test_check_compliance.py)
- [tools/check_golden.py](file://tools/check_golden.py)
- [tools/check_waveform.py](file://tools/check_waveform.py)
- [tools/check_doc.py](file://tools/check_doc.py)
- [tools/check_reference_evidence.py](file://tools/check_reference_evidence.py)
- [tools/check_release_evidence.py](file://tools/check_release_evidence.py)
- [tools/test_check_release_evidence.py](file://tools/test_check_release_evidence.py)
- [evidence/ci/manifest.json](file://evidence/ci/manifest.json)
- [evidence/ci/SHA256SUMS.txt](file://evidence/ci/SHA256SUMS.txt)
- [evidence/compliance/manifest.json](file://evidence/compliance/manifest.json)
- [evidence/compliance/SHA256SUMS.txt](file://evidence/compliance/SHA256SUMS.txt)
- [evidence/release/v0.1.0/SHA256SUMS.txt](file://evidence/release/v0.1.0/SHA256SUMS.txt)
- [docs/closeout/08-archive-and-signoff.md](file://docs/closeout/08-archive-and-signoff.md)
</cite>

## 目录

1. [引言](#引言)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能考虑](#性能考虑)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)
10. [附录：新增自动化检查接入模板](#附录新增自动化检查接入模板)

## 引言

Verilite 的持续集成与证据体系通过三个 GitHub Actions 工作流和一组 Python 校验脚本，把「可执行构建、测试、模糊测试、波形与文档检查、许可证合规、发布包签名表」统一归档为带 SHA-256 摘要的可回溯产物。仓库中现有的 `evidence/` 树由 manifest、`SHA256SUMS.txt` 与每份产物的运行时数据组成；每次归档都可通过本地工具重新验证。

本档主要面向维护者回答以下问题：

- 每个作业运行什么命令、在什么条件下触发、上传到哪个产物位置。
- 夜间模糊测试与基准采集的职责边界与输出路径。
- `ci`、`compliance`、`reference`、`release` 四类证据目录的结构含义。
- `cargo-deny` 白名单与约束如何阻止非预期依赖。
- 如何通过 manifest 和 checksum 复现并校验某次运行结果。
- 新增一项自动化检查需要修改哪些文件和顺序。

## 项目结构

仓库使用 Rust workspace 组织源码，CI 逻辑集中在 `.github/workflows/`，证据生成与校验集中在 `tools/`，已归档产物固定在 `evidence/`。

```mermaid
graph TB
    subgraph "工作流"
        CI[".github/workflows/ci.yml"]
        NightlyFuzz[".github/workflows/nightly-fuzz.yml"]
        NightlyPerf[".github/workflows/nightly-performance.yml"]
    end

    subgraph "源代码工件"
        Workspace["Rust workspace"]
        VeriliteCore["verilite-core"]
        VeriliteApp["verilite-app"]
        Frontend["verilite-frontend"]
        Sim["verilite-sim"]
        Emit["verilite-emit"]
        Tests["verilite-tests"]
    end

    subgraph "证据层"
        CiEvidence["evidence/ci/<run_id>-<commit>/"]
        Compliance["evidence/compliance/"]
        Reference["evidence/reference/"]
        Release["evidence/release/v0.1.0/"]
    end

    subgraph "校验脚本"
        CheckCi["check_ci_evidence.py"]
        CheckCompliance["check_compliance.py"]
        CheckRelease["check_release_evidence.py"]
        CheckDoc["check_doc.py"]
        CheckGolden["check_golden.py"]
        CheckWave["check_waveform.py"]
    end

    Workspace --> Tests
    CI --> Tests
    CI --> CheckDoc
    CI --> CheckGolden
    CI --> CheckWave
    CI --> CheckCi
    CI --> CheckCompliance
    CI --> CheckRelease
    NightlyFuzz --> Tests
    NightlyPerf --> Workspace
    Tests --> CiEvidence
    Compliance --> CheckCompliance
    Reference --> CheckReferenceEvidence
    Release --> CheckRelease
```

图中上层负责触发任务，中间层产出可执行工件，下层负责固化证据，最外层用 Python 脚本防止证据被静默篡改。

**图示来源**
- [.github/workflows/ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [.github/workflows/nightly-fuzz.yml:1-36](file://.github/workflows/nightly-fuzz.yml#L1-L36)
- [.github/workflows/nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)

**章节来源**
- [.github/workflows/ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [.github/workflows/nightly-fuzz.yml:1-36](file://.github/workflows/nightly-fuzz.yml#L1-L36)
- [.github/workflows/nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)

## 核心组件

### 五个 CI 作业

| 作业 | 运行环境 | 触发条件 | 主要命令 | 失败产物或上传位置 |
|---|---|---|---|---|
| `test` | `windows-latest` | `push` 到 `master`、任意 `pull_request` | `cargo fmt --all --check`、`cargo clippy --workspace --all-targets`、`cargo build --workspace`、`cargo test --workspace` | 无额外 artifacts |
| `golden` | `ubuntu-latest` | 同上 | `python -m unittest discover -s tools -p "test_*.py"`、安装 Icarus Verilog、`python tools/check_golden.py`、`python tools/check_waveform.py`、指定 golden 与行为测试 | 无额外 artifacts |
| `doc-check` | `ubuntu-latest` | 同上 | `python tools/check_doc.py`、`python tools/check_ci_evidence.py`、`python tools/check_reference_evidence.py`、`python tools/check_release_evidence.py` | 无额外 artifacts |
| `licenses` | `ubuntu-latest` | 同上 | `EmbarkStudios/cargo-deny-action@v2 check --all-features licenses bans sources advisories`、`python tools/check_compliance.py` | 无额外 artifacts |
| `fuzz` | `ubuntu-latest` | 同上，最多运行 15 分钟 | `cargo build --release -p verilite-tests --bin fuzz`、`timeout --signal=INT --kill-after=5s 70s target/release/fuzz --seconds 60` | `actions/upload-artifact@v4` 写入 `fuzz-current-case`，内容为 `target/fuzz-current.txt` |

`golden` 的作业会先运行 `tools/` 下的所有单元测试；随后安装外部工具 Icarus Verilog，用于把期望波形与 Golden table 与实际仿真输出做差异比较；最后再跑一次只针对 Verilite 自身的 golden 和行为回归测试。

**章节来源**
- [.github/workflows/ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)

### 夜间任务

`nightly-fuzz.yml` 在每天 UTC 19:00 或由 `workflow_dispatch` 手动触发。它在工作组 `nightly-fuzz` 下执行且不允许取消进行中实例；作业上限 75 分钟，实际 fuzz 运行约一小时，并通过 `--seed "$GITHUB_RUN_NUMBER"` 让多次运行的随机种子具备可区分性。失败时上传产物名为 `nightly-fuzz-current-case`。

`nightly-performance.yml` 在每天 UTC 20:00 或手动触发。它以 `continue-on-error: true` 采集基线，避免一次测量失败影响整个仓库状态。记录 Rust、Cargo、CPU 核数与内存到 `target/benchmark-environment.txt`；构建 workspace、运行例子程序、提前编译 criterion benchmark，然后收集 B1、B2、B3、B4、B5 的结果。最终上传产物名为 `nightly-performance-baselines`，内容包含：

- `target/b1.json`
- `target/b4.json`
- `target/b5.json`
- `target/benchmark-environment.txt`
- `target/criterion/`

注意该工作流对测量步骤统一使用 `if: always()`，因此即使某步之前失败也会继续采集其余指标；上传 step 则仅在有产物时生效。

**章节来源**
- [.github/workflows/nightly-fuzz.yml:1-36](file://.github/workflows/nightly-fuzz.yml#L1-L36)
- [.github/workflows/nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)

### 合规门禁

`deny.toml` 控制 cargo-deny 的行为，相关字段如下：

| 配置路径 | 取值 | 含义 |
|---|---|---|
| `graph.all-features` | `true` | 基于启用全部 features 后的依赖图进行检查，降低遗漏可选依赖的风险 |
| `advisories.yanked` | `deny` | 被上游 yank 的 crate 直接导致失败 |
| `licenses.confidence-threshold` | `0.93` | 置信度低于此值的许可识别将不会被当作明确结果 |
| `licenses.allow` | MIT、Apache-2.0、BSD-2-Clause、BSD-3-Clause、ISC、Zlib、0BSD、Unicode-3.0、BSL-1.0、OFL-1.1、Ubuntu-font-1.0，以及 Apache-2.0 WITH LLVM-exception | 不在白名单中的许可表达式无法通过 |
| `bans.multiple-versions` | `warn` | 同一 crate 出现多个版本时发出警告，但不会单独中断流水（配合 `licenses ok` 仍可通过） |
| `bans.wildcards` | `deny` | 直接使用通配符版本的依赖会被拒绝 |
| `bans.allow-wildcard-paths` | `true` | 允许 path source 中出现通配符路径，避免本地开发路径声明破坏门禁 |
| `sources.unknown-registry` | `deny` | 未注册到受信任 registry 的 crate 会失败 |
| `sources.unknown-git` | `deny` | 来自未知 git 源的 crate 会失败 |
| `sources.allow-registry` | crates.io 索引 | 只接受显式允许的 registry |

由于 `wildcards=deny`、`unknown-registry=deny` 与 `unknown-git=deny` 共同作用，提交任何未纳入 Cargo.lock 或非 crates.io 索引的版本声明都可能使 `licenses` 作业失败。`multiple-versions=warn` 表示重复 crate 只是告警，但如果其依赖引入了黑名单许可，仍然会被 `licenses` 规则阻断。

**章节来源**
- [deny.toml:1-34](file://deny.toml#L1-L34)
- [.github/workflows/ci.yml:88-103](file://.github/workflows/ci.yml#L88-L103)

### 证据生命周期

证据不是“运行即丢弃”的日志，而是通过 manifest + `SHA256SUMS.txt` 双重固定的对象。典型流程是：

1. 工作流运行对应 job，产出运行时 JSON、汇总信息、压缩日志和产物文件。
2. 归档阶段在每个 run 目录中写入 `run.json`、`logs.zip`、`summary.json` 及按 run 计数的元数据。
3. `evidence/ci/SHA256SUMS.txt` 列出这些文件的 SHA-256。
4. `manifest.json` 中的 `sha256` 字典提供同一批文件的摘要，同时记录 `run_count`、`expected_jobs`、仓库名与归档时间。
5. `check_ci_evidence.py` 验证 manifest、JSON 字段、日志 zip 是否完整、是否存在 failure 标记，并把当前磁盘摘要与清单比对。
6. `check_release_evidence.py` 只校验 `evidence/release` 下的签发表与其 closeout signoff 页面的一致性，不重新计算外部二进制包的 digest。

```mermaid
flowchart TD
    Start(["工作流运行完成"]) --> Build["构建 workspace 与测试目标"]
    Build --> RunChecks["运行格式、lint、测试、golden、waveform、doc 与 deny 检查"]
    RunChecks --> Artifacts{"产生可归档输出?"}
    Artifacts -->|否| End(["结束"])
    Artifacts -->|是| Archive["写入 evidence/<scope>/<run_id>-<commit>/"]
    Archive --> Manifest["更新 manifest.json 与 run_count"]
    Manifest --> Sumsums["生成 evidence/<scope>/SHA256SUMS.txt"]
    Sumsums --> Verify["运行对应 check_* 脚本"]
    Verify --> Pass{"校验成功?"}
    Pass -->|否| Fail(["失败并阻止合并"])
    Pass -->|是| Done(["证据可回溯"])
```

**图示来源**
- [.github/workflows/ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [tools/check_ci_evidence.py:1-223](file://tools/check_ci_evidence.py#L1-L223)
- [tools/check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)
- [tools/check_release_evidence.py:1-120](file://tools/check_release_evidence.py#L1-L120)

**章节来源**
- [evidence/ci/manifest.json](file://evidence/ci/manifest.json)
- [tools/check_ci_evidence.py:1-223](file://tools/check_ci_evidence.py#L1-L223)
- [tools/check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)
- [tools/check_release_evidence.py:1-120](file://tools/check_release_evidence.py#L1-L120)

## 架构总览

```mermaid
sequenceDiagram
    participant Push as "Git push / Pull Request"
    participant GH as "GitHub Actions"
    participant Jobs as "test / fuzz / golden / doc-check / licenses"
    participant Evidence as "evidence/"
    participant Checker as "tools/check_*.py"

    Push->>GH: 触发工作流
    GH->>Jobs: 并行调度五类作业
    Jobs->>Evidence: 写入 run 目录、manifest、SHA256SUMS.txt
    GH->>Checker: doc-check 与 licenses 运行校验
    Checker->>Evidence: 读取 manifest 与 SHA256SUMS.txt
    Checker-->>GH: 返回 PASS 或 FAIL
```

**图示来源**
- [.github/workflows/ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [tools/check_ci_evidence.py:1-223](file://tools/check_ci_evidence.py#L1-L223)
- [tools/check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)

## 详细组件分析

### CI 证据目录结构

`evidence/ci/` 以 `<run_id>-<short_commit>` 作为子目录命名约定，每个目录代表一次已归档的工作流运行。顶层固定存在两个文件：

- `manifest.json`
- `SHA256SUMS.txt`

#### manifest.json 关键字段

| 字段 | 类型 | 含义 |
|---|---|---|
| `schema_version` | `1` | 清单规范版本，当前只接受 `1` |
| `project` | `"Verilite"` | 项目标识 |
| `archived_date` | `YYYY-MM-DD` | 最近一次证据归档日期 |
| `repository` | `"TangCan/Verilite"` | GitHub 仓库标识 |
| `expected_jobs` | 字符串数组 | 期望的作业集合，当前必须严格等于 `["doc-check","fuzz","golden","licenses","test"]` |
| `run_count` | 整数 | 当前 `runs` 数组的实际条目数量 |
| `archive_policy` | 字符串 | 归档策略说明；已有策略要求保留原始运行元数据、`logs.zip` 以及归一化的 `gh run view` 摘要，不重复存放冗余提取日志 |
| `runs` | 对象数组 | 按归档时间追加的新运行 |

每条 `runs[*]` 包含：

| 字段 | 约束 | 含义 |
|---|---|---|
| `run_id` | 十进制字符串 | GitHub Actions run id |
| `commit` | 40 位十六进制 | 触发的 HEAD commit |
| `directory` | `<run_id>-<commit[:7]>` | 证据目录名，必须与 run_id 和 commit 前缀一致 |
| `sha256.run.json` | 64 位十六进制 | `run.json` 摘要 |
| `sha256.logs.zip` | 64 位十六进制 | `logs.zip` 摘要 |
| `sha256.summary.json` | 64 位十六进制 | `summary.json` 摘要 |

#### run_count 的含义与递增规则

- `run_count` 必须等于 `runs` 数组长度。
- 新归档只会追加元素，不应清空数组。
- `check_ci_evidence.py` 还要求至少保留最近 8 条 CI 运行，防止过早清除历史证据。
- 新增 run 后，除更新 `run_count` 外，还要在 `SHA256SUMS.txt` 中登记 `manifest.json` 与新增 run 目录内三个文件的摘要；否则完整性校验失败。

```mermaid
flowchart TD
    NewRun(["新增工作流运行"]) --> AddRun["向 runs 追加对象"]
    AddRun --> UpdateCount["设置 run_count = runs 长度"]
    UpdateCount --> WriteDirs["写入 run.json、logs.zip、summary.json"]
    WriteDirs --> HashFiles["为三份文件计算 SHA-256"]
    HashFiles --> AppendManifest["更新 manifest.sha256 与 SHA256SUMS.txt"]
    AppendManifest --> AssertLen["断言 run_count >= 8"]
    AssertLen --> AssertJobs["断言 expected_jobs 与五作业一致"]
    AssertJobs --> Complete(["完成归档"])
```

**图示来源**
- [evidence/ci/manifest.json](file://evidence/ci/manifest.json)
- [tools/check_ci_evidence.py:1-223](file://tools/check_ci_evidence.py#L1-L223)

#### 运行目录内容

每个 `46135524390-745d61e/` 这类目录都应只有三样东西：

- `run.json`：原始 run 元数据。
- `logs.zip`：按 job 命名的顶级日志文件压缩包。
- `summary.json`：由 `gh run view` 产生的标准化摘要。

`logs.zip` 内部不得包含绝对路径、`..` 片段或 Windows 反斜杠；成员列表必须去重；不能存在 `[error]` 或 `::error` 形式的失败标记；顶级成员必须是恰好覆盖 `doc-check`、`fuzz`、`golden`、`licenses`、`test` 五类日志的文件，且文件名不允许为空。

**章节来源**
- [evidence/ci/manifest.json](file://evidence/ci/manifest.json)
- [evidence/ci/SHA256SUMS.txt](file://evidence/ci/SHA256SUMS.txt)
- [tools/check_ci_evidence.py:1-223](file://tools/check_ci_evidence.py#L1-L223)

### 合规证据目录结构

`evidence/compliance/` 记录一次 cargo-deny 扫描的输入哈希、工具版本、命令与产物摘要。当前固定产物包括：

- `cargo-deny-0.22.2-check.txt`
- `third-party-licenses.tsv`
- `manifest.json`
- `SHA256SUMS.txt`

#### manifest.json 语义

| 字段类别 | 内容 |
|---|---|
| 标识 | `schema_version`、`project`、`source_commit`、`generated_date` |
| 工具 | `tool.name`、`tool.version`、`tool.release_asset`、`tool.release_asset_sha256` |
| 输入 | `input_hash_normalization`、`platform`、`tracked_worktree_clean_at_generation`、`inputs_sha256` |
| 输出 | `outputs_sha256` |
| 命令 | `command`、`inventory_command` |
| 结果 | `advisories`、`bans`、`licenses`、`sources`、`unmatched_license_allowances`、`third_party_package_count`、`license_expression_column_count`、`remaining_warning_policy` |
| 局限 | `limitations` 列明该证据不构成完整 notice 文件、不是人签、也不能替代参考机器度量 |

输入强制为 `Cargo.toml`、`Cargo.lock`、`deny.toml`，并在计算前进行 CRLF 到 LF 的规范化。输出必须有且只有一个 `.txt` 报告和一个 `.tsv` 清单。

#### TSV 清单校验

`third-party-licenses.tsv` 的第一行第一列必须为 `crate`，后续列数为 `license_expression_column_count`。数据行的第一个单元格不能为空或重复；第 2 列之后每个单元格只能为空或 `X`；每行至少有一列包含 `X`。package 行数必须等于 `third_party_package_count`。

#### report 摘要要求

报告文本中必须包含四段检查通过语句：`advisories ok, bans ok, licenses ok, sources ok`。未匹配的许可豁免次数必须为零。

**章节来源**
- [evidence/compliance/manifest.json:1-42](file://evidence/compliance/manifest.json#L1-L42)
- [evidence/compliance/SHA256SUMS.txt:1-3](file://evidence/compliance/SHA256SUMS.txt#L1-L3)
- [tools/check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)

### 参考证据目录结构

`evidence/reference/` 存放参考机器的基线，其中常见组织方式是短 commit 目录加平台子目录：

- `5ac3f81/`：含 `b1-proxy.json`、`b3-proxy.json`、`b4-proxy.json`、`b5.json`、`environment.json`、`commands.txt`、`summary.json`、`SHA256SUMS.txt` 以及 `criterion/` 报告。
- `cc273b7/acceptance/`：同构的验收产物，另含 `diagnostics/b1-rerun-{1,2,3}.json` 与 `first-run-b1-proxy.json`。
- `466c399/b4-windows/`、`7f9a0a3/b4-windows/`：Windows 启动耗时 CSV 与 JSON。

criterion 报告进一步分为 `base/`、`new/`、`change/` 与 `report/`。每个基准用例通常包含 `benchmark.json`、`estimates.json`、`sample.json`、`tukey.json`，以及 HTML 报告入口。该结构由 reference acceptance 与基准测量产物组合而成，是判断未来运行是否发生回退的基线参照。

**章节来源**
- [tools/check_reference_evidence.py](file://tools/check_reference_evidence.py)
- [tools/test_reference_acceptance.py](file://tools/test_reference_acceptance.py)

### 发布证据结构与校验逻辑

`evidence/release/v0.1.0/SHA256SUMS.txt` 是一个 ASCII、LF 换行的 sha256sum 风格列表。每行必须由 64 位十六进制哈希、空格或星号与相对文件名构成。当前两个条目是：

- `Verilite-0.1.0-windows-x86_64.zip`
- `Verilite-0.1.0-src.zip`

`check_release_evidence.py` 的主要断言包括：

1. `evidence/release` 目录存在。
2. 至少找到一个 `SHA256SUMS.txt`。
3. `docs/closeout/08-archive-and-signoff.md` 存在。
4. 每一行都匹配合法 hashsum 格式。
5. 文件名不能用绝对路径、不能包含 `..` 或反斜杠。
6. 每个文件名只能出现一次。
7. 文件名部分长度必须为 1，扩展名必须是 `.zip`，即只能是顶级压缩包。
8. 每个压缩包名必须出现在 closeout signoff 页面中。
9. `evidence/release` 内除了 `SHA256SUMS.txt` 之外不能有任何其他文件。
10. 测试层保证有效列表返回 `(lists, declared)` 元组，并使 `main()` 在修复错误后从退出码 1 变为 0。

该设计刻意不把发布的 ZIP 包本身纳入仓库，因此 release 门禁做的是「列表一致性、路径安全、名称白名单、signoff 一致性」，而不是对二进制再次算指纹。

**章节来源**
- [evidence/release/v0.1.0/SHA256SUMS.txt:1-2](file://evidence/release/v0.1.0/SHA256SUMS.txt#L1-L2)
- [tools/check_release_evidence.py:1-120](file://tools/check_release_evidence.py#L1-L120)
- [tools/test_check_release_evidence.py:1-122](file://tools/test_check_release_evidence.py#L1-L122)
- [docs/closeout/08-archive-and-signoff.md](file://docs/closeout/08-archive-and-signoff.md)

### SHA-256 校验流程

三类清单校验共享相同思路：禁止 CRLF、解析 ascii 行、拒绝不安全路径、排除重复项，再把磁盘当前字节流与 manifest 或 `SHA256SUMS.txt` 中记录的摘要逐文件比对。区别在于约束面不同：

| 证据类型 | 校验入口 | 关键不变量 |
|---|---|---|
| CI 证据 | `tools/check_ci_evidence.py` | manifest 字段、`run_count`、五个作业、每个 run 的三个摘要、logs.zip 成员与安全标签、`SHA256SUMS.txt` 与 manifest 运行集一致 |
| 合规证据 | `tools/check_compliance.py` | 输入哈希等于当前工作区哈希与 Git blob 哈希；报告包含四项通过；TSV 行列与包数一致 |
| 发布证据 | `tools/check_release_evidence.py` | 列表格式、顶层 `.zip`、唯一性、与 closeout 页面双向一致、`evidence/release` 无旁路文件 |

```mermaid
flowchart TD
    Read["读取清单与 manifest"] --> Normalize["CRLF 转为 LF"]
    Normalize --> Parse["解析每行 hash + name"]
    Parse --> SafePath{"路径安全?"}
    SafePath -->|否| Error["抛出清单校验错误"]
    SafePath -->|是| DupCheck{"是否重复?"}
    DupCheck -->|是| Error
    DupCheck --> Compare["读取文件字节并计算 SHA-256"]
    Compare --> Match{"哈希一致?"}
    Match -->|否| Error
    Match -->|是| Coverage["比对 SHA256SUMS.txt 覆盖集合"]
    Coverage --> Result(["PASS 或 FAIL"])
```

**图示来源**
- [tools/check_ci_evidence.py:1-223](file://tools/check_ci_evidence.py#L1-L223)
- [tools/check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)
- [tools/check_release_evidence.py:1-120](file://tools/check_release_evidence.py#L1-L120)

### 如何在本地复现 CI 证据

推荐按以下顺序操作，便于定位具体失败项：

1. 在工作区根目录恢复待验证的 commit。
2. 确认工作区干净，因为合规校验会尝试读取对应的 Git blob。
3. 安装 Python 并与当前代码库保持版本一致。
4. 运行 CI 中的 Python 检查器：
   - `python -m unittest discover -s tools -p "test_*.py"`
   - `python tools/check_doc.py`
   - `python tools/check_ci_evidence.py`
   - `python tools/check_reference_evidence.py`
   - `python tools/check_release_evidence.py`
5. 若 `licenses` 失败，先用 cargo-deny 复现：
   - `cargo-deny --all-features check licenses bans sources advisories`
   - `cargo-deny --all-features list --format tsv`
6. 若 `golden` 失败，先确认安装了 Icarus Verilog，然后分别运行 `check_golden.py` 与 `check_waveform.py`，再缩小到具体 golden 测试。
7. 对某一 run 做最小复现时，只打开 `evidence/ci/<run_id>-<commit>/manifest.json` 和其对应目录，检查 `sha256`、目录名、`logs.zip` 成员列表与 `summary.json` 内的 `databaseId`、`headSha`、`status`、`conclusion`。

**章节来源**
- [.github/workflows/ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [tools/check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)
- [tools/check_release_evidence.py:1-120](file://tools/check_release_evidence.py#L1-L120)

## 依赖关系分析

```mermaid
graph LR
    Workflow["ci.yml"] --> Fmt["cargo fmt"]
    Workflow --> Clippy["cargo clippy"]
    Workflow --> Build["cargo build"]
    Workflow --> Unit["cargo test"]
    Workflow --> Golden["check_golden.py"]
    Workflow --> Wave["check_waveform.py"]
    Workflow --> Doc["check_doc.py"]
    Workflow --> Deny["cargo-deny"]
    Workflow --> CiEvidence["check_ci_evidence.py"]
    Workflow --> Compliance["check_compliance.py"]
    Workflow --> Release["check_release_evidence.py"]

    Deny --> DenyTOML["deny.toml"]
    Compliance --> Complain["evidence/compliance/manifest.json"]
    Compliance --> Sums["evidence/compliance/SHA256SUMS.txt"]
    CiEvidence --> CiManifest["evidence/ci/manifest.json"]
    CiEvidence --> CiSums["evidence/ci/SHA256SUMS.txt"]
    Release --> ReleaseSums["evidence/release/*/SHA256SUMS.txt"]
    Release --> Signoff["closeout signoff"]
```

**图示来源**
- [.github/workflows/ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [deny.toml:1-34](file://deny.toml#L1-L34)
- [tools/check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)
- [tools/check_ci_evidence.py:1-223](file://tools/check_ci_evidence.py#L1-L223)
- [tools/check_release_evidence.py:1-120](file://tools/check_release_evidence.py#L1-L120)

### 耦合关系与风险点

| 层级 | 耦合关系 | 潜在风险 |
|---|---|---|
| workflow → tool | CI 作业直接调用 `tools/` 下 Python 脚本 | 增加新 job 时必须同步更新 `expected_jobs`、日志命名模式和 SHA256SUMS |
| tool → manifest | 校验脚本硬编码 expected jobs 与字段名 | 字段重命名会同时影响 manifest 和脚本 |
| compliance → git | 校验过程通过 `git show <commit>:<path>` 读取输入 | 本地没有 git 或网络受限可能导致校验失败 |
| reference → baseline | 参考证据对比 future 的运行结果 | 更换基准需人工审查 diff |
| release → signoff | 发布包清单依赖 closeout 页面 | 修改 release 包名时必须同时更新 signoff |

**章节来源**
- [.github/workflows/ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [tools/check_ci_evidence.py:1-223](file://tools/check_ci_evidence.py#L1-L223)
- [tools/check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)
- [tools/check_release_evidence.py:1-120](file://tools/check_release_evidence.py#L1-L120)

## 性能考虑

CI 主流程中的 `test` 和 `fuzz` 都是确定性或短时限任务。fuzz 在 PR 上只跑 60 秒，通过信号机制终止；夜间任务才执行约一小时搜索。性能基准作业位于 nightly 工作流，因为基准结果受硬件波动影响较大，不应阻塞 PR。

对于证据体积，CI 选择保留原始 run 元数据和压缩日志，而不重复存放解包后的日志。`run_count` 下限设为 8，是为了让审查者能够看到最近若干次连续运行趋势，又避免无限增长。

**章节来源**
- [.github/workflows/ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [.github/workflows/nightly-performance.yml:1-66](file://.github/workflows/nightly-performance.yml#L1-L66)
- [tools/check_ci_evidence.py:1-223](file://tools/check_ci_evidence.py#L1-L223)

## 故障排查指南

| 现象 | 可能原因 | 排查方式 |
|---|---|---|
| `licenses` 失败 | 新 crate 使用了黑名单许可或来自未信任 registry | 查看 cargo-deny 诊断输出，确认是否在 `deny.toml` 白名单内 |
| `licenses` 报 `multiple-versions warn` | 同一 crate 有多个版本 | 通过升级或锁定消除重复，或通过 `cargo tree` 定位引入方 |
| `licenses` 报 wildcards | 版本声明用了 `*` | 改用精确版本号并入锁 |
| `licenses` 报 `unknown-registry` | 依赖源未被授权 | 迁移到 crates.io 或显式加入 allow-registry |
| `golden` 失败 | Golden table 与 Icarus 输出不一致 | 先单独运行 `check_golden.py`，再缩小到具体 `.goldentxt` 对应 case |
| `doc-check` 失败 | 缺失某个 closeout 文件或检查 assertion | 根据 fail 消息定位 docs 下的编号文档 |
| CI 证据校验失败 | manifest `run_count` 与实际条目不一致 | 检查是否遗漏更新 `run_count` 或 `SHA256SUMS.txt` |
| CI logs.zip 失败 | 日志成员名不在五作业白名单 | 确认 gh-actions 日志文件名模式与 `LOG_SUMMARY` 正则兼容 |
| 合规证据失败 | `inputs_sha256` 与 Git blob 不一致 | 清理工作区、刷新 lock 文件，或在正确 commit 下重跑 |
| 发布证据失败 | 清单中出现了非 `.zip`、嵌套路径或未在 signoff 声明的包 | 依据 `check_release_evidence.py` 报错的断言名逐项修复 |

**章节来源**
- [tools/check_ci_evidence.py:1-223](file://tools/check_ci_evidence.py#L1-L223)
- [tools/check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)
- [tools/check_release_evidence.py:1-120](file://tools/check_release_evidence.py#L1-L120)

## 结论

Verilite 的证据体系把可重复执行的构建测试与不可变的摘要绑定在一起。CI 负责生产和运行基础检查，nightly 负责更长耗时和易波动的模糊测试与基准采集，Python 校验脚本负责证明“manifest、Git 输入、磁盘产物、sha256sum 清单”之间保持一致。`cargo-deny` 则在依赖层面提供许可证、yank crate、通配符与未知来源的门禁。

这种设计的价值在于：即使未来的变更改变了构建参数或 CI 行为，只要 manifest 和清单没有同步更新，本地校验就会暴露出来。维护者新增检查时，应当优先更新契约而非绕过校验。

## 附录：新增自动化检查接入模板

假设要新增一个名为 `mycheck` 的自动化检查，请按以下顺序完成。

### 第一步：实现检查脚本

1. 在 `tools/` 下新增 `tools/check_mycheck.py`。
2. 复用现有模式：定义 ROOT 与 EVIDENCE 路径、读取 manifest、计算哈希、抛出结构化错误、`main()` 返回 0 或 1、失败时打印 `FAIL: ...`。
3. 如需单元测试，新增 `tools/test_check_mycheck.py`，用临时目录构造 fixture，断言 PASS、INVALID_PATH、EMPTY_LIST、DUPLICATE 等场景。

### 第二步：新增 tool 与 test 成对文件

新增文件应满足 pair 原则：

- `check_mycheck.py`：实际校验逻辑。
- `test_check_mycheck.py`：回归测试。
- 如果该检查产出可归档证据，还需新增 `evidence/mycheck/manifest.json` 与 `evidence/mycheck/SHA256SUMS.txt`。

### 第三步：接入 workflow

在 `.github/workflows/ci.yml` 中新增或扩展现有 job：

1. 若 `mycheck` 是全新 job，新增 `jobs.mycheck`，配置 runner、checkout、toolchain 与 Python 步骤。
2. 若在 `doc-check` 中添加，应在 `python tools/check_doc.py` 之后追加执行 `python tools/check_mycheck.py`。
3. 如果 `mycheck` 属于证据类检查，还需确保 CI 的 Python discovery 步骤能发现新的 `test_check_mycheck.py`。

### 第四步：更新 manifest 预期

这是最容易遗漏的一步：

1. 如果新 job 成为五个必需作业之一，必须修改 `evidence/ci/manifest.json` 的 `expected_jobs`。
2. 若新 job 产生新的日志成员名，需确认 `check_ci_evidence.py` 的正则仍能识别；否则脚本会把真实日志视为意外成员而失败。
3. 若新检查产出证据，需写入 `evidence/mycheck/SHA256SUMS.txt`，并把 manifest 中声明的输出摘要同步登记。
4. 如果 `mycheck` 修改了 `evidence/ci/manifest.json`，下次归档后要相应递增 `run_count`，并保持 `run_count == len(runs)`。
5. 发布类检查若涉及新包，需同步更新 `evidence/release/*/*.txt` 和 `docs/closeout/08-archive-and-signoff.md`，否则会触发 `check_release_evidence.py` 的 undeclared package 或多余文件断言。

### 第五步：本地验证清单

| 步骤 | 命令 | 目的 |
|---|---|---|
| 运行单元测试 | `python -m unittest discover -s tools -p "test_check_mycheck.py"` | 确认 fixture 场景通过 |
| 运行新增检查 | `python tools/check_mycheck.py` | 确认 `main()` 返回 0 |
| 运行全量测试 | `python -m unittest discover -s tools -p "test_*.py"` | 防止破坏既有证据 |
| 验证 CI 证据 | `python tools/check_ci_evidence.py` | 检查 job 集与 run 清单 |
| 验证合规 | `python tools/check_compliance.py` | 检查输入、输出与 inventory |
| 验证发布 | `python tools/check_release_evidence.py` | 检查 release 包清单与 signoff |
| 提交前 lint | `cargo fmt --all --check`、`cargo clippy --workspace --all-targets` | 保持仓库质量门 |

```mermaid
flowchart TD
    Step1["编写 check_mycheck.py"] --> Step2["编写 test_check_mycheck.py"]
    Step2 --> Step3["在 ci.yml 新增或扩展现有 job"]
    Step3 --> Step4["更新 expected_jobs 与日志模式"]
    Step4 --> Step5["添加 manifest 与 SHA256SUMS 预期"]
    Step5 --> Step6["运行 local unittest 与全部 check_* 脚本"]
    Step6 --> Pass{"全部 PASS?"}
    Pass -->|否| Fix["修复断言或清单"]
    Fix --> Step6
    Pass -->|是| Commit(["提交变更"])
```

**图示来源**
- [.github/workflows/ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [tools/check_ci_evidence.py:1-223](file://tools/check_ci_evidence.py#L1-L223)
- [tools/check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)
- [tools/check_release_evidence.py:1-120](file://tools/check_release_evidence.py#L1-L120)

### 快速核对要点

- 新 job 是否写进了 `expected_jobs`。
- 新日志文件名是否被 `LOG_SUMMARY` 正则可识别。
- 新证据文件的 `SHA256SUMS.txt` 是否与 manifest 摘要一致。
- `run_count` 是否等于 `runs` 长度。
- 合规 input 变更是否更新了 Git 可检出的 blob 哈希。
- 发布包变更后 signoff 页面与 `evidence/release` 是否双向一致。

**章节来源**
- [.github/workflows/ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [tools/test_check_release_evidence.py:1-122](file://tools/test_check_release_evidence.py#L1-L122)
- [evidence/ci/manifest.json](file://evidence/ci/manifest.json)
- [evidence/compliance/manifest.json:1-42](file://evidence/compliance/manifest.json#L1-L42)
- [tools/check_release_evidence.py:1-120](file://tools/check_release_evidence.py#L1-L120)