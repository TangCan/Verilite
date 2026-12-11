# Golden Fixture 夹具模型与项目生成器

<cite>
**本文档引用的文件**   
- [verilite-tests/src/fixture.rs](file://verilite-tests/src/fixture.rs)
- [verilite-tests/src/lib.rs](file://verilite-tests/src/lib.rs)
- [verilite-tests/src/roundtrip.rs](file://verilite-tests/src/roundtrip.rs)
- [verilite-tests/examples/generate_roundtrip_fixtures.rs](file://verilite-tests/examples/generate_roundtrip_fixtures.rs)
- [verilite-tests/Cargo.toml](file://verilite-tests/Cargo.toml)
- [verilite-core/src/lib.rs](file://verilite-core/src/lib.rs)
- [verilite-core/src/graph.rs](file://verilite-core/src/graph.rs)
- [verilite-core/src/project.rs](file://verilite-core/src/project.rs)
</cite>

## 目录

1. [引言](#引言)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能注意事项](#性能注意事项)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)

## 引言

Golden Fixture 是 Verilite 测试层中的“黄金规格数据”。它把电路设计用 Rust 数据结构构造出来，再序列化为 JSON 持久化。运行时的 roundtrip 测试会重新加载这些 JSON，导出为 Verilog，再次导入并比较电路结构是否等价；因此，JSON 不仅是描述文件，还是可被解析、迁移、校验和回归检测的稳定契约。

`verilite-tests/src/fixture.rs` 提供两类能力：

- 面向用户的夹具工厂：`FixtureBuilder` 以方法调用方式在内存中构建 `Project`。
- 面向测试的固定规格清单：`structural_fixtures()` 返回三元组列表，`write_fixture()` 负责将 `Project` 写入 `fixtures/export_roundtrip/<kind>/<name>.json`。

本技术文档逐字段说明 `FixtureBuilder`、`StructuralFixture` 及辅助函数的职责、ID 分配语义、端口自动推导机制、名称索引维护方式，并给出新增 fixture 的最小工作示例与常见问题处理方案。

## 项目结构

`verilite-tests` 是一个不对外发布、供测试和基准使用的 crate。它暴露三个模块：

| 路径 | 角色 |
|---|---|
| `src/lib.rs` | 只暴露 `benchmark`、`fixture`、`roundtrip` 三个子模块 |
| `src/fixture.rs` | 定义夹具构建器、固定清单、JSON 读写路径 |
| `src/roundtrip.rs` | 加载 fixture、执行导出—导入—结构等价性断言 |
| `examples/generate_roundtrip_fixtures.rs` | 命令行入口，用于重新生成 golden fixture JSON |

运行时 golden fixture JSON 位于 `verilite-tests/fixtures/export_roundtrip/`，每个 `kind` 对应一个目录，目录下 `<name>.json` 表示该夹具的完整 `Project`。已有目录包括：

- `Add/and.json`、`Sub/sub.json`、`And/and.json`、`Or/or.json`、`Xor/xor.json`
- `LogicNot/logic_not.json`
- `Mux/mux.json`
- `Slice/slice.json`
- `Concat/concat.json`
- `Resize/resize_zero_extend.json`、`Resize/resize_truncate.json`
- `Mul/mul.json`
- `Shl/shl.json`、`Shr/shr.json`
- `Eq/eq.json`、`Neq/neq.json`
- `Lt/lt.json`、`Le/le.json`
- `Gt/gt.json`、`Ge/ge.json`
- `Dff/dff_posedge_none.json`、`Dff/dff_posedge_sync.json`、`Dff/dff_negedge_none.json`、`Dff/dff_negedge_sync.json`、`Dff/dff_posedge_sync_init.json`、`Dff/dff_posedge_sync_reset_value.json`
- `Submodule/submodule_basic.json`、`Submodule/submodule_clock.json`
- `Const/const.json`
- `Input/pass_through.json`
- `Output/pass_through.json`
- `Lut/lut_2_all_zero.json`、`Lut/lut_4_all_one.json`、`Lut/lut_6_mixed_parity.json`

命名约定可以归纳为：

- 顶层目录名取 `StructuralFixture::kind`，例如 `Add`、`Dff`、`Resize`。
- 文件名不含扩展名的部分取自 `StructuralFixture::name`，例如 `dff_negedge_none`、`resize_zero_extend`。
- `StructuralFixture` 的三个字段共同构成 fixture 的唯一地址：`kind` 指定功能类别，`name` 指定变体描述，`project` 是被序列化、回读、导出、再导入的黄金对象。

```mermaid
flowchart TB
    Builder["FixtureBuilder<br/>内存项目构建"] --> Project["Project<br/>图与节点容器"]
    Builder --> StructuralFixture["StructuralFixture<br/>kind/name/project 三元组"]
    StructuralFixture --> WriteFixture["write_fixture"]
    WriteFixture --> JsonFile["fixtures/export_roundtrip/<kind>/<name>.json"]
    JsonFile --> Roundtrip["roundtrip 测试<br/>load_fixture"]
    Roundtrip --> Equivalence["结构等价性比较"]
```

**图示来源**   
- [verilite-tests/src/fixture.rs:1-200](file://verilite-tests/src/fixture.rs#L1-L200)
- [verilite-tests/src/fixture.rs:200-L552](file://verilite-tests/src/fixture.rs#L200-L552)
- [verilite-tests/src/roundtrip.rs:1-L200](file://verilite-tests/src/roundtrip.rs#L1-L200)
- [verilite-core/src/project.rs:1-L400](file://verilite-core/src/project.rs#L1-L400)

**章节来源**   
- [verilite-tests/src/lib.rs:1-5](file://verilite-tests/src/lib.rs#L1-L5)
- [verilite-tests/src/fixture.rs:1-L552](file://verilite-tests/src/fixture.rs#L1-L552)
- [verilite-tests/src/roundtrip.rs:1-L200](file://verilite-tests/src/roundtrip.rs#L1-L200)

## 核心组件

### FixtureBuilder

`FixtureBuilder` 是对底层 `Project` 的轻量包装。它内部持有 `Project`，并提供一组 builder 风格方法，让 fixture 定义变成可读的构造语句。

#### 状态与初始化

| 成员或方法 | 类型或语义 | 关键行为 |
|---|---|---|
| `project` | `Project` | 保存最终产物 |
| `new(root_name)` | 构造根图 | 插入 ID 为 0 的 `CircuitGraph`，并将 `next_graph_id` 推进到 1 |
| `add_graph(name)` | 返回 `GraphId` | 使用当前 `next_graph_id` 作为新图 ID，随后自增；返回该 ID |
| `node(graph, kind, name, params)` | 返回 `NodeId` | 直接委托给带宽度调整回调的版本 |
| `node_with_widths(...)` | 返回 `NodeId` | 生成端口、写节点、写端口、更新 ID、重建名称索引 |
| `boundary(...)` | 返回 `NodeId` | 仅允许 `Input`/`Output`，覆盖端口的宽度 |
| `out_port(graph, node)` | 返回 `PortId` | 取出输出端口 |
| `input_port(graph, node, index)` | 返回 `PortId` | 按输入顺序取出第 `index` 个输入端口 |
| `connect_ports(graph, from, to)` | 返回 `WireId` | 分配 wire id，写出线方向、宽度和端点 |
| `connect(graph, from, to, input_index)` | 返回 `WireId` | 先选端点再调用 `connect_ports` |
| `build()` | 返回 `Project` | 消费 builder 并交出所有权 |

#### ID 分配语义

| 资源 | 归属 | 分配位置 | 说明 |
|---|---|---|---|
| `GraphId` | `Project::next_graph_id` | `add_graph` | 从 0 开始递增 |
| `NodeId` | `CircuitGraph::next_node_id` | `node_with_widths` | 每次创建节点前读取后自增 |
| `PortId` | `CircuitGraph::next_port_id` | `node_with_widths` | 每个端口的 `port_id` 唯一 |
| `WireId` | `CircuitGraph::next_wire_id` | `connect_ports` | 每条连线唯一 |
| `PortId` | 由 `out_port`/`input_port` 查询 | 不分配 | 只从已有端口集合中选择 |

重要规则：`node_with_widths` 先使用 `g.next_node_id` 作为新节点 ID，再对该字段加一；之后对每个生成的端口分别使用 `g.next_port_id` 并自增；最后才把节点写入图。这种顺序保证了不会有两个节点复用同一 ID。

`boundary` 是便捷包装：它断言节点种类必须是 `Input` 或 `Output`，然后通过 `adjust_widths` 回调只修改第一个端口的 `width`。这符合边界端口通常只有单个 Data/Clock/Reset/Enable 端口的现实。

`connect_ports` 会从源端口的 `width` 复制宽度。这意味着如果 `port_specs` 推导出的宽度与实际不符，后续 wire 宽度也会继承错误值；因此宽度不一致必须通过 `adjust_widths` 修复。

```mermaid
classDiagram
    class FixtureBuilder {
        -Project project
        +new(root_name) FixtureBuilder
        +add_graph(name) GraphId
        +node(graph, kind, name, params) NodeId
        +node_with_widths(graph, kind, name, params, adjust_widths) NodeId
        +boundary(graph, kind, name, port_kind, width) NodeId
        +out_port(graph, node) PortId
        +input_port(graph, node, index) PortId
        +connect_ports(graph, from, to) WireId
        +connect(graph, from, to, input_index) WireId
        +build() Project
    }

    class Project {
        +HashMap~GraphId,CircuitGraph~ graphs
        +GraphId root
        +u64 next_graph_id
    }

    class CircuitGraph {
        +id
        +name
        +nodes
        +wires
        +ports
        +HashMap~String,NodeId~ name_index
        +u64 next_node_id
        +u64 next_port_id
        +u64 next_wire_id
        +rebuild_name_index() void
    }

    FixtureBuilder --> Project : "持有"
    Project --> CircuitGraph : "包含多个图"
    CircuitGraph --> Node : "节点映射"
    CircuitGraph --> Port : "端口映射"
    CircuitGraph --> Wire : "连线映射"
```

**图示来源**       
- [verilite-tests/src/fixture.rs:1-L200](file://verilite-tests/src/fixture.rs#L1-L200)
- [verilite-core/src/graph.rs:1-L400](file://verilite-core/src/graph.rs#L1-L400)
- [verilite-core/src/project.rs:1-L400](file://verilite-core/src/project.rs#L1-L400)

**章节来源**       
- [verilite-tests/src/fixture.rs:1-L200](file://verilite-tests/src/fixture.rs#L1-L200)
- [verilite-core/src/graph.rs:1-L400](file://verilite-core/src/graph.rs#L1-L400)
- [verilite-core/src/project.rs:1-L400](file://verilite-core/src/project.rs#L1-L400)

### structural_fixtures 与 StructuralFixture

`StructuralFixture` 是一个简单的数据载体，包含：

| 字段 | 类型 | 作用 |
|---|---|---|
| `kind` | `'static str` | 分类名，也用作 fixture JSON 所在目录 |
| `name` | `'static str` | 文件名前缀，不含 `.json` |
| `project` | `Project` | 要被序列化、回读、导出的黄金电路 |

`structural()` 只是把三者打包。`structural_fixtures()` 返回一个长清单，包括算术节点、布尔节点、移位、比较、多路选择、切片、拼接、位宽调整、时钟寄存器、子模块、常量、输入以及 LUT 夹具集合。

其中有一个特殊分支：当 `kind` 等于 `"Input"` 时，`write_structural_fixtures()` 不仅写入输入 fixture，还会额外写入一个同名为 Output 的 fixture。这使得 pass-through 等简单网络可以同时验证输入网络和输出网络。

```mermaid
sequenceDiagram
    participant Test as "测试用例"
    participant Fixtures as "structural_fixtures"
    participant Writer as "write_fixture"
    participant FS as "文件系统"
    participant Loader as "roundtrip load_fixture"

    Test->>Fixtures: 请求 fixture 清单
    Fixtures-->>Test: Vec<StructuralFixture>
    Test->>Writer: write_fixture(kind, name, project)
    Writer->>FS: 创建目录并写入 JSON
    Note over Writer,FS: 目录不存在时自动创建父目录
    Loader->>FS: 读取 JSON
    Loader-->>Test: 反序列化的 Project
```

**图示来源**       
- [verilite-tests/src/fixture.rs:200-L350](file://verilite-tests/src/fixture.rs#L200-L350)
- [verilite-tests/src/roundtrip.rs:1-L120](file://verilite-tests/src/roundtrip.rs#L1-L120)

**章节来源**       
- [verilite-tests/src/fixture.rs:200-L552](file://verilite-tests/src/fixture.rs#L200-L552)
- [verilite-tests/src/roundtrip.rs:1-L200](file://verilite-tests/src/roundtrip.rs#L1-L200)

## 架构总览

Golden Fixture 的整体流程是“内存 → 磁盘 → 内存 → 结构比较”。

```mermaid
graph TB
    subgraph "夹具构建阶段"
        B["FixtureBuilder"]
        S["structural_fixtures"]
        W["write_fixture"]
    end

    subgraph "持久化规范"
        J["fixtures/export_roundtrip<br/>kind/name.json"]
        V["Project JSON Schema"]
    end

    subgraph "Roundtrip 阶段"
        L["load_fixture"]
        E["export_and_import"]
        C["projects_equivalent"]
    end

    B --> S
    S --> W
    W --> J
    J --> L
    L --> V
    V --> E
    E --> C
```

**图示来源**       
- [verilite-tests/src/fixture.rs:1-L350](file://verilite-tests/src/fixture.rs#L1-L350)
- [verilite-tests/src/roundtrip.rs:1-L200](file://verilite-tests/src/roundtrip.rs#L1-L200)
- [verilite-core/src/project.rs:1-L400](file://verilite-core/src/project.rs#L1-L400)

## 详细组件分析

### port_specs 端口自动生成

`node_with_widths` 首先调用 `port_specs(&self.project.graphs, kind, &params)`。该函数根据节点种类、图上下文和参数生成端口规格。这意味着：

- `NodeKind::Input` 与 `NodeKind::Output` 不需要手写 `PortSpec`，而是由 `PrimitiveParams::Boundary { port_kind }` 决定方向和数据、时钟、复位或使能种类。
- `PrimitiveParams::Resize`、`Slice`、`Concat`、`Lut`、`Dff` 等参数会被 `port_specs` 翻译为不同数量、方向和大小的端口。
- `adjust_widths` 接收可变向量，可在默认结果基础上做局部修正。典型例子是把 Resize 输出端宽度调整为目标宽度，或把 Resize 输入宽度调整为源宽度。

由于端口名称和宽度来自 `port_specs`，开发者不应硬编码端口下标进行宽度设置；而应通过 `boundary` 的 width 参数、`PrimitiveParams` 的结构字段，或精确针对 `specs[index]` 做最小改动。

#### port_specs 在 node_with_widths 中的数据流

```mermaid
flowchart TD
    Start["进入 node_with_widths"] --> Specs["port_specs(project.graphs, kind, params)"]
    Specs --> Adjust["adjust_widths(specs)"]
    Adjust --> MutGraph["获取目标图的可变引用"]
    MutGraph --> AssignNode["使用 next_node_id 作为 NodeId 并自增"]
    AssignNode --> Ports["遍历 specs<br/>为每个端口分配 PortId"]
    Ports --> InsertPorts["写入 g.ports"]
    InsertPorts --> PushPorts["追加到 Node.ports"]
    PushPorts --> InsertNode["写入 g.nodes"]
    InsertNode --> Index["rebuild_name_index"]
    Index --> Return["返回 NodeId"]
```

**图示来源**       
- [verilite-tests/src/fixture.rs:1-L200](file://verilite-tests/src/fixture.rs#L1-L200)

**章节来源**       
- [verilite-tests/src/fixture.rs:1-L200](file://verilite-tests/src/fixture.rs#L1-L200)

### rebuild_name_index 名称索引的重要性

`CircuitGraph::name_index` 是从节点名字到 `NodeId` 的反向映射。它不参与 JSON 序列化，只在需要按路径查找实例时被使用。

在 `node_with_widths` 中，每次插入节点后立即调用 `rebuild_name_index()`，保证后续按名称解析不会被旧索引误导。而在持久化层面，`Project::from_json` 会在载入每个 `CircuitGraph` 时同样重建名称索引，避免依赖序列化文件中可能缺失的内部辅助索引。

因此，名称索引有三层保护：

1. 构建期即时重建。
2. 持久化载入期重建。
3. 测试中明确断言加载后索引正确。

若某个自定义 `node_with_widths` 实现省略重建步骤，就会出现“节点存在但按名称解析失败”的隐式问题，这类错误比 ID 冲突更难定位。

**章节来源**       
- [verilite-core/src/graph.rs:1-L400](file://verilite-core/src/graph.rs#L1-L400)
- [verilite-core/src/project.rs:1-L400](file://verilite-core/src/project.rs#L1-L400)

### adjust_widths 回调的作用

`adjust_widths` 的类型是 `impl FnOnce(&mut Vec<PortSpec>)`。它是一个一次性闭包，接收由 `port_specs` 生成的端口规格列表，允许在端口分配到具体 `PortId` 之前修改字段。

仓库中的典型用法包括：

- `boundary` 通过 `specs[0].width = width` 设置边界宽度。
- `resize_project` 分别覆盖 Resize 的两个端口宽度，使输入端口宽度等于源宽度，输出端口宽度等于目标宽度。
- `lut_project` 直接使用固定的输入宽度 1，由 `n_inputs` 决定输入数量。

这个回调的设计意图很清晰：`port_specs` 负责通用语义，`adjust_widths` 负责实例级覆盖。把宽度逻辑集中在闭包中，可以避免 `node` 重载上出现大量重复签名。

**章节来源**       
- [verilite-tests/src/fixture.rs:1-L200](file://verilite-tests/src/fixture.rs#L1-L200)

### connect 与 connect_ports 的连线语义

`connect` 是高层接口，适合只知道“从哪个节点的输出连接到哪个节点的哪个输入”的场景。它会：

1. 从 `from` 节点选择输出端口。
2. 从 `to` 节点按输入顺序选取第 `input_index` 个输入端口。
3. 交给 `connect_ports` 完成实际写入。

`connect_ports` 是底层接口，接受完整的 `(NodeId, PortId)` 端点对。它负责：

- 分配新的 `WireId`。
- 记录 `from`、`to` 两个端点。
- 从源端口拷贝 `width` 作为连线的宽度。

这里存在一个重要不变量：**wire 的宽度不是独立的配置项，而是由源端口决定**。如果连接的目标端口的宽度与源端口不符，则应在创建端口时用正确的 `adjust_widths` 或 `boundary` 宽度修正，而不是在连线处补救。

**章节来源**       
- [verilite-tests/src/fixture.rs:1-L200](file://verilite-tests/src/fixture.rs#L1-L200)
- [verilite-core/src/graph.rs:1-L400](file://verilite-core/src/graph.rs#L1-L400)

### fixture_path 的路径语义

`fixture_path(kind, name)` 的行为是：

1. 通过 `env!("CARGO_MANIFEST_DIR")` 得到 `verilite-tests` crate 所在目录。
2. 拼接 `fixtures/export_roundtrip`。
3. 再拼接 `<kind>`。
4. 最后拼接 `<name>.json`。

因此，`write_fixture("Add", "add", &project)` 的目标是 `verilite-tests/fixtures/export_roundtrip/Add/add.json`。这是一个严格的约定：**kind 是目录名，name 不带扩展名，JSON 内容是 `Project` 的格式**。

注意 `write_fixture` 内部会：

- 调用 `fixture_path` 确定路径。
- 使用 `create_dir_all` 创建父目录，所以首次写入时无需手工建立目录。
- 调用 `project.to_json()` 序列化。
- 使用 `std::fs::write` 写入文件。

`to_json()` 会先排序 map 键，再使用 pretty 格式输出；这一设计保障多次保存—加载—保存产生字节一致的 JSON，也是 golden regression 稳定性的基础。

**章节来源**       
- [verilite-tests/src/fixture.rs:1-L200](file://verilite-tests/src/fixture.rs#L1-L200)
- [verilite-core/src/project.rs:1-L400](file://verilite-core/src/project.rs#L1-L400)

### 最小可运行的新增 fixture 示例

新增一个普通 golden fixture 的标准步骤如下：

1. 在 `verilite-tests/src/fixture.rs` 中编写构造函数，使用 `FixtureBuilder::new("<root>")` 创建 builder。
2. 如需子模块，调用 `add_graph("<child>")` 并保留返回的 `GraphId`。
3. 通过 `boundary` 或 `node` 创建节点；复杂宽度时使用 `node_with_widths` 与 `adjust_widths`。
4. 通过 `connect` 或 `connect_ports` 建立连线。
5. 调用 `b.build()` 得到 `Project`。
6. 如果需要参与 structural 回归，在 `structural_fixtures()` 末尾追加一条 `structural("Kind", "name", project)`。
7. 通过 `write_fixture("Kind", "name", &project)` 将 JSON 写入 `fixtures/export_roundtrip/Kind/name.json`。
8. 如果希望批量生成全部 golden，可以运行 `generate_roundtrip_fixtures` 示例程序。

示例程序目前主要调用 `write_structural_fixtures()` 与 `write_lut_fixtures()`；`write_structural_fixtures()` 会对 Input 类 fixture 自动写出同名 Output fixture。

对于只想测试单个 fixture 而不影响其他项目的场景，可以直接在 `tests/` 中引用 `fixture::structural_fixtures()` 得到的条目，或通过 `roundtrip::load_fixture(kind, name)` 读取指定 JSON。

```mermaid
sequenceDiagram
    participant Dev as "开发者"
    participant Builder as "FixtureBuilder"
    participant Fixtures as "structural_fixtures"
    participant Writer as "write_fixture"
    participant Disk as "fixture JSON"
    participant Runner as "tests/"

    Dev->>Builder: new / add_graph / boundary / node / connect / build
    Builder-->>Dev: Project
    Dev->>Fixtures: structural("Kind","name", project)
    Fixtures-->>Dev: StructuralFixture
    Dev->>Writer: write_fixture(kind,name,&project)
    Writer->>Disk: fixtures/export_roundtrip/<kind>/<name>.json
    Runner->>Fixtures: 遍历 StructuralFixture
    Runner->>Writer: 写入或断言
```

**图示来源**       
- [verilite-tests/src/fixture.rs:200-L552](file://verilite-tests/src/fixture.rs#L200-L552)
- [verilite-tests/examples/generate_roundtrip_fixtures.rs:1-L6](file://verilite-tests/examples/generate_roundtrip_fixtures.rs#L1-L6)

**章节来源**       
- [verilite-tests/src/fixture.rs:200-L552](file://verilite-tests/src/fixture.rs#L200-L552)
- [verilite-tests/examples/generate_roundtrip_fixtures.rs:1-L6](file://verilite-tests/examples/generate_roundtrip_fixtures.rs#L1-L6)

### DFF 与其他复合夹具示例

仓库已经覆盖了足够多的 `node_with_widths` 使用模式：

- **DFF 寄存器**：通过 `primitive_params::Dff` 表达边沿、复位种类、使能、初始值和复位值。时钟由 `NodeKind::Clock` 节点驱动，复位信号在复位类型为 `Sync` 或 `Async` 时才会插入 `NodeKind::Reset` 节点并连接到 DFF 复位端口。
- **子模块**：先用 `add_graph` 创建子图，再用 `Submodule(SubmoduleRef { graph })` 引用，形成父子图结构。
- **常量**：直接用 `PrimitiveParams::Const(value)` 产生无输入的数据常量。
- **多输入 LUT**：根据输入位数和真值表构造。

这些夹具共同说明了一个模式：**fixture 应该尽量表达“电路应当如何”，而不是“JSON 应该如何排版”**。JSON 只是该电路结构的序列化形式。

**章节来源**       
- [verilite-tests/src/fixture.rs:200-L552](file://verilite-tests/src/fixture.rs#L200-L552)

## 依赖关系分析

`fixture.rs` 的依赖集中在 `verilite_core` 提供的数据模型上，并通过 crate 根 `lib.rs` 统一重导出。

| 被引用类型 | 来源模块 | 用途 |
|---|---|---|
| `GraphId`、`NodeId`、`PortId`、`WireId` | `verilite_core::graph` | 标识图、节点、端口和连线 |
| `CircuitGraph` | `verilite_core::graph` | 单图中的节点、端口、连线、名称索引和 ID 计数器 |
| `Node`、`Port`、`Wire` | `verilite_core::graph` | 电路基本结构 |
| `NodeKind`、`PrimitiveParams`、`PortKind` | `verilite_core::graph` | 节点种类、参数和端口种类 |
| `Direction`、`Edge`、`ResetKind`、`ResizeMode` | `verilite_core::graph` | 端口方向、边沿、复位方式和位宽调整模式 |
| `SubmoduleRef` | `verilite_core::graph` | 引用另一个 `GraphId` |
| `PortSpec`、`port_specs` | `verilite_core::editor` | 自动生成端口规格 |
| `Project`、`LoadedProject` | `verilite_core::project` | 多图容器、JSON 序列化与迁移 |
| `SmallVec` | `verilite_core` | Concat 宽度列表等紧凑数组 |
| `Logic4`、`LogicVec` | `verilite_core::logic` | LUT 表、DFF 初始值等位向量 |

```mermaid
graph LR
    FixtureRs["fixture.rs"] --> GraphRs["core graph.rs"]
    FixtureRs --> EditorRs["core editor.rs<br/>port_specs"]
    FixtureRs --> ProjectRs["core project.rs"]
    FixtureRs --> LibRs["core lib.rs"]
    RoundtripRs["roundtrip.rs"] --> ProjectRs
    RoundtripRs --> EmitRs["emit 模块"]
    RoundtripRs --> FrontendRs["frontend 模块"]
```

**图示来源**       
- [verilite-tests/src/fixture.rs:1-L200](file://verilite-tests/src/fixture.rs#L1-L200)
- [verilite-core/src/lib.rs:1-L44](file://verilite-core/src/lib.rs#L1-L44)
- [verilite-core/src/graph.rs:1-L400](file://verilite-core/src/graph.rs#L1-L400)
- [verilite-core/src/project.rs:1-L400](file://verilite-core/src/project.rs#L1-L400)
- [verilite-tests/src/roundtrip.rs:1-L200](file://verilite-tests/src/roundtrip.rs#L1-L200)

**章节来源**       
- [verilite-core/src/lib.rs:1-L44](file://verilite-core/src/lib.rs#L1-L44)
- [verilite-core/src/graph.rs:1-L400](file://verilite-core/src/graph.rs#L1-L400)
- [verilite-core/src/project.rs:1-L400](file://verilite-core/src/project.rs#L1-L400)
- [verilite-tests/src/fixture.rs:1-L200](file://verilite-tests/src/fixture.rs#L1-L200)
- [verilite-tests/src/roundtrip.rs:1-L200](file://verilite-tests/src/roundtrip.rs#L1-L200)

## 性能注意事项

Golden fixture 的读写属于离线测试工作负载，性能瓶颈通常在 I/O，而不是内存分配。但仍有一些值得注意的点：

- `fixture_path` 在每个 fixture 构造时都会拼接路径，这是编译期常量与少量字符串拼接，开销极小。
- `create_dir_all` 是幂等的，但会进行文件系统探测。批量写入时应优先使用 `write_structural_fixtures` 与 `write_lut_fixtures` 集中触发，而不是在测试热点路径中频繁创建目录。
- `port_specs` 会为每个节点生成 `PortSpec` 向量并在 `adjust_widths` 完成后丢弃。对于拥有很多节点的 fixture，应避免在循环中对规格做全量替换。
- `rebuild_name_index` 的时间复杂度与节点数成正比。`node_with_widths` 每次都重建，是为了保证索引始终正确。若在大规模 builder 中被频繁调用，建议确认是否需要所有中间状态的名称可用；不过当前 fixture 构建是短暂生命周期操作，这一代价可以接受。
- `Project::to_json` 递归排序 key，以保证保存一致。golden fixture 数量可控，其稳定性收益远大于排序成本。

**章节来源**       
- [verilite-tests/src/fixture.rs:1-L350](file://verilite-tests/src/fixture.rs#L1-L350)
- [verilite-core/src/project.rs:1-L400](file://verilite-core/src/project.rs#L1-L400)
- [verilite-core/src/graph.rs:1-L400](file://verilite-core/src/graph.rs#L1-L400)

## 故障排查指南

### node_with_widths 之后未更新 next_node_id

常见误会是手动修改了 `next_node_id`，却忘记在分配后自增；或者在同一个图上重复插入节点，而某个路径仍然使用静态 ID。`FixtureBuilder::node_with_widths` 的正确做法是：先读取 `g.next_node_id` 作为节点 ID，再立即自增。

症状包括：

- 两个节点共享同一 `NodeId`。
- 后续 `name_index` 中最后一个插入的节点覆盖先前条目。
- 按实例路径解析时随机命中错误节点。
- 序列化 JSON 中 ID 重叠，导致载入后的结构等价比较失败。

修复建议是永远通过 `builder.node(...)`、`builder.node_with_widths(...)` 和 `builder.add_graph(...)` 取得 ID，不要绕过 builder 直接写图。

**章节来源**       
- [verilite-tests/src/fixture.rs:1-L200](file://verilite-tests/src/fixture.rs#L1-L200)
- [verilite-core/src/graph.rs:1-L400](file://verilite-core/src/graph.rs#L1-L400)

### JSON 写入失败且目录不存在

`write_fixture` 会调用 `fixture_path`，然后用 `create_dir_all(path.parent().unwrap())` 创建目录。如果目录本身不可写、权限不足或路径处于只读挂载点，写入会 panic。

更常见的情况是 `kind` 拼写错误。例如把 `"Dff"` 写成 `"dff"`，会导致找不到已有 fixture，或者把新 fixture 写到非预期目录。排查方法是：

1. 检查 `structural_fixtures()` 传入的 `kind` 是否与目录名一致。
2. 检查 `name` 是否与文件名前缀一致。
3. 查看 `fixtures/export_roundtrip` 中是否已出现形如 `{name}.json` 的文件。
4. 如果运行环境不允许写盘，应将写入逻辑隔离在 `write_*_fixtures` 工具入口内，而非测试主路径。

**章节来源**       
- [verilite-tests/src/fixture.rs:1-L200](file://verilite-tests/src/fixture.rs#L1-L200)

### 如何重新生成 fixture 而不影响其他测试

推荐流程：

1. 修改 `fixture.rs` 中的夹具构造函数或 `structural_fixtures()`。
2. 运行 `generate_roundtrip_fixtures` 示例，让它批量调用 `write_structural_fixtures()` 与 `write_lut_fixtures()`。
3. 检查生成文件的差异。若某个 fixture 发生变化，说明电路定义确实发生了变化。
4. 如果只想验证单个 fixture，请在测试中调用 `load_fixture(kind, name)` 或 `assert_round_trip(project)`，而不是让 CI 重写全部 golden 文件。

`roundtrip::load_fixture` 会在文件不存在或 JSON 解析失败时 panic，并附带路径。这有利于快速发现遗漏的新 fixture 或损坏的 golden JSON。

**章节来源**       
- [verilite-tests/examples/generate_roundtrip_fixtures.rs:1-L6](file://verilite-tests/examples/generate_roundtrip_fixtures.rs#L1-L6)
- [verilite-tests/src/roundtrip.rs:1-L120](file://verilite-tests/src/roundtrip.rs#L1-L120)
- [verilite-tests/src/fixture.rs:200-L350](file://verilite-tests/src/fixture.rs#L200-L350)

### JSON 字节一致性失效

如果 golden JSON 不再稳定，应重点检查：

- 是否在 fixture 中加入了哈希表插入序相关的状态。
- 是否使用了运行时时间戳、进程号、随机值或地址相关字段。
- 是否修改了 `version` 以外的持久化字段。
- 是否改变了 `to_json` 中的 key 排序策略。

`Project::to_json` 会显式排序所有对象键，并且 `load_fixture`/`assert_output_copy` 系列断言都依赖稳定的字节比较。任何破坏稳定性的改动都会立即反映到 roundtrip 测试。

**章节来源**       
- [verilite-core/src/project.rs:1-L400](file://verilite-core/src/project.rs#L1-L400)
- [verilite-tests/src/roundtrip.rs:1-L120](file://verilite-tests/src/roundtrip.rs#L1-L120)

### 输入与输出 fixture 不对称

`write_structural_fixtures()` 对 `kind == "Input"` 的夹具额外写出同名 Output fixture。这意味着 Input 夹具不仅是输入网络，还同时承担了 pass-through 输出的 golden 规格。如果只修改 Input 构建逻辑，也要检查 Output 对应的断言是否仍然成立。

**章节来源**       
- [verilite-tests/src/fixture.rs:200-L350](file://verilite-tests/src/fixture.rs#L200-L350)

## 结论

Golden Fixture 层的核心价值在于把“电路结构”提升为可存储、可版本化、可回归的 JSON 契约。`FixtureBuilder` 负责安全分配 ID 并自动生成端口；`port_specs` 表达端口规格的通用规则；`adjust_widths` 承担实例级宽度覆盖；`rebuild_name_index` 保证名称索引在构建期和载入期都有效；`fixture_path` 与 `write_fixture` 把内存项目落盘为稳定的 golden 规范；`StructuralFixture` 的 `kind/name/project` 三元组则是 roundtrip 枚举的基础单元。

在实践中，新增 fixture 的最稳妥方式是：通过 `FixtureBuilder` 构建 `Project`，加入 `structural_fixtures()`，运行 `generate_roundtrip_fixtures` 生成 JSON，再通过 `roundtrip::load_fixture(kind, name)` 在测试中引用。若遇到 ID 冲突、JSON 不一致或目录写入失败，优先考虑是否绕过了 builder、是否拼错了 `kind` 和 `name`，以及是否缺少必要的 `rebuild_name_index` 与宽度修正。