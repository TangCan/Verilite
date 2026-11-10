# CHANGELOG

Verilite 需求文档的修订历史。本文件承载从 `docs/001_requirement.md` 剥离的修订说明、逐 FR 变更台账与决策落地记录，作为 `tools/check_doc.py` 中 **A6（ID 不得静默改义）**、**A4c（份数一致性）**、**A9a（无重复定义）** 与 **验收列只增不减** 四条断言的唯一依据。

格式参考 [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)。版本号与需求文档版本号一一对应。

**当前基线**：v0.5.11

**约定**：

- 每个版本条目必须包含：`Decisions`（OQ 编号 + 一句话主题；**判定口径以需求文档 §9.5 为准，本文件不重复定义**）、`Changed FR IDs`（本轮 §4 文本变更的 FR ID；**措辞变更也列入**）、`Removed Acceptance Elements`（若缩减验收要素，逐条列原文与去向；无则写 `None`）。
- `Changed FR IDs` 由 `tools/check_doc.py` 从 `git diff <prev_commit>..<cur_commit> -- docs/001_requirement.md` 自动生成后人工复核；脚本交付前由人工按同一口径维护。
- `OQ` 表在 `docs/001_requirement.md` §10 保留为**当前有效决策记录**；本文件不重复 OQ 定义。
- 破坏性变更（`BREAKING`）指改变了已冻结语义、需要迁移已有项目文件或导出产物不兼容的变更。
- **本文件与 `docs/001_requirement.md` 必须同 commit 提交**；A6 前置校验 `CHANGELOG.md` 存在且 commit 映射可解析（OQ-88）。

---

## [Unreleased]

（无）

---

## [v0.5.11] - 2026-11-10

### Decisions

- **OQ-88**：`docs/CHANGELOG.md` 与需求文档同 commit 提交；A6 前置校验 CHANGELOG 存在且 commit 映射可解析。
- **OQ-89**：A4c 拆三式——distinct 总数 34 / 图等价小计 31 / 磁盘 35；§9.3.1 标题标注「小计」。
- **OQ-90**：A9a 判定正则归档至本文件附录「CI 断言定义」（全文 `pub (struct|enum) (\w+)` 计数，0 重复）。

### Changed FR IDs

- FR-CG-06（OQ-83 措辞整合进正文；删除括号注记）
- FR-CG-11（措辞；OQ-79/OQ-74 注记整合进正文）
- FR-CG-12（措辞；OQ-82/OQ-74 注记整合进正文）
- FR-CG-13（措辞；OQ-73 注记整合进正文）
- FR-CG-16（措辞；OQ-73 注记整合进正文）
- FR-GUI-04（措辞；OQ-74 注记整合进正文）
- FR-GUI-22（措辞；OQ-73 注记整合进正文）
- FR-GUI-24（措辞；OQ-73 注记整合进正文）
- FR-PRJ-01（措辞；OQ-73/OQ-74 注记整合进正文）
- FR-SIM-07（措辞；OQ-73 注记整合进正文）
- FR-SIM-12（措辞；OQ-73 注记整合进正文）
- FR-SIM-15（措辞；OQ-73 注记整合进正文）
- FR-TEST-01（**A6 口径由「A6 台账生成」改为「A6 CHANGELOG 版本条目校验」**；补 A4c）
- FR-VF-01（措辞；OQ-52/OQ-58 注记整合进正文）
- FR-VF-11（措辞；OQ-43/OQ-54/OQ-61/OQ-70 注记整合进正文）

### Removed Acceptance Elements

- None。

### Added

- 本文件（`docs/CHANGELOG.md`），承载原 §0 修订说明。
- 附录「CI 断言定义（归档自 v0.5.9 §0.6）」，恢复 A9a 判定正则。
- 附录「版本与 git commit 映射」显式列出 v0.1—v0.5.11 全部 hash。
- A6 前置校验（CHANGELOG 存在 + commit 映射可解析）。

### Changed

- 需求文档删除内嵌 §0（修订说明、逐 FR 台账、决策落地）。
- A4c 拆三式（OQ-89）。
- A7 反向收窄（OQ-86 已在 v0.5.10 定义）：本轮新增的已关闭 OQ 至少被 §1—§9 引用一次；历史 OQ 与仅追加交叉引用注记的修改不在此列。
- A9a 判定正则归档至附录；需求文档 §9.5 仅引用附录。
- A5a 摘要附命令与输出原文（符合 v0.5.10 OQ-87）。
- FR-TEST-01 不再承诺「A6 台账生成」，改为「A6 CHANGELOG 版本条目校验」。

### Fixed

- v0.5.10 条目 `Changed FR IDs` 漏 9 行、多 2 幻影行（见下条 v0.5.10 的补充记录）。
- v0.5.9 条目 `Changed FR IDs` 漏 2 行（FR-GUI-04、FR-TEST-01）。
- commit 映射 4 行错位（v0.5.10/5/4/3）。
- v0.5.10 `Removed Acceptance Elements` 误写 `None`，实际有 1 项（FR-CG-06 Async）。
- 需求文档 §0 存在性跨文件矛盾（001 第 12 行保留 §0 但第 1091 行称「不再输出」）——本轮彻底删除 §0。
- 需求文档开头对话体（第 8 行「关于 §0 修订说明的处置…」）迁移至本文件顶部约定。

### Notes

- 本轮补丁来源：对 v0.5.10 提交后机械校验发现的 6 类问题（A6 漏/幻影、commit 映射、验收缩减记录失实、§0.6 归档缺失、跨文件 §0 矛盾、A4c 与标题混用）。修复记录见本条目 `Fixed` 段。

---

## [v0.5.10] - 2026-11-10

### Decisions

- **OQ-81**：剥离需求文档 §0 修订说明到本文件；A6 改口径为「CHANGELOG 该版本条目列出本轮变更 FR ID」；A7 反向收窄；§9.5 硬规则改指 CHANGELOG。
- **OQ-82**：边界载体统一——所有层级 Input/Output 一律携带 `PrimitiveParams::Boundary{port_kind}`；子图默认 Data、可配置；root 强制 Data，编辑 API 拒绝非 Data 并诊断 `ParamInvalid`。
- **OQ-83**：OQ-76 收窄为 **Enable only**；Async-Reset Dff 不在 FR-CG-06 互逆范围，由 Dff 导出细则管辖。
- **OQ-84**：份数命名——distinct fixture 数 = 34；磁盘文件数 = 35；全文「份数」一律指 distinct（后由 OQ-89 拆三式细化）。
- **OQ-85**：新增 A4c：`§8.1 / §8.2 / §9.3.1 标题 / §9.3.1 计数式 / §9.5` 五处 distinct 份数一致（后由 OQ-89 拆为三式）。
- **OQ-86**：A7 反向收窄——本轮新增的已关闭 OQ，至少被 §1—§9（不含 §0）引用一次；历史 OQ 与仅追加交叉引用注记的修改不在此列。
- **OQ-87**：§9.5 硬规则加 **grep 例外**——单点 grep 可判定的机械项（A5a）允许人工执行，但必须附命令原文与输出原文。

### Changed FR IDs

> 本条为 v0.5.11 补全：原 v0.5.10 条目漏 9 行，多 2 幻影行；本表为 `git diff fcdc094..0e61710 -- docs/001_requirement.md` §4 的完整变更集。

- FR-CG-02（+OQ-73 交叉引用）
- FR-CG-06（+OQ-83 注记）
- FR-CG-11（+OQ-79、+OQ-74 交叉引用）
- FR-CG-12（OQ-82 载体统一）
- FR-CG-13（+OQ-73 交叉引用）
- FR-CG-15（OQ-74 措辞同步）—— **v0.5.11 核实为幻影行，已删除；FR-CG-15 本轮文本零变更**
- FR-CG-16（+OQ-73 交叉引用）
- FR-GUI-04（OQ-82 措辞同步）
- FR-GUI-22（+OQ-73 交叉引用）
- FR-GUI-24（+OQ-73 交叉引用）
- FR-PRJ-01（OQ-82 措辞同步）
- FR-SIM-07（+OQ-73 交叉引用）
- FR-SIM-12（OQ-83 措辞同步）
- FR-SIM-15（+OQ-73 交叉引用）
- FR-TEST-01（+A4c 交付项）
- FR-VF-11（OQ-83 措辞同步）—— **v0.5.11 核实为幻影行，已删除；FR-VF-11 本轮文本零变更**

### Removed Acceptance Elements

- **FR-CG-06 验收列**：「Enable/Async 边界导入未交付报错」→「Enable 边界导入未交付报错」。去向：Async-Reset Dff 移出 FR-CG-06 互逆范围，改由 4.6.10 Dff 导出细则管辖（导出可读、回读报错）；OQ-83。属有意收窄，非压缩。

> 本条为 v0.5.11 补全：原 v0.5.10 条目误写 `None`。

### Added

- A4c 断言（§9.5）。
- `tools/check_doc.py` 交付范围补 A4c。
- §9.5 硬规则「grep 例外」。
- §2 术语表新增「distinct fixture」「磁盘 fixture」。

### Changed

- §9.3.1 计数式拆为 kind 数（26）、distinct 份数（34）、磁盘份数（35）三式（后由 OQ-89 进一步明确三式命名）。
- §8.1 阶段 3 交付物、§8.2 阶段 3 验收、§9.5 一致改为 distinct 34。
- 4.6.11 推断算法明写「只适用于子图边界；root 边界恒 Data」。
- OQ-45 状态注「载体不变；值由 OQ-74 收窄；载体确认由 OQ-82 统一」。
- OQ-53/56/63/64/77 状态注「由 OQ-81 改口径：台账移入 CHANGELOG」。
- OQ-76 状态注「由 OQ-83 收窄为 Enable only」。
- OQ-78 状态注「由 OQ-87 扩展：允许 grep 例外」。
- OQ-80 状态注「A7 反向由 OQ-86 收窄」。

### Notes

- 本轮 B1/B2/B3/H1~H4/M1~M3/L1/L2 的具体关闭记录见 v0.5.9 条目 `Fixed` 段。
- **v0.5.10 提交后由机械校验发现：A6 漏 9 行、多 2 幻影行、commit 映射 4 行错、`Removed Acceptance Elements` 误写 None；均由 v0.5.11 修复。**

---

## [v0.5.9] - 2026-11-09

### Decisions

- OQ-73：恢复 v0.5.8 删除的 5 个无承载处验收要素 + 6 项下沉回 §4。
- OQ-74：OQ-41 对偶——root 边界恒 Data；非 Data 边界只在子图；保留名禁令扩到 root 全部边界。
- OQ-75：导出顺序统一 NodeId 升序；顺序表补「非 Data 边界」槽位。
- OQ-76：Enable/Async 边界导入未交付时导出报 `ParamInvalid`（后由 v0.5.10 OQ-83 收窄为 Enable only）。
- OQ-77：§0.7 注脚改「应」；贴 diff 原文；补 15 行漏项；删 3 行「不变」（后由 v0.5.10 OQ-81 取代）。
- OQ-78：A5a 附输出摘要（后由 v0.5.10 OQ-87 扩展为允许 grep 例外）。
- OQ-79：§0.5 补 FR-CG-11 删除 `next_id` 的记录。
- OQ-80：恢复 §4.6.10/4.6.11/7.7 与改动 FR 行的 OQ 交叉引用；A7 加反向断言（后由 v0.5.10 OQ-86 收窄）。

### Changed FR IDs

> 本条为 v0.5.11 补全：原 v0.5.9 条目漏 2 行（FR-GUI-04、FR-TEST-01）。

- FR-CG-02（恢复级联删除范围；+OQ-73）
- FR-CG-06（补 Enable/Async 边界导出报错）
- FR-CG-11（删除 `next_id`，改引 `next_node_id`；保留名扩到 root 全部边界；+OQ-79/+OQ-74）
- FR-CG-12（root 边界恒 Data；非 Data 边界只在子图）
- FR-CG-13（恢复「提示引用位置」；+OQ-73）
- FR-CG-15（root 边界非 Data 拒绝；保留名覆盖 root 全部边界）
- FR-CG-16（恢复「子图 name 改名→导出模块名更新」；+OQ-73）
- FR-SIM-07（恢复「使能需 Enable 源驱动」；+OQ-73）
- FR-SIM-12（恢复「已删除键不填入」「两层嵌套」「StimulusConfig 按实例路径索引」；+OQ-73）
- FR-SIM-15（恢复「不匹配不恢复」；+OQ-73）
- FR-GUI-04（`git diff` 变更；原 v0.5.9 条目漏列）
- FR-GUI-22（恢复面板字段「Clock 周期/primary、Reset active_low/value、Enable value」；+OQ-73）
- FR-GUI-24（恢复「若当前有匹配实例」；+OQ-73）
- FR-PRJ-01（恢复「StimulusConfig 按实例路径索引」；补 root 全部边界保留名）
- FR-TEST-01（`git diff` 变更；原 v0.5.9 条目漏列）
- FR-VF-01（恢复 OQ-52/OQ-58 交叉引用）
- FR-VF-11（恢复 OQ-43/OQ-54/OQ-61/OQ-70 交叉引用）

### Removed Acceptance Elements

- None（本轮为纯恢复，无新增压缩）。

### Added

- §0.5 验收列台账（15 行；v0.5.10 迁移至本文件）。
- §0.6 CI 断言表新增「验收列只增不减检测」。
- 4.6.11「推断算法只适用于子图边界；root 边界恒 Data」。
- 7.7 导出顺序三槽位。

### Fixed

- v0.5.8 未记录的 5 个验收要素消失：FR-CG-13「提示引用位置」、FR-SIM-07「使能需 Enable 源驱动」、FR-GUI-22 面板字段清单、FR-GUI-24「若当前有匹配实例」、FR-PRJ-01/FR-SIM-12「StimulusConfig 按实例路径索引」。
- v0.5.8 的 6 项下沉回 §4：FR-CG-02 级联范围、FR-CG-16 子图 name→导出模块名、FR-SIM-12「已删除键不填入」、FR-SIM-15「不匹配不恢复」、FR-SIM-12「两层嵌套」、FR-GUI-23 引用。
- FR-CG-11 引用的不存在字段 `next_id`（v0.5.7 遗留）。

---

## [v0.5.8] - 2026-11-09

### Decisions

- OQ-63：A6 规则与引用一律用锚点「A6 台账」，不写节号。
- OQ-64：§0.7 台账由脚本生成；人工只填「变更原因」。
- OQ-65：Submodule（Clock 边界）fixture 子图补 Dff + Data 边界 + Output 边界。
- OQ-66：Dff fixture = 4 形式 + 2 归一化用例 = 6 份。
- OQ-67：边界 Input/Output 模块端口名 = `Node.name`；标识符合法性校验。
- OQ-68：`clk_<n>` 编号规则 + 导出端口声明顺序。
- OQ-69：root Data 边界保留名集 + 三处校验 + `ParamInvalid`（后由 v0.5.9 OQ-74 扩到 root 全部边界）。
- OQ-70：PortKind 推断算法 + output 传递 + 不可推断导出报错。
- OQ-71：§9.5 机械项打勾须附脚本输出；A6 交付前 `[待脚本]`。
- OQ-72：Submodule 一律命名连接。

### Changed FR IDs

- FR-CG-06（补 Submodule 命名连接；不可推断 PortKind 报 `ParamInvalid`）
- FR-CG-11（root Data 边界保留名校验）
- FR-CG-15（措辞）
- FR-GUI-01 / FR-GUI-02（措辞；「唯一清单见 §7.9」）
- FR-GUI-04（root Data 边界保留名冲突 `ParamInvalid`）
- FR-PRJ-01（加载校验含保留名）
- FR-VF-11（Reset/Enable 区分算法；output 传播；不可推断报 `ParamInvalid`）

### Removed Acceptance Elements

- FR-CG-13「提示引用位置」→ 无承载处（v0.5.9 OQ-73 恢复）。
- FR-SIM-07「使能需 Enable 源驱动」→ 无承载处（v0.5.9 OQ-73 恢复）。
- FR-GUI-22 面板字段清单 → 无承载处（v0.5.9 OQ-73 恢复）。
- FR-GUI-24「若当前有匹配实例」→ 无承载处（v0.5.9 OQ-73 恢复）。
- FR-PRJ-01 / FR-SIM-12「StimulusConfig 按实例路径索引」→ 无承载处（v0.5.9 OQ-73 恢复）。
- FR-CG-02 级联范围、FR-CG-16 子图 name→导出模块名、FR-SIM-12「已删除键不填入」、FR-SIM-15「不匹配不恢复」、FR-SIM-12「两层嵌套」、FR-GUI-23 引用 → 下沉至 §9.3.2（v0.5.9 OQ-73 收回 §4）。

> **注**：v0.5.8 声称「本轮无新增压缩」，与实际不符；v0.5.9 已修正并恢复。

### Added

- 4.6.10 导出端口声明顺序（后由 v0.5.9 OQ-75 统一为 NodeId 升序）。
- 4.6.11 PortKind 推断算法。
- 7.7 规则三：边界模块端口名 = `Node.name` + 保留名集。

---

## [v0.5.7] - 2026-11-08

### Decisions

- OQ-54：root 源节点导出端口名固定；FR-VF-11 识别集扩展；7.7 补模块端口名 vs 节点端口名两套规则。
- OQ-55：FR-GUI-04 诊断按类型分派；新增 `ParamInvalid`。
- OQ-56：A6 口径改为「行文本变更即入表」。
- OQ-57：A5 拆 A5a/A5b；A9 拆 A9a/A9b。
- OQ-58：加载期与导入期执行同一套不变量校验；`VersionMismatch` P0 行为。
- OQ-59：Clock 边界未连接 = 实例级降效 + `ClockBoundaryUnconnected` Warning。
- OQ-60：§7.9 P0 核心 20 种唯一清单；A10 改为与清单对比。
- OQ-61：FR-VF-11 primary 归属按模块端口声明顺序。
- OQ-62：§4.5 标题改「项目、持久化与工具链」。

### Changed FR IDs

- FR-CG-06（fixture 补 9 种 P1 运算；Submodule 增第二份 Clock 边界 fixture）
- FR-CG-11（措辞）
- FR-CG-15（措辞）
- FR-GUI-01 / FR-GUI-02（「20 种」引用 §7.9）
- FR-GUI-04（按类型分派诊断）
- FR-GUI-24（删「7 天」时间戳，改「无匹配实例高亮」）
- FR-PRJ-01（加载校验 + `VersionMismatch`）
- FR-SIM-07（措辞）
- FR-VF-01（root 前提 + 导入经同一校验入口）
- FR-VF-02（不支持形式有明确错误；复位值不一致报 `DffParamsInvalid`）
- FR-VF-10（措辞）
- FR-VF-11（按声明顺序取 primary；Reset/Enable 区分算法；output 传播）

### Removed Acceptance Elements

- None。

### Added

- §7.9 P0 核心 20 种唯一清单。
- §9.5 A5a/A5b 拆分；「机械项打勾须附脚本输出」硬规则。

---

## [v0.5.6] - 2026-11-08

### Decisions

- OQ-47：`tools/check_doc.py` 定位为阶段 0 首周交付物 FR-TEST-01。
- OQ-48：新增 A10 断言：计数求和一致性。
- OQ-49：「类型层」改「编辑 API 运行时校验」；新增 `SourceNodeNotRoot` 与 `DffParamsInvalid`。
- OQ-50：删除「7 天」时间规则；加载时立即诊断；`RemovedInstanceKey` 字段统一。
- OQ-51：边界激励语义明确；未实例化子图不单独试跑。
- OQ-52：单模块 `.v` 导入时该模块即 root 图；root 尚无 primary 时置位。
- OQ-53：逐 FR ID 语义变更表纳入 A6 例外判定（后由 v0.5.10 OQ-81 改口径）。

### Changed FR IDs

- FR-CG-06（范围算术 26）
- FR-CG-11（措辞）
- FR-CG-15（编辑 API 运行时校验）
- FR-GUI-01 / FR-GUI-02（去重「20+子图」）
- FR-PRJ-01（`VersionMismatch`）
- FR-SIM-07（措辞）
- FR-SIM-12（降级签名）
- FR-SIM-15（删 7 天规则）
- FR-VF-01（root 前提）
- FR-VF-02（`DffParamsInvalid`）
- FR-VF-11（root 限定识别）

### Removed Acceptance Elements

- None。

### Added

- FR-TEST-01。
- 4.6.11 边界 PortKind 传递。
- 7.9（初版，后由 OQ-60 定 20 种唯一清单）。

---

## [v0.5.5] - 2026-11-08

### Decisions

- OQ-41：Clock/Reset/Enable 节点只允许存在于 root 图；子图通过边界 Input/Output + Boundary 表达。
- OQ-42：DFF `reset_value` 归一化；位宽校验；`reset: None` 配 `reset_value: Some(_)` 禁止。
- OQ-43：FR-VF-11 仅 root 端口按名识别；子模块端口按用法推断。
- OQ-44：`orphaned` 重命名为 `removed_instance_keys`；按 `(InstancePath, GraphId)` 匹配；FR-CG-13 级联清理；FR-GUI-24 管理。
- OQ-45：任何层级 Input/Output 一律携带 `Boundary{port_kind}`，默认 Data（后由 OQ-74/OQ-82 收窄值）。
- OQ-46：`check-doc` 拆多条断言；`tools/check_doc.py` 定位（由 OQ-47 修正为阶段 0 交付）。

### Changed FR IDs

- FR-CG-06 / FR-CG-13 / FR-CG-15 / FR-GUI-22 / FR-GUI-23 / FR-SIM-07 / FR-SIM-09 / FR-SIM-12 / FR-SIM-15 / FR-VF-01 / FR-VF-02 / FR-VF-10（均因 OQ-41/42/43/44 语义变更）

### Removed Acceptance Elements

- FR-CG-13「提示引用位置」→ 无承载处（v0.5.9 恢复）。
- FR-SIM-07「使能需 Enable 源驱动」→ 无承载处（v0.5.9 恢复）。

### Notes

- 本轮首次出现「压缩后又恢复」的循环，是 v0.5.9 OQ-73 的远因。

---

## [v0.5.4] - 2026-11-07

### Decisions

- OQ-30（修正）：源节点与 Lut 移出 FR-CG-06 逐 NodeKind 测试；导出产物不承载激励配置。
- OQ-35：`Dff.init` 改 `LogicVec`；新增 `reset_value`。
- OQ-36：新增 `CircuitGraph.name`（Project 内唯一）。
- OQ-37：主时钟唯一性校验（后由 OQ-41 退化）。
- OQ-38：孤图激励约定（后由 OQ-41 消灭）。
- OQ-39：改名迁移 StimulusConfig 键。
- OQ-40：DiagCode 新增 4 码。

### Changed FR IDs

- FR-CG-06（范围 26 = 25 图等价 + 1 Lut 功能等价）
- FR-CG-14（新增 name）
- FR-CG-16（改名迁移）
- FR-SIM-07（init 改 LogicVec）
- FR-PRJ-01（name 字段）

### Removed Acceptance Elements

- None。

---

## [v0.5.3] - 2026-11-07

### Decisions

- OQ-29：激励粒度按实例独立；`StimulusConfig` 键为 `InstancePath`。
- OQ-31：Resize 两 mode 统一隐式赋值；导入器按位宽判 mode。
- OQ-32：DFF `init ≠ X` 导出为声明初值。
- OQ-33：`FlatNetlist` 增 `stimulus` map。
- OQ-34：删除 `Signal.driver` 与 `EventKind::Diagnostic`。

### Changed FR IDs

- FR-CG-06 / FR-SIM-05 / FR-SIM-12 / FR-SIM-15 / FR-PRJ-01（激励按实例独立）

### Removed Acceptance Elements

- None。

---

## [v0.5.2] - 2026-11-07

### Decisions

- OQ-17：激励参数移入 Project 级 StimulusConfig。
- OQ-18：DFF 导出按参数分形式；异步复位导入 P0 不支持。
- OQ-19：Lut 用功能等价作为互逆判据。
- OQ-20：FR-CG-06 逐 NodeKind 测试范围 26 kind。
- OQ-21：FR-SIM-12 签名 `(&Project, GraphId)`。
- OQ-22：ResizeMode 三态；P0 仅 ZeroExtend/Truncate；不支持 signed。
- OQ-23：子图删除 FR-CG-13。
- OQ-24：表达式派生节点端口名走类型+序号规则。
- OQ-25：删除 GraphStore，Project 即容器。
- OQ-26：Reset 默认值为非激活电平（公式 `active_low ? 1 : 0`）。
- OQ-27：Reset toggle 同步/异步拆分时序。
- OQ-28：SimEvent 新增 delta 序号。

### Changed FR IDs

- FR-CG-01 / FR-CG-06 / FR-CG-13 / FR-SIM-05 / FR-SIM-07 / FR-SIM-10 / FR-SIM-12 / FR-GUI-22 / FR-PRJ-01 / FR-VF-10（广泛）

### Removed Acceptance Elements

- None。

---

## [v0.5.1] - 2026-11-06

### Decisions

- OQ-09：阶段 0 交付最小「新建子图」。
- OQ-10：边界 Input/Output PortKind 可配置。
- OQ-11：ID 机制 HashMap + next_id。
- OQ-12：阶段 1 拆 1a/1b。
- OQ-13：Reset/Enable 源可 toggle。
- OQ-14：复位序列：先 init 后驱动 Reset。
- OQ-15：删子模块实例不删子图。
- OQ-16：波形按每信号变化点存储，N=10000 每信号。

### Changed FR IDs

- FR-CG-01 / FR-CG-05 / FR-CG-11 / FR-CG-12 / FR-CG-13 / FR-CG-15 / FR-SIM-06 / FR-SIM-07 / FR-GUI-20 / FR-GUI-22 / FR-PRJ-01（广泛）

### Removed Acceptance Elements

- None。

---

## [v0.5.0] - 2026-11-06

### Decisions

- OQ-A：方案 A——最简 `always` + 复位 `if/else`。
- OQ-01：JSON + `version`。
- OQ-03：新增运算/适配节点组，不收窄表达式子集。
- OQ-05：`egui-snarl`。
- OQ-06：1 人全职，14.5—19.5 周。
- OQ-07：运算节点分批：P0 11 种，P1 9 种。
- OQ-08：LUT 映射不做。

### Changed FR IDs

- 首次引入 §4 完整功能需求表（FR-CG/SIM/VF/GUI/PRJ 全系列初版）。

### Removed Acceptance Elements

- None（本版为初版）。

### Notes

- git commit `83dc971`，commit message 为 `Add requirement v0.5`（不含 `.0`）；脚本解析版本号时以本表映射为准。

---

## [v0.4] - 2026-11-05

### Decisions

- OQ-03（初版）：运算/适配节点组 20 种。
- 时钟/复位源识别。
- 矩阵全 ID 覆盖。

### Changed FR IDs

- 相对 v0.3 的全面扩展。

---

## [v0.3] - 2026-11-05

### Decisions

- OQ-A / 01 / 05 / 06 拍板。
- 波形进 MVP。
- 位宽规则拆画布严格 / 导入适配。
- 子模块接口映射与封装。

### Changed FR IDs

- 相对 v0.2 的全面修订。

---

## [v0.2] - 2026-11-04

### Decisions

- 修复可行性漏洞：DFF 来源、层次/平坦双表示、`LogicVec`、激励、时钟、撤销、自动布局、诊断面板、运行中编辑。

### Changed FR IDs

- 相对 v0.1 的全面修订。

---

## [v0.1] - 2026-11-04

### Added

- 初版需求基线：定位、非目标、crate 分层、依赖方向、核心不变量、场景→需求追溯。

---

## 附录 A：CI 断言定义（归档自 v0.5.9 §0.6）

本附录为 `tools/check_doc.py`（FR-TEST-01）的**单一实现依据**。需求文档 §9.5 只引用本表，不重复定义。

| 断言 | 检查内容 | 执行模式 |
|---|---|---|
| A1 | §4 全部 ID 被 §8 矩阵覆盖，无重复、无跨阶段 | 机械 |
| A1 附 | 工期算术与 §8.1 阶段表一致 | 机械 |
| A2 | §4.6.4 声明的语法构造都有 NodeKind 或降级目标 | 机械 |
| A3 | §7.2 每个 NodeKind 的 PortKind 产出在 §7.5.1 有定义 | 机械 |
| A4a | §4.6.10 映射覆盖 §7.2 全部 NodeKind（31 种） | 机械 |
| A4b | FR-CG-06 测试范围 26 = 31 − 源节点 3 − Bram/Dsp 2 | 机械 |
| **A4c** | **§8.1 / §8.2 / §9.3.1 标题（小计 31）/ §9.3.1 计数式（distinct 34、磁盘 35）/ §9.5 一致**（OQ-89 三式） | 机械 |
| A5a | 文档侧：§7.2 `name_index` 标注 `#[serde(skip)]` | 机械；**允许 grep 例外**（须附命令+输出原文） |
| A5b | 源码侧：`verilite-core` 无 GUI 类型引用 | crate 不存在时 SKIP |
| **A6** | **`git diff <prev_commit>..<cur_commit> -- docs/001_requirement.md` 提取 §4 变更行（去 Markdown 后文本不同）⇒ 该 ID 必须在 CHANGELOG 对应版本条目 `Changed FR IDs` 出现**；措辞变更也入表 | 机械 |
| **A6 前置** | **`docs/CHANGELOG.md` 存在；版本映射表中每个 hash 可 `git cat-file -e` 解析；该 commit 下文档版本头与表中版本号一致** | 机械（OQ-88） |
| A7 正向 | 附录编号与正文引用一致（B1—B5、OQ、R、DiagCode） | 机械 |
| **A7 反向** | **本轮新增的已关闭 OQ，至少被 §1—§9（不含 §0）引用一次；历史 OQ 与仅追加交叉引用注记的修改不在此列**（OQ-86） | 机械 |
| A8 | §7.8 枚举定义完整；`PrimitiveParams` 不含激励参数；`StimulusConfig` 覆盖 Clock/Reset/Enable/Input；代码块无 Markdown 标记泄漏 | 机械 |
| **A9a** | **全文 `pub (struct\|enum) (\w+)` 计数，0 重复**（OQ-90） | 机械 |
| A9b | 跨节字段级一致 | 人工 |
| A10 | 各处「20 种」与 §7.9 清单长度一致；清单 = NodeKind 31 − P1 运算 9 − Bram/Dsp 2 | 机械 |
| **验收列只增不减** | 逐行比较 §4 验收列，缺失要素须在本文件对应版本条目 `Removed Acceptance Elements` 出现 | 机械 |

**硬规则**：需求文档 §9.5 中标 `[x]` 的机械项必须附脚本输出摘要；`check_doc.py` 交付前，机械项一律 `[待脚本]`，人工不得先打勾。**例外**：A5a 允许人工执行，但必须附命令原文与输出原文（OQ-87）。

---

## 附录 B：版本与 git commit 映射（A6 取基线来源）

`check_doc.py` 的 A6 断言取 `git diff <prev_commit>..<cur_commit> -- docs/001_requirement.md`，与本节对应版本条目的 `Changed FR IDs` 做集合比较；差集非空即 FAIL。**A6 前置校验**：本表每个 hash 必须能 `git cat-file -e` 解析，且该 commit 下 `docs/001_requirement.md` 的版本头必须等于表中版本号。

| 版本 | commit | commit message 备注 |
|---|---|---|
| v0.5.11 | 待提交 | 与本文件同 commit 提交（OQ-88） |
| v0.5.10 | `0e61710` | |
| v0.5.9 | `fcdc094` | |
| v0.5.8 | `6f32afe` | |
| v0.5.7 | `d2c78fe` | |
| v0.5.6 | `ab218f3` | |
| v0.5.5 | `9581298` | |
| v0.5.4 | `be13cef` | |
| v0.5.3 | `8d33b72` | |
| v0.5.2 | `3f3e6bf` | |
| v0.5.1 | `8e30a7a` | |
| v0.5.0 | `83dc971` | **commit message 为 `Add requirement v0.5`（无 `.0`）；以本表为准** |
| v0.4 | `0a8b131` | |
| v0.3 | `356d2f5` | |
| v0.2 | `09aabd0` | |
| v0.1 | `c7c32b8` | |

> **注**：v0.5.11 提交后由下一版 CHANGELOG 补填实际 hash；在此之前 A6 前置校验对 v0.5.11 条目标「待提交」，视为已知例外。

---

**一句话总结**：本 CHANGELOG 承载从需求文档剥离的修订历史、逐 FR 变更台账、决策落地记录与 CI 断言定义归档，作为 A6/A4c/A9a/验收列只增不减四条断言的唯一依据；v0.5.11 起需求文档不再内嵌 §0，本文件与需求文档必须同 commit 提交（OQ-88）。