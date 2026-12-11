# 驱动建模与线网表（Src / SrcRef / Net / Pending / PortInfo / BoundaryRef）

<cite>
**本文档引用的文件**
- [elaborate.rs](file://verilite-frontend/src/elaborate.rs)
- [lib.rs](file://verilite-frontend/src/lib.rs)
- [graph.rs](file://verilite-core/src/graph.rs)
- [logic.rs](file://verilite-core/src/logic.rs)
- [validate.rs](file://verilite-core/src/validate.rs)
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

## 简介

`verilite-frontend` 的 `elaborate.rs` 承担「Verilog → Project」的展开任务：把 AST 中的模块、端口、参数、语句转换成带节点、端口、连线与边界的电路描述。本章节聚焦其中负责**驱动建模与线网表**的数据结构及两遍建图时序，解释以下设计要点：

- 为何必须两遍：`assign`、`instance`、`always` 只记录每 bit 的驱动源，不立刻建边；第二遍统一解析别名并把待连端口的位视图转成连线。这允许源码中 `assign` 出现在目标 net 声明之前。
- 每 bit 驱动的表示：`Net::drive[bit]` 用 `Vec<Src>` 保存多个来源，暂不仲裁多驱动，交给后验阶段输出 `MultiDriver` Warning。
- 视图语义：`Val { src, lsb, width }` 表达一段连续位，`bits()` / `at(i)` 将其展开为每 bit 的 `Src`。
- 边界推断证据：`PortInfo` 回传端口信息，`BoundaryRef` 保存推断期的节点与方向，用法映射以**端口名**为键，避免受 `fresh` 改名影响。
- 关键辅助：`touch`、`drive`、`push_pending` 分别处理隐式 wire、越界检查、位宽校验。

## 项目结构

该功能位于前端 crate 内。入口 `import` 调用 `parse` → `elaborate`，而 `elaborate` 又由 crate 公开 API 暴露给上层工具链。构建出的 `Project` 包含若干 `CircuitGraph`，每个图由节点、端口和连线组成。

```mermaid
flowchart TD
    A["导入流程 lib.rs<br/>import"] --> B["解析 elaborate.rs<br/>elaborate()"]
    B --> C["上下文运行 Build::run()"]
    C --> D["收集端口 collect_ports"]
    C --> E["声明网表 declare_nets"]
    C --> F["遍历 items<br/>assign / instance / always"]
    C --> G["连接待连项 connect_pending"]
    C --> H["推断边界方向 infer_boundary_kinds"]
    G --> I["wire_runs 生成 Wire"]
    H --> J["写入 Boundary 参数与 Port.kind"]
    B --> K["返回 Project"]
    I --> K
    J --> K
```

**图表来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [elaborate.rs:50-53](file://verilite-frontend/src/elaborate.rs#L50-L53)
- [elaborate.rs:540-567](file://verilite-frontend/src/elaborate.rs#L540-L567)

**章节来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)

## 核心组件

本节集中说明驱动建模所需的核心数据结构。它们全部定义在 `elaborate.rs` 的模块级作用域中，并由 `Build` 构造持有。

| 名称 | 类型 | 职责 | 关键成员 |
|---|---:|---|---|
| `Src` | 结构体 | 单 bit 驱动源 | `src: SrcRef`、`bit: u32` |
| `SrcRef` | 枚举 | 源的两种指向 | `Ep((NodeId, PortId))`、`Net(String)` |
| `Val` | 结构体 | 一段位视图 | `src: SrcRef`、`lsb: u32`、`width: u32` |
| `Net` | 结构体 | 线网：位宽 + 每 bit 驱动源 + 初值 | `width`、`drive`、`init` |
| `Pending` | 结构体 | 待连接的输入端口段 | `bits`、`dst: Ep`、`span` |
| `PortInfo` | 结构体 | 端口声明信息 | `name`、`dir`、`width`、`init`、`span` |
| `KindUse` | 结构体 | 一条 PortKind 用法证据 | `kind`、`why`、`span` |
| `BoundaryRef` | 结构体 | 推断期边界引用 | `name`、`node`、`dir`、`span` |

这些结构的语义约定如下：

1. `Src` 中 `bit` 是驱动目标信号内的位偏移，不是全局编号。
2. `SrcRef::Ep` 指向某节点某一端口的具体 bit，是最真实的“最终源”形式。
3. `SrcRef::Net` 来自体内信号名或 buf 直连留下的别名。它只在第一遍保留，直到 `connect_pending` 再被展开。
4. `Val` 不真正读取硬件状态，仅携带求值结果到指定位置；`bits()` 按 LSB→MSB 展开，`at(i)` 取第 i 个位。
5. `Net::drive[bit]` 是 `Vec<Src>`，即使只有一个来源也用向量表示，因此多驱动无需改结构即可插入。
6. `Net::init` 由端口初始化和体内 `reg` 初始化合并而成，供 `Dff` 使用。
7. `Pending::bits` 按 LSB→MSB 排列，便于后续逐 bit 拼接成 `Concat` 或切片。

**章节来源**
- [elaborate.rs:122-204](file://verilite-frontend/src/elaborate.rs#L122-L204)
- [elaborate.rs:164-183](file://verilite-frontend/src/elaborate.rs#L164-L183)
- [logic.rs:67-91](file://verilite-core/src/logic.rs#L67-L91)

### 数据模型关系

```mermaid
classDiagram
    class Src {
        +SrcRef src
        +u32 bit
    }

    class SrcRef {
        <<enumeration>>
        Ep
        Net
    }

    class Val {
        +SrcRef src
        +u32 lsb
        +u32 width
        +bits() Vec~Src~
        +at(i) Src
    }

    class Net {
        +u32 width
        +Vec~Vec~Src~~ drive
        +Option~LogicVec~ init
    }

    class Pending {
        +Vec~Src~ bits
        +Ep dst
        +Span span
    }

    class PortInfo {
        +String name
        +Dir dir
        +u32 width
        +Option~LogicVec~ init
        +Span span
    }

    class BoundaryRef {
        +String name
        +NodeId node
        +Dir dir
        +Span span
    }

    Val *-- SrcRef : "使用"
    Src *-- SrcRef : "使用"
    Net o-- Src : "每 bit 多个"
    Pending o-- Src : "LSB→MSB"
    Build o-- Net : "nets 表"
    Build o-- Pending : "pending 栈"
    Build o-- PortInfo : "collect_ports 回传"
    Build o-- BoundaryRef : "boundaries"
```

**图表来源**
- [elaborate.rs:122-204](file://verilite-frontend/src/elaborate.rs#L122-L204)

## 架构总览

双遍建图的整体时序由 `Build::run` 组织。第一遍只做「记驱动」，第二遍做「建边 + 定稿边界」。

```mermaid
sequenceDiagram
    participant Runner as "Build::run"
    participant Ports as "collect_ports"
    participant Nets as "declare_nets"
    participant Items as "遍历 items"
    participant Conn as "connect_pending"
    participant Kind as "infer_boundary_kinds"

    Runner->>Ports: 收集所有 PortInfo
    Ports-->>Runner: 端口列表
    Runner->>Nets: 根据端口建立 nets 表
    Nets-->>Runner: net.width / init 就绪
    loop assign / instance / always
        Runner->>Items: 逐个处理语句
        Items->>Items: 只调 touch / drive / push_pending
        Items->>Items: 不调 build_wire
    end
    Runner->>Conn: 统一解析并建边
    Conn->>Conn: drivers_of + resolve
    Conn->>Conn: per_bit 多驱动展开 layers
    Conn->>Conn: wire_runs 归并同连续段
    Conn-->>Runner: CircuitGraph.wires 填满
    Runner->>Kind: 按 uses 推断子图边界 PortKind
    Kind-->>Runner: 改写 Boundary 参数与 Port.kind
```

**图表来源**
- [elaborate.rs:540-567](file://verilite-frontend/src/elaborate.rs#L540-L567)
- [elaborate.rs:1707-1761](file://verilite-frontend/src/elaborate.rs#L1707-L1761)
- [elaborate.rs:745-812](file://verilite-frontend/src/elaborate.rs#L745-L812)

### 为何必须两遍

一无法直接建边有三个原因：

1. **赋值可能前向引用**：源码顺序允许先写 `assign a = b;`，后写 `wire [7:0] b;`。若一遍建边，则必须强制拓扑序，这会降低语言可用性与用户体验。
2. **别名需要在两端确定后再展开**：buf 直连产生的 `Net` 别名要等到 `connect_pending` 时经 `resolve` 才能走通 `drivers_of`。
3. **边界方向需要先收集全部用法**：`PortKind` 必须在读完整张图后才可唯一推断，且父图必须在子图定稿后才能读到真实 kind。

因此，第一遍把驱动事实放进 `nets` 和 `pending`；第二遍把所有待连段解析成 `Wire`，最后才修改 `Boundary` 参数。

**章节来源**
- [elaborate.rs:1-25](file://verilite-frontend/src/elaborate.rs#L1-L25)
- [elaborate.rs:540-567](file://verilite-frontend/src/elaborate.rs#L540-L567)

## 详细组件分析

### 双遍时序与关键辅助

#### 第一遍：收集 → 声明 → 逐语句写驱动

`Build::run` 的固定序列是：

1. `eval_params` 求参数环境。
2. `collect_ports` 回传 `PortInfo`，不允许重复端口名。
3. `declare_nets` 建立 `nets` 表，合并端口与体内 net 声明的位宽与初值。
4. 对每个端口创建边界节点：Input 预填 `Ep` 驱动，Output 留空槽，并在 `nets` 里同时放一份 `init` 合并结果。
5. 遍历 `items`，只处理 `Assign`、`Instance`、`Always`，忽略 `Port`、`Net`、`Param`。
6. 第二次循环结束后调用 `connect_pending`。
7. 接着调用 `infer_boundary_kinds`，最后重建节点名字索引。

#### `collect_ports`

该方法读取 ANSI 或非 ANSI 端口声明，计算每位范围宽度，并把可选字面量初值转换成 `LogicVec`。非 ANSI 模式下会从模块体内的 `port` 声明补齐方向，找不到即报错。同一端口名重复声明会立即返回错误。

#### `declare_nets`

它从 `ports` 表拿到端口位宽，再扫描体内 `net` 声明。当同名端口再次声明 wire 或 reg 时，只允许相同位宽；若位宽不同则报 `WidthMismatch`。初值方面，后者可以覆盖前者；端口上的 `init` 与体内 `reg` 的 `init` 通过 `or_else` 形成并集效果——两者都有时优先采用端口初值。

#### `touch`

`touch(name)` 是缺省补 wire 的核心辅助：

- 已存在网表条目时直接返回其宽度。
- 不存在时插入 `width = 1`、`drive = vec![Vec::new()]`、`init = None`。

这使任意引用未声明信号名的场景仍能继续推导，但会在连线阶段因 `d.is_empty()` 检测为无驱动，从而给出更准确诊断。

#### `drive`

`drive(name, bit, src, span)` 完成两件事：

1. 通过 `touch` 保证 net 存在。
2. 判断 `bit >= width`，越界时返回 `ParamInvalid`，提示「位选越界」。
3. 把 `src` 追加到 `drive[bit]`，不做去重、不排序，也不仲裁。

因此多驱动会原样进入 `Net::drive`，由 `validate` 判定为 `MultiDriver`。

#### `push_pending`

`push_pending(v, dst, span)` 用于「表达式 → 某个输入端口段」的待连声明：

- 先用 `port_width(dst)` 查目标位宽。
- `v.width != want` 时报 `WidthMismatch`。
- 成功后把 `v.bits()` 展开为 LSB→MSB 的 `Vec<Src>`，包装成 `Pending` 压入 `pending` 栈。

注意它不会立刻建边，而是等统一第二阶段解析。

#### `connect_pending` 与 `resolve`

第二阶段先把整个 `pending` 移出，再逐条处理：

- 每条的 `bits.len()` 与目标端口位宽再次校验。
- 对每个 `Src` 调用 `drivers_of`：`Ep` 不变；`Net` 必须找到网表条目、对应 bit 驱动不能为空，否则报“无驱动却被读取”。
- 对每一 bit 的所有驱动调用 `resolve`：把 `Net` 别名沿 `drive[first]` 追到底，遇到环报告“直连别名成环”。
- 若一个 bit 有多个源，会按 `layers` 次数多次 `wire_runs`；多条连线会被 `check_wire` 汇总为 `MultiDriver`。
- `wire_runs` 把同源且位号连续的区域归并为一段，必要时插 `Slice`，再用 `Concat` 拼回 `dst`。

#### `infer_boundary_kinds`

该方法只在非 root 图上运行：

- 对所有 Input 边界，汇总 `uses` 里的证据，去掉重复 `PortKind`。
- 证据为空时为 `Data`；单一证据为该 kind；多种证据返回 `ambiguous` 诊断。
- Output 边界通过 `passthrough_kind` 检查是否纯直通：每 bit 仅一个驱动、都解析为同一 `NodeKind::Input`、位号逐位对齐。满足时才继承输入 kind。
- 最终写入 `PrimitiveParams::Boundary::port_kind` 以及端口 `kind`，不再改动。

**章节来源**
- [elaborate.rs:540-567](file://verilite-frontend/src/elaborate.rs#L540-L567)
- [elaborate.rs:417-502](file://verilite-frontend/src/elaborate.rs#L417-L502)
- [elaborate.rs:664-743](file://verilite-frontend/src/elaborate.rs#L664-L743)
- [elaborate.rs:745-812](file://verilite-frontend/src/elaborate.rs#L745-L812)
- [elaborate.rs:959-1001](file://verilite-frontend/src/elaborate.rs#L959-L1001)
- [elaborate.rs:1707-1861](file://verilite-frontend/src/elaborate.rs#L1707-L1861)

### 两级子模块经两遍处理后的 nets 与 pending 示意

考虑下图所示两个模块的组合关系：顶层 `top` 实例化 `sub`，`top.a` 经组合逻辑驱动 `sub.inp`，`sub.outc` 再回到 `top.q`。

```mermaid
graph TB
    TopA["top.a"] --> Xor["Xor"]
    TopQ["top.q"] --> Xor
    Xor --> SubInp["sub.inp"]
    SubOutc["sub.outc"] --> TopQ
```

#### top 的第一遍结果

| net | width | drive | init |
|---|---|---|---|
| a | 1 | `[ [ Ep(top_a_out,0) ] ]` | 端口声明提供 |
| q | 1 | `[ [ Ep(xor_q,0) ] ]` | 无 |
| sub_inp_view | 1 | `[ [ SrcRef::Net("sub_inp_view"), bit=0 ] ]` | 无 |

`q` 上出现驱动，是因为二级子模块输出被接到 `top.q`，`submodule` 的输出侧分支会对每个目标 bit 调用 `drive`。

#### top 的第二遍结果

第二遍会把 `sub_inp_view` 中的 `SrcRef::Net` 解析为实际端口，并最终形成一条从 `xor` 输出到 `top.q` 的连线。此时 `q` 的第一个 bit 仍有单个 `Src`，不会产生 `MultiDriver`。

#### sub 的第一遍结果

| net | width | drive | init |
|---|---|---|---|
| inp | 1 | `[ [] ]` | 无 |
| outc | 1 | `[ [ Ep(sub_outc_out,0) ] ]` | 无 |

`inp` 处于空驱动状态，因为真正的来源来自父图第二遍建边时的外部连接；`outc` 作为内部驱动已经登记。

#### sub 的第二遍结果

`connect_pending` 在本图内只会解析自身的待连端点和体内信号别名。`sub.inp` 的实际驱动由顶层 `Submodule` 连接阶段提供的 `drive(...)` 完成，而不是通过 `sub` 自身 `pending` 构造。

#### pending 栈

```mermaid
flowchart LR
    PStart["pending 栈顶"] --> PPending1["Expr 结果 → 门输入"]
    PEnding1["Expr 结果 → 门输入"] --> PPending2["Always 的 d 端口"]
    PEnding2["Always 的 d 端口"] --> PPending3["clock 位"]
    PEnding3["clock 位"] --> PPending4["reset 位"]
    PPending4 --> PBottom["待连最底部"]

    subgraph "connect_pending 消费顺序"
        PBottom
        PPending4
        PPending3
        PPending2
        PPending1
    end
```

`push_pending` 始终入栈，`connect_pending` 通过 `std::mem::take(&mut self.pending)` 一次性取出整个向量，再逆序消费。

**章节来源**
- [elaborate.rs:664-743](file://verilite-frontend/src/elaborate.rs#L664-L743)
- [elaborate.rs:1707-1761](file://verilite-frontend/src/elaborate.rs#L1707-L1761)
- [elaborate.rs:1567-1657](file://verilite-frontend/src/elaborate.rs#L1567-L1657)

### 三驱动竞态下的 drive 结构样例

假设某 8 位信号 `w` 的三个 bit 分别被不同表达式驱动：

- bit 0 由 `a ^ b`
- bit 1 由 `a & b`
- bit 2 由 `a | b`

那么 `Net { width: 8, drive, init }` 中相关部分大致等价于：

| index | `drive[index]` 的内容 | 含义 |
|---|---|---|
| 0 | `[ Src { src: SrcRef::Ep(AndOrXor_0, 0), bit: 0 }, Src { src: SrcRef::Ep(CmpNode_1, 1), bit: 1 }, Src { src: SrcRef::Ep(MuxRes_2, 2), bit: 2 } ]` | 三者都被保留 |
| 1 | 类似上述三个 `Src` | 未消解前先记源 |
| 2 | 类似上述三个 `Src` | — |
| 其他 | 相应各有一个 `Src` | — |

在 `connect_pending` 中，每个 bit 的 `drivers_of` 返回最多三条驱动，`layers` 最大值为 3，于是 `wire_runs` 对 `k = 0..3` 各自调用一次。最终 `CircuitGraph.wires` 会出现三条共享同一 `(from, to)` 的 `Wire`，由 `validate` 按同一端口上的连线数量输出 `MultiDriver` Warning。

```mermaid
flowchart TD
    Start(["connect_pending 开始"]) --> Read["读取 Pending.bits"]
    Read --> ForBit{"按 bit 循环"}
    ForBit --> Drivers["drivers_of(s, span)"]
    Drivers --> Resolve["对每个驱动调用 resolve"]
    Resolve --> Layers["统计最大驱动数"]
    Layers --> LoopK["k 从 0 到 layers - 1"]
    LoopK --> WireRun["wire_runs(seq[k], dst)"]
    WireRun --> MoreBit{"还有 bit?"}
    MoreBit -->|是| ForBit
    MoreBit -->|否| End(["本条 Pending 结束"])
```

**图表来源**
- [elaborate.rs:1707-1761](file://verilite-frontend/src/elaborate.rs#L1707-L1761)

### 边界信息与用途证据

#### `PortInfo`

`PortInfo` 由 `collect_ports` 产生并回传给 `Build`。它记录：

- `name`：端口声明名。
- `dir`：输入或输出。
- `width`：范围位宽。
- `init`：端口声明提供的数字字面量。
- `span`：源位置，用于诊断定位。

它在 `declare_nets`、`boundary`、根源识别等环节被多次读取。

#### `BoundaryRef`

`BoundaryRef` 在 `boundary` 中注册，记录：

- `name`：端口名。
- `node`：边界节点 ID。
- `dir`：原声明方向。
- `span`：端口声明源码位置。

`uses` 键同样是**端口名**，而不是 `Node.name`。原因是 `make` 会通过 `fresh` 给节点生成新名字，例如 `n_0`；而 `assign`、`buf` 别名、`always` 敏感列表中使用的是 Verilog 原文的端口名。因此按端口名汇总证据后再经 `boundary_uses` 把别名解析回原始边界节点。

#### 直通推断约束

`passthrough_kind` 要求：

- 每 bit 恰一个驱动。
- 驱动经 `resolve` 后是 `Ep`，且节点方向为 `Input`。
- 位号与数组下标严格一致。
- 全部位指向同一个 `NodeId`。

只要任一项失败，输出边界就退化为 `PortKind::Data`。这也解释了为什么多驱动与位序重排会排除直通推断。

**章节来源**
- [elaborate.rs:184-203](file://verilite-frontend/src/elaborate.rs#L184-L203)
- [elaborate.rs:664-743](file://verilite-frontend/src/elaborate.rs#L664-L743)
- [elaborate.rs:783-812](file://verilite-frontend/src/elaborate.rs#L783-L812)

## 依赖分析

`elaborate.rs` 对外部 crate 的主要依赖集中在三种能力：

1. 图数据结构：`CircuitGraph`、`Node`、`Port`、`Wire`、`GraphId`、`NodeId`、`PortId`。
2. 常量与向量：`Logic4`、`LogicVec`、`SmallVec`。
3. 导出配置与诊断：`Diagnostic`、`DiagCode`、`Direction`、`PortKind`、`ResizeMode`、`StimulusConfig` 等。

```mermaid
graph TB
    Elab["elaborate.rs"] --> CoreGraph["core/graph.rs"]
    Elab --> CoreLogic["core/logic.rs"]
    Elab --> CoreDiag["core/diag.rs"]
    Elab --> ImportLayer["frontend import / parse"]
    Elab --> Validate["core/validate.rs<br/>间接消费 MultiDriver"]
    CoreGraph --> CoreLogic
```

**图表来源**
- [elaborate.rs:35-47](file://verilite-frontend/src/elaborate.rs#L35-L47)
- [graph.rs:1-130](file://verilite-core/src/graph.rs#L1-L130)
- [logic.rs:1-91](file://verilite-core/src/logic.rs#L1-L91)

### 组件耦合点

| 依赖方向 | 耦合方式 | 风险 |
|---|---|---|
| `elaborate` → `graph` | 直接读写 `nodes`、`ports`、`wires`、`next_*_id` | 接口变更后需同步 `specs`、`make`、`pin`、`wire_runs` |
| `elaborate` → `logic` | `LogicVec` 位序约定必须为 `bits[0] = LSB` | 位序错配会导致仿真初值错位 |
| `elaborate` → `validate` | 通过 `MultiDriver` 诊断间接联动 | 当前 `elaborate` 不得静默删除多驱动 |
| `elaborate` → `ast` | 通过 `Item`、`Lhs`、`Expr`、`Connect` 等 | AST 重构会影响 `lower`、`assign`、`instance`、`always` |

**章节来源**
- [graph.rs:1-200](file://verilite-core/src/graph.rs#L1-L200)
- [logic.rs:1-120](file://verilite-core/src/logic.rs#L1-L120)
- [validate.rs:1-50](file://verilite-core/src/validate.rs#L1-L50)

## 性能考量

这段代码在时间复杂度上呈现以下特征：

| 操作 | 复杂度特征 | 说明 |
|---|---:|---|
| `touch(name)` | O(1) 平均 | HashMap 查询 + 一次默认插入 |
| `drive(name, bit, src)` | O(1) | 查网表 + 尾插 |
| `drivers_of(s, span)` | O(1) | 单次网络查找，别名已在 `resolve` 外展平 |
| `resolve(s, span)` | O(L) | L 为别名链长，额外使用 HashSet 防环 |
| `connect_pending` | O(P × B × D × R) | P 为 Pending 条数，B 为位数，D 为每个 bit 的最大驱动数，R 为别名解析代价 |
| `wire_runs` | O(S) | S 为源段数，归并后通常很小 |
| `infer_boundary_kinds` | O(N + U) | N 为边界数，U 为累计用法条数 |

优化建议：

1. 别名链应尽量短，`resolve` 已有环检测，应警惕复杂 buf 直连。
2. `push_pending` 的 `v.bits()` 会分配 `Vec<Src>`，对超宽总线应确保业务层确实需要逐 bit 语义。
3. `per_bit` 的 `layers` 循环在多驱动场景下可能成倍增加连线数量；这是有意保留的竞争信息，而非实现缺陷。
4. `infer_boundary_kinds` 目前按端口名线性扫描 `uses`；边界数量通常远小于全网表规模，因而开销较小。

## 故障排查指南

| 症状 | 常见原因 | 定位路径 |
|---|---|---|
| “位选 `x[i]` 越界” | `drive` 传入的位号大于 `touch` 得到的宽度 | `drive(name, bit, src, span)` |
| “`x[i]` 只有 n 位” | 目标位选落在隐式 1 位 wire 之外 | `width_of` → `touch` 默认宽度为 1 |
| “无驱动却被读取” | 引用了尚未被 `assign`/`instance`/`always` 写过的 net | `drivers_of(s, span)` |
| “未知信号 `x`” | `Net` 别名未在任何处登记 | `drivers_of` 中 `nets.get(n)` |
| “信号 `x` 的直连别名成环” | buf 直连或信号自环 | `resolve(s, span)` 中的 `resolving` 集合 |
| “位宽不一致：源 n 位、目标 m 位” | `push_pending` 中 `v.width != port_width(dst)` | `push_pending(v, dst, span)` |
| “子图 `s` 的边界端口 `p` 无法唯一推断 PortKind” | `always` 与条件复位混用 | `infer_boundary_kinds` → `ambiguous` |
| “root 边界 `x` must be Data” | 子图边界方向被推断为 Clock/Reset/Enable | `validate::check_root_boundary` |
| “root 端口 `x` … 声明为 n 位；源节点恒 1 位” | root 保留名输入必须 1 位 | `source(p, kind)` |

**章节来源**
- [elaborate.rs:959-1001](file://verilite-frontend/src/elaborate.rs#L959-L1001)
- [elaborate.rs:1770-1850](file://verilite-frontend/src/elaborate.rs#L1770-L1850)
- [elaborate.rs:783-812](file://verilite-frontend/src/elaborate.rs#L783-L812)
- [validate.rs:205-270](file://verilite-core/src/validate.rs#L205-L270)

## 结论

`elaborate.rs` 中驱动建模的关键在于**把“谁是驱动”与“如何连线”分阶段处理**。`Net::drive[bit]` 用多源向量保留竞争，`SrcRef::Ep` / `SrcRef::Net` 让真实输出与临时别名保持同样抽象，`Val` 则以轻量结构承载位视图，避免过早展开。`Pending` 把“某表达式段 → 某输入端口”这一跨时刻依赖推迟到 `connect_pending`，再由 `resolve` 展开别名、`wire_runs` 归并连续段。

边界推断进一步体现了两遍思想的延伸：`PortInfo` 负责收集声明期信息，`BoundaryRef` 与 `uses` 负责收集运行期证据，两者都在第二遍结束后一次性定稿。这种分层使 `assign` 能够打乱拓扑序，同时仍能在验证阶段准确输出 `MultiDriver`、未驱动、位宽不匹配等诊断，而不提前破坏硬件语义。