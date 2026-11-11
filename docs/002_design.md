# Verilite 设计文档

**版本**：v0.1（与需求文档 v0.5.11 配套）
**状态**：架构基线。对应阶段 0—3 的可实施设计。
**上游依据**：`docs/001_requirement.md` v0.5.11；`docs/CHANGELOG.md`。

---

## 1. 概览

### 1.1 文档目的

本文档把 `001_requirement.md` 中的功能需求与约束，落到可实施的技术架构、数据结构、接口与数据流上。凡本文档与需求文档冲突，以需求文档为准；本文档只回答「怎么做」，不重新回答「做什么」。

### 1.2 设计原则

| 原则 | 含义 | 在需求文档中的依据 |
|---|---|---|
| **单一真相源** | `CircuitGraph` 是电路结构的唯一真相；导入、编辑、导出、仿真都围绕它 | §6.3 核心不变量 |
| **内核零 GUI 依赖** | `verilite-core`、`verilite-sim` 不依赖 `egui`/`eframe`/`winit` | NFR-02 |
| **导出与降级互逆** | 导出器不合并/优化节点；每个 NodeKind 在 4.6.10 有映射目标 | FR-CG-06、§6.3 |
| **校验入口唯一** | 编辑 API、加载、导入走同一套不变量校验 | OQ-58、FR-PRJ-01、FR-VF-01 |
| **激励与结构分离** | `StimulusConfig`（Project 级）承载激励；`PrimitiveParams` 不承载 | OQ-17 |
| **失败保留旧状态** | rebuild 失败保留旧网表；加载校验失败拒绝加载 | FR-SIM-11、FR-PRJ-01 |
| **可机械校验** | 文档自检可脚本化项由 `check_doc.py` 强制执行 | FR-TEST-01 |

### 1.3 与需求文档的关系

- 需求文档定义「是什么」与「验收标准」。
- 本文档定义「用什么结构、什么接口、什么流程实现」。
- 设计变更若影响验收标准，必须先改需求文档；若只影响内部实现，在本文件记录即可。

---

## 2. 技术栈与运行时

### 2.1 语言与工具链

| 项 | 选择 | 理由 |
|---|---|---|
| 语言 | Rust（stable，edition 2021） | 内存安全、零成本抽象、生态成熟 |
| 构建 | Cargo workspace | 多 crate 单仓库 |
| 异步运行时 | **不引入** | P0 全部同步；GUI 主循环驱动仿真，无需 async |
| 错误处理 | `thiserror`（库）+ `anyhow`（仅 app 内部） | 库侧给结构化错误，app 侧给人读诊断 |
| 序列化 | `serde` + `serde_json` | 项目文件 JSON（OQ-01） |
| 小向量 | `smallvec` | `LogicVec`、端口列表 |
| 基准 | `criterion` | NFR-03 B1—B5 |

### 2.2 GUI 框架

| 项 | 选择 | 依据 |
|---|---|---|
| 窗口/渲染 | `eframe` + `egui` | OQ-05 |
| 节点画布 | `egui-snarl` | OQ-05；OQ-12 阶段 0 有 0.5 周 spike |
| 波形绘制 | `egui_plot`（阶梯线） | OQ-02（非阻塞待定） |
| 国际化 | `rust-embed` 内嵌文案 | NFR-09 |
| 主题 | egui 内置明/暗 | NFR-10 |

### 2.3 渲染后端

- 优先 `wgpu` → DX12。
- 回退 Vulkan。
- 再回退 WARP adapter（Windows 自带软件光栅）。
- 兜底策略在阶段 0 以 spike 验证（R-01）。

### 2.4 平台与打包

- 目标：Windows 10/11 x64，单 exe。
- CRT 静态链接。
- 发布物：单 exe + 校验和；GitHub Releases（NFR-13）。
- 验收：`dumpbin /dependents` 无 VC++ 运行时 DLL（NFR-01）。

---

## 3. 系统架构

### 3.1 分层视图

```mermaid
graph TB
    subgraph App["verilite-app (egui/eframe)"]
        Canvas[积木画布]
        Wave[波形视图]
        Diag[诊断面板]
        Stim[StimulusConfig 面板]
        SubMgr[子图管理]
        Removed[已删除实例键面板]
    end

    subgraph Front["verilite-frontend"]
        Parser[Verilog 解析]
        Mapper[映射为 CircuitGraph]
        Infer[端口 PortKind 推断]
    end

    subgraph Core["verilite-core"]
        CG[CircuitGraph]
        Proj[Project / StimulusConfig]
        Editor[图编辑 API]
        Validate[不变量校验]
        Lower[降级为 FlatNetlist]
        Layout[LayoutData]
        L4[Logic4 / LogicVec]
    end

    subgraph Sim["verilite-sim"]
        Sched[事件调度器]
        Eval[原语求值]
        Hist[波形历史环形缓冲]
        DiagSink[诊断汇]
    end

    subgraph Emit["verilite-emit"]
        Mapper2[NodeKind → Verilog]
        Name[端口名/顺序规则]
    end

    App --> Front
    App --> Sim
    App --> Emit
    Front --> Core
    Sim --> Core
    Emit --> Core

    Editor --> Validate
    Lower --> CG
    Lower --> Proj
    Lower --> L4
```

### 3.2 Crate 依赖图

```
verilite-app ──▶ verilite-frontend ──▶ verilite-core
     │                  │
     ├──▶ verilite-sim ─┘
     │
     └──▶ verilite-emit ──▶ verilite-core

verilite-tests ──▶ 全部
tools/check_doc.py ──▶ 仅 Python 标准库
```

**禁止的依赖**（CI 校验）：

- `verilite-core` 依赖 `egui`/`eframe`/`winit`/`verilite-*` 任一内部 crate。
- `verilite-sim` 依赖 `verilite-frontend`。
- `verilite-emit` 依赖 `verilite-sim`/`verilite-frontend`。
- `tools/check_doc.py` 依赖 Rust 工具链。

### 3.3 层次职责与边界

| 层 | 职责 | 不做什么 |
|---|---|---|
| `verilite-core` | 数据模型、图编辑 API、不变量校验、降级、LayoutData、Logic4/LogicVec、`Project` 持久化结构 | 不解析 Verilog、不仿真、不渲染、不导出 Verilog |
| `verilite-sim` | 事件驱动仿真、原语求值、波形历史、诊断汇 | 不读 `CircuitGraph`（只吃 `FlatNetlist`）、不依赖 GUI、不持久化 |
| `verilite-frontend` | Verilog 解析、映射、端口 PortKind 推断、导入校验入口 | 不仿真、不导出、不渲染 |
| `verilite-emit` | `CircuitGraph` → Verilog、端口名与导出顺序规则 | 不仿真、不解析 |
| `verilite-app` | GUI、交互、把用户操作翻译成 core/sim/frontend/emit 调用 | 不实现仿真、不实现图编辑规则 |
| `verilite-tests` | golden、fixture、等价断言、互逆测试 | 不承载产品逻辑 |
| `tools/check_doc.py` | 文档机械校验 | 不构建、不运行 Rust |

### 3.4 核心不变量在架构中的落点

| 不变量（需求 §6.3） | 落点 |
|---|---|
| `CircuitGraph` 是唯一真相 | 所有修改走 `GraphEditor`；`FlatNetlist` 是派生 |
| 导出/降级互逆 | `verilite-emit` 与 `verilite-core::lower` 共享端口名规则（§7.4） |
| 校验入口唯一 | `verilite-core::validate::check(&Project)`，被 `GraphEditor`、`Project::load`、`frontend::import` 共同调用 |
| 激励与结构分离 | `StimulusConfig` 在 `Project` 级；`lower` 时按 `InstancePath` 填入 `FlatNetlist.stimulus` |
| 主时钟唯一 | `GraphEditor` 运行时校验 + `validate` 复检 |
| root 边界恒 Data | `GraphEditor` 拒绝非 Data；`validate` 复检 |
| Submodule 命名连接 | `verilite-emit` 固定 `.port(wire)` 形式 |
| 端口名两套规则 | `§7.7` 规则一/二/三，分别由 `core::naming`、`emit::naming`、`emit::naming` 实现 |

---

## 4. 数据模型

### 4.1 类型总览

| 类型 | 所属 crate | 角色 |
|---|---|---|
| `Logic4` | core | 单 bit 四态值 |
| `LogicVec` | core | 位向量 |
| `Project` | core | 多图容器 + 激励 + 版本 |
| `CircuitGraph` | core | 单张层次化电路 |
| `Node` / `NodeKind` / `PrimitiveParams` | core | 节点与原语参数 |
| `Port` / `Wire` | core | 端口与连线 |
| `LayoutData` | core | 布局附属数据（不参与仿真） |
| `StimulusConfig` / `InstancePath` | core | 激励配置 |
| `FlatNetlist` / `NodeStimulus` | core | 降级产物 |
| `SimEvent` / `Diagnostic` / `DiagCode` | core | 事件与诊断 |
| `PortKind` / `Direction` / `Edge` / `ResetKind` / `ResizeMode` | core | 枚举 |
| `Simulator` / `SimConfig` | sim | 仿真内核 |
| `WaveSlice` | sim | 波形历史视图 |
| `ImportError` / `LowerError` / `EmitError` / `LoadError` | 各自 crate | 错误类型 |

### 4.2 Project 与 CircuitGraph

```rust
// verilite-core/src/project.rs
pub struct Project {
    pub graphs: HashMap<GraphId, CircuitGraph>,
    pub root: GraphId,
    pub stimulus: StimulusConfig,
    pub version: u32,
    pub next_graph_id: u64,
}

pub struct CircuitGraph {
    pub id: GraphId,
    pub name: String,                 // Project 内唯一
    pub nodes: HashMap<NodeId, Node>,
    pub wires: HashMap<WireId, Wire>,
    pub ports: HashMap<PortId, Port>,
    pub layout: LayoutData,
    #[serde(skip)]
    pub name_index: HashMap<String, NodeId>,   // 派生，加载时重建
    pub next_node_id: u64,
    pub next_wire_id: u64,
    pub next_port_id: u64,
}
```

**约束**：

- `NodeId`、`WireId`、`PortId`、`GraphId` 均为 `u64`，单调递增、永不复用（FR-CG-11）。
- `name_index` 是派生索引，不序列化；加载后由 `rebuild_name_index` 重建。
- `CircuitGraph.name` Project 内唯一（FR-CG-14）。
- `Node.name` 同图内唯一（FR-CG-11）。

### 4.3 Node / Port / Wire

```rust
pub struct Node {
    pub kind: NodeKind,
    pub name: String,
    pub ports: SmallVec<[PortId; 8]>,
    pub params: PrimitiveParams,
}

pub struct Port {
    pub node: NodeId,
    pub name: String,          // 节点端口名（Add.in0 等），见 §7.7 规则一
    pub direction: Direction,  // In / Out
    pub width: u32,
    pub kind: PortKind,        // Data / Clock / Reset / Enable
}

pub struct Wire {
    pub from: (NodeId, PortId),
    pub to: (NodeId, PortId),
    pub width: u32,
}
```

### 4.4 NodeKind 与 PrimitiveParams

```rust
pub enum NodeKind {
    Input, Output, Const, Clock, Reset, Enable,
    Dff, Bram, Dsp,
    Lut,
    Add, Sub, And, Or, Xor, Not, LogicNot, Mux, Slice, Concat, Resize,
    Mul, Shl, Shr, Eq, Neq, Lt, Le, Gt, Ge,
    Submodule(SubmoduleRef),
}

pub struct SubmoduleRef { pub graph: GraphId }

pub enum PrimitiveParams {
    None,
    Const(LogicVec),
    Lut { n_inputs: u8, table: Vec<Logic4> },   // 2 ≤ n ≤ 6
    Dff {
        edge: Edge,
        reset: ResetKind,
        enable: bool,
        init: LogicVec,                        // OQ-35
        reset_value: Option<LogicVec>,         // OQ-35；归一化：== init ⇒ None
    },
    Boundary { port_kind: PortKind },          // 所有层级 Input/Output 均携带（OQ-82）
    Slice { msb: u32, lsb: u32 },
    Concat { widths: SmallVec<[u32; 8]> },
    Resize { target_width: u32, mode: ResizeMode },
    Bram { depth: usize, width: u32 },
    Dsp { width: u32 },
}
```

**关键约束**：

- 激励参数（`period_cycles`、`primary`、`active_low`、`value`）**不在** `PrimitiveParams`，在 `StimulusConfig`（OQ-17）。
- `Boundary{port_kind}` 是唯一载体：所有层级 Input/Output 都携带；子图默认 Data、可配置；root 强制 Data（OQ-82）。
- `Dff.reset_value` 归一化：`Some(v)` 且 `v == init` 时归一化为 `None`（OQ-42）。
- `Dff.init` 与 `reset_value` 位宽必须等于 DFF 数据位宽。

### 4.5 StimulusConfig 与 InstancePath

```rust
pub struct StimulusConfig {
    pub clock: HashMap<InstancePath, ClockStimulus>,
    pub reset: HashMap<InstancePath, ResetStimulus>,
    pub enable: HashMap<InstancePath, EnableStimulus>,
    pub inputs: HashMap<InstancePath, LogicVec>,
    pub removed_instance_keys: Vec<RemovedInstanceKey>,   // OQ-44/OQ-50
}

pub struct InstancePath(pub Vec<String>);   // 顶层 [name]；子图 [outer, inner]

pub struct ClockStimulus { pub period_cycles: u64, pub primary: bool, pub running: bool }
pub struct ResetStimulus { pub active_low: bool, pub value: Logic4 }   // 默认 active_low ? 1 : 0
pub struct EnableStimulus { pub value: Logic4 }                         // 默认 1

pub struct RemovedInstanceKey {
    pub path: InstancePath,
    pub graph: GraphId,
}
```

**约束**：

- 键为 `InstancePath`，按实例独立（OQ-29）。
- `RemovedInstanceKey` 无时间戳；加载时对无匹配实例的条目立即诊断（OQ-50）。
- 同一子图被父图实例化两次时，两个 `InstancePath` 各自独立激励（SC-10）。

### 4.6 FlatNetlist

```rust
// verilite-core/src/netlist.rs
pub struct FlatNetlist {
    pub nodes: HashMap<FlatNodeId, FlatNode>,
    pub signals: HashMap<SignalId, Signal>,
    pub drivers: HashMap<SignalId, Vec<FlatNodeId>>,   // 多驱动
    pub instance_paths: HashMap<FlatNodeId, InstancePath>,
    pub stimulus: HashMap<InstancePath, NodeStimulus>, // OQ-33
}

pub enum NodeStimulus {
    Clock { period_cycles: u64, primary: bool, running: bool },
    Reset { active_low: bool, value: Logic4 },
    Enable { value: Logic4 },
    Input(LogicVec),
}

pub struct Signal { pub width: u32 }
```

**约束**：

- `FlatNetlist` 是仿真内核唯一输入。
- 降级时解析 `Project.stimulus` 按 `InstancePath` 填入；已删除实例键不填入，除非重新实例化匹配（FR-SIM-12）。
- `FlatNodeId` / `SignalId` 是降级时分配的 `u32`，与 `NodeId` 不同域。

### 4.7 SimEvent 与 Diagnostic

```rust
pub struct SimEvent {
    pub time: u64,                 // tick
    pub cycle: Option<u64>,        // 主时钟周期；无主时钟为 None
    pub delta: u32,
    pub phase: Phase,              // Rising / Falling
    pub signal: SignalId,
    pub old: LogicVec,
    pub new: LogicVec,
    pub kind: EventKind,           // SignalChange / ClockEdge / ResetAssert / ResetRelease
    pub path: Option<InstancePath>,
}

pub struct Diagnostic {
    pub severity: Severity,        // Error / Warning / Info
    pub code: DiagCode,
    pub message: String,
    pub source: Option<SourceLoc>,
    pub path: Option<InstancePath>,
}

pub enum DiagCode {
    ParseError, MultiDriver, DeltaLimit, UnknownPortKind,
    UnsupportedSyntax, WidthMismatch, VersionMismatch,
    LutXTableUnsupported, SubgraphReferenced, PrimaryClockConflict,
    StimulusKeyOrphaned, SourceNodeNotRoot, DffParamsInvalid,
    ClockBoundaryUnconnected, ParamInvalid, Other,
}
```

### 4.8 LayoutData

```rust
pub struct LayoutData {
    pub positions: HashMap<NodeId, [f32; 2]>,   // 节点位置
    pub collapsed: HashSet<NodeId>,             // 折叠状态
    pub viewport: Viewport,                     // { center: [f32; 2], scale: f32 }
    pub bookmarks: Vec<Bookmark>,               // { name, node, viewport }
}
```

**约束**：`LayoutData` 不参与仿真语义；`Node` 不含位置字段（FR-CG-04）。

### 4.9 类型关系图

```mermaid
classDiagram
    Project "1" --> "N" CircuitGraph
    Project --> StimulusConfig
    CircuitGraph --> Node
    CircuitGraph --> Port
    CircuitGraph --> Wire
    CircuitGraph --> LayoutData
    Node --> PrimitiveParams
    Node --> NodeKind
    NodeKind --> SubmoduleRef
    SubmoduleRef --> CircuitGraph : graph
    StimulusConfig --> InstancePath
    StimulusConfig --> RemovedInstanceKey
    FlatNetlist --> FlatNode
    FlatNetlist --> Signal
    FlatNetlist --> NodeStimulus
    FlatNetlist --> InstancePath
    FlatNode ..> NodeKind : 源自
```

---

## 5. 数据流图

### 5.1 总览

```mermaid
flowchart LR
    V["Verilog 源"] -->|解析| FE["verilite-frontend"]
    FE -->|映射| CG["CircuitGraph"]
    CG -->|编辑| EDIT["GraphEditor"]
    EDIT -->|校验| VAL["validate"]
    VAL -->|通过| CG
    VAL -->|失败| DIAG["Diagnostic"]
    CG -->|降级| LOWER["lower_to_flat"]
    LOWER -->|FlatNetlist| SIM["Simulator"]
    SIM -->|SimEvent / 状态查询| GUI["egui"]
    CG -->|导出| EMIT["verilite-emit"]
    EMIT -->|Verilog| OUT["结构化 Verilog"]
    CG <-->|保存/加载| JSON["Project JSON"]
    SIM -->|波形历史| GUI
```

### 5.2 导入路径（Verilog → CircuitGraph）

```mermaid
sequenceDiagram
    participant U as 用户
    participant App as verilite-app
    participant FE as verilite-frontend
    participant P as Parser
    participant M as Mapper
    participant V as validate
    participant Core as CircuitGraph

    U->>App: 打开 .v
    App->>FE: import(path)
    FE->>P: parse(source) → AST
    P-->>FE: AST / ParseError
    FE->>M: elaborate(AST) → Project
    M->>M: 单模块即 root；多模块顶层为 root
    M->>M: 识别 root 端口名 → Clock/Reset/Enable
    M->>M: 子模块端口按用法推断 PortKind
    M->>M: DFF 归一化；Resize 插入
    M-->>FE: Project
    FE->>V: check(&Project)
    V-->>FE: Ok / Vec<Diagnostic>
    alt Ok
        FE-->>App: Project
        App->>Core: 设置根图与当前视图
    else 失败
        FE-->>App: ImportError { diagnostics }
        App->>App: 诊断面板展示
    end
```

**关键决策**：

- 导入**必须**经过 `validate`；未通过不改动当前 `Project`（FR-VF-01）。
- 单模块 `.v` 导入时该模块即 root；root 尚无 primary Clock 时，第一个被识别的 Clock 置 `primary = true`，按模块端口声明顺序（OQ-52、OQ-61）。
- 子模块端口 PortKind 由用法推断（FR-VF-11）：出现在 `always` 敏感列表 → Clock；出现在复位条件 → Reset；出现在使能条件 → Enable；否则 Data；不可唯一推断时导入报 `ParamInvalid`。

### 5.3 拼接编辑路径（画布 → CircuitGraph）

```mermaid
sequenceDiagram
    participant U as 用户
    participant App as verilite-app
    participant E as GraphEditor
    participant V as validate
    participant CG as CircuitGraph

    U->>App: 拖入节点 / 连线 / 改参数 / 改名 / 删除
    App->>E: 调用对应方法
    E->>E: 构造 Command（携带 undo 数据）
    E->>V: check_incremental(&CG, &change)
    alt 通过
        V-->>E: Ok
        E->>CG: apply(change)
        E->>E: push Command（100 步环形）
        E-->>App: Ok
    else 失败
        V-->>E: Err(Diagnostic)
        E-->>App: Err
        App->>App: 高亮/诊断
    end
```

**关键决策**：

- 所有 GUI 修改走 `GraphEditor`（FR-CG-02）。
- 校验入口与 `validate` 同一套；`check_incremental` 是同一规则对单次变更的快速路径，不替代全量校验。
- 撤销/重做基于 Command 逆操作；`Command` 携带被删除对象的完整快照（含 `NodeId`/`WireId`/`PortId`、`LayoutData` 条目、`StimulusConfig` 键），保证「严格等价」（FR-CG-07、§9.2.2）。

### 5.4 仿真路径

```mermaid
sequenceDiagram
    participant App as verilite-app
    participant Lower as lower_to_flat
    participant Sim as Simulator
    participant GUI as egui

    App->>Lower: (&Project, root)
    Lower-->>App: FlatNetlist / LowerError
    alt 成功
        App->>Sim: Simulator::new(netlist, config)
        loop 每帧或用户操作
            App->>Sim: step_cycle() / step_event() / step_delta()
            Sim-->>App: StepOutcome { events, diagnostics }
            App->>Sim: query_signal(id) / query_waveform(id)
            Sim-->>App: LogicVec / WaveSlice
            App->>GUI: 绘制连线颜色、节点状态、波形
        end
    else 失败
        App->>App: 诊断面板
    end
```

**关键决策**：

- 降级成功但 Clock 边界未连接时，发 `ClockBoundaryUnconnected` Warning，该实例时序逻辑不推进，其余部分正常仿真（OQ-59）。
- 无主时钟图：`step_cycle` 返回错误；用 `step_event`/`step_delta` 推进（FR-SIM-05）。
- `rebuild` 失败保留旧网表（FR-SIM-11）。

### 5.5 导出路径（CircuitGraph → Verilog）

```mermaid
sequenceDiagram
    participant App as verilite-app
    participant Emit as verilite-emit
    participant N as naming
    participant M as Mapper
    participant FS as 文件系统

    App->>Emit: emit(&Project, graph_id)
    Emit->>N: 端口名规则二/三 + 导出顺序
    N-->>Emit: 端口名映射
    Emit->>M: 逐 NodeKind 映射（§4.6.10）
    alt 全部可推断且导入能力已交付
        M-->>Emit: Verilog 文本
        Emit-->>App: Ok
        App->>FS: 写入 .v
    else 不可推断 PortKind / Enable 边界导入未交付
        M-->>Emit: Err(EmitError::ParamInvalid)
        Emit-->>App: Err
        App->>App: 诊断面板
    end
```

**关键决策**：

- 导出器不合并/优化节点（§4.6.8、§4.6.10）。
- Submodule 一律命名连接 `.port(wire)`（OQ-72）。
- 源节点导出名固定；边界模块端口名 = `Node.name`（OQ-54、OQ-67）。
- 导出顺序三槽位（OQ-75）：源节点 → 非 Data 边界（Clock→Reset→Enable，NodeId 升序）→ Data 边界（NodeId 升序）。
- 不可推断 PortKind 或 Enable 边界导入未交付时报 `ParamInvalid`（OQ-70、OQ-83）。
- Async-Reset Dff 不在 FR-CG-06 互逆范围：导出可读，回读报错（OQ-83）。

### 5.6 保存/加载路径

```mermaid
sequenceDiagram
    participant App as verilite-app
    participant FS as 文件系统
    participant P as Project
    participant V as validate

    App->>P: to_json(&self)
    P-->>App: String
    App->>FS: 写入 .verilite.json

    App->>FS: 读取 .verilite.json
    FS-->>App: String
    App->>P: from_json(&str) → Result<Project, LoadError>
    P->>P: 检查 version
    alt 版本不匹配
        P-->>App: Err(VersionMismatch)
    else 版本匹配
        P->>P: 重建 name_index
        P->>V: check(&Project)
        alt 校验通过
            V-->>P: Ok
            P-->>App: Project
        else 校验失败
            V-->>P: Vec<Diagnostic>
            P-->>App: Err(InvalidProject { diagnostics })
        end
    end
```

**关键决策**：

- 加载后执行与编辑 API 同一套不变量校验（OQ-58）。
- `version` 不匹配 P0 行为 = 拒绝加载 + `VersionMismatch`（迁移留阶段 3）。
- `name_index` 不序列化，加载时重建。

### 5.7 rebuild 路径

```mermaid
sequenceDiagram
    participant U as 用户
    participant App as verilite-app
    participant E as GraphEditor
    participant L as lower_to_flat
    participant S as Simulator

    U->>App: 修改图（仿真运行中）
    App->>E: 调用编辑
    E-->>App: Ok（图已改）
    App->>App: 标记 pending，暂停仿真
    U->>App: 点击「应用修改」
    App->>L: (&Project, root)
    alt 降级成功
        L-->>App: FlatNetlist
        App->>S: rebuild(&FlatNetlist)
        S->>S: 按 InstancePath + Node 名匹配旧状态
        S-->>App: Ok
        App->>App: 清除 pending，恢复运行
    else 降级失败
        L-->>App: LowerError
        App->>App: 保留旧网表，诊断面板报错
    end
```

**关键决策**：

- 匹配键：`InstancePath`（实例路径 + 节点名）。
- 匹配上的 DFF 保留状态；匹配不上初始化为 X；运算/LUT/Const 保持参数；Input 保留待生效值；Clock/Reset/Enable 从 `StimulusConfig` 按 `InstancePath` 恢复（§4.6.2）。
- 波形历史 P0 清空并标记断点。
- 撤销不回滚仿真时间。

---

## 6. 接口设计

### 6.1 公共 API 概览

| crate | 公共模块 | 主要类型/函数 |
|---|---|---|
| `verilite-core` | `logic`、`graph`、`project`、`editor`、`validate`、`netlist`、`stimulus`、`layout`、`diag`、`naming` | `Logic4`、`LogicVec`、`CircuitGraph`、`Project`、`GraphEditor`、`validate::check`、`FlatNetlist`、`lower_to_flat`、`InstancePath`、`LayoutData`、`Diagnostic`、`naming` |
| `verilite-sim` | `sim`、`eval`、`schedule`、`history` | `Simulator`、`SimConfig`、`StepOutcome`、`WaveSlice` |
| `verilite-frontend` | `parse`、`elaborate`、`infer` | `import`、`ImportError` |
| `verilite-emit` | `emit`、`naming` | `emit`、`EmitError` |
| `verilite-app` | `app`、`ui`、`bridge` | `VeriliteApp`、`SimHandle`、`EditorHandle` |
| `tools/check_doc.py` | — | CLI |

### 6.2 `verilite-core`

#### 6.2.1 图编辑 API（`GraphEditor`）

```rust
pub struct GraphEditor<'a> {
    project: &'a mut Project,
    history: &'a mut CommandHistory,
}

impl<'a> GraphEditor<'a> {
    // 节点
    pub fn add_node(&mut self, graph: GraphId, kind: NodeKind, name: &str, params: PrimitiveParams) -> Result<NodeId, EditError>;
    pub fn remove_node(&mut self, graph: GraphId, id: NodeId) -> Result<(), EditError>;
    pub fn rename_node(&mut self, graph: GraphId, id: NodeId, new_name: &str) -> Result<(), EditError>;
    pub fn set_params(&mut self, graph: GraphId, id: NodeId, params: PrimitiveParams) -> Result<(), EditError>;
    pub fn move_node(&mut self, graph: GraphId, id: NodeId, pos: [f32; 2]) -> Result<(), EditError>;

    // 连线
    pub fn connect(&mut self, graph: GraphId, from: (NodeId, PortId), to: (NodeId, PortId)) -> Result<WireId, EditError>;
    pub fn disconnect(&mut self, graph: GraphId, wire: WireId) -> Result<(), EditError>;

    // 子图
    pub fn create_subgraph(&mut self, name: &str) -> Result<GraphId, EditError>;
    pub fn delete_subgraph(&mut self, graph: GraphId) -> Result<(), EditError>;
    pub fn instantiate_submodule(&mut self, parent: GraphId, child: GraphId, name: &str) -> Result<NodeId, EditError>;

    // 激励（走 Project 级）
    pub fn set_clock(&mut self, path: InstancePath, s: ClockStimulus) -> Result<(), EditError>;
    pub fn set_reset(&mut self, path: InstancePath, s: ResetStimulus) -> Result<(), EditError>;
    pub fn set_enable(&mut self, path: InstancePath, s: EnableStimulus) -> Result<(), EditError>;
    pub fn set_input(&mut self, path: InstancePath, value: LogicVec) -> Result<(), EditError>;

    // 撤销/重做
    pub fn undo(&mut self) -> Result<(), EditError>;
    pub fn redo(&mut self) -> Result<(), EditError>;
    pub fn can_undo(&self) -> bool;
    pub fn can_redo(&self) -> bool;

    // 提交（用户点击「应用修改」时）
    pub fn commit(&mut self) -> Result<(), EditError>;
}
```

**语义**：

- 每个方法先构造 `Command`，调用 `validate::check_incremental`；通过后 `apply` 并 `push` 到 history；失败返回 `EditError::Diagnostic(Diagnostic)`，不改状态。
- `rename_node` 触发 `StimulusConfig` 键迁移（FR-CG-16）；Submodule 改名是前缀递归迁移。
- `remove_node` 触发级联删除（端口、连线、LayoutData、name_index、`removed_instance_keys` 条目）。
- `remove_node` 对 Submodule 实例不删子图（OQ-15）。
- `set_params` 对 `Dff` 执行归一化规则；不合法报 `DffParamsInvalid`。
- `add_node` 对 `Clock/Reset/Enable` 在子图报 `SourceNodeNotRoot`；对 root 第二个 primary 报 `PrimaryClockConflict`。
- `add_node` 对 root 边界非 Data 或保留名报 `ParamInvalid`。
- `commit` 把 pending 状态标记清除，触发 GUI 显示「已应用」。

#### 6.2.2 不变量校验（`validate`）

```rust
pub mod validate {
    pub fn check(project: &Project) -> Result<(), Vec<Diagnostic>>;
    pub fn check_incremental(project: &Project, change: &Change) -> Result<(), Diagnostic>;
    pub fn check_root_boundary(project: &Project, graph: GraphId, node: &Node) -> Result<(), Diagnostic>;
    pub fn check_submodule_port(project: &Project, parent: GraphId, node: &Node) -> Result<(), Diagnostic>;
}
```

**校验项**（与需求 FR-CG-11/12/15、FR-PRJ-01 对应）：

| 校验项 | 拒绝时的 `DiagCode` |
|---|---|
| 源节点位置（Clock/Reset/Enable 只在 root） | `SourceNodeNotRoot` |
| root primary 唯一 | `PrimaryClockConflict` |
| root 边界 `port_kind` 必须为 Data | `ParamInvalid` |
| root 边界名不得使用保留名集 | `ParamInvalid` |
| Submodule 端口 PortKind 与子图边界一致 | `ParamInvalid` |
| DFF 参数归一化/位宽 | `DffParamsInvalid` |
| `next_*_id` 单调递增 | `Other` |
| `name` 图内唯一、`CircuitGraph.name` Project 内唯一 | `Other` |
| `InstancePath` 与 `StimulusConfig` 一致性 | `StimulusKeyOrphaned`（Info，不拒绝） |

#### 6.2.3 降级（`lower_to_flat`）

```rust
pub fn lower_to_flat(project: &Project, root: GraphId) -> Result<FlatNetlist, LowerError>;

pub enum LowerError {
    UnknownGraph(GraphId),
    CycleDetected(Vec<GraphId>),
    ClockBoundaryUnconnected { path: InstancePath },   // 降级成功但带 Warning
    InvalidGraph(Diagnostic),
}
```

**语义**：

- 深度优先展开 `CircuitGraph`，每层生成 `FlatNode`、`Signal`、`drivers`。
- 解析 `Project.stimulus` 按 `InstancePath` 填入 `FlatNetlist.stimulus`；`removed_instance_keys` 中无匹配实例的条目不填入。
- Clock 边界未连接：降级成功，`ClockBoundaryUnconnected` Warning 由 app 层转为 `Diagnostic`；该实例时序逻辑在 sim 层按「clk 恒 Z→X，DFF 保持」处理。
- 层次中出现环：`CycleDetected`。

#### 6.2.4 `Project` 加载/保存

```rust
impl Project {
    pub fn to_json(&self) -> Result<String, serde_json::Error>;
    pub fn from_json(s: &str) -> Result<Project, LoadError>;
    pub fn current_version() -> u32;
}

pub enum LoadError {
    Json(serde_json::Error),
    VersionMismatch { found: u32, expected: u32 },
    InvalidProject(Vec<Diagnostic>),
}
```

#### 6.2.5 端口命名（`naming`）

```rust
pub mod naming {
    // 节点端口名（规则一）
    pub fn node_port_name(kind: NodeKind, direction: Direction, index: u8) -> String;

    // root 源节点模块端口名（规则二）
    pub fn root_source_port_name(node: &Node, nth: u32) -> String;

    // 边界模块端口名（规则三）
    pub fn boundary_port_name(node: &Node) -> &str;

    // 保留名校验
    pub fn is_reserved(name: &str) -> bool;

    // 导出顺序
    pub fn emission_order(project: &Project, graph: GraphId) -> Vec<NodeId>;
}
```

### 6.3 `verilite-sim`

```rust
pub struct SimConfig {
    pub delta_limit: u32,        // 默认 1000
    pub history_capacity: usize, // 默认 10000 每信号
}

pub struct Simulator { /* ... */ }

impl Simulator {
    pub fn new(netlist: FlatNetlist, config: SimConfig) -> Result<Self, SimInitError>;
    pub fn rebuild(&mut self, netlist: FlatNetlist) -> Result<(), RebuildError>;

    pub fn step_event(&mut self) -> StepOutcome;
    pub fn step_delta(&mut self) -> StepOutcome;
    pub fn step_cycle(&mut self) -> Result<StepOutcome, StepError>;  // 无主时钟时 Err

    pub fn query_signal(&self, id: SignalId) -> &LogicVec;
    pub fn query_waveform(&self, id: SignalId) -> WaveSlice<'_>;
    pub fn drain_events(&mut self) -> Vec<SimEvent>;
    pub fn drain_diagnostics(&mut self) -> Vec<Diagnostic>;

    pub fn has_primary_clock(&self) -> bool;
    pub fn time(&self) -> TimeCursor;
}

pub struct StepOutcome {
    pub events: Vec<SimEvent>,
    pub diagnostics: Vec<Diagnostic>,
}

pub enum StepError {
    NoPrimaryClock,
    DeltaLimitExceeded { tick: u64 },
}

pub struct TimeCursor {
    pub tick: u64,
    pub cycle: Option<u64>,
    pub phase: Phase,
    pub delta: u32,
}

pub struct WaveSlice<'a> {
    pub changes: &'a [(u64, LogicVec)],  // (tick, value)
}
```

**语义**：

- `step_event`：推进一个事件（无论哪个 tick）。
- `step_delta`：在当前 tick 内推进一个 delta。
- `step_cycle`：推进一个主时钟周期（2 tick）；无主时钟时 `Err(NoPrimaryClock)`。
- `rebuild`：按 `InstancePath` + Node 名匹配旧状态；失败保留旧网表。
- `history_capacity`：每信号最近 N 变化点（FR-SIM-06）。

### 6.4 `verilite-frontend`

```rust
pub fn import(path: &Path) -> Result<Project, ImportError>;

pub enum ImportError {
    Io(std::io::Error),
    Parse(Vec<Diagnostic>),
    Elaborate(Vec<Diagnostic>),
    Validate(Vec<Diagnostic>),
}

pub mod infer {
    // 子模块端口 PortKind 推断
    pub fn infer_submodule_ports(ast: &Ast) -> Vec<InferredPort>;
    pub fn infer_root_ports(ast: &Ast) -> Vec<InferredPort>;
}
```

**语义**：

- `import` 是导入的唯一入口；内部调用 `validate::check`，失败返回 `ImportError::Validate`。
- 单模块 `.v` 导入时该模块即 root。
- `infer_root_ports` 按名约定识别 Clock/Reset/Enable；root 尚无 primary 时按声明顺序置第一个 Clock 为 primary。
- `infer_submodule_ports` 按用法推断；不可唯一推断时产出 `ParamInvalid` 诊断。

### 6.5 `verilite-emit`

```rust
pub fn emit(project: &Project, graph: GraphId) -> Result<String, EmitError>;

pub enum EmitError {
    UnknownGraph(GraphId),
    ParamInvalid { node: NodeId, reason: String },
    EnableBoundaryUnsupported { path: InstancePath },
    LutXTableUnsupported { node: NodeId },
}
```

**语义**：

- 逐 NodeKind 按 §4.6.10 映射。
- 端口名规则二/三；导出顺序三槽位（OQ-75）。
- 不可推断 PortKind 报 `ParamInvalid`；Enable 边界导入未交付报 `EnableBoundaryUnsupported`。
- Async-Reset Dff 导出可读，回读报错；不在 FR-CG-06 互斥范围。

### 6.6 `verilite-app` 与内核交互契约

```rust
// app 侧的统一句柄，隔离 GUI 与内核
pub struct SimHandle {
    sim: Simulator,
    last_step: Option<StepOutcome>,
}

impl SimHandle {
    pub fn step_cycle(&mut self) -> Result<(), StepError>;
    pub fn step_event(&mut self) -> ();
    pub fn step_delta(&mut self) -> ();
    pub fn query_signal(&self, id: SignalId) -> &LogicVec;
    pub fn query_waveform(&self, id: SignalId) -> WaveSlice<'_>;
    pub fn take_events(&mut self) -> Vec<SimEvent>;
    pub fn take_diagnostics(&mut self) -> Vec<Diagnostic>;
    pub fn rebuild(&mut self, netlist: FlatNetlist) -> Result<(), RebuildError>;
}

pub struct EditorHandle {
    project: Project,
    history: CommandHistory,
    pending: bool,   // 图已改、网表未改
}

impl EditorHandle {
    pub fn editor(&mut self) -> GraphEditor<'_>;
    pub fn take_pending(&mut self) -> bool;
    pub fn apply(&mut self) -> Result<FlatNetlist, ApplyError>;
    pub fn discard(&mut self) -> ();
}
```

**约束**：

- GUI 只通过 `SimHandle`/`EditorHandle` 与内核交互。
- `SimHandle` 不暴露 `Simulator` 内部结构。
- `EditorHandle::apply` 调用 `lower_to_flat` 与 `SimHandle::rebuild`；失败保留旧网表与 `pending`。

### 6.7 错误类型与 `DiagCode` 映射

| 错误类型 | 触发点 | `DiagCode` |
|---|---|---|
| `EditError::Diagnostic` | 编辑 API 校验失败 | 携带原 `DiagCode` |
| `ImportError::Parse` | Verilog 解析失败 | `ParseError`、`UnsupportedSyntax` |
| `ImportError::Elaborate` | 展开失败 | `Other` |
| `ImportError::Validate` | 校验失败 | 携带原 `DiagCode` |
| `LowerError::InvalidGraph` | 降级校验失败 | 携带原 `DiagCode` |
| `EmitError::ParamInvalid` | 导出时 PortKind 不可推断 | `ParamInvalid` |
| `EmitError::EnableBoundaryUnsupported` | Enable 边界导入未交付 | `ParamInvalid` |
| `EmitError::LutXTableUnsupported` | Lut 表含 X | `LutXTableUnsupported` |
| `LoadError::VersionMismatch` | 项目版本不匹配 | `VersionMismatch` |
| `RebuildError` | rebuild 失败 | `Other` / 携带原诊断 |
| `StepError::NoPrimaryClock` | 无主时钟调 `step_cycle` | `Other`（GUI 提示） |
| `StepError::DeltaLimitExceeded` | delta 超限 | `DeltaLimit` |

### 6.8 Traits

```rust
// verilite-core::netlist
pub trait Primitive {
    fn eval(&self, inputs: &[LogicVec]) -> Vec<LogicVec>;
    fn port_kinds(&self) -> (Vec<PortKind>, Vec<PortKind>);
}

// verilite-sim::eval
pub trait Evaluator {
    fn eval_node(&self, node: &FlatNode, inputs: &[LogicVec]) -> Vec<LogicVec>;
}

// verilite-core::editor
pub trait Command {
    fn apply(&self, project: &mut Project);
    fn undo(&self, project: &mut Project);
    fn changed_ids(&self) -> Vec<EntityRef>;
}
```

**约束**：

- `Primitive` 用于原语求值；新增原语不改调度循环（NFR-07）。
- `Evaluator` 由 `verilite-sim` 实现，`verilite-core` 不依赖 sim。
- `Command` 的 `undo` 必须保证「严格等价」（ID、名称、布局全部恢复）。

---

## 7. 关键子系统设计

### 7.1 图编辑与撤销/重做

**Command 设计**：

```rust
enum Command {
    AddNode { graph, id, node, layout_pos },
    RemoveNode { graph, id, node, layout_pos, removed_wires, removed_ports, removed_keys },
    RenameNode { graph, id, old_name, new_name, migrated_stimulus_keys },
    SetParams { graph, id, old, new },
    MoveNode { graph, id, old_pos, new_pos },
    Connect { graph, wire_id, from, to, width },
    Disconnect { graph, wire_id, from, to, width },
    CreateSubgraph { graph, name },
    DeleteSubgraph { graph, name, removed_keys },
    InstantiateSubmodule { parent, id, node, layout_pos },
    SetStimulus { path, old, new, kind },
}
```

**历史**：100 步环形缓冲（`VecDeque<Command>`，容量 100）。

**严格等价保证**：

- 所有 ID 在 undo 时按原值插回，不重新分配。
- 所有被删除对象（节点、连线、端口、LayoutData 条目、StimulusConfig 键）在 Command 中保存完整快照。
- 名称迁移在 `RenameNode` 的 undo 中反向迁移。

**校验顺序**：

1. 构造 Command（含 undo 数据）。
2. `validate::check_incremental(&project, &change)`。
3. 通过则 `apply` + `push`；失败返回 `EditError::Diagnostic`。

### 7.2 事件驱动仿真内核

**调度器**：

```rust
struct Scheduler {
    // 按 tick 分桶的事件队列
    buckets: BTreeMap<u64, Vec<BucketEvent>>,
    // 主时钟下一沿
    next_clock_edge: Option<(u64, Phase)>,
}

enum BucketEvent {
    SignalChange { delta: u32, signal: SignalId, new: LogicVec },
    StimulusApply { path: InstancePath, value: NodeStimulus },
    ResetAssert,
    ResetRelease,
}
```

**主循环**：

```rust
fn step_event(&mut self) -> StepOutcome {
    let ev = self.scheduler.pop_earliest();
    match ev {
        BucketEvent::SignalChange { delta, signal, new } => {
            self.apply_signal_change(signal, new);
            self.propagate_downstream(signal);
        }
        BucketEvent::StimulusApply { path, value } => {
            self.apply_stimulus(path, value);
        }
        BucketEvent::ResetAssert / ResetRelease => { /* 复位序列 */ }
    }
    self.drain_outcome()
}
```

**delta cycle**：

- 同一 tick 内，`SignalChange` 按 `delta` 升序处理。
- 组合逻辑传播产生的新事件 `delta + 1`。
- `delta` 达到 `delta_limit` 时，返回 `DeltaLimitExceeded`，并保留当前状态供用户检查。

**主时钟推进**：

- `step_cycle` 推进 2 tick；在 tick 边界注入 `ClockEdge`。
- 无主时钟时 `Err(NoPrimaryClock)`。

**波形历史**：

- 每信号维护 `VecDeque<(u64, LogicVec)>`，容量 `history_capacity`。
- `query_waveform` 返回切片视图。

**Clock 边界未连接**：

- 降级时已标记 `ClockBoundaryUnconnected`；sim 层对该实例的 DFF 按「clk 恒 Z→X，DFF 保持」处理，其余部分正常求值。

### 7.3 图→网表降级

**算法**：

```
fn lower(project, root) -> FlatNetlist:
    flat = FlatNetlist::new()
    visited = HashSet<GraphId>      # 防环
    expand(project, root, [], flat, visited)
    fill_stimulus(project, flat)
    return flat

fn expand(project, graph_id, path, flat, visited):
    if graph_id in visited: return CycleDetected
    visited.insert(graph_id)
    graph = project.graphs[graph_id]
    for node in graph.nodes:
        match node.kind:
            Submodule(ref) =>
                instance_path = path + [node.name]
                expand(project, ref.graph, instance_path, flat, visited)
            _ =>
                flat_node = make_flat_node(node, graph, path)
                flat.nodes.insert(flat_node.id, flat_node)
                flat.instance_paths.insert(flat_node.id, path + [node.name])
    for wire in graph.wires:
        from_signal = resolve_signal(graph, wire.from, path)
        to_signal = resolve_signal(graph, wire.to, path)
        connect(flat, from_signal, to_signal, wire.width)
    visited.remove(graph_id)

fn fill_stimulus(project, flat):
    for (path, s) in project.stimulus.clock: 
        if matches_instance(flat, path): flat.stimulus.insert(path, Clock(s))
    # ... 同 reset/enable/inputs
    for key in project.stimulus.removed_instance_keys:
        # 不填入；由 app 层在加载时诊断
```

**关键决策**：

- 子图实例化路径由 `Node.name` 链构成（`SubmoduleRef` 不含 `instance_name`）。
- `FlatNodeId` 是降级时分配的 `u32`，与 `NodeId` 不同域。
- `Signal` 由 Wire 隐式生成；`drivers` 收集多驱动。

### 7.4 端口名与导出

**三套规则**：

| 规则 | 用途 | 实现位置 |
|---|---|---|
| 规则一：节点端口名 | 图等价比较 | `core::naming::node_port_name` |
| 规则二：root 源节点模块端口名 | 导出 Verilog 顶层 `input` | `core::naming::root_source_port_name` + `emit::naming` |
| 规则三：边界模块端口名 | 导出 Verilog 顶层 `input`/`output` | `core::naming::boundary_port_name` + `emit::naming` |

**导出顺序**（OQ-75）：

1. 源节点（仅 root）按规则二：`clk` 第一，其后 `clk_1..clk_n`，再 `rst`/`rst_<n>`，再 `en`/`en_<n>`。
2. 非 Data 边界（仅子图）按 PortKind（Clock→Reset→Enable）再 NodeId 升序。
3. Data 边界按 NodeId 升序。

**不可推断 PortKind 的处理**：

- 导出前检查子图边界 PortKind 是否可由推断算法唯一确定；不确定则 `EmitError::ParamInvalid`。
- Enable 边界导入未交付时 `EmitError::EnableBoundaryUnsupported`。

### 7.5 Verilog 前端与映射

**解析器选型**：

- 结构化 Verilog 子集：`sverilogparse`（OQ-A spike 后定）。
- 若 spike 失败，备选自写最简子集解析（R-02）。

**映射流程**：

```
parse(source) -> Ast
elaborate(Ast) -> Project
    for each module:
        create CircuitGraph
        for each port:
            infer_root_ports / infer_submodule_ports
        for each instance:
            create Submodule node
        for each assign / always:
            map to NodeKind
            insert Resize as needed
validate(&Project) -> Ok / Err
```

**关键决策**：

- 单模块 `.v` 导入时该模块即 root。
- root 端口名识别：`clk`/`clock`/`clk_<n>` → Clock；`rst`/`reset`/`nrst`/`resetn`/`rst_<n>` → Reset；`en`/`enable`/`ce`/`en_<n>` → Enable。
- root 尚无 primary Clock 时，按声明顺序置第一个 Clock 为 primary。
- 子模块端口按用法推断；不可唯一推断时报 `ParamInvalid`。
- DFF 归一化：`reset_value == init` ⇒ `None`。
- Resize 插入：按位宽判 mode（ZeroExtend/Truncate）。

### 7.6 GUI 架构与语义缩放

**分层**：

```mermaid
graph TB
    App[VeriliteApp] --> SimHandle
    App --> EditorHandle
    App --> Canvas[Canvas Widget]
    App --> Wave[Wave Widget]
    App --> Diag[Diag Panel]
    App --> Stim[Stim Panel]
    Canvas --> Snarl[egui-snarl]
    Canvas --> LOD[LOD Controller]
    Wave --> Plot[egui_plot]
```

**LOD 三档**：

| 档位 | 缩放阈值 | 显示内容 |
|---|---|---|
| 远 | scale < 0.4 | 节点轮廓、子模块边界、连线颜色（0/1/X/Z）、活跃路径 |
| 中 | 0.4 ≤ scale < 1.2 | 端口名、位宽、节点类型图标、连线走向 |
| 近 | scale ≥ 1.2 | LUT 真值表、DFF 当前状态、常量值、子模块参数 |

**坐标系统**：

- 世界坐标：`[f32; 2]`，存于 `LayoutData.positions`。
- 屏幕坐标：由 `Viewport { center, scale }` 变换。
- 所有命中测试、拖拽、连线先转世界坐标。

**视口裁剪**：

- 只渲染与视口相交的节点和连线（NFR-03 B1）。
- 文本缓存：端口名/位宽按节点缓存，避免每帧重排。

**关键交互**：

- 拖拽创建节点：调 `GraphEditor::add_node`。
- 连线：调 `GraphEditor::connect`。
- 改名：调 `GraphEditor::rename_node`。
- 删除：调 `GraphEditor::remove_node`。
- 撤销/重做：调 `GraphEditor::undo`/`redo`。
- 单步/运行：调 `SimHandle::step_*`。

### 7.7 已删除实例键与孤图

**语义**：

- 删除实例时，其 `InstancePath` 加入 `removed_instance_keys`（带 GraphId）。
- 重新实例化按 `(InstancePath, GraphId)` 匹配恢复；不匹配不恢复。
- 加载项目时，对无匹配实例的条目立即发 `StimulusKeyOrphaned`（Info）。
- 子图删除时级联清理该图的 `removed_instance_keys` 条目（FR-CG-13）。
- 未实例化子图不提供单独试跑（OQ-51）。

**GUI 呈现**：

- FR-GUI-24 面板列出 `removed_instance_keys`；「恢复」（若当前有匹配实例）/「清理」。
- 无匹配条目标红并附 `StimulusKeyOrphaned` 诊断。

### 7.8 校验入口（编辑/加载/导入同一套）

```mermaid
flowchart LR
    Edit["编辑 API"] --> V["validate::check"]
    Load["Project::from_json"] --> V
    Import["frontend::import"] --> V
    V --> OK["Ok"]
    V --> Err["Vec<Diagnostic>"]
```

**约束**：

- 三个入口调用同一 `check` 函数；不允许各自实现。
- `check_incremental` 是同一规则对单次变更的快速路径，用于编辑 API；它不替代全量 `check`。
- 加载后立即 `check`；失败拒绝加载。
- 导入后立即 `check`；失败拒绝导入。

---

## 8. 并发与线程模型

### 8.1 P0：主线程驱动

- egui 是 immediate mode，主循环每帧调用 `VeriliteApp::update`。
- 仿真由主线程驱动：每帧按用户操作调用 `SimHandle::step_*`。
- 默认每帧最多推进 N 个事件（可配，避免单帧卡顿）。
- 波形历史读取是只读查询，不阻塞。

**优点**：简单、确定、易调试；满足 B2（1000 节点 × 10000 周期 ≤ 1s）在合理实现下可达。

### 8.2 P1：工作线程预留

- 若 B2 实测不达标，把 `Simulator` 移到工作线程。
- 主线程通过 `crossbeam-channel` 发命令（step、query），工作线程回结果。
- 波形历史用 `Arc<RingBuffer>` 共享，读多写少。
- 接口不变，`SimHandle` 内部实现切换。

---

## 9. 错误处理与诊断

### 9.1 分层错误

| 层 | 错误类型 | 处理策略 |
|---|---|---|
| core 图编辑 | `EditError::Diagnostic` | GUI 高亮 + 诊断面板 |
| core 降级 | `LowerError` | app 层转诊断；失败保留旧网表 |
| core 加载 | `LoadError` | 拒绝加载 + 诊断 |
| sim | `StepError` / `RebuildError` | GUI 提示 + 诊断 |
| frontend | `ImportError` | 拒绝导入 + 诊断 |
| emit | `EmitError` | 拒绝导出 + 诊断 |

### 9.2 诊断生命周期

- `Diagnostic` 由各层产生，汇入 `DiagnosticSink`（app 层）。
- 环形缓冲默认 10000 条（NFR-12）；超限丢最旧并计数。
- GUI 诊断面板可点击定位到节点；解析错误可定位到源码行（P1）。
- `StimulusKeyOrphaned` 在加载时产生，Info 级，不阻止加载。

### 9.3 失败恢复

| 场景 | 恢复策略 |
|---|---|
| 编辑校验失败 | 不改状态；诊断面板提示 |
| 导入校验失败 | 不改当前 `Project`；诊断面板提示 |
| 加载校验失败 | 拒绝加载；当前 `Project` 不变 |
| 降级失败 | 保留旧网表；`pending` 保持；诊断面板提示 |
| rebuild 失败 | 保留旧网表；`pending` 保持；诊断面板提示 |
| delta 超限 | 返回 `DeltaLimitExceeded`；暂停仿真；诊断面板提示 |
| 无主时钟调 `step_cycle` | 返回错误；GUI 提示改用 `step_event` |

---

## 10. 持久化

### 10.1 项目文件格式

```json
{
  "version": 1,
  "root": "g_root",
  "next_graph_id": "g_2",
  "graphs": {
    "g_root": { "id": "g_root", "name": "top", "nodes": {...}, "wires": {...}, "ports": {...}, "layout": {...}, "next_node_id": 10, "next_wire_id": 5, "next_port_id": 8 },
    "g_1": { ... }
  },
  "stimulus": {
    "clock": { "[clk]": { "period_cycles": 1, "primary": true, "running": true } },
    "reset": { "[rst]": { "active_low": false, "value": "0" } },
    "enable": { "[en]": { "value": "1" } },
    "inputs": { "[d]": { "width": 4, "bits": [0,1,0,1] } },
    "removed_instance_keys": [ { "path": ["counter"], "graph": "g_1" } ]
  }
}
```

**约束**：

- `version` 字段必须存在；不匹配 P0 拒绝加载。
- `name_index` 不序列化。
- `LayoutData` 完整序列化（位置、折叠、视口、书签）。

### 10.2 版本迁移

- P0：`version` 不匹配 = 拒绝 + `VersionMismatch`。
- P1（阶段 3）：`version` 迁移函数 `migrate_v1_to_v2` 等；迁移后立即 `validate`。

### 10.3 波形导出

- P2：VCD/CSV 导出（FR-PRJ-05）。
- 时间戳与 tick 一致；`cycle` 作为辅助列。

---

## 11. 性能策略

### 11.1 仿真性能

| 目标 | 策略 |
|---|---|
| B2：1000 节点 × 10000 周期 ≤ 1s | 事件驱动 + delta cycle；只求值受影响节点；`FlatNetlist` 用 `Vec` 而非 `HashMap` 索引 |
| delta 上限 | 默认 1000，可配；达上限报错 |
| 波形历史 | 环形缓冲；按变化点存储（FR-SIM-06） |

### 11.2 渲染性能

| 目标 | 策略 |
|---|---|
| B1：1000 节点、2000 连线，帧时间 ≤ 16ms | 视口裁剪；文本缓存；LOD 三档 |
| 缩放/平移 | 世界坐标 → 屏幕坐标变换；命中测试按屏幕像素最小半径 8px |
| 大图 | 节点包围盒预计算；连线用低分段贝塞尔，近距离再细化 |

### 11.3 内存

| 目标 | 策略 |
|---|---|
| B5：B2 运行 10000 周期后 RSS ≤ 500MB | 波形历史环形缓冲；`FlatNetlist` 用紧凑布局；避免每事件分配 |
| 项目加载 ≤ 1s（B3） | JSON 流式解析；`name_index` 按需重建 |

---

## 12. 测试策略

### 12.1 单元测试

| 模块 | 覆盖 |
|---|---|
| `core::logic` | 四态真值表、`LogicVec` 运算 |
| `core::editor` | 增删改、级联删除、改名迁移、撤销/重做 |
| `core::validate` | 全部校验项 |
| `core::lower` | 两层嵌套、Clock 边界、多驱动、`removed_instance_keys` |
| `sim::eval` | 每原语求值 |
| `sim::schedule` | delta cycle、主时钟推进、无主时钟 |
| `frontend::parse` | V1—V5 样例 |
| `frontend::infer` | root/子模块 PortKind 推断 |
| `emit::mapper` | 逐 NodeKind 映射 |

### 12.2 golden 回归

- V1—V5 各一份 Icarus testbench，生成 golden 波形。
- `verilite-tests` 对比 Verilite 仿真波形与 golden。

### 12.3 fixture

- `verilite-tests/fixtures/export_roundtrip/<NodeKind>/`：图等价 fixture（25 kind / distinct 小计 31 份）。
- `verilite-tests/fixtures/export_roundtrip/Lut/`：功能等价 fixture（3 份）。
- 总计 distinct 34 份；磁盘 35 份（`Output/` 为 `Input/` 副本）。
- `verilite-tests/benches/`：B1—B5 基准电路生成脚本 + JSON。

### 12.4 fuzz

- 目标：Verilog 解析器、图编辑 API。
- CI 每 PR 60s；nightly 1h。
- 无 panic（NFR-04）。

### 12.5 CI

- `cargo test`：全部单元测试 + golden 回归 + 互逆测试。
- `cargo deny`：许可证（NFR-11）。
- `python tools/check_doc.py`：文档机械校验（FR-TEST-01）。
- `criterion`：性能基线（B1—B5）。

---

## 13. 阶段交付与里程碑

### 13.1 阶段 0（3.5—4 周）

| 交付 | 内容 |
|---|---|
| core 骨架 | `Logic4`、`LogicVec`、`CircuitGraph`、`Project`、`StimulusConfig`、`LayoutData`、`GraphEditor`、`validate` |
| GUI 骨架 | 积木画布（egui-snarl）、平移缩放、节点渲染、调色板、连线、撤销/重做、保存/加载 |
| 子图 | 新建/删除子图、子图实例化、子图管理面板 |
| 激励 | `StimulusConfig` 面板（按实例路径分组） |
| 校验 | 编辑 API 运行时拒绝子图源节点与 root 边界保留名 |
| 迁移 | 改名迁移（含 Submodule 前缀递归） |
| **FR-TEST-01** | `tools/check_doc.py` 首周交付；CI 强制执行 |

**验收**：拼出 20 种 P0 核心节点、保存/加载、撤销 100 步、子图实例化、多实例独立激励、`check_doc.py` 通过。

### 13.2 阶段 1a（3—4 周）

| 交付 | 内容 |
|---|---|
| sim 内核 | `Simulator`、事件驱动、delta cycle、原语求值、波形历史 |
| 降级 | `lower_to_flat` |
| 仿真 GUI | 连线着色、波形视图、诊断面板、控制栏、激励面板 |
| rebuild | pending 状态、应用修改、状态延续 |
| 无主时钟 | `step_event`/`step_delta` |
| 已删除实例键 | 面板、恢复/清理、加载诊断 |

**验收**：计数器仿真、波形正确、rebuild、多实例独立、Clock 边界实例级降效。

### 13.3 阶段 1b（1—1.5 周）

| 交付 | 内容 |
|---|---|
| P1 运算节点 | Mul/Shl/Shr/Eq/Neq/Lt/Le/Gt/Ge 仿真与渲染 |

### 13.4 阶段 2（3—4 周）

| 交付 | 内容 |
|---|---|
| frontend | Verilog 解析、展开、映射、推断、导入校验 |
| 自动布局 | 导入后按拓扑分层 |
| 层次导航 | 双击进入子图、面包屑返回 |
| 封装子模块 | 选中节点组 → 生成子图 |

**验收**：V1—V5 渲染仿真、root 时钟源识别、子模块端口推断、单模块导入为 root。

### 13.5 阶段 3（4—6 周）

| 交付 | 内容 |
|---|---|
| emit | 逐 NodeKind 映射、端口名规则、导出顺序 |
| 互逆测试 | 25 kind 图等价 + 1 kind Lut 功能等价 |
| 版本迁移 | v1 → 当前 |

### 13.6 阶段 4（持续）

| 交付 | 内容 |
|---|---|
| BRAM/DSP 桩 | 行为级 |
| 小地图 | 全局缩略图 |
| 激励序列 | 向量文件加载 |
| 波形导出 | VCD/CSV |

---

## 14. 风险与缓解

| 编号 | 风险 | 影响 | 缓解 | 阶段 |
|---|---|---|---|---|
| R-01 | `egui-snarl` 缩放/交互冲突 | 画布体验 | 阶段 0 前 0.5 周 spike；必要时外层自定义视口变换 | 0 |
| R-02 | `sverilogparse` 对 `always` 支持不足 | FR-VF-02 | 阶段 2 前 0.5 周 spike；备选自写最简子集解析 | 2 |
| R-03 | 四态 X / 位宽回传与 Icarus 不一致 | 结果争议 | 严格 IEEE 1364；4.6.4 文档化；golden 对照 | 1a |
| R-04 | 降级后实例路径错位 | 回显错位 | FR-SIM-12 单测 + golden | 1a |
| R-05 | 大规模图渲染卡顿 | 交互 | 阶段 0 视口裁剪；阶段 1 文本缓存 | 0/1a |
| R-06 | 导出互逆失败 | FR-CG-06 | 4.6.10 映射表；逐 NodeKind 互逆测试；Resize 两 mode 统一；root 源节点导出名固定；命名连接；不可推断报错；Enable 边界导入未交付报错 | 3 |
| R-07 | PortKind 回读推断漂移 | FR-CG-06 | 4.6.11 推断算法 + 导出器义务；fixture 覆盖 Clock 边界；root 边界恒 Data | 2/3 |

---

## 15. 开放设计点（阶段推进中决定）

| 编号 | 问题 | 当前倾向 | 决策期限 |
|---|---|---|---|
| D-01 | 波形库最终选型 | `egui_plot` 阶梯线 | 阶段 1a 开工前 |
| D-02 | `sverilogparse` 是否满足需求 | 阶段 2 前 spike 决定；备选自写 | 阶段 2 开工前 |
| D-03 | 仿真线程模型 | P0 主线程；P1 工作线程 | 阶段 1a 结束前评估 B2 |
| D-04 | LOD 阈值 | 远 < 0.4，近 ≥ 1.2 | 阶段 1a 调优 |
| D-05 | 波形历史容量 | 默认 10000 每信号 | 阶段 1a 结束前评估 B5 |
| D-06 | 项目文件 JSON 是否压缩 | P0 不压缩；P2 评估 | 阶段 4 |
| D-07 | 行为级 Verilog 范围 | 阶段 3 再评估 | 阶段 3 开工前 |

---

**一句话总结**：本设计文档把需求文档 v0.5.11 的 71 条 FR 与 13 条 NFR 落到 7 个 crate、4.2 的数据模型、6 条数据流、6 组接口与 8 个关键子系统上；核心决策是「`CircuitGraph` 单一真相 + `FlatNetlist` 派生 + 校验入口唯一 + 导出/降级共享端口名规则 + 事件驱动仿真内核零 GUI 依赖」；阶段 0 首周交付 `check_doc.py`，阶段 0—3 合计 14.5—19.5 周。