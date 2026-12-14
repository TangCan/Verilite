# CHANGELOG

Verilite 需求文档的修订历史。本文件承载从 `docs/001_requirement.md` 剥离的修订说明、逐 FR 变更台账与决策落地记录，作为 `tools/check_doc.py` 中 **A6（ID 不得静默改义）**、**A6 前置（基线与版本映射可解析）**、**A4c（份数一致性）**、**A9a（无重复定义）**、**A7 反向（本轮新 OQ 双落地）** 与 **验收列只增不减** 六条断言的唯一依据；判定口径见附录 A，取值规则见附录 A「解析口径」。

格式参考 [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)。版本号与需求文档版本号一一对应。

**当前基线**：v0.5.13

**约定**：

- 每个版本条目必须包含：`Decisions`（OQ 编号 + 一句话主题；**断言判定口径以本文件附录 A 为准，`Decisions` 段不重复定义**）、`Changed FR IDs`（本轮 §4 文本变更的 FR ID；**措辞变更也列入**）、`Removed Acceptance Elements`（若缩减验收要素，逐条列原文与去向；无则写 `None`）。
- `Changed FR IDs` 由 `tools/check_doc.py` 从 `git diff <prev_commit> -- docs/001_requirement.md` 自动生成后人工复核；脚本交付前由人工按同一口径维护，**必须先跑 diff 再填表，不得按修订意图填写**。
- **`Changed FR IDs` 段只含纯 ID 列表项**（`- FR-XXX-NN（说明）`）与不含任何 FR ID 的引注；否定性批注（幻影行、更正说明）一律移入 `Fixed`，不得留在集合内——A6 做集合比较，段内出现的任何 ID 都会计入（OQ-95）。
- `OQ` 表在 `docs/001_requirement.md` §10 保留为**当前有效决策记录**；本文件不重复 OQ 定义。
- 破坏性变更（`BREAKING`）指改变了已冻结语义、需要迁移已有项目文件或导出产物不兼容的变更。
- **本文件与 `docs/001_requirement.md` 必须同 commit 提交**；A6 前置校验 `CHANGELOG.md` 存在且 commit 映射可解析（OQ-88）。
- **附录 B 只列已提交的历史版本**；A6 的 `prev_commit` 由 `git log` 回溯解析（第一个「文档版本头 token ≠ 当前版本」的 commit），当前版本取工作树或 `HEAD`，**不依赖表格补填**，因此不存在「待提交」例外（OQ-93）。

---

## [Unreleased]

**001 零改动**：本节只登记 `docs/002_design.md` 与 `docs/003_tasks.md` 的随实现变更**与本批实现代码**（自本版 T2-02 起，本节开始登记代码改动，此前为纯文档登记），不动 `docs/001_requirement.md`，因此**不新增版本条目**，也不进入 A6 的当前版本台账（A6 只读 `[v0.5.13]` 条目）。

### Decisions

- **归档第五十一轮公共 CI 运行并同步全部当前态声明**（`evidence/ci/`、002 v1.55 → **v1.56**、003 v1.45 → **v1.46**、README、closeout 01 / 02 / 03 / 04 / 05 / 06 / 08 与 closeout README）。**不改 001**：推送 `f94b46d`（第五十场归档与当前态声明入库）触发公共 CI Run `49189631562` 五作业全绿，Windows 54 个测试二进制 / 46 个非空套件 / 799 passed / 0 failed / 0 ignored，Ubuntu `golden` 自测 Python **205/205**（`Ran 205 tests` 且 `OK (skipped=4)`，与本机计数一致）、Icarus 七例文本 golden 与 VCD 三源对照通过，`doc-check` **23/23 + A5b**，`licenses` 四项检查通过；`evidence/ci/` manifest 50 → **51** 场、SHA-256 清单 151 → **154** 项、`archived_date` 2026-12-11 → 2026-12-14。结项材料第 9 节的「最终证据归档提交」本轮回填第五十场归档提交 `f94b46d`，第五十一场归档随本轮提交入库、提交号下一轮回填，并保留 `7a3a0aa` 与 `34b1e94` 的说明。
- **归档第五十轮公共 CI 运行并同步全部当前态声明**（`evidence/ci/`、002 v1.54 → **v1.55**、003 v1.44 → **v1.45**、README、closeout 01 / 02 / 03 / 04 / 05 / 06 / 08 与 closeout README）。**不改 001**：推送 `b9cbdba`（把结构性校验扩展到 `.github/workflows/` 下全部工作流）触发公共 CI Run `48748207414` 五作业全绿，Windows 54 个测试二进制 / 46 个非空套件 / 799 passed / 0 failed / 0 ignored，Ubuntu `golden` 自测 Python **205/205**（`Ran 205 tests` 且 `OK (skipped=4)`，与本机计数一致）、Icarus 七例文本 golden 与 VCD 三源对照通过，`doc-check` **23/23 + A5b**，`licenses` 四项检查通过；`evidence/ci/` manifest 49 → **50** 场、SHA-256 清单 148 → **151** 项。结项材料第 9 节的「最终证据归档提交」在本轮入库前仍指向 `7a3a0aa`，现改写为第五十场归档随本轮提交入库、提交号下一轮回填，并保留 `7a3a0aa` 与 `34b1e94` 的说明。
- **把结构性校验扩展到 `.github/workflows/` 下的全部工作流**（`tools/check_ci_evidence.py`、`tools/test_check_ci_evidence.py`）。**不改 001**：探针在隔离副本里对 `nightly-performance.yml` 做了五种破坏（作业键缩进错位、删除 `steps:`、删除 `runs-on:`、整份缺少 `jobs:` 块、缺少 `on:` 触发器），门禁全部仍判 PASS —— 没有任何门禁读取 nightly 工作流，损坏只会在定时运行（20:00 UTC）时才暴露。现把解析器泛化为 `workflow_structure` 并新增 `check_structure` / `check_workflow_files`：每份工作流必须有 `on:` 触发器与 `jobs:` 块，每个作业必须声明 `runs-on:` 与 `steps:`，作业块内缩进 1 格或 3 格一律判 FAIL；`ci.yml` 仍单独要求五作业集合与门禁命令。补 2 项回归，本机 Python 回归 203 → 205（CI 证据模块 23 → 25）；002 / 003 版本不变，仅同步本机计数。
- **把工作流各作业的步骤命令绑定到文档记载的门禁命令**（`tools/check_ci_evidence.py`、`tools/test_check_ci_evidence.py`）。**不改 001**：探针在隔离副本里从 `doc-check` 删掉 `python tools/check_ci_evidence.py`、从 `golden` 删掉 `python tools/check_waveform.py`，并把 `licenses` 的 cargo-deny 从四项降级为只查 licenses，门禁仍判 PASS —— 上一轮只绑定了作业集合，作业内部实际跑什么仍可与文档记载的门禁脱钩。现新增 `EXPECTED_COMMANDS` 与按作业块的片段检查：`ci.yml` 每个作业块必须包含其门禁命令片段（`run:` / `uses:` / `command-arguments:`），整行注释不计入，命令出现在别的作业里同样判 FAIL，`jobs:` 块内先于任何作业键出现内容也判 FAIL。补 2 项回归，本机 Python 回归 201 → 203（CI 证据模块 21 → 23）；002 / 003 版本不变，仅同步本机计数。
- **把归档证据链绑定到产出它的 CI 工作流**（`tools/check_ci_evidence.py`、`tools/test_check_ci_evidence.py`）。**不改 001**：探针把真实 `evidence/ci/` 复制到隔离目录，并把 `.github/workflows/ci.yml` 篡改为六个作业（`golden` 改名 `golden-v2`、新增 `bench`），`check_ci_evidence.py` 仍判 PASS —— manifest 的 `expected_jobs`、归档 `summary.json` 的作业名与日志成员名都只与硬编码的五作业元组比对，从未读取工作流本身，文档里的「五作业全绿」因此可以与产出它的流水线脱钩。现新增 `workflow_jobs` / `check_workflow`：以标准库解析 `ci.yml` 顶层 `jobs:` 块内缩进两格的作业键（缩进一格或非键行判 FAIL，缺文件、非 UTF-8 与无作业同样判 FAIL），并要求与 manifest 的五作业集合完全一致；`nightly-fuzz.yml` 与 `nightly-performance.yml` 不参与判定。补 3 项回归（作业集合偏离、不可解析工作流、无关工作流被忽略），本机 Python 回归 198 → 201（CI 证据模块 18 → 21）；002 / 003 版本不变，仅同步本机计数与「归档 CI 与本机一致」两处措辞。
- **回填结项材料的最终证据归档提交**（closeout 02）。**不改 001**：项目总结第 9 节在第四十九场归档入库前仍指向 `34b1e94`，而第四十九场归档与 148 项清单已随提交 `7a3a0aa` 入库；现回填为 `7a3a0aa`，并保留上一笔归档提交 `34b1e94` 的说明。
- **归档第四十九轮公共 CI 运行并同步全部当前态声明**（`evidence/ci/`、002 v1.53 → **v1.54**、003 v1.43 → **v1.44**、README、closeout 01 / 02 / 03 / 04 / 05 / 06 / 08 与 closeout README）。**不改 001**：推送 `e40e5b7`（行尾属性与结项清单入库）触发公共 CI Run `48722077681` 五作业全绿，Windows 54 个测试二进制 / 46 个非空套件 / 799 passed / 0 failed / 0 ignored，Ubuntu `golden` 自测 Python 198/198、Icarus 7/7 与 VCD 三源对照通过，`doc-check` 23/23 + A5b，`licenses` 四项检查通过；`evidence/ci/` manifest 48 → **49** 场、SHA-256 清单 145 → **148** 项。结项材料第 9 节的「最终证据归档提交」在本轮入库前仍指向 `34b1e94`，已注明第四十九场归档的提交待回填。本轮另把第四十八轮条目中的「最新归档 Run」改为「该轮归档 Run」：该措辞属当前态声明形态，归档推进后即失真并被 `tools/check_doc_evidence.py` 判 FAIL；仅改措辞，历史读数与提交号一律不变。
- **把 LF 口径路径钉进 `.gitattributes` 并补回归**（`.gitattributes`、`tools/test_gitattributes.py`）。**不改 001**：探针把仓库克隆到临时目录后，`docs/blog/**`、`tools/**`、`.github/workflows/**` 与 `.qoder/repowiki/**` 的检出结果被 `core.autocrlf=true` 写成 CRLF（blog 116 行、ci.yml 103 行、wiki 元数据 4034 行），与这些路径保持 LF 的口径矛盾；主文档与 `evidence/**` 不受影响。现为四组路径加 `text eol=lf`（提交归一为 LF、检出也写 LF），并新增 3 条标准库回归，用 `git check-attr` 断言四组路径为 `text: set` / `eol: lf`、`evidence/**` 仍为 `text: unset`、主文档仍为 `text: unspecified`。Python 195 → 198。探针另观察到：克隆到临时目录时本机 DLP 代理会把 `tools/*.py` 与 `evidence/ci/SHA256SUMS.txt` 等文件加密成 `%TSD` 头，而克隆内 `git status` 仍报干净——该现象属本机环境，不在仓库内修复。002 / 003 版本不变：只同步本机 Python 回归计数。
- **入库生成的 Repo Wiki**（`.qoder/repowiki/`）。**不改 001**：知识库生成自 `34b1e94`，`repowiki-metadata.json` 记录 `last_commit_id` = `34b1e94`、97 个目录 / 97 个条目 / 76 条关系，共 165 个文件（152 份 md、12 份 `_module.yaml`、1 份元数据），按目录显式暂存；该批文件不计入上面的 544 读数，也不改动任何门禁口径，002 / 003 版本不变。
- **回填结项材料的最终证据归档提交**（closeout 02）。**不改 001**：项目总结第 9 节仍写「最终证据归档提交仍须回填」，而第四十八场归档与 145 项清单已随提交 `34b1e94` 入库；现回填为 `34b1e94`，并注明该提交同时带入 `docs/architecture.md`、架构示意图与 2026-12-10 进展快照。002 / 003 版本不变：结项材料文字回填不触发文档版本升级。本轮按同一判据复扫：本次提交前索引与 `HEAD` 均为 544 个跟踪文件，`%TSD` 头 0 个；2026-12-10 快照第 3.2 节写的「750 个跟踪文件」与该实测不符，按 append-only 不回写快照，更正登记于此。
- **归档第四十八轮公共 CI 运行并同步全部当前态声明**（`evidence/ci/`、002 v1.52 → **v1.53**、003 v1.42 → **v1.43**、README、closeout 01 / 02 / 03 / 04 / 05 / 06 / 08 与 closeout README）。**不改 001**：推送 `8953ec0`（依赖升级与合规证据重生成）触发公共 CI Run `48222398876` 五作业全绿，按既有格式归档为 `evidence/ci/48222398876-8953ec0/`，manifest `run_count` 47 → 48、SHA-256 清单 142 → 145 项，该轮归档 Run `48222398876` / `8953ec0`（Windows 54 个测试二进制 / 46 个非空套件 / 799 passed / 0 failed / 0 ignored，Ubuntu `golden` Python 195/195）。归档 CI 的 Python 计数首次追平本机 195/195，README、002、003 与 closeout 05 的归档 CI Python 计数声明同步为 195/195，closeout 02 的当前轮次验证日期同步为 2026-12-09。
- **升级被公告与 yank 命中的依赖并重生成合规证据**（`Cargo.lock`、`evidence/compliance/`、closeout 05 / 06 / 08、README）。**不改 001**：推送 `d700761` 触发的公共 CI 运行 `48217853549` 在 `licenses` 作业的 advisories 检查上转红——`serde_json` 1.0.154 命中 RUSTSEC-2026-0649 / 0650 / 0659，`serde` / `serde_core` / `serde_derive` 1.0.229 被 yank，而 `Cargo.lock` 与 `deny.toml` 与已归档绿灯运行 `47083356432` 逐字节相同，属外部回归。按 DEC-12 升至 `serde` 1.0.230 / `serde_json` 1.0.157，本机 cargo-deny 0.22.2 四项检查通过，`evidence/compliance/` 按新源提交重生成（包数仍为 321、许可列仍为 15）；已发布的 v0.1.0 二进制保持原状并登记为 CO-08，暂不发 v0.1.1。
- **为发布校验清单补上轻量门禁，并把两类归档门禁接入公共 CI**（`evidence/release/`）。**不改 001**：探针把发布清单中的包名改写或改成子目录路径后，仓库内既有门禁全部仍判 PASS。现新增 `tools/check_release_evidence.py` 与 13 条回归，核对清单记录格式、顶层包名与 closeout 08 签收页声明一致、路径安全与 LF 行尾，并要求 `evidence/release/` 下除清单外不存放其他文件；程序包不随仓库分发，其摘要只能由外部复核。同时在 `.github/workflows/ci.yml` 的 `doc-check` 作业内新增「校验参考机证据归档」与「校验发布清单归档」两步，作业数仍为五个。Python 182 → 195，其中发布证据 0 → 13。002 / 003 版本不变：只同步本机 Python 回归计数。
- **为参考机验收归档补上完整性门禁**（`evidence/reference/`）。**不改 001**：B1—B5 的 140 个已归档文件此前只能靠人工在目录内执行 `sha256sum -c` 复核；探针把 `summary.json` 的 B1 均值改写为 9.4ms 后，仓库内既有的 CI 证据、合规、文档与文档—归档一致性门禁全部仍判 PASS。现新增 `tools/check_reference_evidence.py` 与 12 条回归，核对每份清单的摘要、清单外无多余文件、路径安全与 LF 行尾，同一篡改现判 FAIL。Python 170 → 182，其中参考机证据 0 → 12。002 / 003 版本不变：只同步本机 Python 回归计数。
- **校正结项材料中失效的证据路径引用**（closeout 08）。**不改 001**：归档签收页第 15 行仍写证据 `../reference/cc273b7/acceptance/`，该路径相对 closeout 目录并不存在，而同文件第 96 行写的是 `../../evidence/reference/cc273b7/acceptance/`。现同步为后者，并把「closeout 中以反引号引用的文档相对路径必须真实存在（支持通配）」并入 `tools/check_doc_evidence.py`，新增 3 条回归（Python 167 → 170，其中文档证据 22 → 25）。002 / 003 版本不变：只同步本机 Python 回归计数。
- **校正结项材料的当前轮次验证日期**（closeout 02）。**不改 001**：项目总结第 4 节仍写「以下为 2026-11-30 当前轮次已验证结果」，而该表已被后续轮次更新为 Rust 799、Python 167、四十七场 / 142 项与 K7 514，其引用的 CI 归档日期为 2026-12-04。现同步为 2026-12-08，并把「closeout 声明的当前轮次验证日期不得早于 manifest `archived_date`」并入 `tools/check_doc_evidence.py`，新增 3 条回归（Python 164 → 167，其中文档证据 19 → 22）。002 / 003 版本不变：只同步本机 Python 回归计数。
- **校正结项材料中落后的 Rust 全仓计数**（closeout 02 / 05）。**不改 001**：项目总结的质量结果表仍写 776 passed，测试报告的本机门禁块仍写 798 passed，与最新归档运行 Windows `test` 日志实测的 54 / 46 / 799 / 0 / 0 矛盾。现全部同步为 799，并把「结项材料声明的测试二进制 / 非空套件 / passed / failed / ignored 必须等于最新归档运行日志的实测汇总」并入 `tools/check_doc_evidence.py`，新增 4 条回归（Python 160 → 164，其中文档证据 15 → 19）。002 / 003 版本不变：只同步本机 Python 回归计数。
- **校正结项材料中落后的设计 / 任务基线声明**（closeout 01 / 04）。**不改 001**：结项申请单的基线表仍写 002 v1.25 / 003 v1.15，验收方案的依据清单仍写 002 v1.21 / 003 v1.11，与同一材料包内 03 交付物清单、05 测试报告与 README 声明的 v1.52 / v1.42 矛盾。现全部同步为 v1.52 / v1.42，并把「文档引用的 001 / 002 / 003 版本号必须等于该文档头部的实际版本」并入 `tools/check_doc_evidence.py`，新增 3 条回归（Python 157 → 160，其中文档证据 12 → 15）。002 / 003 版本不变：只同步本机 Python 回归计数。
- **校正结项材料中与仓库事实矛盾的当前态描述**（closeout README / 03 / 07）。**不改 001**：材料包索引仍写「含第十九轮 CI」「十八轮 Ubuntu CI 已覆盖」「共 12 份」与「源码已推送公共远端；缺少发布 Tag 与正式程序包」，交付物清单仍写 002 v1.21 / 003 v1.15 / 「Ubuntu CI 十九轮已记录」/「共 12 份」，构建手册仍声称当前阶段缺少发布 Tag——与同一索引第 10 行的 v0.1.0 发布归档记录、Tag `v0.1.0` → `de30594`、`evidence/release/v0.1.0/` 以及 47 场归档、16 份进展快照矛盾。现全部同步为四十七场 / 16 份 / v1.52 / v1.42 / 已归档的发布 Tag 与程序包，并把两条规则并入 `tools/check_doc_evidence.py`（`evidence/release/` 已归档时文档不得声称缺少发布 Tag 或正式程序包；引用 `blog/` 的「共 N 份」必须等于实际快照份数），新增 4 条回归（Python 153 → 157，其中文档证据 8 → 12）。002 / 003 版本不变：只同步本机 Python 回归计数。
- **校正文档中落后的当前态 CI 声明**（closeout 01 / 02 / 03 / 04 / 06、002 v1.51 → **v1.52**、003 v1.41 → **v1.42**、README、closeout 05）。**不改 001**：closeout 01 / 02 / 03 / 04 / 06 仍停留在「十九轮 / 十三轮 / 二十四轮」、58 / 40 / 73 项 SHA-256、旧 Run 号 `47019169181` / `47039512272`、当前代码基线 `cc273b7`、K7 509，002 状态行还写「第十二轮 / 776 / 144/144 / 代码基线仍为 `7c0a306` / T4-05 与 M4 保持开放」，与同一条后段的 DEC-09 关闭记录及 `evidence/ci/` 的 47 场 / 142 项归档矛盾；现 closeout 全部同步为四十七场 / 142 项 / `47083356432` / `f581950` / K7 514，002 状态行同步为该 Run、Windows 799 / 0 / 0 与 Python 153/153，README 的设计 / 任务基线与本机 Python 计数同步为 v1.52 / v1.42 / 153/153；并新增 `tools/check_doc_evidence.py` 与 8 条回归（Python 145 → 153），任何文档声明的「最新 Run」落后于归档即判 FAIL。
- **补归档 15 场成功五作业公共 CI 运行**（`evidence/ci/`、README、closeout 05 / 08）。**不改 001**：`evidence/ci/` 此前只覆盖 32 场运行，另有 15 场 `master` 上成功的五作业运行未归档；本轮补齐后 manifest `run_count` 32 → 47、SHA-256 清单 97 → 142 项，补齐后的归档 Run `47083356432` / `f581950`（Windows 799 / 0 / 0）。002 / 003 版本不变：证据与计数同步不触发文档版本升级。
- **向量写入的调度优先级改为双条件**（`verilite-sim/src/scheduler.rs`、002 v1.50 → **v1.51**、003 v1.40 → **v1.41**、README）。**不改 001**：`BucketEvent::priority` 原先只看 `before_anchors`，与 002 §7.2「向量写入（`sequence_id: Some`、`before_anchors: true`）priority 为 0」不一致；现要求两者同时成立，单独 `before_anchors` 回到 1，公开 `Scheduler` API 不再把非向量写入排到锚点之前。新增 1 条调度键回归（无顺序号的 `before_anchors` 写入 priority 1、rank 0），本机 Rust **798 → 799 passed / 0 failed / 0 ignored**，fmt、严格 Clippy、release build 与文档 23/23 + A5b 通过。

- **第三十二轮 Ubuntu CI 证据归档（rebuild 未交付诊断重报轮）**（`evidence/ci/`、README、closeout 05 / 08、002 v1.49 → **v1.50**、003 v1.39 → **v1.40**）。**不改 001**：推送 `278385d`（`rebuild` 换网表后重新发出「求值未交付」诊断 + 回归 + v1.39 文档）触发公共 CI Run `47077110007` 五作业全绿，Windows `test` 54 个测试套件 **798 passed / 0 failed / 0 ignored**（`rebuild_reports_unevaluated_warnings_for_the_new_netlist_again` 首次进入公共 CI）、Ubuntu `golden` 自测 Python **145/145**、`doc-check` **23/23 + A5b**、`licenses` 通过；`evidence/ci/` manifest 31 → **32** 轮、SHA-256 清单 94 → **97** 项，`tools/check_ci_evidence.py` 通过。

- **`rebuild` 换网表后重新发出「求值未交付」诊断**（`verilite-sim/src/simulator.rs`、002 v1.48 → **v1.49**、003 v1.38 → **v1.39**、README）。**不改 001**：`rebuild` 原先只清 `warned_multi`，按 `NodeKind` 去重的 `warned_seeds` 跨网表保留，新网表里同类未交付原语会被旧会话吞掉、不再发 `DiagCode::Other` Warning；现随旧网表清空，新网表仍按类别各报一条（设计 §7.2「未交付原语必须可见」）。新增 1 条回归（旧网表 Submodule 警告取走后 rebuild 到换名新网表仍再得一条），本机 Rust **797 → 798 passed / 0 failed / 0 ignored**，fmt、严格 Clippy、release build 与文档 23/23 + A5b 通过。

- **第三十一轮 Ubuntu CI 证据归档（初始化结构自检次序轮）**（`evidence/ci/`、README、closeout 05 / 08、002 v1.47 → **v1.48**、003 v1.37 → **v1.38**）。**不改 001**：推送 `18b365f`（重复驱动信号按信号 ID 升序 + 回归 + v1.37 文档）触发公共 CI Run `47067606553` 五作业全绿，Windows `test` 54 个测试套件 **797 passed / 0 failed / 0 ignored**（新增的 `duplicate_driver_errors_follow_signal_id_order_not_map_iteration` 首次进入公共 CI），Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**，`licenses` 四项检查通过。`evidence/ci/` manifest 30 → **31** 轮、`SHA256SUMS.txt` 91 → **94** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。

- **初始化结构自检的重复驱动信号按信号 ID 升序**（`verilite-sim/src/simulator.rs`、002 v1.46 → **v1.47**、003 v1.36 → **v1.37**、README）。**不改 001**：`init_check` 原先遍历 `AHashMap` 的 `drivers` 并返回首个发现的重复驱动信号，多个信号同时违规时报哪个取决于哈希迭代顺序；现先收集并排序信号 ID 再检查，`new` 与 `rebuild` 都固定报最小 ID 的 `SimInitError::DuplicateSignal`。新增 1 条回归（8 个信号各自由同一节点重复驱动，固定报 `DuplicateSignal(1)`），本机 Rust **796 → 797 passed / 0 failed / 0 ignored**，fmt、严格 Clippy、release build 与文档 23/23 + A5b 通过。

- **第三十轮 Ubuntu CI 证据归档（初始化诊断次序轮）**（`evidence/ci/`、README、closeout 05 / 08、002 v1.45 → **v1.46**、003 v1.35 → **v1.36**）。**不改 001**：推送 `ff5bbd1`（初始化诊断按节点 ID 升序 + 回归 + v1.35 文档）触发公共 CI Run `47064267805` 五作业全绿，Windows `test` 54 个测试套件 **796 passed / 0 failed / 0 ignored**（新增的 `initialization_warnings_follow_node_id_order_not_map_iteration` 首次进入公共 CI），Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**，`licenses` 四项检查通过。`evidence/ci/` manifest 29 → **30** 轮、`SHA256SUMS.txt` 88 → **91** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。

- **初始化「求值未交付」诊断按节点 ID 升序**（`verilite-sim/src/simulator.rs`、002 v1.44 → **v1.45**、003 v1.34 → **v1.35**、README）。**不改 001**：`bootstrap` 原先遍历 `AHashMap` 收集未交付原语，再按迭代顺序发 `DiagCode::Other` 警告，诊断顺序随哈希种子漂移；现收集 `(节点 ID, 原语类别)` 后按 ID 升序发警告，仍按类别去重。新增 1 条回归（3 个 SignExtend `Resize` 与 3 个 `Submodule` 交错插入，`Resize` 警告必先于 `Submodule`），本机 Rust **795 → 796 passed / 0 failed / 0 ignored**，fmt、严格 Clippy、release build 与文档 23/23 + A5b 通过。

- **第二十九轮 Ubuntu CI 证据归档（复位网络默认边界轮）**（`evidence/ci/`、README、closeout 05 / 08、002 v1.43 → **v1.44**、003 v1.33 → **v1.34**）。**不改 001**：推送 `05109f6`（复位网络默认高有效边界 + 守护回归 + v1.33 文档）触发公共 CI Run `47061407188` 五作业全绿，Windows `test` 54 个测试套件 **795 passed / 0 failed / 0 ignored**（新增的 `a_reset_net_without_a_direct_reset_source_defaults_to_high_active` 首次进入公共 CI），Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**，`licenses` 四项检查通过。`evidence/ci/` manifest 28 → **29** 轮、`SHA256SUMS.txt` 85 → **88** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。

- **复位网络默认高有效边界固化并补守护回归**（`verilite-sim/src/simulator.rs`、002 v1.42 → **v1.43**、003 v1.32 → **v1.33**、README、closeout/06）。**不改 001**：PO 已拍板选 A——无 Reset 源直接驱动的复位网络（组合逻辑或子图边界输入）按高有效处理，不做行为变更（DEC-11）；002 §7.2 写入该边界与使用提示，低有效信号需先经反相器再接入 DFF 复位端。新增 1 条守护回归：低有效源经 `Not` 反相后按高有效置位，子图边界型输入 1 置位、0 释放。本机 Rust **794 → 795 passed / 0 failed / 0 ignored**，fmt、严格 Clippy、release build 与文档 23/23 + A5b 通过。

- **第二十八轮 Ubuntu CI 证据归档（`step_delta` 收敛轮）**（`evidence/ci/`、README、closeout 05 / 08、002 v1.41 → **v1.42**、003 v1.31 → **v1.32**）。**不改 001**：推送 `0637e86`（`step_delta` 文档修正 + 多 delta 收敛回归 + v1.31 文档）触发公共 CI Run `47058868719` 五作业全绿，Windows `test` 54 个测试套件 **794 passed / 0 failed / 0 ignored**（新增的 `step_delta_drains_every_delta_layer_of_the_current_tick` 首次进入公共 CI），Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**，`licenses` 四项检查通过。`evidence/ci/` manifest 27 → **28** 轮、`SHA256SUMS.txt` 82 → **85** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。

- **`step_delta` 文档改为「消费当前 tick 剩余 delta 层」并补多 delta 收敛回归**（`verilite-sim/src/simulator.rs`、002 v1.40 → **v1.41**、003 v1.30 → **v1.31**、README、closeout/05）。**不改 001**：002 §6.3 原写「当前 tick 内推进一个 delta」，与实际实现消费当前 tick 内全部剩余 delta 层（含锚点、不推进 tick）不一致，需求 §4.6.5 也写作「`step_delta` 收敛」；现同步接口语义，并把 `run_cycles` 的计步说明改为「一次 `step_delta`」而非「一个 delta」。新增 1 条三级反相链回归，一次 `step_delta` 跨 delta 1 / 2 / 3 收敛、tick 不变、再次调用为空。本机 Rust **793 → 794 passed / 0 failed / 0 ignored**，fmt、严格 Clippy、release build 与文档 23/23 + A5b 通过。

- **第二十七轮 Ubuntu CI 证据归档（复位初值次序轮）**（`evidence/ci/`、README、closeout 05 / 08、002 v1.39 → **v1.40**、003 v1.29 → **v1.30**）。**不改 001**：推送 `0777325`（复位序列 DFF 初值写入按节点 ID 升序 + 回归 + v1.29 文档）触发公共 CI Run `47054987995` 五作业全绿，Windows `test` 54 个测试套件 **793 passed / 0 failed / 0 ignored**（新增的 `dff_init_targets_follow_node_id_order_not_map_iteration` 首次进入公共 CI），Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**，`licenses` 四项检查通过。`evidence/ci/` manifest 26 → **27** 轮、`SHA256SUMS.txt` 79 → **82** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。

- **复位序列初值写入按节点 ID 升序**（`verilite-sim/src/simulator.rs`、002 v1.38 → **v1.39**、003 v1.28 → **v1.29**、README、closeout/05）。**不改 001**：`write_dff_init` 原先直接遍历 `netlist.nodes`（`AHashMap`）逐个写 DFF 初值，哈希迭代顺序因此可能进入复位序列的事件流，违反设计 §7.2 的确定性排序契约（R-04）；现抽出 `dff_init_targets`，先按 `FlatNodeId` 升序排序，`write_dff_init` 只消费排序结果。新增 1 条回归（乱序插入节点 9 / 5 / 3，输出仍为 3 / 5 / 9），本机 Rust **792 → 793 passed / 0 failed / 0 ignored**，fmt、严格 Clippy、release build 与文档 23/23 + A5b 通过。

- **第二十六轮 Ubuntu CI 证据归档（调度键 rank 表轮）**（`evidence/ci/`、README、closeout 05 / 08、002 v1.37 → **v1.38**、003 v1.27 → **v1.28**）。**不改 001**：推送 `fab474e`（调度键 rank 表补齐 + 取值表回归 + v1.27 文档）触发公共 CI Run `47048697134` 五作业全绿，Windows `test` 54 个测试套件 **792 passed / 0 failed / 0 ignored**（新增的 `scheduler_keys_pin_the_documented_priority_and_rank_table` 首次进入公共 CI），Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**，`licenses` 四项检查通过。`evidence/ci/` manifest 25 → **26** 轮、`SHA256SUMS.txt` 76 → **79** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。

- **调度键 rank 表补齐与守护回归**（`verilite-sim/src/scheduler.rs`、002 v1.36 → **v1.37**、003 v1.26 → **v1.27**、README、closeout/05）。**不改 001**：delta cycle 段原先只列「主时钟上升沿 1、其它时钟沿 2、`SignalChange` 3、其余锚点 0」，漏记复位释放 4，与同节「释放晚于所有时钟沿与组合变化」及 `scheduler.rs::rank()` 的 4 不一致；现把 `ResetRelease` 锚点与释放方向的 Reset 激励写入登记为 4，置位方向与普通激励仍为 0。新增 1 条调度键取值表回归逐项断言 priority 与 rank（含主时钟下降沿按其它沿 2 处理），本机 Rust **791 → 792 passed / 0 failed / 0 ignored**，fmt、严格 Clippy、release build、文档 23/23 + A5b 通过。

- **第二十五轮 Ubuntu CI 证据归档（仅切复位极性轮）**（`evidence/ci/`、README、closeout 05 / 08、002 v1.35 → **v1.36**、003 v1.25 → **v1.26**）。**不改 001**：推送 `95d5480`（仅切复位极性守护 + 复位序列补强 + v1.25 文档）触发公共 CI Run `47044098117`（#37）五作业全绿，Windows `test` 54 个测试套件 **791 passed / 0 failed / 0 ignored**（新增的 `a_polarity_only_switch_keeps_the_async_dff_until_the_reset_sequence` 首次进入公共 CI），Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**，`licenses` 四项检查通过。`evidence/ci/` manifest 24 → **25** 轮、`SHA256SUMS.txt` 73 → **76** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。

- **仅切 Reset 极性不改异步 DFF 状态的守护与复位序列补强**（`verilite-sim/src/simulator.rs`、002 v1.34 → **v1.35**、003 v1.24 → **v1.25**、README、closeout 05 / 06）。**不改 001**：PO 按 DEC-10 选 A——运行时仅改写 `active_low`、电平不变不构成复位事件，异步 DFF 保持原状态，直到下一时钟沿或复位序列按新极性动作。新增 1 条无时钟图回归（高有效电平 0 释放 → 低有效同电平有效：`is_reset_asserted` 立即为真而 `q` 保持 `init`，复位序列后写 `reset_value`）。该回归同时暴露复位序列在电平已处于有效值时置位步为空写、无主时钟图无法把步骤 1 的 `init` 覆盖为 `reset_value`；现置位步在电平未变时刷新源负载，异步 DFF 重新置位（需求 §4.6.6）。本机 Rust **790 → 791 passed / 0 failed / 0 ignored**，Python **145/145**、fmt、严格 Clippy、release build、文档 **23/23 + A5b** 通过。

- **第二十四轮 Ubuntu CI 证据归档（运行时复位极性轮）**（`evidence/ci/`、README、closeout 05 / 06 / 08、002 v1.33 → **v1.34**、003 v1.23 → **v1.24**）。**不改 001**：推送 `3a65609`（运行时 Reset 极性切换修复 + v1.23 文档）触发公共 CI Run `47039512272`（#35）五作业全绿，Windows `test` 54 个测试套件 **790 passed / 0 failed / 0 ignored**（新增的 `a_runtime_high_to_low_switch_releases_the_reset_after_the_edge`、`a_runtime_low_to_high_switch_asserts_before_the_same_tick_edge` 与 `the_reset_sequence_uses_the_runtime_switched_polarity` 首次进入公共 CI），Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**，`licenses` 四项检查通过。`evidence/ci/` manifest 23 → **24** 轮、`SHA256SUMS.txt` 70 → **73** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。

- **运行时 Reset 极性切换后复位判定跟随新极性**（`verilite-sim/src/simulator.rs`、002 v1.32 → **v1.33**、003 v1.22 → **v1.23**、README、closeout/05）。**不改 001**：`is_reset_asserted` 与复位序列原先从 `netlist.stimulus` 读取 `active_low`，运行时 `schedule_stimulus` 改写 Reset 激励后仍按旧极性判定，DFF 会把释放电平当复位有效（或反之）。现 `Simulator` 维护各 Reset 源当前极性，建表时取自激励、运行时由 `apply_stimulus` 更新，`is_reset_asserted` 与 `apply_reset_levels` 统一读该表；新增 3 条回归覆盖高有效→低有效、低有效→高有效与复位序列。本机 Rust **787 → 790 passed / 0 failed / 0 ignored**，Python **145/145**、fmt、严格 Clippy、release build、文档 **23/23 + A5b**、合规与 CI 证据检查通过。

- **第二十三轮 Ubuntu CI 证据归档（复位释放次序轮）**（`evidence/ci/`、README、closeout 05 / 06 / 08、002 v1.31 → **v1.32**、003 v1.21 → **v1.22**）。**不改 001**：推送 `e597323`（复位释放与主时钟沿同 tick 次序加固）触发公共 CI Run `47036619340`（#33）五作业全绿，Windows `test` 54 个测试套件 **787 passed / 0 failed / 0 ignored**（新增的 `a_reset_release_at_an_edge_tick_waits_for_the_following_edge` 与 `reset_assert_precedes_and_release_follows_same_tick_clock_edges` 首次进入公共 CI），Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**，`licenses` 四项检查通过。`evidence/ci/` manifest 22 → **23** 轮、`SHA256SUMS.txt` 67 → **70** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。

- **复位释放与主时钟沿同 tick 的次序加固：释放所在 tick 的沿仍按复位有效处理**（`verilite-sim/src/scheduler.rs` / `simulator.rs`、002 v1.30 → **v1.31**、003 v1.20 → **v1.21**、README、closeout/05）。**不改 001**：`BucketEvent::ResetRelease` 与「Reset 激励写入非有效电平」原先与置位同为 rank 0，排在同 tick 主时钟上升沿之前，释放所在 tick 的沿会立即采样 `d`，异步复位「保持复位值到下一个时钟沿」的语义被同 tick 竞争打破。现释放排到 rank 4（所有时钟沿与组合变化之后），置位仍为 rank 0；低有效（`active_low=true`）与高有效按同一规则判定。新增 scheduler 1 条与 simulator 1 条回归（低有效异步复位 tick 1 置位、tick 3 释放，tick 3 沿仍写 reset_value，tick 5 才采样 `d`）；本机 Rust **785 → 787 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 通过；第二十三轮公共 CI Run `47036619340` / `e597323` 已复跑全绿（见下条归档）。

- **多 primary 时钟计划防御：非法网表不再让第二条 primary 改写周期计数**（`verilite-sim/src/simulator.rs`、002 v1.28 → **v1.29**、003 v1.18 → **v1.19**、README、closeout/05）。**不改 001**：`clock_plans` 先按 primary / 路径排序，但排序后仍保留所有 `primary` 标记；导入或运行时激励若带两个 primary（非法或异常网表），第二条计划会按自己的半周期触发「主时钟上升沿」并改写 `time.cycle`。现排序后只保留第一条 primary，其余计划降为普通时钟：仍按各自周期翻转各自 net，但不提交排队 Input、不推进周期数。新增 1 条回归覆盖双 primary 网表（tick 4 时 `time.cycle` 仍为 1）。本机 Rust **784 → 785 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 通过；第二十二轮公共 CI Run `47032349909` / `7efddc8` 已复跑全绿（见下条归档）。

- **第二十二轮 Ubuntu CI 证据归档（多 primary 防御轮）**（`evidence/ci/`、README、closeout 05 / 06 / 08、002 v1.29 → **v1.30**、003 v1.19 → **v1.20**）。**不改 001**：推送 `7efddc8`（多 primary 时钟计划防御 + v1.19 文档）触发公共 CI Run `47032349909`（#31）五作业全绿，Windows `test` 54 个测试套件 **785 passed / 0 failed / 0 ignored**（新增的 `a_second_primary_clock_is_scheduled_as_an_ordinary_clock` 首次进入公共 CI），Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**，`licenses` 四项检查通过。`evidence/ci/` manifest 21 → **22** 轮、`SHA256SUMS.txt` 64 → **67** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。

- **第二十一轮 Ubuntu CI 证据归档（运行时时钟重启修复轮）**（`evidence/ci/`、README、closeout 05 / 06 / 08、002 v1.27 → **v1.28**、003 v1.17 → **v1.18**）。**不改 001**：推送 `3b1076b`（运行时重启高电平时钟修复 + 第二十轮证据归档）触发公共 CI Run `47025127206`（#29）五作业全绿，Windows `test` 54 个测试套件 **784 passed / 0 failed / 0 ignored**（新增的 `restarting_a_running_high_clock_drives_it_low_before_the_next_rising_edge` 首次进入公共 CI），Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**，`licenses` 四项检查通过。`evidence/ci/` manifest 20 → **21** 轮、`SHA256SUMS.txt` 61 → **64** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。

- **运行时重启高电平时钟的相位修正与第二十轮 CI 归档**（`verilite-sim/src/simulator.rs`、002 v1.26 → **v1.27**、003 v1.16 → **v1.17**、README、`evidence/ci/`）。**不改 001**：`update_clock_stimulus` 在 `running` 重新置真时只把内部驱动值写成 0，net 的生效值与波形仍保留旧高电平，导致「新计划从当前 tick 以低电平起相位」与实际波形不一致，下一上升沿还可能被吞。现统一经 `drive_source` 立即把时钟 net 拉回低电平（停止仍立即回 Z），与 `rebuild` 的低电平播种同口径；新增 1 条回归覆盖「高电平期间改周期并重启」。本机 Rust **783 → 784 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 通过。第二十轮公共 CI Run `47023096651`（#28，`dae935e`）五作业全绿：Windows **783 passed / 0 failed / 0 ignored**、Ubuntu `golden` Python **145/145**、`doc-check` **23/23 + A5b**、`licenses` 通过；`evidence/ci/` manifest 19 → **20** 轮、`SHA256SUMS.txt` 58 → **61** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。

- **多时钟同 tick 沿次序加固：主时钟上升沿不再依赖入桶先后**（`verilite-sim/src/scheduler.rs` / `simulator.rs`、002 v1.25 → v1.26、003 v1.15 → v1.16、README）。**不改 001**：D-09 的调度键原本只在 `(delta, priority)` 后接插入序号，`priority` 对全部 `ClockEdge` 取同值；`materialize_edges` 按 `Simulator::clocks` 的 Vec 顺序入桶，`new` 时该表已排序，但运行时追加或提升 primary 计划后不再有序，primary 上升沿可能晚于同 tick 的非 primary 沿，排队 Input 的提交次序随之错误。现 `BucketEvent::ClockEdge` 携带 `primary`，调度键加入 `rank`：主时钟上升沿 **1**、其它沿 **2**、`SignalChange` **3**，其余锚点 0；主时钟沿因此在同 tick 先执行，组合变化仍排在锚点之后。**判据**：scheduler 的「同 tick 按入桶顺序」测试改写为「主时钟优先」，simulator 新增 1 条回归——先把两条非主时钟 tick 2 的沿具象化，再运行时把 `clk_b` 提升为 primary，断言 tick 2 的事件顺序为 `[(2, clk_b), (2, clk_a)]`；本机 Rust **782 → 783 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 通过。公共 CI 第 20 轮待复跑确认。

- **第十九轮 Ubuntu CI 证据归档（D-09 落码与合规刷新轮）**（`evidence/ci/`、README、closeout 01—08、002 v1.24 → v1.25、003 v1.14 → v1.15）。**不改 001**：D-09 落码与合规证据刷新推送 `9e837dd` 后公共 CI Run `47019169181`（#26）五作业全绿，Windows `test` 54 个测试套件 **782 passed / 0 failed / 0 ignored**（D-09 新增 5 条回归首次进入公共 CI），Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**，`licenses` 四项检查与 `tools/check_compliance.py` 通过。本轮前两次运行失败已修复：Run `47018248515`（#24）`licenses` 因 `pin-project-lite 0.2.17` 被 yank 失败（同轮 Windows `test` 已为 **782 passed**），`b7a206d` 以 `cargo update -p pin-project-lite` 升至 0.2.19；Run `47018727792`（#25）`golden` / `licenses` 因 `Cargo.lock` 哈希与合规 manifest 失配失败，`9e837dd` 以 cargo-deny 0.22.2 重生成报告、许可 TSV、manifest 与校验清单后通过。`evidence/ci/` manifest 18 → **19** 轮、`SHA256SUMS.txt` 55 → **58** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。

- **D-09 关闭：非 primary Clock 全部排产并定义多时钟相位对齐**（`verilite-sim/src/scheduler.rs` / `simulator.rs` / `eval.rs`、002 v1.23 → **v1.24**、003 v1.13 → **v1.14**、README）。**不改 001**：需求 §4.6.7 只给 `period_cycles` 的单位与「任意整数对齐」，设计侧 D-09 一直未定义非 primary Clock 的沿排产。现取「所有运行中 Clock 从 tick 0（rebuild 从当前 tick）同相上升，半周期 = `period_cycles` tick」：`Scheduler` 删除单槽位 `next_clock_edge`，改由 `Simulator::clocks` 的计划表逐条把沿具象化进桶，`BucketEvent::ClockEdge` 携带计划下标与代际；同一 tick 按「主时钟在前、其余按实例路径字典序」定序，主时钟上升沿仍先提交排队 Input 并收敛组合逻辑，其余沿只驱动各自 net、不改 `time.cycle`；运行时激励按实例路径原位更新计划并递增代际，已具象化的旧沿作废（不驱动 net、不改相位）。**判据**：`verilite-sim` 新增 **5** 条回归（独立非 primary 排产、双时钟对齐与周期、主时钟提交后非 primary 采样 DFF、停止时钟清沿、rebuild 与运行时更新的重排 / 代际作废），原「非 primary 不排产」回归改写为「排产但不计周期数」；本机 Rust **777 → 782 passed / 0 failed / 0 ignored**，本机 Python **145/145**、`doc-check` **23/23 + A5b**、fmt / 严格 Clippy / release build 通过。历史结项材料（closeout 06 / 08 的 DEC-08 接受行）保持逐字不变。

- **v0.1.0 发布归档与正式结项（BG-04 关闭）**（`RELEASE-NOTES.md`、`docs/closeout/01—08`、README、002 v1.20 → v1.21、003 v1.10 → v1.11）。**不改 001**：PO 于 2026-12-01 授权执行 BG-04。发布版本 v0.1.0，annotated Tag `v0.1.0` 指向发布提交（SHA 以 `git rev-parse v0.1.0` 解析，发布包校验清单随后续记录提交落账）；程序包 `Verilite-0.1.0-windows-x86_64.zip`（EXE `086d12a6…`，22,965,760 字节，含 `RELEASE-NOTES.md`、文档、许可证与 CI / 合规 / 验收证据）与源码包 `Verilite-0.1.0-src.zip`（`git archive` 自 Tag）已生成，外层 SHA-256 清单归档为 `evidence/release/v0.1.0/SHA256SUMS.txt`；closeout/08 的归档前置条件、发布记录、验收结论与介质归档已回填，签字按 DEC-09 不填写，培训与维保登记为不适用（未约定）；GitHub Release 页未创建（PO 未授权）。BG-04 关闭，项目正式结项，剩余登记项仅为已接受的 CO-01—CO-07 限制。
- **第十八轮 Ubuntu CI 证据归档（`73ed8a4` 推送轮）**（`evidence/ci/`、README、closeout 01—08、002 v1.22 → v1.23、003 v1.12 → v1.13）。**不改 001**：推送 `73ed8a4` 后公共 CI Run `46798762513`（#22）五作业全绿，Windows `test` 54 个测试套件 **777 passed / 0 failed / 0 ignored**，Ubuntu `golden` 自测 Python **145/145**，`doc-check` **23/23 + A5b**（本轮仅证据与文档更新，代码基线仍为 `cc273b7`、发布 EXE 仍为 `086d12a6…`）；`evidence/ci/` manifest 17 → **18** 轮、`SHA256SUMS.txt` 52 → **55** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。
- **第十七轮 Ubuntu CI 证据归档（`5a27f5f` 发布推送）**（`evidence/ci/`、README、closeout 01—08、002 v1.21 → v1.22、003 v1.11 → v1.12）。**不改 001**：推送 `5a27f5f` 后公共 CI Run `46795665466` 五作业全绿，Windows `test` 54 个测试套件 **777 passed / 0 failed / 0 ignored**，Ubuntu `golden` 自测 Python **145/145**，`doc-check` **23/23 + A5b**（本轮仅文档与证据更新，代码基线仍为 `cc273b7`、发布 EXE 仍为 `086d12a6…`）；`evidence/ci/` manifest 16 → **17** 轮、`SHA256SUMS.txt` 49 → **52** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项，无阻塞项。
- **第十六轮 Ubuntu CI 证据归档（`067537b` 文档轮）**（`evidence/ci/`、README、closeout 01—08）。**不改 001**：推送 `067537b` 后公共 CI Run `46589210237` 五作业全绿，Windows `test` 54 个测试套件 **777 passed / 0 failed / 0 ignored**，Ubuntu `golden` 自测 Python **145/145**，`doc-check` **23/23 + A5b**（本轮只改文档与结项材料，代码基线仍为 `cc273b7`、发布 EXE 仍为 `086d12a6…`）；`evidence/ci/` manifest 15 → **16** 轮、`SHA256SUMS.txt` 46 → **49** 项，`tools/check_ci_evidence.py` 通过。T4-05 / M4 保持关闭，剩余阻塞为 BG-04 发布归档。
- **第十五轮 Ubuntu CI 证据归档（DEC-09 后首轮，CI Python 追平 145/145）**（`evidence/ci/`、002 v1.19 → v1.20、003 v1.09 → v1.10、README、closeout 01—08）。**不改 001**：推送 `7ff2742` 后公共 CI Run `46573743762` 五作业全绿，Windows `test` 54 个测试套件 **777 passed / 0 failed / 0 ignored**（本轮只改文档与结项材料，代码基线仍为 `cc273b7`、发布 EXE 仍为 `086d12a6…`），Ubuntu `golden` 自测 Python **145/145**（含 DEC-09 新增的 `human_signoff_required` / `acceptance_basis` 工装回归）并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**；`evidence/ci/` manifest 14 → **15** 轮、`SHA256SUMS.txt` 43 → **46** 项，`tools/check_ci_evidence.py` 通过。T4-05 / M4 保持关闭，剩余阻塞仅 BG-04 发布归档，正式 Tag 与分发仍需 PO 单独授权。
- **DEC-09：验收判据由人工签收改为参考机自动化工装测量，T4-05 / M4 关闭**（`tools/run_reference_acceptance.ps1`、`tools/test_reference_acceptance.py`、`evidence/reference/cc273b7/acceptance/`、002 v1.18 → v1.19、003 v1.08 → v1.09、README、closeout 01—08）。**不改 001**：PO 于 2026-12-01 决定取消上机会话与人工签字，B1—B5 达标判定改为在 DEC-06 参考机上自动测量并归档证据，取代 DEC-04，并作为 001 v0.5.13 OQ-97「阶段 4 人工验收」字面口径的已登记验收方法偏差留痕。首次全量采集与 criterion 构建并发，B1 峰值 20.131ms 判 `proxy_within_budget=false`；静默复跑 `runtime_bench b1` 三次得 4.896 / 10.160 / 5.382ms，确认是负载污染而非性能回归（首轮失败 JSON 与三份复跑 JSON 随证据归档于 `diagnostics/`），整套重采五项全部达标：B1 mean / peak 1.409 / 4.994ms、B2 中位数 822.260ms、B3 核心 8.020ms / GUI 首帧 105.840ms、B4 入口代理 379.961ms、B5 RSS 302.13MiB，掉帧 0，70 个文件与 69 项 SHA-256 归档于 `evidence/reference/cc273b7/acceptance/`。`summary.json` 新增 `human_signoff_required=false` 与 `acceptance_basis` 两个判据字段并补 1 条工装回归，Python 144 → 145；`physical_window_measured` 与 `human_signoff_complete` 保持 `false`，不把自动代理冒充人工观测。无法自动测量的两项转为已接受限制：CO-06 B1 的 GPU 真实呈现帧时延、CO-07 B4 的物理 Explorer 双击手势。EXE 与验收候选包未变更（仍为 `086d12a6…`）。同轮归档第十四轮公共 CI `46564275274` / `6962f4c`：五作业全绿，Windows 777 / Ubuntu Python 144 / `doc-check` 23/23，`evidence/ci/` manifest 13 → 14 轮、`SHA256SUMS.txt` 40 → 43 项，`tools/check_ci_evidence.py` 通过。T4-05 / M4 关闭，剩余阻塞仅 BG-04 发布归档，正式 Tag 与分发仍需 PO 单独授权。
- **第十三轮 Ubuntu CI 证据归档、`cc273b7` 验收候选包重生与 B4 自动补测复跑**（`evidence/ci/`、`evidence/reference/cc273b7/b4-windows/`、002 v1.17 → v1.18、003 v1.07 → v1.08、README、closeout 01—08）。**不改 001**：推送 `cc273b7` 后公共 CI Run `46560336526` 五作业全绿，Windows `test` 54 个测试套件 **777 passed / 0 failed / 0 ignored**（与本机一致），Ubuntu `golden` Python **144/144** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` 23/23；归档十三轮运行元数据、日志包、统一摘要与 **40** 项 SHA-256。验收候选包重生为 `Verilite-0.1.0-windows-x86_64-cc273b7-acceptance-candidate.zip`（EXE 22,965,760 字节、SHA-256 `086d12a6…`，含 `F9` 帧计复位），`7c0a306` 包无 `F9`、降级为历史参考且不得用于新 B1 读数法。B4 自动窗口可见性按新二进制补测 5 次 **598.029 / 230.976 / 255.034 / 227.342 / 238.712ms**（最坏 598.029ms、均值 310.019ms），限制标记仍为 `physical_acceptance_evidence_complete=false`、`recording_included=false`、`human_signoff_complete=false`。B1 真实呈现、B4 人工双击/录屏与 B1—B5 人工签收仍开放，T4-05 / M4 不关闭。
- **B1 物理读数口径修正：生产帧计新增 `F9` 复位，取代 60fps 录屏相邻帧差**（`verilite-app/src/app.rs`、002 v1.16 → v1.17、003 v1.06 → v1.07、closeout/04）。**不改 001**：60fps 录屏的相邻帧差受 **16.67ms** 采样下限约束，无法判定需求 ≤16ms 阈值，且本机 180Hz 显示会把 5.56ms 的真实呈现混叠为 16.67ms，原 6.3 / 6.7 步骤不可判定。PO 于 2026-12-01 选定「加复位帧计」：`FrameMeter` 增加 `reset()`，应用接受 `F9` 在每相位开始时把 EMA / mean / peak / 掉帧清零，顶栏读数附 hover 提示；物理 B1 改为每相位复位后读 `peak` / `掉帧`，`peak` ≤16ms 同时覆盖 mean，与 002 §11.5 的自动基准使用同一生产仪器。新增 **1** 条复位回归（全部计数器归零），本机 Rust **777/777**；closeout/04 的 6.3 与 6.7 已改为复位读数法，60fps 帧差判据退役，三段录屏改为佐证而非判据。B1 真实呈现、B4 人工双击/录屏与 B1—B5 人工签收仍开放，T4-05 / M4 不关闭。
- **第十二轮 Ubuntu CI 证据归档并补物理验收执行卡**（`evidence/ci/`、README、closeout 01—08）。**不改 001**：推送 `e167cea` 与 `218a268` 后，公共 CI Run `46432356795` / `218a268` 五作业全绿，Windows `test` 维持 54 个测试套件 **776 passed / 0 failed / 0 ignored**（代码基线仍为 `7c0a306`），Ubuntu `golden` 自测 Python **144/144**（含 DEC-08 登记的文档回归）并完成七例 Icarus 文本 golden 与 VCD 三源对照；归档十二轮运行元数据、日志包、统一摘要与 **37** 项 SHA-256。closeout 验收方案新增物理验收执行卡六步（准备、AC-12、B4、B1、B2/B3/B5、收口），明确本机无 `ffprobe` 时的 ffmpeg 便携版来源/哈希记录或逐帧人工回放路径，仍不得以代理数据替代物理测量。T4-05 / M4 不关闭，归档提交留在本地未推送。
- **第十一轮 Ubuntu CI 证据归档并重生 `7c0a306` 验收候选包**（`evidence/ci/`、README、closeout 01—08）。**不改 001**：字体修复与 B4 补测提交 `7c0a306` 的公共 CI Run `46427063249` 五作业全绿，Windows `test` 为 54 个测试套件 **776 passed / 0 failed / 0 ignored**，Ubuntu `golden` 自测 Python **143/143** 并完成七例 Icarus 文本 golden 与 VCD 三源对照。归档包含十一轮运行元数据、日志包、统一摘要与 **34** 项 SHA-256；验收候选包 `Verilite-0.1.0-windows-x86_64-7c0a306-acceptance-candidate.zip` 已绑定 `7c0a306` 与内嵌字体 EXE 重新生成。PO 另按 DEC-08 书面接受 D-09、D-12、TX-04 OQ ③ 与 001 侧伴随缺口 1—5 为 v0.1.0 已登记限制（见 06 / 08）。
- **GUI 中文界面恢复可读：内嵌 Noto Sans SC，不再显示方框**（`verilite-app/src/fonts.rs`、`verilite-app/assets/fonts/`、`verilite-app/src/main.rs`、002 v1.13 → v1.14、003 v1.03 → v1.04、README、closeout 01—08）。**不改 001**：egui 默认字体不含 CJK 字形，运行窗口中「保存工程 / 打开工程 / 导入 Verilog / 导出 Verilog」等中文全部渲染为方框。现以内嵌 SIL Open Font License 1.1 的 Noto Sans SC Regular（10,540,644 字节，SHA-256 `450625c8…`）注册为 Proportional 与 Monospace 回退字体，许可证原文随仓库在 `verilite-app/assets/fonts/OFL.txt`；新增 **1** 条字形覆盖回归，本机 Rust **775 → 776/776**，fmt、严格 Clippy 与 build 通过。发布 EXE 由 12,407,296 增至 22,958,080 字节，新 SHA-256 `9e1cde06fa23dfd902a7a7b077619b9a0bc4d2c599c55a0baeee19d565d2cbb2`（旧 `6d158f96…` 作废）；物理窗口抓图确认全部中文标签正常。字形回归只证明字体可覆盖 UI 文案，不替代 AC-12 的物理 DPI / 字体人工签收；该轮已提交为 `466c399`，未推送。B4 窗口可见性补测已按新二进制于 2026-11-30 重测（5 次最坏 **388.947ms**，证据 `evidence/reference/466c399/b4-windows/`），验收候选包其后已按 `7c0a306` 重生；B1 真实呈现、B4 人工双击/录屏与 B1—B5 人工签收仍开放，T4-05 / M4 不关闭。

- **B4 增加 Windows ShellExecute 到主窗口可见的自动补测，但不替代人工双击、录屏或签收**（`tools/measure_windows_startup.py`、`tools/test_measure_windows_startup.py`、README、closeout 01—05 / 08）。**不改 001**：现有 B4 代理只测量入口到首帧 UI，不能证明窗口已实际可见。新增采集器通过 Win32 进程枚举、`IsWindowVisible`、窗口标题与正面积检查，记录 ShellExecute 启动到首次可见主窗口的 5 次耗时、PID、HWND、窗口矩形、前台状态、清理状态、二进制 SHA-256、代码提交与采集器 SHA-256，并生成 JSON、CSV 和 SHA-256 清单。新增 **12** 项回归覆盖有效样本、至少 5 次、负值、非有限值、阈值矛盾、零面积、错误标题、CSV 全样本与校验清单，Python **131 → 143**。2026-11-30 在当前参考机对绑定 `7f9a0a3` 代码基线的 release EXE 实测 5 次为 **308.090 / 255.592 / 277.563 / 246.809 / 269.295ms**，最坏 **308.090ms**，全部低于 2000ms；证据归档至 `evidence/reference/7f9a0a3/b4-windows/`。证据明确记录 `physical_acceptance_evidence_complete=false`、`recording_included=false`、`human_signoff_complete=false`，B1 真实呈现、B4 人工双击/录屏与 B1—B5 人工签收仍开放，T4-05 / M4 不关闭；该轮已提交为 `2ace436`，未推送。

- **第十轮 Ubuntu CI 原始证据已归档并绑定 B4 语义加固基线**（`evidence/ci/`、README、closeout 01—08）。**不改 001**：B4 修复已提交并推送为 `5ac3f81752c4e459a8db0dd889dc8c5b17eafc4d`，Run `46403992353` 的 Windows `test` 与 Ubuntu `golden` / `fuzz` / `doc-check` / `licenses` 五作业全绿，Windows Rust **775/775**，Ubuntu Python **131/131**。本轮将该轮 `run.json`、五份完整原始作业日志压缩包与统一摘要追加到 `evidence/ci/`，manifest 更新为十轮，根清单覆盖 31 项 SHA-256；`tools/check_ci_evidence.py` 通过。DEC-06 参考机已在干净 `5ac3f81` 工作树完成 B1—B5 正式代理采集，五项均达标，原始证据与 65 项 SHA-256 归档至 `evidence/reference/5ac3f81/`；同时生成绑定该代码基线的 Windows 内部验收候选包。B1 / B4 物理窗口测量、B1—B5 人工签收与发布归档仍开放，T4-05 / M4 不关闭；该证据归档轮已提交为 `7f9a0a3`，未推送。

- **B4 代理证据必须拒绝负耗时与阈值结论矛盾**（`tools/run_reference_acceptance.ps1`、`tools/test_reference_acceptance.py`、README、closeout 02 / 04 / 05）。**不改 001**：隔离真实函数探针确认，`{"main_to_first_ui_ms":2001.0,"proxy_within_budget":true}` 与 `{"main_to_first_ui_ms":-1.0,"proxy_within_budget":true}` 均以退出码 0 被接受，旧采集器会把矛盾数据写入 `summary.json` 并生成 SHA-256 清单。现要求耗时有限且非负，`proxy_within_budget` 必须与 `main_to_first_ui_ms <= 2000` 一致，汇总只记录校验后的数值和派生结论。新增 **1** 项回归覆盖负值、两种阈值矛盾及 `0` / `1999.999` / `2000` / `2000.001` 两侧边界，Python **130 → 131**，其中 reference **9 → 10**。B4 修复已提交并推送为 `5ac3f81`，Run `46403992353` 五作业全绿并作为第十轮归档；B1—B5 物理测量、人工签收与发布归档仍开放，T4-05 / M4 不关闭。

- **PO 已书面确认选项 A 的权利归属与双许可证授权**（README、closeout 01—08、`tools/test_check_doc.py`）。**不改 001**：PO 于 2026-11-30 确认权利主体为 `Verilite contributors`，已取得全部必要授权，不存在未处理的雇主、公司或第三方权利主张，并同意按 `MIT OR Apache-2.0` 分发及使用 `LICENSE-MIT` 现有版权行。现登记为 DEC-07，关闭 BG-05 并将 AC-13 更新为已完成；合规报告生成时的历史“许可证原文缺失”记录保留，不篡改旧证据。新增 **1** 项回归核对 PO 确认、MIT 版权行、BG-05 关闭与 AC-13 完成状态，Python **129 → 130**，其中 doc **18 → 19**。B1—B5 物理测量、人工签收与发布归档仍开放，T4-05 / M4 不关闭；本轮未提交、未推送。

- **PO 已批准当前开发机作为正式参考机，作为 001 NFR-03 的书面规格偏差**（`tools/run_reference_acceptance.ps1`、`tools/test_reference_acceptance.py`、`tools/test_check_doc.py`、README、closeout 01—08）。**不改 001**：PO 于 2026-11-30 明确批准使用当前 Ryzen 7 9700X / 约 31.1GiB / 2560×1440 机器执行正式 B1—B5 验收。采集器新增 `-PoApprovedReferenceDeviation`，同时记录 `matches_nfr_03=false`、`po_approved_reference_deviation=true`、`is_reference_machine=true` 与批准依据，不伪造 i5-12400 / 16GB / 1920×1080 匹配；物理窗口与人工签收标记仍为 false。新增 **2** 项回归覆盖批准偏差证据与结项状态，Python **127 → 129**，其中 doc **17 → 18**、reference **8 → 9**。BG-02 / BG-03、T4-05 / M4 保持开放；权利归属仍待 PO 确认；本轮未提交、未推送。

- **许可证策略已由 PO 确定为 `MIT OR Apache-2.0`，仓库必须同时交付两份原文**（`LICENSE-MIT`、`LICENSE-APACHE`、README、closeout 01—08、`tools/test_check_doc.py`）。**不改 001**：Cargo 已声明双许可证，但探针确认仓库没有许可证原文，结项材料仍把“许可证原文”列为缺失。现补齐 MIT 与 Apache-2.0 标准文本，统一将当前缺口收紧为“版权主体与权利归属确认待补”；合规报告生成时的历史限制保留，不篡改旧证据。新增 **1** 项回归核对 Cargo 声明、两份原文与 README 入口，Python **126 → 127**，其中 doc **16 → 17**。D-18 报告交付物已具备；BG-05 / AC-13 因版权主体与权利归属确认仍为部分完成，T4-05 / M4 不关闭；本轮未提交、未推送。

- **最终 CI 复跑必须同时满足历史证据可读取与平台专属探针可执行**（`.github/workflows/ci.yml`、`tools/test_reference_acceptance.py`、closeout 02 / 03 / 04 / 05）。**不改 001**：Run `46369109365`（`e49fd30`）仅 `golden` 失败，其余四作业通过；浅克隆使合规校验无法读取源提交 `22ec1d6` 的 `Cargo.toml`，Ubuntu 的 `pwsh` 又把 Windows `.cmd` 探针交给 `xdg-open`。现为 `golden` 增加 `fetch-depth: 0`，并仅在有 PowerShell 且 `os.name == "nt"` 时运行四项原生 `.cmd` 回归；跨平台 PowerShell 与 JSON 测试继续运行。本机 Python **126/126**、Rust **775/775**、fmt / Clippy / build、合规、CI 证据与文档 **23/23 + A5b** 均通过；修复提交 `ac2b330` 的 Run `46371212059` 已取得五作业全绿，并作为第九轮追加归档。当前结项材料已同步九轮 / 28 项校验和基线，并生成绑定 `ac2b330` 的 v0.1.0 Windows 内部验收候选包；参考机测量、人工签收、许可证与正式发布仍开放，T4-05 / M4 不关闭。

- **CI 失败内容校验必须同时覆盖日志命令与工作流命令**（`tools/check_ci_evidence.py`、`tools/test_check_ci_evidence.py`、closeout 02 / 03 / 04 / 05）。**不改 001**：在真实八轮归档副本加入合法 `::error file=src/lib.rs,line=42::compilation failed`，并刷新 manifest 与 SHA-256 后，仅识别 `##[error]` 的校验器仍返回 PASS。现对全部归档成员同时拒绝 `##[error]` 与 `::error` 失败标记（允许前导空白、大小写不敏感），`##[warning]` / `::warning` 继续允许。新增 **1** 项回归覆盖两种 `::error` 写法，Python 回归 **125 → 126**，其中 ci-evidence **17 → 18**。修复后探针点名失败成员，真实八轮归档继续通过；本轮未推送。

- **CI 归档哈希一致不等于日志支持成功结论，校验器必须读取日志正文**（`tools/check_ci_evidence.py`、`tools/test_check_ci_evidence.py`、closeout 02 / 03 / 04 / 05）。**不改 001**：在真实八轮归档副本的 `logs.zip` 中加入 `##[error]` 与 `test result: FAILED`，并刷新 manifest 与 SHA-256 后，旧校验器仍返回 PASS。现读取全部归档成员，拒绝行首（允许前导空白、大小写不敏感）的 GitHub Actions `##[error]` 失败注释并点名成员，同时要求五份顶层作业汇总日志非空；`##[warning]` 继续允许。新增 **3** 项回归覆盖失败注释、空白汇总与警告放行，Python 回归 **122 → 125**，其中 ci-evidence **14 → 17**。修复后注入探针明确 FAIL，真实八轮归档继续通过；本轮未推送。

- **B4 测量文件存在但仍须包含完整、类型正确的测量字段**（`tools/run_reference_acceptance.ps1`、`tools/test_reference_acceptance.py`、closeout 04 / 05）。**不改 001**：真实采集器隔离探针确认，`b4-proxy.json` 内容为 `{}` 时仍返回 0 并生成汇总，`b4_proxy_ms` 与 `b4_proxy_within_budget` 均为 `null`。现要求数值型 `main_to_first_ui_ms` 与布尔型 `proxy_within_budget`，缺字段或类型不符即输出点名 `FAIL:`、返回 1 且不生成 `summary.json`。新增 **1** 项回归覆盖空对象、字符串耗时、缺失阈值结论；Python 回归 **121 → 122**。真实探针复现修复前成功、修复后失败，完整测量仍正常完成；参考机物理测量与人工签收仍待执行，T4-05 / M4 不关闭；本轮未推送。

- **参考机采集器不能把 B4 进程成功退出等同于已取得测量结果**（`tools/run_reference_acceptance.ps1`、`tools/test_reference_acceptance.py`、closeout 04 / 05）。**不改 001**：隔离假工具链运行真实采集器确认，B4 假进程以 0 退出但未写 `b4-proxy.json` 时，旧采集器仍返回 0 并生成 `b4_proxy_ms=null` 的汇总。现请求 B4 时强制要求测量文件存在，缺失则输出点名 `FAIL:`、返回 1 且不生成 `summary.json`；显式 `-SkipB4Proxy` 仍允许 B4 字段为空。新增 **1** 项回归覆盖缺失失败、显式跳过与有效 JSON 三条路径，Python 回归 **120 → 121**。真实采集探针复现修复前成功、修复后失败，有效 B4 输出仍正常完成；参考机物理测量与人工签收仍待执行，T4-05 / M4 不关闭；本轮未推送。

- **参考机采集器的命令清单必须与实际执行一致，跳过开关不能仍记录为已执行**（`tools/run_reference_acceptance.ps1`、`tools/test_reference_acceptance.py`、closeout 04 / 05）。**不改 001**：带 `-SkipBuild -SkipB4Proxy` 的真实采集探针确认，旧 `commands.txt` 仍列出两条构建命令和 B4 启动命令，且漏记实际执行的 Criterion 复制。现按开关生成命令清单，保留 B1 / B2 / B3 / B5 与复制步骤，只省略确实跳过的构建或 B4。新增 **1** 项回归覆盖四种开关组合和采集器接线，Python 回归 **119 → 120**。参考机物理测量与人工签收仍待执行，T4-05 / M4 不关闭；本轮未推送。

- **参考机验收采集器必须检查原生命令退出码，不能把失败的 Git / 工具链预检写成有效证据**（`tools/run_reference_acceptance.ps1`、`tools/test_reference_acceptance.py`、closeout 04 / 05）。**不改 001**：失败夹具让 `git` 输出空白行后以 128 退出，旧采集器仍以 0 完成并生成 `commit=""`、`dirty_worktree=false` 的证据包；真实无 stdout 的 Git 失败则触发未点名的空值异常。现统一检查提交、工作树、Rust 与 Cargo 版本命令的退出码，提交和版本信息必须非空，工作树状态单独允许空输出；顶层失败明确输出 `FAIL:` 并返回 1，不再生成汇总。新增 **5** 项 PowerShell 聚焦回归覆盖接线、空白 stdout 失败、无输出失败、成功输出修剪和空输出许可，Python 回归 **114 → 119**。参考机实测与人工签收仍待执行，T4-05 / M4 不关闭；本轮未提交、未推送。

- **结项材料不得把已进入 Git 交付树的合规证据继续列为待生成或待复制**（closeout 02 / 08、`tools/test_check_doc.py`）。**不改 001**：探针复现项目总结仍要求生成 cargo-deny 报告、签收表仍要求最终归档时复制合规证据，两处均与 `evidence/compliance/` 已归档状态冲突。现统一改为归档时复核已生成的报告与第三方许可清单，并新增 1 项当前状态回归同时核对指引与实际证据文件；Python 回归 **113 → 114**，其中 doc **15 → 16**。许可证原文与权利归属仍待确认，D-18 保持部分具备，BG-05 不关闭；本轮未提交、未推送。

- **Ubuntu CI 证据必须进入 Git 交付树并自动绑定 Run、提交、五作业结论和原始日志，不能只留在被忽略的 `target/`**（`evidence/ci/`、`tools/check_ci_evidence.py`、`.github/workflows/ci.yml`、closeout 02 / 03 / 04 / 05 / 08）。**不改 001**：探针确认八轮有效证据仅位于 `.gitignore` 排除的 `target/ci-evidence/`，`git ls-files evidence/ci` 为空，源码包无法交付。现将八轮原始 `run.json` / `logs.zip` 与统一 `summary.json` 固化到 `evidence/ci/`，根 manifest 绑定 Run ID、完整提交 SHA 和文件哈希，避免重复归档已压缩的提取日志；共 26 个文件、约 1.61MiB，根清单保护其中 25 个文件。新增标准库校验器核对至少八轮保留、两代运行元数据的完成 / 成功状态、五作业成功结论、ZIP CRC / 重复与穿越成员、五份作业日志集合、LF 清单与安全相对路径，并拒绝清单外文件；**14** 项聚焦回归覆盖篡改、缺项、清单外文件、缺作业、失败结论、提交不一致、危险 ZIP 成员、非 UTF-8 与畸形 JSON，Python 回归 **99 → 113**。新增 `.gitattributes` 对 `evidence/ci/**` 与 `evidence/compliance/**` 禁用文本换行转换，避免 Windows 检出改变证据原始字节。`doc-check` 已配置执行该校验；本轮未推送，新增步骤尚无新一轮 Ubuntu 实跑记录。D-14 转为已具备，但 B1—B5 物理测量、人工签收、许可证原文和发布归档仍待完成，T4-05 / M4 不关闭。

- **合规证据必须自动校验当前源输入与声明源提交，不能只核对证据文件自身的 SHA-256**（`tools/check_compliance.py`、`.github/workflows/ci.yml`、`evidence/compliance/`、closeout 03 / 04 / 05 / 08）。**不改 001**：探针复现修改 `Cargo.toml` 后 `SHA256SUMS.txt` 仍全部通过，因为旧清单不覆盖 manifest 绑定的源输入。现新增标准库校验器，核对 `Cargo.toml` / `Cargo.lock` / `deny.toml` 的当前哈希与源提交 `22ec1d6` 对象、报告与许可 TSV 哈希、321 包 / 15 许可列结构、LF 校验清单及安全相对路径；源输入明确按 CRLF→LF 归一化，避免 Windows 检出换行造成假失败。**11** 项聚焦回归覆盖输入变化、源提交不一致、证据篡改、清单缺项、数量不符、路径穿越、畸形 JSON、非 UTF-8 报告与 CRLF；`licenses` 作业在 cargo-deny 后执行该校验并保留完整 Git 历史。许可证原文与权利归属仍待确认，AC-13 保持部分完成，BG-05 不关闭。

- **合规证据必须进入 Git 交付树，不能只留在会被源码包排除的 `target/`**（`evidence/compliance/`、closeout 03 / 05 / 08）。**不改 001**：探针确认上一轮报告与清单仅位于已忽略的 `target/compliance/`，结项材料引用无法随源码包交付。现把 cargo-deny 0.22.2 报告、**321** 包许可 TSV、`manifest.json` 与 `SHA256SUMS.txt` 固化到 `evidence/compliance/`；元数据绑定源提交 `22ec1d6`、`Cargo.toml` / `Cargo.lock` / `deny.toml` 输入哈希、工具版本与生成平台。证据可随 Git 归档和复制，许可证原文与权利归属仍待确认，BG-05 不关闭。

- **许可证白名单只保留当前依赖实际遇到的许可，合规报告与第三方清单必须绑定工具版本和 SHA-256**（`deny.toml`、closeout 03 / 04 / 05 / 06）。**不改 001**：本机 cargo-deny 0.22.2 复现 `CC0-1.0` / `MPL-2.0` 两条 unmatched allowance 告警；删除后 licenses / bans / sources / advisories 四项通过，无效许可告警 **2 → 0**，其余重复版本警告仍按既有 `warn` 策略保留。已生成 **321** 个包的第三方许可 TSV 与检查报告到 `evidence/compliance/`，附 SHA-256 清单；许可证原文与权利归属仍待确认，BG-05 不关闭。

- **参考机型验收证据包的 SHA-256 清单必须使用 LF，不能沿用 PowerShell 5 的 CRLF 默认写入**（`tools/run_reference_acceptance.ps1`、003 T4-05）。**不改 001**：对既有开发机证据包执行标准 `sha256sum -c`，65 个文件因文件名末尾的 CR 全部误报。现改为 `System.IO.File.WriteAllText` 显式以 ASCII 写入 LF 清单；采集器修复提交 `e4f13ef` 的开发机复跑 B1 mean / peak **1.241 / 5.633ms**、B2 中位数 **751.309ms**、B3 核心 **6.027ms** / GUI 首帧 **72.310ms**、B4 入口代理 **180.913ms**、B5 RSS **304.07MiB**，均在对应代理阈值内，65 项 SHA-256 全部校验通过。环境仍标记 `reference_machine=false`、`physical_window_measured=false`、`human_signoff_complete=false`，T4-05 / M4 不关闭。
- **公共 CI 第四轮五作业全绿并归档 Icarus / 波形证据，采集器提交复跑通过**（`.github/workflows/ci.yml`、`tools/run_reference_acceptance.ps1`、002 §13.6；003 T4-05）。**不改 001**：Run `46135524390`（`745d61e`）的 Windows `test` 与 Ubuntu `golden`、`fuzz`、`doc-check`、`licenses` 全部通过；Windows 54 个测试套件 **775 passed / 0 failed / 0 ignored**，Ubuntu `golden` 独立完成 Python 检查器自测、Icarus 安装、七例文本 golden、VCD 三源对照与 T4-05 golden / behavior / counter 回归。Run `46136169923`（`0155ea7`）对参考机型采集器与文档提交复跑，五作业同样全部通过。两轮运行元数据、日志与 SHA-256 已归档到 `target/ci-evidence/`，BG-01 关闭；B1 / B4 物理窗口测量与 B1—B5 人工签收仍未完成，T4-05 / M4 不关闭。
- **参考机型验收补统一采集脚本，开发机演练不冒充物理验收**（`tools/run_reference_acceptance.ps1`、closeout 03 / 04 / 05）。**不改 001**：脚本固定提交、工作树、CPU、内存、GPU、分辨率与工具链，采集 B1 / B3 / B5 代理、B2 / B3 Criterion、B4 启动代理，生成 `environment.json`、`summary.json` 与 SHA-256 清单，并拒绝覆盖非空证据目录。真实演练先复现 PowerShell 5 将正常 stderr 当异常中断的缺口，修正原生命令退出码处理后完整通过；当前非参考开发机读数 B1 mean / peak **1.608 / 10.643ms**、B2 中位数 **730.497ms**、B3 核心 **9.234ms** / GUI 首帧 **82.911ms**、B4 入口代理 **221.797ms**、B5 RSS **302.90MiB**，65 项 SHA-256 全部校验通过。环境标记 `reference_machine=false`、`physical_window_measured=false`、`human_signoff_complete=false`，T4-05 / M4 仍开放。
- **公共 CI 第三轮收口 T4-05 文本夹具 CRLF，并补 B3 GUI 首帧就绪代理**（`verilite-tests/tests/t4_05_behavior.rs`、`verilite-tests/examples/runtime_bench.rs`、002 §11.5、§13.6；003 T4-05 / TX-03）。**不改 001**：Run `46133700752` 的 Ubuntu `golden`、`doc-check`、`fuzz`、`licenses` 四作业通过；Windows `test` 的 `emitted_bram_dsp_and_simulator_match_the_golden_table` 与 `exported_vcd_and_csv_match_the_committed_waveforms` 因检出为 CRLF 后仍按原始字节比较而失败。现统一在文本夹具读取处归一化 CRLF，真实 CRLF 字节探针下两条回归通过。`runtime_bench b3` 从同一 B2 JSON 分别记录核心解析、GUI 构造、完整无头首帧与第二帧累计时间；当前非参考开发机首帧累计 **87.551ms**，不含进程启动、GPU 呈现或物理窗口可见性。第四轮 CI、B1/B4 物理窗口与 B1—B5 人工签收仍开放，T4-05 / M4 不关闭。
- **公共 CI 第二轮复跑分别收口 cargo-deny 版本约束与 Windows 夹具换行比较，不关闭既有检查**（`Cargo.toml`、`verilite-tests/tests/t3_18_structural.rs`、`verilite-tests/tests/t3_19_lut.rs`）。**不改 001**：Run `46132766230` 的 golden、doc-check、fuzz 已通过；licenses 中 licenses / advisories / sources 通过，但 `allow-wildcard-paths` 不适用于可发布 crate，四条 workspace 路径继承仍被判为 **14** 条 wildcard；Windows 结构 / Lut 夹具按磁盘原始字节比较，被 CRLF 检出打红。现为 workspace 内部依赖同时声明 `path` 与明确版本 `0.1.0`，保留 `wildcards = "deny"`，并将两套夹具比较归一化 CRLF 后逐字符核对确定性 JSON。本机 fmt、严格 Clippy、build、Rust **775/775**、Python **88/88**、文档 **23/23 + A5b** 通过；Ubuntu 全量复跑与参考机型物理验收仍待独立证据，T4-05 / M4 保持开放。
- **公共 CI 首轮失败按四类根因修复，不降低测试、溯源或合规判定**（`.github/workflows/ci.yml`、`deny.toml`、`verilite-app/Cargo.toml`、`verilite-tests/src/benchmark.rs`）。**不改 001**：首轮 Run `46131096426` 中 Ubuntu Python 自测 **88/88**、Icarus golden **7/7**、VCD 三源对照与 fuzz 已通过；其余失败分别定位为 Windows 检出把 JSON 夹具转为 CRLF、Ubuntu eframe 未启用 Linux 显示后端、CHANGELOG 引用的 `5bee67b` 未进入公共可达历史，以及 cargo-deny 拒绝三类实际许可证并把 workspace 路径继承误报为通配版本。现归一化夹具比较换行、为 Linux 启用 `x11` / `wayland`、以不可变审计 Tag `audit/requirement-v0.5.11` 保留原提交对象，并显式允许 `BSL-1.0` / `OFL-1.1` / `Ubuntu-font-1.0`，同时仅放行路径依赖的 wildcard。修复后本机 fmt、严格 Clippy、build、Rust **775/775**、Python **88/88**、文档 **23/23**、Icarus golden **7/7 + VCD PASS** 通过；Ubuntu 复跑与参考机型物理验收仍按各自门禁判定，T4-05 / M4 不因本修复自动关闭。
- **桌面端必须提供当前图 Verilog 导出入口，而不是只交付库 API**（002 §6.5、§13.6；003 §9.1、§10）。**不改 001**：真实 egui hostile probe 先确认顶栏没有「导出 Verilog」并失败。现增加独立路径框与按钮，`bridge::export_verilog_file` 以当前图调用 `verilite_emit::emit`；空路径与 IO 失败报 `Other`，四种 `EmitError` 按 §6.7 映射，拒收不写目标文件，不要求先应用修改，也不修改工程、revision 或仿真状态。`verilog_export_panel` **3** 条真实 GUI 回归与 bridge **2** 条单测通过；Rust **770 → 775**，fmt、严格 Clippy、build、Python **88/88**、本机 Icarus golden **7/7 + VCD PASS**；T4-05 / M4 外部门不变。
- **结项材料必须区分库级 Verilog 导出与桌面 GUI 交付边界，且不使用无公式的总体完成度**（002 §5.5、§13.6；003 §10）。**不改 001**：独立审查确认 `verilite-emit` 已交付 FR-CG-06 / FR-PRJ-03 的库级 API；`verilite-app` 当时虽已声明该依赖，但源码没有调用，也没有 Verilog 导出按钮或菜单。README 与 `docs/closeout/` 在编制时明确“库级导出已交付、GUI 导出未交付”，该 GUI 缺口随后由桌面当前图导出条目补齐；删除“约 96% 整体完成度”，改为约定功能范围 **69/69**、全部有效 FR **69/71** 与验收 / 归档门禁分开报告。诊断隔离实现已提交为 `47ee167`，测试证据绑定该代码基线；T4-05 / M4 外部门不变。
- **cargo-deny action 的 `command` 只接收子命令，检查项必须放入 `command-arguments`**（`.github/workflows/ci.yml`）。**不改 001**：v2 action 输入定义已核对，原 `command: check licenses bans sources advisories` 会把整串当作子命令；现改为 `command: check`、`arguments: --all-features`、`command-arguments: licenses bans sources advisories`。该修正只恢复 CI 配置意图，不构成 cargo-deny 已实跑通过的证据。

- **成功换工程必须替换旧工程诊断，加载 / 导入失败必须原样保留**（002 §7.7、§9.3、§13.6；003 §10）。**不改 001**：真实 egui hostile probe 先留下旧工程错误，再分别执行失败打开、成功打开与成功导入；旧实现成功换工程后仍把旧错误和此前失败诊断与新工程诊断混在同一 Sink。现两个入口先用无裁剪临时 Sink 收集本次加载诊断：成功时清空旧 Sink 并写入本次诊断，失败时只追加本次诊断，旧工程与旧诊断完整保留。`diag_panel` 验证失败保留、成功清除旧诊断且保留新 Info，`verilog_import` 验证失败保留与成功保留新 Warning；Rust **768 → 770**，fmt、严格 Clippy、build、Python **88/88**、本机 Icarus golden **7/7 + VCD PASS**；T4-05 / M4 外部门不变。
- **成功换工程必须清理旧工程专属仿真显示状态，加载 / 导入失败必须原样保留**（002 §7.7、§13.6；003 §10）。**不改 001**：真实 egui hostile probe 先单步、复位并重建，成功打开新工程后旧复位标记、断点标记、活跃实例路径与读数仍留在 app 状态，新波形还会画出旧工程标记。现由打开工程 / 导入 Verilog 的两个成功入口调用 `Control::forget_project()`，清理活跃集合、读数、运行反馈与两类波形标记；失败不进入该入口。`sim_panel` 覆盖失败保留、成功隔离与新波形标记，`verilog_import` 覆盖导入入口，各补 **1** 条真实 egui 回归；Rust **766 → 768**，fmt、严格 Clippy、build、Python **88/88**、本机 Icarus golden **7/7 + VCD PASS**；T4-05 / M4 外部门不变。
- **成功换工程必须清理旧工程专属子图命名草稿，加载 / 导入失败必须原样保留**（002 §7.7、§13.6；003 §10）。**不改 001**：hostile probe 在子图面板留下 `old_counter`，成功打开新工程后旧名字仍显示，继续「新建」会将其写入新工程。现由共用 `ui::project::open` 在成功分支调用 `Graphs::forget_project()`；`ProjectViews` 同步收拢子图面板借用，失败不进入该入口。属性草稿已经随选择清空释放，不新增重置。真实 egui `graphs_panel` 覆盖打开失败保留、成功隔离与默认命名，`verilog_import` 覆盖导入入口；Rust **764 → 766**，fmt、严格 Clippy、build、Python **88/88**、本机 Icarus golden **7/7 + VCD PASS**；T4-05 / M4 外部门不变。
- **成功换工程必须清理旧工程专属激励草稿，加载 / 导入失败必须原样保留**（002 §7.7、§13.6；003 §10）。**不改 001**：hostile probe 在旧工程 `[d]` 留下未提交 `0`，成功打开已保存 `[d]=1` 的新工程后点击「写入」，旧草稿覆盖新值。根因是 `Stimulus` 的草稿、周期拖动中间值与已加载向量状态按实例路径跨工程复用。现由打开工程 / 导入 Verilog 共用的 `ui::project::open` 在成功分支调用 `Stimulus::forget_project()`，清理三类旧状态并保留路径输入；失败不进入该入口。`ProjectViews` 收拢画布、当前图与激励面板借用，避免 `show` 超过 Clippy 参数上限。真实 egui `stimulus_panel` 新增 **1** 条回归同时覆盖失败保留与成功隔离；Rust **763 → 764**，fmt、严格 Clippy、build、Python **88/88**、本机 Icarus golden **7/7 + VCD PASS**；T4-05 / M4 外部门不变。
- **属性面板的一次「应用」必须是名称与参数的原子编辑**（002 §6.2.1、§7.1、§13.6；003 §10）。**不改 001**：hostile probe 将 DSP 合法改名与 width=0 组合，或改为重名并同时修改参数；旧面板先改名再设参数且忽略错误，模型与 revision 均留下部分提交。现新增 `GraphEditor::update_node` 和 `UpdateNode` 命令，共用改名 / 参数准备与快照；校验失败整条回滚名称、参数、端口、连线、`next_port_id` 与激励键迁移，revision / pending / 历史不变，成功时一次 undo / redo 同时处理名称和参数。Rust **758 → 763**，Python **88/88**、本机 Icarus **7/7 + VCD PASS**；T4-05 / M4 外部门不变。
- **BRAM / DSP 必须完成 GUI 创建与参数编辑生命周期**（002 §13.6；003 §10）。**不改 001**：hostile probe 仅改名行为节点即触发伪 `ParamInvalid`，根因是属性面板把参数化节点当作无参数；调色板也未提供这两类节点。现补根图 / 子图拖出、BRAM depth / width 与 DSP width 编辑、草稿往返和端口重建，零参数仍由 core 原子拒绝。Rust **754 → 758**，Python **88/88**、本机 Icarus **7/7 + VCD PASS**；T4-05 / M4 外部门不变。
- **golden 临时目录创建失败必须点名并非零退出**（002 §12.2、§13.6；003 §10）。**不改 001**：hostile probe 让 `TemporaryDirectory` 抛出 `PermissionError`，旧检查器直接逃逸 traceback。现捕获创建阶段 `OSError`，输出 `FAIL: cannot create golden temporary directory: <原因>` 并以退出码 1 返回，不启动 Icarus；缺输入与缺工具优先级不变。golden 回归 **14 → 15**，golden / 波形双检查器 **73** 条，三套检查器 **88/88**；外部验收门不变，T4-05 / M4 保持开放。
- **golden 起始 UTF-8 BOM 必须接受**（002 §12.2、§13.6；003 §10）。**不改 001**：hostile probe 在合成 golden 表首写入 `EF BB BF`，旧检查器按普通 UTF-8 解码后把 BOM 并入首 tick，输出 `FAIL: synthetic: Icarus output differs from synthetic.golden.txt` 并以退出码 1 误拒。现以 `utf-8-sig` 读取，普通 UTF-8 与一个起始 BOM 均接受，规范化、diff、空表、非 UTF-8 与退出码口径不变。golden 回归 **13 → 14**，golden / 波形双检查器 **72** 条，三套检查器 **87/87**；外部验收门不变，T4-05 / M4 保持开放。
- **VCD dump 控制指令后同一行 `$end` 必须接受**（002 §12.2、§13.6；003 §10）。**不改 001**：hostile probe 在 committed VCD 的 `$dumpvars` 前分别插入 `$dumpvars $end`、`$dumpall $end`、`$dumpoff $end` 与 `$dumpon $end`；旧解析只跳过单独指令行，四种合法形式均落入标量分支并输出未声明标识符 FAIL。现按空白拆分放行四种已知指令后同一行 `$end` 的形式，单独指令行与 `$end` 行口径不变，输出历史与 committed VCD 等价；未知 `$dumpunknown $end` 仍以点名 FAIL 和退出码 1 阻塞。波形回归 **57 → 58**，golden / 波形双检查器 **71** 条，三套检查器 **86/86**；外部验收门不变，T4-05 / M4 保持开放。
- **VCD 分行 `$var` 起始标记后的水平空白必须接受**（002 §12.2、§13.6；003 §10）。**不改 001**：hostile probe 把 `$var wire 4 ! q $end` 分别改为 `$var\twire`、`4 ! q $end` 两行与 `$var\t` 后逐 token 分行；旧入口只识别单个空格，部分分行被漏识别并输出未声明标识符 FAIL，完全分行因 `strip()` 偶然通过。现按 `^\$var(?:\s|$)` 识别起始空白，两种合法形式均进入既有 pending 声明校验，未闭合声明、重复 id / 信号、输出类型与声明阶段规则不变。波形回归 **56 → 57**，golden / 波形双检查器 **70** 条，三套检查器 **85/85**；外部验收门不变，T4-05 / M4 保持开放。
- **合法 VCD 分行 `$var` 声明必须按空白聚合后校验**（002 / 003 的 VCD 波形检查口径）。**不改 001**：hostile probe 把 `$var wire 4 ! q $end` 分别拆为完全分行与部分分行，旧解析在声明完成前把标识符当作值变化，解析器与 `--verilite-only` 均返回失败。现以 pending 状态聚合 token，在唯一且位于行尾的 `$end` 后复用既有声明校验；缺少 `$end` 输出 `FAIL: VCD variable declaration is missing $end` 并退出 1，重复 id、重复信号、输出类型与声明阶段规则不变。波形回归 **55 → 56**，golden / 波形双检查器 **69** 条，三套检查器 **84/84**；外部验收门不变，T4-05 / M4 保持开放。
- **VCD 不得静默覆盖重复 `$timescale` 声明**（002 §12.2、§13.6；003 §10）。**不改 001**：hostile probe 在合法 `$timescale 1ns $end` 前分别插入相同 `1ns` 与冲突 `1ps` 声明；旧解析接受后者覆盖，解析器与 `--verilite-only` 均返回 PASS。现在单行与分行入口均在已有 timescale 时输出 `FAIL: duplicate VCD timescale declaration` 并退出 1，合法单一声明与缺值 / 缺结束诊断不变。波形回归 **54 → 55**，golden / 波形双检查器 **68** 条，三套检查器 **83/83**；外部验收门不变，T4-05 / M4 保持开放。
- **VCD `$comment` 起始标记后的水平空白必须接受**（002 §12.2、§13.6；003 §10）。**不改 001**：hostile probe 在 `$dumpvars` 后插入 `$comment\tprobe payload $end`；旧解析只识别 `$comment` 后单个空格，合法制表符形式落入标量分支并输出未声明标识符 FAIL。现按 `^\$comment(?:\s|$)` 识别起始水平空白，接受制表符与连续空格；同一行或后续行 `$end` 的注释口径不变，未闭合注释仍以 `FAIL: VCD comment is missing $end` 和退出码 1 阻塞。波形回归 **53 → 54**，golden / 波形双检查器 **67** 条，三套检查器 **82/82**；外部验收门不变，T4-05 / M4 保持开放。
- **VCD 分行 `$timescale` 必须以 `$end` 终止**（002 §12.2、§13.6；003 §10）。**不改 001**：hostile probe 把 `$timescale 1ns $end` 拆成 `$timescale`、`1ns` 两行；旧解析读到取值后不再要求 `$end`，EOF 或下一声明出现时仍返回 PASS，合法的 `$timescale`、`1ns $end` 两行形式又被误拒。现以 `timescale_end_pending` 要求取值后必须遇到 `$end`，接受同行或分行结束；缺失时输出 `FAIL: VCD timescale is missing $end` 并退出 1。波形回归 **52 → 53**，golden / 波形双检查器 **66** 条，三套检查器 **81/81**；外部验收门不变，T4-05 / M4 保持开放。
- **VCD 同一行结束标记中的水平空白必须接受**（002 §12.2、§13.6；003 §10）。**不改 001**：hostile probe 将 `$enddefinitions $end` 改为 `$enddefinitions \t  $end`；旧解析只精确匹配单个空格，合法标记被忽略，随后 dump 值变化被误判为声明阶段内容。现按空白拆分识别同一行结束标记，重复标记仍以 `FAIL: duplicate VCD $enddefinitions marker` 和退出码 1 阻塞。波形回归 **51 → 52**，golden / 波形双检查器 **65** 条，三套检查器 **80/80**；外部验收门不变，T4-05 / M4 保持开放。
- **VCD 声明阶段向量变化不得因字段过多被忽略**（002 §12.2、§13.6；003 §10）。**不改 001**：hostile probe 在 `$enddefinitions $end` 前写入 `b0000 ! extra more`；旧正则只覆盖最多两个空白分隔字段，解析器与 `--verilite-only` 均返回 PASS。现取消字段数上限，仍以 `FAIL: VCD value change appears before $enddefinitions` 和退出码 1 阻塞。波形回归 **50 → 51**，golden / 波形双检查器 **64** 条，三套检查器 **79/79**；外部验收门不变，T4-05 / M4 保持开放。
- **VCD 分行 `$timescale` 标记中的空白必须接受**（002 §12.2、§13.6；003 §10）。**不改 001**：hostile probe 将 `$timescale 1ns $end` 拆成 `$timescale`、空行、`1ns`、`$end`；旧解析把空行当作取值，随后将合法 `1ns` 误判为声明阶段值变化。现让 pending 状态跳过空白行，仍要求非空取值并保留缺值 FAIL。波形回归 **49 → 50**，golden / 波形双检查器 **63** 条，三套检查器 **78/78**；CI、物理窗口和人工签收门不变，T4-05 / M4 保持开放。
- **VCD 畸形向量值变化必须统一拒绝**（002 §12.2、§13.6；003 §10）。**不改 001**：探针分别写入缺标识符的 `b0000`、`b` 后有空白的 `b 0000 !`、多余字段的 `b0000 ! extra`，以及声明阶段的 `b0000`；旧解析暴露 Python 解包异常、接受错误形状或直接返回 PASS。现要求 dump 阶段 `b` 后紧跟值且恰有值与标识符两个字段，错配输出 `FAIL: invalid VCD vector value change '<原文>'` 并退出 1；声明阶段缺字段向量形状仍输出 `FAIL: VCD value change appears before $enddefinitions`。波形回归 **48 → 49**，golden / 波形双检查器 **62** 条，三套检查器 **77/77**；本机 Icarus golden **7/7 PASS**、VCD 三源对照 **PASS**。CI、物理窗口和人工签收门不变，T4-05 / M4 保持开放。
- **VCD 必须接受分行 `$enddefinitions` 标记**（002 §12.2、§13.6；003 §10）。**不改 001**：探针把单行 `$enddefinitions $end` 拆成 `$enddefinitions`、空行与 `$end`，旧解析只识别单行标记，随后把 dump 阶段值变化误判为声明阶段内容，`--verilite-only` 修复前退出 1。现以 `enddefinitions_pending` 状态接受分行标记与标记间空白；缺少 `$end` 输出 `FAIL: VCD $enddefinitions is missing $end` 并退出 1，单行与重复标记口径不变。波形回归 **47 → 48**，golden / 波形双检查器 **61** 条，三套检查器 **76/76**；本机 Icarus golden **7/7 PASS**、VCD 三源对照 **PASS**。CI、物理窗口和人工签收门不变，T4-05 / M4 保持开放。
- **VCD string 值变化必须与声明类型配对**（002 §12.2、§13.6；003 §10）。**不改 001**：探针分别让已声明 string 信号接收标量 `1%` / 向量 `b1 %` 变化，并让 string 变化 `shello &` / `shello #` 指向向量 / real 声明；四个输出历史不变，解析器与 `--verilite-only` 修复前均返回成功。现登记 string 标识符并拒绝两类错配：`FAIL: VCD string signal '<标识符>' has non-string value change '<原文>'` 与 `FAIL: VCD string value change references non-string identifier '<标识符>'`，均退出 1；未声明标识符沿用既有诊断，合法无关 string 值仍不进入输出历史。波形回归 **46 → 47**，golden / 波形双检查器 **60** 条，三套检查器 **75/75**；本机 Icarus golden **7/7 PASS**、VCD 三源对照 **PASS**。CI、物理窗口和人工签收门不变，T4-05 / M4 保持开放。
- **VCD real 值变化必须与声明类型配对**（002 §12.2、§13.6；003 §10）。**不改 001**：探针分别让已声明 real 信号接收标量 `1%` / 向量 `b1 %` 变化，并让 `r1.5 &` 指向已声明向量信号；三个输出历史不变，解析器与 `--verilite-only` 修复前均返回成功。现登记 real 标识符并拒绝两类错配：`FAIL: VCD real signal '<标识符>' has non-real value change '<原文>'` 与 `FAIL: VCD real value change references non-real identifier '<标识符>'`，均退出 1；未声明标识符沿用既有诊断，合法无关 real 值仍不进入输出历史。波形回归 **45 → 46**，golden / 波形双检查器 **59** 条，三套检查器 **74/74**；本机 Icarus golden **7/7 PASS**、VCD 三源对照 **PASS**。CI、物理窗口和人工签收门不变，T4-05 / M4 保持开放。
- **无关 VCD real 值必须是 ASCII 十进制数**（002 §12.2、§13.6；003 §10）。**不改 001**：探针加入已声明的无关 real 信号并写入 `rnot_real %` / `r1.2.3 %`，输出历史不变，解析器与 `--verilite-only` 修复前均返回成功。现允许可选正负号、小数点与十进制指数，非 ASCII 数字、下划线、字母和多个小数点输出 `FAIL: invalid VCD real value '<原文>'` 并退出 1；合法值仍不进入输出历史。波形回归 **44 → 45**，golden / 波形双检查器 **58** 条，三套检查器 **73/73**；本机 Icarus golden **7/7 PASS**、VCD 三源对照 **PASS**。CI、物理窗口和人工签收门不变，T4-05 / M4 保持开放。
- **VCD real 值变化不得出现在声明阶段**（002 §12.2、§13.6；003 §10）。**不改 001**：探针在 `$enddefinitions $end` 前加入合法 `$var real` 与 `r1.5 %`，阶段校验正则未覆盖 real 形状，解析器与 `--verilite-only` 修复前均返回成功。现将提前 real 值变化纳入 `FAIL: VCD value change appears before $enddefinitions` 并以退出码 1 阻塞；正常头部与 dump 阶段 real 解析不变。波形回归 **43 → 44**，golden / 波形双检查器 **57** 条，三套检查器 **72/72**；本机 Icarus golden **7/7 PASS**、VCD 三源对照 **PASS**。CI、物理窗口和人工签收门不变，T4-05 / M4 保持开放。
- **VCD real 值变化只校验结构并忽略值**（002 §12.2、§13.6；003 §10）。**不改 001**：探针在 committed VCD 中加入合法 `$var real 1 % real_sample $end` 与 `r1.5 %`，旧解析把 `1.5 %` 当成未声明标识符并以退出码 1 误拒。现从行尾拆分值与标识符，确认已声明后忽略 real 值；缺字段输出 `FAIL: invalid VCD real value change '<原文>'`，未声明标识符沿用原 FAIL，均退出 1。波形回归 **42 → 43**，golden / 波形双检查器 **56** 条，三套检查器 **71/71**；本机 Icarus golden **7/7 PASS**、VCD 三源对照 **PASS**。CI、物理窗口和人工签收门不变，T4-05 / M4 保持开放。
- **VCD 多行注释必须整体忽略且未闭合时拒绝**（002 §12.2、§13.6；003 §10）。**不改 001**：探针在多行 `$comment` 中放入 `b0000 !` 与 `#99`，旧解析只跳过起始行，注释内容被当成值变化和时间戳并触发 `FAIL: VCD tick 0 precedes tick 99`。现以 `comment_pending` 状态忽略至 `$end`，单行注释不变；未闭合注释输出 `FAIL: VCD comment is missing $end` 并以退出码 1 阻塞。波形回归 **41 → 42**，golden / 波形双检查器 **55** 条，三套检查器 **70/70**；本机 Icarus golden **7/7 PASS**、VCD 三源对照 **PASS**。CI、物理窗口和人工签收门不变，T4-05 / M4 保持开放。
- **VCD 只精确放行标准 dump 控制指令**（002 §12.2、§13.6；003 §10）。**不改 001**：探针在 `$dumpvars` 后插入 `$dumpoff` / `$dumpon`，检查器原先把 `dumpoff` 当作未声明标识符并以退出码 1 误拒。现只接受这两条精确指令，保持输出历史与 golden / CSV 对照不变；未知 `$dumpunknown` 仍输出 `FAIL: VCD value change references undeclared identifier 'dumpunknown'` 并以退出码 1 阻塞。波形回归 **40 → 41**，golden / 波形双检查器 **54** 条，三套检查器 **69/69**；本机 Icarus golden **7/7 PASS**、VCD 三源对照 **PASS**。CI、物理窗口和人工签收门不变，T4-05 / M4 保持开放。
- **golden 样本必须按 tick 全局有序**（002 §12.2、§13.6；003 §10）。**不改 001**：探针把 committed golden 的 16 行整表倒序，三源比较仍返回 0。现记录 `previous_tick`，后续 tick 小于前值时输出 `FAIL: golden tick 15 precedes tick 16` 并以退出码 1 收口；相同 tick 重复样本、注释 / 空行、四态值与位宽口径不变。波形回归 **39 → 40**，golden / 波形双检查器 **53** 条，三套检查器 **68/68**；本机 Icarus golden **7/7 PASS**、VCD 三源对照 **PASS**。CI、物理窗口和人工签收门不变，T4-05 / M4 保持开放。
- **VCD 输出类型必须与位向量语义一致**（002 §12.2、§13.6；003 §10）。**不改 001**：探针把 `q` 声明为 `string` / `real` 后，非法向量变化仍进入历史，`--verilite-only` 修复前返回 0。现保留 `$var` 类型并拒绝这两类输出声明，以 `FAIL: VCD output signal <名称> has unsupported type '<类型>'` 和退出码 1 收口；无关 string 信号不受影响。波形回归 **38 → 39**，golden / 波形双检查器 **52** 条，三套检查器 **67/67**；本机 Icarus golden **7/7 PASS**、VCD 三源对照 **PASS**。CI、物理窗口和人工签收门不变，T4-05 / M4 保持开放。
- **真实 Icarus 实跑收口 golden / VCD 夹具与解析语义**（002 §12.2、§12.5、§13.6；003 §10）。**不改 001**：本机 Icarus Verilog 14.0 已实跑七例文本 golden **7/7 PASS**、T4-05 VCD 与 Verilite VCD / CSV 三源对照 **PASS**。修复保留字 `edge`、plain `$finish` stdout、`$strobe` postponed 取值 / 表达式参数限制、T4-05 首驱动 tick 偏移、多行 `$timescale`、`$comment` / `$dumpall` 与缩短向量扩展；波形回归 **37 → 38**，三套检查器 **66/66**，golden / 波形双检查器 **51** 条。全仓 **53 个测试二进制 / 45 个非空套件 / 754 passed / 0 failed / 0 ignored**，fmt、严格 Clippy 与 build 通过。**边界**：本机实跑不替代 Ubuntu CI，也不替代 B1/B4 物理窗口与 B1—B5 人工签收，T4-05 / M4 保持开放。
- **T4-05 以同一份 Icarus testbench / golden 表分别约束 Icarus 与 Verilite，信号事件落地时按当前驱动重解析而不是信任排队快照**（002 §7.2、§12.2、§12.5、§13.6；003 §10）。**不改 001**：FR-TEST-01 已要求 golden 回归，本批只补实施与证据。新增 V1—V5 testbench / golden 与四份 `.vvec`，Rust 侧 **5** 条跨 crate 对照加原 counter4 **4** 条；`tools/check_golden.py` 独立编译 / 运行七例 Icarus 并逐行 diff，Ubuntu CI 先跑它再跑 Rust。BRAM / DSP 另以真实 `emit()` 文本生成联合夹具，Rust **1** 条判据逐字节核对设备前缀，并用同一 16 tick `.vvec` 对照 `q` / `result` golden。V1 / V2 对照暴露同 tick 后续 Input 改变驱动后，排队快照仍会把过期中间值写回，甚至沿不同 delta 链传播；修复为每个 `SignalChange` 落地时 `resolve_net`，只在值变化时记录并传播，不按 `(signal, delta)` 淘汰事件、不改锚点顺序。全仓 **45 个非空套件 / 753 passed / 0 failed / 0 ignored**，严格 Clippy 通过。**边界**：截至该轮本机尚无 iverilog / vvp，仅验证缺工具分支退出码 2；本机实跑已在后续版本取得，但 CI、B1/B4 物理窗口和人工签收仍未完成，T4-05 / M4 保持开放。
- **TX-03 的 B1—B5 采用固定生成夹具 + criterion / app 测量，自动代理与 M4 人工签收严格分离**（002 §11.5、§12.5、§13.6；003 §11）。**不改 001**：NFR-03 已给出五项阈值，本批只落实施工与证据。B1 用真实无头 egui 帧循环测 1000 节点 / 2000 连线三相位 CPU UI pass；B2 固定 1012 节点 / 2001 连线、10% Input 翻转与 10000 周期，逐周期消费事件而不削减逻辑工作；B3 直接加载同一 B2 JSON；B4 测 `main` 入口到首帧 UI；B5 保留 applied snapshot 并采进程 RSS。Windows nightly 只做趋势观测且不门禁，**不等于 M4 可免签收**。本机自动读数 B1 mean / peak **1.10 / 3.25ms**、B2 中位数 **845.54ms**、B3 **6.75ms**、B4 **394.65ms**、B5 **386.96MiB / 835.01ms**，均在阈值内；B1/B4 的物理窗口与 T4-05 人工验收仍未完成。
- **TX-02 取「无第三方依赖、确定性黑盒变异」而不是 coverage-guided libFuzzer**（002 §12.4、§12.5、§13.6）。**不改 001**：FR-TEST-01 / NFR-04 要求 fuzz 无 panic，没有规定引擎。解析侧从九份种子做插入 / 删除 / 覆盖 / 重复 / 随机字节五类变异并走公共 `import`，输入上限 4096 bytes；图侧每案例 48 步，覆盖全部 30 种非 Submodule 节点、17 类编辑操作、非法 ID 与边界参数，周期执行校验和 JSON 序列化，末尾 undo / redo。每图 32 节点、总图 8 图，实例化只指向更大图号，避免生成递归环与挂起。PR 固定 seed 60 s；每日中国时间 03:00 的 nightly 工作流以 `GITHUB_RUN_NUMBER` 变 seed 跑 1 h，两者均为 stable Rust + release + Linux `timeout`，失败上传 seed / iteration / target 元数据以复现。**实测**：默认 seed 60 s **43,338** 案例、release 10 s **9,395** 案例均无 panic，binary **4** 单测通过。**边界**：nightly 是定时工作流不是 Rust nightly；黑盒结果不证明无 bug，也不声称代码覆盖率。
- **T4-04 的波形只导出已应用 root 图的全部已连接 net，tick 原样作为唯一时间权威，VCD / CSV 都按变化点确定性渲染**（002 §10.3、§13.6）。**不改 001**：FR-PRJ-05 只要求 VCD / CSV 与 tick 一致，没有规定内部 id、名称清洗或 cycle 推导。VCD 约定 1ns/tick，用 94 个可打印 ASCII 字符的 94 进制 id，名称清洗后追加 `_2` / `_3` 消歧，标量 / 向量均保留 X/Z 且多 bit 按 MSB-first；CSV 表头固定 `tick,cycle,signal,value`，primary 时钟周期为 `2 * period_cycles` tick，无主时钟时 cycle 为空。导出不受波形绘制 64 迹上限限制；空路径、pending、无句柄、非 root 与 IO 失败按顺序拒绝并报 `Other`，不改模型或仿真状态。**判据分工**：app **4** 条渲染 / 准入单测、**4** 条真实 SimHandle 历史解析对照与 **2** 条真实 GUI 判据。本机无 Icarus，实跑对照明确归 T4-05，未新增依赖。
- **T4-03 的 `.vvec` 以当前 tick 为相对零点，只驱动 Input，并在同一 tick 先于时钟及其他锚点写入**（002 §7.12、§13.6）。**不改 001**：FR-GUI-19 要求「激励序列文件加载并驱动仿真」，未规定内部格式。文件采用 UTF-8、`@相对tick [实例/路径] MSB-first位串`，接受 `0/1/x/z` 与 `X/Z`，路径按 `Project::resolve_path` 解析、位宽精确匹配；Clock / Reset / Enable 仍归静态 `StimulusConfig`。成功加载原子替换旧序列并删除其未来事件，失败保留旧序列与仿真状态；EOF 保持最后值且不自动运行。rebuild 保留原始绝对 tick，只重武装未消费事件，当前 tick 已消费事件不重放，目标不兼容时整次拒绝。**判据分工**：core 解析 / 校验 **4** 条、scheduler 顺序 **6** 条、跨 crate 运行 / rebuild **7** 条、真实 GUI **3** 条；向量不写 Project JSON，未新增依赖。
- **T4-02 的小地图以全模型为缩略图来源、以 `draw_background` 的精确视口为取景，点击只通过 `current_transform` 改平移**（002 §7.11、§14.1 C-15）。**不改 001**：FR-GUI-14 只要求全局缩略图、当前视口矩形与点击跳转，没有规定内部缓存或跳转机制。已挂载节点的真实尺寸按历史最大值缓存，离屏节点用标题 / 端口估算；跳转保持 scale、LOD、布局、选择、导航与模型连线不变。前景小地图是独立交互区，Canvas 点击与调色板投放显式排除它；空图、换图、reset 与小画布均有状态约束。**5** 条真实 GUI 判据 + **3** 条几何单测验证，无头形状证据不替代物理窗口视觉签收。
- **T4-01 将 BRAM / DSP 从参数化空桩升级为确定性行为节点，保留 Data→Data 兼容矩阵而不擅自扩大 Clock→Data**（002 §6.2.1、§7.10、§13.6）。**不改 001**：FR-SIM-04 要求的可实例化 / 可仿真行为在阶段 4 兑现。BRAM 用 `{depth,width}` 原参数和 `clk/we/waddr/wdata/raddr → q` 六端口，地址宽 `max(1,ceil(log2(depth)))`，固定最低位 0→1 同步写、组合读、稀疏独立内存、未写 / 非法地址读 X、同地址 write-first、rebuild 仅延续同路径同形状状态；DSP 为 `(a*b+c) mod 2^W`，任一原始操作数含 X/Z 即全 X。**实际限制**：BRAM `clk` 是 Data 端口，root Clock 源按现有矩阵不能直连，验收使用 Data Input 时钟；本版不新增 edge 字段、不改兼容矩阵。`Simulator::schedule_stimulus` 是内核公开入口，尚未加 `SimHandle` 包装或 GUI 操作；导出为真实 `always` / `assign` 行为模块，但本机无 iverilog，Icarus 实跑对照留待 T4-05。
- **阶段 3 的互逆按「结构 / 功能」分轨，不把可读当成功能等价**（002 §12.3 / §13.5）。31 份结构 distinct 覆盖 25 kind，按图结构比较；3 份 Lut distinct 因回读后落成 SOP 而不是 `Lut` 节点，按真值表与输出波形比较，穷举 2 / 4 / 6 输入的 **84** 个向量。阶段 3 交付时 Bram / Dsp 只交参数化空桩（T4-01 已升级为行为节点）、Async-Reset DFF 只交可读导出，两者均明确排除在 FR-CG-06 功能互逆之外；Enable 边界与不可唯一推断的 `PortKind` 按路径 / 证据拒收，不静默降级。
- **v1→v2 是显式迁移而不是加载时自动升级**（002 §10.2）。当前版本 2 与 v1 尚无字段差异，`Project::from_json` 对 v1 直接返回 `VersionMismatch`；`migrate_v1_to_v2` 只接受来源版本 1，改版本号后重建名称索引并立即 `check_all`。T3-10 对全部 34 份夹具逐份验证迁移前后序列化结构一致、迁移后仍可互逆，并覆盖非 v1 来源、损坏 JSON 与迁移后非法工程。**不改 001**：这是 FR-PRJ-04 的落地与验收，不新增迁移语义。
- **D-07 关闭为「本期仅结构化导出」，不把行为级 Verilog 或厂商原语算入阶段 3**（002 §15、§13.5；003 §9.1）。**不改 001**：FR-VF-06 / FR-VF-08 在需求中本就是 P2 / 阶段 3 / 可选，本决定不删除、不降级、不提前兑现它们，只是把当前基线收口为结构化导出及 FR-CG-06 互逆。未来扩展须另走 OQ，明确语法 / 原语范围与验收；本期 70 个任务与 M3 均不含这两项。
- **T3-02 / T3-09 在阶段 3 开工前正式拆分并退役**（003 §2.3、§9.1、§9.2）。T3-02 拆为 T3-11~T3-16 六个映射能力族，T3-09 拆为 T3-17~T3-20 四个 fixture / 回读步骤；原 ID 不复用，阶段 3 不再含未拆 XL。映射按边界与源、组合位操作、P1 与桩、DFF、Lut、Submodule 分组；互逆按 harness、25 kind 结构、Lut 功能、34 distinct 收口分组。任务数 62 → 70，阶段 3 工时 14.50 → 20.25 天；K1—K6 全轮重算，不用旧占位值承诺工期。
- **编辑期多驱动的唯一判定是 `validate::multi_driven_ports`，画布与 `MultiDriver` Warning 共用，按目的端口而不是按驱动源计数**（002 §6.2.2、§7.5、§7.7，`verilite-core/src/validate.rs`）。**不改 001**：需求 §8.2 与 FR-SIM-13 只要求「两输出连同一输入时警告出现且连接保留」，没有规定内部查询形态。决策：按每条 `Wire.to` 计根数，同一 `(NodeId, PortId)` 多于一根即冲突，结果升序；不判方向、不判端口存在性，畸形端点由 `check_wire` 另报 Error。每个冲突端口恰一条 Warning，故同一端口接三根线不是三条 Warning，两个不同冲突端口才是两条。**代价与边界**：连线变化触发的受影响图全图复检会重报该图当前所有冲突端口，诊断不是「本次新增」增量；这一口径写进 002 §6.2.2，避免下一批把 Sink 里的旧冲突误判为重复 bug。
- **冲突高亮只染引脚，不染连线；远档保留引脚色但去掉文本标记**（002 §7.5 / §7.7，`verilite-app/src/ui/canvas.rs`）。**不改 001**：FR-SIM-13 只写「GUI 高亮冲突端口」，没有规定 LOD 或连线颜色。实现约束来自 `egui-snarl`：`PinInfo` 未显式设置 `wire_color` 时会回退到填充色，直接把引脚染橙会让两端混色把线也染橙。决策：冲突引脚显式把 `wire_color` 设回默认引脚填充色；中 / 近 LOD 加 ` ⚠`，远 LOD 不画端口名故只留橙色引脚。判据除按填充色统计圆形外，还断言橙色 `CubicBezier` / `Path` stroke 为 **0**，把「不能污染线」变成可观测事实。
- **同沿 Input 先组合收敛再驱动时钟，DFF 采样收敛后的数据**（002 §7.2，`verilite-sim/src/scheduler.rs` / `simulator.rs`）。**不改 001**：需求 §4.6.1 已规定 timed Input 在下一主时钟上升沿生效，T2-12 修复的是内核没有先让该值穿过当前 tick 的组合逻辑。实现新增 `pop_signal_until(tick)`，只弹 `SignalChange` 且没有目标事件时把原桶完整还回；上升沿提交 Input 后先收敛当前 tick，再驱动 clk，未来 tick 与 `ClockEdge` / `ResetAssert` / `ResetRelease` / `StimulusApply` 锚点不重排。**边界**：不定义非 primary Clock 排产，不决定 D-09 的多时钟相位对齐；两条内核回归分别钉调度桶不变量与 DFF 采样顺序。
- **画布与波形统一用 `from → to` 端点回退，补出 Submodule 源端驱动的 root 输出**（002 §7.7，`verilite-app/src/ui/canvas.rs` / `ui/wave.rs`）。**不改 001**：FR-GUI-08 / FR-GUI-11 要求回显已应用 net 与波形，root Output 是 In 端口而其驱动可能是 Submodule 输出，旧枚举只认 Out 端口故漏掉 V5 的 `dout`。决策：先查 `Wire.from`，失败再查 `Wire.to`；波形保留原输出端口枚举后扫 root 连线，按 `SignalId` 去重、以源端「节点名 端口名」命名，再按 net ID 排序。仍只在 root 图着色 / 出迹线，不为同一子图的多次实例选择 net。

- **封装的撤销语义取「整图换入」而不是逐字段还原**（002 §7.1 的 `Encapsulate` 字段形态与「严格等价保证」条、`verilite-core/src/editor.rs`）。**不改 001**：FR-GUI-18 的验收列只写「封装后可进入」，没规定撤销要做到什么粒度。决策理由：一次封装同时动三处——父图节点集合、新子图整张、`Project::next_graph_id`，外加跨界连线的端点重写与激励键的路径迁移，逐字段还原要为每处各写一份逆操作，漏一处就是「撤销之后工程与封装前不等」；改成 apply 插 `next_child` / 覆写 `next_parent`、undo 摘 `child` / 回灌 `prev_parent` 与 `prev_next_graph` 之后，判据可以直接断整个 `Project` 相等（内核 8 条与 GUI 7 条里各有一条就是这么做）。**代价如实登记**：单个命令持有三份 `CircuitGraph` 克隆，`Box<CircuitGraph>` 是 clippy `large_enum_variant` 逼出来的而不是风格选择，002 §7.1 那句「三个载重变体」的散文里把这条写死了。
- **成组是画布自持的视图状态、不进 `CommandHistory`；面板拿 `selected_set()`，组非空取组、否则回落单选**（002 §7.7 多选与封装条、`verilite-app/src/ui/canvas.rs`、`src/ui/graphs.rs`）。**不改 001**：FR-GUI-18 只写「选中节点组 → 生成子图」，没规定多选怎么实现、可不可撤销。与 T2-09 的导航链同一条判断：撤销一次封装不该把用户的点选历史也撤掉，封装本身的可撤销性由 `Encapsulate` 命令负责。三条后果写进 002 而不是留给实现：①Shift+点击只增减成组、不动单选；②普通点击与换图都清组（`NodeId` 跨图会撞号，留着上一张图的组等于把封装目标指向别的图）；③组每帧按当前图 `retain`，故 `encapsulate` 的入参恒是该图真实存在的子集。**面板读到的是上一帧选中快照**（画布在左栏之后绘制），故 7 条 GUI 判据一律读收束后的第二帧。
- **跨界连线保留在父图且 `WireId` 不变、边界 `PortKind` 继承被接管的组内端口而不是重新推断**（002 §6.2.1 的 `encapsulate` 语义条、§13.4「多选与封装子模块（T2-10）」行）。**不改 001**：需求 §7.7 规则三只约束**端口命名**（`boundary_port_name(node) = node.name`，撞名加 `_2`/`_3`），对线的身份与 kind 的来源没有一句话。决策：**完全落在组内的连线随节点迁入且 id 不变**（id 变了会让选中态、诊断定位与激励键一起漂走），跨界线留在父图只把组内那一端改指实例端口；kind 继承而非重推，因为 T2-05 的推断只在导入期跑一次，封装期重推会把用户手工改过的 kind 覆盖掉——正例判据钉「`Clock` 边界封装后仍是 `Clock`」，反例判据钉「普通数据边界新建为 `Data`」。
- **封装拒收三类入参：空组、未知 `NodeId`、含边界或 root 源节点**（002 §6.2.1 同条、003 T2-10 判据列④）。**不改 001**：需求 §4.6.11 的「root 边界恒 `PortKind::Data`、子图内不得有 `Clock`/`Reset`/`Enable` 源节点」两条是硬约束，把 `Input`/`Output` 封进子图会留下悬空端口，把 root 的 `Clock` 源封走会让 `StimulusConfig` 的键指向一个已不在 root 的实例路径。决策是拒收而不是自动补齐：三条判据各钉一类，最后一类断 `Project` 逐字节不变。**已知窄口子随本版登记在 002 §7.8**：键迁移改 `removed_instance_keys` 的 `path` 前缀而不改其 `graph` 字段，要触发需「删实例→同名重建→再封装」三步，本批 15 条判据一条也没打到它——登记为代码事实、不写成结论，也不擅自补一条 `graph` 改写。
- **无头 harness 的修饰键只能经 `Event::ModifiersChanged` 注入，登记为 §14.1 C-14**（002 §14.1 C-14、`verilite-app/tests/common/mod.rs` 的 `frame_at` / `button_with` / `shift_click`）。**不改 001**：这是夹具约束不是产品语义。egui 0.36 的 `RawInput` **没有**全局修饰键字段（编译期即无该字段可写），全局 Shift 只能把 `Event::ModifiersChanged(Modifiers)` 插到该帧事件向量头部，指针事件自带的那份 `modifiers` 另算；**手势末尾必须再补一帧 `Modifiers::default()` 清态**，否则 Shift 漏进下一次普通点击，把「非 Shift 点击清组」这条判据由夹具自己洗掉——本轮的 Shift 多选判据正是先踩这个再补的清态帧。

- **双击进入的判据由画布自算，不用 egui 的双击计数**（002 §7.7 层次导航条、`verilite-app/src/ui/canvas.rs` 的 `DOUBLE_CLICK_WINDOW`）。**不改 001**：FR-GUI-12 只写「双击子模块进入」，没有规定判定式。`InputState::button_double_clicked()` 按**屏幕位移**累计点击次数、不看命中节点，在画布上会把「同一像素先后命中两个不同节点」算成一次双击，而 `NodeId` 是工程级计数器、跨图会碰撞，故判据取「同一个 `Submodule` 实例 + 两次按下间隔 < 0.3 s」。0.36 没把该时长开放成可配项（`Style::interaction` 无此字段），时长由 app 自带常量给出、无头测试引用同一个数而不抄一份。
- **换图帧必须清 `press` 与 `last_press`，写成实现约束而不是测试技巧**（002 §7.7 与 §14.1 C-8）。**不改 001**：不清的后果是进入子图后的第一次按下撞上刚离开那个节点的 id 而被当成双击；症状先在面板上出现——子图标题被多挂一个 `● ` galley，把所有按 `find_text` 精确定位的判据一起打红，看上去像测试坏了而不是状态泄漏。
- **导航链是视图状态，不进 `CommandHistory`；画布只交出「进入意图」**（002 §7.7、`ui/nav.rs`、`Canvas::take_enter()`）。**不改 001**：FR-GUI-12 的验收列只要求「进入 / 返回」。若把换图记成可撤销命令，撤销一次「返回」会把用户从正在编辑的子图里踢出去，并与「撤销只回滚图数据」的既有口径冲突；由此 `verilite-core` 的编辑命令零改动，阶段 2 的第八次交付仍然没有碰 core。
- **D-13 取「工程代际进 id」的出路并关闭，而它同时就是「返回后父图视口恢复」的机制**（002 §15 D-13、§14.1 C-11、`Canvas::reset_view()`）。**不改 001**：snarl 的视口状态挂在 `show()` 的 id 上，键改为 `verilite-canvas-{epoch}-{graph}` 后每张图天然隔离自己的缩放与平移，app 不必自存一份视口栈；v0.20 提出的「把 D-13 的决策期限提前到 T2-09 开工前」在本版兑现。随结论翻转一条判据（`a_replaced_project_keeps_the_previous_zoom` → `a_replaced_project_gets_a_fresh_viewport`）：**翻转的是断言方向，不是删判据**，条数不变。
- **无头夹具必须按真实帧率注入 `RawInput::time`**（002 §14.1 C-8 第 ④ 项）。**不改 001**：本轮把 harness 的帧步长从 1 秒/帧改回 1/60 秒/帧——1 秒/帧打红 `graphs_panel` 14 条既有判据里的 **13** 条与本版全部层次导航判据，根因是帧率而不是层次导航本身；时间还必须单调递增（`emath::History` 断言）。这条不写下来下一批还会踩。
- **「至少两层嵌套」拆成模型侧形状与 GUI 侧交互两份判据：形状归形状、交互归交互**（003 T2-09 判据列①—⑤、`verilite-tests/tests/t2_09_hierarchy.rs` **8** 条 + `verilite-app/tests/hierarchy_nav.rs` **10** 条 + `ui/nav.rs` 链操作单测 **5** 条）。**不改 001**：嵌套深度是导入产物里数得出来的属性（V2 三级链、V5 两级），不该靠 GUI 演一次来证明；GUI 侧只判走得动、走得回、回得到原来的取景。改任一侧都要复跑另一侧。
- **同级实例共用一张子图，故面包屑按 `GraphId` 截断、不引入实例路径**（002 §7.7、`t2_09_hierarchy.rs` 的 `sibling_instances_of_one_module_share_one_graph`）。**不改 001**：FR-GUI-12 说的是「面包屑返回」，没有要求区分同一模块的不同实例；V2 的四个 `full_adder` 实例在导入产物里本就指向同一张图（引用 4 条、去重 1 张），加实例路径会让导航链虚胖且没有对应的判据。
- **订正一处过期口径：002 §7.7「仿真回显」把「同一子图多次实例化时取哪一次实例的 net」写成「排阶段 1b」**（002 §7.7 同条）。**不改 001**：阶段 1b 早已交付而该事未做，照字面读会把 root-only 着色当成一条已兑现的承诺；本版改为明写**不随层次导航交付**，并登记该事现在**没有任务归属**——要么并入 T2-10（封装子模块）要么单开一条，不再以「排在阶段 1b」的名义悬空。
- **自动布局是 `verilite-core` 的纯函数，不进 `CommandHistory`：一次导入给整图位置，撤销粒度仍只由编辑命令承担**（002 §6.2.7 与 §6.4「`import` 的产物位置」条，003 T2-08 判据列）。**不改 001**：需求 FR-CG-08 只要求「导入后按拓扑层级生成初始位置」，从没写过它可不可撤销。决策：`auto_layout(&CircuitGraph) -> Vec<(NodeId, [f32; 2])>` 不取 `&mut`、不发诊断、不入撤销栈，`LayoutData` 的序列化形状与 §6.2.1 的位置写入口一字未动。**理由**：导入的唯一落点是 `EditorHandle::open_project`，那里本就整条重建历史——把一次导入拆成 N 条可撤销命令，只会让用户「撤销」进一个一半节点在层上、一半还叠在原点的中间态，而那个态没有任何需求条款要求可达；这不是新设豁免，是既有事实。**代价如实登记**：`LayoutData.positions` 自本版起有两个写入者（§7.7 本版已写明），只有编辑命令那一侧可撤销，「重新布局」没有可撤销的入口。
- **断环分三档退让，不在第一档就把 `Dff` 强拉到源列**（002 §6.2.7 分层条，003 T2-08 判据列④与 V5 行）。**不改 001**：需求 §4.6.10 的导入子集允许组合反馈（V3 的 `Dff.q → Add → Dff.d`、V4 的 `Dff.q → Concat → Slice → Dff.d`），002 §7.2 的 `delta_limit` 是仿真侧的收口，布局侧只能跟着容许、不能拒收。决策：① 只断指向边界 `Input` 的入边；② 定不了层才连指向 `Dff` 的入边一起断；③ 仍定不了层按 `NodeId` 最小者先断，保证兜底档必收敛。**为什么不一刀切断 `Dff`**：V1 / V2 / V5 的图全部无环、走 ① 就够，`Dff` 由此保住自己的拓扑列（V5 的 `v5_reg_slice` 实测落在第 1 列）；一刀切会把「时钟单元落在源列」这种与数据流不符的形状强加给无环图。判据④把「驱动列 < 消费列」的例外**逐条列名**（指向 `Input` 与指向 `Dff` 的入边），故「V5 不动用第 ② 档」是可断言的事实而不是风格偏好。
- **「布局合理」换成四条可断言的量，量槽位而不是量像素**（003 T2-08 判据列；001 需求 §4.1 的 FR-CG-08 行那句「分层，Input 最左、Output 最右；无节点重叠」逐字未改）。**不改 001**：换的是判据的落地形式，不是需求口径。决策：**① 全覆盖**（每个节点都拿到位置——「有环就漏排」是静默失败）、**② 无重叠**（同图任意两节点槽位按位互异）、**③ 边界归位**（`Input` 恒第 0 列、`Output` 恒最右列，位置恒为列间距整数倍、同列相邻行距恒等于行间距）、**④ 分层随数据流**，另加确定性一条。**为什么按位比 `to_bits()`**：`f32` 没有 `Eq`，为测尺寸再造一层包装不值当；同列分组要以列为键同理。**为什么量槽位**：节点真实包围盒要到绘制帧才存在，无头测试拿不到（002 §6.2.7 间距常量条）。两个间距常量 `LAYOUT_COLUMN_SPACING = 320.0` / `LAYOUT_ROW_SPACING = 160.0` 由此进入判据、被 core 公开导出，取值按 snarl 默认节点盒的最宽情形留白。
- **判据对五份夹具的全部图逐张跑，且勘查期的「12 份图」预设被探针证伪**（`assert_every_graph`，002 §13.4「导入后自动布局（T2-08）」行）。**不改 001**：这是观测口径不是新语义。预设「五份夹具共 12 份图」按「每模块一图」推出，一次性探针实测 **10** 份（V1 2 / V2 3 / V3 1 / V4 1 / V5 3，每图 4—18 个节点），差额来自 V2 的参数特化拆图。**为什么改成逐张跑**：按夹具挑图会让「挑剩的那张」静默通过，而分层算法的失败模式恰是漏排其中一张。文档只写实测的 10，判据表述成「全部图逐张」，故后续任务一旦拆出新图，判据面不必重写。
- **app 侧「画布重建」的等号判据被布局证伪，改判索引集合**（`verilite-app/tests/verilog_import.rs` 的 `importing_drops_the_sim_handle_and_rebuilds_the_canvas`）。**不改 001，也不改 002 §13.1**：原断言 `canvas.node_count() == 工程节点数` 在 T2-07 时代恒成立，只因为所有节点都叠在原点、一个不漏地挂进 snarl 索引；布局把节点铺到 0..640 的图空间之后视口裁剪生效，等号立刻被打破——那是判据在测错的东西，不是布局写坏了。决策：改判「挂载的节点 id 集合 ⊆ 新工程图里的节点集合」，即重建确实发生且没残留上一份工程的节点，挂载数量不再断言。同版新增 `importing_through_the_toolbar_lays_out_every_node` 走顶栏入口断全覆盖（app 侧 `verilog_import` 由 **6** 增至 **7** 条）。
- **D-13 由「现状登记」升级为「实测代价」，本版仍只登记不修，并把结论期限建议提前到 T2-09 开工前**（002 §15 D-13 行、`a_replaced_project_keeps_the_previous_zoom`）。**不改 001，也不在本版改码**：snarl 视口状态存在 egui memory 里、键是 `verilite-canvas-<graph>`（002 §14.1 C-11），换工程后 graph 仍是 0、id 不变，上一份缩放原样读回。T2-07 时代这条只是「不好看」；本版布局铺开之后实测残留 scale 3.0 下顶栏导入只挂载 **2 / 4** 个节点——**由「不好看」变「看不见」**。**决策仍是登记**：两条出路（给 id 追加随 `reset_view()` 自增的 epoch，要同步改 §14.1 C-11 的 id 口径；或在本文 §7.7 / §13.1 写明「缩放跨工程保留」是有意的）都超出「自动布局」的任务面，且 T2-09 的「返回后父图视口恢复」无论选哪条都要先结它，故把该条期限建议由「阶段 2 收尾（T2-12）前」提前到 **T2-09 开工前**。判据继续钉现状、不写成规定。
- **同版订正两处 check_doc 不门控的过期口径**（002 §7.6 末条「本阶段不做的事」、§6.4 末条「本阶段不产出的东西」）。**不改 001**：漂移一——§7.6 自 v0.30 起仍把 `import` 与 `check_all` 集成（T2-07）与自动布局（T2-08）列为两项「不做」，前者上一版已交付、本版两项都已交付，照字面读会以为阶段 2 还有两块空白；漂移二——§6.4 同段把自动布局写成「属 T2-08」的预告。**两条都属文档漂移而非实现偏离**，故记在 `Changed` 的级联里、不记成设计变更。002 §16.1 的 FR-CG-08 行仍写「§6.4 `import` → 自动布局」，本版按「状态列不是进度读数」的既有待办口径**不改该表**（见本节同名 Notes 条）。
- **003 文末总结段由「逐版累积复述」改为「本版事实 + K 系列读数块」，K7 计数随之下移**（003 文末总结；003 §18 的 K7 判定口径逐字未改）。**不改 001**：K7 数的是 003 行文里的节号引用，历史叙事每级联一版复述一次引用、计数就单调上涨——460（v0.13）经六版涨到 **700**（v0.19），而同期需求零改动，那个数已不再度量任何东西。决策：本版起总结段只写本版事实，逐版叙事由本文件 `Changed` 一节承载；K1 / K5 / K7 的字面模式（脚本按字面匹配）连同读数一起保留。**后果如实登记**：K7 由 **700** 变 **477**（001 135 → **88** / 002 375 → **261** / 003 190 → **128**），减少的 223 处全部是被删掉的复述，**属删减旧文本而非漏计**；K1—K6 与 v0.19 逐值相等。
- **`import` 收口后前端对外只剩 `import` / `ImportError` / `LoadedProject`，两份判据测试内移为 crate 内单测**（002 §6.1 crate 表、§6.4 在途接口段，003 §8.1 表后口径注）。**不改 001**：需求 FR-VF-01 / 02 / 07 的验收列只讲「打开 `.v` 得到工程与诊断」，没有一条要求 `parse` / `elaborate` 可被 crate 外调用；002 §6.4 自 T2-02 起写的「P0 公共接口只有 `import`」本就是对外承诺，T2-02 / T2-03 两条「在途接口」也都带着收口时点。决策：`verilite-frontend/src/lib.rs` 只留 `pub use import::{import, ImportError};` 与 `pub use verilite_core::LoadedProject;`，`ast` / `lex` / `span` / `parse` / `elaborate` 五模块降为 `mod`。**代价落在测试布局**：两个集成测试文件不能再访问私有模块，故内移为 `src/parse_tests.rs`（**50** 条）与 `src/elaborate_tests.rs`（**63** 条），用例逐字未删、frontend 侧计数仍 **113**，只是由「集成」变「单元」且净减 2 个套件；002 §13.4 与 003 §8.1 各加一条**表后口径注**指向内移后的路径，**不改写已验收的历史判据列**（003 §1.1 的「判据只增不减」口径，历史提法逐字保留）。
- **同一份保留名源文本因「有没有驱动」落到两个不同 `Err` 变体，故 T2-04 行设想的一条判据写成两条**（002 §15 D-12、§13.4「导入校验集成（T2-07）」行，003 T2-07 判据列③）。**不改 001**：需求 §4.6.10 只说保留名冲突要拒收，没规定从哪个入口拒收。实测：`module top(output clk); endmodule`（无驱动）在展开期先撞「`clk[0]` 无驱动却被读取」→ `ImportError::Elaborate` + `ParamInvalid` at `(1, 12)`；`module top(input a, output clk); assign clk = a;`（有驱动）才轮到 `check_all` → `ImportError::Validate` +「root boundary `clk` uses a reserved name」。决策：**两条都留、各断言自己的变体与文案**。由此 §7.6 那句「由加载校验按保留名拒收（T2-07 接入 `check_all`），展开期不重复拒收」**只在被驱动的形状上兑现**，无驱动那条用的是展开期的既有诊断、不构成重复拒收；002 的 §7.6 文本本版逐字未改，读那句要带着这条限定。`verilite-core` 本版零改动。
- **导入成功不等于零诊断：`Ok` 可以带 `MultiDriver` Warning**（002 §6.4 拒收门、§12.1 预写的判据行，003 T2-07 判据列②）。**不改 001**：需求 FR-VF-01 只写「导入后诊断在面板可见」，「只有含 `Severity::Error` 才整次拒收」是 002 §6.4 既有口径。决策：`assign y = a; assign y = b;` 走 `Ok`，断言诊断恰一条 `MultiDriver` `Warning` 且零 `Error`、面板显示「警告（1）」、工程真的被替换——原判据后半句「成功与失败路径的诊断由 app 汇入 Sink」由此在两侧各有断言。多驱动的编辑期可见性属 T2-11，本版不把它提前做成导入失败，也不擅自改 §12.1 那行的「多驱动样例 P1」与 T2-07 属 P0 之间的归属关系。
- **判据形状一律先跑一次性探针打真实 API、再写测试，本轮两条预设被证伪**（002 §15 D-12，003 T2-07 判据列③④）。**不改 001**：这不是口径问题而是观测问题。预设一见上一条；预设二是「`notgate y, a, b;` 会给展开期『操作数多于一个』」——门级原语在解析器里与模块实例化走同一个产生式、端口连接必须是圆括号列表，逗号形式在解析期就拒收，实测 `Parse` at `(2, 11)`。附带两条**成立而不改**的既有口径：`Parse` / `Elaborate` 的 `Err` 向量长度恒 **1**、`source.file` 是 basename。定位坐标 `(2, 11)` 与 `(1, 12)` 由探针取回后写死进断言，不写成「应指向 `module` 头」这类无法判定的措辞。
- **收口连带的死代码清理按「删 / 门」分野处理**（002 §6.4 同段）。**不改 001**：私有化之后 crate 外无人能调，留着 `pub fn` 就是无人使用的公开面，`-D warnings` 直接红。决策：**无消费方的直接删**——`Ident::new`、`Span::join`（`verilite-frontend/src/ast.rs` / `src/span.rs`）与 `Dir::Inout` 变体（`inout` 属 P2、解析器本来就拒收，留一个不可构造的枚举值只是给未来的漏网开门）；**判据仍在用的降可见性而不是删**——`elaborate::instance_paths` 与其辅助 `walk` 加 `#[cfg(test)]` 保留（T2-03 的层次判据靠它取实例路径）。
- **顶栏改两个路径框，用户可见状态收进 `ui::project::Paths`**（002 §5.2 导入入口、§13.1 GUI 骨架，003 T2-07 判据列⑤）。**不改 001**：需求 §4.6.1 只给「输入路径 + 按钮」的入口形状，没规定状态放哪。决策一：**工程 JSON 与 Verilog 各用一个框**——两者格式不同，共用一个框会让「打开工程」读到 `.v` 时报一条与用户意图无关的 JSON 解析错。决策二：`ui::project::show()` 的入参由 `&mut String` 换成 `&mut Paths` 而不是再平铺一个 `String`——该函数已有 6 个参数，加满 8 个会撞 clippy 的 `too_many_arguments`（上限 7）；`Paths` 是 app 侧私有结构，不进 002 §6.4 的公共接口表。
- **`ImportError::Io` 转 `DiagCode::Other` 是 §6.7 既有规定而非权宜；同版订正两处 check_doc 不门控的文档漂移**（002 §6.7 表、§16.2）。**不改 001**：需求 §7.8 的枚举里没有「文件读取失败」专用码，`Other` 是 002 §6.7 本来就写的那一行。漂移一：§6.7 的 `ImportError::Elaborate` 行 DiagCode 原写 `Other`，与同文档 §6.4「三类自带 `Vec<Diagnostic>`、app 直接汇入」自相矛盾，并被实测证伪（展开诊断带的是 `ParamInvalid`）——按实测改为「携带原 `DiagCode`」。漂移二：§16.2「本文档版本」自 v0.29 起仍写 v0.28，是上一版级联漏改的那一格。**两条都属文档漂移而非实现偏离**，故记在 `Changed` 而不是记成设计变更。
- **002 §9.2 的五条「check_doc.py 可校验」约束仍是零实现，本版按续登处理、不写成新增待办**（002 §9.2 / §13.4 尾句，本节 Notes）。**不改 001**：断言集现为 A 系列 **16** 条 + K 系列 **7** 条 = **23 条**，`check_doc.py` 读 002 只有三处用途（收集 `R-xx` 行、K7 的标题集、末尾打印版本号），`sec_text('6.7')` / `sec_text('9.2')` / `ImportError` / `Vec<Diagnostic>` 在脚本里全文零命中。决策：`import` 落地后这五条的校验对象第一次全部可达，但**补成断言要同时改需求 FR-TEST-01 的「23 条」口径，属功能需求变更**，不在「功能需求零改动」的授权范围内，故本版只恢复登记句——该句最后出现在 002 v0.22 段的本文段里，v0.23~v0.29 七版逐级写丢，读者按当前版本读会以为这五条已被门禁覆盖。**「23 条全绿」不等于诊断管线口径被机器看住**。
- **需求 §9.3.2 的三个导入拒收点，`SourceNodeNotRoot` 与 `PrimaryClockConflict` 两种形状从 `.v` 到不了**（002 §15 **D-12**，期限阶段 2 收尾前）。**不改 001**：决策是**登记而不补形状**。子图里的 `always @(posedge clk)` 只建 `Dff`、`Clock` 源节点只落 root，故「子图含 Clock」在导入侧不可达；`input clk, input clock` 的两个 Clock 源都在 root，而 primary 按需求 FR-VF-11 只给端口声明顺序的第一个，故「双 primary」也不可寻址——两种形状实测均为 **Ok + 0 诊断**。两条码在 `check_all` 里都活着，core 单测用手工构造的 `Project` 各测两条（`check_all` 与 `check_incremental` 各一），缺的只是「哪个入口能给出那个形状」。触发入口待作者勘定：或归编辑期 GUI 连接 / JSON 载入，或由 T2-11 / T2-12 覆盖。**「验收列只增不减」钉的是需求 §4 的 FR 行、不钉 §9.3.2**，改它仍越过授权范围。
- **换工程不重置画布缩放：本版只登记为 D-13，并用一条判据钉住现状而不写成规定**（002 §15 **D-13**、`verilite-app/tests/verilog_import.rs` 的 `a_replaced_project_keeps_the_previous_zoom`）。**不改 001，也不在本版改码**：`Canvas::reset_view()` 重建 `Snarl` 与 `transform`，但 snarl 的视口状态存在 egui memory 里、键是 `verilite-canvas-<graph>`（002 §14.1 C-11「每图一个 `show()` id」）；换工程后 graph 仍是 0、id 不变，上一份缩放被原样读回，于是 `ui::project::open()` 注释里的「画布视图一起重建」只对句柄与 snarl 索引成立。决策：**不在 T2-07 里改 `reset_view()`**——出路两条（给 id 追加随 `reset_view()` 自增的 epoch，要同步改 §14.1 C-11 的 id 口径；或在 §7.7 与 §13.1 写明「缩放跨工程保留」是有意的）都超出「导入校验集成」的范围，留给 T2-12 前定夺。
- **宽度适配只作用于表达式源，实例输出连接仍出 `WidthMismatch`**（002 §7.6 新增「宽度适配与 Resize 插入（T2-06 已交付）」条，003 T2-06 判据列④）。**不涉需求 §10 的 OQ 行，也不改 001**：需求 §4.6.4 的位宽表与「LHS→RHS 位宽回传」讲的都是表达式，FR-VF-10 的验收列只点名 V2 与 `assign c[8:0]=a[7:0]+b[7:0]`，没有一条要求适配层次输出边界。决策：**实例输入连接走 `operand` 故自动适配；实例输出连接接的是信号名或位选，子图端口位宽与父图目标位宽都由声明定死、两侧都不是表达式上下文，故仍拒收**，文案改为「子模块输出端口 … 输出侧不做宽度适配」。这是显式窄读而不是遗漏——若作者要求输出侧也适配，属功能需求变更、须先改 001，不在「功能需求零改动」的授权范围内。
- **`Resize` 的输入端口位宽由调用方改写，`port_specs` 表本身不动**（002 §7.6 同条）。**不改 001**：设计 §6.2.1 的 `port_specs` 把 `Not | LogicNot | Slice | Resize` 放在同一分支，`Resize` 输入硬编码为 `(1, *target_width)`（`verilite-core/src/editor.rs:473`），而该节已登记「调用方只可改写 `width`」。决策：**插入时按真实源位宽改写 `specs[0].width`**（与 `Slice` 同一手法），否则 `check_wire` 判输入位宽不匹配；**不改 core 的表**，故 `verilite-core` 本版零改动。第二条约束同源：待适配的源可能是线网别名或位选视图，故输入必须走 `push_pending` 而不是直接建线，交给第二遍的 `wire_runs` 先按需插 `Slice`——`assign y[7:0] = a[3:0];`（`a` 为 8 位）由此得到 `Slice`(8→4) + `Resize`(4→8) 两级。
- **DFF 归一化是复核项而非新增项，任务标题不改**（003 T2-06 判据列⑥）。**不改 001，也不改 003 的任务标题**：T2-06 标题前半「DFF 归一化（`reset_value == init ⇒ None`）」**早在 T2-03（`face4b1`）就已实现**——用 `git show face4b1:verilite-frontend/src/elaborate.rs` 复核，该版第 1368 行即有 `if rv != init { reset_value = Some(rv); }`。决策：**不重写已正确的代码**，本版真正升级的是「V3 从 0 起跑」——由结构断言（`reset_value` 为 `None`）升级为仿真断言（第 0 周期 `q=0`，FR-VF-09 验收列原文）；标题与代码现状的偏差写进判据列，遵守 003 §1.1 的「任务标题不改」口径。
- **跨 crate 的导入→降级→仿真验收落 `verilite-tests`，不给 `verilite-frontend` 加 sim 的 dev-dependency**（003 T2-06 判据列⑦）。**不改 001**：FR-VF-10 的验收要「进位正确」，必须真跑仿真，而 frontend 只依赖 core。决策：新增 `verilite-tests/tests/t2_06_resize.rs`（该 crate 已同时依赖 core / sim / frontend / emit），**零新增依赖**、`Cargo.lock` 仍 **314 packages**，依赖图与上一版逐字相同。
- **V2 的位宽缺口判据由「应当失败」翻转为「插出 Resize」**（002 §12.1 elaborate 行与 §13.4 T2-03 行加时点限定，003 T2-06 判据列⑦）。**不改 001**：FR-VF-10 的措辞零改动，翻转的是 002 里那条**临时拒收锚点**——T2-03 交付时明写「V2 在 T2-06 交付前应当失败」，本版 T2-06 已交付，该句必须加时点限定否则与 §12.1 自相矛盾。决策：§13.4 的 T2-03 行保留历史事实并标「该拒收已随 T2-06 翻转」，§12.1 改为「V1—V5 五份样例全部展开」，`elaborate_err` 辅助函数随之删除。**V1—V5 五份夹具由此首次全部展开通过**。
- **删除 002 §12.1 遗留的 `frontend::infer` 行**（T2-05 的文档漏删，本版补）。**不改 001**：T2-05 已显式取消 `infer` 模块并把覆盖面并入 `elaborate` 行，但 §12.1 的单元测试表里仍留着一行 `frontend::infer`（root/子模块 PortKind 推断，阶段 2，T2-05），指向一个不存在的模块。决策：删行，不另设模块。

- **子图边界 `PortKind` 按用法推断；Clock 那条的规范落点是 FR-VF-11 的验收列，不是需求 §4.6.11 的算法列表**（002 §7.6 新增「子图边界 PortKind 推断（T2-05 已交付）」条，§6.4 在途接口段的「本阶段不产出的东西」随之更正）。**不涉需求 §10 的 OQ 行，也不改 001**：需求 §4.6.11 的推断算法只枚举了 **Reset / Enable / Output 三条，没有列 Clock**——它写的是「出现在 `always` 敏感列表 ⇒ Clock」这类语义的其中两半，Clock 半边落在 **FR-VF-11 的验收列**（「V5 子模块 clk 推断为 Clock 边界」）与 003 T2-05 的任务文本、V5 夹具注释里。决策：**按 FR-VF-11 验收列实现 Clock 推断**，并把「§4.6.11 未枚举 Clock」这一缺口原样登记在设计 §7.6 新增条，**不擅自往需求文档补一行**——补进去等于替需求定义新的导入语义，超出「功能需求零改动」的授权范围。同条另钉三条：Reset 由 `if (p) q <= C; else q <= d;` 的条件信号推断（C 为常量由「`always` → `Dff`」条保证）；Output 由驱动它的边界 Input **纯直通**传递，「纯直通」的操作化判据是**每 bit 恰一个驱动、全部解析到同一个边界 Input、位号逐位对齐**，多驱动 / 位序重排 / 中间夹任何运算节点都落在「否则 `Data`」里；root 边界恒 `Data`、子图内仍不得出现三类源节点（需求 §4.6.11 的两条约束逐字保持）。
- **推断结果同时写边界节点的 `params` 与其端口 `kind` 两处，且时点在「本图并入图集之前」**（002 §7.6 同条）。**不改 001**：决策一——**两处一起改**。002 §6.2.2 `check_submodule_port` 比的是端口、需求 §7.5.2 兼容矩阵读的也是端口，而 `port_specs` 读的是 `params`，只改一处必然让其中一侧读到旧值。决策二——**推断在 `connect_pending` 之后、本图并入 `shared.graphs` 之前一次定稿**。**理由**：父图 `Submodule` 的端口形状由 002 §6.2.1 `port_specs` **从子图边界节点读**，子图先定稿则父图建实例时读到的已是推断后的 kind，需求 §4.6.11「父图 Submodule 节点对应端口 PortKind 由子图边界节点决定」**自动成立、无需第二处同步代码**；反过来若先并入再推断，就必须额外写一处「回改所有父图实例端口」的逻辑并处理多层嵌套。这是实现暴露出的顺序自由度，不是新语义。
- **「不可唯一推断」取窄读：只有互相竞争的正向推断才出 `ParamInvalid`**（002 §7.6 同条，003 T2-05 判据列⑤）。**不改 001**：需求 §4.6.11 只写「不可唯一推断时导出器必须报 `ParamInvalid`，不得静默落 `Data`」，没界定「不可唯一」的外延。决策：**三条边界**——①同一端口既在 `always` 敏感列表里又是复位条件（Clock 与 Reset 竞争）即拒收，消息**逐条回显识别提示与各自的 `file:line:column`**，另附边界声明处定位；②**同一种 kind 被用到多次不算竞争**（`clk` 同时进两个 `always` 的敏感列表仍是唯一 Clock）；③**把时钟当数据读不算竞争推断**——它由需求 §7.5.2 兼容矩阵在 `validate` 侧拒收，展开期不重复判。**理由**：把 ② 也算竞争会让正常写法被判死；把 ③ 也算竞争则同一件事在两处各报一次，而 002 §9.2 的生产者与严重级表并没有给展开期分配这一条。
- **原计划的 `infer` 模块取消，端口推断落在 `elaborate` 内**（002 §6.1 概览行、§6.4 模块划分与在途接口段、§13.1 职责表同步）。**不涉需求 §10 的 OQ 行，也不改 001**：002 有三处把端口推断挂在一个独立 `infer` 模块名下（「`infer` 模块的 `InferredPort`/`infer_*` 在阶段 2 定义与实现，P0 签名不引用」）。决策：**取消该模块**，推断实现为 `Build::infer_boundary_kinds`，`InferredPort` / `infer_*` 不出现。**理由**：①这两个名字在 001 / 002 从未有过任何签名定义，原文本身就写「P0 签名不引用」，它们是没有内容的占位；②推断需要 `Build` 的私有网表驱动表与 `always` 用法证据两张中间结构，抽成独立模块要么把这些内部结构提为公开面（扩大 002 §6.4 承诺的在途接口范围），要么在模块边界上有损重建证据、再重建一遍建图逻辑；③推断与建图共享同一份 `Span` 定位，拒收消息里的识别提示直接来自建图期登记的用法证据。**为此顺带更正 §13.1 一处旧表述**：frontend 职责行原写「`Ast`/`InferredPort` 定义与实现」，现改为「`Ast` 定义与实现（端口推断落在 `elaborate`，不设 `InferredPort`）」——`Ast` 的落点上一版已更正到 `ast`，这次是把同半句的 `InferredPort` 一并摘掉。
- **FR-VF-11 的 Enable 推断分支在 P0 导入侧不可达，本版不写这段死代码**（002 §7.6 同条，003 T2-05 判据列⑥）。**不改 001**：需求 §4.6.10 的关键约束把 P0 导入只认的 DFF 形状闭集限死在 4 种（`{posedge/negedge} × {None/Sync} × {enable:false}`），异步复位与 enable 的导入排 P1；于是 `if (p) q <= d;` 在 `always` 映射处先出 `UnsupportedSyntax`，**根本走不到 Enable 推断**。决策：**不实现该分支**，改由一条判据专门钉住「子图里的 enable 形状仍出 `UnsupportedSyntax`」，把「写不出来」变成可断言的事实而不是没测到的空隙。需求 §4.6.11 给导出器的义务（子图含 Enable 边界而 Enable 导入能力未交付时，导出报 `ParamInvalid`）由此**归 003 T3-05**（阶段 3），不在阶段 2 冒充已交付。**Enable 边界仍可由画布编辑产生**，本版只是导入侧推不出来。
- **新登记一处编辑器缺口：`set_params` 改子图边界 `PortKind` 后不重同步父图 `Submodule` 端口**（本版只登记，不改码）。**不涉需求 §10 的 OQ 行，也不改 001**：`GraphEditor::set_params`（`verilite-core/src/editor.rs:1165`）按 `port_specs` 重建的只有目标节点自己的端口，`Change::ParamsSet` 只在 `validate` 侧被消费；而 002 §6.2.2 `check_submodule_port` 要求父图实例端口与子图边界逐项相等，故用户在属性面板手工改一个子图边界的 `PortKind` 之后会看到一条父图端口不一致的 Error。**导入路径不受影响**——推断在并入图集前定稿，父图端口由 `port_specs` 一次性读对（见上两条）。决策：**不在 T2-05 里顺手改 `verilite-core`**。理由：这属编辑期语义、与本轮的导入侧推断是两件事，且修法（在 `set_params` 里反查引用该子图的所有父图并重建其实例端口）会牵动撤销栈的 `Change` 形状，归属任务待作者定；登记为待办比夹带改动更符合「一个任务一次收口」的本文件口径。
- **root 保留名 `input` 端口建源节点而不是边界，识别集复用 `naming::is_reserved`**（002 §7.6 新增「root 端口名识别与 primary 置位」条，§6.4 在途接口段末条同步更正）。**不涉需求 §10 的 OQ 行，也不改 001**：需求 FR-VF-11 只给识别集与 primary 归属，§4.6.11 只给「root 边界恒 Data」「子图内不得有源节点」两条约束，没有写「识别命中后建什么节点」。决策：**命中者建 `NodeKind::Clock`/`Reset`/`Enable` 源节点**（参数 `PrimitiveParams::None`、单个 1 位 `Out` 端口），不建 `Input{Boundary{port_kind}}`。**理由**：两条约束合起来只留这一个解——若建成非 Data 的 root 边界，§4.6.11 的「root 强制 Data」与 002 §6.2.2 `check_boundary` 的既有拒收会立刻判 Error；若建成 Data 边界，`Dff.clk` 的 Clock kind 又与兼容矩阵（需求 §7.5.2）的 Data→Clock ❌ 相撞，T2-03 正是靠逐条列名的豁免把这个矛盾挂账到 T2-04 的。识别集**不另写名单**：需求 §7.7 规则三的保留名集与 FR-VF-11 的识别集是同一批 12 个名字，故实现先调 `naming::is_reserved` 做门禁再按前缀分类，避免两处名单漂移。
- **三类不识别形状的归属与一条新拒收**（002 §7.6 同条）。**不改 001**。决策一：**`output` 端口不参与识别**——需求 §4.6.10 把三类源导出为顶层 `input`，故 `output clk` 仍是 Data 边界，由**加载校验**按保留名拒收（需求 §7.7 规则三列的三处拒绝点之一），展开期不重复拒收，T2-07 接入 `check_all` 后自然生效；本版有一条判据专门断言 `check_all` 恰出这一条 `ParamInvalid`。决策二：**子图同名端口不识别**，`v5_reg_slice.clk` 仍是 `Boundary{Data}`，按用法推断属 T2-05。决策三：**root 保留名 `input` 声明位宽不是 1 即出 `ParamInvalid`**（`input [3:0] clk`），点名 FR-VF-11 与「源节点恒 1 位」。**理由**：源节点按端口形状表恒 1 位，静默取 bit 0 会把 4 位时钟总线悄悄截成 1 位，属需求 FR-VF-01「拒收即报错，不静默降级」的同一条口径；需求没有给多位时钟源任何语义，故不猜。决策四：**极性不从名字推断**——`nrst`/`resetn` 只决定 `PortKind`，`active_low` 一律默认 `false`，由用户在激励面板改（需求 FR-GUI-22）。**理由**：需求 §4.6.9 只给 Reset 默认值公式 `active_low ? 1 : 0`，没给 `active_low` 的推断规则；而 `if (!rst_n)` 这类取反条件在 T2-03 的 `always` 口径里本就拒收（复位条件必须是单个信号名），故源码里根本没有可据以推断极性的形状。
- **primary 归属以端口表顺序为准，激励键为 `InstancePath::root(节点名)`**（002 §7.6 同条，003 T2-04 判据列③④）。**不涉需求 §10 的 OQ 行，也不改 001**：OQ-61 已关闭为「FR-VF-11 primary 归属按模块端口声明顺序」，但「声明顺序」在非 ANSI 端口风格下有两个候选——端口表 `(clk_1, clk, y)` 的顺序与体内 `input clk; input clk_1;` 的顺序。决策：**以端口表顺序为准**，即 `collect_ports` 的输出顺序（ANSI 按头内声明序，非 ANSI 按端口表列名序），实现按该顺序 `enumerate`、`i == 0` 即 primary。**理由**：端口表是模块对外的契约面，体内声明只是补方向与位宽；且 `naming::emission_order` 的导出顺序把 primary 排第一，两侧同源才不会导出后 primary 漂移。激励默认值按需求 §4.6.7 / §4.6.9：`Clock` = `{period_cycles:1, primary, running:true}`、`Reset` = `{active_low:false, value:Zero}`、`Enable` = `{value:One}`；`stimulus.inputs` **仍为空**——Input 的待生效值属需求 §4.6.1 的编辑期语义，导入侧不猜初值。
- **端口形状表 `port_specs` / `PortSpec` 由 crate 内提为公开，入参由 `&Project` 改为图集**（002 §6.2.1 新增「端口形状表」段，§6.1 概览行同步）。**不涉需求 §10 的 OQ 行，也不改 001**：需求 FR-VF-03 只要求「层次经 `SubmoduleRef` 保留」，没有规定端口形状表由谁持有；002 §6.2.1 此前把 `port_specs` 写成编辑 API 的私有实现，而 T2-03 的 `elaborate` 建实例端口时必须用同一张表。决策：**公开为唯一定义处**，`GraphEditor` 的 `add_node` / `set_params` / `instantiate_submodule` 与 frontend 的 `elaborate` 共用，端口名仍由 002 §6.2.5 `naming::node_port_name` 生成。**理由**：002 §6.2.2 的 `check_submodule_port` 要逐项比对父图实例端口与子图边界，两侧若各写一份形状表，校验就退化成自说自话。**入参为什么是图集而不是 `&Project`**：`Submodule` 的端口来自子图边界，而 `elaborate` 建图期间子图尚未并入 `Project`，故只依赖它真正读的那一份数据（`&HashMap<GraphId, CircuitGraph>`），建图顺序因此是先子图后父图。**调用方只可改写 `width`**，名字 / 方向 / 槽位顺序一律以本表为准。`GraphEditor` 三处调用同步改传 `&self.project.graphs`，**编辑语义零改动**。
- **参数特化的图名规则与「位宽不等一律拒收」两条口径由实现钉死**（002 §7.6 新增「展开口径」九条）。**不改 001**：需求 FR-VF-03 / FR-VF-10 的措辞零改动，本版补的是 002 里没写的实施口径。决策一：**图的身份 = 模块名 + 特化环境**，环境只存与默认值不同的参数，故默认实例化的图名就是模块名、相同环境共用一张子图；不同环境各占一张，图名 `模块名#参数名=值,…`（按参数名排序）。**理由**：002 §6.2.2 把重名图判 Error，而同一模块的不同特化必须各占一张图；`#` 与 `=` 都不是合法标识符字符，故特化名不可能与任何模块名相撞。决策二：**位宽不等一律出 `WidthMismatch` 并点名「需要插入 Resize（属 T2-06 / FR-VF-10）」**，不静默截断也不静默补零。**理由**：002 §7.6 原「关键决策」写「Resize 插入按位宽判 mode」，但 Resize 属 T2-06；在 T2-06 之前静默对齐位宽会让 V2 假装通过，而需求 §9.1.2 的 V2 正是要在 T2-06 交付后才展开成功的样例。故 V2 的 `assign` 缺口（源 4 位、目标 8 位）在本版是**应当失败**的判据锚点。同段另钉七条：顶层判定（从未被实例化的模块，零个或多个都出 `Other`，模块名重复定义同样拒收）、两遍建图（前向引用；隐式 1 位 wire；无驱动却被读到出 `ParamInvalid` 而非静默接 Z）、参数替换（按上下文位宽折叠成常量，参数不能作赋值目标）、门级原语降级（`buf` 零节点别名、`nand`/`nor`/`xnor` 两节点、扇入不合形状即 `UnsupportedSyntax`）、表达式→节点树（比较类输出恒 1 位、三元 `b→in0`/`a→in1`、`Slice` 取源信号真实位宽、`Concat` 的 `in0` 在最高位侧）、`always`→`Dff`（四种 `UnsupportedSyntax` 形状 + 需求 §4.6.10 归一化 + `init` 取端口声明与体内 `reg` 声明两处初值的并）、多驱动不仲裁（保留为多条 wire，仲裁在仿真期、Warning 在编辑期，002 §9.2 逐字未改）。
- **已交付的 XL 按单一 ID 记账，不追溯补发子任务 ID**（003 §2.3 增「执行状态」注、§17.3 第 5 项更正、T2-03 行复杂度格改注）。**不涉需求 §10 的 OQ 行，也不改 001**：003 §2.3 的「XL 必须二次拆分并替换为子任务 ID」是任务表自己的记账规则，不是需求条款。决策：**T1a-03 与 T2-03 均已按单一 ID 交付**（T2-03 按 a—d 四步：core 端口形状公开 + 两遍建图 + 参数替换 / 线网与数据路径映射 / 层次保留与实例路径 / 判据测试与文档级联），**本版如实登记这与 §2.3 字面要求不符，但不追溯补发 ID**。**理由**：补发会同时改 K1 的任务数与依赖边、K2 的逐行工时、K4 的六图边集、K5 的两条关键路径与 6 个里程碑、K6 的 A/B 分配，须整轮重算，而交付事实已经成立、重算只改记账不改事实。故 003 §4.1 / §13 / §17.2 仍按 4.0 天占位记这两个任务，**该 8.0 天占位是已知偏差、不是承诺依据**；16.0 天 XL 占位总额与「不作承诺依据」的限定逐字保留，仍待拆分的只剩 **T3-02 / T3-09**（阶段 3 开工前）。复杂度格由「**XL**（需二次拆分）」改为「**XL**（已交付；按 a—d 四步执行，未发子 ID）」——`check_doc.py` 只取括号前的 token，故 K1 分级判定与 K2 占位工时逐值不变。
- **`parse` 作为阶段 2 的在途公开接口先落地**（002 §6.4 新增一段，§6.1 概览行同步）。**不涉需求 §10 的 OQ 行，也不改 001**：002 §6.4 原句「P0 公共接口只有 `import`」与 T2-02 的实现需求相冲——`elaborate` 与集成测试都要拿到语法树，而 `import` 是 T2-07 的交付面。决策：**该句逐字保留**，另立「阶段 2 的在途接口」段写明 `pub fn parse(source: &Source) -> Result<Ast, Vec<Diagnostic>>` 与 `ast` / `lex` / `span` / `parse` 四个模块只在本阶段公开，**T2-07 交付 `import` 后降为 crate 内可见收口**；对外承诺不因在途状态而改写。**同一节顺带更正一处旧口径**：`Ast` 原挂在 `infer` 名下，实际语法树先于端口推断存在，现落 `ast`，`infer` 只承载 `InferredPort` / `infer_*`（T2-05）——这是实现暴露出的文档错误，不是重划职责。**不新增第三方依赖**：`Cargo.lock` 仍 314 packages，自写子集的代价兑现在源码里（`verilite-frontend/src` 共 2124 行：`ast` 308 / `lex` 529 / `parse` 1200 / `span` 81 / `lib` 6），不在依赖树里。
- **两个 `DiagCode` 的划分口径由实现钉死**（002 §6.4 新段；§9.2 生产者列与严重级逐字未改）。**不改 001**：需求 §7.8 的枚举里 `ParseError` 与 `UnsupportedSyntax` 一直都在，002 §9.2 也只写了生产者，从没写过「什么时候用哪个」——于是 `always @(*)` 这一句既可当语法错报、也可当子集外报，两种写法都「合规」。决策：**不是合法 Verilog 才 `ParseError`**（期望 token 不匹配、缺 `;`、非法字符、注释未闭合、空文件），**合法 Verilog 但不在导入子集内一律 `UnsupportedSyntax`**。同节另钉两条 P0 口径：一次只报第一条（不做错误恢复、不跳过续扫，故失败时诊断向量的长度恒为 1）；`Diagnostic.source` 必填且 message 内嵌「（文件:行:列）」并附该行原文，偏移→行 / 列由 `Source` 的行首偏移表现算，解析期只携带字节偏移。
- **`begin` / `end` 按等价拼写接受，形状判据不放宽**（002 §7.6 新增三段）。**不改 001**：需求 FR-VF-02 只放行两种 `always` 形状、没有提 `begin`，而 §9.1.2 的 V3 / V4 写成 `begin` 包裹才是常规 Verilog。决策：**`begin` / `end` 只包住恰好一条语句时接受，多于一条即拒收**，且解析结果与不写它时逐字相同——**等价的是拼写，不是文法扩张**。同节另写「**解析不做推断**」：`if` / `else` 两支各写了哪条赋值分开存，复位还是使能由 elaborate 按需求 FR-VF-11 判；理由是需求 §4.6.10 的归一化规则要求同时持有声明与 `always` 体，解析阶段手里只有一半信息。
- **V4 夹具的复位常量改回与声明初值一致**（`verilite-tests/fixtures/verilog/V4_shift8.v`，文档语义零改动）。**不改 001**：原夹具复位分支写 `8'b11111111`、声明初值写 `8'b00000000`，而需求 FR-VF-02 明写「复位分支常量必须等于声明初值，否则报 `DffParamsInvalid`」——照原样 V4 只能当报错样例用，不是 §9.1.2 定义的通过样例。决策：**夹具改成全零**，「复位值不一致」的反例留给阶段 2 验收时另写故意写坏的样例，不占用 §9.1.2 的编号面。
- **阶段 2 的 Verilog 前端技术路线定为「自写最简子集解析」**（002 §7.6 与新增 §14.2，§15 的 D-02 随之关闭）。**不涉需求 §10 的 OQ 行，也不改 001**：FR-VF-01 / 02 / 03 与 §9.1.2 的子集口径零改动，本版只是把 002 里挂了三个版本的选型占位（「D-02：阶段 2 开工前 spike 决定」）换成结论。决策依据是两条独立证据：① `sverilogparse` 的模块 AST 只有 `ports / defs / assigns / cells` 四个字段，需求 V2 / V3 / V5 与 FR-VF-02 要的 `always @(posedge clk)` 在其中没有落点——不是解析得差，是解析结果表达不出来；② 该 crate 在本机不可构建：加为 `verilite-frontend` 的 dev-dependency 拉入 19 个包，构建止于其依赖 `stacker` 的 build script，C 工具链把它的 C 源读成密文（C4819 加 C2059 / C2018 / C3872）。**由此派生一条比 R-02 宽得多的环境约束，已登记在 002 §14.2**：任何带 C 构建步骤的依赖在本机一律构建失败；现有依赖树全为纯 Rust，不受影响，但后续新增依赖（含 parser generator 一族的 `pest`）须把它当硬门槛，003 §16 的缓冲策略从此不能再假设「换第三方 parser」这条路可用。**spike 没做完的一半如实登记**：「该 crate 遇到 `always` 究竟给什么错误」无实测数据，按需求 §9.1.2 写的 V1—V5 加故意写坏样例的夹具从未执行成功、已随本版删除，结论不冒充解析实验。
- **阶段 1b 的「参数可编辑」判据收窄为可判定形态**（002 §13.3 与 003 T1b-02 同时改口）。**不涉需求 §10 的 OQ 行，也不改 001**：需求 FR-GUI-21 的措辞是「9 种可拖出、渲染、编辑」，没有把「端口位宽可编辑」写成验收面，所以本版修正的是**判据的落地形式**而非需求口径。决策：**改名与画布编辑算兑现，端口位宽编辑不算**——9 种 P1 运算节点的参数恒 `PrimitiveParams::None`，属性面板据此显示「该类型无可编辑参数」；002 §6.2.1 的编辑器接口没有位宽写入入口，编辑期这 9 种节点的端口一律 1 bit，net 位宽由降级并查集取成员端口最大值（002 §6.2.3）。**理由**：照字面判「参数可编辑」在本版既无可编辑的参数也无可观测的判据，写成已完成即谎报；收窄后三项（拖出留画布 / 渲染标题与引脚 / 类型行 + 改名持久化）全部有测试对应。两处由此暴露的缺口——`ResizeMode::SignExtend` 属需求 §4.6.4 的 P1 而 003 无任务交付它、端口位宽编辑同样无任务——**登记为待办，不擅自扩任务表**（新增任务行会同时改 003 的 K1 / K2 / K4 / K5 与里程碑，须整轮重算）。
- **控制栏补第七只按钮「丢弃修改」**（002 §7.7 与 003 T1a-08 的入口清单都漏了它）。**不涉需求 §10 的 OQ 行，也不改 001**：需求 §4.6.2 明写 pending 态「提供「应用修改」/「丢弃修改」」，FR-GUI-09 那份清单是列举而非穷尽，两处不一致时以显式条款为准。决策：**入口补在控制栏，置灰门取 `is_pending()`，`discard` 只回退编辑**，句柄、仿真时间与波形标记都不动；**不新增判据**——其验收归 003 T1a-11 已有的「`discard` 恢复快照」一项。落点 002 v0.22 §7.7 / §6.6 / §13.2、003 v0.11 T1a-08 行；测试落点 `sim_panel::discarding_restores_the_applied_project_and_leaves_the_sim_alone`。
- **阶段 1a 的「Icarus 对照」改由入库 golden 表承担**（本机跑不了 Icarus）。**不改 001**：需求 §9.4 的 R-03 缓解项写的是「golden 对照」，未强制在本机执行 Icarus。决策：**golden 表是基准**——表与定义它的 Icarus testbench 同时入库，比对连沿间隔一起判；**跑 testbench 做交叉核对列外部待办**（开发机无 iverilog，WSL 建不起实例，podman machine 未启动）；表若被证伪须按 testbench 重新生成，仿真与表不一致则改内核对齐 IEEE 1364，**不得改表迁就仿真结果**。落点 002 v0.22 §12.2 / §12.3 / §13.2、003 v0.11 T1a-11 行。
- **002 §15 的 D-11 已结论**（rebuild 时 Input 的「待生效值」如何保留）。**不涉需求 §10 的 OQ 行**——D 系列是 `docs/002_design.md` §15 自己的编号，不是需求 OQ，故本段不触发 A7 反向。决策：**不携带旧内核队列，按新网表的 `FlatNetlist.stimulus` 重新排队**。**理由**：排队值是激励的派生态（`eval::seed` 按 `NodeStimulus::Input` 现算，排队期间该 net 取 Z），而「应用修改」前面板写的正是 `Project.stimulus`，携带旧队列会把用户刚写入的目标值盖掉；需求 §4.6.2「Input 保留待生效值」按此解释，**文字零改动**。落点 002 v0.21 §5.7 / §6.3 / §15。
- **003 §12 的 OQ 门 ② 已结论**（`run_cycles` 超上限处置）。**不涉需求 §10 的 OQ 行**——门 ① — ④ 是 `003_tasks.md` 自己的编号，不是需求 OQ，故本段不触发 A7 反向。决策：**超上限 = 整次请求拒绝** `Err(StepError::RunCyclesLimitExceeded { requested: u64, max: u64 })`，**不钳制**、不推进任何一步、不改 `pending_remaining`；上限只判**单次请求的 n**，不与历史已推进步数累计。**理由**：静默把 n 钳到 max 会使 GUI 显示的「运行 N」与实际推进步数不符；口径与 `DeltaLimitExceeded` 同构（§7.2「超限事件不应用到网上」）。落点 002 v0.18 §6.6 / §4.10。
- **同版顺带修一处既有缺陷**：§7.7 / §8.1 的 `min(M, remaining)` 两侧原本单位不同（M 记「事件数」、remaining 记「周期数」），不可比较；本版把 M 的计量单位统一为**一次 `step_*` 调用 = 一步**，并使 M 成为 `SimHandle` 的 `frame_budget` 字段。
- **为让「剩余跨帧保留」可判定而补的接口**：`advance_run()`（跨帧续跑入口，无进行中的运行时返回 `Ok(StepOutcome::empty())` 且不报错）、`pending_cycles()`（剩余步数只读读数）。002 v0.17 只写了「剩余跨帧保留」，既无续跑入口也无读数，属真实接口缺口。

### Changed
- **002 v1.04 → v1.05**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：属性草稿原子提交版。§6.2.1 增 `update_node` 语义，§7.1 增 `UpdateNode` 命令与正反快照，§12.5 / §13.6 与文末同步 **763 passed**。外部验收门不变。**001 零改动，未新增第三方依赖。**
- **003 v0.93 → v0.94**（002 v1.04 → **v1.05**）：T4-01 增原子草稿判据，T4-05 当前行与新 v0.94 进展记录同步 **763 passed**。任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改。
- **实现代码**：`verilite-core/src/editor.rs` 新增 `UpdateNode`、`prepare_rename` / `prepare_params` 与共享 apply / undo 操作；`verilite-app/src/ui/properties.rs` 将一次「应用」改为单次 `update_node`；core、`node_editing.rs` 与 `graphs_panel.rs` 共补 **5** 条原子回滚、单步撤销 / 重做与真实 GUI 回归。
- **002 v1.03 → v1.04**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：BRAM / DSP GUI 生命周期收口版。§13.3 调色板读数改为根图 **31** / 子图 **28**，§13.6 补齐创建、参数编辑、端口重建、零参数原子拒绝与改名保参数口径，当前 Rust 计数 **754 → 758**。外部验收门不变。**001 零改动，未新增第三方依赖。**
- **003 v0.92 → v0.93**（002 v1.03 → **v1.04**）：T4-01 增 GUI 生命周期验收，T4-05 当前行与新 v0.93 进展记录同步 **758 passed**。任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改。
- **实现代码**：`verilite-app/src/ui/palette.rs` 增加 `BEHAVIOR_KINDS`；`properties.rs` 增加 BRAM / DSP 字段、`usize` depth 解析与草稿往返；`node_editing.rs` / `palette_drop.rs` 新增参数保留、端口重建、零参数原子拒绝和真实拖出回归。
- **002 v0.97 → v0.98**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD 重复 timescale 声明拒绝版。§12.2 增记 hostile probe 与最小重复检查，§12.5 / §13.6 与文末同步波形回归 **54 → 55**、Python 合计 **82 → 83**、golden / 波形双检查器 **67 → 68**。合法单一声明与外部验收门口径不变。**001 零改动，未新增第三方依赖。**
- **003 v0.86 → v0.87**（002 v0.97 → **v0.98**）：T4-04 / T4-05 当前行更新重复 timescale 拒绝与当前计数，新增 v0.87 进展记录。波形 **55**、双检查器 **68**、三套合计 **83**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 在单行与分行 `$timescale` 入口检查已有 timescale，重复时以点名 FAIL 和退出码 1 阻塞；`tools/test_check_waveform.py` 新增 **1** 条覆盖相同 / 冲突单行重复、分行重复、解析器与 `main()` 的回归，波形检查器 **54 → 55**。
- **002 v0.96 → v0.97**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD `$comment` 起始水平空白兼容版。§12.2 增记 hostile probe 与最小正则修复，§12.5 / §13.6 与文末同步波形回归 **53 → 54**、Python 合计 **81 → 82**、golden / 波形双检查器 **66 → 67**。注释闭合与外部验收门口径不变。**001 零改动，未新增第三方依赖。**
- **003 v0.85 → v0.86**（002 v0.96 → **v0.97**）：T4-04 / T4-05 当前行更新 `$comment` 起始水平空白兼容与当前计数，新增 v0.86 进展记录。波形 **54**、双检查器 **67**、三套合计 **82**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 以 `^\$comment(?:\s|$)` 识别 `$comment` 起始水平空白；`tools/test_check_waveform.py` 新增 **1** 条覆盖制表符同一行结束、分行结束、解析结果等价与 `main()` 的回归，波形检查器 **53 → 54**。
- **002 v0.95 → v0.96**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD 分行 timescale 终止符校验版。§12.2 增记 hostile probe 与最小状态机修复，§12.5 / §13.6 与文末同步波形回归 **52 → 53**、Python 合计 **80 → 81**、golden / 波形双检查器 **65 → 66**。合法同行 / 分行结束、缺失结束与外部验收门口径不变。**001 零改动，未新增第三方依赖。**
- **003 v0.84 → v0.85**（002 v0.95 → **v0.96**）：T4-04 / T4-05 当前行更新 timescale 终止校验与当前计数，新增 v0.85 进展记录。波形 **53**、双检查器 **66**、三套合计 **81**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 新增 `timescale_end_pending`，要求分行 `$timescale` 取值后必须遇到 `$end`，并接受 `1ns $end` 同行形式；`tools/test_check_waveform.py` 新增 **1** 条覆盖合法同行结束、EOF 缺失、下一声明中断、解析器与 `main()` 的回归，波形检查器 **52 → 53**。
- **002 v0.94 → v0.95**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD 结束标记水平空白兼容版。§12.2 增记 hostile probe 与最小修复，§12.5 / §13.6 与文末同步波形回归 **51 → 52**、Python 合计 **79 → 80**、golden / 波形双检查器 **64 → 65**，并订正当前覆盖段的既有计数。合法标记、重复标记与外部验收门口径不变。**001 零改动，未新增第三方依赖。**
- **003 v0.83 → v0.84**（002 v0.94 → **v0.95**）：T4-04 / T4-05 当前行更新同一行结束标记水平空白兼容与当前计数，新增 v0.84 进展记录。波形 **52**、双检查器 **65**、三套合计 **80**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 按空白拆分识别同一行 `$enddefinitions` / `$end`；`tools/test_check_waveform.py` 新增 **1** 条覆盖水平空白、解析结果等价与 `main()` 的回归，波形检查器 **51 → 52**。
- **002 v0.93 → v0.94**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD 声明阶段多余字段向量拒绝版。§12.2 增记 hostile probe 与最小修复，§12.5 / §13.6 与文末同步波形回归 **50 → 51**、Python 合计 **78 → 79**、golden / 波形双检查器 **63 → 64**。合法声明与既有阶段诊断口径不变，外部验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.82 → v0.83**（002 v0.93 → **v0.94**）：T4-04 / T4-05 当前行更新声明阶段多余字段向量拒绝与当前计数，新增 v0.83 进展记录。波形 **51**、双检查器 **64**、三套合计 **79**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 取消声明阶段向量字段数上限；`tools/test_check_waveform.py` 新增 **1** 条覆盖解析器与 `main()` 的回归，波形检查器 **50 → 51**。
- **002 v0.92 → v0.93**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD 分行 `$timescale` 空白兼容版。§12.2 增记 hostile probe、最小修复与保留诊断，§12.5 / §13.6 与文末同步波形回归 **49 → 50**、Python 合计 **77 → 78**、golden / 波形双检查器 **62 → 63**。合法 timescale 与缺值口径不变，外部验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.81 → v0.82**（002 v0.92 → **v0.93**）：T4-04 / T4-05 当前行更新分行 timescale 空白兼容与当前计数，新增 v0.82 进展记录。波形 **50**、双检查器 **63**、三套合计 **78**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 在 timescale pending 状态跳过空白行；`tools/test_check_waveform.py` 新增 **1** 条覆盖合法空白、解析结果等价与 `main()` 成功的回归，波形检查器 **49 → 50**。
- **002 v0.91 → v0.92**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD 畸形向量值变化校验收口版。§12.2 增记四类畸形向量探针与统一命名失败，§12.5 / §13.6 与文末同步波形回归 **48 → 49**、Python 合计 **76 → 77**、golden / 波形双检查器 **61 → 62**。合法向量与声明阶段诊断口径不变，外部验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.80 → v0.81**（002 v0.91 → **v0.92**）：T4-04 / T4-05 当前行更新畸形向量拒绝与当前计数，新增 v0.81 进展记录。波形 **49**、双检查器 **62**、三套合计 **77**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 校验向量变化的字段数与 `b` 后空白，并扩展声明阶段向量形状识别；`tools/test_check_waveform.py` 新增 **1** 条覆盖三类 dump 错配、声明阶段错配、解析器与 `main()` 的回归，波形检查器 **48 → 49**。
- **002 v0.90 → v0.91**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD 分行 `$enddefinitions` 兼容版。§12.2 增记合法分行标记误拒探针与未闭合标记命名失败，§12.5 / §13.6 与文末同步波形回归 **47 → 48**、Python 合计 **75 → 76**、golden / 波形双检查器 **60 → 61**。单行与重复标记口径不变，外部验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.79 → v0.80**（002 v0.90 → **v0.91**）：T4-04 / T4-05 当前行更新分行标记兼容与当前计数，新增 v0.80 进展记录。波形 **48**、双检查器 **61**、三套合计 **76**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 增加 `enddefinitions_pending` 状态并接受分行标记；`tools/test_check_waveform.py` 新增 **1** 条覆盖合法分行、空行、未闭合标记、解析器与 `main()` 的回归，波形检查器 **47 → 48**。
- **002 v0.89 → v0.90**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD string 类型配对校验收口版。§12.2 增记五类声明 / 变化错配探针与 string 标识符配对校验，§12.5 / §13.6 与文末同步波形回归 **46 → 47**、Python 合计 **74 → 75**、golden / 波形双检查器 **59 → 60**。未声明标识符诊断与合法无关 string 忽略口径不变，外部验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.78 → v0.79**（002 v0.89 → **v0.90**）：T4-04 / T4-05 当前行更新 string 类型配对与当前计数，新增 v0.79 进展记录。波形 **47**、双检查器 **60**、三套合计 **75**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 登记 string 标识符并校验值变化类型；`tools/test_check_waveform.py` 新增 **1** 条覆盖标量 / 向量 / real 变化指向 string、string 变化指向向量 / real、解析器与 `main()` 的回归，波形检查器 **46 → 47**。
- **002 v0.88 → v0.89**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD real 类型配对校验收口版。§12.2 增记三类声明 / 变化错配探针与 real 标识符配对校验，§12.5 / §13.6 与文末同步波形回归 **45 → 46**、Python 合计 **73 → 74**、golden / 波形双检查器 **58 → 59**。未声明标识符诊断与合法无关 real 忽略口径不变，外部验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.77 → v0.78**（002 v0.88 → **v0.89**）：T4-04 / T4-05 当前行更新 real 类型配对与当前计数，新增 v0.78 进展记录。波形 **46**、双检查器 **59**、三套合计 **74**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 登记 real 标识符并校验值变化类型；`tools/test_check_waveform.py` 新增 **1** 条覆盖标量 / 向量变化指向 real、real 变化指向向量、解析器与 `main()` 的回归，波形检查器 **45 → 46**。
- **002 v0.87 → v0.88**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD real 词法校验收口版。§12.2 增记非数值 real 值误通过探针与 ASCII 十进制词法校验，§12.5 / §13.6 与文末同步波形回归 **44 → 45**、Python 合计 **72 → 73**、golden / 波形双检查器 **57 → 58**。合法无关 real 值仍不进入输出历史，外部验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.76 → v0.77**（002 v0.87 → **v0.88**）：T4-04 / T4-05 当前行更新 real 词法校验与当前计数，新增 v0.77 进展记录。波形 **45**、双检查器 **58**、三套合计 **73**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 对 `r` 值变化执行 ASCII 十进制词法全匹配；`tools/test_check_waveform.py` 新增 **1** 条覆盖合法词法、五类非法词法、解析器与 `main()` 的回归，波形检查器 **44 → 45**。
- **002 v0.86 → v0.87**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD real 声明阶段校验收口版。§12.2 增记提前 real 值变化误通过探针与阶段正则修复，§12.5 / §13.6 与文末同步波形回归 **43 → 44**、Python 合计 **71 → 72**、golden / 波形双检查器 **56 → 57**。正常头部与 dump 阶段 real 口径不变。CI、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.75 → v0.76**（002 v0.86 → **v0.87**）：T4-04 / T4-05 当前行更新声明阶段 real 拒绝与当前计数，新增 v0.76 进展记录。波形 **44**、双检查器 **57**、三套合计 **72**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 将 `r<值> <标识符>` 纳入 `$enddefinitions` 前的值变化阶段校验；`tools/test_check_waveform.py` 新增 **1** 条覆盖提前 real 值、解析器与 `main()` 的回归，波形检查器 **43 → 44**。
- **002 v0.85 → v0.86**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD real 值变化兼容性收口版。§12.2 增记合法 real 值误拒探针、行尾拆分与结构 / 标识符 FAIL，§12.5 / §13.6 与文末同步波形回归 **42 → 43**、Python 合计 **70 → 71**、golden / 波形双检查器 **55 → 56**。输出信号仍拒绝 real 声明，无关 real 值不进入历史。CI、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.74 → v0.75**（002 v0.85 → **v0.86**）：T4-04 / T4-05 当前行更新 real 值变化与当前计数，新增 v0.75 进展记录。波形 **43**、双检查器 **56**、三套合计 **71**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 新增 `r` 值变化分支，从行尾拆分值与标识符并只校验标识符；`tools/test_check_waveform.py` 新增 **1** 条覆盖合法 real 值、结构错误、未声明标识符、解析器与 `main()` 的回归，波形检查器 **42 → 43**。
- **002 v0.84 → v0.85**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD 多行注释兼容性收口版。§12.2 增记注释内容误解析探针、`comment_pending` 状态与未闭合注释 FAIL，§12.5 / §13.6 与文末的波形回归 **41 → 42**、Python 合计 **69 → 70**、golden / 波形双检查器 **54 → 55**。单行注释与 dump 控制指令口径不变。CI、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.73 → v0.74**（002 v0.84 → **v0.85**）：T4-04 / T4-05 当前行更新多行注释与当前计数，新增 v0.74 进展记录。波形 **42**、双检查器 **55**、三套合计 **70**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 以 `comment_pending` 忽略多行 `$comment` 至 `$end` 的内容，未闭合时点名 FAIL 并退出 1；`tools/test_check_waveform.py` 新增 **1** 条覆盖多行注释、解析器、`main()` 与未闭合注释的回归，波形检查器 **41 → 42**。
- **002 v0.83 → v0.84**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD dump 控制指令兼容性收口版。§12.2 增记 `$dumpoff` / `$dumpon` 误拒探针与精确放行，§12.5 / §13.6 与文末的波形回归 **40 → 41**、Python 合计 **68 → 69**、golden / 波形双检查器 **53 → 54**。未知指令仍拒绝。CI、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.72 → v0.73**（002 v0.83 → **v0.84**）：T4-04 / T4-05 当前行更新 dump 控制指令与当前计数，新增 v0.73 进展记录。波形 **41**、双检查器 **54**、三套合计 **69**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 dump 阶段只新增精确跳过 `$dumpoff` / `$dumpon`，不放宽未知指令；`tools/test_check_waveform.py` 新增 **1** 条覆盖有效控制指令、解析器、`main()` 与 `$dumpunknown` 拒绝的回归，波形检查器 **40 → 41**。
- **002 v0.82 → v0.83**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：golden 样本顺序校验收口版。§12.2 增记倒序 golden 误通过探针与 `previous_tick` 校验，§12.5 / §13.6 与文末的波形回归 **39 → 40**、Python 合计 **67 → 68**、golden / 波形双检查器 **52 → 53**。相同 tick 重复样本仍允许。CI、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.71 → v0.72**（002 v0.82 → **v0.83**）：T4-05 当前行更新 golden 顺序校验与当前计数，新增 v0.72 进展记录。波形 **40**、双检查器 **53**、三套合计 **68**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `golden_samples()` 记录 `previous_tick`，拒绝 tick 回退并输出点名 FAIL / 退出码 1；`tools/test_check_waveform.py` 新增 **1** 条覆盖倒序表、解析器、`main()` 与相同 tick 边界的回归，波形检查器 **39 → 40**。合法顺序、重复 tick 与真实 Icarus 对照口径不变。
- **002 v0.81 → v0.82**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：VCD 输出类型校验收口版。§12.2 增记 `string` / `real` 输出声明误通过探针与修复，§12.5 / §13.6 与文末的波形回归 **38 → 39**、Python 合计 **66 → 67**、golden / 波形双检查器 **51 → 52**。CI、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.70 → v0.71**（002 v0.81 → **v0.82**）：T4-05 当前行更新输出类型校验与当前计数，新增 v0.71 进展记录。波形 **39**、双检查器 **52**、三套合计 **67**，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `$var` 正则保留类型字段，对 `q` / `result` 的 `string` / `real` 声明给出点名 FAIL 并退出 1；`tools/test_check_waveform.py` 新增 **1** 条回归，同时覆盖两类声明、解析器与 `main()`，波形检查器 **38 → 39**。合法向量输出、无关 string 信号和真实 Icarus 三源对照口径不变。
- **002 v0.80 → v0.81**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：真实 Icarus golden / VCD 修复与证据登记版。§7.10 / §10.3 / §12.2 / §13.6 更新为本机七例文本 golden **7/7 PASS**、T4-05 VCD 三源对照 **PASS**；§12.5 与文末的 Python 合计 **65 → 66**、波形 **37 → 38**，golden / 波形双检查器 **50 → 51**。§12.2 增记保留字、`$strobe` / `$finish(0)`、多行 VCD 头部、`$comment` / `$dumpall`、缩短向量补零与 tick 对齐。CI、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.69 → v0.70**（002 v0.80 → **v0.81**）：T4-04 / T4-05 当前行更新为本机真实 Icarus PASS，并新增 v0.70 进展记录。波形回归 **37 → 38**，golden / 波形双检查器 **51** 条、三套合计 **66** 条，golden **13** 与文档 **15** 不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 接受 Icarus 多行 `$timescale` 与 `$comment` / `$dumpall`，缩短二进制向量按 VCD 规则补零而 x/z 自扩展；`tools/test_check_waveform.py` 补 **1** 条真实 Icarus 头部回归，波形检查器 **37 → 38**。七个 testbench 避开 SystemVerilog-2012 保留字 `edge`，统一 `$finish(0)`；V1 / V2 / T4-05 以驱动后 `#1 $display` 取稳定样本，counter4 / V3—V5 用稳定 `sample_tick` 快照满足 `$strobe` 参数限制；T4-05 首驱动前加 `#1` 对齐 golden tick。`t4_05_behavior.rs` 同步断言 `$display` 与 `sample + 1`。
- **002 v0.79 → v0.80**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 VCD 重复结束标记拒绝版。§12.2 登记第二个 `$enddefinitions $end` 命名失败，波形自测由 **36** 条扩为 **37** 条，golden / 波形双检查器实际为 **50** 条，§12.5 安装前合计实际为 **65** 条；同时订正上一轮扩展既有回归却误加总数的读数。§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.68 → v0.69**（002 v0.79 → **v0.80**）：T4-05 新增进展记录，波形回归由 **36** 条扩为 **37** 条；golden / 波形双检查器 **50** 条、安装前合计 **65** 条与文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `parse_vcd()` 拒绝第二个 `$enddefinitions $end`；此前重复标记会被静默接受并返回 0。现输出 `FAIL: duplicate VCD $enddefinitions marker` 并以退出码 1 阻塞，正常单标记解析不变。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **36 → 37** 条。
- **002 v0.78 → v0.79**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 VCD 提前字符串值变化阶段校验版。§12.2 登记 `$enddefinitions` 前字符串值变化拒绝，波形自测仍为 **36** 条，golden / 波形双检查器仍为 **49** 条，§12.5 安装前合计仍为 **64** 条（**计数订正**：本轮只扩展现有回归，没有新增用例）；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.67 → v0.68**（002 v0.78 → **v0.79**）：T4-05 新增进展记录，T4-04 / T4-05 的 golden / 波形双检查器仍为 **49** 条、安装前合计仍为 **64** 条（**计数订正**：本轮只扩展现有回归，没有新增用例）；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `parse_vcd()` 将字符串值变化纳入 `$enddefinitions` 前的阶段校验；此前 `shello $` 可引用未声明标识符并返回 0。现输出 `FAIL: VCD value change appears before $enddefinitions` 并以退出码 1 阻塞，空字符串值同样拒绝，正常头部与 dump 阶段解析不变。`tools/test_check_waveform.py` 扩展现有回归，波形检查器仍为 **36** 条。
- **002 v0.77 → v0.78**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 VCD 值变化声明阶段校验版。§12.2 登记 `$enddefinitions` 前标量 / 向量值变化拒绝，波形自测由 **35** 条改为 **36** 条，golden / 波形双检查器由 **48** 条改为 **49** 条，§12.5 安装前合计由 **63** 条改为 **64** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.66 → v0.67**（002 v0.77 → **v0.78**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **48** 条改为 **49** 条、安装前合计由 **63** 条改为 **64** 条；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `parse_vcd()` 在 dump 前拒绝符合标量 / 向量值变化形状的行；此前 `$enddefinitions` 前插入 `b0000 !` 会被静默忽略，探针仍得到退出码 0。现输出 `FAIL: VCD value change appears before $enddefinitions` 并以退出码 1 阻塞，正常头部内容保持原口径。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **35 → 36** 条。
- **002 v0.76 → v0.77**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 VCD 字符串变化结构校验版。§12.2 登记 dump 字符串行必须包含值与已声明标识符，波形自测由 **34** 条改为 **35** 条，golden / 波形双检查器由 **47** 条改为 **48** 条，§12.5 安装前合计由 **62** 条改为 **63** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.65 → v0.66**（002 v0.76 → **v0.77**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **47** 条改为 **48** 条、安装前合计由 **62** 条改为 **63** 条；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `parse_vcd()` 不再无条件跳过 `s` 开头行，而从行尾拆分字符串值与标识符，并调用既有 `declared()` 校验；此前 `shello $` 可引用未声明标识符并返回 0。现缺字段与未声明标识符均给出名称化 FAIL 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **34 → 35** 条。
- **002 v0.75 → v0.76**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 VCD 无关信号值词法校验版。§12.2 登记无关标量 / 向量在忽略前执行四态词法校验，波形自测由 **33** 条改为 **34** 条，golden / 波形双检查器由 **46** 条改为 **47** 条，§12.5 安装前合计由 **61** 条改为 **62** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.64 → v0.65**（002 v0.75 → **v0.76**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **46** 条改为 **47** 条、安装前合计由 **61** 条改为 **62** 条；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `parse_vcd()` 对无关标量与向量变化先执行 `validate_value()`，再跳过历史记录；此前加入无关 `clock` 并写入非法标量 `2$` 会被静默忽略，探针仍得到退出码 0。现输出 `FAIL: invalid VCD value '2'` 并以退出码 1 阻塞，合法无关信号仍不参与比较。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **33 → 34** 条。
- **002 v0.74 → v0.75**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 CSV 无关行结构校验版。§12.2 登记 `parse_csv()` 在信号过滤前校验每行 tick、cycle 与四态值，波形自测由 **32** 条改为 **33** 条，golden / 波形双检查器由 **45** 条改为 **46** 条，§12.5 安装前合计由 **60** 条改为 **61** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.63 → v0.64**（002 v0.74 → **v0.75**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **45** 条改为 **46** 条、安装前合计由 **60** 条改为 **61** 条；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `parse_csv()` 先在信号过滤前校验 tick、空 cycle 与四态词法，再忽略合法无关信号；此前追加 `not_a_tick,,unrelated,0000` 会被静默跳过，探针仍得到退出码 0。现输出 `FAIL: invalid CSV tick 'not_a_tick'` 等既有名称化诊断并以退出码 1 阻塞，合法无关行仍不参与历史比较。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **32 → 33** 条。
- **002 v0.73 → v0.74**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 VCD timescale 声明阶段越界拒绝版。§12.2 登记 `parse_vcd()` 拒绝 `$enddefinitions` 之后的 `$timescale`，波形自测由 **31** 条改为 **32** 条，golden / 波形双检查器由 **44** 条改为 **45** 条，§12.5 安装前合计由 **59** 条改为 **60** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.62 → v0.63**（002 v0.73 → **v0.74**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **44** 条改为 **45** 条、安装前合计由 **59** 条改为 **60** 条；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `parse_vcd()` 在进入 `dump` 阶段后拒绝 `$timescale`；此前 `$enddefinitions` 之后插入相同 `1ns` 的 timescale 不会改变输出历史，探针仍得到退出码 0。现输出 `FAIL: VCD timescale declaration appears after $enddefinitions` 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **31 → 32** 条。
- **002 v0.72 → v0.73**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 VCD 声明阶段越界拒绝版。§12.2 登记 `parse_vcd()` 拒绝 `$enddefinitions` 之后的 `$var`，波形自测由 **30** 条改为 **31** 条，golden / 波形双检查器由 **43** 条改为 **44** 条，§12.5 安装前合计由 **58** 条改为 **59** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.61 → v0.62**（002 v0.72 → **v0.73**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **43** 条改为 **44** 条、安装前合计由 **58** 条改为 **59** 条；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `parse_vcd()` 在进入 `dump` 阶段后拒绝 `$var`；此前 `$enddefinitions` 之后插入唯一标识符的无关声明不会改变输出历史，探针仍得到退出码 0。现输出 `FAIL: VCD variable declaration appears after $enddefinitions` 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **30 → 31** 条。
- **002 v0.71 → v0.72**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 VCD 重复标识符拒绝版。§12.2 登记 `parse_vcd()` 在写入 `ids` 前拒绝重复 `$var` 标识符，波形自测由 **29** 条改为 **30** 条，golden / 波形双检查器由 **42** 条改为 **43** 条，§12.5 安装前合计由 **57** 条改为 **58** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.60 → v0.61**（002 v0.71 → **v0.72**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **42** 条改为 **43** 条、安装前合计由 **57** 条改为 **58** 条；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `parse_vcd()` 在写入 `ids` 前拒绝重复 `$var` 标识符；此前无关信号可复用 `q` 的 `!`，后声明覆盖映射并把变化误归到 `q`，探针可保持输出历史不变并返回 0。现输出 `FAIL: duplicate VCD identifier '<原文>'` 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **29 → 30** 条。
- **002 v0.70 → v0.71**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 VCD 全局时间轴回退拒绝版。§12.2 登记 `parse_vcd()` 对每个 `#<tick>` 检查全局单调不减，波形自测由 **28** 条改为 **29** 条，golden / 波形双检查器由 **41** 条改为 **42** 条，§12.5 安装前合计由 **56** 条改为 **57** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.59 → v0.60**（002 v0.70 → **v0.71**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **41** 条改为 **42** 条、安装前合计由 **56** 条改为 **57** 条；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `parse_vcd()` 新增 `previous_tick`，每个 `#<tick>` 都检查全局时间轴单调不减；此前只在输出信号变化时检查，探针可用无关信号的 `17 → 16` 回退保持两个输出历史不变并返回 0。现输出 `FAIL: VCD tick <当前> precedes tick <前值>` 并以退出码 1 阻塞，相同 tick 仍允许。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **28 → 29** 条。
- **002 v0.69 → v0.70**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 非十进制 tick 拒绝版。§12.2 登记 `parse_tick()` 统一 golden / VCD / CSV 的 ASCII 十进制 tick 校验，波形自测由 **27** 条改为 **28** 条，golden / 波形双检查器由 **40** 条改为 **41** 条，§12.5 安装前合计由 **55** 条改为 **56** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.58 → v0.59**（002 v0.69 → **v0.70**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **40** 条改为 **41** 条、安装前合计由 **55** 条改为 **56** 条；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 新增 `parse_tick()`，golden、VCD、CSV 三处不再直接用 `int()`；此前 `1_6`、`+16` 与 Unicode 数字会被静默接受，探针可让非法 CSV tick 仍返回 0。现只接受 ASCII 十进制数字并输出 `FAIL: invalid <来源> tick '<原文>'`，以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **27 → 28** 条。
- **002 v0.68 → v0.69**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 golden 重复信号字段拒绝版。§12.2 登记 `golden_samples()` 拒绝同一 tick 重复信号并点名，波形自测由 **26** 条改为 **27** 条，golden / 波形双检查器由 **39** 条改为 **40** 条，§12.5 安装前合计由 **54** 条改为 **55** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.57 → v0.58**（002 v0.68 → **v0.69**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **39** 条改为 **40** 条、安装前合计由 **54** 条改为 **55** 条；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `golden_samples()` 改为逐字段构建信号映射，拒绝同一 tick 重复信号；此前 `dict()` 后值覆盖前值，探针可让矛盾的 golden 行仍返回 0。现输出 `FAIL: golden tick <tick> repeats signal <名称>` 并以退出码 1 阻塞，缺 `=` 也点名失败。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **26 → 27** 条。
- **002 v0.67 → v0.68**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 CSV 多余字段拒绝版。§12.2 登记 `parse_csv()` 拒绝 `DictReader` 放入 `None` 键的额外列，波形自测由 **25** 条改为 **26** 条，golden / 波形双检查器由 **38** 条改为 **39** 条，§12.5 安装前合计由 **53** 条改为 **54** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.56 → v0.57**（002 v0.67 → **v0.68**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **38** 条改为 **39** 条、安装前合计由 **53** 条改为 **54** 条；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `parse_csv()` 先检查 `None in row`，拒绝表头之外的额外字段；此前多余列被 `csv.DictReader` 放入 `None` 键后遭静默忽略，探针可让 `--verilite-only` 返回 0。现输出 `FAIL: CSV row has unexpected extra fields: [...]` 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **25 → 26** 条。
- **002 v0.66 → v0.67**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 波形变化点时序回退拒绝版。§12.2 登记 `record_change()` 在 VCD 标量 / 向量与 CSV 写入历史前拒绝同信号 tick 回退，波形自测由 **24** 条改为 **25** 条，golden / 波形双检查器由 **37** 条改为 **38** 条，§12.5 安装前合计由 **52** 条改为 **53** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.55 → v0.56**（002 v0.66 → **v0.67**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **37** 条改为 **38** 条、安装前合计由 **52** 条改为 **53** 条；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 新增 `record_change()`，VCD 标量 / 向量与 CSV 三条写入路径统一检查同信号变化点时间戳单调不减；此前末尾 `17 → 16` 的回退会被采样器提前停止静默忽略，探针可让 `--verilite-only` 返回 0。现输出 `FAIL: VCD/CSV signal <名称> tick <当前> precedes tick <前值>` 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **24 → 25** 条。
- **002 v0.65 → v0.66**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 波形检查器输入解码失败点名版。§12.2 登记 `read_utf8(path, label)` 对 golden 表、Verilite VCD / CSV、Icarus VCD 的非 UTF-8 与读取失败统一给出带标签和路径的 FAIL；波形自测由 **23** 条改为 **24** 条，golden / 波形双检查器由 **36** 条改为 **37** 条，§12.5 安装前合计由 **51** 条改为 **52** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.54 → v0.55**（002 v0.65 → **v0.66**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **36** 条改为 **37** 条、安装前合计由 **51** 条改为 **52** 条；文档检查器 **15** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 新增 `read_utf8(path, label)`，在 golden 表、Verilite VCD / CSV 与 Icarus VCD 四个读取点统一调用；此前非 UTF-8 输入只返回 codec 文本、无法区分文件，现以 `FAIL: <标签> <路径> is not valid UTF-8 at byte <偏移> (<原因>)` 点名，读取 `OSError` 同样带标签和路径。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **23 → 24** 条。
- **002 v0.64 → v0.65**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 文档检查器 A5b 源目录预检收口版。§12.2 登记 A5b 在 crate 存在后校验 `src` 为目录、捕获 `rglob` 遍历 `OSError` 并点名，文档自测由 **14** 条改为 **15** 条，§12.5 安装前合计由 **50** 条改为 **51** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.53 → v0.54**（002 v0.64 → **v0.65**）：T4-05 新增进展记录，T4-05 将文档检查器自测由 **14** 条改为 **15** 条，安装前合计由 **50** 条改为 **51** 条；golden / 波形双检查器 **36** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_doc.py` 的 A5b 先校验 `verilite-core/src` 为目录，再单独捕获 `rglob('*.rs')` 的 `OSError`；此前源目录缺失、被普通文件占位或遍历被拒时会静默通过或以 `EXCEPTION` 中断。现分别点名 `FAIL: source directory ... is missing or not a directory` 与 `FAIL: source directory ... cannot be scanned: ...`，结果汇报扫描 0 个文件并阻塞退出码 1。`tools/test_check_doc.py` 补 **1** 条回归，文档检查器扩为 **14 → 15** 条。
- **002 v0.63 → v0.64**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 文档检查器 A5b 源文件读取异常收口版。§12.2 登记 A5b 逐文件捕获 `UnicodeDecodeError` / `OSError` 并继续扫描，文档自测由 **13** 条改为 **14** 条，§12.5 安装前合计由 **49** 条改为 **50** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.52 → v0.53**（002 v0.63 → **v0.64**）：T4-05 新增进展记录，T4-05 将文档检查器自测由 **13** 条改为 **14** 条，安装前合计由 **49** 条改为 **50** 条；golden / 波形双检查器 **36** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_doc.py` 的 A5b 逐文件捕获 `UnicodeDecodeError` 与 `OSError`；此前 `verilite-core/src` 任一 `.rs` 非 UTF-8 或不可读会以 `EXCEPTION ...` 中断扫描，既无文件名也无字节偏移。现点名 `FAIL: source ...` 并继续扫描，INFO 汇报扫描 / 读取失败 / GUI 引用数；A5b FAIL 仍阻塞退出码。`tools/test_check_doc.py` 补 **1** 条回归，文档检查器扩为 **13 → 14** 条。
- **002 v0.62 → v0.63**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 波形检查器 CSV 解析异常收口版。§12.2 登记 `check_waveform.py` 捕获 `csv.Error`，波形自测由 **22** 条改为 **23** 条，双检查器由 **35** 条改为 **36** 条，§12.5 安装前合计由 **48** 条改为 **49** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.51 → v0.52**（002 v0.62 → **v0.63**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **35** 条改为 **36** 条，安装前合计由 **48** 条改为 **49** 条。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `main()` 新增 `csv.Error` 分支；此前超长 CSV 字段会绕过 `(OSError, ValueError)` 并以 traceback 中断，现以 `FAIL: cannot parse Verilite CSV: ...` 点名并退出 1。`tools/test_check_waveform.py` 补 **1** 条回归，波形检查器扩为 **22 → 23** 条。
- **002 v0.61 → v0.62**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 文档检查器 git 启动异常收口版。§12.2 登记 `check_doc.py` 的 `git()` 在缺工具与超时之外捕获其余启动 `OSError`，文档自测由 **12** 条改为 **13** 条，§12.5 安装前合计由 **47** 条改为 **48** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.50 → v0.51**（002 v0.61 → **v0.62**）：T4-05 新增进展记录，T0-16 / T4-05 将文档检查器自测由 **12** 条改为 **13** 条，安装前合计由 **47** 条改为 **48** 条；golden / 波形双检查器 **35** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_doc.py` 的 `git()` 新增 `OSError` 分支；此前 `git` 路径已解析但进程启动被拒时 `PermissionError` 会逃逸，23 条断言只剩 traceback。现以 `git failed to start: ...` 作为 stderr 返回退出码 127，让历史比对沿既有失败路径点名退化。`tools/test_check_doc.py` 补 **1** 条回归，文档检查器扩为 **12 → 13** 条。
- **002 v0.60 → v0.61**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 文档检查器读取失败收口版。§12.2 登记 `check_doc.py` 将字节读取与 UTF-8 解码分别捕获 `OSError` / `UnicodeDecodeError`，文档自测由 **11** 条改为 **12** 条，§12.5 安装前合计由 **46** 条改为 **47** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.49 → v0.50**（002 v0.60 → **v0.61**）：T4-05 新增进展记录，T0-16 / T4-05 将文档检查器自测由 **11** 条改为 **12** 条，安装前合计由 **46** 条改为 **47** 条；golden / 波形双检查器 **35** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_doc.py` 的 `input_errors()` 将 `read_bytes()` 与 UTF-8 解码分开捕获 `OSError` / `UnicodeDecodeError`；此前检查对象虽存在但不可读时 `PermissionError` 会逃逸，CI 只剩 traceback。现输出点名 `FAIL: document ... cannot be read: ...` 并退出 1。`tools/test_check_doc.py` 补 **1** 条回归，文档检查器扩为 **11 → 12** 条。
- **002 v0.59 → v0.60**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 文档检查器输出流编码收口版。§12.2 新增 `check_doc.py` 入口重配置 stdout / stderr 段落，文档自测由 **10** 条改为 **11** 条，§12.5 安装前合计由 **45** 条改为 **46** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.48 → v0.49**（002 v0.59 → **v0.60**）：T4-05 新增进展记录，T0-16 / T4-05 将文档检查器自测由 **10** 条改为 **11** 条，安装前合计由 **45** 条改为 **46** 条；golden / 波形双检查器 **35** 条不变。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_doc.py` 新增 `lossy_output()`，`main()` 进入时把当前 stdout / stderr 重配置为 `errors="replace"`；此前严格 ASCII 输出流打印中文断言报告或 U+FFFD 会抛 `UnicodeEncodeError`。`tools/test_check_doc.py` 补 **1** 条真实 ASCII 流回归，文档检查器扩为 **11** 条。
- **002 v0.58 → v0.59**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 检查器输出流编码收口版。§12.2 登记两套 `main()` / `run_icarus()` 把当前 stdout / stderr 重配置为 `errors="replace"`；golden / 波形自测分别改为 **13** / **22** 条，§12.5 安装前合计改为 **45** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.47 → v0.48**（002 v0.58 → **v0.59**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **33** 条改为 **35** 条，安装前合计由 **43** 条改为 **45** 条。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_golden.py` 与 `tools/check_waveform.py` 新增 `lossy_output()`，进入检查入口时把当前 stdout / stderr 重配置为 `errors="replace"`；此前 ASCII / strict 输出流打印 U+FFFD 会抛 `UnicodeEncodeError`。两套测试各补 **1** 条真实 ASCII 流回归，golden / 波形分别扩为 **13** / **22** 条。
- **002 v0.57 → v0.58**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 Icarus 子进程输出解码收口版。§12.2 登记两套 `run()` 以 `errors="replace"` 捕获非 UTF-8 stdout / stderr；golden / 波形自测分别改为 **12** / **21** 条，§12.5 安装前合计改为 **43** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.46 → v0.47**（002 v0.57 → **v0.58**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **31** 条改为 **33** 条，安装前合计由 **41** 条改为 **43** 条。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_golden.py` 与 `tools/check_waveform.py` 的子进程 `run()` 新增 `errors="replace"`；此前 `text=True` 严格解码遇到 `iverilog` / `vvp` 非 UTF-8 stdout / stderr 时抛 `UnicodeDecodeError`。两套测试各补 **1** 条调用口径回归，golden / 波形分别扩为 **12** / **21** 条。
- **002 v0.56 → v0.57**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 Icarus 工具启动失败收口版。§12.2 登记两套 `run()` 捕获 `OSError`、折成退出码 127，并为波形编译 / 运行失败补 `FAIL:` 前缀；golden / 波形自测分别改为 **11** / **20** 条，§12.5 安装前合计改为 **41** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.45 → v0.46**（002 v0.56 → **v0.57**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **29** 条改为 **31** 条，安装前合计由 **39** 条改为 **41** 条。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_golden.py` 与 `tools/check_waveform.py` 的 `run()` 新增 `except OSError`，返回 `CompletedProcess(command, 127, "", str(error))`；此前工具已发现但启动被拒时会逃逸 `PermissionError`。波形检查器另为 `iverilog` / `vvp` 非零退出打印 `FAIL:` 前缀。两套测试各补 **1** 条启动错误回归，golden / 波形分别扩为 **11** / **20** 条。
- **002 v0.55 → v0.56**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 golden 表读取失败收口版。§12.2 登记非 UTF-8 golden 在读取阶段按用例点名 FAIL 并继续汇总，golden 自测改为 **10** 条；§12.5 将安装前合计改为 **39** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.44 → v0.45**（002 v0.55 → **v0.56**）：T4-05 新增进展记录，T4-04 / T4-05 将 golden / 波形双检查器由 **28** 条改为 **29** 条，安装前合计由 **38** 条改为 **39** 条。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_golden.py` 在读取 golden 表处捕获 `OSError` / `UnicodeError`，输出 `FAIL: <name>: cannot read golden table ...` 后继续下一例并由汇总返回退出码 1；此前文件存在但非 UTF-8 时会逃逸 `UnicodeDecodeError`，整份报告只剩 traceback。`tools/test_check_golden.py` 补 **1** 条回归，扩为 **10** 条。
- **002 v0.54 → v0.55**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 文档检查器额外项退出码收口版。§12.2 登记 A5b 这类不计入 23 条的额外项 FAIL 也阻塞退出码、SKIP 不阻塞，文档自测改为 **10** 条；§12.5 将安装前合计改为 **38** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.43 → v0.44**（002 v0.54 → **v0.55**）：T0-16 新增进展记录并在验收列登记额外项 FAIL 阻塞，T4-05 与文末登记 **10** 条文档自测和 36 → 38 的 CI 口径。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_doc.py` 的 `main()` 新增 `blocking = [n for n in extra if results[n][0] == 'FAIL']`，把额外项 FAIL 并入退出码条件并打印「额外项 FAIL 阻塞退出码」点名；此前 `nfail` 只统计 `COUNTED` 中的 23 条，A5b 判 FAIL 仍返回 0。SKIP 与 23 条计数口径不变。`tools/test_check_doc.py` 补 **2** 条回归，扩为 **10** 条。
- **002 v0.53 → v0.54**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 文档检查器输入预检版。§12.2 新增 `docs/` 检查对象缺失 / 非 UTF-8 的点名 FAIL 预检登记，git 层回归改为「该退化的 **5** 条」口径，文档自测合计 **8** 条；§12.5 将安装前合计改为 **36** 条；§13.6 与文末同步；文末一句话总结残留的自指版本 v0.52 一并修正为 v0.54。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.42 → v0.43**（002 v0.53 → **v0.54**）：T0-16 新增进展记录并把输入预检写进验收列，T4-05 与文末登记 **8** 条文档自测和 33 → 36 的 CI 口径。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_doc.py` 新增 `DOC_NAMES`、`input_errors()` 与 `require_inputs()`，在构造 `Doc` 之前校验四份检查对象存在且可按 UTF-8 解码，缺失或损坏逐份输出 `FAIL:` 并以退出码 1 结束（损坏附字节偏移），不再让 `FileNotFoundError` / `UnicodeDecodeError` 在任何断言计算前抹掉整份报告；`tools/test_check_doc.py` 补 **3** 条回归，扩为 **8** 条。
- **002 v0.52 → v0.53**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 文档检查器 git 层收口版。§12.2 登记 `tools/check_doc.py` 缺 `git` / git 挂起时返回退出码 127 的点名 FAIL 与 **20** 秒超时上界，并登记 `tools/test_check_doc.py` 的 **5** 条自测；§12.5 将安装前合计改为 **33** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.41 → v0.42**（002 v0.52 → **v0.53**）：T0-16 新增进展记录并补验收列，T4-05 与文末登记文档检查器 git 层退化、**5** 条新自测和 28 → 33 的 CI 口径。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_doc.py` 的 `git()` 捕获 `FileNotFoundError` 与 `TimeoutExpired` 并返回退出码 **127**（附点名原因），子进程调用统一加 **20** 秒超时上界，使 A6 / A6 前置 / A7 反向在缺 git 时输出 FAIL 文本而不是让整份断言报告以 traceback 消失；新增 `tools/test_check_doc.py`（**5** 条标准库回归，浅克隆 / 缺 git 环境跳过）；CI 的 `golden` job 安装前步骤名同步为三套检查器。
- **002 v0.51 → v0.52**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 双检查器子进程超时上界版。§12.2 登记 `iverilog` / `vvp` 调用的 **120** 秒超时与用例级点名 FAIL，波形自测改为 **19** 条；§12.5 将安装前合计改为 **28** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.40 → v0.41**（002 v0.51 → **v0.52**）：T4-04 / T4-05 与 §10.2 登记双检查器子进程超时、**9 + 19** 条自测和 26 → 28 的 CI 口径，文末总结更新。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_golden.py` 与 `tools/check_waveform.py` 各加一个带 `timeout=TIMEOUT_SECONDS` 的子进程封装，`TimeoutExpired` 折成 `None` 后按该用例记 FAIL 并点名工具与秒数（golden 编译 / 运行两处、波形编译 / 运行两处）；此前无超时的 `iverilog` / `vvp` 调用会让不终止的 testbench 把 golden job 挂到 job 级超时。`tools/test_check_golden.py` 扩为 **9** 条、`tools/test_check_waveform.py` 扩为 **19** 条，本机 **28/28** 通过，`--verilite-only` 夹具检查通过；Rust 全仓仍为 **45 个非空套件 / 754 passed / 0 failed / 0 ignored**，持久化 schema、001、P0 调色板清单与依赖树未改。

- **002 v0.50 → v0.51**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 波形检查器解析层报错补齐版。§12.2 登记缺字段 CSV 行与未声明 id 变化行的点名式 `ValueError`，波形自测改为 **18** 条；§12.5 将安装前合计改为 **26** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.39 → v0.40**（002 v0.50 → **v0.51**）：T4-04 / T4-05 与 §10.2 登记畸形 VCD / CSV 夹具的解析层报错、双检查器 **26** 条自测和 24 → 26 的 CI 口径，文末总结更新。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 的 `parse_csv()` 拒绝缺字段的 CSV 行、`parse_vcd()` 拒绝引用未声明 id 的变化行，两者原先抛出 `AttributeError` 与 `KeyError`，不在 `except (OSError, ValueError)` 覆盖内，缺陷夹具以 traceback 退出且无 FAIL 文本；`tools/test_check_waveform.py` 补 **2** 条回归，扩为 **18** 条。双检查器安装前 CI 合计 **26** 条，本机 **26/26** 通过，`--verilite-only` 夹具检查通过；Rust 全仓仍为 **45 个非空套件 / 754 passed / 0 failed / 0 ignored**，持久化 schema、001、P0 调色板清单与依赖树未改。

- **002 v0.49 → v0.50**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 双检查器失败路径收口版。§12.2 登记波形检查器把不可用 golden 表与零声明 VCD 的解析 / 比较异常归入 `FAIL:` 加退出码 1，并把波形自测改为 **16** 条；§12.5 将安装前合计改为 **24** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.38 → v0.39**（002 v0.49 → **v0.50**）：T4-04 / T4-05 与 §10.2 登记波形检查器异常退出收口、双检查器 **24** 条自测和 22 → 24 的 CI 口径，文末总结更新。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 将 `compare_with_golden()` 与 `compare_verilite()` 纳入既有 `except (OSError, ValueError)` 路径，`run_icarus()` 同样包住生成 VCD 的解析与比较；此前只含注释的 golden 表或缺 `$var` 声明的生成 VCD 会抛出未捕获 `ValueError`，以 traceback 退出且无 FAIL 文本。`tools/test_check_waveform.py` 补这两条回归，扩为 **16** 条；双检查器安装前 CI 合计 **24** 条，本机 **24/24** 通过。Rust 全仓仍为 **45 个非空套件 / 754 passed / 0 failed / 0 ignored**，持久化 schema、001、P0 调色板清单与依赖树未改。

- **002 v0.48 → v0.49**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 双检查器加固版。§12.2 登记波形检查器 golden / Verilite 夹具 / Icarus testbench 的提前存在性校验与 **14** 条自测；§12.5 将安装前合计改为 **22** 条；§13.6 与文末同步。外部 Icarus、物理窗口和人工验收门保持不变。**001 零改动，未新增第三方依赖。**
- **003 v0.37 → v0.38**（002 v0.48 → **v0.49**）：T4-04 / T4-05 与 §10.2 登记波形输入预检、双检查器 **22** 条自测和 19 → 22 的 CI 口径，文末总结更新。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_waveform.py` 在发现 Icarus 前校验 **4** 个 golden / Verilite / testbench 输入，缺文件以退出码 1 点名；`tools/test_check_waveform.py` 补输入清单、缺 testbench 与缺 golden 三条回归，扩为 **14** 条。双检查器安装前 CI 合计 **22** 条，本机 **22/22** 通过；Rust 全仓仍为 **45 个非空套件 / 754 passed / 0 failed / 0 ignored**，持久化 schema、001、P0 调色板清单与依赖树未改。

- **002 v0.47 → v0.48**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 双检查器回归加固版。§12.2 登记 golden 夹具路径预检与 **8** 条 `check_golden.py` 标准库测试，§12.5 将安装前自测改为 golden / 波形合计 **19** 条；§13.6 与文末同步实现和 CI 证据，保留全部外部验收门。**001 零改动，未新增第三方依赖。**
- **003 v0.36 → v0.37**（002 v0.47 → **v0.48**）：T4-04 / T4-05 与 §10.2 登记双检查器 **19** 条自测及 golden 缺失输入早失败口径，文末总结更新。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：`tools/check_golden.py` 在缺工具发现前校验 **21** 个 testbench / golden / Verilog 输入并列出缺失路径；新增 `tools/test_check_golden.py` 的 **8** 条标准库回归测试，覆盖真实七例输入、成功编排、输出规范化、空 golden、编译 / 运行失败与差异。Ubuntu CI 的安装前步骤改为运行 golden / 波形两套合计 **19** 条自测，本机 **19/19** 通过；Rust 全仓仍为 **45 个非空套件 / 754 passed / 0 failed / 0 ignored**，持久化 schema、001、P0 调色板清单与依赖树未改。

- **002 v0.46 → v0.47**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 波形检查器回归测试版。§12.2 登记 Icarus 风格 VCD、无关变量、缩短向量与失败分支的 **11** 条标准库测试；§12.5 将自测放到安装 Icarus 之前；§13.6 与文末保留 Rust **45 套件 / 754 passed** 和所有外部验收门。**001 零改动，未新增第三方依赖。**
- **003 v0.35 → v0.36**（002 v0.46 → **v0.47**）：T4-04 / T4-05 登记波形检查器 **11** 条回归测试及 CI 顺序，§10.2 增 v0.36 进展记录，文末总结更新。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：新增 `tools/test_check_waveform.py`，仅用 Python 标准库 `unittest` 覆盖 VCD / CSV 解析、Icarus 风格声明、变化点对照、缺工具与编译 / 运行 / 缺 dump 分支；Ubuntu golden job 在安装 Icarus 前先执行 **11** 条自测。本机 **11/11** 通过，Rust 全仓仍为 **45 个非空套件 / 754 passed / 0 failed / 0 ignored**；持久化 schema、001、P0 调色板清单与依赖树未改。
- **002 v0.45 → v0.46**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 VCD / CSV 工具级对照基础设施版。§12.2 增 Icarus VCD 生成、独立三源语义解析与 Verilite 本地复核口径；§12.3 增真实 Simulator 历史生成的 VCD / CSV 夹具；§12.5 / §13.6 与文末更新为 **45 个非空套件 / 754 passed**，保留 Icarus / 波形 CI、物理窗口与人工签收门。**001 零改动，未新增第三方依赖。**
- **003 v0.34 → v0.35**（002 v0.45 → **v0.46**）：T4-04 / T4-05 与 M4 保留原验收条件，登记 Icarus VCD、Verilite 双格式夹具、第二条 Rust 判据、独立波形检查器与 **45 套件 / 754 passed**；§10.2 增 v0.35 进展记录，文末总结更新。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：行为 testbench 增加 `+dump_vcd +vcd=<path>` 且仅 dump 测试台顶层；新增 `T4_05_behavior.verilite.vcd` / `.csv`、`t4_05_behavior.rs` 第二条夹具漂移判据与仅用标准库的 `tools/check_waveform.py`。检查器按 golden tick 同时比较 Icarus VCD、Verilite VCD / CSV，并核对 Verilite 两格式变化点；Ubuntu CI 增对应步骤。全仓 **45 个非空套件 / 754 passed / 0 failed / 0 ignored**；`--verilite-only` 通过，缺 Icarus 退出码 2，不冒充外部实跑。持久化 schema、001、P0 调色板清单与依赖树未改。
- **002 v0.44 → v0.45**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 BRAM / DSP 联合对照版。§7.10 补行为模块外部夹具进展；§12.2 / §12.3 / §12.5 由六例扩为七例并登记 `t4_05_behavior`；§13.6 与文末更新为 **45 套件 / 753 passed**，保留 Icarus 实跑、波形外部对照与人工签收门。**001 零改动，未新增第三方依赖。**
- **003 v0.33 → v0.34**（002 v0.44 → **v0.45**）：T4-05 行与 M4 保留原验收条件，追加 BRAM / DSP 联合夹具、七例检查器与 **45 套件 / 753 passed**；§10.2 增 v0.34 进展记录，文末总结更新。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **002 v0.43 → v0.44**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-05 golden 基础设施与调度修复版。§7.2 更新 `SignalChange` 伪代码与落地重解析契约；§12.2 / §12.3 / §12.5 登记六例 Icarus 夹具、Rust 对照、独立校验脚本与 CI；§13.6 增 T4-05 进展及剩余验收门；文末总结更新。**001 零改动，未新增第三方依赖。**
- **003 v0.32 → v0.33**（002 v0.43 → **v0.44**）：T4-05 保留原验收列并追加当前进展与未完成证据，复杂度改注「M（推进中；未验收）」；§10.2 增进展记录，M4 增未验收说明，T0-16 配套版本与文末总结更新，K7 由 `check_doc.py -v` 实测回填。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：新增 V1—V5 与 T4_05_behavior 的 Icarus testbench / golden、五份 `.vvec`、`t4_05_golden.rs`、`t4_05_behavior.rs` 与 `tools/check_golden.py`，CI 新增 Ubuntu golden job 并执行行为对照；sim 在信号事件落地时按当前驱动重解析，消除同 tick 过期组合快照回写，scheduler 未改。全仓 **45 个非空套件 / 753 passed / 0 failed / 0 ignored**；持久化 schema、001、P0 调色板清单与依赖树未改。
- **002 v0.42 → v0.43**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：TX-03 基准合同与交付版。§11.1 / §11.3 更新调度、索引、`SmallVec` 与波形历史策略；§11.5 扩为固定夹具、入口、阈值、复现与代理边界；§12.3 / §12.5 更新夹具与 nightly 性能作业；§13.6 增 TX-03 记录并保留 M4 未验收；文末总结更新。**001 零改动。**
- **003 v0.31 → v0.32**（002 v0.42 → **v0.43**）：TX-03 行保留原验收原文并追加夹具、测量、优化与代理边界，复杂度改注「M（已交付）」；§11 增交付记录；T0-16 配套版本与文末总结更新，K7 由 `check_doc.py -v` 实测回填。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：新增 `verilite-tests/src/benchmark.rs`、基准 JSON 生成器与已提交 B1/B2 夹具、`benches/b2_b3.rs`、`examples/runtime_bench.rs`、app 启动 / RSS 打点及 nightly 性能工作流。仿真内核以同 tick 信号 / 锚点双堆、共享 `Arc<InstancePath>`、输出 / 输入 / 控制 net 预索引、`SmallVec` 位运算、复用缓冲、`ahash` 与稠密 / 稀疏混合 `IdStore` 降低分配和哈希开销；波形 `VecDeque` 只在查询时合并切片，查询 API 改为 `&mut self`。新增 **4** 条基准单测；全仓 **43 个非空测试套件 / 747 passed / 0 failed / 0 ignored**。新增 `criterion`、`sysinfo`、`ahash` 依赖；不动持久化 schema、P0 调色板清单与 001。
- **002 v0.41 → v0.42**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：TX-02 fuzz 契约与交付版。§12.4 扩为入口 / 确定性 / 解析与图变异 / 规模上限 / CI / 实测 / 非覆盖率引导边界；§12.5 增 fuzz 门禁；§13.6 增 TX-02 交付记录并摘掉未交付表述；文末总结更新。**001 零改动，未新增第三方依赖。**
- **003 v0.30 → v0.31**（002 v0.41 → **v0.42**）：TX-02 行保留原验收原文并追加六组实测判据与边界，设计落点补 §12.5 / §13.6，复杂度改注「M（已交付）」；§11 增交付记录；T0-16 配套版本与文末总结更新，K7 由 `check_doc.py -v` 实测回填。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：新增 `verilite-tests/src/bin/fuzz.rs`，支持固定 seed / 时长 / 迭代数 / target 与失败元数据；CI 增 Ubuntu release 60 s fuzz job，新增每日 1 h 定时工作流与手动触发。**core / sim / frontend / emit / app、持久化 schema、001、Cargo.toml 与 Cargo.lock 均未改。**
- **002 v0.40 → v0.41**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-04 波形导出合同与交付版。§10.3 扩为完整 root 收集、准入 / 诊断、VCD 与 CSV 格式、tick / cycle 和无副作用契约；§13.6 增交付记录并摘掉「波形导出未交付」；§16.1 FR-PRJ-05 转已落地，覆盖统计 **68 / 3 → 69 / 2**；文末总结更新。**001 零改动，未新增第三方依赖。**
- **003 v0.29 → v0.30**（002 v0.40 → **v0.41**）：T4-04 行保留原验收原文并追加六组实测判据，设计落点补 §13.6，复杂度改注「M（已交付；Icarus 实跑归 T4-05）」；§10.2 图后补交付记录；文末总结与 K7 读数更新。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：app 新增 `waveform_export`，提供 root net 全量收集、VCD / CSV 渲染、文件准入与诊断；波形面板新增路径框和两个导出按钮，绘制仍保持 64 迹上限。新增导出单测、真实历史解析对照和真实 GUI 判据，覆盖名称消歧、94 进制 id、X/Z、位序、cycle、转义、拒绝路径与无副作用。**core / sim / frontend / emit、持久化 schema、P0 调色板清单、001 与 Cargo.lock 均未改。**
- **002 v0.39 → v0.40**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-03 激励向量契约与交付版。§4.10 / §6.3 / §6.6 / §6.7 / §9.1—§9.4 补 `StimulusVectorError`、加载 / 状态接口与诊断生命周期；§7.2 更新 `StimulusApply` 的 sequence / priority 字段；新增 §7.12 完整格式、时序、原子性与 rebuild 契约；§13.6 增交付记录，§16.1 FR-GUI-19 转已落地，覆盖统计 **67 / 4 → 68 / 3**；文末总结更新。**001 零改动，未新增第三方依赖。**
- **003 v0.28 → v0.29**（002 v0.39 → **v0.40**）：T4-03 行保留原验收原文并追加六组实测判据，设计落点补 §7.12，复杂度改注「M（已交付）」；§10.2 图后补交付记录；文末总结与 K7 读数更新。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**。
- **实现代码**：core 新增 `.vvec` 解析、注释 / 位序 / 路径 / 位宽 / 重复项校验；sim 新增 sequence ID、向量优先调度、原子替换、剩余事件统计、tick 溢出检查与 rebuild 未消费事件重武装；app 新增文件加载、诊断转换、激励面板路径框 / 按钮 / 状态；新增跨 crate 与真实 GUI 判据。**持久化 schema、P0 调色板清单、001 与 Cargo.lock 均未改。**
- **002 v0.38 → v0.39**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-02 小地图契约与交付版。新增 §7.11，记录全模型来源、尺寸缓存 / 估算、精确视口、等比例映射、点击平移、交互隔离、空态与小窗口；§14.1 约束 **14 → 15**，新增 C-15 并订正 C-3 的公开 `current_transform` 通道；§13.6 增交付记录，§16.1 FR-GUI-14 转已落地，覆盖统计 **66 / 5 → 67 / 4**；文末总结更新。**001 零改动，未新增第三方依赖。**
- **003 v0.27 → v0.28**（002 v0.38 → **v0.39**）：T4-02 行保留原验收原文并追加五组实测判据，设计落点补 §7.11 / §14.1 C-15，复杂度改注「M（已交付）」；§10.2 图后补交付记录；文末总结更新为 **39 套件 / 713 passed / 0 failed / 0 ignored**。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**；K7 由 `check_doc.py -v` 实测回填。
- **实现代码**：app 新增 `ui::minimap`，Canvas 接入全图小地图、精确视口捕获与下一帧 `current_transform` 平移，并把小地图区域排除出画布点击和调色板投放；新增 `tests/minimap.rs` **5** 条真实 GUI 判据与几何单测 **3** 条，旧空图文本断言收窄为节点标题证据。**core / sim / frontend / emit、持久化 schema、P0 调色板清单、001 与 Cargo.lock 均未改。**
- **002 v0.37 → v0.38**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：T4-01 行为契约与交付版。§6.1 / §6.2.1 / §6.2.2 补地址宽函数、参数 / 端口校验；§6.3 补 `schedule_stimulus` 与 BRAM rebuild 状态延续；§7.2 摘掉 Bram / Dsp 未交付表述；新增 §7.10 完整端口、沿、初值、越界、未知值、write-first、实例隔离、DSP 溢出、导出与 Data `clk` 限制；§12.1 / §12.3 / §13.6 登记行为模块与 **5** 条跨 crate 判据；§16.1 FR-SIM-04 转已落地，覆盖统计 **65 / 6 → 66 / 5**；文末总结更新。**001 零改动，未新增第三方依赖。**
- **003 v0.26 → v0.27**（002 v0.37 → **v0.38**）：T4-01 行保留原验收原文并追加五组实测判据，复杂度改注「M（已交付）」；§10.1 图后补交付记录、端口 Data 限制与 Icarus 未实跑边界；文末总结更新为 **38 套件 / 705 passed / 0 failed / 0 ignored**。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**；K7 由 `check_doc.py -v` 实测回填。
- **实现代码**：core 补 BRAM / DSP 多端口形状、固定角色名、非零参数与端口契约校验；sim 新增按实例隔离的稀疏 BRAM 状态、0→1 写入门禁、组合读、同沿 write-first、形状匹配 rebuild 与 DSP 模宽乘加；emit 将空桩换成参数化行为模块并改用命名连接；app 补两类默认参数。新增 `verilite-tests/tests/t4_01_behavior.rs` **5** 条跨 crate 判据，旧 T3-20 空桩断言改为真实行为断言。**持久化 schema、P0 调色板 20 种清单、001 与 Cargo.lock 均未改。**
- **002 v0.36 → v0.37**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**阶段 3 交付与 M3 验收收口版**。§10.2 补显式 v1→v2 迁移、来源版本严格检查、名称索引重建与迁移后校验；§12.1 将 `emit::mapper` 占位更正为实际公开入口 `emit::emit` 并登记 **64** 条单测，`core::project` 补迁移覆盖；§12.3 / §13.5 登记 34 distinct / 35 磁盘夹具、Lut **84** 向量、阶段 3 **99** 条判据与 M3 已验收；文末总结改为交付事实。**001 零改动，未新增第三方依赖。**
- **003 v0.25 → v0.26**（002 v0.36 → **v0.37**）：阶段 3 **18 个任务全部标记已交付**，T3-01~T3-20 各行验收列补实际落点与计数，T3-10 补 4 条全夹具迁移 / 迁移后互逆判据；§14 的 M3 改为已验收 / 已交付，文末总结与门禁读数同步为 **37 套件 / 696 passed / 0 failed / 0 ignored**。**任务 ID、依赖边、复杂度分级、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**；K7 由 `check_doc.py -v` 实测回填。
- **002 v0.35 → v0.36**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：阶段 3 开工前设计收口。§15 关闭 D-07，明确本期仅结构化导出，FR-VF-06 / FR-VF-08 继续 P2 可选且不进入本期 70 个任务与 M3；§13.5 标注 T3-11~T3-16 / T3-17~T3-20 拆分落点。**001 零改动，未新增第三方依赖。**
- **003 v0.24 → v0.25**（002 v0.35 → **v0.36**）：D-07 开工前置收口；T3-02 拆为 T3-11~T3-16，T3-09 拆为 T3-17~T3-20，原 XL ID 退役；任务表、依赖图、§4.1 工时、§12 边集、§13 路径与里程碑、§15.2 A/B、§16 风险、§17 差额与建议、文末 K 系列读数同步重算。阶段 3 为 **18 任务 / S3 M12 L3 / 20.25 天**，全部任务 **70 个**；OQ ③ 与 D-09 / D-12 保持开放。
- **002 v0.34 → v0.35**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T2-12 阶段 2 测试 + 验收收口版**。§7.2 增同沿 Input 当前 tick 收敛与信号-only 弹出口径；§7.7 画布 / 波形补 `from → to` 回退、`SignalId` 去重与源端命名；§7.6 / §13.4 增 T2-12 交付行（**8 条判据 = GUI 6 + 内核 2**）并把 M2 五项验收面标为全部兑现；§15 保留 D-09 / D-12 开放并注明 T2-12 不覆盖后者的两种 `.v` 不可达 Error；§16.1 明确为**设计落点 / 计划阶段覆盖表而非实时进度表**，65 / 6 不变；文末总结改为 T2-12 实测叙事。**001 零改动，未新增第三方依赖。**
- **003 v0.23 → v0.24**（002 v0.34 → **v0.35**）：T2-12 交付版，改版本头、T0-16 配套版本、T2-12 判据 / 设计文档 / 复杂度三列、§8.1 表后注（**35 套件 / 591 passed / 0 失败**）、§14 M2「已验收 / 已交付」与文末总结。**任务 ID、依赖边、复杂度、工时、关键路径、里程碑与 A/B 分配逐值未改（K1—K6 不变）**；K7 由 `check_doc.py -v` 实测后回填。
- **002 v0.33 → v0.34**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T2-11（GUI 编辑期多驱动警告与冲突端口高亮）落地登记版，阶段 2 的第十次代码交付**。§6.2.2 新增 `multi_driven_ports` 公共接口与目的端口计数 / 升序 / 畸形端点分工 / 全图复检语义；§7.5 编辑期条补齐每端口一条 Warning、连接保留、中近 LOD 引脚 + ` ⚠`、远档仅引脚、只染引脚不染线与下一帧可见；§7.7 新增编辑期多驱动高亮条；§13.4 增 T2-11 交付行（**10 条判据 = core 3 + GUI 7**），验收进度改为四项已兑现、只剩 V1—V5 渲染仿真待 T2-12；§7.6 末条摘掉 T2-11；§15 D-12 澄清 T2-11 不覆盖 `SourceNodeNotRoot` / `PrimaryClockConflict`。**§16.1 的 FR 落点与覆盖状态、§9.2 / §9.3、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」逐字未改；`verilite-sim` / `-frontend` / `-emit` 零改动；需求零改动。**代码改动面 **4 个文件 +569 / −18 行**，`Cargo.lock` 仍 **314 packages**。
- **003 v0.22 → v0.23**（配套设计 v0.33 → **v0.34**）：阶段 2 第十个任务交付版，**动了 T2-11 行的判据列 / 设计文档列 / 复杂度列**。原句「两输出连同一输入，警告出现，连接保留」逐字保留，后面补成五组可判定量：两 / 三驱动全留且每端口一条 Warning、按目的端口计数与畸形端点分工、单 / 多冲突端口与 LOD、只染引脚不染线、下一帧可见与断连 / undo 消解。设计文档列扩为「§6.2.2、§7.5、§7.7、§13.4、需求 §8.2、FR-SIM-13」，复杂度格改「**S**（已交付）」；另改版本头三行、T0-16 配套版本号、§8.1 表后注（**34 套件 / 583 passed / 0 失败**）与文末总结。**任务 ID、依赖边、复杂度分级、工时、两条关键路径、6 个里程碑、A/B 分配逐值未改（K1—K6 与 v0.22 全等）**；**K7 492 → 490**（001 **90 → 92** / 002 **276 → 274** / 003 **126 → 124**），四个数由 `check_doc.py -v` 实测后回填。

- **002 v0.32 → v0.33**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T2-10（GUI 多选成组与封装子模块）落地登记版，阶段 2 的第九次代码交付**。八组改动：①§6.2.1 的 `GraphEditor` 接口块新增 `encapsulate` 签名与一条语义条（组内线随节点迁移且 `WireId` 不变、跨界线留父图且组内端点改指实例端口、边界端口名取远端节点名、`PortKind` 继承被接管的组内端口、三类拒收）；②§7.1 的载重变体由「两个」改「三个」并给出 `Encapsulate { parent, child, prev_parent, next_parent, next_child, prev_next_graph, migrated }` 的字段形态与三张 `Box<CircuitGraph>` 的理由；③§7.1「严格等价保证」加一条「正反两向都是整图换入而不是逐字段还原、redo 复用同一个 `GraphId`」；④§7.6 末条「本阶段不做的事」摘掉 T2-10（前三项 T2-07 / T2-08 / T2-09 已在 v0.30 / v0.31 / v0.32 交付），阶段 2 只剩 T2-11 / T2-12；⑤§7.7 子图管理面板的入口清单补「封装」并写明前置是先在画布 Shift 成组；⑥§7.7 新增「多选与封装」条（成组是视图状态不进 `CommandHistory`、三条成组口径、`selected_set()` 的组优先回退、面板按钮与置灰门、与「新建」共用名字草稿、上一帧选中快照、`● ` 标记共用、成组强制挂载）；⑦§13.4 交付表增「多选与封装子模块（T2-10）」一行（**判据 15 条** = GUI 7 + 内核 8）、验收段进度句改「仍待 T2-11~T2-12」并明写 **T2-10 不关闭五项验收面中的任何一项**；⑧§14.1 由 13 项增为 **14 项**，新增 **C-14**（`RawInput` 无全局修饰键字段，Shift 只能按帧头注入 `Event::ModifiersChanged` 且手势末尾补清态帧）。另在 §7.8 登记一条本版未收的代码事实（封装改 `removed_instance_keys` 的 `path` 不改其 `graph`）。**§16.1 的 FR 落点与覆盖状态、§9.2 / §9.3、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」、§6.2.7 的自动布局条与 §7.6 的十二条展开口径（除末条）、§7.7 的层次导航条逐字未改。`verilite-sim` / `verilite-frontend` / `verilite-emit` 三个 crate 零改动；需求零改动。**代码改动面 **7 个文件 +1144 / −18 行**（跨 `5ad4dcd` 与本版两笔提交），`Cargo.lock` 仍 **314 packages**。
- **003 v0.21 → v0.22**（配套设计版本 v0.32 → **v0.33**）：阶段 2 第九个任务交付版，**动了 T2-10 行的判据列 / 设计文档列 / 复杂度列**——原句「封装后可进入/返回；边界端口类型正确」两句都没有观测面：「可进入/返回」既可以是 GUI 里演一次、也可以是命令栈的一条断言，「类型正确」既没给命名的来源规则也没给 `PortKind` 的判定口径（继承被接管的端口、重新推断、还是一律 `Data`），照原样签收等于把一句验收话术写成一条判据（与本文 §1.1「判据必须落在可观测形状上」冲突）。本版按 T2-05 / T2-06 / T2-07 / T2-08 / T2-09 五行的同一处理方式换成 **① 迁移集合 / ② 跨界线 `WireId` 逐根不变与端点改指 / ③ 边界命名与 `PortKind` 继承 / ④ 三类拒收且工程不变 / ⑤ GUI 链与撤销重做的整工程等值** 五组可断言的量，**原两句逐字保留在判据列前半句**（判据只增不减，`check_doc.py` 的「验收列只增不减」同批复跑判绿）；设计文档列由「§13.4、FR-GUI-18」扩为「§6.2.1、§7.1、§7.7、§13.4、§14.1 C-14、FR-GUI-18」（这一行交付的东西有三分之二是实现约束而不是新按钮）；复杂度格改注「**M**（已交付）」（K2 的 `cx()` 只取括号前 token，工时不变）。另改版本头三行与 T0-16 行的配套版本号、§8.1 表后注追加「v0.22 同步」句（**33 套件 / 573 passed / 0 失败**，判据落点未内移故不新增落点条目），文末总结段换成本版叙事。**任务 ID、依赖边、复杂度分级、工时、两条关键路径、6 个里程碑、A/B 分配逐值未改（K1—K6 与 v0.21 全等：K1 **62 任务 / 130 边**、K2 **53 任务 73.75 天** / **62 任务 82.25 天**、K4 六图 **29/27/5/28/28/10**、K5 **11 节点 20.25 天** 与 **33 节点 53.50 天 10.70 周**、K6 **A 35 / B 27**）**；**K7 478 → 492**（001 **88 → 90** / 002 **265 → 276** / 003 **125 → 126**）：001 侧 +2 是 T2-10 行与本总结各引用一次「需求 §7.7 规则三」，002 侧 +11 来自 T2-10 行的设计文档列、§8.1 表后注与本总结段指向 002 的新增引用，003 侧 +1 是「本文 §8.1」这一处——**四个数是 `check_doc.py -v` 实测读出后回填的，不是估算**。

- **002 v0.31 → v0.32**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T2-09（GUI 层次导航与返回后父图视口恢复）落地登记版，阶段 2 的第八次代码交付**。七组改动：①§7.7 新增「层次导航（`ui::nav`，需求 SC-05 / FR-GUI-12）」条——`Nav` 是视图状态且明写**不进 `CommandHistory`** 的理由、三条换图通道与 `sync` 的重置口径、进入判据由画布按「同一个 `Submodule` 实例 + 两次按下间隔 < `DOUBLE_CLICK_WINDOW`」自算（附不用 egui 双击计数的理由）、`take_enter()` 只交意图由 app 落地换图、换图帧新增清 `press` / `last_press`、面包屑画在菜单栏标题行内、返回后的取景靠 C-11 的按图 id 读回而不是 app 自存视口栈；②§14.1 **C-11 的 id 口径改口**为 `verilite-canvas-{epoch}-{graph}`；③§14.1 **C-8 追加第 ④ 项**：无头夹具必须按真实帧率注入 `RawInput::time`；④§15 **D-13 关闭**（原出路一落地，判据由钉现状翻转为钉结论）；⑤§13.4 交付表增「GUI 层次导航与视口恢复（T2-09）」一行、验收段进度句「仍待 T2-09~T2-12」改「T2-10~T2-12」并明写 **T2-09 不关闭五项验收面中的任何一项**；⑥§7.6 末条「本阶段不做的事」摘掉 T2-09（v0.31 遗留的过期口径）；⑦§7.7「仿真回显」条把「同一子图多次实例化时取哪一次实例的 net」由「排阶段 1b（FR-GUI-12 层次导航）」改口为**不随层次导航交付**——1b 早已交付而该事未做，照字面读会把 root-only 着色当成已兑现的承诺；文末总结改写为 v0.32 叙事（含实测屏幕几何与三处「按实测写」的读数）。**§9.2 / §9.3、§16.1 的 FR 落点与覆盖状态、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」、§7.6 的六段解析口径与十二条展开口径除末条外逐字未改。`verilite-core` / `-sim` / `-frontend` / `-emit` 四个 crate 的实现代码零改动；需求零改动。**代码改动面 **10 个文件 +1050 / −33 行**，`Cargo.lock` 仍 **314 packages**。
- **003 v0.20 → v0.21**（配套设计版本 v0.31 → **v0.32**）：阶段 2 第八个任务交付版，**动了 T2-09 行的判据列 / 设计文档列 / 复杂度列**——原句「至少两层嵌套可进入/返回」里的「至少两层」没有观测面：它既可以在 GUI 里演一次、也可以在导入产物里数出来，照原样签收等于把一句演示写成一条判据（与本文 §1.1「判据必须落在可观测形状上」冲突）。本版按 T2-05 / T2-06 / T2-07 / T2-08 四行的同一处理方式换成 **① 链长可数 / ② 实例恒指向现存的另一张图 / ③ 无环与每图从 root 可达 / ④ 同级实例共用一图故不需实例路径 / ⑤ 链上每级都有边界与内容** 五组可断言的量，外加 GUI 侧「进入 / 返回 / 视口两量复原 / 三要件各有反例」四件事，**原句逐字保留在判据列前半句**（判据只增不减，`check_doc.py` 的「验收列只增不减」同批复跑判绿）；设计文档列由「§7.7、FR-GUI-12」扩为「§7.7、§14.1 C-8 / C-11、§15 D-13、FR-GUI-12」（本版交付的一半是实现约束而不是新功能）；复杂度格改注「**M**（已交付）」（K2 的 `cx()` 只取括号前 token，工时不变）。另改版本头三行与 T0-16 行的配套版本号、§8.1 表后注追加「v0.21 同步」句（**32 套件 / 558 passed / 0 失败**，判据落点未内移故不新增落点条目），文末总结段换成本版叙事。**任务 ID、依赖边、复杂度分级、工时、两条关键路径、6 个里程碑、A/B 分配逐值未改（K1—K6 与 v0.20 全等：K1 **62 任务 / 130 边**、K2 **53 任务 73.75 天** / **62 任务 82.25 天**、K4 六图 **29/27/5/28/28/10**、K5 **11 节点 20.25 天** 与 **33 节点 53.50 天 10.70 周**、K6 **A 35 / B 27**）**；**K7 477 → 478**（001 **88** 持平 / 002 **261 → 265** / 003 **128 → 125**）：002 侧 +4 来自 §7.7 新增条与 §13.4 / §15 的改写，003 侧 −3 是本版总结段不再复述历史版本的逐版引用；**三个数是 `check_doc.py -v` 实测读出后回填的，不是估算**（写级联时先填占位、跑 `-v`、再回填，K7 由 FAIL 转 PASS）。
- **002 v0.30 → v0.31**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T2-08（导入后自动布局）落地登记版，阶段 2 的第七次代码交付**。六组改动：①§6.2 新增 §6.2.7「自动布局」——`auto_layout` 的签名、`LAYOUT_COLUMN_SPACING` / `LAYOUT_ROW_SPACING` 两个常量、三档退让的分层规则、`Output` 焊在最右列（层号取 `max(非 Output 层号) + 1`）、同列重心排序与确定性口径，并写明**它是纯函数、不进 `CommandHistory`**；②§6.4 新增「`import` 的产物位置（T2-08 已交付）」条（`check_all` 通过后逐图写入 `layout.positions`、**失败侧不写**、每张图各自从第 0 列起算），同节末条「本阶段不产出的东西」里的自动布局由预告改已交付；③§7.6 末条「本阶段不做的事」摘掉 T2-07 / T2-08 两项、列明阶段 2 仍未做的 T2-09 / T2-10 / T2-11（v0.30 遗留的过期口径）；④§7.7「坐标系统」条补 `LayoutData.positions` 的第二位写入者与画布 `[0.0, 0.0]` 回落，把「画上不重叠」与「槽位全覆盖」分开写；⑤§13.4 交付表增「导入后自动布局（T2-08）」一行（**10 份图**逐张过四条判据、判据落点 **7** 条 + 算法本体 **12** 条单测），验收段进度句的「仍待 T2-08~T2-12」改「T2-09~T2-12」并明写 **T2-08 不关闭五项验收面中的任何一项**；⑥§15 D-13 追加实测（缩放残留由「不好看」变「看不见」，2 / 4 挂载）并建议期限提前到 T2-09 开工前；文末总结改写为 v0.31 叙事（含三处被探针证伪的预设）。**§9.2 / §9.3 逐字未改、§16.1 的 FR 落点与覆盖状态逐字未改（FR-CG-08 行仍写「§6.4 `import` → 自动布局」）、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」的对外承诺逐字未改、§7.6 的六段解析口径与十二条展开口径除末条外逐字未改、§13.4 的 T2-02~T2-07 六行除验收段外逐字未改。`verilite-sim` / `verilite-emit` / `verilite-app` 三个 crate 的实现代码一行都没新写。需求零改动。**
- **003 v0.19 → v0.20**（配套设计版本 v0.30 → **v0.31**）：阶段 2 第七个任务交付版，**动了 T2-08 行的判据列 / 设计文档列 / 复杂度列**——原句「V1—V5 导入后布局合理；无节点重叠」前半句没有观测面，照原样签收等于把一句评价写成一条判据（与本文 §1.1「判据必须落在可观测形状上」冲突）。本版按 T2-05 / T2-06 / T2-07 三行的同一处理方式换成 **① 全覆盖 / ② 无重叠 / ③ 边界归位 / ④ 分层随数据流** 四条 + 确定性一条，**原句的两个观测点逐字保留在新增表述内**（判据只增不减，`check_doc.py` 的「验收列只增不减」同批复跑判绿）；设计文档列由「§6.2.1、FR-CG-08」扩为「§6.2.7、§6.4、§6.2.1、FR-CG-08」（§6.2.1 保留是因为画布读位置与编辑命令写位置两条通道都没变）；复杂度格由「M」改注「**M**（已交付）」，与 T2-04~T2-07 四行的写法对齐（K2 的 `cx()` 只取括号前 token，工时不变）。另改版本头三行与 T0-16 行的配套版本号、§8.1 表后注追加「v0.20 同步」句（**30 套件 / 535 passed / 0 失败**，判据落点未内移故不新增落点条目），并把文末总结段换成「本版事实 + K 系列读数块」写法（口径变化见本节 Decisions 末条）。**任务 ID、依赖边、复杂度分级、工时、两条关键路径、6 个里程碑、A/B 分配逐值未改（K1—K6 与 v0.19 全等：K1 **62 任务 / 130 边**、K2 **53 任务 73.75 天** / **62 任务 82.25 天**、K4 六图 **29/27/5/28/28/10** 并集 **127**、K5 **11 节点 20.25 天** 与 **33 节点 53.50 天 10.70 周**、K6 **A 35 / B 27**）；K7 700 → **477**（001 135 → **88** / 002 375 → **261** / 003 190 → **128**），减少的 223 处全部是随旧复述段落消失的引用，属删减旧文本而非漏计。
- **002 v0.29 → v0.30**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T2-07（`import()` 集成 `validate::check_all` + 对外接口收口）落地登记版，阶段 2 的第六次代码交付**。七组改动：①§6.1 crate 表删掉 frontend 行的「阶段 2 在途 `Source` / `Ast` / `parse` / `elaborate` / `instance_paths`」对外清单，改登记收口后的 `import` / `ImportError` 与 `LoadedProject` 再导出；②§6.4 的「在途接口 T2-02」「在途接口 T2-03」「收口时点」三条改为完成时，并把收口的真实代价写在测试布局上（两份判据测试内移为 crate 内 `#[cfg(test)]` 模块）与随之的死代码清理（`Ident::new` / `Span::join` 删除、`Dir::Inout` 删变体、`instance_paths` 降 `#[cfg(test)]`）；③§6.7 表 `ImportError::Elaborate` 的 DiagCode 由 `Other` 改为「携带原 `DiagCode`（实测给出 `ParamInvalid`）」——与 §6.4 互相矛盾且被实测证伪，属文档漂移；④§12.1 的 `frontend::import` 行由预告改**已交付**并给出 **7** 个用例与分类；⑤§13.4 增「导入校验集成（T2-07）」一行、表后加「判据路径口径」注、把三处失效的 `verilite-frontend/tests/*.rs` 落点改为内移后的文件、改写验收进度句（摘掉「`import` 入口仍未落地」，并明写 **T2-07 不单独关闭本表五项验收面中的任何一项**）；⑥§15 增 **D-12**（需求 §9.3.2 三个导入拒收点实测只有保留名能从 `.v` 到达）与 **D-13**（换工程时存在 egui memory 里的 snarl 视口不随 `reset_view()` 重置），并把 §16.2「本文档版本」由 v0.28 订正为 v0.30（v0.29 级联漏改）；⑦文末总结改写为 v0.30 叙事并**恢复「§9.2 五条『check_doc.py 可校验』约束无脚本可跑」的登记句**（自 v0.23 起写丢七版）。**§9.2 / §9.3 逐字未改（§9.3 三条路径沿用、本版零改动）、§16.1 的 FR 落点与覆盖状态逐字未改、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」的对外承诺逐字未改、§7.6 的六段解析口径与十二条展开口径逐字未改。需求零改动。**
- **003 v0.18 → v0.19**（配套设计版本 v0.29 → **v0.30**）：阶段 2 第六个任务交付版，**动了 T2-07 行的判据列 / 设计文档列 / 复杂度列**——原判据「导入校验失败诊断在面板可见；`LoadedProject.diagnostics` 与 `check_all` 一致」两句各只有一个观测点且都没给判定式：「一致」是比向量还是比条数、「面板可见」是可见标题行还是可见诊断文本、「失败」指四类 `ImportError` 的哪一类。本版按 T2-01—T2-06 的先例换成五组可断言的量（①一致性等式、②成功路径带 `MultiDriver` Warning、③四类失败各按其形状命中、④`Err` 向量长度恒 1 与定位坐标、⑤面板可见 + 失败不换工程 + 换工程作废句柄与选中），**原两句逐字保留在新增表述内**（判据只增不减）。另在 §8.1 表后新增「判据路径口径（v0.19 起）」注——本表 T2-02 / T2-03 / T2-04 / T2-05 / T2-06 五行判据列里的 `verilite-frontend/tests/*.rs` 落点自 002 v0.30 收口起失效，用一条口径注统一说明比逐行改写已验收文本更符合 §1.1；改版本头三行与 T0-16 行的配套版本号，复杂度格改 `**S**（已交付）`（K2 的 `cx()` 取括号前 token，工时不变）。**任务 ID、依赖边、复杂度分级、工时、两条关键路径、6 个里程碑、A/B 分配逐值未改（K1—K6 与 v0.18 全等）**；K7 计数 656 → **700**（001 **133 → 135** / 002 **345 → 375** / 003 **178 → 190**，差额 **44** 全部来自本版新增文字：T2-07 行的判据列与设计文档列、§8.1 表后注、本版总结段）。
- **002 v0.28 → v0.29**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T2-06（DFF 归一化复核 + Resize 插入）落地登记版，阶段 2 的第五次代码交付**。§7.6「展开口径」由十一条增为**十二条**（新增「宽度适配与 Resize 插入（T2-06 已交付）」条，插在「表达式 → 节点树」与「`always` → `Dff`」之间），「表达式 → 节点树」条加一句指向新条的交叉引用，末条「本阶段不做的事」摘掉 T2-06 并把「位宽不等一律出 `WidthMismatch`」更正为「插 `Resize`」、记下 V2 判据的翻转；§6.1 crate 表与 §6.4 模块划分 / 在途接口 / 本阶段不产出共**四处**交付标记同步到 T2-06；§12.1 的 elaborate 行改为五份夹具全部展开 + **63** 个用例并**删除 T2-05 遗留的 `frontend::infer` 行**；§12.3 的 Verilog 夹具读取方补上 `verilite-tests`；§13.4 增「宽度适配（T2-06）」一行、给 T2-03 行的 V2 拒收句加时点限定、改写验收进度句（三项验收面已兑现，V1—V5 全部可展开且 V2 / V3 已跑通仿真，「V1—V5 渲染仿真」只差 T2-08 布局与 T2-12 串演）。**§16.1 的 FR 落点与覆盖状态、§9.2 / §9.3、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」的对外承诺、§7.6 的六段解析口径与 T2-03 九条展开口径中的七条逐字未改。需求零改动。**
- **003 v0.17 → v0.18**（配套设计版本 v0.28 → **v0.29**）：阶段 2 第五个任务交付版，**动了 T2-06 行的判据列 / 设计文档列 / 复杂度列**——原判据「V2 隐式扩展插入 Resize；V3 从 0 起跑」只给两个观测点，既没给「按位宽判 mode」的完整判据（宽源怎么办、`SignExtend` 会不会被产出）、没给 LHS→RHS 回传与嵌套的观测面、也没说清「V3 从 0 起跑」是结构断言还是仿真断言；本版按 T2-01—T2-05 的先例换成七组可断言的量，**原两句逐字保留在新增表述内**（判据只增不减）。另改版本头三行与 T0-16 行的配套版本号，复杂度格改 `**M**（已交付）`（K2 的 `cx()` 取括号前 token，工时不变）。**任务 ID、依赖边、复杂度分级、工时、两条关键路径、6 个里程碑、A/B 分配逐值未改（K1—K6 与 v0.17 全等）**；K7 计数 622 → **656**（001 **125 → 133** / 002 **325 → 345** / 003 **172 → 178**，差额 **34** 全部来自本版新增文字：002 的 §7.6 新增条与 §12.1 / §13.4 改写、本文 T2-06 行判据列与设计文档列、本版总结段）。

- **002 v0.27 → v0.28**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T2-05（子图边界 `PortKind` 按用法推断）落地登记版，阶段 2 的第四次代码交付**。§7.6「展开口径」由十条增为**十一条**（新增「子图边界 PortKind 推断（T2-05 已交付）」条，插在「root 端口名识别」与「两遍建图」之间），T2-04 条的「子图的同名端口不识别…属 T2-05」改为「不按名字识别，走按用法推断（T2-05 已交付）」，末条「本阶段不做的事」摘掉 T2-05 并把口径换成「root 边界恒 `PortKind::Data`、子图边界按用法推断」，**其余八条与原有六段解析口径逐字未动**；§6.4 登记**取消 `infer` 模块**的决定与三条理由、模块划分与在途接口段标题同步、「本阶段不产出的东西」补一句「子图边界推断出的 Clock/Reset 不写激励（需求 §4.6.9 纯连接）」；§6.1 概览行的 `elaborate` 交付标记扩到 T2-03 / T2-04 / T2-05 并写明推断落在本模块内；§12.1 单测表 `frontend::elaborate` 行补推断覆盖面、用例数 46 → **55** 且标「全部零豁免」；§13.1 frontend 职责摘掉 `InferredPort`；§13.4 交付表增「子图边界推断（T2-05）」行、给 T2-04 行的 V5 豁免与 37→46 计数加交付时点限定、验收进度句由「两项已兑现、其余三项仍待」改为**「三项已兑现、其余两项（V1—V5 渲染仿真、编辑期 `MultiDriver` Warning 可见）仍待 T2-06~T2-12」**。**§16.1 的 FR 落点与覆盖状态、§9.2 / §9.3、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」、§6.2.1 端口形状表全部逐字未改**。判据落点 `verilite-frontend/tests/elaborate.rs` **55** 个用例；`Cargo.lock` 仍 **314 packages**，未新增第三方依赖。
- **003 v0.16 → v0.17**（配套设计版本 v0.27 → **v0.28**）：阶段 2 第四个任务交付版，**动了 T2-05 行的判据列 / 设计文档列 / 复杂度列**——原判据「V5 子模块 clk 端口推断为 Clock 边界；诊断有识别提示」只给了一个观测点，既没给 Reset 与 Output 的判据、没界定「不可唯一推断」的外延、也没给识别提示的回显粒度，父图实例端口同步与仿真侧贯通更没有观测面；本版按 T2-01~T2-04 的先例换成**八组可断言的量**，**原两句逐字保留在新增表述内**（判据只增不减）：推断只作用于子图与 params / 端口 kind 两处同时改写、Clock 判据及其规范落点、Reset 判据、Output 纯直通的操作化定义与两条反例、竞争推断的拒收码与逐条提示（含两条窄读）、Enable 分支不可达及导出义务归 T3-05、父图端口自动同步与经 `lower_to_flat` 的时钟边界警告贯通、豁免全部撤销与 55 用例的分类计数。设计文档列由「§7.6、需求 §4.6.11」扩为「设计 §6.4 / §7.6、需求 §4.6.10 / §4.6.11 / §7.5.2、FR-VF-11 / FR-SIM-12」；复杂度格由「M」改注为「**M**（已交付）」。**另给 T2-03 行一处、T2-04 行三处加时点限定**（豁免类别与「子图同名 `clk` 仍是 `Boundary{Data}`」标明交付时点并写明已随 T2-05 撤销或改为推断，用例计数标明「T2-04 交付时」），交付事实本身未改。另改版本头三行、T0-16 行的配套版本号与文末总结段。**任务数、依赖图与边数、复杂度分级、工时、两条关键路径、6 个里程碑、A/B 分配全部零改动**，K1—K6 与 v0.16 逐值相等（K1 **62 任务 / 130 边**、K2 **53 任务 73.75 天** / **62 任务 82.25 天**、K4 六图 **29/27/5/28/28/10** 并集 **127**、K5 **11 节点 20.25 天** 与 **33 节点 53.50 天 10.70 周**、K6 **A 35 / B 27**），**K7 556 → 622**（001 102 → **125** / 002 290 → **325** / 003 164 → **172**，+66 全部来自本版新增文字；**001 侧 +23 而需求文档一字未改**，因为 K7 的分类计数按的是「引用指向哪一份文档」，002 / 003 新增的「需求 §…」引用全部计入 001 侧）。**本文 §2.3 执行状态注与 §17.3 第 5 项逐字未动**——T2-05 是 M 不是 XL，不触发二次拆分要求。
- **002 v0.26 → v0.27**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T2-04（root 端口名识别与 primary 时钟置位）落地登记版，阶段 2 的第三次代码交付**。§7.6「展开口径」由九条增为十条（新增「root 端口名识别与 primary 置位」条，插在「顶层判定」与「两遍建图」之间），末条「本阶段不做的事」摘掉 T2-04 并把「`stimulus` 为空」更正为「只含 root 源节点默认值、`inputs` 为空」，**其余八条与原有六段解析口径逐字未动**；§6.4 在途接口段标题加「T2-04 续写」、末条同步更正；§6.1 概览行与 §6.4 模块划分的 `elaborate` 交付标记由 T2-03 扩到 T2-03 / T2-04；§12.1 单测表 `frontend::elaborate` 行补 root 识别覆盖面、用例数 37 → 46；§13.4 交付表增「root 端口识别（T2-04）」行、给 T2-03 行的用例数加「T2-03 交付时」限定、验收进度句由「其余四项仍待 T2-04~T2-12」改为「两项已兑现、其余三项仍待 T2-05~T2-12」。**§16.1 的 FR 落点与覆盖状态、§9.2 / §9.3、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」、§6.2.1 端口形状表全部逐字未改**。判据落点 `verilite-frontend/tests/elaborate.rs` **46** 个用例；`Cargo.lock` 仍 **314 packages**，未新增第三方依赖。
- **003 v0.15 → v0.16**（配套设计版本 v0.26 → **v0.27**）：阶段 2 第三个任务交付版，**动了 T2-04 行的判据列 / 设计文档列 / 复杂度列**——原判据「V3/V4 导入后为 root；root 尚无 primary 时按声明顺序置第一个 Clock 为 primary」两句都缺口径（前者无观测面、后者的「声明顺序」在非 ANSI 风格下有两个候选），本版按 T2-01 / T2-02 / T2-03 的先例换成八组可断言的量，**原两句逐字保留在新增表述内**（判据只增不减）：顶层判定复核、识别集 12 名逐名断言与三张激励表 3/5/4 计数、primary 的端口表顺序口径、激励默认值与经 `lower_to_flat` 的贯通、V3/V4 豁免收紧为零、四类不识别形状各自的归属任务、多位保留名的拒收码与定位、46 个用例的分类计数。设计文档列由「§5.2、§7.6、FR-VF-11」扩为「设计 §5.2 / §7.6、需求 §4.6.9 / §4.6.11、FR-VF-11」；复杂度格由「M」改注为「**M**（已交付）」。**另给 T2-03 行两处加时点限定**（豁免类别与 37 用例计数标明「T2-03 交付时」，并写明 T2-04 后前一类豁免已撤销），交付事实本身未改。另改版本头三行、T0-16 行的配套版本号与文末总结段。**任务数、依赖图与边数、复杂度分级、工时、两条关键路径、6 个里程碑、A/B 分配全部零改动**，K1—K6 与 v0.15 逐值相等（K1 **62 任务 / 130 边**、K2 **53 任务 73.75 天** / **62 任务 82.25 天**、K4 六图 **29/27/5/28/28/10** 并集 **127**、K5 **11 节点 20.25 天** 与 **33 节点 53.50 天 10.70 周**、K6 **A 35 / B 27**），**K7 517 → 556**（001 85 → **102** / 002 275 → **290** / 003 157 → **164**，+39 全部来自本版新增文字）。**本文 §2.3 执行状态注与 §17.3 第 5 项逐字未动**——T2-04 是 M 不是 XL，不触发二次拆分要求。
- **002 v0.25 → v0.26**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T2-03（`elaborate(Ast) → Project`）落地登记版，阶段 2 的第二次代码交付**。§6.2.1 新增「端口形状表」段（`PortSpec` 结构 + `port_specs` 签名 + 唯一定义处 / 取图集而非 `&Project` / 只可改写 `width` 三条），§6.1 概览行的 core 主要类型补 `port_specs` / `PortSpec`、frontend 行标 `elaborate` 已交付并把在途清单扩到 `elaborate` / `instance_paths`；§6.4 的「模块划分」由四模块改五模块、「收口时点」把 `elaborate` / `instance_paths` 一并纳入 T2-07 的 `pub(crate)` 收口，并新增「阶段 2 的在途接口（T2-03 交付）」段（两个签名 + 失败只带第一条 / `source` 只用于定位 / `instance_paths` 路径与 `lower_to_flat` 同源且是叶子路径前缀 / 本阶段不产出的东西）；§7.6 新增「展开口径」九条，原有「解析器选型」「映射流程」「关键决策」「解析面」「`begin` / `end` 等价口径」「解析不做推断」六段**逐字未动**；§12.1 单测表增 `frontend::elaborate` 行、`frontend::infer` 行补 T2-05 归属；§13.4 交付表增「Verilog 展开（T2-03）」行、验收行补一句进度（其余四项验收面仍待 T2-04~T2-12）。**§16.1 的 FR 落点与覆盖状态、§9.2 / §9.3、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」全部逐字未改**（状态列不是进度读数，见下 Notes）。判据落点 `verilite-frontend/tests/elaborate.rs` **37** 个用例；`Cargo.lock` 仍 **314 packages**，未新增第三方依赖。
- **003 v0.14 → v0.15**（配套设计版本 v0.25 → **v0.26**）：阶段 2 第二个任务交付版，**动了 T2-03 行的判据列 / 设计文档列 / 复杂度列**——原判据「两层嵌套样例通过；实例路径可查询」两句都判不动（「通过」无观测面、「可查询」无路径口径），本版按 T2-01 / T2-02 / T1b-02 的先例换成六组可断言的量，**原两句逐字保留在新增表述内**（判据只增不减）：四份样例展开成功且结构不变量成立（**两类豁免逐条列名**：root 保留名属 T2-04、边界 PortKind 属 T2-05；V1 另有零豁免断言）、`instance_paths` 逐值相等与「实例路径是降级后叶子路径前缀」、四份样例的节点 / wire / 参数实测读数、V2 **应当失败**的 `WidthMismatch` 锚点、参数特化去重与图名规则与三条降级口径、37 个用例的分类计数。设计文档列由「§6.4、§7.6、FR-VF-03」扩为「§6.2.1、§6.4、§7.6、FR-VF-03/09」；复杂度格改注为「已交付；按 a—d 四步执行，未发子 ID」。另改版本头三行、T0-16 行的配套版本号、§2.3 增「执行状态」注、§17.3 第 5 项由「4 个 XL 未二次拆分」更正为「2 个已按单一 ID 交付 + 2 个仍待拆分」与文末总结段。**任务数、依赖图与边数、复杂度分级、工时、两条关键路径、6 个里程碑、A/B 分配全部零改动**，K1—K6 与 v0.14 逐值相等（K1 **62 任务 / 130 边**、K2 **53 任务 73.75 天** / **62 任务 82.25 天**、K4 六图 **29/27/5/28/28/10** 并集 **127**、K5 **11 节点 20.25 天** 与 **33 节点 53.50 天 10.70 周**、K6 **A 35 / B 27**），**K7 478 → 517**（001 81 → **85** / 002 256 → **275** / 003 141 → **157**，+39 全部来自本版新增文字）。
- **002 v0.24 → v0.25**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T2-02（Verilog 最简子集解析）落地登记版，阶段 2 的第一次代码交付**。§6.4 新增「阶段 2 的在途接口」段（`parse` 签名 + 模块划分 + 三条报错口径 + 两个码的划分口径 + 拒收不降级），并把「`infer` 模块的 `Ast`/`InferredPort`/`infer_*`」更正为只剩 `InferredPort`/`infer_*`；§6.1 概览行的 frontend 公共模块清单补 `ast` / `lex` / `span`；§7.6 新增三段（解析面闭集与八档二元优先级、`begin` / `end` 等价口径、解析不做推断），原「解析器选型」「映射流程」「关键决策」三条口径逐字未动；§12.1 的 `frontend::parse` 行由「V1—V5 样例（阶段 2）」占位换成实测覆盖面；§12.3 新增 `verilite-tests/fixtures/verilog/` 一条；§13.4 首次出现交付表（阶段 2 第一行）。**§16.1 未触碰**——该表状态列自 v0.16 起按阶段预告书写，本版不拿它当进度读数（见本节同名 Notes 条）。**代码改动**：`verilite-frontend` 的 `src/ast.rs` 308 行、`src/lex.rs` 529 行、`src/parse.rs` 1200 行、`src/span.rs` 81 行，`src/lib.rs` 由占位改为四个 `pub mod`；`tests/parse.rs` 805 行 / 50 个用例；五份 Verilog 样例入库。
- **003 v0.13 → v0.14**（配套设计版本 v0.24 → **v0.25**）：阶段 2 首个任务交付版，**动了 T2-02 行的判据列**——原句「错误样例给出**可读**诊断」的「可读」无法由测试断言，且原句只点 V1 / V2 / V5，漏掉本任务实际交付的 V3 / V4 两种 `always` 形状；本版按 T2-01 / T1b-02 的先例换成计数与落点（50 个用例 / 23 正向 / 27 拒收与定位），**原两句逐字保留在新增表述内**（判据只增不减）。另改版本头三行、T0-16 行的配套版本号与文末总结段。**任务数、依赖图、复杂度分级、工时、里程碑全部零改动**（T2-03 仍 XL 需二次拆分），K1—K6 与 v0.13 逐值相等，**K7 460 → 478**（001 79 → **81** / 002 244 → **256** / 003 137 → **141**）。
- **002 v0.23 → v0.24**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T2-01（`sverilogparse` spike）结论登记版，零代码改动**。新增 §14.2 R-02 spike 结论（两条证据 + 自写子集的成本口径 + 依赖树现状）；§7.6 的「解析器选型」由 D-02 占位改为「已定：自写最简子集解析」，同节的「映射流程」与「关键决策」两条口径逐字未动——`parse(source) → Ast` 只换了实现主体；§14 风险表 R-02 行由「待 spike」改「已 spike」；§15 的 D-02 转**已关闭**，开工前门注补一句「阶段 2 无未决的开工前设计点」。本版把「结论强于原措辞」写明：R-02 原句是「对 `always` 支持不足」，实测形态是「AST 无落点，表达不出来」。
- **003 v0.12 → v0.13**（配套设计版本 v0.23 → **v0.24**）：阶段 2 开工前置收口版，**动了 T2-01 行的判据列**——原句「spike 结论记录在 R-02；确定前端技术路线」现在有两处落点（§14 行指路 + §14.2 正文）且一半没实测成，照 T1b-02 的先例改成可判定形态并显式写明未实测项；另改 §16 的 R-02 缓冲行、§12 OQ 门注尾句、版本头三行与 T0-16 行的配套版本号。**任务数、依赖图、复杂度分级、工时、里程碑全部零改动**（T2-02 仍 L、T2-03 仍 XL），K1—K6 与 v0.12 逐值相等，**K7 426 → 460**（001 76 → **79** / 002 225 → **244** / 003 125 → **137**）。
- **002 v0.22 → v0.23**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**阶段 1b（T1b-01 / T1b-02 / T1b-03）落地登记版**。**三个任务合为一次级联**的理由：同一交付面拆成三条版本变更会在 002 里出现三次版本头改动而中间没有任何实测差异，那是把文档版本当进度条用。**§7.2 新增「P1 运算落地补充」五条**（操作数按较宽者对齐、缺口补 X；`Mul` 取低 N 位且含 X/Z 输出全 X；移位量是任意位宽的数据端口、含 X/Z 输出全 X、不小于位宽则全部移出输出全 0、空位补 0 且不做符号扩展；6 种比较类输出恒 1 bit 且宽 net 只最低位确定；`ResizeMode::SignExtend` 仍不实现，与 `Bram` / `Dsp` / `Submodule` 同走「输出按 X 解析 + 按原语类别各发一条 Warning」的未交付可见口径）。**§12.1** 的 `sim::eval` 行由「11 种 P0 运算」改「11 种 P0 运算 + 9 种 P1 运算 + LUT」。**§13.3** 由一句话验收扩为交付表三行（P1 原语求值 / 调色板 / 渲染与编辑）+ 验收行点名每条判据落在哪个测试文件 + 新增「参数编辑的本版口径」段。**§16.1 未触碰**：表体「已落地（阶段 1b）」两行（FR-SIM-14 / FR-GUI-21）自 v0.16 基线起就是**按阶段预告**写的，本版交付后由预告变实测；同列「已落地（阶段 2）」14 行与「已落地（阶段 3）」3 行对应的 crate 仍是单行占位实现，该偏差见本节 Notes「§16.1 状态列不是进度读数」。文末总结改写为 v0.23 叙事，v0.22 及以下口径逐字沿用。
- **003 v0.11 → v0.12**（配套设计版本 v0.22 → **v0.23**）：阶段 1b 交付版，**动了 T1b-02 行的 内容列与判据列**：「可拖出、可连线、可编辑参数」→「可拖出、可连线、属性面板按类型给字段」，判据列换成三项可判定观测并显式写明端口位宽编辑本版无入口；另改版本头三行与 T0-16 行的配套版本号，并把 M1b 里程碑行的验收条件列指向同一收窄口径（避免任务行改了、里程碑行还照字面判）。**任务 ID、依赖边、复杂度与工时、两条关键路径、6 个里程碑、A/B 分配逐字未改**（K1 **62 任务 / 130 边**、K2 工时、K4 六图边集、K5 **11 节点 / 20.25 天** 与 **33 节点 / 53.50 天 / 10.70 周**、K6 **A 35 / B 27** 与 v0.11 逐值相等）；K7 计数 410 → **426**（001 **73 → 76** / 002 **217 → 225** / 003 **120 → 125**）。开工前置句同步为「阶段 2 的阶段门（等 T1b-03）已满足」，并如实登记 **002 §15 的 D-09 期限已过而仍未决**（不门控阶段 2 开工，故不卡推进，但多时钟任务落码前须结论）与上两条缺口无任务交付。文末总结改写为 v0.12 叙事，v0.11 及以下口径逐字沿用。
- **002 v0.21 → v0.22**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T1a-11（阶段 1a 测试 + 验收）落地登记版**，两处改动都是验收时才暴露的文档缺口，不是新决策。**§7.7 控制栏段六入口 → 七入口**：补 `丢弃修改`，写明它来自需求 §4.6.2 给 pending 态写的两个出口（FR-GUI-09 的入口清单只列了「应用修改」，本文照抄即漏）；置灰门取 `is_pending()`；「丢弃只回退编辑」——句柄、`tick`、DFF 状态、`break_at` / `reset_at` 一概不动，与「应用修改」任一步失败保留旧网表是同一条不变量的两面，差别只在旧状态是退回快照还是继续往下跑。**§6.6** `discard` 约束条点名其唯一 UI 入口并划出边界。**§12.2 新增计数器 golden 段**：`counter4.v`（Icarus testbench，定义表）+ `counter4.golden.txt`（16 个上升沿，第 N 行 = tick `2N`，`period_cycles = 1` 一周期两 tick、首个上升沿在 tick 0，bootstrap 不入沿序）+ `phase1a_counter.rs`（逐条比对且连沿间隔一起判），并写明本机跑不了 Icarus、交叉核对列外部待办、口径固定「表是基准，不得改表迁就仿真结果」。**§12.3** 补 `verilite-tests/fixtures/waveform/` 一行。**§13.2** 交付表三处（控制栏入口清单、「`ui::control` 六入口」改七入口、`discard` 行补 UI 入口）与验收行两处括号注（golden 表含沿间隔、置灰门）。**§9.3 逐字未改、§16.1 的 FR 落点与覆盖状态零改动、需求零改动。**
- **003 v0.10 → v0.11**（配套设计版本 v0.21 → **v0.22**）：阶段 1a 验收落地版，**动了任务行的 内容列**（上一次动任务是 v0.7 改 T1a-06 的验收列）：版本头三行与 T0-16 行的配套版本号 + **T1a-08 行**补「丢弃修改」 + **T1a-11 行**把「计数器仿真波形对照 Icarus」换成 golden 表口径 + 交叉核对外部待办。**判据列、任务 ID、依赖边、复杂度、工时、两条关键路径、6 个里程碑、A/B 分配逐字未改（K1—K6 与 v0.10 全等）**；文末总结改写为 v0.11 叙事（两处缺口的挖出过程、为什么不新增任务行也不动依赖图），K7 人工抽查点由「§5.7 与 §6.6 同码引用」换到「同一事实两处书写」（入口清单两处、tick 口径三处）。K7 计数 420 → **410**（001 **70 → 73** / 002 **230 → 217** / 003 **120 → 120**；001 侧 +3 是本版 T1a-11 行与总结新增的「需求 §9.4」「需求 §4.6.2」引用，002 侧 −13 是 v0.10 前段叙事（三个对应点指向 §5.7 / §6.3 / §6.6 / §7.7 / §9.3 的那批引用）随该段被替换而消失，**属删减旧文本而非漏计**）。
- **002 v0.20 → v0.21**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T1a-10（rebuild pending 推导 + 应用修改 + 状态延续）实现同步版**。**§5.7** 流程图由两段扩为三段（降级 / 延续 / 提交），补 `init_check 在任何改动之前`、延续失败分支（`RebuildError::IncompatibleNetlist` → 旧句柄原样放回、不提交、pending 保留、诊断面板报错）与成功分支的 `mark_applied()` / `break_at` / `forget_run()`；**关键决策 5 → 9 条**，新增四条口径：①pending 在**每帧顶部**判定即暂停，不等「应用修改」（pending 期间画布上是新图、句柄跑的是旧网表，再推进把两者错开）；②匹配不上的 DFF **初始化为 X 而不是 `init`**（`init` 是上电初值，「新网表里没有这个实例」不等于「它从没上过电」）；③**Input 的待生效值按新网表激励重新排队，不携带旧内核队列**（即本表上方 D-11 那条决策）；④**事件桶整块作废后以当前 tick 重锚上升沿**，与 `new()` 的 tick 0 上升沿同一口径；另把两条既有决策精确化：断点归 app 侧 tick 标记（与复位竖线同一机制、颜色相异，内核不为此新增接口，首次建句柄不标）、撤销/rebuild 不回滚仿真时间扩写为 `tick` **与 `cycle` 都沿用**（周期变了按新周期计增量，不重算历史周期号）。**§6.3** `SimHandle::rebuild` 由「随 T1a-10 交付」的占位口径改为落地语义（`init_check` 前置 → 按 `InstancePath` 延续 → 失败时句柄不变）。**§6.6** `EditorHandle` 拆出 `pub fn mark_applied(&mut self)`（`applied_snapshot = project.clone(); applied_revision = revision`），`apply()` 注释改「只降级出网表，不提交」、`applied_snapshot` 注释改「`mark_applied()` 时保存」，`discard()` 措辞改「每次提交一份」，并新增约束条目「应用修改 = 降级 → 延续 → 提交三步」。另记一处既有缺陷的修法：合一实现下 rebuild 被拒时 pending 已被清、用户改动无处可退，故提交动作必须由 app 在 `rebuild` 成功后单独发起。**§7.7** 控制栏段补 pending 即暂停、三步提交与 `break_at` 归属；波形视图段的竖线由一条改两条（复位 / 断点，颜色相异，「断点 @ N」标签与 `break_at` 同源）。**§13.2** rebuild 交付行重写、验收行补四条（pending 时暂停 / 应用修改后状态延续 / 断点标记 / 失败保留旧网表与 pending）。**§15** 新增 **D-11** 并直接标**已关闭**（决策期限「阶段 1a T1a-10」，不属开工前门注的五个「阶段 N 开工前」条目）。**§9.3 逐字未改、§16.1 的 FR 落点与覆盖状态零改动、需求零改动。**
- **003 v0.9 → v0.10**（纯再绑定，配套设计版本 v0.20 → **v0.21**）：版本头四行与 T0-16 行的配套版本号；文末总结改写为 v0.10 叙事，登记「T1a-10 交付为何不改动本文任何任务行」——两条落点理由：T1a-10 行的裸「§5.7」在 v0.21 只是分段数与关键决策条数变了、语义仍是「编辑后重建的契约」；§6.6 拆出 `mark_applied()` 后，T1a-07 行的「`apply` 失败保留旧网表」判据由更强的形态满足。同时登记三条判据在 002 v0.21 的对应段（§7.7 控制栏段 / §5.7 延续规则 + §6.3 + §6.6 两步拆分 + §7.7 波形视图段 / §5.7 结构校验前置 + §6.6 失败路径经 §9.3 落诊断），把 K7 人工抽查点从「§7.7 由四段扩到七段」换到「§5.7 与 §6.6 同码引用」，并删除 v0.9 遗留的一段重复的「K7 全绿不等于引用正确」（v0.8 的「§6.6」那一段未随上版收口，属编辑遗留）；开工前置句补记 **D-11 属任务内决策、不门控开工**，设计侧开工前门仍是 D-01 / D-08 / D-10 三条已关闭。K7 计数 414 → **420**（001 **70 → 70** / 002 **224 → 230** / 003 **120 → 120**；+6 全部来自本版文末总结新增的指向 002 的引用，**任务表与其余各节未增删引用**）。**任务表、依赖图、复杂度与工时、两条关键路径、6 个里程碑、A/B 分配逐字未改（K1—K6 与 v0.9 全等）。**
- **002 v0.19 → v0.20**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T1a-08（控制栏 / 仿真回显 / 波形视图）实现同步版**。§7.7 新增四段：**控制栏**（六入口、运行态帧序「每帧先 `advance_run` 续跑再画按钮、剩余归零即自动退出运行态」、置灰门、运行期自行 `request_repaint()`、复位不重置 tick 而记 `reset_at`、`FEEDBACK_FRAMES = 3` 按帧不按秒、活跃集合每帧从事件队列收口、pending 提示不进 `DiagCode`）；**仿真回显**（五档归约含**总线档**、五档字形与颜色两两相异由单测强制、只在 root 图着色、端口槽位取 `Node.ports` 下标、改名后须重新应用才取得到值）；**连线取值片**（由 app 侧 `Order::Foreground` 叠层自绘 + 手动命中，叠层不注册 widget，远档不画片）；**波形视图**（阶梯线由「旧电平持续到此刻 + 垂直跳变」两点补齐、`MAX_TRACES = 64` 且聚焦那条始终保留、**聚焦是高亮不是过滤**、聚焦晚一帧生效）。§14.1 约束 **11 → 13** 项：新增 **C-12**（`egui-snarl` 0.12 的 `has_wire_widget` / `show_wire_widget` 在全 crate 无调用点，是死钩子——连线文字只能 app 自绘）与 **C-13**（egui 0.36 的 CLICKED 标志要求按下帧该 widget 已被判为悬停，而悬停判定取上一帧布局，故**刚由禁用变亮的按钮下一帧点不动**；真人无感、无头测试须在换态后先跑一帧），总结论句同步改「13 项」。**§14.1 帧预算在 1a 最终布局下重测**：500 节点夹具稳定帧挂载 420 → **399**（底栏多出波形面板），release 七次运行均值 2.49—3.41ms / 峰值 3.49—5.16ms / 掉帧 0；新增**夹具二**（500 节点两两连成 250 根线 + 仿真句柄 + 中档全挂载 + 250 张取值片与 64 条迹线）release 均值 6.09—6.57ms / 峰值 8.39—10.82ms。§13.2 交付表增「控制栏 / 回显 / 波形落点」一行、验收行补三条（点连线取值片后波形聚焦、暂停后一帧也不推进、运行中每帧推进不超过帧预算）。§15 **D-01 关闭**（`egui_plot` 0.37 折线画阶梯线已落码，阶段 1a 无未决开工前设计点）。**§4.10 / §6.6 / §6.7 / §9.2 / §9.3 / §16.1 逐字未改，需求零改动。**
- **003 v0.8 → v0.9**（纯再绑定，配套设计版本 v0.19 → **v0.20**）：版本头四行与 T0-16 行的配套版本号；文末总结改写为 v0.9 叙事，登记「T1a-08 交付为何不改动本文任何任务行」与三条判据在 002 v0.20 的对应段（控制栏 / 波形视图 / 连线取值片），并把 K7 人工抽查点从「§6.6 同码引用」换到「§7.7 由四段扩到七段」；开工前置句的设计侧门清单改为 **D-01 / D-08 / D-10 全部关闭**。K7 计数 404 → **414**（001 **70 → 70** / 002 **214 → 224** / 003 **120 → 120**；+10 全部是本版文末总结新增的指向 002 的引用（§7.7 三个段名落点、§14.1 C-12、§15 D-01、§11.2、§4.10、§6.6 等），**任务表与其余各节未增删引用**）。**任务表、依赖图、复杂度与工时、两条关键路径、6 个里程碑、A/B 分配逐字未改（K1—K6 与 v0.8 全等）。**
- **002 v0.18 → v0.19**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**T1a-06 `SimHandle` 实现同步版**。§6.6 接口块与落码对齐——新增 `DEFAULT_RUN_CYCLES_MAX = 1_000_000` / `DEFAULT_FRAME_BUDGET = 256` 两个默认常量（GUI 的 N 上限与每帧预算取常量，不在 UI 侧写字面量）、app 侧单点转换 `step_error_diagnostic(e: &StepError) -> Diagnostic`（§6.7 三行映射的实现入口，调用方不再自己 match 变体），并给 `rebuild` 标注**随 T1a-10 交付**（内核 `Simulator::rebuild` 未实现，本版不声称该接口可用）；§6.6 增「落地补充」四条：一帧内多步的 `StepOutcome` 按步序合并（不重排，§7.2 确定性顺序在分片后仍成立）、`take_events` / `take_diagnostics` 转发内核队列的 drain 语义、`query_signal` 对未登记 ID 返回空向量而不 panic、默认值以常量给出；**契约第 6 条口径精确化**：v0.18 的「`run_cycles` 自身不会返回 `NoPrimaryClock`」只在**选线**意义下成立——主时钟存在却被激励停着时（需求 §4.6.5 的空转不算周期），分片第一步的 `step_cycle` 仍报该错并按第 9 条终止本次运行，现改写为「选线本身不撞上该错，该错只可能由 `step_cycle` 产生」。**§9.3 逐字未改、§13.2 逐字未改、§16.1 的 FR 落点与覆盖状态零改动、本版不引入任何 OQ 引用。**
- **003 v0.7 → v0.8**（纯再绑定，配套设计版本 v0.18 → **v0.19**）：版本头四行与 T0-16 行的配套版本号；文末总结改写为 v0.8 叙事，并登记「T1a-06 交付为何不改动本文任何任务行」——交付事实登记在本节，003 无状态列，改行会使 K1 的六列口径与 130 条依赖边无谓重测。K7 计数 410 → **404**（001 **68 → 70** / 002 **217 → 214** / 003 **125 → 120**；001 侧上升是 v0.8 总结新增两处「需求 §」引用，002 / 003 侧下降源于把 v0.7 总结的历史段压缩为索引句，**属删减旧文本而非漏计**）。**任务表、依赖图、复杂度与工时、两条关键路径、6 个里程碑、A/B 分配逐字未改（K1—K6 与 v0.7 全等）。**
- **002 v0.17 → v0.18**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**OQ 门 ② 收口版**。§4.10 `StepError` 增第三变体 `RunCyclesLimitExceeded`；§6.6 增「`run_cycles` 的准入与分片契约」九条 + `advance_run` / `pending_cycles` / `frame_budget`；§6.7 增该变体行（`Other` / Error / 暂停仿真）；§7.7 与 §8.1 的推进段改指 `advance_run` 并统一 M 单位；§9.4 增「`run_cycles` 超上限」恢复行；§13.2 交付表增「运行 N 准入」行、无主时钟行改述为「按 `step_delta` 计步（需求 FR-GUI-09）」、验收行补两条；§15 增 **D-10** 并直接标**已关闭**、开工前门注同步；**§9.3 逐字未改**（新变体的汇入归属由该节裸 `StepError` 覆盖，自带性判「不自带」与既有声称一致）。**需求零改动、§16.1 的 FR 落点与覆盖状态零改动。**
- **003 v0.6 → v0.7**（配套设计版本 v0.17 → **v0.18**）：本文 §3 原则 8 改「① ② ④ 已关闭，仅 ③ 未结论」，前提句「② ③ 亦有结论」改「③ 亦有结论」；§12「OQ 门」② 行状态转「已关闭」且后果列改过去式、表后注补「阶段 1a 全部 11 个任务可开工」并把 D-10 与 ② 对齐为同一结论两面；§13 前提句与阻塞警告 ② 行同步；§14 M1a 验收条件补 `run_cycles` 两项；§15.2 分配核验句改「B 剩余动作只有推进 ③」；§16 的 OQ ② 风险行标已关闭；**§17.3 第 4 项由待办清单改写为落点对账**（含原清单未预见的三处接口补齐）；TX-04 的 ② 转「已完成」及其表后注；T0-16 配套版本号 v0.16 → v0.18；**T1a-06 验收列删「阻塞项，OQ ② 未结论前本任务不得开工」，换为三条可判定判据**。**任务 ID、依赖边、复杂度、工时、两条关键路径、A/B 分配逐值未改（K1—K6 与 v0.6 全等）**；K7 计数 398 → **410**（001 **71 → 68** / 002 **197 → 217** / 003 **130 → 125**——002 侧上升源于对账与契约段的新增引用，001 / 003 侧下降源于文末总结把 v0.5 的历史段压缩为索引句，**是删减旧文本而非漏计**）。
- **002 v0.16 → v0.17**（绑定需求仍 v0.5.13；版本头 + §16.2 同步）：**阶段 0 收尾与阶段 1a 实现同步**，逐块清单见 002 文末总结。**①** 新增 §14.1 R-01 spike 结论 C-1~C-11 与版本绑定 / egui 0.36 破坏性变更 / wgpu 30 配置 / 无头验证局限，§14 R-01 行由「待 spike」改为「已 spike」，§7.7 坐标系统与面板落点两段补画布侧口径；**②** §7.2 增「内核落地补充」十条，§6.2.3 与 §7.3 补连接索引 `FlatEndpoint` / `loads` / `ends` 与 net 合并判据，§15 新增 **D-09**（非 primary Clock 的沿排产与对齐未定义，阶段 1a 结束前须有结论）；**③** T1a-09（FR-GUI-16 / FR-GUI-24）：§6.2.1 增 `recover_removed_key` / `clear_removed_key`、§7.1 增 `Command::DropRemovedKey { index, key }`、§7.7 补诊断面板 `ui::diag` 与第三页签 `ui::keys`、§7.8 拆出条目消费的两条路径并写明恢复 / 清理不回填激励值、§9.2 与 §6.2.2 把 `StimulusKeyOrphaned` 的生产者由「加载/导入」扩为「加载/导入 + 编辑期工程级复检」（严重级仍 Info 不变）、§13.2 交付行补接口名；**④** §16.3 补 **OQ-34** 行（§6.2.3 引用 `Signal` 不得带 `driver`），表前注 25 → **26**；§14.1 的 500 节点帧预算数值改为 1a 布局下重测的实测区间。
- **003 v0.5 → v0.6**（纯再绑定）：版本头四行配套设计版本 v0.16 → **v0.17**，文末总结首句改为本版叙事、提交前断言句改标「由 `tools/check_doc.py` 对 002 v0.17 复跑 K1—K7」，K7 计数 397 → **398**（002 引用 196 → **197**，因总结新增一处 §14.1 引用）。**任务表、依赖图、复杂度与工时、关键路径、里程碑、A/B 分配逐字未改。**

### Notes

- **本版（T4-03）读数**：`cargo fmt --all --check`、`CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets -j 1 -- -D warnings`、`CARGO_INCREMENTAL=0 cargo test --workspace -j 1` 均退出码 **0**；全仓 **41 套件 / 728 passed / 0 failed / 0 ignored**。分布：app 单测 **59** + app 集成 **175**、core **152**、emit **64**、frontend **115**、sim **79**、`verilite-tests` 集成 **84**；另有 **6** 个 doc-test 套件（均 0 用例），不计入 41。文档门禁在 K7 实测回填后复跑。
- **本版（T4-03）交付事实**：FR-GUI-19 已落地；`.vvec` 可原子加载并驱动已应用网表，替换 / 失败 / EOF / rebuild 行为有定向判据，向量不进入 Project JSON。尚未完成：T4-04、TX-02 / TX-03、Icarus 实跑对照与 M4 验收。D-09 未因本版改变或关闭。
- **本版（T4-02）读数**：`cargo fmt --all --check`、`CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets -j 1 -- -D warnings`、`CARGO_INCREMENTAL=0 cargo test --workspace -j 1` 均退出码 **0**；全仓 **39 套件 / 713 passed / 0 failed / 0 ignored**。分布：app 单测 **59** + app 集成 **172**、core **148**、emit **64**、frontend **115**、sim **78**、`verilite-tests` 集成 **77**；另有 **6** 个 doc-test 套件（均 0 用例），不计入 39。文档门禁在 K7 实测回填后复跑。
- **本版（T4-02）交付事实**：FR-GUI-14 已落地；小地图覆盖裁剪外的全图节点与连线，点击居中不改模型或导航。尚未完成：T4-03 / T4-04、TX-02 / TX-03、行为模块 Icarus 实跑对照与 M4 验收。D-09 未因本版改变或关闭。
- **本版（T4-01）读数**：`cargo fmt --all --check`、`CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets -j 1 -- -D warnings`、`CARGO_INCREMENTAL=0 cargo test --workspace -j 1` 均退出码 **0**；全仓 **38 套件 / 705 passed / 0 failed / 0 ignored**。分布：app 单测 **56** + app 集成 **167**、core **148**、emit **64**、frontend **115**、sim **78**、`verilite-tests` 集成 **77**；另有 **6** 个 doc-test 套件（均 0 用例），不计入 38。文档门禁在 K7 实测回填后复跑；BRAM X→1 不产生写沿由跨 crate 判据钉住。
- **本版（T4-01）交付事实**：BRAM / DSP 已可实例化、降级、仿真并导出真实行为模块，不再是「未交付」探针；`Outcome::Undelivered` 与 sim 未交付回归统一改指 `Submodule`。尚未完成：行为 Verilog 的 Icarus 实跑对照、T4-02~T4-05、TX-02 / TX-03 与 M4 验收。D-09 未因本版改变或关闭。
- **本版（T3-01~T3-20）交付事实**：`verilite-emit` 从占位变为确定性结构化导出器（`emit.rs` **2196** 行 / **64** 条单测，`naming.rs` **151** 行）；`verilite-core/src/project.rs` 落显式版本迁移与迁移后校验；`verilite-frontend` 只补 Async-Reset 回读拒收及其诊断测试。互逆基础设施与 **35** 份磁盘 JSON 夹具落 `verilite-tests`，结构 distinct **31** + Lut distinct **3**；8 个阶段 3 集成套件共 **35** 条判据。阶段 3 交付时 Bram / Dsp 空桩、Async-Reset DFF 与 Enable 边界均按明确边界处理，不冒充功能互逆；Bram / Dsp 已由 T4-01 升级为行为节点。阶段 3 累计代码 / 夹具改动 **58 个文件（含 T3-10）+10987 / −33 行**（T3-10 提交前实测），未新增第三方依赖。
- **本版（T3-10）读数**：`cargo fmt --all --check`、`CARGO_INCREMENTAL=0 cargo clippy -j 1 --workspace --all-targets -- -D warnings`、`CARGO_INCREMENTAL=0 cargo test -j 1 --workspace` 均退出码 **0**；全仓 **37 套件 / 696 passed / 0 failed / 0 ignored**。分布：app 单测 **56** + app 集成 **167**、core **148**、emit **64**、frontend **115**、sim **74**、`verilite-tests` 集成 **72**。`-j 1` 与 `CARGO_INCREMENTAL=0` 仍是本机硬门槛；文档门禁 `python tools/check_doc.py` 在 K7 实测回填后复跑。
- **本版（T3-10）提交状态**：新增 `verilite-tests/tests/t3_10_acceptance.rs` 与 002 v0.37 / 003 v0.26 / 本节同批显式暂存；新测试先 `git add -N` 才进 diff / stat。**未推送远端**，不 amend、不重写历史。
- **v0.36 曾是阶段 3 开工前置文档批，当时不声称 emit 已实现**：`verilite-emit/src/lib.rs` 仍只有 crate 文档，公开 API、映射器、版本迁移与互逆 fixture 均待 T3-01 起交付。D-07 关闭的是范围，不是实现进度；002 §16.1 的 65 / 6 计划覆盖统计不翻转。
- **实现进度**：阶段 0 **T0-01~T0-17**、阶段 1a **T1a-01~T1a-11**、阶段 1b **T1b-01~T1b-03 全部交付**。上一版（阶段 1b）新增：`verilite-sim` 的 `prim` 求值分派补齐 9 种 P1 运算 + 内核单测 `the_p1_operators_drive_their_output_net`；`verilite-app` 的 `ui::palette::P1_KINDS` 把 9 种节点追加进调色板（根图 **29** 项 / 子图 **26** 项，P1 运算不进需求 §7.9 的 20 种清单）；判据测试 `palette_drop`（拖出后属性面板给「该类型无可编辑参数」）、`canvas_render`（标题与引脚文字进画布）、`node_editing`（P1 节点改名持久化）各补一条通路；`sim_panel` 新增 `every_p1_operator_simulates_through_the_apply_path`——走「应用修改」的降级→内核路径逐条核对 9 个输出 net 的取值与位宽，并断言诊断里不出现未交付文案、单步后取值不漂移。**阶段 1b 时「未交付必须可见」的探针从 P1 节点改指 `Bram`；该探针自 T4-01 起改指 `Submodule`**，该不变量没有因 P1 交付而变松。**本版交付阶段 2 的 T2-02**：`verilite-frontend` 由占位实现换成 `ast` / `lex` / `span` / `parse` 四个模块，判据测试 `verilite-frontend/tests/parse.rs` 50 个用例（23 条正向形状 + 27 条拒收与定位），样例夹具 `verilite-tests/fixtures/verilog/` 五份入库；`verilite-emit` 与 `verilite-tests` 的两个 crate 侧仍是占位实现，`parse` 之后没有任何 `Project` 产出——**该句自本版 T2-03 起不再成立**。**本版交付阶段 2 的 T2-03**：`verilite-frontend` 增 `elaborate` 模块（**1795** 行），`Ast` 现在能展开成 `Project`；判据测试 `verilite-frontend/tests/elaborate.rs`（**915** 行 / **37** 个用例：5 条夹具判据 + 2 条层次与实例路径 + 4 条参数特化 + 10 条数据路径映射 + 16 条拒收与定位），V1 / V3 / V4 / V5 四份样例展开成功、V2 按需求 FR-VF-10 在 Resize 缺口处出 `WidthMismatch`（属 T2-06，**应当失败**）。`verilite-core` 只把既有的 `port_specs` / `PortSpec` 提为公开并把入参由 `&Project` 改为图集，`GraphEditor` 三处调用同步改传 `&self.project.graphs`，**编辑语义零改动**。**展开产出的 `Project` 还不能仿真也不能渲染**：`stimulus` 为空（T2-04）、全部边界节点是 `PortKind::Data`（T2-05）、不插 `Resize`（T2-06）、节点位置为默认值（T2-08），故阶段 2 的五项验收面仍完整待交付——**该句自本版 T2-04 起部分不再成立**：`stimulus` 已含 root 源节点的默认值，五项验收面里「root 时钟源识别」与「单模块导入为 root」两项已兑现（后者由 T2-03 的 `pick_root` 交付、本版复核）。**上一批（阶段 1b）的 002 §13.3 判据逐条去向**：可拖出 → `palette_drop`；渲染 → `canvas_render`；参数编辑 → `node_editing` + 属性面板的「该类型无可编辑参数」文案（收窄口径见上「参数可编辑」那条决策）；仿真单测 → `prim` 单测 + `sim_panel` 的验收条。**003 §14 的 M1b 验收条件现可签收。****阶段 2 已开工**（T2-01~T2-12，Verilog 前端 + 自动布局 + 层次导航 + 封装子模块 + 编辑期 `MultiDriver` Warning），其阶段门「等 T1b-03 完成」已满足。**上一批交付阶段 2 的开工前置 T2-01**：spike 已做完、结论为「不足」、D-02 已关闭，前端路线定为自写最简子集解析（002 §7.6 / §14.2），解析器已随本版 T2-02 交付——`verilite-frontend` 的依赖仍是 `verilite-core` + `thiserror`，**未新增第三方依赖**。**本版交付阶段 2 的 T2-04**：`verilite-frontend/src/elaborate.rs` 由 **1795** 增至 **1901** 行（新增 `root_source_kind` / `Build::source` / `root_stimulus` 三处，`Shared` 增 root 身份字段与三张源名表，`Build` 增 `is_root`），root 的保留名 `input` 端口现在建成 `Clock`/`Reset`/`Enable` **源节点**并写激励默认值，primary 只给端口表顺序里的第一个 Clock；`verilite-frontend/tests/elaborate.rs` 由 **915** 增至 **1178** 行 / 由 **37** 增至 **46** 个用例（新增 9 条：识别集全 12 名、primary 按端口表顺序、无保留名即无激励、近似名不识别、Reset/Enable 默认值、子图不识别、多位保留名拒收、`output` 保留名留给加载校验、primary 经降级进网表），**V3 / V4 的 `check_all` 断言由「两类豁免」收紧为零豁免**，V5 只剩子图边界推断一类豁免（T2-05）。`verilite-core` **本版零改动**（`is_reserved` 与三类激励结构都是既有公开面）。**展开产出的 `Project` 仍不能渲染仿真**：子图边界全 `Data`（T2-05）、不插 `Resize`（T2-06）、`import` 入口未落地（T2-07）、节点位置为默认值（T2-08），故阶段 2 五项验收面里其余三项（V1—V5 渲染仿真、子模块端口推断、编辑期 `MultiDriver` Warning 可见）仍待交付——**该句自本版 T2-05 起再收缩一项**。**本版交付阶段 2 的 T2-05**：`verilite-frontend/src/elaborate.rs` 由 **1901** 增至 **2055** 行（新增 `KindUse` / `BoundaryRef` 两个内部结构、`Build` 的 `uses` / `boundaries` 两张登记表与 `note_use` / `infer_boundary_kinds` / `passthrough_kind` / `ambiguous` 四处，`resolve` 由 `&mut self` 放宽为 `&self` 以便推断期复用同一条别名解析路径），子图边界的 `PortKind` 现在按用法推断，root 边界仍恒 `Data`、子图内仍无源节点；`verilite-frontend/tests/elaborate.rs` 由 **1178** 增至 **1369** 行 / 由 **46** 增至 **55** 个用例（新增 9 条：复位条件推断、Output 直通传递、非对齐位不算直通、多驱动不算直通、竞争推断拒收与提示、同 kind 多次不算竞争、root 非保留名馈线触发兼容矩阵拒收、子图 enable 形状仍拒收、推断经降级贯通到时钟边界警告）。**测试里的豁免机制本版整轮清零**：T2-03 的两类豁免（root 保留名属 T2-04、边界 `PortKind` 属 T2-05）到本版全部撤销，`assert_sound` 与按字符串列名的 `assert_no_errors_except` 两个辅助函数连同机制一并删除，55 条判据全部断言 `check_all` 零 Error；`assert_boundary` 加强为同时断言边界节点 `params` 与其端口 `kind`。推断结果的可观测性由仿真侧收尾：V5 经 `lower_to_flat` 后 `clock_boundary_warnings` 为空，留空 `.clk()` 则恰出一条 `ClockBoundaryUnconnected`（需求 FR-SIM-12 / OQ-59）。`verilite-core` **本版零改动**。展开产出的 `Project` 现仍不能渲染仿真：不插 `Resize`（T2-06）、`import` 入口未落地（T2-07）、节点位置为默认值（T2-08），故五项验收面里剩余两项（V1—V5 渲染仿真、编辑期 `MultiDriver` Warning 可见）待 T2-06~T2-12。**本版交付阶段 2 的 T2-06**：`verilite-frontend/src/elaborate.rs` 由 **2055** 增至 **2090** 行（新增 `operand` / `resize` 两处，`assign` 的位宽不等分支由拒收改为调 `resize`，实例输出连接换一条专用诊断文案，`width_err` 去掉已不成立的「需要插入 Resize（属 T2-06）」字样，并把 T2-04 挪错位置的 `graph_name` 文档注释归位），**DFF 归一化未重写**（T2-03 已实现，`git show` 复核）；`verilite-frontend/tests/elaborate.rs` 由 **1369** 增至 **1573** 行 / 由 **55** 增至 **63** 个用例（新增 8 条：宽源截断、LHS→RHS 回传到两个加数、嵌套逐层插入、有位宽字面量补零、无位宽字面量永不插入、位选源先 Slice 再 Resize、DFF 操作数适配到寄存器位宽、实例输出侧仍拒收；三条旧判据随口径翻转重写，`elaborate_err` 删除），**39 条正向判据全部零豁免**；新增 `verilite-tests/tests/t2_06_resize.rs`（**156** 行 / **4** 个用例）承担跨 crate 的导入→降级→仿真验收：V2 的 4 位和零扩展进 8 位端口（4 组输入逐组核对）、9 位加法进位落到 bit 8（255+1=256 / 255+255=510 / 128+128=256）、Truncate 只留低 4 位（0xAB→0xB / 0xFF→0xF / 0x10→0）、V3 第 0 周期 `q=0` 且逐沿加一到 15 再回卷。`verilite-core` **本版零改动**，**未新增任何依赖**（`Cargo.lock` 仍 **314 packages**）。**V1—V5 五份夹具首次全部展开通过**，V2 的拒收锚点翻转为插入锚点。展开产出的 `Project` 现仍不能渲染仿真：`import` 入口未落地（T2-07）、节点位置为默认值（T2-08），故五项验收面里剩余两项（V1—V5 渲染仿真、编辑期 `MultiDriver` Warning 可见）待 T2-07~T2-12——**该句自本版 T2-06 起再收缩一项**（「不插 Resize」已不再是阻塞项）。**本版交付阶段 2 的 T2-07**：`verilite-frontend` 新增 `import.rs`（**46** 行）把 `parse` → `elaborate` → `validate::check_all` 串成需求 §4.6.1 的单一入口，**同版完成设计 §6.4 的对外接口收口**（五个模块降 crate 内可见，公开面只剩 `import` / `ImportError` 与 `LoadedProject` 再导出，`Ident::new` / `Span::join` / `Dir::Inout` 随之删除、`instance_paths` 降 `#[cfg(test)]`），两份判据测试内移为 `src/parse_tests.rs`（**50** 条）与 `src/elaborate_tests.rs`（**63** 条）且用例逐字未删；判据落 `verilite-tests/tests/t2_07_import.rs` **7** 条（**213** 行：一致性等式、成功带 Warning、四类失败按形状、向量长度与定位）与本版新增的 `verilite-app/tests/verilog_import.rs` **6** 条（**184** 行：无头 GUI 的面板可见、失败不换工程、换工程作废句柄与选中、缩放跨工程残留的现状）；`verilite-app` 侧新增 `bridge::import_verilog_file` 与 `ui::project::Paths`（顶栏两个路径框，「导入 Verilog」按钮）；`verilite-tests/tests/t2_06_resize.rs` 的入口由 `parse` + `elaborate` 改调 `import` 并落临时 `.v`（**判据只换入口、不改断言**）。`verilite-core` **本版零改动**，**未新增任何依赖**（`Cargo.lock` 仍 **314 packages**）。**两条由探针实测推翻的预设**见本节 Decisions 第二与第四条。**展开产出的 `Project` 现首次能一步 `import` 得到并带 `check_all` 结论**：T2-07 的交付面已闭合，但 V1—V5 渲染仿真仍差 T2-08 自动布局（节点位置仍为默认值）、编辑期 `MultiDriver` Warning 可见仍属 T2-11，故本版**不关闭阶段 2 五项验收面中的任何一项**，剩余两项待 T2-08~T2-12——**该句的「仍差 T2-08 自动布局」自本版起不再成立**。**本版交付阶段 2 的 T2-08**：`verilite-core/src/layout.rs` 由 **81** 增至 **485** 行（新增 `auto_layout` 纯函数、三档分层的 `layering` / `rank_layers`、前驱表 `layer_inputs`、同列重心 `barycenter`、两个间距常量，并补 **12** 条算法单测：空图 / 单节点 / 链 / 扇出 / 全覆盖 / 计数环 / 组合环 / 自环 / 被驱动的 `Input` / 直通 `Output` / 确定性与排序 / 列居中），`verilite-core/src/lib.rs` 再导出 `auto_layout` 与两个常量，`verilite-frontend/src/import.rs` 由 **46** 增至 **51** 行、在 `check_all` 通过后逐图写入 `layout.positions`——**这是全仓 `auto_layout` 唯一的生产调用点**（`grep auto_layout` 除签名、再导出与 core 侧测试夹具外零命中）；新增 `verilite-tests/tests/t2_08_layout.rs`（**278** 行 / **7** 条夹具判据：①—④ 逐图跑满 10 份图、V2 四个全加器逐列递进、V2 的 `Resize` 落在子模块与边界之间、V3 断环点、V4 反馈环铺开、V5 不动用第 ② 档、两次导入逐条相同），`verilite-app/tests/verilog_import.rs` 由 **184** 增至 **226** 行 / 由 **6** 增至 **7** 条（新增顶栏导入的全覆盖判据、「画布重建」改判索引集合、补钉 D-13 现状）。`verilite-sim` / `verilite-emit` 与 `verilite-app`、`verilite-frontend` 的实现代码**本版零改动**（app 侧只动测试），**未新增任何依赖**（`Cargo.lock` 仍 **314 packages**）。**V1—V5 五份夹具的 10 份图首次全部拿到按拓扑分层的初始位置**，节点位置不再是默认值。阶段 2 五项验收面**本版仍不关闭任何一项**：「V1—V5 渲染仿真」要的是一遍 GUI 串演而不是一张位置表，现差 T2-09 层次导航与 T2-12 串演；「编辑期 `MultiDriver` Warning 可见」仍属 T2-11。**本版（T2-09）**：阶段 2 已交付 **T2-01~T2-09 九条任务号**（层次导航与返回后父图视口恢复落地，`ui/nav.rs` 为新增文件、`ui/canvas.rs` 与 `app.rs` 随改），改动面全部在 `verilite-app` 与测试侧，`verilite-core` / `-sim` / `-frontend` / `-emit` 四个 crate 零改动；M2 五项验收面**仍一项未关闭**——本版兑现的是「进得去也回得来」，「V1—V5 渲染仿真」现在只差 T2-12 的串演（T2-09 把「层次」这一环补上），「编辑期 `MultiDriver` Warning 可见」仍属 T2-11。**本版（T2-10）**：阶段 2 已交付 **T2-01~T2-10 十条任务号**——GUI 多选成组与封装子模块落地，改动面 `verilite-core`（`editor.rs` 的 `encapsulate` / `Encapsulation` / `EditCommand::Encapsulate` 与 8 条单测、`validate.rs` 的 `Change::Encapsulated` 增量复检范围）与 `verilite-app`（`ui/canvas.rs` 的 `group` 与 `selected_set()`、`ui/graphs.rs` 的「封装 N 个」入口、`app.rs` 的一处接线，另 `tests/encapsulate.rs` 7 条与 `tests/common/mod.rs` 的修饰键注入）；`verilite-sim` / `-frontend` / `-emit` 零改动。M2 五项验收面**仍一项未关闭**——本版兑现的是 FR-GUI-18 的 GUI 链与它的内核入口，「V1—V5 渲染仿真」只差 T2-12 的串演，「编辑期 `MultiDriver` Warning 可见」仍属 T2-11。
- **本版（T2-11）**：阶段 2 已交付 **T2-01~T2-11 十一条任务号**。`validate::multi_driven_ports` 成为模型 Warning 与画布高亮的唯一判定；Canvas 每帧按当前图重算冲突集合，中 / 近 LOD 染橙引脚并加 ` ⚠`，远档只染引脚；`PinInfo::wire_color` 显式保持默认色，避免把线染橙。判据为 core **3** 条 + GUI **7** 条，后者用真实拖拽、右键断连、`Ctrl+Z` 与 `zoom_at` 观测。M2 五项验收面现已有四项成立，本版单独关闭「编辑期 `MultiDriver` Warning 可见」，只剩 V1—V5 渲染仿真待 T2-12。
- **本版（T2-12）**：阶段 2 **T2-01~T2-12 十二条任务号全部交付，M2 五项验收面全部兑现**。新增 `verilite-app/tests/t2_12_acceptance.rs` 六条真实 `Context::run_ui` 判据，覆盖 V1—V5 导入 / 激励 / 应用 / 步进 / 回显 / 波形全链与 Verilog 多驱动 Warning 应用后可见；`verilite-sim` 补两条调度与同沿采样回归。修复同沿 Input 未先收敛导致 V4 / V5 首步 X，以及 V5 root 输出只能从 Submodule 源端解析导致波形缺迹线。**T2-12 不是新增 FR 实现，不关闭 D-09 / D-12，也不替代物理窗口视觉签收。**
- **上游门状态**：003 §12 四项 OQ 中，① ② ④ 已关闭，**只剩 ③**（重开需求 §10 OQ-06 修正 14.5—19.5 周工期承诺）——③ **不门控任何任务开工**，只阻塞 003 §4.1「设计文档承诺」列回填与对外工期承诺。**结论：本期全部 70 个任务现已无开工门。****设计侧新增一条过期项**：002 §15 的 **D-09**（非 primary Clock 的沿排产与对齐口径未定义）期限写「阶段 1a 结束前」，阶段 1a 与 1b 均已交付而它仍开放。它不在开工前门清单内（D-01 / D-08 / D-10 已关闭，D-11 属任务内决策），故上一版不拿它卡阶段 2 开工；但需求 §4.6.5 的多时钟语义要落到码上，**必须先结论 D-09，不能再顺延成「继续开放」一句带过**。**本版再判一次**：T2-02 落地后，D-09 的「非 primary Clock 不排沿」那一半已与内核一致并被 `verilite-sim/src/simulator.rs` 的 `materialize_edges` 显式空转写实，**剩下未定义的只有多 Clock 的相位对齐**（两个 `period_cycles` 不同的 Clock 是否都从 tick 0 起算）；阶段 2 的 V1—V5 全是单时钟，002 §13.4 与本节没有一条判据打到它，故本版仍不拿它卡开工——但**这是最后一次以「登记」方式处理它**：任何动到多时钟判据的任务开工前必须先有结论。**上一版关闭设计侧一条开工前门**：002 §15 的 **D-02**（`sverilogparse` 是否满足需求）随 T2-01 spike 结论关闭，至此开工前门清单 D-01 / D-02 / D-08 / D-10 **全部关闭**，**阶段 2 无未决的开工前设计点**，T2-02 已随本版交付；D-07（行为级 Verilog 范围）当时仍留阶段 3 评估。**本版（T2-05）再判一次，第八次登记**：T2-05 只改子图边界的 `PortKind` 标签，推断出的 Clock 边界按需求 §4.6.9 是「纯连接」、**不写激励**，故本版**不排任何沿、不定义相位起点**，单时钟样例（V1—V5 全是单时钟）不受影响；但本版让「子图边界推断出的 Clock」与「root 的多个 Clock 源」在同一个降级网表里共存成为可达形状，需求 §4.6.7 只给了 `period_cycles` 的单位没给对齐，非 primary Clock 的相位起点是否都取 tick 0 仍无口径。本版仍不拿它卡开工，也不擅自补一条对齐口径（那会改动仿真语义，超出「功能需求零改动」的授权范围）。**期限「阶段 1a 结束前」已过期七个版本，它缺的是一次决策，不是第九次登记。****本版（T2-07）不重复登记 D-09**：本版未新增任何沿排产或相位口径，V1—V5 仍全单时钟，按上一版口径「动到多时钟判据的任务开工前必须先有结论」维持不变——那指的是 T2-12 串演与阶段 3 的多时钟样例，不是再写一次登记句。**设计侧本版新增两条开放项均不门控开工**：002 §15 的 **D-12**（需求 §9.3.2 三个导入拒收点里两条形状从 `.v` 到不了）与 **D-13**（换工程不重置 snarl 视口），期限同为「阶段 2 收尾（T2-12）前」，各有一条判据钉住实测现状而不写成规定；D-07（行为级 Verilog 范围）仍留阶段 3 评估。**本版（T2-08）对 D-13 再判一次**：自动布局把节点铺到 0..640 的图空间后，残留缩放由「不好看」变「看不见」——实测一份 `scale = 3.0` 的视口下，顶栏导入后 snarl 索引只挂载 **2 / 4** 个节点。本版**仍不改码**（修它要先定「换工程时视口是否重置」，那是 T2-09「返回后父图视口恢复」的前置决策），但把该条的结论期限建议由「阶段 2 收尾（T2-12）前」**提前到 T2-09 开工前**；它仍不门控任何任务开工。D-12 与 D-09 本版零改动，多时钟判据本批仍未被任何测试打到。**本版（T2-09）**：003 §12 的 OQ 四项零改动（仍只剩 ③）；002 §15 的 **D-13 本版关闭**（结论取「工程代际 `epoch` 进 `show()` 的 id」，v0.20 建议的「提前到 T2-09 开工前」已兑现），开工前门至此只剩任务内的 D-11 与不门控开工的 OQ ③；D-12 与 D-09 本版零改动。**本版（T2-10）**：003 §12 的 OQ 四项零改动（仍只剩 ③）；002 §15 的 D-09 / D-11 / D-12 零改动，本版不新增沿排产或相位口径，也**不新增 §15 开放项**——本版那处未收的键迁移事实登记在 §7.8 的语义段而不是 §15，因为它不改变任何口径、只欠一条判据。D-07 仍留阶段 3 评估。
- **本版（阶段 3 开工前置）门状态**：D-07 已关闭为「本期仅结构化导出，FR-VF-06 / FR-VF-08 继续 P2 可选」，故阶段 3 无未决开工前设计点；两个 XL 已拆为 T3-11~T3-16 / T3-17~T3-20。OQ ③ 仍只阻塞对外工期承诺，D-09 / D-12 不因本次范围收口而关闭。
- **门禁状态**：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets -j 1 -- -D warnings`、`cargo test --workspace -j 1`（**30 个测试套件 / 535 passed / 0 failed**）、`python tools/check_doc.py`（**23 条断言 PASS / FAIL 0 / SKIP 0**；001 v0.5.13 / 002 v0.31 / 003 v0.20）全绿。测试规模：`verilite-app` 单测 **51** + app 集成 **137**（12 个 suite，其中 `sim_panel` **15**、`verilog_import` 由本版扩到 **7**）+ `verilite-core` 单测 **133**（本版 **+12**：`layout.rs` 的自动布局单测）+ `verilite-sim` 单测 **72** + `verilite-tests` 集成 **29**（5 个 suite：7 编辑校验 + 4 阶段 1a golden + 4 T2-06 宽度适配 + 7 T2-07 导入校验 + **本版新增 7 T2-08 自动布局**）+ **`verilite-frontend` 单元 113**（`src/parse_tests.rs` **50** + `src/elaborate_tests.rs` **63**；本版由「集成」变「单元」而**计数不变**——两个 tests 文件内移为 crate 内 `#[cfg(test)]` 模块，合并进单测二进制后净减 2 个套件，T2-07 补回 `t2_07_import` 与 `verilog_import` 两个新套件时套件总数 **29**，本版再加 `t2_08_layout` 一个套件，现为 **30**），0 失败。**本批累计代码改动**（阶段 0—T2-02 已随 `dcbdf11` 入库、T2-03 已随 `face4b1`、T2-04 已随 `c377dd1`、T2-05 已随 `5d2af64`、T2-06 已随 `6aa4d78`、T2-07 已随 `d839730` 入库，本版 T2-08 尚在工作树）：本版 T2-08 动 `verilite-core/src/layout.rs` 与 `verilite-core/src/lib.rs`（布局算法、两个间距常量与再导出）、`verilite-frontend/src/import.rs`（`check_all` 之后的一处调用点）、`verilite-app/tests/verilog_import.rs`，并新增 `verilite-tests/tests/t2_08_layout.rs`；上一版 T2-07 动 `verilite-frontend/src/`（新增 `import.rs`、`lib.rs` 收口、`ast.rs` / `span.rs` 死代码删除、`elaborate.rs` / `parse.rs` 挂判据模块、`tests/parse.rs` 与 `tests/elaborate.rs` 内移为 `src/parse_tests.rs` 与 `src/elaborate_tests.rs`）、`verilite-app`（`app.rs` / `bridge.rs` / `ui/project.rs` / `tests/common/mod.rs` 四处，另新增 `tests/verilog_import.rs`）与 `verilite-tests`（新增 `tests/t2_07_import.rs`、改 `tests/t2_06_resize.rs` 的入口）；上一版（T2-06）动 `verilite-frontend/src/elaborate.rs` 与 `verilite-frontend/tests/elaborate.rs`，并新增 `verilite-tests/tests/t2_06_resize.rs`；上一版（T2-05）只动 `verilite-frontend/src/elaborate.rs` 与 `verilite-frontend/tests/elaborate.rs` 两个文件；上一版（T2-03）`verilite-frontend/src/elaborate.rs`、`verilite-frontend/tests/elaborate.rs`、`verilite-core/src/editor.rs` 与 `verilite-core/src/lib.rs` 的 `port_specs` / `PortSpec` 公开化、`verilite-frontend/src/lib.rs` 的模块声明；再上一版（T2-02）`verilite-frontend/src/`（`ast` / `lex` / `span` / `parse` / `lib` 五个文件）、`verilite-frontend/tests/parse.rs`、`verilite-tests/fixtures/verilog/` 五份 Verilog 夹具；上一版（阶段 1b）`verilite-sim/src/prim.rs`、`verilite-sim/src/simulator.rs`（未交付探针改指 `Bram`）、`verilite-app/src/ui/palette.rs`、`verilite-app/tests/` 的 `sim_panel` / `palette_drop` / `canvas_render` / `node_editing` 四条判据测试；再上一批（阶段 1a）的 `verilite-tests/tests/phase1a_counter.rs` 与 golden 表、`verilite-app/src/ui/control.rs` 的「丢弃修改」。**本机跑 `cargo test --workspace` 须降低并行度**：默认并行度下链接器因内存不足失败（并可触发一次 rustc ICE），属机器限制而非代码问题。上一版（T2-06）是阶段 2 的第五次代码改动：动 `verilite-frontend` 的 `elaborate` 模块与其判据测试，并新增 `verilite-tests/tests/t2_06_resize.rs` 承担跨 crate 仿真验收，`verilite-core` 零改动。上一版（T2-07）是阶段 2 的第六次代码改动：`verilite-frontend` 由「对外五个公开模块」收口为「单一 `import` 入口」，`verilite-app` 增导入入口与两个路径框，`verilite-tests` 增跨 crate 导入判据，`verilite-core` 零改动，**未新增任何第三方依赖**（`Cargo.lock` 仍 **314 packages**，不含 `sverilogparse` / `pest` / `stacker`），上一轮的环境硬门槛仍成立——任何带 C 构建步骤的依赖在本机一律构建失败（002 §14.2）。**本版是阶段 2 的第七次代码改动**：`verilite-core` 新增自动布局（本版唯一动实现代码的 crate，且只在 `layout.rs` 与其再导出行），`verilite-frontend` 只加一处调用点，app 侧只动测试；**未新增任何第三方依赖**（`Cargo.lock` 仍 **314 packages**），上一轮的环境硬门槛仍成立——任何带 C 构建步骤的依赖在本机一律构建失败（002 §14.2）。**`-j 1` 是本机硬门槛**：`-j 2` 下 rustc 因提交内存上限耗尽（FreePhysical ≈ 2 GB / commit ≈ 1.2 GB）报 `rust_oom` 或 `STATUS_STACK_BUFFER_OVERRUN`，git-bash 还会 `diefork`，属机器限制而非代码问题。上一版（T2-02）另修一处词法缺陷：`4'sb0001` 这类「宽度 + `'s` + 基数」的字面量原先在识别 `s` 之前先看基数位会被误读，现改为宽度→可选 `s`→基数→数字依次读；**有符号字面量仍属子集外、仍拒收**，修的是正确性不是放宽文法。**本版（T2-09）读数**：`cargo fmt --all --check` 与 `cargo clippy -j 1 --all-targets -- -D warnings` 退出码 **0**、`cargo test --workspace -j 1` **32 套件 / 558 passed / 0 失败**、`python tools/check_doc.py` **23 条 PASS / 0 FAIL / 0 SKIP**（K7 477 → **478**）；`-j 1` 与 `CARGO_INCREMENTAL=0` 仍是本机硬门槛（`-j 2` 触发 rustc `rust_oom`）。本轮 fmt 重排过一次新判据（`hierarchy_nav.rs` 380 → 376 行），**级联里的行数在 fmt 之后重测**。**本版（T2-10）读数**：`cargo fmt --all --check` 与 `cargo clippy -j 1 --all-targets -- -D warnings` 退出码 **0**、`cargo test --workspace -j 1` **33 套件 / 573 passed / 0 失败**、`python tools/check_doc.py` **23 条 PASS / 0 FAIL / 0 SKIP**（K7 478 → **492**）；`-j 1` 与 `CARGO_INCREMENTAL=0` 仍是本机硬门槛。测试规模较上一版：`verilite-core` 单测 133 → **141**（本版 +8 条 `encapsulate` 内核判据）、`verilite-app` 集成 147 → **154**（13 → 14 个套件，本版新增 `encapsulate` **7** 条）、app 单测 **56** / frontend 单元 **113** / sim 单测 **72** / `verilite-tests` 集成 **37**（6 个套件）本版零变动，另有 9 个 0 用例套件。本版动过 `editor.rs` 的装箱与一处 fmt 重排，**级联里的行数在 fmt 之后重测**。
- **本版（T2-11）读数**：`cargo fmt --all --check`、`CARGO_INCREMENTAL=0 cargo clippy -j 1 --all-targets -- -D warnings`、`CARGO_INCREMENTAL=0 cargo test -j 1 --no-fail-fast --workspace` 退出码均为 **0**，测试为 **34 套件 / 583 passed / 0 failed / 0 ignored**。分布：core **144**（本版 +3）、frontend **113**、sim **72**、app 单测 **56** + app 集成 **161**（15 套件，新增 `multi_driver` **7**）、verilite-tests **37**（6 套件），另有 9 个 0 用例套件。`-j 1` 与 `CARGO_INCREMENTAL=0` 仍是本机硬门槛；文档门禁 `python tools/check_doc.py` 在 K7 实测回填后复跑。
- **本版（T2-12）读数**：`cargo fmt --all --check`、`CARGO_INCREMENTAL=0 cargo clippy -j 1 --all-targets -- -D warnings`、`CARGO_INCREMENTAL=0 cargo test -j 1 --no-fail-fast --workspace` 退出码均为 **0**，测试为 **35 套件 / 591 passed / 0 failed / 0 ignored**。分布：core **144**、frontend **113**、sim **74**、app 单测 **56** + app 集成 **167**（16 套件，新增 `t2_12_acceptance` **6**）、verilite-tests **37**（6 套件），另有 9 个 0 用例套件。文档门禁 `python tools/check_doc.py` 在 K7 实测回填后复跑；`Cargo.lock` 仍 **314 packages**。
- **提交状态**：v0.14 及此前「实现代码自阶段 0 起一直未入 `git`、`HEAD` = `dd30628` 仅含文档」一句**自 v0.15 起已不再成立**——阶段 0 / 1a / 1b / T2-01 / T2-02 的全部 crate 源码、夹具与测试已随 commit **`dcbdf11`**（`Implement phase 0 through T2-02; design v0.25 / tasks v0.14`）入库，**M1b 的签收点已有代码提交**，A6 / A7 反向这类依赖 `git show` 的断言从此对着含代码的基线跑。上一版 T2-03 已随 commit **`face4b1`**（`Implement T2-03 Verilog elaboration; design v0.26 / tasks v0.15`）入库。上一版 T2-04 已随 commit **`c377dd1`**（`Implement T2-04 root port recognition; design v0.27 / tasks v0.16`）入库。上一版 T2-05 已随 commit **`5d2af64`**（`Implement T2-05 submodule boundary PortKind inference; design v0.28 / tasks v0.17`）入库；两份进展快照另随 **`1affc18`**（2026-11-18）与 **`5d7fe82`**（2026-11-19）入库。上一版 T2-06 的三个文件已随 commit **`6aa4d78`**（`Implement T2-06 Resize insertion; design v0.29 / tasks v0.18`）入库。**上一版 T2-07** 动 `verilite-frontend`（新增 `src/import.rs`、`src/lib.rs` 收口、`src/ast.rs` 与 `src/span.rs` 删死代码、`src/elaborate.rs` 与 `src/parse.rs` 挂 `#[cfg(test)]` 判据模块、两份判据测试由 `tests/` 内移为 `src/parse_tests.rs` 与 `src/elaborate_tests.rs`）、`verilite-app`（`src/app.rs` / `src/bridge.rs` / `src/ui/project.rs` / `tests/common/mod.rs` 四处，新增 `tests/verilog_import.rs`）与 `verilite-tests`（改 `tests/t2_06_resize.rs` 的入口，新增 `tests/t2_07_import.rs`）；`verilite-core` 在该版**零改动**。上一版文档改动是 002 v0.30、003 v0.19 与当时的 CHANGELOG 本节，与上述代码**同批提交**（**18 个显式路径**——两份判据测试的旧路径 `verilite-frontend/tests/parse.rs` 与 `tests/elaborate.rs` 已随 `git mv` 的重命名一并暂存，故不再单列）。**本版 T2-08** 动 `verilite-core/src/layout.rs`（81 → 485 行）、`verilite-core/src/lib.rs`（三件再导出）、`verilite-frontend/src/import.rs`（46 → 51 行，唯一生产调用点）、`verilite-app/tests/verilog_import.rs`（184 → 226 行，新增 1 条 / 重写 1 条 / 补钉 1 条），并新增 `verilite-tests/tests/t2_08_layout.rs`（278 行 / 7 条）。本版文档改动是 002 v0.31、003 v0.20 与本节，与上述代码**同批提交**（**8 个显式路径**：4 个 crate 文件 + 1 个新测试文件 + 3 份文档；新测试文件先 `git add -N` 才进 diff 与 stat）。**进展快照仍独立入库**：2026-11-20 与 2026-11-22 两份快照已分别随 `bf850c8` 与 `8ed9014` 提交，本批不含快照，故 2026-11-22 快照里的门禁读数（**29 套件 / 515 passed**）以本节为最新。001 自 v0.5.13 起零改动，A6 的 `prev_commit` 由 `git log` 回溯解析不受影响。**2026-11-20 的进展快照 `docs/blog/2026-11-20-summary.md` 未入 T2-07 那一批**，另随紧随其后的一次独立提交 `bf850c8` 入库（沿用 `1affc18` / `5d7fe82` 两次快照的先例）。**未推送远端**：推送动作仍等你点头。**本版（T2-09）**：实现代码 + 002 v0.32 + 003 v0.21 + 本节**同批入库为 `d2b017b`**（前一是 T2-08 那一批 `c7dea10`），13 个显式路径、`git status` 无残留改动。**未推送远端**：推送动作仍等你点头。**本版（T2-10）**：实现代码分两笔入库——`5ad4dcd`（内核 `encapsulate` 与 GUI 多选/封装入口及判据）与本版这一笔（装箱修正 + harness 修饰键注入 + 文档级联：002 v0.33 / 003 v0.22 / 本节），另有 `docs/blog/2026-11-24-summary.md` 进展快照随本批提交；**未推送远端**：推送动作仍等你点头。
- **本版（T2-11）提交状态**：实现代码 4 个文件（`verilite-core/src/validate.rs`、`verilite-app/src/ui/canvas.rs`、`verilite-app/tests/common/mod.rs`、新增 `verilite-app/tests/multi_driver.rs`）与 002 v0.34 / 003 v0.23 / 本节、当日进展快照同批提交；新测试先 `git add -N` 才进 diff / stat。**未推送远端**，推送仍等作者点头。
- **本版（T2-12）提交状态**：实现代码 6 个文件（`verilite-sim/src/scheduler.rs`、`simulator.rs`、`verilite-app/src/ui/canvas.rs`、`ui/wave.rs`、`tests/common/mod.rs`、新增 `tests/t2_12_acceptance.rs`）与 002 v0.35 / 003 v0.24 / 本节、当日进展快照同批显式暂存并提交；新测试先 `git add -N` 才进 diff / stat。**未推送远端**，不 amend、不重写历史。
- **002 §16.1 的状态列不是进度读数**（本版新登记的文档一致性待办）：该列自 v0.16 基线起按**阶段预告**书写——「已落地（阶段 2）」14 行、「已落地（阶段 3）」3 行对应的 `verilite-frontend` / `verilite-emit` 目前仍是单行占位实现，只有「已落地（阶段 1b）」两行在本版由预告变实测。收敛动作二选一：阶段 2 / 3 真交付时一次性对齐，或把列名改成「计划落点阶段」并注明进度以 CHANGELOG 本节为准。**本版不做批量改写**——用状态列冒充进度正是这条要防的事。003 无状态列，任务进度以 003 §14 里程碑与实现事实为准。**本版（T2-03）再核一次**：「已落地（阶段 2）」14 行里，FR-VF-03（层次保留）与 FR-VF-09（声明初值）已由 T2-03 真正兑现，FR-VF-01 / 02 / 07 的解析面已由 T2-02 兑现但 `import` 入口仍待 T2-07，**FR-VF-10（Resize 插入）与 FR-VF-11（端口识别与推断）仍是预告**——本版明确位宽不等出 `WidthMismatch` 而不插 Resize、边界一律 `PortKind::Data`，两者分别待 T2-06 与 T2-04 / T2-05。故该列**仍不能当进度读数**，收敛动作留到阶段 2 收尾时一次性对齐。**本版（T2-04）再核一次**：FR-VF-11 的 **root 那一半**（识别集 + primary 置位）已真正兑现，**子模块那一半**（Reset/Enable 按算法区分、Output 端口传递、不可唯一推断报 `ParamInvalid`、用户可覆盖 PortKind）仍待 T2-05；FR-VF-10（Resize 插入）仍是预告，待 T2-06。故「已落地（阶段 2）」14 行里真正兑现的是 FR-VF-03 / 09 加 FR-VF-11 的 root 半条。**本版（T2-05）再核一次**：FR-VF-11 的**子模块那一半**里，「Reset/Enable 按算法区分」中的 **Reset 已兑现**、**Enable 在 P0 导入侧不可达**（需求 §4.6.10 排 P1，导出义务归 T3-05）；「Output 端口传递」与「不可唯一推断报 `ParamInvalid`」已兑现；**「用户可覆盖 `PortKind`」未兑现且暴露一条缺口**——`set_params` 不重同步父图实例端口（见本节 Decisions 末条），故 PortKind 的手动覆盖在编辑期会立刻招来一条父图端口不一致的 Error。FR-VF-10（Resize 插入）仍是预告，待 T2-06。故该列**仍不能当进度读数**，收敛动作留到阶段 2 收尾时一次性对齐。**本版（T2-06）再核一次**：**FR-VF-10（Resize 插入）已真正兑现**——两种 mode 按位宽判、LHS→RHS 回传与嵌套递归、位选源先 Slice 再 Resize 均有判据，V2 与 9 位加法在仿真侧核对进位；**FR-VF-09 的「V3 第 0 周期 `q=0`」由结构断言升级为仿真断言**。故「已落地（阶段 2）」14 行里真正兑现的是 FR-VF-03 / 09 / 10 加 FR-VF-11 的 root 半条与子模块半条（Enable 分支除外）。**仍不能当进度读数**：FR-VF-01 / 02 / 07 的 `import` 入口待 T2-07，FR-VF-11 的「用户可覆盖 `PortKind`」仍受 `set_params` 不重同步父图端口那条缺口牵制。收敛动作留到阶段 2 收尾时一次性对齐。**本版（T2-07）再核一次**：**FR-VF-01 的 `import` 入口由预告变实测**（002 §12.3 五份夹具逐份 `Ok`、诊断与 `check_all` 逐项相等且为空集），**FR-VF-07 的 `ImportError::Parse` 由「可寻址」变「可断言」**（`notgate y, a, b;` 的定位钉死 `(2, 11)`、`Err` 向量长度 1、`source.file` 是 basename）。FR-VF-02 / 03 / 09 / 10 的既有兑现不变；FR-VF-11 的「用户可覆盖 `PortKind`」仍受 `set_params` 不重同步父图端口那条缺口牵制（见本节 Decisions，登记于 T2-05 版）。**故该列仍不能当进度读数**：V1—V5 渲染仿真差 T2-08 自动布局，编辑期 `MultiDriver` Warning 可见差 T2-11，收敛动作仍留到阶段 2 收尾时一次性对齐。**本版（T2-09）**：本版兑现 FR-GUI-12，使该行由「阶段预告」变「实测成立」，但**仍不改该表**——状态列语义未定之前改了就是拿预告表冒充进度；收敛动作照旧留到阶段 2 收尾时一次性对齐。**本版（T2-10）**：本版兑现 FR-GUI-18（该行写「§13.4 封装子模块 / 已落地（阶段 2）」），使该行由「阶段预告」变「实测成立」，但**仍不改该表**——状态列语义未定之前改了就是拿预告表冒充进度；收敛动作照旧留到阶段 2 收尾时一次性对齐。
- **本版（T2-11）**：本版兑现 FR-SIM-13，使该行由「阶段预告」变「实测成立」，但**仍不改该表**——状态列语义未定之前改了就是拿预告表冒充进度；收敛动作照旧留到阶段 2 收尾时一次性对齐。
- **本版（T2-12）**：§16.1 的表义收口为**设计落点 / 计划阶段覆盖表，不是实时进度表**，覆盖状态与 **65 / 6** 保持不动；实现与验收进度以 003 的交付标记、§14 里程碑和本节实测门禁为准。这消除「状态列冒充进度」的歧义，但不把阶段 3 的预告行批量翻成已完成。

- **本文件仍是 001 专属台账**（`[v0.5.13]` Notes 已登记的已知缺口）：002 / 003 的版本变更细节以各自文末总结为准，本节只给索引。

---
## [v0.5.13] - 2026-11-12

### Decisions

- **OQ-96**：FR-TEST-01 检查对象扩至 `001_requirement.md` / `002_design.md` / `003_tasks.md` **三份**；断言集由家族简写改为**逐条枚举 23 条** = A 系列 **16 条**机械项 + K 系列 **7 条**。A 系列口径唯一定义处为本文件附录 A；K 系列唯一定义处为 `003_tasks.md` §18，附录 A 只登记指针。**废弃「A1—A8、A9a、A10、A4c」作为计数口径**——该简写把 A4c 重复计入 A4，且漏计 A1 附 / A4a / A4b / A6 前置 / A7 反向，故「11 条」实为 **16 条**。关闭 003 §12「OQ 门 ①」。
- **OQ-97**：B1—B5 **双口径分离**——CI nightly 是**门禁非阻塞**的趋势观测（002 §12.5），**达标判定属阶段 4 人工验收**（002 §13.6、需求 §8.2）。二者本不矛盾，此前措辞未区分「CI 门禁」与「验收签收」。需求 §8.2 阶段 4「B1—B5 达标」语义不变；003 T4-05 / M4 撤回「不阻塞 M4」的单方面放宽。关闭 003 §12「OQ 门 ④」。

### Changed FR IDs

- FR-TEST-01（需求列 + 验收列：检查对象扩至三份文档；断言集逐条枚举 23 条；验收列增「23 条断言全部可执行，且对三份文档跑出 0 FAIL」）

### Removed Acceptance Elements

- None。（FR-TEST-01 验收列按 `；` 切分后**删除要素 0、新增要素 1**，只增不减。）

### Added

- 需求 §9.5 增「检查对象与断言集」说明：本清单 **15 行机械项对应 16 条断言**（A7 一行含正向与反向两条）；A5b 待源码、A9b 人工不计入。
- 需求 §10 增 **OQ-96 / OQ-97** 两行（A7 反向双落地：§10 定义行 + 本条目 `Decisions` 段）。
- 附录 A 增 **K 系列指针表**与「A 系列 16 条」计数口径说明；附录 A 不再是 K 系列的定义处，只登记指针。
- 附录 B 首行补 **v0.5.12 → `21099cb`**（OQ-93：已提交版本的 hash 由下一版补入）。

### Changed

- 需求版本头 v0.5.12 → **v0.5.13**；状态行标注「23 条断言 / 三份文档」。
- **需求旧家族简写残留三处对齐**（与 FR-TEST-01 同口径，避免只改一半）：§6.1 目录树 `check_doc.py` 注释、§8.2 阶段 0 验收末句、§9.3 测试用例表 FR-TEST-01 行，均由「A1—A8、A9a、A10、A4c」改为「**23 条断言（A 系列 16 条机械项 + K 系列 7 条）**」；§9.3 行另补「检查对象 001/002/003 三份」。**§8.2 阶段 0 的该项验收由此收紧**（覆盖面从简写的 11 条扩到逐条 23 条），属只增不减，故 `Removed Acceptance Elements` 仍为 None。
- 需求文末总结重写为开工门收口口径。
- 本文件「当前基线」v0.5.12 → **v0.5.13**；附录 B 表后注同步为「v0.5.13 提交后由下一版补入」。

### Fixed

- **002 §1.3 自违规**：该节明令「不使用 `A1—An` 区间记法」，但 002 §6.1 / §12.5 / §13.1 三处仍写「A1—A8、A9a、A10、A4c」。本版在 002 v0.16 一并改为逐条口径 + 指针。
- **003 T0-16 计数低估**：「11 条 + 7 条 = 18 条」改为「**16 条 + 7 条 = 23 条**」，波及 003 §4.2 / 阶段 0 任务表 / §16 风险行 / 文末总结四处。
- **003 T0-01 引用错指 + 成员数错**：验收列「目录结构与 §6.1 一致」按三分法解析到 002 §6.1（公共 API 概览，**无目录树**），实际目录树在**需求 §6.1**、依赖方向与禁止项在**需求 §6.2**；「Cargo workspace 七个成员」纠正为**六个 crate 成员**（`tools/` 是 Python 目录，非 workspace 成员）。**K7 只校验节号存在性，抓不到此类语义错指**，本版在 003 §18 补记该盲区。
- **003 B1—B5 单方面放宽（四处）**：T4-05 验收列同一格内「§13.6 阶段 4 验收逐条通过」与「B1—B5 不阻塞 M4」互斥（§13.6 验收原文含「B1—B5 达标」）；同口径还出现在 **003 §3 原则 6**、**§10 阶段 4 目标**、**§14 M4 验收条件**。四处一并按 OQ-97 恢复为上游语义「**B1—B5 达标计入 M4**」，并写明 TX-03 是**验收前置**而非 T4-05 的依赖列边（与阶段门同例），故 **K1 / K4 / K5 的 62 任务 / 130 边 / 两条关键路径数字不变**。
- **001 与本文件缺末尾换行符**：二者在 `HEAD` 即缺（002 / 003 均有），本版各补一个 **CRLF**。四份文档现均为纯 CRLF、**0 bare LF**、末尾换行符 True，与 002 §1.3「文末产物」及 003 K6 的口径一致。

### Notes

- **配套文档版本**：`docs/002_design.md` **v0.16**（绑定需求 v0.5.13）；`docs/003_tasks.md` **v0.5**（绑定需求 v0.5.13 / 设计 v0.16）。
- **003 v0.5 改动清单**（除上方 Fixed 各项外）：版本头 v0.4 → **v0.5**、绑定需求 v0.5.13 / 设计 v0.16；§3 原则 8 由「三项 OQ」改「**四项 OQ**」并标注 ① ④ 已关闭；§11 TX-04 拆为「① ④ 已完成 / ② ③ 待办」、表后注同步；**§12 OQ 门表增「状态」列（4 列 → 5 列）并增 ④ 行**，表后注补「D-08 属设计侧开工前门、已在 002 §15 关闭，故阶段 0 无未决开工前设计点」；§13 前提句与阻塞警告按 ① ④ 已关闭重写；§15.2 分配核验行「三项 OQ」改「四项中未结论的 ② ③」；§16 增 **OQ ④ 风险行**、① ② ③ 行标注状态；**§17.3 增第 4 项（OQ ② 落点清单）与第 5 项（登记本期不关闭的 6 项已知缺口）**；**§9.1 表后增 FR-VF-06 / FR-VF-08 本期不交付声明**；§18 表前注改为「K 系列是 23 条中的 7 条、本节为唯一定义处」，表后增 **K7 语义盲区注**；**文末总结按 v0.5 整段重写**（v0.4 的「修复 3 项 S1 / 6 项 S2 / 6 项 S3」叙事换为本版收口叙事，并附全部重测的提交前断言）。**任务数、依赖边、复杂度分布、工时、关键路径、里程碑、A/B 分配全部未变**（K1—K7 复跑全绿：62 任务 / 130 边 / 六图 29-27-5-28-28-10 / 并集 127 / 无门 11 节点 20.25 天 / 有门 33 节点 53.50 天 / A=35 B=27 / 节号引用 **397** 处悬空 **0**）。
- **002 v0.16 改动清单**：版本头与 §16.2 → v0.16 / 绑定 v0.5.13；§1.3 补 23 条计数口径与家族简写禁令；§6.1 CLI 行、§12.5 CI 行、§13.1 交付行同步；§12.5 与 §13.6 按 OQ-97 分离双口径；**§15 D-08 改「已关闭」、D-01 标注 OQ-02 非阻塞、新增「开工前门」注**；§16.1 FR-TEST-01 落点补「23 条 / 三份文档」；§16.3 增 OQ-96 / OQ-97 两行、表前注 23 → **25**；**文末总结按 v0.16 整段重写**，并记录本版自查捕获的一处「新文本违反既有断言」（总结初稿在工期句引了一个在 002 无设计落点的需求侧工期 OQ 编号，致 §16.3「穷尽全文引用的 OQ」全文集合 26 ≠ 表 25，已改为不写编号的指代）。**§4 / §6.7 / §7.3 / §9.2 及其余设计节逐字未改**（逐节字节比对确认）。
- **A6 执行记录**：`prev_commit` = **`baf1ddf`**（`git log` 回溯，该 commit 下 001 版本头 v0.5.12 ≠ 当前 v0.5.13）。`git diff baf1ddf -- docs/001_requirement.md` 实测：§4 表 **71 行 → 71 行**，新增 ID **0**、删除 ID **0**；归一化（删 `*` 与反引号、折叠空白）后变更集 = **{FR-TEST-01}**，与上方 `Changed FR IDs` 集合相等，差集空。
- **仍未结论的上游门**：003 §12 的 **OQ ②**（002 §6.6 `run_cycles` 超上限处置 + §4.10 `StepError`）阻塞 T1a-06 及其 6 个下游，**M1a / M4 不可达**；**OQ ③**（重开需求 §10 OQ-06 修正工期承诺）不门控任何任务开工，只阻塞对外工期承诺。二者由 003 TX-04 承接。
- **本文件仍是 001 专属台账**：002 / 003 的版本变更记录在各自文末总结，不入本文件；A6 与「验收列只增不减」因此只保护 001。此为已知缺口，未在本版收口。
- **A6 前置盲区（实测）**：附录 B 补入 v0.5.12 后共 **17 行**，逐行 `git cat-file -e` **全部可解析**、版本头 token **全部匹配**（含别名 `v0.5 ≡ v0.5.0`）；但 **`5bee67b`（v0.5.11）不是 `HEAD` 的祖先**（历史改写遗留），溯源链在该行断开。A6 前置的定义不含祖先校验，故一直判绿。本版只在表内标注并补注说明，**未改写任何提交历史**；是否给 A6 前置增加祖先校验留待后续 OQ。

---

## [v0.5.12] - 2026-11-10

### Decisions

- **OQ-91**：A7 反向改口径——本轮新增的已关闭 OQ 须在需求文档 §10 有定义行，且在本文件对应版本条目 `Decisions` 段出现；取代 OQ-86 的「至少被 §1—§9 引用一次」。OQ-80 的「恢复 OQ 交叉引用」要求由 OQ-81 剥离政策取代。
- **OQ-92**：A6 前置的版本头比较改为提取 `**版本**：` 后的 `v[0-9]+(\.[0-9]+)*` token；承认版本别名 `v0.5 ≡ v0.5.0`。
- **OQ-93**：附录 B 只列已提交的历史版本；`prev_commit` 由 `git log` 回溯解析（第一个文档版本头 token ≠ 当前版本的 commit），当前版本取工作树或 `HEAD`；删除「待提交」永久例外。
- **OQ-94**：A5a 的 grep 命令须锚定目标代码行（`^    pub name_index`），避免命中自检清单自身的引用文本；须附未经转述的输出原文。
- **OQ-95**：台账与表格机器可读口径——`Changed FR IDs` 段只含纯 ID 列表项，否定性批注移入 `Fixed`；Markdown 表格分列按未转义竖线切分，转义竖线不作分隔符。

### Changed FR IDs

- None。（本轮 §4 逐字节零改动；变更全部落在版本头、§9.5、§10、文末总结与本文件。）

### Removed Acceptance Elements

- None。

### Added

- 需求文档 §10 新增 OQ-91—OQ-95 定义行；§9.5 新增 A6 前置自检项。
- 附录 B 补入 v0.5.11 的实际 hash `5bee67b`。
- 附录 A 新增「解析口径」小节（版本头 token、表格分列、文本归一化、§8 范围展开、NodeKind 计数）。

### Changed

- A7 反向口径（OQ-91）；需求文档 §9.5 对应行同步，OQ-80/OQ-86 标注被取代。
- A6 前置口径（OQ-92/OQ-93）；附录 A、附录 B 与本文件顶部约定同步。
- A5a 命令与输出形式（OQ-94）；需求文档 §9.5「例外」句收紧为「未经转述的输出原文」。
- 附录 B 删除「待提交」行与例外注，改为历史版本索引。
- 需求文档版本头 `check_doc` → `check_doc.py`。
- 顶部约定中「判定口径以需求文档 §9.5 为准」改为「以本文件附录 A 为准」，与附录 A「单一实现依据」声明一致。

### Fixed

- v0.5.11 条目 `Changed FR IDs` 漏 2 行（FR-CG-02、FR-CG-15）、多 1 幻影行（FR-CG-06，仅去粗体，归一化后逐字符全等）；本轮据 `git diff 0e61710..5bee67b` 补全为 16 行，并把 14 行描述由「注记整合进正文」据实改为「删除 OQ 交叉引用注记（语义不变）」。
- v0.5.10 条目 2 幻影行（FR-CG-15、FR-VF-11）此前只加「已删除」批注、行本身仍在，污染 A6 集合比较；本轮真删该 2 行，更正说明保留于本段（OQ-95）。
- v0.5.11 `Fixed` 首条声称 v0.5.10 幻影行已修、`Changed` 段声称 A5a 已附输出原文，两处均失实；本轮据实改写。
- A6 前置对 `v0.5.0 → 83dc971` FAIL：该 commit 文档版本头为 `v0.5`，原备注只豁免 commit message 未豁免版本头；本轮按 OQ-92 别名归一化。另 15 个历史版本头中 11 个带括号后缀，原「一致」未定义比较粒度，本轮明确为 token 比较。
- 附录 B「待提交」是结构性永久例外：每版 hash 须待下一版补填，导致 A6 对当前版本永远取不到基线；本轮按 OQ-93 改为 git 回溯解析，例外消除。
- A5a 声称「1 处匹配」，原样执行所引命令实得 2 处（第 485 行与自检清单自身引用行）；本轮改锚定命令，实测 1 处，并附输出原文。
- 需求文档文末总结声称「`check_doc` 统一为 `check_doc.py`」，但版本头第 4 行仍为 `check_doc`；本轮改正。
- 需求文档 §10 OQ-90 行的单元格内含未转义竖线（A9a 正则原文），GFM 会把该行拆成 4 列而表头为 3 列，渲染与脚本解析同时错位；本轮转义该竖线，并把「表行分列数与表头一致」并入 A8、书写规则并入附录 A「解析口径」（OQ-95）。全文其余表行经检查列数一致。

### Notes

- 本轮为台账与断言口径定点补丁，**§1—§9 功能需求语义零改动**，故 `Changed FR IDs` 与 `Removed Acceptance Elements` 均为 `None`。
- 起因：v0.5.11 的「OQ 注记整合进正文」清理实为纯删除，使 §1—§9 的 OQ 引用由 65 处降至 8 处，直接导致 A7 反向对 OQ-88/89/90 全部 FAIL，并产生 2 处未入表的 §4 变更。OQ-91 选择改断言口径而非恢复 49 个括号注记，以与 OQ-81 的剥离政策一致。
- 复核结果（本轮工作树 vs `5bee67b`）：A1、A1 附、A2、A3、A4a、A4b、A4c、A5a、A6（含 v0.5.11/5.10/5.9 三条追溯）、A6 前置、A7 正向、A7 反向、A8、A9a、A10、验收列只增不减 **全 PASS**；A5b 因 `verilite-core` 不存在 SKIP。全文 28 个表块分列数与表头一致。§4 逐字节零改动。
- OQ-91 的新口径对 v0.5.9 / v0.5.10 / v0.5.11 三个历史版本回溯校验亦全部满足（本版新增 OQ 均已在 §10 定义并出现在对应 `Decisions` 段），故无需为历史版本补写任何引用。

---

## [v0.5.11] - 2026-11-10

### Decisions

- **OQ-88**：`docs/CHANGELOG.md` 与需求文档同 commit 提交；A6 前置校验 CHANGELOG 存在且 commit 映射可解析。
- **OQ-89**：A4c 拆三式——distinct 总数 34 / 图等价小计 31 / 磁盘 35；§9.3.1 标题标注「小计」。
- **OQ-90**：A9a 判定正则归档至本文件附录「CI 断言定义」（全文 `pub (struct|enum) (\w+)` 计数，0 重复）。

### Changed FR IDs

> 本条为 v0.5.12 据实修正：原表漏 2 行、多 1 幻影行；本表为 `git diff 0e61710..5bee67b -- docs/001_requirement.md` §4 的完整变更集（16 行）。更正详情见 v0.5.12 `Fixed`。

- FR-CG-02（删除 OQ-73 交叉引用注记；语义不变）
- FR-CG-11（删除 OQ-79/OQ-74 交叉引用注记 + 一处空格；语义不变）
- FR-CG-12（删除 OQ-82/OQ-74 交叉引用注记；语义不变）
- FR-CG-13（删除 OQ-73 交叉引用注记；语义不变）
- FR-CG-15（删除 OQ-74 交叉引用注记 + 去粗体；语义不变）
- FR-CG-16（删除 OQ-73 交叉引用注记；语义不变）
- FR-GUI-04（删除 OQ-74 交叉引用注记；语义不变）
- FR-GUI-22（删除 OQ-73 交叉引用注记；语义不变）
- FR-GUI-24（删除 OQ-73 交叉引用注记；语义不变）
- FR-PRJ-01（删除 OQ-73/OQ-74 交叉引用注记；语义不变）
- FR-SIM-07（删除 OQ-73 交叉引用注记；语义不变）
- FR-SIM-12（删除 OQ-73 交叉引用注记；语义不变）
- FR-SIM-15（删除 OQ-73 交叉引用注记；语义不变）
- FR-TEST-01（**A6 口径由「A6 台账生成」改为「A6 CHANGELOG 版本条目校验」**；补 A4c）
- FR-VF-01（删除 OQ-52/OQ-58 交叉引用注记；语义不变）
- FR-VF-11（删除 OQ-43/OQ-54/OQ-61/OQ-70 交叉引用注记；语义不变）

### Removed Acceptance Elements

- None。

### Added

- 本文件（`docs/CHANGELOG.md`），承载原 §0 修订说明。
- 附录「CI 断言定义（归档自 v0.5.9 §0.6）」，恢复 A9a 判定正则。
- 附录「版本与 git commit 映射」显式列出 v0.1—v0.5.10 全部 hash（v0.5.11 当时标「待提交」，由 v0.5.12 补入 `5bee67b` 并按 OQ-93 取消该例外）。
- A6 前置校验（CHANGELOG 存在 + commit 映射可解析）。

### Changed

- 需求文档删除内嵌 §0（修订说明、逐 FR 台账、决策落地）。
- A4c 拆三式（OQ-89）。
- A7 反向收窄（OQ-86 已在 v0.5.10 定义）：本轮新增的已关闭 OQ 至少被 §1—§9 引用一次；历史 OQ 与仅追加交叉引用注记的修改不在此列。（该口径由 v0.5.12 OQ-91 取代。）
- A9a 判定正则归档至附录；需求文档 §9.5 仅引用附录。
- A5a 摘要附 grep 命令原文，但输出仍为结论式转述（由 v0.5.12 OQ-94 改为未经转述的输出原文）。
- FR-TEST-01 不再承诺「A6 台账生成」，改为「A6 CHANGELOG 版本条目校验」。

### Fixed

- v0.5.10 条目 `Changed FR IDs` 漏 9 行（本轮已补全）；另 2 幻影行本轮仅加「已删除」批注、行本身未删，由 v0.5.12 真删（见该版 `Fixed`）。
- v0.5.9 条目 `Changed FR IDs` 漏 2 行（FR-GUI-04、FR-TEST-01）。
- commit 映射 4 行错位（v0.5.10/5/4/3）。
- v0.5.10 `Removed Acceptance Elements` 误写 `None`，实际有 1 项（FR-CG-06 Async）。
- 需求文档 §0 存在性跨文件矛盾（001 第 12 行保留 §0 但第 1091 行称「不再输出」）——本轮彻底删除 §0。
- 需求文档开头对话体（第 8 行「关于 §0 修订说明的处置…」）迁移至本文件顶部约定。

### Notes

- 本轮补丁来源：对 v0.5.10 提交后机械校验发现的 6 类问题（A6 漏/幻影、commit 映射、验收缩减记录失实、§0.6 归档缺失、跨文件 §0 矛盾、A4c 与标题混用）。修复记录见本条目 `Fixed` 段。

---

## [v0.5.10] - 2026-11-10

### Decisions

- **OQ-81**：剥离需求文档 §0 修订说明到本文件；A6 改口径为「CHANGELOG 该版本条目列出本轮变更 FR ID」；A7 反向收窄；§9.5 硬规则改指 CHANGELOG。
- **OQ-82**：边界载体统一——所有层级 Input/Output 一律携带 `PrimitiveParams::Boundary{port_kind}`；子图默认 Data、可配置；root 强制 Data，编辑 API 拒绝非 Data 并诊断 `ParamInvalid`。
- **OQ-83**：OQ-76 收窄为 **Enable only**；Async-Reset Dff 不在 FR-CG-06 互逆范围，由 Dff 导出细则管辖。
- **OQ-84**：份数命名——distinct fixture 数 = 34；磁盘文件数 = 35；全文「份数」一律指 distinct（后由 OQ-89 拆三式细化）。
- **OQ-85**：新增 A4c：`§8.1 / §8.2 / §9.3.1 标题 / §9.3.1 计数式 / §9.5` 五处 distinct 份数一致（后由 OQ-89 拆为三式）。
- **OQ-86**：A7 反向收窄——本轮新增的已关闭 OQ，至少被 §1—§9（不含 §0）引用一次；历史 OQ 与仅追加交叉引用注记的修改不在此列。
- **OQ-87**：§9.5 硬规则加 **grep 例外**——单点 grep 可判定的机械项（A5a）允许人工执行，但必须附命令原文与输出原文。

### Changed FR IDs

> 本条为 v0.5.11 补全、v0.5.12 删除 2 幻影行后的定稿：本表 14 行即 `git diff fcdc094..0e61710 -- docs/001_requirement.md` §4 的完整变更集。幻影行的核实与删除记录见 v0.5.12 `Fixed`。

- FR-CG-02（+OQ-73 交叉引用）
- FR-CG-06（+OQ-83 注记）
- FR-CG-11（+OQ-79、+OQ-74 交叉引用）
- FR-CG-12（OQ-82 载体统一）
- FR-CG-13（+OQ-73 交叉引用）
- FR-CG-16（+OQ-73 交叉引用）
- FR-GUI-04（OQ-82 措辞同步）
- FR-GUI-22（+OQ-73 交叉引用）
- FR-GUI-24（+OQ-73 交叉引用）
- FR-PRJ-01（OQ-82 措辞同步）
- FR-SIM-07（+OQ-73 交叉引用）
- FR-SIM-12（OQ-83 措辞同步）
- FR-SIM-15（+OQ-73 交叉引用）
- FR-TEST-01（+A4c 交付项）

### Removed Acceptance Elements

- **FR-CG-06 验收列**：「Enable/Async 边界导入未交付报错」→「Enable 边界导入未交付报错」。去向：Async-Reset Dff 移出 FR-CG-06 互逆范围，改由 4.6.10 Dff 导出细则管辖（导出可读、回读报错）；OQ-83。属有意收窄，非压缩。

> 本条为 v0.5.11 补全：原 v0.5.10 条目误写 `None`。

### Added

- A4c 断言（§9.5）。
- `tools/check_doc.py` 交付范围补 A4c。
- §9.5 硬规则「grep 例外」。
- §2 术语表新增「distinct fixture」「磁盘 fixture」。

### Changed

- §9.3.1 计数式拆为 kind 数（26）、distinct 份数（34）、磁盘份数（35）三式（后由 OQ-89 进一步明确三式命名）。
- §8.1 阶段 3 交付物、§8.2 阶段 3 验收、§9.5 一致改为 distinct 34。
- 4.6.11 推断算法明写「只适用于子图边界；root 边界恒 Data」。
- OQ-45 状态注「载体不变；值由 OQ-74 收窄；载体确认由 OQ-82 统一」。
- OQ-53/56/63/64/77 状态注「由 OQ-81 改口径：台账移入 CHANGELOG」。
- OQ-76 状态注「由 OQ-83 收窄为 Enable only」。
- OQ-78 状态注「由 OQ-87 扩展：允许 grep 例外」。
- OQ-80 状态注「A7 反向由 OQ-86 收窄」。

### Notes

- 本轮 B1/B2/B3/H1~H4/M1~M3/L1/L2 的具体关闭记录见 v0.5.9 条目 `Fixed` 段。
- **v0.5.10 提交后由机械校验发现：A6 漏 9 行、多 2 幻影行、commit 映射 4 行错、`Removed Acceptance Elements` 误写 None；均由 v0.5.11 修复。**

---

## [v0.5.9] - 2026-11-09

### Decisions

- OQ-73：恢复 v0.5.8 删除的 5 个无承载处验收要素 + 6 项下沉回 §4。
- OQ-74：OQ-41 对偶——root 边界恒 Data；非 Data 边界只在子图；保留名禁令扩到 root 全部边界。
- OQ-75：导出顺序统一 NodeId 升序；顺序表补「非 Data 边界」槽位。
- OQ-76：Enable/Async 边界导入未交付时导出报 `ParamInvalid`（后由 v0.5.10 OQ-83 收窄为 Enable only）。
- OQ-77：§0.7 注脚改「应」；贴 diff 原文；补 15 行漏项；删 3 行「不变」（后由 v0.5.10 OQ-81 取代）。
- OQ-78：A5a 附输出摘要（后由 v0.5.10 OQ-87 扩展为允许 grep 例外）。
- OQ-79：§0.5 补 FR-CG-11 删除 `next_id` 的记录。
- OQ-80：恢复 §4.6.10/4.6.11/7.7 与改动 FR 行的 OQ 交叉引用；A7 加反向断言（后由 v0.5.10 OQ-86 收窄）。

### Changed FR IDs

> 本条为 v0.5.11 补全：原 v0.5.9 条目漏 2 行（FR-GUI-04、FR-TEST-01）。

- FR-CG-02（恢复级联删除范围；+OQ-73）
- FR-CG-06（补 Enable/Async 边界导出报错）
- FR-CG-11（删除 `next_id`，改引 `next_node_id`；保留名扩到 root 全部边界；+OQ-79/+OQ-74）
- FR-CG-12（root 边界恒 Data；非 Data 边界只在子图）
- FR-CG-13（恢复「提示引用位置」；+OQ-73）
- FR-CG-15（root 边界非 Data 拒绝；保留名覆盖 root 全部边界）
- FR-CG-16（恢复「子图 name 改名→导出模块名更新」；+OQ-73）
- FR-SIM-07（恢复「使能需 Enable 源驱动」；+OQ-73）
- FR-SIM-12（恢复「已删除键不填入」「两层嵌套」「StimulusConfig 按实例路径索引」；+OQ-73）
- FR-SIM-15（恢复「不匹配不恢复」；+OQ-73）
- FR-GUI-04（`git diff` 变更；原 v0.5.9 条目漏列）
- FR-GUI-22（恢复面板字段「Clock 周期/primary、Reset active_low/value、Enable value」；+OQ-73）
- FR-GUI-24（恢复「若当前有匹配实例」；+OQ-73）
- FR-PRJ-01（恢复「StimulusConfig 按实例路径索引」；补 root 全部边界保留名）
- FR-TEST-01（`git diff` 变更；原 v0.5.9 条目漏列）
- FR-VF-01（恢复 OQ-52/OQ-58 交叉引用）
- FR-VF-11（恢复 OQ-43/OQ-54/OQ-61/OQ-70 交叉引用）

### Removed Acceptance Elements

- None（本轮为纯恢复，无新增压缩）。

### Added

- §0.5 验收列台账（15 行；v0.5.10 迁移至本文件）。
- §0.6 CI 断言表新增「验收列只增不减检测」。
- 4.6.11「推断算法只适用于子图边界；root 边界恒 Data」。
- 7.7 导出顺序三槽位。

### Fixed

- v0.5.8 未记录的 5 个验收要素消失：FR-CG-13「提示引用位置」、FR-SIM-07「使能需 Enable 源驱动」、FR-GUI-22 面板字段清单、FR-GUI-24「若当前有匹配实例」、FR-PRJ-01/FR-SIM-12「StimulusConfig 按实例路径索引」。
- v0.5.8 的 6 项下沉回 §4：FR-CG-02 级联范围、FR-CG-16 子图 name→导出模块名、FR-SIM-12「已删除键不填入」、FR-SIM-15「不匹配不恢复」、FR-SIM-12「两层嵌套」、FR-GUI-23 引用。
- FR-CG-11 引用的不存在字段 `next_id`（v0.5.7 遗留）。

---

## [v0.5.8] - 2026-11-09

### Decisions

- OQ-63：A6 规则与引用一律用锚点「A6 台账」，不写节号。
- OQ-64：§0.7 台账由脚本生成；人工只填「变更原因」。
- OQ-65：Submodule（Clock 边界）fixture 子图补 Dff + Data 边界 + Output 边界。
- OQ-66：Dff fixture = 4 形式 + 2 归一化用例 = 6 份。
- OQ-67：边界 Input/Output 模块端口名 = `Node.name`；标识符合法性校验。
- OQ-68：`clk_<n>` 编号规则 + 导出端口声明顺序。
- OQ-69：root Data 边界保留名集 + 三处校验 + `ParamInvalid`（后由 v0.5.9 OQ-74 扩到 root 全部边界）。
- OQ-70：PortKind 推断算法 + output 传递 + 不可推断导出报错。
- OQ-71：§9.5 机械项打勾须附脚本输出；A6 交付前 `[待脚本]`。
- OQ-72：Submodule 一律命名连接。

### Changed FR IDs

- FR-CG-06（补 Submodule 命名连接；不可推断 PortKind 报 `ParamInvalid`）
- FR-CG-11（root Data 边界保留名校验）
- FR-CG-15（措辞）
- FR-GUI-01 / FR-GUI-02（措辞；「唯一清单见 §7.9」）
- FR-GUI-04（root Data 边界保留名冲突 `ParamInvalid`）
- FR-PRJ-01（加载校验含保留名）
- FR-VF-11（Reset/Enable 区分算法；output 传播；不可推断报 `ParamInvalid`）

### Removed Acceptance Elements

- FR-CG-13「提示引用位置」→ 无承载处（v0.5.9 OQ-73 恢复）。
- FR-SIM-07「使能需 Enable 源驱动」→ 无承载处（v0.5.9 OQ-73 恢复）。
- FR-GUI-22 面板字段清单 → 无承载处（v0.5.9 OQ-73 恢复）。
- FR-GUI-24「若当前有匹配实例」→ 无承载处（v0.5.9 OQ-73 恢复）。
- FR-PRJ-01 / FR-SIM-12「StimulusConfig 按实例路径索引」→ 无承载处（v0.5.9 OQ-73 恢复）。
- FR-CG-02 级联范围、FR-CG-16 子图 name→导出模块名、FR-SIM-12「已删除键不填入」、FR-SIM-15「不匹配不恢复」、FR-SIM-12「两层嵌套」、FR-GUI-23 引用 → 下沉至 §9.3.2（v0.5.9 OQ-73 收回 §4）。

> **注**：v0.5.8 声称「本轮无新增压缩」，与实际不符；v0.5.9 已修正并恢复。

### Added

- 4.6.10 导出端口声明顺序（后由 v0.5.9 OQ-75 统一为 NodeId 升序）。
- 4.6.11 PortKind 推断算法。
- 7.7 规则三：边界模块端口名 = `Node.name` + 保留名集。

---

## [v0.5.7] - 2026-11-08

### Decisions

- OQ-54：root 源节点导出端口名固定；FR-VF-11 识别集扩展；7.7 补模块端口名 vs 节点端口名两套规则。
- OQ-55：FR-GUI-04 诊断按类型分派；新增 `ParamInvalid`。
- OQ-56：A6 口径改为「行文本变更即入表」。
- OQ-57：A5 拆 A5a/A5b；A9 拆 A9a/A9b。
- OQ-58：加载期与导入期执行同一套不变量校验；`VersionMismatch` P0 行为。
- OQ-59：Clock 边界未连接 = 实例级降效 + `ClockBoundaryUnconnected` Warning。
- OQ-60：§7.9 P0 核心 20 种唯一清单；A10 改为与清单对比。
- OQ-61：FR-VF-11 primary 归属按模块端口声明顺序。
- OQ-62：§4.5 标题改「项目、持久化与工具链」。

### Changed FR IDs

- FR-CG-06（fixture 补 9 种 P1 运算；Submodule 增第二份 Clock 边界 fixture）
- FR-CG-11（措辞）
- FR-CG-15（措辞）
- FR-GUI-01 / FR-GUI-02（「20 种」引用 §7.9）
- FR-GUI-04（按类型分派诊断）
- FR-GUI-24（删「7 天」时间戳，改「无匹配实例高亮」）
- FR-PRJ-01（加载校验 + `VersionMismatch`）
- FR-SIM-07（措辞）
- FR-VF-01（root 前提 + 导入经同一校验入口）
- FR-VF-02（不支持形式有明确错误；复位值不一致报 `DffParamsInvalid`）
- FR-VF-10（措辞）
- FR-VF-11（按声明顺序取 primary；Reset/Enable 区分算法；output 传播）

### Removed Acceptance Elements

- None。

### Added

- §7.9 P0 核心 20 种唯一清单。
- §9.5 A5a/A5b 拆分；「机械项打勾须附脚本输出」硬规则。

---

## [v0.5.6] - 2026-11-08

### Decisions

- OQ-47：`tools/check_doc.py` 定位为阶段 0 首周交付物 FR-TEST-01。
- OQ-48：新增 A10 断言：计数求和一致性。
- OQ-49：「类型层」改「编辑 API 运行时校验」；新增 `SourceNodeNotRoot` 与 `DffParamsInvalid`。
- OQ-50：删除「7 天」时间规则；加载时立即诊断；`RemovedInstanceKey` 字段统一。
- OQ-51：边界激励语义明确；未实例化子图不单独试跑。
- OQ-52：单模块 `.v` 导入时该模块即 root 图；root 尚无 primary 时置位。
- OQ-53：逐 FR ID 语义变更表纳入 A6 例外判定（后由 v0.5.10 OQ-81 改口径）。

### Changed FR IDs

- FR-CG-06（范围算术 26）
- FR-CG-11（措辞）
- FR-CG-15（编辑 API 运行时校验）
- FR-GUI-01 / FR-GUI-02（去重「20+子图」）
- FR-PRJ-01（`VersionMismatch`）
- FR-SIM-07（措辞）
- FR-SIM-12（降级签名）
- FR-SIM-15（删 7 天规则）
- FR-VF-01（root 前提）
- FR-VF-02（`DffParamsInvalid`）
- FR-VF-11（root 限定识别）

### Removed Acceptance Elements

- None。

### Added

- FR-TEST-01。
- 4.6.11 边界 PortKind 传递。
- 7.9（初版，后由 OQ-60 定 20 种唯一清单）。

---

## [v0.5.5] - 2026-11-08

### Decisions

- OQ-41：Clock/Reset/Enable 节点只允许存在于 root 图；子图通过边界 Input/Output + Boundary 表达。
- OQ-42：DFF `reset_value` 归一化；位宽校验；`reset: None` 配 `reset_value: Some(_)` 禁止。
- OQ-43：FR-VF-11 仅 root 端口按名识别；子模块端口按用法推断。
- OQ-44：`orphaned` 重命名为 `removed_instance_keys`；按 `(InstancePath, GraphId)` 匹配；FR-CG-13 级联清理；FR-GUI-24 管理。
- OQ-45：任何层级 Input/Output 一律携带 `Boundary{port_kind}`，默认 Data（后由 OQ-74/OQ-82 收窄值）。
- OQ-46：`check-doc` 拆多条断言；`tools/check_doc.py` 定位（由 OQ-47 修正为阶段 0 交付）。

### Changed FR IDs

- FR-CG-06 / FR-CG-13 / FR-CG-15 / FR-GUI-22 / FR-GUI-23 / FR-SIM-07 / FR-SIM-09 / FR-SIM-12 / FR-SIM-15 / FR-VF-01 / FR-VF-02 / FR-VF-10（均因 OQ-41/42/43/44 语义变更）

### Removed Acceptance Elements

- FR-CG-13「提示引用位置」→ 无承载处（v0.5.9 恢复）。
- FR-SIM-07「使能需 Enable 源驱动」→ 无承载处（v0.5.9 恢复）。

### Notes

- 本轮首次出现「压缩后又恢复」的循环，是 v0.5.9 OQ-73 的远因。

---

## [v0.5.4] - 2026-11-07

### Decisions

- OQ-30（修正）：源节点与 Lut 移出 FR-CG-06 逐 NodeKind 测试；导出产物不承载激励配置。
- OQ-35：`Dff.init` 改 `LogicVec`；新增 `reset_value`。
- OQ-36：新增 `CircuitGraph.name`（Project 内唯一）。
- OQ-37：主时钟唯一性校验（后由 OQ-41 退化）。
- OQ-38：孤图激励约定（后由 OQ-41 消灭）。
- OQ-39：改名迁移 StimulusConfig 键。
- OQ-40：DiagCode 新增 4 码。

### Changed FR IDs

- FR-CG-06（范围 26 = 25 图等价 + 1 Lut 功能等价）
- FR-CG-14（新增 name）
- FR-CG-16（改名迁移）
- FR-SIM-07（init 改 LogicVec）
- FR-PRJ-01（name 字段）

### Removed Acceptance Elements

- None。

---

## [v0.5.3] - 2026-11-07

### Decisions

- OQ-29：激励粒度按实例独立；`StimulusConfig` 键为 `InstancePath`。
- OQ-31：Resize 两 mode 统一隐式赋值；导入器按位宽判 mode。
- OQ-32：DFF `init ≠ X` 导出为声明初值。
- OQ-33：`FlatNetlist` 增 `stimulus` map。
- OQ-34：删除 `Signal.driver` 与 `EventKind::Diagnostic`。

### Changed FR IDs

- FR-CG-06 / FR-SIM-05 / FR-SIM-12 / FR-SIM-15 / FR-PRJ-01（激励按实例独立）

### Removed Acceptance Elements

- None。

---

## [v0.5.2] - 2026-11-07

### Decisions

- OQ-17：激励参数移入 Project 级 StimulusConfig。
- OQ-18：DFF 导出按参数分形式；异步复位导入 P0 不支持。
- OQ-19：Lut 用功能等价作为互逆判据。
- OQ-20：FR-CG-06 逐 NodeKind 测试范围 26 kind。
- OQ-21：FR-SIM-12 签名 `(&Project, GraphId)`。
- OQ-22：ResizeMode 三态；P0 仅 ZeroExtend/Truncate；不支持 signed。
- OQ-23：子图删除 FR-CG-13。
- OQ-24：表达式派生节点端口名走类型+序号规则。
- OQ-25：删除 GraphStore，Project 即容器。
- OQ-26：Reset 默认值为非激活电平（公式 `active_low ? 1 : 0`）。
- OQ-27：Reset toggle 同步/异步拆分时序。
- OQ-28：SimEvent 新增 delta 序号。

### Changed FR IDs

- FR-CG-01 / FR-CG-06 / FR-CG-13 / FR-SIM-05 / FR-SIM-07 / FR-SIM-10 / FR-SIM-12 / FR-GUI-22 / FR-PRJ-01 / FR-VF-10（广泛）

### Removed Acceptance Elements

- None。

---

## [v0.5.1] - 2026-11-06

### Decisions

- OQ-09：阶段 0 交付最小「新建子图」。
- OQ-10：边界 Input/Output PortKind 可配置。
- OQ-11：ID 机制 HashMap + next_id。
- OQ-12：阶段 1 拆 1a/1b。
- OQ-13：Reset/Enable 源可 toggle。
- OQ-14：复位序列：先 init 后驱动 Reset。
- OQ-15：删子模块实例不删子图。
- OQ-16：波形按每信号变化点存储，N=10000 每信号。

### Changed FR IDs

- FR-CG-01 / FR-CG-05 / FR-CG-11 / FR-CG-12 / FR-CG-13 / FR-CG-15 / FR-SIM-06 / FR-SIM-07 / FR-GUI-20 / FR-GUI-22 / FR-PRJ-01（广泛）

### Removed Acceptance Elements

- None。

---

## [v0.5.0] - 2026-11-06

### Decisions

- OQ-A：方案 A——最简 `always` + 复位 `if/else`。
- OQ-01：JSON + `version`。
- OQ-03：新增运算/适配节点组，不收窄表达式子集。
- OQ-05：`egui-snarl`。
- OQ-06：1 人全职，14.5—19.5 周。
- OQ-07：运算节点分批：P0 11 种，P1 9 种。
- OQ-08：LUT 映射不做。

### Changed FR IDs

- 首次引入 §4 完整功能需求表（FR-CG/SIM/VF/GUI/PRJ 全系列初版）。

### Removed Acceptance Elements

- None（本版为初版）。

### Notes

- git commit `83dc971`，commit message 为 `Add requirement v0.5`（不含 `.0`）；脚本解析版本号时以本表映射为准。

---

## [v0.4] - 2026-11-05

### Decisions

- OQ-03（初版）：运算/适配节点组 20 种。
- 时钟/复位源识别。
- 矩阵全 ID 覆盖。

### Changed FR IDs

- 相对 v0.3 的全面扩展。

---

## [v0.3] - 2026-11-05

### Decisions

- OQ-A / 01 / 05 / 06 拍板。
- 波形进 MVP。
- 位宽规则拆画布严格 / 导入适配。
- 子模块接口映射与封装。

### Changed FR IDs

- 相对 v0.2 的全面修订。

---

## [v0.2] - 2026-11-04

### Decisions

- 修复可行性漏洞：DFF 来源、层次/平坦双表示、`LogicVec`、激励、时钟、撤销、自动布局、诊断面板、运行中编辑。

### Changed FR IDs

- 相对 v0.1 的全面修订。

---

## [v0.1] - 2026-11-04

### Added

- 初版需求基线：定位、非目标、crate 分层、依赖方向、核心不变量、场景→需求追溯。

---

## 附录 A：CI 断言定义（归档自 v0.5.9 §0.6）

本附录为 `tools/check_doc.py`（FR-TEST-01）**A 系列断言的单一实现依据**。需求文档 §9.5 只引用本表，不重复定义。**K 系列（K1—K7）唯一定义处为 `docs/003_tasks.md` §18**，本附录只登记指针，不登记其判定口径（OQ-96）。

| 断言 | 检查内容 | 执行模式 |
|---|---|---|
| A1 | §4 全部 ID 被 §8 矩阵覆盖，无重复、无跨阶段 | 机械 |
| A1 附 | 工期算术与 §8.1 阶段表一致 | 机械 |
| A2 | §4.6.4 声明的语法构造都有 NodeKind 或降级目标 | 机械 |
| A3 | §7.2 每个 NodeKind 的 PortKind 产出在 §7.5.1 有定义 | 机械 |
| A4a | §4.6.10 映射覆盖 §7.2 全部 NodeKind（31 种） | 机械 |
| A4b | FR-CG-06 测试范围 26 = 31 − 源节点 3 − Bram/Dsp 2 | 机械 |
| **A4c** | **§8.1 / §8.2 / §9.3.1 标题（小计 31）/ §9.3.1 计数式（distinct 34、磁盘 35）/ §9.5 一致**（OQ-89 三式） | 机械 |
| A5a | 文档侧：§7.2 `name_index` 标注 `#[serde(skip)]` | 机械；**允许 grep 例外**（命令须锚定目标代码行、须附未经转述的输出原文，OQ-94） |
| A5b | 源码侧：`verilite-core` 无 GUI 类型引用 | crate 不存在时 SKIP |
| **A6** | **取 `git diff <prev_commit> -- docs/001_requirement.md`，按「解析口径」提取 §4 变更行（需求列或验收列在 Markdown 与空白归一化后不同）⇒ 该 ID 必须在 CHANGELOG 对应版本条目 `Changed FR IDs` 出现**；措辞变更也入表 | 机械（OQ-95） |
| **A6 前置** | **`docs/CHANGELOG.md` 存在；附录 B 每个历史 hash 可 `git cat-file -e` 解析；该 commit 下文档版本头的版本号 token 与表中版本号相等（或命中版本别名表）** | 机械（OQ-88 + OQ-92 细化） |
| A7 正向 | 附录编号与正文引用一致（B1—B5、OQ、R、DiagCode） | 机械 |
| **A7 反向** | **本轮新增的已关闭 OQ 必须在需求文档 §10 有定义行，且在 `docs/CHANGELOG.md` 对应版本条目 `Decisions` 段出现**（OQ-91 取代 OQ-86） | 机械 |
| A8 | §7.8 枚举定义完整；`PrimitiveParams` 不含激励参数；`StimulusConfig` 覆盖 Clock/Reset/Enable/Input；代码块无 Markdown 标记泄漏；全文表行分列数与所属表头一致（OQ-95） | 机械 |
| **A9a** | **全文 `pub (struct\|enum) (\w+)` 计数，0 重复**（OQ-90） | 机械 |
| A9b | 跨节字段级一致 | 人工 |
| A10 | 各处「20 种」与 §7.9 清单长度一致；清单 = NodeKind 31 − P1 运算 9 − Bram/Dsp 2 | 机械 |
| **验收列只增不减** | 逐行比较 §4 验收列，缺失要素须在本文件对应版本条目 `Removed Acceptance Elements` 出现 | 机械 |

**计数口径（OQ-96）**：上表 **18 行**中**机械项 16 条** = A1、A1 附、A2、A3、A4a、A4b、A4c、A5a、A6、A6 前置、A7 正向、A7 反向、A8、A9a、A10、验收列只增不减；**A5b**（待源码，crate 不存在时 SKIP）与 **A9b**（人工）不计入。需求 §9.5 清单为 **15 行机械项**，其中 A7 一行含正向与反向两条，故 **15 行 == 16 条**。**「A1—A8、A9a、A10、A4c」是家族简写，不得用作计数**：它把 A4c 重复计入 A4，且漏计 A1 附 / A4a / A4b / A6 前置 / A7 反向。

**K 系列指针（OQ-96）**：检查对象为 `docs/003_tasks.md`，**唯一定义处为该文件 §18**，本附录不重复定义。七条主题依次为——K1 任务表结构与依赖图、K2 工时计数、K3 复杂度区间与偏差判定、K4 逐图边集与内部/跨阶段边数、K5 两条关键路径与里程碑表、K6 双人分配与末尾换行符、K7 节号引用三分法。

**断言集总数 = A 系列 16 + K 系列 7 = 23 条**（需求 FR-TEST-01 验收列）。**A11/A12/A13 尚未在需求 §9.5 定义，不进入 CI**（002 §16.2）。

**K7 已知盲区**：只校验节号**存在性**，不校验**语义指向**。若某任务本意引需求 §6.1 却写成裸 `§6.1`，而 002 恰好也有 §6.1，K7 判绿但引用错指——v0.5.13 在 003 T0-01 实测到此例（目录树在需求 §6.1，002 §6.1 是公共 API 概览）。此类错指须人工复核，或另立断言，**不得声称 K7 已覆盖**。

**解析口径**（A6/A4c/A7/A9a/A10/验收列只增不减 共用的取值规则，OQ-95）：

| 项 | 规则 |
|---|---|
| 表格分列 | 按**未转义**竖线切分；反斜杠转义的竖线（如 `` `1 \| X = 1` ``）**不作**分隔符。§4 表为 5 列（ID / 需求 / 优先级 / 工期 / 验收）。**书写规则**：单元格内出现的任何竖线（含代码段内）一律转义，否则该行拆列数与表头不符 |
| 表列数一致 | 每个表块内所有行的分列数必须等于表头分列数；不等即该行含未转义竖线，须改正而非放宽解析 |
| 文本归一化 | A6 比较「需求列 + 验收列」时，先删除 `*`、反引号并折叠全部空白，再判等。**仅去粗体或仅调空白 ⇒ 不算变更，不入表** |
| FR ID 提取 | `^\|\s*\**\s*(FR-[A-Z]+-[0-9]{2})` 匹配 §4 表行；§9 追溯矩阵的同 ID 行不参与 A6 |
| `Changed FR IDs` 提取 | 取版本条目该小节正文内出现的全部 `FR-[A-Z]+-[0-9]{2}`，含引注行；**故否定性批注不得写在本小节内**（OQ-95） |
| §8 覆盖判定 | 需展开范围写法 `FR-XXX-01~05、07、09~16` 后再取集合，不得只做字面匹配 |
| NodeKind 计数 | 按逗号切分并剥行尾注释；带载荷的变体（`Submodule(SubmoduleRef)`）计入 ⇒ 共 31 |
| 版本头 token | `**版本**：` 后首个 `v[0-9]+(\.[0-9]+)*`，其后的括号说明不参与比较 |
| 版本别名 | `v0.5 ≡ v0.5.0`（commit `83dc971` 文档版本头写作 `v0.5`） |

**硬规则**：需求文档 §9.5 中标 `[x]` 的机械项必须附脚本输出摘要；`check_doc.py` 交付前，机械项一律 `[待脚本]`，人工不得先打勾。**例外**：A5a 允许人工执行，但必须附命令原文与**未经转述的**输出原文（OQ-87，由 OQ-94 收紧）。命令须锚定目标代码行——自检清单自身引用了被测文本，未锚定的 grep 会命中清单行，使声称的匹配数与实跑不符。

---

## 附录 B：版本与 git commit 映射（历史溯源索引 + A6 前置校验对象）

A6 取 §4 变更集与本节对应版本条目的 `Changed FR IDs` 做集合比较；差集非空即 FAIL。**基线解析（OQ-93）**：`prev_commit` 由 `git log` 从 `HEAD` 向历史回溯，取第一个「该 commit 下文档版本头 token ≠ 当前版本号」的 commit；当前版本取工作树（未提交）或 `HEAD`（已提交且版本头一致）。**本表只提供历史版本的人工溯源索引，不参与 `prev_commit` 解析**，故不存在「待提交」例外。

**A6 前置校验**：本表每行 hash 必须能 `git cat-file -e` 解析，且该 commit 下 `docs/001_requirement.md` 版本头的版本号 token 必须等于表中版本号，或命中版本别名 `v0.5 ≡ v0.5.0`。

| 版本 | commit | commit message 备注 |
|---|---|---|
| v0.5.12 | `21099cb` | |
| v0.5.11 | `5bee67b` | **非 `HEAD` 祖先**（历史改写遗留）；hash 可解析且版本头 token 匹配，故 A6 前置判绿，但溯源链在此断开。见 v0.5.13 `Notes` |
| v0.5.10 | `0e61710` | |
| v0.5.9 | `fcdc094` | |
| v0.5.8 | `6f32afe` | |
| v0.5.7 | `d2c78fe` | |
| v0.5.6 | `ab218f3` | |
| v0.5.5 | `9581298` | |
| v0.5.4 | `be13cef` | |
| v0.5.3 | `8d33b72` | |
| v0.5.2 | `3f3e6bf` | |
| v0.5.1 | `8e30a7a` | |
| v0.5.0 | `83dc971` | commit message 为 `Add requirement v0.5`；文档版本头亦写作 `v0.5`。按 OQ-92 别名 `v0.5 ≡ v0.5.0` 归一化后通过 A6 前置 |
| v0.4 | `0a8b131` | |
| v0.3 | `356d2f5` | |
| v0.2 | `09aabd0` | |
| v0.1 | `c7c32b8` | |

> **注**：本表按版本降序排列，**首行为已提交的最近一个历史版本**。v0.5.13 提交后，其 hash 由下一版补入本表首行；在此之前 A6 仍可对 v0.5.13 执行，因为基线取自 `git log` 回溯而非本表（OQ-93）。**A6 前置只校验 hash 可解析与版本头 token 匹配，不校验祖先关系**——非祖先 commit 会判绿但溯源链断开（本表 v0.5.11 行即此例）。

---

**一句话总结**：本 CHANGELOG 承载从需求文档剥离的修订历史、逐 FR 变更台账、决策落地记录与 CI 断言定义归档，作为 A6、A6 前置、A4c、A9a、A7 反向与验收列只增不减六条断言的唯一依据；v0.5.11 起需求文档不再内嵌 §0，本文件与需求文档必须同 commit 提交（OQ-88）；v0.5.12 起 A6 基线由 `git log` 回溯解析而非本表补填（OQ-93），`Changed FR IDs` 段为纯 ID 集合（OQ-95）；**v0.5.13 起本附录是 A 系列 16 条机械项的口径唯一定义处，K 系列 7 条唯一定义处为 `003_tasks.md` §18（本附录只登记指针），断言集共 23 条、检查对象为 001/002/003 三份（OQ-96）；B1—B5 的 CI 门禁非阻塞与阶段 4 人工验收须达标为两个口径（OQ-97）。本版 A6 实测：`prev_commit` = `baf1ddf`，§4 表 71 → 71 行，变更集 = {FR-TEST-01}，验收要素删除 0 / 新增 1；附录 B 17 行全部可解析且 token 匹配，其中 `5bee67b`（v0.5.11）非 `HEAD` 祖先，已标注未改写历史。**
