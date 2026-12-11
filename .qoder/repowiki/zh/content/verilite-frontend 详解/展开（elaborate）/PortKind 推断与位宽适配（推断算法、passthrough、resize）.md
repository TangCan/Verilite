# PortKind 推断与位宽适配（推断算法、passthrough、resize）

<cite>
**本文档引用的文件**   
- [elaborate.rs](file://verilite-frontend/src/elaborate.rs)
- [lib.rs](file://verilite-frontend/src/lib.rs)
- [ast.rs](file://verilite-frontend/src/ast.rs)
- [lex.rs](file://verilite-frontend/src/lex.rs)
- [span.rs](file://verilite-frontend/src/span.rs)
</cite>

## 目录
1. [引言](#引言)
2. [项目结构定位](#项目结构定位)
3. [核心数据结构](#核心数据结构)
4. [执行顺序与时机约束](#执行顺序与时机约束)
5. [PortKind 证据收集与输入端推断](#portkind-证据收集与输入端推断)
6. [Output 纯直通判定](#output-纯直通判定)
7. [Ambiguous 诊断格式](#ambiguous-诊断格式)
8. [位宽字面传播与 operand / resize 链路](#位宽字面传播与--operand--resize-链路)
9. [根源节点与激励配置](#根源节点与激励配置)
10. [EvalParams 常量表达式求值](#evalparams-常量表达式求值)
11. [依赖关系分析](#依赖关系分析)
12. [性能特征与优化点](#性能特征与优化点)
13. [疑难排查](#疑难排查)
14. [结论](#结论)

## 引言

本节文档聚焦 `verilite-frontend/src/elaborate.rs` 中两个相互耦合的阶段：

- **PortKind 推断与输出直通判定**：在子图内部，根据 `always` 敏感列表、复位条件表达式以及 Output 驱动路径，决定 Input/Output 边界应使用 `Clock`、`Reset`、`Enable` 还是默认 `Data`。若某条边界既被用作时钟又作为普通数据信号参与 assign 读取，则必须报错，不能静默降级为 `Data`。
- **位宽适配**：在算术中把不匹配的位宽通过 `Resize` 节点连接起来；窄到宽用 `ZeroExtend`，宽到窄用 `Truncate`。P0 不实现 `SignExtend`，因此永不尝试符号扩展。

这两个功能由同一个 `Build` 生命周期持有线网表、`pending` 队列、边界集合以及用法证据，并在 `run()` 的固定顺序里依次完成参数求值、端口声明、语句处理、待连端口连线、最后再回写边界 kind。由于父图的子模块端口形状从 `port_specs` 读取子图状态，因此「推断必须在插入 `shared.graphs` 之前定稿」是这条管线正确性的核心前提。

## 项目结构定位

`elaborate.rs` 是整个前端展开阶段的核心实现文件，它位于 `verilite-frontend/src` 包内，并通过该包的 `lib.rs` 向外暴露 `elaborate` 入口。它同时依赖 AST、词法、span 三个底层模块，并消费 `verilite-core` 提供的 `CircuitGraph`、`PortKind`、`PortSpec`、`NodeKind`、`PrimitiveParams`、`StimulusConfig`、`LogicVec` 等类型。

```mermaid
graph TB
    A["elaborate.rs<br/>elaborate / Build / Shared"] --> B["ast.rs<br/>Expr / Assign / Instance / Always / Conn / Lhs / Lvalue"]
    A --> C["lex.rs<br/>Base / Num"]
    A --> D["span.rs<br/>Span / Source"]
    A --> E["verilite-core<br/>CircuitGraph / PortKind / PrimitiveParams<br/>StimulusConfig / LogicVec / port_specs"]
    F["lib.rs<br/>crate entry"] --> A
```

**图表来源**
- [lib.rs:1-120](file://verilite-frontend/src/lib.rs#L1-L120)
- [elaborate.rs:1-80](file://verilite-frontend/src/elaborate.rs#L1-L80)
- [elaborate.rs:780-830](file://verilite-frontend/src/elaborate.rs#L780-L830)

**章节来源**
- [elaborate.rs:1-120](file://verilite-frontend/src/elaborate.rs#L1-L120)
- [lib.rs:1-150](file://verilite-frontend/src/lib.rs#L1-L150)

## 核心数据结构

PortKind 推断与位宽适配共享同一套中间表达。理解它们比直接读函数签名更重要。

| 结构体 | 用途 | 与本文主题的关联 |
|---|---|---|
| `Src` | 单个 bit 的驱动源，要么是某个图的 `(NodeId, PortId)`，要么是零节点直连的网名字符串 | `resolve`、`push_pending`、`wire_runs` 都按此单位推进 |
| `Val` | 以 `src` + `lsb` + `width` 表达的位段视图，而非具体数值 | `lower`、`operand`、`resize` 的返回值形态 |
| `Net` | 位宽 + 每 bit 的驱动源列表 + `reg` 初值 | `assign` 落驱动、`boundary_uses` 检查别名是否指向某边界 |
| `Pending` | 一个目标端口 + 按 LSB→MSB 排列的源 bit | `connect_pending` 批量解析为 wire |
| `KindUse` | 一条边界用法证据：`kind` + `why` + `span` | `ambiguous` 逐条拼装诊断 |
| `BoundaryRef` | 端口名、边界节点 ID、方向、声明 span | `infer_boundary_kinds` 遍历对象 |
| `ModKey` | 模块名 + 与默认值不同的参数环境 | `Shared::module_graph` 的缓存键 |
| `Env` | 参数名 → i64 的环境映射 | `width_of`、`int`、`eval_params` 共用 |

其中 `KindUse` 和 `BoundaryRef` 是 PortKind 推断的证据载体：前者记录“这个端口名在哪里、以什么 kind、出现在哪行”；后者提供“这个名字对应哪个节点”，从而让 `input_kinds` 按节点 Id 回写 `primitiveParams` 与每个端口的 `kind`。

**章节来源**
- [elaborate.rs:155-200](file://verilite-frontend/src/elaborate.rs#L155-L200)
- [elaborate.rs:201-225](file://verilite-frontend/src/elaborate.rs#L201-L225)
- [elaborate.rs:600-640](file://verilite-frontend/src/elaborate.rs#L600-L640)

## 执行顺序与时机约束

`Build::run` 的执行顺序决定了「为什么必须在 `connect_pending` 之后才推断，且必须在并入 `shared.graphs` 之前定稿」。

```mermaid
flowchart TD
    Start(["Build.run"]) --> Eval["eval_params"]
    Eval --> Ports["collect_ports"]
    Ports --> Nets["declare_nets"]
    Nets --> Loop{"按 m.items 循环"}
    Loop --> Assign["assign"]
    Loop --> Inst["instance"]
    Loop --> Always["always"]
    Loop --> Pending["connect_pending"]
    Pending --> Infer["infer_boundary_kinds"]
    Infer --> Rebuild["g.rebuild_name_index"]
    Rebuild --> Insert["shared.graphs.insert(id, g)"]
    Insert --> Return(["返回 GraphId"])
```

**图表来源**
- [elaborate.rs:275-320](file://verilite-frontend/src/elaborate.rs#L275-L320)
- [elaborate.rs:395-430](file://verilite-frontend/src/elaborate.rs#L395-L430)

### 时序约束说明

1. **必须先 `connect_pending`**。只有待连端口全部解析成 `Wire` 后，`buf` 别名才会落到真实端口，`boundary_uses` 中的 `resolve(SrcRef::Net(name), 0)` 才能命中当前边界节点。若提前推断，所有 `Net` 别名都解不出来，输入端永远只能得到 `Data`。
2. **推断前必须读完整张图**。`always` 可能在任何位置调用 `note_use`；实例也可以改变内部网络，从而影响 `Assign` 的右侧结果。`run()` 采用先声明、再遍历全部 `items`、最后 `connect_pending` 的三段式，保证 `infer_boundary_kinds` 拿到最终事实。
3. **必须先在 `self.shared.graphs.insert(id, g)` 之前写入子图内部节点的 `primitiveParams.port_kind`**。因为 `Submodule` 的端口规格来自 `port_specs(&self.shared.graphs, ...)`；如果此时子图已经放入 `graphs`，而它的 `port_kind` 仍停留在构造时写入的 `Data`，父图会把 Data 形状绑定到实例端口上，后续即使修正也不会刷新已绑定的端口元信息。

此外，`root` 不参与推断：`infer_boundary_kinds` 开头对 `is_root` 直接返回成功。这是因为需求规定 root 边界恒为 `Data`，其时钟/复位/使能语义改由根保留名识别出的 1 位源节点承担。

**章节来源**
- [elaborate.rs:275-320](file://verilite-frontend/src/elaborate.rs#L275-L320)
- [elaborate.rs:355-380](file://verilite-frontend/src/elaborate.rs#L355-L380)
- [elaborate.rs:430-470](file://verilite-frontend/src/elaborate.rs#L430-L470)
- [elaborate.rs:395-430](file://verilite-frontend/src/elaborate.rs#L395-L430)

## PortKind 证据收集与输入端推断

### note_use 只作用于非 root 边界

证据收集发生在 `always` 处理期间。每次遇到时钟，都会记录一次 CLOCK_USE；若识别出 `if (p) q <= 常量; else q <= d;` 复位形状，则额外记录 RESET_USE。注意这两个调用都传入当前代码位置的 span，以便诊断能够重放源码片段。

`note_use` 的根门控很关键：当 `is_root == true` 时立即返回，不把证据加入 `self.uses`。原因是 root 边界恒为 `Data`，即便名称满足 Clock/Reset 的模式也会被 `root_source_kind` 单独处理为 1 位 Out 源节点，不应混入子图边界的推断逻辑。

证据常量定义如下：

- `CLOCK_USE = "出现在 always 敏感列表"`
- `RESET_USE = "用作 if (p) q <= 常量; else q <= d; 的复位条件"`

这两条字符串会原样进入诊断文本，因此属于用户可见接口的一部分。

### 输入端：名称直配与别名两种命中方式

`infer_boundary_kinds` 遍历所有 `Dir::Input` 边界，对每条边界调 `boundary_uses(b)`，然后按 `PortKind` 去重统计：

| seen 长度 | 决策 | 依据 |
|---|---|---|
| 0 | 保持 `Data` | 没有任何证据 |
| 1 | 使用该种 kind | 唯一解释 |
| ≥2 | 调用 `ambiguous` 失败 | 无法唯一推断 |

`boundary_uses` 的实现策略值得注意：它并不只比较 `name == b.name`，而是对**每一条已有证据的名称**都做一次 `resolve(SrcRef::Net(name), 0)`，检查归约结果是否恰好是 `SrcRef::Ep(ep)` 且 `bit == 0` 且 `ep.0 == b.node`。换言之，若某处 `assign b = a;` 让 `a` 成为 `b` 的别名，那么对 `a` 的 always 敏感也会间接计入 `b` 的证据集合。这正是结构化导出下 always 不再直写边界名的场景所必需的补偿。

随后证据按 `span.start` 排序，确保诊断顺序不随哈希迭代变化。这样使用者重复运行同一份源码时，同一名口的两条证据顺序保持一致，便于对比回归结果。

```mermaid
flowchart LR
    A["boundary_uses(b)"] --> B["遍历 self.uses 每个 name"]
    B --> C{"resolve(Net(name),0)<br/>命中 ep==b.node 且 bit==0 ?"}
    C -->|是| D["追加该 name 的所有 KindUse"]
    C -->|否| E["跳过"]
    D --> F{"name == b.name ?"}
    F -->|是| G["也追加"]
    F -->|否| H["仅别名命中"]
    G --> I["按 span.start 排序"]
    H --> I
    I --> J["返回有序证据"]
```

**图表来源**
- [elaborate.rs:480-525](file://verilite-frontend/src/elaborate.rs#L480-L525)

**章节来源**
- [elaborate.rs:430-470](file://verilite-frontend/src/elaborate.rs#L430-L470)
- [elaborate.rs:480-525](file://verilite-frontend/src/elaborate.rs#L480-L525)
- [elaborate.rs:1630-1750](file://verilite-frontend/src/elaborate.rs#L1630-L1750)

## Output 纯直通判定

Output 的 `passthrough_kind` 回答一个更精确的问题：**这个输出是否只是某个 Input 的第 0..N 位的一一映射？**

判断流程依次为：

1. 从 `nets` 取出该输出的线网。
2. 逐 bit 检查 `net.drive[i]` 是否为单元素数组；否则返回 `None`。
3. 对该唯一驱动调 `resolve`：
   - 若归约结果不是 `Ep`，说明中间插了 Slice/Concat/Resize 等非直通逻辑 → `None`。
   - 若 `resolved.bit != i as u32`，说明位序错位 → `None`。
   - 若 `g.nodes[&ep.0].kind != NodeKind::Input`，说明没有回到某个边界输入 → `None`。
4. 累计 `from` 目标节点 Id；若多次出现不同 Input 节点则 `None`。
5. 最后在 `input_kinds` 中查找该 Input 节点对应的最终 kind：找不到或该 Input 本身被推断为 `Data` 时退回 `Data`。

要求里的关键点在于两点：一是驱动必须是同一个 Input 边界，二是位号必须逐位对齐。这两个条件一起排除了“跨位交换”“只取高位不取低位”“来自多个输入拼接”等情况。

另一个容易被忽略的细节是 `buf` 别名。`GateKind::Buf` 会把输入记为 `SrcRef::Net("buf")` 形式的网引用，而不是直接 `Ep`。由于 `passthrough_kind` 走 `resolve`，这些网会在别名表中继续归约到真正的输入端口 Ep，从而被视为合法直通。这也是 `boundary_uses` 同样使用 `resolve` 的原因——两处需要同一套语义。

```mermaid
flowchart TD
    S["passthrough_kind(b, input_kinds)"] --> N["取出 net"]
    N --> L{"逐位 drivers 是否恰好 1 个？"}
    L -->|否| R1["返回 None"]
    L -->|是| R["resolve(drivers[0])"]
    R --> T{"结果是 Ep 且 bit == i ?"}
    T -->|否| R2["返回 None"]
    T -->|是| U{"ep.kind == Input ?"}
    U -->|否| R3["返回 None"]
    U --> V{"from 是否全部相同 Input 节点？"}
    V -->|否| R4["返回 None"]
    V --> W["查 input_kinds[from]"]
    W --> X{"查到且非 Data？"}
    X -->|是| Ok["返回该 kind"]
    X -->|否| Fail["返回 None"]
```

**图表来源**
- [elaborate.rs:525-570](file://verilite-frontend/src/elaborate.rs#L525-L570)

**章节来源**
- [elaborate.rs:525-570](file://verilite-frontend/src/elaborate.rs#L525-L570)

## Ambiguous 诊断格式

`ambiguous(b, uses)` 的职责是把多条冲突证据拼成一条可回放的诊断消息。它逐条生成形如：

```
{} ⇒ {:?}（file:line:col）
```

即：

- `{}`：证据提示文案，来自 `CLOCK_USE` 或 `RESET_USE`。
- `{:?}`：Rust 枚举打印形式，实际输出 `Clock`、`Reset` 或 `Enable`。
- `file:line:col`：`source.locate(u.span.start)` 得到的源码位置。

各条之间用中文全角分号 `；` 拼接，外层包裹一段以端口名为中心的信息头，包含子图名称、边界端口名以及需求编号 §4.6.11 / FR-VF-11。

这种设计有两个意图：

1. **可回放**。`DiagCode` 设为 `ParamInvalid`，携带文件路径与行列号，IDE 诊断面板和测试断言都能逐项比对，不会因为集合无序而误报 flaky。
2. **可操作**。提示文案不是抽象错误码，而是自然语言解释，用户只需删掉一处使用或改名即可消除歧义。

一个典型样例的文字骨架如下（示例仅展示格式，不嵌入源码内容）：

```
子图 `top` 的边界端口 `sel` 无法唯一推断 PortKind（需求 §4.6.11 / FR-VF-11）：出现在 always 敏感列表 ⇒ Clock（test.v:12:5）；用作 if (p) q <= 常量; else q <= d; 的复位条件 ⇒ Reset（test.v:18:9）
```

可以看到第一条证据是敏感列表贡献的 `Clock`，第二条是来自复位形状的 `Reset`，二者对同一端口给出不同解释，因此必须由开发者裁决。

```mermaid
sequenceDiagram
    participant Ctx as "Ctx::diag"
    participant Use as "KindUse"
    participant Loc as "Source::locate"
    participant Err as "Diagnostic"

    Ctx->>Loc: locate(span.start)
    Loc-->>Ctx: file/line/column
    loop 对每条 uses
        Ctx->>Use: read why/kind/span
        Use-->>Ctx: kind use
        Ctx->>Ctx: 拼接 "{} ⇒ {:?}(file:line:col)"
    end
    Ctx->>Err: Diagnostic::error(ParamInvalid, 组合后的消息)
    Err-->>Ctx: 可回放的诊断
```

**图表来源**
- [elaborate.rs:560-600](file://verilite-frontend/src/elaborate.rs#L560-L600)
- [elaborate.rs:480-525](file://verilite-frontend/src/elaborate.rs#L480-L525)

**章节来源**
- [elaborate.rs:560-600](file://verilite-frontend/src/elaborate.rs#L560-L600)
- [elaborate.rs:480-525](file://verilite-frontend/src/elaborate.rs#L480-L525)

## 位宽字面传播与 operand / resize 链路

### width_of：上下文位宽的向上回溯

`width_of(e, want)` 的目标不是计算值，而是回答「这段表达式在当前上下文至少应该有多少位」。它是 `operand` 与 `lower` 之间的安全阀。

| 表达式类别 | 宽度决策 | 说明 |
|---|---|---|
| `Num` | `lit.width.unwrap_or(want.max(1))` | 字面量自带位宽就用；十进制无显式位宽时退化为上下文，但最小为 1，避免 0 位常量破坏后续 Resize |
| `Name` 且在 `env` 中 | `want.max(1)` | 参数名与无位宽整数同口径，因此不需要 Resize |
| `Name` 不在 `env` | `touch(name)` 的实际网宽 | 隐式 1 位 `wire` |
| `Select` | 位选恒 1 位；范围选为 `msb - lsb + 1` | 范围反向时报 `ParamInvalid` |
| `Concat` | 各子项宽度之和 | 子项递归传 `want = 0` |
| `Unary Not` | 1 位 | 其余一元运算回退到子表达式 |
| Binary / Compare | 比较恒 1 位 | 算术比较返回 1，不继承操作数宽度 |
| Binary 其他 | `max(lhs, rhs, want)` | 两侧最大，同时不小于期望 |
| Ternary | `max(yes, no, want)` | 分支最大值也不小于期望 |

特别注意：`WidthMismatch` 和位宽为 0 的错误分别发生在 `push_pending` 与 `width_of` 的不同层次。`width_of` 偏保守地给下限，真正强制相等的是 `push_pending(v.width == port_width(dst))`。

### operand：降维后再适配

`operand(e, w, span)` 只做两件事：

1. 调 `lower(e, w)?`，得到按上下文位宽组织的 `Val`。
2. 调 `resize(&v, w, span)`，在必要时插入 `Resize` 节点。

这一步把「表达式结构」转换成「可直接推入端口的位视图」。对于比较运算，`lower` 已经在 `Binary` 分支里按两侧最大宽度求值并生成 1 位 Mux 风格的输出，`operand` 只是再统一过一遍 `resize`，而等宽分支不会真的建节点。

### resize：ZeroExtend 与 Truncate，绝不 SignExtend

`resize(v, want, span)` 的逻辑非常短但很关键：

- 若 `v.width == want`，直接复制视图，零分配。
- 若 `v.width < want`，选择 `ResizeMode::ZeroExtend`。
- 否则选择 `ResizeMode::Truncate`。

这里明确要求 P0 不实现有符号扩展，因此不使用 `SignExtend`。`SignExtend` 只在未来 P1 任务中作为可选模式存在。

随后创建 `Resize` 节点时，必须把 `specs[0].width` 改写为 `v.width`。端口规格表里 Resize 的输入默认是 1 位；如果不改，`check_wire` 会在后续校验阶段因「规格位宽与实际接入位宽不一致」报错。这是实现细节，但直接决定整个链路能否跑通。

最后把视图通过 `push_pending` 挂进 `Resize` 的第一个输入端口，并把返回值描述为该节点的输出端口 Ep。之所以走 `push_pending` 而不是直接 `wire`，是因为 `v` 可能代表网的一段区间；第二遍的 `wire_runs` 会先为非常规区段插入 `Slice`，再把连续同源区段合并为直连或 Concat。

```mermaid
flowchart TD
    A["operand(e, w, span)"] --> B["lower(e, w)"]
    B --> C["resize(v, w, span)"]
    C --> D{"v.width == want ?"}
    D -->|是| E["返回 v.clone()"]
    D -->|否| F{"v.width < want ?"}
    F -->|是| G["mode = ZeroExtend"]
    F -->|否| H["mode = Truncate"]
    G --> I["构建 Resize(params, specs)"]
    H --> I
    I --> J["specs[0].width = v.width"]
    J --> K["make(NodeKind::Resize)"]
    K --> L["push_pending(v, pin(node,0))"]
    L --> M["返回输出端口的 Val"]
```

**图表来源**
- [elaborate.rs:1050-1120](file://verilite-frontend/src/elaborate.rs#L1050-L1120)
- [elaborate.rs:1410-1460](file://verilite-frontend/src/elaborate.rs#L1410-L1460)
- [elaborate.rs:1500-1560](file://verilite-frontend/src/elaborate.rs#L1500-L1560)

### 插入 Resize 前后的表达式树对比

为了帮助读者建立直观认识，下面用「概念性表达式树」说明插入 Resize 前后的差异，不直接展示仓库源码，但完全映射到 `operand` / `resize` / `push_pending` 的行为。

**输入前**：表达式 `A + 4'b0011` 中，假设 `A` 是 4 位，常量是 4 位，则 `width_of` 返回 4，`operand` 不再需要 Resize。

**输入为 8 位加 4 位常量**：`width_of` 会取 `max(8, 4, want)`，所以算术分支期望 8 位。`lower` 产生的常量只有 4 位；`resize` 发现 `4 < 8`，于是：

- 插入 `Resize(target_width=8, mode=ZeroExtend)`。
- 把原 4 位视图推入 Resize 的第一个输入。
- 返回该 Resize 的 8 位输出视图。
- 上层 `op(NodeKind::Add, 8, "")` 的两个输入现在都是 8 位，可以安全推到 Add 的数据端口。

树形示意如下：

```mermaid
graph TB
    subgraph "插入 Resize 前"
        A1["A : 8 位"]
        C1["4'bx011 : 4 位"]
        X1["Add(in0:A,in1:C) : 8 位"]
        A1 --> X1
        C1 --> X1
    end

    subgraph "插入 Resize 后"
        A2["A : 8 位"]
        C2["4'bx011 : 4 位"]
        R2["Resize(target_width=8, ZeroExtend)"]
        X2["Add(in0:A,in1:out(resize)) : 8 位"]
        A2 --> X2
        C2 --> R2
        R2 --> X2
    end
```

上面的两张树不是源代码截图，只是 `operand` → `resize` → `push_pending` 所构造结构的概念模型。

**章节来源**
- [elaborate.rs:1050-1120](file://verilite-frontend/src/elaborate.rs#L1050-L1120)
- [elaborate.rs:1120-1210](file://verilite-frontend/src/elaborate.rs#L1120-L1210)
- [elaborate.rs:1410-1460](file://verilite-frontend/src/elaborate.rs#L1410-L1460)
- [elaborate.rs:1500-1560](file://verilite-frontend/src/elaborate.rs#L1500-L1560)

## 根源节点与激励配置

### root_source_kind：名称匹配为 1 位 Out 源节点

`root_source_kind(name)` 先通过 `is_reserved(name)` 做门禁，防止通用名字被误识别。匹配规则为：

| 名称模式 | `NodeKind` | 激励 |
|---|---|---|
| 以 `clk` 开头或等于 `clock` | `Clock` | 主时钟放在 `period_cycles = 1` 且 `running = true` |
| 以 `en` 开头或等于 `ce` | `Enable` | `value = Logic4::One` |
| 其他保留名 | `Reset` | `active_low = false`、`value = Logic4::Zero` |

命名约定来自 `naming::is_reserved`，因此两处名单来自同一批保留名，不会出现“一边识别另一侧不知道”的不一致。

识别成功后 `source(p, kind)` 会做三件事：

1. 强制检查 `p.width == 1`，否则报 `ParamInvalid`，因为源节点只有一个 1 位 Out 端口。
2. 通过 `specs(kind, PrimitiveParams::None)` 取得原始规格并构建节点。
3. 在同名网 `nets[p.name]` 中把驱动写成一个 `Src { src: SrcRef::Ep((node, 0)), bit: 0 }` 的单元素向量。

接着按 kind 写入 `shared.root_clocks`、`root_resets` 或 `root_enables` 之一。写入顺序严格按模块端口声明顺序，这满足需求中关于源节点按端口声明顺序排列的约定。

### root_stimulus：primary 仅第一个 Clock

`root_stimulus(&shared)` 接收 `Shared` 中已收集的三类源节点名，生成 `StimulusConfig`：

- 时钟：`InstancePath::root(name)` 作为键；`period_cycles = 1`；`running = true`；`primary = i == 0`。只有声明顺序中的第一个 Clock 会成为 `primary`。
- 复位：`active_low = false`；`value = Logic4::Zero`。默认高有效，因此静止态停在非激活电平 0。
- 使能：`value = Logic4::One`。

注意激励值写进 `StimulusConfig`，而不是 `Node.params`。这样做的意义是：根保留名只是 1 位数据源的语法糖，真实激励仍然由仿真阶段的 stimulus 子系统控制，而不是在网表参数层硬编码。这也解释了为什么 `source` 的 `params` 始终传 `PrimitiveParams::None`。

```mermaid
sequenceDiagram
    participant Build as "Build::run"
    participant RK as "root_source_kind"
    participant S as "Shared::source"
    participant SS as "root_stimulus"
    participant PC as "Project::stimulus"

    Build->>RK: 检查 p.name
    alt 命中保留名
        RK-->>Build: Some(NodeKind)
        Build->>S: source(p, kind)
        S->>S: make + nets 写入 1 位 Ep
        S->>Build: 写入 root_clocks/reset/enables
    else 未命中
        RK-->>Build: None
        Build->>Build: boundary(p)
    end
    Build->>SS: root_stimulus(shared)
    SS->>PC: StimulusConfig{ clock/reset/enable }
```

**图表来源**
- [elaborate.rs:200-235](file://verilite-frontend/src/elaborate.rs#L200-L235)
- [elaborate.rs:600-640](file://verilite-frontend/src/elaborate.rs#L600-L640)
- [elaborate.rs:1780-1810](file://verilite-frontend/src/elaborate.rs#L1780-L1810)

**章节来源**
- [elaborate.rs:200-235](file://verilite-frontend/src/elaborate.rs#L200-L235)
- [elaborate.rs:600-640](file://verilite-frontend/src/elaborate.rs#L600-L640)
- [elaborate.rs:1780-1810](file://verilite-frontend/src/elaborate.rs#L1780-L1810)

## EvalParams 常量表达式求值

`EvalParams` 阶段只允许求值能确定结果的静态表达式。支持形式包括：

| 支持 | 行为 |
|---|---|
| `Num` | `num_int(lit)` 转 `i64` |
| `Name` 且在 `env` | 直接取覆盖值 |
| `Unary Plus/Minus/BitNot/Not` | 递归求值并按需取负、按位取反或布尔化 |
| Binary 算术与按位 | `checked_add`、`checked_sub`、`checked_mul`；按位移位用 `wrapping_shl/shr`；按位与或异或直接位运算 |
| Binary 比较 | 返回 0 或 1 的 `i64` |
| `Ternary` | 先求 cond，再按非 0 选 yes |

禁止形式包括 `Select` 与 `Concat`，直接返回 `UnsupportedSyntax`，提示位选/拼接不能出现在参数或位宽这类常量表达式里。溢出统一走 `ParamInvalid`，消息为「参数常量表达式求值溢出」。

这种区分很合理：参数求值是编译期工作，如果允许任意动态索引，就会破坏 `defaults`、`ModKey` 缓存键与图名生成三者的一致性。所有能在 compile time 确定的东西都必须确定，不能在运行时猜。

```mermaid
flowchart TD
    A["int(e, env)"] --> B{"e 的类型"}
    B -->|Num| N["num_int(lit)"]
    B -->|Name & in env| V["env[id.text]"]
    B -->|Name not in env| E1["ParamInvalid：不是已求值的参数"]
    B -->|Unary| U["递归求 arg 后按 op 计算"]
    B -->|Binary| Y["左右递归求值"]
    B -->|Ternary| T["cond ≠ 0 取 yes，否则 no"]
    B -->|Select | X["UnsupportedSyntax"]
    B -->|Concat| Z["UnsupportedSyntax"]
    Y --> O{"checked_* 是否溢出？"}
    O -->|是| E2["ParamInvalid：参数常量表达式求值溢出"]
    O -->|否| OK["返回 i64"]
```

**图表来源**
- [elaborate.rs:920-1015](file://verilite-frontend/src/elaborate.rs#L920-L1015)

**章节来源**
- [elaborate.rs:920-1015](file://verilite-frontend/src/elaborate.rs#L920-L1015)

## 依赖关系分析

PortKind 推断与位宽适配并非孤立算法，它们贯穿建图的整个生命周期。

```mermaid
graph LR
    EP["eval_params"] --> CP["collect_ports"]
    CP --> DN["declare_nets"]
    DN --> ST["statement loop"]
    ST --> AP["assign"]
    ST --> IN["instance"]
    ST --> AL["always"]
    AP --> PP["push_pending"]
    IN --> PP
    AL --> NU["note_use"]
    AL --> PP
    PP --> CO["connect_pending"]
    CO --> DR["drivers_of"]
    CO --> RV["resolve"]
    RV --> WR["wire_runs"]
    CO --> IB["infer_boundary_kinds"]
    NU --> IB
    WR --> IB
    IB --> PW["write primitiveParams.port_kind"]
    PW --> IS["insert into shared.graphs"]
    ASW["width_of / operand / resize"] --> PP
```

**图表来源**
- [elaborate.rs:275-320](file://verilite-frontend/src/elaborate.rs#L275-L320)
- [elaborate.rs:430-600](file://verilite-frontend/src/elaborate.rs#L430-L600)
- [elaborate.rs:1350-1560](file://verilite-frontend/src/elaborate.rs#L1350-L1560)
- [elaborate.rs:1755-1900](file://verilite-frontend/src/elaborate.rs#L1755-L1900)

依赖要点：

- `note_use` 的调用方是 `always` 中的时钟与复位条件；它在 `connect_pending` 之前只记录字符串证据，不改动任何图形结构。
- `boundary_uses` 的输入 `uses` 必须已经完整，因此必须在 `connect_pending` 之后才可用；但它本身不修改 `pending`，只消费 `nets` 与 `uses`。
- `passthrough_kind` 依赖 `input_kinds`，而 `input_kinds` 来源于 `boundary_uses`，所以它必须在所有 Input 处理完后才能调用。
- `resize` 修改的是 `pending` 和 `g.nodes/g.next_node_id/g.next_port_id`，但还没有 `shared.graphs` 引用，因此不会污染父子图缓存。
- `wire_runs` 会插入 `Slice`/`Concat`；这与 Resize 一样，都属于「在第二遍布线时按需引入辅助节点」的设计。

**章节来源**
- [elaborate.rs:430-600](file://verilite-frontend/src/elaborate.rs#L430-L600)
- [elaborate.rs:1350-1560](file://verilite-frontend/src/elaborate.rs#L1350-L1560)
- [elaborate.rs:1755-1900](file://verilite-frontend/src/elaborate.rs#L1755-L1900)

## 性能特征与优化点

现有实现已经有一些明确的性能考量：

1. **`uses` 按 `HashMap<String, Vec>` 累积**：`note_use` 只在非 root 时进入，避免 root 的常用名字污染推断集合。虽然 `boundary_uses` 每次都遍历 `self.uses`，但对典型 RTL 而言规模受模块规模限制，代价是线性扫描而非多索引。
2. **证据排序使用稳定键 `span.start`**：牺牲少量排序开销换取诊断顺序确定性。这对测试回归特别重要。
3. **`resolve` 用 `HashSet<Src>` 挡环**：避免别名链导致无限循环；时间复杂度正比于别名深度。
4. **`wire_runs` 按逆序归并连续段**：把 `[bit=7,6,5]` 这样的连续序列归为一个 `runs` 段，减少 Concat/Slice 数量。
5. **`push_pending` 先做等宽校验**：`width_of` 尽量向上推导位宽，尽早降低 `Operand → Resize` 的必要性。真正的 Resize 只在真正不等时才插入节点。
6. **`mod_key` 只存非默认覆盖**：`defaults` 过滤掉与默认值相同的参数，保证默认实例与 `ModuleKey` 不含覆盖的形式复用同一张子图。

潜在改进方向包括：

- 如果 `uses` 规模较大，可以为每个 name 维护一份「是否已经计入当前边界」标记，避免 `boundary_uses` 中对同名别名做重复的 `resolve`。
- `per_bit.layers` 的多驱动广播是按位复制的，对很宽总线上可能存在冗余，可通过先聚合相同源再做切片来减少 `layers`。

**章节来源**
- [elaborate.rs:430-600](file://verilite-frontend/src/elaborate.rs#L430-L600)
- [elaborate.rs:1755-1900](file://verilite-frontend/src/elaborate.rs#L1755-L1900)
- [elaborate.rs:1290-1330](file://verilite-frontend/src/elaborate.rs#L1290-L1330)

## 疑难排查

本节把该文件中常见错误按照触发阶段归类。

| 现象 | 主要触发位置 | 排查建议 |
|---|---|---|
| 子图端口被标成 Data，实际应为 Clock | `infer_boundary_kinds` 对 root 直接返回 | 确认模块不是 root；确认 always 敏感列表确实出现在该端口名所在的网或其别名网 |
| Ambiguous 报 Clock 和 Reset 同时冲突 | `infer_boundary_kinds` 看到 ≥2 种 kind | 找出是哪处 always 把信号放进敏感列表；再看是否被写成复位条件的 p |
| 诊断里没有显示源码片段 | `Ctx::diag` 对空 span 无 snippet | 优先使用带 span 的诊断路径，不要把 Span::new(0,0) 用于用户错误 |
| 插入 Resize 后 check_wire 报错 | `resize` 未改 `specs[0].width` | 确认 Resize 输入规格已替换为真实源位宽 |
| 位选越界或赋值目标越界 | `sel_range`、`lvalue_slots` | 核对 `msb/lst` 大小及目标位宽 |
| 别名环报错 | `resolve` 中的 `resolving` 集合 | 检查 `buf` 直连是否形成闭环引用 |
| 未定义模块 | `submodule` 查 `ctx.modules` | 核对实例标识与顶层模块声明是否拼写一致 |
| 子模块输出位宽不匹配 | `submodule` 输出接左值时 | 输出端口不做宽度适配，必须改用中间网 + Resize 或调整左侧声明 |
| 子模块输出端连接表达式非信号名 | `submodule` 调用 `expr_lhs` | 只能用信号名或位选 |
| 参数常量表达式溢出 | `int` Binary `checked_*` 失败 | 拆分参数或用更宽中间常量 |
| 参数里用了 Select/Concat | `int` 显式分支 | 改用展开字面量或外部预计算 |

其中最值得重视的是「Ambiguous」分支：它会终止本图展开，并只携带第一条诊断。因此修复时必须同时解决两处冲突来源，而不能只改一处。

**章节来源**
- [elaborate.rs:430-600](file://verilite-frontend/src/elaborate.rs#L430-L600)
- [elaborate.rs:920-1015](file://verilite-frontend/src/elaborate.rs#L920-L1015)
- [elaborate.rs:1350-1560](file://verilite-frontend/src/elaborate.rs#L1350-L1560)
- [elaborate.rs:1755-1900](file://verilite-frontend/src/elaborate.rs#L1755-L1900)

## 结论

`elaborate.rs` 中的 PortKind 推断与位宽适配是一组高度耦合但职责清晰的算法：

- **时机上**，推断必须晚于 `connect_pending`、早于 `shared.graphs.insert`。前者保证别名可解析，后者保证父图读到的是最终 kind。
- **输入端**，证据收集只对非 root 生效；名称直配与别名归约都计入；去重后 0 条是 Data，1 条是唯一推断，≥2 条必须 Ambiguous。
- **输出端**，passthrough_kind 要求每 bit 单驱动、`resolve` 后仍是同一个 Input 且 `resolved.bit == i`，任一失败就静默退回 Data。
- **诊断**，`ambiguous` 逐条拼接 `"{} ⇒ {:?}（file:line:col）"`，保证可回放、可对比回归。
- **位宽传播**，`width_of` 让比较恒 1 位、Num 可退 `want.max(1)`、参数名与无位宽数字均不产生 Resize。
- **位宽适配**，`operand` → `lower` → `resize`，`ZeroExtend` 与 `Truncate` 二选一，P0 永不 `SignExtend`；Resize 输入规格必须改写为真实位宽，并走 `push_pending` 交由 `wire_runs` 补 Slice。
- **根节点**，`root_source_kind` 只负责识别 1 位源节点，真实激励由 `root_stimulus` 写入 `StimulusConfig`，其中主时钟 `period_cycles = 1`、`running = true`，Reset 高有效且静止态停在 0，Enable 默认 1。
- **常量求值**，`EvalParams` 接受 `Num`、`Name`、Unary、Binary 与 Ternary，拒绝 Select/Concat，溢出统一报 `ParamInvalid`。

整套设计的一个共同特点是：**尽可能把不确定性推迟到能判断的时刻，并在不确定时用可回放诊断告知使用者**，而不是静默退化为最安全的 `Data`。这使得端口语义在导入阶段就能被发现和纠正，而不是留到仿真或导出阶段才崩溃。