# Verilite 验收方案与验收状态

- 文档编号：VLT-CO-04
- 版本：v0.4（发布归档稿）
- 编制日期：2026-11-28
- 验收对象：Verilite 阶段 4 与 M4
- 当前结论：**已按 DEC-09 参考机自动判据通过；BG-04 发布归档已完成（v0.1.0），验收关闭**

## 1. 验收依据

1. `../001_requirement.md` v0.5.13，特别是 §8.2、§9.6、§10 OQ-97。
2. `../002_design.md` v1.21，特别是 §11.5、§12.5、§13.6。
3. `../003_tasks.md` v1.11，特别是 T4-05、TX-03 与 M4。
4. `../CHANGELOG.md` 与对应提交的 Git 历史。
5. 本材料包 `03-deliverables.md`、`05-test-report.md`、`06-defects-and-risks.md`。

## 2. 验收原则

1. 所有结论绑定提交 SHA、环境、命令、原始结果和执行人。
2. 本机 Icarus 结果不替代 Ubuntu CI。
3. B1—B5 以 PO 批准参考机上 `tools/run_reference_acceptance.ps1` 的自动采集结果为达标判据（DEC-09）；确实无法自动采集的子判据登记为已接受限制（CO-06 / CO-07），不安排人工测试与签字。
4. CI nightly 的非阻塞属性不等于 B1—B5 可以不达标。
5. 001 需求基线保持冻结，不得通过修改需求口径规避验收。

## 3. 验收环境

### 3.1 自动化环境

| 环境 | 要求 | 当前状态 |
|---|---|---|
| Ubuntu CI | GitHub-hosted Ubuntu，安装 Icarus Verilog，执行 `golden` 作业 | 四十七场五作业全绿；最新 Run `47083356432` / `f581950` |
| Windows 本地 | 可构建 workspace、运行 Rust / Python 测试 | 已执行并通过 |
| 本机 Icarus | 真实 `iverilog` / `vvp`，非缺工具跳过 | 已安装 Icarus 14.0 并通过 |

### 3.2 物理验收环境

| 项目 | 要求 / 批准依据 | 当前状态 |
|---|---|---|
| CPU | 原 NFR-03 为 Intel Core i5-12400；PO 已批准当前机器偏差 | AMD Ryzen 7 9700X，8 核 / 16 逻辑处理器 |
| 内存 | 原 NFR-03 为 16GB；PO 已批准当前机器偏差 | 约 31.1GiB |
| 分辨率 | 原 NFR-03 为 1920×1080；PO 已批准当前机器偏差 | 2560×1440；实际测试分辨率与缩放必须记录 |
| 系统 | Windows 桌面环境 | Windows 10，OS 版本 10.0.26200 |
| 显示 | 真实主窗口可见、DPI 与字体正常 | 内嵌 Noto Sans SC 字形回归与无头渲染断言通过；物理目视复核按 DEC-09 取消 |

PO 已于 2026-11-30 批准当前开发机作为正式参考机（DEC-06）。这是对 001 NFR-03 环境的书面偏差接受：001 原文保持不变，证据必须记录真实硬件与显示环境，不得声称匹配 i5-12400 / 16GB / 1920×1080。该批准只改变验收环境，不豁免 B1—B5 阈值。DEC-09 起物理窗口人工测量与人工签收取消，判据为该参考机上的自动采集结果。

## 4. 验收项与通过标准

| 编号 | 验收项 | 方法 | 通过标准 | 当前状态 |
|---|---|---|---|---|
| AC-01 | 七例 Icarus 文本 golden | Ubuntu CI 执行 `tools/check_golden.py` | 7/7 PASS | CI 通过：Run `47019169181` / `9e837dd` |
| AC-02 | VCD 三源对照 | Ubuntu CI 执行 `tools/check_waveform.py` | Icarus VCD / Verilite VCD / CSV 一致 | CI 通过：Run `47019169181` / `9e837dd` |
| AC-03 | 阶段 4 Rust 对照 | Ubuntu CI 执行 T4-05 golden / behavior / counter 套件 | 全部通过 | CI 通过：Run `47019169181` / `9e837dd` |
| AC-04 | 全仓自动回归 | Windows 执行 fmt、Clippy、build、test；Ubuntu 执行阶段 4 跨 crate 回归 | 全部通过，0 failed | CI 通过：Windows 782/782（Run `47019169181`），五作业全绿 |
| AC-05 | 文档与需求一致性 | `check_doc.py`、K7、001 零改动 | 23/23 + A5b，悬空 0 | 本机与 Ubuntu `doc-check` 均通过 |
| AC-06 | B1 渲染 | PO 批准参考机真实窗口，1000 节点 / 2000 连线，规定 15 秒操作序列 | 帧时间 ≤16ms | 已通过（DEC-09）：`cc273b7` 基线三相位 `peak` 最大 4.994ms、mean 1.409ms、掉帧 0 |
| AC-07 | B2 仿真 | PO 批准参考机运行 10000 周期固定夹具 | 总时长 ≤1s | 已通过（DEC-09）：Criterion 中位数 822.260ms |
| AC-08 | B3 加载 | 参考机自动运行 `runtime_bench b3` 记录解析 / GUI 构造 / 首帧（DEC-09 起人工加载确认取消） | ≤1s | 已通过（DEC-09）：核心解析 8.020ms、GUI 首帧累计 105.840ms |
| AC-09 | B4 启动 | 参考机自动从进程创建计时到主窗口首次可见（人工 Explorer 双击登记为 CO-07） | ≤2s | 已通过（DEC-09）：入口代理 379.961ms，5 次窗口可见性最坏 598.029ms；人工 Explorer 双击登记为 CO-07 |
| AC-10 | B5 内存 | PO 批准参考机运行 10000 周期后采样 RSS | ≤500MB | 已通过（DEC-09）：10000 周期后 RSS 316,813,312 字节（302.13MiB） |
| AC-11 | 阶段 4 功能 | BRAM/DSP、小地图、激励序列、波形导出由自动回归与 Icarus 对照覆盖 | 功能正确、无阻断缺陷 | 已通过：自动回归与 Icarus 对照覆盖；DEC-09 起逐项人工操作签收取消 |
| AC-12 | GUI 可用性 | 检查 DPI、字体、缩放、拖拽、窗口缩放与视觉（含内嵌中文字体：工具栏与面板中文标签不得显示为方框） | 无阻断问题 | 已通过（DEC-09）：EXE 内嵌 Noto Sans SC（OFL-1.1）、字形回归与无头渲染断言通过；物理目视与 DPI 组合人工签收取消 |
| AC-13 | 开源合规 | cargo-deny、许可证原文、第三方清单 | 报告通过，许可证齐全，权利归属已确认 | 已完成：CI 与本机 0.22.2 四项检查通过，321 包清单及源输入 / SHA-256 自动校验已接入；`LICENSE-MIT` / `LICENSE-APACHE` 已归档；PO 于 2026-11-30 书面确认选项 A 与双许可证授权（DEC-07） |
| AC-14 | 交付归档 | 源码包、程序包、Tag、SHA-256、签收单 | 完整且可复现 | 已完成（2026-12-01）：Tag `v0.1.0`，程序 / 源码包与 SHA-256 清单已归档 |

## 5. Ubuntu CI 验收步骤

### 5.1 已取得证据

- Run `47019169181` / `9e837dd`（第十九轮，D-09 落码与合规刷新推送）：`test` / `golden` / `fuzz` / `doc-check` / `licenses` 五作业全部通过；Windows 54 个测试套件 **782 passed / 0 failed / 0 ignored**，Ubuntu `golden` 自测 Python **145/145**、`doc-check` **23/23 + A5b**（代码基线 `9e837dd`）。本轮前两次运行 `47018248515`（`pin-project-lite` 被 yank）与 `47018727792`（`Cargo.lock` 合规哈希失配）已分别以 `b7a206d`、`9e837dd` 修复。
- Run `46798762513` / `73ed8a4`（第十八轮，第十七轮证据归档推送）：`test` / `golden` / `fuzz` / `doc-check` / `licenses` 五作业全部通过；Windows 54 个测试套件 **777 passed / 0 failed / 0 ignored**，Ubuntu `golden` 自测 Python **145/145**、`doc-check` **23/23 + A5b**（代码基线仍为 `cc273b7`）。
- Run `46795665466` / `5a27f5f`（第十七轮，`v0.1.0` 发布推送）：`test` / `golden` / `fuzz` / `doc-check` / `licenses` 五作业全部通过；Windows 54 个测试套件 **777 passed / 0 failed / 0 ignored**，Ubuntu `golden` 自测 Python **145/145**、`doc-check` **23/23 + A5b**（代码基线仍为 `cc273b7`）。
- Run `46589210237` / `067537b`（第十六轮文档轮）：`test` / `golden` / `fuzz` / `doc-check` / `licenses` 五作业全部通过；Windows 54 个测试套件 **777 passed / 0 failed / 0 ignored**，Ubuntu `golden` 自测 Python **145/145**、`doc-check` **23/23 + A5b**（代码基线仍为 `cc273b7`）。
- Run `46573743762` / `7ff2742`（DEC-09 提交轮）：`test` / `golden` / `fuzz` / `doc-check` / `licenses` 五作业全部通过；Windows 54 个测试套件 **777 passed / 0 failed / 0 ignored**，Ubuntu `golden` 自测 Python **145/145**、`doc-check` **23/23 + A5b**（代码基线仍为 `cc273b7`）。
- Run `46564275274` / `6962f4c`（文档基线轮）：`test` / `golden` / `fuzz` / `doc-check` / `licenses` 五作业全部通过；Windows 54 个测试套件 **777 passed / 0 failed / 0 ignored**（代码基线仍为 `cc273b7`，与本机一致），Ubuntu `golden` 的 Python 回归为 **144/144**，`doc-check` 断言 **23/23 + A5b**。本轮新增的第 145 项工装回归在该提交之后产生，故 CI 侧 Python 仍为 144/144。
- Run `46560336526` / `cc273b7`：Windows `test` 与 Ubuntu `golden`、`fuzz`、`doc-check`、`licenses` 全部通过；Windows 54 个测试套件 **777 passed / 0 failed / 0 ignored**（代码基线 `cc273b7`，与本机一致），Ubuntu `golden` 的 Python 回归为 **144/144**，`doc-check` 断言 **23/23 + A5b**。
- Run `46432356795` / `218a268`：Windows `test` 与 Ubuntu `golden`、`fuzz`、`doc-check`、`licenses` 全部通过；Windows 54 个测试套件 **776 passed / 0 failed / 0 ignored**（代码基线 `7c0a306`），Ubuntu `golden` 的 Python 回归为 **144/144**。
- 此前 Run `46135524390`、`46136169923`、`46137091060`、`46137512634`、`46137727799`、`46138774188`、`46139117792`、`46139477300` 与 `46371212059` 亦五作业全绿，形成跨平台与文档 / 采集器提交的连续复跑证据。
- 四十七场运行元数据、原始日志压缩包、统一作业摘要与 SHA-256 清单已固化到 `../../evidence/ci/`；最新 Run `47083356432` / `f581950`，五作业全部通过。`manifest.json` 绑定每轮 Run、完整提交 SHA 和文件哈希，`tools/check_ci_evidence.py` 校验五作业成功结论、日志包作业集合、ZIP CRC / 安全成员路径、汇总日志非空、日志正文不含 GitHub Actions `##[error]` / `::error` 失败标记及 142 项 SHA-256。该归档随 Git 源码交付，不再依赖 `target/`。

### 5.2 复跑步骤

1. 将当前已验证改动形成正式提交，确认 001 零改动。
2. 确认公共远端 `TangCan/Verilite` 已建立并推送目标提交，触发 `.github/workflows/ci.yml`。
3. 确认审计 Tag `audit/requirement-v0.5.11` 在远端可解析，且 `git cat-file -e 5bee67b1bbfdd405019d00cd7d4613d7bee0f670` 成功；`golden`、`doc-check` 与 `licenses` 作业均须保留 `fetch-depth: 0`，因为 Python 自测中的合规校验会读取历史源提交 `22ec1d6`。参考机采集器的四项 Windows `.cmd` 原生探针只在 Windows 执行，Linux 上继续运行其余 PowerShell 与 JSON 回归。
4. 等待 `golden` 作业完成，检查以下步骤均为绿色：
   - Python golden / waveform / doc checker 自测；
   - 安装 Icarus Verilog；
   - `tools/check_golden.py`；
   - `tools/check_waveform.py`；
   - `t4_05_golden`、`t4_05_behavior`、`phase1a_counter`。
5. 保存运行链接、提交 SHA、日志和失败 / 成功摘要。
6. 如失败，修复后产生新的提交并重新取得全绿记录，不覆盖旧证据。

## 6. 物理窗口与 B1—B5 验收步骤

### 6.0 参考机执行清单

- [x] 已在 PO 批准的当前参考机（DEC-06）上以代码基线 `cc273b7` 完成全量自动采集，结论绑定文档提交 `6962f4c`；采集时工作树含未提交的结项材料，`environment.json` 如实记录 `dirty_worktree=true`，该改动不影响 EXE 与命令输出。
- [x] 已记录实际 CPU（Ryzen 7 9700X / 8C16T）、内存（约 31.1GiB）、GPU、驱动、Windows 10.0.26200、分辨率 2560×1440、缩放与电源模式，并按 DEC-06 登记 NFR-03 偏差。
- [x] 核对候选包 `Verilite-0.1.0-windows-x86_64-cc273b7-acceptance-candidate.zip`：139 个成员（根 5 + docs 13 + evidence 120 + EXE），包内 EXE SHA-256 `086d12a6…` 与归档记录一致。B1—B5 自动采集在同一 `cc273b7` 源码构建的 `target/release` 上执行；该包仅供交互验收分发，不含 Cargo 构建输入。已归档的 `5ac3f81` 含中文方框缺陷、`7c0a306` 不含 `F9` 帧计复位，仅作历史参考。
- [x] 已在与候选包代码提交一致的源码树上以 Rust stable、Git 与 Python 3 完成构建，Cargo 命令逐条执行并使用 `-j 1`。
- [x] 已在空目录 `evidence/reference/cc273b7/acceptance/` 中带 `-PoApprovedReferenceDeviation` 执行统一采集脚本。首次采集与 criterion 构建并发，B1 峰值 20.131ms 判 `proxy_within_budget=false`；该轮结果已如实记录在案且不予归档，静默复跑证明为负载污染，遂以 `-SkipBuild` 整套重采并只归档干净一轮。
- [x] B1 三相位 `F9` 复位后的 `peak` / `掉帧` 读数、B2 / B3 / B5 原始记录与 B4 窗口可见性计时均由工装自动产出并归档；录屏与人工双击按 DEC-09 取消，无法自动测量的部分登记为 CO-06 / CO-07。
- [x] BRAM / DSP、小地图、激励序列、VCD / CSV 波形导出与桌面 Verilog 导出均由自动回归与 Icarus 对照覆盖，不再要求人工抽验（DEC-09）。
- [x] §6.5 记录表已由自动采集结果回填；测试人签字栏按 DEC-09 取消，判据来源标注为自动工装。
- [x] 证据已固化到 `evidence/reference/cc273b7/acceptance/`：70 个文件、69 项 SHA-256（清单为 ASCII + LF），含 `diagnostics/` 内首轮负载污染失败 JSON 与三次 `runtime_bench b1` 复跑 JSON；`sha256sum -c` 全部通过，绑定提交 `6962f4c` 与代码基线 `cc273b7`。
- [x] 版权主体与权利归属已由 PO 于 2026-11-30 书面确认为选项 A（DEC-07）；`LICENSE-MIT` / `LICENSE-APACHE` 已归档，测试人与采集脚本不得代填。

### 6.1 环境与构建固定

1. 在 PO 批准的当前开发机上执行验收，关闭无关后台负载并记录电源模式；实际环境为 Ryzen 7 9700X / 约 31.1GiB / 2560×1440，按 DEC-06 作为 NFR-03 规格偏差记录。
2. 记录 CPU、内存、GPU、系统版本、DPI、分辨率、Rust 版本和 Git 提交 SHA。
3. 在同一提交上执行以下命令，所有原始结果写入独立目录 `target/reference-acceptance/`：

```powershell
New-Item -ItemType Directory -Force target/reference-acceptance | Out-Null
git rev-parse HEAD | Out-File target/reference-acceptance/commit.txt
rustc --version | Out-File target/reference-acceptance/environment.txt
cargo --version | Out-File target/reference-acceptance/environment.txt -Append
Get-CimInstance Win32_Processor | Select-Object Name,NumberOfCores,NumberOfLogicalProcessors | Format-List | Out-File target/reference-acceptance/environment.txt -Append
Get-CimInstance Win32_ComputerSystem | Select-Object TotalPhysicalMemory | Format-List | Out-File target/reference-acceptance/environment.txt -Append
Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion | Format-List | Out-File target/reference-acceptance/environment.txt -Append
cargo build --release --workspace
cargo build --release -p verilite-tests --example runtime_bench
```

### 6.2 自动代理采集

推荐使用统一采集脚本，固定环境、代理、Criterion、启动代理与 SHA-256 证据包：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run_reference_acceptance.ps1 -OutputDir target/reference-acceptance -PoApprovedReferenceDeviation
```

脚本拒绝覆盖非空输出目录，并在 `environment.json` 中明确标记是否为参考机型及批准依据（`summary.json` 另记 `reference_machine` 与 `dirty_worktree`）；使用 `-PoApprovedReferenceDeviation` 时，`matches_nfr_03=false` 但 `po_approved_reference_deviation=true`、`is_reference_machine=true`，不得伪造硬件匹配。即使环境匹配或已批准偏差，`physical_window_measured` 与 `human_signoff_complete` 仍为 `false`；按 DEC-09 这两个字段只表示未做人工观察，不再构成验收缺口。`git rev-parse HEAD`、`git status --porcelain`、`rustc --version` 与 `cargo --version` 均检查退出码，提交和版本信息不得为空；失败时输出点名 `FAIL:`、返回退出码 1，且不生成 `summary.json`。`commands.txt` 按 `-SkipBuild` / `-SkipB4Proxy` 只记录实际执行命令，并包含 Criterion 复制步骤。请求 B4 代理时，进程成功退出后仍必须生成 `b4-proxy.json`，且文件必须包含有限、非负的数值型 `main_to_first_ui_ms` 与布尔型 `proxy_within_budget`；阈值结论必须与 `main_to_first_ui_ms <= 2000` 一致，文件缺失、字段不完整、负耗时或结论矛盾时采集器明确失败且不生成 `summary.json`，只有显式 `-SkipB4Proxy` 才允许 B4 字段为空。以下分步命令是统一脚本的等价手工步骤，其输出即 DEC-09 下的 B1—B5 判据。

```powershell
target/release/examples/runtime_bench.exe b1 target/reference-acceptance/b1-proxy.json
target/release/examples/runtime_bench.exe b3 target/reference-acceptance/b3-proxy.json
cargo bench -p verilite-tests --bench b2_b3 -- --measurement-time 5 --warm-up-time 1 --sample-size 10
Copy-Item -Recurse target/criterion target/reference-acceptance/criterion
target/release/examples/runtime_bench.exe b5 target/reference-acceptance/b5.json
$env:VERILITE_STARTUP_OUTPUT = "$PWD/target/reference-acceptance/b4-proxy.json"
& target/release/verilite.exe
```

B3 代理分别记录 JSON 解析、GUI 构造、首帧与第二帧累计时间，不包含进程启动、GPU 呈现或物理窗口可见性；加载至可交互的人工确认按 DEC-09 取消，判定以 GUI 首帧自动读数为准。B4 代理会在首帧 UI 完成后写入 `b4-proxy.json` 并退出；若进程未退出则手动关闭并记录异常。Criterion 的 B2 / B3 估计值位于 `target/reference-acceptance/criterion/`。

### 6.3 B1 真实呈现补测

> 2026-12-01 口径修正（PO 书面决定）：60fps 录屏相邻帧差受 **16.67ms** 采样下限约束，逻辑上无法判定需求 ≤16ms；本机 180Hz 显示还会把 5.56ms 的真实呈现混叠为 16.67ms。原「固定 60fps 录屏逐帧算帧时间」判据退役，改用应用内生产 `FrameMeter` 的相位复位读数；录屏保留为过程佐证，不参与判定。

> DEC-09 补充（2026-12-01）：本节的三相位操作与读数已由 `tools/run_reference_acceptance.ps1` 自动完成（每相位 `F9` 复位后执行 5 秒操作并读取 `peak` / `掉帧`），不再要求人工录屏与截图；无法自动采集的 GPU 真实呈现帧时延登记为已接受限制 CO-06。

1. 打开固定 B1 夹具，确认 1000 节点 / 2000 连线和 root / 子图导航正常。
2. 每个相位开始先按 `F9` 复位帧计（顶栏 `frame` 读数清零，附 hover 提示），再执行该相位操作：100% 缩放平移 5 秒、50% 缩放 5 秒、垂直滚动 5 秒。三段录屏各自独立（`b1-100.mp4` / `b1-50.mp4` / `b1-scroll.mp4`），帧率不参与判定。
3. 每相位结束时读取顶栏 `frame: … (peak …, 掉帧 …)`，截屏 `b1-readout-100.png` / `b1-readout-50.png` / `b1-readout-scroll.png`，并把读数与复位/读表时刻记入 `commands.txt`；录屏仅作过程佐证。
4. 判定：三个相位 `peak` 均 ≤16ms（`mean` ≤ `peak`，故同时覆盖 mean 判据），并如实记录 `掉帧` 计数与软件版本；不删减不利样本。DEC-09 起该读数由工装自动采集，不再要求操作人录屏。

### 6.4 B4 真实启动补测

1. 完全退出应用，记录系统后台负载与缓存状态。
2. 自动计时：`tools/measure_windows_startup.py` 以 ShellExecute + Win32 可见性 API 从进程创建计时到主窗口首次可见，重复 5 次；人工 Explorer 双击与录屏按 DEC-09 取消，手势差异登记为已接受限制 CO-07。
3. 自动保存逐次计时表与最不利样本；录屏按 DEC-09 取消，判定仍为 ≤2s。
4. `b4-proxy.json`（入口到首帧 UI）与上述自动窗口可见性计时共同构成 DEC-09 的 B4 判据。

自动补测命令：

```powershell
python tools/measure_windows_startup.py --exe target/release/verilite.exe --output target/reference-physical/b4-windows --samples 5 --limit-ms 2000
```

该命令使用 ShellExecute 与 Win32 可见性 API 记录 5 次窗口可见性，证据位于 `../../evidence/reference/7f9a0a3/b4-windows/`，最坏样本 308.090ms。它不含人工 Explorer 双击与录屏，`physical_acceptance_evidence_complete=false`；按 DEC-09 该差异不构成 B4 缺口，物理双击手势登记为 CO-07。字体修复后发布 EXE 已变更（SHA-256 `9e1cde06…`），该补测已按新二进制重测：2026-11-30 的 5 次耗时为 **388.947 / 258.524 / 262.680 / 259.514 / 268.908ms**，最坏 **388.947ms**，证据归档至 `../../evidence/reference/466c399/b4-windows/`；该差异按 DEC-09 不构成缺口。含 `F9` 帧计复位的 `cc273b7` 二进制（EXE SHA-256 `086d12a6…`）已再次重测：2026-12-01 的 5 次耗时为 **598.029 / 230.976 / 255.034 / 227.342 / 238.712ms**，最坏 **598.029ms**、均值 **310.019ms**，证据归档至 `../../evidence/reference/cc273b7/b4-windows/`；验收候选包已按 `cc273b7` 重生。2026-12-01 的 `cc273b7` 全量自动验收中，`b4-proxy` 入口代理为 **379.961ms**，`b4-windows` 独立 5 次最坏 **598.029ms**、均值 **310.019ms**，两项均在 ≤2s 阈值内。

### 6.5 B1—B5 记录与签收

| 项目 | 阈值 | 原始证据 | 实测值 | 结论 | 测试人 / 日期 |
|---|---:|---|---:|---|---|
| B1 真实呈现 | ≤16ms | 三相位 `F9` 复位 `peak` / `掉帧` 自动读数、`b1-proxy.json` | peak 4.994ms（相位 2.311 / 4.994 / 2.138），mean 1.409ms，掉帧 0 | 达标 | 自动工装 / 2026-12-01 |
| B2 仿真 10000 周期 | ≤1s | Criterion 原始估计 | 中位数 822.260ms | 达标 | 自动工装 / 2026-12-01 |
| B3 项目加载至可交互 | ≤1s | `b3-proxy.json`、Criterion 原始估计 | 核心解析 8.020ms，GUI 首帧累计 105.840ms | 达标 | 自动工装 / 2026-12-01 |
| B4 双击到主窗口可见 | ≤2s | `b4-proxy.json`；自动补测 `../../evidence/reference/cc273b7/b4-windows/` | 入口代理 379.961ms；5 次窗口可见性最坏 598.029ms | 达标 | 自动工装 / 2026-12-01 |
| B5 10000 周期后 RSS | ≤500MB | `b5.json` | 316,813,312 字节（302.13MiB） | 达标 | 自动工装 / 2026-12-01 |

> 表中数值全部来自 `evidence/reference/cc273b7/acceptance/` 的自动采集产物。DEC-09 起本节改为自动验收记录表，不再要求测试人手写签字；“自动工装 / 2026-12-01”表示判据来源与采集日期。

### 6.6 桌面导出抽验

1. 在桌面顶栏填写导出路径并点击「导出 Verilog」，确认当前 root / 子图目标正确；空路径、不可写路径与 emit 拒收均有诊断且不改工程与仿真状态。
2. 导出行为由 `verilog_export_panel`、bridge 单测与 `t4_05_*` 回归覆盖；DEC-09 起逐项人工填写与签字取消。
3. 未达标时登记缺陷，修复后回归；不得通过修改阈值规避。

### 6.7 物理验收执行卡（`cc273b7` 候选包单次会话，DEC-09 起停用）

> **2026-12-01 DEC-09：本卡整卡停用。** PO 确认人工测试不再需要，B1—B5 全部由 `tools/run_reference_acceptance.ps1` 自动判定并归档证据（结果见 §6.5）。本卡保留仅作历史口径记录，不得据此要求补测、补录屏或补签字。

**0. 准备（约 5 分钟）**

1. 解压 `Verilite-0.1.0-windows-x86_64-cc273b7-acceptance-candidate.zip` 到无中文的短路径（建议 `D:\verilite-acceptance\cc273b7\`），先核对包外 `.sha256`，再在包根执行 `sha256sum -c SHA256SUMS.txt`。
2. 建立证据目录 `evidence/reference/cc273b7/physical/`，本次会话所有原始文件只写入这里。
3. 显示缩放固定 100%，关闭无关后台程序，把分辨率、缩放、后台负载记录到 `environment.txt`。
4. 录屏使用 Xbox Game Bar（Win+Alt+R）或 OBS；帧率不参与 B1 判定，但须在 `environment.txt` 如实记录。文件名约定：`ac12.mp4`、`b4-run1.mp4`…`b4-run5.mp4`、`b1-100.mp4`、`b1-50.mp4`、`b1-scroll.mp4`。

**1. AC-12 中文与视觉（约 5 分钟）**

1. 启动包内 `target/release/verilite.exe`，截屏 `ac12-startup.png`。
2. 逐项检查顶栏「保存工程 / 打开工程 / 导入 Verilog / 导出 Verilog」、面板标题、诊断与波形区域：中文无方框、无截断；100% 与 150% 缩放各看一次（看完恢复 100%），录屏 `ac12.mp4`。
3. 结论与截图路径登记到 `08-archive-and-signoff.md` 的 AC 表。

**2. B4 人工双击（约 15 分钟）**

1. 完全退出应用并在任务管理器确认无残留进程；用资源管理器双击 `target/release/verilite.exe`，从双击释放起表到主窗口可见止表，同时录屏；重复 5 次。
2. 逐次写入 `b4-human.csv`（`sample,elapsed_ms,video`），最坏值与均值写入 `b4-human.json`，阈值 ≤2000ms。
3. 人工录屏与计时表是本项正式证据；`evidence/reference/cc273b7/b4-windows/` 的自动补测只作补充，不替代。

**3. B1 真实呈现（约 20 分钟）**

1. 将仓库 `verilite-tests/benches/data/b1.json` 复制进证据目录并记录 SHA-256；启动包内 EXE，在「project path」填入该路径，点「打开工程」。
2. 确认 1000 节点 / 2000 连线及 root / 子图导航正常；分段录屏：100% 缩放平移 5 秒、50% 缩放 5 秒、垂直滚动 5 秒，每段独立文件，不删不利样本；帧率不参与判定。
3. 每相位开始按 `F9` 复位帧计，执行该相位 5 秒操作后读取顶栏 `peak` / `掉帧` 并截屏 `b1-readout-*.png`；读数、复位与读表时刻、软件版本写入 `commands.txt`。
4. 判定：三个相位 `peak` 均 ≤16ms；60fps 录屏相邻帧差在本机不可判定（采样下限 16.67ms，180Hz 另有混叠），已退役，不再导出 `pts_time` 或帧表。

**4. B2 / B3 / B5（约 20 分钟）**

1. B2：在 GUI 对 b1 工程运行 10000 周期，秒表记录墙钟时间（≤1s），并附 `evidence/reference/5ac3f81/criterion/` 的原始估计作为补充。
2. B3：从点「打开工程」到界面可交互（平移有响应）计时（≤1s），保留 `b3-proxy.json` 作补充。
3. B5：任务管理器采样 10000 周期后 `verilite.exe` 常驻内存（≤500MB），截图 `b5-taskmgr.png`。
4. 以上与 B1、B4 一并填入 6.5 签收表，测试人与日期不得留空。

**5. 收口**

1. 证据目录生成 `SHA256SUMS.txt` 并打包；6.5 表签字；`08-archive-and-signoff.md` 与 `05-test-report.md` 回填实测值。
2. 任一阈值未达标或方法不合规时，结论只记「未通过 / 未验收」并登记缺陷，不得修改阈值或补填数据。

## 7. 缺陷与结论规则

- 存在未关闭的阻断缺陷时，验收结论为“不通过”。
- 非阻断遗留问题可进入“带遗留问题通过”，但必须由验收方书面接受。
- DEC-09 后 T4-05 / M4 的硬证据口径为：公共 CI 全绿并归档 + 参考机 B1—B5 自动验收达标 + 001 零改动。三者已满足，T4-05 / M4 已关闭；BG-04 发布归档已于 2026-12-01 按 PO 授权完成（v0.1.0），v0.1.0 即正式发布。
- 验收结论在 AC-01—AC-14 全部满足或明确登记不适用 / 风险接受后生效；AC-14 发布归档已按 PO 2026-12-01 授权完成。

## 8. 验收签收

> 按 DEC-09，B1—B5 与阶段 4 的人工签收已取消，下表不再用于性能验收签认；BG-04 发布归档已完成，结项确认以 PO 2026-12-01 授权、Tag `v0.1.0` 与归档记录为准，不要求手写签字。

| 角色 | 职责 | 签字 | 日期 |
|---|---|---|---|
| 项目负责人 | 确认范围、交付物与遗留问题 |  |  |
| 开发负责人 | 确认版本、源码与构建可复现 |  |  |
| 测试负责人 | 确认测试证据与性能结果 |  |  |
| 验收方 / 业主代表 | 作出最终验收结论 |  |  |
