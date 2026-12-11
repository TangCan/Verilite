# 降级与命名：lower / naming

<cite>
**本文档引用的文件**   
- [lib.rs](file://verilite-core/src/lib.rs)
- [lower.rs](file://verilite-core/src/lower.rs)
- [naming.rs](file://verilite-core/src/naming.rs)
- [netlist.rs](file://verilite-core/src/netlist.rs)
- [project.rs](file://verilite-core/src/project.rs)
- [error.rs](file://verilite-core/src/error.rs)
- [graph.rs](file://verilite-core/src/graph.rs)
- [emit_naming.rs](file://verilite-emit/src/naming.rs)
</cite>

## 目录
1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖分析](#依赖分析)
7. [性能考虑](#性能考虑)
8. [故障诊断](#故障诊断)
9. [结论](#结论)

## 简介
`verilite-core` 中的降级模块负责把编辑器层的图模型转换成仿真内核可以直接消费的扁平网表。这一转换由 `lower_to_flat` 完成，而端口和信号命名规则集中在 `naming.rs` 中。两者共同决定最终输出给仿真内核或 Verilog 发射器的结构是否可理解、可运行且名称唯一。

编辑层图不是仿真内核的直接输入：它包含实例引用、子图边界、布局等用于交互式编辑的抽象；仿真内核只认识节点、端口、信号、驱动关系和激励。因此降级是不可跳过的强制步骤。

## 项目结构
本节描述与降级和命名相关的关键源文件及其职责：

- `lower.rs`：定义 `FlatNetlist` 生成流程、时钟边界检测以及去重逻辑。
- `naming.rs`：定义节点端口命名、根源端口命名、边界端口命名、导出顺序、保留名检查和标识符合法性检查。
- `netlist.rs`：定义降级产物数据结构。
- `project.rs`：提供图容器与路径解析能力，供降级回填激励使用。
- `graph.rs`：提供图、节点、端口、连线及节点类型的底层数据结构。
- `error.rs`：提供降级失败时返回的错误类型 `LowerError`。
- `lib.rs`：导出降级与命名公共入口。
- `emit_naming.rs`：验证导出阶段的命名约束，并与降级命名保持一致性要求。

```mermaid
graph TB
    Project["Project<br/>图容器与激励配置"]
    Lower["lower.rs<br/>lower_to_flat"]
    Naming["naming.rs<br/>命名规则"]
    Netlist["netlist.rs<br/>FlatNetlist 等"]
    Graph["graph.rs<br/>Node / Port / Wire / NodeKind"]
    Error["error.rs<br/>LowerError"]
    EmitNaming["emit_naming.rs<br/>导出命名校验"]

    Project --> Lower
    Graph --> Lower
    Netlist --> Lower
    Error --> Lower
    Naming --> Lower
    Naming --> EmitNaming
    Lower --> Netlist
    Lower --> Project
```

**图示来源** 
- [lower.rs:1-100](file://verilite-core/src/lower.rs#L1-L100)
- [naming.rs:1-40](file://verilite-core/src/naming.rs#L1-L40)
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)
- [graph.rs:1-350](file://verilite-core/src/graph.rs#L1-L350)
- [error.rs:1-40](file://verilite-core/src/error.rs#L1-L40)
- [emit_naming.rs:1-60](file://verilite-emit/src/naming.rs#L1-L60)

**章节来源**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)

## 核心组件

### `lower_to_flat`：从 `Project` 得到 `FlatNetlist` 的统一入口
`lower_to_flat` 接受一个已加载的 `Project` 和一个根图的 `GraphId`，输出 `FlatNetlist`；失败时返回 `LowerError`。其内部处理阶段如下：

1. **构建降阶上下文**：创建一个 `Lowering` 对象，它维护节点映射、实例路径映射、并查集父子指针、下一个空闲节点编号以及展开栈。
2. **深度优先展开**：调用 `expand` 递归遍历所有子图，避免同一图在一条路径上重复出现；遇到重复说明层次成环。
3. **节点扁平化与实例路径记录**：对非子图的节点创建 `FlatNode`，为每个节点分配唯一的 `FlatNodeId`，并把 `InstancePath` 登记到 `instance_paths`。
4. **端口映射与子图实例展开**：对 `Submodule` 引用，递归展开目标图，并用子图边界的端点替换父图中的子图端口端点，使父子连线的电气连接落在同一个 net 上。
5. **连线归一**：用并查集把所有属于同一段电连接的端点合并；大根固定为类内最小端点，保证 net 归属与连线顺序无关。
6. **收口为信号索引**：将并查集收口为 `SignalId`，建立 `ends`、`drivers`、`loads` 三个关键索引，并累积信号位宽。
7. **激励回填**：根据 `Project.stimulus` 中的 `Clock`、`Reset`、`Enable`、`Input` 配置，按实例路径写入 `FlatNetlist.stimulus`；未匹配或类型不符的路径被忽略。
8. **去掉未受激励的纯边界驱动**：把“来自父图、用户未给出激励”的 Input 边界从其 net 驱动列表中移除，防止每条连线都被误判为多驱动冲突。

| 阶段 | 输入 | 主要输出 | 失败原因 |
|---|---|---|---|
| 展开前检查 | `Project`、根图 | — | `UnknownGraph` |
| 深度优先展开 | `GraphId`、当前 `InstancePath` | 子图边界端点列表 | `CycleDetected` |
| 连线并查集合并 | `Wire`、子图端口映射 | 无副作用合并 | `InvalidGraph` |
| 收口生成网表 | 扁平节点、端口、并查集 | `FlatNetlist` | — |
| 激励回填 | `StimulusConfig`、节点类型映射 | `FlatNetlist.stimulus` | — |
| 边界去驱 | 输入边界、激励标记 | 修改后的 `drivers` | — |

**章节来源**
- [lower.rs:1-100](file://verilite-core/src/lower.rs#L1-L100)
- [lower.rs:201-400](file://verilite-core/src/lower.rs#L201-L400)
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)
- [error.rs:1-40](file://verilite-core/src/error.rs#L1-L40)

### `clock_boundary_warnings`：时钟边界违规检查与警告格式
`clock_boundary_warnings` 不改变网表，只做诊断查询，并在以下情况下产出警告：

- 节点是 `Input`；
- 该输入的 `PrimitiveParams` 是 `Boundary { port_kind: Clock }`；
- 通过该节点的向外端口，可以查找到对应的 net；
- 该 net 上没有任何其他驱动源，也就是说该时钟始终没有有效沿。

警告消息会同时带上实例路径，从而能明确指出是哪个实例的时钟没有被连接。由于时序逻辑只有在时钟产生有效沿时才推进，未连接的时钟会导致对应实例的状态机保持静止，这是调试中最容易出现的“设计编译成功但行为不跑”的问题之一。

| 条件 | 是否警告 | 典型含义 |
|---|---:|---|
| 时钟边界有其它驱动 | 否 | 该实例的时序逻辑可以推进 |
| 时钟边界没有任何其它驱动 | 是 | 该实例的时序逻辑不会推进 |
| 普通 Data 输入 | 否 | 不属于时钟边界检查范围 |
| Output 节点 | 否 | Output 不作为时钟边界检查源 |

**章节来源**
- [lower.rs:1-100](file://verilite-core/src/lower.rs#L1-L100)

### 命名规则：`signal_name`、`node_name` 与 emit 端一致性
`naming.rs` 把三类命名问题统一收敛到可测试、可复现的规则函数中：

#### 节点端口命名
`node_port_name` 按节点类型和端口方向、槽位生成可读端口名。它满足“可读性与唯一性”的双重需求：

- `Dff` 的 `d`、`clk`、`rst`、`en` 使用固定槽位语义，关闭的选项不改变槽位编号；
- `Mux.sel`、`Bram` 的地址和数据字段也有显式角色名；
- 通用逻辑节点按 `in0`、`in1` 等序号填充；
- 输出统一以 `out` 为首输出槽。

生成的完整名字格式为 `{节点类型}.<角色}`。这样既能区分不同节点的端口，又能体现端口在节点语义中的角色。

#### 根图资源端口命名
`root_source_port_name` 用于根图中 `Clock`、`Reset`、`Enable` 这类资源节点的外部导出名：

- 第 0 个使用基名 `clk`、`rst`、`en`；
- 之后使用 `基名_<序号>`；
- 非这三种节点类型则回退到节点原始名称。

#### 边界模块端口命名
`boundary_port_name` 规定边界端口的显示名直接来自 `Node.name`。这要求编辑层中的 `name` 本身已经是人类可读、符合导出规则的标识符。

#### 导出顺序
`emission_order` 决定端口声明顺序：

1. 若图为根图，先放主时钟；
2. 再放其余时钟；
3. 然后依次放 Reset、Enable；
4. 最后放数据类型的边界端口。

这个顺序既便于 Verilog 发射器生成稳定结果，也便于读者对照阅读顶层接口。

#### 保留名与标识符合法性
- `is_reserved` 检查保留名集合，包括常见别名、带数字后缀的控制信号名；
- `is_legal_identifier` 按 `A-Za-z_` 开头、后续允许字母数字下划线 `$` 的规则判断是否为合法 Verilog 标识符。

#### 与 emit 端一致性的强制要求
导出模块端口时发现以下情况会被拒绝：

- 非根图中存在 Clock/Reset/Enable 源节点；
- 边界参数必须是 `Boundary { port_kind }`；
- 根图的数据边界必须为 `Data` 且名称不能是保留名；
- 边界名称必须符合 Verilog 标识符语法；
- 模块端口名称必须唯一；
- 边界节点必须恰好拥有一个端口；
- 端口方向、种类和宽度必须与边界约定匹配。

这些校验把 `naming.rs` 中定义的规则变成可执行契约，使“降级命名”与“导出命名”保持统一。

**章节来源**
- [naming.rs:1-40](file://verilite-core/src/naming.rs#L1-L40)
- [naming.rs:40-120](file://verilite-core/src/naming.rs#L40-L120)
- [naming.rs:120-200](file://verilite-core/src/naming.rs#L120-L200)
- [naming.rs:201-352](file://verilite-core/src/naming.rs#L201-L352)
- [emit_naming.rs:1-151](file://verilite-emit/src/naming.rs#L1-L151)

## 架构总览
从 `Project` 到 `FlatNetlist` 的流程可以分成“降阶”“索引收口”“激励回填”“未激励边界清理”“时钟边界诊断”五段。

```mermaid
flowchart TD
    Start["开始：Project + root GraphId"]
    BuildContext["构建 Lowering 上下文"]
    Expand["深度优先 expand<br/>递归展开 Submodule"]
    CheckCycle{"是否发现循环?"}
    CycleError["返回 CycleDetected"]
    FlatNode["创建 FlatNode<br/>分配 FlatNodeId"]
    RecordPath["记录 instance_paths"]
    MapPort["用子图边界端点替换 Submodule 端口"]
    UnionWire["用并查集合并网表连线"]
    FinishIndex["收口：SignalId、ends、drivers、loads"]
    FillStimulus["按 InstancePath 回填激励"]
    DropPureBoundary["删除未受激励的纯输入边界驱动"]
    Warning["执行 clock_boundary_warnings"]
    End["得到 FlatNetlist"]

    Start --> BuildContext
    BuildContext --> Expand
    Expand --> CheckCycle
    CheckCycle -->|"是"| CycleError
    CheckCycle -->|"否"| FlatNode
    FlatNode --> RecordPath
    RecordPath --> MapPort
    MapPort --> UnionWire
    UnionWire --> FinishIndex
    FinishIndex --> FillStimulus
    FillStimulus --> DropPureBoundary
    DropPureBoundary --> Warning
    Warning --> End
```

**图示来源** 
- [lower.rs:1-100](file://verilite-core/src/lower.rs#L1-L100)
- [lower.rs:201-400](file://verilite-core/src/lower.rs#L201-L400)
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)

## 详细组件分析

### `lower.rs`：降级的核心状态机
`lower_to_flat` 暴露的是最外层 API，而真正的工作分布在 `Lowering`、`flat_node`、`fill_stimulus`、`endpoint` 等辅助函数中。

#### `Lowering` 的主要字段
| 字段 | 作用 |
|---|---|
| `nodes` | `FlatNodeId` → `FlatNode` |
| `instance_paths` | `FlatNodeId` → `InstancePath` |
| `parent` | 端点并查集，根恒为类内最小端点 |
| `next_node` | 单调递增的扁平节点编号 |
| `stack` | 防止同一图在同一路径上重复进入导致的层次环 |

#### `expand` 的关键流程
- 若当前图已在展开栈中，构造环路径并返回 `CycleDetected`。
- 读取源图，压栈后先处理所有节点；`Submodule` 分支递归展开目标图。
- 为非子图节点生成 `FlatNode` 和扁平节点 ID。
- 对每个端口生成 `(node, port)` 到 `FlatEndpoint` 的映射；输出/输入端对外暴露的外端口加入边界集合。
- 遍历所有 `Wire`，查找两端对应的 `FlatEndpoint` 并合并；找不到端口时返回 `InvalidGraph`。
- 弹出栈后返回边界端点列表。

```mermaid
classDiagram
    class Lowering {
        -nodes HashMap~FlatNodeId, FlatNode~
        -instance_paths HashMap~FlatNodeId, InstancePath~
        -parent HashMap~FlatEndpoint, FlatEndpoint~
        -next_node FlatNodeId
        -stack Vec~GraphId~
        +expand(project, graph, path) Result
        +allocate(flat, path) FlatNodeId
        +union(a, b) void
        +finish() FlatNetlist
    }

    class FlatNetlist {
        +nodes HashMap~FlatNodeId, FlatNode~
        +signals HashMap~SignalId, Signal~
        +drivers HashMap~SignalId, Vec~FlatNodeId~~
        +loads HashMap~SignalId, Vec~FlatEndpoint~~
        +ends HashMap~FlatEndpoint, SignalId~
        +instance_paths HashMap~FlatNodeId, InstancePath~
        +stimulus HashMap~InstancePath, NodeStimulus~
    }

    class FlatNode {
        +kind NodeKind
        +params PrimitiveParams
        +ports Vec~FlatPort~
    }

    class FlatEndpoint {
        +node FlatNodeId
        +port u8
    }

    Lowering --> FlatNetlist : "创建"
    Lowering --> FlatNode : "写入 nodes"
    Lowering --> FlatEndpoint : "操作连接"
```

**图示来源** 
- [lower.rs:100-200](file://verilite-core/src/lower.rs#L100-L200)
- [lower.rs:201-400](file://verilite-core/src/lower.rs#L201-L400)
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)

#### 为什么必须发生降级
编辑期图具有三层抽象：

1. 图级容器与布局；
2. 节点、端口、连线；
3. 子图、子模块引用、实例路径。

仿真内核需要的是：

1. 扁平节点列表；
2. 端口名、方向、位宽和端口种类；
3. 信号 id、驱动集、负载集合；
4. 按实例路径生效的激励。

如果不进行降级，编辑器中的 `GraphId`、`NodeId`、`Wire` 拓扑无法直接交给仿真内核计算；子模块引用也无法解释为真实硬件连接。此外，`Signal` 在 `netlist.rs` 中明确不保存驱动信息，驱动关系全部放在 `drivers`、`loads`、`ends` 三个索引中，这也决定了降级过程必须在 `lower.rs` 中完成。

**章节来源**
- [lower.rs:1-200](file://verilite-core/src/lower.rs#L1-L200)
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)

#### 降级失败的诊断
`LowerError` 只有三种情形：

| 错误变体 | 含义 | 常见触发点 |
|---|---|---|
| `UnknownGraph` | 传入的图不存在 | `lower_to_flat` 的第一个子图查询 |
| `CycleDetected` | 子图层次出现环路 | `expand` 中发现同一图在同一路径重复出现 |
| `InvalidGraph` | 某条连线指向节点不拥有的端口 | `wire` 端点查找失败 |

`LowerError` 通过 `thiserror` 自动生成错误消息。对于 `CycleDetected`，错误消息会把路径上的图 Id 按访问顺序打印出来，这是排查“模块互相嵌套却形成环路”的最直接线索。

**章节来源**
- [error.rs:1-40](file://verilite-core/src/error.rs#L1-L40)
- [lower.rs:300-400](file://verilite-core/src/lower.rs#L300-L400)

### 新增节点类型时必须在 `lower_to_flat` 补齐的分支
当给 `NodeKind` 增加新节点类型时，不应只在显示层或导出层增加分支。只要新节点参与图、端口或连线，就应在降级流程中确认以下位置仍然正确：

1. **`expand` 的节点分类**：若新节点是子模块之外的普通节点，必须能被识别为非 `Submodule`，进入 `FlatNode` 创建与 `allocate` 分支。
2. **边界识别**：若新节点代表新的边界端口类别，则需同步更新 `is_clock_boundary` 或相应端口判断；否则可能漏掉 `clock_boundary_warnings` 检查。
3. **外端口选择**：若新节点有输入/输出方向的端口，`outer_port` 和边界端点推断应保持正确的方向映射。
4. **端口遍历**：`finish` 中端口遍历使用索引而非枚举，因此只要端口顺序与新类型一致，一般不需要额外改；但若新类型改变了端口语义，应检查 `Direction::Out`/`In` 是否仍分别进入 `drivers` 与 `loads`。
5. **激励回填**：如果新节点要支持激励，必须扩展 `fill_stimulus` 的分类逻辑与 `kinds` 映射。
6. **命名规则**：如果新节点有端口，应在 `node_port_name` 中增加端口槽名；如果它是控制信号源，还应考虑 `root_source_port_name` 或保留名规则。
7. **导出校验**：若新节点可能出现在导出的模块边界或根源端口处，需要在 `emit_naming.rs` 的判定中加入兼容逻辑。
8. **行为语义**：如果新节点涉及时钟边沿、复位、使能、常量值、算术或 LUT 行为，还应确保 `simulator`、`prim`、`validate` 和测试用例与其语义对齐。

| 变更点 | 若不补齐的风险 |
|---|---|
| 节点分类缺失 | 节点不进入网表，仿真静默缺少逻辑 |
| 边界判断缺失 | 时钟边界未检查，运行时表现为“逻辑不推进” |
| 驱动/负载方向缺失 | 信号既不被驱动也不被加载，传播路径断裂 |
| 激励缺失 | 输入或控制信号永远无激励，输出全零或不更新 |
| 命名缺失 | 导出失败或波形变量名难以定位 |
| 导出校验缺失 | 用户设计看似合法，但在导出或运行时失败 |

**章节来源**
- [lower.rs:100-400](file://verilite-core/src/lower.rs#L100-L400)
- [naming.rs:1-120](file://verilite-core/src/naming.rs#L1-L120)
- [emit_naming.rs:1-151](file://verilite-emit/src/naming.rs#L1-L151)
- [graph.rs:1-350](file://verilite-core/src/graph.rs#L1-L350)

### 最小示例：从 `Project` 得到 `FlatNetlist`
从调用方视角，最小示例只需要四个要素：

1. 构造一个 `Project`，包含至少一个图；
2. 为该图准备必要的节点、端口、连线；
3. 可选地注册激励，尤其是对时钟、复位和控制输入；
4. 调用 `lower_to_flat`，传入根图 `GraphId`；
5. 如要做诊断，再调用 `clock_boundary_warnings`。

需要注意：

- 子图必须先用 `SubmoduleRef.graph` 指向已有图；
- `Submodule` 的端口顺序应与子图边界节点端口顺序对应；
- 激励的 `InstancePath` 要能够落到某个实际节点上；
- 未落盘的激励路径会被 `fill` 静默跳过，不会报错，因此应以日志和测试覆盖确认；
- 如果希望观察时钟边界问题，应先产生 `FlatNetlist`，再查询 `clock_boundary_warnings`。

```mermaid
sequenceDiagram
    participant Caller as "调用方"
    participant Core as "lower.rs"
    participant Project as "project.rs"
    participant Netlist as "netlist.rs"

    Caller->>Core: "lower_to_flat(project, root)"
    Core->>Core: "构建 Lowering"
    Core->>Project: "读取 graphs 与 stimulus"
    Core->>Core: "expand 递归展开"
    Core->>Netlist: "收口生成 FlatNetlist"
    Core-->>Caller: "Result<FlatNetlist, LowerError>"
    Caller->>Core: "clock_boundary_warnings(netlist)"
    Core-->>Caller: "Vec<Diagnostic>"
```

**图示来源** 
- [lower.rs:1-100](file://verilite-core/src/lower.rs#L1-L100)
- [project.rs:1-200](file://verilite-core/src/project.rs#L1-L200)
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)

**章节来源**
- [lib.rs:1-44](file://verilite-core/src/lib.rs#L1-L44)

### 降级失败的诊断输出样例
下面给出几种典型失败场景的诊断形态，注意它们都来自 `LowerError` 的 `Debug`/错误展示逻辑：

1. **未知图**  
   `unknown graph <GraphId>`  
   通常是因为传入了尚未创建或已被删除的 `GraphId`。

2. **循环**  
   `subgraph hierarchy cycle: [图Id序列]`  
   提示了导致环路的图访问序列。修复目标是打破 A→B→A 的引用链。

3. **无效图**  
   错误消息内容为具体错误诊断的 `message` 字段。`lower.rs` 中这条路径由“连线使用了节点不拥有的端口”触发，消息会指出是哪条 `Wire` 引用了哪个节点的哪个端口。

这些错误都是硬性失败，会产生 `Err(LowerError::...)`，而不是告警。只有时钟边界这种“设计仍可能运行，但时序行为可能不符合预期”的情况才以 `Diagnostic.warning` 形式返回。

**章节来源**
- [error.rs:1-40](file://verilite-core/src/error.rs#L1-L40)
- [lower.rs:1-100](file://verilite-core/src/lower.rs#L1-L100)
- [lower.rs:300-400](file://verilite-core/src/lower.rs#L300-L400)

## 依赖分析
`lower.rs` 直接依赖的核心类型和外部协作点是：

```mermaid
graph LR
    Lower["lower.rs"]
    Diag["diag::DiagCode / Diagnostic"]
    Err["error::LowerError"]
    Graph["graph::*"]
    Net["netlist::*"]
    Proj["project::Project"]
    Stim["stimulus::InstancePath"]

    Lower --> Diag
    Lower --> Err
    Lower --> Graph
    Lower --> Net
    Lower --> Proj
    Lower --> Stim
```

**图示来源** 
- [lower.rs:1-30](file://verilite-core/src/lower.rs#L1-L30)

依赖关系的关键特征：

- 降级是单向依赖；`lower.rs` 不反向依赖导出层。
- 命名规则虽然不直接进入网表索引，但它通过 `Project` 和 `Node` 间接影响降级的边界端口名与导出顺序。
- `FlatNetlist` 是降级与仿真层之间的稳定契约，因此其字段含义比 `Project` 更刚性。

**章节来源**
- [lower.rs:1-30](file://verilite-core/src/lower.rs#L1-L30)
- [netlist.rs:1-84](file://verilite-core/src/netlist.rs#L1-L84)
- [graph.rs:1-350](file://verilite-core/src/graph.rs#L1-L350)

## 性能考虑
降级过程中的时间复杂度主要来自几次排序和哈希映射操作：

| 操作 | 复杂度来源 | 说明 |
|---|---|---|
| 节点编号排序 | O(n log n) | 每次展开前对图内节点进行稳定排序，目的是结果不受哈希迭代顺序影响 |
| 网线合并 | O(m α(k)) | 并查集接近常数时间的均摊复杂度，m 为连线数 |
| 端口端点排序 | O(p log p) | 端口按端点升序遍历，确保 net 分配稳定 |
| 激励回填 | O(c log c) | 键按字符串排序后线性扫描 |
| 时钟边界检测 | O(f) | f 为扁平节点数，含常量时间净驱动检查 |

建议关注以下优化点：

- 不要在 `expand` 中间引入不确定顺序的数据结构；
- 不要用网络遍历来寻找驱动，而应使用 `drivers` 与 `ends`；
- 若图规模很大，应尽量复用已有的节点列表与端口列表，避免多次重新分配；
- 激励回填时应依赖已经生成的 `kinds` 映射，而不是再次遍历整个 `Project.stimulus`；
- 如果未来出现高频反复降级，应考虑缓存 `FlatNetlist`，前提是 `Project` 与 `StimulusConfig` 的版本号没有变化。

[本节为通用性能建议，不直接分析特定源码实现]

## 故障诊断
下表汇总常见问题、定位方式和修复方式：

| 症状 | 可能原因 | 定位手段 | 修复建议 |
|---|---|---|---|
| 降级报 `CycleDetected` | 子图引用形成环 | 查看错误消息中的图 Id 列表 | 打破 A 引用 B、B 又引用 A 的关系 |
| 降级报 `UnknownGraph` | 传入图不存在 | 检查调用者传递的 `GraphId` | 先创建并登记子图后再展开 |
| 波形中没有某个子模块的输出 | 连线端口映射失效 | 检查 `endpoint_of` 是否能解析对应端口 | 保证 Submodule 端口顺序与边界一致 |
| 某个输入输出总是 Z | net 上没有驱动 | 查看 `drivers` 是否包含该 net | 检查父图连线是否正确，或补充激励 |
| 时序逻辑不推进 | 时钟边界未连接 | 调用 `clock_boundary_warnings` | 连接顶层时钟或确认这是有意设计 |
| 名称重复导致导出失败 | 同一模块中端口名相同 | 查看 `duplicate module port name` | 修改 `Node.name` 使其唯一 |
| 导出报非法标识符 | `Node.name` 不符合语法 | 查看 `invalid Verilog identifier` | 使用字母、数字、下划线和 `$` |
| 新节点行为不变 | 新节点未进入降级流程 | 检查 `expand`、`flat_node`、`finish` | 补齐新节点处理分支 |

**章节来源**
- [error.rs:1-40](file://verilite-core/src/error.rs#L1-L40)
- [lower.rs:1-400](file://verilite-core/src/lower.rs#L1-L400)
- [naming.rs:120-200](file://verilite-core/src/naming.rs#L120-L200)
- [emit_naming.rs:1-151](file://verilite-emit/src/naming.rs#L1-L151)

## 结论
`lower_to_flat` 是把“可编辑的设计图”翻译成“可执行仿真网表”的关键桥梁。它的职责不仅是生成节点，还包括建立稳定且与连线顺序无关的 net 索引、回填激励、剔除纯输入边界驱动，以及暴露时钟边界告警。`naming.rs` 则把这些行为暴露在人类可读的命名契约上，并通过导出层的显式校验保证一致性。

在实际开发中，最重要的经验是：**不要只改一处**。新增节点类型时，除了解释其行为，还必须在降级、命名、激励回填、导出校验和测试五个方面同步补齐。只要任一部分遗漏，问题往往会出现在运行时——例如时序逻辑不推进、驱动数量不正确，或者端口名重复导致导出失败。把这些规则写成明确的断言和文档，可以显著减少调试成本。