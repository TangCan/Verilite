# 测试用例与 AST 断言实践

<cite>
**本文引用的文件**
- [parse_tests.rs](file://verilite-frontend/src/parse_tests.rs)
- [import.rs](file://verilite-frontend/src/import.rs)
- [ast.rs](file://verilite-frontend/src/ast.rs)
- [parse.rs](file://verilite-frontend/src/parse.rs)
- [lib.rs](file://verilite-frontend/src/lib.rs)
- [Cargo.toml（前端）](file://verilite-frontend/Cargo.toml)
- [Cargo.toml（测试工程）](file://verilite-tests/Cargo.toml)
- [V1_half_adder.v（夹具）](file://verilite-tests/fixtures/verilog/V1_half_adder.v)
- [V1_half_adder_tb.v（波形激励）](file://verilite-tests/fixtures/waveform/V1_half_adder_tb.v)
- [ci.yml](file://.github/workflows/ci.yml)
</cite>

## 目录

1. [文档目标与阅读对象](#文档目标与阅读对象)
2. [`verilite-frontend` 的职责边界](#verilite-frontend-的职责边界)
3. `parse_tests.rs` 的组织方式
4. fixtures 目录结构及分工
5. 典型解析断言模式
6. 错误路径与诊断断言
7. 与 `Cargo.toml` 和 crate re-export 的关系
8. 新增最小可用测试的工作流
9. 与 roundtrip、benchmark 的边界
10. [参考代码定位清单](#参考代码定位清单)

### 文档目标与阅读对象

本文面向需要理解 `verilite-frontend` 如何验证 Verilog 语法解析、如何维护语法测试样例，以及如何扩展新用例的开发者。读者不必手写完整解析器，但需要能读懂 `Ast`、`Diagnostic`、`ParseError` / `UnsupportedSyntax` 三类断言之间的差别。

本 crate 只做“把 `.v` 文本变成带来源位置的 `Ast`”，不负责等价电路生成、仿真或导出回读；这部分在 `verilite-tests` 中完成。因此本文的结论只覆盖前端解析层。

### `verilite-frontend` 的职责边界

`lib.rs` 把 `import` 暴露为唯一外部 API，并把 `parse`、`elaborate`、`instance_paths` 以及 `ast`、`lex`、`span` 等模块收敛为 crate 内部可见。这意味着：

- 外部只能调用 `crate::import::import(path)`，返回 `Result<LoadedProject, ImportError>`；
- `parse(source)` 作为内部入口，直接由测试通过 `use crate::parse::parse;` 消费；
- `ImportError` 把 I/O、解析、展开、校验四类失败统一包装，其中后三项携带原始 `Diagnostic` 向量；
- CI 用 `cargo test --workspace` 驱动所有 crate，因此前端自身没有独立的 CI job。

```mermaid
flowchart TD
    External["应用层或上层测试"] --> Import["import(path)"]
    Import --> Read["读取 .v 文本并构造 Source"]
    Read --> Parse["parse(&source)"]
    Parse --> Elab["elaborate"]
    Elab --> Validate["validate::check_all"]
    Validate --> Layout["auto_layout"]
    Layout --> Loaded["LoadedProject + diagnostics"]
    Parse -->|失败| ErrorI["ImportError::Parse(Vec&lt;Diagnostic&gt;)"]
    Elab -->|失败| ErrorE["ImportError::Elaborate(Vec&lt;Diagnostic&gt;)"]
    Validate -->|含 Error| ErrorV["ImportError::Validate(Vec&lt;Diagnostic&gt;)"]
```

**图表来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)

**章节来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)
- [Cargo.toml（前端）:1-10](file://verilite-frontend/Cargo.toml#L1-L10)

### `parse_tests.rs` 的组织方式

`parse_tests.rs` 采用固定模式：一个以夹具文件命名的测试函数，先加载文件，再对 `Ast` 做分层断言。整个文件的组织可以拆成六个区块。

第一块是模块级注释，说明该文件对应 P0 判据、需求编号，以及夹具的唯一来源路径。第二块导入类型：来自同 crate 的 `Ast`、`Module`、`Item`、`Instance`、`PortList`、`Always`、`Expr` 等，还引入 `VeriliteCore::DiagCode` 用于断言诊断码。第三块提供辅助函数：

| 辅助函数 | 行为 |
|---|---|
| `fixture(name)` | 通过 `CARGO_MANIFEST_DIR` 拼接 `../verilite-tests/fixtures/verilog/`，把 `.v` 文本包进 `Source` |
| `render(diags)` | 把 `Diagnostic` 消息用 `/` 连接，便于失败时打印全部提示 |
| `parse_ok(name)` | 读取夹具、调用 `parse`，成功返回 `Ast`，否则 panic 并带上渲染诊断 |
| `fail_diag(text)` | 接收内联源码字符串，断言解析失败且仅返回一条错误诊断 |
| `module_of(ast, name)` | 按 `Module.name.text` 查找模块，找不到则 panic |
| `instances(module)` | 过滤出 `Item::Instance` |
| `ports(module)` | 同时兼容 ANSI 与名称式端口列表 |
| `always_of(module)` | 从 `Module.items` 取出 `Item::Always` |

第四到第六块分别覆盖 V1 到 V5，并在最后集中放置非法输入测试。

关键设计选择有三点。其一是**夹具与内联源码并存**：大样例放在 fixtures 下，而单条语句的错误场景直接用 `Source::new("bad.v", text)` 写在内联字符串里，这样不产生额外文件也能被 `cargo test` 覆盖。其二是**断言优先于遍历数量**：很多测试不仅数模块个数，还会检查 `name`、`params`、`ports` 顺序及 body 项类型，避免“刚好 3 个模块却全是空实现”这类伪通过。其三是**错误用例只取第一条诊断**：`parse_ok` 使用 `Err(diags)` 分支，因为 P0 不做错误恢复，第一个诊断最有价值。

```mermaid
flowchart TD
    Test["#[test] v1_parses_both_modules_and_keeps_declaration_order"] --> Fixture["fixture(\"V1_half_adder.v\")"]
    Fixture --> Source["Source::new(文件名, 文本)"]
    Source --> Parse["parse(&source)"]
    Parse --> Ok{"结果合法？"}
    Ok -->|否| PanicFail["panic 并附带 render(diags)"]
    Ok -->|是| AssertName["断言 ast.file 与 modules 名顺序"]
    AssertName --> End["测试通过"]
```

**图表来源**
- [parse_tests.rs:1-90](file://verilite-frontend/src/parse_tests.rs#L1-L90)

**章节来源**
- [parse_tests.rs:1-90](file://verilite-frontend/src/parse_tests.rs#L1-L90)

### fixtures 目录结构及分工

项目存在两套 fixtures，用途完全分开，不能混用。

| 目录 | 文件形态 | 责任 | 消费方 |
|---|---|---|---|
| `verilite-tests/fixtures/verilog/` | 设计源文件，如 `V1_half_adder.v`、`V2_ripple_adder.v`、`V3_counter4.v`、`V4_shift8.v`、`V5_two_level.v` | 定义子集内的可解析 Verilog，是最小电路基准 | `verilite-frontend` 的 parse 测试，以及 verilite-tests 中的导入、roundtrip、波形回归 |
| `verilite-tests/fixtures/waveform/` | 设计 + testbench + golden 输出 + VCD/CSV/vvec | 驱动 Icarus Verilog 与 Verilite 模拟器做波形对齐 | `tools/check_golden.py`、`tools/check_waveform.py`、`t4_05_golden.rs`、`t4_05_behavior.rs` |

V1 到 V5 的基础电路不是随机举例，而是逐版本增加约束：

| 基础电路 | 主要覆盖点 | 常见断言目标 |
|---|---|---|
| `V1_half_adder.v` | 门级原语、`assign`、二元表达式结合性、命名连接与非 ANSI 端口 | `modules` 数量、模块声明顺序、`GateKind` 种类、`Conn::Named` 端口串序 |
| `V2_ripple_adder.v` | 层次实例、部分选、位宽字面量 | 顶层三个模块名、`v2_ripple4` 中含四个加法器、`Sel::Part` 区间端点 |
| `V3_counter4.v` | ANSI 端口、寄存器初值、单个非阻塞赋值 | `Dir`、`NetKind::Reg`、`init` 的字面量宽度与数字 |
| `V4_shift8.v` | `if` / `else` 时序体、声明网线的 range 与 init | `AlwaysBody::Cond` 的两个分支、一级拼接内容 |
| `V5_two_level.v` | 参数化模块、命名参数覆盖、层级时钟透传 | `ParamDecl.local`、`W`、`[W-1:0]` 作为表达式保留 |

waveform 下的 testbench 只负责激励，不参与 `verilite-frontend` 的 AST 断言。例如 `V1_half_adder_tb.v` 使用 `v1_half_adder dut (.a(a), .b(b), .co(co), .so(so));` 实例化设计，并在 four 组输入后 `$finish`。它的配套金文件有 `V1_half_adder.golden.txt`、`V1_half_adder.vvec` 以及由模拟器产生的 `.vcd` / `.csv`，这些由 Python 工具比对，不在 Rust parse 测试范围内。

**章节来源**
- [V1_half_adder.v:1-32](file://verilite-tests/fixtures/verilog/V1_half_adder.v#L1-L32)
- [V1_half_adder_tb.v:1-18](file://verilite-tests/fixtures/waveform/V1_half_adder_tb.v#L1-L18)

### 典型解析断言模式

一个完整的“给定 `.v` → `parse` → 断言”流程，通常经过以下四层。

第一层是**根节点断言**。先确认 `ast.file` 等于夹具名，再收集 `ast.modules` 的名称序列，核对是否与文件中声明顺序一致。V1 要求 `["v1_nand_cell", "v1_half_adder"]`，V2 要求 `["v2_full_adder", "v2_ripple4", "v2_width_top"]`，V5 要求 `["v5_and2", "v5_reg_slice", "v5_top"]`。顺序断言非常重要，因为主模块识别依赖于声明顺序。

第二层是**模块级字段断言**。用 `module_of` 找到具体模块后，检查：

| 字段 | 应验证的内容 | 代表需求 |
|---|---|---|
| `name` | 与 fixture 中 `module xxx` 标识符一致 | 语法单元识别 |
| `params` | 是否为空、是否为本地、参数名是否为 `W` | FR-VF-09 |
| `ports` | ANSI 还是名称式、端口名顺序、`Dir`、`NetKind`、`range`、`init` | FR-VF-09 |
| `items` | 各语句的种类、数量与顺序 | FR-VF-02 |
| `span` | 可选，用于展示原文位置 | 诊断溯源 |

`ports` 的断言要同时处理 `PortList::Ansi(Vec<PortDecl>)` 和 `PortList::Names(Vec<Ident>)`。前者直接迭代 `decls`，后者取 `ident.text`。当断言 ANSI 端口时还应继续校验 `PortDecl.kind`、`PortDecl.range` 与 `PortDecl.init`，因为 V3 的 `output reg [3:0] q = 0` 会把三处信息都落到同一声明上。

第三层是**body 中的语句断言**。`Module.items` 里的每一项都走 match：

- `Item::Assign` 断言 `lhs` 与 `rhs`，并进一步检查 `Expr` 类型；
- `Item::Instance` 断言 `callee` 是 `Callee::Module` 或 `Callee::Gate`，并对 `params`、`conns` 做数量和方向判断；
- `Item::Net` 断言 `NetKind`、范围与初始值；
- `Item::Always` 进入时序分支。

关于 assign 优先级，有一个专门测试断言 `(a & ~b) | (~a & b)` 的最外层必须是 `BinOp::Bor`，两侧必须是 `BinOp::Band`。这证明解析器实现了表达式优先级爬升而不是线性折叠。

第四层是**`always` 专用断言**。`always_of` 取到的 `Always` 包含 `edge`、`clock`、`async_reset` 与 `body`。`body` 分为 `AlwaysBody::Plain(Nba)` 和 `AlwaysBody::Cond(AlwaysCond)`：

- 纯非阻塞赋值走 Plain，断言左侧是裸信号、右侧是二进制运算；
- `if` / `else` 走 Cond，断言 `cond`、`taken`、`update` 三个字段是否都有；
- 只有 `if` 分支的使能形状允许 `taken.is_some()` 而 `update.is_none()`；
- `begin ... end` 要归一为 Plain 而非复杂 wrapper。

```mermaid
flowchart TD
    Start(["开始断言"]) --> FileCheck["断言 ast.file 与 modules 名顺序"]
    FileCheck --> ModuleGet["module_of 取目标模块"]
    ModuleGet --> PortsCheck["断言 ports、params、net kind/range/init"]
    PortsCheck --> ItemsIter["迭代 items 并按变体分类"]
    ItemsIter --> AssignCase{"Item::Assign ?"}
    AssignCase -->|是| ExprPrecedence["断言 binop 优先级"]
    AssignCase -->|否| InstCase{"Item::Instance ?"}
    InstCase -->|是| ConnCheck["断言 Callee、params、named conns"]
    InstCase -->|否| NetCase{"Item::Net ?"}
    NetCase -->|是| RangeInit["断言 range 与 init"]
    NetCase -->|否| AlwaysCase{"Item::Always ?"}
    AlwaysCase -->|是| BodyCheck["断言 edge、clock、body 分支"]
    AlwaysCase -->|否| Skip["跳过当前 item"]
    ExprPrecedence --> Done(["完成"])
    ConnCheck --> Done
    RangeInit --> Done
    BodyCheck --> Done
    Skip --> Done
```

**图表来源**
- [parse_tests.rs:90-520](file://verilite-frontend/src/parse_tests.rs#L90-L520)
- [ast.rs:1-200](file://verilite-frontend/src/ast.rs#L1-L200)

**章节来源**
- [parse_tests.rs:90-520](file://verilite-frontend/src/parse_tests.rs#L90-L520)
- [ast.rs:1-200](file://verilite-frontend/src/ast.rs#L1-L200)

### 错误路径与诊断断言

错误测试通过模块内的 `fail_diag` 完成，它有三个必须满足的前置条件。

其一，解析必须失败。如果 `parse` 返回 `Ok`，测试直接 panic，并报告实际产出的模块数量——这能立刻暴露“解析器退化为宽松匹配”的问题。其二，错误向量长度必须恰好为 1。P0 不做错误恢复，因此只报告第一个错误即可；若出现多条，说明下游新增了一条未预期的失败分支。其三，诊断必须带有精确来源位置。

`Diagnostic` 断言集中在三个维度。

**诊断码维度**：两类码严格分工。语义合法但不是导入子集时使用 `DiagCode::UnsupportedSyntax`；真正语法错误时使用 `DiagCode::ParseError`。这个区分决定用户看到的是“语法不支持”还是“语法错误”。

| 输入 | 期望码 |
|---|---|
| 除法、逻辑与、归约、`case`、函数调用、`$display`、`inout`、八进制/带符号字面量、编译器指令 | `UnsupportedSyntax` |
| 缺少 `endmodule`、缺少分号、未知字符、未终止块注释、空文件、无实例名的子模块 | `ParseError` |
| 异步复位沿、组合敏感表、always 中阻塞赋值 | `UnsupportedSyntax` |

注意 `case` 虽然看起来是“语法不完整”，但它属于“合法但非子集”，所以也走 `UnsupportedSyntax`；而 `missing_endmodule` 和 `missing_semicolon` 才走 `ParseError`。

**位置维度**：每一段错误都要断言 `diagnostic.source` 可取出 `SourceLoc`，且 `line >= 1`、`column >= 1`。更进一步，测试还会核对具体行列，例如除法的 `(2, 16)`、未知字符的 `(2, 15)`、多语句 begin 块的行 4。

**消息维度**：消息至少应包含以下之一：出错 token 的人话描述、所属行原文片段、相关需求编号或功能词。例如除法消息需包含“除法”与 “4.6.4”；initial block 需提示 FR-VF-09；`$display` 要带命令本身；`case` 要带关键字；未终止块注释要带行号。这些字符串是长期回归锚点，修改时应同步更新。

此外还有一个特殊测试：**诊断消息中的定位必须与 `SourceLoc` 自洽**。它会构造三份不同错误的诊断，分别断言 `loc.file == "bad.v"`，并且消息中包含 `（bad.v:行:列）` 这段格式化文本。这保证了 `Fail::into_diag` 不会只改 message 或只改 `source`。

```mermaid
flowchart TD
    Text["非法 Verilog 源码"] --> TryParse["fail_diag"]
    TryParse --> ParseResult{"parse 成功？"}
    ParseResult -->|是| Panic["panic：本应报错却解析成功"]
    ParseResult -->|否| LenCheck{"诊断数量 == 1 ？"}
    LenCheck -->|否| FailLength["失败：不止一条诊断"]
    LenCheck -->|是| Severity["断言 Severity::Error"]
    Severity --> MsgCheck["断言消息含 bad.v:行:列"]
    MsgCheck --> SourceCheck{"diagnostic.source 可取？"}
    SourceCheck -->|否| NoSource["失败：缺失 SourceLoc"]
    SourceCheck -->|是| LocCheck["断言 line >= 1 且 column >= 1"]
    LocCheck --> CodeCheck["断言 DiagCode"]
    CodeCheck --> Needle["断言关键词或需求编号"]
    Needle --> Pass(["测试通过"])
```

**图表来源**
- [parse_tests.rs:52-90](file://verilite-frontend/src/parse_tests.rs#L52-L90)
- [parse_tests.rs:622-815](file://verilite-frontend/src/parse_tests.rs#L622-L815)
- [parse.rs:1-100](file://verilite-frontend/src/parse.rs#L1-L100)

**章节来源**
- [parse_tests.rs:52-90](file://verilite-frontend/src/parse_tests.rs#L52-L90)
- [parse_tests.rs:622-815](file://verilite-frontend/src/parse_tests.rs#L622-L815)
- [parse.rs:1-100](file://verilite-frontend/src/parse.rs#L1-L100)

### 与 `Cargo.toml` 和 crate re-export 的关系

前端 crate 的依赖很精简：`verilite-core` 提供图结构、`Edge`、`Logix4`、`DiagCode`、`Severity`、`Diagnostic`、`LoadedProject` 等；`thiserror` 用于 `ImportError`。没有 parser generator、没有 JSON、没有 GUI、也没有 benchmark 依赖。这一点很重要：**测试依赖并不通过 `[dependencies]` 传递到上游用户那里**。

前端 Cargo.toml 不包含 `[dev-dependencies]`，也没有 `[[bench]]`。测试代码直接写在 `src/parse_tests.rs`，Rust 默认把同名 `_tests` 模块纳入 `#[cfg(test)]` 构建目标。因此运行单元测试无需额外标志。

CI 侧的 `cargo test --workspace` 会依次编译并运行每个 crate 的 tests、benches、examples。前端自身的 `parse_tests` 在这一阶段执行。fuzz job 单独构建 `verilite-tests/bin/fuzz`，golden/job 跑 Python 工具加 `verilite-tests` 的行为测试，二者都不直接调用前端的 parse 测试。

re-export 关系决定了测试的 import 写法。由于 `lib.rs` 只 `pub use import::{import, ImportError}` 并公开 `LoadedProject`，测试不能再写 `crate::import::*` 来取公共 API，但可以访问 crate 内部的 `parse`、`lex`、`ast`、`span`，因为这些是在 `src/lib.rs` 中以 `mod` 声明的内部模块。于是标准写法是：

- `use crate::ast::{...};`
- `use crate::lex::Base;`
- `use crate::parse::parse;`
- `use crate::span::Source;`
- `use verilite_core::{DiagCode, Diagnostic, Severity};`

这种“对外仅显式 re-export + 对内保持 `mod` 可见”的结构，使得未来重构 `parse` 的位置时只需要改动 `lib.rs` 一处，不会波及测试引用——只要内部路径不变。

**章节来源**
- [Cargo.toml（前端）:1-10](file://verilite-frontend/Cargo.toml#L1-L10)
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [ci.yml:1-40](file://.github/workflows/ci.yml#L1-L40)

### 新增最小可用测试的工作流

新增一个覆盖新语句或新表达式的测试，建议遵循如下七步。

**第一步：决定夹具形态。**
如果输入超过 15 行、或多个模块组合清晰，放入 `verilite-tests/fixtures/verilog/`，文件名保持 `Vx_xxx.v` 风格并递增编号。如果只是一两行、只需验证某个 token 被拒绝，就留在 `parse_tests.rs` 的 `fail_diag` 分支中。

**第二步：在 `fixtures/verilog` 中添加 `.v`。**
文件应只包含前端子集能理解的 `module`，不要放 testbench。testbench 应放到 `fixtures/waveform/` 并以 `*_tb.v` 命名，与既有 golden 文件对齐。

**第三步：在 `parse_tests.rs` 中添加 `#[test]`。**
推荐放在与 fixture 编号对应的注释区块下方，让测试排序与需求演进保持一致。可以先用 `parse_ok("文件名")` 拿 AST，然后只对最关键的 2–4 个字段断言，保证新增测试稳定通过。

**第四步：编写最少但足够强的断言。**
至少断言 `ast.modules.len()`、目标模块名，以及一个非 trivial 的结构，例如端口顺序、实例的连接名、`Assign.rhs` 的运算符、`Always.body` 的分支。如果只是断言数量，很容易漏掉语义破坏。

**第五步：如需错误用例，写 `fail_diag`。**
断言 `code`、`message` 关键词、`source.line` 或 `source.column`。如果新规则产生新的诊断关键词，应在注释里写出需求编号，方便后续追踪。

**第六步：本地验证。**
执行 `cargo test -p verilite-frontend` 快速验证，再用 `cargo test --workspace` 确认其它 crate 没有间接变化。格式化和 lint 由 CI 检查，但提交前应手动 `cargo fmt --all` 并观察 clippy 输出。

**第七步：确认 CI 全覆盖。**
PR 的 `test` job 会跑 `cargo test --workspace`，golden job 会跑 `verilite-tests` 的行为与波形回归，fuzz job 会持续探测解析器崩溃点。若新增的 fixture 影响波形回归，需要同步更新 `fixtures/waveform` 下对应的 golden 输出或 testbench。

下面给出一个可直接复用的最小模板骨架。它演示了夹具读取、模块名与端口数目的双重断言，以及失败时的可读 panic。

```rust
// 在 verilite-frontend/src/parse_tests.rs 的 Vn 区块末尾插入
#[test]
fn vn_fixture_has_expected_modules_ports_and_statements() {
    let ast = parse_ok("VN_example.v");

    // 1）根节点
    assert_eq!(ast.modules.len(), 1);

    // 2）模块名
    let top = module_of(&ast, "vn_example");

    // 3）端口集合
    let port_names = ports(top);
    assert_eq!(port_names, ["clk", "d", "q"]);

    // 4）body 语句数量与种类示例
    let assigns: Vec<_> = top
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Assign(_) => Some(()),
            _ => None,
        })
        .collect();
    assert!(!assigns.is_empty());

    // 若有 always，再做 one-shot 取法
    if let Some(always) = top.items.iter().find_map(|item| match item {
        Item::Always(a) => Some(a),
        _ => None,
    }) {
        assert_eq!(always.edge, verilite_core::Edge::Posedge);
    }
}
```

如果新增的是错误分支，替换最后一部分为 `fail_diag(...)` 的形式，并断言诊断码与关键词：

```rust
#[test]
fn vn_unsupported_feature_is_rejected_with_diagnostic_code_and_location() {
    let diag = fail_diag("...\n  unsupported_statement;\n...");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    let loc = diag.source.unwrap();
    assert_eq!(loc.line, 2);
    assert!(diag.message.contains("特征关键词"));
}
```

对于必须在 CLI 之外运行的端到端导入测试，应写在上层 `verilite-app` 或 `verilite-tests` 中，通过 `verilite_frontend::import(path)` 断言返回 `Result` 而非 `panic`。

**章节来源**
- [parse_tests.rs:1-150](file://verilite-frontend/src/parse_tests.rs#L1-L150)
- [import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)
- [ci.yml:18-40](file://.github/workflows/ci.yml#L18-L40)

### 与 roundtrip、benchmark 的边界

`verilite-frontend` 自身**不**包含 roundtrip 测试与 criterion 基准。原因有三。

首先，roundtrip 的输入不只是 `.v`，而是 Verilite 自己的电路描述与 emit 产物，最终要比较结构化 JSON。这部分放在 `verilite-tests/fixtures/export_roundtrip/*/xxx.json` 与 `verilite-tests/tests/t3_17_roundtrip.rs`、`t3_20_roundtrip_suite.rs`。它们依赖 serde_json，若放进前端 crate，就会把 JSON 序列化依赖暴露给所有使用 `verilite-frontend` 的用户。

其次，benchmark 同样位于 `verilite-tests/benches/`，并引入 `criterion` 作为 dev-dependency。`verilite-tests/Cargo.toml` 明确声明 `publish = false`，因为它既是测试仓库也是基准仓库。前端 crate 是 publishable 库，不应承担基准开销。

最后，前端的核心度量职责只是“解析一段源文本的时间与诊断质量”。如果要评估解析吞吐，应在 `verilite-tests/examples/runtime_bench.rs` 或独立 bench crate 中构造大份 `Source`，而不是在 parse 测试里塞入循环。已有 fuzz 用例已经在 nightly 任务中长时间探测解析器边界，覆盖了异常输入的稳定性；性能回归则由 nightly-performance job 与 reference evidence 记录。

因此，划分原则是：

| 类别 | 应该放在 | 理由 |
|---|---|---|
| 单文件或小型样例的语法接受性 | `verilite-frontend/src/parse_tests.rs` | 零依赖、随库一起发布 |
| 大型电路 fixture | `verilite-tests/fixtures/verilog/*` | 减少核心 crate 体积，共享给其它测试 |
| 波形 golden 与 VCD 比对 | `verilite-tests/fixtures/waveform` + Python tools | 需要 Icarus 与 verilate |
| emit 结构一致性 | `verilite-tests/tests/*_roundtrip*.rs` | 需要 JSON 序列化 |
| 性能基线 | `verilite-tests/benches` 或 example | 避免影响正常测试运行时间 |

**章节来源**
- [Cargo.toml（测试工程）:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [ci.yml:41-103](file://.github/workflows/ci.yml#L41-L103)

### 参考代码定位清单

| 关注点 | 文件与行 |
|---|---|
| 前端公共 API 与内部模块声明 | [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14) |
| 前端 crate 依赖 | [Cargo.toml（前端）:1-10](file://verilite-frontend/Cargo.toml#L1-L10) |
| 解析入口、`Fail` 结构与 `Diagnostic` 组装 | [parse.rs:1-100](file://verilite-frontend/src/parse.rs#L1-L100) |
| 完整 AST 模型：`Ast`、`Module`、`Item`、`Instance`、`Always`、`Expr` | [ast.rs:1-200](file://verilite-frontend/src/ast.rs#L1-L200) |
| 端到端 `import`：IO、parse、expand、validate、layout | [import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54) |
| 夹具读取、诊断失败框架、模块与端口辅助 | [parse_tests.rs:1-120](file://verilite-frontend/src/parse_tests.rs#L1-L120) |
| V1 到 V5 及其它子集内形状的断言 | [parse_tests.rs:120-620](file://verilite-frontend/src/parse_tests.rs#L120-L620) |
| 非法输入诊断码、行、列与消息断言 | [parse_tests.rs:620-815](file://verilite-frontend/src/parse_tests.rs#L620-L815) |
| V1 半加器 fixture | [V1_half_adder.v:1-32](file://verilite-tests/fixtures/verilog/V1_half_adder.v#L1-L32) |
| waveform testbench 模板 | [V1_half_adder_tb.v:1-18](file://verilite-tests/fixtures/waveform/V1_half_adder_tb.v#L1-L18) |
| workspace 测试与 golden、fuzz 入口 | [ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103) |

**章节来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [parse_tests.rs:1-815](file://verilite-frontend/src/parse_tests.rs#L1-L815)
- [parse.rs:1-100](file://verilite-frontend/src/parse.rs#L1-L100)
- [ast.rs:1-200](file://verilite-frontend/src/ast.rs#L1-L200)
- [import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)