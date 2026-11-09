# Verilite 需求文档

**版本**：v0.2
**状态**：修订草案（含待拍板决策点）
**目标**：在 v0.1 基础上修复可行性漏洞、消除自相矛盾、补齐 P0 缺失项、将验收标准改为可判定。

---

## 0. v0.2 修订说明

本版针对 v0.1 审查意见做了四类修订：

**阻塞级修复**
- 明确时序元件来源：结构化 Verilog 子集扩展支持最简 `always @(posedge clk)`，解决 DFF 无来源问题（见 4.3、OQ-A）。
- 明确层次表示：`CircuitGraph` 保留层次，仿真前展开为平坦网表，视图保留实例路径（见 4.1、4.2、6.3）。

**消除矛盾**
- 保存/加载提升为 P0，与阶段 0 交付一致。
- Const 与复位语义提升为 P0，与属性面板和计数器验收一致。
- P0/P1/P2 与阶段映射统一为单一矩阵（见第 8 节）。
- 定义 MVP（见 1.4）。
- `Logic4` 单 bit 问题：引入 `LogicVec`，`Wire.width` 与 `SimEvent` 携带向量值。
- 补全 `Port`、`PortId`、`PrimitiveParams`、`SubmoduleRef` 定义。
- X/Z 传播改为标准四态真值表，明确 `0 & X = 0`、`1 | X = 1` 等规则。
- 合并 FR-CG-06 与 FR-PRJ-03，导出器归入独立 `verilite-emit` crate。

**补齐 P0 缺失**
- 新增输入激励、时钟与时间模型、撤销/重做、自动布局、运行中编辑语义、诊断面板 GUI。
- 明确未连接输入默认值、位宽不匹配策略、多驱动策略、delta 上限、LUT 位序、DFF 边沿/使能/初值、项目文件版本、UI 语言与主题、许可证合规。

**验收可测**
- NFR-03 改为参考机型 + 分辨率 + 帧时间阈值。
- NFR-01 明确静态链接 CRT、wgpu 后端、单 exe 打包。
- FR-VF-01 列出 5 个样例清单。
- 定义"图等价"关系（忽略布局与节点 ID）。
- OQ 表增加阻塞阶段、决策期限、负责人、状态。

---

## 1. 项目概述

### 1.1 项目定位

Verilite 是一个**运行于 Windows 的、带图形界面的轻量级 FPGA 模拟器**。它以 Verilog 为输入，在积木拼接式可视化画布上呈现电路结构，并支持交互式仿真、信号回显与波形查看。

### 1.2 核心价值主张

| 价值 | 说明 |
|---|---|
| **看得见的电路** | Verilog 解析后直接渲染为可拖拽拼接的积木图 |
| **拼得动的仿真** | 用户在画布上修改电路，修改结果可直接用于仿真 |
| **共享一个模型** | 可视化图、仿真网表、Verilog 导入导出围绕同一个 `CircuitGraph` |
| **无头可测内核** | 仿真内核零 GUI 依赖，可在 CI 中独立验证 |

### 1.3 非目标

- 不做完整 SystemVerilog 行为级综合。
- 不做时序分析、布局布线、比特流生成。
- 不做多时钟域 CDC 分析（多时钟原语支持不等于 CDC 分析）。
- 不追求与 Verilator 等编译型仿真器对标。
- 不做网络协作、云端同步。

### 1.4 MVP 定义

**MVP = 阶段 0 + 阶段 1 的全部 P0 项**，即：

> 用户能在积木画布上拼接含 Input、Output、LUT、DFF、Const 的电路，设置时钟与输入激励，运行仿真并看到连线着色回显与波形；项目可保存与加载。

MVP 验收见第 8 节阶段 1 验收条件。

---

## 2. 术语定义

| 术语 | 定义 |
|---|---|
| **CircuitGraph** | 核心领域模型，层次化，含节点、端口、连线、原语参数、子图引用和布局附属数据 |
| **FlatNetlist** | 仿真前由 CircuitGraph 展开得到的平坦网表，不含子模块节点 |
| **节点（Node）** | 一个积木，对应原语或子模块实例 |
| **端口（Port）** | 节点上的输入/输出接口，有方向、位宽和类型 |
| **连线（Wire）** | 从输出端口到输入端口的连接，仿真语义上是一个信号 |
| **LogicVec** | 位向量，每个 bit 为 `Logic4` |
| **四态逻辑（Logic4）** | `0 / 1 / X / Z` |
| **语义缩放（LOD）** | 按缩放级别显示不同细节 |
| **delta cycle** | 同一仿真时刻内用于收敛组合逻辑的额外求值轮次 |
| **实例路径** | 层次化设计中子模块实例的路径，如 `top.counter.ff0` |
| **主时钟** | 驱动 `step_cycle` 的时钟，由顶层 Clock 原语提供 |

---

## 3. 用户与场景

### 3.1 目标用户

- **学习者**：通过积木拼接理解 FPGA 原语、组合/时序逻辑和信号传播。
- **原型设计者**：用 Verilog 描述小电路，导入后可视化检查、手动调整、快速仿真。
- **教学者**：用可视化画布演示电路结构和仿真行为。

### 3.2 核心使用场景

| 编号 | 场景 | 描述 |
|---|---|---|
| SC-01 | 打开 Verilog 并查看结构 | 打开 `.v` 文件，解析并渲染积木图；含时序元件 |
| SC-02 | 拼接电路并仿真 | 拖出积木、连线、设参数、加时钟与激励，运行观察回显与波形 |
| SC-03 | 修改导入的电路 | 在渲染出的图上增删节点/连线，再仿真验证 |
| SC-04 | 导出为 Verilog | 将拼接好的电路导出为结构化 Verilog |
| SC-05 | 深入子模块 | 双击子模块进入内部图，面包屑返回 |
| SC-06 | 局部细节查看 | 缩放/平移画布，查看端口名、位宽、真值表或 DFF 状态 |
| SC-07 | 输入激励驱动 | 手动切换 Input、配置 Clock 频率、加载激励序列 |

---

## 4. 功能需求

优先级：**P0** = MVP 必须；**P1** = 首个正式版本应具备；**P2** = 后续增强。

### 4.1 CircuitGraph 核心模型

| 编号 | 需求 | 优先级 | 验收标准 |
|---|---|---|---|
| FR-CG-01 | 定义节点、端口、连线、原语参数、子图引用的数据结构 | P0 | 可序列化/反序列化；可构建含子模块的 4 位计数器图 |
| FR-CG-02 | 图编辑 API：增删节点、连接/断开、改参数、移动节点 | P0 | GUI 修改必须走该 API；API 内执行类型检查 |
| FR-CG-03 | 连线类型安全：位宽兼容规则、时钟/复位端口类型匹配 | P0 | 位宽不匹配**拒绝**（P0 不做自动截断/扩展）；错误含端口路径 |
| FR-CG-04 | 布局附属数据：节点位置、折叠状态、视口信息、书签 | P0 | 不参与仿真语义；可持久化 |
| FR-CG-05 | 层次化子模块：Submodule 节点引用子图 ID 与实例名 | P0 | 至少两层嵌套；展开/折叠不影响仿真拓扑 |
| FR-CG-06 | 图 → 结构化 Verilog 导出（归入 `verilite-emit`） | P1 | 导出文件经 `sverilogparse` 回读后与源图**图等价**（见 9.2） |
| FR-CG-07 | 撤销/重做：所有图编辑 API 调用可撤销 | P0 | 至少 100 步历史；撤销后图状态与操作前图等价 |
| FR-CG-08 | 自动布局：Verilog 导入后按拓扑层级生成初始位置 | P0 | 分层布局，Input 在最左、Output 在最右；无节点重叠 |

### 4.2 仿真内核

| 编号 | 需求 | 优先级 | 验收标准 |
|---|---|---|---|
| FR-SIM-01 | 四态逻辑 `Logic4` 与 `LogicVec`，按**标准四态真值表**运算 | P0 | `0 & X = 0`、`1 \| X = 1`、`1 ^ X = X`；真值表写入文档并单元测试覆盖 |
| FR-SIM-02 | 事件驱动 + delta cycle 调度，delta 上限可配置（默认 1000） | P0 | 达上限时报错事件，不崩溃、不死循环 |
| FR-SIM-03 | 原语：LUT、DFF、Input、Output、Const、Clock | P0 | 每个原语有独立单元测试；LUT 输入 0 为最低位索引 |
| FR-SIM-04 | 原语：BRAM、DSP（行为级桩） | P2 | 可实例化，语义在文档明确定义 |
| FR-SIM-05 | 对外接口：`step_cycle`、`step_event`、`query_signal`、`query_waveform`、`rebuild(&graph)` | P0 | 内核零 GUI 依赖；可无头运行 |
| FR-SIM-06 | 信号变化历史环形缓冲区 | P1 | 波形可读取最近 N 个周期；N 可配置 |
| FR-SIM-07 | DFF 语义：边沿（posedge/negedge 可配）、同步/异步复位、使能、初值 | P0 | 与原语参数一致；初值默认 X |
| FR-SIM-08 | 多驱动策略：P0 允许连接但冲突时输出 X 并记录诊断；P1 在编辑期警告 | P0 | 冲突产生 X；诊断事件含冲突源列表 |
| FR-SIM-09 | 未连接输入默认值：Z | P0 | 文档明示；仿真中未连接输入为 Z |
| FR-SIM-10 | 时间模型：单主时钟，`step_cycle` 推进一个主时钟周期；时间单位为周期数 | P0 | 多时钟经多个 Clock 原语在 P1 支持，但 `step_cycle` 只推进主时钟 |
| FR-SIM-11 | 运行中 `rebuild` 语义：运行中修改图自动暂停，用户点"应用修改"后重建 | P0 | 重建失败保留旧网表并报错；重建成功从当前时间继续 |

### 4.3 Verilog 前端

| 编号 | 需求 | 优先级 | 验收标准 |
|---|---|---|---|
| FR-VF-01 | 解析结构化 Verilog：模块声明、实例化、门级原语、`assign` | P0 | 5 个样例（见 9.1）全部通过 |
| FR-VF-02 | 解析最简时序形式：`always @(posedge clk)` 或 `always @(negedge clk)` 内单条非阻塞赋值，映射为 DFF | P0 | 计数器、移位寄存器、带复位 DFF 样例通过；不支持的形式报错而非静默忽略 |
| FR-VF-03 | 层次保留：解析结果为层次化 CircuitGraph，子模块作为 Submodule 节点 | P0 | 两层嵌套样例通过；实例路径可查询 |
| FR-VF-04 | 仿真前展开：CircuitGraph → FlatNetlist，保留实例路径映射 | P0 | 展开后仿真事件携带实例路径，可回显到子图 |
| FR-VF-05 | 映射保留源码位置信息 | P1 | 点击节点可定位源码行 |
| FR-VF-06 | 行为级语法（`if/else`、case、FSM、多语句 always）降级 | P2 | 不阻塞 P0/P1 |
| FR-VF-07 | 解析错误报告：文件、行号、列号、可读消息 | P0 | 错误不崩溃；GUI 诊断面板可见 |
| FR-VF-08 | 厂商原语识别（FDRE、LUT4 等） | P2 | 作为 Yosys 网表输入的补充路径 |

**【待拍板 OQ-A】** 时序元件路线三选一：
- **A（推荐）**：P0 支持 FR-VF-02 最简 `always @(posedge clk)` 形式，厂商原语 P2。
- **B**：P0 仅识别厂商原语（FDRE/LUT4），前置 Yosys 综合，`always` 不支持。
- **C**：P0 仅支持结构化组合逻辑，时序元件只能手工在画布拼接。

推荐 A：解析复杂度可控，直接覆盖计数器/移位寄存器等核心场景，与积木定位一致。

### 4.4 积木画布（GUI）

| 编号 | 需求 | 优先级 | 验收标准 |
|---|---|---|---|
| FR-GUI-01 | 节点渲染：按类型显示形状、端口、位宽、类型图标 | P0 | 六种 P0 原语可区分；端口方向可见 |
| FR-GUI-02 | 调色板：拖拽创建节点 | P0 | 覆盖 P0 原语 |
| FR-GUI-03 | 连线交互：输出端口拖到输入端口 | P0 | 类型不兼容拒绝并高亮 |
| FR-GUI-04 | 属性面板：编辑 LUT 真值表、DFF 复位值/边沿/初值、Const 值、Clock 频率 | P0 | 修改同步图模型；非法值拒绝 |
| FR-GUI-05 | 平移与缩放：滚轮缩放、拖拽平移、双击复位视图 | P0 | 世界/屏幕坐标转换正确；缩放后编辑不错位 |
| FR-GUI-06 | 视口裁剪：只渲染视口内节点和连线 | P0 | NFR-03 场景达标 |
| FR-GUI-07 | 语义缩放（LOD）三档 | P1 | 远：轮廓+信号颜色；中：端口名+位宽；近：真值表+DFF 状态 |
| FR-GUI-08 | 仿真回显：连线按 0/1/X/Z 着色，活跃节点高亮 | P0 | 单步时变化节点/连线有短暂反馈 |
| FR-GUI-09 | 控制栏：单步、运行 N 周期、暂停、复位、应用修改 | P0 | 与内核接口一一对应 |
| FR-GUI-10 | 输入激励面板：Input 手动 toggle、Clock 频率/启停、激励序列加载（P2） | P0（手动与 Clock） | 计数器可被驱动跑起来 |
| FR-GUI-11 | 波形视图：多信号时域波形，支持缩放和平移 | P1 | 选中连线后波形自动聚焦 |
| FR-GUI-12 | 层次导航：双击子模块进入，面包屑返回 | P0 | 至少两层；返回后父图视口恢复 |
| FR-GUI-13 | 聚焦与定位：缩放到适合、搜索节点并跳转 | P1 | 搜索支持名称前缀匹配 |
| FR-GUI-14 | 小地图：全局缩略图 + 当前视口矩形 | P2 | 点击小地图跳转视口 |
| FR-GUI-15 | 节点内联查看：LUT 真值表、DFF 状态、子模块参数 | P1 | 仅中/近 LOD 显示 |
| FR-GUI-16 | 诊断面板：解析错误、仿真事件、多驱动冲突、delta 超限 | P0 | 分级显示；可清空；错误可点击定位 |
| FR-GUI-17 | 撤销/重做快捷键（Ctrl+Z / Ctrl+Y） | P0 | 与 FR-CG-07 一致 |

### 4.5 项目与持久化

| 编号 | 需求 | 优先级 | 验收标准 |
|---|---|---|---|
| FR-PRJ-01 | 保存/加载 Verilite 项目文件（CircuitGraph + 布局 + 视口 + 书签 + 版本号） | P0 | 重开后布局/视口恢复；版本不兼容时提示 |
| FR-PRJ-02 | 打开 Verilog 文件并渲染为积木图 | P0 | 不修改源文件；自动布局生效；可另存为项目 |
| FR-PRJ-03 | 导出结构化 Verilog | P1 | 由 FR-CG-06 覆盖 |
| FR-PRJ-04 | 项目文件版本迁移：`version` 字段，低版本可加载并升级 | P1 | 至少支持 v1 → 当前版本的升级路径 |
| FR-PRJ-05 | 波形导出 VCD/CSV | P2 | 格式合法；时间戳与仿真周期一致 |

---

## 5. 非功能需求

| 编号 | 类别 | 需求 | 验收标准 |
|---|---|---|---|
| NFR-01 | 平台与打包 | Windows 10/11 x64；单 exe 发布；CRT 静态链接；wgpu 后端优先 DX12，回退 Vulkan | 干净 Windows 机器双击可运行；`dumpbin /dependents` 无 VC++ 运行时 DLL |
| NFR-02 | 技术栈 | Rust + eframe/egui；节点图库优先 `egui-snarl`；内核零 GUI 依赖 | `verilite-core`、`verilite-sim` 的 `Cargo.toml` 无 GUI 依赖 |
| NFR-03 | 性能 | 参考机型：i5-12400 / 16GB / 1920×1080；1000 节点、2000 连线图，平移/缩放帧时间 ≤ 16ms | 内置性能基准测试可复现 |
| NFR-04 | 稳定性 | 解析错误、非法连线、仿真异常不崩溃 | 错误走诊断面板；fuzz 测试无 panic |
| NFR-05 | 可测试性 | 内核与前端可无窗口测试 | CI `cargo test` 覆盖核心原语、图编辑 API、展开、解析 |
| NFR-06 | 可维护性 | crate 分层：core / sim / frontend / emit / app / tests | 依赖方向单向 |
| NFR-07 | 可扩展性 | 新增原语不改调度循环 | 原语通过 trait/注册表接入 |
| NFR-08 | 可用性 | 缩放后仍可准确连线/拖拽 | 命中区域按屏幕像素最小半径 8px |
| NFR-09 | 国际化 | UI 语言：中文 + 英文；可切换 | 文案集中在资源文件 |
| NFR-10 | 主题 | 明/暗主题 | 至少两套；可切换 |
| NFR-11 | 许可证合规 | 所有第三方 crate 许可证兼容 MIT/Apache-2.0 双许可 | `cargo deny` 检查通过 |
| NFR-12 | 诊断上限 | 诊断事件环形缓冲默认 10000 条，可配置 | 超限丢弃最旧并计数 |

---

## 6. 架构约束

### 6.1 Crate 划分

```
verilite/
├── verilite-core/       # Logic4/LogicVec, CircuitGraph, 原语模型, 图编辑 API, 布局
├── verilite-sim/        # FlatNetlist, 事件驱动仿真内核, 调度
├── verilite-frontend/   # Verilog 解析 + 映射为 CircuitGraph + 展开为 FlatNetlist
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

**禁止**：`verilite-core` 依赖 GUI 库；`verilite-sim` 依赖 `verilite-frontend`；`verilite-emit` 依赖 `verilite-sim`。

### 6.3 核心不变量

- `CircuitGraph` 是唯一真相来源；GUI 修改必须走图编辑 API。
- `CircuitGraph` **保持层次**；仿真前由 frontend 展开为 `FlatNetlist`。
- 仿真内核只从 `FlatNetlist` 加载，不直接读 Verilog 或 GUI 状态。
- 布局数据与仿真语义分离存储。
- 四态逻辑从第一行代码开始。
- 撤销/重做基于图编辑 API 的命令记录，不绕过 API。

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

运算规则采用**标准四态真值表**：

| `&` | 0 | 1 | X | Z |
|---|---|---|---|---|
| **0** | 0 | 0 | 0 | 0 |
| **1** | 0 | 1 | X | X |
| **X** | 0 | X | X | X |
| **Z** | 0 | X | X | X |

`|`、`^`、`!` 同理按 IEEE 1364 四态表定义，写入 `verilite-core` 文档并由单元测试覆盖。

### 7.2 CircuitGraph（层次化）

```rust
pub struct CircuitGraph {
    pub id: GraphId,
    pub nodes: SlotMap<NodeId, Node>,
    pub wires: SlotMap<WireId, Wire>,
    pub ports: SlotMap<PortId, Port>,
    pub layout: LayoutData,   // 不参与仿真
}

pub struct Node {
    pub kind: NodeKind,
    pub name: String,
    pub ports: SmallVec<[PortId; 8]>,
    pub params: PrimitiveParams,
    pub position: egui::Pos2,  // 由 layout 持有亦可，二选一
}

pub enum NodeKind {
    Input, Output, Const, Lut, Dff, Clock, Bram, Dsp,
    Submodule { graph: GraphId, instance_name: String },
}

pub enum PrimitiveParams {
    None,
    Const(LogicVec),
    Lut { n_inputs: u8, table: Vec<Logic4> },   // 长度 2^n
    Dff { edge: Edge, reset: ResetKind, init: Logic4 },
    Clock { period_cycles: u64, duty: f32 },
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
```

### 7.3 FlatNetlist（仿真用）

```rust
pub struct FlatNetlist {
    pub nodes: SlotMap<FlatNodeId, FlatNode>,
    pub signals: SlotMap<SignalId, Signal>,
    pub drivers: HashMap<SignalId, Vec<FlatNodeId>>,
    pub instance_paths: HashMap<FlatNodeId, Vec<String>>,  // 用于回显
}
```

### 7.4 仿真事件

```rust
pub struct SimEvent {
    pub time: u64,          // 主时钟周期数
    pub signal: SignalId,
    pub old: LogicVec,
    pub new: LogicVec,
    pub kind: EventKind,    // SignalChange, ClockEdge, Reset, Diagnostic
    pub path: Option<Vec<String>>,  // 实例路径，用于层次回显
}

pub struct Diagnostic {
    pub severity: Severity, // Error, Warning, Info
    pub code: DiagCode,     // ParseError, MultiDriver, DeltaLimit, ...
    pub message: String,
    pub source: Option<SourceLoc>,
    pub path: Option<Vec<String>>,
}
```

---

## 8. 优先级与阶段映射矩阵

**唯一真相表**：优先级与阶段必须一致，不再出现"P1 却列在阶段 0 交付"的情况。

| 阶段 | 交付的 P0 需求 | 交付的 P1 需求 |
|---|---|---|
| **阶段 0**（2—3 周） | FR-CG-01~05、07、08；FR-GUI-01~06、09、17；FR-PRJ-01、02；FR-SIM-03（仅 LUT/Input/Output/Const 的模型，不接调度） | — |
| **阶段 1 / MVP**（3—4 周） | FR-SIM-01、02、05、07、08、09、10、11；FR-GUI-08、10、12、16；FR-PRJ-01 完整化 | FR-GUI-07、11、15；FR-SIM-06；FR-PRJ-04 |
| **阶段 2**（3—4 周） | FR-VF-01、02、03、04、07；FR-CG-03 完整化 | FR-VF-05；FR-GUI-13 |
| **阶段 3**（4—6 周） | — | FR-CG-06；FR-PRJ-03；FR-VF-08 可选 |
| **阶段 4**（持续） | — | FR-SIM-04、FR-GUI-14、FR-PRJ-05（均 P2） |

### 阶段验收标准

**阶段 0**：用户能在画布上拼出含 Input、Output、LUT、DFF、Const 的 4 位计数器，保存为项目文件，重新打开后布局与视口恢复；撤销/重做 100 步可用。

**阶段 1 / MVP**：阶段 0 的计数器可配置 Clock、手动 toggle Input、运行仿真，连线着色与波形正确；组合反馈环触发 delta 超限诊断；多驱动冲突产生 X 并在诊断面板可见；运行中改图自动暂停，应用修改后重建成功。

**阶段 2**：9.1 的 5 个 Verilog 样例全部正确渲染并仿真；含 `always @(posedge clk)` 的计数器样例通过；解析错误在诊断面板可定位；展开后仿真事件可回显到子图。

**阶段 3**：导出 Verilog 经回读与源图**图等价**；两层子模块可进入/返回；搜索可定位节点。

**阶段 4**：golden 回归集全部通过；NFR-03 性能基准达标。

---

## 9. 可判定性附录

### 9.1 FR-VF-01 的 5 个手写样例

| 编号 | 样例 | 覆盖点 |
|---|---|---|
| V1 | 半加器（`assign` + 门级原语） | 组合逻辑、`assign` |
| V2 | 4 位行波进位加法器（门级实例化） | 层次实例化、位宽 |
| V3 | 4 位计数器（`always @(posedge clk)` 单条非阻塞赋值） | FR-VF-02 最简时序 |
| V4 | 带同步复位的 8 位移位寄存器 | 复位语义、位宽 |
| V5 | 两层嵌套：顶层实例化两个子模块 | FR-VF-03 层次保留 |

每个样例附带期望波形，作为 golden 测试。

### 9.2 "图等价"定义（FR-CG-06）

两张 `CircuitGraph` **图等价**当且仅当：

- 忽略节点位置、折叠状态、视口、书签、节点 ID、连线 ID；
- 存在节点双射，保持 `NodeKind`、`PrimitiveParams`、端口名/方向/位宽/类型；
- 存在连线双射，保持端点对应关系与位宽；
- 子模块递归满足上述条件。

布局与 ID 差异不影响等价判定。

---

## 10. 风险与依赖

| 风险 | 影响 | 应对 |
|---|---|---|
| `egui-snarl` 缩放/交互冲突 | 画布体验受限 | 阶段 0 验证；外层自定义视口变换与事件拦截 |
| `sverilogparse` 对 `always` 支持不足 | FR-VF-02 受阻 | 阶段 2 前做 spike；备选自写最简 `always` 子集解析；OQ-A 方案 B 作为兜底 |
| 四态 X 传播与参考工具不一致 | 仿真结果争议 | 严格按 IEEE 1364 真值表；golden 对照 Icarus Verilog |
| 层次图与平坦网表不一致 | 回显错位 | FR-VF-04 展开时建立实例路径映射；golden 测试断言 |
| 大规模图渲染性能 | 交互卡顿 | 阶段 0 视口裁剪；阶段 1 文本缓存；阶段 4 布局优化 |

---

## 11. 开放问题（带决策元数据）

| 编号 | 问题 | 备选 | 阻塞阶段 | 决策期限 | 负责人 | 状态 |
|---|---|---|---|---|---|---|
| **OQ-A** | Verilog 时序元件路线 | A 最简 `always`（推荐）/ B 厂商原语 + Yosys / C 仅手工拼 | 阶段 2 | 阶段 0 结束前 | 项目负责人 | **待拍板** |
| OQ-01 | 项目文件格式 | JSON / RON / 自定义二进制 | 阶段 0 | 阶段 0 开工前 | 项目负责人 | 待定 |
| OQ-02 | 波形库 | `egui_plot` 阶梯线 / `liveplot` / 自绘 | 阶段 1 | 阶段 1 开工前 | 项目负责人 | 待定 |
| OQ-03 | LUT 映射时机 | 前端映射 / 手工 / 外部 Yosys | 阶段 3 | 阶段 2 结束前 | 项目负责人 | 待定 |
| OQ-04 | 行为级 Verilog 范围 | 仅组合 `always` / 含 FSM / 暂不支持 | 阶段 3+ | 阶段 3 开工前 | 项目负责人 | 待定 |
| OQ-05 | 节点图库最终选型 | `egui-snarl`（推荐）/ `egui_node_graph2` / 自研 | 阶段 0 | 阶段 0 开工前 | 项目负责人 | 待定 |
| OQ-06 | 阶段工期的人力假设与起止日期 | — | 全部 | 阶段 0 开工前 | 项目负责人 | 待定 |

**开工前置条件**：OQ-A、OQ-01、OQ-05、OQ-06 必须在阶段 0 开工前关闭。

---

## 12. 需求追溯矩阵（摘要）

| 场景 | 覆盖需求 |
|---|---|
| SC-01 打开 Verilog 查看 | FR-VF-01/02/03/07, FR-CG-05, FR-GUI-01/12, FR-PRJ-02, FR-CG-08 |
| SC-02 拼接并仿真 | FR-CG-01~03/07, FR-SIM-01~03/05/07~11, FR-GUI-02~04/08/09/10/16/17 |
| SC-03 修改导入电路 | FR-CG-02/07, FR-GUI-03/04, FR-SIM-11 |
| SC-04 导出 Verilog | FR-CG-06, FR-PRJ-03, 9.2 |
| SC-05 深入子模块 | FR-CG-05, FR-GUI-12, FR-VF-03/04 |
| SC-06 局部细节 | FR-GUI-05/06/07/13/15 |
| SC-07 输入激励 | FR-GUI-10, FR-SIM-03(Clock)/10, FR-SIM-09 |

---

**一句话总结**：Verilite v0.2 以 `CircuitGraph`（层次化）为唯一真相来源，经 `FlatNetlist` 展开后驱动四态事件仿真；结构化 Verilog 扩展最简 `always @(posedge clk)` 解决时序元件来源；优先级与阶段合并为单一矩阵并定义 MVP；补齐激励、时钟、撤销、自动布局、运行中编辑、诊断面板等 P0 缺口；验收标准改为可判定。**开工前需拍板 OQ-A（时序元件路线）、OQ-01（文件格式）、OQ-05（节点图库）、OQ-06（人力与工期）。**