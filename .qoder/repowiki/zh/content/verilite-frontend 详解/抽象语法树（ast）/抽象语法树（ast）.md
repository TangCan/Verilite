# 抽象语法树（ast）

<cite>
**本文档引用的文件**   
- [ast.rs](file://verilite-frontend/src/ast.rs)
- [elaborate.rs](file://verilite-frontend/src/elaborate.rs)
- [netlist.rs](file://verilite-core/src/netlist.rs)
</cite>

## 目录
1. [设计目标：AST 只描述语法](#设计目标ast-只描述语法)
2. [顶层节点与模块顺序](#顶层节点与模块顺序)
3. [命名、方向与范围](#命名方向与范围)
4. [模块声明族](#模块声明族)
5. [线网与赋值](#线网与赋值)
6. [实例化族](#实例化族)
7. [时序块与 always](#时序块与-always)
8. [表达式族](#表达式族)
9. [ast → verilite-core 对照表](#ast--verilite-core-对照表)
10. [public 派生类型清单](#public-派生类型清单)
11. [结论](#结论)

## 设计目标：AST 只描述语法

`verilite-frontend/src/ast.rs` 定义 Verilog 最小子集的解析产物，对外暴露为 `Ast`。它承担两个职责：保存源码的原始形状，并把每个字面量绑定回源位置 `Span`。

关键约束是：**AST 不参与语义**。文档注释把这一边界写得很明确——位宽计算、参数求值、端口方向合并、`Resize` 插入、DFF 归一化以及 `PortKind` 推断都属于 `elaborate`（对应需求 §4.6.11 / FR-VF-10 和 FR-VF-11）。因此：

- 声明区间以 `Expr` 保存，而非 `usize`。`[W-1:0]` 在语法上合法，但真实位宽留到 `elaborate` 阶段结合参数与环境求解。
- 非 ANSI 端口的方向不是端口本身的属性，而是由 `PortList::Names` 中的名字顺序 + 模块体内 `input`/`output` 声明联合表示。
- 初始值只在“原文写了才记录”；`Elab` 阶段再用初值构造 DFF 或常量驱动。

这种设计使 `parse(source) → Ast` 保持纯粹的语法工作，而 `Ast → CircuitGraph` 的职责集中在 `elaborate.rs`。

**本节来源**
- [ast.rs:1-10](file://verilite-frontend/src/ast.rs#L1-L10)

## 顶层节点与模块顺序

```mermaid
classDiagram
    class Ast {
        +string file
        +Vec~Module~ modules
    }
    class Module {
        +Ident name
        +Vec~ParamDecl~ params
        +PortList ports
        +Vec~Item~ items
        +Span span
    }
    class Item {
        <<enum>>
    }
    class ParamDecl {
        +bool local
        +Ident name
        +Expr value
        +Span span
    }
    class PortList {
        <<enum>>
    }
    class Span

    Ast --> Module : "声明顺序即文件顺序"
    Module --> ParamDecl : "按声明顺序"
    Module --> PortList : "入口端口"
    Module --> Item : "模块体"
    ParamDecl --> Span : "定位"
```

`Ast` 由两部分组成：

| 字段 | 类型 | 含义 |
| --- | --- | --- |
| `file` | `String` | 当前输入文件路径，用于诊断定位 |
| `modules` | `Vec<Module>` | 模块集合，向量顺序即为文件中出现的声明顺序 |

`Ast` 没有对 `modules` 排序，这一点很重要。`elaborate` 通过遍历同一 `order` 收集被引用过的模块名，再筛选出未被实例化的模块作为顶层。因此 `modules` 的顺序正是需求 FR-VF-11 中“primary 择位依据”的基础：当存在多个未被实例化的模块时，选择第一个未使用项作为 top，且 P0 仅允许单顶层。

`Module` 的四个核心字段构成模块骨架：名称、参数字典、端口列表与模块体语句。所有节点统一携带 `Span`，方便诊断输出行号与列号。

**图表来源**
- [ast.rs:12-20](file://verilite-frontend/src/ast.rs#L12-L20)
- [ast.rs:213-223](file://verilite-frontend/src/ast.rs#L213-L223)

**本节来源**
- [ast.rs:12-20](file://verilite-frontend/src/ast.rs#L12-L20)
- [ast.rs:213-223](file://verilite-frontend/src/ast.rs#L213-L223)
- [elaborate.rs:150-230](file://verilite-frontend/src/elaborate.rs#L150-L230)

## 命名、方向与范围

这三个类型是整个 AST 的原子单位。

| 类型 | 内容 | 用途 |
| --- | --- | --- |
| `Ident` | `text` + `span` | 标识符本身与其源码位置；也是模块名、端口名、信号名、时钟名的统一载体 |
| `Dir` | `Input` / `Output` | 端口方向；`elaborate` 阶段再转为 `circuit::Direction` |
| `NetKind` | `Wire` / `Reg` | 线网类别，决定赋值是否产生可存储实体（如 DFF） |
| `Range` | `msb: Expr, lsb: Expr, span` | 闭区间 `[msb:lsb]`，两端均为 `Expr`，以便支持 `[W-1:0]` 类参数化位宽 |

其中 `Range` 的设计意图值得强调：若把位宽直接存成整数，就无法区分“常数区间”与“依赖参数的区间”。把它保留为 `Expr`，可以让解析阶段零猜测地原样存档，随后交给 `elaborate` 结合 `ModKey` 的参数环境求值。

```mermaid
flowchart TD
    A["解析得到 Range"] --> B{"msb 与 lsb 都是 Expr"}
    B --> C["不在此处求值"]
    C --> D["elaborate 中按 ModKey 环境求值"]
    D --> E["得到 u32 位宽"]
```

**图表来源**
- [ast.rs:22-48](file://verilite-frontend/src/ast.rs#L22-L48)

**本节来源**
- [ast.rs:22-48](file://verilite-frontend/src/ast.rs#L22-L48)

## 模块声明族

### 端口声明与两种端口列表

`PortDecl` 同时表达 ANSI 与非 ANSI 两段信息：`dir` 来自方向关键字，`kind` 仅在 ANSI 形式里出现，`init` 记录 ANSI 形式的声明初值。`PortList` 是二选一枚举：

- `Ansi(Vec<PortDecl>)`：每个元素自带方向、可选类型和初值。
- `Names(Vec<Ident>)`：只存参数顺序，方向完全由模块体内的 `input a; input b; output q;` 这类声明补齐。

这样保留原文形状的意义在于：后续生成阶段可以恢复非 ANSI 风格的端口组织，而不必假设所有端口都有类型关键字。FR-VF-09 要求支持类似 `output reg [3:0] q = 0` 的声明初值，该初值通过 `PortDecl::init: Option<Expr>` 保留。

### 参数与模块

`ParamDecl` 保存 `local`、`name`、`value: Expr`。参数值仍是 `Expr`，与 `Range` 保持一致策略——只存文本与位置，不在解析期求值。

`Module` 的字段顺序体现结构语义：

1. `name`：模块唯一名。
2. `params`：形参。
3. `ports`：接口。
4. `items`：主体内部项。
5. `span`：整个模块的源码区间。

### 模块体内部项

`Item` 是一个统一枚举，把模块内的六种声明统一进一个有序数组：

| 变体 | 语义 |
| --- | --- |
| `Port(PortDecl)` | ANSI 形式下的端口声明 |
| `Net(NetDecl)` | `wire` / `reg` 多变量声明 |
| `Param(ParamDecl)` | 模块级参数 |
| `Assign(Assign)` | 组合逻辑连续赋值 |
| `Instance(Instance)` | 门级或子模块实例 |
| `Always(Always)` | 同步/组合行为语句 |

**本节来源**
- [ast.rs:49-118](file://verilite-frontend/src/ast.rs#L49-L118)
- [ast.rs:203-212](file://verilite-frontend/src/ast.rs#L203-L212)
- [ast.rs:214-223](file://verilite-frontend/src/ast.rs#L214-L223)

## 线网与赋值

### 线网声明

`NetDecl` 与 `NamedNet` 分离的原因是 Verilog 允许一条语句声明多个同类型线网。`NetDecl` 持有 `kind: NetKind` 和 `nets: Vec<NamedNet>`，每个 `NamedNet` 有可选位宽和可选初值。

| 字段 | 说明 |
| --- | --- |
| `kind` | `Wire` 或 `Reg` |
| `nets` | 可能包含多个同名段，每个段带独立名、范围和初值 |
| `span` | 整条声明语句的位置 |

### 左值与选址

左值抽象分为两层：

- `Lvalue`：基础名加一次可选选址。
- `Sel`：可以是 `Bit(Box<Expr>)` 取单个 bit，也可以是 `Part { msb, lsb }` 取一段区间。

两者都接受 `Expr` 作为下标，这是“位宽延迟求值”的延续。赋值左侧进一步封装为 `Lhs`，只开放两类形式：单个 `Lvalue` 或一级拼接 `{...}`。拼接不允许递归嵌套拼接，既简化了解析，也符合本子集的限制。

### 赋值

`Assign` 由 `lhs: Lhs` 与 `rhs: Expr` 构成。它是组合赋值的语法载体；进入 `elaborate` 后，右值上下文位宽会沿 `Expr` 树回传给 `lhs`，从而在无显式位宽的情况下推导宽度。

```mermaid
flowchart TD
    Start(["Assign"]) --> LhsCheck{"Lhs 类型"}
    LhsCheck -->|One| OneTarget["对单一 Lvalue 建驱动"]
    LhsCheck -->|Concat| ConcatTarget["对各 items 分别解析"]
    ConcatTarget --> OneTarget
    OneTarget --> RightValue["解析 rhs: Expr"]
    RightValue --> ContextWidth["从上下文得到目标位宽"]
    ContextWidth --> Driver["登记该 net 的第 n bit 驱动源"]
```

**图表来源**
- [ast.rs:90-137](file://verilite-frontend/src/ast.rs#L90-L137)

**本节来源**
- [ast.rs:90-137](file://verilite-frontend/src/ast.rs#L90-L137)

## 实例化族

实例化覆盖门级调用与子模块调用两种情况，因此用三层表示：

| 类型 | 作用 |
| --- | --- |
| `GateKind` | `and/nand/or/nor/xor/xnor/not/buf`，提供 `word()` 生成对应文字 |
| `Callee` | `Gate(GateKind)` 或 `Module(Ident)` |
| `Conn` | 端口连接或实例参数覆盖，统一为位置式与命名式两种写法 |
| `Instance` | 调用方、参数覆盖、可选实例名、端口连接、位置 |

`Conn` 的命名分支 `Named { port, expr }` 中 `expr` 可空，正好映射 IEEE 中 `.port` 不带连接的情形。规范明确把这种“空连接”视为**未连接**，由 `elaborate` 决定是否报错或填充默认。

实例名 `name: Option<Ident>` 可为空。代码注释特别指出：门级原语允许省略名字，此时解析不会报错。参数覆盖与端口连接复用 `Conn`，是因为两者的词法形态确实一致——`#(.N(v), w)` 与 `(.a(w))` 只有前缀符号不同。

```mermaid
classDiagram
    class Instance {
        +Callee callee
        +Vec~Conn~ params
        +Option~Ident~ name
        +Vec~Conn~ conns
        +Span span
    }
    class Callee {
        <<enum>>
    }
    class GateKind {
        <<enum>>
        +word() string
    }
    class Conn {
        <<enum>>
    }

    Instance --> Callee : "指定 Gate 或 Module"
    Instance --> Conn : "含 params 与 conns"
    Callee --> GateKind : "Gate 变体"
```

**图表来源**
- [ast.rs:120-188](file://verilite-frontend/src/ast.rs#L120-L188)

**本节来源**
- [ast.rs:120-188](file://verilite-frontend/src/ast.rs#L120-L188)

## 时序块与 always

时序语法被压缩为尽可能小的结构体族：

| 类型 | 字段 | 说明 |
| --- | --- | --- |
| `Nba` | `lhs`, `rhs`, `span` | 非阻塞赋值，语法载体 |
| `AlwaysBody` | `Plain(Nba)` 或 `Cond(Box<AlwaysCond>)` | 只放行两种形状 |
| `AlwaysCond` | `cond`, `taken`, `update`, `span` | `if/taken` 与 `else/update`，两者均可缺 |
| `Always` | `edge`, `clock`, `async_reset`, `body` | 敏感边、时钟名、可选异步复位、体 |

这里有两个重要的“只做语法”细节：

1. `AlwaysCond` 是**纯读法**。`taken` 是 `if` 分支，`update` 是 `else` 分支；谁存在由语法判定，不等于复位或使能。
2. 是否把 `if (rst) q <= 0; else q <= d;` 认定为复位、把 `if (ce) q <= d;` 认定为使能，全部留在 `elaborate` 中判断。

需求 FR-VF-02 限定只接受这两种 `always` 体形态，因此在 AST 里用 `enum` 而不是任意嵌套语句树来强制这一限制。

```mermaid
flowchart TD
    Entry(["解析 Always 体"]) --> Shape{"语句形状"}
    Shape -->|q &lt;= d;| Plain["AlwaysBody::Plain"]
    Shape -->|if ... then ... else ...| Cond["AlwaysBody::Cond"]
    Cond --> HasIf{"if 分支是否存在"}
    Cond --> HasElse{"else 分支是否存在"}
    HasIf --> T["AlwaysCond.taken"]
    HasElse --> U["AlwaysCond.update"]
    T --> DecideLater["复位还是普通条件交给 elaborate 判定"]
    U --> DecideLater
```

**图表来源**
- [ast.rs:189-205](file://verilite-frontend/src/ast.rs#L189-L205)

**本节来源**
- [ast.rs:166-205](file://verilite-frontend/src/ast.rs#L166-L205)
- [ast.rs:206-212](file://verilite-frontend/src/ast.rs#L206-L212)

## 表达式族

表达式族负责承载数据流：

- **一元运算符** `UnOp`：`Plus`、`Minus`、`Not`、`BitNot`。
- **二元运算符** `BinOp`：`Add`、`Sub`、`Mul`、`Band`、`Bor`、`Bxor`、`Shl`、`Shr`、`Eq`、`Ne`、`Lt`、`Le`、`Gt`、`Ge`。
- **表达式节点** `Expr`：`Num`、`Name`、`Select`、`Concat`、`Unary`、`Binary`、`Ternary`。

`!` 的语义在 AST 层已经做出明确约定：注释写明 `Not` 输出恒 1 bit，对应需求 §4.6.4 中的 `LogicNot`。也就是说，“输出位宽”虽然仍由 `elaborate` 统一确定，但这一操作数的语义种类在 AST 上已被固定为逻辑非，而非按位取反。`~` 则属于 `BitNot`。

`Expr::span()` 是唯一的辅助 API：它把叶子节点的 `Span` 向上聚合，让调用者无需深入表达式树就能拿到整棵子表达式的最外位置。这个方法是诊断与错误修复的重要基础设施。

| 表达式节点 | 字段 | 用途 |
| --- | --- | --- |
| `Num { lit, span }` | 来自 `lex::Num` | 二进制、十进制等字面量 |
| `Name(Ident)` | 标识符 | 引用已声明线网、端口或参数 |
| `Select { base, sel, span }` | 基础名 + 选址 | `a[i]`、`b[hi:lo]` 形式的访问 |
| `Concat { items, span }` | 子表达式数组 | 拼接 |
| `Unary { op, arg, span }` | 一元算符 | `+ - ! ~` |
| `Binary { op, lhs, rhs, span }` | 二元算符 | 算术、位运算、比较 |
| `Ternary { cond, yes, no, span }` | 三元条件 | `cond ? yes : no` |

```mermaid
classDiagram
    class Expr {
        <<enum>>
    }
    class UnOp {
        <<enum>>
    }
    class BinOp {
        <<enum>>
    }
    class Sel {
        <<enum>>
    }
    class Ident {
        +string text
        +Span span
    }
    class Num {
    }

    Expr --> UnOp : "Unary"
    Expr --> BinOp : "Binary"
    Expr --> Sel : "Select"
    Expr --> Ident : "Name"
    Expr --> Num : "Num"
```

**图表来源**
- [ast.rs:225-298](file://verilite-frontend/src/ast.rs#L225-L298)

**本节来源**
- [ast.rs:225-298](file://verilite-frontend/src/ast.rs#L225-L298)

## ast → verilite-core 对照表

`elaborate.rs` 顶部注释说明了映射责任：`Ast` 只给出形状，`elaborate` 生产 `Project`，最终由 `verilite-core` 中的图结构承接结果。

| AST | elaborate 阶段的产出 | 下游位置 |
| --- | --- | --- |
| `Ast.modules` | `pick_root` 选择顶层模块 | `Ctx::run` 建立 `Project.graphs` 与 `Project.root` |
| `Module.name` | 模块键与 `GraphId` 映射 | `Shared.keys`、`CircuitGraph` |
| `ParamDecl.value` | 按 `ModKey` 求值为 `Env` | `ModKey.env` |
| `PortDecl.dir` | 转为 `circuit::Direction` | `PortInfo.dir` |
| `PortDecl.range/init` | 推导宽度、初值与 `PortSpec` | `PortInfo.width/init` |
| `PortDecl.kind` | `Wire`/`Reg` 影响 DFF 初始化 | `Net.init` |
| `Assign.rhs/lhs` | 逐 bit 登记 `Net.drive` | `Val.bits()` |
| `Instance` | 生成子图、`SubmoduleRef`、`FlatNode.ports` | `Shared.module_graph` |
| `Conn.expr == None` | 标记为未连接 | `Pending` 解析 |
| `Nba` / `AlwaysCond` | 识别 Clock/Reset/Enable | `KindUse` 证据 |
| `UnOp.Not` | 产出 `LogicNot` | 需求 §4.6.4 |
| `BinOp.*` | 对应原语与比较节点 | `PrimitiveParams` |
| `Range` | 求值后确定 `width` | `Val` 视图 |
| `Ident` | 最终成为 `Node.name` 或端口名 | 各类 `*Info` |

最终输出的最小网表形式位于 `verilite-core`：

| 类型 | 含义 |
| --- | --- |
| `FlatNode` | 节点、参数与端口列表 |
| `FlatPort` | 端口名、宽度、`PortKind`、方向 |
| `Signal` | 仅位宽；驱动关系不写在信号自身 |
| `FlatEndpoint` | 节点 + 端口号的连线端点 |
| `FlatNetlist` | 节点、信号、`drivers`、`loads`、`ends`、激励 |

`Signal` 仅携带位宽的决策是刻意的：驱动关系由 `drivers`、`loads`、`ends` 三个索引承载，避免信号与连接关系互相耦合。这也解释了为什么 AST 只需要保留 `range` 而不需要立即保存驱动拓扑。

**本节来源**
- [elaborate.rs:1-20](file://verilite-frontend/src/elaborate.rs#L1-L20)
- [elaborate.rs:150-230](file://verilite-frontend/src/elaborate.rs#L150-L230)
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)

## public 派生类型清单

下表列出 `ast.rs` 对外公开的类型、其可见性及其一句话用途。

| 类型 | 用途 |
| --- | --- |
| `Ast` | 顶层解析产物，保存文件名与模块声明序列 |
| `Module` | 模块边界：名、参数字典、端口列表和模块体 |
| `Item` | 模块体中六种声明的统一容器 |
| `ParamDecl` | 模块级参数，含 `local` 标志、名与 `Expr` 值 |
| `PortDecl` | ANSI 端口：方向、可选类型、区间、名、初值和位置 |
| `PortList` | 端口列表的 ANSI 与 Names 两种书写形式 |
| `NamedNet` | 一条 `wire`/`reg` 声明中的一个具名成员 |
| `NetDecl` | 一组同类型线网的批量声明 |
| `Lvalue` | 带可选选址的基础左值 |
| `Sel` | bit 选择或区间选择 |
| `Lhs` | 赋值左侧：单一目标或一级拼接 |
| `Assign` | 组合连续赋值 |
| `Instance` | 门级或子模块实例：调用、参数、名、连接、位置 |
| `GateKind` | 内置门原语集合 |
| `Callee` | `Gate` 或 `Module` 调用方式 |
| `Conn` | 位置式或命名式的端口/参数连接 |
| `Nba` | 非阻塞赋值语句 |
| `Always` | 带敏感边、时钟、可选复位和体的时序语句 |
| `AlwaysBody` | `always` 体的 Plain 或 Cond 两种语法形状 |
| `AlwaysCond` | `if/taken` 与 `else/update` 的纯语法拆分 |
| `Ident` | 带源码位置的标识符 |
| `Dir` | 端口方向：Input 或 Output |
| `NetKind` | 线网类型：Wire 或 Reg |
| `Range` | 声明位宽区间 `[msb:lsb]` |
| `UnOp` | 一元算术与逻辑运算符 |
| `BinOp` | 算术、位运算和比较运算符 |
| `Expr` | 完整表达式语法树，并提供统一的 `span()` |

这些类型全部实现或需要 `Debug`/`Clone`/`PartialEq`，部分还需要 `Eq`/`Copy`。它们共同保证 `Ast` 可以被测试夹具构造、序列化前后对比，以及由 `elaborate` 无歧义消费。

**本节来源**
- [ast.rs:12-298](file://verilite-frontend/src/ast.rs#L12-L298)

## 结论

`verilite-frontend/src/ast.rs` 是一份刻意保持“低语义”的语法树定义。它保存：

- 模块顺序；
- 端口与参数声明；
- 线网与赋值；
- 实例化与连接；
- `always` 语句的语法形状；
- 完整的表达式语法；
- 全部字面量和标识符的源码位置。

它不做：

- 位宽求值；
- 参数替换；
- 端口方向合并；
- `Resize` 插入；
- DFF 归一化；
- `PortKind` 推断。

这一定界让 `parse` 稳定、`elaborate` 集中，也让 `Ast → CircuitGraph` 的映射集中在 `elaborate.rs` 中，`verilite-core` 只接收已经完成语义工作的 `Project` 与 `FlatNetlist`。对扩展而言，新语法应在 `ast.rs` 新增类型，新语义应在 `elaborate.rs` 消费这些类型并写入 `circuit` 层模型。

**本节来源**
- [ast.rs:1-10](file://verilite-frontend/src/ast.rs#L1-L10)
- [elaborate.rs:1-20](file://verilite-frontend/src/elaborate.rs#L1-L20)