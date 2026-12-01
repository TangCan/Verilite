# Verilite 测试报告

- 文档编号：VLT-CO-05
- 版本：v0.2
- 测试日期：2026-11-30
- 测试范围：Rust 全仓、Python 检查器、本机 Icarus、VCD / CSV、文档一致性、性能代理、B4 Windows 窗口可见性补测与 GUI 中文字体
- 报告结论：**本地自动门禁与 Ubuntu CI 通过；参考机型物理测量和人工签收未完成，M4 不能判定通过**

## 1. 测试对象

| 项目 | 内容 |
|---|---|
| 需求基线 | `docs/001_requirement.md` v0.5.13 |
| 设计基线 | `docs/002_design.md` v1.15 |
| 任务基线 | `docs/003_tasks.md` v1.05 |
| 已提交代码基线 | 公共仓库 `TangCan/Verilite` 的 `master`；最终五作业 CI 基线 `5ac3f81`，证据归档提交另记录 |
| 工作树改动 | B4 Windows 窗口可见性采集器与 12 项回归已提交为 `2ace436`；内嵌中文字体修复已提交为 `466c399`，其 B4 新二进制补测证据随归档提交记录 SHA |
| 程序版本 | Cargo workspace 0.1.0，正式发布版本待确定 |

## 2. 测试环境

| 项目 | 本机环境 |
|---|---|
| 操作系统 | Windows 10，OS 版本 10.0.26200 |
| CPU | AMD Ryzen 7 9700X 8-Core，16 逻辑处理器 |
| 内存 | 约 31.1GiB |
| 显示 | AMD Radeon Graphics，2560×1440 |
| Shell | Git Bash |
| Rust 构建策略 | `CARGO_INCREMENTAL=0`，`-j 1` |
| Icarus | Icarus Verilog 14.0，真实执行 |
| Python | 标准库 unittest 与检查器脚本 |

PO 已于 2026-11-30 批准当前开发机作为正式参考机（DEC-06），作为对 NFR-03 指定 CPU / 内存 / 分辨率的书面偏差接受；001 原文保持不变。本报告已记录参考机自动代理与 B4 窗口可见性补测，B1 真实呈现、B4 人工双击/录屏与人工签收尚未完成。

## 3. 测试执行结果

### 3.1 Rust 全仓

执行命令：

```text
CARGO_INCREMENTAL=0 cargo test -j 1 --workspace
```

结果：

```text
54 个测试二进制 / 46 个非空套件
777 passed / 0 failed / 0 ignored
exit code 0
```

字体字形回归新增 1 条，本机计数由 775 增至 **776**；`F9` 帧计复位回归再增 1 条，公共 CI 基线 `cc273b7` 已同为 **777**。

补充静态与构建门禁（桌面导出增量完整执行并通过）：

```text
cargo fmt --all --check
cargo clippy -j 1 --workspace --all-targets -- -D warnings
cargo build -j 1 --workspace
```

### 3.2 Python 检查器回归

执行命令：

```text
python -m unittest discover -s tools -p "test_*.py"
```

结果：

```text
144/144 PASS
golden 15 / waveform 58 / doc 20 / compliance 11 / ci-evidence 18 / reference 10 / windows-startup 12
```

新增 1 项 DEC-08 遗留接受登记回归，核对 06 台账、08 签收页与 01 / 02 叙述一致；Python 回归 **143 → 144**，其中 doc **19 → 20**。

新增 1 项结项状态回归，确保已进入 Git 交付树的 cargo-deny 报告与第三方许可清单继续按“归档时复核”处理，不再被列为待生成或待复制。

新增 1 项双许可证回归，核对 Cargo 声明、`LICENSE-MIT` / `LICENSE-APACHE` 标准文本要点与 README 入口，防止许可证策略已确定但原文再次缺失；Python 回归 **126 → 127**，其中 doc **16 → 17**。当时权利归属仍待项目负责人签署，自动化测试不代填；后续由 PO 于 2026-11-30 书面确认选项 A（DEC-07）。

新增 1 项权利归属状态回归，核对 README 中 PO 对选项 A 的确认、MIT 版权行、DEC-07 决策、BG-05 已关闭与 AC-13 已完成，防止已确认状态回退为待确认；Python 回归 **129 → 130**，其中 doc **18 → 19**。

新增 1 项 PO 批准参考机偏差回归，覆盖非 NFR-03 环境在未批准、精确匹配、PO 批准三条路径；批准偏差时证据同时记录 `matches_nfr_03=false`、`po_approved_reference_deviation=true`、`is_reference_machine=true` 与批准依据，物理窗口和人工签收仍为 false。新增 1 项结项状态回归，核对 DEC-06、001 原文冻结和“不得声称匹配原参考规格”的表述；Python 回归 **127 → 129**，其中 doc **17 → 18**、reference **8 → 9**。

新增 6 项参考机采集器回归，覆盖关键原生命令接线、非零退出码、空白或无输出、成功输出修剪、工作树空输出许可及 PO 批准偏差证据。失败夹具让 `git` 以 128 退出；修复前采集器仍生成 `commit=""`、`dirty_worktree=false` 的证据包，修复后返回 `FAIL:` 与退出码 1，且不生成 `summary.json`。

新增 1 项命令清单回归，覆盖 `-SkipBuild` / `-SkipB4Proxy` 的四种组合：跳过命令不再写入 `commands.txt`，B1 / B2 / B3 / B5 和 Criterion 复制步骤始终保留。

新增 1 项 B4 测量文件回归，覆盖缺失文件明确失败、显式跳过与有效 JSON 三条路径。隔离假工具链运行真实采集器确认：B4 进程以 0 退出但未写 `b4-proxy.json` 时，修复前仍生成 `b4_proxy_ms=null` 的汇总；修复后返回 `FAIL:` 与退出码 1，且不生成 `summary.json`。有效 B4 输出仍正常完成采集并记录测量值。

新增 1 项 B4 字段完整性回归，覆盖空对象、字符串耗时与缺失阈值结论。真实采集探针确认：`b4-proxy.json` 为 `{}` 时，修复前仍返回 0 并生成两个 B4 字段均为 `null` 的汇总；修复后要求数值型 `main_to_first_ui_ms` 与布尔型 `proxy_within_budget`，不完整输入明确失败且不生成汇总，完整测量仍正常通过。

新增 1 项 B4 语义一致性回归，覆盖负耗时、`2000ms` 标为不通过、`2001ms` 标为通过，以及 `0` / `1999.999` / `2000` / `2000.001` 的阈值两侧。隔离真实函数探针先确认两类矛盾输入在修复前均以退出码 0 被接受；修复后要求有限、非负耗时，并拒绝与 `main_to_first_ui_ms <= 2000` 不一致的布尔结论，Python 回归 **130 → 131**，其中 reference **9 → 10**。该检查只加固代理证据，不替代 B4 物理窗口测量。

新增 12 项 Windows 启动可见性回归，覆盖有效样本、至少 5 次、负耗时、非有限耗时、阈值结论矛盾、零面积窗口、错误标题、CSV 保留全部样本与 SHA-256 清单；纯数据与 CSV 测试在 Ubuntu 执行，Win32 采集仅在 Windows 实跑。

新增 1 条字体字形覆盖回归：应用入口安装内嵌 Noto Sans SC 后，`Proportional` 与 `Monospace` 两个字体族对中文 UI 文案均具备字形；物理窗口抓图确认工具栏、调色板与面板中文标签正常显示。该回归只验证字形覆盖，不替代 AC-12 的人工 DPI / 字体签收。

### 3.3 本机 Icarus 与波形对照

执行命令：

```text
python tools/check_golden.py
python tools/check_waveform.py
```

结果：

```text
Icarus text golden: 7/7 PASS
Icarus VCD / Verilite VCD / Verilite CSV: PASS
```

边界：这是本机真实工具结果，不替代 Ubuntu CI 运行证据。

### 3.4 文档一致性

执行命令：

```text
python tools/check_doc.py -v
git diff --check
git diff --exit-code -- docs/001_requirement.md
```

结果：

```text
断言集 23/23 PASS
额外 A5b PASS
K7 = 509（001 99 / 002 296 / 003 114），悬空 / 错指 0
001 零改动
git diff --check PASS
```

### 3.5 Ubuntu CI

| 运行 | 提交 | 结果 |
|---|---|---|
| `46135524390` | `745d61e` | Windows `test` 与 Ubuntu `golden`、`fuzz`、`doc-check`、`licenses` 全部通过 |
| `46136169923` | `0155ea7` | 采集器与文档提交复跑，五作业全部通过 |
| `46137091060` | `801e99d` | CI 证据登记提交复跑，五作业全部通过 |
| `46137512634` | `fc20579` | 文档当前状态修正提交复跑，五作业全部通过 |
| `46137727799` | `e4f13ef` | 采集器 SHA-256 清单 LF 修复提交复跑，五作业全部通过 |
| `46138774188` | `6294ff0` | 验收证据文档级联提交复跑，五作业全部通过 |
| `46139117792` | `45d470b` | 结项材料包证据刷新提交复跑，五作业全部通过 |
| `46139477300` | `2d370c9` | 结项材料证据收口提交复跑，五作业全部通过 |
| `46371212059` | `ac2b330` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第九轮绿色基线 |
| `46403992353` | `5ac3f81` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第十轮绿色基线 |
| `46427063249` | `7c0a306` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第十一轮绿色基线，Windows 776 / 0 / 0 |
| `46432356795` | `218a268` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第十二轮归档的绿色基线，Windows 776 / 0 / 0，Ubuntu `golden` Python 144/144 |
| `46560336526` | `cc273b7` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第十三轮归档的最新绿色基线，Windows 777 / 0 / 0，Ubuntu `golden` Python 144/144 |
| `46369109365` | `e49fd30` | `golden` 失败：浅克隆无法读取合规源提交，Ubuntu `pwsh` 误执行 Windows `.cmd` 探针；其余四作业通过 |

前十条 Windows 日志汇总均为 **54 个测试套件 / 775 passed / 0 failed / 0 ignored**，第十一轮与第十二轮均为 **776 passed**，第十三轮为 **777 passed**；Ubuntu `golden` 完成 Python 检查器自测（第十一轮 143/143，第十二轮与第十三轮 144/144）、Icarus 安装、七例文本 golden、VCD 三源对照与 T4-05 golden / behavior / counter 回归。十三轮原始 `run.json` / `logs.zip`、统一 `summary.json`、manifest 与 SHA-256 已归档至 `../../evidence/ci/`，不再依赖会被源码包排除的 `target/ci-evidence/`。该证据关闭 BG-01，但不替代参考机型物理窗口测量或人工签收。

#### 3.5.1 本机开源合规检查

2026-11-30 使用与 CI 相同的 cargo-deny **0.22.2**，按 `--all-features` 执行 licenses / bans / sources / advisories 四项检查，全部通过。先以 `HEAD` 的 `deny.toml` 复现 `CC0-1.0` / `MPL-2.0` 两条未使用许可白名单告警；移除后复查，`license-not-encountered` 告警 **2 → 0**，既有重复版本警告仍按 `multiple-versions = "warn"` 保留。

检查报告、**321** 个包的第三方许可 TSV、元数据与 SHA-256 清单位于 `../../evidence/compliance/`，元数据绑定源提交 `22ec1d6` 和全部输入文件哈希，可随 Git 交付。仓库已补 `LICENSE-MIT` 与 `LICENSE-APACHE`，但该合规报告生成时仍记录“许可证原文缺失”，当前以仓库许可证文件补足；PO 已于 2026-11-30 书面确认选项 A 的权利归属与双许可证授权（DEC-07），AC-13 已完成，BG-05 已关闭。

新增 `../../tools/check_compliance.py` 自动核对当前输入、声明源提交中的对应文件、报告 / TSV 哈希、321 包 / 15 许可列结构及 SHA-256 清单覆盖。源输入按 manifest 声明的 CRLF→LF 规则归一化；校验清单仍必须为 LF，路径不得越出 `evidence/compliance/`。11 项聚焦回归全部通过，CI `licenses` 作业在 cargo-deny 后执行该校验。

#### 3.5.2 CI 证据归档校验

`python tools/check_ci_evidence.py` 对本机十三轮归档执行通过：manifest 至少保留十三轮，Run ID 与目录、原始元数据的完成 / 成功状态与提交 SHA、统一摘要五作业成功结论逐轮一致；每个 `logs.zip` 通过 CRC 检查，含且仅含 `test` / `golden` / `fuzz` / `doc-check` / `licenses` 五份汇总日志，无重复或穿越成员；全部归档日志成员不得含 GitHub Actions `##[error]` / `::error` 失败标记，五份汇总日志均须非空。根清单覆盖 manifest 加 39 个运行文件，共 **40** 项 SHA-256 全部匹配，证据目录无清单外文件。原始元数据与日志包同时与 `target/ci-evidence/` 的对应文件逐字节核对一致。

Run `46369109365` / `e49fd30` 曾暴露出归档校验之外的两项跨平台配置缺口：`golden` 浅克隆无法读取合规证据绑定的历史提交 `22ec1d6`；Ubuntu 自带 `pwsh` 使四项 Windows `.cmd` 原生探针被交给 `xdg-open`。现已为 `golden` 增加 `fetch-depth: 0`，并以 `POWERSHELL and WINDOWS_NATIVE` 限制这四项回归；其余 PowerShell 与 JSON 测试仍在 Linux 执行。修复后本机 Python **126/126**、Rust **775/775**、fmt / Clippy / build、合规、CI 证据与文档 **23/23 + A5b** 全部通过；Run `46371212059` / `ac2b330` 已取得五作业全绿并追加归档。B4 语义加固提交 `5ac3f81` 的 Run `46403992353` 再次五作业全绿，作为第十轮追加归档。

**18** 项聚焦回归覆盖有效夹具、日志篡改、清单缺项、清单外文件、路径穿越、缺作业、作业失败、运行未成功、摘要 / 原始元数据提交不一致、危险 ZIP 成员、日志包缺作业、非 UTF-8 摘要与畸形 manifest 的明确 FAIL，并覆盖 `##[error]`、`::error` 两种失败命令拒绝，空白作业日志拒绝及 `##[warning]` / `::warning` 内容放行。哈希与 manifest 均会在篡改探针中同步刷新，因此该组回归明确证明校验器不只依赖哈希一致性。`doc-check` 作业已配置执行该校验；`.gitattributes` 对 `evidence/ci/**` 与 `evidence/compliance/**` 禁用文本换行转换，避免 Windows 检出改变原始证据字节。该归档校验步骤已在历史 Ubuntu `doc-check` 中通过；最新 B4 证据加固的五作业复跑已追加为第十轮。

### 3.6 性能自动代理

以下数据来自 2026-11-24 固定夹具测量，记录于 `../002_design.md` §11.5：

| 项目 | 代理结果 | 阈值 | 结论 | 边界 |
|---|---:|---:|---|---|
| B1 | mean 1.10ms / peak 3.25ms | ≤16ms | 代理通过 | 不含 tessellation、GPU 呈现与物理输入 |
| B2 | 中位数 845.54ms | ≤1s | 代理通过 | 非参考机型 |
| B3 | 核心解析中位数 6.75ms；GUI 首帧累计 87.551ms | ≤1s | 代理通过 | 非参考机型；GUI 代理不含进程启动、GPU 呈现与物理窗口可见性 |
| B4 | 入口到首帧 UI 394.65ms | ≤2s | 代理通过 | 不等同双击到主窗口可见 |
| B5 | 386.96MiB | ≤500MB | 代理通过 | RSS 采样，非峰值分配审计 |

结论：五项自动代理均在阈值内。新增 B3 GUI 首帧代理的解析 **12.489ms**、GUI 构造 **1.334ms**、首帧 **73.728ms**、首帧累计 **87.551ms**、第二帧累计 **124.137ms**，只验证测量链有效，不能据此关闭 B1 / B4 物理窗口和 B1—B5 人工签收。

2026-11-28 使用 `tools/run_reference_acceptance.ps1` 在当前开发机完成非参考机演练。标准 `sha256sum -c` 先复现 PowerShell 5 的 CRLF 清单使 65 个文件全部误报；采集器改为显式 ASCII + LF 写入后，采集器修复提交 `e4f13ef` 的复跑读数为 B1 mean / peak **1.241 / 5.633ms**、B2 中位数 **751.309ms**、B3 核心 **6.027ms** / GUI 首帧 **72.310ms**、B4 入口代理 **180.913ms**、B5 RSS **304.07MiB**，均在对应代理阈值内，65 项 SHA-256 全部校验通过。该环境为 Ryzen 7 9700X / 31.1GiB / 2560×1440，证据包明确标记 `reference_machine=false`、`physical_window_measured=false`、`human_signoff_complete=false`，只证明采集链有效。

2026-11-30 在 PO 批准的当前参考机（DEC-06）与干净 `5ac3f81` 工作树执行正式代理采集，`dirty_worktree=false`、`matches_nfr_03=false`、`po_approved_reference_deviation=true`、`is_reference_machine=true`。结果为 B1 mean / peak **1.253 / 3.652ms**、B2 中位数 **735.757ms**、B3 核心中位数 **6.209ms** / GUI 首帧累计 **78.630ms**、B4 入口到首帧 UI **394.492ms**、B5 RSS **302.200MiB**，五项代理均在阈值内。原始 JSON、Criterion 数据、日志、环境与 65 项 SHA-256 已归档至 `../../evidence/reference/5ac3f81/`；`physical_window_measured=false`、`human_signoff_complete=false`，因此只关闭参考机代理采集缺口，不关闭 B1 / B4 物理测量、B1—B5 人工签收或 T4-05 / M4。

2026-11-30 使用 `tools/measure_windows_startup.py` 对绑定 `7f9a0a3` 代码基线的 release EXE 执行 B4 自动窗口可见性补测。ShellExecute 到 Win32 可见主窗口的 5 次耗时为 **308.090 / 255.592 / 277.563 / 246.809 / 269.295ms**，最坏 **308.090ms**，全部低于 2000ms；JSON、CSV 与 SHA-256 清单归档至 `../../evidence/reference/7f9a0a3/b4-windows/`。该证据不含人工 Explorer 双击、录屏或人工签收，且不证明首帧已绘制或人工可交互，`physical_acceptance_evidence_complete=false`、`recording_included=false`、`human_signoff_complete=false`，因此 B4 正式验收与 T4-05 / M4 仍不关闭。

2026-11-30 中文字体修复（`466c399`）后，对新的 release EXE（SHA-256 `9e1cde06…`）以同一命令重测 B4 自动窗口可见性：5 次耗时为 **388.947 / 258.524 / 262.680 / 259.514 / 268.908ms**，最坏 **388.947ms**，全部低于 2000ms；JSON 记录 `code_commit=466c399…`、`tracked_worktree_clean=true`，证据归档至 `../../evidence/reference/466c399/b4-windows/`。该证据同样不含人工双击、录屏或签收，B4 正式验收与 T4-05 / M4 仍不关闭。

2026-12-01 对含 `F9` 帧计复位的 release EXE（SHA-256 `086d12a6…`，22,965,760 字节）以同一命令第三次重测 B4 自动窗口可见性：5 次耗时为 **598.029 / 230.976 / 255.034 / 227.342 / 238.712ms**，最坏 **598.029ms**、均值 **310.019ms**，全部低于 2000ms；JSON 记录 `code_commit=cc273b7…`、`tracked_worktree_clean=true`、`binary_sha256=086d12a6…`，证据归档至 `../../evidence/reference/cc273b7/b4-windows/`。该证据同样不含人工双击、录屏或签收，B4 正式验收与 T4-05 / M4 仍不关闭。

## 4. 功能与回归覆盖

| 领域 | 主要覆盖 |
|---|---|
| 核心图模型 | 31 NodeKind、端口、校验、持久化、撤销 / 重做 |
| 仿真 | 四态事件、复位、运行分片、层次实例、多实例激励 |
| Verilog | 解析、展开、参数、DFF 归一化、导入诊断；`verilite-emit` 库级确定性导出；桌面当前图导出、错误映射、空路径与 IO 失败无副作用 |
| GUI | 画布、缩放、LOD、子图、属性、小地图、诊断、控制栏、当前图 Verilog 导出 |
| 阶段 4 | BRAM / DSP、激励向量、VCD / CSV 导出 |
| 工程切换 | 图名、属性、激励、仿真显示、诊断状态隔离 |
| 工具链 | golden、VCD、文档检查器的成功与失败路径 |

## 5. 缺陷统计

本机自动测试未发现失败用例。已知未关闭项不是“测试通过即可关闭”的事项，主要包括：

- T4-05 / M4 外部证据缺口；
- D-09、D-12、TX-04 OQ ③；
- 001 侧伴随缺口 1—5；
- 发布、合规、物理签收与归档缺口。

详细状态见 `06-defects-and-risks.md`。本报告不虚构已修复 Bug 总数，因为仓库未建立统一缺陷编号和完整历史台账。

## 6. 风险与限制

1. Ubuntu CI 已确认当前提交的跨平台自动回归；B4 自动窗口可见性补测达标，但 B1 真实呈现、B4 人工双击/录屏与参考机型人工签收仍未确认。
2. 当前开发机强于参考机型且分辨率不同，性能数据不能直接代表参考环境。
3. 无头 GUI 未覆盖真实 DPI、GPU 呈现和鼠标手感；中文字体已内嵌并新增字形回归，物理窗口抓图确认中文标签正常，但 DPI / 字体组合的人工签收仍未完成。
4. 本机 Icarus 版本为 14.0，CI 版本以 workflow 实际安装结果为准。
5. 正式证据必须绑定最终归档提交 SHA；777 条 Rust 结果已在 Run `46560336526` / `cc273b7` 的 Windows CI 日志中复现（代码基线 `cc273b7`），归档时同时记录最终文档提交。

## 7. 测试结论

本地自动门禁与 Ubuntu CI 全部通过，未发现阻断性自动回归失败。项目仍缺少 B1 真实呈现、B4 人工双击/录屏以及 B1—B5 人工签收，因此：

- 可以确认当前约定功能范围已完成并通过本地自动验证；
- 不能确认 T4-05 / M4 已验收；
- 不能据此签署正式结项报告。

## 8. 审核

| 角色 | 意见 | 签字 | 日期 |
|---|---|---|---|
| 测试执行人 | 本机结果如实记录 |  |  |
| 测试负责人 | 待审核 |  |  |
| 开发负责人 | 待审核 |  |  |
| 验收方代表 | 待外部证据齐备后审核 |  |  |
