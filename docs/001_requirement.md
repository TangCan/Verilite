# Verilite 需求文档

**版本**：v0.3
**状态**：开工基线（OQ 已拍板）
**目标**：在 v0.2 基础上修复阻塞级不一致、统一优先级与阶段、补齐语义与指标，作为写第一行代码的依据。

---

## 0. v0.3 修订说明

**OQ 拍板结果（本节即决策记录）**

| 编号 | 决策 | 理由 |
|---|---|---|
| **OQ-A** | **方案 A**：P0 支持最简 `always @(posedge clk)` 及复位 `if/else` 惯用法 | 解析复杂度可控，覆盖计数器/移位寄存器/同步复位 DFF，与积木定位一致 |
| **OQ-01** | **JSON**（`serde_json`，带 `version` 字段） | 可读、可 diff、生态成熟、便于调试；P1 若需紧凑再评估 RON/二进制 |
| **OQ-05** | **`egui-snarl`** | 灵活、可自定义节点渲染、已有 Verilog 节点编辑器先例 |
| **OQ-06** | **1 名全职 Rust 开发者**；阶段 0—3 合计 **12—17 周**；拍板后即刻开工 | 见第 8 节工期表 |
| **波形是否进 MVP** | **进**。FR-SIM-06、FR-GUI-11 升为 **P0** | MVP 验收要求"波形正确"，P1 与 MVP 矛盾 |
| **项目自身许可证** | **MIT OR Apache-2.0 双许可**，开源分发 | Rust 生态惯例；`cargo deny` 可配置 |

**阻塞级修复**

- FR-SIM-06、FR-GUI-11 升 P0，MVP 定义自洽。
- `FlatNetlist` 定义移入 `verilite-core`；新增 FR-SIM-12「图→网表降级」为独立 P0 需求，排阶段 1，不挂 Verilog 前端编号；`rebuild` 签名统一为 `rebuild(&FlatNetlist)`，GUI 侧先调降级再调 rebuild。
- `verilite-core` 数据模型中删除 `egui::Pos2`，节点位置只由 `LayoutData` 持有，坐标为 `[f32; 2]`。
- FR-VF-02 扩展：`always @(posedge clk)` 内支持单条非阻塞赋值 **及复位 `if/else` 惯用法**；异步复位 P0 仅画布拼接可用。
- 新增 FR-VF-09「声明初值解析」：支持 `reg [3:0] q = 0;` 和 `initial q = 0;`，解决导入计数器停在 X。
- 位宽规则拆分为两条：FR-CG-03（画布手工连线**严格相等**，P0 阶段 0）+ FR-VF-10（导入路径按 Verilog 语义**插入宽度适配节点**，P0 阶段 2）。
- 新增 FR-CG-09「子模块接口映射」与 FR-GUI-18「创建/封装子模块」；FR-GUI-12 层次导航调整为 **P1 阶段 2**，与 Verilog 导入同步交付。

**修订矛盾消除**

- OQ 表决策期限统一为"阶段 0 开工前"，已全部关闭。
- 第 8 节矩阵改为**每条需求单一优先级、单一阶段**，不再出现"完整化"拆分。
- 阶段 0 的 FR-SIM-03 括注补全为 LUT/DFF/Input/Output/Const/Clock 六种 P0 原语。
- FR-CG-08 自动布局调整为 P0 阶段 2（导入触发），阶段 0 只做 FR-CG-04 手动位置记录。
- 混优先级的 FR-GUI-10 拆为 FR-GUI-10（P0，手动 toggle + Clock 启停）与 FR-GUI-19（P2，激励序列）。
- 混优先级的 FR-SIM-08 拆为 FR-SIM-08（P0，冲突产生 X + 诊断）与 FR-SIM-13（P1，编辑期警告）。
- `PrimitiveParams::Dff` 补 `enable: bool` 字段；§7 补 `SubmoduleRef` 定义。
- Clock 时间模型统一：P0 **单主时钟**，`period_cycles: u64`，duty 固定 50%，`time: u64` 即主时钟周期数；多 Clock P1 支持且仅一个 `primary`。
- NFR-01 明确文案用 `rust-embed` 内嵌，单 exe 指无额外 DLL/配置；wgpu 后端在干净机器不可用时回退软件光栅（明确降级行为）。
- NFR-11 补项目自身许可证；新增 NFR-13 分发形态。

**补齐语义与指标**

- 新增 4.6 节「仿真语义补充」：Input toggle 时序、rebuild 状态延续、Z 语义、assign 表达式子集。
- NFR-03 补仿真吞吐、启动时间、内存上限、项目加载时间。
- 第 9 节补测试方法列、风险编号、自检清单。

---

## 1. 项目概述

### 1.1 定位

Verilite 是一个**运行于 Windows 的、带图形界面的轻量级 FPGA 模拟器**。以 Verilog 为输入，在积木拼接式画布上呈现电路结构，支持交互式仿真、信号回显与波形查看。

### 1.2 核心价值主张

| 价值 | 说明 |
|---|---|
| 看得见的电路 | Verilog 解析后直接渲染为可拖拽拼接的积木图 |
| 拼得动的仿真 | 画布上修改电路，修改结果可直接用于仿真 |
| 共享一个模型 | 可视化图、仿真网表、导入导出围绕同一个 `CircuitGraph` |
| 无头可测内核 | 仿真内核零 GUI 依赖，CI 可独立验证 |

### 1.3 非目标

- 不做完整 SystemVerilog 行为级综合。
- 不做时序分析、布局布线、比特流生成。
- 不做多时钟域 CDC 分析。
- 不追求与 Verilator 等编译型仿真器对标。
- 不做网络协作、云端同步。

### 1.4 MVP 定义

**MVP = 阶段 0 + 阶段 1 的全部 P0 项**：

> 用户能在画布上拼接含 Input、Output、LUT、DFF、Const、Clock 的电路；配置主时钟与输入激励；运行仿真并看到连线着色回显与**波形**；项目可保存/加载/撤销。**不含** Verilog 导入、子模块导航、导出。

MVP 验收见第 8 节阶段 1。

---

## 2. 术语

| 术语 | 定义 |
|---|---|
| **CircuitGraph** | 核心领域模型，层次化，含节点、端口、连线、原语参数、子图引用和布局附属数据 |
| **FlatNetlist** | 由 CircuitGraph 降级得到的平坦网表，仿真内核唯一输入 |
| **Node / Port / Wire** | 积木 / 节点接口 / 信号连接 |
| **LogicVec** | 位向量，每 bit 为 `Logic4` |
| **四态逻辑（Logic4）** | `0 / 1 / X / Z` |
| **LOD** | 语义缩放，按级别显示不同细节 |
| **delta cycle** | 同一仿真时刻内收敛组合逻辑的额外求值轮次 |
| **实例路径** | 子模块实例路径，如 `top.counter.ff0` |
| **主时钟** | 驱动 `step_cycle` 的时钟，P0 由顶层唯一 Clock 原语提供 |

---

## 3. 用户与场景

### 3.1 目标用户

学习者、原型设计者、教学者。

### 3.2 核心场景

| 编号 | 场景 | 描述 |
|---|---|---|
| SC-01 | 打开 Verilog 查看 | 打开 `.v`，解析并渲染积木图（含时序元件） |
| SC-02 | 拼接并仿真 | 拖积木、连线、设参数、配时钟与激励、运行、看回显与波形 |
| SC-03 | 修改导入电路 | 在渲染图上增删节点/连线，再仿真 |
| SC-04 | 导出 Verilog | 将拼接电路导出为结构化 Verilog |
| SC-05 | 深入子模块 | 双击子模块进入，面包屑返回 |
| SC-06 | 局部细节 | 缩放/平移查看端口名、位宽、真值表、DFF 状态 |
| SC-07 | 输入激励驱动 | 手动 toggle Input、配置 Clock、加载激励序列 |

---

## 4. 功能需求

优先级：**P0** = MVP 必须；**P1** = 首个正式版本；**P2** = 后续增强。每条需求**单一优先级、单一阶段**。

### 4.1 CircuitGraph 核心模型

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-CG-01 | 定义 Node/Port/Wire/PrimitiveParams/SubmoduleRef/LayoutData 数据结构 | P0 | 0 | 可 JSON 序列化/反序列化；可构建含子模块的 4 位计数器图 |
| FR-CG-02 | 图编辑 API：增删节点、连接/断开、改参数、移动节点 | P0 | 0 | GUI 修改必须走 API；API 内执行类型检查 |
| FR-CG-03 | 画布连线位宽**严格相等**，不兼容**拒绝** | P0 | 0 | 错误含端口路径；不自动截断/扩展 |
| FR-CG-04 | LayoutData：节点位置、折叠状态、视口、书签；节点位置**只**由 LayoutData 持有 | P0 | 0 | 坐标类型 `[f32; 2]`；不参与仿真语义；可持久化 |
| FR-CG-05 | 层次化子模块：`SubmoduleRef { graph: GraphId, instance_name }` | P0 | 0 | 至少两层嵌套；展开/折叠不影响仿真拓扑 |
| FR-CG-06 | 图 → 结构化 Verilog 导出（`verilite-emit`） | P1 | 3 | 导出文件经 `sverilogparse` 回读后与源图**图等价**（见 9.2） |
| FR-CG-07 | 撤销/重做：所有图编辑 API 可撤销 | P0 | 0 | 至少 100 步；撤销后图状态与操作前图等价 |
| FR-CG-08 | 自动布局：导入后按拓扑层级生成初始位置 | P0 | 2 | 分层布局，Input 最左、Output 最右；无节点重叠 |
| FR-CG-09 | 子模块接口映射：模块 `input/output` 声明 ↔ Submodule 节点端口；子图内用 Input/Output 节点表示边界 | P0 | 2 | 端口名/方向/位宽一一对应；两层嵌套样例通过 |

### 4.2 仿真内核

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-SIM-01 | `Logic4` / `LogicVec`，按 **IEEE 1364 标准四态真值表**运算 | P0 | 1 | `0 & X = 0`、`1 \| X = 1`、`1 ^ X = X`；真值表写入文档并单测覆盖 |
| FR-SIM-02 | 事件驱动 + delta cycle，delta 上限可配（默认 1000） | P0 | 1 | 达上限报错事件，不崩溃、不死循环 |
| FR-SIM-03 | 原语：**LUT、DFF、Input、Output、Const、Clock**（六种） | P0 | 0（模型）/ 1（调度） | 每原语独立单测；LUT 输入 0 为最低位索引 |
| FR-SIM-04 | 原语：BRAM、DSP（行为级桩） | P2 | 4 | 可实例化，语义文档化 |
| FR-SIM-05 | 对外接口：`step_cycle`、`step_event`、`query_signal`、`query_waveform`、`rebuild(&FlatNetlist)` | P0 | 1 | 内核零 GUI 依赖；可无头运行 |
| FR-SIM-06 | 信号变化历史环形缓冲区 | P0 | 1 | 波形读取最近 N 周期；N 可配 |
| FR-SIM-07 | DFF 语义：边沿（posedge/negedge）、同步/异步复位、**使能**、初值 | P0 | 1 | `PrimitiveParams::Dff { edge, reset, enable, init }`；初值默认 X |
| FR-SIM-08 | 多驱动策略：允许连接；冲突时输出 X 并记录诊断 | P0 | 1 | 诊断含冲突源列表 |
| FR-SIM-09 | 未连接输入默认 Z；**Z 在运算中视为 X**；无 resolution function、不支持 pullup/pulldown/tri-state | P0 | 1 | 文档明示；单测覆盖 Z 参与 `&`/`\|`/`^` |
| FR-SIM-10 | 时间模型：P0 **单主时钟**；`step_cycle` 推进一个主时钟周期；`time: u64` = 主时钟周期数 | P0 | 1 | 顶层 Clock 原语 `primary: bool`，P0 仅允许一个 primary |
| FR-SIM-11 | 运行中 `rebuild`：运行中改图自动暂停，用户点"应用修改"后重建 | P0 | 1 | 失败保留旧网表并报错；成功从当前时间继续；状态延续规则见 4.6.2 |
| FR-SIM-12 | **图→网表降级**：`CircuitGraph → FlatNetlist`，保留实例路径映射 | P0 | 1 | 降级由 core 提供；展开后事件携带实例路径 |
| FR-SIM-13 | 编辑期多驱动警告 | P1 | 2 | 警告不阻止连接，GUI 高亮冲突端口 |

### 4.3 Verilog 前端

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-VF-01 | 解析结构化 Verilog：模块声明、实例化、门级原语、`assign`；表达式子集见 4.6.4 | P0 | 2 | 9.1 的 V1、V2、V5 通过 |
| FR-VF-02 | `always @(posedge clk)` / `@(negedge clk)` 内支持单条非阻塞赋值 **及复位 `if/else` 惯用法**；异步复位 P0 仅画布拼接 | P0 | 2 | V3、V4 通过；不支持形式报错 |
| FR-VF-03 | 层次保留：解析结果为层次化 CircuitGraph | P0 | 2 | 两层嵌套 V5 通过；实例路径可查询 |
| FR-VF-05 | 映射保留源码位置信息 | P1 | 2 | 点击节点定位源码行 |
| FR-VF-06 | 行为级语法（多语句 always、case、FSM）降级 | P2 | 3 | 不阻塞 P0/P1 |
| FR-VF-07 | 解析错误报告：文件、行、列、消息 | P0 | 2 | 不崩溃；诊断面板可见 |
| FR-VF-08 | 厂商原语识别（FDRE、LUT4） | P2 | 3 | Yosys 网表输入补充路径 |
| FR-VF-09 | **声明初值解析**：`reg [3:0] q = 0;` 与 `initial q = 0;` | P0 | 2 | V3 计数器从 0 起跑，golden 波形为确定值 |
| FR-VF-10 | **导入路径宽度适配**：按 Verilog 语义插入显式宽度适配节点（零扩展/截断），不拒绝 | P0 | 2 | V2 的 `assign a[7:0] = b[3:0]` 通过 |

### 4.4 积木画布（GUI）

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-GUI-01 | 节点渲染：类型形状、端口、位宽、类型图标 | P0 | 0 | 六种 P0 原语可区分 |
| FR-GUI-02 | 调色板：拖拽创建节点 | P0 | 0 | 覆盖六种 P0 原语 |
| FR-GUI-03 | 连线交互：输出端口拖到输入端口 | P0 | 0 | 类型不兼容拒绝并高亮 |
| FR-GUI-04 | 属性面板：LUT 真值表、DFF 边沿/复位/使能/初值、Const 值、Clock 周期 | P0 | 0 | 修改同步图模型；非法值拒绝 |
| FR-GUI-05 | 平移与缩放：滚轮、拖拽、双击复位 | P0 | 0 | 世界/屏幕坐标转换正确；缩放后编辑不错位 |
| FR-GUI-06 | 视口裁剪 | P0 | 0 | NFR-03 场景达标 |
| FR-GUI-07 | 语义缩放（LOD）三档 | P1 | 1 | 远：轮廓+信号颜色；中：端口名+位宽；近：真值表+DFF 状态 |
| FR-GUI-08 | 仿真回显：连线按 0/1/X/Z 着色，活跃节点高亮 | P0 | 1 | 单步时变化有短暂反馈 |
| FR-GUI-09 | 控制栏：单步、运行 N 周期、暂停、复位、应用修改 | P0 | 1 | 与内核接口一一对应 |
| FR-GUI-10 | 输入激励面板：Input 手动 toggle、Clock 启停；toggle 时序见 4.6.1 | P0 | 1 | 计数器可被驱动跑起来 |
| FR-GUI-11 | 波形视图：多信号时域波形，支持缩放和平移 | P0 | 1 | 选中连线后波形自动聚焦 |
| FR-GUI-12 | 层次导航：双击子模块进入，面包屑返回 | P1 | 2 | 至少两层；返回后父图视口恢复 |
| FR-GUI-13 | 聚焦与定位：缩放到适合、搜索跳转 | P1 | 2 | 名称前缀匹配 |
| FR-GUI-14 | 小地图 | P2 | 4 | 点击跳转 |
| FR-GUI-15 | 节点内联查看：LUT 真值表、DFF 状态、子模块参数 | P1 | 1 | 仅中/近 LOD 显示 |
| FR-GUI-16 | 诊断面板：解析错误、仿真事件、多驱动冲突、delta 超限 | P0 | 1 | 分级；可清空；错误可点击定位 |
| FR-GUI-17 | 撤销/重做快捷键（Ctrl+Z / Ctrl+Y） | P0 | 0 | 与 FR-CG-07 一致 |
| FR-GUI-18 | 创建/封装子模块：选中一组节点 → 生成子图，边界自动成为 Input/Output | P1 | 2 | 封装后可进入/返回 |
| FR-GUI-19 | 激励序列加载（向量文件） | P2 | 4 | 格式文档化 |

### 4.5 项目与持久化

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-PRJ-01 | 保存/加载项目（CircuitGraph + LayoutData + 视口 + 书签 + Input 待生效值 + `version`），JSON | P0 | 0 | 重开后布局/视口/Input 值恢复；版本不兼容提示 |
| FR-PRJ-02 | 打开 Verilog 渲染为积木图 | P0 | 2 | 不改源文件；自动布局生效；可另存项目 |
| FR-PRJ-03 | 导出结构化 Verilog | P1 | 3 | 由 FR-CG-06 覆盖 |
| FR-PRJ-04 | 项目文件版本迁移 | P1 | 3 | 至少 v1 → 当前版本升级路径 |
| FR-PRJ-05 | 波形导出 VCD/CSV | P2 | 4 | 格式合法；时间戳与周期一致 |

### 4.6 仿真语义补充

#### 4.6.1 Input toggle 时序

- 手动 toggle 写入 Input 的**待生效值**；在**下一主时钟沿**生效。
- 暂停状态下 toggle **立即更新画布显示**，但不触发 delta 收敛；恢复运行时从下一沿生效。
- Input 待生效值随项目持久化（FR-PRJ-01 保存清单已含）。
- 自动运行时 toggle 同样在下一沿生效，GUI 显示"已排队"状态。

#### 4.6.2 rebuild 状态延续

- 按**实例路径 + 端口名**匹配新旧网表节点。
- 匹配上的 DFF 保留状态；匹配不上的 DFF 初始化为 X；LUT/Const 保持参数；Input 保留待生效值。
- 波形历史：P0 **清空并在波形视图标记断点**；P1 再评估保留策略。
- "图已改、网表未改"：UI 显示 **pending** 标识，提供"应用修改"与"丢弃修改"。
- 撤销**不回滚仿真时间**，只回滚图状态；网表仅在"应用修改"后变。

#### 4.6.3 Z 语义

- 未连接输入为 Z。
- Z 在 `&`/`|`/`^`/`!` 中**按 X 处理**（保守传播）。
- **无** resolution function；**不支持** pullup/pulldown/tri-state 缓冲。
- 多驱动冲突输出 **X**（不是 Z）。

#### 4.6.4 `assign` 表达式子集（决定 sverilogparse spike 范围）

- **运算符**：`+ - * & | ^ ~ ! == != < <= > >= << >> ?:`
- **不含**：`/`、`%`、`**`、实数、字符串、系统函数（除法/取模面积大、除零与 X 传播复杂，P0 不支持）
- **位选**：`a[i]`；**切片**：`a[msb:lsb]`
- **拼接**：`{a, b}`（仅支持一级，不支持嵌套复制 `{N{a}}`）
- **常量**：十进制、`N'bXXX`、`N'hXXX`、`N'dXXX`
- **括号**与标识符
- 多位运算符的位宽推断按 IEEE 1364 自决定/上下文决定规则实现，文档记录简化点。

---

## 5. 非功能需求

| 编号 | 类别 | 需求 | 验收标准 |
|---|---|---|---|
| NFR-01 | 平台与打包 | Windows 10/11 x64；单 exe；CRT 静态链接；文案用 `rust-embed` **内嵌**；wgpu 优先 DX12，回退 Vulkan，再回退软件光栅 | 干净机器双击可运行；`dumpbin /dependents` 无 VC++ DLL、无额外配置文件 |
| NFR-02 | 技术栈 | Rust + eframe/egui + `egui-snarl`；内核零 GUI 依赖 | `verilite-core`、`verilite-sim` 的 `Cargo.toml` 无 GUI 依赖 |
| NFR-03 | 性能 | 参考机型 i5-12400 / 16GB / 1920×1080：① 1000 节点、2000 连线图，平移/缩放帧时间 ≤ 16ms；② 1000 节点 × 10000 主时钟周期仿真 ≤ 1s；③ 启动 ≤ 2s；④ 1000 节点项目内存 ≤ 500MB；⑤ 项目加载 ≤ 1s | 内置基准测试可复现 |
| NFR-04 | 稳定性 | 解析错误、非法连线、仿真异常不崩溃 | 错误走诊断面板；fuzz 无 panic |
| NFR-05 | 可测试性 | 内核与前端可无窗口测试 | CI `cargo test` 覆盖核心原语、图编辑、降级、解析 |
| NFR-06 | 可维护性 | crate 分层：core / sim / frontend / emit / app / tests | 依赖方向单向 |
| NFR-07 | 可扩展性 | 新增原语不改调度循环 | trait/注册表接入 |
| NFR-08 | 可用性 | 缩放后仍可准确连线/拖拽 | 命中区域按屏幕像素最小半径 8px |
| NFR-09 | 国际化 | 中文 + 英文；文案集中在 `rust-embed` 资源 | 可切换 |
| NFR-10 | 主题 | 明/暗主题 | 至少两套；可切换 |
| NFR-11 | 许可证 | 项目自身 **MIT OR Apache-2.0**；第三方兼容 MIT/Apache-2.0 | `cargo deny` 通过 |
| NFR-12 | 诊断上限 | 环形缓冲默认 10000 条，可配 | 超限丢最旧并计数 |
| NFR-13 | 分发形态 | 开源，GitHub Releases 发布单 exe + 校验和 | 发布流程文档化 |

---

## 6. 架构约束

### 6.1 Crate 划分

```
verilite/
├── verilite-core/       # Logic4/LogicVec, CircuitGraph, FlatNetlist, 原语模型, 图编辑 API, 降级, LayoutData
├── verilite-sim/        # 事件驱动仿真内核, 调度
├── verilite-frontend/   # Verilog 解析 + 映射为 CircuitGraph
├── verilite-emit/       # CircuitGraph → 结构化 Verilog
├── verilite-app/        # egui + eframe GUI, 节点画布, 波形
└── verilite-tests/      # golden 电路, 波形回归, 图等价断言
```

### 6.2 依赖方向

```
verilite-app → verilite-frontend → verilite-core
verilite-app → verilite-sim      → verilite-core
verilite-app → verilite-emit     → verilite-core
verilite-tests → 全部
```

**禁止**：core 依赖 GUI；sim 依赖 frontend；emit 依赖 sim；frontend 依赖 sim。

### 6.3 核心不变量

- `CircuitGraph` 是唯一真相来源；GUI 修改必须走图编辑 API。
- `CircuitGraph` **保持层次**；`FlatNetlist` 由 core 的**降级**（FR-SIM-12）产生。
- 仿真内核只从 `FlatNetlist` 加载。
- 节点位置**只**由 `LayoutData` 持有，坐标为 `[f32; 2]`；`Node` 结构体不含位置字段，不含任何 GUI 类型。
- 四态逻辑从第一行代码开始。
- 撤销/重做基于图编辑 API 的命令记录。

---

## 7. 数据模型要点

### 7.1 Logic4 与 LogicVec

```rust
pub enum Logic4 { Zero, One, X, Z }

pub struct LogicVec {
    pub width: u32,
    pub bits: SmallVec<[Logic4; 64]>,
}
```

`&` 真值表（`|`、`^`、`!` 同理按 IEEE 1364）：

| `&` | 0 | 1 | X | Z |
|---|---|---|---|---|
| **0** | 0 | 0 | 0 | 0 |
| **1** | 0 | 1 | X | X |
| **X** | 0 | X | X | X |
| **Z** | 0 | X | X | X |

### 7.2 CircuitGraph（层次化，无 GUI 类型）

```rust
pub struct CircuitGraph {
    pub id: GraphId,
    pub nodes: SlotMap<NodeId, Node>,
    pub wires: SlotMap<WireId, Wire>,
    pub ports: SlotMap<PortId, Port>,
    pub layout: LayoutData,   // 唯一持有位置
}

pub struct Node {
    pub kind: NodeKind,
    pub name: String,
    pub ports: SmallVec<[PortId; 8]>,
    pub params: PrimitiveParams,
}

pub enum NodeKind {
    Input, Output, Const, Lut, Dff, Clock, Bram, Dsp,
    Submodule(SubmoduleRef),
}

pub struct SubmoduleRef {
    pub graph: GraphId,
    pub instance_name: String,
}

pub enum PrimitiveParams {
    None,
    Const(LogicVec),
    Lut { n_inputs: u8, table: Vec<Logic4> },
    Dff { edge: Edge, reset: ResetKind, enable: bool, init: Logic4 },
    Clock { period_cycles: u64, primary: bool },   // duty 固定 50%（P0）
    Bram { depth: usize, width: u32 },
    Dsp { width: u32 },
}

pub struct Port {
    pub node: NodeId,
    pub name: String,
    pub direction: Direction,
    pub width: u32,
    pub kind: PortKind,   // Data, Clock, Reset, Enable
}

pub struct Wire {
    pub from: (NodeId, PortId),
    pub to: (NodeId, PortId),
    pub width: u32,
}

pub struct LayoutData {
    pub positions: HashMap<NodeId, [f32; 2]>,
    pub collapsed: HashSet<NodeId>,
    pub viewport: Viewport,
    pub bookmarks: Vec<Bookmark>,
}
```

### 7.3 FlatNetlist（core 定义，仿真用）

```rust
pub struct FlatNetlist {
    pub nodes: SlotMap<FlatNodeId, FlatNode>,
    pub signals: SlotMap<SignalId, Signal>,
    pub drivers: HashMap<SignalId, Vec<FlatNodeId>>,
    pub instance_paths: HashMap<FlatNodeId, Vec<String>>,
}
```

### 7.4 仿真事件

```rust
pub struct SimEvent {
    pub time: u64,             // 主时钟周期数
    pub signal: SignalId,
    pub old: LogicVec,
    pub new: LogicVec,
    pub kind: EventKind,
    pub path: Option<Vec<String>>,
}

pub struct Diagnostic {
    pub severity: Severity,
    pub code: DiagCode,
    pub message: String,
    pub source: Option<SourceLoc>,
    pub path: Option<Vec<String>>,
}
```

---

## 8. 优先级与阶段矩阵（唯一真相表）

### 8.1 阶段交付

| 阶段 | 工期（1 人全职） | 交付需求 | 关键交付物 |
|---|---|---|---|
| **0** | 2—3 周 | FR-CG-01~05、07；FR-CG-04；FR-GUI-01~06、17；FR-PRJ-01；FR-SIM-03（六种原语的**数据模型**，不接调度） | 可拖拽拼接六种原语、连线、平移缩放、撤销/重做、保存/加载项目 |
| **1 / MVP** | 3—4 周 | FR-SIM-01~03（调度）、05~12；FR-GUI-07（LOD）、08~11、15、16；FR-PRJ-01（完整化 Input 待生效值） | 画布拼的电路可配主时钟与 Input、仿真、连线着色、**波形**、诊断面板、运行中改图 pending |
| **2** | 3—4 周 | FR-CG-08、09；FR-VF-01~03、05、07、09、10；FR-GUI-12、13、18；FR-SIM-13 | 打开 5 个 Verilog 样例渲染并仿真；子模块进入/返回；封装子模块；导入宽度适配 |
| **3** | 4—6 周 | FR-CG-06；FR-PRJ-03、04；FR-VF-06、08（可选） | 导出 Verilog 并图等价回读；版本迁移；行为级语法扩展 |
| **4** | 持续 | FR-SIM-04；FR-GUI-14、19；FR-PRJ-05 | BRAM/DSP 桩、小地图、激励序列、VCD/CSV 导出 |

**合计 12—17 周**（阶段 0—3）。

### 8.2 阶段验收

- **阶段 0**：拼出含六种原语的 4 位计数器，保存为 JSON，重开布局/视口恢复；撤销/重做 100 步可用。
- **阶段 1 / MVP**：计数器配主时钟、toggle Input、运行仿真，连线着色与**波形**正确；组合反馈环触发 delta 超限诊断；多驱动冲突产生 X 并在诊断面板可见；运行中改图自动暂停，应用修改后按 4.6.2 延续状态。
- **阶段 2**：9.1 的 V1—V5 全部正确渲染并仿真；V3 计数器从 0 起跑（FR-VF-09）；V2 隐式扩展通过（FR-VF-10）；解析错误可定位；子模块可进入/返回。
- **阶段 3**：导出 Verilog 经回读与源图**图等价**（9.2）；版本迁移可用。
- **阶段 4**：golden 回归全绿；NFR-03 五项基准达标。

---

## 9. 可判定性附录

### 9.1 Verilog 样例清单（FR-VF-01/02 验收）

| 编号 | 样例 | 覆盖点 | 阶段 |
|---|---|---|---|
| V1 | 半加器（`assign` + 门级原语） | 组合、`assign`、表达式子集 | 2 |
| V2 | 4 位行波进位加法器（门级实例化，含 `a[7:0]=b[3:0]` 隐式扩展） | 层次实例化、**宽度适配** | 2 |
| V3 | 4 位计数器（`always @(posedge clk)` 单条非阻塞赋值，`reg [3:0] q = 0;`） | 最简时序、**初值** | 2 |
| V4 | 8 位移位寄存器（`always @(posedge clk)` 内 `if (rst) ... else ...`） | **复位 if/else 惯用法** | 2 |
| V5 | 两层嵌套：顶层实例化两个子模块 | 层次保留 | 2 |

每样例附 golden 波形（Icarus Verilog 生成，作为参照）。

### 9.2 「图等价」定义（FR-CG-06）

两张 `CircuitGraph` 图等价当且仅当：

- 忽略节点位置、折叠、视口、书签、所有 ID；
- 存在节点双射，保持 `NodeKind`、`PrimitiveParams`、端口名/方向/位宽/类型；
- 存在连线双射，保持端点与位宽；
- 子模块递归满足。

### 9.3 关键 P0 验收的测试方法

| 需求 | 测试方法 |
|---|---|
| FR-CG-07 撤销 100 步 | 脚本化执行 100 次编辑后全部撤销，断言图与初始图等价（9.2） |
| FR-SIM-11 rebuild 失败保留旧网表 | 注入非法图 → rebuild → 断言旧网表仍可 step，诊断含错误 |
| FR-SIM-12 降级实例路径 | 两层嵌套图降级后，断言每个 FlatNode 的 instance_path 与源图一致 |
| FR-VF-09 初值 | V3 golden 波形第 0 周期 `q=0` |
| FR-VF-10 宽度适配 | V2 回读后断言存在宽度适配节点，仿真结果与 Icarus 一致 |
| NFR-03 五项 | `criterion` 基准 + 手动计时脚本，CI 记录基线 |

### 9.4 风险表（编号化）

| 编号 | 风险 | 影响 | 应对 |
|---|---|---|---|
| R-01 | `egui-snarl` 缩放/交互冲突 | 画布体验 | 阶段 0 验证；外层自定义视口变换 |
| R-02 | `sverilogparse` 对 `always` 支持不足 | FR-VF-02 受阻 | 阶段 2 前 spike；备选自写最简 `always` 子集解析 |
| R-03 | 四态 X 与 Icarus 不一致 | 结果争议 | 严格 IEEE 1364；golden 对照 Icarus |
| R-04 | 降级后实例路径错位 | 回显错位 | FR-SIM-12 单测 + golden |
| R-05 | 大规模图渲染卡顿 | 交互 | 阶段 0 视口裁剪；阶段 1 文本缓存 |

### 9.5 自检清单（每次修订必过）

- [ ] MVP 描述只引用 P0 需求。
- [ ] 每个需求 ID 只出现一次于第 8 节矩阵，单一优先级、单一阶段。
- [ ] `verilite-core` 数据模型无任何 GUI 类型（`egui`、`eframe`、`winit` 等）。
- [ ] 9.1 每个样例的语法都在 4.6.4 声明的子集内。
- [ ] 每条 P0 验收标准可判定（有明确阈值、样例或断言方法）。
- [ ] OQ 表全部关闭或标注非阻塞。

---

## 10. 开放问题（已关闭，保留记录）

| 编号 | 决策 | 状态 |
|---|---|---|
| OQ-A | 方案 A：最简 `always` + 复位 `if/else` | **已关闭** |
| OQ-01 | JSON + `version` 字段 | **已关闭** |
| OQ-05 | `egui-snarl` | **已关闭** |
| OQ-06 | 1 人全职，12—17 周，拍板后开工 | **已关闭** |
| OQ-02 | 波形库：`egui_plot` 阶梯线（阶段 1 开工前最终确认实现细节，不阻塞开工） | 待定（非阻塞） |
| OQ-03 | LUT 映射时机：阶段 3 再评估，P0/P1 不做 | 待定（非阻塞） |
| OQ-04 | 行为级 Verilog 范围：阶段 3 再评估 | 待定（非阻塞） |

**开工前置条件已全部满足。**

---

## 11. 需求追溯矩阵（摘要）

| 场景 | 覆盖需求 |
|---|---|
| SC-01 打开 Verilog | FR-VF-01/02/03/07/09/10, FR-CG-09, FR-GUI-01/12, FR-PRJ-02, FR-CG-08 |
| SC-02 拼接并仿真 | FR-CG-01~03/07, FR-SIM-01~03/05~12, FR-GUI-02~04/08~11/16/17 |
| SC-03 修改导入电路 | FR-CG-02/07, FR-GUI-03/04, FR-SIM-11, 4.6.2 |
| SC-04 导出 Verilog | FR-CG-06, FR-PRJ-03, 9.2 |
| SC-05 深入子模块 | FR-CG-05/09, FR-GUI-12/18, FR-VF-03, FR-SIM-12 |
| SC-06 局部细节 | FR-GUI-05/06/07/13/15 |
| SC-07 输入激励 | FR-GUI-10, FR-SIM-03(Clock)/10, FR-SIM-09, 4.6.1 |

---

**一句话总结**：Verilite v0.3 以 `CircuitGraph`（层次化、无 GUI 类型）为唯一真相来源，由 core 的降级产生 `FlatNetlist` 驱动四态事件仿真；OQ-A/01/05/06 已拍板，波形升 P0 进 MVP，位宽与初值规则拆分，子模块接口与封装补齐，每条需求单一优先级单一阶段，第 8 节矩阵为唯一真相表，第 9 节提供可判定样例、测试方法与自检清单。**开工前置条件已全部满足。**