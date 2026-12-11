# 测试结构（parse_tests / elaborate_tests）

<cite>
**本文档引用的文件**
- [parse_tests.rs](file://verilite-frontend/src/parse_tests.rs)
- [elaborate_tests.rs](file://verilite-frontend/src/elaborate_tests.rs)
- [Cargo.toml（verilite-frontend）](file://verilite-frontend/Cargo.toml)
- [Cargo.toml（verilite-tests）](file://verilite-tests/Cargo.toml)
- [V1_half_adder.v](file://verilite-tests/fixtures/verilog/V1_half_adder.v)
- [check_waveform.py](file://tools/check_waveform.py)
</cite>

## 目录

1. [简介](#简介)
2. [项目结构与定位](#项目结构与定位)
3. [测试组织方式](#测试组织方式)
4. [解析测试覆盖范围](#解析测试覆盖范围)
5. [展开测试覆盖范围](#展开测试覆盖范围)
6. [夹具与断言约定](#夹具与断言约定)
7. [运行方式与扩展方式](#运行方式与扩展方式)
8. [依赖关系](#依赖关系)
9. [常见问题与最小添加模板](#常见问题与最小添加模板)
10. [总结](#总结)

## 简介

`verilite-frontend` crate 负责把 Verilog 源码转换为内部 AST，再展开为 `Project`。它的单元测试分为两个独立的测试模块：

- `parse_tests.rs` 聚焦 `parse(source) -> Ast`。
- `elaborate_tests.rs` 聚焦 `elaborate(ast, source) -> Project`。

两者都使用 `#[cfg(test)]` 内嵌在 crate 的 `src/` 目录下，并共享同一 crate 中的 private 类型；它们同时以 `verilite-tests/fixtures/verilog/` 下的真实 `.v` 文件作为唯一夹具来源，因此测试既是实现回归保障，也是需求实现情况的证据。

## 项目结构与定位

| 元素 | 角色 |
| --- | --- |
| `verilite-frontend/src/parse_tests.rs` | 解析阶段单元测试，含 V1–V5 样例与内联语法形状。 |
| `verilite-frontend/src/elaborate_tests.rs` | 展开阶段单元测试，含子图实例化、端口推断、Resize 插入与 `instance_paths()`。 |
| `verilite-frontend/Cargo.toml` | 声明 package 名 `verilite-frontend`，并把 `thiserror` 与 `verilite-core` 暴露给测试。 |
| `verilite-tests/fixtures/verilog/*.v` | 被两个测试模块通过包路径读取的真实 Verilog。 |
| `verilite-tests/fixtures/waveform/*` | 波形 golden 表与矢量基准，主要由 Python 工具消费。 |

```mermaid
graph TB
    FT["verilite-frontend<br/>crate"] --> P["parse.rs"]
    FT --> E["elaborate.rs"]
    FT --> A["ast.rs"]
    FT --> L["lex.rs"]
    FT --> S["span.rs"]
    FT --> PT["parse_tests.rs"]
    FT --> ET["elaborate_tests.rs"]
    PT --> V1["V1_half_adder.v"]
    ET --> V1
    ET --> E
    PT --> A
```

**图示来源**
- [parse_tests.rs:1-40](file://verilite-frontend/src/parse_tests.rs#L1-L40)
- [elaborate_tests.rs:1-35](file://verilite-frontend/src/elaborate_tests.rs#L1-L35)
- [V1_half_adder.v:1-10](file://verilite-tests/fixtures/verilog/V1_half_adder.v#L1-L10)

**章节来源**
- [parse_tests.rs:1-40](file://verilite-frontend/src/parse_tests.rs#L1-L40)
- [elaborate_tests.rs:1-35](file://verilite-frontend/src/elaborate_tests.rs#L1-L35)
- [Cargo.toml（verilite-frontend）](file://verilite-frontend/Cargo.toml)

## 测试组织方式

### 模块位置

两个测试文件直接位于 `verilite-frontend/src/`：

- `parse_tests.rs` 以文档注释说明它对应 T2-02 判据，并明确 `verilite-tests/fixtures/verilog/` 是夹具的唯一来源。
- `elaborate_tests.rs` 以文档注释汇总 T2-03 / T2-04 / T2-05 / T2-06 判据，并说明无法由 fixture 覆盖的形状改用内联源码补充。

### 与私有实现的关系

因为它们是 crate 内部模块，可以直接使用：

- `crate::parse::parse`
- `crate::elaborate::{elaborate, instance_paths}`
- `crate::ast` 下的 `Module`、`Instance`、`Item`、`Expr`、`GateKind`、`Dir`、`NetKind`、`Callee` 等。
- `crate::lex::Base`
- `crate::span::Source`
- `verilite_core` 下的 `Diagnostic`、`DiagCode`、`Severity`、`PortKind`、`Project`、`NodeKind`、`GraphId`、`NodeId`、`Edge`、`ResetKind`、`ResizeMode` 等。

### 辅助函数分层

`parse_tests.rs` 提供 `fixture`、`render`、`parse_ok`、`fail_diag`、`module_of`、`instances`、`ports`、`always_of`。

`elaborate_tests.rs` 在此基础上增加图形级助手：`ok`、`err`、`elaborate_ok`、`inline`、`inline_err`、`graph_named`、`node_named`、`count_kind`、`assert_ports`、`assert_source`、`assert_boundary`、`port_kind`、`clock_stim`、`primary_names`、`assert_fully_sound`、`dff_params`、`resizes`、`wires_into`、`resize_params`。

**章节来源**
- [parse_tests.rs:22-70](file://verilite-frontend/src/parse_tests.rs#L22-L70)
- [elaborate_tests.rs:24-190](file://verilite-frontend/src/elaborate_tests.rs#L24-L190)

## 解析测试覆盖范围

### 整体流程

```mermaid
flowchart TD
    Start(["输入源码"]) --> Fix["fixture 或 Source::new"]
    Fix --> Parse["parse(&source)"]
    Parse --> Ok{"返回 Ok(Ast) ?"}
    Ok -->|是| Assert["字段级断言"]
    Ok -->|否| Diag["收集 Diagnostic"]
    Diag --> One{"只有一条错误?"}
    One -->|是| Locate["断言 Severity、行号、列号、代码与消息片段"]
    One -->|否| Fail["panic：P0 应只报第一条诊断"]
    Assert --> End(["结束"])
    Locate --> End
```

### 成功分支与语法构件

| 场景 | 主要测试名称 | 校验要点 |
| --- | --- | --- |
| 多模块且顺序稳定 | `v1_parses_both_modules_and_keeps_declaration_order` | `Ast.file`、模块列表顺序、两模块名。 |
| 非 ANSI 端口与 `input`/`output` 方向 | `v1_non_ansi_port_list_and_body_direction_decls` | `PortList::Names`、端口名、每个 `Port.dir`。 |
| `wire`/`reg` 净声明 | `v4_declared_net_keeps_its_own_range_and_init` | `NetDecl.kind`、`net.range`、`net.init`。 |
| `parameter` | `v5_keeps_three_modules_and_named_instance_params`、`v5_parametrized_range_keeps_expressions` | 模块参数名、是否本地、区间表达式形态。 |
| 命名连接与模块实例 | `v1_module_instantiation_uses_named_connections` | `Callee::Module`、`Conn::Named`。 |
| 位置连接的门原语 | `v1_gate_primitives_carry_positional_connections_and_names` | `Callee::Gate`、`Conn::Positional`、无参项。 |
| `assign` 结合 precedence | `v1_assign_expression_subset_is_grouped_by_precedence` | 最外层为 OR，两侧为 AND。 |
| 部分选与位选 | `v2_part_select_on_both_sides_of_assign`、`v2_positional_port_connection_selects_one_bit` | `Sel::Part` 与 `Sel::Bit`、字面量 base。 |
| 带宽度二进制字面量 | `v2_widthed_binary_literal_keeps_base_and_digits` | 位宽、base、digits、符号位。 |
| ANSI 端口表 + 初值 | `v3_ansi_port_carries_net_kind_range_and_init` | `NetKind::Reg`、range、`init`。 |
| posedge always | `v3_single_nonblocking_assignment_is_plain_body` | `AlwaysBody::Plain`、左值为裸信号。 |
| `if`/`else` | `v4_if_else_becomes_cond_body_with_both_branches` | `AlwaysBody::Cond` 的 `taken` 和 `update`。 |
| 使能单分支 | `enable_shape_keeps_the_missing_else_as_none` | `taken.is_some()`、`update.is_none()`。 |
| `begin`/`end` | `begin_end_is_accepted_as_an_equivalent_wrapper` | 合并为单个 `AlwaysBody::Plain`。 |
| 匿名门实例 | `unnamed_gate_instance_is_allowed` | `inst.name.is_none()`。 |
| 八个原语门 | `all_eight_gate_primitives_lex_as_primitives` | `and/nand/or/nor/xor/xnor/not/buf` 各一个实例。 |
| 赋值左侧拼接目标 | `v1_gate_primitives_carry_positional_connections_and_names` | 通过 `Conn::Positional(_)` 的数量间接验证 `assign` 与实例混排时的行为。 |
| ANSI 方向后跟多个名字 | `ansi_direction_applies_to_following_names` | `Dir::Input` 继续作用于后续端口名。 |
| 三元、位移、比较混合 | `ternary_shift_and_compare_operators_all_parse` | 至少出现 `Expr::Ternary`。 |
| 注释与空行 | `comments_and_blank_lines_are_skipped` | 仅保留端口名。 |
| 层次数量 | `v2_parses_three_modules_and_four_full_adders`、`v5_keeps_three_modules_and_named_instance_params` | 顶层模块名、子模块实例数。 |

**章节来源**
- [parse_tests.rs:70-200](file://verilite-frontend/src/parse_tests.rs#L70-L200)
- [parse_tests.rs:201-415](file://verilite-frontend/src/parse_tests.rs#L201-L415)
- [parse_tests.rs:416-621](file://verilite-frontend/src/parse_tests.rs#L416-L621)

### 两条诊断路径

`fail_diag` 统一处理失败分支：

1. 必须返回错误；返回成功即 panic。
2. 只保留一条诊断，否则 panic。
3. `Severity` 必须是 `Error`。
4. `message` 必须包含文件名。
5. `SourceLoc.line` 与 `column` 必须为正数。

具体断言覆盖：

| 测试 | `DiagCode` | 消息要求 | 定位 |
| --- | --- | --- | --- |
| `division_is_rejected_with_exact_location` | `UnsupportedSyntax` | 包含“除法”、“4.6.4”、出错行原文。 | `(2, 16)`。 |
| `async_reset_sensitivity_is_parsed_for_the_validation_gate` | — | — | 由 parse 成功分支进入，`async_reset` 字段与 body 形态。 |
| `async_reset_with_a_negative_reset_edge_is_rejected` | `UnsupportedSyntax` | 包含“敏感表”。 | 由 `fail_diag` 断言。 |
| `combinational_sensitivity_is_rejected` | `UnsupportedSyntax` | — | `line == 2`。 |
| `blocking_assign_inside_always_is_rejected` | `UnsupportedSyntax` | 包含“非阻塞”。 | `line == 2`。 |

需要特别指出：`async_reset_sensitivity_is_parsed_for_the_validation_gate` 属于成功的 parse 分支，因为它要验证的是敏感表中异步复位信号已经到达 AST；真正的异步复位诊断发生在展开期或 validate 侧。

```mermaid
sequenceDiagram
    participant Test as "测试用例"
    participant Source as "Source"
    participant Parser as "parse"
    participant Diag as "Diagnostic"

    Test->>Source: "构造文件或内联源"
    Test->>Parser: "parse(&source)"
    alt "成功"
        Parser-->>Test: "Ok(Ast)"
        Test->>Test: "检查 AlwaysBody、NetDecl、Callee、Expr 形状"
    else "失败"
        Parser-->>Test: "Err(diags)"
        Test->>Diag: "取第一条并断言"
        Test->>Diag: "断言 code 与 message 片段"
        Test->>Diag: "断言 line、column、file"
    end
```

**图示来源**
- [parse_tests.rs:46-69](file://verilite-frontend/src/parse_tests.rs#L46-L69)
- [parse_tests.rs:622-730](file://verilite-frontend/src/parse_tests.rs#L622-L730)

**章节来源**
- [parse_tests.rs:46-70](file://verilite-frontend/src/parse_tests.rs#L46-L70)
- [parse_tests.rs:622-730](file://verilite-frontend/src/parse_tests.rs#L622-L730)

## 展开测试覆盖范围

### 整体流程

```mermaid
flowchart TD
    Start(["源代码或 fixture"]) --> Parse["parse(&source)"]
    Parse --> Elaborate["elaborate(&ast, &source)"]
    Elaborate --> Ok{"返回 Project ?"}
    Ok -->|是| Sound["assert_fully_sound"]
    Sound --> Graph["检查 graphs、nodes、wires、stimulus"]
    Graph --> Path["optional: instance_paths()"]
    Ok -->|否| ErrDiag["断言只有第 1 条诊断"]
    ErrDiag --> Code["DiagCode + message 片段 + 源码定位"]
    Path --> End(["结束"])
    End --> End
```

**图示来源**
- [elaborate_tests.rs:36-72](file://verilite-frontend/src/elaborate_tests.rs#L36-L72)

### 核心覆盖点

| 功能 | 关键测试 | 判断方式 |
| --- | --- | --- |
| 子模块实例化与子图创建 | `v1_keeps_hierarchy_and_degrades_nand_to_and_plus_not` | `graphs.len()`、`NodeKind::Submodule`、子图边界端口。 |
| always → Dff + Add + Const | `v3_counter_maps_always_to_dff_plus_add_with_zero_init` | `DffParams.edge/reset/enable/init/reset_value`、Add 输入连线。 |
| 同步复位归一化 | `v4_normalizes_reset_value_and_keeps_the_body_reg_init` | `ResetKind::Sync`、`rv == None`、Slice 位宽更新。 |
| 两层嵌套与 `instance_paths()` | `v5_two_level_hierarchy_and_queryable_instance_paths` | 返回的 `(InstancePath, GraphId)` 向量。 |
| 隐式扩宽的 ZeroExtend | `v2_inserts_zero_extend_resize_at_the_implicit_widening` | `resizes()` 数量为 1、目标宽度 8。 |
| root 保留名 → Clock/Reset/Enable | `every_reserved_root_input_name_maps_to_its_source_kind` | `assert_source` 表 + `primary_names`。 |
| primary 取自端口列表顺序 | `primary_follows_the_port_list_order_not_the_body_declaration_order` | `clk_1` 优先。 |
| 无保留名不产生 stimulus | `a_root_without_reserved_names_has_no_source_and_no_stimulus` | 三个 `is_empty()`。 |
| 近似名保持 Data 边界 | `near_miss_names_stay_data_boundaries` | 七个近匹配名均为 `PortKind::Data`。 |
| Reset/Enable 默认激励 | `reset_and_enable_sources_take_their_default_stimulus` | `ResetStimulus`、`EnableStimulus`。 |
| 子图同名 `clk` 不是源 | `submodule_ports_named_clk_are_not_recognized_as_sources` | leaf 中时钟数量为 0。 |
| root 多位保留名非法 | `a_multi_bit_reserved_root_input_is_rejected` | `ParamInvalid` + “恒 1 位”。 |
| output 保留名走 validate | `a_reserved_root_output_stays_data_for_load_validation_to_reject` | `validate::check_all` 恰好 1 条错误。 |
| 降级到 netlist 主时钟 | `the_recognized_primary_clock_reaches_the_lowered_netlist` | `flat.has_primary_clock()`。 |
| 子图复位从 if 条件推断 | `submodule_reset_port_is_inferred_from_the_if_condition` | rst 为 `PortKind::Reset`、`ResetKind::Sync`。 |
| Output 直通传播 PortKind | `output_boundary_takes_the_kind_of_its_passthrough_input` | `clk_out` 为 Clock 边界。 |
| 位号不对齐保持 Data | `a_replicated_passthrough_is_not_bit_aligned_and_stays_data` | y 保持 Data。 |
| 多驱动输出保持 Data | `a_multi_driver_output_is_not_pure_passthrough` | validate 至少出现 `MultiDriver`。 |
| 前向别名传递 | `clock_and_reset_usage_reaches_boundaries_through_forward_assignment_aliases` | 经过 wire 别名仍正确推断。 |
| 端口推断冲突 | `conflicting_clock_and_reset_usage_is_param_invalid` | `ParamInvalid` + 用法证据与两处源码定位。 |
| 同一用途重复 | `the_same_kind_used_twice_is_not_a_conflict` | 只按最后一次或一致用途推断。 |
| 非保留名 root 驱动 Clock | `a_root_feeder_without_a_reserved_name_cannot_drive_an_inferred_clock` | 根为 Data、validate 报告 `connects Data to Clock`。 |
| 子图 Enable 形状不可用 | `enable_shape_in_a_submodule_is_unsupported` | `UnsupportedSyntax` 与“使能形状”。 |
| 推断出的时钟边界可降级 | `inferred_clock_boundaries_reaches_the_lowered_netlist` | `clock_boundary_warnings` 为空。 |
| 宽→窄 Truncate | `a_wider_source_is_truncated_to_the_target` | `ResizeMode::Truncate`、4 位。 |
| 加法进位回填两侧 Resize | `lhs_width_back_propagates_into_both_add_operands` | 两个操作数各一个 8→9 的 ZeroExtend。 |
| 嵌套表达式逐层插入 | `nested_expressions_resize_at_every_level` | 按预期插入三层 Resize。 |

### 子图实例与 `ModKey`

`instance_paths(&p)` 返回 `(InstancePath, GraphId)` 序列。`v5_two_level_hierarchy_and_queryable_instance_paths` 明确要求：

- 未发生特化的默认参数不改变 key。
- `u_and` 指向 `v5_and2`。
- `u_slice` 指向 `v5_reg_slice`。

这与同一 crate 中“相同环境共享子图”的行为互为契约：若新的特化逻辑导致原本应复用的 key 变得不同，该测试会在排序后的 `paths` 上立即失败。

### 多驱动与异步复位诊断

多驱动本身不会阻止展开，但会进入 `validate::check_all` 的 `MultiDriver` 警告通道。异步复位相关语义则分两段：

- **parse 阶段**：`async_reset_sensitivity_is_parsed_for_the_validation_gate` 确认敏感表中的复位信号与 edge 形态已进入 AST。
- **展开/validate 阶段**：`elaborate_tests.rs` 中与 reset value、`ResetKind`、`ResetStimulus.active_low/value`、以及并发使用 Clock 和 Reset 推断相关的用例共同约束最终行为。

**章节来源**
- [elaborate_tests.rs:192-360](file://verilite-frontend/src/elaborate_tests.rs#L192-L360)
- [elaborate_tests.rs:361-520](file://verilite-frontend/src/elaborate_tests.rs#L361-L520)
- [elaborate_tests.rs:521-715](file://verilite-frontend/src/elaborate_tests.rs#L521-L715)
- [elaborate_tests.rs:716-850](file://verilite-frontend/src/elaborate_tests.rs#L716-L850)

## 夹具与断言约定

### fixtures 目录的分工

| 路径 | 用途 | 消费者 |
| --- | --- | --- |
| `verilite-tests/fixtures/verilog/V1_half_adder.v` … `V5_two_level.v` | 真实 Verilog 入口；同时用于导出、回读、golden 与仿真。 | `parse_tests.rs`、`elaborate_tests.rs`、roundtrip 测试。 |
| `verilite-tests/fixtures/waveform/*.golden.txt` | Icarus 仿真期望样本。 | `tools/check_waveform.py`。 |
| `verilite-tests/fixtures/waveform/*.vvec` | Verilite 自测波形矢量。 | 同波形检查工具链。 |
| `verilite-tests/fixtures/waveform/*_tb.v` | 测试平台，驱动被测波形。 | 仿真生成工具。 |

V1 夹具典型展示非 ANSI 端口表、`wire` 声明、`nand`/`not` 门实例、命名连接实例以及 `assign` 中的组合表达式，恰好覆盖 `parse_tests.rs` 与 `elaborate_tests.rs` 中最基础的两个层级。

### 断言风格

| 类型 | 习惯 |
| --- | --- |
| 成功结构 | `assert_eq!(actual, expected)` 直接对比 `Ast`、`Module`、`Instance`、`NodeKind`、`PrimitiveParams`、`LogicVec`、`Port` 元组等。 |
| 诊断码 | `assert_eq!(diag.code, DiagCode::UnsupportedSyntax)` 或 `DiagCode::ParamInvalid`。 |
| 诊断消息 | `diag.message.contains("...")`，优先精确到需求编号与源码片段。 |
| 源码定位 | `diag.source.unwrap().line/column/file`，并与 `bad.v`、`inline.v` 等桩文件名一起断言。 |
| 诊断数量 | `fail_diag` 与 `err` 都要求“只有一条诊断”，避免错误恢复掩盖次生问题。 |
| 不变量 | `assert_fully_sound` 调用 `validate::check_all` 并拒绝任何 `Error`。 |

`assert_fully_sound` 的注释明确指出：该测试对整张 `Project` 零豁免，豁免只能随任务逐步撤销。这让它成为新行为引入后的快速风险检测器。

**章节来源**
- [parse_tests.rs:46-70](file://verilite-frontend/src/parse_tests.rs#L46-L70)
- [elaborate_tests.rs:122-190](file://verilite-frontend/src/elaborate_tests.rs#L122-L190)
- [V1_half_adder.v:1-32](file://verilite-tests/fixtures/verilog/V1_half_adder.v#L1-L32)
- [check_waveform.py:1-80](file://tools/check_waveform.py#L1-L80)

## 运行方式与扩展方式

### 运行命令

```text
cargo test -p verilite-frontend
```

该命令只会编译 `verilite-frontend` crate 及其测试；`cargo test -p verilite-tests` 才运行端到端、golden 与 roundtrip 测试。

### 新增 fixture 的步骤

1. 在 `verilite-tests/fixtures/verilog/` 下新增 `.v`。
2. 在 `parse_tests.rs` 或 `elaborate_tests.rs` 中添加测试。
3. 使用 `fixture("你的文件名.v")` 或 `parse_ok("你的文件名.v")` / `elaborate_ok("你的文件名.v")` 加载。
4. 若只关心某一结构，可用 `module_of` 或 `graph_named` 抽取目标模块或子图。
5. 成功后追加 `assert_fully_sound(&p)`；失败时追加 `DiagCode`、消息片段与源码定位。

### 新增内联源码的形状测试

当 fixture 体积过大、只想验证单一语法或展开规则时，应使用 crate 提供的内联 helper：

| 解析层 | 展开层 |
| --- | --- |
| `fail_diag(text)` | `inline_err(text)` |
| `Source::new("name.v", text)` | `inline("inline.v", text)` |

当前文件里大量使用 `Source::new("e.v" / "b.v" / "g.v" / "o.v" / "async.v" / "inline.v", ...)` 的小模块模式，这正是推荐的最小模板来源。

**章节来源**
- [parse_tests.rs:22-41](file://verilite-frontend/src/parse_tests.rs#L22-L41)
- [elaborate_tests.rs:36-56](file://verilite-frontend/src/elaborate_tests.rs#L36-L56)

## 依赖关系

```mermaid
graph LR
    TestA["parse_tests.rs"] --> Parse["crate::parse::parse"]
    TestA --> Ast["crate::ast"]
    TestA --> Lex["crate::lex::Base"]
    TestA --> Span["crate::span::Source"]
    TestA --> Core["verilite_core::Diagnostic / DiagCode / Severity"]

    TestB["elaborate_tests.rs"] --> Elaborate["crate::elaborate::{elaborate, instance_paths}"]
    TestB --> Parse
    TestB --> Span
    TestB --> Core
    TestB --> Validate["verilite_core::validate::check_all"]
    TestB --> Lower["verilite_core::lower_to_flat"]
```

**图示来源**
- [parse_tests.rs:8-14](file://verilite-frontend/src/parse_tests.rs#L8-L14)
- [elaborate_tests.rs:14-26](file://verilite-frontend/src/elaborate_tests.rs#L14-L26)

**章节来源**
- [parse_tests.rs:8-14](file://verilite-frontend/src/parse_tests.rs#L8-L14)
- [elaborate_tests.rs:14-26](file://verilite-frontend/src/elaborate_tests.rs#L14-L26)
- [Cargo.toml（verilite-frontend）](file://verilite-frontend/Cargo.toml)
- [Cargo.toml（verilite-tests）](file://verilite-tests/Cargo.toml)

## 常见问题与最小添加模板

### 常见陷阱

| 问题 | 现象 | 建议 |
| --- | --- | --- |
| 新增语法没有对应测试 | 旧行为持续生效，但覆盖率不增长 | 先写失败测试，再改实现。 |
| 只断言 `Ok` 不查结构 | 编译器通过，实际仍是错误 AST | 用 `module_of` / `node_named` / `ports` 定位后再比较。 |
| 新增 Error 却忘了 `assert_fully_sound` | 只在单个测试中报错 | 让 `assert_fully_sound` 暴露整张 `Project` 的其余 Error。 |
| 修改 `Diagnostic.message` | 大量 `.contains(...)` 失效 | 把消息变化拆成多个提交，尽量保留需求编号与关键词。 |
| 用 fixture 写过长示例 | 测试难以排查 | 优先使用内联源码 + `Source::new`。 |
| 假设任意 order 稳定 | 未来集合改动破坏测试 | 显式 `sort` 或按已知索引断言。 |

### 最小添加模板

新增语法的最简结构可归纳为：

```rust
#[test]
fn 新语法名称应该通过_或拒绝() {
    let source = Source::new("shape.v", "your_verilog_here");

    match parse(&source) {
        Ok(ast) => {
            let module = module_of(&ast, "your_module_name");
            // 1. 选择关键对象：always / assign / instance / net / param / ports
            // 2. 用 assert_eq! 与 matches! 固定 AST 形状
        },
        Err(diags) => {
            let diag = fail_diag("your verilog here");
            // 1. assert_eq!(diag.code, DiagCode::...)
            // 2. diag.message.contains("关键词")
            // 3. 如需更高精度，直接断言 source.location.line / column / file
        },
    }
}
```

若该语法进入展开阶段，应将模板替换为 `inline` / `inline_err`，并在成功后调用 `assert_fully_sound(&p)`；若涉及端口推断或宽度适配，还应附加 `assert_ports`、`port_kind`、`resizes` 或 `wires_into`。

对于基于真实 Verilog 的增强，更推荐的写法是先复用已有 fixture，例如 `parse_ok("V1_half_adder.v")`，仅在无法表达时才新增独立 `.v`。

**章节来源**
- [parse_tests.rs:72-73](file://verilite-frontend/src/parse_tests.rs#L72-L73)
- [parse_tests.rs:440-505](file://verilite-frontend/src/parse_tests.rs#L440-L505)
- [elaborate_tests.rs:44-56](file://verilite-frontend/src/elaborate_tests.rs#L44-L56)
- [elaborate_tests.rs:122-190](file://verilite-frontend/src/elaborate_tests.rs#L122-L190)

## 总结

- `parse_tests.rs` 与 `elaborate_tests.rs` 都以 `#[cfg(test)]` 方式驻留在 crate 内部，直接消费 private 实现类型。
- `parse_tests.rs` 覆盖模块声明、ANSI 与非 ANSI 端口、`wire`/`reg`、`parameter`、`assign` 包括 concat 目标、八个门原语、方向声明、`posedge/negedge` always、`if/else`、`begin/end`、注释、表达式结合优先，以及 `UnsupportedSyntax` 与 `ParseError` 两条诊断路径。
- `elaborate_tests.rs` 覆盖子模块实例化、`ModKey` 等价下的子图复用、`PortKind` 推断、Resize 插入、多驱动、异步复位、保留名识别、`instance_paths()` 以及全图结构不变量。
- 夹具统一来自 `verilite-tests/fixtures/verilog/`；波形 golden 与 vvec 由 `tools/check_waveform.py` 及上层测试消费。
- 断言以 `assert_eq!` 为主，诊断测试以 `Diagnostic.code`、message 片段与 `SourceLoc` 三重锁定。
- 新增语法应遵循“fixture 优先、内联精简、断言结构、最后才放宽不变量”的顺序，并以 `cargo test -p verilite-frontend` 作为最小验证闭环。