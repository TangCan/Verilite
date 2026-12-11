# 展开（elaborate）

<cite>
**本文引用的文件**
- [elaborate.rs](file://verilite-frontend/src/elaborate.rs)
- [ast.rs](file://verilite-frontend/src/ast.rs)
- [project.rs](file://verilite-core/src/project.rs)
- [graph.rs](file://verilite-core/src/graph.rs)
- [lower.rs](file://verilite-core/src/lower.rs)
- [lib.rs](file://verilite-frontend/src/lib.rs)
- [parse.rs](file://verilite-frontend/src/parse.rs)
- [elaborate_tests.rs](file://verilite-frontend/src/elaborate_tests.rs)
</cite>

## 目录
1. [设计目标](#设计目标)
2. [项目结构定位](#项目结构定位)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [关键流程详解](#关键流程详解)
6. [依赖关系分析](#依赖关系分析)
7. [性能与复杂度特性](#性能与复杂度特性)
8. [故障排查与诊断样例](#故障排查与诊断样例)
9. [结论](#结论)

## 设计目标

`verilite_frontend::elaborate` 模块承担 **从语法树到中间工程图** 的语义构建阶段。顶层入口签名可理解为：

- 输入：`Ast`（来自 `parse(source)`，只保存语法形状）、`Source`（原文文本及行列映射）。
- 输出：`Result<Project, Vec<Diagnostic>>`；失败时只做“第一条错误即返回”的错误处理，与 `parse` 同口径，不进行错误恢复。
- 对应需求：FR-VF-03、FR-VF-11，以及设计规范 §4.6.8、§4.6.10、§4.6.11。

具体语义责任包括：

| 需求 | 展开阶段职责 |
|---|---|
| FR-VF-03 | 把 AST 转为 `Project`；多实例环境通过 `ModKey { module, env }` 区分，默认值相同的实例共享子图。 |
| FR-VF-11 | root 保留名输入端口识别为 Clock/Reset/Enable 源节点而非边界；子图边界按用法推断 `PortKind`；位宽适配只使用 `ZeroExtend` 与 `Truncate`。 |
| §4.6.8 | 门级原语降级：`nand/nor/xnor` 归一成基础门加 `Not`；`buf` 退化为直通；未知模块、端口重复连接、位置连接越界等报错。 |
| §4.6.10 | 复位初值与复位常量相同时 DFF `reset_value` 归一化；异步复位 P0 导入未交付由 `async_reset_diagnostic()` 单独发出。 |
| §4.6.11 | 端口 `PortKind` 推断一次定稿；根边界恒 `Data` 不参与推断；竞争推断逐条回显证据。 |

此外，`async_reset_diagnostic()` 是一个**独立检查函数**：它只扫描 `always` 是否携带异步复位，生成一条指向 `posedge` 处的 `ParamInvalid` 错误；真正的执行链路仍走 `run()`，因此 P0 中异步复位不会参与 DFF 参数构造。

**本节来源**
- [elaborate.rs:1-20](file://verilite-frontend/src/elaborate.rs#L1-L20)
- [elaborate.rs:33-85](file://verilite-frontend/src/elaborate.rs#L33-L85)

## 项目结构定位

在仓库分层中，`elaborate.rs` 属于前端导入层，位于 `parse` 之后、`verilite_core` 之上，并把结果交给后续的低层化、校验、仿真激励和导出工具消费。

```mermaid
flowchart LR
    Source["源代码<br/>Source"] --> Parse["解析<br/>parse"]
    Parse --> Ast["AST<br/>语法树"]
    Ast --> Elaborate["展开<br/>elaborate"]
    Elaborate --> Project["工程图<br/>Project"]
    Project --> Validate["全量校验<br/>validate::check_all"]
    Project --> Lower["低层化<br/>lower_to_flat"]
    Project --> Export["导出/仿真"]
```

图表说明：

- 解析阶段只保留 `[msb:lsb]`、拼接、非 ANSI 端口方向分离等原始形状，不做位宽合并与 `Resize` 插入。
- `elaborate` 负责所有被标注为语义阶段的动作：参数求值、驱动记录、线网建边、端口推断、宽度适配、DFF 归一化与边界 Kind 推断。
- 产出 `Project` 后，外部再通过 `validate::check_all` 获得包含 Warning/Info 的完整诊断集。

**本节来源**
- [elaborate.rs:1-20](file://verilite-frontend/src/elaborate.rs#L1-L20)
- [project.rs:1-40](file://verilite-core/src/project.rs#L1-L40)
- [elaborate_tests.rs:1-30](file://verilite-frontend/src/elaborate_tests.rs#L1-L30)

## 核心组件

### 入口与环境

`elaborate(ast, source)` 直接委托给会话对象：

1. `Ctx::new` 建立文件名 → 模块 AST 表，并记住声明顺序。
2. `Ctx::run` 检测重复模块定义，挑选唯一顶层模块，构造 `ModKey { module, env: {} }`。
3. `Shared::module_graph` 递归建图并缓存；root 特殊标记，防止自己再次命中同一 key。
4. `root_stimulus` 根据 root 时钟/复位/使能源节点的收集顺序生成 `StimulusConfig`，首个 Clock 带 `primary: true`。
5. 外层 `.map_err(|d| vec![d])` 保证对外 API 始终返回单条诊断。

`Env = BTreeMap<String, i64>` 是参数表；只保存与默认值不同的覆盖，从而让默认实例化的图名等于模块名，且相同参数的多次实例复用同一 `GraphId`。

```mermaid
flowchart TD
    Start(["elaborate(ast, source)"]) --> CtxNew["建立 Ctx：模块名 → Module + 声明序"]
    CtxNew --> Run["Ctx::run"]
    Run --> DupCheck["检查模块重复定义"]
    DupCheck --> PickRoot{"唯一未被实例化的模块？"}
    PickRoot -->|否| RootErr["返回单条诊断：无顶层 / 多顶层 / 全部被引用"]
    PickRoot -->|是| Key["创建 ModKey：模块名 + 空 Env"]
    Key --> Build["Shared::module_graph"]
    Build --> Stimulus["root_stimulus：生成激励配置"]
    Stimulus --> Ok(["返回 Project"])
```

**图示来源**
- [elaborate.rs:33-130](file://verilite-frontend/src/elaborate.rs#L33-L130)
- [elaborate.rs:220-265](file://verilite-frontend/src/elaborate.rs#L220-L265)

**本节来源**
- [elaborate.rs:33-130](file://verilite-frontend/src/elaborate.rs#L33-L130)
- [elaborate.rs:266-340](file://verilite-frontend/src/elaborate.rs#L266-L340)

### 会话与图身份

| 类型 | 职责 |
|---|---|
| `ModKey` | 图身份键：模块名 + 特化环境。默认环境与模块名等价。 |
| `Env` | 参数字典，BTreeMap 保证序列化与比对稳定。 |
| `Ctx` | 源码定位、错误诊断格式化、模块清单与顶层选择。 |
| `Shared` | 跨图共享：已建 `CircuitGraph`、图名 → Id、实例化栈、next graph id、root 三类源节点集合。 |
| `Build` | 单图建图状态：模块 AST、线网表、待连线口、已用节点名、边界证据。 |

`Stack` 中的 `ModKey` 用于检测**模块级别的循环实例化**。真正环报在 `Shared::module_graph` 里完成，不产生半成品图。

**本节来源**
- [elaborate.rs:86-130](file://verilite-frontend/src/elaborate.rs#L86-L130)
- [elaborate.rs:341-420](file://verilite-frontend/src/elaborate.rs#L341-L420)

### 驱动建模

`Src` 表示某 bit 的来源：

- `src` 是 `SrcRef`：要么指向本图某个端口的第 `bit`，要么是零节点直连别名 `Net(name)`。
- `bit` 是 LSB 索引。
- `Val` 是 `SrcRef` 上的一段窗口：`lsb` 起宽 `width`，并提供 `bits()` 与 `at(i)`。

线网是位组驱动表：

- `Net.width`：总线位宽。
- `Net.drive[i]`：写入 `name[i]` 的所有 `Src`。
- `Net.init`：`reg x = ...;` 初值，供 DFF 初始态使用。

若 `drive[i]` 有多项，则不立即报错，而是保留多驱动；最终由 `verilite_core::validate` 产生 `MultiDriver` 警告。这一设计把“语法上的多处赋值”和“语义上必须禁止”的判断分到了不同阶段。

```mermaid
classDiagram
    class Src {
        +src : SrcRef
        +bit : u32
    }

    class SrcRef {
        <<enumeration>>
        Ep
        Net
    }

    class Val {
        +src : SrcRef
        +lsb : u32
        +width : u32
        +bits() Vec<Src>
        +at(u32) Src
    }

    class Net {
        +width : u32
        +drive : Vec<Vec<Src>>
        +init : Option<LogicVec>
    }

    Val o-- Src : "分解成多位"
    Src o-- SrcRef : "指向端口或别名"
```

**图示来源**
- [elaborate.rs:95-130](file://verilite-frontend/src/elaborate.rs#L95-L130)
- [elaborate.rs:131-170](file://verilite-frontend/src/elaborate.rs#L131-L170)

**本节来源**
- [elaborate.rs:95-130](file://verilite-frontend/src/elaborate.rs#L95-L130)
- [elaborate.rs:131-170](file://verilite-frontend/src/elaborate.rs#L131-L170)

### 线网表与待连端口

| 类型 | 含义 |
|---|---|
| `Net` | 位宽 + 每 bit 驱动列表 + 初值。 |
| `Pending` | `{ bits, dst, span }`，LSB→MSB 排列，dst 是本图某个 `(NodeId, PortId)`。 |
| `PortInfo` | 声明期的端口信息，尚未创建边界节点。 |
| `BoundaryRef` | 在建图期登记边界节点与其端口方向，供 Kind 推断使用。 |
| `KindUse` | 一条推断证据：目标 `PortKind`、解释文本、源码 span。 |

这种分离使得分配可以任意书写，`assign`、`instance`、`always` 都只需记录 `drive(...)` 与 `push_pending(...)`，实际连线集中在第二遍完成。

**本节来源**
- [elaborate.rs:131-170](file://verilite-frontend/src/elaborate.rs#L131-L170)
- [elaborate.rs:560-645](file://verilite-frontend/src/elaborate.rs#L560-L645)

## 架构总览

展开阶段采用**两遍建图**：

1. **第一遍**遍历模块条目，完成参数求值、端口收集、`wire`/`reg` 声明、`assign`、实例、`always`。期间只记录驱动和待连线，允许前向引用。
2. **第二遍**先 `connect_pending()` 把所有端口接入真实端口，再 `infer_boundary_kinds()` 基于整张图最终形状做 `PortKind` 推断。

这样源码不需要满足拓扑序，例如 `assign` 可以在 `q <= ...;` 之前使用还尚未被驱动的 `wire q;`；`if (p) q <= c; else q <= d;` 这样的 always 也只需在末尾统一判定。

```mermaid
sequenceDiagram
    participant Entry as "elaborate 入口"
    participant Ctx as "Ctx::run"
    participant Build as "Build::run"
    participant Shared as "Shared::module_graph"
    participant Core as "CircuitGraph"

    Entry->>Ctx: new(ast, source)
    Ctx->>Ctx: pick_root()
    Ctx->>Shared: module_graph(key)
    Shared->>Build: Build::new(ctx, shared, id, m, env, is_root)
    Build->>Build: eval_params()
    Build->>Build: collect_ports()
    Build->>Core: declare_nets(ports)
    Build->>Build: 边界或源节点建桩
    Build->>Build: assign / instance / always
    Build->>Build: connect_pending()
    Build->>Build: infer_boundary_kinds()
    Build->>Core: rebuild_name_index()
    Core-->>Build: CircuitGraph
    Build-->>Shared: 完成图
    Shared-->>Ctx: GraphId
    Ctx->>Ctx: root_stimulus()
    Ctx-->>Entry: Project
```

**图示来源**
- [elaborate.rs:385-440](file://verilite-frontend/src/elaborate.rs#L385-L440)
- [elaborate.rs:280-340](file://verilite-frontend/src/elaborate.rs#L280-L340)

## 关键流程详解

### 参数与端口收集

`eval_params()` 按两个阶段填充 `Env`：

1. 模块形参优先，已被实例覆盖的名字不再覆盖。
2. 模块体内的 `localparam` 紧随其后，也可引用前面声明的参数。

`collect_ports()` 同时处理 ANSI 与非 ANSI 端口表：非 ANSI 必须在模块体内有 `input`/`output` 声明，否则报 `ParamInvalid`。端口位宽来自 `Range`，`None` 时取 1。

**本节来源**
- [elaborate.rs:445-475](file://verilite-frontend/src/elaborate.rs#L445-L475)
- [elaborate.rs:476-550](file://verilite-frontend/src/elaborate.rs#L476-L550)

### 线网声明与端口同名处理

`declare_nets()` 的关键规则：

- 端口 `output [7:0] q;` 与体声明 `reg [7:0] q;` 位宽一致时合法，以端口为准。
- 端口位宽与 `wire`/`reg` 不一致时报告 `WidthMismatch`。
- 同名重复 `wire`/`reg` 时只能补充初值，不能改位宽。
- 未声明信号被 `touch` 后隐式为 1 位 `wire`。

这解释了测试中“端口声明位宽优先于体内声明”的行为。

**本节来源**
- [elaborate.rs:560-645](file://verilite-frontend/src/elaborate.rs#L560-L645)

### root 源节点与边界桩

`Run` 主循环对每个端口做分支：

- 根图 + 输入 + 保留名前缀匹配 → `source()`，建 Clock/Reset/Enable 源节点。
- 其他情况 → `boundary()`，先把 `Input`/`Output` 桩挂到图上，稍后补 `params = Boundary{port_kind}`。

`source()` 会强制源节点恒为 1 位：若声明不是 1 位，报告 `ParamInvalid("root 端口...源节点恒 1 位")`。名称分类规则是：

| 保留名前缀 | 节点类型 | 激励集合 |
|---|---|---|
| `clk*` 或 `clock` | `Clock` | `root_clocks` |
| `en*` 或 `ce` | `Enable` | `root_enables` |
| 其它保留名 | `Reset` | `root_resets` |

激励本身不在节点参数上，而在 `StimulusConfig` 中，第一个 Clock 取得 `primary = true`。

**本节来源**
- [elaborate.rs:385-405](file://verilite-frontend/src/elaborate.rs#L385-L405)
- [elaborate.rs:670-710](file://verilite-frontend/src/elaborate.rs#L670-L710)
- [elaborate.rs:1890-1915](file://verilite-frontend/src/elaborate.rs#L1890-L1915)

### 表达式求值与上下文位宽传播

`width_of(e, want)` 是位宽上下文的主干：

| 表达式 | 位宽行为 |
|---|---|
| 字面量 | 若有位宽就用其位宽；无位宽时用 `max(want, 1)`。 |
| 已知参数名 | 取上下文位宽，无需 Resize。 |
| 未知标识符 | 查 `touch` 的网宽。 |
| 位选 | 单比特恒 1，切片按 `msb - lsb + 1`。 |
| 拼接 | 子项位宽之和。 |
| 逻辑非 | 恒 1。 |
| 比较运算 | 恒 1。 |
| 其他二元运算 | `max(lhs, rhs, want)`。 |
| 条件运算 | `max(yes, no, want)`。 |

随后 `lower(e, want)` 把表达式翻译为 `Val`：

- 常量 → `Const` 节点。
- 参数名 → 求值后当作 `Const`。
- 未知标识符 → `SrcRef::Net`。
- 拼接 → `Concat`。
- 比较 → `cmp(kind, iw)`，输出恒 1。
- 其它算子 → `op(kind, w)`。
- 条件 → `Mux`，并按 `sel ? a : b` 的端口约定把 `no` 接 `in0`、`yes` 接 `in1`。

**本节来源**
- [elaborate.rs:645-750](file://verilite-frontend/src/elaborate.rs#L645-L750)
- [elaborate.rs:1010-1200](file://verilite-frontend/src/elaborate.rs#L1010-L1200)
- [elaborate.rs:1200-1310](file://verilite-frontend/src/elaborate.rs#L1200-L1310)

### 位宽适配策略

`operand(e, w)` 先求值再调用 `resize(v, w, span)`：

- 相等则不动。
- 源窄于目标：`ResizeMode::ZeroExtend`。
- 源宽于目标：`ResizeMode::Truncate`。

特别注意：

1. `P0` 永不使用 `SignExtend`。
2. 无位宽字面量和参数名会回到上下文位宽，通常不需要 Resize。
3. `Resize` 的输入端口默认规格来自 `port_specs`，实际位宽会被改写为真实源宽，否则 `check_wire` 会误判宽度不匹配。
4. 比较运算的左侧操作数传入的是 `is_compare(op) ? iw : w`，所以比较两端先对齐到操作数最大位宽，再进行 1 位比较。

**本节来源**
- [elaborate.rs:1385-1430](file://verilite-frontend/src/elaborate.rs#L1385-L1430)
- [elaborate.rs:1260-1310](file://verilite-frontend/src/elaborate.rs#L1260-L1310)

### 赋值与驱动落表

`assign(a)` 的流程：

1. `lhs_slots(&a.lhs)` 把左值摊成 `(name, bit)` 槽序列，LSB→MSB。
2. 拼接槽序要求把 MSB→LSB 书写序反转。
3. `lower(rhs, want)` 得到表达式视图。
4. `resize(&v, want, span)` 做宽度适配。
5. 逐个槽 `drive(name, bit, v.at(i), span)`，仅写驱动表，不建线。

这解释了为什么 `assign` 可以写在前文，而驱动关系直到第二遍才变成连线。

**本节来源**
- [elaborate.rs:1445-1480](file://verilite-frontend/src/elaborate.rs#L1445-L1480)
- [elaborate.rs:1482-1535](file://verilite-frontend/src/elaborate.rs#L1482-L1535)

### 门级原语降级

`gate(g, inst)` 的行为：

| 原语 | 实现 |
|---|---|
| `buf` | 直接取输入作为输出视图。 |
| `not` | 建 `Not` 节点。 |
| `and/or/xor` | 建对应二元门。 |
| `nand/nor/xnor` | 先建对应门，再经 `Not`。 |

约束：

- 输出必须是信号名或位选。
- 门的输入/输出个数与元数不符时报 `UnsupportedSyntax`。
- 连接为空时报 `ParamInvalid`。
- 输出槽长度与输入计算位宽无关，但每条目标槽位都会收到适配后的视图。

**本节来源**
- [elaborate.rs:1536-1607](file://verilite-frontend/src/elaborate.rs#L1536-L1607)

### 子模块实例化

`submodule(id, inst)` 的步骤：

1. 查找模块定义，找不到报 `Other`。
2. 把位置式与命名式参数都求值入 `overrides`。
3. 去掉与默认值相同的覆盖；剩余覆盖决定 `ModKey`，使相同参数实例共享 `GraphId`。
4. `Shared::module_graph` 可能递归建子图，并检测环。
5. 根据子图端口规格创建 `Submodule` 节点。
6. 位置连接不得越界；命名连接不得重复。
7. 输入方向按 `operand(e, s.width)` 求值后加入 `pending`。
8. 输出方向必须接到信号或位选；位宽不匹配走声明位宽直接拒绝，因为两侧都已由声明固定。

**本节来源**
- [elaborate.rs:1607-1750](file://verilite-frontend/src/elaborate.rs#L1607-L1750)

### 第二遍：端口连线与别名解析

`Build::run()` 在最后三步执行：

1. `connect_pending()`：把 `Pending` 里的 `bits` 逐个解析，再交由 `wire_runs(seq, dst, span)` 成段接线。
2. `infer_boundary_kinds()`：收集证据，一次确定所有边界 `PortKind`。
3. `rebuild_name_index()`：供加载器与路径查询使用。

`resolve(src, span)` 沿 `SrcRef::Net` 链向后追踪，维护 `resolving` 集合检测直连环，并报告：

| 错误 | 场景 |
|---|---|
| `"信号 \`x\` 的直连别名成环"` | `Net(name)[bit]` 通过 `buf` 别名互相引用。 |
| `"未知信号 \`x\`"` | `Net` 表中没有该名字。 |
| "`x[bit]` 无驱动却被读取" | 读到未赋值的 bit。 |
| `"别名未解析"` | `wire_runs` 遇到仍为 `Net` 的源。 |

`wire_runs` 的逻辑是：

- 把连续同源相邻 bit 归并为一段。
- 若这段已是源端口的完整区间，直接建线。
- 否则插入 `Slice`，再把多段通过 `Concat` 拼回目标位宽。
- 单段可直接对接目标端口。

```mermaid
flowchart TD
    Start(["wire_runs(seq, dst, span)"]) --> Empty{"是否为空？"}
    Empty -->|是| Done["结束"]
    Empty -->|否| Scan["逆序扫描每个 Src"]
    Scan --> IsEp{"是否已解析为 Ep？"}
    IsEp -->|否| Bad["报「别名未解析」"]
    IsEp -->|是| Run{"是否与上一段同源且位连续？"}
    Run -->|是| Merge["合并 lo/hi"]
    Run -->|否| NewRun["新增段落"]
    Merge --> Next["继续扫描"]
    NewRun --> Next
    Next --> Done2{"扫描完？"}
    Done2 -->|否| Scan
    Done2 -->|是| Split{"分段需 Slice？"}
    Split -->|否| OneSeg["按段直连或 Concat"]
    Split -->|是| InsertSlice["插入 Slice"]
    InsertSlice --> Concat["必要时插入 Concat"]
    Concat --> Wire["写入目标端口"]
    OneSeg --> Wire
    Wire --> Done
```

**图示来源**
- [elaborate.rs:1850-1900](file://verilite-frontend/src/elaborate.rs#L1850-L1900)

**本节来源**
- [elaborate.rs:1850-1900](file://verilite-frontend/src/elaborate.rs#L1850-L1900)

### PortKind 推断机制

`infer_boundary_kinds()` 的输入是整个图已经完成后的 `uses`：

| 判定 | 依据 |
|---|---|
| Clock | 出现在 `always` 敏感列表中。 |
| Reset | 出现在 `if (p) q <= 常量; else q <= d;` 的条件位置。 |
| Output 传递 | 驱动它的 Input 只有纯直通，就把 Input 的 `PortKind` 传给 Output。 |
| Data | 既无法确定为上述类型，也未产生冲突证据。 |

规则要点：

1. 推断只在 `Build` 内按端口名收集证据，键为端口名而非节点名，因为 `fresh` 可能修改节点名，但线网表和 `always` 中都是原始端口名。
2. `passthrough_kind()` 要求：每个 bit 只有一个驱动；每个驱动正好映射 `Input` 的第 i 位；全部来源是同一个 `Input` 节点。
3. 若多个证据相互冲突，`ambiguous()` 构造一条 Error，逐条列出 `why ⇒ kind (file:line:column)`，而不是静默降级为 Data。
4. root 边界一律恒 `Data`，不参与此推断。

```mermaid
stateDiagram-v2
    [*] --> Collected : "收集 KindUse"
    Collected --> Inferring : "遍历 BoundaryRef"
    Inferring --> Confirmed : "证据唯一"
    Inferring --> Ambiguous : "出现矛盾证据"
    Ambiguous --> ConfirmFail : "报 ParamInvalid"
    Confirmed --> Data : "无有效证据"
    ConfirmFail --> Data
```

**图示来源**
- [elaborate.rs:192-220](file://verilite-frontend/src/elaborate.rs#L192-L220)
- [elaborate.rs:800-860](file://verilite-frontend/src/elaborate.rs#L800-L860)

**本节来源**
- [elaborate.rs:800-860](file://verilite-frontend/src/elaborate.rs#L800-L860)

### 与 lower_to_flat 的约定关系

`lower_to_flat(project, root)` 不负责展开，而是在已经正确的 `Project` 上做深度平铺：

- `FlatNodeId` 与 `SignalId` 在此分配。
- `InstancePath` 由 `Node.name` 链组成，因此与 `project.root` 路径查询、`StimulusConfig` 的回填保持一致。
- Submodule 的端口直接别名到子图边界节点的端口，父子图间的连线最终并入同一段 `SignalId`。这是两层嵌套多驱动检测的前提。
- 环检测在此再次发生，`stack` 内同一 `GraphId` 出现两次才是环。

**本节来源**
- [lower.rs:1-40](file://verilite-core/src/lower.rs#L1-L40)
- [lower.rs:160-220](file://verilite-core/src/lower.rs#L160-L220)

## 依赖关系分析

`elaborate.rs` 依赖的核心接口可分为四类。

```mermaid
graph TB
    Elaborate["elaborate.rs"]
    Ast["ast.rs"]
    Span["span.rs<br/>Source / Span"]
    Lex["lex.rs<br/>Num / Base"]
    Core["verilite_core<br/>graph / project / diag"]

    Elaborate --> Ast
    Elaborate --> Span
    Elaborate --> Lex
    Elaborate --> Core
    Core --> Graph["graph.rs<br/>PortKind / ResizeMode / NodeKind"]
    Core --> Proj["project.rs<br/>Project / InstancePath"]
```

**图示来源**
- [elaborate.rs:20-33](file://verilite-frontend/src/elaborate.rs#L20-L33)
- [graph.rs:20-110](file://verilite-core/src/graph.rs#L20-L110)
- [project.rs:1-20](file://verilite-core/src/project.rs#L1-L20)

| 外部类型 | 用途 |
|---|---|
| `CircuitGraph` | 保存节点、端口、连线、布局与 name index。 |
| `Project` | 多图容器、root 图 Id、stimulus、版本与 next graph id。 |
| `PortKind` | `Data`/`Clock`/`Reset`/`Enable`。 |
| `ResizeMode` | 只用 `ZeroExtend` 与 `Truncate`。 |
| `InstancePath` | 子模块路径，与 `lower` 同域。 |
| `DiagCode` | `ParamInvalid`、`WidthMismatch`、`UnsupportedSyntax`、`Other` 等错误码。 |
| `port_specs` | 由各节点 `NodeKind` 推导端口名称、方向、位宽与 kind。 |

**本节来源**
- [elaborate.rs:20-33](file://verilite-frontend/src/elaborate.rs#L20-L33)
- [graph.rs:20-180](file://verilite-core/src/graph.rs#L20-L180)
- [project.rs:1-40](file://verilite-core/src/project.rs#L1-L40)

## 性能与复杂度特性

| 阶段 | 主要数据结构和开销 |
|---|---|
| `eval_params` / `collect_ports` | 与模块大小线性相关。 |
| `lower` + `width_of` | 按表达式节点数展开，每个字面量按位数构造 `LogicVec`。 |
| `assign`/`instance`/`always` | 每项最多写入一次 `drive` 与少量 `pending`。 |
| `resolve` | 沿别名链线性回溯；`resolving` 集合检测环，避免无限循环。 |
| `wire_runs` | 对每批 `bits` 做一次排序扫描，按连续位分组，最后按段数量建少量 `Slice`/`Concat`。 |
| `infer_boundary_kinds` | 对每条边界证据做线性扫描，冲突时构造多条提示字符串。 |
| `instance_paths` | 限定在 `#[cfg(test)]`，按图内节点枚举深度优先行走。 |

整体时间复杂度可近似表达为：

- 设模块语句数为 S、平均位宽为 W、总节点数为 N，则驱动写列为 O(S · W)。
- 别名解析总步数不超过别名链长，因 `resolving` 阻止同一 `Src` 在单次解析中被重复展开。
- `wire_runs` 每次为一份端口位段做一次线性归并，不会产生二次位矩阵。

优化机会主要来自以下几个方面：

1. 如果别名链很长，可按需要引入扁平化缓存，但目前规模下单次解析成本有限。
2. `wires_into` 等测试辅助会做全图线性扫描断言，适合调试，不适合高频生产路径。
3. 诊断串拼接发生在冲突场景，正常无错误路径只做必要最小拼接。

## 故障排查与诊断样例

### 常见错误汇总

| 错误类型 | 触发点 | 诊断特征 |
|---|---|---|
| 异步复位未交付 | `async_reset_diagnostic()` | 指向 `posedge reset_text`，消息含 `P0 导入未交付`。 |
| 模块重复定义 | `Ctx::run` 顶部 | 指向重复模块名。 |
| 无顶层 / 多顶层 / 全部被实例化 | `pick_root()` | 指向 `first.name.span` 或候选名 span。 |
| 模块实例化环 | `Shared::module_graph` | 输出 `A → B → C` 调用链。 |
| 端口重复声明 | `collect_ports` | 指向端口名。 |
| 非 ANSI 端口缺少方向 | `collect_ports` | 指向端口名 span。 |
| 端口位宽与 wire/reg 声明不一致 | `declare_nets` | `WidthMismatch`。 |
| 同一 net 重复声明且位宽变化 | `declare_nets` | `WidthMismatch`。 |
| 位选越界 | `lower` / `lvalue_slots` / `drive` | 指向具体 `name[bit]` 所在 span。 |
| 位宽不一致 | `push_pending` | 源位 vs 目标位，`WidthMismatch`。 |
| 参数名被赋值 | `lhs_slots` | `ParamInvalid`。 |
| 模块未定义 | `submodule` | `Other`。 |
| 端口重复连接 | `submodule` | `ParamInvalid`。 |
| 位置连接多于端口数 | `submodule` | `ParamInvalid`。 |
| 输出端口位宽不匹配 | `submodule` | `WidthMismatch`，且不自动适配。 |
| 门连接数错误 | `gate` | `UnsupportedSyntax`。 |
| 直连别名环 | `resolve` | `Other`。 |
| 未知信号 | `resolve` | `ParamInvalid`。 |
| 信号无驱动 | `resolve` | `ParamInvalid`。 |
| 多驱动 | `drive` 后保留多源 | 由 `validate` 报 `MultiDriver`，不是此处错误。 |
| 边界 PortKind 冲突 | `ambiguous()` | `ParamInvalid`，逐条列出证据。 |

### 多驱动诊断

`Elaborate` 不认为同一 bit 存在两条 `assign` 就是运行时错误：`drive` 直接把第二个 `Src` 追加到 `drive[bit]`。真正诊断由 `verilite_core::validate` 产生，形式通常为多驱动警告，指向受影响的信号。

**本节来源**
- [elaborate.rs:160-170](file://verilite-frontend/src/elaborate.rs#L160-L170)
- [elaborate.rs:800-860](file://verilite-frontend/src/elaborate.rs#L800-L860)
- [elaborate.rs:1850-1900](file://verilite-frontend/src/elaborate.rs#L1850-L1900)

### 端口宽度不匹配

端口宽度检查有三个层次：

1. 端口声明与 `wire`/`reg` 声明不一致：`declare_nets` 报 `WidthMismatch`。
2. 输入表达式与子模块输入端口位宽不等：`push_pending` 报 `WidthMismatch`。
3. 子模块输出端口位与赋值目标不等：`submodule` 直接报错，不调用 `resize`。

第 3 条的规则原因是输出侧的位宽完全由子模块端口声明决定，不应由父图的赋值写法改变接口契约。

**本节来源**
- [elaborate.rs:560-645](file://verilite-frontend/src/elaborate.rs#L560-L645)
- [elaborate.rs:1695-1750](file://verilite-frontend/src/elaborate.rs#L1695-L1750)

### 两级子模块电路经 elaborate 后的结构示意

以下示意一个两级子模块电路的结构形态。根图有一个 Clock 源节点和若干普通边界，其中一个输入端口连接到一个名为 `adder` 的子图；`adder` 内部还有更深的层级。

```mermaid
graph TB
    Root["根图：top"]
    Clk["Clock 源节点：1 位 Out"]
    Boundary["边界节点：Input/Output"]
    SubTop["Submodule 节点：top"]
    SubInner["子图：adder"]
    Gate["表达式或寄存器节点"]

    Root --> Clk
    Root --> Boundary
    Root --> SubTop
    SubTop --> SubInner
    SubInner --> Gate
    SubInner --> Boundary
```

图表说明：

- `top` 内的 `input clk` 被识别为 `Clock` 源节点，而不是 `Boundary`。
- `top` 内部仍有普通 `Data` 边界，例如 `input [N:0] a;` 与 `output [N:0] q;`。
- 普通边界在 `infer_boundary_kinds()` 后才能确定 `PortKind`；根边界不参与。
- 子图之间通过 `Submodule(graph)` 引用，`InstancePath` 使用 `Node.name` 序列串联。
- 同一模块的不同参数特化拥有不同 `ModKey`，进而映射到不同 `GraphId`。

**本节来源**
- [elaborate.rs:385-405](file://verilite-frontend/src/elaborate.rs#L385-L405)
- [elaborate.rs:1920-1960](file://verilite-frontend/src/elaborate.rs#L1920-L1960)
- [project.rs:100-140](file://verilite-core/src/project.rs#L100-L140)

### 主要诊断格式

`elaborate` 的诊断遵循统一模板：

1. 正文内容为业务描述。
2. 附加 `（file:line:column）`。
3. 若源码片段不为空，追加冒号及缩进前的代码行。
4. `source` 字段填写 `Source::locate(span.start)`。
5. 对外 API 包装为 `Vec<Diagnostic>` 的第一个元素。

异步复位诊断单独使用 `async_reset_diagnostic()`，错误码为 `ParamInvalid`，消息包含 `P0 导入未交付（需求 §4.6.10）`。

**本节来源**
- [elaborate.rs:33-85](file://verilite-frontend/src/elaborate.rs#L33-L85)
- [elaborate.rs:110-145](file://verilite-frontend/src/elaborate.rs#L110-L145)

### 断言体系提供的验证保障

`elaborate_tests.rs` 提供了一整套不变量检验：

- `ok()` / `err()` 把 `parse` 与 `elaborate` 联调用，失败时打印 `render(diags)`。
- `assert_fully_sound()` 要求 `validate::check_all` 中不存在任何 `Severity::Error`。
- `assert_source()` 确认 root 源节点为 `PrimitiveParams::None`、单 1 位 Out 端口且端口 kind 与节点类型一致。
- `assert_boundary()` 确认 `params == Boundary{ port_kind }`，并且端口 kind 同步。
- `wires_into()` 用于检查连线是否落到期望的槽位。
- `instance_paths()` 仅在 test cfg 中暴露，返回深度优先路径与图 Id。

这表明展开产出的 `Project` 不仅要能通过 JSON 序列化加载，还要满足完整的内部结构不变量。

**本节来源**
- [elaborate_tests.rs:1-30](file://verilite-frontend/src/elaborate_tests.rs#L1-L30)
- [elaborate_tests.rs:140-220](file://verilite-frontend/src/elaborate_tests.rs#L140-L220)

## 结论

`elaborate` 把 Verilog 最小子集的 AST 转译为一个可校验、可序列化、可低层化的 `Project`。其设计价值主要体现在三点：

1. **解耦声明与拓扑**：两遍建图、`drive` 与 `pending` 分离，以及 `Net.drive` 的多源模型，使源码不必强制按驱动时序书写。
2. **语义延迟确定**：`PortKind`、`ResizeMode`、DFF 复位参数、子模块图 Id 都在可用证据齐备后才定稿，从而避免早期猜测带来的连锁错误。
3. **错误口径可控**：对外 API 只返回第一条诊断，内部保留详细 `Span`，并让 `validate` 集中给出 Warning/Info；`P0` 明确不处理异步复位、不生成 `SignExtend`。

对于后续使用者，最值得关注的三条约定是：

- `Project.graphs` 与 `Project.root` 之外，不要假定节点 Id 稳定，应通过 `name_index` 或 `resolve_path` 定位。
- `InstancePath` 与 `lower_to_flat` 的扁平路径语义一致，激励回填应以该路径为主键。
- `Project` 必须通过 `validate::check_all` 的零错误标准；测试中 `assert_fully_sound()` 代表这条质量门槛。