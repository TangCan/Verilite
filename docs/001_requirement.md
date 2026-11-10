# Verilite 需求文档

**版本**：v0.5.7（开工补丁，冻结基线）
**状态**：OQ 全部拍板；文档机械校验待 FR-TEST-01 交付后出具；源码侧校验（A5b）待阶段 0 后执行
**基线**：v0.5.6
**目标**：修复 v0.5.6 的 3 项阻塞、4 项高优先、6 项中等、2 项低优先缺陷，把 A6 口径改为可机械执行、拆分 A5/A9、为 P0 核心建立唯一清单，作为写第一行代码的唯一依据。

---

## 0. v0.5.7 修订说明

### 0.1 本轮决策与修正

| 编号 | 决策/修正 | 理由 |
|---|---|---|
| **OQ-54（拍板）** | **root 源节点导出端口名固定**：primary Clock → `clk`；非 primary Clock → `clk_<n>`；Reset → `rst`/`rst_<n>`；Enable → `en`/`en_<n>`；**FR-VF-11 识别集扩到这些前缀**；**7.7 补「模块端口名与节点端口名是两套规则」** | 修复 B2：导出名未定义导致 Dff fixture 双射必然失败 |
| **OQ-55（拍板）** | **FR-GUI-04 诊断按类型分派**：DFF → `DffParamsInvalid`；LUT 含 X → `LutXTableUnsupported`；位宽 → `WidthMismatch`；其余 → **`ParamInvalid`（新增）** | 修复 B3：`DffParamsInvalid` 被误传播到非 DFF 参数 |
| **OQ-56（拍板）** | **A6 口径改为「§4 任一行需求/验收列去除 Markdown 后与基线不同 ⇒ 该 ID 必须在 §0.6 出现」**；措辞变更也入表 | 修复 H1：「语义变更」不可判定，连续三版被违反 |
| **OQ-57（拍板）** | **A5 拆 A5a（文档侧，现在可执行）/ A5b（源码侧，crate 不存在时 SKIP 而非 PASS）**；**A9 拆 A9a（重复定义，可脚本化）/ A9b（跨节字段一致，人工）** | 修复 H2 / M2：A5 无从成立；A9 降级理由不成立 |
| **OQ-58（拍板）** | **加载期不变量校验**：FR-PRJ-01 加载后执行与编辑 API 同一套校验；失败拒绝加载并诊断；**P0 `version` 不匹配 = 拒绝 + `VersionMismatch`**（迁移留阶段 3）；**FR-VF-01 导入结果经同一校验入口落库** | 修复 H3：加载期校验缺失 |
| **OQ-59（拍板）** | **Clock 边界未连接改为实例级降效 + Warning**：该实例时序逻辑不推进（clk 恒 Z→X，DFF 保持），其余正常仿真；降级成功但发 **`ClockBoundaryUnconnected`**；GUI「不可仿真」标注只针对该实例 | 修复 H4：与 FR-SIM-09/12 冲突 |
| **OQ-60（拍板）** | **P0 核心 20 种唯一清单**（见 7.9）；A10 改为「各处『20 种』与该清单长度一致，且清单 = NodeKind 31 − P1 运算 9 − Bram/Dsp 2」 | 修复 M1：A10 前半句不可执行 |
| **OQ-61（拍板）** | **FR-VF-11 primary 归属按模块端口声明顺序** | 修复 M4：顺序未定义导致 V3/V4 断言不稳 |
| **OQ-62（拍板）** | **§4.5 标题改为「项目、持久化与工具链」**（不重编号） | 修复 M3：FR-TEST-01 分类错 |

### 0.2 阻塞级修复

| 阻塞 | 修复 |
|---|---|
| **B1** fixture 只覆盖 17/26 kind | 9.3.1 补 9 种 P1 运算（`Mul/Shl/Shr` 一行；`Eq/Neq/Lt/Le/Gt/Ge` 一行且 Output 位宽 = 1）；Dff 改 2 Input（d、rst）；Submodule 增第二份 Clock 边界 fixture |
| **B2** root 源节点导出名未定义 | OQ-54：4.6.10 + 7.7 + FR-VF-11 三处同步 |
| **B3** `DffParamsInvalid` 误传播 | OQ-55：按类型分派 + 新增 `ParamInvalid` |

### 0.3 高优先修复

| 高 | 修复 |
|---|---|
| **H1** A6 在引入版就失败 | OQ-56：§0.6 补 5 行（FR-VF-01、FR-PRJ-02、FR-VF-02、FR-GUI-04、FR-GUI-24）；A6 口径改为「行文本变更即入表」 |
| **H2** A5 无从成立 | OQ-57：A5a/A5b 拆分；§9.5 第 928 行改 `[x] A5a / [ ] A5b（阶段 0 后）`；§9.5 表头改逐条标注「人工 / 机械 / 待源码」 |
| **H3** 加载期校验缺失 | OQ-58：FR-PRJ-01 + FR-VF-01 补校验入口；`VersionMismatch` P0 行为 |
| **H4** Clock 边界降级冲突 | OQ-59：实例级降效 + `ClockBoundaryUnconnected` Warning |

### 0.4 中等/低优先修复

| # | 修复 |
|---|---|
| **M1** A10 前半句不可执行 | OQ-60：§7.9 立 P0 核心 20 种唯一清单；A10 改为与清单对比 |
| **M2** A9 降级理由不成立 | OQ-57：A9a 脚本化 / A9b 人工 |
| **M3** FR-TEST-01 分类错 | OQ-62：标题改「项目、持久化与工具链」 |
| **M4** FR-VF-11 primary 顺序未定义 | OQ-61：按模块端口声明顺序 |
| **M5** Submodule fixture 零覆盖 Clock 边界 | 9.3.1 增第二份 fixture |
| **M6** Dff fixture 驱动不足 | 9.3.1 Dff 改 2 Input |
| **L1** FR-VF-10 / FR-SIM-07 丢 OQ 引用 | 按 H1 机械口径入 §0.6 自动覆盖 |
| **L2** 「开工前置条件已全部满足」与 B1—H4 冲突 | 状态行与结尾断言改为「OQ 全部拍板；文档机械校验待 FR-TEST-01 交付后出具；源码侧校验待阶段 0 后执行」 |

### 0.5 验收列变更（对照 v0.5.6，§0.6 逐 ID 表见 0.7）

| 位置 | 变更 | 类别 |
|---|---|---|
| FR-VF-01 | 补「单模块 `.v` 导入时该模块即 root 图；导入结果经同一校验入口落库」 | 语义变更 |
| FR-PRJ-02 | 补「单模块 `.v` 导入时该模块即 root 图」 | 语义变更 |
| FR-VF-02 | 补「不支持形式有明确错误；复位值不一致报错 `DffParamsInvalid`」 | 语义变更 |
| FR-GUI-04 | 验收改为按类型分派诊断码 | 语义变更 |
| FR-GUI-24 | 删「7 天」时间戳；改为「无匹配实例的条目高亮并附 `StimulusKeyOrphaned` 诊断」 | 语义变更 |
| FR-CG-11 | 删交叉引用（措辞） | 措辞变更 |
| FR-SIM-07 | 删交叉引用（措辞） | 措辞变更 |
| FR-VF-10 | 删交叉引用（措辞） | 措辞变更 |

**本轮无新增压缩**；§9.5 第 14 项要求「删除必须在 §0.5 表记录」。

### 0.6 CI 机械校验（阶段 0 交付，非本轮已落地）

`tools/check_doc.py` 是 **FR-TEST-01（P0 阶段 0 首周交付）**。交付前，本文档中所有「CI 强制执行」均指「阶段 0 交付后强制执行」。脚本仅依赖 Python 3.10+ 标准库，执行以下断言：

| 断言 | 检查内容 | 状态 |
|---|---|---|
| A1 | §4 全部 ID 被 §8 矩阵覆盖，无重复、无跨阶段 | 可执行 |
| A2 | 4.6.4 声明的语法构造都有 NodeKind 或降级目标 | 可执行 |
| A3 | 每个 NodeKind 的 PortKind 产出在 7.5.1 有定义；产出规则保证层次边界可传递 | 可执行 |
| A4a | 4.6.10 映射覆盖 §7.2 全部 NodeKind（31 种） | 可执行 |
| A4b | FR-CG-06 测试范围 26 = 31 − 源节点 3 − Bram/Dsp 2 | 可执行 |
| A5a | **文档侧**：§7.2 `name_index` 标注 `#[serde(skip)]` | **可执行** |
| A5b | **源码侧**：`verilite-core` 源码无 GUI 类型引用 | **crate 不存在时 SKIP** |
| A6 | **§4 任一行需求/验收列去除 Markdown 后与基线不同 ⇒ 该 ID 必须在 §0.6 出现**；措辞变更也入表 | 可执行（git diff 取基线） |
| A7 | 附录编号与正文引用一致（B1—B5、OQ、R、DiagCode） | 可执行 |
| A8 | §7.8 枚举定义完整；代码块无 Markdown 标记泄漏 | 可执行 |
| A9a | **重复定义检测**：`pub (struct\|enum) (\w+)` 计数，0 重复 | **可执行，纳入 CI** |
| A9b | **跨节字段级一致**（人工） | 人工 |
| A10 | **各处「20 种」与 §7.9 P0 核心清单长度一致；清单 = NodeKind 31 − P1 运算 9 − Bram/Dsp 2** | **可执行** |

### 0.7 逐 FR ID 语义变更表（A6 例外判定依据）

| FR ID | v0.5.6 语义 | v0.5.7 语义 | 变更原因 |
|---|---|---|---|
| FR-CG-15 | 编辑 API 运行时拒绝子图源节点 | 不变（措辞） | OQ-41/OQ-49 |
| FR-SIM-12 | 已删除实例键不填入，除非重新实例化匹配 | 不变（措辞） | OQ-44/OQ-50 |
| FR-SIM-15 | 孤图激励约定（orphaned 标记 + 7 天规则） | 已删除实例键管理（`removed_instance_keys`，加载时立即诊断） | OQ-41/OQ-50 |
| FR-GUI-22 | 孤图不显示 | root Input 与子图边界 Input 分组显示；Clock 边界未连接标注 | OQ-41/OQ-59 |
| FR-GUI-23 | 孤图标记 orphaned | 子图管理面板（name、引用计数、删除入口） | OQ-41 |
| FR-VF-11 | 端口名识别（无 root 限定） | 仅 root 端口按名识别；子模块端口按用法推断；**primary 按模块端口声明顺序**；**识别集扩到 `clk_<n>`/`rst_<n>`/`en_<n>`** | OQ-43/OQ-54/OQ-61 |
| FR-TEST-01 | 不存在 | `tools/check_doc.py`（P0 阶段 0 首周交付） | OQ-47 |
| **FR-VF-01** | 结构化 Verilog 解析 | **补「单模块 `.v` 导入时该模块即 root 图；导入结果经同一校验入口落库」** | OQ-52/OQ-58 |
| **FR-PRJ-02** | 打开 Verilog 渲染为积木图 | **补「单模块 `.v` 导入时该模块即 root 图」** | OQ-52 |
| **FR-VF-02** | `always` + 复位 if/else | **补「不支持形式有明确错误；复位值不一致报错 `DffParamsInvalid`」** | OQ-49/OQ-55 |
| **FR-GUI-04** | 属性面板 | **验收改为按类型分派诊断码（DFF → `DffParamsInvalid`；LUT X → `LutXTableUnsupported`；位宽 → `WidthMismatch`；其余 → `ParamInvalid`）** | OQ-55 |
| **FR-GUI-24** | 已删除实例键管理（含 7 天） | **删「7 天」时间戳；改为「无匹配实例的条目高亮并附 `StimulusKeyOrphaned` 诊断」** | OQ-50 |
| **FR-CG-11** | ID 稳定 | 不变（措辞；删交叉引用） | H1 机械口径 |
| **FR-SIM-07** | DFF 语义 | 不变（措辞；删交叉引用） | H1 机械口径 |
| **FR-VF-10** | 导入宽度适配 | 不变（措辞；删交叉引用） | H1 机械口径 |
| **FR-PRJ-01** | 保存/加载 | **补「加载后执行与编辑 API 同一套不变量校验；`version` 不匹配 P0 拒绝 + `VersionMismatch`」** | OQ-58 |
| **FR-SIM-09** | 未连接输入默认 Z | 不变；**4.6.5 Clock 边界未连接改为实例级降效** | OQ-59 |
| **FR-SIM-12** | 降级签名 | 不变；**Clock 边界未连接降级成功 + Warning** | OQ-59 |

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
- **异步复位导入 P0 不支持**：仅画布拼接可用（OQ-18）。
- **未实例化子图不提供单独试跑**（OQ-51）：源节点只允许存在于 root 图；子图调试需先实例化。

### 1.4 MVP 定义（阶段 1a，仅 P0）

**MVP = 阶段 0 + 阶段 1a 的 P0 项**：

> 用户能在画布上拼接含 Input、Output、Const、Clock、Reset、Enable、DFF、LUT 及 11 种 P0 核心运算节点的电路；配置主时钟、Input toggle、Reset/Enable toggle；运行仿真并看到连线按 **0/1/X/Z** 着色回显与**波形**；项目可保存/加载/撤销；可新建子图并实例化为子模块。**不含** Verilog 导入、子模块导航、导出、P1 运算节点、P1 GUI（LOD/内联查看）。

**阶段 1a 交付含 P1 GUI（FR-GUI-07/15），但不属于 MVP 验收。**

---

## 2. 术语

| 术语 | 定义 |
|---|---|
| **Project** | 多图容器：`HashMap<GraphId, CircuitGraph>`、`root: GraphId`、`StimulusConfig`、`version` |
| **CircuitGraph** | 单张层次化电路图，含 `name`（Project 内唯一） |
| **StimulusConfig** | Project 级激励配置，键为 `InstancePath`（按实例独立，OQ-29） |
| **InstancePath** | 实例路径 + 节点名；顶层为 `[name]`；子图内为 `[outer_name, inner_name]` |
| **FlatNetlist** | 由 Project 降级得到的平坦网表，含按 `InstancePath` 索引的激励 |
| **P0 核心运算节点** | Add、Sub、And、Or、Xor、Not、LogicNot、Mux、Slice、Concat、Resize（11 种） |
| **P1 运算节点** | Mul、Shl、Shr、Eq、Neq、Lt、Le、Gt、Ge（9 种） |
| **P0 核心 20 种** | 见 §7.9 唯一清单 |
| **LogicVec** | 位向量，每 bit 为 `Logic4` |
| **四态逻辑（Logic4）** | `0 / 1 / X / Z` |
| **tick** | 内部最小时间单位；P0 主时钟 1 周期 = 2 tick |
| **主时钟** | `step_cycle` 驱动的时钟，P0 root 图唯一 `primary: true` |
| **图等价** | 结构等价，忽略名称/ID/布局（9.2.1）；不含源节点，不含 Lut |
| **严格等价** | 含名称/ID/布局的等价（9.2.2，撤销用） |
| **功能等价** | 仿真变化点一致（9.2.3；Lut 用） |
| **边界节点** | 子图内 Input/Output 节点，`PortKind` 可配置；顶层 Input/Output 也是边界节点（OQ-45） |
| **根图（root）** | Project 的入口图；Clock/Reset/Enable 节点只允许存在于 root 图（OQ-41） |
| **子图** | 非 root 的 CircuitGraph；时钟/复位/使能通过边界 Input/Output 表达 |
| **未实例化子图** | 未被 root 通过 Submodule 链引用到的子图；不提供单独试跑（OQ-51） |
| **已删除实例键** | 已删除实例的 `StimulusConfig` 键；`removed_instance_keys` 记录 `(InstancePath, GraphId)`（OQ-44/OQ-50） |
| **root 图导入约定** | 单模块 `.v` 导入时该模块即 root 图（OQ-52） |
| **模块端口名 vs 节点端口名** | 模块端口名是导出 Verilog 的标识符（root 源节点固定为 `clk`/`rst`/`en`，见 4.6.10）；节点端口名是 `Add.in0` 等（见 7.7）。两套规则独立 |

---

## 3. 用户与场景

### 3.1 目标用户

- **学习者**：通过积木拼接理解原语、组合/时序逻辑和信号传播。
- **原型设计者**：用 Verilog 描述小电路，导入后可视化检查、手动调整、快速仿真。
- **教学者**：用可视化画布演示电路结构和仿真行为。

### 3.2 核心场景

| 编号 | 场景 | 描述 |
|---|---|---|
| SC-01 | 打开 Verilog 查看 | 打开 `.v`，解析并渲染结构级积木图（含时钟/复位源） |
| SC-02 | 拼接并仿真 | 拖积木、连线、设参数、配激励、运行、看回显与波形 |
| SC-03 | 修改导入电路 | 在渲染图上增删节点/连线，再仿真 |
| SC-04 | 导出 Verilog | 将拼接电路导出为结构化 Verilog |
| SC-05 | 深入子模块 | 双击子模块进入，面包屑返回 |
| SC-06 | 局部细节 | 缩放/平移查看端口名、位宽、真值表、DFF 状态 |
| SC-07 | 输入激励驱动 | 手动 toggle Input、Reset、Enable；配置 Clock |
| SC-08 | 纯组合电路调试 | 无 Clock 时拼接 `Input → 运算节点 → Output` 并观察输出 |
| SC-09 | 新建/删除子图 | 新建子图、配置边界端口、实例化；删除未被引用的子图 |
| SC-10 | 多实例独立激励 | 同一子图被父图实例化两次，两个实例各自配置激励 |
| SC-11 | 已删除实例键管理 | 删除实例后其激励键保留在 `removed_instance_keys`；重新实例化可恢复；可手动清理 |

---

## 4. 功能需求

### 4.1 CircuitGraph 核心模型

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-CG-01 | 定义 Node/Port/Wire/PrimitiveParams/SubmoduleRef/LayoutData/**Project/StimulusConfig** | P0 | 0 | JSON 序列化/反序列化；可构建含子图的 4 位计数器 |
| FR-CG-02 | 图编辑 API：增删节点、连接/断开、改参数、移动节点；级联删除（删节点级联删端口/连线/LayoutData/name_index；删子模块实例不删子图） | P0 | 0 | GUI 走 API；级联删除单测；删实例后子图仍存在且可被其他实例引用 |
| FR-CG-03 | 画布连线位宽严格相等，不兼容拒绝 | P0 | 0 | 错误含端口路径 |
| FR-CG-04 | LayoutData：位置、折叠、视口、书签；位置只由 LayoutData 持有。「可持久化」由 FR-PRJ-01 覆盖，**合并理由：避免重复** | P0 | 0 | 坐标 `[f32; 2]`；不参与仿真语义 |
| FR-CG-05 | 层次化子模块：`SubmoduleRef { graph: GraphId }`；实例名由 `Node.name` 承载 | P0 | 0 | 两层嵌套；接口映射含类型 |
| FR-CG-06 | 图 → 结构化 Verilog 导出（`verilite-emit`）；**逐 NodeKind 互逆测试范围 26 种 = 25 图等价 + 1 Lut 功能等价** | P1 | 3 | 25 种图等价（9.2.1）+ Lut 功能等价（9.2.3）；Dff 仅 4 组合断言图等价 |
| FR-CG-07 | 撤销/重做：所有图编辑 API 可撤销 | P0 | 0 | 100 步；撤销后**严格等价**（9.2.2） |
| FR-CG-08 | 自动布局：导入后按拓扑层级生成初始位置 | P0 | 2 | 分层，Input 最左、Output 最右；无节点重叠 |
| FR-CG-09 | 子模块接口映射：模块 `input/output` ↔ 边界节点；类型一一对应 | P0 | 0 | 端口名/方向/位宽/PortKind 一一对应；模块名 = `CircuitGraph.name` |
| FR-CG-10 | 类型兼容矩阵（PortKind） | P0 | 0 | 7.5.2 矩阵；API 与 GUI 一致 |
| FR-CG-11 | ID 稳定性：`HashMap<NodeId, Node>` + `next_id: u64`，单调递增、永不复用；`Node.name` 同图唯一；`name_index` 派生不序列化 | P0 | 0 | 保存/加载 ID 不漂移；删除后新增节点 ID 不复用；改名提示丢状态 |
| FR-CG-12 | **边界节点 PortKind 可配置**：任何层级 Input/Output 一律携带 `PrimitiveParams::Boundary { port_kind }`，默认 Data（OQ-45）；子图边界 PortKind 决定父图 Submodule 端口 | P0 | 0 | 顶层 Input/Output 也携带 Boundary；子图 clk 边界 PortKind=Clock，父图 Clock 可连入 |
| FR-CG-13 | 子图删除：Project 中删除未被实例引用的子图；有引用时拒绝并提示引用位置；删除时级联清理该子图的 `removed_instance_keys` 条目（OQ-44） | P0 | 0 | 无引用子图可删；有引用时拒绝并诊断 `SubgraphReferenced`；删后 `removed_instance_keys` 无该图条目 |
| FR-CG-14 | `CircuitGraph.name: String`，Project 内唯一 | P0 | 0 | 保存/加载 name 恢复；重名被拒绝 |
| FR-CG-15 | **时钟节点位置约束**：**Clock/Reset/Enable 节点只允许存在于 root 图**（OQ-41）；**由图编辑 API 运行时校验**（OQ-49）；root 图内**至多一个 primary Clock**；子图插入这三类节点返回 `Err(SourceNodeNotRoot)`；root 图第二个 primary 返回 `Err(PrimaryClockConflict)` | P0 | 0 | 子图调色板不提供 Clock/Reset/Enable；子图内插入返回 `SourceNodeNotRoot`；root 图第二个 primary 返回 `PrimaryClockConflict` |
| FR-CG-16 | **改名迁移**：编辑 API 改名时自动迁移 `StimulusConfig` 键（OQ-39）；**Submodule 实例改名是前缀递归迁移**（多段路径全部迁移）；`CircuitGraph.name` 改名不动 InstancePath，但改导出模块名；迁移失败（新名冲突）则拒绝改名 | P0 | 0 | 节点改名后激励保留；Submodule 改名后子树全部迁移；子图 name 改名后导出模块名更新；冲突时拒绝并诊断 |

### 4.2 仿真内核

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-SIM-01 | `Logic4`/`LogicVec`，IEEE 1364 四态真值表 | P0 | 1a | `0 & X = 0`、`1 \| X = 1`；单测覆盖 |
| FR-SIM-02 | 事件驱动 + delta cycle，上限可配（默认 1000） | P0 | 1a | 达上限报错，不崩溃 |
| FR-SIM-03 | 原语：LUT、DFF、Input、Output、Const、Clock、Reset、Enable 及 P0 核心 11 种运算 | P0 | 1a | 每原语单测；Reset/Enable 语义见 4.6.9 |
| FR-SIM-04 | 原语：BRAM、DSP | P2 | 4 | 行为级桩 |
| FR-SIM-05 | 接口：`step_cycle`、`step_event`、`step_delta`、`query_signal`、`query_waveform`、`rebuild(&FlatNetlist)` | P0 | 1a | 零 GUI 依赖；激励从 `FlatNetlist.stimulus` 读取 |
| FR-SIM-06 | 波形历史：每信号最近 N 变化点，N 默认 10000 | P0 | 1a | 按变化点存储；B5 内存核算 |
| FR-SIM-07 | DFF：边沿、同步/异步复位、使能、初值、独立复位值 | P0 | 1a | `Dff { edge, reset, enable, init: LogicVec, reset_value: Option<LogicVec> }`；初值默认 X；使能需 Enable 源驱动；归一化见 4.6.10 |
| FR-SIM-08 | 多驱动：冲突输出 X 并诊断 | P0 | 1a | 诊断含冲突源；`drivers: Vec` |
| FR-SIM-09 | 未连接输入默认 Z；Z 视为 X；无 resolution/pullup/tri-state | P0 | 1a | 单测覆盖 Z 参与运算；**Clock 边界未连接例外见 4.6.5** |
| FR-SIM-10 | 时间：`time: u64` = tick；`cycle: Option<u64>`；`delta: u32`；root 主时钟 `period_cycles = 1` | P0 | 1a | negedge 可被观察；同 tick 多变化可排序；主时钟唯一性由 FR-CG-15 保证 |
| FR-SIM-11 | 运行中 `rebuild`：改图暂停，点「应用修改」后重建 | P0 | 1a | 失败保留旧网表；成功按 4.6.2 延续 |
| FR-SIM-12 | 降级签名：`(&Project, GraphId) → Result<FlatNetlist, Error>`；解析 `Project.stimulus` 按实例路径填入 `FlatNetlist.stimulus`；**已删除实例键不填入，除非重新实例化匹配**；**Clock 边界未连接：降级成功 + `ClockBoundaryUnconnected` Warning** | P0 | 1a | 两层嵌套降级；`stimulus` 按实例路径索引；已删除实例键不填入；Clock 边界未连接发 Warning |
| FR-SIM-13 | 编辑期多驱动警告 | P1 | 2 | 不阻止连接，GUI 高亮冲突端口 |
| FR-SIM-14 | P1 运算节点：Mul、Shl、Shr、Eq、Neq、Lt、Le、Gt、Ge 的仿真语义 | P1 | 1b | 每节点单测 |
| FR-SIM-15 | **已删除实例键管理**：删除实例时其 `InstancePath` 加入 `removed_instance_keys`（`Vec<RemovedInstanceKey>`，字段 `{path, graph}`）；**重新实例化按 `(InstancePath, GraphId)` 匹配恢复**；**加载项目时对无匹配实例的条目立即发 `StimulusKeyOrphaned`（Info）**；FR-GUI-24 可查看/清理 | P0 | 1a | 删实例→键进 removed；重新实例化同 `(path, graph)` → 恢复；不匹配不恢复；加载时无匹配条目诊断立即发出 |

### 4.3 Verilog 前端

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-VF-01 | 结构化 Verilog：模块、实例化、门级原语（9.1.1）、`assign`（4.6.4）；**单模块 `.v` 导入时该模块即 root 图**（OQ-52）；多模块导入时顶层模块为 root，其余为子图；**导入结果经与编辑 API 同一校验入口落库**（OQ-58） | P0 | 2 | V1、V2、V5 通过；V3/V4 导入后为 root 图；导入失败经 `SourceNodeNotRoot`/`PrimaryClockConflict`/`DffParamsInvalid` 诊断 |
| FR-VF-02 | `always @(posedge/negedge clk)` 单条非阻塞赋值及同步复位 `if/else`；异步复位导入 P0 不支持；**不支持形式报错而非静默忽略**；**复位分支常量必须等于 `reset_value`（若设置）或声明初值，否则报错 `DffParamsInvalid`** | P0 | 2 | V3、V4 通过；异步复位导入报错；不支持形式有明确错误；复位值不一致报错 `DffParamsInvalid` |
| FR-VF-03 | 层次保留 | P0 | 2 | V5 通过 |
| ~~FR-VF-04~~ | ~~仿真前展开~~ **已退役，合并入 FR-SIM-12** | — | — | — |
| FR-VF-05 | 保留源码位置 | P1 | 2 | 点击定位源码行 |
| FR-VF-06 | 行为级语法降级 | P2 | 3 | 不阻塞 P0/P1 |
| FR-VF-07 | 解析错误报告：文件、行、列、消息；诊断面板可见 | P0 | 2 | 不崩溃；诊断面板有完整定位信息 |
| FR-VF-08 | 厂商原语识别 | P2 | 3 | Yosys 网表补充 |
| FR-VF-09 | 声明初值解析 | P0 | 2 | V3 从 0 起跑 |
| FR-VF-10 | 导入宽度适配：插入 Resize 节点；P0 仅 ZeroExtend/Truncate | P0 | 2 | V2 通过；按位宽判 mode |
| FR-VF-11 | **root 图端口识别**：仅对 root 图端口按名约定识别——`clk`/`clock`/`clk_<n>` → Clock，`rst`/`reset`/`nrst`/`resetn`/`rst_<n>` → Reset，`en`/`enable`/`ce`/`en_<n>` → Enable；默认同步复位；**root 尚无 primary Clock 时，按模块端口声明顺序，第一个被识别的 Clock 置 `primary = true`**（诊断 + 可覆盖）；识别结果诊断提示；用户可覆盖。**子模块端口按用法推断**：出现在 `always` 敏感列表 → Clock 边界、出现在复位条件 → Reset 边界、出现在使能条件 → Enable 边界，否则 Data（OQ-43）；推断结果诊断提示；用户可覆盖 | P0 | 2 | V3/V4 root 时钟源自动识别且 primary 置位（按声明顺序）；V5 子模块 clk 端口推断为 Clock 边界；诊断有提示；可改 PortKind |

### 4.4 积木画布（GUI）

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-GUI-01 | 节点渲染：P0 核心 20 种 NodeKind 可区分（**唯一清单见 §7.9**） | P0 | 0 | 形状/图标/端口可辨 |
| FR-GUI-02 | 调色板：覆盖 P0 核心 20 种（**唯一清单见 §7.9**）；**子图内调色板不提供 Clock/Reset/Enable**（OQ-41） | P0 | 0 | root 图可拖出全部 20 种；子图缺 3 源 |
| FR-GUI-03 | 连线交互，按 7.5.2 校验 | P0 | 0 | 不兼容拒绝并高亮 |
| FR-GUI-04 | 属性面板：LUT、DFF、Const、边界 PortKind、运算参数；修改同步 Project 模型；**非法值按类型分派诊断**：DFF 参数 → `DffParamsInvalid`；LUT 表含 X → `LutXTableUnsupported`；位宽不符 → `WidthMismatch`；其余非法值 → `ParamInvalid`（OQ-55） | P0 | 0 | 修改同步 `Project`；四类诊断按类型分派 |
| FR-GUI-05 | 平移/缩放；缩放后编辑不错位 | P0 | 0 | 坐标转换正确；缩放后拖拽/连线命中准确 |
| FR-GUI-06 | 视口裁剪 | P0 | 0 | 阶段 0 自测：500 节点图帧时间 ≤ 33ms；最终 B1 |
| FR-GUI-07 | 语义缩放（LOD）三档 | P1 | 1a | 远/中/近 |
| FR-GUI-08 | 仿真回显：连线按 0/1/X/Z 着色，活跃节点高亮，单步有短暂反馈 | P0 | 1a | 四态可区分；单步变化可见 |
| FR-GUI-09 | 控制栏：单步、运行 N（默认 100，上限 10^6）、暂停、复位、应用修改；无主时钟：单步 = `step_event`，运行 N = N 次 `step_delta` | P0 | 1a | 与内核接口对应 |
| FR-GUI-10 | 激励面板：Input toggle、Clock 启停、Reset toggle、Enable toggle | P0 | 1a | 四类源可驱动；时序见 4.6.1、4.6.9 |
| FR-GUI-11 | 波形视图；选中连线后聚焦 | P0 | 1a | clk 电平可见；聚焦生效 |
| FR-GUI-12 | 层次导航 | P1 | 2 | 至少两层 |
| FR-GUI-13 | 聚焦与定位 | P1 | 2 | 前缀匹配 |
| FR-GUI-14 | 小地图 | P2 | 4 | 点击跳转 |
| FR-GUI-15 | 节点内联查看 | P1 | 1a | 中/近 LOD |
| FR-GUI-16 | 诊断面板：错误可点击定位到节点 | P0 | 1a | 分级；可清空 |
| FR-GUI-17 | 撤销/重做快捷键 | P0 | 0 | 与 FR-CG-07 一致 |
| FR-GUI-18 | 创建/封装子模块 | P1 | 2 | 封装后可进入 |
| FR-GUI-19 | 激励序列加载 | P2 | 4 | 格式文档化 |
| FR-GUI-20 | 新建子图：Project 新建空图、输入 `name`、配置边界 Input/Output 及 PortKind、父图实例化为 Submodule；**子图调色板不提供 Clock/Reset/Enable** | P0 | 0 | 可建含 clk/rst 边界的子图并实例化连线；name 唯一；子图内无法拖出源节点 |
| FR-GUI-21 | P1 运算节点渲染与调色板 | P1 | 1b | 9 种可拖出、渲染、编辑 |
| FR-GUI-22 | StimulusConfig 面板：按实例路径列出 Clock 周期/primary、Reset active_low/value、Enable value；Input 待生效值；**root Input 与子图边界 Input 分组显示**；**Clock-kind 边界未连接时标注「该实例时序逻辑不推进」**（OQ-59） | P0 | 0 | 列表粒度为实例路径；同一子图两次实例化各自独立；分组显示；未连接 Clock 边界标注 |
| FR-GUI-23 | 子图管理面板：列出全部子图（含 name）、引用计数、删除入口（未引用可删） | P0 | 0 | 与 FR-CG-13、FR-CG-14 一致 |
| FR-GUI-24 | **已删除实例键管理面板**：列出 `removed_instance_keys` 条目（路径 + GraphId）；提供「恢复」（若当前有匹配实例）与「清理」操作；**无匹配实例的条目高亮并附 `StimulusKeyOrphaned` 诊断** | P0 | 1a | 条目可见；恢复与清理生效；无匹配条目高亮 |

### 4.5 项目、持久化与工具链

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-PRJ-01 | 保存/加载（JSON + `version` + 稳定 ID + 多图集合 + StimulusConfig 按实例路径索引 + `removed_instance_keys`）；**加载后执行与编辑 API 同一套不变量校验**（源节点位置、primary 唯一、DFF 参数、PortKind 兼容）；**`version` 不匹配 P0 行为 = 拒绝加载 + `VersionMismatch`**（迁移留阶段 3） | P0 | 0 | 布局/视口/激励值/ID/全部子图/name/removed keys 恢复；校验失败拒绝加载并诊断；版本不匹配拒绝 |
| FR-PRJ-02 | 打开 Verilog 渲染为积木图；自动布局生效；可另存项目；**单模块 `.v` 导入时该模块即 root 图**（OQ-52） | P0 | 2 | 不改源文件；布局生效；单模块导入为 root |
| FR-PRJ-03 | 导出结构化 Verilog | P1 | 3 | 由 FR-CG-06 覆盖 |
| FR-PRJ-04 | 版本迁移 | P1 | 3 | v1 → 当前 |
| FR-PRJ-05 | 波形导出 VCD/CSV | P2 | 4 | 时间戳与 tick 一致 |
| **FR-TEST-01** | **`tools/check_doc.py`（A1—A8、A9a、A10）交付** | P0 | 0 | 阶段 0 首周提交；CI 强制执行 |

### 4.6 仿真语义补充

#### 4.6.1 Input toggle 时序

- 有时钟图：toggle 写入待生效值，下一主时钟上升沿生效。
- 无时钟图：toggle 立即生效并 delta 收敛。
- 暂停状态：画布立即更新；有时钟图在下一沿生效，无时钟图立即收敛。
- 待生效值随项目持久化（`StimulusConfig`，键为实例路径）。
- 自动运行时同样在下一沿（有时钟）或立即（无时钟）生效。

#### 4.6.2 rebuild 状态延续

- 匹配键：实例路径 + 节点名（`InstancePath`）。顶层路径 `[name]`。
- `Node.name` 同图内唯一；改名迁移键（FR-CG-16）。
- 匹配上的 DFF 保留状态；匹配不上初始化为 X；运算/LUT/Const 保持参数；Input 保留待生效值；Clock/Reset/Enable 从 `StimulusConfig` 按 `InstancePath` 恢复。
- 波形历史：P0 清空并标记断点。
- pending 状态：UI 标识，提供「应用修改」/「丢弃修改」。
- 撤销不回滚仿真时间。
- 改名等同删除旧名 + 插入新名（图状态）；但 `StimulusConfig` 键由 FR-CG-16 迁移，激励不丢。

#### 4.6.3 Z 语义

- 未连接输入为 Z；Z 在 `&`/`|`/`^`/`!` 中按 X 处理。
- 无 resolution；不支持 pullup/pulldown/tri-state。
- 多驱动冲突输出 X。

#### 4.6.4 `assign` 表达式子集与位宽规则

**运算符**：`+ - * & | ^ ~ ! == != < <= > >= << >> ?:`
**不含**：`/`、`%`、`**`、`>>>`、归约运算符、实数、字符串、系统函数。
**位选/切片**：`a[i]`、`a[msb:lsb]`。
**拼接**：`{a, b}` 一级。
**常量**：十进制、`N'bX`、`N'hX`、`N'dX`。

**位宽规则**：

| 节点 | 输入位宽约束 | 输出位宽 |
|---|---|---|
| `Add/Sub` | 两输入 Resize 到赋值目标位宽 | 同目标位宽；LHS→RHS 位宽回传 |
| `Mul` | 两输入 Resize 到目标位宽 | 目标位宽 |
| `And/Or/Xor/Not` | 输入相等 | 同输入 |
| `LogicNot`（`!`） | 输入任意 | **1 bit** |
| `Shl/Shr` | 数据位宽 = 输出；移位量任意 | 同数据位宽 |
| `Eq/Neq/Lt/Le/Gt/Ge` | 两输入相等 | **1 bit** |
| `Mux` | 两数据相等，选择 1 bit | 同数据 |
| `Slice` | — | 参数 `msb:lsb` |
| `Concat` | — | 各输入之和 |
| `Resize` | — | 参数 `target_width` + `mode` |

**ResizeMode 与 signed 立场**（OQ-22、OQ-31）：
- `ResizeMode { ZeroExtend, SignExtend, Truncate }`。
- P0 只支持 `ZeroExtend` 与 `Truncate`；`SignExtend` 排 P1。
- P0 不支持 signed 类型；导入 `$signed` 或 `signed` 声明报错。
- 导出形式统一为隐式赋值 `assign w[W-1:0] = a;`；导入器比较 W 与 a 位宽判定 mode：W 宽 → ZeroExtend，W 窄 → Truncate。

**LHS→RHS 位宽回传**：`assign lhs = a OP b`，先确定 `lhs` 位宽 `W`，为 `a`、`b` 插入 Resize 到 `W`，运算输出 `W`。嵌套表达式递归应用。

**不支持** IEEE 1364 完整自决定/上下文决定规则；所有差异显式化为 Resize。R-03 由 golden 对照 Icarus 覆盖。

#### 4.6.5 无主时钟图行为

- 零个 primary Clock 合法。
- 一个 primary Clock 合法（由 FR-CG-15 保证唯一）。
- `step_cycle` 在零个 primary Clock 时返回错误「无主时钟」。
- 用 `step_event` 推进一个事件，或 `step_delta` 收敛。
- toggle Input/Reset/Enable 立即生效并收敛。
- 波形横轴用 tick；无主时钟时 tick 由事件推进递增。
- **Clock-kind 边界未连接时，该实例时序逻辑不推进**（clk 恒 Z→X，DFF 保持），**其余部分正常仿真**；降级成功但发 `ClockBoundaryUnconnected` Warning；GUI 在 FR-GUI-22 标注「该实例时序逻辑不推进」。**不是整个 root 降级失败**（OQ-59）。

#### 4.6.6 复位语义

控制栏「复位」按钮执行序列：

1. 先将所有 DFF 的 `init` 写入（模拟上电初值）。
2. 置所有 Reset 源为有效电平（`active_low` 决定极性；有效电平 = `active_low ? 0 : 1`）。
3. 推进 2 tick（一个主时钟周期）：异步复位立即生效并覆盖 init；同步复位在上升沿生效并覆盖 init（若 DFF 有 `reset_value` 则写 `reset_value`，否则写 `init`）。
4. 释放所有 Reset 源（回非激活电平 = `active_low ? 1 : 0`，见 OQ-26）。
5. delta 收敛。

- 无主时钟时：执行 1、2、4、5，跳过 3；异步复位立即生效，同步复位不生效。
- 「复位」不重置 tick 计数；波形标记复位时刻为垂直线。

#### 4.6.7 时间表示

- 内部时间单位：**tick**。P0 主时钟 1 周期 = 2 tick。
- `SimEvent.time: u64` = tick；`SimEvent.cycle: Option<u64>` = 主时钟周期数；`SimEvent.delta: u32` = 同 tick 内 delta 序号；`SimEvent.phase: Phase`。
- `period_cycles` 单位为主时钟周期：P0 主时钟 `period_cycles = 1`；非 primary Clock 为任意正整数（1 主周期 = 2 tick，半周期 = `period_cycles` tick，任意整数对齐）。
- 无主时钟图：`time` 为 tick（事件序号），`cycle = None`。
- 波形横轴统一为 tick，`cycle` 仅作辅助刻度。

#### 4.6.8 门级原语降级

- `and → And`；`or → Or`；`xor → Xor`；`not → Not`；`buf → 直连`。
- `nand → Not(And(a,b))`；`nor → Not(Or(a,b))`；`xnor → Not(Xor(a,b))`（两节点）。
- **不变量**：导出器不做节点合并/优化。`nand` 导入两节点，导出写回 `~(a & b)`，回读仍两节点。
- `buf` 导入为直连（零节点），导出写回 `assign out = in;`，回读零节点。

#### 4.6.9 激励配置与 Reset/Enable 语义

> **数据结构定义见 §7.2**。本节只定义语义。

- 激励参数在 `StimulusConfig` 中，键为 `InstancePath`（按实例独立，OQ-29）。
- Reset 源默认 `value` 为非激活电平：`active_low ? 1 : 0`（OQ-26）。
- Enable 源默认 `value = 1`。
- toggle 时序按同步/异步拆分（OQ-27）：
  - 同步复位：toggle 写入待生效值，下一主时钟上升沿生效。
  - 异步复位：toggle 立即生效并触发 delta 收敛。
  - Enable：下一主时钟上升沿生效。
- 值随项目持久化；降级时按 `InstancePath` 填入 `FlatNetlist.stimulus`（OQ-33）。
- 同一子图被父图实例化两次时，两个 `InstancePath` 各自独立激励（SC-10）。
- **主时钟唯一性**：Clock/Reset/Enable 节点只允许存在于 root 图（OQ-41）；由编辑 API 运行时校验（OQ-49）；root 图内至多一个 `primary: true`（FR-CG-15）。
- **已删除实例键**：删除实例时，其 `InstancePath` 加入 `removed_instance_keys`（条目含 GraphId）；重新实例化按 `(InstancePath, GraphId)` 匹配恢复；加载项目时对无匹配实例的条目立即发 `StimulusKeyOrphaned`（Info）；FR-GUI-24 可管理（FR-SIM-15 / OQ-44 / OQ-50）。
- **边界激励语义**（OQ-51）：激励语义只挂在 root 源节点；子图边界 `Input{Boundary{port_kind}}` 是**纯连接**，其激励落在 `inputs[path]: LogicVec`，**无 `active_low`、无类型语义**；边界端口未连接时按 FR-SIM-09 取 Z；GUI 在 FR-GUI-22 标注未连接。**Clock-kind 边界未连接时该实例时序逻辑不推进**（4.6.5 / OQ-59）。

#### 4.6.10 节点 → 语法导出映射（FR-CG-06 互逆保证）

| NodeKind | 导出为 Verilog |
|---|---|
| **Input/Output** | 模块端口声明；params 一律 `Boundary{port_kind}`（OQ-45） |
| Const | `assign w = N'bXXX;` |
| **Clock/Reset/Enable** | 只存在于 root 图；导出为顶层 `input`，**名字固定**（OQ-54）：primary Clock → `clk`；非 primary Clock → `clk_<n>`；Reset → `rst`/`rst_<n>`；Enable → `en`/`en_<n>`；**移出 FR-CG-06 逐 NodeKind 测试范围** |
| **Dff** | 按参数组合分形式（见下方细则）；`init ≠ X` 时导出声明初值 `reg [W-1:0] q = <init>;`；**`reset_value = Some(v)` 且 `v ≠ init` 时**导出 `if (rst) q <= <v>;`；`reset_value = None` 时导出 `if (rst) q <= <init>;` |
| **Lut** | `assign w = <full_minterm_or>;`：用 `~`/`&`/`\|` 展开全最小项 SOP；Lut 表含 X 输出时报错 `LutXTableUnsupported`；回读不识别为 Lut，互逆判据为功能等价（9.2.3） |
| Add/Sub/Mul | `assign w = a + b;` 等 |
| And/Or/Xor/Not | `assign w = a & b;` 等 |
| LogicNot | `assign w = !a;` |
| Shl/Shr | `assign w = a << b;` 等 |
| Eq/Neq/Lt/Le/Gt/Ge | `assign w = a == b;` 等 |
| Mux | `assign w = s ? a : b;` |
| Slice | `assign w = a[msb:lsb];` |
| Concat | `assign w = {a, b, ...};` |
| Resize（ZeroExtend / Truncate） | `assign w[W-1:0] = a;`（统一隐式赋值；导入器按 W 与 a 位宽判 mode，OQ-31） |
| Submodule | 模块实例化，模块名 = `CircuitGraph.name` |
| Bram/Dsp | 阶段 4 交付，不在 FR-CG-06 测试范围 |

**DFF 导出细则**（OQ-18、OQ-32、OQ-35、OQ-42）：

| `edge` | `reset` | `enable` | `reset_value` | 导出形式 | 回读 |
|---|---|---|---|---|---|
| posedge | None | false | 必须为 None | `always @(posedge clk) q <= d;` + 声明初值 | Dff{posedge, None, false, init, None} |
| posedge | None | true | 必须为 None | `always @(posedge clk) if (ce) q <= d;` | P0 不支持 enable 导入 |
| posedge | Sync | false | None 或 Some(v) | `always @(posedge clk) if (rst) q <= <v 或 init>; else q <= d;` + 声明初值 | Dff{posedge, Sync, false, init, Some(v)} 或 None（归一化） |
| posedge | Sync | true | 同上 | 同上 + ce 分支 | P1 扩展 |
| posedge | Async | false | None 或 Some(v) | `always @(posedge clk or posedge rst) ...` | P0 导入报错；画布拼接可用，导出可读 |
| negedge | 任意 | 任意 | 同上 | 镜像 posedge | 同上 |

**归一化规则**（OQ-42、OQ-49、OQ-55）：
- **复位分支常量 == 声明初值 ⇒ `reset_value = None`**。
- **`reset: None` 时 `reset_value` 必须为 `None`**；否则编辑 API 拒绝并诊断 `DffParamsInvalid`。
- **`init` 与 `reset_value` 位宽必须 == DFF 数据位宽**；否则拒绝并诊断 `DffParamsInvalid`。
- `reset_value = Some(v)` 时 `v ≠ init`；若 v == init 则归一化为 None。

**关键约束**：
- P0 导入只识别 4 种 DFF 形式：`{posedge/negedge} × {None/Sync} × {enable: false}`，`init` 与 `reset_value` 可为任意 `LogicVec`（归一化后）。
- 异步复位与 enable 的导入排 P1；画布拼接仍可用，导出可读但不保证回读。
- `init == X` 时不导出声明初值，回读后 init 回落 X。
- FR-VF-02 要求导入的复位分支常量必须等于 `reset_value`（若设置）或声明初值，否则报错 `DffParamsInvalid`。

#### 4.6.11 边界节点 PortKind 传递

- **任何层级 Input/Output 节点均携带 `PrimitiveParams::Boundary { port_kind }`，默认 Data**（OQ-45）。
- 父图 Submodule 节点对应端口 PortKind 由子图边界节点决定。
- 7.5.2 中 `Clock → Data` 的「仅观察」限定不适用于 Submodule 端口。
- **子图内 Clock/Reset/Enable 节点不存在**（OQ-41）；子图对时钟/复位/使能的需求通过边界 Input/Output 表达。
- **边界激励语义**见 4.6.9（OQ-51）。

---

## 5. 非功能需求

| 编号 | 类别 | 需求 | 验收标准 |
|---|---|---|---|
| NFR-01 | 平台与打包 | Windows 10/11 x64；单 exe；CRT 静态链接；文案 `rust-embed` 内嵌；wgpu 优先 DX12，回退 Vulkan，再回退 WARP | 干净机器双击可运行；`dumpbin /dependents` 无 VC++ DLL |
| NFR-02 | 技术栈 | Rust + eframe/egui + `egui-snarl`；内核零 GUI 依赖 | 内核 Cargo.toml 无 GUI 依赖 |
| NFR-03 | 性能 | 参考机型 i5-12400 / 16GB / 1920×1080；基准 B1—B5（9.6） | criterion + CI 基线 |
| NFR-04 | 稳定性 | 不崩溃 | fuzz：解析器与图编辑 API；CI 每 PR 60s，nightly 1h；无 panic |
| NFR-05 | 可测试性 | 无窗口测试 | CI `cargo test` 覆盖原语、图编辑、降级、解析、导出互逆；**阶段 0 交付后 `python tools/check_doc.py` 通过** |
| NFR-06 | 可维护性 | crate：core / sim / frontend / emit / app / tests；`tools/check_doc.py` 为阶段 0 交付物 | 依赖单向 |
| NFR-07 | 可扩展性 | 新增原语不改调度循环 | trait/注册表 |
| NFR-08 | 可用性 | 缩放后准确连线 | 命中半径 8px |
| NFR-09 | 国际化 | 中/英；`rust-embed` | 可切换 |
| NFR-10 | 主题 | 明/暗；至少两套 | 可切换 |
| NFR-11 | 许可证 | MIT OR Apache-2.0；第三方兼容 | `cargo deny` |
| NFR-12 | 诊断上限 | 10000 条，可配 | 超限丢最旧 |
| NFR-13 | 分发 | 开源，GitHub Releases | 流程文档化 |

---

## 6. 架构约束

### 6.1 Crate 划分

```
verilite/
├── verilite-core/       # Logic4/LogicVec, CircuitGraph, Project, StimulusConfig, FlatNetlist, 原语模型, 图编辑 API, 降级, LayoutData
├── verilite-sim/        # 事件驱动仿真内核, 调度
├── verilite-frontend/   # Verilog 解析 + 映射为 CircuitGraph
├── verilite-emit/       # CircuitGraph → 结构化 Verilog
├── verilite-app/        # egui + eframe GUI
├── verilite-tests/      # golden 电路, 波形回归, TB, 等价断言, 导出互逆
└── tools/
    └── check_doc.py     # 文档机械校验（A1—A8、A9a、A10），阶段 0 交付（FR-TEST-01）
```

### 6.2 依赖方向

```
verilite-app → verilite-frontend → verilite-core
verilite-app → verilite-sim      → verilite-core
verilite-app → verilite-emit     → verilite-core
verilite-tests → 全部
tools/check_doc.py → 仅依赖 Python 标准库
```

**禁止**：core 依赖 GUI；sim 依赖 frontend；emit 依赖 sim；`check_doc.py` 依赖 Rust 工具链。

### 6.3 核心不变量

- `CircuitGraph` 是唯一真相来源；GUI 修改走图编辑 API；**导入结果也经同一校验入口落库**（OQ-58）。
- `CircuitGraph` 保持层次；`FlatNetlist` 由 core 降级产生（`&Project`）。
- 仿真内核只从 `FlatNetlist` 加载；激励由 `FlatNetlist.stimulus` 承载。
- **导出产物不承载激励配置**：Clock/Reset/Enable 的运行参数在 `StimulusConfig`，不导出。
- **Clock/Reset/Enable 节点只存在于 root 图**（OQ-41）；**由编辑 API 运行时校验**（OQ-49）；子图通过边界 Input/Output + `Boundary{port_kind}` 表达。
- 位置只由 `LayoutData` 持有；`Node` 无位置、无 GUI 类型。
- 四态逻辑从第一行代码开始。
- 撤销/重做基于图编辑 API 命令记录。
- `Node.name` 同图内唯一；ID 单调递增、永不复用；`CircuitGraph.name` Project 内唯一。
- **导出与降级互逆**：导出器不合并/优化节点；每个 NodeKind 在 4.6.10 有映射目标。
- **边界节点 PortKind 可传递**；**边界激励是纯连接**（4.6.9）。
- **激励参数在 `StimulusConfig`（键为 `InstancePath`），不在 `PrimitiveParams`**。
- **Reset 默认非激活电平公式 `active_low ? 1 : 0` 与 4.6.6 有效电平公式 `active_low ? 0 : 1` 互斥且覆盖全部极性**。
- **主时钟唯一性由 FR-CG-15 保证（编辑 API 运行时校验 + root 层）**。
- **已删除实例键按 `(InstancePath, GraphId)` 匹配恢复**（FR-SIM-15 / OQ-44）。
- **单模块 `.v` 导入时该模块即 root 图**（OQ-52）。
- **加载期与导入期必须执行与编辑 API 同一套不变量校验**（OQ-58）。
- **Clock 边界未连接 = 实例级降效 + Warning**，不是 root 降级失败（OQ-59）。
- **root 源节点导出端口名固定**（OQ-54）；模块端口名与节点端口名是两套规则。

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

### 7.2 Project 与 CircuitGraph

```rust
pub struct Project {
    pub graphs: HashMap<GraphId, CircuitGraph>,
    pub root: GraphId,
    pub stimulus: StimulusConfig,
    pub version: u32,
    pub next_graph_id: u64,
}

pub struct CircuitGraph {
    pub id: GraphId,
    pub name: String,                            // Project 内唯一
    pub nodes: HashMap<NodeId, Node>,
    pub wires: HashMap<WireId, Wire>,
    pub ports: HashMap<PortId, Port>,
    pub layout: LayoutData,
    #[serde(skip)]
    pub name_index: HashMap<String, NodeId>,
    pub next_node_id: u64,
    pub next_wire_id: u64,
    pub next_port_id: u64,
}

pub struct StimulusConfig {
    pub clock: HashMap<InstancePath, ClockStimulus>,
    pub reset: HashMap<InstancePath, ResetStimulus>,
    pub enable: HashMap<InstancePath, EnableStimulus>,
    pub inputs: HashMap<InstancePath, LogicVec>,
    pub removed_instance_keys: Vec<RemovedInstanceKey>,
}

pub struct InstancePath(pub Vec<String>);

pub struct ClockStimulus { pub period_cycles: u64, pub primary: bool, pub running: bool }
pub struct ResetStimulus { pub active_low: bool, pub value: Logic4 }
pub struct EnableStimulus { pub value: Logic4 }

pub struct RemovedInstanceKey {
    pub path: InstancePath,
    pub graph: GraphId,
}

pub struct Node {
    pub kind: NodeKind,
    pub name: String,
    pub ports: SmallVec<[PortId; 8]>,
    pub params: PrimitiveParams,
}

pub enum NodeKind {
    Input, Output, Const, Clock, Reset, Enable,
    Dff, Bram, Dsp,
    Lut,
    Add, Sub, And, Or, Xor, Not, LogicNot, Mux, Slice, Concat, Resize,
    Mul, Shl, Shr, Eq, Neq, Lt, Le, Gt, Ge,
    Submodule(SubmoduleRef),
}

pub struct SubmoduleRef { pub graph: GraphId }

pub enum PrimitiveParams {
    None,
    Const(LogicVec),
    Lut { n_inputs: u8, table: Vec<Logic4> },
    Dff {
        edge: Edge,
        reset: ResetKind,
        enable: bool,
        init: LogicVec,
        reset_value: Option<LogicVec>,
    },
    Boundary { port_kind: PortKind },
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

### 7.3 FlatNetlist

```rust
pub struct FlatNetlist {
    pub nodes: HashMap<FlatNodeId, FlatNode>,
    pub signals: HashMap<SignalId, Signal>,
    pub drivers: HashMap<SignalId, Vec<FlatNodeId>>,
    pub instance_paths: HashMap<FlatNodeId, InstancePath>,
    pub stimulus: HashMap<InstancePath, NodeStimulus>,
}

pub enum NodeStimulus {
    Clock { period_cycles: u64, primary: bool, running: bool },
    Reset { active_low: bool, value: Logic4 },
    Enable { value: Logic4 },
    Input(LogicVec),
}

pub struct Signal { pub width: u32 }
```

### 7.4 仿真事件

```rust
pub enum Phase { Rising, Falling }

pub struct SimEvent {
    pub time: u64,
    pub cycle: Option<u64>,
    pub delta: u32,
    pub phase: Phase,
    pub signal: SignalId,
    pub old: LogicVec,
    pub new: LogicVec,
    pub kind: EventKind,
    pub path: Option<InstancePath>,
}

pub struct Diagnostic {
    pub severity: Severity,
    pub code: DiagCode,
    pub message: String,
    pub source: Option<SourceLoc>,
    pub path: Option<InstancePath>,
}
```

### 7.5 PortKind 兼容矩阵与产出规则

#### 7.5.1 PortKind 产出规则

| NodeKind | 产出的 PortKind | 接收的 PortKind |
|---|---|---|
| **Input（任何层级）** | **`Boundary.port_kind`（默认 Data）** | — |
| **Output（任何层级）** | — | **`Boundary.port_kind`（默认 Data）** |
| Const | Data | — |
| Clock | Clock | — |
| Reset | Reset | — |
| Enable | Enable | — |
| Dff | Data | Data、Clock、Reset、Enable |
| Lut | Data | Data |
| P0 核心运算 11 种 | Data | Data |
| P1 运算 9 种 | Data | Data |
| Submodule | 由子图边界 PortKind 决定 | 由子图决定 |
| Bram/Dsp | Data | Data |

#### 7.5.2 兼容矩阵

| 源 \ 目标 | Data | Clock | Reset | Enable |
|---|---|---|---|---|
| **Data** | ✅ | ❌ | ❌ | ❌ |
| **Clock** | ✅ 仅当目标为 Output 或 Submodule Clock 端口 | ✅ | ❌ | ❌ |
| **Reset** | ✅ 仅当目标为 Output 或 Submodule Reset 端口 | ❌ | ✅ | ❌ |
| **Enable** | ✅ 仅当目标为 Output 或 Submodule Enable 端口 | ❌ | ❌ | ✅ |

「仅观察」限定目标为 Output 节点，不允许接入 LUT/运算节点。GUI 用虚线样式提示仅观察连接。

### 7.6 Project 即容器

- `Project` 持 `HashMap<GraphId, CircuitGraph>` 与 `root: GraphId`。
- 删除 `GraphStore`；Project 即容器。
- 子图由 `GraphId` 引用；删除 Submodule 实例不删子图（OQ-15）。
- 子图删除见 FR-CG-13：用户显式删除未被引用的子图；删除时级联清理该图的 `removed_instance_keys` 条目（OQ-44）。
- 激励按实例独立（OQ-29）；已删除实例键见 FR-SIM-15。
- **未实例化子图不提供单独试跑**（OQ-51）；调试需先实例化。

### 7.7 端口命名规则（两套独立）

**节点端口名**（`Port.name`）：
- 表达式派生节点端口名一律走类型+序号规则：`Add.in0`、`Add.in1`、`Add.out`、`Mux.sel` 等。
- Verilog 线名只用于 Wire 标识，不参与端口命名。
- 导入节点：端口名按同上规则生成，不取自 Verilog 线名。
- 导出回读：端口名由导出器按同一规则生成。
- 9.2.1 图等价比较端口名：手工图与导出回读图端口名一致。

**模块端口名**（导出 Verilog 的顶层 `input` 标识符）：
- **root 源节点**（Clock/Reset/Enable）固定命名（OQ-54）：primary Clock → `clk`；非 primary Clock → `clk_<n>`；Reset → `rst`/`rst_<n>`；Enable → `en`/`en_<n>`。
- **FR-VF-11 识别集**：`clk`/`clock`/`clk_<n>` → Clock；`rst`/`reset`/`nrst`/`resetn`/`rst_<n>` → Reset；`en`/`enable`/`ce`/`en_<n>` → Enable。
- **输入/输出边界节点**：模块端口名 = `CircuitGraph` 端口声明名；回读由 FR-VF-01 保留。
- 两套规则独立：节点端口名不参与模块端口名，模块端口名不参与图等价的端口名比较。

### 7.8 枚举定义（唯一定义处）

```rust
pub enum PortKind { Data, Clock, Reset, Enable }
pub enum Direction { In, Out }
pub enum Edge { Posedge, Negedge }
pub enum ResetKind { None, Sync, Async }
pub enum ResizeMode { ZeroExtend, SignExtend, Truncate }
pub enum EventKind { SignalChange, ClockEdge, ResetAssert, ResetRelease }
pub enum Severity { Error, Warning, Info }
pub enum DiagCode {
    ParseError,
    MultiDriver,
    DeltaLimit,
    UnknownPortKind,
    UnsupportedSyntax,
    WidthMismatch,
    VersionMismatch,
    LutXTableUnsupported,
    SubgraphReferenced,
    PrimaryClockConflict,
    StimulusKeyOrphaned,
    SourceNodeNotRoot,
    DffParamsInvalid,
    ClockBoundaryUnconnected,
    ParamInvalid,
    Other,
}
pub struct SourceLoc { pub file: String, pub line: u32, pub column: u32 }
pub struct Viewport { pub center: [f32; 2], pub scale: f32 }
pub struct Bookmark { pub name: String, pub node: Option<NodeId>, pub viewport: Viewport }
pub struct FlatNode { pub kind: NodeKind, pub params: PrimitiveParams, pub ports: Vec<FlatPort> }
pub struct FlatPort { pub name: String, pub width: u32, pub kind: PortKind, pub direction: Direction }
```

### 7.9 P0 核心 20 种唯一清单（OQ-60）

**定义**：P0 核心 20 种 = 以下枚举，**与 FR-GUI-01/02、§8.2 验收「20 种」必须一致**。

| # | NodeKind | 类别 |
|---|---|---|
| 1 | Input | 基础 |
| 2 | Output | 基础 |
| 3 | Const | 基础 |
| 4 | Dff | 基础 |
| 5 | Lut | 基础 |
| 6 | Clock | 源 |
| 7 | Reset | 源 |
| 8 | Enable | 源 |
| 9 | Add | P0 运算 |
| 10 | Sub | P0 运算 |
| 11 | And | P0 运算 |
| 12 | Or | P0 运算 |
| 13 | Xor | P0 运算 |
| 14 | Not | P0 运算 |
| 15 | LogicNot | P0 运算 |
| 16 | Mux | P0 运算 |
| 17 | Slice | P0 运算 |
| 18 | Concat | P0 运算 |
| 19 | Resize | P0 运算 |
| 20 | Submodule | 层次 |

**等价关系**：P0 核心 20 = 基础 5 + 源 3 + P0 运算 11 + 子模块 1 = NodeKind 31 − P1 运算 9 − Bram/Dsp 2。

**A10 断言**：文中各处「20 种」均须与本清单长度一致；本清单长度须等于 31 − 9 − 2。

---

## 8. 优先级与阶段矩阵（唯一真相表）

### 8.1 阶段交付

| 阶段 | 工期（1 人全职） | 交付需求 | 关键交付物 |
|---|---|---|---|
| **0** | 3.5—4 周（含 0.5 周 egui-snarl spike + **FR-TEST-01 首周交付**） | FR-CG-01~05、07、09~16；FR-GUI-01~06、17、20、22、23；FR-PRJ-01；**FR-TEST-01** | 可拼 P0 核心 20 种（含 Submodule）、连线、平移缩放、撤销/重做、多图保存/加载、新建/删除子图、StimulusConfig 面板、编辑 API 运行时拒绝子图源节点、改名迁移、**`check_doc.py` 落地** |
| **1a / MVP（仅 P0 验收）** | 3—4 周 | FR-SIM-01~03、05~12、15；FR-GUI-07、08~11、15、16、24 | 仿真、波形、诊断、rebuild、无主时钟图；Reset/Enable toggle；激励按实例独立；已删除实例键管理；Clock 边界未连接实例级降效 |
| **1b** | 1—1.5 周 | FR-SIM-14；FR-GUI-21 | P1 运算仿真与渲染 |
| **2** | 3—4 周（含 0.5 周 sverilogparse spike） | FR-CG-08；FR-VF-01~03、05、07、09~11；FR-GUI-12、13、18；FR-SIM-13；FR-PRJ-02 | V1—V5 渲染仿真；root 时钟源识别 + primary 按声明顺序置位；子模块端口用法推断；封装；宽度适配；单模块导入为 root；导入经同一校验入口 |
| **3** | 4—6 周 | FR-CG-06；FR-PRJ-03、04；FR-VF-06、08（可选） | 导出 Verilog 26 种互逆：25 图等价 + Lut 功能等价；版本迁移 |
| **4** | 持续 | FR-SIM-04；FR-GUI-14、19；FR-PRJ-05 | BRAM/DSP、小地图、激励序列、VCD/CSV |

**合计 14.5—19.5 周**（阶段 0—3）。

### 8.2 阶段验收

- **阶段 0**：拼出含 **Input/Output/Const/Dff/Lut（5 种）+ Clock/Reset/Enable（3 种源）+ 11 种 P0 核心运算 + Submodule（1 种）= 20 种** 的电路，保存 JSON，重开布局/视口/ID/StimulusConfig/全部子图/name/removed keys 恢复；**加载后执行与编辑 API 同一套不变量校验**；撤销/重做 100 步（严格等价）；类型不兼容连线被拒绝；级联删除正确；新建子图并配置 clk/rst 边界，父图实例化连线成功；**子图内无法拖出 Clock/Reset/Enable**（返回 `Err(SourceNodeNotRoot)`）；**root 图第二个 primary 被拒绝**（返回 `Err(PrimaryClockConflict)`）；同一子图两次实例化，StimulusConfig 面板分别配置独立激励（SC-10）；子图管理面板可删除未引用子图并级联清理 removed keys；改名迁移激励（含 Submodule 前缀递归）；**`python tools/check_doc.py` 通过 A1—A8、A9a、A10**。
- **阶段 1a / MVP（仅 P0 验收）**：计数器配主时钟、toggle Input/Reset/Enable、运行仿真，连线按 0/1/X/Z 着色、单步有短暂反馈、波形正确；clk 电平可见；纯组合电路无主时钟可交互；delta 超限诊断；多驱动 X；rebuild 按 4.6.2 延续；复位按 4.6.6 序列生效；同步复位下一沿、异步复位立即生效；多实例激励独立作用于各自 DFF；删除实例后其键进入 `removed_instance_keys`；重新实例化同 `(path, graph)` 恢复；加载项目时无匹配条目立即发 `StimulusKeyOrphaned`；**Clock-kind 边界未连接时该实例时序逻辑不推进 + `ClockBoundaryUnconnected` Warning，其余部分正常仿真**。
- **阶段 1b**：9 种 P1 运算节点可拖出、渲染、参数编辑、仿真单测通过。
- **阶段 2**：V1—V5 正确渲染仿真；V3 从 0 起跑；V2 隐式扩展通过；V3/V4 root 时钟源自动识别且 primary 按声明顺序置位；V5 子模块 clk 端口按用法推断为 Clock 边界；解析错误有文件/行/列/消息；子模块可进入/返回；复位分支常量与 reset_value/init 不一致时报错 `DffParamsInvalid`；单模块 `.v` 导入为 root 图；导入经同一校验入口。
- **阶段 3**：导出 Verilog 26 种互逆：25 种图等价（9.2.1；含 Dff 4 组合 + init/reset_value 归一化、Resize 两 mode 统一隐式赋值、Slice/Concat/nand 两节点）+ Lut 功能等价（9.2.3）；DFF init 非 X 时回读保持；reset_value 归一化后回读保持；版本迁移可用。
- **阶段 4**：golden 回归全绿；B1—B5 达标。

---

## 9. 可判定性附录

### 9.1 Verilog 样例清单

#### 9.1.1 支持的门级原语

`and, nand, or, nor, xor, xnor, not, buf` —— P0 全部 8 种。
`bufif1, bufif0, notif1, notif0` —— P2。

#### 9.1.2 样例

| 编号 | 样例 | 覆盖点 | 阶段 |
|---|---|---|---|
| V1 | 半加器 + 含 nand 的门级子电路 | 组合、`assign`、表达式子集、nand 降级 | 2 |
| V2 | 4 位行波进位加法器（含 `a[7:0]=b[3:0]` 隐式扩展） | 层次、宽度适配 Resize | 2 |
| V3 | 4 位计数器（`always @(posedge clk)`，`reg [3:0] q = 0;`） | 时序、初值、root clk 自动识别 + primary 按声明顺序置位 | 2 |
| V4 | 8 位移位寄存器（`always @(posedge clk)` 内 `if (rst) ... else ...`） | 同步复位 if/else、root rst 自动识别 | 2 |
| V5 | 两层嵌套：顶层实例化两个子模块（含 clk 穿透） | 层次保留、子模块端口按用法推断为 Clock 边界 | 2 |

每样例附 golden 波形（Icarus 生成；TB 属 `verilite-tests`，9.3 列出）。

### 9.2 等价定义

#### 9.2.1 图等价（FR-CG-06 导出回读用，Lut 除外）

两张 `CircuitGraph` 图等价当且仅当：

- 忽略节点位置、折叠、视口、书签、所有 ID、节点名称字符串；
- 按 `NodeKind` + `PrimitiveParams` + 端口名/方向/位宽/PortKind 做结构匹配（**节点端口名**按 7.7 规则；**模块端口名**不参与比较）；
- **Input/Output 的 `PrimitiveParams::Boundary` 必须一致**（OQ-45）；
- 存在节点双射与连线双射；
- 子模块递归满足；子图模块名比较 `CircuitGraph.name`；
- 导出器不合并/优化节点；`nand` 两节点导出两节点；Resize 两 mode 统一隐式赋值回读仍为 Resize；DFF 4 组合 + 归一化后 init/reset_value 回读保持；
- **受测 kind 不含 Clock/Reset/Enable**（移出测试范围）；**fixture 中的辅助 Clock 节点仍参与双射**，导出名固定（OQ-54），回读由 FR-VF-11 识别；
- 不覆盖 Lut（见 9.2.3）。

#### 9.2.2 严格等价（FR-CG-07 撤销用）

在 9.2.1 基础上，名称与 ID、布局数据也必须一致。

#### 9.2.3 功能等价（Lut 用，OQ-19）

两张图功能等价当且仅当：**在相同激励下，所有输出端口的仿真变化点（tick + 值）逐条一致**。

- **激励仅施加于 Input 端口**（内部节点的 `Node.name` 不参与导出，回读后不可寻址）。
- **Lut**：对输入 ≤ 6（最多 64 组合）逐一施加，输出逐位一致。
- 忽略节点数量与结构差异。
- 不覆盖源节点（源节点移出 FR-CG-06 测试范围）。

### 9.3 关键 P0 验收的测试方法

#### 9.3.1 fixture 目录约定

`verilite-tests/fixtures/export_roundtrip/<NodeKind>/` 目录下，每个 NodeKind 一份**完整可仿真图**（含必要的 Input/Output/Clock/Reset 辅助节点），文件为 Verilite JSON 项目文件。**不是「单节点图」**，而是「能独立仿真的最小图」。

**图等价 fixture（25 种）**：

| NodeKind | fixture 内容 |
|---|---|
| Add/Sub/And/Or/Xor/Not/LogicNot/Mux | 2 个 Input + 1 个 Output + 1 个运算节点 |
| Slice | 1 个 Input + 1 个 Output + 1 个 Slice |
| Concat | 2 个 Input + 1 个 Output + 1 个 Concat |
| Resize | 1 个 Input + 1 个 Output + 1 个 Resize（ZeroExtend 与 Truncate 各一份） |
| **Mul/Shl/Shr** | **2 个 Input + 1 个 Output + 1 个运算节点** |
| **Eq/Neq/Lt/Le/Gt/Ge** | **2 个 Input + 1 个 Output（位宽 1）+ 1 个运算节点** |
| Dff | **1 个 Clock + 2 个 Input（d、rst）+ 1 个 Output + 1 个 Dff**（4 组合各一份：None/false、Sync/false、Sync/false+reset_value、negedge/Sync/false） |
| Submodule（基本） | 1 个 Input + 1 个 Output + 1 个 Submodule（含带 name 的子图） |
| **Submodule（Clock 边界）** | **1 个 Clock + 1 个 Input + 1 个 Output + 1 个 Submodule（子图含 Clock-kind 边界 Input）**；断言父图 Submodule 端口 PortKind = Clock |
| Const | 1 个 Output + 1 个 Const |
| Input/Output | 1 个 Input + 1 个 Output |

**功能等价 fixture（1 种）**：

| NodeKind | fixture 内容 |
|---|---|
| Lut | n_inputs 个 Input + 1 个 Output + 1 个 Lut（n_inputs 取 2、4、6 各一份） |

**计数校验**：图等价 fixture 覆盖 Add/Sub/And/Or/Xor/Not/LogicNot/Mux（8）+ Slice（1）+ Concat（1）+ Resize（1）+ Mul/Shl/Shr（3）+ Eq/Neq/Lt/Le/Gt/Ge（6）+ Dff（1）+ Submodule（2）+ Const（1）+ Input/Output（1）= **25**；功能等价 Lut（1）= **合计 26**。

#### 9.3.2 测试方法表

| 需求 | 测试方法 |
|---|---|
| FR-CG-02 级联删除 | 删节点后断言端口/连线/LayoutData/name_index 无残留；删子模块实例后子图仍存在且可被其他实例引用 |
| FR-CG-07 撤销 100 步 | 100 次编辑后全部撤销，断言严格等价（9.2.2） |
| FR-CG-11 ID 稳定 | 保存→加载→再保存，断言 ID 一致；删除后新增节点 ID 不复用；改名弹提示 |
| FR-CG-12 边界 PortKind | 顶层 Input/Output 携带 Boundary；子图 clk 边界 PortKind=Clock，父图 Clock 可连入 |
| FR-CG-13 子图删除 | 无引用子图可删；有引用时拒绝并诊断 `SubgraphReferenced`；删后 `removed_instance_keys` 无该图条目 |
| FR-CG-14 `CircuitGraph.name` | 保存/加载 name 恢复；重名被拒绝 |
| FR-CG-15 时钟节点位置 | 子图调色板不提供 Clock/Reset/Enable；子图插入返回 `Err(SourceNodeNotRoot)`；root 图第二个 primary 返回 `Err(PrimaryClockConflict)` |
| FR-CG-16 改名迁移 | 节点改名后键迁移；Submodule 改名后子树全部迁移；子图 name 改名后导出模块名更新；冲突时拒绝 |
| FR-SIM-05 无主时钟 | 纯组合图 `step_cycle` 返回错误；`step_event` 收敛 |
| FR-SIM-06 N 语义 | 单信号产生 10001 变化点，断言保留最近 10000 |
| FR-SIM-10 negedge | V3 波形断言 `phase: Falling` 事件存在且 `cycle` 正确；增补：同 tick 同信号多次变化，断言 `delta` 递增 |
| FR-SIM-11 rebuild 失败 | 注入非法图 → 断言旧网表可 step |
| FR-SIM-12 降级 | `(&Project, root)` 两层嵌套降级，断言 `instance_paths` 与 `stimulus` 一致；已删除实例键不填入；**Clock 边界未连接降级成功 + `ClockBoundaryUnconnected` Warning** |
| FR-SIM-13 多驱动警告 | 编辑期两输出连同一输入，断言警告出现且连接保留 |
| FR-SIM-14 P1 运算 | 每节点单测；阶段 1b |
| FR-SIM-15 已删除实例键 | 删实例→键进 removed；重新实例化同 `(path, graph)` → 恢复；不匹配不恢复；加载时无匹配条目立即诊断 `StimulusKeyOrphaned` |
| FR-VF-09 初值 | V3 第 0 周期 `q=0` |
| FR-VF-10 宽度适配 | V2 断言存在 Resize；`assign c[8:0]=a[7:0]+b[7:0]` 进位正确；按位宽判 mode |
| FR-VF-11 时钟识别 | V3/V4 root 端口断言 Clock 节点且 `stimulus.clock[path].primary == true`（按声明顺序）；V5 子模块 clk 端口推断为 Clock 边界；诊断有提示 |
| FR-PRJ-01 加载期校验 | 注入违反不变量的项目（子图含 Clock、双 primary、DFF 参数非法）→ 断言拒绝加载 + 诊断；`version` 不匹配 → 拒绝 + `VersionMismatch` |
| FR-VF-01 导入校验 | 导入含子图 Clock 的 `.v` → 断言拒绝 + `SourceNodeNotRoot`；导入双 primary `.v` → 断言拒绝 + `PrimaryClockConflict` |
| **FR-CG-06 导出互逆** | 按 9.3.1 fixture 逐一执行：**25 种断言图等价（9.2.1）**；**Lut 断言功能等价（9.2.3）**；重点覆盖 Resize 两 mode 统一隐式赋值、Slice、Concat、nand 两节点、DFF 4 组合 + init/reset_value 归一化、**Submodule Clock 边界 PortKind 传递** |
| NFR-03 B1—B5 | 见 9.6 |
| **FR-TEST-01 `check_doc.py`** | 阶段 0 交付后 CI 执行 A1—A8、A9a、A10 全部断言 |

**TB 清单**：V1—V5 各一份 Icarus testbench，生成 golden 波形。

### 9.4 风险表

| 编号 | 风险 | 影响 | 应对 | 计入工期 |
|---|---|---|---|---|
| R-01 | `egui-snarl` 缩放/交互冲突 | 画布体验 | 阶段 0 前 0.5 周 spike | 是 |
| R-02 | `sverilogparse` 对 `always` 支持不足 | FR-VF-02 | 阶段 2 前 0.5 周 spike；备选自写最简子集解析 | 是 |
| R-03 | 四态 X / 位宽回传与 Icarus 不一致 | 结果争议 | 严格 IEEE 1364；4.6.4 文档化；golden 对照 | 否 |
| R-04 | 降级后实例路径错位 | 回显错位 | FR-SIM-12 单测 + golden | 否 |
| R-05 | 大规模图渲染卡顿 | 交互 | 阶段 0 视口裁剪；阶段 1 文本缓存 | 否 |
| R-06 | 导出互逆失败 | FR-CG-06 | 4.6.10 映射表；逐 NodeKind 互逆测试；Resize 两 mode 统一隐式赋值；**root 源节点导出名固定（OQ-54）** | 否 |

### 9.5 自检清单（每次修订必过；阶段 0 交付后由 `tools/check_doc.py` 强制执行）

> **执行模式**：人工 / 机械（阶段 0 后 CI）/ 待源码（阶段 0 后 CI）。本轮所有可执行项已复核。

- [x] MVP 描述只引用 P0 需求。**【人工】**
- [x] §4 全部 ID 被 §8 矩阵覆盖，无重复、无跨阶段。**【A1，机械】**
- [x] 4.6.4 声明的语法构造都有 NodeKind 或降级目标。**【A2，机械】**
- [x] 每个 NodeKind 的 PortKind 产出在 7.5.1 有定义；产出规则保证层次边界可传递。**【A3，机械】**
- [x] 4.6.10 映射覆盖 §7.2 全部 NodeKind（31 种）。**【A4a，机械】**
- [x] FR-CG-06 测试范围 26 = 31 − 源节点 3 − Bram/Dsp 2。**【A4b，机械】**
- [x] 9.1 每个样例的语法都在 4.6.4 子集内。**【人工】**
- [x] 每条 P0 验收标准可判定（阈值、样例或断言方法）。**【人工】**
- [x] OQ 表全部关闭或标注非阻塞。**【人工】**
- [x] 退役 ID 标注「已退役」，不在 §8 矩阵出现。**【人工】**
- [x] ID 不得静默改义：**§4 任一行需求/验收列去除 Markdown 后与基线不同 ⇒ 该 ID 必须在 §0.6 出现**。**【A6，机械；git diff 取基线】**
- [x] 附录编号与正文引用一致（B1—B5、OQ、R、DiagCode）。**【A7，机械】**
- [x] 工期算术与阶段表一致。**【A1 附，机械】**
- [x] 验收列只增不减：缩减验收要素必须在 §0.5 表记录。**【人工】**
- [x] §7.8 枚举定义完整（含 `Direction`）；`PrimitiveParams` 不含激励参数；`StimulusConfig` 覆盖 Clock/Reset/Enable/Input；代码块无 Markdown 标记泄漏。**【A8，机械】**
- [x] FR-CG-06 测试范围与阶段交付一致（26 种 = 25 图等价 + 1 Lut 功能等价）。**【人工】**
- [x] `StimulusConfig` 键为 `InstancePath`，非 `NodeId`。**【人工】**
- [x] Reset 默认非激活电平公式 `active_low ? 1 : 0` 与 4.6.6 有效电平公式 `active_low ? 0 : 1` 一致且互斥。**【人工】**
- [x] `Signal` 无 `driver` 字段；`EventKind` 无 `Diagnostic` 变体。**【人工】**
- [x] 主时钟唯一性由 FR-CG-15 校验（编辑 API 运行时 + root 层）；已删除实例键按 `(InstancePath, GraphId)` 匹配（FR-SIM-15）。**【人工】**
- [x] **A5a**：§7.2 `name_index` 标注 `#[serde(skip)]`。**【机械，现在可执行】**
- [ ] **A5b**：`verilite-core` 源码无 GUI 类型引用。**【待源码，阶段 0 后 CI；crate 不存在时 SKIP】**
- [x] **A9a**：无重复定义（`pub (struct\|enum) (\w+)` 计数，0 重复）。**【机械，阶段 0 后 CI】**
- [x] **A9b**：跨节字段级一致（人工）。**【人工】**
- [x] **A10**：各处「20 种」与 §7.9 P0 核心清单长度一致；清单 = NodeKind 31 − P1 运算 9 − Bram/Dsp 2。**【机械】**
- [x] **A6 例外**：§0.7 逐 FR ID 表已列明前后语义的修正。**【机械】**
- [x] **root 源节点导出名固定**（OQ-54）；**加载期与导入期执行同一套不变量校验**（OQ-58）；**Clock 边界未连接实例级降效 + Warning**（OQ-59）。**【人工】**

### 9.6 NFR-03 基准电路定义

| 编号 | 基准 | 定义 | 阈值 |
|---|---|---|---|
| **B1** | 渲染 | 1000 节点（200 LUT、200 DFF、200 P0 运算、100 Input、100 Output、100 Const、100 Submodule）+ 2000 连线；LOD 中档；缩放 100%↔50% 各 5 秒 + 垂直滚动 5 秒 | 帧时间 ≤ 16ms |
| **B2** | 仿真 | 200 LUT + 200 DFF + 600 P0 运算流水线；输入翻转率 10%；10000 主时钟周期 | 总时长 ≤ 1s |
| **B3** | 加载 | B2 项目文件，点击到可交互 | ≤ 1s |
| **B4** | 启动 | exe 双击到主窗口 | ≤ 2s |
| **B5** | 内存 | B2 运行 10000 周期后 RSS；波形历史按 FR-SIM-06 每信号 10000 变化点 | ≤ 500MB |

**基准电路由 `verilite-tests/benches/` 生成脚本提供，JSON 纳入仓库。**

---

## 10. 开放问题（已关闭，保留记录）

| 编号 | 决策 | 状态 |
|---|---|---|
| OQ-A | 方案 A：最简 `always` + 复位 `if/else` | 已关闭 |
| OQ-01 | JSON + `version` | 已关闭 |
| OQ-03 | 新增运算/适配节点组 | 已关闭 |
| OQ-05 | `egui-snarl` | 已关闭 |
| OQ-06 | 1 人全职，14.5—19.5 周 | 已关闭 |
| OQ-07 | 运算节点分批：P0 11 种，P1 9 种 | 已关闭 |
| OQ-08 | LUT 映射不做 | 已关闭 |
| OQ-09 | 阶段 0 交付最小「新建子图」 | 已关闭 |
| OQ-10 | 边界 Input/Output PortKind 可配置 | 已关闭 |
| OQ-11 | ID 机制 HashMap + next_id | 已关闭 |
| OQ-12 | 阶段 1 拆 1a/1b | 已关闭 |
| OQ-13 | Reset/Enable 源可 toggle | 已关闭 |
| OQ-14 | 复位序列：先 init 后驱动 Reset | 已关闭 |
| OQ-15 | 删子模块实例不删子图 | 已关闭 |
| OQ-16 | 波形按每信号变化点存储，N=10000 每信号 | 已关闭 |
| OQ-17 | 激励参数移入 Project 级 StimulusConfig | 已关闭 |
| OQ-18 | DFF 导出按参数分形式；异步复位导入 P0 不支持 | 已关闭 |
| OQ-19 | Lut 用功能等价作为互逆判据 | 已关闭 |
| OQ-20 | FR-CG-06 逐 NodeKind 测试范围 26 种 | 已关闭 |
| OQ-21 | FR-SIM-12 签名 `(&Project, GraphId)` | 已关闭 |
| OQ-22 | ResizeMode 三态；P0 仅 ZeroExtend/Truncate；不支持 signed | 已关闭 |
| OQ-23 | 子图删除 FR-CG-13（P0 阶段 0） | 已关闭 |
| OQ-24 | 表达式派生节点端口名走类型+序号规则 | 已关闭 |
| OQ-25 | 删除 GraphStore，Project 即容器 | 已关闭 |
| OQ-26 | Reset 默认值为非激活电平（公式 `active_low ? 1 : 0`） | 已关闭 |
| OQ-27 | Reset toggle 同步/异步拆分时序 | 已关闭 |
| OQ-28 | SimEvent 新增 delta 序号 | 已关闭 |
| OQ-29 | 激励粒度按实例独立；`StimulusConfig` 键为 `InstancePath` | 已关闭 |
| OQ-30 | 源节点与 Lut 移出 FR-CG-06 逐 NodeKind 测试；导出产物不承载激励配置 | 已关闭 |
| OQ-31 | Resize 两 mode 统一隐式赋值；导入器按位宽判 mode | 已关闭 |
| OQ-32 | DFF `init ≠ X` 导出为声明初值 | 已关闭 |
| OQ-33 | `FlatNetlist` 增 `stimulus` map | 已关闭 |
| OQ-34 | 删除 `Signal.driver` 与 `EventKind::Diagnostic` | 已关闭 |
| OQ-35 | `Dff.init` 改 `LogicVec`；新增 `reset_value` | 已关闭 |
| OQ-36 | 新增 `CircuitGraph.name`（Project 内唯一） | 已关闭 |
| OQ-37 | 主时钟唯一性校验 | 已关闭（v0.5.5 由 OQ-41 退化） |
| OQ-38 | 孤图激励约定 | 已关闭（由 OQ-41 消灭；OQ-44 另立 `removed_instance_keys`） |
| OQ-39 | 改名迁移 StimulusConfig 键 | 已关闭 |
| OQ-40 | DiagCode 新增 4 码 | 已关闭 |
| OQ-41 | Clock/Reset/Enable 节点只允许存在于 root 图；子图通过边界 Input/Output + Boundary 表达 | 已关闭 |
| OQ-42 | DFF `reset_value` 归一化；位宽校验；`reset: None` 配 `reset_value: Some(_)` 禁止 | 已关闭 |
| OQ-43 | FR-VF-11 仅 root 端口按名识别；子模块端口按用法推断 | 已关闭 |
| OQ-44 | `orphaned` 重命名为 `removed_instance_keys`；按 `(InstancePath, GraphId)` 匹配；FR-CG-13 级联清理；FR-GUI-24 管理 | 已关闭 |
| OQ-45 | 任何层级 Input/Output 一律携带 `Boundary{port_kind}`，默认 Data | 已关闭 |
| OQ-46 | `check-doc` 拆多条断言；`tools/check_doc.py` 定位（v0.5.6 由 OQ-47 修正为阶段 0 交付） | 已关闭 |
| OQ-47 | `tools/check_doc.py` 定位为阶段 0 首周交付物 FR-TEST-01，非本轮已落地 | 已关闭 |
| OQ-48 | 新增 A10 断言：计数求和一致性 | 已关闭 |
| OQ-49 | 「类型层」改「编辑 API 运行时校验」；新增 `SourceNodeNotRoot` 与 `DffParamsInvalid` | 已关闭 |
| OQ-50 | 删除「7 天」时间规则；加载时立即诊断；`RemovedInstanceKey` 字段统一 | 已关闭 |
| OQ-51 | 边界激励语义明确；未实例化子图不单独试跑（写入非目标） | 已关闭 |
| OQ-52 | 单模块 `.v` 导入时该模块即 root 图；root 尚无 primary 时置位 | 已关闭 |
| OQ-53 | 逐 FR ID 语义变更表（§0.7）纳入 A6 例外判定 | 已关闭 |
| **OQ-54** | **root 源节点导出端口名固定；FR-VF-11 识别集扩展；7.7 补模块端口名 vs 节点端口名两套规则** | 已关闭 |
| **OQ-55** | **FR-GUI-04 诊断按类型分派；新增 `ParamInvalid`** | 已关闭 |
| **OQ-56** | **A6 口径改为「行文本变更即入表」** | 已关闭 |
| **OQ-57** | **A5 拆 A5a/A5b；A9 拆 A9a/A9b** | 已关闭 |
| **OQ-58** | **加载期与导入期执行同一套不变量校验；`VersionMismatch` P0 行为** | 已关闭 |
| **OQ-59** | **Clock 边界未连接 = 实例级降效 + `ClockBoundaryUnconnected` Warning** | 已关闭 |
| **OQ-60** | **§7.9 P0 核心 20 种唯一清单；A10 改为与清单对比** | 已关闭 |
| **OQ-61** | **FR-VF-11 primary 归属按模块端口声明顺序** | 已关闭 |
| **OQ-62** | **§4.5 标题改「项目、持久化与工具链」** | 已关闭 |
| OQ-02 | 波形库：`egui_plot` 阶梯线（阶段 1a 开工前确认实现细节，不阻塞） | 待定（非阻塞） |
| OQ-04 | 行为级 Verilog 范围：阶段 3 再评估 | 待定（非阻塞） |

**OQ 全部拍板；文档机械校验待 FR-TEST-01 交付后出具；源码侧校验（A5b）待阶段 0 后执行。**

---

## 11. 需求追溯矩阵（摘要）

| 场景 | 覆盖需求 |
|---|---|
| SC-01 打开 Verilog | FR-VF-01/02/03/07/09/10/11, FR-CG-09/12, FR-GUI-01/12, FR-PRJ-02, FR-CG-08 |
| SC-02 拼接并仿真 | FR-CG-01~03/07/10/11/12, FR-SIM-01~03/05~12/15, FR-GUI-02~04/08~11/16/17/22 |
| SC-03 修改导入电路 | FR-CG-02/07/16, FR-GUI-03/04, FR-SIM-11, 4.6.2 |
| SC-04 导出 Verilog | FR-CG-06, FR-PRJ-03, 9.2.1, 9.2.3, 4.6.8, 4.6.10 |
| SC-05 深入子模块 | FR-CG-05/09/12, FR-GUI-12/18, FR-VF-03, FR-SIM-12 |
| SC-06 局部细节 | FR-GUI-05/06/07/13/15 |
| SC-07 输入激励 | FR-GUI-10/22, FR-SIM-03/10, FR-SIM-09, 4.6.1, 4.6.9 |
| SC-08 纯组合调试 | 4.6.5, FR-SIM-05, FR-GUI-09 |
| SC-09 新建/删除子图 | FR-GUI-20/23, FR-CG-01/05/12/13/14, FR-PRJ-01, 7.6 |
| SC-10 多实例独立激励 | OQ-29, FR-GUI-22, FR-PRJ-01, FR-SIM-12, 4.6.9, 7.6 |
| SC-11 已删除实例键管理 | FR-SIM-15, FR-GUI-24, FR-PRJ-01, OQ-44/OQ-50, 7.6 |

---

**一句话总结**：Verilite v0.5.7 修复 v0.5.6 的 3 项阻塞（fixture 补 9 种 P1 运算与 Submodule Clock 边界、root 源节点导出名固定、FR-GUI-04 诊断按类型分派）、4 项高优先（A6 口径改为「行文本变更即入表」、A5/A9 拆分、加载期与导入期不变量校验、Clock 边界实例级降效）、6 项中等（§7.9 P0 核心 20 种唯一清单、A10 可执行、§4.5 标题、FR-VF-11 声明顺序、Submodule Clock fixture、Dff 2 Input）、2 项低优先（OQ 引用、状态行措辞）；补 `ParamInvalid`/`ClockBoundaryUnconnected` 两个 DiagCode；§0.7 逐 FR ID 表扩至 21 行覆盖本轮全部语义变更。**OQ 全部拍板；文档机械校验待 FR-TEST-01 交付后出具；源码侧校验（A5b）待阶段 0 后执行；14.5—19.5 周可交付阶段 0—3。**