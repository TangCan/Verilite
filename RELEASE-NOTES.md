# Verilite v0.1.0 发布说明

- 发布版本：v0.1.0
- Git Tag：`v0.1.0`（annotated，指向发布提交；SHA 以 `git rev-parse v0.1.0` 解析）
- 发布日期：2026-12-01
- 代码基线：`cc273b7`
- 文档基线：`docs/001_requirement.md` v0.5.13（冻结）/ `docs/002_design.md` v1.21 / `docs/003_tasks.md` v1.11
- 许可证：MIT OR Apache-2.0（见 `LICENSE-MIT`、`LICENSE-APACHE`）
- 仓库：<https://github.com/TangCan/Verilite>（Tag `v0.1.0`）

## 1. 交付内容

| 交付物 | 文件 | 说明 |
|---|---|---|
| 程序包 | `Verilite-0.1.0-windows-x86_64.zip` | Windows x86_64 可执行程序 `verilite.exe`（22,965,760 字节，SHA-256 `086d12a63a01ec0fe05e8ffdb6a600c21e50042228a13f9ecfe9a65f5d80b7b4`），含本说明、README、双许可证、文档（001/002/003/CHANGELOG 与结项材料 01—08）及 CI / 合规 / 验收证据；包内附 `SHA256SUMS.txt` |
| 源码包 | `Verilite-0.1.0-src.zip` | 以 `git archive` 自 Tag `v0.1.0` 导出的完整源码，不含 `target/` 等本机文件 |
| 校验清单 | `SHA256SUMS.txt` | 外层校验（两个发布包的 SHA-256）归档于仓库 `evidence/release/v0.1.0/SHA256SUMS.txt` |

校验方法：解压后在本目录执行 `sha256sum -c SHA256SUMS.txt`（程序包内清单）；外层清单在仓库根执行 `sha256sum -c evidence/release/v0.1.0/SHA256SUMS.txt`。

## 2. 功能范围

Verilite 是面向模型化硬件设计的桌面工具（Windows x86_64），本版本交付约定范围内的全部功能：

- Verilog 最简子集导入（模块、端口、assign、门级原语、DFF、层次与参数替换）并自动布局为层次化原理图；
- 图形化编辑（平移缩放、多选、复制粘贴、封装、撤销重做、子图导航）与编辑期校验（多驱动冲突高亮等）；
- 事件驱动仿真（P0 全部原语、P1 九种运算、复位序列），波形查看与 VCD / CSV 导出，激励序列加载；
- 确定性 Verilog 导出（源与边界、组合与位操作、DFF 边沿复位组合、Lut SOP、子模块结构映射），导出与回导互逆回归；
- 内置中文字体（Noto Sans SC，OFL-1.1），中文界面无缺字方框。

## 3. 验收状态

- 功能测试：Rust 全量 777 passed / 0 failed / 0 ignored（54 个测试套件）；Icarus 外部对照与 VCD / CSV 检查器在 CI 中通过；文档检查 23/23 + A5b。
- 公共 CI：Ubuntu 五作业（test / golden / fuzz / doc-check / licenses）十六轮全绿，最新 Run `46589210237` / `067537b`；Windows 本机与公共 CI 结论一致。
- 性能与验收：B1—B5 按 DEC‑09 在 PO 批准的参考机上由自动工装测量达标（B1 mean / peak 1.409 / 4.994 ms、掉帧 0；B2 中位数 822.260 ms；B3 核心 8.020 ms / GUI 首帧 105.840 ms；B4 入口代理 379.961 ms；B5 RSS 302.13 MiB），证据归档于 `evidence/reference/cc273b7/acceptance/`。
- 合规：`cargo-deny` 检查通过，321 包第三方许可清单与 MIT / Apache 双许可文本已归档（`evidence/compliance/`）。

## 4. 已知限制（已接受）

- CO-01：需求文档 001 侧伴随缺口 1—5，001 保持 v0.5.13 冻结；
- CO-06：B1 的 GPU 真实呈现帧时延无法自动测量，以 `FrameMeter` 相位读数（含 F9 复位）替代；
- CO-07：B4 的物理 Explorer 双击手势无法自动复现，以 ShellExecute 自动计时与入口代理替代；
- D-09：非 primary 多时钟排程 / 对齐口径未决；D-12：两个不可达 `.v` 形状未覆盖；
- TX-04 OQ ③：上游工期承诺不提供。
- FR-VF-06 / FR-VF-08 为 P2 可选需求，未包含在本版本内。

以上限制均已在结项材料 `docs/closeout/06-defects-and-risks.md` 登记并经 PO 接受（DEC-08 / DEC-09）。

## 5. 其他说明

- 本次发布按 PO 2026-12-01 授权执行 BG-04：发布版本、Tag、程序包、源码包与校验和。GitHub Release 页未创建（未在授权范围内），分发以仓库 Tag 与归档包为准。
- 售后维保、质保期限、报修渠道、响应时限与升级兼容策略未约定（登记为不适用）；如后续约定，按变更流程补充。
- 培训交付未约定（不适用）。
