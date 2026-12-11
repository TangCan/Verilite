# 导入解析管线（Verilog → CircuitGraph）

<cite>
**本文档引用的文件**
- [verilite-frontend/src/lib.rs](file://verilite-frontend/src/lib.rs)
- [verilite-frontend/src/import.rs](file://verilite-frontend/src/import.rs)
- [verilite-frontend/src/lex.rs](file://verilite-frontend/src/lex.rs)
- [verilite-frontend/src/parse.rs](file://verilite-frontend/src/parse.rs)
- [verilite-frontend/src/ast.rs](file://verilite-frontend/src/ast.rs)
- [verilite-frontend/src/elaborate.rs](file://verilite-frontend/src/elaborate.rs)
- [verilite-frontend/src/span.rs](file://verilite-frontend/src/span.rs)
- [verilite-core/src/lib.rs](file://verilite-core/src/lib.rs)
- [verilite-core/src/project.rs](file://verilite-core/src/project.rs)
- [verilite-core/src/graph.rs](file://verilite-core/src/graph.rs)
- [verilite-core/src/validate.rs](file://verilite-core/src/validate.rs)
- [verilite-core/src/error.rs](file://verilite-core/src/error.rs)
- [verilite-core/src/lower.rs](file://verilite-core/src/lower.rs)
- [verilite-tests/tests/t2_07_import.rs](file://verilite-tests/tests/t2_07_import.rs)
- [verilite-tests/fixtures/verilog/V1_half_adder.v](file://verilite-tests/fixtures/verilog/V1_half_adder.v)
</cite>

## 目录

1. [引言](#引言)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能考量](#性能考量)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)

## 引言

本文面向首次接触 Verilite 的开发者，完整讲解 `.v` 源文件如何通过 `import()` 被转换为 `CircuitGraph`，并最终封装进 `LoadedProject`。这条「导入解析管线」是 Verilite 整个工具链的第一环：它把人类可读的 Verilog 子集翻译为内部图数据结构，后续所有能力——网表降级、仿真、GUI 画布渲染、波形导出——都建立在这张图之上。

管线整体由四个阶段构成：**词法** → **语法** → **展开** → **校验 + 布局**。每一阶段都有明确的输入输出类型与失败路径；失败时携带诊断信息，但不修改调用方的当前工程状态（需求 FR-VF-01）。

### 为什么对外只暴露一条入口

`verilite-frontend/src/lib.rs` 中显式注释了 P0 公共 API 设计约束：只有 `import` 与 `ImportError` 通过 `pub use` 暴露出去，而 `parse` / `elaborate` / `instance_paths` 以及五个内部模块（`ast`、`elaborate`、`lex`、`parse`、`span`）自 T2-07 起收口为 crate 内可见。这一收敛带来两个好处：

- **API 稳定性**：外部代码只能依赖 `import(&Path) -> Result<LoadedProject, ImportError>` 这唯一契约，内部解析细节可任意重构而不影响调用方。
- **职责清晰**：`t2_07_import.rs` 判据测试只走这条对外入口，因此它能验证跨 crate 的真实行为——例如 `check_all` 是否真的被接入、`Elaborate` 变体在何时被触发、文件名取路径末段等。

`import.rs` 中的 `ImportError` 枚举定义了导入失败的四种来源：`Io`（读文件失败）、`Parse`（语法阶段）、`Elaborate`（展开阶段）、`Validate`（校验阶段）。其中 `Io` 不自带诊断，由上层 app 按设计 §9.3「app 转换」转成一条 `Diagnostic`；其余三类自带原始诊断，app 直接汇入 `DiagnosticSink` 不做重复转换。

**本节引用来源**
- [verilite-frontend/src/lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [verilite-frontend/src/import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)
- [verilite-tests/tests/t2_07_import.rs:1-20](file://verilite-tests/tests/t2_07_import.rs#L1-L20)

## 项目结构

导入解析管线横跨两个 crate：`verilite-frontend` 负责前两个阶段（词法、语法），`verilite-core` 提供后两阶段的宿主数据模型（`Project` / `CircuitGraph` / `validate::check_all`）。两者之间以 `Span` 位置信息与 `Source` 全文作为桥梁。

```mermaid
graph TB
    subgraph "verilite-frontend"
        Lex["lex.rs<br/>词法器"]
        Parse["parse.rs<br/>递归下降解析"]
        Ast["ast.rs<br/>AST 节点定义"]
        Elab["elaborate.rs<br/>展开为 Project"]
        Span["span.rs<br/>Span / Source 定位"]
        Import["import.rs<br/>对外入口 import()"]
    end

    subgraph "verilite-core"
        Proj["project.rs<br/>Project / LoadedProject"]
        Graph["graph.rs<br/>CircuitGraph / NodeKind"]
        Valid["validate.rs<br/>check_all"]
        Error["error.rs<br/>LoadError / LowerError"]
        Lower["lower.rs<br/>lower_to_flat"]
    end

    App["应用层 (verilite-app)"]
    GUI["UI 画布渲染"]
    Sim["仿真内核"]

    Import --> Lex
    Import --> Parse
    Import --> Span
    Lex --> Ast
    Parse --> Ast
    Parse --> Span
    Ast --> Elab
    Span --> Elab
    Elab --> Proj
    Elab --> Graph
    Import --> Valid
    Valid --> Proj
    Import --> Proj
    Proj --> Lower
    Proj --> GUI
    Lower --> Sim
```

**图表来源**
- [verilite-frontend/src/import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)
- [verilite-frontend/src/lex.rs:1-200](file://verilite-frontend/src/lex.rs#L1-L200)
- [verilite-frontend/src/parse.rs:1-200](file://verilite-frontend/src/parse.rs#L1-L200)
- [verilite-frontend/src/elaborate.rs:1-200](file://verilite-frontend/src/elaborate.rs#L1-L200)
- [verilite-core/src/project.rs:1-80](file://verilite-core/src/project.rs#L1-L80)
- [verilite-core/src/lower.rs:1-80](file://verilite-core/src/lower.rs#L1-L80)

**本节引用来源**
- [verilite-frontend/src/lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [verilite-core/src/lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)

## 核心组件

### 入口函数 `import(path)`

`import.rs` 中的 `import` 是唯一对外公开的生产函数，其内部流程固定为五步：

1. **读文件**：`std::fs::read_to_string(path)`，失败返回 `ImportError::Io`。
2. **构造 Source**：文件名取路径末段（`path.file_name()`），与夹具判据使用的 `Source` 命名保持一致；若无法取末段则回退到 `path.display()`。
3. **解析**：`parse(&source)` 返回 `Ast`，失败包装为 `ImportError::Parse(Vec<Diagnostic>)`。
4. **异步复位检查**：`async_reset_diagnostic(&ast, &source)` 扫描 `always` 块，发现异步复位则提前返回 `ImportError::Validate`。
5. **展开 + 校验 + 布局**：`elaborate` 产出 `Project`，再经 `validate::check_all` 全量检查；若含 `Severity::Error` 即拒收。成功分支为每个图执行 `auto_layout` 并把布局位置写入 `graph.layout.positions`。

最后组装 `LoadedProject { project, diagnostics }` 返回。**布局只给成功产物写位置**，因为它是呈现层数据，不参与仿真语义（需求 FR-CG-08）。

| 阶段 | 失败分支 | 诊断来源 |
| --- | --- | --- |
| 读文件 | `ImportError::Io(std::io::Error)` | 无（由 app 转成一条 Diagnostic） |
| 解析 | `ImportError::Parse(Vec<Diagnostic>)` | `parse` 产生的第一条诊断 |
| 异步复位 | `ImportError::Validate(Vec<Diagnostic>)` | `async_reset_diagnostic` 单条 |
| 展开 | `ImportError::Elaborate(Vec<Diagnostic>)` | `elaborate` 产生的第一条诊断 |
| 校验 | `ImportError::Validate(Vec<Diagnostic>)` | `check_all` 返回的全量诊断 |

**本节引用来源**
- [verilite-frontend/src/import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)

### 词法阶段（`lex.rs`）

词法器承担「把源码切成带偏移 token」的职责，并**不负责判断子集合法性**。这是有意为之的设计：`case`、`/`、`&&`、`bufif1`、字符串、编译指令等合法 Verilog 同样产出 token，交由 `parse` 报 `UnsupportedSyntax`，语法本身不成立的才报 `ParseError`——两种码的分工见设计 §9.2。

关键类型包括：

- `Kw`：关键字枚举（`module`、`endmodule`、`input`、`output`、`wire`、`reg`、`parameter`、`assign`、`always`、`posedge`、`negedge`、`if`、`else`、`begin`、`end`，以及原语门 `and`/`nand`/`or`/`nor`/`xor`/`xnor`/`not`/`buf`），附带 `word()` 用于错误文案。
- `Base`：数字字面量底数（`Bin`/`Oct`/`Dec`/`Hex`），八进制不在子集内。
- `Num`：数字字面量，包含 `width`（`None` 表示无位宽十进制整数）、`base`、`digits`、`signed`。
- `Tok`：token 联合体，`Ident`、`Kw`、`Reserved`（子集外保留字）、`Num`、`P`（标点）、`Str`、`Directive`、`Eof`。
- `Token`：`(tok, span)` 对，span 绑定该 token 在源码中的区间。
- `LexFail`：失败描述 + 出错字节偏移。

常量表 `KEYWORDS` 和 `RESERVED` 分别维护「本导入器支持的关键字」与「合法但非导入子集的保留字」。

**本节引用来源**
- [verilite-frontend/src/lex.rs:1-200](file://verilite-frontend/src/lex.rs#L1-L200)

### 语法阶段（`parse.rs` + `ast.rs`）

解析器采用**手写递归下降 + 表达式优先级爬升**的方式实现，未引入 parser generator（设计 §14.2）。`Parser` 结构体持有源码指针、token 数组、当前位置 `pos` 与大括号嵌套深度 `brace_depth`（子集只允许一级拼接）。

`parse(source)` 的返回值是 `Result<Ast, Vec<Diagnostic>>`。失败时**只做第一条诊断**，不做错误恢复（需求 FR-VF-07），诊断携带文件、行、列与出错行原文。

AST 节点全部定义在 `ast.rs`，遵循「只做语法，不做语义」原则，因此保留源码形状而非求值结果：

- `Module`：模块声明，含端口列表、`param`、`net`、`assign`、`always`、`instance` 等项。
- `PortList`：`Ansi(Vec<PortDecl>)` 或 `Names(Vec<Ident>)`，区分 ANSI 与非 ANSI 端口形式。
- `PortDecl`：方向（`Dir.Input/Output`）、可选 `NetKind`（`Wire`/`Reg`）、可选 `Range`、名字、可选初值。
- `Range`：`[msb:lsb]`，两端均为 `Expr`，位宽求值留给 `elaborate`。
- `NetDecl` / `NamedNet`：线网声明，含 `init` 初值（需求 FR-VF-09）。
- `Assign`：组合赋值，`lhs` 可以是单个信号或一级拼接 `{a, b[3:0]}`。
- `Instance`：实例化，含调用者（门级原语或模块名）、`params`（实例参数覆盖，复用 `Conn` 类型）、`name`（可省略）、`conns`（连接，支持命名连接 `.a(expr)` 与位置连接）。
- `Always` / `AlwaysBody` / `AlwaysCond`：时序块，语法层仅记录边缘、时钟、可选异步复位与语句树。
- `Nba`：非阻塞赋值 `lhs <= rhs`。
- `Lhs` / `Sel` / `Expr`：左值选择与表达式树。

`Span` 在所有 AST 节点中被广泛使用，是诊断定位的唯一依据。

**本节引用来源**
- [verilite-frontend/src/parse.rs:1-200](file://verilite-frontend/src/parse.rs#L1-L200)
- [verilite-frontend/src/ast.rs:1-298](file://verilite-frontend/src/ast.rs#L1-L298)

### 展开阶段（`elaborate.rs`）

展开阶段把 AST 转换为 `Project`，即一组 `CircuitGraph`。其核心设计要点如下：

1. **ModKey 身份**：模块名 + 参数特化环境。默认实参的图名就是模块名，仅保存与默认值不同的参数。
2. **两遍建图**：第一遍按声明与语句记录驱动关系（每 bit 一组源），第二遍一次性解析待连端口。原因是 `assign` 与前向引用可以指向后文才声明驱动的线网，一遍建网会迫使源码按拓扑序书写。
3. **边界 PortKind 推断**：`always` 敏感列表中的信号 → Clock；`if (p) q <= 常量; else q <= d;` 的条件 → Reset；Output 由驱动它的边界 Input 纯直通传递。推断在整张图建完后一次定稿，故父图 `Submodule` 读取到的已是最终 kind。root 边界恒 Data，不参与推断。
4. **根节点特殊处理**：root 的保留名输入端口识别为 Clock/Reset/Enable **源节点**而不是边界，因为 root 边界恒 Data，时序语义只能通过源节点表达。
5. **位宽适配**：按需求插入 `Resize`——源窄于目标取 `ZeroExtend`，源宽于目标取 `Truncate`。P0 无 signed，永不取 `SignExtend`。
6. **`async_reset_diagnostic`**：在 `import` 中于 `elaborate` 之前调用，检测到异步复位即报 `ParamInvalid` 并拒收。
7. **`instance_paths`**：`#[cfg(test)]` 下的辅助函数，按 `Node.name` 链生成与 `lower_to_flat` 同口径的 `InstancePath`，由判据测试使用，生产侧暂无消费方。

`elaborate.rs` 中还有几个内部类型承载中间态：`Env`（参数求值表）、`Ep`（图内某端口的第 bit 位）、`Src`/`SrcRef`（一个 bit 的驱动源）、`Val`（表达式求值视图）、`Net`（线网 + 每 bit 驱动源列表 + 初值）、`Pending`（待连端口）、`PortInfo`、`BoundaryRef`、`KindUse`。

**本节引用来源**
- [verilite-frontend/src/elaborate.rs:1-200](file://verilite-frontend/src/elaborate.rs#L1-L200)

## 架构总览

下图展示从 `.v` 文件到 `LoadedProject` 的完整调用序列，以及各阶段的失败分流。

```mermaid
sequenceDiagram
    participant Caller as "调用方 (app)"
    participant Import as "import()"
    participant Lex as "lex::lex"
    participant Parse as "parse()"
    participant AsyncRst as "async_reset_diagnostic"
    participant Elab as "elaborate()"
    participant Validate as "validate::check_all"
    participant Layout as "auto_layout"
    participant Out as "LoadedProject"

    Caller->>Import: import(path)
    Import->>Import: fs::read_to_string
    Note over Import: 失败 => ImportError::Io
    Import->>Import: Source::new(name, text)
    Import->>Parse: parse(&source)
    Parse->>Lex: lex(&source.text)
    Lex-->>Parse: Vec<Token>
    Note over Parse: 失败 => ImportError::Parse(第一条诊断)
    Parse-->>Import: Ast
    Import->>AsyncRst: async_reset_diagnostic(&ast, &source)
    AsyncRst-->>Import: Option<Diagnostic>
    Note over Import: 有异步复位 => ImportError::Validate
    Import->>Elab: elaborate(&ast, &source)
    Elab-->>Import: Project
    Note over Import: 失败 => ImportError::Elaborate(第一条诊断)
    Import->>Validate: check_all(&project)
    Validate-->>Import: Vec<Diagnostic>
    Note over Import: 含 Severity::Error => ImportError::Validate
    Import->>Layout: auto_layout(graph) for each graph
    Layout-->>Import: positions
    Import->>Out: LoadedProject{project, diagnostics}
    Out-->>Caller: Ok(LoadedProject)
```

**图表来源**
- [verilite-frontend/src/import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)
- [verilite-frontend/src/parse.rs:1-200](file://verilite-frontend/src/parse.rs#L1-L200)
- [verilite-frontend/src/elaborate.rs:1-200](file://verilite-frontend/src/elaborate.rs#L1-L200)
- [verilite-core/src/validate.rs:1-60](file://verilite-core/src/validate.rs#L1-L60)

## 详细组件分析

### 组件一：词法器（lex.rs）

词法器是管线的起点。它的输入是 `&str`，输出是 `Vec<Token>`，失败返回 `LexFail`（含 `desc` 与 `offset`）。所有关键字与保留字都由常量表维护，便于扩展与维护。

```mermaid
flowchart TD
    Start(["lex(text)"]) --> Init["初始化游标 pos=0"]
    Init --> Loop{"pos < len?"}
    Loop -->|否| EmitEof["产生 Eof Token"]
    EmitEof --> End(["返回 Vec<Token>"])
    Loop -->|是| Match["匹配字符类别"]
    Match --> Ident{"标识符?"}
    Match --> Num{"数字字面量?"}
    Match --> Kw{"关键字表?"}
    Match --> Reserved{"保留字表?"}
    Match --> Op{"操作符/标点?"}
    Match --> Str{"字符串?"}
    Match --> Dir{"编译指令?"}
    Match --> Err["记录 LexFail(offset)"]

    Ident --> AddToTable["查 KEYWORDS / RESERVED"]
    AddToTable --> EmitTok["产 Token(tok, span)"]
    Num --> EmitTok
    Op --> EmitTok
    Str --> EmitTok
    Dir --> EmitTok
    KeywordMatch{"命中关键字?"}
    ReservedMatch{"命中保留字?"}
    KeywordMatch -->|是| EmitTok
    KeywordMatch -->|否| ReservedMatch
    ReservedMatch -->|是| EmitTok
    ReservedMatch -->|否| BadChar["报未识别字符错误"]

    EmitTok --> Advance["pos += token.len"]
    Advance --> Loop
    Err --> End
    BadChar --> End
```

**图表来源**
- [verilite-frontend/src/lex.rs:1-200](file://verilite-frontend/src/lex.rs#L1-L200)

**本节引用来源**
- [verilite-frontend/src/lex.rs:1-200](file://verilite-frontend/src/lex.rs#L1-L200)

### 组件二：解析器（parse.rs）

解析器是手写递归下降的实现。`Parser` 结构体维护游标与上下文，并提供 `peek` / `bump` / `expect_kw` / `ident` 等原子操作。每条解析失败路径都会构造 `Fail`，再由 `into_diag` 把偏移还原为行列坐标并拼接源码片段。

```mermaid
classDiagram
    class Parser {
        +source: &Source
        +toks: Vec~Token~
        +pos: usize
        +brace_depth: usize
        +peek() Tok
        +bump() Tok
        +expect_kw(Kw) PResult~Span~
        +ident() PResult~Ident~
        +unexpected(expected) Fail
        +file() PResult~Ast~
    }

    class Fail {
        +desc: String
        +offset: usize
        +code: DiagCode
        +at(code, desc, offset) Fail
        +into_diag(Source) Diagnostic
    }

    class Source {
        +file: String
        +text: String
        +line_starts: Vec~usize~
        +locate(offset) SourceLoc
        +snippet(offset) &str
    }

    Parser --> Source : "读取位置信息"
    Fail --> Source : "定位行列"
```

**图表来源**
- [verilite-frontend/src/parse.rs:1-200](file://verilite-frontend/src/parse.rs#L1-L200)
- [verilite-frontend/src/span.rs:1-73](file://verilite-frontend/src/span.rs#L1-L73)

**本节引用来源**
- [verilite-frontend/src/parse.rs:1-200](file://verilite-frontend/src/parse.rs#L1-L200)

### 组件三：AST 节点（ast.rs）

AST 的节点设计强调「保留源码形状」，因此位宽、端口方向合并、`Resize` 插入、DFF 归一化、PortKind 推断全部留在 `elaborate`。这种分层使得解析期只做语法判定，语义问题统一交给下游。

```mermaid
classDiagram
    class Ast {
        +file: String
        +modules: Vec~Module~
    }
    class Module {
        +port_list: PortList
        +items: Vec~Item~
        +param_list: Vec~ParamDecl~
    }
    class PortList {
        <<union>>
        Ansi(Vec~PortDecl~)
        Names(Vec~Ident~)
    }
    class PortDecl {
        +dir: Dir
        +kind: Option~NetKind~
        +range: Option~Range~
        +name: Ident
        +init: Option~Expr~
        +span: Span
    }
    class NetDecl {
        +kind: NetKind
        +nets: Vec~NamedNet~
        +span: Span
    }
    class Assign {
        +lhs: Lhs
        +rhs: Expr
        +span: Span
    }
    class Instance {
        +callee: Callee
        +params: Vec~Conn~
        +name: Option~Ident~
        +conns: Vec~Conn~
        +span: Span
    }
    class Always {
        +edge: Edge
        +clock: Ident
        +async_reset: Option~Ident~
        +body: AlwaysBody
    }
    class AlwaysBody {
        <<union>>
        Plain(Nba)
        Cond(AlwaysCond)
    }
    class Nba {
        +lhs: Lhs
        +rhs: Expr
        +span: Span
    }
    class Lhs {
        <<union>>
        One(Lvalue)
        Concat(items, span)
    }
    class Expr {
        <<union>>
        Ident(Ident)
        Num(Num)
        BinOp(...)
        UnOp(...)
        Sel(...)
        Gate(...)
    }

    Ast --> Module
    Module --> PortList
    Module --> NetDecl
    Module --> Assign
    Module --> Instance
    Module --> Always
    Always --> AlwaysBody
    AlwaysBody --> Nba
    AlwaysBody --> AlwaysCond
    Assign --> Lhs
    Assign --> Expr
    Instance --> Callee
    Instance --> Conn
    Callee --> GateKind
    Callee --> Ident
    Expr --> Num
```

**图表来源**
- [verilite-frontend/src/ast.rs:1-298](file://verilite-frontend/src/ast.rs#L1-L298)

**本节引用来源**
- [verilite-frontend/src/ast.rs:1-298](file://verilite-frontend/src/ast.rs#L1-L298)

### 组件四：展开器（elaborate.rs）

展开阶段是管线中最复杂的环节。它把 AST 逐层构建为 `CircuitGraph`，并处理多实例、位宽适配与时序归一化。

```mermaid
flowchart TD
    Start(["elaborate(ast, source)"]) --> NewCtx["Ctx::new(ast, source)"]
    NewCtx --> Build["两遍建图"]
    Build --> Pass1["第一遍：记录驱动关系<br/>（assign / always / 实例 / net 声明）"]
    Pass1 --> Pass2["第二遍：解析待连端口"]
    Pass2 --> Inference["PortKind 推断"]
    Inference --> Resize["插入 Resize 做位宽适配"]
    Resize --> DffNorm["DFF 归一化"]
    DffNorm --> ModKey["按 ModKey 合并同环境实例"]
    ModKey --> Return(["返回 Project"])

    SubStart(["elaborate 失败"]) --> FirstDiag["提取第一条诊断"]
    FirstDiag --> ReturnErr(["Err(Vec<Diagnostic>)"])
```

**图表来源**
- [verilite-frontend/src/elaborate.rs:1-200](file://verilite-frontend/src/elaborate.rs#L1-L200)

**本节引用来源**
- [verilite-frontend/src/elaborate.rs:1-200](file://verilite-frontend/src/elaborate.rs#L1-L200)

### 组件五：校验与布局（validate.rs + import.rs）

`validate::check_all` 遍历每张图执行 `check_graph`，再以 `check_project` 收尾。它**不判定成败**，仅收集诊断；`check` 是其 Error 过滤包装。`import` 中对其返回值的判定方式是「若含任何 `Severity::Error` 即拒收」。

`check_root_boundary` 是保留名校验的核心：当 root 边界节点使用保留名（如 `clk`、`rst`、`en`）时报错。T2-07 验收特别断言了这一点——无驱动的 `output clk` 走 `Elaborate`（展开期先撞「无驱动却被读取」），只有被驱动时才轮到 `Validate`。

```mermaid
stateDiagram-v2
    [*] --> ReadFile
    ReadFile --> Parse : "读文件成功"
    ReadFile --> IoErr : "IO 失败"
    Parse --> CheckAsync : "解析成功"
    Parse --> ParseErr : "解析失败"
    CheckAsync --> Elaborate : "无异步复位"
    CheckAsync --> ValidateErr : "检测到异步复位"
    Elaborate --> ValidateAll : "展开成功"
    Elaborate --> ElaborateErr : "展开失败"
    ValidateAll --> Layout : "无 Error"
    ValidateAll --> ValidateErr : "存在 Error"
    Layout --> Success : "完成"
    IoErr --> [*]
    ParseErr --> [*]
    ElaborateErr --> [*]
    ValidateErr --> [*]
    Success --> [*]
```

**图表来源**
- [verilite-frontend/src/import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)
- [verilite-core/src/validate.rs:1-60](file://verilite-core/src/validate.rs#L1-L60)

**本节引用来源**
- [verilite-core/src/validate.rs:1-150](file://verilite-core/src/validate.rs#L1-L150)

## 依赖关系分析

管线中各 crate 之间的依赖是单向的：前端 → core，core 不被前端反向依赖。`verilite-frontend` 依赖 `verilite-core` 的 `CircuitGraph`、`Project`、`AutoLayout`、`validate`、`diag`、`naming` 等；`verilite-core` 自身独立，只依赖标准库与小向量。

```mermaid
graph LR
    Frontend["verilite-frontend"]
    Core["verilite-core"]
    Tests["verilite-tests"]
    App["verilite-app"]

    Frontend --> Core
    Tests --> Frontend
    Tests --> Core
    App --> Core
    App --> Frontend
```

**图表来源**
- [verilite-core/src/lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)
- [verilite-frontend/src/lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)

### 错误模型对比

三种错误类型分工明确，理解它们的区别对排查问题至关重要：

| 类型 | 定义位置 | 含义 | 典型来源 |
| --- | --- | --- | --- |
| `ImportError` | `verilite-frontend/src/import.rs` | 导入管线失败分类 | `Io` / `Parse` / `Elaborate` / `Validate` |
| `LoadError` | `verilite-core/src/error.rs` | 工程加载失败 | JSON 解析失败、版本不匹配、`check_all` 含 Error |
| `LowerError` | `verilite-core/src/error.rs` | 网表降级失败 | 未知图、层次成环、无效图 |

`LoadError::InvalidProject` 仅在含 `Severity::Error` 时返回，并携带全量诊断；`LowerError::CycleDetected` 报告子图层次环。

**本节引用来源**
- [verilite-core/src/error.rs:1-40](file://verilite-core/src/error.rs#L1-L40)
- [verilite-core/src/project.rs:1-80](file://verilite-core/src/project.rs#L1-L80)

## 性能考量

导入解析管线有几个值得关注的性能特征：

1. **行首偏移预计算**：`Source::new` 在一次遍历中构建 `line_starts`，使 `locate` 与 `snippet` 都能用二分查找 O(log n) 定位行列，避免每条诊断重新扫全文。
2. **失败只取第一条**：`parse` 与 `elaborate` 均返回 `Vec<Diagnostic>` 但约定只取首条，降低单次失败的诊断收集开销。
3. **两遍建图换空间**：展开阶段的两遍策略避免了源码必须按拓扑序书写的限制，代价是额外的中间存储。
4. **ModKey 去重**：同一环境下多个实例共用子图，避免重复构建。
5. **批量布局**：`auto_layout` 只在成功路径对所有图执行一次，且只写布局位置，不影响仿真语义。

[本节不提供具体文件分析，属于通用性能指导]

## 故障排查指南

### 如何用 span 定位错误

所有诊断最终都来自 `Source`。`Span` 保存 `[start, end)` 字节区间，`Source::locate(offset)` 将其转为 `(file, line, column)`，`Source::snippet(offset)` 取出所在行原文（已去除行尾空白）。诊断消息通常形如「描述（文件:行:列）」，并附带源码片段。

排查步骤：

1. 看到 `ImportError::Parse` 或 `ImportError::Elaborate` 后，取出诊断的 `source` 字段。
2. 检查 `loc.line` 与 `loc.column` 是否指向你怀疑的位置。
3. 注意 `diagnostics_of` 只取 `Parse` / `Elaborate` / `Validate` 三者的诊断向量，`Io` 分支为空。
4. 文件名来自路径末段，若显示为绝对路径说明路径构造异常。

**本节引用来源**
- [verilite-frontend/src/span.rs:1-73](file://verilite-frontend/src/span.rs#L1-L73)
- [verilite-frontend/src/parse.rs:1-200](file://verilite-frontend/src/parse.rs#L1-L200)
- [verilite-tests/tests/t2_07_import.rs:1-200](file://verilite-tests/tests/t2_07_import.rs#L1-L200)

### 为何 parse 成功但 elaborate 失败

这是一个很常见的困惑。原因在于两个阶段的职责划分：

- `parse` **只做语法判定**，不涉及位宽、参数求值、端口方向合并、`Resize` 插入、DFF 归一化、PortKind 推断。
- `elaborate` 才做语义工作。因此一段语法合法但不符合导入子集语义的代码会通过 `parse`，在 `elaborate` 抛出错误。

典型场景：
- **未声明信号**：`assign` 引用了既不是端口也不是 `wire`/`reg` 的信号，展开期找不到驱动。
- **端口宽度不匹配**：实例连接时位宽不一致，展开期需插入 `Resize`，若上下文位宽不可解则失败。
- **输出无驱动**：`output` 未被任何语句驱动，展开期先报「无驱动却被读取」。
- **异步复位**：`always @(... or posedge ...)` 在 P0 导入中未交付，被 `async_reset_diagnostic` 提前拒收。

**本节引用来源**
- [verilite-frontend/src/parse.rs:1-200](file://verilite-frontend/src/parse.rs#L1-L200)
- [verilite-frontend/src/elaborate.rs:1-200](file://verilite-frontend/src/elaborate.rs#L1-L200)
- [verilite-frontend/src/import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)

### 常见错误对照表

| 错误现象 | 可能分支 | 常见原因 |
| --- | --- | --- |
| 文件不存在 | `ImportError::Io` | 路径错误或并发测试覆盖临时文件 |
| 期望逗号却得到其他 | `ImportError::Parse` | 语法非法，解析停在第一条错误 |
| 无驱动却被读取 | `ImportError::Elaborate` | 展开期发现端口未被驱动 |
| root boundary uses a reserved name | `ImportError::Validate` | root 端口使用了 `clk`/`rst`/`en` 等保留名 |
| 子图层次成环 | `LowerError::CycleDetected` | `lower_to_flat` 检测不到 DAG |
| 多驱动 | 成功，但 `diagnostics` 含 `MultiDriver` Warning | 同一 wire 多赋值，属 Warning 不拒收 |

**本节引用来源**
- [verilite-tests/tests/t2_07_import.rs:1-200](file://verilite-tests/tests/t2_07_import.rs#L1-L200)
- [verilite-core/src/error.rs:1-40](file://verilite-core/src/error.rs#L1-L40)

### 完整示例：从 .v 到 LoadedProject

以 `V1_half_adder.v` 为例，该夹具包含两级模块引用：顶层 `v1_half_adder` 调用子模块 `v1_nand_cell`。管线路径如下：

```mermaid
flowchart LR
    V1["V1_half_adder.v"]
    V1 --> Import1["import() 读文件"]
    Import1 --> Lex1["lex: 切分 module/port/wire/nand/not/assign"]
    Lex1 --> Parse1["parse: 生成 Ast"]
    Parse1 --> Elab1["elaborate: 解析 v1_nand_cell 与 v1_half_adder"]
    Elab1 --> Val1["check_all: 未发现 Error"]
    Val1 --> Layout1["auto_layout: 分配位置"]
    Layout1 --> Out1["LoadedProject"]
```

**图表来源**
- [verilite-tests/fixtures/verilog/V1_half_adder.v:1-32](file://verilite-tests/fixtures/verilog/V1_half_adder.v#L1-L32)
- [verilite-frontend/src/import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)

**本节引用来源**
- [verilite-tests/fixtures/verilog/V1_half_adder.v:1-32](file://verilite-tests/fixtures/verilog/V1_half_adder.v#L1-L32)

### 与 lower_to_flat 降级链路及 GUI 画布渲染的关系

`LoadedProject` 是管线成功终点，但它不是终点之后的唯一消费者：

- **降级链路**：`verilite-core/src/lower.rs` 的 `lower_to_flat(project, root)` 接受 `Project` 做深度优先展开，产出仿真内核所需的 `FlatNetlist`。它复用 `Node.name` 链构造 `InstancePath`，与 `Project::resolve_path` 同域，因此刺激配置能按路径回填。层级成环会报 `LowerError::CycleDetected`，不会产出半截网表。
- **GUI 画布渲染**：`verilite-app/src/ui/canvas.rs` 基于 `CircuitGraph` 上的节点与连线进行绘制，节点位置来自 `graph.layout.positions`（由 `auto_layout` 填充）。`verilite-core/src/layout.rs` 的 `auto_layout` 正是由 `import` 在成功分支调用。

因此管线与后续链路的关系是：`import` → `Project` + `CircuitGraph`（含布局）→ 既可走 `lower_to_flat` 入仿真，也可直接喂给 UI 画布。

**本节引用来源**
- [verilite-core/src/lower.rs:1-80](file://verilite-core/src/lower.rs#L1-L80)
- [verilite-core/src/project.rs:1-80](file://verilite-core/src/project.rs#L1-L80)

## 结论

导入解析管线通过四段式流水线完成了从 Verilog 文本到可运行电路图的翻译：

- **词法阶段**切分出带 span 的 token，不判断子集合法性，把语义责任交给解析期。
- **语法阶段**用递归下降构建 AST，严格只做语法判定，保留源码形状。
- **展开阶段**把 AST 转换为 `Project`，处理实例解析、端口连接、信号命名、`Resize` 插入、DFF 归一化与 `PortKind` 推断。
- **校验 + 布局**确保图满足不变量，并给成功产物填充布局位置。

对外仅暴露 `import` 与 `ImportError`，`parse` / `elaborate` / `instance_paths` 自 T2-07 起收口为 crate 内可见，这一设计收敛了 P0 公共 API。`T2-07` 判据测试只走对外入口，覆盖了「`LoadedProject.diagnostics` 与 `check_all` 逐条相等」「干净样例为空集」「四类失败各归一类变体」「root 边界保留名校验落在 Validate」等四点。

理解 `ImportError` / `LoadError` / `LowerError` 的区别，以及「parse 成功但 elaborate 失败」的原因，是排查导入问题的关键。`Span` 提供的行列定位与源码片段是诊断输出的统一基础，配合 `verilite-tests/tests/t2_07_import.rs` 中的夹具测试，能快速定位到具体文件中出错的字符位置。

[本节为总结性内容，不引用具体文件]