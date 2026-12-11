# 互逆等价性验证 Round-trip

<cite>
**本文引用的文件**
- [verilite-tests/src/roundtrip.rs](file://verilite-tests/src/roundtrip.rs)
- [verilite-tests/src/fixture.rs](file://verilite-tests/src/fixture.rs)
- [verilite-tests/tests/t3_17_roundtrip.rs](file://verilite-tests/tests/t3_17_roundtrip.rs)
- [verilite-tests/tests/t3_20_roundtrip_suite.rs](file://verilite-tests/tests/t3_20_roundtrip_suite.rs)
- [verilite-emit/src/lib.rs](file://verilite-emit/src/lib.rs)
- [verilite-emit/src/emit.rs](file://verilite-emit/src/emit.rs)
- [verilite-frontend/src/import.rs](file://verilite-frontend/src/import.rs)
- [verilite-core/src/project.rs](file://verilite-core/src/project.rs)
</cite>

## 目录

1. [引言](#引言)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [关键算法与数据结构详解](#关键算法与数据结构详解)
6. [依赖关系分析](#依赖关系分析)
7. [性能与确定性考虑](#性能与确定性考虑)
8. [故障诊断指南](#故障诊断指南)
9. [新增 Fixture 操作清单](#新增-fixture-操作清单)
10. [结论](#结论)

## 引言

本章节围绕 Verilite 的互逆等价性验证实现展开，重点说明 `verilite-tests` 中的 roundtrip 测试框架如何确保「工程导出为 Verilog、再重新导入」的过程保持结构稳定。核心目标是：

- 验证 `export_and_import(project)` 能正确把工程写入临时 `.v`、解析回工程，并清除中间文件；
- 验证 `assert_round_trip(project)` 会拒绝任何携带 `Severity::Error` 的导入结果；
- 验证 `projects_equivalent(left, right)` 和 `graphs_equivalent(...)` 在不依赖 ID 序列、布局位置、实例名称的前提下判断图等价；
- 解释 `reachable_graphs`、`GraphComparison::run`、`compare`、`match_nodes` 与 `wires_match` 的协作流程；
- 说明 `NodeMap`、`Endpoint`、`NEXT_TEMP_ID`、`load_fixture`、`assert_project_json_stable`、`assert_output_copy` 的职责；
- 给出增加新 roundtrip fixture 的操作清单和调试技巧。

这一机制用于满足「保存→加载→保存必须字节一致」「多次导出结果相同」「重解析后不允许出现错误诊断」「工程结构不变」等持久化与双向转换约束。

## 项目结构

Roundtrip 相关代码分布在 `verilite-tests` 与三个相邻 crate 之间：

| 路径 | 职责 |
|---|---|
| `verilite-tests/src/roundtrip.rs` | roundtrip 主入口：导出、导入、断言、图等价判定、节点映射回溯、边匹配、端口形状比较、子模块递归等价检查 |
| `verilite-tests/src/fixture.rs` | 夹具构造器、JSON 落盘、磁盘路径、`structural_fixtures()`、`write_fixture` |
| `verilite-tests/tests/t3_17_roundtrip.rs` | 针对输入输出夹具、JSON 稳定性、ID/名称/布局无关性等基础等价性的单测 |
| `verilite-tests/tests/t3_20_roundtrip_suite.rs` | 覆盖全部 fixture 清单、磁盘文件数量、拒绝分支与缺口对账 |
| `verilite-emit/src/lib.rs` | 暴露 `emit` 与 `EmitError` |
| `verilite-emit/src/emit.rs` | 将 `Project` 转为结构化 Verilog，含 Enable 边界拒绝、边界 PortKind 推断校验 |
| `verilite-frontend/src/import.rs` | 读 `.v`、解析、展开、全量校验，成功产物返回 `LoadedProject`，失败带诊断 |
| `verilite-core/src/project.rs` | `Project`、`to_json`、`from_json`、键排序、版本迁移、`LoadedProject` 语义 |

```mermaid
graph TB
    Test17["t3_17_roundtrip.rs<br/>基础等价性与 JSON 稳定性"]
    Test20["t3_20_roundtrip_suite.rs<br/>清单、磁盘文件、拒绝分支"]
    Roundtrip["roundtrip.rs<br/>导出、导入、图等价、节点映射"]
    Fixture["fixture.rs<br/>fixture_path、write_fixture、structural_fixtures"]
    EmitLib["emit::lib<br/>暴露 emit、EmitError"]
    EmitCore["emit::emit<br/>Project 转 Verilog"]
    Import["import.rs<br>.v 导入 LoadedProject"]
    Project["project.rs<br/>Project、to_json、from_json"]

    Test17 --> Roundtrip
    Test20 --> Roundtrip
    Test20 --> Fixture
    Roundtrip --> EmitLib
    Roundtrip --> Import
    EmitLib --> EmitCore
    Roundtrip --> Fixture
    Fixture --> Project
    Import --> Project
```

**图表来源**
- [verilite-tests/src/roundtrip.rs:1-60](file://verilite-tests/src/roundtrip.rs#L1-L60)
- [verilite-tests/src/fixture.rs:180-220](file://verilite-tests/src/fixture.rs#L180-L220)
- [verilite-emit/src/lib.rs:1-6](file://verilite-emit/src/lib.rs#L1-L6)
- [verilite-frontend/src/import.rs:31-54](file://verilite-frontend/src/import.rs#L31-L54)
- [verilite-core/src/project.rs:16-40](file://verilite-core/src/project.rs#L16-L40)

**本节来源**
- [verilite-tests/src/roundtrip.rs:1-60](file://verilite-tests/src/roundtrip.rs#L1-L60)
- [verilite-tests/src/fixture.rs:180-220](file://verilite-tests/src/fixture.rs#L180-L220)
- [verilite-emit/src/lib.rs:1-6](file://verilite-emit/src/lib.rs#L1-L6)
- [verilite-frontend/src/import.rs:31-54](file://verilite-frontend/src/import.rs#L31-L54)
- [verilite-core/src/project.rs:16-40](file://verilite-core/src/project.rs#L16-L40)

## 核心组件

### `NEXT_TEMP_ID` 与 `Endpoint`、`NodeMap`

`NEXT_TEMP_ID` 是进程内全局原子计数器，类型为 `AtomicU64`。每次 `export_and_import` 生成临时文件名时都会递增，使同一进程内的多个并行或连续 roundtrip 不会复用相同的命名后缀。它与 `process_id()` 共同构成形如 `verilite-roundtrip-{pid}-{id}.v` 的文件名。

`Endpoint` 被定义为 `(NodeId, PortId)`，用作 `wires_match` 中边三元组的端点键；`NodeMap` 则是 `HashMap<NodeId, NodeId>`，记录左侧图的节点到右侧图的候选映射，供回溯搜索使用。

**本节来源**
- [verilite-tests/src/roundtrip.rs:1-20](file://verilite-tests/src/roundtrip.rs#L1-L20)
- [verilite-tests/src/roundtrip.rs:60-75](file://verilite-tests/src/roundtrip.rs#L60-L75)

### `load_fixture(kind, name)`

`load_fixture` 通过 `fixture::fixture_path(kind, name)` 定位 `fixtures/export_roundtrip/<kind>/<name>.json`，读取文本后用 `Project::from_json` 反序列化，并取出 `.project` 字段。若文件不存在或 JSON 解析失败，会以 panic 形式报告完整路径与错误原因。

**本节来源**
- [verilite-tests/src/roundtrip.rs:16-26](file://verilite-tests/src/roundtrip.rs#L16-L26)
- [verilite-tests/src/fixture.rs:183-188](file://verilite-tests/src/fixture.rs#L183-L188)
- [verilite-core/src/project.rs:62-75](file://verilite-core/src/project.rs#L62-L75)

### `assert_output_copy(input_kind, output_kind, name)`

该函数读取两份 fixture JSON，断言其字节完全相同。它要求 Output 侧的 JSON 是 Input 侧的精确副本，从而确保导出与导入在 JSON 粒度上也保持一致。

**本节来源**
- [verilite-tests/src/roundtrip.rs:28-41](file://verilite-tests/src/roundtrip.rs#L28-L41)
- [verilite-tests/tests/t3_17_roundtrip.rs:14-22](file://verilite-tests/tests/t3_17_roundtrip.rs#L14-L22)

### `assert_project_json_stable(project)`

`assert_project_json_stable` 执行“保存 → 加载 → 保存”，要求第一次与第二次输出的字符串完全相等。它是 `Project::to_json` 键排序行为的契约测试：只有键顺序、嵌套对象、数组与原始值均稳定，才能通过该断言。

**本节来源**
- [verilite-tests/src/roundtrip.rs:43-51](file://verilite-tests/src/roundtrip.rs#L43-L51)
- [verilite-core/src/project.rs:52-61](file://verilite-core/src/project.rs#L52-L61)

### `export_and_import(project)`

这是 roundtrip 的物理入口，流程如下：

1. 调用 `emit(project, project.root)` 写出结构化 Verilog；
2. 断言连续两次 `emit` 的结果完全一致，确保导出过程不依赖非确定性状态；
3. 用 `NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed)` 取得唯一后缀；
4. 拼接 `std::env::temp_dir()` 下的临时文件名；
5. 写文件；
6. 调用 `import(&path)`；
7. 删除临时文件；
8. 对 `LoadedProject::diagnostics` 做 `all(|d| d.severity != Severity::Error)` 断言；
9. 返回 `LoadedProject`。

```mermaid
flowchart TD
    Start(["export_and_import"]) --> EmitFirst["首次 emit"]
    EmitFirst --> EmitSecond["重复 emit 并断言相同"]
    EmitSecond --> Id["获取 NEXT_TEMP_ID 增量"]
    Id --> Path["拼接 temp_dir 与 pid、id"]
    Path --> Write["写入临时 .v"]
    Write --> ImportCall["调用 import"]
    ImportCall --> Cleanup["删除临时 .v"]
    Cleanup --> Check["检查 LoadedProject.diagnostics 无 Severity::Error"]
    Check --> Ok(["返回 LoadedProject"])
    Check --> Fail(["panic 报告 round-trip import failed"])
```

**图表来源**
- [verilite-tests/src/roundtrip.rs:53-75](file://verilite-tests/src/roundtrip.rs#L53-L75)
- [verilite-frontend/src/import.rs:31-54](file://verilite-frontend/src/import.rs#L31-L54)

**本节来源**
- [verilite-tests/src/roundtrip.rs:53-75](file://verilite-tests/src/roundtrip.rs#L53-L75)

### `assert_round_trip(project)`

该函数先执行 `export_and_import`，再调用 `assert_projects_equivalent(project, &loaded.project)`。它既是端到端测试入口，也是“再次解析后仍等价”的检查点。

**本节来源**
- [verilite-tests/src/roundtrip.rs:77-83](file://verilite-tests/src/roundtrip.rs#L77-L83)
- [verilite-tests/src/roundtrip.rs:85-91](file://verilite-tests/src/roundtrip.rs#L85-L91)

## 架构总览

Roundtrip 验证由三层组成：

1. **数据层**：`verilite_core::Project` 表示工程；`to_json` 保证键排序，`from_json` 执行版本检查与加载；
2. **往返层**：`emit` 将 `CircuitGraph` 写出 Verilog，`import` 读回并执行 `parse`、`elaborate`、`check_all`，最终返回 `LoadedProject`；
3. **等价层**：`reachable_graphs`、`graphs_equivalent`、`GraphComparison::run`、`compare`、`match_nodes`、`wires_match` 形成图级等价判定链。

```mermaid
sequenceDiagram
    participant Test as "test"
    participant Rt as "roundtrip"
    participant Emit as "emit"
    participant FS as "文件系统"
    participant Import as "frontend::import"
    participant Core as "core::Project"

    Test->>Rt: export_and_import(project)
    Rt->>Emit: emit(project, root)
    Emit-->>Rt: verilog 文本
    Rt->>FS: 写入临时 .v
    Rt->>Import: import(path)
    Import->>FS: 读取 .v
    Import->>Core: from_json 的等价数据结构
    Core-->>Import: LoadedProject
    Import-->>Rt: LoadedProject
    Rt->>FS: 删除临时 .v
    Rt->>Test: Checked LoadedProject
```

**图表来源**
- [verilite-tests/src/roundtrip.rs:53-91](file://verilite-tests/src/roundtrip.rs#L53-L91)
- [verilite-emit/src/emit.rs:20-34](file://verilite-emit/src/emit.rs#L20-L34)
- [verilite-frontend/src/import.rs:31-54](file://verilite-frontend/src/import.rs#L31-L54)
- [verilite-core/src/project.rs:62-75](file://verilite-core/src/project.rs#L62-L75)

## 关键算法与数据结构详解

### `reachable_graphs`

`reachable_graphs` 从 `project.root` 开始遍历所有子模块引用：

- 维护 `pending` 队列；
- 去重后将 `GraphId` 加入结果 `Vec`；
- 对每个图的 `nodes` 扫描，遇到 `NodeKind::Submodule(reference)` 时把 `reference.graph` 入队；
- 最后调用 `sort_unstable`，得到按 `GraphId` 升序的固定遍历顺序。

该排序很重要：`projects_equivalent` 用此顺序作为外层循环顺序，因此比较结果不受 `HashMap` 迭代不确定性影响。同时，左右两边都各自独立排序，只有在两边图数量相同且名称一一存在时才进入图级比较。

**本节来源**
- [verilite-tests/src/roundtrip.rs:112-130](file://verilite-tests/src/roundtrip.rs#L112-L130)
- [verilite-tests/src/roundtrip.rs:93-110](file://verilite-tests/src/roundtrip.rs#L93-L110)

### `GraphComparison::run`

`GraphComparison` 保存左右工程指针、当前图对与一个栈集合，用于防止环形递归：

- 先比较两图名称，名称不同直接返回 `false`；
- 将 `(left, right)` 插入 `stack`；
- 若已存在于栈中，直接返回 `true`，避免重复计算与环上卡死；
- 执行 `compare`，随后从栈中移除自身条目。

这种“进入时加入、退出时移除”的模式，使得互相引用的子模块仍能安全递归，但不会因重复访问而无限深入。

**本节来源**
- [verilite-tests/src/roundtrip.rs:132-175](file://verilite-tests/src/roundtrip.rs#L132-L175)
- [verilite-tests/src/roundtrip.rs:198-209](file://verilite-tests/src/roundtrip.rs#L198-L209)

### `GraphComparison::compare`

`compare` 负责同图等价的第一层筛选：

1. 比较 `nodes`、`ports`、`wires` 三处计数；任一不等则直接返回 `false`；
2. 收集左右两侧节点 ID 向量并按升序排序；
3. 构建候选集 `candidates`：对左侧每个节点 ID，从右侧 ID 中筛选出 `nodes_match` 返回真的图节点；
4. 任一左侧节点没有候选即返回 `false`；
5. 调用 `match_nodes` 完成实际映射。

这里的关键设计是“先过滤、再回溯”。仅保留真正可能的目标，可以显著减少后续递归深度。

**本节来源**
- [verilite-tests/src/roundtrip.rs:177-200](file://verilite-tests/src/roundtrip.rs#L177-L200)

### `GraphComparison::match_nodes`

`match_nodes` 是映射搜索的核心，逻辑要点如下：

- 当 `mapping` 长度等于 `left_ids.len()` 时，说明节点已全部尝试映射，进入 `wires_match` 校验边；
- 找到第一个尚未出现在 `mapping` 中的左侧节点 `next`；
- 按候选数量升序选择下一个待映射节点，这是一种启发式剪枝：候选少的节点优先赋值，可更快失败；
- 依次尝试候选 `right_id`：
  - 若已在 `used` 中则跳过；
  - 写入 `mapping`；
  - 递归 `match_nodes`；
  - 递归返回真则立即返回；
  - 否则撤销映射并从 `used` 移除候选。

该结构构成典型的组合回溯算法，最坏情况下呈指数复杂度，但在电路图中多数节点可通过 `nodes_match` 提前排除，实际搜索空间有限。

```mermaid
flowchart TD
    Enter(["match_nodes"]) --> CheckFull{"mapping 已满？"}
    CheckFull -->|是| WireCheck["wires_match(mapping)"]
    CheckFull -->|否| FindNext["找未映射的最小候选数 left_id"]
    FindNext --> HasCandidate{"存在 next 吗"}
    HasCandidate -->|否| True(["返回 true"])
    HasCandidate -->|是| Loop["枚举 candidates[left_id]"]
    Loop --> Used{"right_id 未被使用"}
    Used -->|否| MoreCandidates["继续候选"]
    Used -->|是| Assign["mapping.insert"]
    Assign --> Recurse["递归 match_nodes"]
    Recurse --> Success{"成功？"}
    Success -->|是| True
    Success -->|否| Undo["撤销 mapping 与 used"]
    Undo --> MoreCandidates
    MoreCandidates --> Loop
    WireCheck --> End(["结束"])
    True --> End
```

**图表来源**
- [verilite-tests/src/roundtrip.rs:202-231](file://verilite-tests/src/roundtrip.rs#L202-L231)

**本节来源**
- [verilite-tests/src/roundtrip.rs:202-231](file://verilite-tests/src/roundtrip.rs#L202-L231)

### `GraphComparison::nodes_match`

`nodes_match` 决定两个节点是否可能相互对应：

1. 比较 `params` 与端口数量；
2. 逐端口比较 `port_shape`，包括端口名称、方向、位宽与 `PortKind`；
3. 若两侧都是 `Submodule`，则递归比较 `child_equivalent(left_ref.graph, right_ref.graph)`；
4. 否则要求 `NodeKind` 精确相等。

注意：节点名不参与相等性比较，这正是 `graph_equivalence_ignores_names_layout_and_all_ids` 测试所依赖的行为。子模块图名参与比较，因此改名后等价性为假。

**本节来源**
- [verilite-tests/src/roundtrip.rs:233-256](file://verilite-tests/src/roundtrip.rs#L233-L256)

### `GraphComparison::wires_match`

`wires_match` 用多集合方式验证边的拓扑一致性：

- 先把右侧所有边按 `(from, to, width)` 三元组计数放入 `available`；
- 对左侧每条边：
  - 使用 `mapped_port` 根据 `mapping` 找到右侧对应端口号；
  - 若找不到映射端口，返回 `false`；
  - 查表对应的三元组，不存在则返回 `false`；
  - 引用计数减一；
  - 若计数归零前又请求，则返回 `false`。

这保证了左图边结构与右图边结构不仅元素个数相同，且按映射后的端点也完全匹配。

**本节来源**
- [verilite-tests/src/roundtrip.rs:258-294](file://verilite-tests/src/roundtrip.rs#L258-L294)

### `port_shape` 与 `mapped_port`

`port_shape` 把端口还原为 `(名称、方向、宽度、PortKind)`，用于节点级别的初步匹配。

`mapped_port` 把左侧端口号映射到右侧端口号：先查找左侧端口，再从 `mapping` 取得对应右侧节点，然后按端口在源节点的索引找到右侧同名端口。

**本节来源**
- [verilite-tests/src/roundtrip.rs:296-306](file://verilite-tests/src/roundtrip.rs#L296-L306)
- [verilite-tests/src/roundtrip.rs:308-314](file://verilite-tests/src/roundtrip.rs#L308-L314)

### `StructuralFixture`、`fixture_path` 与 `write_fixture`

`fixture.rs` 提供：

- `StructuralFixture { kind, name, project }`，用于统一登记 fixture 源；
- `fixture_path(kind, name)`，基于 `CARGO_MANIFEST_DIR/fixtures/export_roundtrip/<kind>/<name>.json` 构造路径；
- `write_fixture(kind, name, project)`，创建目录并把 `project.to_json()` 写入文件；
- `structural_fixtures()`，汇总 Add、And、Or、Xor、Not、LogicNot、Mux、Slice、Concat、Resize、Mul、Shl、Shr、Eq、Neq、Lt、Le、Gt、Ge、Dff、Submodule、Const、Input 等项目；
- `lut_fixtures()`，汇总 Lut；
- `pass_through_project()` 与 `FixtureBuilder` 提供 `new`、`add_graph`、`node`、`boundary`、`connect`、`build` 等 DSL。

**本节来源**
- [verilite-tests/src/fixture.rs:130-180](file://verilite-tests/src/fixture.rs#L130-L180)
- [verilite-tests/src/fixture.rs:200-220](file://verilite-tests/src/fixture.rs#L200-L220)
- [verilite-tests/src/fixture.rs:220-260](file://verilite-tests/src/fixture.rs#L220-L260)
- [verilite-tests/src/fixture.rs:260-330](file://verilite-tests/src/fixture.rs#L260-L330)
- [verilite-tests/src/fixture.rs:330-420](file://verilite-tests/src/fixture.rs#L330-L420)
- [verilite-tests/src/fixture.rs:420-500](file://verilite-tests/src/fixture.rs#L420-L500)
- [verilite-tests/src/fixture.rs:500-552](file://verilite-tests/src/fixture.rs#L500-L552)

### `t3_17_roundtrip.rs` 与 `t3_20_roundtrip_suite.rs` 的作用

`t3_17_roundtrip.rs` 主要覆盖：

- `fixture_construction_is_deterministic`：`pass_through_project().to_json()` 两次相同；
- `input_and_output_directories_share_one_byte_identical_fixture`：`assert_output_copy` 与构造夹具等价；
- `input_output_fixture_round_trips_with_node_and_wire_bijections`：断言 re-import 后 node、wire 数量符合预期；
- `project_json_save_load_save_is_byte_stable`：JSON save/load/save 稳定；
- `graph_equivalence_ignores_names_layout_and_all_ids`：改 ID、改名、改写布局仍等价；
- `graph_equivalence_rejects_port_param_and_wire_changes`：宽度、Params、Wire 宽度变化应被拒；
- `submodule_comparison_recurses_andChecks_graph_names`：子模块图改名导致不等价。

`t3_20_roundtrip_suite.rs` 承担清单与回归职责：

- 统计 `structural_fixtures` 与 `lut_fixtures` 总数与唯一性；
- 扫描磁盘 fixture 文件，核对 34 个 source + 1 个 `Output/pass_through.json` = 35；
- 校验各 kind 计数，包括 `Dff` 六种、`Resize` 两种、`Lut` 三种等；
- 定义 `all_fixtures` 组合列表；
- 检查 26 个 subject kinds 不包含 Clock、Reset、Enable、Bram、Dsp；
- 定义 `expect_param_invalid`、`child_instance` 等辅助工具；
- 展示 `import_rejection` 如何用 `EmitError::ParamInvalid` 与 `ImportError::Validate` 配合，断言诊断包含 `DiagCode::ParamInvalid` 与 `Severity::Error`。

**本节来源**
- [verilite-tests/tests/t3_17_roundtrip.rs:1-60](file://verilite-tests/tests/t3_17_roundtrip.rs#L1-L60)
- [verilite-tests/tests/t3_17_roundtrip.rs:60-130](file://verilite-tests/tests/t3_17_roundtrip.rs#L60-L130)
- [verilite-tests/tests/t3_17_roundtrip.rs:130-191](file://verilite-tests/tests/t3_17_roundtrip.rs#L130-L191)
- [verilite-tests/tests/t3_20_roundtrip_suite.rs:1-120](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L1-L120)
- [verilite-tests/tests/t3_20_roundtrip_suite.rs:120-200](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L120-L200)

## 依赖关系分析

Roundtrip 测试依赖四个 crate：

```mermaid
graph LR
    Tests["verilite-tests"]
    Emit["verilite-emit"]
    Frontend["verilite-frontend"]
    Core["verilite-core"]

    Tests --> Emit
    Tests --> Frontend
    Tests --> Core
    Emit --> Core
    Frontend --> Core
```

- `roundtrip.rs` 依赖 `verilite_emit::emit`、`verilite_frontend::import`、`crate::fixture::fixture_path`，并直接使用 `verilite_core` 中的 `Project`、`LoadedProject`、`Severity`、`NodeKind`、`CircuitGraph`、`GraphId`、`NodeId`、`PortId`。
- `emit.rs` 的 `EmitError` 暴露给上层，使 `t3_20_roundtrip_suite.rs` 能对参数非法等失败分支做断言。
- `import.rs` 返回 `LoadedProject`，并在发现 `Severity::Error` 时包装为 `ImportError::Validate`；成功时还会自动补布局。
- `project.rs` 的 `to_json` 内部调用 `sort_keys`，对任意 Object 递归按键排序，保证序列化确定性。

**本节来源**
- [verilite-tests/src/roundtrip.rs:1-12](file://verilite-tests/src/roundtrip.rs#L1-L12)
- [verilite-emit/src/emit.rs:1-24](file://verilite-emit/src/emit.rs#L1-L24)
- [verilite-frontend/src/import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)
- [verilite-core/src/project.rs:62-112](file://verilite-core/src/project.rs#L62-L112)

## 性能与确定性考虑

Roundtrip 等价检查的最坏时间复杂度来自 `match_nodes` 的组合回溯：若大量节点具有完全相同的 `NodeKind`、`params`、`ports` 形状且子模块递归广泛，则候选集合可能退化为较大排列搜索。实际工程中以下因素降低风险：

- `compare` 先用 `nodes`、`ports`、`wires` 计数快速失败；
- `nodes_match` 比较端口数量和端口形状；
- `match_nodes` 按候选数升序启发式选择下一个待映射节点；
- `reachable_graphs` 对两侧图分别排序，避免 HashMap 遍历不确定带来的额外分支；
- `to_json` 强制键排序，避免序列化顺序影响 JSON 稳定性断言；
- `assert_project_json_stable` 与 `export_and_import` 中的二次 `emit` 都强调幂等。

对于超大工程，建议在本地先运行最小可复现 fixture，确认 `nodes_match` 与 `wires_match` 行为正常后再扩展到完整 suite。

[本节不涉及具体文件分析细节，无需列出来源]

## 故障诊断指南

### 观察临时 `.v` 文件

`export_and_import` 把临时文件写在 `std::env::temp_dir()`，文件名形如 `verilite-roundtrip-{pid}-{id}.v`，其中 `pid` 是当前进程 ID，`id` 来自 `NEXT_TEMP_ID`。如果导入失败，可在 panic 前手动查看该目录，确认：

- 文件确实被写出；
- 文件名是否符合 `verilite-roundtrip-{pid}-{id}.v`；
- 内容是否可读、是否包含预期的 module 声明与端口；
- 是否在 `import(&path)` 之后被删除。

注意：当前实现在 `import` 返回值后仍会清理文件，即使 `import` 返回 `Err`；因此在异步或多进程场景下，建议不要以“残留文件是否存在”作为判断依据，应以 `import` 返回值为唯一证据。

### 比对 JSON diff

当 `assert_round_trip` 或 `projects_equivalent` 失败时：

1. 用 `load_fixture("Input", <name>)` 读取原始 fixture；
2. 调用 `to_json` 得到第一次 JSON；
3. 使用 `assert_project_json_stable` 确认“保存→加载→保存”稳定；
4. 若仍然失败，使用 `cargo test` 的 rerun 输出与 diff 工具比较前后两次 JSON。

JSON 差异通常指向三类问题：

- `serde_json::Value` 中的 key 未被稳定排序；
- `Project::version` 未随迁移更新；
- 序列化中引入了随机或非确定字段。

### 排查 `Severity::Error`

`assert_round_trip` 要求 `LoadedProject.diagnostics` 中没有任何 `Severity::Error`。常见来源包括：

| 来源 | 典型表现 |
|---|---|
| `ImportError::Io` | 临时文件无法读取，通常不是 `Severity::Error` 的诊断问题，而是 IO panic |
| `ImportError::Parse` | Verilog 语法解析失败，诊断来自 `parse` |
| `ImportError::Elaborate` | 展开失败 |
| `ImportError::Validate` | `check_all` 返回诊断中包含 `Severity::Error` |
| `EmitError::ParamInvalid` | `emit` 阶段即可报错，`t3_20_roundtrip_suite.rs` 用 `expect_param_invalid` 验证 |

调试时建议优先定位诊断的 `code`、`message` 与 `source`。`import.rs` 在失败分支会把 `Diagnostic` 向量传给 `ImportError::Validate`，由调用方决定上报策略；roundtrip 层只断言没有 `Severity::Error`。

```mermaid
flowchart TD
    Start(["roundtrip 失败"]) --> Temp["检查 temp_dir 中的 verilite-roundtrip-*.v"]
    Temp --> Read{"文件是否可读？"}
    Read -->|否| IoFix["修复路径、权限、清理残留"]
    Read -->|是| Diff["diff 前后 JSON 与 emit 输出"]
    Diff --> JsonOK{"to_json 稳定？"}
    JsonOK -->|否| FixJson["定位非确定字段或键排序异常"]
    JsonOK -->|是| Diags["检查 diagnostics 的 code 与 severity"]
    Diags --> ErrorFound{"存在 Severity::Error？"}
    ErrorFound -->|是| Source["定位 parse / elaborate / validate 来源"]
    ErrorFound -->|否| Equiv["检查 projects_equivalent 失败图"]
    Source --> Done(["修复后端或夹具"])
    Source --> Equiv
    Equiv --> Done
```

[该图为概念性工作流，不直接映射单一源文件，故不附图表来源]

**本节来源**
- [verilite-tests/src/roundtrip.rs:53-91](file://verilite-tests/src/roundtrip.rs#L53-L91)
- [verilite-frontend/src/import.rs:22-54](file://verilite-frontend/src/import.rs#L22-L54)
- [verilite-tests/tests/t3_20_roundtrip_suite.rs:43-75](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L43-L75)

## 新增 Fixture 操作清单

### 第一步：在 `fixture.rs` 追加 fixture

推荐有两种方式：

1. 已有 `b2_project`-style 构造函数的情况，例如 `binary_project`、`unary_project`、`mux_project`、`slice_project`、`concat_project`、`resize_project`、`dff_project`、`basic_submodule_project`、`clock_submodule_project`、`const_project`、`lut_project`；
2. 新建复杂结构时使用 `FixtureBuilder::new(root_name)`，再链式调用 `add_graph`、`boundary`、`node`/`node_with_widths`、`connect`/`connect_ports`、`build`。

随后在 `structural_fixtures()` 中添加一行：

```rust
structural("Kind", "name", constructed_project())
```

如果是 Input/Output 对称 fixture，还需要确保 `write_structural_fixtures` 中为其写入 `Output/<name>.json`。

**本节来源**
- [verilite-tests/src/fixture.rs:220-330](file://verilite-tests/src/fixture.rs#L220-L330)
- [verilite-tests/src/fixture.rs:330-420](file://verilite-tests/src/fixture.rs#L330-L420)
- [verilite-tests/src/fixture.rs:420-500](file://verilite-tests/src/fixture.rs#L420-L500)
- [verilite-tests/src/fixture.rs:500-552](file://verilite-tests/src/fixture.rs#L500-L552)

### 第二步：调用 `write_fixture(kind, name, &project)`

在生成 fixture 的程序路径中调用 `write_fixture(kind, name, &project)`。它会：

1. 调用 `fixture_path(kind, name)`；
2. 创建父目录；
3. 调用 `project.to_json()`；
4. 写入 `<kind>/<name>.json`。

如果 fixture 需要保持 Input 与 Output 镜像关系，还应保证 JSON 内容为期望副本，或直接调用 `write_fixture("Output", name, &project)`。

**本节来源**
- [verilite-tests/src/fixture.rs:183-198](file://verilite-tests/src/fixture.rs#L183-L198)
- [verilite-tests/src/fixture.rs:200-216](file://verilite-tests/src/fixture.rs#L200-L216)

### 第三步：在测试中注册 `run!`

根据 fixture 类型选择：

- 普通 structural fixture：放在 `tests/t3_17_roundtrip.rs` 或通过 `t3_20_roundtrip_suite.rs` 的 `all_fixtures()` 聚合；
- LUT fixture：通过 `lut_fixtures()` 接入；
- 需要覆盖 `assert_round_trip`、`assert_projects_equivalent`、`projects_equivalent` 的断言时，建议显式编写测试。

`catalog_has_exactly_34_distinct_sources_and_35_disk_files` 会统计 fixture 数量和各 kind 计数；新增 fixture 后应同步修正断言，否则会失败。

**本节来源**
- [verilite-tests/tests/t3_17_roundtrip.rs:1-60](file://verilite-tests/tests/t3_17_roundtrip.rs#L1-L60)
- [verilite-tests/tests/t3_20_roundtrip_suite.rs:12-41](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L12-L41)
- [verilite-tests/tests/t3_20_roundtrip_suite.rs:76-120](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L76-L120)

### 第四步：确保 `emit()` 与 `import()` 互为逆

新增 fixture 后必须满足：

1. `emit(project, project.root)` 成功；
2. `emit` 重复调用输出相同；
3. `import(path)` 成功并返回 `LoadedProject`；
4. `LoadedProject.diagnostics` 不含 `Severity::Error`；
5. `projects_equivalent(project, &loaded.project)` 为真。

若导入产生 `Severity::Error`，应先在 `import.rs` 的 `parse`、`elaborate` 或 `validate::check_all` 中定位诊断来源，而不是直接在 fixture 中绕过断言。

**本节来源**
- [verilite-tests/src/roundtrip.rs:53-91](file://verilite-tests/src/roundtrip.rs#L53-L91)
- [verilite-frontend/src/import.rs:31-54](file://verilite-frontend/src/import.rs#L31-L54)

### 验证 Checklist

| 步骤 | 应验事项 |
|---|---|
| fixture 构造 | `structural_fixtures()` 或 `lut_fixtures()` 中新增条目 |
| JSON 落地 | `fixture_path` 生成路径正确，`write_fixture` 写入成功 |
| disk 数量 | `disk_fixture_paths` 与 `expected_disk` 相等 |
| kind 计数 | `t3_20_roundtrip_suite.rs` 的 count 断言通过 |
| 导出幂等 | `export_and_import` 中两次 `emit` 相等 |
| 导入无错 | `LoadedProject.diagnostics` 无 `Severity::Error` |
| 结构等价 | `projects_equivalent` 返回真 |
| JSON 稳定 | `assert_project_json_stable` 通过 |
| Input/Output 镜像 | `assert_output_copy` 通过 |

## 结论

互逆等价性验证在 Verilite 中承担“工程→Verilog→工程”的双向契约角色：

- 物理往返由 `export_and_import` 完成；
- 语义稳定性由 `assert_project_json_stable` 和 `assert_output_copy` 保障；
- 等价性由 `reachable_graphs`、`graphs_equivalent`、`GraphComparison::run`、`compare`、`match_nodes` 与 `wires_match` 逐步收敛；
- `NodeMap`、`Endpoint`、`NEXT_TEMP_ID` 分别承担映射、边端点与临时文件命名唯一性；
- `load_fixture` 把 fixture JSON 恢复为 `Project`，`assert_round_trip` 把 roundtrip 变成面向测试的确定性用例。

新增 fixture 时，请始终让 `emit()` 与 `import()` 互为逆，并以 JSON 稳定性、无 `Severity::Error`、图等价三重断言作为验收条件。

[本节总结整体结论，不直接分析具体源码行，无需列出来源]