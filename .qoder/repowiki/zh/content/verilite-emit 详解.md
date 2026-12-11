# verilite-emit 详解

<cite>
**本文档引用的文件**
- [verilite-emit/Cargo.toml](file://verilite-emit/Cargo.toml)
- [verilite-emit/src/lib.rs](file://verilite-emit/src/lib.rs)
- [verilite-emit/src/emit.rs](file://verilite-emit/src/emit.rs)
- [verilite-emit/src/naming.rs](file://verilite-emit/src/naming.rs)
- [verilite-tests/tests/t3_01_emit.rs](file://verilite-tests/tests/t3_01_emit.rs)
- [verilite-tests/tests/t3_16_submodule.rs](file://verilite-tests/tests/t3_16_submodule.rs)
- [verilite-tests/tests/t3_17_roundtrip.rs](file://verilite-tests/tests/t3_17_roundtrip.rs)
- [verilite-tests/tests/t3_19_lut.rs](file://verilite-tests/tests/t3_19_lut.rs)
- [verilite-tests/tests/t3_20_roundtrip_suite.rs](file://verilite-tests/tests/t3_20_roundtrip_suite.rs)
- [verilite-tests/src/roundtrip.rs](file://verilite-tests/src/roundtrip.rs)
- [verilite-tests/fixtures/export_roundtrip/Dff/dff_posedge_sync.json](file://verilite-tests/fixtures/export_roundtrip/Dff/dff_posedge_sync.json)
</cite>

## 目录

1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖分析](#依赖分析)
7. [性能考虑](#性能考虑)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)
10. [附录：公共 API 使用示例与调用路径](#附录公共-api-使用示例与调用路径)

## 简介

`verilite-emit` 是 Verilite 工具链中的纯逻辑导出 crate。它把内存中的 `CircuitGraph` 结构转换为可直接被外部 Verilog 前端读取的结构化 Verilog 文本，并在整个过程中保持名称、端口方向、位宽、子模块引用和原始节点形态的稳定。

该 crate 的核心目标不是渲染用户界面：它不依赖 GUI、窗口系统或前端服务，因此可以被外部程序单独复用。只要提供一个有效的 `Project` 和需要导出的图编号，就可以获得确定性、可回读的 Verilog 源码。

主要职责包括：

- 收集从顶部图可达的所有子图。
- 将输入输出边界、时钟、复位、使能信号规范化为模块端口。
- 将算符、门级原语、常量、切片、拼接、重定位等表达式映射为 `assign` 语句。
- 将 DFF 映射为 `always` 时序块、DFF 初始值与非全 `x` 时写入初始值。
- 将 LUT 真值表展开为最小项与 `or` 表达式。
- 将子模块实例映射为命名端口连接。
- 生成 BRAM 与 DSP 桩模块。
- 通过命名规则和严格校验保证导出结果可被 `verilite-frontend` 重新导入，形成互逆回归闭环。

```mermaid
flowchart TD
    StartNode["Project + GraphId"] --> CollectNode["收集可达子图"]
    CollectNode --> ValidateKindNode["校验边界端口类型推断"]
    ValidateKindNode --> BuildModulesNode["逐图构建模块声明"]
    BuildModulesNode --> MapNodesNode["遍历节点生成 assign 与时序语句"]
    MapNodesNode --> MapSubmodulesNode["生成子模块实例"]
    MapSubmodulesNode --> StubStubNode["追加 BRAM / DSP 桩模块"]
    StubStubNode --> JoinTextNode["拼接全部文本"]
    JoinTextNode --> EndNode["返回稳定字符串"]
```

[本图为概念流程，不对应具体代码行]

## 项目结构

`verilite-emit` 的包体积很小，但职责边界清晰：

| 文件 | 作用 |
|---|---|
| [verilite-emit/Cargo.toml](file://verilite-emit/Cargo.toml) | 声明 crate 名称、描述与运行时依赖。 |
| [verilite-emit/src/lib.rs](file://verilite-emit/src/lib.rs) | 暴露 `emit`、`EmitError`、`emit` 模块与 `naming` 模块。 |
| [verilite-emit/src/emit.rs](file://verilite-emit/src/emit.rs) | 导出主流程、节点映射、DFF、LUT、子模块、BRAM/DSP 桩及完整单元测试。 |
| [verilite-emit/src/naming.rs](file://verilite-emit/src/naming.rs) | 构造模块端口集合，并检查根图控制信号位置、保留名冲突、端口形状一致性。 |

`Cargo.toml` 中的依赖只有两个：

- `verilite-core`：提供 `Project`、`CircuitGraph`、节点、端口、图关系、端口规格与控制模型。
- `thiserror`：为 `EmitError` 提供错误枚举展示能力。

crate 没有引入任何 UI、网络、文件系统或仿真依赖。真正的磁盘读写只发生在 `verilite-tests` 测试层；`emit` 本身仅做内存结构到字符串的转换。

**本节来源**
- [verilite-emit/Cargo.toml:1-10](file://verilite-emit/Cargo.toml#L1-L10)
- [verilite-emit/src/lib.rs:1-6](file://verilite-emit/src/lib.rs#L1-L6)

## 核心组件

### 公共入口 `emit`

`emit` 是 crate 对外公开的唯一函数，其签名为：

```rust
pub fn emit(project: &Project, graph: GraphId) -> Result<String, EmitError>
```

它的执行步骤如下：

1. 使用 `collect_graphs` 递归收集从指定 `graph` 可达的全部图。
2. 使用 `reject_enable_boundaries` 检查可达图中是否存在“启用边界的 enable 端口”。
3. 使用 `validate_boundary_kinds` 校验非根图中的 `Clock`、`Reset`、`Data` 边界是否可通过数据源唯一推断。
4. 为每个图构造 `Emitter` 并渲染出独立模块文本。
5. 根据图中使用的 `Bram`、`Dsp` 节点插入对应的桩模块。
6. 按顺序拼接模块并返回单个字符串。

如果传入的 `graph` 不在 `project.graphs` 中，会立即返回 `EmitError::UnknownGraph`。

```mermaid
sequenceDiagram
    participant Caller as "调用方"
    participant Emit as "emit"
    participant Collect as "collect_graphs"
    participant Check as "validate_boundary_kinds"
    participant Emitter as "Emitter::render"
    participant Stub as "stub_module"
    participant Return as "返回值"

    Caller->>Emit: 提交 project 和 graph
    Emit->>Collect: 递归收集可达图
    Collect-->>Emit: 返回去重后的图序列
    Emit->>Check: 校验控制类边界推断
    Check-->>Emit: 成功或 ParamInvalid
    loop 每个图
        Emit->>Emitter: new 并 render
        Emitter-->>Emit: 模块字符串
    end
    Emit->>Stub: 生成未传递的原语桩
    Stub-->>Emit: 桩模块文本
    Emit-->>Caller: 全部模块拼接结果
```

**图表来源**
- [verilite-emit/src/emit.rs:20-43](file://verilite-emit/src/emit.rs#L20-L43)
- [verilite-emit/src/emit.rs:269-307](file://verilite-emit/src/emit.rs#L269-L307)
- [verilite-emit/src/emit.rs:358-384](file://verilite-emit/src/emit.rs#L358-L384)

**本节来源**
- [verilite-emit/src/emit.rs:20-43](file://verilite-emit/src/emit.rs#L20-L43)

### 错误类型 `EmitError`

`EmitError` 是导出阶段对外暴露的错误边界。它由 `thiserror` 自动实现 `Display`，便于日志与测试断言。

| 变体 | 触发场景 | 典型修复建议 |
|---|---|---|
| `UnknownGraph` | 请求导出不在项目中的图编号。 | 使用项目有效根图或显式存在的子图编号。 |
| `ParamInvalid` | 节点参数非法、边界端口缺失、端口形状不一致、标识符不合法、切片范围错误、DFF 参数矛盾、Resize 模式不受支持等。 | 先检查 `PrimitiveParams`，再检查端口宽度和方向，最后检查图形结构是否满足预期。 |
| `EnableBoundaryUnsupported` | 当前实例路径下的某个边界使用了 `PortKind::Enable`，而该路径在顶层不可安全导出。 | 避免在不应作为顶层的边界上暴露 enable 端口，或将该分支标记为不可导出。 |
| `LutXTableUnsupported` | LUT 真值表中包含 `Logic4::X`。 | 改为确定性的 0 或 1。 |

**本节来源**
- [verilite-emit/src/emit.rs:10-18](file://verilite-emit/src/emit.rs#L10-L18)

### 模块端口生成 `module_ports`

`module_ports` 负责把图节点转换为 `ModulePort` 列表，它是名称稳定性的关键入口。

它对每类控制输入的处理规则如下：

- 只在根图中允许存在 `Clock`、`Reset`、`Enable` 源节点。
- 控制端口的内部名字来自 `root_source_port_name`，并按出现次数递增。
- 边界节点必须携带 `PrimitiveParams::Boundary { port_kind }`。
- 根图的边界必须是 `Data`，且不能是保留关键字。
- 非根图边界端口名称需是合法的 Verilog 标识符。
- 同一模块内端口名不允许重复。
- 边界节点必须只有一个端口。
- 端口方向必须与节点类型一致。
- 宽度约束要求 `width == 1` 或者该节点属于边界。
- `ModulePort.direction` 会把输入节点映射为模块的 `In`，把输出节点映射为模块的 `Out`。

`ModulePort` 同时保存节点 ID、端口 ID、名称、方向、位宽和端口种类，供后续渲染与等价性比较使用。

```mermaid
flowchart TD
    StartNode["传入 Project 与 GraphId"] --> GetGraphNode["取得 CircuitGraph"]
    GetGraphNode --> ControlCheckNode{"是否根图"}
    ControlCheckNode -->|否| ScanControlNode["扫描 Clock / Reset / Enable"]
    ScanControlNode --> HasControl{"发现源节点"}
    HasControl -->|是| FailControlNode["返回 ParamInvalid"]
    HasControl -->|否| IteratePortsNode["按 emission_order 遍历"]
    ControlCheckNode -->|是| IteratePortsNode
    IteratePortsNode --> MatchKindNode{"判断节点类型"}
    MatchKindNode -->|Clock / Reset / Enable| GenerateRootNameNode["生成 root 源端口名"]
    MatchKindNode -->|Input / Output| ValidateBoundaryNode["验证 Boundary 参数和名称"]
    ValidateBoundaryNode --> DuplicateCheckNode{"端口名重复"}
    DuplicateCheckNode -->|是| FailDuplicateNode["返回 ParamInvalid"]
    DuplicateCheckNode -->|否| PortShapeNode["校验端口唯一性和形状"]
    GenerateRootNameNode --> PortShapeNode
    PortShapeNode --> PushPortNode["推入 ModulePort"]
    PushPortNode --> EndNode["返回端口集合"]
```

**图表来源**
- [verilite-emit/src/naming.rs:21-126](file://verilite-emit/src/naming.rs#L21-L126)

**本节来源**
- [verilite-emit/src/naming.rs:1-151](file://verilite-emit/src/naming.rs#L1-L151)

## 架构总览

下图展示了 `verilite-emit` 与其直接上下游的关系。上层是 `verilite-core`，下层是 `verilite-frontend`；中间层仅承担结构化导出任务。

```mermaid
graph TB
    subgraph "上游数据结构"
        CoreProject["Project 与 CircuitGraph"]
    end

    subgraph "verilite-emit"
        PublicApi["public emit"]
        Naming["naming::module_ports"]
        EmitterStruct["Emitter 节点映射"]
        ErrorType["EmitError"]
    end

    subgraph "下游工具"
        FrontendImport["verilite-frontend import"]
        TestSuite["roundtrip 测试套件"]
    end

    CoreProject --> PublicApi
    PublicApi --> Naming
    PublicApi --> EmitterStruct
    PublicApi --> ErrorType
    PublicApi --> FrontendImport
    PublicApi --> TestSuite
```

**图表来源**
- [verilite-emit/Cargo.toml:1-10](file://verilite-emit/Cargo.toml#L1-L10)
- [verilite-emit/src/emit.rs:20-43](file://verilite-emit/src/emit.rs#L20-L43)
- [verilite-emit/src/naming.rs:21-126](file://verilite-emit/src/naming.rs#L21-L126)

## 详细组件分析

### 入口与错误分支

`emit` 的执行路径非常线性，但错误点分散在各处。

```mermaid
flowchart TD
    StartNode["emit(project, graph)"] --> GetGraphNode["取 graph"]
    GetGraphNode --> UnknownCheck{"图存在"}
    UnknownCheck -->|否| UnknownError["返回 UnknownGraph"]
    UnknownCheck -->|是| CollectNode["collect_graphs"]
    CollectNode --> RecursionCheck{"存在递归引用"}
    RecursionCheck -->|是| InvalidRecursive["返回 ParamInvalid"]
    RecursionCheck -->|否| EnableCheck["reject_enable_boundaries"]
    EnableCheck --> EnableReject{"发现 enable 边界"}
    EnableReject -->|是| EnableError["返回 EnableBoundaryUnsupported"]
    EnableReject -->|否| KindCheck["validate_boundary_kinds"]
    KindCheck --> KindFail{"推断或 passthrough 失败"}
    KindFail -->|是| KindError["返回 ParamInvalid"]
    KindFail -->|否| ModuleLoop["逐个图渲染模块"]
    ModuleLoop --> StubLoop["收集 stub 并插入"]
    StubLoop --> JoinNode["join 文本"]
    JoinNode --> Success["返回 Ok(String)"]
```

**图表来源**
- [verilite-emit/src/emit.rs:20-43](file://verilite-emit/src/emit.rs#L20-L43)
- [verilite-emit/src/emit.rs:45-96](file://verilite-emit/src/emit.rs#L45-L96)
- [verilite-emit/src/emit.rs:98-173](file://verilite-emit/src/emit.rs#L98-L173)

**本节来源**
- [verilite-emit/src/emit.rs:20-43](file://verilite-emit/src/emit.rs#L20-L43)
- [verilite-emit/src/emit.rs:45-96](file://verilite-emit/src/emit.rs#L45-L96)
- [verilite-emit/src/emit.rs:98-173](file://verilite-emit/src/emit.rs#L98-L173)

### 模块声明、端口与 assign

`Emitter::render` 负责产出完整的 `module` 定义：

- 模块名取自 `CircuitGraph::name`。
- 端口列表来自 `module_ports`。
- 内部信号分为两种声明：
  - `Wire`：组合逻辑产生的临时信号。
  - `Reg`：DFF 输出的时序信号，若非全 `x` 则附带初始值。
- 主体语句来自 `body` 向量，最终按固定缩进排列。
- 所有 `Wire` 名称都经过 `fresh_name` 去重，从而避免与端口名冲突。

`map_node` 承担了大多数组合节点与简单原语的映射工作：

| 节点类型 | 生成行为 |
|---|---|
| 输入、输出、Clock、Reset、Enable | 由模块端口处理，不再重复生成 assign。 |
| BRAM、DSP | 跳转到 `map_stub`。 |
| DFF | 跳转到 `map_dff`。 |
| LUT | 跳转到 `map_lut`。 |
| Const | 生成 `width'bits` 字面量。 |
| Add、Sub、Mul | 生成算术表达式。 |
| And、Or、Xor | 生成位运算表达式。 |
| Not | 生成按位取反。 |
| LogicNot | 生成逻辑取反，结果宽度为 1。 |
| Shl、Shr | 生成移位表达式。 |
| Eq、Neq、Lt、Le、Gt、Ge | 生成比较表达式，结果为 1 位。 |
| Mux | 生成三目表达式，选择器位于第三位。 |
| Slice | 生成单比特索引或范围选择。 |
| Concat | 生成拼接块。 |
| Resize | 仅支持零扩展与截断，其他模式报错。 |
| 其他未知类型 | 返回 `ParamInvalid`。 |

**本节来源**
- [verilite-emit/src/emit.rs:358-384](file://verilite-emit/src/emit.rs#L358-L384)
- [verilite-emit/src/emit.rs:391-604](file://verilite-emit/src/emit.rs#L391-L604)

### 门级原语与子模块实例

对于 `Bram` 与 `Dsp`，导出器不会直接写内存内容，而是生成一个已定义的桩模块声明，并通过命名端口进行连接。BRAM 会计算地址宽度，并为深度和位宽添加参数；DSP 会按位宽生成乘加表达式。

`Bram` 参数校验包括：

- 必须包含深度和位宽。
- 深度与位宽都必须非零。
- 实际端口数量和形状必须符合核心模块期望的端口规格。

`Dsp` 参数校验包括：

- 必须包含位宽。
- 位宽必须非零。
- 实际端口数量与名称必须匹配规范。

若某张图直接使用了一个未在项目中出现的原语名，`used_stubs` 会在插入前检测该名称是否与已有图冲突，从而避免生成的模块名遮蔽外部原语。

子模块实例由 `map_submodule` 生成，行为特征如下：

- 子模块实例名与子图名都必须是合法标识符。
- 子模块按子图自身的 `name` 查找模块。
- 端口按图中端口名称进行命名连接。
- 多个实例可以共享同一个子图。
- 子图只会被渲染一次，即使被多次引用。

**本节来源**
- [verilite-emit/src/emit.rs:175-268](file://verilite-emit/src/emit.rs#L175-L268)
- [verilite-emit/src/emit.rs:606-704](file://verilite-emit/src/emit.rs#L606-L704)

### DFF 时序映射

DFF 是导出中最容易违反硬件语义的部分，因此 `map_dff` 做了大量前置校验。

输入槽位按以下顺序解析：

| 槽位 | 含义 | 默认宽度与类型 |
|---|---|---|
| 0 | 数据输入 | 与初始化值同宽，`Data` |
| 1 | 时钟 | 1 位，`Clock` |
| 2 | 同步或异步复位 | 1 位，`Reset` |
| 额外槽位 | 可选使能 | 1 位，`Enable` |

主要不变式包括：

- 初始化值宽度必须非零。
- 无复位时不允许带复位值。
- 复位值必须与初始化值不同。
- 复位值宽度必须等于初始化值宽度。
- 输入端口总数必须与复位/使能参数一致。
- 输出必须是 `Data`，宽度与初始化值一致。

生成的 Verilog 结构包含：

- `reg` 声明，当初始化值不含全 `x` 时带有初始值。
- `always @(posedge ...)` 或 `negedge ...` 事件块。
- 异步复位时在事件列表中增加复位上升沿。
- 同步复位时使用 `if reset` 选择复位值。
- 有使能时在复位之后加入使能条件。

```mermaid
flowchart TD
    StartNode["map_dff(id)"] --> ParamsNode["解析 Dff 参数"]
    ParamsNode --> WidthCheckNode{"初始化宽度非零"}
    WidthCheckNode -->|否| FailWidthNode["ParamInvalid"]
    WidthCheckNode -->|是| ResetConsistentNode{"复位与复位值一致"}
    ResetConsistentNode -->|否| FailResetNode["ParamInvalid"]
    ResetConsistentNode -->|是| InputSlotsNode["校验输入槽位"]
    InputSlotsNode --> InputValid{"通道形状正确"}
    InputValid -->|否| FailSlotNode["ParamInvalid"]
    InputValid -->|是| OutputCheckNode["校验输出宽度与种类"]
    OutputCheckNode --> OutputValid{"输出合法"}
    OutputValid -->|否| FailOutputNode["ParamInvalid"]
    OutputValid -->|是| DeclareRegNode["声明 reg 并填充初始值"]
    DeclareRegNode --> AlwaysBlockNode["生成 always 时序块"]
    AlwaysBlockNode --> FinishNode["返回 Ok"]
```

**图表来源**
- [verilite-emit/src/emit.rs:606-704](file://verilite-emit/src/emit.rs#L606-L704)

**本节来源**
- [verilite-emit/src/emit.rs:391-496](file://verilite-emit/src/emit.rs#L391-L496)

### LUT SOP 映射

LUT 是真值表驱动的可编程组合逻辑。`map_lut` 将其转换为 SOP（析取范式）形式。

前置校验包括：

- 参数必须包含输入数和真值表。
- 真值表中不能包含 `Logic4::X`。
- 输入数必须在 1 到 8 之间。
- 真值表长度必须等于 2 的输入数次幂。
- 必须有一个 1 位 `Data` 输出。
- 所有输入必须是 1 位 `Data`。

生成逻辑为：

- 遍历真值表的每一行。
- 输出为 0 的行跳过。
- 输出为 1 的行构造对应输入的变量或非变量合取项。
- 把所有最小项用 `or` 连接。
- 全部为 0 时，生成常量 `1'b0`。

`LutXTableUnsupported` 专门用于捕获真值表中含 `x` 的情况，这是一种比泛型 `ParamInvalid` 更明确的失败原因。

**本节来源**
- [verilite-emit/src/emit.rs:498-590](file://verilite-emit/src/emit.rs#L498-L590)
- [verilite-emit/src/emit.rs:10-18](file://verilite-emit/src/emit.rs#L10-L18)

### 端口与拓扑校验

`validate_boundary_kinds` 是非根模块边界的重要语义检查器。它主要解决两类问题：

1. **输入端口的控制种类可唯一推断**。如果一个边界被连接到 DFF 或子模块的控制口，那么它必须始终是同一种控制类型。如果发现混合时钟/复位用法，则会报错。
2. **非 Data 输出必须由直通结构继承**。非 Data 输出只能是从同宽、同方向的输入直通而来；否则无法证明它在语义上是时钟、复位或使能。

这些检查阻止了看似合法但在物理上无意义的设计进入导出环节。

**本节来源**
- [verilite-emit/src/emit.rs:98-173](file://verilite-emit/src/emit.rs#L98-L173)

### 顶层处理方式

顶层图具有特殊待遇：

- 顶层边界可以是任意 Data 名称，但不能是保留字。
- 顶层不需要强制遵循非根图的名称推断规则。
- 顶层可以直接使用 `Clock`、`Reset`、`Enable` 源端口。
- 顶层导出后，内部信号名以 `verilite_n<NodeId>_p<portSlot>` 的形式生成。
- 测试保证了多次导出结果字节级一致，并且导出文本末尾为 `endmodule\n`。

**本节来源**
- [verilite-emit/src/naming.rs:59-126](file://verilite-emit/src/naming.rs#L59-L126)
- [verilite-emit/src/emit.rs:358-384](file://verilite-emit/src/emit.rs#L358-L384)

## 依赖分析

`verilite-emit` 的外部依赖极少，耦合方向很清晰：

```mermaid
graph LR
    EmitCrate["verilite-emit"] --> Core["verilite-core"]
    EmitCrate --> ThisError["thiserror"]
    TestLayer["verilite-tests"] --> EmitCrate
    TestLayer --> Frontend["verilite-frontend"]
    AppCrate["verilite-app"] --> EmitCrate
```

**图表来源**
- [verilite-emit/Cargo.toml:1-10](file://verilite-emit/Cargo.toml#L1-L10)
- [verilite-tests/tests/t3_01_emit.rs:1-113](file://verilite-tests/tests/t3_01_emit.rs#L1-L113)

| 依赖 | 用途 |
|---|---|
| `verilite-core` | 提供 `Project`、`CircuitGraph`、节点、端口、图号、实例路径、重置与缩放模型。 |
| `thiserror` | 让 `EmitError` 具备可读的错误信息展示。 |
| `verilite-frontend` | 不在编译期依赖，只在测试层参与回读。 |
| `verilite-sim` | 不在 `emit` 中依赖，LUT 行为对比由测试层驱动仿真。 |
| GUI 相关 crate | 无任何依赖。 |

由于 `emit` 是纯函数式的结构转换，只要传入有效的 `Project`，它就不关心该项目来自前端导入、JSON fixture 还是手工构造的内部测试对象。这也是它可以被外部程序复用的重要前提。

**本节来源**
- [verilite-emit/Cargo.toml:1-10](file://verilite-emit/Cargo.toml#L1-L10)
- [verilite-emit/src/lib.rs:1-6](file://verilite-emit/src/lib.rs#L1-L6)

## 性能考虑

`emit` 的时间复杂度主要来自以下几个部分：

| 阶段 | 主要成本因素 | 特点 |
|---|---|---|
| 子图收集 | 图的可达遍历与去重 | 对每个子图只渲染一次，即使被多个实例引用。 |
| 边界校验 | 对所有可见节点的输入输出进行扫描 | 为避免哈希迭代顺序影响，节点和线集合都会排序。 |
| 模块端口扫描 | 按 `emission_order` 遍历节点 | 控制信号名计数、重复名检查和形状检查都在单次遍历内完成。 |
| 节点映射 | 按节点 ID 排序后逐一映射 | 所有未知节点类型统一报错，不会因无序导致不确定性。 |
| 子模块拼接 | 子模块名和实例连接组装 | 多实例共享同一子模块定义。 |
| 字符串拼接 | 模块文本累积 | 最终用 `\n` 连接，适合一次性写出文件或传给前端导入。 |

需要注意的几个实现细节有助于避免意外退化：

- 节点键在处理后统一排序，减少随机哈希迭代顺序带来的副作用。
- 重复子图仅在首次渲染时插入输出。
- 内部信号名通过 `HashSet` 快速查重，并使用 `_1`、`_2` 等后缀消除冲突。
- 大括号拼接和 `format!` 主要出现在每个语句末尾，整体仍是线性增长。

当前实现的目标是稳定性和正确性优先于极致优化。如果未来导出超大设计，可以考虑按需流式写文件，但目前 crate 本身并不持有文件句柄。

[本节为通用指导，不直接分析具体代码行]

## 故障排查指南

### 信号名冲突

**现象**：导出时报 `ParamInvalid`，原因是模块端口名重复。

**常见原因**：

- 同一个模块中存在两个相同名称的输入或输出。
- 控制信号生成的 root 名称与用户提供的边界名称冲突。
- 手动修改项目后端口顺序变化，但未清理重复名。

**处理方法**：

1. 先确认哪些节点生成了模块端口。
2. 检查非根图中的边界端口名是否重复。
3. 检查根图中是否有意无意给多个时钟、复位或使能使用了相同根源端口名。
4. 如果冲突无法消除，可调整节点顺序和名称后再导出。

**本节来源**
- [verilite-emit/src/naming.rs:97-126](file://verilite-emit/src/naming.rs#L97-L126)

### 位宽不一致

**现象**：`ParamInvalid` 提示端口形状与边界不符、DFF 输出宽度错误、Resize 输出宽度不一致，或 LUT 输入宽度异常。

**常见原因**：

- DFF 初始化值、复位值和输出宽度不一致。
- Slice 的 lsb 大于 msb。
- Resize 目标宽度与实际端口宽度不一致。
- LUT 的输入宽度不是 1。
- 子模块连接时父图端口宽度与子图边界不一致。

**处理方法**：

1. 查看错误消息中的节点编号。
2. 检查该节点的 `ports` 列表及其 `width`。
3. 如果是 DFF，分别检查 data、clock、reset、enable 四个槽位。
4. 如果是 Slice，确保 `[msb:lsb]` 合法。
5. 如果是 Resize，只使用零扩展或截断。

**本节来源**
- [verilite-emit/src/emit.rs:391-604](file://verilite-emit/src/emit.rs#L391-L604)
- [verilite-emit/src/emit.rs:606-704](file://verilite-emit/src/emit.rs#L606-L704)

### 无法回导

**现象**：`emit` 成功，但前端 `import` 失败。

**常见原因**：

- 生成的异步复位事件语法未被前端识别。
- 某些导出符号在顶层不可见。
- 子模块名与现有图名冲突。
- 外部桩模块名被项目图名遮蔽。
- 非 Data 输出无法通过直通路径推断。

**处理方法**：

1. 先将导出文本写入临时 `.v` 文件，再尝试 `import`。
2. 关注前端诊断码是否为 `ParamInvalid`。
3. 若是异步复位相关错误，检查是否缺少时钟边沿或复位事件。
4. 若是子模块导入失败，检查子图名是否仍保持一致。
5. 使用 `verilite-tests` 中的 roundtrip 工具辅助定位。

**本节来源**
- [verilite-tests/tests/t3_20_roundtrip_suite.rs:54-90](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L54-L90)
- [verilite-tests/tests/t3_16_submodule.rs:1-96](file://verilite-tests/tests/t3_16_submodule.rs#L1-L96)

### 控制端口推断失败

**现象**：`ParamInvalid` 中包含 `usage infers Data` 或 `conflicting control uses`。

**常见原因**：

- 一个非 Data 输入既被用作时钟又被用作复位。
- 非 Data 输入没有连接到任何受控的 DFF 或子模块。
- 非 Data 输出试图掩盖数据来源。

**处理方法**：

1. 确认所有控制输入确实连接到了预期的 DFF 或子模块。
2. 不要为同一条控制端口赋予相互矛盾的用途。
3. 如需输出控制信号，确保它是同宽直通。
4. 如需 Data 与控制在不同子模块间共享，请使用清晰的 Data 通道配合顶层控制端口。

**本节来源**
- [verilite-emit/src/emit.rs:175-307](file://verilite-emit/src/emit.rs#L175-L307)
- [verilite-emit/src/emit.rs:98-173](file://verilite-emit/src/emit.rs#L98-L173)

### 无法处理的 enable 边界

**现象**：`EmitError::EnableBoundaryUnsupported`，并附带实例路径。

**常见原因**：

- 某个子模块暴露了 enable 类型的输入边界。
- 该子模块在可达子图树中，但该路径不适合成为稳定导出的顶层接口。

**处理方法**：

1. 查看错误路径中的实例名和端口名。
2. 判断该 enable 是否为真正顶层接口。
3. 若不是顶层接口，考虑改用 Data 通道或其他控制建模方式。
4. 测试覆盖了单级与多级嵌套路径的路径报告格式。

**本节来源**
- [verilite-emit/src/emit.rs:45-96](file://verilite-emit/src/emit.rs#L45-L96)
- [verilite-emit/src/emit.rs:1494-1588](file://verilite-emit/src/emit.rs#L1494-L1588)

## 结论

`verilite-emit` 是一个职责集中、外部依赖极简、面向回读的结构性 Verilog 导出器。它把复杂电路描述还原为一组可直接编译或再次导入的结构化模块，而不是简单的字符串替换。

其稳定性体现在以下几点：

- 入口函数接受内存结构并返回字符串，没有任何隐式 I/O。
- 子图收集、端口扫描、节点映射和实例化都有明确校验。
- 名称、端口方向和位宽都被显式校验。
- 控制信号的推理策略防止边界语义模糊。
- 测试覆盖了基本导出、LUT 真值表、DFF 时序、子模块实例、递归子图、共享子图和 back-to-back roundtrip。

虽然 GUI、前端导入、JSON fixture 和仿真都在其他 crate 中，但它们共同构成了一条从图形编辑到 Verilog 再生成的闭环。`verilite-emit` 在这条链路中处于中间枢纽位置，既能向上承接图形项目，又能向下支撑前端导入和测试验收。

[本节为总结性内容，不直接分析具体代码行]

## 附录：公共 API 使用示例与调用路径

### 高层调用链

典型的调用链如下：

```mermaid
flowchart TD
    Gui["GUI 或外部程序"] --> ImportOrBuild["导入 .v 或构造 Project"]
    ImportOrBuild --> TopBar["顶部工具栏导出"]
    TopBar --> CallEmit["调用 verilite_emit::emit"]
    CallEmit --> EmitLib["emit 主流程"]
    EmitLib --> NamingLib["naming::module_ports"]
    EmitLib --> EmitBody["Emitter 节点映射"]
    EmitBody --> WriteFile["写出 .v"]
    WriteFile --> ImportPath["verilite_frontend::import"]
    ImportPath --> VerifyShape["形状与等价性比对"]
```

[本图为概念流程，不对应具体代码行]

### 基础使用流程

推荐的公开使用流程如下：

1. 加载 `.v` 或 JSON fixture 得到 `Project`。
2. 检查导入诊断中没有错误。
3. 调用 `emit(&project, GraphId::default())`。
4. 保存返回的字符串到临时 `.v` 文件。
5. 调用前端 `import` 重新解析。
6. 检查回读后是否有错误诊断。
7. 比较节点、端口、线和子模块结构。
8. 删除临时文件。

这种流程在 [`verilite-tests/tests/t3_01_emit.rs`](file://verilite-tests/tests/t3_01_emit.rs) 的 round-trip 用例中被标准化。

**本节来源**
- [verilite-tests/tests/t3_01_emit.rs:13-38](file://verilite-tests/tests/t3_01_emit.rs#L13-L38)

### 顶层与图形编号的选择

`emit` 的第一个参数是项目引用，第二个参数是要导出的图编号。

| 场景 | 推荐传参 | 说明 |
|---|---|---|
| 导出用户画布顶视图 | `GraphId::default()` | 通常是 `project.root`。 |
| 导出特定子模块 | 子图 ID | 适用于批量导出多个子设计。 |
| 查询不存在图 | 无效图号 | 会返回 `EmitError::UnknownGraph`。 |

**本节来源**
- [verilite-emit/src/emit.rs:20-43](file://verilite-emit/src/emit.rs#L20-L43)
- [verilite-tests/tests/t3_01_emit.rs:89-97](file://verilite-tests/tests/t3_01_emit.rs#L89-L97)

### JSON fixture 中的互逆回归体现

`verilite-tests/fixtures/export_roundtrip/` 下的 JSON fixture 代表设计在内存中的结构表达。每条 fixture 都包含图、节点、端口、线和控制信号等字段，例如 `Dff/dff_posedge_sync.json` 定义了时钟、数据输入、复位和输出节点。

回逆回归测试不比较随机生成内容，而是执行以下动作：

1. 通过 JSON 构建确定的 `Project`。
2. 对 JSON 序列化结果执行 save-load-save 一致性检查。
3. 从磁盘加载 fixture，并与构造函数结果等价。
4. 调用 `emit` 导出。
5. 再次调用 `emit`，保证两次结果完全一致。
6. 将导出文本写入临时 `.v` 文件。
7. 调用前端 `import` 重新解析。
8. 检查前端诊断。
9. 比较原始项目与回读项目在结构上的等价性。

这确保了 `emit` 输出的不只是“看起来像 Verilog”，而是“能够回到同一个结构设计”的结构化语言。

**本节来源**
- [verilite-tests/src/roundtrip.rs:19-73](file://verilite-tests/src/roundtrip.rs#L19-L73)
- [verilite-tests/tests/t3_17_roundtrip.rs:1-61](file://verilite-tests/tests/t3_17_roundtrip.rs#L1-L61)
- [verilite-tests/tests/t3_20_roundtrip_suite.rs:15-52](file://verilite-tests/tests/t3_20_roundtrip_suite.rs#L15-L52)
- [verilite-tests/fixtures/export_roundtrip/Dff/dff_posedge_sync.json:1-60](file://verilite-tests/fixtures/export_roundtrip/Dff/dff_posedge_sync.json#L1-L60)

### 常见错误与测试断言对照

| 错误来源 | 测试断言位置 | 期望行为 |
|---|---|---|
| 未知图 | `t3_01_emit` 的未知图用例 | 返回 `UnknownGraph`。 |
| LUT 端口形状 | `emit.rs` 内置测试 | 返回 `ParamInvalid`。 |
| DFF 初始值声明 | `emit.rs` 内置测试 | 生成带初始值的 `reg`。 |
| 下降沿时钟 | `emit.rs` 内置测试 | 使用 `negedge`。 |
| 同步复位优先级 | `emit.rs` 内置测试 | 复位值优先，然后才更新数据。 |
| 异步复位事件 | `emit.rs` 内置测试 | 事件块同时包含时钟和复位边沿。 |
| 使能保护 | `emit.rs` 内置测试 | 复位后用 enable 包裹更新。 |
| DFF 参数违例 | `emit.rs` 内置测试 | 拒绝非法复位组合。 |
| DFF 端口种类 | `emit.rs` 内置测试 | 拒绝错误的端口种类。 |
| 子模块命名连接 | `t3_16_submodule` | 验证端口连接和图数量。 |
| 多实例共享子图 | `emit.rs` 内置测试 | 子模块声明只出现一次。 |
| enable 边界路径 | `emit.rs` 内置测试 | 报告完整实例路径。 |
| pass-through 稳定 | `emit.rs` 内置测试 | 名称、位宽和语句稳定。 |
| HashMap 无关输出 | `emit.rs` 内置测试 | 节点插入顺序不影响导出文本。 |

**本节来源**
- [verilite-tests/tests/t3_01_emit.rs:89-113](file://verilite-tests/tests/t3_01_emit.rs#L89-L113)
- [verilite-tests/tests/t3_16_submodule.rs:55-96](file://verilite-tests/tests/t3_16_submodule.rs#L55-L96)
- [verilite-emit/src/emit.rs:1243-1588](file://verilite-emit/src/emit.rs#L1243-L1588)

### 与 GUI 解耦的原因说明

`verilite-emit` 不依赖 GUI 组件，这使得它可以在多种外部环境中复用：

- 命令行导出脚本。
- CI 验证流水线。
- 第三方静态分析工具。
- 文档生成器。
- 仿真驱动的前置转换器。
- 与其他 HDL 生态集成的桥接程序。

只要外部程序能够提供 `verilite-core` 的 `Project`，它就能使用同样的导出语义。UI 层的变更不会影响 `emit` 的输出契约。

[本节为通用设计说明，不直接分析具体代码行]