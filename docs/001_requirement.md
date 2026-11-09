# Verilite 需求文档

**版本**：v0.1（初始需求基线）
**状态**：草案
**目标**：定义 Verilite 的功能边界、非功能约束与分阶段交付标准，作为后续设计与实现的依据。

---

## 1. 项目概述

### 1.1 项目定位

Verilite 是一个**运行于 Windows 的、带图形界面的轻量级 FPGA 模拟器**。它以 Verilog 为输入，在积木拼接式可视化画布上呈现电路结构，并支持交互式仿真、信号回显与波形查看。

### 1.2 核心价值主张

| 价值 | 说明 |
|---|---|
| **看得见的电路** | Verilog 解析后直接渲染为可拖拽拼接的积木图，而非黑盒文本 |
| **拼得动的仿真** | 用户在画布上修改电路，修改结果可直接用于仿真 |
| **共享一个模型** | 可视化图、仿真网表、Verilog 导入导出围绕同一个 `CircuitGraph` |
| **无头可测内核** | 仿真内核零 GUI 依赖，可在 CI 中独立验证 |

### 1.3 非目标（明确不做）

- 不做完整 SystemVerilog 行为级综合（第一阶段仅结构化 Verilog 子集）。
- 不做时序分析、布局布线、比特流生成。
- 不做多时钟域 CDC 分析。
- 不做商用级性能（不追求与 Verilator 等编译型仿真器对标）。
- 不做网络协作、云端同步。

---

## 2. 术语定义

| 术语 | 定义 |
|---|---|
| **CircuitGraph** | Verilite 的核心领域模型，由节点、端口、连线、原语参数和布局附属数据构成 |
| **节点（Node）** | 一个积木，对应一个 FPGA 原语或子模块 |
| **端口（Port）** | 节点上的输入/输出接口，有方向、位宽和类型 |
| **连线（Wire）** | 从输出端口到输入端口的连接，仿真语义上是一个信号 |
| **原语（Primitive）** | LUT、DFF、BRAM、DSP、Const、Input、Output 等基础积木 |
| **四态逻辑（Logic4）** | `0 / 1 / X / Z` 四种逻辑值 |
| **语义缩放（LOD）** | 根据缩放级别显示不同细节层次的能力 |
| **delta cycle** | 同一仿真时刻内用于收敛组合逻辑的额外求值轮次 |

---

## 3. 用户与场景

### 3.1 目标用户

- **学习者**：通过积木拼接理解 FPGA 原语、组合/时序逻辑和信号传播。
- **原型设计者**：用 Verilog 描述小电路，导入后在画布上可视化检查、手动调整、快速仿真。
- **教学者**：用可视化画布演示电路结构和仿真行为。

### 3.2 核心使用场景

| 编号 | 场景 | 描述 |
|---|---|---|
| SC-01 | 打开 Verilog 并查看结构 | 用户打开 `.v` 文件，Verilite 解析并在画布上渲染积木图 |
| SC-02 | 拼接电路并仿真 | 用户从调色板拖出积木、连线、设置参数，点击运行后观察信号回显和波形 |
| SC-03 | 修改导入的电路 | 用户在 Verilog 渲染出的图上增删节点/连线，再仿真验证 |
| SC-04 | 导出为 Verilog | 用户将拼接好的电路导出为结构化 Verilog |
| SC-05 | 深入子模块 | 用户双击子模块进入内部图，用面包屑返回父图 |
| SC-06 | 局部细节查看 | 用户缩放/平移画布，查看密集区域的端口名、位宽、真值表或 DFF 状态 |

---

## 4. 功能需求

需求优先级：**P0** = 首版必须；**P1** = 首个可用版本应具备；**P2** = 后续增强。

### 4.1 CircuitGraph 核心模型

| 编号 | 需求 | 优先级 | 验收标准 |
|---|---|---|---|
| FR-CG-01 | 定义节点、端口、连线、原语参数的数据结构 | P0 | 可序列化/反序列化；可在内存中构建一个 4 位计数器图 |
| FR-CG-02 | 提供图编辑 API：增删节点、连接/断开连线、修改参数 | P0 | 所有 GUI 修改必须通过该 API；API 内执行类型检查 |
| FR-CG-03 | 连线类型安全：位宽兼容、时钟/复位端口类型匹配 | P0 | 不兼容连线被拒绝并返回明确错误 |
| FR-CG-04 | 布局附属数据：节点位置、折叠状态、视口信息 | P0 | 布局数据不参与仿真语义；可持久化到项目文件 |
| FR-CG-05 | 层次化子模块：节点可引用另一个 CircuitGraph | P1 | 支持至少两层嵌套；展开/折叠不影响仿真拓扑 |
| FR-CG-06 | 图 → 结构化 Verilog 导出 | P1 | 导出的 Verilog 可被 `sverilogparse` 重新解析为等价图 |

### 4.2 仿真内核

| 编号 | 需求 | 优先级 | 验收标准 |
|---|---|---|---|
| FR-SIM-01 | 四态逻辑 `Logic4 { Zero, One, X, Z }` 及运算规则 | P0 | 保守传播：任一输入为 X/Z 时组合输出为 X（可配置例外） |
| FR-SIM-02 | 事件驱动 + delta cycle 调度 | P0 | 组合反馈环在达到 delta 上限时报告错误而非死循环 |
| FR-SIM-03 | 原语：LUT、DFF、Input、Output、Const | P0 | 每个原语有独立单元测试 |
| FR-SIM-04 | 原语：BRAM、DSP（行为级桩） | P2 | 可实例化并参与仿真，语义在文档中明确定义 |
| FR-SIM-05 | 对外接口：`step_cycle`、`step_event`、`query_signal`、`query_waveform`、`rebuild(&graph)` | P0 | 内核零 GUI 依赖；可在无窗口环境运行 |
| FR-SIM-06 | 信号变化历史环形缓冲区 | P1 | 波形视图可读取最近 N 个周期的变化 |
| FR-SIM-07 | 复位语义：同步/异步复位可配置 | P1 | 复位行为与原语参数一致 |
| FR-SIM-08 | 多驱动冲突检测与 Z 解析 | P1 | 冲突时产生 X 并记录诊断事件 |

### 4.3 Verilog 前端

| 编号 | 需求 | 优先级 | 验收标准 |
|---|---|---|---|
| FR-VF-01 | 解析结构化 Verilog：模块声明、实例化、门级原语、`assign` | P0 | 用至少 5 个手写 Verilog 样例验证 |
| FR-VF-02 | 模块展开：实例化、参数替换 | P0 | 层次化设计展开为平坦的 `CircuitGraph` |
| FR-VF-03 | 映射为 CircuitGraph，并保留可追溯的源码位置信息 | P1 | 点击节点可定位到 Verilog 源码行（或反之） |
| FR-VF-04 | 行为级语法（`always`、`if/else`、FSM）降级 | P2 | 降级为 LUT/DFF 网表或行为原语；不阻塞 P0/P1 |
| FR-VF-05 | 解析错误报告：文件、行号、列号、可读消息 | P0 | 错误不导致崩溃；GUI 中可查看 |

### 4.4 积木画布（GUI）

| 编号 | 需求 | 优先级 | 验收标准 |
|---|---|---|---|
| FR-GUI-01 | 节点渲染：按类型显示形状、端口、位宽、类型图标 | P0 | Input/Output/LUT/DFF 可区分；端口方向可见 |
| FR-GUI-02 | 调色板：拖拽创建节点 | P0 | 至少支持 P0 原语 |
| FR-GUI-03 | 连线交互：从输出端口拖到输入端口 | P0 | 类型不兼容时拒绝并高亮提示 |
| FR-GUI-04 | 节点选择与属性面板：编辑 LUT 真值表、DFF 复位值、常量值 | P0 | 修改后图模型同步更新 |
| FR-GUI-05 | 平移与缩放：滚轮缩放、拖拽平移、双击复位视图 | P0 | 世界坐标与屏幕坐标转换正确；缩放后编辑不错位 |
| FR-GUI-06 | 视口裁剪：只渲染视口内节点和连线 | P0 | 大图缩放/平移无明显卡顿 |
| FR-GUI-07 | 语义缩放（LOD）三档：远/中/近 | P1 | 远：轮廓+信号颜色；中：端口名+位宽；近：真值表+DFF 状态 |
| FR-GUI-08 | 仿真回显：连线按 0/1/X/Z 着色，活跃节点高亮 | P0 | 单步时变化节点/连线有短暂视觉反馈 |
| FR-GUI-09 | 控制栏：单步、运行 N 周期、暂停、复位 | P0 | 控制与内核接口一一对应 |
| FR-GUI-10 | 波形视图：多信号时域波形，支持缩放和平移 | P1 | 选中连线后波形自动聚焦 |
| FR-GUI-11 | 层次导航：双击子模块进入，面包屑返回 | P1 | 至少支持两层；返回后父图视口恢复 |
| FR-GUI-12 | 聚焦与定位：缩放到适合、搜索节点并跳转 | P1 | 搜索支持名称前缀匹配 |
| FR-GUI-13 | 小地图：全局缩略图 + 当前视口矩形 | P2 | 点击小地图可跳转视口 |
| FR-GUI-14 | 节点内联查看：LUT 真值表、DFF 状态、子模块参数 | P1 | 仅在中/近 LOD 显示 |

### 4.5 项目与持久化

| 编号 | 需求 | 优先级 | 验收标准 |
|---|---|---|---|
| FR-PRJ-01 | 保存/加载 Verilite 项目文件（含 CircuitGraph + 布局 + 视口） | P1 | 重新打开后布局和视口恢复 |
| FR-PRJ-02 | 打开 Verilog 文件并渲染为积木图 | P0 | 不修改源文件；图可另存为 Verilite 项目 |
| FR-PRJ-03 | 导出结构化 Verilog | P1 | 导出文件通过 `sverilogparse` 回读验证 |

---

## 5. 非功能需求

| 编号 | 类别 | 需求 | 验收标准 |
|---|---|---|---|
| NFR-01 | 平台 | Windows 10/11 原生运行 | 提供可执行文件；无额外运行时依赖 |
| NFR-02 | 技术栈 | Rust + eframe/egui；节点图库优先 `egui-snarl` | 内核 crate 零 GUI 依赖 |
| NFR-03 | 性能 | 1000 节点 / 2000 连线的图，平移缩放保持交互流畅 | 视口裁剪生效；无明显掉帧 |
| NFR-04 | 稳定性 | 解析错误、非法连线、仿真异常不导致崩溃 | 错误以 GUI 提示或日志呈现 |
| NFR-05 | 可测试性 | 内核与前端可在无窗口环境运行测试 | CI 中 `cargo test` 覆盖核心原语和图编辑 API |
| NFR-06 | 可维护性 | crate 分层：core / sim / frontend / app / tests | 依赖方向单向，core 不依赖其他内部 crate |
| NFR-07 | 可扩展性 | 新增原语类型不需要修改仿真调度循环 | 原语通过 trait 或注册表接入 |
| NFR-08 | 可用性 | 缩放后仍可准确连线/拖拽 | 命中区域按屏幕像素设置最小半径 |

---

## 6. 架构约束

### 6.1 Crate 划分

```
verilite/
├── verilite-core/       # Logic4, CircuitGraph, 原语模型, 图编辑 API
├── verilite-sim/        # 事件驱动仿真内核
├── verilite-frontend/   # Verilog 解析 + 映射为 CircuitGraph
├── verilite-app/        # egui + eframe GUI, 节点画布, 波形
└── verilite-tests/      # golden 电路, 波形回归
```

### 6.2 依赖方向

```
verilite-app → verilite-frontend → verilite-core
verilite-app → verilite-sim      → verilite-core
verilite-tests → 全部
```

**禁止**：`verilite-core` 依赖 `egui`、`eframe` 或任何 GUI 库；`verilite-sim` 依赖 `verilite-frontend`。

### 6.3 核心不变量

- `CircuitGraph` 是唯一真相来源；GUI 修改必须走图编辑 API。
- 仿真内核只从 `CircuitGraph` 加载，不直接读 Verilog 或 GUI 状态。
- 布局数据与仿真语义分离存储。
- 四态逻辑从第一行代码开始，不后补。

---

## 7. 数据模型要点

### 7.1 Logic4

```rust
pub enum Logic4 { Zero, One, X, Z }
```

需定义 `&`、`|`、`^`、`!` 等运算的四态真值表，并明确 X/Z 传播策略。

### 7.2 CircuitGraph

```rust
pub struct CircuitGraph {
    pub nodes: SlotMap<NodeId, Node>,
    pub wires: SlotMap<WireId, Wire>,
    pub layout: LayoutData,   // 不参与仿真
}

pub struct Node {
    pub kind: PrimitiveKind,  // Lut, Dff, Input, Output, Const, Submodule
    pub ports: Vec<Port>,
    pub params: PrimitiveParams,
}

pub struct Wire {
    pub from: (NodeId, PortId),
    pub to: (NodeId, PortId),
    pub width: u32,
}
```

### 7.3 仿真事件

```rust
pub struct SimEvent {
    pub time: u64,
    pub signal: WireId,
    pub old: Logic4,
    pub new: Logic4,
    pub kind: EventKind,  // SignalChange, ClockEdge, Reset, ...
}
```

---

## 8. 分阶段交付

### 阶段 0：CircuitGraph + 最小积木画布（2—3 周）

**交付物**：可拖拽创建 Input/Output/LUT/DFF、连线、平移缩放、保存/加载项目的画布；不接仿真。

**验收**：用户能在画布上拼出 4 位计数器并保存为项目文件。

### 阶段 1：仿真内核接入 + 波形（2—3 周）

**交付物**：四态事件驱动内核；`rebuild(&graph)`；单步/运行控制；信号回显；波形视图；LOD 第一版。

**验收**：阶段 0 拼出的计数器可直接仿真，波形正确；组合反馈环报错不崩溃。

### 阶段 2：结构化 Verilog 输入 → 积木渲染（3—4 周）

**交付物**：`sverilogparse` 集成；结构化 Verilog 解析、展开、映射为 `CircuitGraph`；打开 `.v` 文件自动渲染；解析错误 GUI 提示。

**验收**：至少 5 个手写 Verilog 样例正确渲染并仿真；错误文件不崩溃。

### 阶段 3：图 → Verilog 导出 + 层次化 + 更丰富原语（4—6 周）

**交付物**：`CircuitGraph` → 结构化 Verilog 导出；子模块双层嵌套与面包屑导航；Const、BRAM/DSP 桩；聚焦/搜索/缩放到适合。

**验收**：导出 Verilog 可被回读为等价图；子模块仿真正确；搜索可定位节点。

### 阶段 4：打磨与验证（持续）

**交付物**：golden 电路回归集；多驱动/X 传播/复位语义完善；小地图；性能优化。

**验收**：回归集全部通过；1000 节点图交互流畅。

---

## 9. 风险与依赖

| 风险 | 影响 | 应对 |
|---|---|---|
| `egui-snarl` 缩放/交互与需求冲突 | 画布体验受限 | 阶段 0 即验证；必要时在外层自定义视口变换和事件拦截 |
| `sverilogparse` 覆盖范围不足 | 阶段 2 延期 | 限定结构化子集；备选 `oak-verilog`；可先用 Yosys 输出网表 |
| 四态 X 传播语义争议 | 仿真结果与参考工具不一致 | 文档明确保守策略；golden 测试与 Icarus Verilog 对照 |
| 积木界面与仿真语义脱节 | 修改图后仿真不一致 | 强制走图编辑 API；`rebuild` 后做图-网表一致性检查 |
| 大规模图渲染性能 | 交互卡顿 | 阶段 0 做视口裁剪；阶段 1 做文本缓存；阶段 4 做布局优化 |

---

## 10. 开放问题（待决策）

| 编号 | 问题 | 备选方案 |
|---|---|---|
| OQ-01 | 项目文件格式 | JSON（可读） / RON / 自定义二进制 |
| OQ-02 | 波形库选择 | `egui_plot` 阶梯线 / `liveplot` / 自绘 `Painter` |
| OQ-03 | LUT 映射时机 | 前端映射 / 用户手动 / 外部 Yosys |
| OQ-04 | 行为级 Verilog 支持范围 | 仅 `always` 组合/时序 / 含 FSM 推断 / 暂不支持 |
| OQ-05 | 节点图库最终选型 | `egui-snarl` / `egui_node_graph2` / 自研轻量画布 |

---

## 11. 需求追溯矩阵（摘要）

| 场景 | 覆盖需求 |
|---|---|
| SC-01 打开 Verilog 查看 | FR-VF-01/02/03, FR-GUI-01, FR-PRJ-02 |
| SC-02 拼接并仿真 | FR-CG-01/02/03, FR-SIM-01/02/03/05, FR-GUI-02/03/08/09 |
| SC-03 修改导入电路 | FR-CG-02, FR-GUI-03/04, FR-SIM-05 |
| SC-04 导出 Verilog | FR-CG-06, FR-PRJ-03 |
| SC-05 深入子模块 | FR-CG-05, FR-GUI-11 |
| SC-06 局部细节 | FR-GUI-05/06/07/12/14 |

---

**一句话总结**：Verilite v0.1 以 `CircuitGraph` 为唯一真相来源，以结构化 Verilog 为输入、积木拼接为编辑界面、四态事件驱动为仿真内核，按“画布 → 仿真 → Verilog 导入 → 导出与层次化”四阶段交付，内核全程零 GUI 依赖、可无头测试。