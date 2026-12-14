# Verilite

仓库地址：<https://github.com/TangCan/Verilite>

Verilite 是一个本地桌面应用项目，用于 Verilog 子集的可视化编辑、四态仿真和波形观察；结构化 Verilog 导出由 `verilite-emit` 库提供，桌面顶栏可将当前图导出为 Verilog。

## 当前状态

- 需求基线：`docs/001_requirement.md` v0.5.13（冻结）
- 设计基线：`docs/002_design.md` v1.56
- 任务基线：`docs/003_tasks.md` v1.46
- 约定功能范围：69/69 已交付
- 自动门禁：Rust 799/799（本机；第二十四轮公共 CI 归档为 790/790、第二十五轮为 791/791、第二十六轮为 792/792、第二十七轮为 793/793、第二十八轮为 794/794、第二十九轮为 795/795、第三十轮为 796/796、第三十一轮为 797/797、第三十二轮为 798/798、第四十八轮至第五十一轮为 799/799）、Python 205/205（本机；第五十一轮归档 CI 为 205/205，第五十轮归档 CI 为 205/205，第四十九轮归档 CI 为 198/198，第四十八轮归档 CI 为 195/195，第十五轮至第四十七轮归档 CI 为 145/145，前十四轮为 144/144）、Icarus 7/7 + VCD、文档 23/23、文档—归档一致性；最新公共 CI Run `49189631562` / `f94b46d`（代码基线 `f94b46d`）五作业全绿，Windows 799 / 0 / 0；2026-12-04 补归档的 15 场成功运行读数区间为 777—799
- CI 证据：五十一场成功运行的原始证据已归档至 `evidence/ci/`（2026-12-04 补归档 15 场至 47，2026-12-09 归档 `48222398876` 后 manifest `run_count` 为 48，2026-12-11 归档 `48722077681` 后为 49，同日再归档 `48748207414` 后为 50，2026-12-14 归档 `49189631562` 后为 51），manifest 与 154 项 SHA-256 已校验
- 参考机验收：DEC-06 当前机器按 `cc273b7` 基线完成 B1—B5 全量自动验收，五项全部达标（B1 peak 4.994ms、B2 822.260ms、B3 105.840ms、B4 379.961ms、B5 302.13MiB，掉帧 0），证据见 `evidence/reference/cc273b7/acceptance/`
- GUI 中文显示：内嵌 Noto Sans SC（OFL-1.1，许可证随仓库在 `verilite-app/assets/fonts/OFL.txt`）作为回退字体，物理窗口抓图已确认中文标签正常；发布 EXE 现 SHA-256 `086d12a6…`；B4 窗口可见性补测已按 `cc273b7` 二进制重测（5 次最坏 598.029ms、均值 310.019ms，证据 `evidence/reference/cc273b7/b4-windows/`），验收候选包已按 `cc273b7` 重生（含生产帧计 `F9` 复位）
- 参考机：PO 已于 2026-11-30 批准当前开发机作为正式参考机（DEC-06）；B1—B5 判据按 DEC-09 改为该机器上的自动采集，人工签收取消；无法自动测量的两项登记为 CO-06 / CO-07。
- 里程碑：M0—M3 已验收，M4 / T4-05 已按 DEC-09 自动判据验收
- 结项状态：**已正式结项（v0.1.0 发布归档完成，BG-04 关闭）**

v0.1.0 发布归档已于 2026-12-01 按 PO 授权（BG-04）完成：annotated Tag `v0.1.0` 指向发布提交（SHA 以 `git rev-parse v0.1.0` 解析）；程序包 `Verilite-0.1.0-windows-x86_64.zip` 与源码包 `Verilite-0.1.0-src.zip` 已生成，外层 SHA-256 清单归档于 `evidence/release/v0.1.0/SHA256SUMS.txt`；发布说明见 `RELEASE-NOTES.md`。B1—B5 验收已按 DEC-09 的参考机自动判据关闭，人工签收按 PO 决定取消。

## 构建

需要 Rust stable 和 Cargo：

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release --workspace
```

桌面程序位于 `target/release/verilite.exe`。调试运行：

```text
cargo run -p verilite-app
```

## 测试

```text
CARGO_INCREMENTAL=0 cargo test -j 1 --workspace
python -m unittest discover -s tools -p "test_*.py"
python tools/check_doc.py -v
python tools/check_ci_evidence.py
python tools/check_reference_evidence.py
python tools/check_release_evidence.py
```

安装 Icarus Verilog 后可执行独立对照：

```text
python tools/check_golden.py
python tools/check_waveform.py
```

## 文档

- 需求：`docs/001_requirement.md`
- 设计：`docs/002_design.md`
- 任务与里程碑：`docs/003_tasks.md`
- 变更记录：`docs/CHANGELOG.md`
- 结项材料包：`docs/closeout/README.md`
- 构建、部署与用户手册：`docs/closeout/07-build-deploy-user-guide.md`
- 架构图与模块依赖：`docs/architecture.md`

## 主要目录

| 目录 | 内容 |
|---|---|
| `verilite-core` | 图模型、项目持久化、校验 |
| `verilite-sim` | 四态事件驱动仿真 |
| `verilite-frontend` | Verilog 解析与展开 |
| `verilite-emit` | Verilog 导出 |
| `verilite-app` | egui / eframe 桌面应用 |
| `verilite-ffi` | FFI session API（Flutter/FRB 与 C ABI；无 egui） |
| `verilite-tests` | golden、波形、互逆与性能夹具 |
| `tools` | 文档、golden 与波形检查器 |
| `.github/workflows` | CI、fuzz 与性能趋势 |

## 已知限制

- D-09 的非 primary 多时钟排程 / 对齐已在 v1.24 按设计 §7.2 口径实现（2026-12-03）；v0.1.0 结项材料仍按 DEC-08 保留原已接受记录。
- D-12 的两个不可达 `.v` 形状未覆盖。
- FR-VF-06 / FR-VF-08 为范围外 P2。
- 无头 GUI 测试不替代物理窗口、DPI、字体和手感检查。DEC-09 起该类人工签收取消，B1 的 GPU 呈现帧时延与 B4 的物理 Explorer 双击手势登记为已接受限制（CO-06 / CO-07）。
- 已发布的 v0.1.0 二进制内含 `serde_json` 1.0.154 的 RUSTSEC-2026-0649 / 0650 / 0659（0650 可由打开构造过的工程文件触发栈溢出），按 DEC-12 登记为 CO-08 已接受限制；仓库锁文件已升至 `serde` 1.0.230 / `serde_json` 1.0.157，后续构建不再带该公告。

## 许可证

Cargo workspace 声明的许可证表达式为 `MIT OR Apache-2.0`，许可证原文见 `LICENSE-MIT` 与 `LICENSE-APACHE`。仓库已附 cargo-deny 检查报告与第三方许可清单（`evidence/compliance/`）；运行 `python tools/check_compliance.py` 可校验源输入、证据哈希与清单一致性。PO 已于 2026-11-30 确认选项 A：权利主体为 `Verilite contributors`，已取得全部必要授权，不存在未处理的雇主、公司或第三方权利主张，并同意按 `MIT OR Apache-2.0` 分发及使用现有版权行（DEC-07）。合规证据已于 2026-12-09 按升级后的锁文件（`serde` 1.0.230 / `serde_json` 1.0.157）重生成。
