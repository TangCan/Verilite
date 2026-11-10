# CHANGELOG

Verilite 需求文档的修订历史。本文件承载从 `docs/001_requirement.md` 剥离的修订说明、逐 FR 变更台账与决策落地记录，作为 `tools/check_doc.py` 中 **A6（ID 不得静默改义）**、**A6 前置（基线与版本映射可解析）**、**A4c（份数一致性）**、**A9a（无重复定义）**、**A7 反向（本轮新 OQ 双落地）** 与 **验收列只增不减** 六条断言的唯一依据；判定口径见附录 A，取值规则见附录 A「解析口径」。

格式参考 [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)。版本号与需求文档版本号一一对应。

**当前基线**：v0.5.12

**约定**：

- 每个版本条目必须包含：`Decisions`（OQ 编号 + 一句话主题；**断言判定口径以本文件附录 A 为准，`Decisions` 段不重复定义**）、`Changed FR IDs`（本轮 §4 文本变更的 FR ID；**措辞变更也列入**）、`Removed Acceptance Elements`（若缩减验收要素，逐条列原文与去向；无则写 `None`）。
- `Changed FR IDs` 由 `tools/check_doc.py` 从 `git diff <prev_commit> -- docs/001_requirement.md` 自动生成后人工复核；脚本交付前由人工按同一口径维护，**必须先跑 diff 再填表，不得按修订意图填写**。
- **`Changed FR IDs` 段只含纯 ID 列表项**（`- FR-XXX-NN（说明）`）与不含任何 FR ID 的引注；否定性批注（幻影行、更正说明）一律移入 `Fixed`，不得留在集合内——A6 做集合比较，段内出现的任何 ID 都会计入（OQ-95）。
- `OQ` 表在 `docs/001_requirement.md` §10 保留为**当前有效决策记录**；本文件不重复 OQ 定义。
- 破坏性变更（`BREAKING`）指改变了已冻结语义、需要迁移已有项目文件或导出产物不兼容的变更。
- **本文件与 `docs/001_requirement.md` 必须同 commit 提交**；A6 前置校验 `CHANGELOG.md` 存在且 commit 映射可解析（OQ-88）。
- **附录 B 只列已提交的历史版本**；A6 的 `prev_commit` 由 `git log` 回溯解析（第一个「文档版本头 token ≠ 当前版本」的 commit），当前版本取工作树或 `HEAD`，**不依赖表格补填**，因此不存在「待提交」例外（OQ-93）。

---

## [Unreleased]

（无）

---

## [v0.5.12] - 2026-11-10

### Decisions

- **OQ-91**：A7 反向改口径——本轮新增的已关闭 OQ 须在需求文档 §10 有定义行，且在本文件对应版本条目 `Decisions` 段出现；取代 OQ-86 的「至少被 §1—§9 引用一次」。OQ-80 的「恢复 OQ 交叉引用」要求由 OQ-81 剥离政策取代。
- **OQ-92**：A6 前置的版本头比较改为提取 `**版本**：` 后的 `v[0-9]+(\.[0-9]+)*` token；承认版本别名 `v0.5 ≡ v0.5.0`。
- **OQ-93**：附录 B 只列已提交的历史版本；`prev_commit` 由 `git log` 回溯解析（第一个文档版本头 token ≠ 当前版本的 commit），当前版本取工作树或 `HEAD`；删除「待提交」永久例外。
- **OQ-94**：A5a 的 grep 命令须锚定目标代码行（`^    pub name_index`），避免命中自检清单自身的引用文本；须附未经转述的输出原文。
- **OQ-95**：台账与表格机器可读口径——`Changed FR IDs` 段只含纯 ID 列表项，否定性批注移入 `Fixed`；Markdown 表格分列按未转义竖线切分，转义竖线不作分隔符。

### Changed FR IDs

- None。（本轮 §4 逐字节零改动；变更全部落在版本头、§9.5、§10、文末总结与本文件。）

### Removed Acceptance Elements

- None。

### Added

- 需求文档 §10 新增 OQ-91—OQ-95 定义行；§9.5 新增 A6 前置自检项。
- 附录 B 补入 v0.5.11 的实际 hash `5bee67b`。
- 附录 A 新增「解析口径」小节（版本头 token、表格分列、文本归一化、§8 范围展开、NodeKind 计数）。

### Changed

- A7 反向口径（OQ-91）；需求文档 §9.5 对应行同步，OQ-80/OQ-86 标注被取代。
- A6 前置口径（OQ-92/OQ-93）；附录 A、附录 B 与本文件顶部约定同步。
- A5a 命令与输出形式（OQ-94）；需求文档 §9.5「例外」句收紧为「未经转述的输出原文」。
- 附录 B 删除「待提交」行与例外注，改为历史版本索引。
- 需求文档版本头 `check_doc` → `check_doc.py`。
- 顶部约定中「判定口径以需求文档 §9.5 为准」改为「以本文件附录 A 为准」，与附录 A「单一实现依据」声明一致。

### Fixed

- v0.5.11 条目 `Changed FR IDs` 漏 2 行（FR-CG-02、FR-CG-15）、多 1 幻影行（FR-CG-06，仅去粗体，归一化后逐字符全等）；本轮据 `git diff 0e61710..5bee67b` 补全为 16 行，并把 14 行描述由「注记整合进正文」据实改为「删除 OQ 交叉引用注记（语义不变）」。
- v0.5.10 条目 2 幻影行（FR-CG-15、FR-VF-11）此前只加「已删除」批注、行本身仍在，污染 A6 集合比较；本轮真删该 2 行，更正说明保留于本段（OQ-95）。
- v0.5.11 `Fixed` 首条声称 v0.5.10 幻影行已修、`Changed` 段声称 A5a 已附输出原文，两处均失实；本轮据实改写。
- A6 前置对 `v0.5.0 → 83dc971` FAIL：该 commit 文档版本头为 `v0.5`，原备注只豁免 commit message 未豁免版本头；本轮按 OQ-92 别名归一化。另 15 个历史版本头中 11 个带括号后缀，原「一致」未定义比较粒度，本轮明确为 token 比较。
- 附录 B「待提交」是结构性永久例外：每版 hash 须待下一版补填，导致 A6 对当前版本永远取不到基线；本轮按 OQ-93 改为 git 回溯解析，例外消除。
- A5a 声称「1 处匹配」，原样执行所引命令实得 2 处（第 485 行与自检清单自身引用行）；本轮改锚定命令，实测 1 处，并附输出原文。
- 需求文档文末总结声称「`check_doc` 统一为 `check_doc.py`」，但版本头第 4 行仍为 `check_doc`；本轮改正。
- 需求文档 §10 OQ-90 行的单元格内含未转义竖线（A9a 正则原文），GFM 会把该行拆成 4 列而表头为 3 列，渲染与脚本解析同时错位；本轮转义该竖线，并把「表行分列数与表头一致」并入 A8、书写规则并入附录 A「解析口径」（OQ-95）。全文其余表行经检查列数一致。

### Notes

- 本轮为台账与断言口径定点补丁，**§1—§9 功能需求语义零改动**，故 `Changed FR IDs` 与 `Removed Acceptance Elements` 均为 `None`。
- 起因：v0.5.11 的「OQ 注记整合进正文」清理实为纯删除，使 §1—§9 的 OQ 引用由 65 处降至 8 处，直接导致 A7 反向对 OQ-88/89/90 全部 FAIL，并产生 2 处未入表的 §4 变更。OQ-91 选择改断言口径而非恢复 49 个括号注记，以与 OQ-81 的剥离政策一致。
- 复核结果（本轮工作树 vs `5bee67b`）：A1、A1 附、A2、A3、A4a、A4b、A4c、A5a、A6（含 v0.5.11/5.10/5.9 三条追溯）、A6 前置、A7 正向、A7 反向、A8、A9a、A10、验收列只增不减 **全 PASS**；A5b 因 `verilite-core` 不存在 SKIP。全文 28 个表块分列数与表头一致。§4 逐字节零改动。
- OQ-91 的新口径对 v0.5.9 / v0.5.10 / v0.5.11 三个历史版本回溯校验亦全部满足（本版新增 OQ 均已在 §10 定义并出现在对应 `Decisions` 段），故无需为历史版本补写任何引用。

---

## [v0.5.11] - 2026-11-10

### Decisions

- **OQ-88**：`docs/CHANGELOG.md` 与需求文档同 commit 提交；A6 前置校验 CHANGELOG 存在且 commit 映射可解析。
- **OQ-89**：A4c 拆三式——distinct 总数 34 / 图等价小计 31 / 磁盘 35；§9.3.1 标题标注「小计」。
- **OQ-90**：A9a 判定正则归档至本文件附录「CI 断言定义」（全文 `pub (struct|enum) (\w+)` 计数，0 重复）。

### Changed FR IDs

> 本条为 v0.5.12 据实修正：原表漏 2 行、多 1 幻影行；本表为 `git diff 0e61710..5bee67b -- docs/001_requirement.md` §4 的完整变更集（16 行）。更正详情见 v0.5.12 `Fixed`。

- FR-CG-02（删除 OQ-73 交叉引用注记；语义不变）
- FR-CG-11（删除 OQ-79/OQ-74 交叉引用注记 + 一处空格；语义不变）
- FR-CG-12（删除 OQ-82/OQ-74 交叉引用注记；语义不变）
- FR-CG-13（删除 OQ-73 交叉引用注记；语义不变）
- FR-CG-15（删除 OQ-74 交叉引用注记 + 去粗体；语义不变）
- FR-CG-16（删除 OQ-73 交叉引用注记；语义不变）
- FR-GUI-04（删除 OQ-74 交叉引用注记；语义不变）
- FR-GUI-22（删除 OQ-73 交叉引用注记；语义不变）
- FR-GUI-24（删除 OQ-73 交叉引用注记；语义不变）
- FR-PRJ-01（删除 OQ-73/OQ-74 交叉引用注记；语义不变）
- FR-SIM-07（删除 OQ-73 交叉引用注记；语义不变）
- FR-SIM-12（删除 OQ-73 交叉引用注记；语义不变）
- FR-SIM-15（删除 OQ-73 交叉引用注记；语义不变）
- FR-TEST-01（**A6 口径由「A6 台账生成」改为「A6 CHANGELOG 版本条目校验」**；补 A4c）
- FR-VF-01（删除 OQ-52/OQ-58 交叉引用注记；语义不变）
- FR-VF-11（删除 OQ-43/OQ-54/OQ-61/OQ-70 交叉引用注记；语义不变）

### Removed Acceptance Elements

- None。

### Added

- 本文件（`docs/CHANGELOG.md`），承载原 §0 修订说明。
- 附录「CI 断言定义（归档自 v0.5.9 §0.6）」，恢复 A9a 判定正则。
- 附录「版本与 git commit 映射」显式列出 v0.1—v0.5.10 全部 hash（v0.5.11 当时标「待提交」，由 v0.5.12 补入 `5bee67b` 并按 OQ-93 取消该例外）。
- A6 前置校验（CHANGELOG 存在 + commit 映射可解析）。

### Changed

- 需求文档删除内嵌 §0（修订说明、逐 FR 台账、决策落地）。
- A4c 拆三式（OQ-89）。
- A7 反向收窄（OQ-86 已在 v0.5.10 定义）：本轮新增的已关闭 OQ 至少被 §1—§9 引用一次；历史 OQ 与仅追加交叉引用注记的修改不在此列。（该口径由 v0.5.12 OQ-91 取代。）
- A9a 判定正则归档至附录；需求文档 §9.5 仅引用附录。
- A5a 摘要附 grep 命令原文，但输出仍为结论式转述（由 v0.5.12 OQ-94 改为未经转述的输出原文）。
- FR-TEST-01 不再承诺「A6 台账生成」，改为「A6 CHANGELOG 版本条目校验」。

### Fixed

- v0.5.10 条目 `Changed FR IDs` 漏 9 行（本轮已补全）；另 2 幻影行本轮仅加「已删除」批注、行本身未删，由 v0.5.12 真删（见该版 `Fixed`）。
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

> 本条为 v0.5.11 补全、v0.5.12 删除 2 幻影行后的定稿：本表 14 行即 `git diff fcdc094..0e61710 -- docs/001_requirement.md` §4 的完整变更集。幻影行的核实与删除记录见 v0.5.12 `Fixed`。

- FR-CG-02（+OQ-73 交叉引用）
- FR-CG-06（+OQ-83 注记）
- FR-CG-11（+OQ-79、+OQ-74 交叉引用）
- FR-CG-12（OQ-82 载体统一）
- FR-CG-13（+OQ-73 交叉引用）
- FR-CG-16（+OQ-73 交叉引用）
- FR-GUI-04（OQ-82 措辞同步）
- FR-GUI-22（+OQ-73 交叉引用）
- FR-GUI-24（+OQ-73 交叉引用）
- FR-PRJ-01（OQ-82 措辞同步）
- FR-SIM-07（+OQ-73 交叉引用）
- FR-SIM-12（OQ-83 措辞同步）
- FR-SIM-15（+OQ-73 交叉引用）
- FR-TEST-01（+A4c 交付项）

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
| A5a | 文档侧：§7.2 `name_index` 标注 `#[serde(skip)]` | 机械；**允许 grep 例外**（命令须锚定目标代码行、须附未经转述的输出原文，OQ-94） |
| A5b | 源码侧：`verilite-core` 无 GUI 类型引用 | crate 不存在时 SKIP |
| **A6** | **取 `git diff <prev_commit> -- docs/001_requirement.md`，按「解析口径」提取 §4 变更行（需求列或验收列在 Markdown 与空白归一化后不同）⇒ 该 ID 必须在 CHANGELOG 对应版本条目 `Changed FR IDs` 出现**；措辞变更也入表 | 机械（OQ-95） |
| **A6 前置** | **`docs/CHANGELOG.md` 存在；附录 B 每个历史 hash 可 `git cat-file -e` 解析；该 commit 下文档版本头的版本号 token 与表中版本号相等（或命中版本别名表）** | 机械（OQ-88 + OQ-92 细化） |
| A7 正向 | 附录编号与正文引用一致（B1—B5、OQ、R、DiagCode） | 机械 |
| **A7 反向** | **本轮新增的已关闭 OQ 必须在需求文档 §10 有定义行，且在 `docs/CHANGELOG.md` 对应版本条目 `Decisions` 段出现**（OQ-91 取代 OQ-86） | 机械 |
| A8 | §7.8 枚举定义完整；`PrimitiveParams` 不含激励参数；`StimulusConfig` 覆盖 Clock/Reset/Enable/Input；代码块无 Markdown 标记泄漏；全文表行分列数与所属表头一致（OQ-95） | 机械 |
| **A9a** | **全文 `pub (struct\|enum) (\w+)` 计数，0 重复**（OQ-90） | 机械 |
| A9b | 跨节字段级一致 | 人工 |
| A10 | 各处「20 种」与 §7.9 清单长度一致；清单 = NodeKind 31 − P1 运算 9 − Bram/Dsp 2 | 机械 |
| **验收列只增不减** | 逐行比较 §4 验收列，缺失要素须在本文件对应版本条目 `Removed Acceptance Elements` 出现 | 机械 |

**解析口径**（A6/A4c/A7/A9a/A10/验收列只增不减 共用的取值规则，OQ-95）：

| 项 | 规则 |
|---|---|
| 表格分列 | 按**未转义**竖线切分；反斜杠转义的竖线（如 `` `1 \| X = 1` ``）**不作**分隔符。§4 表为 5 列（ID / 需求 / 优先级 / 工期 / 验收）。**书写规则**：单元格内出现的任何竖线（含代码段内）一律转义，否则该行拆列数与表头不符 |
| 表列数一致 | 每个表块内所有行的分列数必须等于表头分列数；不等即该行含未转义竖线，须改正而非放宽解析 |
| 文本归一化 | A6 比较「需求列 + 验收列」时，先删除 `*`、反引号并折叠全部空白，再判等。**仅去粗体或仅调空白 ⇒ 不算变更，不入表** |
| FR ID 提取 | `^\|\s*\**\s*(FR-[A-Z]+-[0-9]{2})` 匹配 §4 表行；§9 追溯矩阵的同 ID 行不参与 A6 |
| `Changed FR IDs` 提取 | 取版本条目该小节正文内出现的全部 `FR-[A-Z]+-[0-9]{2}`，含引注行；**故否定性批注不得写在本小节内**（OQ-95） |
| §8 覆盖判定 | 需展开范围写法 `FR-XXX-01~05、07、09~16` 后再取集合，不得只做字面匹配 |
| NodeKind 计数 | 按逗号切分并剥行尾注释；带载荷的变体（`Submodule(SubmoduleRef)`）计入 ⇒ 共 31 |
| 版本头 token | `**版本**：` 后首个 `v[0-9]+(\.[0-9]+)*`，其后的括号说明不参与比较 |
| 版本别名 | `v0.5 ≡ v0.5.0`（commit `83dc971` 文档版本头写作 `v0.5`） |

**硬规则**：需求文档 §9.5 中标 `[x]` 的机械项必须附脚本输出摘要；`check_doc.py` 交付前，机械项一律 `[待脚本]`，人工不得先打勾。**例外**：A5a 允许人工执行，但必须附命令原文与**未经转述的**输出原文（OQ-87，由 OQ-94 收紧）。命令须锚定目标代码行——自检清单自身引用了被测文本，未锚定的 grep 会命中清单行，使声称的匹配数与实跑不符。

---

## 附录 B：版本与 git commit 映射（历史溯源索引 + A6 前置校验对象）

A6 取 §4 变更集与本节对应版本条目的 `Changed FR IDs` 做集合比较；差集非空即 FAIL。**基线解析（OQ-93）**：`prev_commit` 由 `git log` 从 `HEAD` 向历史回溯，取第一个「该 commit 下文档版本头 token ≠ 当前版本号」的 commit；当前版本取工作树（未提交）或 `HEAD`（已提交且版本头一致）。**本表只提供历史版本的人工溯源索引，不参与 `prev_commit` 解析**，故不存在「待提交」例外。

**A6 前置校验**：本表每行 hash 必须能 `git cat-file -e` 解析，且该 commit 下 `docs/001_requirement.md` 版本头的版本号 token 必须等于表中版本号，或命中版本别名 `v0.5 ≡ v0.5.0`。

| 版本 | commit | commit message 备注 |
|---|---|---|
| v0.5.11 | `5bee67b` | |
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
| v0.5.0 | `83dc971` | commit message 为 `Add requirement v0.5`；文档版本头亦写作 `v0.5`。按 OQ-92 别名 `v0.5 ≡ v0.5.0` 归一化后通过 A6 前置 |
| v0.4 | `0a8b131` | |
| v0.3 | `356d2f5` | |
| v0.2 | `09aabd0` | |
| v0.1 | `c7c32b8` | |

> **注**：本表末位为**已提交的最近一个历史版本**。v0.5.12 提交后，其 hash 由下一版补入本表首行；在此之前 A6 仍可对 v0.5.12 执行，因为基线取自 `git log` 回溯而非本表（OQ-93）。

---

**一句话总结**：本 CHANGELOG 承载从需求文档剥离的修订历史、逐 FR 变更台账、决策落地记录与 CI 断言定义归档，作为 A6、A6 前置、A4c、A9a、A7 反向与验收列只增不减六条断言的唯一依据；v0.5.11 起需求文档不再内嵌 §0，本文件与需求文档必须同 commit 提交（OQ-88）；v0.5.12 起 A6 基线由 `git log` 回溯解析而非本表补填（OQ-93），`Changed FR IDs` 段为纯 ID 集合（OQ-95）。