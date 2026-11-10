# Verilite 需求文档

**版本**：v0.5.9（开工补丁，冻结基线）
**状态**：OQ 全部拍板；`check-doc` 待 FR-TEST-01 交付（阶段 0 首周）；机械自检项在脚本交付前标 `[待脚本]`
**基线**：v0.5.8
**目标**：恢复 v0.5.8 未记录删除的 5 个验收要素 + 6 项下沉到 §4；修正 §0.7 台账（贴 diff 原文、补 15 行、删 3 行「不变」、注脚去失实）；立 OQ-41 对偶规则（root 边界恒 Data）；统一导出顺序为 NodeId 升序；补「非 Data 边界」槽位；补 Enable/Async 导入未交付时导出报错；A5a 附输出摘要；恢复 OQ 交叉引用。

---

## 0. v0.5.9 修订说明

### 0.1 本轮决策与修正

| 编号 | 决策/修正 | 理由 |
|---|---|---|
| **OQ-73（拍板）** | **恢复 v0.5.8 删除的 5 个无承载处验收要素**：FR-CG-13「提示引用位置」、FR-SIM-07「使能需 Enable 源驱动」、FR-GUI-22 面板字段清单、FR-GUI-24「若当前有匹配实例」、FR-PRJ-01/FR-SIM-12「StimulusConfig 按实例路径索引」；**同时恢复 6 项下沉到 §4**：FR-CG-02 级联范围、FR-CG-16 子图 name→导出模块名、FR-SIM-12「已删除键不填入」、FR-SIM-15「不匹配不恢复」、FR-SIM-12「两层嵌套」、FR-GUI-23 引用 | 修复 B1：压缩违反「验收列只增不减」老 invariant |
| **OQ-74（拍板）** | **OQ-41 对偶规则**：**Clock/Reset/Enable-kind 边界只允许存在于子图；root 图的边界 Input/Output 一律 `port_kind = Data`**；root 的时钟/复位/使能语义只由源节点表达；保留名禁令扩到 **root 全部边界节点**（不限 Data）；加入 FR-CG-15 校验集与加载/导入不变量 | 修复 B3/H2：root 图允许非 Data 边界，回读必失败 |
| **OQ-75（拍板）** | **导出端口声明顺序统一为 NodeId 升序**，删 7.7 第 5 项的「字典序/若需稳定」二选一；顺序表补「**非 Data 边界**」槽位：① 源节点（仅 root）按规则二；② 非 Data 边界按 PortKind（Clock→Reset→Enable）再 NodeId 升序；③ Data 边界按 NodeId 升序 | 修复 H1/H3：两套顺序规则冲突；子图非 Data 边界无槽位 |
| **OQ-76（拍板）** | **4.6.11 导出器义务扩**：子图含 **Enable/Async-Reset 边界**而对应导入能力未交付时，导出报 `ParamInvalid`（与不可推断同等处理） | 修复 H4：可推断但导入不支持，阶段 3 互逆不成立 |
| **OQ-77（拍板）** | **§0.7 台账注脚改为「本表应由 `check_doc.py` 生成；脚本交付前由人工按同一口径维护，交付后以脚本输出替换」**；左右列**贴 git diff 原文**而非摘要；补 15 行漏项；删 3 行「不变（措辞）」 | 修复 B2：注脚失实；摘要失真；漏项；不该入表 |
| **OQ-78（拍板）** | **A5a 附输出摘要**：`§7.2 name_index 前一行 = #[serde(skip)]，1 处匹配`；机械项 `[x]` 必须附摘要 | 修复 M1：§9.5 硬规则被自身违反 |
| **OQ-79（拍板）** | **§0.5 补 FR-CG-11 记录**：删除不存在字段 `next_id`，改引 §7.2 `next_node_id` | 修复 M3：修了真实错误但未记录 |
| **OQ-80（拍板）** | **恢复 §4.6.10/4.6.11/7.7 与本轮改动 FR 行的 OQ 交叉引用**；A7 加「每条已关闭 OQ 至少被正文引用一次」的反向断言 | 修复 M2：OQ 引用从 70 处砍到 8 处，决策链路断裂 |

### 0.2 阻塞级修复

| 阻塞 | 修复 |
|---|---|
| **B1** 5 个验收要素消失 + 6 项下沉 | OQ-73：全部恢复到 §4；§0.5 逐条记录 |
| **B2** A6 台账失准 + 注脚失实 | OQ-77：注脚改「应」；贴 diff 原文；补 15 行；删 3 行「不变」 |
| **B3** OQ-41 对偶缺失 | OQ-74：root 边界恒 Data；保留名扩到全部边界；入 FR-CG-15 + 加载/导入校验 |

### 0.3 高优先修复

| 高 | 修复 |
|---|---|
| **H1** 两套导出顺序规则 | OQ-75：统一为 NodeId 升序 |
| **H2** root Output 观察 Clock 无规则 | 采纳 OQ-74 后自动消失；4.6.11 明写「推断算法只适用于子图边界；root 边界恒 Data」 |
| **H3** 子图非 Data 边界无槽位 | OQ-75：顺序表补「非 Data 边界」槽位 |
| **H4** Enable/Async 可推断但导入不支持 | OQ-76：导出报 `ParamInvalid` |

### 0.4 中等/低优先修复

| # | 修复 |
|---|---|
| **M1** A5a 违反 §9.5 硬规则 | OQ-78：附输出摘要 |
| **M2** OQ 交叉引用砍到 8 处 | OQ-80：恢复 §4.6.10/4.6.11/7.7 与改动 FR 行；A7 加反向断言 |
| **M3** FR-CG-11 删 `next_id` 未记录 | OQ-79：§0.5 补一行 |
| **L1** 9.3.1 Input/Output fixture 内容相同 | 注明「同一份图复制到两个 kind 目录」 |
| **L2** §0.5 列 FR-CG-15「不变（措辞）」 | 删除该行 |

### 0.5 验收列变更（对照 v0.5.8）

| 位置 | 变更 | 类别 |
|---|---|---|
| FR-CG-02 | 恢复「删节点级联删端口/连线/LayoutData/name_index；删子模块实例不删子图」 | 恢复（OQ-73） |
| FR-CG-11 | 删除不存在字段 `next_id`；改引 §7.2 `next_node_id`；保留名扩到 root 全部边界 | 记录（OQ-79）+ 语义变更（OQ-74） |
| FR-CG-12 | 补「root 边界恒 Data；非 Data 边界只在子图」 | 语义变更（OQ-74） |
| FR-CG-13 | 恢复「提示引用位置」 | 恢复（OQ-73） |
| FR-CG-15 | 补「root 边界非 Data 拒绝；保留名扩到全部边界」 | 语义变更（OQ-74） |
| FR-CG-16 | 恢复「子图 name 改名→导出模块名更新」 | 恢复（OQ-73） |
| FR-SIM-07 | 恢复「使能需 Enable 源驱动」 | 恢复（OQ-73） |
| FR-SIM-12 | 恢复「已删除键不填入」「两层嵌套」「StimulusConfig 按实例路径索引」 | 恢复（OQ-73） |
| FR-SIM-15 | 恢复「不匹配不恢复」 | 恢复（OQ-73） |
| FR-GUI-22 | 恢复面板字段「Clock 周期/primary、Reset active_low/value、Enable value」 | 恢复（OQ-73） |
| FR-GUI-24 | 恢复「若当前有匹配实例」 | 恢复（OQ-73） |
| FR-PRJ-01 | 恢复「StimulusConfig 按实例路径索引」 | 恢复（OQ-73） |
| FR-CG-06 | 补「Enable/Async 边界导入未交付时导出报 `ParamInvalid`」 | 语义变更（OQ-76） |
| FR-VF-01 | 恢复 OQ-52/OQ-58 交叉引用 | 措辞（OQ-80） |
| FR-VF-11 | 恢复 OQ-43/OQ-54/OQ-61/OQ-70 交叉引用 | 措辞（OQ-80） |

**本轮无新增压缩**；§9.5 要求「删除必须在 §0.5 表记录」。

### 0.6 CI 机械校验（阶段 0 交付；节号引用改为锚点）

`tools/check_doc.py` 为 **FR-TEST-01（P0 阶段 0 首周交付）**。文档内所有「CI 强制执行」均指「阶段 0 交付后强制执行」。脚本仅依赖 Python 3.10+ 标准库。

| 断言 | 检查内容 | 执行模式 |
|---|---|---|
| A1 | §4 全部 ID 被 §8 矩阵覆盖，无重复、无跨阶段 | 机械 |
| A2 | 4.6.4 声明的语法构造都有 NodeKind 或降级目标 | 机械 |
| A3 | 每个 NodeKind 的 PortKind 产出在 7.5.1 有定义 | 机械 |
| A4a | 4.6.10 映射覆盖 §7.2 全部 NodeKind（31 种） | 机械 |
| A4b | FR-CG-06 测试范围 26 = 31 − 源节点 3 − Bram/Dsp 2 | 机械 |
| A5a | 文档侧：§7.2 `name_index` 标注 `#[serde(skip)]` | 机械 |
| A5b | 源码侧：`verilite-core` 无 GUI 类型引用 | **crate 不存在时 SKIP** |
| **A6** | **`changed_rows(§4, baseline)` 去除 Markdown 后与基线文本不同 ⇒ 该 ID 必须在 **A6 台账**出现**；措辞变更也入表 | 机械（git diff 取基线） |
| A7 | 附录编号与正文引用一致；**每条已关闭 OQ 至少被正文引用一次** | 机械 |
| A8 | §7.8 枚举定义完整；代码块无 Markdown 泄漏 | 机械 |
| A9a | 重复定义检测（`pub (struct\|enum) (\w+)` 计数 0 重复） | 机械 |
| A9b | 跨节字段级一致 | 人工 |
| A10 | 各处「20 种」与 §7.9 清单长度一致；清单 = 31 − 9 − 2 | 机械 |
| **A6 台账生成** | 脚本从 `git diff baseline..cur` 抽取 §4 变更行，贴 diff 原文；人工只填「变更原因」 | 机械 |
| **验收列只增不减检测** | 逐行比较 §4 验收列，缺失要素须在 §0.5 表出现 | 机械 |

**硬规则**：§9.5 中标 `[x]` 的机械项必须附「脚本输出摘要」；`check_doc.py` 交付前，机械项一律 `[待脚本]`，人工不得先打勾。

### 0.7 逐 FR ID 语义变更表（v0.5.8 → v0.5.9，A6 台账）

> **本表应由 `check_doc.py` 生成；脚本交付前由人工按同一口径维护，交付后以脚本输出替换。** 左右列贴 git diff 原文；未变更行不入表。

| FR ID | v0.5.8 原文 | v0.5.9 原文 | 变更原因 |
|---|---|---|---|
| FR-CG-02 | 图编辑 API：增删节点、连接/断开、改参数、移动节点；级联删除 | 图编辑 API：增删节点、连接/断开、改参数、移动节点；级联删除（**删节点级联删端口/连线/LayoutData/name_index；删子模块实例不删子图**） | OQ-73 恢复 |
| FR-CG-06 | 补 Submodule 命名连接；不可推断 PortKind 报 `ParamInvalid` | 补 Submodule 命名连接；不可推断 PortKind 报 `ParamInvalid`；**Enable/Async 边界导入未交付时导出报 `ParamInvalid`** | OQ-76 |
| FR-CG-11 | ID 稳定 + `Node.name` 同图唯一 + `name_index` 派生不序列化；root Data 边界名不得使用保留名集；编辑 API 拒绝并诊断 `ParamInvalid` | ID 稳定 + `Node.name` 同图唯一 + **`next_node_id` 单调递增永不复用**（删除不存在字段 `next_id`）+ `name_index` 派生不序列化；**root 全部边界**名不得使用保留名集；编辑 API 拒绝并诊断 `ParamInvalid` | OQ-79 + OQ-74 |
| FR-CG-12 | 边界节点 PortKind 可配置：任何层级 Input/Output 一律携带 `Boundary{port_kind}`，默认 Data | 边界节点 PortKind 可配置：**子图**边界 Input/Output 携带 `Boundary{port_kind}`，默认 Data；**root 图边界一律 Data**（OQ-74）；子图边界 PortKind 决定父图 Submodule 端口 | OQ-74 |
| FR-CG-13 | 子图删除：未引用可删；有引用拒绝；删除时级联清理 `removed_instance_keys` | 子图删除：未引用可删；有引用拒绝**并提示引用位置**；删除时级联清理 `removed_instance_keys` | OQ-73 恢复 |
| FR-CG-15 | 时钟节点位置约束：Clock/Reset/Enable 只允许存在于 root 图；由编辑 API 运行时校验；root 图内至多一个 primary Clock | 时钟节点位置约束：Clock/Reset/Enable 只允许存在于 root 图；由编辑 API 运行时校验；root 图内至多一个 primary Clock；**root 边界非 Data 拒绝（`ParamInvalid`）；保留名禁令覆盖 root 全部边界** | OQ-74 |
| FR-CG-16 | 改名迁移：自动迁移 `StimulusConfig` 键；Submodule 前缀递归迁移；`CircuitGraph.name` 改名不动 InstancePath 但改导出模块名；冲突拒绝 | 改名迁移：自动迁移 `StimulusConfig` 键；Submodule 前缀递归迁移；**子图 name 改名→导出模块名更新**；冲突拒绝 | OQ-73 恢复 |
| FR-SIM-07 | DFF：边沿、同步/异步复位、使能、初值、独立复位值 | DFF：边沿、同步/异步复位、使能、初值、独立复位值；**使能需 Enable 源驱动** | OQ-73 恢复 |
| FR-SIM-12 | 降级签名：`(&Project, GraphId) → Result<FlatNetlist, Error>`；已删除实例键不填入；Clock 边界未连接：降级成功 + `ClockBoundaryUnconnected` Warning | 降级签名：`(&Project, GraphId) → Result<FlatNetlist, Error>`；**解析 `Project.stimulus` 按实例路径填入 `FlatNetlist.stimulus`**；**已删除实例键不填入，除非重新实例化匹配**；Clock 边界未连接：降级成功 + `ClockBoundaryUnconnected` Warning；**两层嵌套降级** | OQ-73 恢复 |
| FR-SIM-15 | 已删除实例键管理：`Vec<RemovedInstanceKey>`；重新实例化按 `(InstancePath, GraphId)` 匹配恢复；加载时无匹配条目立即发 `StimulusKeyOrphaned`（Info） | 已删除实例键管理：`Vec<RemovedInstanceKey>`；重新实例化按 `(InstancePath, GraphId)` 匹配恢复；**不匹配不恢复**；加载时无匹配条目立即发 `StimulusKeyOrphaned`（Info） | OQ-73 恢复 |
| FR-GUI-22 | StimulusConfig 面板：按实例路径列出 Clock/Reset/Enable/Input；root Input 与子图边界 Input 分组显示；Clock-kind 边界未连接标注 | StimulusConfig 面板：按实例路径列出 **Clock 周期/primary、Reset active_low/value、Enable value**；Input 待生效值；root Input 与子图边界 Input 分组显示；Clock-kind 边界未连接标注 | OQ-73 恢复 |
| FR-GUI-24 | 已删除实例键管理面板：列出 `removed_instance_keys`；提供「恢复」/「清理」；无匹配实例的条目高亮并附 `StimulusKeyOrphaned` 诊断 | 已删除实例键管理面板：列出 `removed_instance_keys`；提供「恢复」（**若当前有匹配实例**）/「清理」；无匹配实例的条目高亮并附 `StimulusKeyOrphaned` 诊断 | OQ-73 恢复 |
| FR-PRJ-01 | 保存/加载（JSON + `version` + 稳定 ID + 多图集合 + StimulusConfig + `removed_instance_keys`）；加载后执行与编辑 API 同一套不变量校验；`version` 不匹配 P0 = 拒绝加载 + `VersionMismatch` | 保存/加载（JSON + `version` + 稳定 ID + 多图集合 + **StimulusConfig 按实例路径索引** + `removed_instance_keys`）；加载后执行与编辑 API 同一套不变量校验（**含 root 全部边界保留名**）；`version` 不匹配 P0 = 拒绝加载 + `VersionMismatch` | OQ-73 恢复 + OQ-74 |
| FR-VF-01 | 结构化 Verilog：模块、实例化、门级原语、`assign`；单模块 `.v` 导入时该模块即 root 图；多模块导入时顶层为 root；导入结果经与编辑 API 同一校验入口落库 | 结构化 Verilog：模块、实例化、门级原语、`assign`（OQ-52）；单模块 `.v` 导入时该模块即 root 图；多模块导入时顶层为 root；导入结果经与编辑 API 同一校验入口落库（OQ-58） | OQ-80 恢复交叉引用 |
| FR-VF-11 | root 端口识别：...；子模块端口按用法推断：Reset/Enable 区分算法；Output 端口 PortKind 由驱动它的边界 Input 传递（纯直通），否则 Data；不可唯一推断时报 `ParamInvalid` | root 端口识别：...（OQ-43/OQ-54/OQ-61）；子模块端口按用法推断：Reset/Enable 区分算法（OQ-70）；Output 端口 PortKind 由驱动它的边界 Input 传递（纯直通），否则 Data；不可唯一推断时报 `ParamInvalid` | OQ-80 恢复交叉引用 |

> 未列出的 FR ID 表示本轮文本无变更。`FR-CG-15`/`FR-GUI-01`/`FR-GUI-02` 的 v0.5.7 变更已在 v0.5.7 台账记录，本轮无新变更，**不入表**。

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
- **未实例化子图不提供单独试跑**（OQ-51）。

### 1.4 MVP 定义（阶段 1a，仅 P0）

**MVP = 阶段 0 + 阶段 1a 的 P0 项**：

> 用户能在画布上拼接含 Input、Output、Const、Clock、Reset、Enable、DFF、LUT 及 11 种 P0 核心运算节点的电路；配置主时钟、Input toggle、Reset/Enable toggle；运行仿真并看到连线按 **0/1/X/Z** 着色回显与**波形**；项目可保存/加载/撤销；可新建子图并实例化为子模块。**不含** Verilog 导入、子模块导航、导出、P1 运算节点、P1 GUI。

---

## 2. 术语

| 术语 | 定义 |
|---|---|
| **Project** | 多图容器：`HashMap<GraphId, CircuitGraph>`、`root: GraphId`、`StimulusConfig`、`version` |
| **CircuitGraph** | 单张层次化电路图，含 `name`（Project 内唯一） |
| **StimulusConfig** | Project 级激励配置，键为 `InstancePath` |
| **InstancePath** | 实例路径 + 节点名；顶层为 `[name]` |
| **FlatNetlist** | 由 Project 降级得到的平坦网表 |
| **P0 核心运算节点** | Add、Sub、And、Or、Xor、Not、LogicNot、Mux、Slice、Concat、Resize（11 种） |
| **P1 运算节点** | Mul、Shl、Shr、Eq、Neq、Lt、Le、Gt、Ge（9 种） |
| **P0 核心 20 种** | 见 §7.9 唯一清单 |
| **LogicVec / Logic4** | 位向量 / `0/1/X/Z` |
| **tick** | 内部最小时间单位；P0 主时钟 1 周期 = 2 tick |
| **主时钟** | `step_cycle` 驱动的时钟，root 图唯一 `primary: true` |
| **图等价** | 结构等价，忽略名称/ID/布局（9.2.1）；不含源节点，不含 Lut |
| **严格等价** | 含名称/ID/布局的等价（9.2.2，撤销用） |
| **功能等价** | 仿真变化点一致（9.2.3；Lut 用） |
| **边界节点** | 子图内 Input/Output 节点，`PortKind` 可配置；**root 图边界恒 Data**（OQ-74） |
| **根图（root）** | Project 入口图；Clock/Reset/Enable 节点只允许存在于 root 图；**root 边界一律 Data** |
| **子图** | 非 root 的 CircuitGraph；时钟/复位/使能通过边界 Input/Output 表达 |
| **未实例化子图** | 未被 root 通过 Submodule 链引用到的子图 |
| **已删除实例键** | `removed_instance_keys` 中的 `(InstancePath, GraphId)` |
| **模块端口名 vs 节点端口名** | 模块端口名是导出 Verilog 顶层 `input` 的标识符；节点端口名是 `Add.in0` 等。**两套规则独立**（7.7） |
| **A6 台账** | §0.7 逐 FR ID 语义变更表；由 `check_doc.py` 生成 |

---

## 3. 用户与场景

### 3.1 目标用户

- **学习者**：通过积木拼接理解原语、组合/时序逻辑和信号传播。
- **原型设计者**：用 Verilog 描述小电路，导入后可视化检查、手动调整、快速仿真。
- **教学者**：用可视化画布演示电路结构和仿真行为。

### 3.2 核心场景

| 编号 | 场景 | 描述 |
|---|---|---|
| SC-01 | 打开 Verilog 查看 | 打开 `.v`，解析并渲染结构级积木图 |
| SC-02 | 拼接并仿真 | 拖积木、连线、设参数、配激励、运行、看回显与波形 |
| SC-03 | 修改导入电路 | 在渲染图上增删节点/连线，再仿真 |
| SC-04 | 导出 Verilog | 将拼接电路导出为结构化 Verilog |
| SC-05 | 深入子模块 | 双击子模块进入，面包屑返回 |
| SC-06 | 局部细节 | 缩放/平移查看端口名、位宽、真值表、DFF 状态 |
| SC-07 | 输入激励驱动 | 手动 toggle Input、Reset、Enable；配置 Clock |
| SC-08 | 纯组合电路调试 | 无 Clock 时拼接 `Input → 运算节点 → Output` 并观察输出 |
| SC-09 | 新建/删除子图 | 新建子图、配置边界端口、实例化；删除未被引用的子图 |
| SC-10 | 多实例独立激励 | 同一子图被父图实例化两次，两个实例各自配置激励 |
| SC-11 | 已删除实例键管理 | 删除实例后其激励键保留；重新实例化可恢复；可手动清理 |

---

## 4. 功能需求

### 4.1 CircuitGraph 核心模型

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-CG-01 | 定义 Node/Port/Wire/PrimitiveParams/SubmoduleRef/LayoutData/**Project/StimulusConfig** | P0 | 0 | JSON 序列化/反序列化；可构建含子图的 4 位计数器 |
| FR-CG-02 | 图编辑 API：增删节点、连接/断开、改参数、移动节点；级联删除（**删节点级联删端口/连线/LayoutData/name_index；删子模块实例不删子图**） | P0 | 0 | GUI 走 API；级联删除单测；删实例后子图仍存在且可被其他实例引用 |
| FR-CG-03 | 画布连线位宽严格相等，不兼容拒绝 | P0 | 0 | 错误含端口路径 |
| FR-CG-04 | LayoutData：位置、折叠、视口、书签；位置只由 LayoutData 持有。「可持久化」由 FR-PRJ-01 覆盖，**合并理由：避免重复** | P0 | 0 | 坐标 `[f32; 2]`；不参与仿真语义 |
| FR-CG-05 | 层次化子模块：`SubmoduleRef { graph: GraphId }`；实例名由 `Node.name` 承载 | P0 | 0 | 两层嵌套；接口映射含类型 |
| FR-CG-06 | 图 → 结构化 Verilog 导出（`verilite-emit`）；逐 NodeKind 互逆测试范围 26 种 = 25 图等价 + 1 Lut 功能等价；**Submodule 一律命名连接**；**不可推断 PortKind 时导出报 `ParamInvalid`**；**Enable/Async 边界导入未交付时导出报 `ParamInvalid`**（OQ-76） | P1 | 3 | 25 种图等价（9.2.1）+ Lut 功能等价（9.2.3）；Dff 6 份归一化断言；命名连接回读双射成功；不可推断 PortKind 报错；Enable/Async 边界导入未交付报错 |
| FR-CG-07 | 撤销/重做：所有图编辑 API 可撤销 | P0 | 0 | 100 步；撤销后**严格等价**（9.2.2） |
| FR-CG-08 | 自动布局：导入后按拓扑层级生成初始位置 | P0 | 2 | 分层，Input 最左、Output 最右；无节点重叠 |
| FR-CG-09 | 子模块接口映射：模块 `input/output` ↔ 边界节点；类型一一对应 | P0 | 0 | 端口名/方向/位宽/PortKind 一一对应；模块名 = `CircuitGraph.name` |
| FR-CG-10 | 类型兼容矩阵（PortKind） | P0 | 0 | 7.5.2 矩阵；API 与 GUI 一致 |
| FR-CG-11 | ID 稳定 + `Node.name` 同图唯一 + **`next_node_id` 单调递增永不复用** + `name_index` 派生不序列化；**root 全部边界**名不得使用保留名集（`clk/clock/clk_<n>/rst/reset/nrst/resetn/rst_<n>/en/enable/ce/en_<n>`）；编辑 API 拒绝并诊断 `ParamInvalid` | P0 | 0 | 保存/加载 ID 不漂移；删除后新增 ID 不复用；root 全部边界保留名被拒 |
| FR-CG-12 | **边界节点 PortKind 可配置**：**子图**边界 Input/Output 携带 `PrimitiveParams::Boundary { port_kind }`，默认 Data；**root 图边界一律 Data**（OQ-74）；子图边界 PortKind 决定父图 Submodule 端口 | P0 | 0 | 子图 Input/Output 携带 Boundary；root 边界恒 Data；子图 clk 边界 PortKind=Clock，父图 Clock 可连入 |
| FR-CG-13 | 子图删除：未引用可删；有引用拒绝**并提示引用位置**；删除时级联清理 `removed_instance_keys` | P0 | 0 | 无引用可删；有引用拒绝 `SubgraphReferenced` 并提示引用位置；删后无该图条目 |
| FR-CG-14 | `CircuitGraph.name: String`，Project 内唯一 | P0 | 0 | 保存/加载 name 恢复；重名被拒绝 |
| FR-CG-15 | **时钟节点位置约束**：Clock/Reset/Enable 只允许存在于 root 图；**由编辑 API 运行时校验**；root 图内至多一个 primary Clock；子图插入返回 `Err(SourceNodeNotRoot)`；root 第二个 primary 返回 `Err(PrimaryClockConflict)`；**root 边界非 Data 拒绝（`ParamInvalid`）；保留名禁令覆盖 root 全部边界**（OQ-74） | P0 | 0 | 子图调色板不提供三类源；子图插入 `SourceNodeNotRoot`；root 第二个 primary `PrimaryClockConflict`；root 边界非 Data 或保留名 `ParamInvalid` |
| FR-CG-16 | **改名迁移**：自动迁移 `StimulusConfig` 键；Submodule 前缀递归迁移；**子图 name 改名→导出模块名更新**；冲突拒绝 | P0 | 0 | 节点改名保留激励；Submodule 改名迁移子树；子图 name 改名导出模块名更新；冲突拒绝 |

### 4.2 仿真内核

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-SIM-01 | `Logic4`/`LogicVec`，IEEE 1364 四态真值表 | P0 | 1a | `0 & X = 0`、`1 \| X = 1`；单测覆盖 |
| FR-SIM-02 | 事件驱动 + delta cycle，上限可配（默认 1000） | P0 | 1a | 达上限报错，不崩溃 |
| FR-SIM-03 | 原语：LUT、DFF、Input、Output、Const、Clock、Reset、Enable 及 P0 核心 11 种运算 | P0 | 1a | 每原语单测；Reset/Enable 语义见 4.6.9 |
| FR-SIM-04 | 原语：BRAM、DSP | P2 | 4 | 行为级桩 |
| FR-SIM-05 | 接口：`step_cycle`、`step_event`、`step_delta`、`query_signal`、`query_waveform`、`rebuild(&FlatNetlist)` | P0 | 1a | 零 GUI 依赖；激励从 `FlatNetlist.stimulus` 读取 |
| FR-SIM-06 | 波形历史：每信号最近 N 变化点，N 默认 10000 | P0 | 1a | 按变化点存储；B5 内存核算 |
| FR-SIM-07 | DFF：边沿、同步/异步复位、使能、初值、独立复位值；**使能需 Enable 源驱动** | P0 | 1a | `Dff { edge, reset, enable, init: LogicVec, reset_value: Option<LogicVec> }`；初值默认 X；`enable=true` 必须由 Enable 源驱动；归一化见 4.6.10 |
| FR-SIM-08 | 多驱动：冲突输出 X 并诊断 | P0 | 1a | 诊断含冲突源；`drivers: Vec` |
| FR-SIM-09 | 未连接输入默认 Z；Z 视为 X；无 resolution/pullup/tri-state；**Clock 边界未连接例外见 4.6.5** | P0 | 1a | 单测覆盖 Z 参与运算 |
| FR-SIM-10 | 时间：`time: u64` = tick；`cycle: Option<u64>`；`delta: u32`；root 主时钟 `period_cycles = 1` | P0 | 1a | negedge 可被观察；同 tick 多变化可排序；主时钟唯一性由 FR-CG-15 保证 |
| FR-SIM-11 | 运行中 `rebuild`：改图暂停，点「应用修改」后重建 | P0 | 1a | 失败保留旧网表；成功按 4.6.2 延续 |
| FR-SIM-12 | 降级签名：`(&Project, GraphId) → Result<FlatNetlist, Error>`；**解析 `Project.stimulus` 按实例路径填入 `FlatNetlist.stimulus`**；**已删除实例键不填入，除非重新实例化匹配**；**Clock 边界未连接：降级成功 + `ClockBoundaryUnconnected` Warning**；**两层嵌套降级** | P0 | 1a | 两层嵌套降级；`stimulus` 按实例路径索引；已删除键不填入；Clock 边界未连接发 Warning |
| FR-SIM-13 | 编辑期多驱动警告 | P1 | 2 | 不阻止连接，GUI 高亮冲突端口 |
| FR-SIM-14 | P1 运算节点：Mul、Shl、Shr、Eq、Neq、Lt、Le、Gt、Ge 的仿真语义 | P1 | 1b | 每节点单测 |
| FR-SIM-15 | **已删除实例键管理**：`Vec<RemovedInstanceKey>`（`{path, graph}`）；重新实例化按 `(InstancePath, GraphId)` 匹配恢复；**不匹配不恢复**；加载时无匹配条目立即发 `StimulusKeyOrphaned`（Info）；FR-GUI-24 可管理 | P0 | 1a | 删实例→键进 removed；匹配恢复；不匹配不恢复；加载时无匹配诊断 |

### 4.3 Verilog 前端

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-VF-01 | 结构化 Verilog：模块、实例化、门级原语、`assign`（OQ-52）；**单模块 `.v` 导入时该模块即 root 图**；多模块导入时顶层为 root；**导入结果经与编辑 API 同一校验入口落库**（OQ-58） | P0 | 2 | V1、V2、V5 通过；V3/V4 导入后为 root；导入失败经 `SourceNodeNotRoot`/`PrimaryClockConflict`/`DffParamsInvalid`/`ParamInvalid` 诊断 |
| FR-VF-02 | `always @(posedge/negedge clk)` 单条非阻塞赋值及同步复位 `if/else`；异步复位导入 P0 不支持；不支持形式报错而非静默忽略；复位分支常量必须等于 `reset_value`（若设置）或声明初值，否则报错 `DffParamsInvalid` | P0 | 2 | V3、V4 通过；异步复位导入报错；不支持形式有明确错误；复位值不一致报错 |
| FR-VF-03 | 层次保留 | P0 | 2 | V5 通过 |
| ~~FR-VF-04~~ | ~~仿真前展开~~ **已退役，合并入 FR-SIM-12** | — | — | — |
| FR-VF-05 | 保留源码位置 | P1 | 2 | 点击定位源码行 |
| FR-VF-06 | 行为级语法降级 | P2 | 3 | 不阻塞 P0/P1 |
| FR-VF-07 | 解析错误报告：文件、行、列、消息；诊断面板可见 | P0 | 2 | 不崩溃；诊断面板有完整定位信息 |
| FR-VF-08 | 厂商原语识别 | P2 | 3 | Yosys 网表补充 |
| FR-VF-09 | 声明初值解析 | P0 | 2 | V3 从 0 起跑 |
| FR-VF-10 | 导入宽度适配：插入 Resize 节点；P0 仅 ZeroExtend/Truncate | P0 | 2 | V2 通过；按位宽判 mode |
| FR-VF-11 | **root 端口识别**：`clk`/`clock`/`clk_<n>` → Clock，`rst`/`reset`/`nrst`/`resetn`/`rst_<n>` → Reset，`en`/`enable`/`ce`/`en_<n>` → Enable；默认同步复位；**root 尚无 primary 时按模块端口声明顺序，第一个 Clock 置 `primary = true`**（OQ-43/OQ-54/OQ-61）。**子模块端口按用法推断**：**Reset/Enable 区分算法**（OQ-70）：`if (p) q <= C; else q <= d;` 且 C 为常量或 `reset_value` → p 为 Reset；`if (p) q <= d;` → p 为 Enable；**Output 端口 PortKind 由驱动它的边界 Input 传递（纯直通），否则 Data**；**不可唯一推断时报 `ParamInvalid`**。诊断提示；用户可覆盖 | P0 | 2 | V3/V4 root 时钟源识别且 primary 置位；V5 子模块 clk 推断为 Clock 边界；Reset/Enable 按算法区分；output 传递正确；不可推断报错；可改 PortKind |

### 4.4 积木画布（GUI）

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-GUI-01 | 节点渲染：P0 核心 20 种 NodeKind 可区分（**唯一清单见 §7.9**） | P0 | 0 | 形状/图标/端口可辨 |
| FR-GUI-02 | 调色板：覆盖 P0 核心 20 种（**唯一清单见 §7.9**）；子图内不提供 Clock/Reset/Enable | P0 | 0 | root 可拖出全部 20 种；子图缺 3 源 |
| FR-GUI-03 | 连线交互，按 7.5.2 校验 | P0 | 0 | 不兼容拒绝并高亮 |
| FR-GUI-04 | 属性面板：LUT、DFF、Const、边界 PortKind、运算参数；修改同步 Project 模型；**非法值按类型分派**：DFF → `DffParamsInvalid`；LUT 含 X → `LutXTableUnsupported`；位宽 → `WidthMismatch`；**root 边界保留名或非 Data 冲突 → `ParamInvalid`**；其余 → `ParamInvalid` | P0 | 0 | 修改同步 `Project`；五类诊断按类型分派 |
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
| FR-GUI-20 | 新建子图：Project 新建空图、输入 `name`、配置边界 Input/Output 及 PortKind、父图实例化为 Submodule；子图调色板不提供 Clock/Reset/Enable | P0 | 0 | 可建含 clk/rst 边界的子图并实例化连线；name 唯一；子图内无法拖出源节点 |
| FR-GUI-21 | P1 运算节点渲染与调色板 | P1 | 1b | 9 种可拖出、渲染、编辑 |
| FR-GUI-22 | StimulusConfig 面板：按实例路径列出 **Clock 周期/primary、Reset active_low/value、Enable value**；Input 待生效值；root Input 与子图边界 Input 分组显示；Clock-kind 边界未连接标注「该实例时序逻辑不推进」 | P0 | 0 | 列表粒度为实例路径；多实例独立；分组显示；未连接标注；字段可编辑 |
| FR-GUI-23 | 子图管理面板：列出全部子图（含 name）、引用计数、删除入口 | P0 | 0 | 与 FR-CG-13、FR-CG-14 一致 |
| FR-GUI-24 | **已删除实例键管理面板**：列出 `removed_instance_keys`；提供「恢复」（**若当前有匹配实例**）/「清理」；无匹配实例的条目高亮并附 `StimulusKeyOrphaned` 诊断 | P0 | 1a | 条目可见；恢复与清理生效；无匹配高亮 |

### 4.5 项目、持久化与工具链

| 编号 | 需求 | 优先级 | 阶段 | 验收标准 |
|---|---|---|---|---|
| FR-PRJ-01 | 保存/加载（JSON + `version` + 稳定 ID + 多图集合 + **StimulusConfig 按实例路径索引** + `removed_instance_keys`）；**加载后执行与编辑 API 同一套不变量校验**（源节点位置、primary 唯一、DFF 参数、PortKind 兼容、**root 全部边界保留名**）；**`version` 不匹配 P0 = 拒绝加载 + `VersionMismatch`**（迁移留阶段 3） | P0 | 0 | 布局/视口/激励/ID/子图/name/removed keys 恢复；校验失败拒绝加载并诊断；版本不匹配拒绝 |
| FR-PRJ-02 | 打开 Verilog 渲染为积木图；自动布局生效；可另存项目；**单模块 `.v` 导入时该模块即 root 图** | P0 | 2 | 不改源文件；布局生效；单模块导入为 root |
| FR-PRJ-03 | 导出结构化 Verilog | P1 | 3 | 由 FR-CG-06 覆盖 |
| FR-PRJ-04 | 版本迁移 | P1 | 3 | v1 → 当前 |
| FR-PRJ-05 | 波形导出 VCD/CSV | P2 | 4 | 时间戳与 tick 一致 |
| **FR-TEST-01** | **`tools/check_doc.py`（A1—A8、A9a、A10，A6 台账生成，验收列只增不减检测）交付** | P0 | 0 | 阶段 0 首周提交；CI 强制执行 |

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

**ResizeMode 与 signed 立场**：
- `ResizeMode { ZeroExtend, SignExtend, Truncate }`。
- P0 只支持 `ZeroExtend` 与 `Truncate`；`SignExtend` 排 P1。
- P0 不支持 signed 类型；导入 `$signed` 或 `signed` 声明报错。
- 导出形式统一为隐式赋值 `assign w[W-1:0] = a;`；导入器比较 W 与 a 位宽判定 mode。

**LHS→RHS 位宽回传**：`assign lhs = a OP b`，先确定 `lhs` 位宽 `W`，为 `a`、`b` 插入 Resize 到 `W`，运算输出 `W`。嵌套表达式递归应用。

#### 4.6.5 无主时钟图行为

- 零个 primary Clock 合法。
- 一个 primary Clock 合法（由 FR-CG-15 保证唯一）。
- `step_cycle` 在零个 primary Clock 时返回错误「无主时钟」。
- 用 `step_event` 推进一个事件，或 `step_delta` 收敛。
- toggle Input/Reset/Enable 立即生效并收敛。
- 波形横轴用 tick；无主时钟时 tick 由事件推进递增。
- **Clock-kind 边界未连接时，该实例时序逻辑不推进**（clk 恒 Z→X，DFF 保持），**其余部分正常仿真**；降级成功但发 `ClockBoundaryUnconnected` Warning；GUI 在 FR-GUI-22 标注「该实例时序逻辑不推进」。**不是整个 root 降级失败**。

#### 4.6.6 复位语义

控制栏「复位」按钮执行序列：

1. 先将所有 DFF 的 `init` 写入（模拟上电初值）。
2. 置所有 Reset 源为有效电平（`active_low` 决定极性；有效电平 = `active_low ? 0 : 1`）。
3. 推进 2 tick（一个主时钟周期）：异步复位立即生效并覆盖 init；同步复位在上升沿生效并覆盖 init（若 DFF 有 `reset_value` 则写 `reset_value`，否则写 `init`）。
4. 释放所有 Reset 源（回非激活电平 = `active_low ? 1 : 0`）。
5. delta 收敛。

- 无主时钟时：执行 1、2、4、5，跳过 3；异步复位立即生效，同步复位不生效。
- 「复位」不重置 tick 计数；波形标记复位时刻为垂直线。

#### 4.6.7 时间表示

- 内部时间单位：**tick**。P0 主时钟 1 周期 = 2 tick。
- `SimEvent.time: u64` = tick；`SimEvent.cycle: Option<u64>` = 主时钟周期数；`SimEvent.delta: u32`；`SimEvent.phase: Phase`。
- `period_cycles` 单位为主时钟周期：P0 主时钟 `period_cycles = 1`；非 primary Clock 为任意正整数（1 主周期 = 2 tick，半周期 = `period_cycles` tick，任意整数对齐）。
- 无主时钟图：`time` 为 tick（事件序号），`cycle = None`。
- 波形横轴统一为 tick，`cycle` 仅作辅助刻度。

#### 4.6.8 门级原语降级

- `and → And`；`or → Or`；`xor → Xor`；`not → Not`；`buf → 直连`。
- `nand → Not(And(a,b))`；`nor → Not(Or(a,b))`；`xnor → Not(Xor(a,b))`（两节点）。
- **不变量**：导出器不做节点合并/优化。
- `buf` 导入为直连（零节点），导出写回 `assign out = in;`，回读零节点。

#### 4.6.9 激励配置与 Reset/Enable 语义

> **数据结构定义见 §7.2**。本节只定义语义。

- 激励参数在 `StimulusConfig` 中，键为 `InstancePath`（按实例独立）。
- Reset 源默认 `value` 为非激活电平：`active_low ? 1 : 0`。
- Enable 源默认 `value = 1`。
- toggle 时序按同步/异步拆分：
  - 同步复位：下一主时钟上升沿生效。
  - 异步复位：立即生效并 delta 收敛。
  - Enable：下一主时钟上升沿生效。
- 值随项目持久化；降级时按 `InstancePath` 填入 `FlatNetlist.stimulus`。
- 同一子图两次实例化时，两个 `InstancePath` 各自独立激励。
- **主时钟唯一性**：Clock/Reset/Enable 只允许存在于 root 图；由编辑 API 运行时校验；root 图内至多一个 `primary: true`。
- **root 边界恒 Data**（OQ-74）：root 的时钟/复位/使能语义只由源节点表达；root 边界 `port_kind` 必须为 Data。
- **已删除实例键**：删除实例时键入 `removed_instance_keys`；按 `(InstancePath, GraphId)` 匹配恢复；加载时无匹配立即发 `StimulusKeyOrphaned`（Info）。
- **边界激励语义**：激励语义只挂在 root 源节点；子图边界 `Input{Boundary{port_kind}}` 是**纯连接**，激励落在 `inputs[path]: LogicVec`，无 `active_low`、无类型语义；边界未连接时按 FR-SIM-09 取 Z；**Clock-kind 边界未连接时该实例时序逻辑不推进**（4.6.5）。

#### 4.6.10 节点 → 语法导出映射（FR-CG-06 互逆保证）

| NodeKind | 导出为 Verilog |
|---|---|
| Input/Output | 模块端口声明；**模块端口名 = 该节点的 `Node.name`**（必须为合法标识符 `[A-Za-z_][A-Za-z0-9_$]*`）；params `Boundary{port_kind}`；**root 边界恒 Data**（OQ-74） |
| Const | `assign w = N'bXXX;` |
| **Clock/Reset/Enable** | 只存在于 root 图；导出为顶层 `input`，**名字固定**（OQ-54）：primary Clock → `clk`；非 primary Clock → `clk_<n>`（n 从 1 起，按 NodeId 升序）；Reset → `rst`/`rst_<n>`（同样编号）；Enable → `en`/`en_<n>`（同样编号）。**移出 FR-CG-06 逐 NodeKind 测试范围** |
| **导出端口声明顺序**（OQ-75） | **① 源节点（仅 root）按规则二；② 非 Data 边界按 PortKind（Clock→Reset→Enable）再 NodeId 升序；③ Data 边界按 NodeId 升序** |
| **Dff** | 按参数组合分形式（见下方细则） |
| **Lut** | `assign w = <full_minterm_or>;`：用 `~`/`&`/`\|` 展开全最小项 SOP；Lut 表含 X 输出时报错 `LutXTableUnsupported`；回读不识别为 Lut，互逆判据为功能等价 |
| Add/Sub/Mul | `assign w = a + b;` 等 |
| And/Or/Xor/Not | `assign w = a & b;` 等 |
| LogicNot | `assign w = !a;` |
| Shl/Shr | `assign w = a << b;` 等 |
| Eq/Neq/Lt/Le/Gt/Ge | `assign w = a == b;` 等 |
| Mux | `assign w = s ? a : b;` |
| Slice | `assign w = a[msb:lsb];` |
| Concat | `assign w = {a, b, ...};` |
| Resize（ZeroExtend / Truncate） | `assign w[W-1:0] = a;`（统一隐式赋值；导入器按 W 与 a 位宽判 mode） |
| Submodule | **`<child_name> <instance_name> (.port(wire), ...);`**：**一律命名连接**（OQ-72），端口名与子图边界 `Node.name` 一致；模块名 = `CircuitGraph.name` |
| Bram/Dsp | 阶段 4 交付，不在 FR-CG-06 测试范围 |

**DFF 导出细则**：

| `edge` | `reset` | `enable` | `reset_value` | 导出形式 | 回读 |
|---|---|---|---|---|---|
| posedge | None | false | 必须为 None | `always @(posedge clk) q <= d;` + 声明初值 | Dff{posedge, None, false, init, None} |
| posedge | None | true | 必须为 None | `always @(posedge clk) if (ce) q <= d;` | P0 不支持 enable 导入 |
| posedge | Sync | false | None 或 Some(v) | `always @(posedge clk) if (rst) q <= <v 或 init>; else q <= d;` + 声明初值 | Dff{posedge, Sync, false, init, Some(v)} 或 None（归一化） |
| posedge | Sync | true | 同上 | 同上 + ce 分支 | P1 扩展 |
| posedge | Async | false | None 或 Some(v) | `always @(posedge clk or posedge rst) ...` | P0 导入报错；画布拼接可用，导出可读 |
| negedge | 任意 | 任意 | 同上 | 镜像 posedge | 同上 |

**归一化规则**：
- **复位分支常量 == 声明初值 ⇒ `reset_value = None`**。
- **`reset: None` 时 `reset_value` 必须为 `None`**；否则编辑 API 拒绝并诊断 `DffParamsInvalid`。
- **`init` 与 `reset_value` 位宽必须 == DFF 数据位宽**；否则拒绝并诊断 `DffParamsInvalid`。
- `reset_value = Some(v)` 时 `v ≠ init`；若 v == init 则归一化为 None。

**关键约束**：
- P0 导入只识别 4 种 DFF 形式：`{posedge/negedge} × {None/Sync} × {enable: false}`，`init` 与 `reset_value` 可为任意 `LogicVec`（归一化后）。
- 异步复位与 enable 的导入排 P1；画布拼接仍可用，导出可读但不保证回读。
- **Enable/Async 边界导入未交付时导出报 `ParamInvalid`**（OQ-76）。
- `init == X` 时不导出声明初值，回读后 init 回落 X。

#### 4.6.11 边界节点 PortKind 传递与推断

- **子图** Input/Output 节点携带 `PrimitiveParams::Boundary { port_kind }`，默认 Data；**root 图边界一律 Data**（OQ-74）。
- 父图 Submodule 节点对应端口 PortKind 由子图边界节点决定。
- **子图内 Clock/Reset/Enable 节点不存在**；子图对时钟/复位/使能的需求通过边界 Input/Output 表达。
- **边界激励语义**见 4.6.9。
- **PortKind 推断算法**（回读侧，OQ-70；**只适用于子图边界**；root 边界恒 Data）：
  - **Reset 条件**：`if (p) q <= C; else q <= d;` 且 C 为常量或 `reset_value` → p 为 Reset。
  - **Enable 条件**：`if (p) q <= d;` → p 为 Enable。
  - **Output 端口 PortKind**：由驱动它的边界 Input **纯直通**传递；否则 Data。
  - **不可唯一推断时**：导出器必须报 `ParamInvalid`，不得静默落 Data。
- **导出器义务**：必须保证子图边界 PortKind 可由上述规则唯一推断；否则导出报 `ParamInvalid`。**子图含 Enable/Async-Reset 边界而对应导入能力未交付时，导出报 `ParamInvalid`**（OQ-76）。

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

- `CircuitGraph` 是唯一真相来源；GUI 修改走图编辑 API；导入结果也经同一校验入口落库。
- `CircuitGraph` 保持层次；`FlatNetlist` 由 core 降级产生（`&Project`）。
- 仿真内核只从 `FlatNetlist` 加载；激励由 `FlatNetlist.stimulus` 承载。
- **导出产物不承载激励配置**。
- **Clock/Reset/Enable 节点只存在于 root 图**；由编辑 API 运行时校验；子图通过边界 Input/Output + `Boundary{port_kind}` 表达；**root 边界恒 Data**（OQ-74）。
- 位置只由 `LayoutData` 持有；`Node` 无位置、无 GUI 类型。
- 四态逻辑从第一行代码开始。
- 撤销/重做基于图编辑 API 命令记录。
- `Node.name` 同图内唯一；ID 单调递增、永不复用；`CircuitGraph.name` Project 内唯一。
- **导出与降级互逆**：导出器不合并/优化节点；每个 NodeKind 在 4.6.10 有映射目标。
- **边界节点 PortKind 可传递**；**边界激励是纯连接**。
- **激励参数在 `StimulusConfig`（键为 `InstancePath`），不在 `PrimitiveParams`**。
- **Reset 默认非激活电平公式 `active_low ? 1 : 0` 与 4.6.6 有效电平公式 `active_low ? 0 : 1` 互斥**。
- **主时钟唯一性由 FR-CG-15 保证**。
- **已删除实例键按 `(InstancePath, GraphId)` 匹配恢复**。
- **单模块 `.v` 导入时该模块即 root 图**。
- **加载期与导入期必须执行与编辑 API 同一套不变量校验**。
- **Clock 边界未连接 = 实例级降效 + Warning**。
- **root 源节点导出端口名固定**；**边界模块端口名 = `Node.name`**；模块端口名与节点端口名是两套规则。
- **Submodule 一律命名连接**。
- **PortKind 不可唯一推断时导出报 `ParamInvalid`**；**Enable/Async 边界导入未交付时导出报 `ParamInvalid`**。
- **root 全部边界名不得使用保留名集**（OQ-74）。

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
    pub name: String,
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
| Input（**子图**） | `Boundary.port_kind`（默认 Data） | — |
| **Input（root）** | **Data**（OQ-74） | — |
| Output（**子图**） | — | `Boundary.port_kind`（默认 Data） |
| **Output（root）** | — | **Data**（OQ-74） |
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
- 子图由 `GraphId` 引用；删除 Submodule 实例不删子图。
- 子图删除见 FR-CG-13：用户显式删除未被引用的子图；删除时级联清理该图的 `removed_instance_keys` 条目。
- 激励按实例独立；已删除实例键见 FR-SIM-15。
- **未实例化子图不提供单独试跑**。

### 7.7 端口命名规则（三套独立规则）

**规则一：节点端口名（`Port.name`）**
- 表达式派生节点端口名一律走类型+序号规则：`Add.in0`、`Add.in1`、`Add.out`、`Mux.sel` 等。
- Verilog 线名只用于 Wire 标识，不参与端口命名。
- 导入节点：端口名按同上规则生成。
- 导出回读：端口名由导出器按同一规则生成。
- 9.2.1 图等价比较**节点端口名**：手工图与导出回读图一致。

**规则二：root 源节点模块端口名（导出 Verilog 顶层 `input` 标识符）**
- primary Clock → `clk`
- 非 primary Clock → `clk_<n>`（n 从 1 起，按 NodeId 升序）
- Reset → `rst` / `rst_<n>`（同编号）
- Enable → `en` / `en_<n>`（同编号）

**规则三：边界 Input/Output 模块端口名（导出 Verilog 顶层 `input`/`output` 标识符）**
- **= 该节点的 `Node.name`**（OQ-67）
- 必须为合法 Verilog 标识符：`[A-Za-z_][A-Za-z0-9_$]*`
- 编辑 API 校验；不合法拒绝并诊断 `ParamInvalid`
- **root 图全部边界不得使用保留名集**（OQ-74）：`clk`/`clock`/`clk_<n>`/`rst`/`reset`/`nrst`/`resetn`/`rst_<n>`/`en`/`enable`/`ce`/`en_<n>`；编辑 API、加载校验、导出前三处拒绝并诊断 `ParamInvalid`

**导出端口声明顺序**（OQ-75）：
1. **源节点（仅 root）按规则二**：`clk` 第一，其后 `clk_1..clk_n`，再 `rst`/`rst_<n>`，再 `en`/`en_<n>`
2. **非 Data 边界**（仅子图）按 PortKind（Clock→Reset→Enable）再 NodeId 升序
3. **Data 边界**按 NodeId 升序

**FR-VF-11 识别集**：`clk`/`clock`/`clk_<n>` → Clock；`rst`/`reset`/`nrst`/`resetn`/`rst_<n>` → Reset；`en`/`enable`/`ce`/`en_<n>` → Enable。

**两套端口名独立**：节点端口名不参与模块端口名，模块端口名不参与图等价的端口名比较。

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

### 7.9 P0 核心 20 种唯一清单

**定义**：P0 核心 20 种 = 以下枚举，与 FR-GUI-01/02、§8.2 验收「20 种」必须一致。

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

---

## 8. 优先级与阶段矩阵（唯一真相表）

### 8.1 阶段交付

| 阶段 | 工期（1 人全职） | 交付需求 | 关键交付物 |
|---|---|---|---|
| **0** | 3.5—4 周（含 0.5 周 egui-snarl spike + **FR-TEST-01 首周交付**） | FR-CG-01~05、07、09~16；FR-GUI-01~06、17、20、22、23；FR-PRJ-01；**FR-TEST-01** | 可拼 P0 核心 20 种、连线、平移缩放、撤销/重做、多图保存/加载、新建/删除子图、StimulusConfig 面板、编辑 API 运行时拒绝子图源节点与 root 边界保留名、改名迁移、`check_doc.py` 落地 |
| **1a / MVP（仅 P0 验收）** | 3—4 周 | FR-SIM-01~03、05~12、15；FR-GUI-07、08~11、15、16、24 | 仿真、波形、诊断、rebuild、无主时钟图；Clock 边界实例级降效 |
| **1b** | 1—1.5 周 | FR-SIM-14；FR-GUI-21 | P1 运算仿真与渲染 |
| **2** | 3—4 周（含 0.5 周 sverilogparse spike） | FR-CG-08；FR-VF-01~03、05、07、09~11；FR-GUI-12、13、18；FR-SIM-13；FR-PRJ-02 | V1—V5 渲染仿真；root 时钟源识别 + primary 按声明顺序置位；子模块端口用法推断；封装；宽度适配；单模块导入为 root；导入经同一校验入口 |
| **3** | 4—6 周 | FR-CG-06；FR-PRJ-03、04；FR-VF-06、08（可选） | 导出 Verilog 26 kind 互逆（25 图等价 + 1 Lut 功能等价，35 份 fixture）；命名连接；版本迁移 |
| **4** | 持续 | FR-SIM-04；FR-GUI-14、19；FR-PRJ-05 | BRAM/DSP、小地图、激励序列、VCD/CSV |

**合计 14.5—19.5 周**（阶段 0—3）。

### 8.2 阶段验收

- **阶段 0**：拼出含 **5 基础 + 3 源 + 11 运算 + 1 子模块 = 20 种**的电路；保存 JSON；重开恢复布局/视口/ID/StimulusConfig/子图/name/removed keys；**加载后执行不变量校验（含 root 全部边界保留名）**；撤销/重做 100 步；类型不兼容拒绝；级联删除正确；新建子图并实例化；**子图内无法拖出 Clock/Reset/Enable**（`SourceNodeNotRoot`）；**root 第二个 primary 拒绝**（`PrimaryClockConflict`）；**root 边界非 Data 或保留名拒绝**（`ParamInvalid`）；多实例独立激励；子图管理面板删除未引用子图并级联清理；改名迁移（含 Submodule 前缀递归）；**`python tools/check_doc.py` 通过 A1—A8、A9a、A10**。
- **阶段 1a / MVP（仅 P0 验收）**：计数器配主时钟、toggle Input/Reset/Enable、运行仿真，连线按 0/1/X/Z 着色、单步有短暂反馈、波形正确；纯组合无主时钟可交互；delta 超限诊断；多驱动 X；rebuild 按 4.6.2 延续；复位按 4.6.6 序列；同步/异步 toggle 时序；多实例独立；已删除实例键管理；**Clock-kind 边界未连接 = 实例级降效 + `ClockBoundaryUnconnected` Warning**。
- **阶段 1b**：9 种 P1 运算节点可拖出、渲染、参数编辑、仿真单测通过。
- **阶段 2**：V1—V5 渲染仿真；V3 从 0 起跑；V2 隐式扩展；V3/V4 root 时钟源识别 + primary 按声明顺序置位；V5 子模块 clk 推断为 Clock 边界；解析错误有文件/行/列/消息；子模块进入/返回；复位值不一致报 `DffParamsInvalid`；单模块 `.v` 导入为 root；导入经同一校验入口；**Reset/Enable 按算法区分；不可推断 PortKind 报 `ParamInvalid`**。
- **阶段 3**：导出 Verilog **26 kind / 35 份 fixture** 互逆：25 kind 图等价（含 Dff 6 份归一化、Resize 两 mode 统一隐式赋值、Slice/Concat/nand 两节点、Submodule 命名连接 + Clock 边界 PortKind 传递）+ 1 kind Lut 功能等价（n=2/4/6 三份）；DFF init 非 X 回读保持；reset_value 归一化回读保持；**Enable/Async 边界导入未交付时报 `ParamInvalid`**；版本迁移可用。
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
| V3 | 4 位计数器（`always @(posedge clk)`，`reg [3:0] q = 0;`） | 时序、初值、root clk 自动识别 + primary 按声明顺序 | 2 |
| V4 | 8 位移位寄存器（`always @(posedge clk)` 内 `if (rst) ... else ...`） | 同步复位 if/else、root rst 自动识别 | 2 |
| V5 | 两层嵌套：顶层实例化两个子模块（含 clk 穿透） | 层次保留、子模块端口按用法推断为 Clock 边界 | 2 |

### 9.2 等价定义

#### 9.2.1 图等价（FR-CG-06 导出回读用，Lut 除外）

两张 `CircuitGraph` 图等价当且仅当：

- 忽略节点位置、折叠、视口、书签、所有 ID、节点名称字符串；
- 按 `NodeKind` + `PrimitiveParams` + **节点端口名**/方向/位宽/PortKind 做结构匹配（**模块端口名不参与比较**）；
- Input/Output 的 `PrimitiveParams::Boundary` 必须一致；
- 存在节点双射与连线双射；
- 子模块递归满足；子图模块名比较 `CircuitGraph.name`；
- 导出器不合并/优化节点；`nand` 两节点导出两节点；Resize 两 mode 统一隐式赋值回读仍为 Resize；DFF 6 份归一化后回读保持；
- **受测 kind 不含 Clock/Reset/Enable**；fixture 中的辅助 Clock 节点仍参与双射，导出名固定，回读由 FR-VF-11 识别；
- 不覆盖 Lut（见 9.2.3）。

#### 9.2.2 严格等价（FR-CG-07 撤销用）

在 9.2.1 基础上，名称与 ID、布局数据也必须一致。

#### 9.2.3 功能等价（Lut 用）

两张图功能等价当且仅当：**在相同激励下，所有输出端口的仿真变化点（tick + 值）逐条一致**。

- **激励仅施加于 Input 端口**。
- **Lut**：对输入 ≤ 6（最多 64 组合）逐一施加，输出逐位一致。
- 忽略节点数量与结构差异。
- 不覆盖源节点。

### 9.3 关键 P0 验收的测试方法

#### 9.3.1 fixture 目录约定

`verilite-tests/fixtures/export_roundtrip/<NodeKind>/` 目录下，每个 fixture 一份**完整可仿真图**（含必要的 Input/Output/Clock/Reset 辅助节点），文件为 Verilite JSON 项目文件。

**图等价 fixture（25 kind / 32 份）**：

| NodeKind | 类别 | fixture 内容 | 份数 |
|---|---|---|---|
| Add/Sub/And/Or/Xor/Not/LogicNot/Mux | P0 运算 | 2 个 Input + 1 个 Output + 1 个运算节点 | 8 |
| Slice | P0 运算 | 1 个 Input + 1 个 Output + 1 个 Slice | 1 |
| Concat | P0 运算 | 2 个 Input + 1 个 Output + 1 个 Concat | 1 |
| Resize | P0 运算 | 1 个 Input + 1 个 Output + 1 个 Resize（ZeroExtend 与 Truncate 各一份） | 2 |
| Mul/Shl/Shr | P1 运算 | 2 个 Input + 1 个 Output + 1 个运算节点 | 3 |
| Eq/Neq/Lt/Le/Gt/Ge | P1 运算 | 2 个 Input + 1 个 Output（位宽 1）+ 1 个运算节点 | 6 |
| **Dff** | 基础 | **1 个 Clock + 2 个 Input（d、rst）+ 1 个 Output + 1 个 Dff**；4 形式各一份：`posedge/None`、`posedge/Sync`、`negedge/None`、`negedge/Sync`；另在 `posedge/Sync` 上增 `reset_value = None` 与 `Some(v≠init)` 两份归一化用例 | **6** |
| **Submodule（基本）** | 层次 | 父图 1 Input + 1 Output + 1 Submodule；子图 1 Data 边界 Input + 1 Data 边界 Output + 1 直通（`assign out = in;`） | 1 |
| **Submodule（Clock 边界）** | 层次 | **父图 1 Clock + 1 Input + 1 Output + 1 Submodule**；**子图 1 Clock 边界 Input `clk` + 1 Data 边界 Input `d` + 1 边界 Output `q` + 1 个 Dff（posedge/None）**；断言父图 Submodule 端口 `clk` PortKind = Clock | 1 |
| Const | 基础 | 1 个 Output + 1 个 Const | 1 |
| Input | 基础 | 1 个 Input + 1 个 Output（**同一份图复制到 `Input/` 与 `Output/` 两个 kind 目录**） | 1 |
| Output | 基础 | 同上（复制自 `Input/`） | 0 |

**功能等价 fixture（1 kind / 3 份）**：

| NodeKind | 类别 | fixture 内容 | 份数 |
|---|---|---|---|
| Lut | 基础 | n_inputs 个 Input + 1 个 Output + 1 个 Lut（n_inputs 取 2、4、6 各一份） | 3 |

**计数校验（两式独立）**：
- **受测 kind 数 = 25（图等价）+ 1（Lut 功能等价）= 26**；等于 §7.2 NodeKind 31 − 源节点 3 − Bram/Dsp 2。
- **fixture 份数 = 8 + 1 + 1 + 2 + 3 + 6 + 6 + 1 + 1 + 1 + 1（图等价；Input/Output 合一份）= 31**；**+ 3（Lut）= 34**。**注：Input 与 Output 共享同一份图文件**，按 kind 目录复制。

#### 9.3.2 测试方法表

| 需求 | 测试方法 |
|---|---|
| FR-CG-02 级联删除 | 删节点后断言端口/连线/LayoutData/name_index 无残留；删子模块实例后子图仍存在且可被其他实例引用 |
| FR-CG-07 撤销 100 步 | 100 次编辑后全部撤销，断言严格等价（9.2.2） |
| FR-CG-11 ID 稳定 + 保留名 | 保存→加载→再保存 ID 一致；删除后新增 ID 不复用；**root 全部边界设保留名拒绝 `ParamInvalid`** |
| FR-CG-12 边界 PortKind | **root 边界恒 Data**；子图 clk 边界 PortKind=Clock，父图 Clock 可连入 |
| FR-CG-13 子图删除 | 无引用可删；有引用拒绝 `SubgraphReferenced` **并提示引用位置**；删后无该图条目 |
| FR-CG-14 `CircuitGraph.name` | 保存/加载 name 恢复；重名拒绝 |
| FR-CG-15 时钟节点位置 | 子图调色板不提供三类源；子图插入 `SourceNodeNotRoot`；root 第二个 primary `PrimaryClockConflict`；**root 边界非 Data 拒绝 `ParamInvalid`** |
| FR-CG-16 改名迁移 | 节点改名键迁移；Submodule 改名子树迁移；**子图 name 改名→导出模块名更新**；冲突拒绝 |
| FR-SIM-05 无主时钟 | 纯组合 `step_cycle` 返回错误；`step_event` 收敛 |
| FR-SIM-06 N 语义 | 单信号 10001 变化点，保留最近 10000 |
| FR-SIM-07 使能源 | `enable=true` 但无 Enable 源驱动 → 断言诊断或拒绝 |
| FR-SIM-10 negedge | V3 波形断言 `phase: Falling` 存在且 `cycle` 正确；同 tick 多次变化 `delta` 递增 |
| FR-SIM-11 rebuild 失败 | 注入非法图 → 旧网表可 step |
| FR-SIM-12 降级 | `(&Project, root)` 两层嵌套降级；`stimulus` 按实例路径索引；已删除键不填入；**Clock 边界未连接降级成功 + `ClockBoundaryUnconnected` Warning** |
| FR-SIM-13 多驱动警告 | 两输出连同一输入，警告出现且连接保留 |
| FR-SIM-14 P1 运算 | 每节点单测；阶段 1b |
| FR-SIM-15 已删除实例键 | 删实例→键入 removed；匹配恢复；**不匹配不恢复**；加载时无匹配立即诊断 |
| FR-VF-09 初值 | V3 第 0 周期 `q=0` |
| FR-VF-10 宽度适配 | V2 存在 Resize；`assign c[8:0]=a[7:0]+b[7:0]` 进位正确；按位宽判 mode |
| FR-VF-11 时钟识别 | V3/V4 root 端口断言 Clock 节点且 `stimulus.clock[path].primary == true`（按声明顺序）；V5 子模块 clk 推断为 Clock 边界；**Reset/Enable 按算法区分；output 传递正确；不可推断报 `ParamInvalid`** |
| FR-PRJ-01 加载期校验 | 注入违反不变量的项目（子图含 Clock、双 primary、DFF 参数非法、root 全部边界保留名）→ 拒绝加载 + 诊断；`version` 不匹配 → 拒绝 + `VersionMismatch` |
| FR-VF-01 导入校验 | 导入含子图 Clock 的 `.v` → 拒绝 + `SourceNodeNotRoot`；导入双 primary `.v` → 拒绝 + `PrimaryClockConflict`；导入 root 边界保留名 → 拒绝 + `ParamInvalid` |
| **FR-CG-06 导出互逆** | 按 9.3.1 fixture 逐一执行：**25 kind 断言图等价（9.2.1）**；**Lut 断言功能等价（9.2.3）**；重点覆盖 Resize 两 mode、Slice、Concat、nand 两节点、DFF 6 份归一化、**Submodule 命名连接 + Clock 边界 PortKind 传递**；**不可推断 PortKind 报 `ParamInvalid`**；**Enable/Async 边界导入未交付报 `ParamInvalid`** |
| NFR-03 B1—B5 | 见 9.6 |
| **FR-TEST-01 `check_doc.py`** | 阶段 0 交付后 CI 执行 A1—A8、A9a、A10；A6 台账由脚本从 git diff 生成；验收列只增不减检测 |

**TB 清单**：V1—V5 各一份 Icarus testbench，生成 golden 波形。

### 9.4 风险表

| 编号 | 风险 | 影响 | 应对 | 计入工期 |
|---|---|---|---|---|
| R-01 | `egui-snarl` 缩放/交互冲突 | 画布体验 | 阶段 0 前 0.5 周 spike | 是 |
| R-02 | `sverilogparse` 对 `always` 支持不足 | FR-VF-02 | 阶段 2 前 0.5 周 spike；备选自写最简子集解析 | 是 |
| R-03 | 四态 X / 位宽回传与 Icarus 不一致 | 结果争议 | 严格 IEEE 1364；4.6.4 文档化；golden 对照 | 否 |
| R-04 | 降级后实例路径错位 | 回显错位 | FR-SIM-12 单测 + golden | 否 |
| R-05 | 大规模图渲染卡顿 | 交互 | 阶段 0 视口裁剪；阶段 1 文本缓存 | 否 |
| R-06 | 导出互逆失败 | FR-CG-06 | 4.6.10 映射表；逐 NodeKind 互逆测试；Resize 两 mode 统一；root 源节点导出名固定；命名连接；不可推断报错；Enable/Async 导入未交付报错 | 否 |
| R-07 | PortKind 回读推断漂移 | FR-CG-06 | 4.6.11 推断算法 + 导出器义务；fixture 覆盖 Clock 边界；root 边界恒 Data | 否 |

### 9.5 自检清单（每次修订必过；阶段 0 交付后由 `tools/check_doc.py` 强制执行）

> **执行模式**：人工 / 机械（阶段 0 后 CI）/ 待源码（阶段 0 后 CI）/ **待脚本（FR-TEST-01 交付前）**。
> **硬规则**：标 `[x]` 的机械项**必须附脚本输出摘要**；`check_doc.py` 交付前，机械项一律 `[待脚本]`，人工不得先打勾。

- [x] MVP 描述只引用 P0 需求。**【人工】**
- [待脚本] §4 全部 ID 被 §8 矩阵覆盖，无重复、无跨阶段。**【A1】**
- [待脚本] 4.6.4 声明的语法构造都有 NodeKind 或降级目标。**【A2】**
- [待脚本] 每个 NodeKind 的 PortKind 产出在 7.5.1 有定义。**【A3】**
- [待脚本] 4.6.10 映射覆盖 §7.2 全部 NodeKind（31 种）。**【A4a】**
- [待脚本] FR-CG-06 测试范围 26 kind = 31 − 3 − 2。**【A4b】**
- [x] 9.1 每个样例的语法都在 4.6.4 子集内。**【人工】**
- [x] 每条 P0 验收标准可判定（阈值、样例或断言方法）。**【人工】**
- [x] OQ 表全部关闭或标注非阻塞。**【人工】**
- [x] 退役 ID 标注「已退役」，不在 §8 矩阵出现。**【人工】**
- [待脚本] ID 不得静默改义：§4 任一行需求/验收列去除 Markdown 后与基线不同 ⇒ 该 ID 必须在 **A6 台账**出现。**【A6；`check_doc.py` 交付前不判】**
- [待脚本] 附录编号与正文引用一致（B1—B5、OQ、R、DiagCode）；每条已关闭 OQ 至少被正文引用一次。**【A7】**
- [待脚本] 工期算术与阶段表一致。**【A1 附】**
- [x] 验收列只增不减：缩减验收要素必须在 §0.5 表记录。**【人工】**（本轮恢复全部 11 项）
- [待脚本] §7.8 枚举定义完整（含 `Direction`）；`PrimitiveParams` 不含激励参数；`StimulusConfig` 覆盖 Clock/Reset/Enable/Input；代码块无 Markdown 标记泄漏。**【A8】**
- [x] FR-CG-06 测试范围与阶段交付一致（26 kind = 25 图等价 + 1 Lut 功能等价；fixture 份数 34，Input/Output 共享）。**【人工】**
- [x] `StimulusConfig` 键为 `InstancePath`，非 `NodeId`。**【人工】**
- [x] Reset 默认非激活电平公式 `active_low ? 1 : 0` 与 4.6.6 有效电平公式 `active_low ? 0 : 1` 一致且互斥。**【人工】**
- [x] `Signal` 无 `driver` 字段；`EventKind` 无 `Diagnostic` 变体。**【人工】**
- [x] 主时钟唯一性由 FR-CG-15 校验；已删除实例键按 `(InstancePath, GraphId)` 匹配。**【人工】**
- [x] A5a：§7.2 `name_index` 标注 `#[serde(skip)]`。**【A5a，机械】** 摘要：`§7.2 name_index 前一行 = #[serde(skip)]，1 处匹配`。
- [ ] A5b：`verilite-core` 源码无 GUI 类型引用。**【待源码，阶段 0 后 CI；crate 不存在时 SKIP】**
- [待脚本] A9a：无重复定义。**【机械，阶段 0 后 CI】**
- [x] A9b：跨节字段级一致。**【人工】**
- [待脚本] A10：各处「20 种」与 §7.9 清单长度一致；清单 = 31 − 9 − 2。**【机械】**
- [待脚本] **A6 台账**：由脚本从 git diff 生成；人工只填「变更原因」。**【机械】**
- [x] **OQ-41 对偶规则**：root 边界恒 Data；非 Data 边界只在子图；保留名禁令覆盖 root 全部边界；入 FR-CG-12/15 与加载/导入不变量。**【人工】**
- [x] **导出顺序统一 NodeId 升序**；顺序表含「非 Data 边界」槽位。**【人工】**
- [x] **Enable/Async 边界导入未交付时导出报 `ParamInvalid`**。**【人工】**
- [x] **§9.5 硬规则**：机械项 `[x]` 必须附脚本输出；`check_doc.py` 交付前机械项一律 `[待脚本]`。**【人工】**（A5a 已附摘要）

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
| OQ-20 | FR-CG-06 逐 NodeKind 测试范围 26 kind | 已关闭 |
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
| OQ-37 | 主时钟唯一性校验 | 已关闭（由 OQ-41 退化） |
| OQ-38 | 孤图激励约定 | 已关闭（由 OQ-41 消灭；OQ-44 另立 `removed_instance_keys`） |
| OQ-39 | 改名迁移 StimulusConfig 键 | 已关闭 |
| OQ-40 | DiagCode 新增 4 码 | 已关闭 |
| OQ-41 | Clock/Reset/Enable 节点只允许存在于 root 图；子图通过边界 Input/Output + Boundary 表达 | 已关闭 |
| OQ-42 | DFF `reset_value` 归一化；位宽校验；`reset: None` 配 `reset_value: Some(_)` 禁止 | 已关闭 |
| OQ-43 | FR-VF-11 仅 root 端口按名识别；子模块端口按用法推断 | 已关闭 |
| OQ-44 | `orphaned` 重命名为 `removed_instance_keys`；按 `(InstancePath, GraphId)` 匹配；FR-CG-13 级联清理；FR-GUI-24 管理 | 已关闭 |
| OQ-45 | 任何层级 Input/Output 一律携带 `Boundary{port_kind}`，默认 Data | 已关闭 |
| OQ-46 | `check-doc` 拆多条断言；`tools/check_doc.py` 定位（由 OQ-47 修正为阶段 0 交付） | 已关闭 |
| OQ-47 | `tools/check_doc.py` 定位为阶段 0 首周交付物 FR-TEST-01 | 已关闭 |
| OQ-48 | 新增 A10 断言：计数求和一致性 | 已关闭 |
| OQ-49 | 「类型层」改「编辑 API 运行时校验」；新增 `SourceNodeNotRoot` 与 `DffParamsInvalid` | 已关闭 |
| OQ-50 | 删除「7 天」时间规则；加载时立即诊断；`RemovedInstanceKey` 字段统一 | 已关闭 |
| OQ-51 | 边界激励语义明确；未实例化子图不单独试跑 | 已关闭 |
| OQ-52 | 单模块 `.v` 导入时该模块即 root 图；root 尚无 primary 时置位 | 已关闭 |
| OQ-53 | 逐 FR ID 语义变更表（A6 台账）纳入 A6 例外判定 | 已关闭 |
| OQ-54 | root 源节点导出端口名固定；FR-VF-11 识别集扩展；7.7 补模块端口名 vs 节点端口名两套规则 | 已关闭 |
| OQ-55 | FR-GUI-04 诊断按类型分派；新增 `ParamInvalid` | 已关闭 |
| OQ-56 | A6 口径改为「行文本变更即入表」 | 已关闭 |
| OQ-57 | A5 拆 A5a/A5b；A9 拆 A9a/A9b | 已关闭 |
| OQ-58 | 加载期与导入期执行同一套不变量校验；`VersionMismatch` P0 行为 | 已关闭 |
| OQ-59 | Clock 边界未连接 = 实例级降效 + `ClockBoundaryUnconnected` Warning | 已关闭 |
| OQ-60 | §7.9 P0 核心 20 种唯一清单；A10 改为与清单对比 | 已关闭 |
| OQ-61 | FR-VF-11 primary 归属按模块端口声明顺序 | 已关闭 |
| OQ-62 | §4.5 标题改「项目、持久化与工具链」 | 已关闭 |
| OQ-63 | A6 规则与引用一律用锚点「A6 台账」，不写节号 | 已关闭 |
| OQ-64 | §0.7 台账由脚本生成；人工只填「变更原因」 | 已关闭 |
| OQ-65 | Submodule（Clock 边界）fixture 子图补 Dff + Data 边界 + Output 边界 | 已关闭 |
| OQ-66 | Dff fixture = 4 形式 + 2 归一化用例 = 6 份 | 已关闭 |
| OQ-67 | 边界 Input/Output 模块端口名 = `Node.name`；标识符合法性校验 | 已关闭 |
| OQ-68 | `clk_<n>` 编号规则 + 导出端口声明顺序 | 已关闭 |
| OQ-69 | root Data 边界保留名集 + 三处校验 + `ParamInvalid` | 已关闭 |
| OQ-70 | PortKind 推断算法 + output 传递 + 不可推断导出报错 | 已关闭 |
| OQ-71 | §9.5 机械项打勾须附脚本输出；A6 交付前 `[待脚本]` | 已关闭 |
| OQ-72 | Submodule 一律命名连接 | 已关闭 |
| **OQ-73** | **恢复 v0.5.8 删除的 5 个验收要素 + 6 项下沉到 §4** | 已关闭 |
| **OQ-74** | **OQ-41 对偶：root 边界恒 Data；保留名禁令扩到 root 全部边界** | 已关闭 |
| **OQ-75** | **导出顺序统一为 NodeId 升序；顺序表补「非 Data 边界」槽位** | 已关闭 |
| **OQ-76** | **Enable/Async 边界导入未交付时导出报 `ParamInvalid`** | 已关闭 |
| **OQ-77** | **§0.7 注脚改「应」；贴 diff 原文；补 15 行；删 3 行「不变」** | 已关闭 |
| **OQ-78** | **A5a 附输出摘要** | 已关闭 |
| **OQ-79** | **§0.5 补 FR-CG-11 删除 `next_id` 的记录** | 已关闭 |
| **OQ-80** | **恢复 §4.6.10/4.6.11/7.7 与改动 FR 行的 OQ 交叉引用；A7 加反向断言** | 已关闭 |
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
| SC-04 导出 Verilog | FR-CG-06, FR-PRJ-03, 9.2.1, 9.2.3, 4.6.8, 4.6.10, 4.6.11 |
| SC-05 深入子模块 | FR-CG-05/09/12, FR-GUI-12/18, FR-VF-03, FR-SIM-12 |
| SC-06 局部细节 | FR-GUI-05/06/07/13/15 |
| SC-07 输入激励 | FR-GUI-10/22, FR-SIM-03/10, FR-SIM-09, 4.6.1, 4.6.9 |
| SC-08 纯组合调试 | 4.6.5, FR-SIM-05, FR-GUI-09 |
| SC-09 新建/删除子图 | FR-GUI-20/23, FR-CG-01/05/12/13/14, FR-PRJ-01, 7.6 |
| SC-10 多实例独立激励 | OQ-29, FR-GUI-22, FR-PRJ-01, FR-SIM-12, 4.6.9, 7.6 |
| SC-11 已删除实例键管理 | FR-SIM-15, FR-GUI-24, FR-PRJ-01, OQ-44/OQ-50, 7.6 |

---

**一句话总结**：Verilite v0.5.9 恢复 v0.5.8 删除的 5 个验收要素与 6 项下沉到 §4；§0.7 台账注脚改「应」、贴 diff 原文、补 15 行、删 3 行「不变」；立 OQ-41 对偶（root 边界恒 Data，保留名禁令覆盖 root 全部边界，入 FR-CG-12/15 与加载/导入不变量）；导出顺序统一 NodeId 升序并补「非 Data 边界」槽位；Enable/Async 边界导入未交付时导出报 `ParamInvalid`；A5a 附输出摘要；恢复 §4.6.10/4.6.11/7.7 与改动 FR 行的 OQ 交叉引用；A7 加反向断言；§0.5 补 FR-CG-11 `next_id` 记录；9.3.1 注明 Input/Output 共享 fixture。**OQ 全部拍板；文档机械校验待 FR-TEST-01 交付后出具；源码侧校验（A5b）待阶段 0 后执行；14.5—19.5 周可交付阶段 0—3。**