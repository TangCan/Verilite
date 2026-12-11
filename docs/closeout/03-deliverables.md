# Verilite 交付物清单

- 文档编号：VLT-CO-03
- 版本：v0.4（发布归档稿）
- 编制日期：2026-11-28
- 交付状态：**全部交付物已具备（v0.1.0 发布归档完成）**

## 1. 交付物台账

| 编号 | 交付物 | 位置 / 形态 | 状态 | 备注 |
|---|---|---|---|---|
| D-01 | 需求规格说明书 | `../001_requirement.md` v0.5.13 | 已具备 | 冻结基线，零改动 |
| D-02 | 设计说明书 | `../002_design.md` v1.54 | 已具备 | 含架构、详细设计、测试与性能设计 |
| D-03 | 项目任务与里程碑计划 | `../003_tasks.md` v1.44 | 已具备 | T4-05 / M4 已关闭（DEC-09） |
| D-04 | 变更与决策记录 | `../CHANGELOG.md` | 已具备 | 发布说明另见 `../../RELEASE-NOTES.md` |
| D-05 | 项目进展快照 | `../blog/` | 已具备 | 2026-11-16 至 2026-12-10，共 18 份 |
| D-06 | 源代码 | Git 工作树 / 六个 Rust crate | 已具备 | 公共仓库 `TangCan/Verilite`；代码基线 `e40e5b7`（最新公共 CI Run `48722077681` / `e40e5b7`），证据归档提交另记录 |
| D-07 | 构建与依赖描述 | `../../Cargo.toml`、`../../Cargo.lock`、各 crate `Cargo.toml` | 已具备 | workspace 版本 0.1.0，发布版本 v0.1.0 |
| D-08 | CI 配置 | `../../.github/workflows/ci.yml` 等 | 已具备 | cargo-deny action 参数已修正；`golden` 已补完整历史，Windows `.cmd` 回归按平台门禁；最新 Run `48722077681` / `e40e5b7` 五作业全绿 |
| D-09 | 自动化测试与夹具 | `verilite-tests/`、`verilite-app/tests/`、`tools/` | 已具备 | 含参考机型采集脚本 `tools/run_reference_acceptance.ps1`（已按 DEC-09 输出自动验收判据字段）与 B4 窗口可见性采集器 `tools/measure_windows_startup.py`；本机结果见测试报告 |
| D-10 | 结项材料包 | `docs/closeout/` | 已具备 | 发布归档稿（v0.4） |
| D-11 | 构建部署与用户手册 | `07-build-deploy-user-guide.md` | 初稿 | 人工复核按 DEC-09 取消，限制登记为 CO-06 / CO-07 |
| D-12 | 测试报告 | `05-test-report.md` | 已具备 | Ubuntu CI 四十九场已记录；参考机 B1—B5 自动验收已补 |
| D-13 | 缺陷与风险清单 | `06-defects-and-risks.md` | 已具备 | 遗留项已按 DEC-08 / DEC-09 接受或关闭 |
| D-14 | Ubuntu CI 证据 | `../../evidence/ci/`：运行元数据、日志包、摘要与校验清单 | 已具备 | 四十九场五作业全绿；最新 Run `48722077681` / `e40e5b7`，原始 `run.json` / `logs.zip` 与统一 `summary.json` 已固化，`manifest.json` 绑定 Run / 提交 / 文件哈希，148 项 SHA-256、五作业结论与日志正文失败命令由 `tools/check_ci_evidence.py` 校验 |
| D-15 | B1—B5 参考机型报告 | 原始 JSON、Criterion、环境记录、SHA-256 清单 | 已具备 | DEC-06 参考机按 `cc273b7` 基线的 B1—B5 全量自动验收五项全部达标（B1 mean / peak 1.409 / 4.994ms、B2 822.260ms、B3 105.840ms、B4 379.961ms、B5 302.13MiB，掉帧 0），70 个文件与 69 项 SHA-256 位于 `../../evidence/reference/cc273b7/acceptance/`；人工签收按 DEC-09 取消，GPU 呈现帧时延与物理双击手势登记为 CO-06 / CO-07 |
| D-16 | 发布程序包 | Windows 安装包或压缩包 | 已具备 | 已生成绑定 `cc273b7` 的 v0.1.0 Windows 内部验收候选包（139 个成员：根 5 + docs 13 + evidence 120 + release EXE，外部 SHA-256 与包内清单一致，含内嵌字体 EXE 与 `F9` 帧计复位）；`7c0a306` 包内未被 Git 跟踪的 `docs/build-deploy-user-guide.md` 副本不再收录，构建部署文档以 `docs/closeout/07-build-deploy-user-guide.md` 为准；`5ac3f81`、`7c0a306` 旧包仅作历史参考，其中 `7c0a306` 不含 `F9`、不得用于新 B1 读数法；正式发布包 `Verilite-0.1.0-windows-x86_64.zip` 已按 Tag `v0.1.0` 生成，候选包仅作历史参考 |
| D-17 | 源码归档包 | Git bundle 或源码压缩包 | 已具备 | `Verilite-0.1.0-src.zip`（`git archive` 自 Tag `v0.1.0`，排除 `target/` 与本机文件） |
| D-18 | 开源合规报告 | cargo-deny 报告、许可证原文 | 已具备 | `../../evidence/compliance/` 已归档报告与 321 包清单；`tools/check_compliance.py` 自动校验源输入与证据一致性；`LICENSE-MIT` / `LICENSE-APACHE` 已归档。PO 已于 2026-11-30 确认选项 A：权利主体为 Verilite contributors，已取得全部必要授权，同意按 `MIT OR Apache-2.0` 分发；BG-05 已关闭。另内嵌 SIL OFL-1.1 的 Noto Sans SC 字体，许可证原文随仓库归档在 `../../verilite-app/assets/fonts/OFL.txt` |
| D-19 | 验收报告 / 确认单 | `08-archive-and-signoff.md` | 已具备（DEC-09 口径） | 发布归档记录已完成；以 PO 2026-12-01 授权与自动证据为凭，不要求手写签字 |
| D-20 | 介质校验记录 | SHA-256 清单 | 已具备 | `../../evidence/release/v0.1.0/SHA256SUMS.txt` 与包内 `SHA256SUMS.txt` |
| D-21 | 仓库入口说明 | `../../README.md` | 已具备 | 概述状态、构建、测试与文档入口 |

## 2. 不适用交付物说明

| 项目 | 建议结论 | 理由 |
|---|---|---|
| 数据库设计 DBDD | 不适用 | 本地桌面应用，无数据库 |
| 外部 API 文档 | 不适用 / 内部 API 见设计文档 | 无前后端或第三方服务接口 |
| 数据迁移报告 | 不适用 | 无存量生产数据；Project JSON 版本迁移由测试覆盖 |
| 生产上线验证 | 不适用 | 当前无生产部署环境 |
| 等保、涉密、软著 | 默认不适用 / 可选 | 无对应项目属性，登记为不适用 |
| 培训记录、售后维保 | 不适用（未约定） | 内部自研可由用户手册替代；已按 BG-04 授权登记 |

## 3. 明确排除项

以下文件不属于交付物，不应打入源码包或发布包：

- 根目录零字节文件 `python`。
- `docs/软件项目结项全套文档清单.md`（外部参考清单，非项目交付内容）。
- `target/` 构建目录。
- 本机临时文件、探针输出和未归档日志。

## 4. 交付确认

| 角色 | 确认内容 | 签字 | 日期 |
|---|---|---|---|
| 交付方 | 交付物完整、版本与校验和一致 |  |  |
| 接收方 | 已接收并核对交付物 |  |  |
| 测试负责人 | 测试证据完整、结论准确 |  |  |
| 项目负责人 | 遗留问题已接受或关闭 |  |  |
