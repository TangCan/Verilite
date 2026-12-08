# Verilite 构建、部署、运维与用户手册

- 文档编号：VLT-CO-07
- 版本：v0.4（发布归档稿）
- 编制日期：2026-11-30
- 适用范围：Windows 本地桌面部署与内部使用
- 验证边界：命令与功能已有自动测试依据；B1—B5 由 DEC-09 参考机自动工装判定达标，物理窗口 / DPI / 手感的人工复核按 PO 决定取消（CO-06 / CO-07）

## 1. 系统要求

| 项目 | 要求 |
|---|---|
| 操作系统 | Windows 10 / 11 64 位 |
| CPU | 需求参考机型为 Intel Core i5-12400 |
| 内存 | 需求参考配置为 16GB |
| 显示 | 需求参考分辨率为 1920×1080 |
| 图形环境 | 支持 DirectX 12 或 Vulkan 的显卡与驱动；应用按设计策略探测 / 降级 |
| 开发构建 | Rust stable、Cargo、Git；Python 3 用于检查器 |
| 外部仿真对照 | Icarus Verilog（`iverilog` / `vvp`），仅 golden 与波形对照需要 |

当前仓库没有定义安装器，也没有图标等外部资源清单；唯一随包外部资源是内嵌进可执行文件的 Noto Sans SC Regular 字体（`verilite-app/assets/fonts/NotoSansSC-Regular.ttf`，SIL OFL-1.1，许可证原文随仓库在 `verilite-app/assets/fonts/OFL.txt`），中文界面不依赖目标机系统字体。`Verilite-0.1.0-windows-x86_64-cc273b7-acceptance-candidate.zip` 是绑定 `cc273b7` 的内部验收候选包，不是正式发布；包内 `ACCEPTANCE-CANDIDATE.txt` 记录边界，并附参考机代理证据。解压后可用 `sha256sum -c SHA256SUMS.txt` 或 PowerShell `Get-FileHash` 核对，外部 `.sha256` 用于核对压缩包本身。注意：中文字体修复与 `F9` 帧计复位后发布 EXE 已变更（当前 SHA-256 `086d12a6…`、22,965,760 字节），B4 窗口可见性补测已按 `cc273b7` 二进制重测通过（5 次最坏 598.029ms、均值 310.019ms）；验收候选包已按 `cc273b7` 重生，`5ac3f81`、`7c0a306` 旧包仅作历史参考（后者不含 `F9`）。正式分发前应在干净 Windows 环境验证运行库、图形驱动和文件关联需求。

## 2. 源码构建

### 2.1 获取源码

在最终提交和 Tag 生成后，从公共仓库 <https://github.com/TangCan/Verilite> 检出对应发布提交。v0.1.0 发布 Tag 已生成（`de30594`），仍不应把本地工作树直接作为正式源码包。

```text
git clone https://github.com/TangCan/Verilite.git
```

### 2.2 构建 release

在仓库根目录执行：

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release --workspace
```

桌面程序输出：

```text
target/release/verilite.exe
```

调试运行：

```text
cargo run -p verilite-app
```

### 2.3 构建测试程序

```text
cargo build --release -p verilite-tests --example runtime_bench
cargo bench -p verilite-tests --bench b2_b3 --no-run
```

## 3. 测试与对照

```text
CARGO_INCREMENTAL=0 cargo test -j 1 --workspace
python -m unittest discover -s tools -p "test_*.py"
python tools/check_doc.py -v
```

安装 Icarus Verilog 后：

```text
python tools/check_golden.py
python tools/check_waveform.py
```

注意：缺 `iverilog` / `vvp` 时检查器以缺工具结果退出，不能记为通过。

## 4. 本地部署

1. 在目标 Windows 机器上准备满足要求的图形驱动。
2. 将 `verilite.exe` 放入独立应用目录，例如 `C:\Apps\Verilite\`。
3. 双击 `verilite.exe`，确认主窗口可见。
4. 为工程文件、Verilog 文件和波形输出建立独立目录。
5. 记录程序版本、提交 SHA 和 SHA-256 校验值。
6. 在干净用户环境完成一次启动、打开工程、导入 Verilog、仿真和导出波形的冒烟测试。

当前项目不包含后台服务、数据库、账号系统或网络端口，不需要额外服务进程。

## 5. 用户操作手册

### 5.1 工程管理

- **保存工程**：在 `project path` 填写 `.json` 路径，点击“保存工程”。
- **打开工程**：填写工程路径，点击“打开工程”。成功打开会替换当前工程；失败保留当前工程并追加诊断。
- **导入 Verilog**：在 `verilog path` 填写 `.v` 路径，点击“导入 Verilog”。校验失败不替换当前工程；成功导入使用新工程并替换旧诊断。
- **新建子图**：在子图面板填写“新图名”，点击“新建”。

### 5.2 画布与节点

- 从调色板添加节点。
- 拖动节点调整布局。
- 在节点端口之间绘制连线。
- 使用画布平移、缩放和 LOD 查看大型图。
- 双击子模块节点进入子图，使用面包屑返回。
- 使用小地图查看全图并点击跳转。

### 5.3 属性编辑

- 选中节点后，在属性面板修改名称和参数。
- 点击“应用”提交修改。
- 非法参数或名称冲突应整条拒绝，不产生部分修改。
- 未应用修改时，仿真继续使用旧网表；控制栏会提示先“应用修改”。

### 5.4 激励配置

- 在激励面板配置 Clock、Reset、Enable 和 Input。
- 输入值后点击“写入”生效。
- 点击 `toggle` 切换相应输入状态。
- 加载 `.vvec` 向量文件前，必须先“应用修改”并存在有效仿真网表。
- 向量加载失败应保留旧序列与状态，并在诊断面板显示原因。

### 5.5 仿真控制

1. 编辑完成后点击“应用修改”，建立或更新仿真网表。
2. 点击“单步”：有主时钟时推进一个周期，无主时钟时推进一个事件。
3. 在“运行 N”填写步数后点击“运行”。
4. 点击“暂停”停止继续推进；再次运行按控制栏规则继续。
5. 点击“复位”执行复位流程并更新波形标记。
6. 查看读数、活跃实例路径、诊断和波形变化。

### 5.6 波形导出

- 在 `waveform path` 填写目标路径。
- 点击“导出 VCD”或“导出 CSV”。
- 仅导出当前 root 已连接 net 的历史。
- 未应用修改、无仿真句柄、非 root 图或 IO 失败时，应保留原目标与状态并显示诊断。

### 5.7 诊断面板

- 诊断按错误和警告分组显示。
- 点击“定位”跳转到相关节点或位置。
- 点击“清空”清空当前诊断。
- 成功换工程只保留新工程本次加载诊断；失败加载保留旧诊断并追加失败原因。

### 5.8 Verilog 导出

- 在顶栏 `verilog export path` 路径框填写目标 `.v` 文件，点击「导出 Verilog」。
- 导出目标是当前图；需要 root 时先切回 root，需要子图时先进入对应子图。
- 不要求先点击「应用修改」，导出不会修改工程、revision 或仿真状态。
- 空路径与文件写入失败显示 `Other` 错误；结构化 emit 拒收按设计 §6.7 映射诊断，且不会覆盖目标文件。
- 桌面入口通过 `verilite-emit` 的 `emit(&Project, GraphId)` 生成确定性结构化 Verilog。

## 6. 运维说明

### 6.1 备份

工程以 Project JSON 文件保存。建议：

- 定期备份工程目录。
- 对重要工程使用版本化文件名或版本控制。
- 导出波形后同时保留生成它的工程版本和提交 SHA。

### 6.2 日志

当前应用没有完整的持久化日志系统。启动性能可通过 `VERILITE_STARTUP_OUTPUT` 写入 JSON；故障排查时应同时保存：

- 程序版本与提交 SHA；
- 操作系统、GPU、驱动和分辨率；
- 触发步骤；
- 控制台 / stderr 输出；
- 工程文件与诊断截图。

### 6.3 故障排查

| 现象 | 处理 |
|---|---|
| 无法启动 | 检查 Windows 版本、GPU 驱动和 DirectX / Vulkan 支持；记录 stderr |
| 中文显示为方框 | 确认运行的是含内嵌字体的构建（当前发布 EXE SHA-256 `086d12a6…`）；更早构建未内嵌中文字体 |
| 导入失败 | 查看诊断面板，确认 Verilog 子集支持范围；当前工程不会被替换 |
| 无法加载向量 | 先“应用修改”，确认存在仿真句柄且向量目标匹配 |
| 无法导出波形 | 切回 root 图，确认已应用修改并填写可写路径 |
| 性能低于预期 | 记录节点数、连线数、DPI、GPU 和电源模式，按 B1—B5 口径复测 |

## 7. 已知限制

- D-09 的非 primary 多时钟排程 / 对齐在 v0.1.0 发布时未决，仓库当前代码已在 v1.24 实现、v1.26 加固同 tick 主时钟沿次序。
- D-12 的两个不可达 `.v` 形状未覆盖。
- FR-VF-06 / FR-VF-08 为范围外 P2。
- 无头测试不保证所有物理窗口、DPI 和字体组合下都无视觉问题；DEC-09 起该类人工复核取消，已知限制按 CO-06 / CO-07 登记。
- 当前没有正式安装器、自动更新、崩溃报告上传或远程运维能力。

## 8. 培训与维保

用户手册可作为内部培训材料。正式交付前需确认：

- 是否需要现场培训及培训记录；
- 是否提供售后维保、质保期限和联系方式；
- 缺陷报修渠道与响应时限；
- 版本升级和工程文件兼容策略。

## 9. 发布前检查

- [x] 启动冒烟与中文界面检查由 DEC-06 参考机自动验收覆盖（B1 / B4 实跑启动，物理窗口抓图确认中文标签无方框；DEC-09 口径）。
- [x] 参考机型 B1—B5 测量已完成（DEC-09 自动判据，证据 `../../evidence/reference/cc273b7/acceptance/`）。
- [x] GUI 物理窗口与人工签收按 DEC-09 取消，B1—B5 由 DEC-06 参考机自动工装判定达标。
- [x] 发布版本 v0.1.0 已确定，annotated Tag `v0.1.0` 已生成。
- [x] 程序包 / 源码包已生成，SHA-256 清单归档于 `../../evidence/release/v0.1.0/SHA256SUMS.txt`。
- [x] 复核 cargo-deny、许可证原文与 PO 权利归属确认（DEC-07）。
- [x] 培训与维保登记为不适用（未约定），见 `08-archive-and-signoff.md` 的培训记录与维保确认。
