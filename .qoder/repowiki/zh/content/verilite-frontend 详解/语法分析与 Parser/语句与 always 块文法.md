# 语句与 always 块文法

<cite>
**本文引用的文件**
- [ast.rs](file://verilite-frontend/src/ast.rs)
- [parse.rs](file://verilite-frontend/src/parse.rs)
- [elaborate.rs](file://verilite-frontend/src/elaborate.rs)
- [T4_05_behavior.v](file://verilite-tests/fixtures/waveform/T4_05_behavior.v)
</cite>

## 目录

1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [组件详细分析](#组件详细分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能与边界](#性能与边界)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)

## 简介

本文描述 Verilite 前端语法的「语句与 `always` 块」构件，包括：

- AST 中的语句分类：阻塞赋值、非阻塞赋值、门级实例、模块实例、`always` 块、条件分支。
- `always` 块的敏感列表与两种被允许的体形状。
- `assign` 与 `always` 中阻塞/非阻塞赋值的语法差异。
- 实例连接表的命名连接与位置连接表示。
- 以 `T4_05_behavior.v` 为例，说明 `always` 中时序写 RAM、`assign` 做组合输出的 AST 呈现。
- `parse` 与 `elaborate` 的分工：AST 只保留文本顺序与形状，不含调度、时钟翻转或复位语义。

该阶段严格只做语法：位宽、参数求值、端口方向、DFF 归一化等全部交给后续展开阶段。因此解析器的任务是尽可能准确还原源码形状，并把「合法但不在导入子集」的构造转为明确的诊断信息，而不是偷偷扩出更多语义。

## 项目结构

语句相关代码集中在前端包，分为声明式 AST 和递归下降解析器两大部分，由展开器消费 AST 生成电路描述：

```mermaid
graph TB
    Source["源文件<br/>Source"] --> Lex["词法分析"]
    Lex --> Parser["解析器"]
    Parser --> Ast["最简 AST"]
    Ast --> Elaborate["展开"]
    Elaborate --> Project["电路描述"]

    subgraph "Verilite 前端"
        Parser
        Ast
        Elaborate
    end
EOF
```

**图表来源**
- [ast.rs:1-12](file://verilite-frontend/src/ast.rs#L1-L12)
- [parse.rs:1-26](file://verilite-frontend/src/parse.rs#L1-L26)
- [elaborate.rs:1-20](file://verilite-frontend/src/elaborate.rs#L1-L20)

| 层级 | 职责 | 关键入口 |
|---|---|---|
| 词法 | 把字符流切为 token | 解析入口内部调用 |
| 语法 | 生成无调度语义的 AST | `parse(source)` |
| AST | 用枚举记录语句、表达式、实例、`always` 的形状 | `Statement` / `Assign` / `Nba` / `Instance` / `Always` |
| 展开 | 推断位宽、端口方向与时钟复位来源 | `elaborate(ast, source)` |

**章节来源**
- [ast.rs:1-12](file://verilite-frontend/src/ast.rs#L1-L12)
- [parse.rs:1-26](file://verilite-frontend/src/parse.rs#L1-L26)

## 核心组件

### `Ast` 与 `Module`

顶层结构保存输入文件名与按文本顺序出现的模块列表；每个模块持有参数、端口表以及模块化后的项列表。模块项既包含外部可见的端口、网络、参数，也包含驱动关系——`assign`、`instance` 与 `always` 都是模块项。

| 类型 | 关键字段 | 作用 |
|---|---|---|
| `Ast` | `file`、`modules` | 多模块顺序输入 |
| `Module` | `name`、`params`、`ports`、`items` | 一个模块的语法单元 |
| `Item` | `Port`、`Net`、`Param`、`Assign`、`Instance`、`Always` | 模块体内逐项内容 |

**章节来源**
- [ast.rs:10-12](file://verilite-frontend/src/ast.rs#L10-L12)
- [ast.rs:204-215](file://verilite-frontend/src/ast.rs#L204-L215)

### 语句分类

本阶段的语句并不使用名为 `Statement` 的统一枚举暴露给模块项；真正进入模块项的是 `Item::Assign`、`Item::Instance` 与 `Item::Always`。而在 `always` 内部，解析器用一个私有枚举 `Stmt` 区分非阻塞赋值与条件分支：

| 语法 | AST 形态 | 说明 |
|---|---|---|
| `assign a = b;` | `Item::Assign(Assign)` | 阻塞形式，属于组合逻辑 |
| `q <= d;` | `Stmt::Nba(Nba)` | `always` 内强制的非阻塞形式 |
| `if (c) q <= x; else q <= y;` | `Stmt::Cond(CondStmt)`，再封装为 `AlwaysBody::Cond` | 同步复位或使能的标准形状 |
| 门原语句 | `Item::Instance(Instance)`，`Callee::Gate` | 如 `and`、`or` 等原语 |
| 模块语句 | `Item::Instance(Instance)`，`Callee::Module` | 含命名连接与参数覆盖 |
| `case`、`for`、`initial` | 不解析为语句节点 | 在 `always` 中以未支持语法报错 |

模块级别的 `assign` 可出现多个并列条目，由逗号分隔后统一压入 `items`；`always` 是独立条目，其内部只保留至多一条赋值或由 `if` 包裹的两条分支。

**章节来源**
- [parse.rs:97-103](file://verilite-frontend/src/parse.rs#L97-L103)
- [parse.rs:530-575](file://verilite-frontend/src/parse.rs#L530-L575)
- [parse.rs:605-626](file://verilite-frontend/src/parse.rs#L605-L626)
- [parse.rs:785-820](file://verilite-frontend/src/parse.rs#L785-L820)
- [ast.rs:123-128](file://verilite-frontend/src/ast.rs#L123-L128)
- [ast.rs:204-215](file://verilite-frontend/src/ast.rs#L204-L215)

### `Instance` 与 `Conn`

实例同时承载门级原语与用户模块实例，二者通过 `Callee` 区分，而参数覆盖与端口连接共用同一套 `Conn` 表示：

| 字段 | 含义 |
|---|---|
| `callee` | 门原语或模块名 |
| `params` | 实例参数覆盖，使用 `Conn` |
| `name` | 模块实例名；门原句可省略 |
| `conns` | 端口连接 |
| `span` | 源码区间 |

| `Conn` 变体 | 语法对应 |
|---|---|
| `Positional(expr)` | `.port`(形式上的位置顺序)、或延迟参数中的位置项 |
| `Named { port, expr }` | `.port_name(...)`；空连接 `expr` 为 `None` |

解析时先识别是否紧跟 `#(...)`，仅对模块实例接受参数覆盖；随后读取可选实例名，再由括号内的连接表决定命名连接还是纯顺序连接。若实例缺少名称且目标是模块而非门原语，会直接产生解析错误。

**章节来源**
- [ast.rs:134-173](file://verilite-frontend/src/ast.rs#L134-L173)
- [parse.rs:577-646](file://verilite-frontend/src/parse.rs#L577-L646)

### 赋值左侧、选择与拼接

`Assign.lhs` 允许单一左值或一级拼接，禁止嵌套拼接：

- `Lhs::One(Lvalue)`：标识符加可选的 `[i]` 或 `[msb:lsb]`。
- `Lhs::Concat { items, span }`：`{a, b[2:0]}`，内部每项仍可带一位或一段选择。

选择形式支持位选与范围选，排除了 `+:/-:` 增量选；拼接左侧与表达式拼接共享 `brace_depth` 约束，避免非法嵌套拼接。

**章节来源**
- [ast.rs:84-102](file://verilite-frontend/src/ast.rs#L84-L102)
- [parse.rs:828-907](file://verilite-frontend/src/parse.rs#L828-L907)
- [parse.rs:909-940](file://verilite-frontend/src/parse.rs#L909-L940)

## 架构总览

下面用类图集中说明语句与 `always` 相关的 AST 实体及其关系：

```mermaid
classDiagram
    class Assign {
        +lhs: Lhs
        +rhs: Expr
        +span: Span
    }

    class Nba {
        +lhs: Lhs
        +rhs: Expr
        +span: Span
    }

    class AlwaysCond {
        +cond: Expr
        +taken: Nba
        +update: Nba
        +span: Span
    }

    class Always {
        +edge: Edge
        +clock: Ident
        +async_reset: Ident
        +body: AlwaysBody
        +span: Span
    }

    class AlwaysBody {
        <<enum>>
        Plain
        Cond
    }

    class Instance {
        +callee: Callee
        +params: Conn[]
        +name: Ident
        +conns: Conn[]
        +span: Span
    }

    class Conn {
        <<enum>>
        Positional
        Named
    }

    class Lhs {
        <<enum>>
        One
        Concat
    }

    Assign --> Lhs : "目标"
    Assign --> Expr : "右端"
    Nba --> Lhs : "目标"
    Nba --> Expr : "右端"
    AlwaysBody --> Nba : "Plain 持有"
    AlwaysBody --> AlwaysCond : "Cond 持有"
    Always --> AlwaysBody : "拥有"
    Instance --> Callee : "驱动者"
    Instance --> Conn : "连接与参数"
    Conn --> Ident : "命名连接端口"
    Lhs --> Ident : "根标识符"
```

**图表来源**
- [ast.rs:104-173](file://verilite-frontend/src/ast.rs#L104-L173)
- [ast.rs:175-215](file://verilite-frontend/src/ast.rs#L175-L215)
- [ast.rs:204-215](file://verilite-frontend/src/ast.rs#L204-L215)

## 组件详细分析

### `assign`：模块级阻塞赋值

`Item::Assign` 是模块级阻塞赋值节点。它没有专门的阻塞/非阻塞标记；阻塞语义由「出现在模块顶层 `assign`」这一上下文表达。右侧统一存储为 `Expr`，位宽、常量求值和信号驱动都交给 `elaborate` 处理。

| 方面 | 实现特点 |
|---|---|
| 数量 | `item` 中对 `Assign` 使用循环并允许逗号，支持多个合并项 |
| 左端 | 由 `lhs()` 解析，支持位选、范围选择和一级拼接 |
| 右端 | 复用表达式文法，含算术、比较、三元运算符、拼接 |
| 失败路径 | 遇到 `+=`、`&=` 等复合赋值返回未支持语法，而不误报为简单语法错误 |

`expect_eq()` 与 `expect_le()` 将赋值运算符按位置分开：前者用于 `assign`，后者用于 `always` 内。

**章节来源**
- [parse.rs:530-566](file://verilite-frontend/src/parse.rs#L530-L566)
- [parse.rs:909-940](file://verilite-frontend/src/parse.rs#L909-L940)
- [parse.rs:954-985](file://verilite-frontend/src/parse.rs#L954-L985)
- [ast.rs:104-108](file://verilite-frontend/src/ast.rs#L104-L108)

### `nba_stmt`：`always` 中的非阻塞赋值

`nba_stmt()` 要求左端是非阻塞赋值，并且显式消耗尾部分号。若当前 token 是阻塞赋值 `=`，则返回「`always` 块内只接受非阻塞赋值」的诊断；若发现复合赋值，则由 `compound_assign()` 给出更具体的未支持原因。

这保证了同一源码中 `always` 与非阻塞赋值之间的匹配是强制性的：编译器不会把误写的 `=` 静默当作普通赋值忽略，而是直接终止解析并报告定位信息。

```mermaid
flowchart TD
    Start["进入 nba_stmt"] --> ReadLhs["解析目标左值"]
    ReadLhs --> CheckOp{"运算符是什么？"}
    CheckOp -->|"="| UseBlocking["阻塞赋值<br/>返回未支持语法"]
    CheckOp -->|"复合赋值"| UseCompound["复合赋值<br/>返回未支持语法"]
    CheckOp -->|"<="/=| ReadRhs["读取右端表达式"]
    ReadRhs --> ExpectSemicolon["必须出现 ';'"]
    ExpectSemicolon --> BuildNba["构造 Nba"]
    UseBlocking --> End["返回解析失败"]
    UseCompound --> End
    BuildNba --> End["返回 Nba"]
```

**图表来源**
- [parse.rs:810-826](file://verilite-frontend/src/parse.rs#L810-L826)
- [parse.rs:966-985](file://verilite-frontend/src/parse.rs#L966-L985)

**章节来源**
- [parse.rs:810-826](file://verilite-frontend/src/parse.rs#L810-L826)
- [parse.rs:966-985](file://verilite-frontend/src/parse.rs#L966-L985)

### `always` 块：敏感列表与两类体形状

#### 敏感列表

`always()` 强制以下形状：

1. 不允许 `@*`。
2. 敏感表只允许单个边沿：`posedge` 或 `negedge`。
3. 边沿后必须跟一个时钟标识符。
4. 可选地跟随 `or posedge async_reset`，此时 `async_reset` 会在 `Always` 上单独保存；其余任何附加内容都会被拒绝。
5. 水平触发、组合触发、多时钟或非单一事件均视为未支持的导入语法。

因此，`Always.edge` 只能表示上升沿或下降沿，不存在一般化的电平敏感列表。异步复位的 P0 导入行为由展开阶段报告为特定诊断，而非在 AST 里隐式建立执行模型。

#### 体形状

`AlwaysBody` 只放行两种形状：

- `Plain(Nba)`：单条 `q <= d;`。
- `Cond(AlwaysCond)`：`if (p) t; else u;`，其中 `else` 分支可有可无。

两者都由 `always_body()` 委托给 `stmt()` 解析，再分别包装。

#### 空块与注释

解析器不构造显式的 `SequenceBlock` 节点，也不对空 `begin/end` 序列进行建模：

- `stmt()` 接受单独的 `begin`，但要求其后只有一条语句并以 `end` 收尾；否则返回未支持语法。
- `begin` 不被当成语句体容器，只是 `always` 内一种受限包装形式。
- 空体、多层 `begin/end` 序列、`case`、`for`、`initial`、`#delay` 都不进 AST，而是在相应分支返回未支持语法。
- 词法层产生的注释由扫描流程处理，不会成为 `Statement` 节点；因此 AST 不会因注释而增加空白节点。

需要特别指出：文档目标中提到的「`sequence_block → { statement* }`」在本实现中并不是一个通用数组体节点，而是收敛到「一条非阻塞赋值」或「一个 `if … else?` 条件节点」。这种选择使 AST 更小、与后续 `if(p) x<=0; else x<=d;` 复位模式直接对齐。

```mermaid
flowchart TD
    Begin["always"] --> At["@(...)"]
    At --> EdgeCheck{"是否为 posedge/negedge？"}
    EdgeCheck -->|"否"| SensitiveError["敏感表只允许单一边沿"]
    EdgeCheck -->|"是"| Clock["读取时钟标识符"]
    Clock --> AsyncCheck{"是否有 or posedge rst？"}
    AsyncCheck -->|"有"| SaveAsync["保存异步复位标识符"]
    AsyncCheck -->|"无"| ExtraCheck
    SaveAsync --> ExtraCheck{"')' 前没有其他内容？"}
    ExtraCheck -->|"有"| SensitiveListError["敏感表超出子集"]
    ExtraCheck -->|"无"| BodyParse["解析 always_body"]
    BodyParse --> StmtKind{"第一条语句是什么？"}
    StmtKind -->|"非阻塞赋值"| Plain["AlwaysBody::Plain"]
    StmtKind -->|"if"| Cond["AlwaysBody::Cond"]
    Plain --> End["完成"]
    Cond --> End
    SensitiveError --> End
    SensitiveListError --> End
```

**图表来源**
- [parse.rs:700-760](file://verilite-frontend/src/parse.rs#L700-L760)
- [parse.rs:762-774](file://verilite-frontend/src/parse.rs#L762-L774)

**章节来源**
- [parse.rs:700-774](file://verilite-frontend/src/parse.rs#L700-L774)
- [parse.rs:776-809](file://verilite-frontend/src/parse.rs#L776-L809)
- [ast.rs:175-202](file://verilite-frontend/src/ast.rs#L175-L202)

### `AlwaysCond`：复位与使能的纯语法切片

`AlwaysCond` 只保存三样东西：条件表达式、`taken` 分支、`update` 分支。两个分支都可能是 `Option<Nba>`，因此允许写出 `if (ce) q <= d;` 这类没有 `else` 的使能形状。

复位判定不在此处完成：代码注释明确说明 `if (p) q <= 常量; else q <= d;` 的条件、常量比较与复位归一化都交给 `elaborate` 判断。这样 AST 就能同时表达「真的复位」和「假使能」，而不需要提前理解数据值。

```mermaid
sequenceDiagram
    participant Parser as "解析器 stmt()"
    participant If as "if 分支"
    participant Branch as "nba_branch()"
    participant Result as "CondStmt"

    Parser->>If: 匹配 if 关键字与条件表达式
    If->>Branch: 解析 then 分支
    Branch-->>If: 返回 Nba
    If->>If: 尝试匹配 else
    alt 存在 else
        If->>Branch: 解析 else 分支
        Branch-->>If: 返回 Nba
    else 不存在 else
        If->>Result: update 为 None
    end
    If-->>Result: cond + taken + update
```

**图表来源**
- [parse.rs:776-809](file://verilite-frontend/src/parse.rs#L776-L809)

**章节来源**
- [ast.rs:187-196](file://verilite-frontend/src/ast.rs#L187-L196)
- [parse.rs:776-809](file://verilite-frontend/src/parse.rs#L776-L809)

### `instance` 连接表解析

连接解析过程如下：

1. 先识别调用方：若当前 token 是门原语关键字，则进入 `Callee::Gate`；否则必须是一个标识符作为模块名。
2. 检查 `#(...)`：只有模块实例可以携带参数覆盖；门原语延迟或强度说明会被拒收。
3. 解析可选实例名。模块实例缺失名字时报错，门原语句名字可省。
4. 解析 `(...)` 中的连接表：命名为 `.port(expr)`，位置项按顺序收集。
5. 最后要求语句尾部的分号。

| 情况 | 行为 |
|---|---|
| `.port(expr)` | 记为 `Named { port, expr }` |
| `.port` | `expr` 为 `None`，表示存在但未连接 |
| 位置连接 | 记为 `Positional(expr)` |
| 门原句加 `#(...)` | 报未支持语法 |
| 模块实例无名字 | 报解析错误 |

**章节来源**
- [parse.rs:577-646](file://verilite-frontend/src/parse.rs#L577-L646)
- [ast.rs:134-173](file://verilite-frontend/src/ast.rs#L134-L173)

### 结合 `T4_05_behavior.v` 观察 AST

测试用例包含三个主要部分：

| 片段 | 语法现象 | AST 呈现方式 |
|---|---|---|
| `verilite_bram_stub` | `always @(posedge clk)` 内 `if (we && waddr < DEPTH)` 写入 RAM | `Item::Always`，`edge=posedge`，`body=Cond`，`cond` 含按位与与比较 |
| `assign q = ... ? mem[...] : {WIDTH{...}}` | 组合输出、三元表达式、寄存器索引与拼接 | `Item::Assign(Assign)`，`rhs` 为三元与表达式拼接 |
| `t405_behavior` | 两个 `verilite_bram_stub` / `verilite_dsp_stub` 实例、命名连接与中间线网 | `Item::Instance`，`Callee::Module`，`conns` 全为命名连接，配合多个 `Item::Assign` 和 `Item::Net` |

该文件的组合与时序混合体现为：**同一个模块项列表中既有 `Item::Always`，又有若干 `Item::Assign`，还有一组 `Item::Instance`**。AST 保持它们的声明顺序，但不决定它们在哪一个仿真步执行：

- 时序写入位于 `verilite_bram_stub` 的 `Always.body`。
- 组合输出位于 `assign`。
- 子模块实例由 `Instance.callee` 与 `conn` 描述，不涉及 `always`。

这意味着 `T4_05_behavior.v` 的 always 块与 assign 是彼此独立的模块项，只在展开阶段才按驱动关系连起来。

**章节来源**
- [T4_05_behavior.v:1-19](file://verilite-tests/fixtures/waveform/T4_05_behavior.v#L1-L19)
- [T4_05_behavior.v:21-28](file://verilite-tests/fixtures/waveform/T4_05_behavior.v#L21-L28)
- [T4_05_behavior.v:45-65](file://verilite-tests/fixtures/waveform/T4_05_behavior.v#L45-L65)

### parse 之后的 AST 片段示意

由于 `T4_05_behavior.v` 中的 `always` 定义位于被调用的 `verilite_bram_stub`，而 `t405_behavior` 本身只含实例、线网与 `assign`，下面以概念结构描述一次完整 `parse` 结果中的层次关系。此处仅展示字段归属，不复制具体字面量。

```mermaid
flowchart LR
    Top["Ast"] --> File["file：输入文件"]
    Top --> Modules["modules：模块列表"]
    Modules --> M1["verilite_bram_stub"]
    Modules --> M2["t405_behavior"]
    Modules --> M3["t405_behavior_tb"]

    M1 --> Items1["items：声明、always、assign"]
    M1 --> Decl1["reg 存储器"]
    M1 --> Alw["always @(posedge clk)"]
    M1 --> Cmb["assign 输出"]

    M2 --> Insts["instances：bram、dsp"]
    M2 --> Nets["wire"]
    M2 --> Assigns["assign 连线"]

    Alw --> Edge["edge"]
    Alw --> Clk["clock"]
    Alw --> Body["body"]
    Body --> Plain["Plain"]
    Body --> CondNode["Cond"]
```

**图表来源**
- [T4_05_behavior.v:1-19](file://verilite-tests/fixtures/waveform/T4_05_behavior.v#L1-L19)
- [T4_05_behavior.v:45-65](file://verilite-tests/fixtures/waveform/T4_05_behavior.v#L45-L65)

对应的字段层次如下：

| 节点 | 重要字段 |
|---|---|
| `Ast` | `file`、`modules` |
| `Module` | `name`、`params`、`ports`、`items` |
| `Item::Assign` | `lhs`、`rhs`、`span` |
| `Item::Instance` | `callee`、`params`、`name`、`conns`、`span` |
| `Item::Always` | `edge`、`clock`、`async_reset`、`body`、`span` |
| `AlwaysBody::Plain` | `Nba.lhs`、`Nba.rhs` |
| `AlwaysBody::Cond` | `AlwaysCond.cond`、`.taken`、`.update` |
| `Conn::Named` | `port`、`expr` |
| `Conn::Positional` | `expr` |

**章节来源**
- [ast.rs:10-12](file://verilite-frontend/src/ast.rs#L10-L12)
- [ast.rs:104-108](file://verilite-frontend/src/ast.rs#L104-L108)
- [ast.rs:134-173](file://verilite-frontend/src/ast.rs#L134-L173)
- [ast.rs:175-215](file://verilite-frontend/src/ast.rs#L175-L215)

### 与 elaborate 的衔接

`elaborate` 从 AST 构建项目，承担所有语义工作：

- 把 `Assign`、`Instance`、`Always` 中的信号名解析成驱动关系。
- 根据 `always` 敏感列表、`if` 条件与 `Output` 驱动推断 `ClockStimulus`、`ResetStimulus`、`EnableStimulus`。
- 插入 `Resize`，确定 `PortKind`，规范 DFF。
- 明确不支持异步复位的 P0 导入路径，并回传诊断。

换言之，AST 中的 `always` 只是一个带有边沿方向、时钟名和两条赋值分支的语法节点。调度时刻、复位优先级、时钟边缘触发的实际发生点都在 `elaborate` 和之后阶段决定。

| 问题 | 归属 |
|---|---|
| `@posedge` 是什么边沿 | AST 的 `Edge` |
| `if (rst)` 是不是复位 | `elaborate` 的 PortKind 推断与算法 |
| `assign` 是立即组合还是何时更新 | `elaborate` 驱动的线网语义 |
| `always` 内写多次会不会冲突 | `elaborate` / `validate` 的驱动规则 |
| `posedge clk or posedge rst` | `parse` 拒绝后，`elaborate` 对异步复位路径出具额外诊断 |

**章节来源**
- [elaborate.rs:1-20](file://verilite-frontend/src/elaborate.rs#L1-L20)
- [elaborate.rs:45-75](file://verilite-frontend/src/elaborate.rs#L45-L75)
- [elaborate.rs:200-212](file://verilite-frontend/src/elaborate.rs#L200-L212)

## 依赖关系分析

```mermaid
graph LR
    Tok["Token"] --> Parser["Parser"]
    Span["Span"] --> Parser
    Lexer["lex"] --> Parser
    Parser --> Assign["Assign"]
    Parser --> Nba["Nba"]
    Parser --> Always["Always"]
    Parser --> Instance["Instance"]
    Parser --> Module["Module"]
    Parser --> Item["Item"]
    Module --> Item
    Item --> Always
    Item --> Instance
    Item --> Assign
    Ast["Ast"] --> Module
    Parser --> Ast
    Elaborate["elaborate"] --> Ast
```

**图表来源**
- [ast.rs:1-12](file://verilite-frontend/src/ast.rs#L1-L12)
- [ast.rs:204-215](file://verilite-frontend/src/ast.rs#L204-L215)
- [parse.rs:1-26](file://verilite-frontend/src/parse.rs#L1-L26)
- [elaborate.rs:1-20](file://verilite-frontend/src/elaborate.rs#L1-L20)

| 依赖 | 方向 | 说明 |
|---|---|---|
| `lex` → `parse` | 词法 → 语法 | `parse` 内部先调用词法分析，失败即转成第一条诊断 |
| `parse` → `ast` | 语法 → 数据 | 构造 `Ast`、`Module`、`Item`、`Assign`、`Nba`、`Always`、`Instance` |
| `ast` → `elaborate` | 数据 → 语义 | 展开器按需求消费 AST，不反向修改 AST |
| 解析器自身 | `Stmt` → `Stmt` | 条件分支递归调用 `stmt()`，但禁止再次出现完整 `if` 分支 |

解析器内部的关键自引用发生在：

1. `item()` 中识别 `Item::Always` 后调用 `always()`。
2. `always()` 调用 `always_body()`。
3. `always_body()` 调用 `stmt()`。
4. `stmt()` 可能再读 `if`，并递归取分支。
5. `nba_branch()` 再调 `stmt()`，但只接受 `Nba`，拒绝嵌套 `Cond`。

没有形成无限递归，因为每一轮都必须产出 `Nba` 或 `CondStmt`，而 `CondStmt` 的分枝最终收敛到 `Nba`。

**章节来源**
- [parse.rs:97-103](file://verilite-frontend/src/parse.rs#L97-L103)
- [parse.rs:776-826](file://verilite-frontend/src/parse.rs#L776-L826)

## 性能与边界

- **解析复杂度**：模块项按声明顺序线性扫描，多数分支在首个 token 后即可确定走向，近似 O(n)。
- **括号计数**：`brace_depth` 只限制拼接层的嵌套深度，防止 `{ { a, b }, c }` 之类的深层拼接进入 AST，从而简化左值处理。
- **无错误恢复**：设计明确要求停在第一条错误，因此大文件的失败成本较低；代价是无法继续列出后续问题。
- **诊断成本**：`Fail::into_diag` 会为每条诊断计算行/列与源码片段；当文件很长时仍以单次诊断为主开销可控。
- **表达式求值**：AST 保留完整 `Expr` 树，不做常数折叠；求值放在 `elaborate`，避免解析期维护复杂符号表。

**章节来源**
- [parse.rs:24-46](file://verilite-frontend/src/parse.rs#L24-L46)
- [parse.rs:48-72](file://verilite-frontend/src/parse.rs#L48-L72)
- [parse.rs:828-840](file://verilite-frontend/src/parse.rs#L828-L840)

## 故障排查指南

| 症状 | 可能原因 | 定位思路 |
|---|---|---|
| `always` 报「只接受单一边沿形式」 | 使用了 `@*`、组合敏感表、`negedge` 外又附加其他事件，或写了多余 token | 检查 `@(…)` 内容是否只有 `posedge/negedge` 与一个时钟名 |
| `always` 报「块内只接受非阻塞赋值」 | 用了 `=` 或 `+=` 之类复合赋值 | 确认分支内确实写 `<=`，且不是多级 `else if` |
| `always` 报「`begin/end` 内只允许一条语句」 | 块内有多行语句 | 改为多条并列 `if (c) q <= x; else q <= y;` |
| `instance` 报「必须有实例名」 | 模块实例写成 `mod (.a(x));` | 补充实例名，例如 `inst (.a(x));` |
| `instance` 报「门级原语延迟不在子集」 | 原句加了 `#(...)` | 去掉门原句延迟，改用无延迟原语 |
| 拼接报「嵌套拼接不在子集」 | 左值出现 `{ {..}, .. }` | 把拼接扁平化到一层 |
| 分支报「分支里不能再套 if」 | 写了 `else if` | 拆成外层与内层的并行 `always`，或使用复位形 `if (r) q<=0; else q<=d;` |
| `always` 使用 `or posedge rst` | P0 未交付异步复位 | 改用同步复位并在 `posedge clk` 中判 `rst` |

需要注意的两个细节：

1. `else if` 虽然符合标准 Verilog，但在本实现中被当作未支持语法。这是有意限制，目的是让 AST 中的 `AlwaysCond` 始终保持「一个条件、至多两个赋值分支」的形状。
2. `if` 分枝必须是恰好一条 `Nba`。`begin` 可以包裹这条语句，但 `begin` 本身不构成语句数组体；因此 `begin q <= a; r <= b; end` 不会被解析成双语句序列。

**章节来源**
- [parse.rs:700-760](file://verilite-frontend/src/parse.rs#L700-L760)
- [parse.rs:762-826](file://verilite-frontend/src/parse.rs#L762-L826)
- [parse.rs:577-646](file://verilite-frontend/src/parse.rs#L577-L646)
- [parse.rs:828-907](file://verilite-frontend/src/parse.rs#L828-L907)

## 结论

该实现把「语句与 `always` 块」严格约束在最小子集上：

- `assign` 表示模块级阻塞赋值。
- `Nba` 表示 `always` 内的一条非阻塞赋值。
- `AlwaysCond` 表示一个条件和它的 then/else 赋值分支。
- `AlwaysBody` 只保留「单赋值」和「条件分支」两种形状。
- `Instance` 与 `Conn` 同时服务门原语、模块实例、参数覆盖和命名连接。
- `always` 的敏感表只接受单一边沿；异步复位在 P0 导入中不隐式生效。
- AST 完全保持源码顺序与形状，不包含调度、时钟翻转、复位优先级等运行时语义；这些由 `elaborate` 在第二阶段推导。

若需要扩展功能，建议优先评估三项影响：敏感事件集合、`always` 体结构集合以及赋值操作集合。三者都会改变 AST 的稳定接口与下游仿真或展开策略。