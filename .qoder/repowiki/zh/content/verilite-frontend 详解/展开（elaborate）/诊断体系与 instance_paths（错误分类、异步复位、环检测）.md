# 诊断体系与 instance_paths（错误分类、异步复位、环检测）

<cite>
**本文档引用的文件**
- [elaborate.rs](file://verilite-frontend/src/elaborate.rs)
- [diagnostic.rs](file://verilite-core/src/diag.rs)
- [validate.rs](file://verilite-core/src/validate.rs)
- [elaborate_tests.rs](file://verilite-frontend/src/elaborate_tests.rs)
</cite>

## 目录
1. [引言](#引言)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [组件详解](#组件详解)
6. [依赖分析](#依赖分析)
7. [性能考虑](#性能考虑)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)
10. [附录：两级子模块电路的 graphs + stimulus 示意](#附录两级子模块电路的-graphs--stimulus-示意)

## 引言

本节聚焦 `verilite-frontend/src/elaborate.rs` 中「诊断体系」与 `instance_paths` 两个相互关联的主题。展开阶段（`Ast → Project`）是 Verilog 源码进入图形化编辑器的关键门槛：它负责把源码语法树转换成带图（`CircuitGraph`）、节点（`Node`）、端口（`Port`）、线网（`Wire`）、激励配置（`StimulusConfig`）的中间表示。所有在“语法合法但语义非法”的情形下需要拒绝或警告的错误，都在这里通过统一的诊断接口输出，再由 `validate` 阶段补充多驱动等运行时可恢复的问题。

本节的读者对象既包括需要理解“为什么报错”的使用者，也包括需要在此之上新增校验逻辑的开发人员。文档以源码事实为依据，逐项说明统一诊断构造、错误码分布、异步复位诊断、实例化期错误、环检测点以及 `instance_paths` 的实现细节，并在末尾给出可直接对照的实际诊断消息原文与一个两级子模块电路的结构示意。

## 项目结构

`elaborate.rs` 是一个约 2150 行的单一源文件，职责边界清晰：入口函数、上下文 `Ctx`、建图状态机 `Build`、共享环境 `Shared`、表达式求值工具函数、以及可选测试导出的 `instance_paths`。它依赖 `verilite-core` 暴露的数据类型与诊断代码枚举，因此诊断体系的实现位于 `core`，而错误码的分配位置集中在本文件的各处 `self.ctx.diag(...)` 调用点。

```mermaid
graph TB
    subgraph "导入/解析层"
        Import["import.rs"]
        Parse["parse.rs"]
        Ast["ast.rs"]
    end

    subgraph "展开层 verili te-frontend"
        Elaborate["elaborate.rs<br/>Ctx / Build / Shared"]
    end

    subgraph "核心层 verilite-core"
        Diag["diag.rs<br/>DiagCode / Diagnostic"]
        Validate["validate.rs<br/>check_all / multi_driven_ports"]
        Graph["graph.rs / project.rs / stimulus.rs"]
    end

    subgraph "消费层"
        GUI["UI 面板与画布"]
        Tests["elaborate_tests.rs"]
    end

    Import --> Parse --> Ast --> Elaborate
    Elaborate --> Diag
    Elaborate --> Graph
    Graph --> GUI
    Graph --> Tests
    Validate --> GUI
    Validate --> Tests
```

**图表来源**
- [elaborate.rs:1-30](file://verilite-frontend/src/elaborate.rs#L1-L30)
- [diagnostic.rs:13-46](file://verilite-core/src/diag.rs#L13-L46)
- [validate.rs:332-349](file://verilite-core/src/validate.rs#L332-L349)

**小节来源**
- [elaborate.rs:1-30](file://verilite-frontend/src/elaborate.rs#L1-L30)

## 核心组件

展开阶段的运行入口对外暴露两个符号：

- `elaborate(ast, source)`：接受已解析的 `Ast` 与携带源码片段的 `Source`，返回 `Result<Project, Vec<Diagnostic>>`。失败时只携带第一条诊断，与 `parse` 同口径（不做错误恢复）。
- `async_reset_diagnostic(ast, source)`：仅做一次性检查，返回 `Option<Diagnostic>`，用于在更早的阶段快速提示异步复位 P0 未交付。

内部被组织为三层对象：

| 名称 | 作用域 | 职责摘要 |
| --- | --- | --- |
| `Ctx` | 模块级 | 持有 `source`、模块表、声明顺序；提供 `diag` 统一构造诊断、`run` 总调度、`pick_root` 顶层判定 |
| `Shared` | 全局共享 | 管理 `graphs` 注册表、`keys→id` 映射、建图栈、`root_key`、`root_clocks/resets/enables` 列表 |
| `Build` | 单图建造期 | 维护当前图的网表、待连端口、`used` 命名集合、边界用法证据，并按序执行参数求值、端口收集、线网声明、语句遍历、待连合并、边界推断 |

此外还有若干只在本模块使用的小型数据结构：`ModKey`（模块名+参数覆盖环境）、`Src`/`SrcRef`/`Val`（位级驱动视图）、`Net`（位宽+每 bit 驱动源+初值）、`Pending`（待连端口）、`KindUse`（边界用法证据）、`BoundaryRef`（边界节点登记）。

**小节来源**
- [elaborate.rs:30-45](file://verilite-frontend/src/elaborate.rs#L30-L45)
- [elaborate.rs:220-280](file://verilite-frontend/src/elaborate.rs#L220-L280)
- [elaborate.rs:300-360](file://verilite-frontend/src/elaborate.rs#L300-L360)
- [elaborate.rs:360-430](file://verilite-frontend/src/elaborate.rs#L360-L430)

## 架构总览

展开流程按“先驱动、后连线”的两遍策略组织，这是为避免 `assign` 前向引用导致强制源码拓扑排序。整个生命周期如下。

```mermaid
flowchart TD
    Start(["elaborate(ast, source)"]) --> New["Ctx::new()<br/>构建 modules + order"]
    New --> Run["Ctx::run()"]
    Run --> Seen{"模块重复定义?"}
    Seen -->|"是"| ErrDup["报 Other: 模块 X 重复定义"]
    Seen -->|"否"| Root["pick_root()<br/>过滤 referenced 集合"]
    Root --> RootOk{"top == 1 ?"}
    RootOk -->|"0"| ErrRing["报 Other: 找不到顶层…环"]
    RootOk -->|">1"| ErrMulti["报 Other: 存在多个未被实例化的顶层模块"]
    RootOk -->|"1"| Sh["Shared::module_graph()"]
    Sh --> Build["Build::run()"]
    Build --> Eparams["eval_params()"]
    Eparams --> Ports["collect_ports()"]
    Ports --> Nets["declare_nets()"]
    Nets --> Stmt["遍历 Assign / Instance / Always"]
    Stmt --> Pending["connect_pending()"]
    Pending --> Kind["infer_boundary_kinds()"]
    Kind --> Ok(["Project{graphs, root, next_graph_id, stimulus}"])
```

**图表来源**
- [elaborate.rs:220-280](file://verilite-frontend/src/elaborate.rs#L220-L280)
- [elaborate.rs:285-350](file://verilite-frontend/src/elaborate.rs#L285-L350)
- [elaborate.rs:450-520](file://verilite-frontend/src/elaborate.rs#L450-L520)

## 组件详解

### 统一诊断构造：`Ctx::diag`

统一诊断入口位于 `Ctx`，所有错误路径都应经此方法，而非直接拼接字符串。其行为分为四步：

1. 通过 `self.source.locate(span.start)` 取得 `{file, line, column}`。
2. 格式化为 `"原始信息（file:line:col）"` 形式的消息主体。
3. 调用 `self.source.snippet(span.start).trim()` 取源码片段；若 trim 后非空，则追加中文冒号 `：` 再拼上片段。
4. 用 `Diagnostic::error(code, message)` 构造并设置 `d.source = Some(loc)`。

关键点：**`file:line:col` 占位由 `diag` 自动附加，是所有诊断消息的必要组成部分**。任何绕过 `diag` 的手动构造（例如测试断言里读 `message` 字段）都可能缺少该占位，应优先改用 `diag`。

```mermaid
flowchart TD
    Call(["Ctx::diag(code, msg, span)"]) --> Loc["source.locate(span.start)<br/>= {file,line,column}"]
    Loc --> Msg["format('{}（{}:{}:{})', msg, ...)"]
    Msg --> Snip["source.snippet(span.start).trim()"]
    Snip --> Empty{"snippet 非空?"}
    Empty -->|"是"| Push["message.push('：')<br/>append snippet"]
    Empty -->|"否"| Skip["不追加片段"]
    Push --> Build["Diagnostic::error(code, message)"]
    Skip --> Build
    Build --> Set["d.source = Some(loc)"]
    Set --> Ret(["返回 Diagnostic"])
```

**图表来源**
- [elaborate.rs:240-257](file://verilite-frontend/src/elaborate.rs#L240-L257)

**小节来源**
- [elaborate.rs:240-257](file://verilite-frontend/src/elaborate.rs#L240-L257)

### 错误码分布对照表

`DiagCode` 的定义位于 `verilite-core/src/diag.rs`，共 20 个取值。展开阶段主要使用其中四个。下表汇总实际调用点的归类。

| 错误码 | 触发位置 | 典型文案要点 |
| --- | --- | --- |
| `ParamInvalid` | `range_width`、`literal`、`int`、`drive`、`always`、`submodule`、`gate`、`boundary_uses` 等 | 端口重复声明、位区间非法、位选越界、“Xxx 不是已求值的参数”、复位常量非字面量、空拼接/参数覆盖为空、门的输出不能是空连接 |
| `WidthMismatch` | `declare_nets`、`width_err`、`push_pending`、`submodule` 输出侧 | "`{}` 的端口位宽 N 与 wire/reg 声明位宽 M 不一致”、"`{}` 重复声明且位宽不一致：先前 N 位、这次 M 位”、“位宽不一致：源 N 位、目标 M 位”、“子模块输出端口 X 为 N 位、接到的目标为 M 位；输出侧不做宽度适配” |
| `UnsupportedSyntax` | `int`（常量表达式中的位选/拼接）、`always`（if 缺少 else、两支赋不同信号、非常量右值、复位条件非单个信号名）、`gate`（门连接数不符） | “位选 / 拼接不能出现在参数或位宽这类常量表达式里”、“`if` 缺少配对的 `else` 更新分支”、“`if` / `else` 两支赋给了不同信号，不是复位形状”、“`if` 分支的右值不是常量”、“复位条件必须是单个信号名”、"`{}` 门只支持 N 个输入，这里给了 M 个连接” |
| `Other` | `run`、`pick_root`、`Shared::module_graph`、`resolve` | “模块 `{}` 重复定义”、“每个模块都被实例化，找不到顶层：模块实例化之间存在环”、“存在多个未被实例化的顶层模块（A、B）”、“模块实例化出现环：A → B → C”、“实例化了未定义的模块 X”、“未知信号 X”、“信号 `{n}` 的直连别名成环” |

注意：**“未知信号”** 实际上出现在两处——`drivers_of` 与 `resolve`，二者均使用 `ParamInvalid`，而非 `Other`；只有 **“信号直连别名成环”** 使用 `Other`。这与需求描述略有出入，文档以源码为准。**“多驱动警告”** 不在展开阶段产生，而是由 `validate` 在导入阶段产生（见后续章节）。

#### 各错误码的详细触发清单

`ParamInvalid` 相关：

- 端口重复声明：`collect_ports` 内 `seen.insert` 失败时。
- 位区间非法：`range_width` 中 `msb < lsb` 或 `msb - lsb + 1 > u32::MAX`。
- 位选越界：`drive` 中 `bit >= width`。
- “Xxx 不是已求值的参数”：`int` 中 `Expr::Name` 不在 `env`。
- 复位常量非字面量：`always` 中对 `taken.rhs` 要求 `Expr::Num`，否则走 `UnsupportedSyntax` 分支“无法判定为复位”。
- 空拼接 / 参数覆盖为空：`submodule` 中 `Conn::Named { expr }` 的 `expr` 为 `None`。
- 位区间反向：`width_of` 中 `m < l`。
- 参数常量表达式溢出：`int` 中 `checked_*` 返回 `None`。
- 声明初值必须为数字字面量：`literal` 非 `Expr::Num`。
- 字面量含 x/z 不能用于参数：`num_int`。
- 字面量位宽为 0：`lit_vec`。
- 根端口源宽度非 1：`source`。
- 门输出/输入不能为空连接：`gate`。
- 门的输出必须为信号名或位选：`gate` 中 `expr_lhs` 失败。
- 子模块位置式连接多于端口数：`submodule`。
- 子模块端口未定义：`submodule`。
- 端口被重复连接：`submodule`。
- 子模块输出端口必须接到信号名或位选：`submodule`。
- 位选 `{name}[bit]` 越界：`drivers_of`。
- `{name}[bit]` 无驱动却被读取：`drivers_of` / `resolve`。
- 未知信号：`drivers_of`。
- 未知端口方向声明：`collect_ports` 的 `ParamList::Names` 分支。

`WidthMismatch` 相关：

- 端口同名再次声明 `wire`/`reg` 且位宽不一致：`declare_nets`。
- 端口同名且与之前声明重复但宽度一致：正常合并初值。
- 同一信号重复声明且位宽不一致：`declare_nets`。
- 待连宽度不匹配：`push_pending` → `width_err`。
- 待连线段长度与端口宽度不符：`connect_pending`。
- 子模块输出位宽不匹配（输出侧报错）：`submodule`。

`UnsupportedSyntax` 相关：

- 常量表达式中出现位选/拼接：`int`。
- `if` 缺少配对 else 更新分支：`always`。
- if 两支赋给不同信号：`always`。
- if 分支右值不是常量：`always`。
- 复位条件不是单个信号名：`always`。
- 门连接数不符：`gate`。

`Other` 相关：

- 模块重复定义：`run`。
- 找不到顶层（全被实例化）：`pick_root`。
- 多顶层：`pick_root`。
- 模块实例化出现环：`Shared::module_graph`。
- 实例化了未定义的模块：`submodule`。
- 未知信号（`drivers_of`）实际为 `ParamInvalid`，见上表纠正。
- 信号直连别名成环：`resolve`。
- 别名未解析（理论死路）：`wire_runs`，仍标 `Other`。

**小节来源**
- [elaborate.rs:240-257](file://verilite-frontend/src/elaborate.rs#L240-L257)
- [elaborate.rs:260-280](file://verilite-frontend/src/elaborate.rs#L260-L280)
- [elaborate.rs:285-350](file://verilite-frontend/src/elaborate.rs#L285-L350)
- [elaborate.rs:430-520](file://verilite-frontend/src/elaborate.rs#L430-L520)
- [elaborate.rs:700-780](file://verilite-frontend/src/elaborate.rs#L700-L780)
- [elaborate.rs:950-1015](file://verilite-frontend/src/elaborate.rs#L950-L1015)
- [elaborate.rs:1160-1240](file://verilite-frontend/src/elaborate.rs#L1160-L1240)
- [elaborate.rs:1420-1520](file://verilite-frontend/src/elaborate.rs#L1420-L1520)
- [elaborate.rs:1600-1700](file://verilite-frontend/src/elaborate.rs#L1600-L1700)
- [elaborate.rs:1790-1870](file://verilite-frontend/src/elaborate.rs#L1790-L1870)
- [elaborate.rs:1880-1960](file://verilite-frontend/src/elaborate.rs#L1880-L1960)

### 异步复位诊断：`async_reset_diagnostic` 与 `unsupported_async_reset`

`async_reset_diagnostic(ast, source)` 对 `ast.modules` 做两重 `find_map` 遍历，找到首个 `Item::Always` 后交给 `unsupported_async_reset`。后者仅在 `always.async_reset` 非 `None` 时产出诊断，否则返回 `None`。其定位逻辑为：

1. 从 `reset.span.start` 起调 `source.locate` 取得 `{file, line, column}`。
2. 拼出固定模板消息：“异步复位 `always @(... or posedge {})` 的 P0 导入未交付（需求 §4.6.10）（file:line:col）”。
3. 用 `source.snippet(reset.span.start).trim()` 取片段，非空则追加 `：` 与片段内容。
4. `code` 固定为 `DiagCode::ParamInvalid`，`source` 字段填入 `loc`。

`build` 流程中 `Build::always` 会再次调用 `unsupported_async_reset(a, self.ctx.source)`，一旦返回 `Some` 就直接 `return Err(diagnostic)`，从而阻止继续把 DFF 建成同步复位形态。

```mermaid
sequenceDiagram
    participant Caller as "上层调用方"
    participant ARD as "async_reset_diagnostic"
    participant ASR as "unsupported_async_reset"
    participant Src as "Source"
    participant D as "Diagnostic"

    Caller->>ARD: async_reset_diagnostic(ast, source)
    ARD->>ARD: find map over ast.modules
    ARD->>ASR: unsupported_async_reset(always, source)
    ASR->>Src: locate(reset.span.start)
    ASR->>Src: snippet(reset.span.start).trim()
    ASR->>D: Diagnostic::error(ParamInvalid, message)
    D->>D: d.source = Some(loc)
    ASR-->>ARD: Option<Diagnostic>
    ARD-->>Caller: Some(Diagnostic) 或 None
```

**图表来源**
- [elaborate.rs:37-57](file://verilite-frontend/src/elaborate.rs#L37-L57)
- [elaborate.rs:1680-1710](file://verilite-frontend/src/elaborate.rs#L1680-L1710)

**小节来源**
- [elaborate.rs:37-57](file://verilite-frontend/src/elaborate.rs#L37-L57)
- [elaborate.rs:1680-1710](file://verilite-frontend/src/elaborate.rs#L1680-L1710)

### 实例化期错误：`submodule`

`submodule(id, inst)` 的处理链路依次是：查找模块定义、逐参数求值、计算默认环境、过滤掉等于默认值的覆盖、生成 `ModKey`、建图、创建 `Submodule` 节点、按连接串处理端口。

| 检查项 | 检测位置 | 错误码 | 文案要点 |
| --- | --- | --- | --- |
| 模块未定义 | 入口 `modules.get` | `Other` | “实例化了未定义的模块 `{}`” |
| 命名端口覆盖为空 | `Conn::Named { port, expr }` 中 `expr` 为 `None` | `ParamInvalid` | “参数覆盖不能为空” |
| 位置式索引越界 | `m.params.get(i)` | `ParamInvalid` | “模块 `{}` 只有 {} 个参数” |
| 参数覆盖求值失败 | `self.int(e, &env)` | 继承 `int` 的 `ParamInvalid` / `UnsupportedSyntax` | 同上 |
| 位置式连接多于端口数 | `i >= specs.len()` | `ParamInvalid` | “实例 `{hint}` 的位置式连接多于子模块端口数” |
| 命名端口不存在 | `specs.iter().position(...)` 为 `None` | `ParamInvalid` | “子模块 `{}` 没有端口 `{}`” |
| 命名端口重复连接 | `slots[k].is_some()` | `ParamInvalid` | “端口 `{}` 被重复连接” |
| 输出目标位宽不匹配 | `targets.len() != s.width` | `WidthMismatch` | “子模块输出端口 `{}` 为 {} 位、接到的目标为 {} 位；输出侧不做宽度适配” |
| 空连接接入输出侧 | `conn_expr(c)` 为 `None` | （跳过，由下一轮 `continue` 绕过） | 无错误抛出 |

关于“输出目标位宽不匹配”：**代码确实使用 `WidthMismatch` 报告输出侧位宽不符**，并在错误信息中明确写出“输出侧不做宽度适配”，这符合需求中对输出方向不参与宽度自适应的要求。同时，“输出侧不做 WidthMismatch”的需求描述应理解为“不执行隐式 `Resize` 自适应”，而非“不报错”——此处是显式报错。

`defaults(&self, m)` 的作用是独立重新求值一次全部参数的默认顺序（头参数表在前、体内 `parameter` 声明在后），只用于比较“覆盖值是否等于默认值”；它与 `eval_params` 的求值顺序保持一致，且不带入任何覆盖，避免影响判断结果。

**小节来源**
- [elaborate.rs:1420-1520](file://verilite-frontend/src/elaborate.rs#L1420-L1520)
- [elaborate.rs:1525-1590](file://verilite-frontend/src/elaborate.rs#L1525-L1590)

### 环检测点一：`Ctx::pick_root`

`pick_root` 的思路是：**“从未被任何模块实例化过的模块”即顶层候选**。具体做法是：

1. 遍历 `order` 中所有模块，扫描其 `items`，把每一个 `Item::Instance` 且 `callee` 为 `Callee::Module(id)` 的目标名加入 `referenced` 集合。
2. 用 `referenced.contains(m.name.text)` 过滤掉所有被引用的模块，得到 `tops`。
3. 分三种情况：
   - `tops.len() == 1`：返回唯一顶层。
   - `tops.len() == 0`：报 `Other`——“每个模块都被实例化，找不到顶层：模块实例化之间存在环”，位置落在第一个模块名上。
   - `tops.len() > 1`：报 `Other`——“存在多个未被实例化的顶层模块（A、B）”，位置落在第二个候选上。

该逻辑在“所有模块彼此互指”时会稳定落入“环”分支；在“有互相引用且另有孤立模块”时会落入“多顶层”分支。

**小节来源**
- [elaborate.rs:285-350](file://verilite-frontend/src/elaborate.rs#L285-L350)

### 环检测点二：`Shared::module_graph`

`Shared::module_graph` 负责图注册的幂等性与递归安全：

1. 命中 `self.keys.get(&key)` 直接返回已有 id，保证“同名同环境共用一张子图”。
2. 若 `self.stack.contains(&key)`，说明本次调用路径上已经出现过该模块键，属于**实例化环**。此时把 `self.stack` 中的模块名拼接为 `A → B → C` 形式，并把 `key.module` 追加到末尾作为入环边。
3. 新分配 id，压栈 `self.stack.push(key.clone())`，构造 `Build` 并 `run()`，完成后 `stack.pop()` 弹出。
4. 把结果写入 `self.graphs` 与 `self.keys`，供父图以 `SubmoduleRef { graph }` 引用。

这一处的关键设计点是：**`stack` 保存的是 `ModKey`（模块名+参数环境），因此即使同一模块被以不同参数特化两次也不会误判为环**；只有完全相同的 key 才会触发环检测。

```mermaid
flowchart TD
    Start(["Shared::module_graph(ctx, key)"]) --> Hit{"keys 命中?"}
    Hit -->|"是"| ReturnId["返回已有 GraphId"]
    Hit -->|"否"| Find["ctx.modules[key.module]"]
    Find --> StackContains{"stack.contains(key)?"}
    StackContains -->|"是"| Ring["拼接 stack 为 A → B → C<br/>报 Other: 模块实例化出现环"]
    StackContains -->|"否"| NewId["next_graph_id++"]
    NewId --> Push["stack.push(key)"]
    Push --> Build["Build::new(...).run()"]
    Build --> Pop["stack.pop()"]
    Pop --> Reg["graphs.insert; keys.insert"]
    Reg --> ReturnNew["返回新 GraphId"]
```

**图表来源**
- [elaborate.rs:360-410](file://verilite-frontend/src/elaborate.rs#L360-L410)

**小节来源**
- [elaborate.rs:360-410](file://verilite-frontend/src/elaborate.rs#L360-L410)

### `instance_paths(project) -> Vec<(InstancePath, GraphId)>`

该方法标注为 `#[cfg(test)]`，仅供判据测试使用，生产代码暂无消费者。实现要点：

- 返回值类型为 `Vec<(InstancePath, GraphId)>`，与 `lower_to_flat` 的 `InstancePath` 同口径。
- 内部调用私有递归函数 `walk`，传入 `project.root`、空 `prefix`、空 `stack`、空 `out`。
- `walk(project, graph, prefix, stack, out)` 的流程：
  1. `project.graphs.get(&graph)` 未命中则直接返回（保护无效图 id）。
  2. `stack.contains(&graph)` 为真则剪枝，防止子图之间的循环引用。
  3. 取出 `g.nodes` 的全部键转成 `Vec<NodeId>`，**调用 `ids.sort_unstable()`**，保证遍历顺序与输出顺序稳定。
  4. 对每个节点，仅当 `kind == NodeKind::Submodule(r)` 时才处理：把 `n.name` 压入 `prefix`，构造 `(InstancePath(prefix.clone()), r.graph)` 推入 `out`，递归 `walk`，随后 `prefix.pop()`。
  5. 退出循环后 `stack.pop()` 还原状态。

因为 `prefix` 累积的是 `Node.name`（节点名，可能经 `fresh` 改写为带后缀的形式），对于根层节点而言路径就是单段 `[name]`，与“root 层节点即单段路径”的需求一致。

```mermaid
flowchart TD
    Start(["walk(project, graph, prefix, stack, out)"]) --> Get{"graphs.get(graph)?"}
    Get -->|"无"| Return["直接返回"]
    Get -->|"有"| Cycle{"stack.contains(graph)?"}
    Cycle -->|"是"| Return
    Cycle -->|"否"| Push["stack.push(graph)"]
    Push --> Ids["ids = nodes.keys().copied().collect()"]
    Ids --> Sort["ids.sort_unstable()"]
    Sort --> Loop{"遍历每个 id"}
    Loop --> Sub{"NodeKind::Submodule?"}
    Sub -->|"否"| Next1["继续下一个"]
    Sub -->|"是"| Add["prefix.push(n.name)"]
    Add --> Emit["out.push((InstancePath(prefix), r.graph))"]
    Emit --> Recurse["walk(project, r.graph, prefix, stack, out)"]
    Recurse --> PopP["prefix.pop()"]
    PopP --> Next1
    Next1 --> EndLoop["循环结束"]
    EndLoop --> PopS["stack.pop()"]
    PopS --> Return
```

**图表来源**
- [elaborate.rs:57-95](file://verilite-frontend/src/elaborate.rs#L57-L95)

**小节来源**
- [elaborate.rs:57-95](file://verilite-frontend/src/elaborate.rs#L57-L95)

### 常见错误速查清单

以下表格汇总展开阶段最容易遇到的错误及其对应代码点，便于快速定位。

| 现象 | 诊断码 | 关键代码位置 | 说明 |
| --- | --- | --- | --- |
| 异步复位 P0 未交付 | `ParamInvalid` | `unsupported_async_reset` / `Build::always` | 固定包含 “§4.6.10” 引用与 file:line:col |
| 多驱动警告 | `MultiDriver`（Warning） | `verilite-core/validate.rs` | 不在展开阶段产生，由 validate 在导入阶段产生 |
| 端口宽度不匹配 | `WidthMismatch` | `declare_nets` / `width_err` / `submodule` | 包含 “源 N 位、目标 M 位” 或 “输出侧不做宽度适配” |
| 未知标识符 | `ParamInvalid` | `drivers_of` | 文案为 “未知信号 `{n}`” |
| 循环实例 | `Other` | `Shared::module_graph` | 文案为 “模块实例化出现环：A → B → C” |
| 模块重复定义 | `Other` | `Ctx::run` | 文案为 “模块 `{}` 重复定义” |
| 多顶层 | `Other` | `Ctx::pick_root` | 文案为 “存在多个未被实例化的顶层模块（{}）；P0 只支持单顶层” |
| 找不到顶层（环） | `Other` | `Ctx::pick_root` | 文案为 “每个模块都被实例化，找不到顶层：模块实例化之间存在环” |
| 未知信号（别名环路径上） | `ParamInvalid` | `resolve` / `drivers_of` | 两者分别报告 “未知信号 X” 与 “无驱动却被读取” |
| 信号直连别名成环 | `Other` | `resolve` | 文案为 “信号 `{n}` 的直连别名成环” |

**小节来源**
- [elaborate.rs:37-57](file://verilite-frontend/src/elaborate.rs#L37-L57)
- [elaborate.rs:260-280](file://verilite-frontend/src/elaborate.rs#L260-L280)
- [elaborate.rs:285-350](file://verilite-frontend/src/elaborate.rs#L285-L350)
- [elaborate.rs:360-410](file://verilite-frontend/src/elaborate.rs#L360-L410)
- [validate.rs:332-349](file://verilite-core/src/validate.rs#L332-L349)
- [elaborate.rs:1880-1960](file://verilite-frontend/src/elaborate.rs#L1880-L1960)

## 依赖分析

`elaborate.rs` 的外部依赖关系如下图所示。它只引入 `verilite_core` 的类型与函数，并通过 `crate::ast`、`crate::lex`、`crate::span` 获取 AST、词法数值、源码跨度。

```mermaid
graph LR
    Elaborate["elaborate.rs"]
    Core["verilite-core: diag.rs"]
    CoreG["verilite-core: graph.rs / project.rs"]
    CoreS["verilite-core: stimulus.rs"]
    Ast["ast.rs"]
    Lex["lex.rs"]
    Span["span.rs"]
    Val["validate.rs"]

    Elaborate --> Core
    Elaborate --> CoreG
    Elaborate --> CoreS
    Elaborate --> Ast
    Elaborate --> Lex
    Elaborate --> Span
    Val --> Core
```

**图表来源**
- [elaborate.rs:1-30](file://verilite-frontend/src/elaborate.rs#L1-L30)
- [diagnostic.rs:1-46](file://verilite-core/src/diag.rs#L1-L46)

耦合度方面，`Ctx` 与 `Build` 之间通过 `shared: &'s mut Shared` 建立单向依赖；`Shared` 不反向持有任何局部状态，避免循环引用。`ModKey` 同时参与 `keys` 字典键与 `stack` 去重，是跨模块复用与环检测的共同枢纽。

潜在循环风险集中在 `resolve` 中：别名链可能形成环，因此用 `HashSet<Src>` 记录正在解析的路径并返回 `Other` 错误。`build::run` 中 `for item in items` 是按源码顺序执行的，保证 `use` 证据的顺序确定。

**小节来源**
- [elaborate.rs:57-95](file://verilite-frontend/src/elaborate.rs#L57-L95)
- [elaborate.rs:1880-1960](file://verilite-frontend/src/elaborate.rs#L1880-L1960)

## 性能考虑

`elaborate.rs` 的性能关注点主要体现在以下几个方面：

1. **`pick_root` 的双重遍历**：对每个模块再遍历 `items`，复杂度为 O(∑|items|)。由于模块数量有限且通常较小，开销可忽略。
2. **`instance_paths` 中的 `ids.sort_unstable()`**：在每个图的节点集合上排序，使输出顺序与 `NodeId` 的整数大小稳定绑定，避免哈希表迭代导致的随机性。虽然不稳定排序本身更快，但对于图规模不大的场景成本极低。
3. **`drivers_of` 与 `resolve` 的单次线性追链**：每条驱动查询最多沿别名链走一步（环由 HashSet 截断），不会退化为指数回溯。
4. **两遍建图**：先记驱动、后一次性解析端口，避免了为 `assign` 做多次拓扑扫描。这是整体复杂度的关键优化。
5. **`Build::used` 命名冲突**：`fresh` 中按 `base_{k}` 线性递增探测，平均 O(k)，k 极小。

总体而言，`elaborate` 是单次线性偏常数时间的构建过程，适合放在编辑器启动热路径。`instance_paths` 因标记为 `#[cfg(test)]`，编译期不会被生产二进制包含。

[本节为通用性能讨论，不直接分析特定代码片段]

## 故障排查指南

当用户反馈“展开报错”时，可按以下步骤排查：

1. **确认错误码类别**：打开错误窗口，查看 `code` 字段。
   - `ParamInvalid`：通常是参数、位宽、端口、字面量等问题。
   - `WidthMismatch`：位宽左右不一致，重点看左侧 `assign` 与右侧表达式位宽，或子模块输出端口的目标位宽。
   - `UnsupportedSyntax`：语法不支持的形状，如 `if` 缺少 `else`、常量表达式中的位选/拼接、门连接数不对。
   - `Other`：结构性问题，如重复模块、多顶层、环、未定义模块、别名成环。
2. **核对 file:line:col**：所有诊断消息尾部都带有 `（file:line:col）` 占位。若缺失，说明未走 `Ctx::diag`。
3. **异步复位问题**：若看到 “异步复位 … 的 P0 导入未交付（需求 §4.6.10）”，检查 `always @(... or posedge {})` 是否为 P0 不支持的语法；`unsupported_async_reset` 会把 `reset.span.start` 定位到 `posedge` 之后的文本片段。
4. **多驱动警告**：若画布高亮某端口但无错误，说明是 `validate` 产生的 `MultiDriver` Warning，而不是展开错误。它在 `validate.rs` 的 `check_graph` 中按 `(NodeId, PortId)` 计数产生，不阻止连接。
5. **环问题**：若提示 “模块实例化出现环：A → B → C”，需修改引用关系使之成为有向无环图。
6. **实例化报错**：逐一核对参数个数、命名端口是否存在、是否重复连接、输出位宽是否与目标匹配。

**小节来源**
- [elaborate.rs:37-57](file://verilite-frontend/src/elaborate.rs#L37-L57)
- [validate.rs:332-349](file://verilite-core/src/validate.rs#L332-L349)

## 结论

`elaborate.rs` 的诊断体系以 `Ctx::diag` 为中心，把所有错误消息收敛到统一的 `file:line:col` 加可选源码片段的格式。四类错误码（`ParamInvalid`、`WidthMismatch`、`UnsupportedSyntax`、`Other`）覆盖了从参数、位宽、语法形状到模块结构与别名环的完整范围。异步复位诊断单独抽成 `async_reset_diagnostic` + `unsupported_async_reset`，以 `ParamInvalid` 报告并引用 §4.6.10，且在 `Build::always` 中短路返回。实例化期错误集中在 `submodule`，涵盖参数个数、命名端口存在性、重复连接、位置式连接越界、输出位宽不匹配等。环检测有两处互补的守卫：`pick_root` 基于“未被实例化的模块”统计判定，`Shared::module_graph` 基于 `ModKey` 栈判定，并拼接 `A → B → C` 调用链。`instance_paths` 则提供面向测试的 DFS 路径收集，通过 `sort_unstable` 保证稳定顺序，通过 `stack` 防循环。

[本节为总结性内容，不直接分析特定文件]

## 附录：两级子模块电路的 graphs + stimulus 示意

以一个两级子模块电路为例：顶层模块 `top` 实例化 `sub_a`，`sub_a` 再实例化 `sub_b`。展开后的 `Project` 结构示意如下。

```mermaid
graph TB
    Top["Graph(top)<br/>Node: Submodule u_a"]
    A["Graph(sub_a)<br/>Node: Submodule u_b"]
    B["Graph(sub_b)"]

    Top -->|"u_a 指向"| A
    A -->|"u_b 指向"| B

    Top -.->|"StimulusConfig"| Stim["clock: top.clk<br/>reset: top.rst<br/>enable: top.en"]
```

`Project` 中：

- `project.graphs` 有三张 `CircuitGraph`，键分别为三个 `GraphId`，对应的 `GraphId` 序列由 `Shared.next_graph_id` 单调分配。
- `project.root` 指向 `top` 的 `GraphId`。
- `next_graph_id` 为 3。
- `stimulus` 来自 `root_stimulus`：第一个 Clock（`top.clk`）的 `primary = true` 且 `running = true`，`period_cycles = 1`；Reset（`top.rst`）的 `active_low = false`、`value = Logic4::Zero`；Enable（`top.en`）的 `value = Logic4::One`。每个按键均为 `InstancePath::root(name)`。

`instance_paths` 对此图会返回：

| 序号 | `InstancePath` | `GraphId` |
| --- | --- | --- |
| 1 | `[ "u_a" ]` | sub_a 的图 id |
| 2 | `[ "u_a", "u_b" ]` | sub_b 的图 id |

注意 `InstancePath` 的元素是节点名 `u_a`、`u_b`，而非模块名。

### 五条来自实际代码的诊断消息原文

以下五条消息均来自 `elaborate.rs` 源码中的 `format!` / `format!` 字面量，可直接在 IDE 中搜索到：

1. **“模块 `{}` 重复定义”** —— `Ctx::run` 的模块去重分支。
2. **“每个模块都被实例化，找不到顶层：模块实例化之间存在环”** —— `Ctx::pick_root` 的 0 候选分支。
3. **“存在多个未被实例化的顶层模块（{}）；P0 只支持单顶层”** —— `Ctx::pick_root` 的多候选分支。
4. **“模块实例化出现环：{} → {}”** —— `Shared::module_graph` 的栈重复 key 分支，`chain.join(" → ")` 后追加 `key.module`。
5. **“子模块输出端口 `{}` 为 {} 位、接到的目标为 {} 位；输出侧不做宽度适配”** —— `submodule` 输出位宽检查分支。

额外参考的三条：

6. **“异步复位 `always @(... or posedge {})` 的 P0 导入未交付（需求 §4.6.10）（{}:{}:{})”** —— `unsupported_async_reset`。
7. **“`if` 缺少配对的 `else` 更新分支：这是使能形状，P0 不支持 enable 导入（需求 §4.6.10）”** —— `Build::always`。
8. **“位选 / 拼接不能出现在参数或位宽这类常量表达式里”** —— `int` 中 `Expr::Select` / `Expr::Concat` 分支。

**小节来源**
- [elaborate.rs:260-280](file://verilite-frontend/src/elaborate.rs#L260-L280)
- [elaborate.rs:285-350](file://verilite-frontend/src/elaborate.rs#L285-L350)
- [elaborate.rs:360-410](file://verilite-frontend/src/elaborate.rs#L360-L410)
- [elaborate.rs:1600-1700](file://verilite-frontend/src/elaborate.rs#L1600-L1700)
- [elaborate.rs:1525-1590](file://verilite-frontend/src/elaborate.rs#L1525-L1590)