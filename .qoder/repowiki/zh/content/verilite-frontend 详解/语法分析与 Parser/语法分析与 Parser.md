# 语法分析与 Parser

<cite>
**本文档引用的文件**   
- [parse.rs](file://verilite-frontend/src/parse.rs)
- [ast.rs](file://verilite-frontend/src/ast.rs)
- [lex.rs](file://verilite-frontend/src/lex.rs)
- [span.rs](file://verilite-frontend/src/span.rs)
- [lib.rs](file://verilite-frontend/src/lib.rs)
- [elaborate.rs](file://verilite-frontend/src/elaborate.rs)
- [parse_tests.rs](file://verilite-frontend/src/parse_tests.rs)
- [Cargo.toml](file://verilite-frontend/Cargo.toml)
- [V1_half_adder.v](file://verilite-tests/fixtures/verilog/V1_half_adder.v)
</cite>

## 目录
1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [关键构件详细分析](#关键构件详细分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能考量](#性能考量)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)

## 简介
`verilite-frontend/src/parse.rs` 实现 Verilite 最简子集的 Verilog 导入入口：把一个 `Source` 词法化后，用手写递归下降语法分析器转换成纯语法抽象语法树。它不依赖 parser generator，也不做语义求值；解析失败停在第一条错误处，不做错误恢复。该模块与词法器、源位置工具、AST 和展开阶段分工明确：语法由本模块负责，位宽、参数求值、端口方向推断、`Resize` 插入、DFF 归一化等语义处理在 `elaborate.rs` 中完成。

## 项目结构
`verilite-frontend` 的 crate 对外只暴露 `import`，并把 `parse`、`elaborate` 与实例路径查询纳入 crate 内部接口（见 `lib.rs`）。`parse.rs` 作为中间层，把词法器产出的 token 流解释为 AST。

```mermaid
graph TB
    S["Source<br/>文件名 + 全文 + 行表"] --> LEX["词法器 lex::lex"]
    LEX --> TOK["Token 序列"]
    TOK --> PARSER["Parser<br/>游标 + 递归下降"]
    PARSER --> AST["Ast + Module + Expr 等节点"]
    AST --> ELAB["elaborate<br/>Project / CircuitGraph"]
```

**图示来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [parse.rs:1-20](file://verilite-frontend/src/parse.rs#L1-L20)
- [lex.rs:1-30](file://verilite-frontend/src/lex.rs#L1-L30)

**本节来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [Cargo.toml:1-10](file://verilite-frontend/Cargo.toml#L1-L10)

## 核心组件
- `parse(source)`：顶层入口。先调用词法器；词法失败时把失败包装为 `DiagCode::ParseError`；成功则构造 `Parser` 并调用 `file()`。
- `Parser`：携带源引用、token 向量、当前位置与拼接层级，提供游标 API、关键字断言与模块体解析。
- `Fail`：一处失败记录的统一表示，封装消息、偏移与诊断码，最终转为 `Diagnostic`。
- 各类 AST 构件：模块声明、端口声明、参数声明、线网声明、赋值、左值、选择、门原语、函数调用、连接、实例、时序块与表达式等。

关键行为要点：
- 非法 Verilog → `ParseError`；合法但不在本项目导入子集 → `UnsupportedSyntax`。
- 只做语法，不进行位宽或参数求值；`Expr` 中的 `[msb:lsb]` 保留为表达式而非整数。
- 不错误恢复，返回包含唯一一条诊断的错误向量。

**本节来源**
- [parse.rs:14-20](file://verilite-frontend/src/parse.rs#L14-L20)
- [parse.rs:21-56](file://verilite-frontend/src/parse.rs#L21-L56)
- [parse.rs:95-124](file://verilite-frontend/src/parse.rs#L95-L124)
- [ast.rs:1-20](file://verilite-frontend/src/ast.rs#L1-L20)

## 架构总览
下面的调用图展示从源码到语法树的完整链路，以及语法结果如何交给展开阶段。

```mermaid
sequenceDiagram
    participant Caller as "外部调用方"
    participant Parse as "parse(source)"
    participant Lex as "lex::lex"
    participant Parser as "Parser::file"
    participant Ast as "Ast 节点"
    participant Elaborate as "elaborate(ast, source)"

    Caller->>Parse: 传入 Source
    Parse->>Lex: 词法化全文
    alt 词法失败
        Lex-->>Parse: LexFail
        Parse-->>Caller: Vec<Diagnostic> 带 DiagCode::ParseError
    else 词法成功
        Parse->>Parser: 构造 Parser 并调 file()
        Parser->>Parser: 解析 module / 语句 / 表达式
        Parser-->>Ast: 返回 Ast
        Parse-->>Caller: Ok(Ast)
        Caller->>Elaborate: 使用 Ast 继续展开
    end
```

**图示来源**
- [parse.rs:14-20](file://verilite-frontend/src/parse.rs#L14-L20)
- [parse.rs:212-245](file://verilite-frontend/src/parse.rs#L212-L245)
- [elaborate.rs:27-39](file://verilite-frontend/src/elaborate.rs#L27-L39)

**本节来源**
- [parse.rs:14-20](file://verilite-frontend/src/parse.rs#L14-L20)
- [elaborate.rs:1-10](file://verilite-frontend/src/elaborate.rs#L1-L10)

## 关键构件详细分析

### 顶层入口与失败包装
`parse` 接收 `&Source`，先把全文交给词法器。词法器返回 `LexFail` 时，`parse` 把其描述和字节偏移复制进 `Fail`，并把诊断码设置为 `DiagCode::ParseError`；随后通过 `Fail::into_diag` 得到行列定位与出错行片段，再以单元素错误向量返回。成功时构造 `Parser` 并调用 `file()`。

这条路径保证：
- 词法失败一定落在 `ParseError` 分支。
- 所有诊断都带 `SourceLoc` 与出错行原文片段。
- 调用方总是收到“第一条错误”的固定形态。

```mermaid
flowchart TD
    Start(["parse(source)"]) --> Lex["调用词法器 lex::lex"]
    Lex --> Valid{"词法成功？"}
    Valid -->|否| Wrap["包 Fail = ParseError"]
    Wrap --> Diag["Fail.into_diag(source)"]
    Diag --> ErrRet["返回 单条 Diagnostic"]
    Valid -->|是| Build["构造 Parser 并调 file()"]
    Build --> FileOk{"file() 成功？"}
    FileOk -->|否| FailWrap["fail 转成 Diagnostic"]
    FailWrap --> ErrRet2["返回 单条 Diagnostic"]
    FileOk -->|是| OkRet["返回 Ok(Ast)"]
```

**图示来源**
- [parse.rs:14-20](file://verilite-frontend/src/parse.rs#L14-L20)
- [parse.rs:21-56](file://verilite-frontend/src/parse.rs#L21-L56)

**本节来源**
- [parse.rs:14-20](file://verilite-frontend/src/parse.rs#L14-L20)
- [parse.rs:21-56](file://verilite-frontend/src/parse.rs#L21-L56)

### 两类诊断码分工
设计 §9.2 要求严格区分两种失败：

| 输入状态 | 典型情形 | 诊断码 | 产生位置 |
|---|---|---|---|
| 不是合法 Verilog | 缺少 `endmodule`、期望分隔符得到其他符号 | `DiagCode::ParseError` | `Fail::parse`、`unexpected`、`module`、`item` |
| 合法 Verilog 但不属导入子集 | `case`、`signed`、`initial`、`begin/end` 出现在非允许位置、复合赋值 | `DiagCode::UnsupportedSyntax` | `Fail::unsupported`、`reserved_fail`、`directive_fail`、`excluded_binop` |

这种划分让“语法错误”和“语义子集限制”可被不同用途消费：前者通常由编辑提示纠正写法，后者用于说明为何该代码不在 V0 导入能力内。

**本节来源**
- [parse.rs:35-56](file://verilite-frontend/src/parse.rs#L35-L56)
- [parse.rs:247-320](file://verilite-frontend/src/parse.rs#L247-L320)
- [lex.rs:1-15](file://verilite-frontend/src/lex.rs#L1-L15)

### 游标 API
`Parser` 以当前位置为游标，所有组合方法都不越过 token 边界。`bump` 会把当前 token 替换为 `Tok::Eof` 再前进；若已是最后一个位置则不再移动。这样即使反复 `peek` 与 `bump`，也不会越界访问。

| 成员 | 含义 | 是否前进 | 备注 |
|---|---|---|---|
| `peek` | 读当前 token 引用 | 否 | 读取 `toks[pos]` |
| `peek_next` | 读下一项，越界时退回末项 | 否 | 用 `min(len - 1)` 钳位 |
| `offset` | 当前 token 的起始字节偏移 | 否 | 由 `Span.start` 提供 |
| `cur_span` | 当前 token 区间 | 否 | 用作形参 span 起点 |
| `prev_end` | 上一个已消费 token 的结束偏移 | 否 | `pos - 1` 的饱和下标 |
| `bump` | 取走并前进 | 是 | 停止在 `Eof`，永不越界 |
| `is_p` / `eat_p` / `expect_p` | 谓词、试吃、必吃的符号操作 | 后两者可能前进 | 失败转 `Unexpected` |
| `is_kw` / `eat_kw` / `expect_kw` | 关键字版本 | 后两者可能前进 | 失败信息来自 `Kw.word()` |
| `ident` | 读标识符并构造 `Ident { text, span }` | 是 | 失败报 “期望标识符” |
| `net_kind_ahead` | 前看 `wire` / `reg` | 否 | 用于模块体分流 |

`prev_end` 的使用时机很关键：在消耗掉分隔符之前记录结束位置，可以避免把尾部分隔符吞入节点区间，例如 `ParamDecl`、`PortDecl`、`Instance` 等都靠它收紧范围。

```mermaid
classDiagram
    class Parser {
        -source "Source 借用"
        -toks "Token 向量"
        -pos "当前位置"
        -brace_depth "拼接层级"
        +peek() Tok
        +peek_next() Tok
        +offset() usize
        +cur_span() Span
        +prev_end() usize
        +bump() Tok
        +is_p(p) bool
        +eat_p(p) bool
        +expect_p(p) Span
        +is_kw(kw) bool
        +eat_kw(kw) bool
        +expect_kw(kw) Span
        +ident() Ident
        -unexpected(expected) Fail
    }
```

**图示来源**
- [parse.rs:95-124](file://verilite-frontend/src/parse.rs#L95-L124)
- [parse.rs:125-190](file://verilite-frontend/src/parse.rs#L125-L190)

**本节来源**
- [parse.rs:95-124](file://verilite-frontend/src/parse.rs#L95-L124)
- [parse.rs:125-190](file://verilite-frontend/src/parse.rs#L125-L190)
- [span.rs:1-73](file://verilite-frontend/src/span.rs#L1-L73)

### 所解析的文法构件与 AST 对应关系

#### 模块、端口与端口列表
- `ModuleDecl` 在 AST 中表示为 `Module`，包含模块名、参数表、`PortList`、模块体 `Item` 列表与整段 `span`。
- `PortList` 支持两种形式：
  - `Ansi(Vec<PortDecl>)`：端口声明带有方向，可延续前一个方向的 `input a, b` 形状；ANSI 端口的初值放在 `PortDecl.init`。
  - `Names(Vec<Ident>)`：非 ANSI 形式，仅保留端口名；方向信息由模块体内的 `Item::Port(PortDecl)` 给出。
- `PortDecl` 的 `dir` 是必填项，`kind` 仅在 ANSI 形式中带 `wire` / `reg`；`range` 保存 `[msb:lsb]` 的原始表达式区间；`init` 保存声明初值。

注意：ANSI 形式的端口宽度表达式不是整数，而是 `Range`，且初值保留为任意表达式。这是为了延迟到位宽求值阶段再计算。

```mermaid
classDiagram
    class Module {
        +name "Ident"
        +params "Vec~ParamDecl~"
        +ports "PortList"
        +items "Vec~Item~"
        +span "Span"
    }
    class PortList {
        <<enum>>
        Ansi(Vec~PortDecl~)
        Names(Vec~Ident~)
    }
    class PortDecl {
        +dir "Dir"
        +kind "NetKind?"
        +range "Range?"
        +name "Ident"
        +init "Expr?"
        +span "Span"
    }
    class Item {
        <<enum>>
        Port(PortDecl)
        Net(NetDecl)
        Param(ParamDecl)
        Assign(Assign)
        Instance(Instance)
        Always(Always)
    }
    PortList <|-- Ansi
    Module --> PortList : "包含"
    Module --> Item : "包含"
```

**图示来源**
- [ast.rs:201-224](file://verilite-frontend/src/ast.rs#L201-L224)
- [ast.rs:26-50](file://verilite-frontend/src/ast.rs#L26-L50)
- [parse.rs:212-245](file://verilite-frontend/src/parse.rs#L212-L245)

**本节来源**
- [ast.rs:26-50](file://verilite-frontend/src/ast.rs#L26-L50)
- [ast.rs:201-224](file://verilite-frontend/src/ast.rs#L201-L224)
- [parse.rs:212-245](file://verilite-frontend/src/parse.rs#L212-L245)
- [parse.rs:425-460](file://verilite-frontend/src/parse.rs#L425-L460)

#### 参数声明
`ParamDecl` 保存 `local`、`name`、`value` 与 `span`。模块头中的参数表既可以在端口括号前，也可以在端口括号后；两者都会被收集。每个参数声明都会检查是否出现了 `parameter[width] name = expr` 的非法形状，遇到则报 `UnsupportedSyntax`。

注意：参数值是任意表达式。常量表达式的取值不在语法阶段完成。

**本节来源**
- [parse.rs:313-365](file://verilite-frontend/src/parse.rs#L313-L365)
- [ast.rs:56-65](file://verilite-frontend/src/ast.rs#L56-L65)

#### 线网声明
`NetDecl` 支持同向重复声明：`input a, b;`、`wire [W-1:0] x, y;` 或按名字覆盖自身 `range`。每条净名称会落入 `NamedNet { name, range, init }`。当同一方向连续出现多个名字时，后面名字沿用前面 `range` 的克隆结果；`reg` 与 `wire` 之外的类型关键字会被拒绝。

**本节来源**
- [parse.rs:501-570](file://verilite-frontend/src/parse.rs#L501-L570)
- [ast.rs:68-90](file://verilite-frontend/src/ast.rs#L68-L90)

#### 赋值与左值
- `Assign` 把左侧 `Lhs` 与右侧 `Expr` 关联起来。
- `Lhs` 支持两个分支：
  - `One(Lvalue)`：裸标识符，可能带一位或一段选择。
  - `Concat { items, span }`：一级拼接 `{ lhs1, lhs2 }`。
- `Lvalue` 的 `base` 是标识符，`sel` 可选。
- `Sel` 支持位选 `[i]` 与片选 `[msb:lsb]`。部分选择索引中的 `+:` / `-:` 明确拒绝。

需要特别标注的是：拼接只允许一层大括号。进入 `{` 时 `brace_depth` 加一，退出时减一，并在拼接入口处拒绝嵌套拼接；同时 `assign` 左侧还拒绝复制运算符。这直接对应需求 §4.6.4 对拼接层级的限制。

```mermaid
flowchart TD
    EnterLhs["解析 Lhs"] --> HasBrace{"首元是 '{' ?"}
    HasBrace -->|是| RejectNested["拒绝嵌套拼接"]
    RejectNested --> IncreaseDepth["brace_depth += 1"]
    IncreaseDepth --> ParseItems["解析 Lhs 序列"]
    ParseItems --> CloseBrace["消耗 '}' 并收紧 span"]
    CloseBrace --> DecreaseDepth["brace_depth -= 1"]
    DecreaseDepth --> ReturnConcat["返回 Lhs::Concat"]
    HasBrace -->|否| BaseId["解析 base 标识符"]
    BaseId --> SelOpt["解析可选 Sel"]
    SelOpt --> ReturnOne["返回 Lhs::One(Lvalue)"]
```

**图示来源**
- [parse.rs:847-920](file://verilite-frontend/src/parse.rs#L847-L920)

**本节来源**
- [parse.rs:847-920](file://verilite-frontend/src/parse.rs#L847-L920)
- [ast.rs:92-115](file://verilite-frontend/src/ast.rs#L92-L115)

#### 门级原语与调用点
`GateKind` 包含 `and`、`nand`、`or`、`nor`、`xor`、`xnor`、`not`、`buf`。`Callee` 区分门级原语和模块实例：如果下一个 token 是门关键字，则为 `Callee::Gate(GateKind)`；否则为 `Callee::Module(Ident)`。门级原语的延迟或强度说明 `#(...)` 在本导入器中拒绝。

**本节来源**
- [ast.rs:117-160](file://verilite-frontend/src/ast.rs#L117-L160)
- [parse.rs:201-220](file://verilite-frontend/src/parse.rs#L201-L220)

#### 连接与实例
`Conn` 有三个形态：
- 位置式 `Expr`。
- 命名式 `.port(expr)`。
- 命名空连接 `.port`，端口存在但未连线，被视为未连接。

`Instance` 记录：
- `callee`：门或模块。
- `params`：实例参数，复用 `Conn` 的位置与命名形式。
- `name`：模块实例名必须提供，门原语可省略。
- `conns`：端口连接。
- `span`。

**本节来源**
- [ast.rs:160-192](file://verilite-frontend/src/ast.rs#L160-L192)
- [parse.rs:663-790](file://verilite-frontend/src/parse.rs#L663-L790)

#### always 与时序体
- `Always` 保存边沿、时钟信号、可选异步复位、时序体与 span。
- `always` 敏感表只接受单一 `posedge` / `negedge` 形式；禁止 `*`、电平触发与多个边沿。
- `AlwaysBody` 有两种语法形状：
  - `Plain(Nba)`：单条非阻塞赋值。
  - `Cond(AlwaysCond)`：`if (cond) taken else update`。
- `Nba` 记录 `lhs` 与 `rhs`，并由 `<=` 与分号收尾。
- `always` 中若出现 `=` 或复合赋值，一律报 `UnsupportedSyntax`，而不是误判为语法错误。
- `Begin` / `End` 包裹在 `always` 内允许，但只能包一条语句；出现在模块顶层的 `begin` / `end` / `if` / `else` 是受支持的语法、却被拒绝在本模块顶层出现。

**本节来源**
- [ast.rs:192-201](file://verilite-frontend/src/ast.rs#L192-L201)
- [parse.rs:790-880](file://verilite-frontend/src/parse.rs#L790-L880)
- [parse.rs:881-935](file://verilite-frontend/src/parse.rs#L881-L935)

#### 表达式
表达式采用递归下降 + 优先级爬升。调用链是 `expr → ternary → binary(min_prec) → unary`：

| 规则 | 最低优先级 | 对应算符 |
|---|---:|---|
| 三元 `? :` | 0 | `? :` |
| `|` | 0 | `|` |
| `^` | 1 | `^` |
| `&` | 2 | `&` |
| `==` / `!=` | 3 | `== !=` |
| `<` / `<=` / `>` / `>=` | 4 | `< <= > >=` |
| `<<` / `>>` | 5 | `<< >>` |
| `+` / `-` | 6 | `+ -` |
| `*` | 7 | `*` |

较低优先级的算符会把更高优先级的子表达式压成右操作数，形成正确的嵌套树。被排除在导入闭集外的 `&&`、`||`、`===`、`>>>`、`~^`、`/`、`%`、`**` 等不会走到 `binary`，而是由 `excluded_binop` 返回 `UnsupportedSyntax`。

**本节来源**
- [parse.rs:935-1050](file://verilite-frontend/src/parse.rs#L935-L1050)
- [ast.rs:226-298](file://verilite-frontend/src/ast.rs#L226-L298)

### 拼接层级约束
`Parser.brace_depth` 在解析 `{` 时递增、在闭合时递减。入口处的 `lhs_concat` 还会拒绝嵌套拼接。需求 §4.6.4 只允许一级拼接，因此：
- 顶层 `assign` 左边的 `{a, b}` 合法。
- `{ {a, b}, c }` 属于被拒绝的形状。
- 拼接中的每个子项仍可以递归解析自己的左值；递归深度不受 `brace_depth` 管理，只有顶层大括号计数参与校验。

**本节来源**
- [parse.rs:847-920](file://verilite-frontend/src/parse.rs#L847-L920)

### 与上下文的衔接：AST 不做语义
`ast.rs` 文档明确指出，AST 只做语法，不含位宽、参数求值、端口方向合并、`Resize` 插入与 DFF 归一化。这些工作由 `elaborate` 完成。

具体约定包括：
- `Range` 的 `msb` / `lsb` 是表达式，而不是整数。
- ANSI 端口初值与位宽表达式保持原文形状。
- 非 ANSI 端口的方向保存在 `Item::Port(PortDecl)` 中。
- `AlwaysCond.taken` 与 `update` 只是语法分支，复位、使能、常量比较与 Clock/Reset/Enable 源节点识别都交给 `elaborate`。

`elaborate` 的入口同样遵守“失败只带第一条诊断”的风格，把 `Ctx` 的单条失败转为单元素诊断向量。

```mermaid
graph LR
    PARSE["parse → Ast"] --> ELAB["elaborate → Project"]
    ELAB --> CHECK["validate / check_all"]
    AST_ATTR["AST 保留原文形状"] -->|延迟求解| ELAB
    ELAB --> WIDE["求位宽"]
    ELAB --> PARAM["求参数"]
    ELAB --> RESIZE["插入 Resize"]
    ELAB --> DFF["DFF 归一化"]
    ELAB --> KIND["推断 PortKind / Clock / Reset"]
```

**图示来源**
- [ast.rs:1-20](file://verilite-frontend/src/ast.rs#L1-L20)
- [elaborate.rs:1-10](file://verilite-frontend/src/elaborate.rs#L1-L10)
- [elaborate.rs:27-39](file://verilite-frontend/src/elaborate.rs#L27-L39)

**本节来源**
- [ast.rs:1-20](file://verilite-frontend/src/ast.rs#L1-L20)
- [elaborate.rs:1-10](file://verilite-frontend/src/elaborate.rs#L1-L10)

### 测试视角
`parse_tests.rs` 把 `verilite-tests/fixtures/verilog/*.v` 作为唯一用例来源，提供如下保障：

| 用例 | 断言重点 |
|---|---|
| `V1_half_adder.v` | 模块顺序、非 ANSI 端口表、门原语的方向式与命名式连接、表达式按优先级分组、模块实例命名连接 |
| `V2_ripple_adder.v` | 三模块顺序、四个全加器实例、LHS/RHS 的部分选择、位选的 `Sel::Bit`、二进制字面量的底数与位宽 |
| `V3_counter4.v` | ANSI 端口 `Dir`、`NetKind::Reg`、`Range`、声明初值、单一非阻塞赋值 |
| `V4_shift8.v` | `if (rst)` 同步复位的条件、`taken` 与 `update` 两条分支 |

测试还提供通用辅助：按名称读取夹具、解析成功返回 `Ast` 或抛错、渲染诊断消息、查找模块与实例、提取端口名字、寻找 `always` 语句，以及断言“只有一条错误”。

错误用例的断言要求：
- 错误数量为 1。
- 严重级别为 `Error`。
- 诊断消息包含文件名与行列位置。
- 诊断携带 `SourceLoc`，且行、列不小于 1。

**本节来源**
- [parse_tests.rs:1-200](file://verilite-frontend/src/parse_tests.rs#L1-L200)
- [parse_tests.rs:200-370](file://verilite-frontend/src/parse_tests.rs#L200-L370)

### 示例：`V1_half_adder.v` 解析后的 AST 字段树片段
下面的字段树来自 `V1_half_adder.v`。它只反映语法结构，不含位宽数值与运行时值。

```text
Ast {
  file: "V1_half_adder.v",
  modules: [
    Module {
      name: "v1_nand_cell",
      params: [],
      ports: Names([a, b, ab, a_or_b]),
      items: [
        Port(Dir::Input, kind: None, range: None, name: a),
        Port(Dir::Input, kind: None, range: None, name: b),
        Port(Dir::Output, kind: None, range: None, name: ab),
        Port(Dir::Output, kind: None, range: None, name: a_or_b),
        Net(Wire, [n_ab, n_a, n_b]),
        Instance(callee: Gate(nand), name: u_nand_ab, conns: [n_ab, a, b]) 的 Conn 列表
          中第一项为位置式连接，其余也按位置或命名方式解析为 Expr
        Instance(callee: not, name: u_not_ab, conns: [ab, n_ab])
        Instance(callee: not, name: u_not_a, conns: [n_a, a])
        Instance(callee: not, name: u_not_b, conns: [n_b, b])
        Instance(callee: Gate(nand), name: u_nand_or, conns: [a_or_b, n_a, n_b])
      ],
      span: "module ... endmodule" 整段
    },
    Module {
      name: "v1_half_adder",
      params: [],
      ports: Names([a, b, co, so]),
      items: [
        Port(Dir::Input, ...),
        Port(Dir::Input, ...),
        Port(Dir::Output, ...),
        Port(Dir::Output, ...),
        Net(Wire, [ab, a_or_b]),
        Instance(callee: Module(v1_nand_cell), name: u_cell, conns: [
          Named(a -> a),
          Named(b -> b),
          Named(ab -> ab),
          Named(a_or_b -> a_or_b)
        ]),
        Assign(Lhs::One(wide signal or bit select), rhs: ...)
        Assign(co, rhs: ab & a_or_b),
      ],
      span: "module ... endmodule"
    }
  ]
}
```

`v1_half_adder` 中最外层的 `assign` 表达式应按优先级成为 `BinOp::Bor`，两侧各为 `BinOp::Band`，且 `~b` 应处于右侧二元操作数的子表达式中。这一形态由 `binary` 的优先级爬升决定，并被 `parse_tests.rs` 显式断言。

**本节来源**
- [V1_half_adder.v:1-32](file://verilite-tests/fixtures/verilog/V1_half_adder.v#L1-L32)
- [parse_tests.rs:100-200](file://verilite-frontend/src/parse_tests.rs#L100-L200)
- [parse.rs:935-1050](file://verilite-frontend/src/parse.rs#L935-L1050)

## 依赖关系分析
`verilite-frontend` 依赖 `verilite-core` 提供 `SourceLoc`、`Diagnostic`、`DiagCode`、`Edge` 等共享类型。语法阶段只依赖词法器与 `span` 位置工具；语义扩展在 `elaborate` 中完成。

```mermaid
graph TB
    FE["verilite-frontend"]
    CORE["verilite-core"]
    SPAN["span.rs"]
    LEX["lex.rs"]
    PARSE["parse.rs"]
    AST["ast.rs"]
    ELAB["elaborate.rs"]
    TESTS["parse_tests.rs"]

    FE --> CORE
    PARSE --> LEX
    PARSE --> SPAN
    PARSE --> AST
    PARSE --> CORE
    TESTS --> PARSE
    TESTS --> AST
    TESTS --> LEX
    ELAB --> AST
```

**图示来源**
- [Cargo.toml:1-10](file://verilite-frontend/Cargo.toml#L1-L10)
- [parse.rs:1-14](file://verilite-frontend/src/parse.rs#L1-L14)
- [elaborate.rs:20-33](file://verilite-frontend/src/elaborate.rs#L20-L33)

**本节来源**
- [Cargo.toml:1-10](file://verilite-frontend/Cargo.toml#L1-L10)
- [parse.rs:1-14](file://verilite-frontend/src/parse.rs#L1-L14)

## 性能考量
- 词法器只切词，不做子集判断，把成本集中在一次线性扫描。
- 解析使用 `Vec<Token>` + `usize` 游标，空间接近 O(n)，时间主要花在 token 匹配和表达式递归上。
- 表达式按优先级爬升是线性扫描每个算符并递归构建二叉表达式树。
- `Source::locate` 和 `snippet` 通过预计算的 `line_starts` 做二分定位，避免每条诊断重新扫描全文。
- `prev_end` 配合 `Span::new(start, prev_end())` 避免重复字符串拷贝，只在必要处构造节点。

建议：
- 避免在解析过程中执行昂贵子串复制；尽量用 `Span` 传递位置。
- 表达式解析中优先复用已有 `Box` 包裹，以减少二次分配。
- 如需支持更多文件，把 `fixture` 加载改成延迟映射或按需缓存。

[本节为一般性指导，不涉及特定文件实现细节]

## 故障排查指南

| 现象 | 常见原因 | 排查步骤 |
|---|---|---|
| 词法报错 | 输入不是合法 Verilog | 查看 `DiagCode::ParseError` 的消息与行列位置；确认文本可读并含有效模块定义 |
| 报 `UnsupportedSyntax` | 使用了导入子集外的语法 | 对照诊断中的需求编号，改用 `assign`、`<=`、`?:` 或 `xnor` |
| `always` 中报阻塞赋值 | 用了 `=` 而不是 `<=` | 把时序更新改为非阻塞赋值；组合逻辑改用 `assign` |
| 模块体内报不允许的符号 | 把 `if` / `begin` 写在了模块顶层 | 把控制流移进 `always`；模块顶层只放声明、`assign`、实例 |
| 模块实例缺少实例名 | 写成 `mod (.a(x));` | 为模块实例增加实例名；门原语可省略实例名 |
| 拼接时报嵌套 | 写了 `{ {a, b}, c }` | 拆成一级拼接，或在上层直接写出最终目标 |
| 选择索引报错 | 用了 `+:` / `-:` | 改为 `a[i]` 或 `a[msb:lsb]` |
| 端口报三态或 `inout` | 输入中包含 `inout` | P0 不支持三态；改为 `input` / `output` |
| 测试断言“只有第一条错误” | 修改了错误收集逻辑 | 保持 `parse` 与 `elaborate` 只返回单条诊断 |

定位诊断的关键字段是 `message`、`severity`、`source.line`、`source.column` 以及 `source.file`。`span.rs` 保证 `locate` 永远不过界，因此行列错误多来自上游偏移传参不正确。

**本节来源**
- [parse.rs:21-56](file://verilite-frontend/src/parse.rs#L21-L56)
- [parse.rs:247-320](file://verilite-frontend/src/parse.rs#L247-L320)
- [parse_tests.rs:30-95](file://verilite-frontend/src/parse_tests.rs#L30-L95)
- [span.rs:41-73](file://verilite-frontend/src/span.rs#L41-L73)

## 结论
`verilite-frontend/src/parse.rs` 以最小假设把 Verilog 源码变成结构化 AST：词法器负责切词，解析器负责递归下降与优先级爬升，失败信息统一收敛为“第一条诊断”，并用 `ParseError` 与 `UnsupportedSyntax` 明确区分语法错误与子集限制。它对 ANSI 与非 ANSI 端口、端口初值、位宽表达式、拼接、位选与片选、时序体和表达式做了精确建模，同时在 AST 层刻意保留原文形状，把真正的语义工作留给 `elaborate`。测试通过 fixtures 与确定性断言持续验证语法树结构和错误诊断质量，构成从源码到语义处理的可靠前端。

[本节为总结性内容，不直接分析具体文件]