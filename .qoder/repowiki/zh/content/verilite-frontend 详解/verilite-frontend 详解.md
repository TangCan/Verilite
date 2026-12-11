# verilite-frontend 详解

<cite>
**本文档引用的文件**
- [lib.rs](file://verilite-frontend/src/lib.rs)
- [import.rs](file://verilite-frontend/src/import.rs)
- [lex.rs](file://verilite-frontend/src/lex.rs)
- [parse.rs](file://verilite-frontend/src/parse.rs)
- [ast.rs](file://verilite-frontend/src/ast.rs)
- [elaborate.rs](file://verilite-frontend/src/elaborate.rs)
- [span.rs](file://verilite-frontend/src/span.rs)
- [parse_tests.rs](file://verilite-frontend/src/parse_tests.rs)
- [elaborate_tests.rs](file://verilite-frontend/src/elaborate_tests.rs)
- [Cargo.toml](file://verilite-frontend/Cargo.toml)
- [V1_half_adder.v](file://verilite-tests/fixtures/verilog/V1_half_adder.v)
- [fixture.rs](file://verilite-tests/src/fixture.rs)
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
10. [附录：从 Verilog 到 CircuitGraph 的端到端流程](#附录从-verilog-到-circuitgraph-的端到端流程)

## 引言

`verilite-frontend` 是 Verilite 工具的 Verilog 前端。它把一份 `.v` 源文本转换为 `CircuitGraph`，并最终打包为 `verilite-core::LoadedProject`。整个前端的职责边界非常清晰：**只做语法解析、语义展开和图构建，不做运行时仿真**。运行时行为由 `verilite-sim` 负责；导入阶段的任务是把“源代码”翻译为“可被验证、布局与仿真的电路图”。

前端对外只暴露一个主要入口函数 `import()`（设计 §5.2 / §6.4）：调用方传入路径或源文本，返回成功时携带已展开的 Project，失败时返回 `ImportError`，错误分类包含读取、解析、展开和校验四类来源。该函数还负责调用 `check_all` 并执行自动布局，但布局数据仅用于呈现层，不参与仿真语义。

## 项目结构

`verilite-frontend` 采用“单 crate + 按编译期职责分模块”的组织方式。`Cargo.toml` 声明了对 `verilite-core` 与 `thiserror` 的依赖，crate 描述明确它是“Verilog 解析并映射到 CircuitGraph”的前端包。

| 模块 | 职责 | 对外可见性 |
|---|---|---|
| `lib.rs` | 收口内部模块，只导出 `import`、`ImportError` 与 `LoadedProject` | `pub` |
| `lex.rs` | Token 划分、关键字识别、保留字区分 | 模块级 |
| `span.rs` | Span、Source、行号定位 | 模块级 |
| `ast.rs` | AST 类型定义：模块、端口、实例、语句、表达式等 | 模块级 |
| `parse.rs` | 递归下降解析，构造 AST，产生诊断 | 模块级 |
| `elaborate.rs` | AST → Project，处理参数替换、子模块实例、位宽适配、PortKind 推断 | 模块级 |
| `import.rs` | 文件读取 → parse → elaborate → check_all → 自动布局 | `pub` |
| `parse_tests.rs` | T2-02 判据：解析成功案例、错误诊断位置 | `#[cfg(test)]` |
| `elaborate_tests.rs` | T2-03 ~ T2-06 判据：展开、实例路径、源节点、Resize、固定点夹具 | `#[cfg(test)]` |

```mermaid
graph TB
    subgraph "verilite-frontend"
        Import["import()"]
        Parse["parse()"]
        Lex["lex()"]
        Ast["ast 类型定义"]
        Elaborate["elaborate()"]
        Span["Span 与 Source"]
    end

    subgraph "verilite-core"
        Graph["CircuitGraph"]
        Project["Project"]
        Diagnostic["Diagnostic"]
    end

    Sub <- Span
    Tok <- Lex
    Par <- Parse
    AstMod <- Ast
    Elab <- Elaborate
    Imp <- Import

    Imp --> Parse
    Imp --> Elaborate
    Parse --> Lex
    Parse --> Ast
    Elaborate --> Ast
    Elaborate --> Span
    Elaborate --> Graph
    Import --> Project
    Import --> Diagnostic
```

**图表来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)
- [parse.rs:1-40](file://verilite-frontend/src/parse.rs#L1-L40)
- [lex.rs:1-30](file://verilite-frontend/src/lex.rs#L1-L30)
- [ast.rs:1-20](file://verilite-frontend/src/ast.rs#L1-L20)
- [elaborate.rs:1-35](file://verilite-frontend/src/elaborate.rs#L1-L35)
- [span.rs:1-15](file://verilite-frontend/src/span.rs#L1-L15)

**章节来源**
- [Cargo.toml:1-10](file://verilite-frontend/Cargo.toml#L1-L10)
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)

## 核心组件

### 词法器：Token 划分与关键字识别

`lex.rs` 是整条解析链的第一环。它的职责是“把源码切成带偏移量的 Token”，并不判断这些 Token 是否属于本项目的 Verilog 导入子集。因此，`case`、`&&`、`bufif1`、字符串、编译指令等合法 Verilog 词汇依然会被切出对应 Token，再由 `parse` 报告 `UnsupportedSyntax`。这一分工在设计文档 §9.2 中明确说明：子集外语法用 `UnsupportedSyntax`，语法本身不成立用 `ParseError`。

词法器输出的关键抽象如下：

| 类型 | 含义 |
|---|---|
| `Tok` | 词法单元，包括标识符、关键字、保留字、数字、标点、字符串、编译指令与 EOF |
| `Num` | 带可选位宽的数字字面量，记录进制、去掉下划线的数字串、`s` 标志 |
| `Base` | `Bin`、`Oct`、`Dec`、`Hex` 四种底数 |
| `Kw` | 导入子集支持的关键字枚举 |
| `Token` | `Tok` + `Span` |
| `LexFail` | 词法失败：描述 + 出错字节偏移 |

子集内关键字集中在 `KEYWORDS` 表与 `Kw::word()` 中，涵盖模块定义、方向、网络类型、`parameter`、`assign`、`always`、边沿触发关键字、控制流原语与门级原语。子集外的 IEEE 保留字集中在 `RESERVED` 表中，这类词会走 `Tok::Reserved`，从而让解析器能生成带原始词形的诊断。

词法器对数字字面量的要求来自需求 §4.6.4：当前版本接受 `N'bX`、`N'hX`、`N'dX`，八进制不在子集内，`signed` 也将在解析阶段拒绝。这种“词法宽容、解析拒绝”的策略，使测试断言可以检查“报错消息是否正确出现在某个 token 处”，而无需在词法层维护完整的保留字集合。

**章节来源**
- [lex.rs:1-30](file://verilite-frontend/src/lex.rs#L1-L30)
- [lex.rs:31-80](file://verilite-frontend/src/lex.rs#L31-L80)
- [lex.rs:81-150](file://verilite-frontend/src/lex.rs#L81-L150)

### 抽象语法树：AST 类型定义

`ast.rs` 只承担语法结构，不负责任何语义求值。它刻意保留源码形状，例如 `[W-1:0]` 存成 `Range { msb, lsb }` 两个表达式，而非立即计算为整数。这样 `elaborate` 才能在同一份结构上做位宽推导、参数求值和 Resize 插入。

主要语法实体可以分为五组：

1. **模块顶层**：`Ast`（含文件名与模块列表）、`Module`（名称、参数、端口列表、声明项、区间）。
2. **端口与连线声明**：`PortList`（ANSI / 非 ANSI 两种形式）、`PortDecl`、`Dir`、`NetKind`、`NetDecl`、`NamedNet`、`ParamDecl`、`Range`。
3. **赋值与 always**：`Assign`、`Lhs`、`Lvalue`、`Sel`、`Nba`、`Always`、`AlwaysBody`、`AlwaysCond`。
4. **实例化**：`Instance`、`Callee`（门级原语或模块名）、`Conn`（位置式或命名式连接）、`GateKind`。
5. **表达式**：`Expr`，覆盖常量、标识符、索引选择、一级拼接、一元运算、二元运算和三目运算。

其中 `Expr::span()` 统一返回所在 span，这让诊断可以把错误锚定回源码某段区间。`Conn` 同时服务于“实例参数覆盖”和“端口连接”，因为两者的语法形态一致；门级原语的实例名可以为 `None`，对应 `and (w, a, b);` 这类写法。`PortList::Names` 与非 ANSI 模块体中的 `input`/`output` 声明共同构成非 ANSI 端口的方向信息来源。

**章节来源**
- [ast.rs:1-20](file://verilite-frontend/src/ast.rs#L1-L20)
- [ast.rs:21-100](file://verilite-frontend/src/ast.rs#L21-L100)
- [ast.rs:101-200](file://verilite-frontend/src/ast.rs#L101-L200)
- [ast.rs:201-298](file://verilite-frontend/src/ast.rs#L201-L298)

### 语法分析：递归下降解析

`parse.rs` 使用手写递归下降 + 表达式优先级爬升实现语法分析。它不依赖 parser generator，这与设计 §14.2 的方案一致。解析过程分为三步：

1. 调用 `lex::lex` 得到完整 token 序列。
2. 初始化 `Parser`，包含 source 引用、token 列表、游标 `pos`、以及 `{}` 嵌套深度。
3. 解析 `file()`，最终产出 `Ast`。

`parse()` 失败时返回**第一条**诊断，不做错误恢复，定位信息通过 `Fail::into_diag` 写入 `SourceLoc`，消息中附带文件、行、列以及出错行原文片段。P0 的这一设计简化了测试断言：诊断数量、严重性与行列均可精确断言。

解析器的核心操作包括 `peek`、`bump`、`expect_kw`、`ident`、`is_p`、`eat_p`、`unexpected` 等辅助方法。它们把常见消费模式抽取为工具函数，降低文法规则的实现噪音。当前模块内的 `{}` 深度限制源于需求 §4.6.4 对“一级拼接”的限定。

语法层面支持的关键规则包括：

| 语法元素 | AST 表示 |
|---|---|
| `module ... endmodule` | `Module` |
| ANSI 端口 | `PortList::Ansi` |
| 非 ANSI 端口 | `PortList::Names` |
| `wire` / `reg` 线网 | `NetDecl` |
| `parameter` / `localparam` | `ParamDecl` |
| `assign lhs = rhs;` | `Assign` |
| `inst_name gate(a, b);` | `Instance`，`Callee::Gate` |
| `sub_inst(.port(expr));` | `Instance`，`Callee::Module` |
| `always @(posedge clk)` | `Always` + `AlwaysBody` |
| 阻塞或非阻塞赋值 | `Nba`、`Lhs`、`Sel` |
| 组合表达式 | `Expr` |

**章节来源**
- [parse.rs:1-40](file://verilite-frontend/src/parse.rs#L1-L40)
- [parse.rs:41-140](file://verilite-frontend/src/parse.rs#L41-L140)
- [parse.rs:141-200](file://verilite-frontend/src/parse.rs#L141-L200)

### 展开阶段：AST 转 CircuitGraph

`elaborate.rs` 是最复杂的模块，完成 AST → `Project` 的全部转换。它的设计要点如下：

1. **每模块一张图**：一个模块实例化环境由 `ModKey` 标识，键为模块名加上与默认值不同的参数特化。同一环境的多个实例复用同一张子图。
2. **两遍建图**：第一遍收集驱动关系，第二遍一次性解析所有待连端口。原因是 `assign` 与实例可能前向引用后文声明的信号，无法强制源码拓扑排序。
3. **root 保留名输入端口识别**：按照 FR-VF-11，根模块的 `clock`、`reset`、`enable` 不被当作普通边界，而是转为 Clock / Reset / Enable **源节点**。
4. **端口 Kind 推断**：`always` 敏感列表 → Clock；条件分支常数比较 → Reset；Output 若由纯直通 Input 驱动 → 继承其 PortKind。
5. **位宽适配**：窄→宽插 `ZeroExtend`，宽→窄插 `Truncate`。无符号 P0 不插入 `SignExtend`。
6. **DFF 归一化**：将不同形式的 `always` 时序逻辑归一化为统一的 DFF 节点。
7. **异步复位拒收**：`async_reset_diagnostic` 检测并报告 P0 未交付的异步复位形式。
8. **展开入口**：`elaborate(ast, source) -> Result<Project, Vec<Diagnostic>>`，失败只带第一条诊断。

展开过程中还维护若干内部结构：`Ctx`（上下文）、`Env`（参数环境）、`Val`（表达式求值视图）、`Src` / `SrcRef`（bit 级驱动源）、`Net`（线网 + 多驱动列表 + 初始值）、`Pending`（待连端口）、`BoundaryRef`（边界引用）等。这些结构共同保证“bit 精度的驱动追踪”和“多驱动 Warning 交由 validate 上报”。

`instance_paths()` 是一个测试可用出口：按 `Node.name` 链递归列出 root 下的全部子模块实例及其目标图 ID，用于测试断言层次结构的拓扑。

**章节来源**
- [elaborate.rs:1-35](file://verilite-frontend/src/elaborate.rs#L1-L35)
- [elaborate.rs:36-100](file://verilite-frontend/src/elaborate.rs#L36-L100)
- [elaborate.rs:101-200](file://verilite-frontend/src/elaborate.rs#L101-L200)

### 位置信息与诊断：Span 与 Source

`span.rs` 提供源码位置能力，满足需求 FR-VF-05（保留源码位置）和 FR-VF-07（文件 / 行 / 列）。它把“字节偏移”作为解析期的唯一权威坐标，行号和列号则延迟到生成诊断时计算，避免每条错误都重新扫描全文。

| 类型 | 作用 |
|---|---|
| `Span` | `[start, end)` 字节区间 |
| `Source` | 文件名 + 全文 + 预先计算的行首偏移向量 |
| `Source::new` | 构造时遍历一次全文，收集 `\n` 后的偏移 |
| `Source::locate` | 把字节偏移转为 1 基的行与列 |
| `Source::snippet` | 返回该偏移所在行的去尾空白原文，供诊断上下文展示 |

`locate` 与 `snippet` 都用二分查找在 `line_starts` 中定位行号，再把区间截取出来做字符计数。越界偏移会被钳制到文末，因此“永远不会因定位抛错”。这是把定位成本前置、诊断成本保持 O(1 log N) 的关键设计。

**章节来源**
- [span.rs:1-73](file://verilite-frontend/src/span.rs#L1-L73)

### 导入入口：import() 调用契约

`import.rs` 是前端面向调用方的主入口。其典型流程为：

1. 用 `std::fs::read_to_string` 读取路径。
2. 取文件名末段作为 `Source` 的名称，使夹具诊断命名与预期一致。
3. 调用 `parse(&source)`。
4. 先做一次静态检查：若有 `async_reset_diagnostic`，直接返回校验类失败。
5. 调用 `elaborate(&ast, &source)`。
6. 调用 `validate::check_all(&project)`。
7. 若存在 `Severity::Error`，返回 `ImportError::Validate`。
8. 否则对每张图运行 `auto_layout`，把位置写入 `graph.layout.positions`。
9. 返回 `LoadedProject { project, diagnostics }`。

失败侧通过 `ImportError` 四分支表达：

| 分支 | 内容 |
|---|---|
| `Io` | `std::io::Error`，不带诊断，由 app 按设计 §9.3 转换 |
| `Parse` | `Vec<Diagnostic>`，来自 `parse` |
| `Elaborate` | `Vec<Diagnostic>`，来自 `elaborate` |
| `Validate` | `Vec<Diagnostic>`，来自 `async_reset` 预检或 `check_all` |

需要强调的错误处理约定：只要任一分支携带 `Severity::Error`，整次导入即被拒收，且不修改调用方已有的 `Project`。这正是 FR-VF-01 的要求。另外，只有**成功产物**才被写入布局位置（FR-CG-08），布局属于呈现层数据。

**章节来源**
- [import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)

### 测试结构：parse_tests 与 elaborate_tests

`parse_tests.rs` 对应任务 T2-02，覆盖 V1 / V2 / V5 解析成功用例与错误诊断示例。它通过 `fixture(name)` 从 `../verilite-tests/fixtures/verilog` 加载 `.v` 文件，并把结果交给 `parse_ok`。失败用例用 `fail_diag(text)` 断言以下不变量：

- 只有一个诊断；
- 严重性是 Error；
- 消息中包含 `bad.v:`；
- `diag.source` 的行 ≥ 1、列 ≥ 1；
- 没有提前“错误恢复”掩盖更多问题。

此外，它还断言 ANSI/非 ANSI 端口、门级原语的位置式与命名式连接、`nand` 等 GateKind、`expr` 结合律及优先级、模块实例化连接顺序、`assign` 右侧表达式的优先级分组、`always` 的边沿与赋值结构。

`elaborate_tests.rs` 对应 T2-03 / T2-04 / T2-05 / T2-06。它提供了更丰富的断言助手：

| 辅助函数 | 用途 |
|---|---|
| `ok` | parse → elaborate，均应为 Ok |
| `err` | 展开必须失败，且只有一条诊断 |
| `fixture` | 读取 fixtures/verilog 下的 .v |
| `inline` | 内联源码直接展开 |
| `graph_named` / `node_named` | 查图与节点 ID |
| `assert_ports` | 断言节点端口槽位的名称、方向、宽度 |
| `assert_source` | 断言 root 源节点与激励条目 |
| `assert_boundary` | 断言边界 NodeKind、params 与端口 kind 一致 |
| `port_kind` | 查询父图 Submodule 端口的 PortKind |
| `assert_fully_sound` | 整张 Project 必须零 Error 通过 `check_all` |
| `dff_params` / `resize_params` | 提取 DFF 与 Resize 参数 |

这类测试的一个重要特点是：fixtures 是**唯一的外部源码来源**，不能覆写的口径才以内联源码补充。这保证了后续 roundtrip 与 golden 测试可以共享同一批 `.v`。

**章节来源**
- [parse_tests.rs:1-40](file://verilite-frontend/src/parse_tests.rs#L1-L40)
- [parse_tests.rs:41-200](file://verilite-frontend/src/parse_tests.rs#L41-L200)
- [elaborate_tests.rs:1-60](file://verilite-frontend/src/elaborate_tests.rs#L1-L60)
- [elaborate_tests.rs:61-160](file://verilite-frontend/src/elaborate_tests.rs#L61-L160)

## 架构总览

前端整体是一条单向流水线：

```mermaid
flowchart TD
    A["输入：.v 路径"] --> B["import()"]
    B --> C["std::fs::read_to_string"]
    C --> D["Source::new(file, text)"]
    D --> E["parse(source)"]
    E --> F{"解析失败？"}
    F -->|是| G["ImportError::Parse"]
    F -->|否| H["async_reset_diagnostic"]
    H --> I{"异步复位？"}
    I -->|是| J["ImportError::Validate"]
    I -->|否| K["elaborate(ast, source)"]
    K --> L{"展开失败？"}
    L -->|是| M["ImportError::Elaborate"]
    L -->|否| N["validate::check_all(project)"]
    N --> O{"有 Error？"}
    O -->|是| P["ImportError::Validate"]
    O -->|否| Q["auto_layout(graph)"]
    Q --> R["LoadedProject{ project, diagnostics }"]
```

**图表来源**
- [import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)
- [parse.rs:20-40](file://verilite-frontend/src/parse.rs#L20-L40)
- [elaborate.rs:25-35](file://verilite-frontend/src/elaborate.rs#L25-L35)

```mermaid
sequenceDiagram
    participant App as "调用方"
    participant Frontend as "verilite-frontend::import"
    participant Parser as "parse()"
    participant Lexer as "lex()"
    participant Builder as "elaborate()"
    participant Core as "verilite-core"

    App->>Frontend: "import(path)"
    Frontend->>Core: "读 path"
    Frontend->>Parser: "parse(Source)"
    Parser->>Lexer: "lex(text)"
    Lexer-->>Parser: "Vec<Token>"
    Parser-->>Frontend: "Ast"
    Frontend->>Builder: "elaborate(Ast, Source)"
    Builder->>Core: "创建 Project 与 CircuitGraph"
    Builder-->>Frontend: "Project"
    Frontend->>Core: "validate::check_all(Project)"
    Core-->>Frontend: "diagnostics"
    Frontend->>Core: "auto_layout(graph)"
    Frontend-->>App: "LoadedProject"
```

**图表来源**
- [import.rs:25-54](file://verilite-frontend/src/import.rs#L25-L54)
- [parse.rs:20-40](file://verilite-frontend/src/parse.rs#L20-L40)

## 详细组件分析

### 组件一：词法器 lex

词法器是后端扩展的基础设施。由于它不关心“本项目导入子集”，未来新增运算符或保留字时可以优先在词法层补齐，再逐步收紧 `parse` 判定。这使扩展风险保持在最小范围。

关键实现细节包括：

- `Kw::word()` 与 `KEYWORDS` 表互相镜像，便于调试输出和“期望关键字”诊断。
- `Num.width` 允许 `None`，表示无位宽十进制数。解析器会把上下文宽度回传给它，而不是在此处强求。
- `Tok::Reserved` 保留原始词形，避免诊断丢失用户写下的关键字。
- `LexFail.offset` 是字节偏移，下游统一交给 `Source::locate`，保证行列计算一致性。

```mermaid
flowchart TD
    Start(["开始扫描"]) --> Next["读取下一个字符"]
    Next --> IsAlpha{"标识符起始？"}
    IsAlpha -->|是| Ident["读取标识符"]
    Ident --> Lookup{"是否子集内关键字？"}
    Lookup -->|是| KwTok["发出 Tok::Kw"]
    Lookup -->|否| IdentTok["发出 Tok::Ident"]
    IsAlpha -->|否| IsDigit{"数字起始？"}
    IsDigit -->|是| NumTok["解析 width + base + digits"]
    IsDigit -->|否| Other["匹配标点 / 保留字 / 注释 / EOF"]
    Other --> Emit["发出对应 Tok 或 LexFail"]
    KwTok --> Emit
    IdentTok --> Emit
    NumTok --> Emit
    Emit --> Next
```

**图表来源**
- [lex.rs:1-30](file://verilite-frontend/src/lex.rs#L1-L30)
- [lex.rs:81-150](file://verilite-frontend/src/lex.rs#L81-L150)

**章节来源**
- [lex.rs:1-30](file://verilite-frontend/src/lex.rs#L1-L30)
- [lex.rs:31-80](file://verilite-frontend/src/lex.rs#L31-L80)
- [lex.rs:81-150](file://verilite-frontend/src/lex.rs#L81-L150)

### 组件二：语法分析 parse

`parse()` 的失败语义很重要：它返回 `Result<Ast, Vec<Diagnostic>>`，但根据设计只应包含**第一条**诊断。调用方 `import` 与测试代码都据此断言 `diags.len() == 1`。这种“早停”策略让端到端错误定位足够简单，同时避免错误恢复带来的复杂状态管理。

解析过程中的主要决策点：

| 决策 | 结果 |
|---|---|
| 遇到 `UnsupportedSyntax` | 仍为 Error，但诊断码为 `UnsupportedSyntax` |
| 遇到 `ParseError` | 非法 Verilog，诊断码为 `ParseError` |
| 行内注释或空行 | 跳过，不影响模块声明顺序 |
| 遇到非子集语句 | `unsupported(...)`，保留 offset |
| 遇到缺失分隔符 | `unexpected("...")` |

`Fail::into_diag` 是唯一输出 `Diagnostic` 的地方，统一拼装消息、`SourceLoc` 与 snippet。这样的集中输出使“每条诊断都有行列和源码行片段”成为可证明不变的性质。

**章节来源**
- [parse.rs:1-40](file://verilite-frontend/src/parse.rs#L1-L40)
- [parse.rs:41-140](file://verilite-frontend/src/parse.rs#L41-L140)
- [parse.rs:141-200](file://verilite-frontend/src/parse.rs#L141-L200)

### 组件三：AST 建模

AST 的类型设计体现了“语法独立于语义”的原则。最典型的例子是 `Range`：它保存的是两个表达式，而不是两个整数。这样 `elaborate` 可以在求值前保留 `[W-1:0]` 的声明形状，同时也能正确报告 `msb < lsb` 之类的语义问题。

`Expr` 与 `Lhs` 的拆分也很关键：

- `Expr` 只能出现在等号右侧或表达式上下文。
- `Lhs` 可出现于 `<=` 左侧，并允许一级拼接。
- `Sel` 区分按位选择与部分选择。
- `Conn` 既表达端口连接，也复用实例参数覆盖的命名式写法。

```mermaid
classDiagram
    class Ast {
        +string file
        +Vector~Module~ modules
    }
    class Module {
        +Ident name
        +Vector~ParamDecl~ params
        +PortList ports
        +Vector~Item~ items
        +Span span
    }
    class Item {
        <<enum>>
    }
    class PortList {
        <<enum>>
        Ansi
        Names
    }
    class PortDecl {
        +Dir dir
        +Option~NetKind~ kind
        +Option~Range~ range
        +Ident name
        +Option~Expr~ init
        +Span span
    }
    class Instance {
        +Callee callee
        +Vector~Conn~ params
        +Option~Ident~ name
        +Vector~Conn~ conns
        +Span span
    }
    class Assign {
        +Lhs lhs
        +Expr rhs
        +Span span
    }
    class Expr {
        <<sealed>>
    }
    Ast --> Module
    Module --> Item
    Module --> PortList
    Item --> PortDecl
    Item --> Instance
    Item --> Assign
    Module --> Expr
    Instance --> Expr
    Assign --> Expr
```

**图表来源**
- [ast.rs:1-20](file://verilite-frontend/src/ast.rs#L1-L20)
- [ast.rs:21-100](file://verilite-frontend/src/ast.rs#L21-L100)
- [ast.rs:101-200](file://verilite-frontend/src/ast.rs#L101-L200)
- [ast.rs:201-298](file://verilite-frontend/src/ast.rs#L201-L298)

**章节来源**
- [ast.rs:1-298](file://verilite-frontend/src/ast.rs#L1-L298)

### 组件四：展开 elaborate

展开是“语法树”向“运行模型”的质变点。它不再只是确认括号匹配，而是真正决定每个信号对应哪张图的哪个位、谁驱动谁、是否要插入 Resize、端口最终是 Data / Clock / Reset / Enable。

核心数据结构及其关系如下：

```mermaid
classDiagram
    class Ctx {
        +run() Result
    }
    class Env {
        +map~String,i64~ entries
    }
    class ModKey {
        +string module
        +Env env
    }
    class Net {
        +u32 width
        +Vector~Vector~Src~~ drive
        +Option~LogicVec~ init
    }
    class Src {
        +SrcRef src
        +u32 bit
    }
    class SrcRef {
        <<enum>>
        Ep
        Net
    }
    class Val {
        +SrcRef src
        +u32 lsb
        +u32 width
    }
    class Pending {
        +Vector~Src~ bits
        +Ep dst
        +Span span
    }

    Ctx --> Env
    Ctx --> ModKey
    Ctx --> Net
    Ctx --> Val
    Net --> Src
    Src --> SrcRef
    Val --> SrcRef
    Pending --> Src
```

**图表来源**
- [elaborate.rs:100-200](file://verilite-frontend/src/elaborate.rs#L100-L200)

展开过程的两个重要特性：

1. **`Val` 是按位视图而不是完整向量**。当 RHS 比目标窄时，`bits()` 会生成从 `lsb` 起连续 bit 的 `Src` 序列；`at(i)` 则访问第 i 位。这样 Resize 只需改变 `lsb` / `width` / `src`，而不必复制硬件数据。
2. **多驱动不立即报错**。`Net.drive` 保存的是 `Vec<Vec<Src>>`，每 bit 一个驱动源列表。真正的竞态在 `validate` 中以 `MultiDriver` Warning 上报。这避免了展开阶段就中断整张图的构建。

**章节来源**
- [elaborate.rs:1-35](file://verilite-frontend/src/elaborate.rs#L1-L35)
- [elaborate.rs:100-200](file://verilite-frontend/src/elaborate.rs#L100-L200)

### 组件五：Span 定位

`span.rs` 的定位算法虽然短，却承担了全部用户体验中的“行号”体验。`locate` 的二分查找复杂度是 O(log N)，而 `Snippet` 的截取是局部切片，不构成二次全文扫描。

值得注意的一个实现细节：`line_starts` 在 `Source::new` 中按 `\n` 累积，因此 `\r\n` 换行会留下 `\r` 前的行首偏移。`snippet` 通过 `trim_end_matches(['\r', ' ', '\t'])` 去除行尾空白，保证诊断中的代码片段干净。这也解释了为什么 `locate` 与 `snippet` 都要先用 binary search 找行——二者共享同一份行首表，语义一致，不易因维护分歧而出现“列号一行、提示另一行”的问题。

**章节来源**
- [span.rs:1-73](file://verilite-frontend/src/span.rs#L1-L73)

## 依赖关系分析

`verilite-frontend` 只依赖 `verilite-core` 与 `thiserror`，这是一个有意维持的低耦合约束。前端只消费 core 的数据结构，不引入运行时模拟器；core 也不依赖前端。

```mermaid
graph LR
    Frontend["verilite-frontend"] --> Core["verilite-core"]
    Frontend --> Thiserror["thiserror"]
    Core --> Graph["CircuitGraph"]
    Core --> Project
    Core --> Diagnostics["Diagnostic"]
    Import["import()"] --> Core
    Elaborate["elaborate()"] --> Core
    Parse["parse()"] --> Core
```

**图表来源**
- [Cargo.toml:1-10](file://verilite-frontend/Cargo.toml#L1-L10)
- [import.rs:1-15](file://verilite-frontend/src/import.rs#L1-L15)

| 依赖方向 | 内容 |
|---|---|
| frontend → core | 使用 `Project`、`CircuitGraph`、`DiagCode`、`Diagnostic`、`auto_layout`、`validate` 等 |
| core → frontend | 不存在 |
| frontend 内部 | `import` → `parse` → `lex` → `span`；`import` → `elaborate` ← `ast` |

这种单向依赖保证了扩展时的风险域可控：新增语法只在前端改动，新增图形语义只在 core 改动。

**章节来源**
- [Cargo.toml:1-10](file://verilite-frontend/Cargo.toml#L1-L10)
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)

## 性能考量

前端当前的重点不是极致吞吐，而是“确定性 + 易诊断 + 稳定不变量”，因此几个地方天然限制了性能压力：

1. **解析不恢复错误**。第一个错误即停止，避免了长输入上的回溯代价。
2. **行号表只构建一次**。`Source::new` 中 O(N) 扫描全文换取每条诊断 O(log N) 定位。
3. **展开用 bit 视角替代全向量**。`Val` 以 `src + lsb + width` 表达一段信号源，避免早期构造大量 `LogicVec`。
4. **驱动用 `Vec<Vec<Src>>` 暂存**。多驱动延后到 `validate` 报告，避免在展开路径上频繁合并/冲突检查。
5. **`instance_paths` 仅测试可用**。生产代码不消耗该接口，减少运行时 GC/分配压力。

如果后续需要优化大规模工程导入，优先考虑的方向是：`Env` 的参数哈希与 `ModKey` 缓存、`Net.drive` 的去重合并阈值、以及把部分 AST 解析改为增量解析。但在 P0/P1 阶段，这些都不是瓶颈所在。

[本节为通用指导，不直接分析具体文件]

## 故障排查指南

### 常见问题与定位方法

| 现象 | 可能原因 | 定位建议 |
|---|---|---|
| 解析成功但展开报参无效 | 使用了异步复位或未支持的 `always` 形状 | 查看 `async_reset_diagnostic` 产出的 ParamInvalid 诊断 |
| 诊断行列错位 | `Source` 名称不一致，导致 fixture 与 message 文件名不等 | 确认 `import` 中的 `file_name()` 与 `test` 中 `Source::new` 的文件名一致 |
| 展开后端口宽度不对 | 忘记考虑 Resize 插入或上下文位宽回传 | 用 `resize_params` 核对 Resize 节点的 target_width 与 mode |
| Output 的 PortKind 推断错误 | 该端口没有被纯直通 Input 驱动，或已被其他信号占用 | 检查 `BoundaryRef` 的用法证据与 `kind` 收集逻辑 |
| 子模块端口不匹配 | 父图 `Submodule` 端口 shape 与子图边界不一致 | 用 `instance_paths` 对照目标 graph，再查 `check_submodule_port` |
| 多驱动竞争未被发现 | 展开只保留多源，需 `check_all` 报告 | 通过 `assert_fully_sound` 或自行调用 `validate::check_all` |

### 诊断来源分层

`ImportError` 的四分支已经把错误源头解耦。排查时应先看分支名：

- `Io`：环境问题，app 应转换为一条诊断；
- `Parse`：语法错误或子集不支持，检查 token 附近；
- `Elaborate`：端口方向、位宽、实例连接、参数问题；
- `Validate`：结构矛盾，例如 `check_all` 返回的 MultiDriver、端口尺寸不一致等。

**章节来源**
- [import.rs:16-30](file://verilite-frontend/src/import.rs#L16-L30)
- [import.rs:31-54](file://verilite-frontend/src/import.rs#L31-L54)
- [parse.rs:41-80](file://verilite-frontend/src/parse.rs#L41-L80)
- [elaborate.rs:36-60](file://verilite-frontend/src/elaborate.rs#L36-L60)

## 结论

`verilite-frontend` 用一个明确的阶段边界完成了 Verilog → CircuitGraph 的转换：`lex` 切词、`parse` 建 AST、`elaborate` 建图与求值、`import` 串联全流程、`span` 提供稳定定位。它在设计上刻意保持“语法层与语义层分离”，这使得测试断言可以从“字符串比较”演进为“结构不变量检查”，也让未来的位宽优化、参数展开与原生网表扩展可以在较小范围内完成。

最重要的边界是：**前端只产生图，不执行仿真**。`ClockStimulus`、`ResetStimulus`、`EnableStimulus` 等激励结构进入 `LoadedProject`，但具体调度与采样由 `verilite-sim` 完成。这个隔离使得我们可以单独验证“导入是否自洽”，而不必每次启动完整仿真器。

[本节为总结，不直接分析具体文件]

## 附录：从 Verilog 到 CircuitGraph 的端到端流程

下面的示例以一个极简半加器为例，说明同一个 `.v` 如何贯穿前端各阶段。输入使用仓库中的真实夹具 `V1_half_adder.v`，它覆盖了模块声明、非 ANSI 端口、门级原语实例、命名连接、`assign` 与组合表达式。

```mermaid
sequenceDiagram
    participant File as "V1_half_adder.v"
    participant Import as "import()"
    participant Parse as "parse()"
    participant Ast as "AST"
    participant Build as "elaborate()"
    participant Project as "Project"

    File->>Import: "路径"
    Import->>Parse: "Source::new(name, text)"
    Parse->>Parse: "lex(source.text)"
    Parse-->>Import: "Ast"
    Import->>Build: "elaborate(Ast, Source)"
    Build->>Project: "为每个 ModKey 建立 CircuitGraph"
    Build->>Project: "添加 Input / Output 边界节点"
    Build->>Project: "实例化 v1_nand_cell"
    Build->>Project: "插入 assign so = (a & ~b) | (~a & b)"
    Build->>Project: "必要时插入 Resize"
    Import->>Project: "validate::check_all"
    Import->>Project: "auto_layout"
    Import-->>File: "LoadedProject{ project, diagnostics }"
```

**图表来源**
- [V1_half_adder.v:1-32](file://verilite-tests/fixtures/verilog/V1_half_adder.v#L1-L32)
- [import.rs:31-54](file://verilite-frontend/src/import.rs#L31-L54)
- [elaborate.rs:25-60](file://verilite-frontend/src/elaborate.rs#L25-L60)

具体链路如下：

1. **词法阶段**：`module`、`input`、`output`、`wire`、`nand`、`not`、`&`、`~`、`|`、括号、逗号与标识符分别变为 `Kw`、`P`、`Tok::Num`、`Tok::Ident` 等。
2. **语法阶段**：`module v1_nand_cell(a, b, ab, a_or_b);` 被解析为 `Module { name, ports: Names, items }`。`nand u_nand_ab (n_ab, a, b);` 成为 `Instance { callee: Gate(Nand), name, conns: Positional(...) }`。`assign so = (a & ~b) | (~a & b);` 成为 `Assign`，其 RHS 的顶层是 `BinOp::Bor`，两侧是 `BinOp::Band`，符合运算符优先级。
3. **展开阶段**：`v1_half_adder` 获得 root 边界 Input/Output 节点；`v1_nand_cell` 作为子图被 `ModKey` 关联；原语实例映射为 `PrimitiveParams::Nand` 类型的节点；若两侧位宽不一致，`elaborate` 会插入 `Resize`。
4. **验证与布局**：`check_all` 确保端口宽度、方向、子模块端口一致性、DFF 参数规整等结构不变量。通过后 `auto_layout` 只给图形渲染层写入位置。
5. **产出**：`LoadedProject` 携带 `Project` 与诊断，其中 `graphs` 是 `CircuitGraph` 的图集合，`stimulus` 含时钟、复位与使能激励条目。

对于使用者来说，这一过程可以简化为一句：

> 前端接收 `.v`，返回 `CircuitGraph` 所在的 `LoadedProject`；只要没有 `Severity::Error` 诊断，就可以把它交给可视化、导出、roundtrip 或仿真子系统。

**章节来源**
- [V1_half_adder.v:1-32](file://verilite-tests/fixtures/verilog/V1_half_adder.v#L1-L32)
- [parse_tests.rs:80-200](file://verilite-frontend/src/parse_tests.rs#L80-L200)
- [elaborate.rs:1-35](file://verilite-frontend/src/elaborate.rs#L1-L35)
- [import.rs:31-54](file://verilite-frontend/src/import.rs#L31-L54)