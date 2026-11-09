# Verilite 需求文档

**版本**：v0.4
**状态**：开工基线（OQ 全部拍板，自检清单通过）
**目标**：在 v0.3 基础上修复表达式映射目标缺失、时钟源识别缺失、矩阵漏项与重复、语义缺口，作为写第一行代码的唯一依据。

---

## 0. v0.4 修订说明

### 0.1 关键决策（本节即决策记录）

| 编号 | 决策 | 理由 |
|---|---|---|
| **OQ-03（重开并拍板）** | **新增运算/适配节点组**，不收窄表达式子集 | 表达式子集若收窄则 FR-VF-01/02 的样例无法覆盖；运算节点同时解决 FR-VF-10 宽度适配节点无处安放的问题；阶段 0 就能定义完整 `NodeKind` |
| **OQ-A** | 方案 A：最简 `always` + 复位 `if/else`（维持 v0.3） | 不变 |
| **OQ-01** | JSON + `version` 字段（维持 v0.3） | 不变 |
| **OQ-05** | `egui-snarl`（维持 v0.3） | 不变 |
| **OQ-06** | 1 人全职，**13—18 周**（含 spike） | 见第 8 节工期表 |
| **波形进 MVP** | 是，FR-SIM-06、FR-GUI-11 为 P0（维持 v0.3） | 不变 |
| **项目许可证** | MIT OR Apache-2.0（维持 v0.3） | 不变 |
| **时钟/复位识别** | 按端口名约定 + 用户可覆盖（新增 FR-VF-11） | 解决导入电路无时钟源 |
| **无主时钟图** | 合法；用 `step_event`/`step_delta` 推进，toggle 立即生效并收敛（新增 4.6.5） | 解决纯组合电路无法交互 |
| **半周期表示** | 内部 2 tick = 1 主时钟周期；`SimEvent` 增加 `phase: Phase`（新增 4.6.7） | 解决 negedge 不可表示 |
| **多 Clock** | 编辑期允许多个，仅一个 `primary: true`；降级期 >1 primary 报错 | 解决 P0 调色板可拖多个 Clock |
| **控制栏复位** | 驱动所有 Reset 源一个主时钟周期 + 所有 DFF 写 init（新增 4.6.6） | 解决复位语义未定 |
| **ID 稳定性** | `NodeId` 为持久化 `u64`；`Node.name` 同图内唯一（图编辑 API 强制） | 解决布局恢复与 rebuild 匹配 |
| **NFR-03 基准** | 定义 B1—B4 四个基准电路（新增 9.6） | 解决基准不可复现 |
| **wgpu 回退** | WARP adapter（Windows 自带软件光栅） | 明确回退实现 |

### 0.2 阻塞级修复

- **表达式映射目标**：`NodeKind` 新增 `Add/Sub/Mul/And/Or/Xor/Not/Shl/Shr/Eq/Neq/Lt/Le/Gt/Ge/Mux/Slice/Concat/Resize` 共 20 种运算/结构节点（见 7.2）。`assign s = a ^ b` 映射为 `Xor` 节点。`assign a[7:0] = b[3:0]` 映射为 `Resize { mode: ZeroExtend }` 节点。
- **时钟源识别**：新增 FR-VF-11；顶层 `input clk/rst` 自动生成 Clock/Reset 原语，用户可覆盖。
- **自检清单强化**：新增两条「§4 全部 ID 被 §8 矩阵覆盖且不重复」「每个声明支持的语法构造都有明确 NodeKind/降级目标」。

### 0.3 矩阵修正

- FR-PRJ-02 补入阶段 2。
- FR-SIM-03 单一阶段 1；阶段 0 只交付「原语数据结构预置」，不再作为 FR-SIM-03 的阶段 0 拆分。
- FR-PRJ-01 单一阶段 0；Input 待生效值字段在阶段 0 即定义（阶段 0 未用于仿真，但字段已存在），删除「完整化」措辞。
- FR-CG-04 从 `01~05` 枚举中排除，单独列行。
- FR-CG-09 前移阶段 0（子模块接口映射是阶段 0 验收「含子模块的计数器」的前置）。

### 0.4 语义缺口修复

- 新增 4.6.5 无主时钟图行为、4.6.6 复位语义、4.6.7 半周期与时间表示。
- 4.6.2 匹配键修正：顶层路径为空路径 `[]` + 节点名；`Node.name` 同图内唯一。
- 新增 FR-CG-10 类型兼容矩阵（恢复 v0.2 的 PortKind 匹配规则）。

### 0.5 其他修复

- 门级原语清单枚举（9.1.1）。
- FR-VF-04 标注「已退役，合并入 FR-SIM-12」。
- `n_inputs: u8` 约束 2 ≤ n ≤ 6。
- 4.6.4 位宽推断简化点写入文档。
- NFR-04 fuzz target 与时长明确。
- R-01/R-02 spike 计入工期。
- NFR-01 wgpu 回退明确为 WARP。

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

> 用户能在画布上拼接含 Input、Output、LUT、DFF、Const、Clock 及运算节点的电路；配置主时钟与输入激励；运行仿真并看到连线着色回显与**波形**；项目可保存/加载/撤销。**不含** Verilog 导入、子模块导航、导出。

MVP 验收见第 8 节阶段 1。

---

## 2. 术语

| 术语 | 定义 |
|---|---|
| **CircuitGraph** | 核心领域模型，层次化，含节点、端口、连线、原语参数、子图引用和布局附属数据 |
| **FlatNetlist** | 由 CircuitGraph 降级得到的平坦网表，仿真内核唯一输入 |
| **Node / Port / Wire** | 积木 / 节点接口 / 信号连接 |
| **运算节点** | 结构级运算原语（Add/Sub/Mul/And/Or/Xor/Not/Shl/Shr/Compare/Mux/Slice/Concat/Resize） |
| **LogicVec** | 位向量，每 bit 为 `Logic4` |
| **四态逻辑（Logic4）** | `0 / 1 / X / Z` |
| **LOD** | 语义缩放，按级别显示不同细节 |
| **delta cycle** | 同一仿真时刻内收敛组合逻辑的额外求值轮次 |
| **tick** | 内部最小时间单位；1 主时钟周期 = 2 tick |
| **主时钟** | 驱动 `step_cycle` 的时钟，P0 由顶层唯一 `primary: true` 的 Clock 原语提供 |
| **实例路径** | 子模块实例路径，如 `top.counter.ff0`；顶层节点路径为 `[]` |

---

## 3. 用户与场景

### 3.1 目标用户

学习者、原型设计者、教学者。

### 3.2 核心场景

| 编号 | 场景 | 描述 |
|---|---|---|
| SC-01 | 打开 Verilog 查看 | 打开 `.v`，解析并渲染积木图（含时序元件与时钟源） |
| SC-02 | 拼接并仿真 | 拖积木、连线、设参数、配时钟与激励、运行、看回显与波形 |
| SC-03 | 修改导入电路 | 在渲染图上增删节点/连线，再仿真 |
| SC-04 | 导出 Verilog | 将拼接电路导出为结构化 Verilog |
| SC-05 | 深入子模块 | 双击子模块进入，面包屑返回 |
| SC-06 | 局部细节 | 缩放/平移查看端口名、位宽、真值表、DFF 状态 |
| SC-07 | 输入激励驱动 | 手动 toggle Input、配置 Clock、加载激励序列 |
| SC-08 | 纯组合电路调试 | 无 Clock 时拼接 `Input → 运算节点 → Output` 并观察输出 |

---

## 4. 功能需求

优先级：**P0** = MVP 必须；**P1** = 首个正式版本；**P2** = 后续增强。每条需求**单一优先级、单一阶段**。

### 4.1 CircuitGraph 核心模型

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-CG-01 | 定义 Node/Port/Wire/PrimitiveParams/SubmoduleRef/LayoutData 数据结构 | P0 | 0 | JSON 序列化/反序列化；可构建含子模块的 4 位计数器图 |
| FR-CG-02 | 图编辑 API：增删节点、连接/断开、改参数、移动节点 | P0 | 0 | GUI 修改必须走 API；API 内执行类型检查 |
| FR-CG-03 | 画布连线位宽**严格相等**，不兼容拒绝 | P0 | 0 | 错误含端口路径；不自动截断/扩展 |
| FR-CG-04 | LayoutData：节点位置、折叠、视口、书签；位置**只**由 LayoutData 持有 | P0 | 0 | 坐标 `[f32; 2]`；不参与仿真语义；可持久化 |
| FR-CG-05 | 层次化子模块：`SubmoduleRef { graph, instance_name }` | P0 | 0 | 至少两层嵌套；展开/折叠不影响仿真拓扑 |
| FR-CG-06 | 图 → 结构化 Verilog 导出（`verilite-emit`） | P1 | 3 | 导出经回读与源图**图等价**（9.2） |
| FR-CG-07 | 撤销/重做：所有图编辑 API 可撤销 | P0 | 0 | 至少 100 步；撤销后图与操作前等价（9.2） |
| FR-CG-08 | 自动布局：导入后按拓扑层级生成初始位置 | P0 | 2 | 分层布局，Input 最左、Output 最右；无重叠 |
| FR-CG-09 | 子模块接口映射：模块 `input/output` ↔ Submodule 端口；子图用 Input/Output 表示边界 | P0 | 0 | 端口名/方向/位宽一一对应；两层嵌套样例通过 |
| FR-CG-10 | **类型兼容矩阵**：PortKind 间连线合法性 | P0 | 0 | 矩阵见 7.5；API 与 GUI 一致拒绝 |
| FR-CG-11 | **ID 稳定性**：NodeId/WireId/PortId 为持久化 `u64`；`Node.name` 同图内唯一 | P0 | 0 | 保存/加载后 ID 与名称不漂移；重名被拒绝 |

### 4.2 仿真内核

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-SIM-01 | `Logic4`/`LogicVec`，按 IEEE 1364 四态真值表运算 | P0 | 1 | `0 & X = 0`、`1 \| X = 1`；单测覆盖 |
| FR-SIM-02 | 事件驱动 + delta cycle，delta 上限可配（默认 1000） | P0 | 1 | 达上限报错，不崩溃 |
| FR-SIM-03 | 原语：LUT、DFF、Input、Output、Const、Clock **及 20 种运算/结构节点** | P0 | 1 | 每原语单测；LUT 输入 0 为最低位；运算节点位宽规则见 4.6.4 |
| FR-SIM-04 | 原语：BRAM、DSP（行为级桩） | P2 | 4 | 可实例化，语义文档化 |
| FR-SIM-05 | 接口：`step_cycle`、`step_event`、`step_delta`、`query_signal`、`query_waveform`、`rebuild(&FlatNetlist)` | P0 | 1 | 零 GUI 依赖；无头可运行 |
| FR-SIM-06 | 信号变化历史环形缓冲区 | P0 | 1 | 波形读取最近 N 周期；N 可配 |
| FR-SIM-07 | DFF：边沿、同步/异步复位、使能、初值 | P0 | 1 | `Dff { edge, reset, enable, init }`；初值默认 X |
| FR-SIM-08 | 多驱动：允许连接；冲突输出 X 并诊断 | P0 | 1 | 诊断含冲突源列表 |
| FR-SIM-09 | 未连接输入默认 Z；Z 在运算中视为 X；无 resolution/pullup/tri-state | P0 | 1 | 单测覆盖 Z 参与运算 |
| FR-SIM-10 | 时间：1 主时钟周期 = 2 tick；`step_cycle` 推进 2 tick；`SimEvent.time` + `phase` | P0 | 1 | negedge 可被观察到 |
| FR-SIM-11 | 运行中 `rebuild`：改图自动暂停，点「应用修改」后重建 | P0 | 1 | 失败保留旧网表；成功按 4.6.2 延续 |
| FR-SIM-12 | **图→网表降级**：`CircuitGraph → FlatNetlist`，保留实例路径 | P0 | 1 | 降级由 core 提供；事件携带实例路径 |
| FR-SIM-13 | 编辑期多驱动警告 | P1 | 2 | 不阻止连接，GUI 高亮冲突端口 |

### 4.3 Verilog 前端

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-VF-01 | 结构化 Verilog：模块、实例化、门级原语（9.1.1 清单）、`assign`（表达式子集见 4.6.4） | P0 | 2 | V1、V2、V5 通过 |
| FR-VF-02 | `always @(posedge/negedge clk)` 内单条非阻塞赋值 **及复位 `if/else` 惯用法**；异步复位 P0 仅画布拼接 | P0 | 2 | V3、V4 通过；不支持形式报错 |
| FR-VF-03 | 层次保留：解析结果为层次化 CircuitGraph | P0 | 2 | V5 通过；实例路径可查询 |
| ~~FR-VF-04~~ | ~~仿真前展开~~ **已退役，合并入 FR-SIM-12** | — | — | — |
| FR-VF-05 | 映射保留源码位置 | P1 | 2 | 点击节点定位源码行 |
| FR-VF-06 | 行为级语法（多语句 always、case、FSM）降级 | P2 | 3 | 不阻塞 P0/P1 |
| FR-VF-07 | 解析错误报告：文件、行、列、消息 | P0 | 2 | 不崩溃；诊断可见 |
| FR-VF-08 | 厂商原语识别（FDRE、LUT4） | P2 | 3 | Yosys 网表补充路径 |
| FR-VF-09 | 声明初值解析：`reg [3:0] q = 0;`、`initial q = 0;` | P0 | 2 | V3 从 0 起跑，golden 确定 |
| FR-VF-10 | 导入路径宽度适配：按 Verilog 语义**插入 Resize 节点**（零扩展/截断） | P0 | 2 | V2 的 `a[7:0]=b[3:0]` 通过 |
| FR-VF-11 | **时钟/复位源识别**：顶层 `input` 端口按名称约定（`clk`/`clock`、`rst`/`reset`/`nrst`/`resetn`）识别为 Clock/Reset，自动生成原语；用户可覆盖；默认同步复位 | P0 | 2 | V3/V4 导入后有时钟源；识别结果在诊断面板提示 |

### 4.4 积木画布（GUI）

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-GUI-01 | 节点渲染：类型形状、端口、位宽、类型图标 | P0 | 0 | P0 原语可区分 |
| FR-GUI-02 | 调色板：拖拽创建节点（含运算节点） | P0 | 0 | 覆盖 7.2 全部 P0 NodeKind |
| FR-GUI-03 | 连线交互：输出拖到输入；按 7.5 类型矩阵校验 | P0 | 0 | 不兼容拒绝并高亮 |
| FR-GUI-04 | 属性面板：LUT 真值表、DFF 边沿/复位/使能/初值、Const、Clock 周期与 primary、运算节点参数（位宽/Slice 范围/Resize 模式） | P0 | 0 | 修改同步图模型；非法值拒绝 |
| FR-GUI-05 | 平移/缩放：滚轮、拖拽、双击复位 | P0 | 0 | 坐标转换正确；缩放后编辑不错位 |
| FR-GUI-06 | 视口裁剪 | P0 | 0 | 阶段 0 用 500 节点图自测；最终由 NFR-03 B1 验收 |
| FR-GUI-07 | 语义缩放（LOD）三档 | P1 | 1 | 远：轮廓+信号色；中：端口名+位宽；近：真值表+DFF 状态 |
| FR-GUI-08 | 仿真回显：连线按 0/1/X/Z 着色，活跃节点高亮 | P0 | 1 | 单步有短暂反馈 |
| FR-GUI-09 | 控制栏：单步、运行 N 周期（默认 100，上限 10^6）、暂停、复位（按 4.6.6）、应用修改 | P0 | 1 | 与内核接口一一对应 |
| FR-GUI-10 | 输入激励面板：Input 手动 toggle、Clock 启停；时序见 4.6.1 | P0 | 1 | 计数器可被驱动跑起来 |
| FR-GUI-11 | 波形视图：多信号时域波形，支持缩放/平移 | P0 | 1 | 选中连线后聚焦；clk 电平可见 |
| FR-GUI-12 | 层次导航：双击子模块进入，面包屑返回 | P1 | 2 | 至少两层；返回后父图视口恢复 |
| FR-GUI-13 | 聚焦与定位：缩放到适合、搜索跳转 | P1 | 2 | 名称前缀匹配 |
| FR-GUI-14 | 小地图 | P2 | 4 | 点击跳转 |
| FR-GUI-15 | 节点内联查看：LUT 真值表、DFF 状态、子模块参数 | P1 | 1 | 仅中/近 LOD 显示 |
| FR-GUI-16 | 诊断面板：解析错误、仿真事件、多驱动、delta 超限；错误可点击定位**到节点**（源码定位属 FR-VF-05） | P0 | 1 | 分级；可清空 |
| FR-GUI-17 | 撤销/重做快捷键（Ctrl+Z / Ctrl+Y） | P0 | 0 | 与 FR-CG-07 一致 |
| FR-GUI-18 | 创建/封装子模块：选中节点组 → 生成子图，边界自动成 Input/Output | P1 | 2 | 封装后可进入/返回 |
| FR-GUI-19 | 激励序列加载（向量文件） | P2 | 4 | 格式文档化 |

### 4.5 项目与持久化

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-PRJ-01 | 保存/加载项目（CircuitGraph + LayoutData + 视口 + 书签 + Input 待生效值 + `version`），JSON；ID 持久化 | P0 | 0 | 重开后布局/视口/Input 值/ID 恢复；版本不兼容提示 |
| FR-PRJ-02 | 打开 Verilog 渲染为积木图 | P0 | 2 | 不改源文件；自动布局生效；可另存项目 |
| FR-PRJ-03 | 导出结构化 Verilog | P1 | 3 | 由 FR-CG-06 覆盖 |
| FR-PRJ-04 | 项目文件版本迁移 | P1 | 3 | 至少 v1 → 当前版本升级路径 |
| FR-PRJ-05 | 波形导出 VCD/CSV | P2 | 4 | 格式合法；时间戳与周期一致 |

### 4.6 仿真语义补充

#### 4.6.1 Input toggle 时序

- 有时钟图：toggle 写入待生效值，**下一主时钟上升沿**生效。
- 无时钟图（4.6.5）：toggle **立即生效并触发 delta 收敛**。
- 暂停状态：画布显示立即更新；有时钟图在下一沿生效，无时钟图立即收敛。
- 待生效值随项目持久化（FR-PRJ-01 保存清单含）。
- 自动运行时 toggle 同样在下一沿（有时钟）或立即（无时钟）生效，GUI 显示「已排队」或「已生效」。

#### 4.6.2 rebuild 状态延续

- 匹配键：**实例路径 + 节点名**。顶层节点实例路径为 `[]`，匹配键为 `[] + name`。
- 不变量：`Node.name` 在**同一图内唯一**（FR-CG-11）。
- 匹配上的 DFF 保留状态；匹配不上初始化为 X；运算节点/LUT/Const 保持参数；Input 保留待生效值。
- 波形历史：P0 **清空并标记断点**；P1 再评估保留策略。
- pending 状态：UI 显示标识，提供「应用修改」/「丢弃修改」。
- 撤销不回滚仿真时间，只回滚图状态；网表仅在「应用修改」后变。
- **改名语义**：修改节点名等同删除旧名 + 插入新名，旧 DFF 状态丢失；GUI 在改名时提示。

#### 4.6.3 Z 语义

- 未连接输入为 Z；Z 在 `&`/`|`/`^`/`!` 中按 X 处理。
- 无 resolution function；不支持 pullup/pulldown/tri-state。
- 多驱动冲突输出 X。

#### 4.6.4 `assign` 表达式子集与位宽规则

**运算符**：`+ - * & | ^ ~ ! == != < <= > >= << >> ?:`
**不含**：`/`、`%`、`**`、实数、字符串、系统函数。
**位选/切片**：`a[i]`、`a[msb:lsb]`。
**拼接**：`{a, b}` 一级，不支持嵌套复制 `{N{a}}`。
**常量**：十进制、`N'bX`、`N'hX`、`N'dX`。
**括号与标识符**。

**位宽推断简化点**（写入 `verilite-core` 文档）：

| 节点 | 输入位宽约束 | 输出位宽 |
|---|---|---|
| `Add/Sub/Mul` | 两输入相等，由 Resize 节点保证 | 同输入位宽；`Mul` 为 `2n`，由 Resize 适配 |
| `And/Or/Xor/Not` | 输入相等 | 同输入 |
| `Shl/Shr` | 数据与移位量分别位宽相等 | 同数据位宽 |
| `Eq/Neq/Lt/Le/Gt/Ge` | 两输入相等 | **1 bit** |
| `Mux` | 两数据相等，选择 1 bit | 同数据 |
| `Slice` | — | 参数 `msb:lsb` 决定 |
| `Concat` | — | 各输入位宽之和 |
| `Resize` | — | 参数 `target_width` 与 `mode`（ZeroExtend/Truncate） |

**不支持** IEEE 1364 的自决定/上下文决定完整规则；所有位宽差异必须由前端插入 `Resize` 节点显式化。这是与 Icarus 对照（R-03）的主要风险源，golden 测试需覆盖。

#### 4.6.5 无主时钟图行为

- **零个 primary Clock 是合法的**。纯组合电路（SC-08）依赖此。
- 无主时钟时 `step_cycle` 返回错误「无主时钟」。
- 用 `step_event` 推进一个事件，或 `step_delta` 收敛到稳定。
- toggle Input 立即生效并触发 delta 收敛。
- 波形视图：`step_event` 推进也记录信号变化，`time` 字段在主时钟不存在时用事件序号代替。

#### 4.6.6 复位语义

- 控制栏「复位」按钮：
  1. 所有 **Reset 源节点** 被驱动为有效电平一个主时钟周期（同步复位在下一上升沿生效，异步复位立即生效）。
  2. 所有 **DFF 的 `init` 值**被写入（模拟上电初值）。
- 无主时钟时「复位」按钮：仅写 DFF init + 异步复位立即生效，不驱动同步复位。
- 「复位」按钮不重置 `time`；波形视图标记复位时刻为垂直参考线。

#### 4.6.7 半周期与时间表示

- 内部时间单位：**tick**。1 主时钟周期 = 2 tick。
- `SimEvent.time: u64` 仍为主时钟周期数；新增 `phase: Phase { Rising, Falling }`。
- Clock 原语在 `Rising`/`Falling` 各产生一个事件，波形视图可显示 clk 电平。
- 无主时钟图：`time` 为事件序号，`phase` 固定 `Rising`。

---

## 5. 非功能需求

| 编号 | 类别 | 需求 | 验收标准 |
|---|---|---|---|
| NFR-01 | 平台与打包 | Windows 10/11 x64；单 exe；CRT 静态链接；文案 `rust-embed` 内嵌；wgpu 优先 DX12，回退 Vulkan，再回退 **WARP adapter**（Windows 自带软件光栅） | 干净机器双击可运行；`dumpbin /dependents` 无 VC++ DLL、无额外配置 |
| NFR-02 | 技术栈 | Rust + eframe/egui + `egui-snarl`；内核零 GUI 依赖 | `verilite-core`/`verilite-sim` 的 `Cargo.toml` 无 GUI 依赖 |
| NFR-03 | 性能 | 参考机型 i5-12400 / 16GB / 1920×1080；基准 B1—B4 见 9.6 | `criterion` 基准 + CI 基线 |
| NFR-04 | 稳定性 | 解析错误、非法连线、仿真异常不崩溃 | 错误走诊断；**fuzz target：Verilog 解析器与图编辑 API；CI 每 PR 60s，nightly 1h**；无 panic |
| NFR-05 | 可测试性 | 内核与前端可无窗口测试 | CI `cargo test` 覆盖原语、图编辑、降级、解析 |
| NFR-06 | 可维护性 | crate：core / sim / frontend / emit / app / tests | 依赖方向单向 |
| NFR-07 | 可扩展性 | 新增原语不改调度循环 | trait/注册表接入 |
| NFR-08 | 可用性 | 缩放后仍可准确连线/拖拽 | 命中区域最小半径 8px |
| NFR-09 | 国际化 | 中文 + 英文；`rust-embed` 资源 | 可切换 |
| NFR-10 | 主题 | 明/暗 | 至少两套；可切换 |
| NFR-11 | 许可证 | 项目 MIT OR Apache-2.0；第三方兼容 MIT/Apache-2.0 | `cargo deny` 通过 |
| NFR-12 | 诊断上限 | 环形缓冲默认 10000 条，可配 | 超限丢最旧并计数 |
| NFR-13 | 分发形态 | 开源，GitHub Releases 单 exe + 校验和 | 发布流程文档化 |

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
└── verilite-tests/      # golden 电路, 波形回归, TB, 图等价断言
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
- `CircuitGraph` 保持层次；`FlatNetlist` 由 core 的降级（FR-SIM-12）产生。
- 仿真内核只从 `FlatNetlist` 加载。
- 节点位置只由 `LayoutData` 持有，坐标 `[f32; 2]`；`Node` 无位置字段、无 GUI 类型。
- 四态逻辑从第一行代码开始。
- 撤销/重做基于图编辑 API 的命令记录。
- `Node.name` 同图内唯一；ID 持久化稳定。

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
    pub layout: LayoutData,
    pub name_index: HashMap<String, NodeId>,   // name 唯一性索引
}

pub struct Node {
    pub kind: NodeKind,
    pub name: String,                         // 同图唯一
    pub ports: SmallVec<[PortId; 8]>,
    pub params: PrimitiveParams,
}

pub enum NodeKind {
    // 边界与源
    Input, Output, Const, Clock,
    // 存储
    Dff, Bram, Dsp,
    // FPGA 粒度
    Lut,
    // 运算节点（结构级）
    Add, Sub, Mul,
    And, Or, Xor, Not,
    Shl, Shr,
    Eq, Neq, Lt, Le, Gt, Ge,
    Mux,
    // 结构节点
    Slice, Concat, Resize,
    // 层次
    Submodule(SubmoduleRef),
}

pub struct SubmoduleRef {
    pub graph: GraphId,
    pub instance_name: String,
}

pub enum PrimitiveParams {
    None,
    Const(LogicVec),
    Lut { n_inputs: u8, table: Vec<Logic4> },   // 2 ≤ n_inputs ≤ 6
    Dff { edge: Edge, reset: ResetKind, enable: bool, init: Logic4 },
    Clock { period_cycles: u64, primary: bool }, // duty 固定 50%
    Slice { msb: u32, lsb: u32 },
    Concat { widths: SmallVec<[u32; 8]> },
    Resize { target_width: u32, mode: ResizeMode }, // ZeroExtend | Truncate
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

### 7.3 FlatNetlist（core 定义）

```rust
pub struct FlatNetlist {
    pub nodes: SlotMap<FlatNodeId, FlatNode>,
    pub signals: SlotMap<SignalId, Signal>,
    pub drivers: HashMap<SignalId, Vec<FlatNodeId>>,
    pub instance_paths: HashMap<FlatNodeId, Vec<String>>,  // 顶层为 []
}
```

### 7.4 仿真事件

```rust
pub enum Phase { Rising, Falling }

pub struct SimEvent {
    pub time: u64,             // 主时钟周期数；无主时钟时为事件序号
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

### 7.5 PortKind 兼容矩阵（FR-CG-10）

| 源 \ 目标 | Data | Clock | Reset | Enable |
|---|---|---|---|---|
| **Data** | ✅ | ❌ | ❌ | ❌ |
| **Clock** | ✅（仅观察） | ✅ | ❌ | ❌ |
| **Reset** | ✅（仅观察） | ❌ | ✅ | ❌ |
| **Enable** | ✅（仅观察） | ❌ | ❌ | ✅ |

「仅观察」：允许连接以便在波形中查看，但不改变目标端口语义；GUI 用虚线样式提示。

---

## 8. 优先级与阶段矩阵（唯一真相表）

### 8.1 阶段交付

| 阶段 | 工期（1 人全职，含 spike） | 交付需求 | 关键交付物 |
|---|---|---|---|
| **0** | 3—3.5 周（含 0.5 周 egui-snarl spike） | FR-CG-01~05、07、09、10、11；FR-GUI-01~06、17；FR-PRJ-01 | 可拖拽拼接 7.2 全部 P0 NodeKind、连线、平移缩放、撤销/重做、保存/加载（含稳定 ID） |
| **1 / MVP** | 3.5—4.5 周 | FR-SIM-01~03、05~12；FR-GUI-07、08~11、15、16 | 画布拼的电路可配主时钟/Input、仿真、连线着色、**波形**、诊断、rebuild pending；无主时钟图可交互 |
| **2** | 3—4 周（含 0.5 周 sverilogparse spike） | FR-CG-08；FR-VF-01~03、05、07、09、10、11；FR-GUI-12、13、18；FR-SIM-13；FR-PRJ-02 | 打开 V1—V5 渲染并仿真；时钟源自动识别；子模块进入/返回；封装子模块；导入宽度适配 |
| **3** | 4—6 周 | FR-CG-06；FR-PRJ-03、04；FR-VF-06、08（可选） | 导出 Verilog 并图等价回读；版本迁移；行为级扩展 |
| **4** | 持续 | FR-SIM-04；FR-GUI-14、19；FR-PRJ-05 | BRAM/DSP 桩、小地图、激励序列、VCD/CSV |

**合计 13—18 周**（阶段 0—3）。R-01/R-02 spike 已计入阶段 0/2。

### 8.2 阶段验收

- **阶段 0**：拼出含六种基础原语 + 运算节点 + 子模块的电路，保存 JSON，重开布局/视口/ID 恢复；撤销/重做 100 步可用；类型不兼容连线被拒绝。
- **阶段 1 / MVP**：计数器配主时钟、toggle Input、运行仿真，连线着色与**波形**正确；clk 电平在波形中可见；纯组合电路无主时钟时可交互仿真；delta 超限诊断；多驱动冲突产生 X；运行中改图 pending，应用修改后按 4.6.2 延续；复位按钮按 4.6.6 生效。
- **阶段 2**：V1—V5 全部正确渲染并仿真；V3 从 0 起跑（FR-VF-09）；V2 隐式扩展通过（FR-VF-10）；**V3/V4 的 clk/rst 被自动识别为 Clock/Reset 源（FR-VF-11）**；解析错误可定位；子模块可进入/返回。
- **阶段 3**：导出 Verilog 回读图等价（9.2）；版本迁移可用。
- **阶段 4**：golden 回归全绿；NFR-03 四项基准达标（9.6）。

---

## 9. 可判定性附录

### 9.1 Verilog 样例清单

#### 9.1.1 支持的门级原语（FR-VF-01）

`and, nand, or, nor, xor, xnor, not, buf` —— P0 支持前 7 个（`and` 至 `not`）+ `buf`。
`bufif1, bufif0, notif1, notif0` —— P2。

#### 9.1.2 样例

| 编号 | 样例 | 覆盖点 | 阶段 |
|---|---|---|---|
| V1 | 半加器（`assign` + 门级原语） | 组合、`assign`、表达式子集 | 2 |
| V2 | 4 位行波进位加法器（门级实例化，含 `a[7:0]=b[3:0]` 隐式扩展） | 层次、**宽度适配 Resize** | 2 |
| V3 | 4 位计数器（`always @(posedge clk)` 单条非阻塞赋值，`reg [3:0] q = 0;`） | 最简时序、**初值**、**clk 自动识别** | 2 |
| V4 | 8 位移位寄存器（`always @(posedge clk)` 内 `if (rst) ... else ...`） | **复位 if/else**、**rst 自动识别** | 2 |
| V5 | 两层嵌套：顶层实例化两个子模块 | 层次保留 | 2 |

每样例附 golden 波形（Icarus Verilog 生成，**TB 属 `verilite-tests` 交付物**，9.3 列出 TB 清单）。

### 9.2 「图等价」定义（FR-CG-06）

两张 `CircuitGraph` 图等价当且仅当：

- 忽略节点位置、折叠、视口、书签、所有 ID、名称字符串（按 name_index 重新匹配后比较结构）；
- 存在节点双射，保持 `NodeKind`、`PrimitiveParams`、端口名/方向/位宽/类型；
- 存在连线双射，保持端点与位宽；
- 子模块递归满足。

### 9.3 关键 P0 验收的测试方法

| 需求 | 测试方法 |
|---|---|
| FR-CG-07 撤销 100 步 | 脚本执行 100 次编辑后全部撤销，断言图与初始图等价（9.2） |
| FR-CG-11 ID 稳定 | 保存→加载→再保存，断言两次 JSON 的 ID 字段一致 |
| FR-SIM-05 无主时钟 | 纯组合图调 `step_cycle` 断言返回错误；调 `step_event` 断言收敛 |
| FR-SIM-10 negedge | V3 波形断言 `phase: Falling` 事件存在 |
| FR-SIM-11 rebuild 失败 | 注入非法图 → rebuild → 断言旧网表仍可 step，诊断含错误 |
| FR-SIM-12 降级路径 | 两层嵌套图降级，断言每个 FlatNode 的 instance_path 与源图一致 |
| FR-VF-09 初值 | V3 golden 波形第 0 周期 `q=0` |
| FR-VF-10 宽度适配 | V2 回读断言存在 Resize 节点，仿真与 Icarus 一致 |
| FR-VF-11 时钟识别 | V3/V4 导入后断言存在 `Clock { primary: true }` 与 `Reset` 节点 |
| FR-CG-10 类型矩阵 | 遍历 7.5 矩阵 16 种组合，断言合法/非法与 API 返回一致 |
| NFR-03 B1—B4 | 见 9.6 |

**TB 清单（`verilite-tests` 交付物）**：V1—V5 各一份 Icarus testbench，提供时钟与激励，生成 golden 波形。

### 9.4 风险表（编号化）

| 编号 | 风险 | 影响 | 应对 | 计入工期 |
|---|---|---|---|---|
| R-01 | `egui-snarl` 缩放/交互冲突 | 画布体验 | 阶段 0 前 0.5 周 spike | 是 |
| R-02 | `sverilogparse` 对 `always` 支持不足 | FR-VF-02 | 阶段 2 前 0.5 周 spike；备选自写最简子集解析 | 是 |
| R-03 | 四态 X / 位宽推断与 Icarus 不一致 | 结果争议 | 严格 IEEE 1364；4.6.4 简化点文档化；golden 对照 | 否 |
| R-04 | 降级后实例路径错位 | 回显错位 | FR-SIM-12 单测 + golden | 否 |
| R-05 | 大规模图渲染卡顿 | 交互 | 阶段 0 视口裁剪；阶段 1 文本缓存 | 否 |

### 9.5 自检清单（每次修订必过）

- [ ] MVP 描述只引用 P0 需求。
- [ ] **§4 全部 ID 都被 §8 矩阵覆盖，且每个 ID 只出现一次、单一优先级、单一阶段。**
- [ ] **每个声明支持的语法构造（4.6.4）都有明确的 NodeKind 或降级目标。**
- [ ] `verilite-core` 数据模型无任何 GUI 类型（`egui`、`eframe`、`winit` 等）。
- [ ] 9.1 每个样例的语法都在 4.6.4 声明的子集内。
- [ ] 每条 P0 验收标准可判定（有明确阈值、样例或断言方法）。
- [ ] OQ 表全部关闭或标注非阻塞。
- [ ] 退役 ID 在 §4 中标注「已退役」，不在 §8 矩阵出现。

### 9.6 NFR-03 基准电路定义

| 编号 | 基准 | 定义 | 阈值 |
|---|---|---|---|
| **B1** | 渲染 | 1000 节点（400 LUT、300 DFF、100 Input、100 Output、100 Const）+ 2000 连线；LOD 中档；缩放 100%；垂直滚动 10 秒 | 帧时间 ≤ 16ms |
| **B2** | 仿真 | 500 LUT + 500 DFF 流水线；输入翻转率 10%；10000 主时钟周期 | 总时长 ≤ 1s |
| **B3** | 加载 | B2 的项目文件，从点击到可交互 | ≤ 1s |
| **B4** | 启动 | 从 exe 双击到主窗口显示 | ≤ 2s |
| **B5** | 内存 | B2 运行 10000 周期后 RSS | ≤ 500MB |

基准电路由 `verilite-tests/benches/` 提供生成脚本，JSON 项目文件纳入仓库。

---

## 10. 开放问题（已关闭，保留记录）

| 编号 | 决策 | 状态 |
|---|---|---|
| OQ-A | 方案 A：最简 `always` + 复位 `if/else` | **已关闭** |
| OQ-01 | JSON + `version` 字段 | **已关闭** |
| **OQ-03** | **重开并拍板：新增运算/适配节点组，不收窄表达式子集** | **已关闭** |
| OQ-05 | `egui-snarl` | **已关闭** |
| OQ-06 | 1 人全职，13—18 周（含 spike），拍板后开工 | **已关闭** |
| OQ-02 | 波形库：`egui_plot` 阶梯线（阶段 1 开工前最终确认实现细节，不阻塞开工） | 待定（非阻塞） |
| OQ-04 | 行为级 Verilog 范围：阶段 3 再评估 | 待定（非阻塞） |

**开工前置条件已全部满足。**

---

## 11. 需求追溯矩阵（摘要）

| 场景 | 覆盖需求 |
|---|---|
| SC-01 打开 Verilog | FR-VF-01/02/03/07/09/10/11, FR-CG-09, FR-GUI-01/12, FR-PRJ-02, FR-CG-08 |
| SC-02 拼接并仿真 | FR-CG-01~03/07/10/11, FR-SIM-01~03/05~12, FR-GUI-02~04/08~11/16/17 |
| SC-03 修改导入电路 | FR-CG-02/07, FR-GUI-03/04, FR-SIM-11, 4.6.2 |
| SC-04 导出 Verilog | FR-CG-06, FR-PRJ-03, 9.2 |
| SC-05 深入子模块 | FR-CG-05/09, FR-GUI-12/18, FR-VF-03, FR-SIM-12 |
| SC-06 局部细节 | FR-GUI-05/06/07/13/15 |
| SC-07 输入激励 | FR-GUI-10, FR-SIM-03(Clock)/10, FR-SIM-09, 4.6.1 |
| SC-08 纯组合调试 | 4.6.5, FR-SIM-05(step_event), FR-GUI-10(无时钟 toggle) |

---

**一句话总结**：Verilite v0.4 以 `CircuitGraph`（层次化、无 GUI 类型、ID 稳定、name 唯一）为唯一真相来源，经 core 的降级产生 `FlatNetlist` 驱动四态事件仿真；`NodeKind` 补齐 20 种运算/结构节点解决 `assign` 映射目标；时钟/复位按端口名约定自动识别；无主时钟图、半周期、复位、多 Clock 语义已定义；矩阵每条 ID 单一优先级单一阶段且全覆盖；自检清单新增矩阵覆盖与语法映射两条硬性检查。**开工前置条件已全部满足，13—18 周可交付阶段 0—3。**