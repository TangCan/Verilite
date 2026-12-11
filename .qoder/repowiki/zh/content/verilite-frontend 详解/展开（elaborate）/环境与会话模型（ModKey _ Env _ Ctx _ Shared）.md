# 环境与会话模型（ModKey / Env / Ctx / Shared）

<cite>
**本文档引用的文件**
- [elaborate.rs](file://verilite-frontend/src/elaborate.rs)
- [lib.rs](file://verilite-frontend/src/lib.rs)
- [Cargo.toml](file://verilite-frontend/Cargo.toml)
- [stimulus.rs](file://verilite-core/src/stimulus.rs)
- [graph.rs](file://verilite-core/src/graph.rs)
</cite>

## 目录

1. [引言](#引言)
2. [设计动机：参数特化图名共享与环检测](#设计动机参数特化图名共享与环检测)
3. [Env 构造顺序：头参数表先于体内 parameter](#env-构造顺序头参数表先于体内-parameter)
4. [Ctx：模块查找、顶层挑选与诊断组装](#ctx模块查找顶层挑选与诊断组装)
5. [Shared：跨图的会话状态](#shared跨图的会话状态)
6. [执行总流程](#执行总流程)
7. [依赖关系分析](#依赖关系分析)
8. [性能与复杂度](#性能与复杂度)
9. [故障排查](#故障排查)
10. [小结](#小结)

## 引言

`verilite-frontend` 负责把 Verilog AST 展开成 `Project`。该 crate 对外只暴露 `import`，`parse`、`elaborate`、`instance_paths` 以及内部模块自 T2-07 起收口为 crate 内可见。整个“环境与会话”体系集中在 `elaborate.rs` 中，由四个关键类型共同完成：**`ModKey`**（图身份）、**`Env`**（参数环境）、**`Ctx`**（模块上下文）、**`Shared`**（跨图会话）。它们的作用是把“同名模块多次实例化”和“不同参数组合”统一规约成一张或多张 `CircuitGraph`，同时在参数求值阶段保留覆盖语义，在实例化阶段用栈检测环。

**本节来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [elaborate.rs:1-35](file://verilite-frontend/src/elaborate.rs#L1-L35)

## 设计动机：参数特化图名共享与环检测

### 为什么需要 `ModKey`

同一个模块被多处实例化时，可能出现三种情况：

| 实例场景 | 是否应共用同一张子图 | 原因 |
| --- | --- | --- |
| `foo u0; foo u1;`（均用默认参数） | 是 | 两处的参数环境与默认值完全一致，图结构相同，共用可避免重复建图 |
| `foo #(.a(2)) u0; foo u1;` | 否 | `u0` 的 `.a=2` 覆盖了默认的 `a`，必须得到另一张图 |
| `foo #(.b(1)) u0; foo #(.b(2)) u1;` | 否 | 两者覆盖的参数集合不同 |

因此图的身份必须是 **`模块名 + 环境`**。`ModKey` 的结构为 `module: String, env: Env`。关键在于 `Env` 只保存 **与默认值不同的参数**——这直接带来两个性质：

1. **默认实例化的图名等于模块名**：当实例不写任何 `#(...)` 覆盖时，`overrides.retain(|k, v| defaults.get(k) != Some(v))` 会把所有等于默认值的项剔除，最终 `env` 为空。此时 `ModKey { module: "foo", env: {} }` 就是该模块唯一的一次建图标记。
2. **同环境实例天然共用子图**：`Shared.keys: HashMap<ModKey, GraphId>` 以 `ModKey` 为键缓存结果。第一次遇到某 `ModKey` 才调用 `Build::new(...).run()`，第二次直接返回 `keys[key]`，因此 `foo u0` 与 `foo u1` 指向同一 `GraphId`。

```mermaid
flowchart LR
    Inst["模块实例 foo #(...)"] --> Defaults["读取默认值 defaults()"]
    Inst --> Overrides["计算 overrides = 覆盖项"]
    Defaults --> Retain["overrides.retain<br/>剔除等于默认值的项"]
    Overrides --> Key["生成 ModKey{module, env}"]
    Retain --> Key
    Key --> Keys["Shared.keys 查找缓存"]
    Keys -->|命中| ReturnSame["返回已有 GraphId"]
    Keys -->|未命中| Build["新建 CircuitGraph<br/>并写入 keys + graphs"]
    ReturnSame --> Done["Done"]
    Build --> Done
```

**图示来源**
- [elaborate.rs:1545-1560](file://verilite-frontend/src/elaborate.rs#L1545-L1560)
- [elaborate.rs:376-398](file://verilite-frontend/src/elaborate.rs#L376-L398)

### 环检测的必要性

Verilog 允许模块相互引用，但**不允许出现实例化环**（例如 A 实例化 B、B 又实例化 A，或更长的闭环）。若不在进入前检查，递归会无限深入导致栈溢出；即使有终止条件也会给出模糊错误。方案是 `Shared.stack: Vec<ModKey>`：

- `module_graph` 在取缓存之后、分配 ID 之前，检查 `self.stack.contains(&key)`；
- 若命中说明 `key` 当前正在构建的祖先链中，即存在实例化环；
- 错误信息取 `stack` 全部成员，拼成 `"A → B → C"` 形式的调用链，再补上本次冲突的模块名，形如 `"... → ..."` 链。

```mermaid
flowchart TD
    Enter(["module_graph(key)"]) --> Cache{"keys 命中？"}
    Cache -->|是| ReturnCached["返回已有 GraphId"]
    Cache -->|否| Lookup["ctx.modules[key.module]"]
    Lookup --> StackCheck{"stack.contains(key)？"}
    StackCheck -->|是| Report["报告环：<br/>A → B → ... → key"]
    StackCheck -->|否| Alloc["next_graph_id++<br/>记录 is_root"]
    Alloc --> Push["stack.push(key)"]
    Push --> Build["Build::new().run()"]
    Build --> Pop["stack.pop()"]
    Pop --> Store["graphs[id]=g<br/>keys[key]=id"]
    Store --> ReturnNew["返回新 GraphId"]
```

**图示来源**
- [elaborate.rs:363-398](file://verilite-frontend/src/elaborate.rs#L363-L398)

**本节来源**
- [elaborate.rs:317-398](file://verilite-frontend/src/elaborate.rs#L317-L398)
- [elaborate.rs:1560-1600](file://verilite-frontend/src/elaborate.rs#L1560-L1600)

## Env 构造顺序：头参数表先于体内 parameter

### 求值顺序约定

`eval_params` 依次遍历两项：

1. `m.params` —— ANSI 风格头参数表中的 `parameter`；
2. `m.items` 中全部 `Item::Param`（体内的 `parameter` 声明）。

这一顺序**严格保证**：先出现的参数/覆盖名能在后出现的表达式中被引用。覆盖发生在 `decl_param` 里：

```
fn decl_param(&mut self, p: &ParamDecl) -> Result<(), Diagnostic> {
    if self.env.contains_key(&p.name.text) {
        return Ok(());   // 已存在则短路跳过，即“覆盖优先”
    }
    let env = self.env.clone();
    let v = self.int(&p.value, &env)?;
    self.env.insert(p.name.text.clone(), v);
    Ok(())
}
```

由于 `contains_key` 先判，**后出现的同名项永远不覆盖先出现者**——这正是“覆盖优先”的实现方式：实例传入的值（通过 `overrides.insert(name, v)` 加入）最先写入 `env`，随后按声明顺序求值时遇到同名默认项直接跳过。

此外，`int(e, &env)` 每次使用 `self.env.clone()` 作为求值环境的快照，使**每个参数的求值都能访问到在它之前已确定的全部参数与覆盖值**，同时不会互相污染。

```mermaid
sequenceDiagram
    participant Caller as "调用方"
    participant Params as "eval_params"
    participant Decl as "decl_param"
    participant Eval as "int(expr, env)"
    participant Env as "Env"

    Caller->>Params: "开始展开模块参数"
    Params->>Decl: "遍历 m.params（头参数表）"
    Decl->>Env: "contains_key(名称)？"
    Env-->>Decl: "未存在"
    Decl->>Eval: "int(默认表达式, env.clone())"
    Eval-->>Decl: "i64 值"
    Decl->>Env: "insert(名称, 值)"
    Params->>Decl: "遍历 m.items 中 Item::Param"
    Decl->>Env: "contains_key(名称)？"
    Note over Decl,Env: "实例覆盖已插入的项命中，短路返回"
    Decl->>Env: "否则 insert 默认值"
    Params-->>Caller: "参数环境就绪"
```

**图示来源**
- [elaborate.rs:460-485](file://verilite-frontend/src/elaborate.rs#L460-L485)

**本节来源**
- [elaborate.rs:460-485](file://verilite-frontend/src/elaborate.rs#L460-L485)

## Ctx：模块查找、顶层挑选与诊断组装

`Ctx<'a>` 持有对源文件的引用与已解析模块表的只读视图：

| 字段 | 类型 | 职责 |
| --- | --- | --- |
| `source` | `&'a Source` | 定位源码位置、截取代码片段，用于诊断 |
| `modules` | `HashMap<String, &'a Module>` | 模块名到模块引用的查找表 |
| `order` | `Vec<&'a Module>` | 模块的声明顺序，用于拓扑判定顶层 |

### `pick_root`：唯一顶层 / 零顶层报环 / 多顶层报错

顶层被定义为“**从未被任何模块实例化过**”的模块。实现扫描全部 `items`，把所有 `Item::Instance` 中 `Callee::Module(id)` 的记录进 `referenced`，再从 `order` 过滤掉已被引用的模块：

- **恰好一个**：返回它；
- **零个**：说明每个模块都被别人实例化，属于**环的表征之一**，错误信息明确写出“模块实例化之间存在环”，并附带第一个模块的位置；
- **多个**：P0 不支持多顶层，列出所有候选模块名并用顿号分隔。

注意 `first` 取自 `order.first()`，用于在零顶层情况下至少提供一个 span 来源。

### `diag`：统一诊断组装模板

所有诊断都由 `diag(code, msg, span)` 构造：

1. 通过 `source.locate(span.start)` 得到 `Loc`（文件、行、列）；
2. 拼接消息主体与 `“（文件:行:列）”`;
3. 若 snippet 非空，追加 `：“…”` 展示源码片段；
4. 构造 `Diagnostic::error` 并把 `source` 与 `loc` 回写。

这种集中封装保证了所有报错格式一致，且不需要每个调用点重复写坐标拼接逻辑。

```mermaid
classDiagram
    class Ctx {
        -source : "&Source"
        -modules : "HashMap~String,&Module~"
        -order : "Vec~&Module~"
        +new(ast, source) Ctx
        +diag(code, msg, span) Diagnostic
        +run() Project
        +pick_root() Module
    }
    class Diagnostic {
        +code : DiagCode
        +message : String
        +source : Option<Loc>
    }
    Ctx --> Diagnostic : "创建并填充"
    Ctx --> Loc : "locate(span.start)"
```

**图示来源**
- [elaborate.rs:207-272](file://verilite-frontend/src/elaborate.rs#L207-L272)

**本节来源**
- [elaborate.rs:207-272](file://verilite-frontend/src/elaborate.rs#L207-L272)

## Shared：跨图的会话状态

`Shared` 是整次 elaboration 过程的唯一会话对象，贯穿 `Ctx.run()`、`module_graph` 递归以及 `root_stimulus`。

| 字段 | 类型 | 作用 |
| --- | --- | --- |
| `graphs` | `HashMap<GraphId, CircuitGraph>` | 所有已构建子图的存储 |
| `keys` | `HashMap<ModKey, GraphId>` | 图身份到图的映射，提供 O(1) 缓存与去重 |
| `stack` | `Vec<ModKey>` | 当前待构建的调用链，用于环检测 |
| `next_graph_id` | `GraphId` | 单调递增的新图标识计数器 |
| `root_key` | `Option<ModKey>` | root 的图身份，仅用于判断 `is_root` |
| `root_clocks/resets/enables` | `Vec<String>` | root 识别出的源节点端口名，按声明顺序 |

### `module_graph`：带缓存 + 环检的图构建调度器

这是 `Shared` 的核心方法，也是所有子图构建的统一入口：

1. **缓存命中**：直接返回 `keys[&key]`，无需重复建图；
2. **模块查找**：`ctx.modules[key.module]` 查不到则 panic（调用点在 `submodule` 中已做过未定义检查，此处是安全分支）；
3. **环检测**：`stack.contains(&key)` 时为真则构造带 `"A → B → ..."` 链的错误；
4. **分配 ID 并入栈**：记录 `next_graph_id` 后再 push，保证堆栈内容与正在构建的图对应；
5. **委派构建**：`Build::new(ctx, self, id, m, &key.env, is_root).run()`，传入的是 `key.env`（已剔除默认值的覆盖集），而非完整 `Env`；
6. **收尾**：`stack.pop()` → 把图写入 `graphs` → 写入 `keys` → 返回 ID。

因为 `is_root = self.root_key.as_ref() == Some(&key)`，只有根模块能走一次 true 分支，从而决定端口是源节点还是边界节点。

```mermaid
stateDiagram-v2
    [*] --> 空闲
    空闲 --> 查询缓存 : "收到 key"
    查询缓存 --> 空闲 : "命中，返回 GraphId"
    查询缓存 --> 检查环 : "未命中"
    检查环 --> 报告环错误 : "stack 中存在 key"
    检查环 --> 分配ID入栈 : "不存在"
    分配ID入栈 --> 构建图 : "Build.new().run()"
    构建图 --> 出栈注册 : "pop() + insert(graphs/keys)"
    出栈注册 --> 空闲 : "返回新 GraphId"
    报告环错误 --> [*]
```

**图示来源**
- [elaborate.rs:363-398](file://verilite-frontend/src/elaborate.rs#L363-L398)

### `root_stimulus`：从 root 源节点构造 `StimulusConfig`

`root_stimulus` 依据 `Shared` 中收集到的三个列表构造激励默认值（需求 §4.6.7 / §4.6.9）：

| 集合 | `ClockStimulus` | `ResetStimulus` | `EnableStimulus` |
| --- | --- | --- | --- |
| `period_cycles` | 固定 `1` | — | — |
| `primary` | 仅第 0 个为 `true` | — | — |
| `running` | 固定 `true` | — | — |
| `active_low` | — | 固定 `false` | — |
| `value` | — | 固定 `Zero` | 固定 `One` |

`root_clocks` 来自 `source` 方法中按 `NodeKind` 分发的 push；`root_resets`、`root_enables` 同理。键一律用 `InstancePath::root(name)`，即 `[name]`。

**本节来源**
- [elaborate.rs:317-398](file://verilite-frontend/src/elaborate.rs#L317-L398)
- [elaborate.rs:403-437](file://verilite-frontend/src/elaborate.rs#L403-L437)

## 执行总流程

完整链路可以概括为：

```
elaborate(ast, source)
  └→ Ctx::new(ast, source).run()
        ├─ 扫描 order 查重报“模块 X 重复定义”
        ├─ pick_root()
        │     ├─ 收集 referenced（扫描全部 Instance）
        │     ├─ 0 个 → “每个模块都被实例化，找不到顶层：模块实例化之间存在环”
        │     ├─ 1 个 → 返回该模块
        │     └─ >1 个 → “存在多个未被实例化的顶层模块（A、B…）；P0 只支持单顶层”
        └─ shared = Shared{ root_key, ..default() }
              └─ shared.module_graph(ctx, ModKey{module: root.name, env: {}})
                    ├─ cache / ring check
                    └─ Build::new(ctx, shared, id, root, &{}, is_root=true).run()
                          ├─ eval_params（头参数表 → 体内 parameter）
                          ├─ collect_ports / declare_nets
                          ├─ 端口：source() 或 boundary()
                          ├─ assign / instance / always 三遍扫描
                          ├─ connect_pending()
                          └─ infer_boundary_kinds()
```

`elaborate` 本身非常薄，只做两件事：构造 `Ctx`、调用 `run()`，并把失败的 `Diagnostic` 装箱成 `Vec<Diagnostic>`，与 `parse` 保持一致的失败口径。

`build_module` 在完成图构建后还会把 `root_stimulus(&shared)` 的结果写入 `Project.stimulus`，因此 `StimulusConfig` 最终来源于 `Shared` 里累积的三个端口名列表。

```mermaid
flowchart TD
    Entry["elaborate(ast, source)"] --> CtxNew["Ctx::new()"]
    CtxNew --> Run["Ctx::run()"]
    Run --> Dedup["扫描 order 查重模块"]
    Dedup --> Pick["pick_root()"]
    Pick --> RootKey["ModKey{root, {}}"]
    RootKey --> Share["Shared::default()<br/>+ root_key"]
    Share --> MG["shared.module_graph()"]
    MG --> BuildRun["Build::new().run()"]
    BuildRun --> Stimulus["root_stimulus(&shared)"]
    Stimulus --> Project["Project { graphs, root,<br/>next_graph_id, stimulus }"]
```

**图示来源**
- [elaborate.rs:39-42](file://verilite-frontend/src/elaborate.rs#L39-L42)
- [elaborate.rs:241-270](file://verilite-frontend/src/elaborate.rs#L241-L270)
- [elaborate.rs:363-398](file://verilite-frontend/src/elaborate.rs#L363-L398)

**本节来源**
- [elaborate.rs:39-42](file://verilite-frontend/src/elaborate.rs#L39-L42)
- [elaborate.rs:241-270](file://verilite-frontend/src/elaborate.rs#L241-L270)

## 依赖关系分析

`elaborate.rs` 对上依赖 `verilite-core` 提供的核心数据结构，对下依赖本 crate 内部的 `ast`、`lex`、`span`：

- **向上依赖**：`CircuitGraph`、`GraphId`、`Node`、`Port`、`SubmoduleRef`、`StimulusConfig`、`DiagCode`、`Diagnostic`、`Logic4`、`LogicVec`、`ResizeMode`、`ClockStimulus`、`ResetStimulus`、`EnableStimulus` 等；
- **向下依赖**：`Ast`、`Module`、`Instance`、`ParamDecl`、`PortDecl`、`Expr`、`Conn` 等 AST 节点，以及 `Span`、`Source`、`Base`、`Num`；
- **交叉依赖**：`mod.rs`/`lib.rs` 只导出 `import` 与 `LoadedProject`，其余均为内部符号。

```mermaid
graph TB
    subgraph "verilite-frontend"
        EL["elaborate.rs"]
        LIB["lib.rs"]
        AST["ast.rs"]
        LEX["lex.rs"]
        SPAN["span.rs"]
        TESTS["elaborate_tests.rs"]
    end
    subgraph "verilite-core"
        CORE_GRAPH["graph.rs"]
        CORE_DIAG["diag.rs"]
        CORE_STIM["stimulus.rs"]
        CORE_NET["netlist.rs"]
    end
    LIB --> EL
    EL --> AST
    EL --> LEX
    EL --> SPAN
    EL --> CORE_GRAPH
    EL --> CORE_DIAG
    EL --> CORE_STIM
    TESTS --> EL
```

**图示来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [elaborate.rs:1-35](file://verilite-frontend/src/elaborate.rs#L1-L35)

**本节来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [elaborate.rs:1-35](file://verilite-frontend/src/elaborate.rs#L1-L35)

## 性能与复杂度

| 操作 | 数据结构 | 时间复杂度 | 说明 |
| --- | --- | --- | --- |
| 模块查找 | `HashMap<String, &Module>` | O(1) | `submodule`、`module_graph` |
| 实例化去重 | `HashMap<ModKey, GraphId>` | O(1) 平均 | `keys` 缓存 |
| 环检测 | `Vec<ModKey>` | O(n) | `stack.contains(&key)`，n 为调用深度 |
| 根扫描 | 两次线性扫描 `order` × `items` | O(M·I) | M 为模块数，I 为每个模块的平均语句数 |
| 参数默认值比较 | `retain` + `defaults` | O(P²) | P 为参数个数，`retain` 逐个 `defaults.get` |
| 端口去重 | `HashSet<String>` | O(1) 平均 | `collect_ports` |

其中 `stack` 的长度通常很小（典型设计不超过几十层），O(n) 的环检测开销可以忽略；真正的大开销在于图构建阶段的线网驱动登记与端口的延迟连接。值得指出的是，`Net.drive` 采用“每 bit 一组源”的设计，位宽越大登记成本越高，但它使后续的多驱动检测与 Resize 推导简化为一维索引运算，整体仍是线性代价。

**本节来源**
- [elaborate.rs:485-560](file://verilite-frontend/src/elaborate.rs#L485-L560)
- [elaborate.rs:363-398](file://verilite-frontend/src/elaborate.rs#L363-L398)

## 故障排查

| 现象 | 可能原因 | 相关诊断与位置 |
| --- | --- | --- |
| “模块 `X` 重复定义” | `order` 中出现同名模块 | `Ctx::run` 开头查重循环 |
| “每个模块都被实例化，找不到顶层：模块实例化之间存在环” | 所有模块都被其他模块 `Instance` 引用 | `pick_root` 的 `tops.len() == 0` 分支 |
| “存在多个未被实例化的顶层模块（A、B）；P0 只支持单顶层” | 多于一个候选顶层 | `pick_root` 的 `_` 分支 |
| “模块实例化出现环：A → B → ...” | `Stack` 中再次遇到正在构建的 `ModKey` | `Shared::module_graph` 的 `stack.contains` 分支 |
| “`X` 的端口位宽 Y 与 Z 声明位宽 W 不一致” | 端口声明与体内 `wire`/`reg` 位宽冲突 | `declare_nets` |
| “`X` 重复声明且位宽不一致” | 同一信号被声明两次且位宽不同 | `declare_nets` |
| “根端口 `X` 按 FR-VF-11 识别为 Clock 源，但声明为 N 位；源节点恒 1 位” | 保留名输入不是 1 位 | `source` |
| “实例化了未定义的模块 `X`” | `ctx.modules` 无该键 | `submodule` 首行 `get_or_err` |
| “子模块 `X` 没有端口 `Y`” | 位置式/命名式连接目标不匹配 | `submodule` 连接阶段 |

### “... → ...” 环链的构成

错误链由两部分组成：

1. **`chain`**：`self.stack.iter().map(|k| k.module.as_str()).collect()` 把当前调用栈中每个层的 `module` 字段取出，用 `→ ` 连接，得到类似 `A → B → C` 的序列；
2. **末项**：本次触发的 `key.module`，即尝试重新进入的模块名。

因此最终形如 `A → B → C → C` 或 `A → B → A`，既展示了完整的回溯路径，也标明了回边在哪。

```mermaid
flowchart LR
    S["stack = [A, B, C]"] --> Map["取每个 k.module"]
    Map --> Join["用 ' → ' 连接"]
    Join --> Chain["A → B → C"]
    Key["本次 key.module = A"] --> End["末尾补上 A"]
    Chain --> Msg["报告：A → B → C → A"]
    End --> Msg
```

**图示来源**
- [elaborate.rs:376-390](file://verilite-frontend/src/elaborate.rs#L376-L390)

**本节来源**
- [elaborate.rs:241-272](file://verilite-frontend/src/elaborate.rs#L241-L272)
- [elaborate.rs:376-390](file://verilite-frontend/src/elaborate.rs#L376-L390)

## 小结

`ModKey / Env / Ctx / Shared` 四者共同构成了 `elaborate.rs` 的环境与会话基础设施：

- `ModKey { module, env }` 只存**与默认值不同的参数**，所以默认实例化的图名就是模块名，同环境实例自动共用一张子图；
- `Env = BTreeMap<String, i64>` 按**头参数表 → 体内 `parameter`** 的顺序构造，`decl_param` 对已存在 key 短路，天然实现覆盖优先；
- `Ctx` 提供模块查找、`pick_root` 的唯一顶层决策，以及统一的 `diag` 诊断装配模板；
- `Shared` 以 `graphs`、`keys`、`stack`、`next_graph_id`、`root_key`、`root_clocks/resets/enables` 维护跨图会话，`module_graph` 同时承担缓存、环检与构建调度职责；
- 执行总流程 `elaborate → Ctx::run → pick_root → Shared::module_graph → Build::new().run() → root_stimulus` 把参数、结构、激励三者串成一份 `Project`。

这套设计的核心价值在于：用极小的额外结构（一个 `Vec<ModKey>` 和一个 `HashMap<ModKey, GraphId>`）同时解决了**参数特化图复用**与**实例化环检测**两个独立问题，并且让 root 的时钟/复位/使能语义在数据流之外单独收敛到 `StimulusConfig` 中。

[No sources needed since this section summarizes without analyzing specific files]