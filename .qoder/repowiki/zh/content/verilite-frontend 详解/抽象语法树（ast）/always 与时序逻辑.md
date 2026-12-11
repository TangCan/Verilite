# always 与时序逻辑

<cite>
**本文档引用的文件**
- [ast.rs](file://verilite-frontend/src/ast.rs)
- [elaborate.rs](file://verilite-frontend/src/elaborate.rs)
- [parse.rs](file://verilite-frontend/src/parse.rs)
- [lex.rs](file://verilite-frontend/src/lex.rs)
- [V3_counter4.v](file://verilite-tests/fixtures/verilog/V3_counter4.v)
- [V4_shift8.v](file://verilite-tests/fixtures/verilog/V4_shift8.v)
- [graph.rs](file://verilite-core/src/graph.rs)
</cite>

## 目录
1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖分析](#依赖分析)
7. [性能考量](#性能考量)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)
10. [附录：public 类型一览](#appendices)

## 简介
本节聚焦 `verilite-frontend/src/ast.rs` 中描述 Verilog **时序逻辑**的 AST 节点。时序逻辑在最小导入子集内被严格限制为 `always @(posedge|negedge <时钟信号>)`，且其体内只接受两类形状：单条非阻塞赋值、或带同步复位的 `if/else`。这些形状在解析阶段被记成纯语法结构（不做位宽与语义推断），到 `elaborate` 阶段才根据 FR-VF-11 的算法判定复位/使能，并最终归一化为仿真内核中的 `Dff` 图节点。

## 项目结构
时序逻辑相关的 AST 集中在 `ast.rs`，其引用链如下：词法层产生 `Edge`（`posedge`/`negedge`）关键字 → 递归下降解析器构造 `Always` / `AlwaysBody` / `AlwaysCond` / `Nba` → `elaborate` 遍历 `Module.items` 并调用 `Item::Always` 分支 → 生成 `Dff` 节点。

```mermaid
flowchart TD
    L["lex.rs<br/>关键词 posedge/negedge"] --> P["parse.rs<br/>递归下降解析"]
    P --> A["ast.rs<br/>Always / AlwaysBody / AlwaysCond / Nba"]
    A --> E["elaborate.rs<br/>FR-VF-11 判定 + Dff 归一化"]
    E --> G["graph.rs (core)<br/>Edge, Dff, NodeKind"]
```

**图示来源**
- [lex.rs:139-140](file://verilite-frontend/src/lex.rs#L139-L140)
- [parse.rs:701-750](file://verilite-frontend/src/parse.rs#L701-L750)
- [ast.rs:169-221](file://verilite-frontend/src/ast.rs#L169-L221)
- [elaborate.rs:1640-1700](file://verilite-frontend/src/elaborate.rs#L1640-L1700)
- [graph.rs:33-40](file://verilite-core/src/graph.rs#L33-L40)

## 核心组件
- `Nba { lhs, rhs, span }`：非阻塞赋值语句本身，是 `always` 体的最小单元；右侧仍为任意 `Expr`，不在此处做常量性判断。
- `Assign { lhs, rhs, span }`：**组合**赋值的对应形态，用于模块级 `assign` 语句。它与 `Nba` 的区分在于目标语义不同——`Assign` 直接组合驱动连线，`Nba` 表示时序目标，最终映射为 `Dff` 的输入。
- `AlwaysBody { Plain(Nba), Cond(Box<AlwaysCond>) }`：`always` 体的两种受放行形状（需求 FR-VF-02）。其他控制流（`case`、`begin/end` 多语句、延迟、`initial`、循环等）由解析层直接拒绝。
- `AlwaysCond { cond, taken, update, span }`：纯语法读法——`cond` 是 `if` 条件；`taken` 是 then 分支（写过才有）；`update` 是 else 分支（写过才有）。复位/使能的语义判定连同常量比较一起交给 `elaborate`（FR-VF-11 算法），AST 本身不做语义判断。
- `Always { edge, clock, async_reset, body, span }`：`edge` 由 `verilite_core::Edge`（`Posedge`/`Negedge`）表示，`clock` 是时钟端口名，`async_reset` 可选异步复位端口名。三者共同决定仿真内核中事件的触发方式（沿检测、复位接入、主时钟绑定）。
- `Item` 枚举中的 `Item::Always(Always)`，与 `Item::Assign(Assign)`、`Item::Instance(Instance)` 并列位于 `Module.items` 中，三者顺序即源码声明顺序（FR-VF-11 的 primary 择位依据）。

**Section sources**
- [ast.rs:169-221](file://verilite-frontend/src/ast.rs#L169-L221)
- [ast.rs:11-15](file://verilite-frontend/src/ast.rs#L11-L15)
- [parse.rs:260-270](file://verilite-frontend/src/parse.rs#L260-L270)

## 架构总览
`Elaboration` 在遍历 `Module.items` 时按 `Item` 分派：`Port`/`Net`/`Param` 走声明处理，`Assign` 走组合路径，`Instance` 走实例化路径，`Always` 则进入 `always()` 方法。该方法先校验异步复位是否出现在敏感列表中（P0 导入不支持），随后把 `AlwaysBody` 拆解为一条最终的 `Nba` 和一个可选的复位三元组（条件 + taken 右值），再构建 `PrimitiveParams::Dff` 与图节点。

```mermaid
flowchart TD
    Start(["遍历 Module.items"]) --> Match{"Item 类型?"}
    Match -->|"Port/Net/Param"| Decl["声明处理"]
    Match -->|"Assign"| Comb["组合路径<br/>assign(lhs=rhs)"]
    Match -->|"Instance"| Inst["实例化<br/>连接 PortConn/参数"]
    Match -->|"Always"| AL["always(a)"]
    AL --> AR{"async_reset 有值?"}
    AR -->|"是"| ErrAR["返回 ParamInvalid 诊断<br/>P0 不支持异步复位导入"]
    AR -->|"否"| Body{"body 形状?"}
    Body -->|"Plain(nba)"| PNBA["reset = None"]
    Body -->|"Cond(c)"| CCOND["必须同时有 taken 与 update<br/>否则报 UnsupportedSyntax"]
    CCOND --> CCHECK["taken 右值必须是常量<br/>且左右分支 lhs 同信号"]
    CCHECK --> DFF["构建 PrimitiveParams::Dff<br/>ResetKind: Sync/None"]
    PNBA --> DFF
    DFF --> Clock["touch/a.clock<br/>note_use(Clock)"]
    Clock --> Pending["写入 pending 边<br/>clk→q, d→d"]
    Pending --> End(["结束"])
    ErrAR --> End
```

**图示来源**
- [elaborate.rs:450-452](file://verilite-frontend/src/elaborate.rs#L450-L452)
- [elaborate.rs:46-62](file://verilite-frontend/src/elaborate.rs#L46-L62)
- [elaborate.rs:1656-1730](file://verilite-frontend/src/elaborate.rs#L1656-L1730)

## 详细组件分析

### Nba：时序目标的最小单元
`Nba` 的结构与 `Assign` 极为相似（都是 `lhs: Lhs` + `rhs: Expr` + `span`），但语义截然不同：`Assign` 表达组合逻辑的即时驱动，而 `Nba` 表达“在该 along 边沿之后写入”的时序目标，最终作为 `Dff.d` 的驱动源。解析器在 `always` 块内部只接受 `<=`，若看到 `=` 则立即报错（见 `parse.rs` 中对阻塞赋值的拒绝），这是 FR-VF-02 对 `always` 体的硬性约束。

```mermaid
classDiagram
    class Assign {
        +Lhs lhs
        +Expr rhs
        +Span span
    }
    class Nba {
        +Lhs lhs
        +Expr rhs
        +Span span
    }
    class Lhs {
        <<enum>>
        One(Lvalue)
        Concat(items, span)
    }
    Assign --> Lhs : "左值"
    Nba --> Lhs : "左值"
```

**图示来源**
- [ast.rs:147-163](file://verilite-frontend/src/ast.rs#L147-L163)
- [ast.rs:169-174](file://verilite-frontend/src/ast.rs#L169-L174)

**Section sources**
- [ast.rs:147-174](file://verilite-frontend/src/ast.rs#L147-L174)
- [parse.rs:920-925](file://verilite-frontend/src/parse.rs#L920-L925)

### AlwaysBody：FR-VF-02 的两条放行形状
`AlwaysBody` 只有两个分支：
- `Plain(Nba)`：形如 `q <= d;`，无复位。
- `Cond(Box<AlwaysCond>)`：形如 `if (rst) q <= 0; else q <= d;`，用于同步复位。

解析层对超出这两条形状的写法一律拒绝，包括但不限于：`case` 语句、`initial` 块、循环与 `wait`、`begin/end` 包裹的多语句、`always` 内的延迟 `#10`、`else if` 链（分支里再套 `if`）、以及带 `begin` 的单语句之外的形式。注意：`begin/end` 包恰好一条语句时按“等价拼写”接受，但不放宽文法判定。

```mermaid
flowchart TD
    S(["解析 always 体"]) --> TryNba["尝试解析单条 Nba"]
    TryNba -->|"成功"| Plain["AlwaysBody::Plain(nba)"]
    TryNba -->|"失败"| TryCond["尝试解析 if(...) ... ; else ... ;"]
    TryCond -->|"失败"| Rej["UnsupportedSyntax<br/>不在导入子集内"]
    TryCond -->|"success"| Cond["AlwaysBody::Cond(always_cond)"]
    Plain --> End(["退出"])
    Cond --> End
```

**图示来源**
- [parse.rs:747-778](file://verilite-frontend/src/parse.rs#L747-L778)
- [parse.rs:799-818](file://verilite-frontend/src/parse.rs#L799-L818)

**Section sources**
- [parse.rs:747-818](file://verilite-frontend/src/parse.rs#L747-L818)
- [ast.rs:175-184](file://verilite-frontend/src/ast.rs#L175-L184)

### AlwaysCond：纯语法读法
`AlwaysCond` 的三个字段完全忠实于源文本结构：
- `cond: Expr`：`if (...)` 的条件表达式（通常是一个信号名，但 AST 不强制）。
- `taken: Option<Nba>`：then 分支，**写过才有**；为空意味着没有写 then。
- `update: Option<Nba>`：else 分支，**写过才有**；为空意味着没有写 else。

这种设计让 AST 保持“零推断”：它既不认为该结构一定是复位，也不认为是使能。真正的分类发生在 `elaborate` 中——若 `taken` 与 `update` 都为 Some，且两边赋给同一信号的单个 `lhs`，且 `taken.rhs` 是常量，则判定为复位形状；否则视为 enable 形状（P0 不支持，直接报 `UnsupportedSyntax`）。因此，“复位/使能的判定连同常量比较一起交给 `elaborate`（FR-VF-11 算法）”这句话正是指这一分工。

**Section sources**
- [ast.rs:186-195](file://verilite-frontend/src/ast.rs#L186-L195)
- [elaborate.rs:1656-1695](file://verilite-frontend/src/elaborate.rs#L1656-L1695)

### Always：边沿、时钟与可选异步复位
`Always` 携带三个关键信息：
- `edge: Edge`（`verilite_core::Edge`）：`Posedge` 或 `Negedge`，由词法的 `posedge`/`negedge` 关键字翻译而来。
- `clock: Ident`：敏感列表中的时钟信号名，也是最终 `Dff` 的时钟端口。
- `async_reset: Option<Ident>`：可选的异步复位信号名。当它在源中出现时，`elaborate` 会在入口处统一检查；P0 阶段检测到即回传错误诊断。

三者在 `elaborate` 中的协作方式为：`edge` 被放入 `PrimitiveParams::Dff.edge`，`clock` 被记录为 `Clock` 源节点并按声明顺序参与 primary 选择（FR-VF-11），`async_reset` 则决定是否引入独立复位支路与 `ResetKind::Sync`/`ResetKind::None` 的选择。`negedge` 会被原样保留，不会改写为 `posedge`。

```mermaid
classDiagram
    class Edge {
        <<enumeration>>
        Posedge
        Negedge
    }
    class Always {
        +Edge edge
        +Ident clock
        +Option~Ident~ async_reset
        +AlwaysBody body
        +Span span
    }
    class AlwaysBody {
        <<enumeration>>
        Plain(Nba)
        Cond(AlwaysCond)
    }
    class AlwaysCond {
        +Expr cond
        +Option~Nba~ taken
        +Option~Nba~ update
        +Span span
    }
    Always --> Edge : "使用"
    Always --> AlwaysBody : "包含"
    AlwaysBody --> AlwaysCond : "可能包含"
    Always --> Nba : "最终产出"
```

**图示来源**
- [ast.rs:196-201](file://verilite-frontend/src/ast.rs#L196-L201)
- [graph.rs:33-40](file://verilite-core/src/graph.rs#L33-L40)
- [lex.rs:53-54](file://verilite-frontend/src/lex.rs#L53-L54)
- [elaborate.rs:1700-1730](file://verilite-frontend/src/elaborate.rs#L1700-L1730)

**Section sources**
- [ast.rs:196-201](file://verilite-frontend/src/ast.rs#L196-L201)
- [elaborate.rs:46-62](file://verilite-frontend/src/elaborate.rs#L46-L62)

### Item 中的位置与并行排列
`Item` 枚举列出模块体内的所有合法条目，时序节点位于最后一项 `Item::Always(Always)`。与之并行的是 `Item::Assign(Assign)`（组合赋值）和 `Item::Instance(Instance)`（子模块实例）。这三者共享同一个 `Vec<Item>`，因此它们在 `Module.items` 中的顺序即为源码声明顺序——这一顺序正是 FR-VF-11 选择 root 主时钟（primary）的依据。`elaborate` 在遍历 `items` 时按枚举分支依次处理，互不干扰。

```mermaid
flowchart LR
    M["Module.items: Vec<Item>"] --> PA["Port/Net/Param"]
    M --> A["Assign(Assign)"]
    M --> I["Instance(Instance)"]
    M --> AT["Always(Always)"]
```

**图示来源**
- [ast.rs:203-221](file://verilite-frontend/src/ast.rs#L203-L221)
- [elaborate.rs:450-452](file://verilite-frontend/src/elaborate.rs#L450-L452)

**Section sources**
- [ast.rs:203-221](file://verilite-frontend/src/ast.rs#L203-L221)

### 典型 DFF with reset 的 AST 字面量示例
以 fixtures 中的 V4 位移寄存器为例，其源文件 `V4_shift8.v` 声明了 `input clk`、`input rst`、`input din`、`output [7:0] q` 与一个带初值的 `reg`，并在 `always @(posedge clk)` 内书写 `if (rst) q <= 0; else q <= {q[6:0], din};`。对应的 AST 字面量为：
- 一个 `Always`，其中 `edge = Posedge`、`clock = "clk"`、`async_reset = None`、`span` 指向 `always` 头到末分号。
- `body = Cond(AlwaysCond { cond: Name("rst"), taken: Some(Nba{lhs=Name("q"), rhs=Num{lit=[8'0...]}, span}), update: Some(Nba{lhs=Name("q"), rhs=Concat{items=[Select(q,6,0)], Name(din)}, span}), span })`。
- 在 `elaborate` 中，该结构被判定为复位形状，生成 `Dff { edge: Posedge, reset: Sync, enable: false, init: 0, reset_value: None }`（因为复位常量与声明初值一致，按 §4.6.10 归一化）。

对照的 `posedge` 无复位形状可参考 V3 计数器：`always @(posedge clk) q <= q + 1;`，其 AST 为 `Always { edge: Posedge, clock: "clk", async_reset: None, body: Plain(Nba{...}), span }`。

**Section sources**
- [V4_shift8.v:1-18](file://verilite-tests/fixtures/verilog/V4_shift8.v#L1-L18)
- [V3_counter4.v:1-6](file://verilite-tests/fixtures/verilog/V3_counter4.v#L1-L6)
- [elaborate.rs:1700-1725](file://verilite-frontend/src/elaborate.rs#L1700-L1725)

## 依赖分析
时序节点的依赖关系自上而下为：词法层（`lex.rs`）提供 `Edge` 标识 → 解析层（`parse.rs`）构造 `Always`/`AlwaysBody`/`AlwaysCond`/`Nba` → 前端导出（`ast.rs`）仅暴露这些 public 类型 → 展开层（`elaborate.rs`）消费它们，调用 `verilite_core::Edge` 与 `core` 的 `PrimitiveParams::Dff` 构建图节点。`Item::Assign` 与 `Item::Instance` 虽在同一 `items` 向量中，但各自走独立分支，不存在相互依赖。

```mermaid
graph TB
    Lex["lex.rs"] --> Parse["parse.rs"]
    Parse --> Ast["ast.rs"]
    Ast --> Elaborate["elaborate.rs"]
    Elaborate --> Core["verilite-core(graph.rs)"]
    Parse --> Items["ast.rs::Item"]
    Items --> Elaborate
```

**图示来源**
- [lex.rs:53-54](file://verilite-frontend/src/lex.rs#L53-L54)
- [parse.rs:747-818](file://verilite-frontend/src/parse.rs#L747-L818)
- [ast.rs:203-221](file://verilite-frontend/src/ast.rs#L203-L221)
- [elaborate.rs:450-452](file://verilite-frontend/src/elaborate.rs#L450-L452)

**Section sources**
- [parse.rs:747-818](file://verilite-frontend/src/parse.rs#L747-L818)
- [ast.rs:203-221](file://verilite-frontend/src/ast.rs#L203-L221)

## 性能考量
本节不涉及具体文件实现分析，仅给出通用建议：时序 AST 节点数量与 `module` 规模线性相关；`elaborate` 中对 `If/else` 分支的逐 bit 初值比对属于 O(n)（n 为信号位宽），在常规 8/16/32 位总线开销可忽略；主要瓶颈不在 AST 构造而在后续图构建与仿真调度。

## 故障排查指南

### 忘记写 else 分支：`update` 为 None 的语义
在 AST 层面，`AlwaysCond.update` 为 `None` 只代表“源文件中没有写 else”，并不自动推导出任何语义。但在 `elaborate` 中，若 `taken` 与 `update` 不都为 Some，会直接返回 `UnsupportedSyntax`，错误消息提示这是“使能形状”，而 P0 导入不支持 enable 导入。因此：若看到此类报错，请补全 else 分支——要么写成完整复位形状，要么说明当前版本暂不支持该写法。

**Section sources**
- [elaborate.rs:1660-1675](file://verilite-frontend/src/elaborate.rs#L1660-L1675)

### async_reset 与 body.Cond 同时存在时的处理顺序
`unsupported_async_reset(always, source)` 在 `always()` 方法的**最开头**执行：先检查 `async_reset` 是否为 Some，若是则立即返回错误诊断，根本不会走到 `body` 的形状判定。因此顺序上，异步复位检查优先于 `body.Cond` 的复位/使能判别；也就是说，只要敏感表中出现 `or posedge xxx`，就整体拒收，不管后面写的是 `if/else` 还是单赋值。此外，单独使用 `always @(posedge clk or negedge rst)` 也走同一路径并报同样错误。

**Section sources**
- [elaborate.rs:46-62](file://verilite-frontend/src/elaborate.rs#L46-L62)
- [elaborate.rs:1656-1660](file://verilite-frontend/src/elaborate.rs#L1656-L1660)

### always 体形状不被放行时的定位方法
- 先确认是否是 `always @(posedge|negedge <单信号>)`：组合敏感表、电平敏感、或多个敏感信号均不在导入子集内。
- 再确认体内是 `Plain` 还是 `Cond`：`Plain` 要求只有一条 `Nba`；`Cond` 要求必须有匹配的 `else` 且两支赋给同一信号的单个 `lhs`，且 then 右值是常量。
- 其余常见报错来源：`case`、`initial`、循环、`wait`、`begin/end` 包裹多条语句、`else if` 链、延迟 `#10`、复合赋值、阻塞赋值。所有这些都通过 `parse.rs` 中对应分支的 `UnsupportedSyntax` 或显式错误文本被捕获。
- 定位手段：错误消息已携带文件/行/列（`source.locate(span.start)`），并附带源码片段（`source.snippet(...)`），可直接跳转到出错位置。

**Section sources**
- [parse.rs:260-270](file://verilite-frontend/src/parse.rs#L260-L270)
- [parse.rs:747-778](file://verilite-frontend/src/parse.rs#L747-L778)
- [elaborate.rs:52-62](file://verilite-frontend/src/elaborate.rs#L52-L62)

## 结论
`ast.rs` 中的时序逻辑节点采用“最小语法、零语义推断”的设计：`Nba`、`AlwaysBody`、`AlwaysCond`、`Always` 四个类型精确刻画了源文本形状，而将复位/使能判定、位宽求值与 DFF 归一化推迟到 `elaborate`（FR-VF-11 算法）。`Item::Always` 与 `Item::Assign`、`Item::Instance` 并行排列在 `Module.items` 中，保证声明顺序对 primary 选择的贡献不被破坏。理解“`update` 为 None 的语义”“异步复位检查优先于 body 判定”“形状放行边界”三条要点，即可准确定位大部分时序导入报错。

## 附录：本节涉及的 public 类型一览
- `Nba { lhs, rhs, span }`：非阻塞赋值，是 `always` 体的最小单元（时序目标）。
- `Assign { lhs, rhs, span }`：组合赋值语句。
- `AlwaysBody { Plain(Nba), Cond(Box<AlwaysCond>) }`：`always` 体受放行的两种形状（FR-VF-02）。
- `AlwaysCond { cond, taken, update, span }`：条件形状结构的纯语法读法，复位/使能判定交由 `elaborate`（FR-VF-11）。
- `Always { edge, clock, async_reset, body, span }`：时序节点，含沿、时钟名、可选异步复位名与体。
- `Item { Port, Net, Param, Assign, Instance, Always }`：模块体条目枚举，`Item::Always` 与时序节点对应。
- `Module { name, params, ports, items, span }`：模块，其 `items` 中并行排列各类条目。
- `Lhs { One(Lvalue), Concat(...) }`：赋值左值，支持信号名与一级拼接。
- `Expr { Num, Name, Select, Concat, Unary, Binary, Ternary }`：表达式，`Nba.rhs` 与 `AlwaysCond.cond/taken/update` 均基于此。
- `Edge`（来自 `verilite-core::graph`）：`Posedge`/`Negedge`，表示沿极性。

**Section sources**
- [ast.rs:169-221](file://verilite-frontend/src/ast.rs#L169-L221)
- [graph.rs:33-40](file://verilite-core/src/graph.rs#L33-L40)