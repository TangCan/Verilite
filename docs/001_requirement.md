# Verilite 需求文档

**版本**：v0.5
**状态**：开工基线（OQ 全部拍板，§9.5 自检通过）
**目标**：在 v0.4 基础上修复 Reset/Enable 源缺失、门级原语映射、`!`/`~` 混淆、时间表示不一致、等价定义矛盾、ID 复用等问题，作为写第一行代码的唯一依据。

---

## 0. v0.5 修订说明

### 0.1 关键决策（决策记录）

| 编号 | 决策 | 理由 |
|---|---|---|
| **OQ-07（新增，拍板）** | **运算节点仿真语义分批**：P0 核心运算 11 种（Add、Sub、And、Or、Xor、Not、LogicNot、Mux、Slice、Concat、Resize）；P1 其余 9 种（Mul、Shl、Shr、Eq、Neq、Lt、Le、Gt、Ge） | 26 种全 P0 工期估算偏紧；计数器 MVP 只需 Add；阶段 0 只定义数据结构，渲染/调色板分批 |
| **OQ-08（新增，拍板）** | **LUT 映射不做**：导入产生结构级运算图，LUT 只能手工拼 | 运算节点组已覆盖表达式映射；LUT 映射排 P2 之后 |
| **Reset/Enable 源** | 新增 `NodeKind::Reset { active_low }` 与 `NodeKind::Enable`，与 Clock 对称 | 修复 v0.4 的「引用了但不存在」 |
| **门级原语** | `nand/nor/xnor` 降级为 `Not(And/Or/Xor(...))`；`buf` 降级为直连；**导出器不做节点合并** | 保证降级与导出互逆（9.2） |
| **`!` 与 `~`** | `!` 映射为新增 `NodeKind::LogicNot`（输出 1 bit）；`~` 映射为 `Not`（按位同宽） | 修复 v0.4 的语义错误 |
| **「仅观察」限定** | Clock/Reset/Enable → Data **仅当目标为 Output 节点**时合法 | 修复 7.5 的语义漏洞 |
| **位宽回传** | Add/Sub/Mul 以赋值目标位宽为准，前端插入 Resize 适配输入 | 修复 `assign c[8:0] = a[7:0] + b[7:0]` 丢进位 |
| **时间表示** | `time: u64` 统一为 **tick**；新增 `cycle: Option<u64>`；P0 主时钟 `period_cycles = 1` | 修复半周期与无主时钟图时间轴不一致 |
| **ID 持久化** | ID 单调递增、**永不复用**；`name_index` 为派生索引，不序列化 | 修复 SlotMap 复用导致的 ID 漂移 |
| **等价拆分** | **图等价**（结构等价，忽略名称/ID/布局）与**严格等价**（含名称/ID，撤销用） | 修复 9.2 自相矛盾 |
| **工期** | **13.5—18 周**（阶段 0—3） | 修正算术 |

### 0.2 阻塞级修复

- `NodeKind` 补 `Reset`、`Enable`、`LogicNot`（见 7.2）。
- `PortKind` 产出规则表（见 7.5.1），明确每个 NodeKind 产生哪些 PortKind 输出。
- `nand/nor/xnor/buf` 降级规则与「导出不合并」不变量（见 4.6.8）。
- `!`/`~` 拆分（4.6.4、7.2）。
- 7.5 矩阵「仅观察」限定目标为 Output（7.5.2）。
- 4.6.4 位宽回传规则。
- 4.6.6 复位执行序列。
- 4.6.7 时间统一为 tick，`cycle: Option<u64>`。
- 9.2 拆分图等价与严格等价。
- FR-CG-11 ID 单调不复用；`name_index` 标注不序列化。
- FR-CG-02 级联删除语义。
- B1—B5 引用一致。
- 工期算术修正为 13.5—18 周。
- `SubmoduleRef.instance_name` 删除，实例路径由 `Node.name` 链构成。
- 自检清单新增「附录编号与引用一致」「PortKind 产出方定义」「导出与降级互逆」三条。

### 0.3 范围风险应对

- 运算节点分批（OQ-07）：P0 核心 11 种，P1 其余 9 种。
- LUT 映射不做（OQ-08），定位为「结构级运算图模拟器」。
- 阶段 0 只定义 20 种 P0 NodeKind 的数据结构；渲染/图标/调色板只实现 P0 核心 11 种运算 + 6 基础 + 2 源 + 1 子模块 = 20 种中，P1 的 9 种在阶段 1 后段补渲染。

---

## 1. 项目概述

### 1.1 定位

Verilite 是一个**运行于 Windows 的、带图形界面的轻量级 FPGA 结构级模拟器**。以 Verilog 为输入，在积木拼接式画布上呈现**结构级运算图**（非 LUT 网表），支持交互式仿真、信号回显与波形查看。

### 1.2 核心价值主张

| 价值 | 说明 |
|---|---|
| 看得见的电路 | Verilog 解析后渲染为可拖拽拼接的结构级积木图 |
| 拼得动的仿真 | 画布上修改电路，修改结果可直接用于仿真 |
| 共享一个模型 | 可视化图、仿真网表、导入导出围绕同一个 `CircuitGraph` |
| 无头可测内核 | 仿真内核零 GUI 依赖，CI 可独立验证 |

### 1.3 非目标

- 不做完整 SystemVerilog 行为级综合。
- 不做时序分析、布局布线、比特流生成。
- 不做多时钟域 CDC 分析。
- 不追求与 Verilator 等编译型仿真器对标。
- 不做网络协作、云端同步。
- **不做 LUT 映射**：导入产生结构级运算图，LUT 只能手工拼（OQ-08）。

### 1.4 MVP 定义

**MVP = 阶段 0 + 阶段 1 的全部 P0 项**：

> 用户能在画布上拼接含 Input、Output、Const、Clock、Reset、Enable、DFF、LUT 及 **11 种 P0 核心运算节点**的电路；配置主时钟与输入激励；运行仿真并看到连线着色回显与**波形**；项目可保存/加载/撤销。**不含** Verilog 导入、子模块导航、导出、P1 运算节点（Mul/Shl/Shr/比较）。

---

## 2. 术语

| 术语 | 定义 |
|---|---|
| **CircuitGraph** | 核心领域模型，层次化，含节点、端口、连线、原语参数、子图引用和布局附属数据 |
| **FlatNetlist** | 由 CircuitGraph 降级得到的平坦网表，仿真内核唯一输入 |
| **P0 核心运算节点** | Add、Sub、And、Or、Xor、Not、LogicNot、Mux、Slice、Concat、Resize（11 种） |
| **P1 运算节点** | Mul、Shl、Shr、Eq、Neq、Lt、Le、Gt、Ge（9 种） |
| **LogicVec** | 位向量，每 bit 为 `Logic4` |
| **四态逻辑（Logic4）** | `0 / 1 / X / Z` |
| **tick** | 内部最小时间单位；P0 主时钟 1 周期 = 2 tick |
| **主时钟** | 驱动 `step_cycle` 的时钟，P0 由顶层唯一 `primary: true` 的 Clock 提供 |
| **实例路径** | 子模块实例路径，如 `top.counter.ff0`；顶层为 `[]` |
| **图等价** | 结构等价，忽略名称/ID/布局（9.2.1） |
| **严格等价** | 含名称与 ID 的等价（9.2.2，撤销用） |

---

## 3. 用户与场景

| 编号 | 场景 | 描述 |
|---|---|---|
| SC-01 | 打开 Verilog 查看 | 打开 `.v`，解析并渲染结构级积木图（含时钟/复位源） |
| SC-02 | 拼接并仿真 | 拖积木、连线、设参数、配时钟与激励、运行、看回显与波形 |
| SC-03 | 修改导入电路 | 在渲染图上增删节点/连线，再仿真 |
| SC-04 | 导出 Verilog | 将拼接电路导出为结构化 Verilog |
| SC-05 | 深入子模块 | 双击子模块进入，面包屑返回 |
| SC-06 | 局部细节 | 缩放/平移查看端口名、位宽、真值表、DFF 状态 |
| SC-07 | 输入激励驱动 | 手动 toggle Input、配置 Clock、加载激励序列 |
| SC-08 | 纯组合电路调试 | 无 Clock 时拼接 `Input → 运算节点 → Output` 并观察输出 |

---

## 4. 功能需求

### 4.1 CircuitGraph 核心模型

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-CG-01 | 定义 Node/Port/Wire/PrimitiveParams/SubmoduleRef/LayoutData | P0 | 0 | JSON 序列化/反序列化；可构建含子模块的 4 位计数器图 |
| FR-CG-02 | 图编辑 API：增删节点、连接/断开、改参数、移动节点；**级联删除**（删节点级联删端口、连线、LayoutData、name_index；删子模块级联删子图或提示） | P0 | 0 | GUI 修改走 API；级联删除有单测 |
| FR-CG-03 | 画布连线位宽严格相等，不兼容拒绝 | P0 | 0 | 错误含端口路径 |
| FR-CG-04 | LayoutData：位置、折叠、视口、书签；位置只由 LayoutData 持有 | P0 | 0 | 坐标 `[f32; 2]`；不参与仿真语义 |
| FR-CG-05 | 层次化子模块：`SubmoduleRef { graph, instance_name }`；实例路径由 `Node.name` 链构成 | P0 | 0 | 两层嵌套；接口映射正确 |
| FR-CG-06 | 图 → 结构化 Verilog 导出（`verilite-emit`） | P1 | 3 | 导出经回读与源图**图等价**（9.2.1） |
| FR-CG-07 | 撤销/重做：所有图编辑 API 可撤销 | P0 | 0 | 100 步；撤销后**严格等价**（9.2.2） |
| FR-CG-08 | 自动布局：导入后按拓扑层级生成初始位置 | P0 | 2 | 分层，Input 最左、Output 最右 |
| FR-CG-09 | 子模块接口映射：模块 `input/output` ↔ Submodule 端口 | P0 | 0 | 端口名/方向/位宽一一对应 |
| FR-CG-10 | 类型兼容矩阵（PortKind） | P0 | 0 | 7.5 矩阵；API 与 GUI 一致 |
| FR-CG-11 | **ID 稳定性**：NodeId/WireId/PortId 为持久化 `u64`，**单调递增、永不复用**；`Node.name` 同图内唯一；`name_index` 为派生索引不序列化 | P0 | 0 | 保存/加载后 ID 不漂移；改名提示丢状态 |

### 4.2 仿真内核

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-SIM-01 | `Logic4`/`LogicVec`，IEEE 1364 四态真值表 | P0 | 1 | `0 & X = 0`、`1 \| X = 1`；单测覆盖 |
| FR-SIM-02 | 事件驱动 + delta cycle，上限可配（默认 1000） | P0 | 1 | 达上限报错，不崩溃 |
| FR-SIM-03 | 原语：LUT、DFF、Input、Output、Const、Clock、**Reset、Enable** 及 **P0 核心 11 种运算节点** | P0 | 1 | 每原语单测；位宽规则见 4.6.4 |
| FR-SIM-04 | 原语：BRAM、DSP | P2 | 4 | 行为级桩 |
| FR-SIM-05 | 接口：`step_cycle`、`step_event`、`step_delta`、`query_signal`、`query_waveform`、`rebuild(&FlatNetlist)` | P0 | 1 | 零 GUI 依赖 |
| FR-SIM-06 | 信号变化历史环形缓冲区，**N 默认 10000** | P0 | 1 | 波形读取最近 N 周期 |
| FR-SIM-07 | DFF：边沿、同步/异步复位、**使能**、初值 | P0 | 1 | 初值默认 X；使能需 Enable 源驱动 |
| FR-SIM-08 | 多驱动：冲突输出 X 并诊断 | P0 | 1 | 诊断含冲突源 |
| FR-SIM-09 | 未连接输入默认 Z；Z 视为 X；无 resolution/pullup/tri-state | P0 | 1 | 单测覆盖 Z 参与运算 |
| FR-SIM-10 | 时间：`time: u64` = **tick**；`cycle: Option<u64>`；P0 主时钟 `period_cycles = 1`（2 tick） | P0 | 1 | negedge 可被观察 |
| FR-SIM-11 | 运行中 `rebuild`：改图暂停，点「应用修改」后重建 | P0 | 1 | 失败保留旧网表；成功按 4.6.2 延续 |
| FR-SIM-12 | 图→网表降级：`CircuitGraph → FlatNetlist`，保留实例路径 | P0 | 1 | 降级由 core 提供 |
| FR-SIM-13 | **P1 运算节点**：Mul、Shl、Shr、Eq、Neq、Lt、Le、Gt、Ge | P1 | 1 后段 | 每节点单测 |
| FR-SIM-14 | 编辑期多驱动警告 | P1 | 2 | 不阻止连接，GUI 高亮 |

### 4.3 Verilog 前端

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-VF-01 | 结构化 Verilog：模块、实例化、门级原语（9.1.1）、`assign`（4.6.4） | P0 | 2 | V1、V2、V5 通过 |
| FR-VF-02 | `always @(posedge/negedge clk)` 单条非阻塞赋值 **及复位 `if/else`** | P0 | 2 | V3、V4 通过 |
| FR-VF-03 | 层次保留 | P0 | 2 | V5 通过 |
| ~~FR-VF-04~~ | ~~仿真前展开~~ **已退役，合并入 FR-SIM-12** | — | — | — |
| FR-VF-05 | 保留源码位置 | P1 | 2 | 点击定位源码行 |
| FR-VF-06 | 行为级语法降级 | P2 | 3 | 不阻塞 P0/P1 |
| FR-VF-07 | 解析错误报告 | P0 | 2 | 不崩溃 |
| FR-VF-08 | 厂商原语识别 | P2 | 3 | Yosys 网表补充 |
| FR-VF-09 | 声明初值解析 | P0 | 2 | V3 从 0 起跑 |
| FR-VF-10 | 导入宽度适配：插入 Resize 节点 | P0 | 2 | V2 通过 |
| FR-VF-11 | 时钟/复位源识别：按端口名约定识别为 Clock/Reset 源，用户可覆盖 | P0 | 2 | V3/V4 有时钟源 |

### 4.4 积木画布（GUI）

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-GUI-01 | 节点渲染 | P0 | 0 | P0 核心 20 种 NodeKind 可区分（P1 的 9 种在阶段 1 后段补） |
| FR-GUI-02 | 调色板 | P0 | 0 | 覆盖 P0 核心 20 种；P1 的 9 种在阶段 1 后段补 |
| FR-GUI-03 | 连线交互，按 7.5 矩阵校验 | P0 | 0 | 不兼容拒绝并高亮 |
| FR-GUI-04 | 属性面板：LUT、DFF、Const、Clock、Reset、运算参数 | P0 | 0 | 修改同步图模型 |
| FR-GUI-05 | 平移/缩放 | P0 | 0 | 坐标正确 |
| FR-GUI-06 | 视口裁剪 | P0 | 0 | 阶段 0 自测：500 节点图帧时间 ≤ 33ms；最终由 B1 验收 |
| FR-GUI-07 | 语义缩放（LOD）三档 | P1 | 1 | 远/中/近 |
| FR-GUI-08 | 仿真回显 | P0 | 1 | 连线着色，活跃节点高亮 |
| FR-GUI-09 | 控制栏：单步、运行 N 周期（默认 100，上限 10^6）、暂停、复位、应用修改；**无主时钟图**：单步 = `step_event`，运行 N = N 次 `step_delta` | P0 | 1 | 与内核接口对应 |
| FR-GUI-10 | 输入激励面板：Input toggle、Clock 启停 | P0 | 1 | 时序见 4.6.1 |
| FR-GUI-11 | 波形视图 | P0 | 1 | clk 电平可见 |
| FR-GUI-12 | 层次导航 | P1 | 2 | 至少两层 |
| FR-GUI-13 | 聚焦与定位 | P1 | 2 | 前缀匹配 |
| FR-GUI-14 | 小地图 | P2 | 4 | 点击跳转 |
| FR-GUI-15 | 节点内联查看 | P1 | 1 | 中/近 LOD |
| FR-GUI-16 | 诊断面板：错误可点击定位**到节点** | P0 | 1 | 分级；可清空 |
| FR-GUI-17 | 撤销/重做快捷键 | P0 | 0 | 与 FR-CG-07 一致 |
| FR-GUI-18 | 创建/封装子模块 | P1 | 2 | 封装后可进入 |
| FR-GUI-19 | 激励序列加载 | P2 | 4 | 格式文档化 |

### 4.5 项目与持久化

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-PRJ-01 | 保存/加载（JSON + `version` + 稳定 ID） | P0 | 0 | 布局/视口/Input/ID 恢复 |
| FR-PRJ-02 | 打开 Verilog 渲染为积木图 | P0 | 2 | 不改源文件 |
| FR-PRJ-03 | 导出结构化 Verilog | P1 | 3 | 由 FR-CG-06 覆盖 |
| FR-PRJ-04 | 版本迁移 | P1 | 3 | v1 → 当前 |
| FR-PRJ-05 | 波形导出 VCD/CSV | P2 | 4 | 时间戳与 tick 一致 |

### 4.6 仿真语义补充

#### 4.6.1 Input toggle 时序

- 有时钟图：toggle 写入待生效值，**下一主时钟上升沿**生效。
- 无时钟图（4.6.5）：toggle **立即生效并触发 delta 收敛**。
- 暂停状态：画布立即更新；有时钟图在下一沿生效，无时钟图立即收敛。
- 待生效值随项目持久化。
- 自动运行时同样在下一沿（有时钟）或立即（无时钟）生效。

#### 4.6.2 rebuild 状态延续

- 匹配键：**实例路径 + 节点名**。顶层路径 `[]`，键为 `[] + name`。
- `Node.name` 同图内唯一（FR-CG-11）。
- 匹配上的 DFF 保留状态；匹配不上初始化为 X；运算/LUT/Const 保持参数；Input 保留待生效值。
- 波形历史：P0 清空并标记断点。
- pending 状态：UI 标识，提供「应用修改」/「丢弃修改」。
- 撤销不回滚仿真时间。
- 改名等同删除旧名 + 插入新名，旧 DFF 状态丢失；GUI 提示。

#### 4.6.3 Z 语义

- 未连接输入为 Z；Z 在 `&`/`|`/`^`/`!` 中按 X 处理。
- 无 resolution；不支持 pullup/pulldown/tri-state。
- 多驱动冲突输出 X。

#### 4.6.4 `assign` 表达式子集与位宽规则

**运算符**：`+ - * & | ^ ~ ! == != < <= > >= << >> ?:`
**不含**：`/`、`%`、`**`、`>>>`、**归约运算符**（`&a`/`|a`/`^a`）、实数、字符串、系统函数。
**位选/切片**：`a[i]`、`a[msb:lsb]`。
**拼接**：`{a, b}` 一级，不支持 `{N{a}}`。
**常量**：十进制、`N'bX`、`N'hX`、`N'dX`。

**位宽规则**（写入 `verilite-core` 文档）：

| 节点 | 输入位宽约束 | 输出位宽 |
|---|---|---|
| `Add/Sub` | 两输入先 Resize 到**赋值目标位宽** | 同目标位宽；**LHS→RHS 位宽回传** |
| `Mul` | 两输入 Resize 到目标位宽 | 目标位宽 |
| `And/Or/Xor/Not` | 输入相等（Resize 保证） | 同输入 |
| **`LogicNot`**（`!`） | 输入任意 | **1 bit** |
| `Shl/Shr` | 数据位宽 = 输出；移位量位宽任意 | 同数据位宽 |
| `Eq/Neq/Lt/Le/Gt/Ge` | 两输入相等 | **1 bit** |
| `Mux` | 两数据相等，选择 1 bit | 同数据 |
| `Slice` | — | 参数 `msb:lsb` |
| `Concat` | — | 各输入之和 |
| `Resize` | — | 参数 `target_width` + `mode` |

**LHS→RHS 位宽回传**：对于 `assign lhs = a OP b`，前端先确定 `lhs` 位宽 `W`，再为 `a`、`b` 插入 Resize 到 `W`，运算节点输出 `W`。这解决 `assign c[8:0] = a[7:0] + b[7:0]` 的进位问题。嵌套表达式递归应用。

**不支持** IEEE 1364 完整自决定/上下文决定规则；所有位宽差异显式化为 Resize 节点。R-03 风险由 golden 对照 Icarus 覆盖。

#### 4.6.5 无主时钟图行为

- 零个 primary Clock 合法（SC-08）。
- `step_cycle` 返回错误「无主时钟」。
- 用 `step_event` 推进一个事件，或 `step_delta` 收敛。
- toggle Input 立即生效并收敛。
- 波形横轴用 tick；无主时钟时 tick 由事件推进递增。

#### 4.6.6 复位语义

**执行序列**（控制栏「复位」按钮）：

1. 置所有 **Reset 源**为有效电平（`active_low` 决定极性）。
2. 将所有 DFF 的 `init` 值写入（模拟上电初值）。
3. 推进 **2 tick**（一个主时钟周期）：异步复位立即生效，同步复位在上升沿生效并覆盖 init。
4. 释放所有 Reset 源。
5. delta 收敛。

- 无主时钟时：执行 1、2、4、5，跳过 3。
- 「复位」不重置 tick 计数；波形标记复位时刻为垂直参考线。

#### 4.6.7 时间表示

- 内部时间单位：**tick**。P0 主时钟 1 周期 = 2 tick。
- `SimEvent.time: u64` = tick；`SimEvent.cycle: Option<u64>` = 主时钟周期数（无主时钟为 `None`）。
- `SimEvent.phase: Phase { Rising, Falling }`。
- P0 `period_cycles` **恒为 1**（主时钟）；非 primary Clock 在 P1 支持，且 `period_cycles` 必须为偶数。
- 无主时钟图：`time` 仍为 tick（事件序号 × 1），`cycle = None`。
- 波形横轴统一为 tick，`cycle` 仅用于显示辅助刻度。

#### 4.6.8 门级原语降级与导出互逆

- `and → And`；`or → Or`；`xor → Xor`；`not → Not`；`buf → 直连`。
- **`nand → Not(And(a,b))`**；`nor → Not(Or(a,b))`；`xnor → Not(Xor(a,b))`（两节点）。
- **不变量**：导出器**不做节点合并/优化**。`nand` 导入为两节点，导出写回 `~(a & b)` 表达式，回读仍为两节点。图等价成立。
- `buf` 导入为直连（零节点），导出写回直接赋值 `assign out = in;`，回读仍为零节点（直连由 Wire 表达）。

---

## 5. 非功能需求

| 编号 | 类别 | 需求 | 验收标准 |
|---|---|---|---|
| NFR-01 | 平台与打包 | Windows 10/11 x64；单 exe；CRT 静态链接；文案 `rust-embed` 内嵌；wgpu 优先 DX12，回退 Vulkan，再回退 **WARP adapter** | 干净机器双击可运行；无 VC++ DLL |
| NFR-02 | 技术栈 | Rust + eframe/egui + `egui-snarl`；内核零 GUI 依赖 | 内核 Cargo.toml 无 GUI 依赖 |
| NFR-03 | 性能 | 参考机型 i5-12400 / 16GB / 1920×1080；基准 **B1—B5**（9.6） | criterion + CI 基线 |
| NFR-04 | 稳定性 | 不崩溃 | fuzz：解析器与图编辑 API；CI 每 PR 60s，nightly 1h；无 panic |
| NFR-05 | 可测试性 | 无窗口测试 | CI `cargo test` 覆盖原语、图编辑、降级、解析 |
| NFR-06 | 可维护性 | crate：core / sim / frontend / emit / app / tests | 依赖单向 |
| NFR-07 | 可扩展性 | 新增原语不改调度循环 | trait/注册表 |
| NFR-08 | 可用性 | 缩放后准确连线 | 命中半径 8px |
| NFR-09 | 国际化 | 中/英；`rust-embed` | 可切换 |
| NFR-10 | 主题 | 明/暗 | 可切换 |
| NFR-11 | 许可证 | MIT OR Apache-2.0；第三方兼容 | `cargo deny` |
| NFR-12 | 诊断上限 | 10000 条，可配 | 超限丢最旧 |
| NFR-13 | 分发 | 开源，GitHub Releases | 流程文档化 |

---

## 6. 架构约束

### 6.1 Crate 划分

```
verilite/
├── verilite-core/       # Logic4/LogicVec, CircuitGraph, FlatNetlist, 原语模型, 图编辑 API, 降级, LayoutData
├── verilite-sim/        # 事件驱动仿真内核, 调度
├── verilite-frontend/   # Verilog 解析 + 映射为 CircuitGraph
├── verilite-emit/       # CircuitGraph → 结构化 Verilog
├── verilite-app/        # egui + eframe GUI
└── verilite-tests/      # golden 电路, 波形回归, TB, 等价断言
```

### 6.2 依赖方向

```
verilite-app → verilite-frontend → verilite-core
verilite-app → verilite-sim      → verilite-core
verilite-app → verilite-emit     → verilite-core
verilite-tests → 全部
```

**禁止**：core 依赖 GUI；sim 依赖 frontend；emit 依赖 sim。

### 6.3 核心不变量

- `CircuitGraph` 是唯一真相来源；GUI 修改走图编辑 API。
- `CircuitGraph` 保持层次；`FlatNetlist` 由 core 降级产生。
- 仿真内核只从 `FlatNetlist` 加载。
- 位置只由 `LayoutData` 持有；`Node` 无位置、无 GUI 类型。
- 四态逻辑从第一行代码开始。
- 撤销/重做基于图编辑 API 命令记录。
- `Node.name` 同图内唯一；ID 单调递增、永不复用。
- **导出与降级互逆**：导出器不合并/优化节点（4.6.8）。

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

`&` 真值表（`|`、`^`、`!` 按 IEEE 1364）：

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
    pub layout: LayoutData,
    #[serde(skip)]
    pub name_index: HashMap<String, NodeId>,   // 派生索引，加载时重建
    pub next_id: u64,                          // 单调递增，永不复用
}

pub struct Node {
    pub kind: NodeKind,
    pub name: String,                         // 同图唯一
    pub ports: SmallVec<[PortId; 8]>,
    pub params: PrimitiveParams,
}

pub enum NodeKind {
    // 边界与源（6）
    Input, Output, Const, Clock, Reset, Enable,
    // 存储（3）
    Dff, Bram, Dsp,
    // FPGA 粒度（1）
    Lut,
    // P0 核心运算（11）
    Add, Sub, And, Or, Xor, Not, LogicNot, Mux, Slice, Concat, Resize,
    // P1 运算（9）
    Mul, Shl, Shr, Eq, Neq, Lt, Le, Gt, Ge,
    // 层次（1）
    Submodule(SubmoduleRef),
}

pub struct SubmoduleRef {
    pub graph: GraphId,
    // instance_name 删除；实例名由 Node.name 承载
}

pub enum PrimitiveParams {
    None,
    Const(LogicVec),
    Lut { n_inputs: u8, table: Vec<Logic4> },      // 2 ≤ n_inputs ≤ 6
    Dff { edge: Edge, reset: ResetKind, enable: bool, init: Logic4 },
    Clock { period_cycles: u64, primary: bool },   // P0 period_cycles = 1
    Reset { active_low: bool },
    Slice { msb: u32, lsb: u32 },
    Concat { widths: SmallVec<[u32; 8]> },
    Resize { target_width: u32, mode: ResizeMode },
    Bram { depth: usize, width: u32 },
    Dsp { width: u32 },
}

pub struct Port {
    pub node: NodeId,
    pub name: String,
    pub direction: Direction,
    pub width: u32,
    pub kind: PortKind,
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

### 7.3 FlatNetlist（core 定义）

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
pub enum Phase { Rising, Falling }

pub struct SimEvent {
    pub time: u64,                 // tick
    pub cycle: Option<u64>,        // 主时钟周期；无主时钟为 None
    pub phase: Phase,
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

### 7.5 PortKind 兼容矩阵与产出规则

#### 7.5.1 PortKind 产出规则（新增）

| NodeKind | 产出的 PortKind | 接收的 PortKind |
|---|---|---|
| Input | Data | — |
| Output | — | Data |
| Const | Data | — |
| Clock | Clock | — |
| **Reset** | **Reset** | — |
| **Enable** | **Enable** | — |
| Dff | Data | Data、Clock、Reset、Enable |
| Lut | Data | Data |
| Add/Sub/Mul/And/Or/Xor/Not/LogicNot/Mux/Slice/Concat/Resize | Data | Data |
| Shl/Shr/Eq/Neq/Lt/Le/Gt/Ge | Data | Data |
| Submodule | 由子图 Input/Output 决定 | 由子图决定 |
| Bram/Dsp | Data | Data |

#### 7.5.2 兼容矩阵

| 源 \ 目标 | Data | Clock | Reset | Enable |
|---|---|---|---|---|
| **Data** | ✅ | ❌ | ❌ | ❌ |
| **Clock** | ✅ **仅当目标为 Output** | ✅ | ❌ | ❌ |
| **Reset** | ✅ **仅当目标为 Output** | ❌ | ✅ | ❌ |
| **Enable** | ✅ **仅当目标为 Output** | ❌ | ❌ | ✅ |

「仅观察」限定目标为 Output 节点（波形可查看），不允许接入 LUT/运算节点，避免语义改变。GUI 用虚线样式提示。

---

## 8. 优先级与阶段矩阵（唯一真相表）

### 8.1 阶段交付

| 阶段 | 工期（1 人全职，含 spike） | 交付需求 | 关键交付物 |
|---|---|---|---|
| **0** | 3—3.5 周（含 0.5 周 egui-snarl spike） | FR-CG-01~05、07、09、10、11；FR-GUI-01~06、17；FR-PRJ-01 | 可拼 P0 核心 20 种 NodeKind、连线、平移缩放、撤销/重做、保存/加载（稳定 ID） |
| **1 / MVP** | 3.5—4.5 周 | FR-SIM-01~03、05~12；FR-GUI-07、08~11、15、16；FR-SIM-13（P1 运算，后段补） | 仿真、波形、诊断、rebuild、无主时钟图；P1 运算后段补 |
| **2** | 3—4 周（含 0.5 周 sverilogparse spike） | FR-CG-08；FR-VF-01~03、05、07、09、10、11；FR-GUI-12、13、18；FR-SIM-14；FR-PRJ-02 | V1—V5 渲染仿真；时钟源识别；子模块；封装；宽度适配 |
| **3** | 4—6 周 | FR-CG-06；FR-PRJ-03、04；FR-VF-06、08（可选） | 导出 Verilog 图等价回读；版本迁移 |
| **4** | 持续 | FR-SIM-04；FR-GUI-14、19；FR-PRJ-05 | BRAM/DSP、小地图、激励序列、VCD/CSV |

**合计 13.5—18 周**（阶段 0—3）。

### 8.2 阶段验收

- **阶段 0**：拼出含六种基础原语 + 两种源 + 11 种 P0 核心运算 + 子模块的电路，保存 JSON，重开布局/视口/ID 恢复；撤销/重做 100 步（严格等价）；类型不兼容连线被拒绝；级联删除正确。
- **阶段 1 / MVP**：计数器配主时钟、toggle Input、运行仿真，连线着色与波形正确；clk 电平可见；纯组合电路无主时钟可交互；delta 超限诊断；多驱动 X；rebuild 按 4.6.2 延续；复位按 4.6.6 序列生效；P1 运算节点后段补单测。
- **阶段 2**：V1—V5 正确渲染仿真；V3 从 0 起跑；V2 隐式扩展通过；V3/V4 时钟源自动识别；解析错误可定位；子模块可进入/返回。
- **阶段 3**：导出 Verilog 回读**图等价**（9.2.1）；版本迁移可用。
- **阶段 4**：golden 回归全绿；NFR-03 **B1—B5** 达标。

---

## 9. 可判定性附录

### 9.1 Verilog 样例清单

#### 9.1.1 支持的门级原语

`and, nand, or, nor, xor, xnor, not, buf` —— P0 支持全部 8 种（降级规则见 4.6.8）。
`bufif1, bufif0, notif1, notif0` —— P2。

#### 9.1.2 样例

| 编号 | 样例 | 覆盖点 | 阶段 |
|---|---|---|---|
| V1 | 半加器（`assign` + 门级原语） | 组合、`assign`、表达式子集 | 2 |
| V2 | 4 位行波进位加法器（门级实例化，含 `a[7:0]=b[3:0]` 隐式扩展） | 层次、宽度适配 Resize | 2 |
| V3 | 4 位计数器（`always @(posedge clk)`，`reg [3:0] q = 0;`） | 时序、初值、clk 自动识别 | 2 |
| V4 | 8 位移位寄存器（`always @(posedge clk)` 内 `if (rst) ... else ...`） | 复位 if/else、rst 自动识别 | 2 |
| V5 | 两层嵌套：顶层实例化两个子模块 | 层次保留 | 2 |

每样例附 golden 波形（Icarus 生成；TB 属 `verilite-tests` 交付物，9.3 列出清单）。

### 9.2 等价定义

#### 9.2.1 图等价（FR-CG-06 导出回读用）

两张 `CircuitGraph` **图等价**当且仅当：

- 忽略节点位置、折叠、视口、书签、所有 ID、名称字符串；
- 按 `NodeKind` + `PrimitiveParams` + 端口名/方向/位宽/类型 做**结构匹配**（允许名称不同）；
- 存在节点双射与连线双射；
- 子模块递归满足；
- **导出器不合并/优化节点**（4.6.8），`nand` 导入两节点导出两节点。

#### 9.2.2 严格等价（FR-CG-07 撤销用）

两张 `CircuitGraph` **严格等价**当且仅当：

- 在图等价基础上，**名称与 ID 也必须一致**；
- 布局数据也必须一致。

撤销必须恢复名称与 ID，否则严格等价失败。

### 9.3 关键 P0 验收的测试方法

| 需求 | 测试方法 |
|---|---|
| FR-CG-02 级联删除 | 删除节点后断言端口/连线/LayoutData/name_index 无残留 |
| FR-CG-07 撤销 100 步 | 脚本执行 100 次编辑后全部撤销，断言**严格等价**（9.2.2） |
| FR-CG-11 ID 稳定 | 保存→加载→再保存，断言 ID 一致；删除后新增节点 ID 不复用 |
| FR-SIM-05 无主时钟 | 纯组合图 `step_cycle` 返回错误；`step_event` 收敛 |
| FR-SIM-10 negedge | V3 波形断言 `phase: Falling` 事件存在；`cycle` 字段正确 |
| FR-SIM-11 rebuild 失败 | 注入非法图 → 断言旧网表可 step |
| FR-SIM-12 降级路径 | 两层嵌套降级，断言 instance_path 一致 |
| FR-VF-09 初值 | V3 第 0 周期 `q=0` |
| FR-VF-10 宽度适配 | V2 断言存在 Resize 节点；`assign c[8:0]=a[7:0]+b[7:0]` 进位正确 |
| FR-VF-11 时钟识别 | V3/V4 断言存在 `Clock{primary:true}` 与 `Reset` 节点 |
| FR-CG-10 类型矩阵 | 遍历 7.5.2 的 16 种组合，断言合法/非法一致；「仅观察」目标非 Output 时拒绝 |
| FR-SIM-13 P1 运算 | 每节点单测；阶段 1 后段完成 |
| **导出互逆** | V1 中 `nand` 导入为两节点 → 导出 → 回读仍为两节点，图等价 |
| NFR-03 B1—B5 | 见 9.6 |

**TB 清单**：V1—V5 各一份 Icarus testbench，生成 golden 波形。

### 9.4 风险表

| 编号 | 风险 | 影响 | 应对 | 计入工期 |
|---|---|---|---|---|
| R-01 | `egui-snarl` 缩放/交互冲突 | 画布体验 | 阶段 0 前 0.5 周 spike | 是 |
| R-02 | `sverilogparse` 对 `always` 支持不足 | FR-VF-02 | 阶段 2 前 0.5 周 spike；备选自写最简子集 | 是 |
| R-03 | 四态 X / 位宽回传与 Icarus 不一致 | 结果争议 | 严格 IEEE 1364；4.6.4 文档化；golden 对照 | 否 |
| R-04 | 降级后实例路径错位 | 回显错位 | FR-SIM-12 单测 + golden | 否 |
| R-05 | 大规模图渲染卡顿 | 交互 | 阶段 0 视口裁剪；阶段 1 文本缓存 | 否 |

### 9.5 自检清单（每次修订必过）

- [ ] MVP 描述只引用 P0 需求。
- [ ] §4 全部 ID 都被 §8 矩阵覆盖，每个 ID 只出现一次、单一优先级、单一阶段。
- [ ] 每个声明支持的语法构造（4.6.4）都有明确 NodeKind 或降级目标。
- [ ] **每个 NodeKind 的 PortKind 产出在 7.5.1 有定义。**
- [ ] **导出与降级互逆（4.6.8）：导出器不合并/优化节点。**
- [ ] `verilite-core` 数据模型无 GUI 类型；`name_index` 标注不序列化。
- [ ] 9.1 每个样例的语法都在 4.6.4 子集内。
- [ ] 每条 P0 验收标准可判定（阈值、样例或断言方法）。
- [ ] OQ 表全部关闭或标注非阻塞。
- [ ] 退役 ID 标注「已退役」，不在 §8 矩阵出现。
- [ ] **附录编号与正文引用一致（B1—B5、OQ、R 编号）。**
- [ ] **工期算术与阶段表一致。**

### 9.6 NFR-03 基准电路定义

| 编号 | 基准 | 定义 | 阈值 |
|---|---|---|---|
| **B1** | 渲染 | 1000 节点（400 LUT、300 DFF、100 Input、100 Output、100 Const）+ 2000 连线；LOD 中档；缩放 100%；垂直滚动 10 秒 | 帧时间 ≤ 16ms |
| **B2** | 仿真 | 500 LUT + 500 DFF 流水线；输入翻转率 10%；10000 主时钟周期 | 总时长 ≤ 1s |
| **B3** | 加载 | B2 项目文件，点击到可交互 | ≤ 1s |
| **B4** | 启动 | exe 双击到主窗口 | ≤ 2s |
| **B5** | 内存 | B2 运行 10000 周期后 RSS | ≤ 500MB |

基准电路由 `verilite-tests/benches/` 生成脚本提供，JSON 纳入仓库。

---

## 10. 开放问题（已关闭，保留记录）

| 编号 | 决策 | 状态 |
|---|---|---|
| OQ-A | 方案 A：最简 `always` + 复位 `if/else` | **已关闭** |
| OQ-01 | JSON + `version` | **已关闭** |
| OQ-03 | 重开并拍板：新增运算/适配节点组，不收窄表达式子集 | **已关闭** |
| OQ-05 | `egui-snarl` | **已关闭** |
| OQ-06 | 1 人全职，13.5—18 周（含 spike），拍板后开工 | **已关闭** |
| **OQ-07** | **运算节点分批：P0 核心 11 种，P1 其余 9 种** | **已关闭** |
| **OQ-08** | **LUT 映射不做：导入产生结构级运算图，LUT 只能手工拼** | **已关闭** |
| OQ-02 | 波形库：`egui_plot` 阶梯线（阶段 1 开工前确认实现细节，不阻塞开工） | 待定（非阻塞） |
| OQ-04 | 行为级 Verilog 范围：阶段 3 再评估 | 待定（非阻塞） |

**开工前置条件已全部满足。**

---

## 11. 需求追溯矩阵（摘要）

| 场景 | 覆盖需求 |
|---|---|
| SC-01 打开 Verilog | FR-VF-01/02/03/07/09/10/11, FR-CG-09, FR-GUI-01/12, FR-PRJ-02, FR-CG-08 |
| SC-02 拼接并仿真 | FR-CG-01~03/07/10/11, FR-SIM-01~03/05~12, FR-GUI-02~04/08~11/16/17 |
| SC-03 修改导入电路 | FR-CG-02/07, FR-GUI-03/04, FR-SIM-11, 4.6.2 |
| SC-04 导出 Verilog | FR-CG-06, FR-PRJ-03, 9.2.1, 4.6.8 |
| SC-05 深入子模块 | FR-CG-05/09, FR-GUI-12/18, FR-VF-03, FR-SIM-12 |
| SC-06 局部细节 | FR-GUI-05/06/07/13/15 |
| SC-07 输入激励 | FR-GUI-10, FR-SIM-03(Clock/Reset/Enable)/10, FR-SIM-09, 4.6.1 |
| SC-08 纯组合调试 | 4.6.5, FR-SIM-05(step_event), FR-GUI-09(无时钟控制) |

---

**一句话总结**：Verilite v0.5 补齐 Reset/Enable 源与 PortKind 产出规则，修复 `!`/`~` 混淆、门级原语降级、位宽回传、时间表示、等价定义与 ID 复用；运算节点按 OQ-07 分批（P0 核心 11 种，P1 其余 9 种），LUT 映射明确不做（OQ-08）；导出与降级互逆保证图等价；§9.5 自检清单新增 PortKind 产出、导出互逆、附录一致、工期算术四条硬性检查。**开工前置条件已全部满足，13.5—18 周可交付阶段 0—3。**