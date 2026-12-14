# Verilite 测试报告

- 文档编号：VLT-CO-05
- 版本：v0.4（发布归档稿）
- 测试日期：2026-12-01
- 测试范围：Rust 全仓、Python 检查器、本机 Icarus、VCD / CSV、文档一致性、性能代理、B4 Windows 窗口可见性补测与 GUI 中文字体
- 报告结论：**本地自动门禁、Ubuntu CI 与 DEC-09 参考机自动验收全部通过；T4-05 / M4 已关闭，BG-04 发布归档已完成（v0.1.0）**

## 1. 测试对象

| 项目 | 内容 |
|---|---|
| 需求基线 | `docs/001_requirement.md` v0.5.13 |
| 设计基线 | `docs/002_design.md` v1.56 |
| 任务基线 | `docs/003_tasks.md` v1.46 |
| 已提交代码基线 | 公共仓库 `TangCan/Verilite` 的 `master`；代码基线 `f94b46d`（最新公共 CI Run `49189631562` / `f94b46d`）；发布 Tag `v0.1.0` |
| 工作树改动 | B4 Windows 窗口可见性采集器与 12 项回归已提交为 `2ace436`；内嵌中文字体修复已提交为 `466c399`，其 B4 新二进制补测证据随归档提交记录 SHA |
| 程序版本 | Cargo workspace 0.1.0，正式发布版本 v0.1.0（Tag `v0.1.0`） |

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

PO 已于 2026-11-30 批准当前开发机作为正式参考机（DEC-06），作为对 NFR-03 指定 CPU / 内存 / 分辨率的书面偏差接受；001 原文保持不变。2026-12-01 PO 进一步决定取消人工测试与签字，B1—B5 由该参考机上的自动化工装判定（DEC-09）。本报告已记录 B1—B5 全量自动验收结果与 B4 窗口可见性补测，不再要求人工录屏、人工双击或手写签收。

## 3. 测试执行结果

### 3.1 Rust 全仓

执行命令：

```text
CARGO_INCREMENTAL=0 cargo test -j 1 --workspace
```

结果：

```text
54 个测试二进制 / 46 个非空套件
799 passed / 0 failed / 0 ignored
exit code 0
```

字体字形回归新增 1 条，本机计数由 775 增至 **776**；`F9` 帧计复位回归再增 1 条，公共 CI 基线 `cc273b7` 已同为 **777**；D-09 多时钟排产新增 **5** 条回归，第十九轮公共 CI 为 **782**；同 tick 主时钟沿次序加固再增 **1** 条（**783**，第二十轮公共 CI 复跑通过）；运行时重启高电平时钟的相位修正再增 **1** 条（第二十二轮公共 CI 复跑通过）；复位释放与主时钟沿的同 tick 次序加固再增 **2** 条，运行时 Reset 极性切换修复再增 **3** 条（高有效→低有效、低有效→高有效与复位序列），仅切 Reset 极性守护再增 **1** 条（无时钟图复位序列写 `reset_value`），调度键取值表回归再增 **1** 条（第二十六轮公共 CI 复跑通过 792 条），复位序列初值写入次序回归再增 **1** 条（第二十七轮公共 CI 复跑通过 793 条），`step_delta` 多 delta 收敛回归再增 **1** 条，复位网络默认高有效守护回归再增 **1** 条，第二十九轮公共 CI 复跑通过 **795** 条；初始化「求值未交付」诊断次序回归再增 **1** 条，本机当前为 **796**（第三十轮公共 CI 复跑通过 796 条）；重复驱动信号次序回归再增 **1** 条，本机当前为 **797**（第三十一轮公共 CI 复跑通过 797 条）；`rebuild` 未交付诊断重报回归再增 **1** 条，本机当前为 **798**（第三十二轮公共 CI 复跑通过 798 条）。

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
195/195 PASS
golden 15 / waveform 58 / doc 20 / compliance 11 / ci-evidence 18 / reference 11 / reference-evidence 12 / release-evidence 13 / windows-startup 12 / doc-evidence 25
```

新增 1 项 DEC-09 判据回归，核对自动验收 `summary.json` 输出 `human_signoff_required=false` 与 `acceptance_basis`，且 `physical_window_measured` / `human_signoff_complete` 保持 `false`；Python 回归 **144 → 145**，其中参考机 **10 → 11**。

新增 `tools/check_doc_evidence.py` 与 **8** 条回归，核对文档中声明的「最新 Run / 提交 / SHA-256 项数」与 `evidence/ci/` 归档一致，防止 closeout 材料与状态行再次落后于归档；Python 回归 **145 → 153**，其中文档证据 **0 → 8**。
新增 4 条文档—归档一致性回归，把发布状态与进展快照份数并入同一门禁：`evidence/release/` 已归档时，文档不得再声称缺少发布 Tag 或正式程序包；引用 `blog/` 的「共 N 份」必须等于 `docs/blog/*-summary.md` 的实际份数。Python 回归 **153 → 157**，其中文档证据 **8 → 12**。
新增 3 条文档基线版本回归：任何文档引用 `001_requirement.md` / `002_design.md` / `003_tasks.md` 的版本号必须等于该文档头部的实际版本，防止结项材料再次落后于设计与任务基线；Python 回归 **157 → 160**，其中文档证据 **12 → 15**。
新增 4 条 Rust 全仓计数回归：结项材料声明的测试二进制 / 非空套件 / passed / failed / ignored 必须等于最新归档运行 Windows `test` 日志的实测汇总（54 / 46 / 799 / 0 / 0），防止当前态门禁表再次落后于归档；Python 回归 **160 → 164**，其中文档证据 **15 → 19**。
新增 3 条验证日期回归：结项材料声明当前轮次已验证结果的日期不得早于 CI 归档日期（manifest `archived_date`），防止门禁表被后续轮次更新后仍停在旧验证日期；Python 回归 **164 → 167**，其中文档证据 **19 → 22**。
新增 3 条相对路径引用回归：结项材料中以反引号引用的文档相对路径必须真实存在（支持通配），防止证据链接随目录调整后失效；Python 回归 **167 → 170**，其中文档证据 **22 → 25**。
新增 12 条参考机证据完整性回归：新增 `tools/check_reference_evidence.py`，核对 `evidence/reference/` 下每份 SHA-256 清单覆盖的 140 个文件摘要一致、清单外无多余文件、路径安全且清单使用 LF 行尾，防止已归档的 B1—B5 验收读数被静默改写；Python 回归 **170 → 182**，其中参考机证据 **0 → 12**。
新增 13 条发布清单回归：新增 `tools/check_release_evidence.py`，核对 `evidence/release/` 下每份清单的记录格式、顶层 `.zip` 包名与签收页声明一致、清单外不存放其他文件；程序包本身不随仓库分发，其摘要只能由外部复核。Python 回归 **182 → 195**，其中发布证据 **0 → 13**。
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
K7 = 514（001 101 / 002 299 / 003 114），悬空 / 错指 0
001 零改动
git diff --check PASS
```

### 3.5 Ubuntu CI

| 运行 | 提交 | 结果 |
|---|---|---|
| `49189631562` | `f94b46d` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-14 归档的第五十场归档入库推送轮（代码基线 `f94b46d`），Windows 799 / 0 / 0，Ubuntu `golden` Python 205/205，`doc-check` 23/23 + A5b |
| `48748207414` | `b9cbdba` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-11 归档的工作流结构校验入库轮（代码基线 `b9cbdba`），Windows 799 / 0 / 0，Ubuntu `golden` Python 205/205，`doc-check` 23/23 + A5b |
| `48722077681` | `e40e5b7` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-11 归档的行尾属性与结项清单入库轮（代码基线 `e40e5b7`），Windows 799 / 0 / 0，Ubuntu `golden` Python 198/198，`doc-check` 23/23 + A5b |
| `48222398876` | `8953ec0` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-09 归档的依赖升级轮（`Cargo.lock` 升至 `serde` 1.0.230 / `serde_json` 1.0.157，代码基线 `8953ec0`），Windows 799 / 0 / 0，Ubuntu `golden` Python 195/195，`doc-check` 23/23 + A5b |
| `47083356432` | `f581950` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `f581950`），Windows 799 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47078573191` | `fde0dda` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `fde0dda`），Windows 798 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47077110007` | `278385d` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第三十二轮归档的绿色基线（覆盖 `rebuild` 换网表后的未交付诊断重报与回归；代码基线 `278385d`），Windows 798 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47068431000` | `9f1010d` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `9f1010d`），Windows 797 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47067606553` | `18b365f` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第三十一轮归档的绿色基线（覆盖初始化结构自检的重复驱动信号次序加固与回归；代码基线 `18b365f`），Windows 797 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47065489444` | `cf46c70` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `cf46c70`），Windows 796 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47064267805` | `ff5bbd1` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第三十轮归档的绿色基线（覆盖初始化「求值未交付」诊断次序加固与守护回归；代码基线 `ff5bbd1`），Windows 796 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47062872518` | `a9fae61` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `a9fae61`），Windows 795 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47061407188` | `05109f6` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第二十九轮归档的绿色基线（覆盖复位网络默认高有效边界与守护回归；代码基线 `05109f6`），Windows 795 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47059582283` | `19286ec` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `19286ec`），Windows 794 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47058868719` | `0637e86` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第二十八轮归档的最新绿色基线（覆盖 `step_delta` 收敛语义修正与多 delta 回归；代码基线 `0637e86`），Windows 794 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47055947892` | `1fe6924` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `1fe6924`），Windows 793 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47054987995` | `0777325` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第二十七轮归档的绿色基线（覆盖复位序列 DFF 初值写入次序加固；代码基线 `0777325`），Windows 793 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47050078612` | `69285e7` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `69285e7`），Windows 792 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47048697134` | `fab474e` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第二十六轮归档的绿色基线（覆盖调度键 rank 表补齐与取值表回归；代码基线 `fab474e`），Windows 792 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47046948565` | `d2dd311` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `d2dd311`），Windows 791 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47044098117` | `95d5480` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第二十五轮归档的绿色基线（覆盖仅切 Reset 极性守护与复位序列补强；代码基线 `95d5480`），Windows 791 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47040263453` | `583e258` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `583e258`），Windows 790 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47039512272` | `3a65609` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第二十四轮归档的绿色基线（覆盖运行时 Reset 极性切换修复；代码基线 `3a65609`），Windows 790 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47037293863` | `4dba823` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `4dba823`），Windows 787 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47036619340` | `e597323` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第二十三轮归档的绿色基线（覆盖复位释放与主时钟沿同 tick 次序加固；代码基线 `e597323`），Windows 787 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47033269855` | `7cda496` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `7cda496`），Windows 785 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47032349909` | `7efddc8` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第二十二轮归档的最新绿色基线（覆盖多 primary 时钟计划防御与 v1.19 文档；代码基线 `7efddc8`），Windows 785 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47030975340` | `1131c1b` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `1131c1b`），Windows 784 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47025127206` | `3b1076b` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第二十一轮归档的绿色基线（覆盖运行时重启高电平时钟修复与第二十轮证据归档；代码基线 `3b1076b`），Windows 784 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47023096651` | `dae935e` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第二十轮归档的绿色基线（覆盖 002 v1.26 / 003 v1.16 文档轮与同 tick 沿次序加固；代码基线 `dae935e`），Windows 783 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `47020784175` | `c8ac02e` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `c8ac02e`），Windows 782 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `46801320860` | `a74ac7b` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；2026-12-04 补归档的成功运行（`master` 五作业全绿，此前未纳入归档；代码基线 `a74ac7b`），Windows 777 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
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
| `46560336526` | `cc273b7` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第十三轮归档的绿色基线，Windows 777 / 0 / 0，Ubuntu `golden` Python 144/144 |
| `47019169181` | `9e837dd` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第十九轮归档的最新绿色基线（覆盖 002 v1.25 / 003 v1.15 文档轮与 D-09 多时钟实现；代码基线 `9e837dd`），Windows 782 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `46798762513` | `73ed8a4` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第十八轮归档的绿色基线（覆盖 002 v1.23 / 003 v1.13 文档轮；代码基线 `cc273b7`），Windows 777 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `46795665466` | `5a27f5f` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第十七轮归档的绿色基线（覆盖 002 v1.22 / 003 v1.12 文档轮，`v0.1.0` 发布后的 CI；代码基线 `cc273b7`），Windows 777 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `46589210237` | `067537b` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第十六轮归档的绿色基线（覆盖 002 v1.20 / 003 v1.10 文档轮，代码基线 `cc273b7`），Windows 777 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `46573743762` | `7ff2742` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第十五轮归档的绿色基线（DEC-09 提交轮，代码基线 `cc273b7`），Windows 777 / 0 / 0，Ubuntu `golden` Python 145/145，`doc-check` 23/23 + A5b |
| `46564275274` | `6962f4c` | `test` / `golden` / `fuzz` / `doc-check` / `licenses` 全部通过；第十四轮归档的绿色基线，Windows 777 / 0 / 0，Ubuntu `golden` Python 144/144，`doc-check` 23/23 + A5b |
| `46369109365` | `e49fd30` | `golden` 失败：浅克隆无法读取合规源提交，Ubuntu `pwsh` 误执行 Windows `.cmd` 探针；其余四作业通过 |

**补归档说明（2026-12-04）**：`evidence/ci/` 此前只覆盖 32 场运行；本轮补齐 `master` 上另外 15 场成功的五作业运行（`46801320860` / `a74ac7b` 至 `47083356432` / `f581950`），manifest `run_count` 32 → 47、SHA-256 清单 97 → 142 项，`tools/check_ci_evidence.py` 与 `sha256sum -c` 均通过。GitHub 当前返回的 `logs.zip` 为精简形式（五个作业级日志 + 各作业 `system.txt`，不再含逐步骤文件），本轮按返回原样归档，未改写任何日志内容。

**第四十八轮归档说明（2026-12-09）**：推送 `8953ec0`（依赖升级与合规证据重生成）触发公共 CI Run `48222398876` 五作业全绿，按同一格式归档为 `evidence/ci/48222398876-8953ec0/`；manifest `run_count` 47 → 48、SHA-256 清单 142 → 145 项，`tools/check_ci_evidence.py` 与 `sha256sum -c` 均通过。

**第四十九轮归档说明（2026-12-11）**：推送 `e40e5b7`（行尾属性钉入 `.gitattributes`、结项清单入库）触发公共 CI Run `48722077681` 五作业全绿，按同一格式归档为 `evidence/ci/48722077681-e40e5b7/`；manifest `run_count` 48 → 49、SHA-256 清单 145 → 148 项，`tools/check_ci_evidence.py` 与 `sha256sum -c` 均通过。

**第五十轮归档说明（2026-12-11）**：推送 `b9cbdba`（把结构性校验扩展到 `.github/workflows/` 下全部工作流）触发公共 CI Run `48748207414` 五作业全绿，按同一格式归档为 `evidence/ci/48748207414-b9cbdba/`；manifest `run_count` 49 → 50、SHA-256 清单 148 → 151 项，`tools/check_ci_evidence.py` 与 `sha256sum -c` 均通过。

**第五十一轮归档说明（2026-12-14）**：推送 `f94b46d`（第五十场归档与当前态声明入库）触发公共 CI Run `49189631562` 五作业全绿，按同一格式归档为 `evidence/ci/49189631562-f94b46d/`；manifest `run_count` 50 → 51、SHA-256 清单 151 → 154 项、`archived_date` 2026-12-11 → 2026-12-14，`tools/check_ci_evidence.py` 与 `sha256sum -c` 均通过。

前十条 Windows 日志汇总均为 **54 个测试套件 / 775 passed / 0 failed / 0 ignored**，第十一轮与第十二轮均为 **776 passed**，第十三轮至第十八轮均为 **777 passed**，第十九轮为 **782 passed**，第二十轮为 **783 passed**，第二十一轮为 **784 passed**，第二十二轮为 **785 passed**，第二十三轮为 **787 passed**，第二十四轮为 **790 passed**，第二十五轮为 **791 passed**，第二十六轮为 **792 passed**，第二十七轮为 **793 passed**，第二十八轮为 **794 passed**，第二十九轮为 **795 passed**，第三十轮为 **796 passed**，第三十一轮为 **797 passed**，第三十二轮为 **798 passed**，本轮补归档的 15 场依次为 **777 / 782 / 784 / 785 / 787 / 790 / 791 / 792 / 793 / 794 / 795 / 796 / 797 / 798 / 799 passed**，第四十八轮至第五十一轮为 **799 passed**；Ubuntu `golden` 完成 Python 检查器自测（第十一轮 143/143，第十二轮至第十四轮 144/144，第十五轮至第四十七轮 145/145，第四十八轮 195/195，第四十九轮 198/198，第五十轮 205/205，第五十一轮 205/205）、Icarus 安装、七例文本 golden、VCD 三源对照与 T4-05 golden / behavior / counter 回归。五十一场成功运行的原始 `run.json` / `logs.zip`、统一 `summary.json`、manifest 与 154 项 SHA-256 已归档至 `../../evidence/ci/`，不再依赖会被源码包排除的 `target/ci-evidence/`。该证据关闭 BG-01；B1—B5 判据按 DEC-09 由参考机自动采集结果承担（见 3.6 节末）。

#### 3.5.1 本机开源合规检查

2026-11-30 使用与 CI 相同的 cargo-deny **0.22.2**，按 `--all-features` 执行 licenses / bans / sources / advisories 四项检查，全部通过。先以 `HEAD` 的 `deny.toml` 复现 `CC0-1.0` / `MPL-2.0` 两条未使用许可白名单告警；移除后复查，`license-not-encountered` 告警 **2 → 0**，既有重复版本警告仍按 `multiple-versions = "warn"` 保留。

检查报告、**321** 个包的第三方许可 TSV、元数据与 SHA-256 清单位于 `../../evidence/compliance/`，元数据绑定源提交 `22ec1d6` 和全部输入文件哈希，可随 Git 交付。仓库已补 `LICENSE-MIT` 与 `LICENSE-APACHE`，但该合规报告生成时仍记录“许可证原文缺失”，当前以仓库许可证文件补足；PO 已于 2026-11-30 书面确认选项 A 的权利归属与双许可证授权（DEC-07），AC-13 已完成，BG-05 已关闭。

新增 `../../tools/check_compliance.py` 自动核对当前输入、声明源提交中的对应文件、报告 / TSV 哈希、321 包 / 15 许可列结构及 SHA-256 清单覆盖。源输入按 manifest 声明的 CRLF→LF 规则归一化；校验清单仍必须为 LF，路径不得越出 `evidence/compliance/`。11 项聚焦回归全部通过，CI `licenses` 作业在 cargo-deny 后执行该校验。

2026-12-09 推送 `d700761` 触发的公共 CI 运行 `48217853549` 在 `licenses` 作业的 advisories 检查上转红（`serde_json` 1.0.154 命中 RUSTSEC-2026-0649 / 0650 / 0659，`serde` 系列 1.0.229 被 yank）；按 DEC-12 将锁文件升至 `serde` 1.0.230 / `serde_json` 1.0.157，并在本机以同一 cargo-deny **0.22.2**（Windows x86_64 预编译包，SHA-256 `da696b36…`）重跑四项检查，全部通过，`../../evidence/compliance/` 随之按新源提交重生成（包数仍为 321、许可列仍为 15）。

#### 3.5.2 CI 证据归档校验

`python tools/check_ci_evidence.py` 对本机十八轮归档执行通过：manifest 已保留十八轮（校验下限 8 轮），Run ID 与目录、原始元数据的完成 / 成功状态与提交 SHA、统一摘要五作业成功结论逐轮一致；每个 `logs.zip` 通过 CRC 检查，含且仅含 `test` / `golden` / `fuzz` / `doc-check` / `licenses` 五份汇总日志，无重复或穿越成员；全部归档日志成员不得含 GitHub Actions `##[error]` / `::error` 失败标记，五份汇总日志均须非空。根清单覆盖 manifest 加 54 个运行文件，共 **55** 项 SHA-256 全部匹配，证据目录无清单外文件。其中前八轮（`46135524390` 至 `46139477300`）的 `run.json` 与 `logs.zip` 已另与本机 `target/ci-evidence/` 暂存副本逐字节核对一致（`46371212059` 仅 `run.json` 可核）；第九轮起的证据直接取自 GitHub Actions API，本机无对应暂存副本，一致性由 `SHA256SUMS.txt` 与 `tools/check_ci_evidence.py` 保证。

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

结论：五项自动代理均在阈值内。新增 B3 GUI 首帧代理的解析 **12.489ms**、GUI 构造 **1.334ms**、首帧 **73.728ms**、首帧累计 **87.551ms**、第二帧累计 **124.137ms**，只验证测量链有效；正式判定见本节末 DEC-09 自动验收记录。

2026-11-28 使用 `tools/run_reference_acceptance.ps1` 在当前开发机完成非参考机演练。标准 `sha256sum -c` 先复现 PowerShell 5 的 CRLF 清单使 65 个文件全部误报；采集器改为显式 ASCII + LF 写入后，采集器修复提交 `e4f13ef` 的复跑读数为 B1 mean / peak **1.241 / 5.633ms**、B2 中位数 **751.309ms**、B3 核心 **6.027ms** / GUI 首帧 **72.310ms**、B4 入口代理 **180.913ms**、B5 RSS **304.07MiB**，均在对应代理阈值内，65 项 SHA-256 全部校验通过。该环境为 Ryzen 7 9700X / 31.1GiB / 2560×1440，证据包明确标记 `reference_machine=false`、`physical_window_measured=false`、`human_signoff_complete=false`，只证明采集链有效。

2026-11-30 在 PO 批准的当前参考机（DEC-06）与干净 `5ac3f81` 工作树执行正式代理采集，`dirty_worktree=false`、`matches_nfr_03=false`、`po_approved_reference_deviation=true`、`is_reference_machine=true`。结果为 B1 mean / peak **1.253 / 3.652ms**、B2 中位数 **735.757ms**、B3 核心中位数 **6.209ms** / GUI 首帧累计 **78.630ms**、B4 入口到首帧 UI **394.492ms**、B5 RSS **302.200MiB**，五项代理均在阈值内。原始 JSON、Criterion 数据、日志、环境与 65 项 SHA-256 已归档至 `../../evidence/reference/5ac3f81/`；`physical_window_measured=false`、`human_signoff_complete=false`，该轮关闭参考机代理采集缺口；B1 / B4 物理测量与人工签收按 DEC-09 取消，最终判定见本节末自动验收记录。

2026-11-30 使用 `tools/measure_windows_startup.py` 对绑定 `7f9a0a3` 代码基线的 release EXE 执行 B4 自动窗口可见性补测。ShellExecute 到 Win32 可见主窗口的 5 次耗时为 **308.090 / 255.592 / 277.563 / 246.809 / 269.295ms**，最坏 **308.090ms**，全部低于 2000ms；JSON、CSV 与 SHA-256 清单归档至 `../../evidence/reference/7f9a0a3/b4-windows/`。该证据不含人工 Explorer 双击、录屏或人工签收，且不证明首帧已绘制或人工可交互，`physical_acceptance_evidence_complete=false`、`recording_included=false`、`human_signoff_complete=false`，按 DEC-09，B4 判据为该自动计时与入口代理，人工双击登记为 CO-07。

2026-11-30 中文字体修复（`466c399`）后，对新的 release EXE（SHA-256 `9e1cde06…`）以同一命令重测 B4 自动窗口可见性：5 次耗时为 **388.947 / 258.524 / 262.680 / 259.514 / 268.908ms**，最坏 **388.947ms**，全部低于 2000ms；JSON 记录 `code_commit=466c399…`、`tracked_worktree_clean=true`，证据归档至 `../../evidence/reference/466c399/b4-windows/`。该证据同样不含人工双击、录屏或签收，B4 判据按 DEC-09 由该自动计时承担。

2026-12-01 对含 `F9` 帧计复位的 release EXE（SHA-256 `086d12a6…`，22,965,760 字节）以同一命令第三次重测 B4 自动窗口可见性：5 次耗时为 **598.029 / 230.976 / 255.034 / 227.342 / 238.712ms**，最坏 **598.029ms**、均值 **310.019ms**，全部低于 2000ms；JSON 记录 `code_commit=cc273b7…`、`tracked_worktree_clean=true`、`binary_sha256=086d12a6…`，证据归档至 `../../evidence/reference/cc273b7/b4-windows/`。该证据同样不含人工双击、录屏或签收，B4 判据按 DEC-09 由该自动计时承担。

2026-12-01 按 DEC-09 在 DEC-06 参考机、代码基线 `cc273b7`（文档提交 `6962f4c`）执行 B1—B5 全量自动验收，五项全部在阈值内：B1 mean / peak **1.409 / 4.994ms**（三相位峰值 2.311 / 4.994 / 2.138ms，`dropped_over_10ms=0`）、B2 中位数 **822.260ms**、B3 核心解析 **8.020ms** / GUI 首帧累计 **105.840ms**、B4 入口代理 **379.961ms**、B5 RSS **316,813,312 字节（302.13MiB）**。`summary.json` 记录 `reference_machine=true`、`dirty_worktree=true`、`physical_window_measured=false`、`human_signoff_complete=false`、`human_signoff_required=false`；`environment.json` 记录 `is_reference_machine=true`、`po_approved_reference_deviation=true`、`matches_nfr_03=false`，采集时未提交改动仅为结项材料与工装脚本；首次采集与 criterion 构建并发，B1 峰值 **20.131ms** 判 `proxy_within_budget=false`，静默复跑 `runtime_bench b1` 三次得 4.896 / 10.160 / 5.382ms 证明为负载污染而非回归，遂以 `-SkipBuild` 整套重采；判定采用干净一轮，但首轮失败 JSON 与三次复跑 JSON 一并归档于 `diagnostics/`，不删不利样本。70 个文件与 69 项 SHA-256 归档至 `../../evidence/reference/cc273b7/acceptance/`，`sha256sum -c` 全部通过。与 `5ac3f81` 基线（B1 peak 3.652ms）相比，本基线 50% 相位峰值升至 4.994ms，归因于内嵌 Noto Sans SC 的字形装配开销，仍在 16ms 预算内。B1 的 GPU 真实呈现帧时延与 B4 的物理 Explorer 双击手势无法自动测量，按 DEC-09 登记为已接受限制 CO-06 / CO-07，T4-05 / M4 由此关闭。该轮 `b1-proxy.json` 与 `b4-proxy.json` 的 `acceptance` 字段仍沿用 DEC-09 前的「requires physical-window human sign-off」Rust 侧文案，判定口径以 `summary.json` 的 `acceptance_basis` 为准；`b4-proxy.json` 的 `window_presented_measured=false` 亦如实保留。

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
- D-12、TX-04 OQ ③（D-09 已在 v1.24 实现、v1.26 完成同 tick 次序加固并关闭）；
- 001 侧伴随缺口 1—5；
- BG-04 发布归档已于 2026-12-01 关闭（v0.1.0 Tag、程序 / 源码包与 SHA-256 清单归档）；B1—B5 验收按 DEC-09 由参考机自动判据关闭，人工签收取消。

详细状态见 `06-defects-and-risks.md`。本报告不虚构已修复 Bug 总数，因为仓库未建立统一缺陷编号和完整历史台账。

## 6. 风险与限制

1. Ubuntu CI 已确认当前提交的跨平台自动回归；B1—B5 与 B4 窗口可见性由 DEC-09 参考机自动工装判定达标，人工签收按 PO 决定取消。
2. 当前开发机强于参考机型且分辨率不同，性能数据不能直接代表参考环境。
3. 无头 GUI 未覆盖真实 DPI、GPU 呈现和鼠标手感；中文字体已内嵌并新增字形回归，物理抓图确认中文标签正常。DEC-09 起该类人工签收取消，无法自动测量的 GPU 呈现帧时延与物理双击手势登记为 CO-06 / CO-07。
4. 本机 Icarus 版本为 14.0，CI 版本以 workflow 实际安装结果为准。
5. 正式证据必须绑定最终归档提交 SHA；本机 799 条已在 Run `47083356432` / `f581950` 的 Windows CI 日志中复现；本机 798 条已在第三十二轮 Run `47077110007` / `278385d` 的 Windows CI 日志中复现；本机 797 条已在第三十一轮 Run `47067606553` / `18b365f` 的 Windows CI 日志中复现；本机 796 条已在第三十轮 Run `47064267805` / `ff5bbd1` 的 Windows CI 日志中复现；本机 795 条已在第二十九轮 Run `47061407188` / `05109f6` 的 Windows CI 日志中复现；本机 794 条已在第二十八轮 Run `47058868719` / `0637e86` 的 Windows CI 日志中复现；本机 793 条已在第二十七轮 Run `47054987995` / `0777325` 的 Windows CI 日志中复现；本机 792 条已在第二十六轮 Run `47048697134` / `fab474e` 的 Windows CI 日志中复现；本机 791 条已在第二十五轮 Run `47044098117` / `95d5480` 的 Windows CI 日志中复现（代码基线 `95d5480`；第二十四轮 790 条在 Run `47039512272` / `3a65609`、第二十三轮归档为 787 条、第二十二轮归档为 785 条、第二十一轮 784 条、第二十轮 783 条）；此前 777 条已在 Run `46798762513` / `73ed8a4`、`46795665466` / `5a27f5f`、`46589210237` / `067537b`、`46573743762` / `7ff2742`、`46564275274` / `6962f4c` 与 `46560336526` / `cc273b7` 的 Windows CI 日志中复现（代码基线 `cc273b7`），归档时同时记录最终文档提交。

## 7. 测试结论

本地自动门禁、Ubuntu CI 与参考机 B1—B5 自动验收全部通过，未发现阻断性自动回归失败。按 DEC-09，B1 真实呈现与 B4 人工双击改由同一工装自动读数判定，人工签收取消，因此：

- 可以确认约定功能范围已完成，并通过本地与公共 CI 自动验证；
- T4-05 / M4 已按 DEC-09 的参考机自动判据验收关闭（B1—B5 五项达标，证据 `../../evidence/reference/cc273b7/acceptance/`）；
- BG-04 发布归档已完成（版本号、Tag、程序包、源码包与 SHA-256 清单，2026-12-01），项目具备正式结项条件。

## 8. 审核

> 按 DEC-09，人工签字已取消：下表意见栏记录自动化证据的复核结论，签字栏不再要求手写；发布归档已完成（v0.1.0），结项确认以 PO 2026-12-01 授权为准。

| 角色 | 意见 | 签字 | 日期 |
|---|---|---|---|
| 测试执行人 | 本机结果如实记录 | 自动工装（不手写签字） | 2026-12-01 |
| 测试负责人 | 本机自动门禁、Ubuntu CI 与参考机自动验收证据已复核，判定按 DEC-09 生效 | 自动工装（不手写签字） | 2026-12-01 |
| 开发负责人 | 已复核：版本、源码与构建按 Tag `v0.1.0` 固定 | —（DEC-09 免签） | 2026-12-01 |
| 验收方代表 | 结项确认：PO 2026-12-01 授权 BG-04，以自动证据为准 | —（DEC-09 免签） | 2026-12-01 |
