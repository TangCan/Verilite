# Verilite 设计文档

**版本**：v0.2（与需求文档 v0.5.12 配套）
**状态**：架构基线。对应阶段 0—3 的可实施设计。
**上游依据**：`docs/001_requirement.md` v0.5.12；`docs/CHANGELOG.md`。

---

## 1. 概览

### 1.1 文档目的

本文档把 `001_requirement.md` 中的功能需求与约束，落到可实施的技术架构、数据结构、接口与数据流上。凡本文档与需求文档冲突，以需求文档为准；本文档只回答「怎么做」，不重新回答「做什么」。

### 1.2 设计原则

| 原则 | 含义 | 在需求文档中的依据 |
|---|---|---|
| **单一真相源** | `CircuitGraph` 是电路结构的唯一真相；导入、编辑、导出、仿真都围绕它 | 需求 §6.3 |
| **内核零 GUI 依赖** | `verilite-core`、`verilite-sim` 不依赖 `egui`/`eframe`/`winit` | NFR-02 |
| **导出与降级互逆** | 导出器不合并/优化节点；每个 NodeKind 在需求 4.6.10 有映射目标 | FR-CG-06、需求 §6.3 |
| **校验入口唯一** | 编辑 API、加载、导入走同一套不变量校验 | OQ-58、FR-PRJ-01、FR-VF-01 |
| **激励与结构分离** | `StimulusConfig`（Project 级）承载激励；`PrimitiveParams` 不承载 | OQ-17 |
| **失败保留旧状态** | rebuild 失败保留旧网表；加载校验失败拒绝加载 | FR-SIM-11、FR-PRJ-01 |
| **可机械校验** | 文档自检可脚本化项由 `check_doc.py` 强制执行 | FR-TEST-01 |

### 1.3 § 引用约定

- **裸 `§x.y`** 指本文档（`002_design.md`）的章节。
- **`需求 §x.y`** 指 `001_requirement.md` 的章节。
- 凡引用需求文档条款、FR/NFR/OQ 编号时，必须写「需求」前缀。
- 本文档不重定义需求侧「唯一定义处」的类型与枚举；设计侧仅补充「使用形态与差异说明」。

### 1.4 与需求文档的关系

- 需求文档定义「是什么」与「验收标准」。
- 本文档定义「用什么结构、什么接口、什么流程实现」。
- 设计变更若影响验收标准，必须先改需求文档；若只影响内部实现，在本文件记录即可。
- 本文档版本必须绑定需求文档当前版本；绑定关系见 §16.2。

---

## 2. 技术栈与运行时

### 2.1 语言与工具链

| 项 | 选择 | 理由 |
|---|---|---|
| 语言 | Rust（stable，edition 2021） | 内存安全、零成本抽象、生态成熟 |
| 构建 | Cargo workspace | 多 crate 单仓库 |
| 异步运行时 | **不引入** | P0 全部同步；GUI 主循环驱动仿真 |
| 错误处理 | `thiserror`（库）+ `anyhow`（仅 app 内部） | 库侧给结构化错误，app 侧给人读诊断 |
| 序列化 | `serde` + `serde_json` | 项目文件 JSON（OQ-01） |
| 小向量 | `smallvec` | `LogicVec`、端口列表 |
| 基准 | `criterion`（仅 B2/B3/B5）+ app 内建帧/启动计时（B1/B4） | 见 §11.4、§12.5 |

### 2.2 GUI 框架

| 项 | 选择 | 依据 |
|---|---|---|
| 窗口/渲染 | `eframe` + `egui` | OQ-05 |
| 节点画布 | `egui-snarl` | OQ-05；D-02 spike |
| 波形绘制 | `egui_plot`（阶梯线） | OQ-02（D-01） |
| 国际化 | `rust-embed` 内嵌文案 | NFR-09 |
| 主题 | egui 内置明/暗 | NFR-10 |

### 2.3 渲染后端

- 优先 `wgpu` → DX12。
- 回退 Vulkan。
- 再回退 WARP adapter（Windows 自带软件光栅）。
- 启动策略见 §11.4。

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
        Editor[GraphEditor]
        Validate[validate]
        Lower[lower_to_flat]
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
| `verilite-app` | GUI、交互、把用户操作翻译成 core/sim/frontend/emit 调用；持有 `pending` 与 `applied_revision` | 不实现仿真、不实现图编辑规则 |
| `verilite-tests` | golden、fixture、等价断言、互逆测试 | 不承载产品逻辑 |
| `tools/check_doc.py` | 文档机械校验 | 不构建、不运行 Rust |

### 3.4 核心不变量在架构中的落点

| 不变量 | 落点 |
|---|---|
| `CircuitGraph` 是唯一真相 | 所有修改走 `GraphEditor`；`FlatNetlist` 是派生 |
| 导出/降级互逆 | `verilite-emit` 与 `verilite-core::lower` 共享端口名规则（§7.4） |
| 校验入口唯一 | `verilite-core::validate::check(&Project)`，被 `GraphEditor`、`Project::from_json`、`frontend::import` 共同调用 |
| 激励与结构分离 | `StimulusConfig` 在 `Project` 级；`lower` 时按 `InstancePath` 填入 `FlatNetlist.stimulus` |
| 主时钟唯一 | `GraphEditor` 运行时校验 + `validate` 复检 |
| root 边界恒 Data | `GraphEditor` 拒绝非 Data；`validate` 复检 |
| Submodule 命名连接 | `verilite-emit` 固定 `.port(wire)` 形式 |
| 端口名三套规则 | 需求 §7.7 规则一/二/三；实现落点见本文 §7.4 |

---

## 4. 数据模型

### 4.0 ID 类型别名

> 唯一定义处：需求 §7.8。本节为设计与实现引用，内容与需求逐字节一致，由 `check_doc.py` 的 A12 校验。

```rust
pub type GraphId    = u64;
pub type NodeId     = u64;
pub type WireId     = u64;
pub type PortId     = u64;
pub type FlatNodeId = u32;
pub type SignalId   = u32;
```

**JSON 形态**（详见 §10.1.1）：

- 作为 JSON **值**时为 `number`（`"root": 0`）。
- 作为 JSON **map 键**时为十进制字符串（`"graphs": { "0": {...} }`）。

### 4.1 类型总览

| 类型 | 所属 crate | 角色 |
|---|---|---|
| `Logic4` / `LogicVec` | core | 四态值 / 位向量 |
| `Project` | core | 多图容器 + 激励 + 版本 |
| `CircuitGraph` | core | 单张层次化电路 |
| `Node` / `NodeKind` / `PrimitiveParams` | core | 节点与原语参数（NodeKind 定义见需求 §7.8） |
| `Port` / `Wire` | core | 端口与连线 |
| `LayoutData` | core | 布局附属数据（不参与仿真） |
| `StimulusConfig` / `InstancePath` / `RemovedInstanceKey` | core | 激励配置 |
| `FlatNetlist` / `NodeStimulus` | core | 降级产物 |
| `SimEvent` / `Diagnostic` / `DiagCode` | core | 事件与诊断（DiagCode 定义见需求 §7.8） |
| `PortKind` / `Direction` / `Edge` / `ResetKind` / `ResizeMode` | core | 枚举（定义见需求 §7.8） |
| `EditError` / `LoadError` / `LowerError` | core | core 层错误 |
| `Simulator` / `SimConfig` / `StepOutcome` / `StepError` / `SimInitError` / `RebuildError` / `WaveSlice` / `TimeCursor` | sim | 仿真内核 |
| `ImportError` | frontend | 导入错误 |
| `EmitError` | emit | 导出错误 |
| `ApplyError` | app | 应用修改错误 |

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
    pub name_index: HashMap<String, NodeId>,   // 派生，加载时一次性重建
    pub next_node_id: u64,
    pub next_wire_id: u64,
    pub next_port_id: u64,
}
```

**约束**：

- `GraphId`/`NodeId`/`WireId`/`PortId` 均为 `u64`，单调递增、永不复用（FR-CG-11）。
- `name_index` 是派生索引，不序列化；加载后一次性重建（O(节点数)，计入 B3 预算）。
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
    pub name: String,          // 节点端口名，见需求 §7.7 规则一（实现：§7.4）
    pub direction: Direction,
    pub width: u32,
    pub kind: PortKind,
}

pub struct Wire {
    pub from: (NodeId, PortId),
    pub to: (NodeId, PortId),
    pub width: u32,
}
```

### 4.4 NodeKind 与 PrimitiveParams

> **定义见需求 §7.8（唯一定义处）**。本文档不重复声明。

设计侧补充：

- `NodeKind` 31 变体；P0 核心 20 种由需求 §7.9 唯一清单定义。
- `PrimitiveParams::Boundary{port_kind}` 是**所有层级** Input/Output 的唯一载体；子图默认 Data、可配置；root 强制 Data（OQ-82）。
- `PrimitiveParams::Dff` 的 `init: LogicVec`、`reset_value: Option<LogicVec>` 归一化规则：`reset_value == init ⇒ None`（OQ-42）。
- 激励参数（`period_cycles`、`primary`、`active_low`、`value`）**不在** `PrimitiveParams`，在 `StimulusConfig`（OQ-17）。

### 4.5 StimulusConfig 与 InstancePath

```rust
pub struct StimulusConfig {
    pub clock: HashMap<InstancePath, ClockStimulus>,
    pub reset: HashMap<InstancePath, ResetStimulus>,
    pub enable: HashMap<InstancePath, EnableStimulus>,
    pub inputs: HashMap<InstancePath, LogicVec>,
    pub removed_instance_keys: Vec<RemovedInstanceKey>,
}

pub struct InstancePath(pub Vec<String>);
// 顶层为 [name]；子图内为 [outer, inner, ..., node]

pub struct ClockStimulus { pub period_cycles: u64, pub primary: bool, pub running: bool }
pub struct ResetStimulus { pub active_low: bool, pub value: Logic4 }
pub struct EnableStimulus { pub value: Logic4 }

pub struct RemovedInstanceKey {
    pub path: InstancePath,
    pub graph: GraphId,
}
```

**约束**：

- 键为 `InstancePath`，按实例独立（OQ-29）。
- 分隔符 `/`；节点名不得含 `/`、`[`、`]`，由 `validate` 拒绝（诊断 `ParamInvalid`）。
- 序列化形态见 §10.1.1。
- 同一子图被父图实例化两次时，两个 `InstancePath` 各自独立激励（SC-10）。

### 4.6 FlatNetlist

```rust
// verilite-core/src/netlist.rs
pub struct FlatNetlist {
    pub nodes: HashMap<FlatNodeId, FlatNode>,
    pub signals: HashMap<SignalId, Signal>,
    pub drivers: HashMap<SignalId, Vec<FlatNodeId>>,
    pub instance_paths: HashMap<FlatNodeId, InstancePath>,
    pub stimulus: HashMap<InstancePath, NodeStimulus>,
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
- 降级时解析 `Project.stimulus` 按 `InstancePath` 填入；已删除实例键不填入，除非重新实例化匹配。
- `FlatNodeId` / `SignalId` 是降级时分配的 `u32`，与 `NodeId` 不同域。

### 4.7 SimEvent 与 Diagnostic

> **`DiagCode` 定义见需求 §7.8（唯一定义处）**。本文档不重复声明，仅补充各变体的生产者与严重级，见 §9.2。

```rust
pub struct SimEvent {
    pub time: u64,                 // tick
    pub cycle: Option<u64>,        // 主时钟周期；无主时钟为 None
    pub delta: u32,
    pub phase: Phase,              // Rising / Falling
    pub signal: SignalId,
    pub old: LogicVec,
    pub new: LogicVec,
    pub kind: EventKind,
    pub path: Option<InstancePath>,
}

pub struct Diagnostic {
    pub severity: Severity,
    pub code: DiagCode,
    pub message: String,
    pub source: Option<SourceLoc>,
    pub path: Option<InstancePath>,
}
```

### 4.8 LayoutData

```rust
pub struct LayoutData {
    pub positions: HashMap<NodeId, [f32; 2]>,
    pub collapsed: HashSet<NodeId>,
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

### 4.10 错误类型

```rust
// verilite-core/src/error.rs
pub enum EditError {
    Diagnostic(Diagnostic),           // 校验类失败：携带原 DiagCode
    UnknownGraph(GraphId),
    UnknownNode(NodeId),
    UnknownWire(WireId),
    HistoryEmpty,                     // undo/redo 边界
}

pub enum LoadError {
    Json(serde_json::Error),
    VersionMismatch { found: u32, expected: u32 },
    InvalidProject(Vec<Diagnostic>),
}

pub enum LowerError {
    UnknownGraph(GraphId),
    CycleDetected(Vec<GraphId>),
    InvalidGraph(Diagnostic),
}

// verilite-sim/src/error.rs
pub enum SimInitError {
    NoNodes,
    DuplicateSignal(SignalId),
}

pub enum StepError {
    NoPrimaryClock,
    DeltaLimitExceeded { tick: u64 },
    RunCyclesLimit { requested: u64, max: u64 },
}

pub enum RebuildError {
    IncompatibleNetlist(String),
}

// verilite-app/src/error.rs
pub enum ApplyError {
    Lower(LowerError),
    Rebuild(RebuildError),
}
```

**约定**：

- 校验类失败一律通过 `Diagnostic` 携带原 `DiagCode`；不引入新的错误码语义。
- `StepError` 由 app 转为 `Diagnostic` 并**暂停仿真**（见 §6.3）。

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
    LOWER -->|FlatNetlist + clock_boundary_warnings| SIM["Simulator"]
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
    FE->>P: parse(source) → Ast
    P-->>FE: Ast / ParseError
    FE->>M: elaborate(Ast) → Project
    M->>M: 单模块即 root；多模块顶层为 root
    M->>M: 识别 root 端口名 → Clock/Reset/Enable
    M->>M: 子模块端口按用法推断 PortKind
    M->>M: DFF 归一化；Resize 插入
    M-->>FE: Project
    FE->>V: check(&Project)
    V-->>FE: Ok / Vec<Diagnostic>
    alt Ok
        FE-->>App: Project
    else 失败
        FE-->>App: ImportError::Validate(diagnostics)
    end
```

**关键决策**：

- 导入**必须**经过 `validate`；未通过不改动当前 `Project`（FR-VF-01）。
- 单模块 `.v` 导入时该模块即 root；root 尚无 primary Clock 时，第一个被识别的 Clock 置 `primary = true`，按模块端口声明顺序（OQ-52、OQ-61）。
- 子模块端口 PortKind 由用法推断（FR-VF-11）；不可唯一推断时导入报 `ParamInvalid`。

### 5.3 拼接编辑路径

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
    E->>V: check_incremental(&Project, &change)
    alt 通过
        V-->>E: Ok
        E->>CG: apply(change)
        E->>E: push Command；graph_revision += 1
        E-->>App: Ok
    else 失败
        V-->>E: Err(Diagnostic)
        E-->>App: Err(EditError::Diagnostic)
    end
```

**关键决策**：

- 所有 GUI 修改走 `GraphEditor`（FR-CG-02）。
- `check_incremental(&Project, &Change)`：需要跨图查 Submodule 引用与 primary 唯一性，参数必须是 `&Project`（A9）。
- 撤销/重做基于 Command 逆操作；`Command` 携带被删除对象的完整快照（含 ID、`LayoutData` 条目、`StimulusConfig` 键），保证「严格等价」（FR-CG-07、需求 §9.2.2）。

### 5.4 仿真路径

```mermaid
sequenceDiagram
    participant App as verilite-app
    participant Lower as lower_to_flat
    participant W as clock_boundary_warnings
    participant Sim as Simulator
    participant GUI as egui

    App->>Lower: (&Project, root)
    Lower-->>App: FlatNetlist / LowerError
    alt 成功
        App->>W: clock_boundary_warnings(&netlist)
        W-->>App: Vec<Diagnostic>（可能为空）
        App->>App: 汇入 DiagnosticSink
        App->>Sim: Simulator::new(netlist, config)
        loop 每帧或用户操作
            App->>Sim: step_event/step_delta/step_cycle/run_cycles
            Sim-->>App: Result<StepOutcome, StepError>
            App->>Sim: query_signal(id) / query_waveform(id)
            Sim-->>App: &LogicVec / WaveSlice
            App->>GUI: 绘制连线颜色、节点状态、波形
        end
    else 失败
        App->>App: 诊断面板
    end
```

**关键决策**：

- 降级成功但 Clock 边界未连接时：**降级成功**；Warning 由 `clock_boundary_warnings(&netlist)` 产生，app 层汇入诊断（A5，符合 FR-SIM-12「不是整个 root 降级失败」）。
- 无主时钟图：`step_cycle` 返回 `Err(NoPrimaryClock)`；用 `step_event`/`step_delta` 推进。
- `rebuild` 失败保留旧网表（FR-SIM-11）。

### 5.5 导出路径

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
    Emit->>M: 逐 NodeKind 映射（需求 §4.6.10）
    alt 全部可推断且导入能力已交付
        M-->>Emit: Verilog 文本
        Emit-->>App: Ok
        App->>FS: 写入 .v
    else 不可推断 PortKind / Enable 边界导入未交付
        M-->>Emit: Err(EmitError::ParamInvalid / EnableBoundaryUnsupported)
        Emit-->>App: Err
    end
```

### 5.6 保存/加载路径

```mermaid
sequenceDiagram
    participant App as verilite-app
    participant FS as 文件系统
    participant P as Project
    participant V as validate

    App->>P: to_json(&self)
    P-->>App: String（pretty + 键排序，见 §10.1.1）
    App->>FS: 写入 .verilite.json

    App->>FS: 读取 .verilite.json
    FS-->>App: String
    App->>P: from_json(&str) → Result<Project, LoadError>
    P->>P: 检查 version
    alt 版本不匹配
        P-->>App: Err(LoadError::VersionMismatch)
    else 版本匹配
        P->>P: 一次性重建 name_index（O(节点数)）
        P->>V: check(&Project)
        alt 校验通过
            P-->>App: Ok(Project)
        else 校验失败
            P-->>App: Err(LoadError::InvalidProject(diagnostics))
        end
    end
```

**关键决策**：

- 加载后执行与编辑 API 同一套不变量校验（OQ-58）。
- `version` 不匹配 P0 行为 = 拒绝加载 + `VersionMismatch`（迁移留阶段 3）。
- `name_index` 不序列化，加载时一次性重建。

### 5.7 rebuild 路径

```mermaid
sequenceDiagram
    participant U as 用户
    participant App as verilite-app
    participant EH as EditorHandle
    participant L as lower_to_flat
    participant S as Simulator

    U->>App: 修改图（仿真运行中）
    App->>EH: editor().xxx()
    EH->>EH: graph_revision += 1
    App->>App: pending = graph_revision != applied_revision（自动推导）
    App->>App: 暂停仿真
    U->>App: 点击「应用修改」
    App->>L: (&Project, root)
    alt 降级成功
        L-->>App: FlatNetlist
        App->>S: rebuild(&FlatNetlist)
        S->>S: 按 InstancePath + Node 名匹配旧状态
        S-->>App: Ok
        App->>EH: applied_revision = graph_revision
        App->>App: 恢复运行
    else 降级失败
        L-->>App: LowerError
        App->>App: 保留旧网表与 pending，诊断面板报错
    end
```

**关键决策**：

- `pending` 唯一归属 app `EditorHandle`；core 侧不持 `pending`（A10）。
- 判定：`pending = graph_revision() != applied_revision`。
- 匹配键：`InstancePath`（实例路径 + 节点名）。
- 波形历史 P0 清空并标记断点。
- 撤销不回滚仿真时间。

---

## 6. 接口设计

### 6.1 公共 API 概览

| crate | 公共模块 | 主要类型/函数 |
|---|---|---|
| `verilite-core` | `logic`、`graph`、`project`、`editor`、`validate`、`netlist`、`stimulus`、`layout`、`diag`、`naming`、`error` | `Logic4`、`LogicVec`、`CircuitGraph`、`Project`、`GraphEditor`、`validate::check`、`validate::check_incremental`、`FlatNetlist`、`lower_to_flat`、`clock_boundary_warnings`、`InstancePath`、`LayoutData`、`Diagnostic`、`naming`、`EditError`、`LoadError`、`LowerError` |
| `verilite-sim` | `sim`、`eval`、`schedule`、`history`、`error` | `Simulator`、`SimConfig`、`StepOutcome`、`StepError`、`SimInitError`、`RebuildError`、`WaveSlice`、`TimeCursor` |
| `verilite-frontend` | `parse`、`elaborate`、`infer` | `import`、`ImportError` |
| `verilite-emit` | `emit`、`naming` | `emit`、`EmitError` |
| `verilite-app` | `app`、`ui`、`bridge`、`error` | `VeriliteApp`、`SimHandle`、`EditorHandle`、`ApplyError` |
| `tools/check_doc.py` | — | CLI（A1—A12） |

### 6.2 `verilite-core`

#### 6.2.1 图编辑 API（`GraphEditor`）

```rust
pub struct GraphEditor<'a> {
    project: &'a mut Project,
    history: &'a mut CommandHistory,
    revision: u64,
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

    // 版本号（用于 pending 推导）
    pub fn graph_revision(&self) -> u64;
}
```

**语义**：

- 每个方法先构造 `Command`，调用 `validate::check_incremental(&Project, &Change)`；通过后 `apply` 并 `push` 到 history，`revision += 1`；失败返回 `EditError::Diagnostic(Diagnostic)`，不改状态。
- `rename_node` 触发 `StimulusConfig` 键迁移（FR-CG-16）；Submodule 改名是前缀递归迁移。
- `remove_node` 触发级联删除（端口、连线、LayoutData、name_index、`removed_instance_keys` 条目）。
- `remove_node` 对 Submodule 实例不删子图（OQ-15）。
- `set_params` 对 `Dff` 执行归一化规则；不合法报 `DffParamsInvalid`。
- `add_node` 对 `Clock/Reset/Enable` 在子图报 `SourceNodeNotRoot`；对 root 第二个 primary 报 `PrimaryClockConflict`。
- `add_node` 对 root 边界非 Data 或保留名报 `ParamInvalid`。
- **无 `commit` 方法**：pending 由 app 侧 `EditorHandle` 通过 `graph_revision()` 与 `applied_revision` 比较推导（A10）。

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

| 校验项 | `DiagCode` | 严重级 | 处置 |
|---|---|---|---|
| 源节点位置（Clock/Reset/Enable 只在 root） | `SourceNodeNotRoot` | Error | 拒绝 |
| root primary 唯一 | `PrimaryClockConflict` | Error | 拒绝 |
| root 边界 `port_kind` 必须为 Data | `ParamInvalid` | Error | 拒绝 |
| root 边界名不得使用保留名集 | `ParamInvalid` | Error | 拒绝 |
| Submodule 端口 PortKind 与子图边界一致 | `ParamInvalid` | Error | 拒绝 |
| 子图被引用时删除 | `SubgraphReferenced` | Error | 拒绝；诊断含引用位置 |
| DFF 参数归一化（init/reset_value/edge/enable） | `DffParamsInvalid` | Error | 拒绝 |
| 位宽非法/不匹配 | `WidthMismatch` | Error | 拒绝 |
| `InstancePath` 含禁用字符或键冲突 | `ParamInvalid` | Error | 拒绝 |
| `next_*_id` 单调递增 | `Other` | Error | 拒绝 |
| `name` 图内唯一、`CircuitGraph.name` Project 内唯一 | `Other` | Error | 拒绝 |
| 多驱动（编辑期） | `MultiDriver` | Warning | 不阻止连接；GUI 高亮冲突端口（P1，阶段 2） |
| `InstancePath` 与 `StimulusConfig` 一致性（无匹配实例） | `StimulusKeyOrphaned` | Info | 不拒绝；加载时提示 |

#### 6.2.3 降级（`lower_to_flat` + `clock_boundary_warnings`）

```rust
pub fn lower_to_flat(project: &Project, root: GraphId) -> Result<FlatNetlist, LowerError>;

// A5：Clock 边界未连接不作为 LowerError；改为纯查询
pub fn clock_boundary_warnings(netlist: &FlatNetlist) -> Vec<Diagnostic>;
```

**语义**：

- 深度优先展开 `CircuitGraph`，每层生成 `FlatNode`、`Signal`、`drivers`。
- 解析 `Project.stimulus` 按 `InstancePath` 填入 `FlatNetlist.stimulus`；`removed_instance_keys` 中无匹配实例的条目不填入。
- Clock 边界未连接：**降级成功**；`clock_boundary_warnings` 在降级后由 app 调用，返回 `ClockBoundaryUnconnected` Warning 列表（空表示无）。该实例时序逻辑在 sim 层按「clk 恒 Z→X，DFF 保持」处理（FR-SIM-12、OQ-59）。
- 层次中出现环：`LowerError::CycleDetected`。

#### 6.2.4 `Project` 加载/保存

```rust
impl Project {
    pub fn to_json(&self) -> Result<String, serde_json::Error>;
    pub fn from_json(s: &str) -> Result<Project, LoadError>;
    pub fn current_version() -> u32;
}
```

**序列化约定**见 §10.1.1。

#### 6.2.5 端口命名（`naming`）

```rust
pub mod naming {
    pub fn node_port_name(kind: NodeKind, direction: Direction, index: u8) -> String;
    pub fn root_source_port_name(node: &Node, nth: u32) -> String;
    pub fn boundary_port_name(node: &Node) -> &str;
    pub fn is_reserved(name: &str) -> bool;
    pub fn emission_order(project: &Project, graph: GraphId) -> Vec<NodeId>;
}
```

实现与「三套端口名规则」的对应见 §7.4。

### 6.3 `verilite-sim`

```rust
pub struct SimConfig {
    pub delta_limit: u32,        // 默认 1000
    pub history_capacity: usize, // 默认 10000 每信号
    pub run_cycles_max: u64,     // 默认 1_000_000
}

pub struct Simulator { /* ... */ }

impl Simulator {
    pub fn new(netlist: FlatNetlist, config: SimConfig) -> Result<Self, SimInitError>;
    pub fn rebuild(&mut self, netlist: FlatNetlist) -> Result<(), RebuildError>;

    // 统一 Result 签名；三个方法都可能返回 StepError（A4）
    pub fn step_event(&mut self) -> Result<StepOutcome, StepError>;
    pub fn step_delta(&mut self) -> Result<StepOutcome, StepError>;
    pub fn step_cycle(&mut self) -> Result<StepOutcome, StepError>;
    pub fn run_cycles(&mut self, n: u64) -> Result<StepOutcome, StepError>;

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

pub struct TimeCursor {
    pub tick: u64,
    pub cycle: Option<u64>,
    pub phase: Phase,
    pub delta: u32,
}

pub struct WaveSlice<'a> {
    pub changes: &'a [(u64, LogicVec)],
}
```

**语义**：

- `step_event`：推进一个事件；同样可能因 `delta_limit` 或内部不变量触发 `StepError`。
- `step_delta`：在当前 tick 内推进一个 delta；同样 `Result`。
- `step_cycle`：推进一个主时钟周期（2 tick）；无主时钟时 `Err(NoPrimaryClock)`。
- `run_cycles(n)`：
  - `n == 0` → 空 `StepOutcome`。
  - `n > config.run_cycles_max` → `Err(StepError::RunCyclesLimit { requested, max })`。
  - 有主时钟：等价于 N 次 `step_cycle`，事件合并返回。
  - 无主时钟：等价于 N 次 `step_delta`。
  - 中途遇 `StepError` 立即返回 Err；已产生的事件不丢（封装在 `StepOutcome` 或由 app 从 `drain_events` 取）。
- `rebuild`：按 `InstancePath` + Node 名匹配旧状态；失败保留旧网表。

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
    // 阶段 2 定义与实现
    pub fn infer_submodule_ports(ast: &Ast) -> Vec<InferredPort>;
    pub fn infer_root_ports(ast: &Ast) -> Vec<InferredPort>;
}
```

**P0 说明**：`Ast`、`InferredPort` 在阶段 2 定义与实现；P0 接口不引用它们。`import` 是 P0 唯一公共入口。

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

### 6.6 `verilite-app` 与内核交互契约

```rust
pub struct SimHandle {
    sim: Simulator,
}

impl SimHandle {
    pub fn new(netlist: FlatNetlist, config: SimConfig) -> Result<Self, SimInitError>;
    pub fn step_event(&mut self) -> Result<StepOutcome, StepError>;
    pub fn step_delta(&mut self) -> Result<StepOutcome, StepError>;
    pub fn step_cycle(&mut self) -> Result<StepOutcome, StepError>;
    pub fn run_cycles(&mut self, n: u64) -> Result<StepOutcome, StepError>;
    pub fn query_signal(&self, id: SignalId) -> &LogicVec;
    pub fn query_waveform(&self, id: SignalId) -> WaveSlice<'_>;
    pub fn take_events(&mut self) -> Vec<SimEvent>;
    pub fn take_diagnostics(&mut self) -> Vec<Diagnostic>;
    pub fn rebuild(&mut self, netlist: FlatNetlist) -> Result<(), RebuildError>;
    pub fn has_primary_clock(&self) -> bool;
    pub fn time(&self) -> TimeCursor;
}

pub struct EditorHandle {
    project: Project,
    history: CommandHistory,
    revision: u64,
    applied_revision: u64,
}

impl EditorHandle {
    pub fn new(project: Project) -> Self;
    pub fn editor(&mut self) -> GraphEditor<'_>;
    pub fn project(&self) -> &Project;
    pub fn is_pending(&self) -> bool;            // graph_revision() != applied_revision
    pub fn graph_revision(&self) -> u64;
    pub fn applied_revision(&self) -> u64;
    pub fn apply(&mut self) -> Result<FlatNetlist, ApplyError>;
    pub fn discard(&mut self) -> ();
}
```

**约束**：

- GUI 只通过 `SimHandle`/`EditorHandle` 与内核交互。
- `SimHandle` 不暴露 `Simulator` 内部结构。
- `EditorHandle::apply` 调用 `lower_to_flat` 与 `SimHandle::rebuild`；失败保留旧网表与 `pending`。
- **`pending` 唯一归属 `EditorHandle`**：由 `graph_revision() != applied_revision` 推导；不存独立布尔字段（A10）。
- `EditorHandle` 不转发 `SimHandle` 的 `StepError` 处理；`StepError` 由 app 转为 `Diagnostic` 并暂停仿真。

### 6.7 错误类型与 `DiagCode` 映射

本表**必须覆盖所有错误枚举的全部变体**，由 `check_doc.py` 的 A13 机械校验。

| 错误类型 | 变体 | 触发点 | `DiagCode` | 严重级 |
|---|---|---|---|---|
| `EditError` | `Diagnostic` | 编辑 API 校验失败 | 携带原 `DiagCode` | 原级别 |
| `EditError` | `UnknownGraph` | 编辑 API 引用不存在图 | `Other` | Error |
| `EditError` | `UnknownNode` | 编辑 API 引用不存在节点 | `Other` | Error |
| `EditError` | `UnknownWire` | 编辑 API 引用不存在连线 | `Other` | Error |
| `EditError` | `HistoryEmpty` | undo/redo 边界 | `Other` | Info |
| `LoadError` | `Json` | JSON 解析失败 | `ParseError` | Error |
| `LoadError` | `VersionMismatch` | 版本不匹配 | `VersionMismatch` | Error |
| `LoadError` | `InvalidProject` | 加载校验失败 | 携带原 `DiagCode` | Error |
| `LowerError` | `UnknownGraph` | 降级引用不存在图 | `Other` | Error |
| `LowerError` | `CycleDetected` | 层次成环 | `Other` | Error |
| `LowerError` | `InvalidGraph` | 降级校验失败 | 携带原 `DiagCode` | Error |
| `SimInitError` | `NoNodes` | 空网表 | `Other` | Error |
| `SimInitError` | `DuplicateSignal` | 信号 ID 冲突 | `Other` | Error |
| `StepError` | `NoPrimaryClock` | 无主时钟调 `step_cycle` | `Other` | Error（GUI 提示改用 `step_event`） |
| `StepError` | `DeltaLimitExceeded` | delta 超限 | `DeltaLimit` | Error；**暂停仿真** |
| `StepError` | `RunCyclesLimit` | `run_cycles` 超上限 | `ParamInvalid` | Error |
| `RebuildError` | `IncompatibleNetlist` | 新网表不兼容 | `Other` | Error |
| `ApplyError` | `Lower` | `lower_to_flat` 失败 | 同 `LowerError` | Error |
| `ApplyError` | `Rebuild` | `rebuild` 失败 | 同 `RebuildError` | Error |
| `ImportError` | `Io` | 文件读取失败 | `Other` | Error |
| `ImportError` | `Parse` | 解析失败 | `ParseError` / `UnsupportedSyntax` | Error |
| `ImportError` | `Elaborate` | 展开失败 | `Other` | Error |
| `ImportError` | `Validate` | 导入校验失败 | 携带原 `DiagCode` | Error |
| `EmitError` | `UnknownGraph` | 导出引用不存在图 | `Other` | Error |
| `EmitError` | `ParamInvalid` | 导出时 PortKind 不可推断 | `ParamInvalid` | Error |
| `EmitError` | `EnableBoundaryUnsupported` | Enable 边界导入未交付 | `ParamInvalid` | Error |
| `EmitError` | `LutXTableUnsupported` | Lut 表含 X | `LutXTableUnsupported` | Error |

**约定**：

- `StepError` 一律由 app 转为 `Diagnostic` 并**暂停仿真**（A4）。
- `LowerError` **不含** `ClockBoundaryUnconnected`：该 Warning 由 `clock_boundary_warnings` 产生（A5）。
- `UnknownPortKind` 为**保留变体**，P0 无生产者；PortKind 非法一律 `ParamInvalid`（B3）。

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

// verilite-core::editor
pub enum EntityRef { Node(NodeId), Wire(WireId), Port(PortId), Graph(GraphId) }

pub struct CommandHistory {
    undo: VecDeque<Box<dyn Command>>,
    redo: VecDeque<Box<dyn Command>>,
    max_depth: usize,       // 100
}

// verilite-core::editor
pub enum Change {
    NodeAdded { graph: GraphId, id: NodeId },
    NodeRemoved { graph: GraphId, id: NodeId },
    NodeRenamed { graph: GraphId, id: NodeId, new_name: String },
    ParamsSet { graph: GraphId, id: NodeId },
    NodeMoved { graph: GraphId, id: NodeId },
    WireAdded { graph: GraphId, id: WireId },
    WireRemoved { graph: GraphId, id: WireId },
    SubgraphCreated { graph: GraphId },
    SubgraphDeleted { graph: GraphId },
    SubmoduleInstantiated { parent: GraphId, id: NodeId },
    StimulusSet { path: InstancePath },
}

// verilite-app::diag
pub struct DiagnosticSink {
    capacity: usize,        // 10000
    items: VecDeque<Diagnostic>,
    dropped: u64,
}
impl DiagnosticSink {
    pub fn push(&mut self, d: Diagnostic);
    pub fn iter(&self) -> impl Iterator<Item = &Diagnostic>;
    pub fn dropped_count(&self) -> u64;
    pub fn clear(&mut self);
}
```

**约束**：

- `Primitive` 用于原语求值；新增原语不改调度循环（NFR-07）。
- `Evaluator` 由 `verilite-sim` 实现，`verilite-core` 不依赖 sim。
- `Command::undo` 必须保证「严格等价」（ID、名称、布局全部恢复）。
- `Change` 是 `Command` 去 undo 快照的轻量描述，用于 `check_incremental`。

---

## 7. 关键子系统设计

### 7.1 图编辑与撤销/重做

**Command 设计**：

```rust
enum CommandImpl {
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

**历史**：100 步环形缓冲（`CommandHistory { undo: VecDeque, redo: VecDeque, max_depth: 100 }`）。

**严格等价保证**：

- 所有 ID 在 undo 时按原值插回，不重新分配。
- 所有被删除对象（节点、连线、端口、LayoutData 条目、StimulusConfig 键）在 Command 中保存完整快照。
- 名称迁移在 `RenameNode` 的 undo 中反向迁移。

**校验顺序**：

1. 构造 Change（轻量）。
2. `validate::check_incremental(&project, &change)`。
3. 通过则构造 Command 并 `apply` + `push`；`graph_revision += 1`；失败返回 `EditError::Diagnostic`。

### 7.2 事件驱动仿真内核

**调度器**：

```rust
struct Scheduler {
    buckets: BTreeMap<u64, Vec<BucketEvent>>,
    next_clock_edge: Option<(u64, Phase)>,
}

enum BucketEvent {
    SignalChange { delta: u32, signal: SignalId, new: LogicVec },
    StimulusApply { path: InstancePath, value: NodeStimulus },
    ClockEdge { phase: Phase },         // A6
    ResetAssert,
    ResetRelease,
}
```

**主循环**（`step_event` 骨架）：

```rust
fn step_event(&mut self) -> Result<StepOutcome, StepError> {
    let ev = self.scheduler.pop_earliest().ok_or(StepError::DeltaLimitExceeded { tick: self.time.tick })?;
    match ev {
        BucketEvent::SignalChange { delta, signal, new } => {
            self.apply_signal_change(signal, new);
            self.propagate_downstream(signal, delta);
        }
        BucketEvent::StimulusApply { path, value } => self.apply_stimulus(path, value),
        BucketEvent::ClockEdge { phase } => {
            self.apply_clock_edge(phase);
            self.schedule_next_clock_edge(phase);
        }
        BucketEvent::ResetAssert  => self.on_reset_assert(),
        BucketEvent::ResetRelease => self.on_reset_release(),
    }
    self.drain_outcome()
}
```

**delta cycle**：

- 同一 tick 内，`SignalChange` 按 `delta` 升序处理。
- 组合逻辑传播产生的新事件 `delta + 1`。
- `delta` 达到 `delta_limit` 时返回 `StepError::DeltaLimitExceeded`，app 转诊断并暂停仿真。

**主时钟推进**：

- `step_cycle` 起始消费 `next_clock_edge` 并重新排入 `buckets`；推进 2 tick。
- 无主时钟时 `Err(NoPrimaryClock)`。
- `run_cycles(n)` 循环调用等价逻辑，事件合并返回。

**波形历史**：

- 每信号维护 `VecDeque<(u64, LogicVec)>`，容量 `history_capacity`。
- `query_waveform` 返回切片视图。

**Clock 边界未连接**：

- 由 `clock_boundary_warnings` 在降级后产出；sim 层对该实例的 DFF 按「clk 恒 Z→X，DFF 保持」处理，其余部分正常求值。

**复位序列**（A7，按需求 §4.6.6 五步）：

```rust
fn run_reset_sequence(&mut self) {
    // 步骤 1：写入所有 DFF init
    for node in self.dff_nodes() { self.write_init(node); }
    // 步骤 2：置所有 Reset 源为有效电平
    for r in self.reset_sources() {
        let active = if r.active_low { Logic4::Zero } else { Logic4::One };
        self.drive_signal(r.signal, active);
    }
    // 步骤 3：推进 2 tick（异步立即覆盖 init；同步在上升沿覆盖）
    if self.has_primary_clock() {
        self.advance_ticks(2);
    }
    // 步骤 4：释放 Reset 源
    for r in self.reset_sources() {
        let inactive = if r.active_low { Logic4::One } else { Logic4::Zero };
        self.drive_signal(r.signal, inactive);
    }
    // 步骤 5：delta 收敛
    while self.has_pending_delta() { self.step_delta_internal(); }
}
```

**补充**：

- 无主时钟时执行 1、2、4、5，跳过 3；异步复位立即生效，同步复位不生效。
- 「复位」不重置 tick 计数；波形标记复位时刻为垂直参考线（app 层绘制）。

### 7.3 图→网表降级

**算法**：

```
fn lower(project, root) -> Result<FlatNetlist, LowerError>:
    flat = FlatNetlist::new()
    visited = HashSet<GraphId>
    expand(project, root, [], flat, visited)
    fill_stimulus(project, flat)
    return Ok(flat)

fn expand(project, graph_id, path, flat, visited):
    if graph_id in visited: return Err(CycleDetected)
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
    // 同 reset/enable/inputs
    for key in project.stimulus.removed_instance_keys:
        // 不填入；由 app 在加载时诊断
```

**关键决策**：

- 子图实例化路径由 `Node.name` 链构成（`SubmoduleRef` 不含 `instance_name`）。
- `FlatNodeId` 是降级时分配的 `u32`，与 `NodeId` 不同域。
- `Signal` 由 Wire 隐式生成；`drivers` 收集多驱动。
- **Clock 边界未连接不阻止降级**；由 `clock_boundary_warnings` 在降级后查询（A5）。

### 7.4 端口名与导出

**三套规则**（需求 §7.7 为规范）：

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

### 7.5 多驱动求值规则

**数据**：`FlatNetlist.drivers: HashMap<SignalId, Vec<FlatNodeId>>`（需求 §7.3 已定义）。

**求值规则**：

- `drivers[signal].len() == 0`：信号取 Z（FR-SIM-09）。
- `drivers[signal].len() == 1`：取驱动值。
- `drivers[signal].len() > 1`：
  - 若所有驱动值逐位相同 → 取该值。
  - 否则 → 输出 X；产 `MultiDriver` Warning；诊断携带冲突源 `Vec<FlatNodeId>`（FR-SIM-08）。
- 编辑期（P1，阶段 2）：GUI 高亮冲突端口；发 `MultiDriver` Warning；不阻止连接（FR-SIM-13）。

### 7.6 Verilog 前端与映射

**解析器选型**：见 D-02（阶段 2 开工前 spike 决定）。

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

### 7.7 GUI 架构与语义缩放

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

**帧预算与 run_cycles 跨帧续跑**（B6）：

- 每帧事件预算 M（默认 256，可配）。
- 用户点「运行 N」→ app 调 `SimHandle::run_cycles(N)` 的**分片版本**：内部循环每帧推进 `min(M, remaining)`，`remaining` 跨帧保留；用户点暂停即停。
- 有主时钟：分片推进 N 次 `step_cycle`；无主时钟：分片推进 N 次 `step_delta`。

### 7.8 已删除实例键与孤图

**语义**：

- 删除实例时，其 `InstancePath` 加入 `removed_instance_keys`（带 GraphId）。
- 重新实例化按 `(InstancePath, GraphId)` 匹配恢复；不匹配不恢复。
- 加载项目时，对无匹配实例的条目立即发 `StimulusKeyOrphaned`（Info）。
- 子图删除时级联清理该图的 `removed_instance_keys` 条目。
- 未实例化子图不提供单独试跑（OQ-51）。

**GUI 呈现**：

- FR-GUI-24 面板列出 `removed_instance_keys`；「恢复」（若当前有匹配实例）/「清理」。
- 无匹配条目标红并附 `StimulusKeyOrphaned` 诊断。

### 7.9 校验入口（编辑/加载/导入同一套）

```mermaid
flowchart LR
    Edit["编辑 API"] --> V["validate::check_incremental / check"]
    Load["Project::from_json"] --> V
    Import["frontend::import"] --> V
    V --> OK["Ok"]
    V --> Err["Vec<Diagnostic>"]
```

**约束**：

- 三个入口调用同一 `validate` 函数族；不允许各自实现。
- `check_incremental` 用于编辑 API 的单次变更快速路径；加载与导入用 `check` 全量。
- 加载后立即 `check`；失败拒绝加载。
- 导入后立即 `check`；失败拒绝导入。

---

## 8. 并发与线程模型

### 8.1 P0：主线程驱动

- egui 是 immediate mode，主循环每帧调用 `VeriliteApp::update`。
- 仿真由主线程驱动：每帧按用户操作调用 `SimHandle::step_*`/`run_cycles` 分片。
- 每帧事件预算 M（默认 256）；`run_cycles` 跨帧续跑并保留剩余计数。
- 波形历史读取是只读查询，不阻塞。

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
| core 图编辑 | `EditError` | GUI 高亮 + 诊断面板 |
| core 降级 | `LowerError` | app 层转诊断；失败保留旧网表 |
| core 加载 | `LoadError` | 拒绝加载 + 诊断 |
| sim | `StepError` / `RebuildError` / `SimInitError` | GUI 提示 + 诊断；`StepError` 一律暂停仿真 |
| frontend | `ImportError` | 拒绝导入 + 诊断 |
| emit | `EmitError` | 拒绝导出 + 诊断 |
| app | `ApplyError` | 保留 pending + 诊断 |

### 9.2 `DiagCode` 生产者与严重级

| `DiagCode` | 生产者 | 严重级 |
|---|---|---|
| `ParseError` | frontend::parse、core::Project::from_json | Error |
| `MultiDriver` | sim 求值（FR-SIM-08）、编辑期（FR-SIM-13） | Warning |
| `DeltaLimit` | sim::step_* | Error |
| `UnknownPortKind` | **保留变体，P0 无生产者**；PortKind 非法一律 `ParamInvalid` | — |
| `UnsupportedSyntax` | frontend::parse | Error |
| `WidthMismatch` | core::validate、emit | Error |
| `VersionMismatch` | core::Project::from_json | Error |
| `LutXTableUnsupported` | emit | Error |
| `SubgraphReferenced` | core::editor::delete_subgraph、core::validate | Error |
| `PrimaryClockConflict` | core::editor、core::validate | Error |
| `StimulusKeyOrphaned` | app 加载后检查 | Info |
| `SourceNodeNotRoot` | core::editor、core::validate | Error |
| `DffParamsInvalid` | core::editor::set_params、frontend::elaborate、core::validate | Error |
| `ClockBoundaryUnconnected` | `core::lower::clock_boundary_warnings` | Warning |
| `ParamInvalid` | core::editor、core::validate、emit、app::run_cycles | Error |
| `Other` | 兜底 | Error/Info |

### 9.3 诊断生命周期

- `Diagnostic` 由各层产生，汇入 app 层 `DiagnosticSink`。
- 环形缓冲默认 10000 条（NFR-12）；超限丢最旧并计数。
- GUI 诊断面板可点击定位到节点；解析错误可定位到源码行（P1）。
- `StimulusKeyOrphaned` 在加载时产生，Info 级，不阻止加载。

### 9.4 失败恢复

| 场景 | 恢复策略 |
|---|---|
| 编辑校验失败 | 不改状态；诊断面板提示 |
| 导入校验失败 | 不改当前 `Project`；诊断面板提示 |
| 加载校验失败 | 拒绝加载；当前 `Project` 不变 |
| 降级失败 | 保留旧网表；`pending` 保持；诊断面板提示 |
| rebuild 失败 | 保留旧网表；`pending` 保持；诊断面板提示 |
| delta 超限 | 返回 `DeltaLimitExceeded`；app 转诊断并**暂停仿真** |
| 无主时钟调 `step_cycle` | 返回 `NoPrimaryClock`；GUI 提示改用 `step_event` |
| `run_cycles` 超上限 | 返回 `RunCyclesLimit`；GUI 拒绝并提示 |

---

## 10. 持久化

### 10.1 项目文件格式

项目文件扩展名 `.verilite.json`（设计侧决定，记为 D-08；需求文档仅要求「JSON 项目文件」）。

```json
{
  "version": 1,
  "root": 0,
  "next_graph_id": 2,
  "graphs": {
    "0": {
      "id": 0,
      "name": "top",
      "nodes": { "0": { "kind": "Clock", "name": "clk_src", "ports": [], "params": "None" } },
      "wires": {},
      "ports": {},
      "layout": { "positions": { "0": [100.0, 100.0] }, "collapsed": [], "viewport": { "center": [0.0, 0.0], "scale": 1.0 }, "bookmarks": [] },
      "next_node_id": 1,
      "next_wire_id": 0,
      "next_port_id": 0
    },
    "1": { "id": 1, "name": "counter", "nodes": {}, "wires": {}, "ports": {}, "layout": { "positions": {}, "collapsed": [], "viewport": { "center": [0.0, 0.0], "scale": 1.0 }, "bookmarks": [] }, "next_node_id": 0, "next_wire_id": 0, "next_port_id": 0 }
  },
  "stimulus": {
    "clock": { "[clk_src]": { "period_cycles": 1, "primary": true, "running": true } },
    "reset": { "[rst]": { "active_low": false, "value": "Zero" } },
    "enable": { "[en]": { "value": "One" } },
    "inputs": { "[d]": { "width": 4, "bits": ["Zero","One","Zero","One"] } },
    "removed_instance_keys": [ { "path": "[counter]", "graph": 1 } ]
  }
}
```

### 10.1.1 ID 与键的序列化约定

**ID 形态**：

- 作为 JSON **值**：`number`（`"root": 0`）。
- 作为 JSON **map 键**：十进制字符串（`"graphs": { "0": {...} }`）。

**`InstancePath` 形态**：

- 手工实现 `Serialize`/`Deserialize`，序列化为**字符串**：`"[outer/inner/node]"`。
- 反序列化：去首尾 `[` `]`，按 `/` 切分；空路径为 `"[]"`（不合法，`validate` 拒绝）。
- 分隔符 `/`；节点名不得含 `/`、`[`、`]`，由 `validate` 拒绝并诊断 `ParamInvalid`。
- `RemovedInstanceKey.path` 同形：`"path": "[counter]"`。

**`Logic4` / `LogicVec` 形态**：

- `Logic4` 序列化为字符串：`"Zero"` / `"One"` / `"X"` / `"Z"`。
- `LogicVec` 为 `{ "width": u32, "bits": [Logic4, ...] }`。

**确定性序列化**（A3）：

- 使用 `serde_json::to_string_pretty`。
- 所有 map 键在序列化时按键排序输出（`BTreeMap` 视图或保存前排序）。
- 无尾随空格、无行尾空白。
- 目的：使 fixture 可逐字节比对（需求 §9.2.1）。

**不序列化字段**：

- `CircuitGraph.name_index`（`#[serde(skip)]`）。
- 任何 `HashMap<NotKeyLike, _>` 中的非确定性顺序由上述排序规则消除。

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
| **FR-GUI-06 阶段 0 自测：500 节点，帧时间 ≤ 33ms** | 阶段 0 用内置帧计时器验证 |
| 缩放/平移 | 世界坐标 → 屏幕坐标变换；命中测试按屏幕像素最小半径 8px |
| 大图 | 节点包围盒预计算；连线用低分段贝塞尔，近距离再细化 |

### 11.3 内存

| 目标 | 策略 |
|---|---|
| B5：B2 运行 10000 周期后 RSS ≤ 500MB | 波形历史环形缓冲；`FlatNetlist` 用紧凑布局；避免每事件分配 |
| B3：项目加载 ≤ 1s | JSON 流式解析；`name_index` 加载后一次性重建 |

### 11.4 启动策略（B4：≤ 2s）

| 策略 | 说明 |
|---|---|
| **不加载上次项目** | 冷启动直接进空工程/欢迎页；最近项目异步加载（用户可见时再展开） |
| **wgpu 后端探测** | DX12 → Vulkan → WARP 顺序探测；每后端设启动超时（默认 500ms），超时降级下一个 |
| **字体/纹理懒加载** | 首帧只加载主字体；图标集与波形纹理按需加载 |
| **`egui-snarl` 首帧简化** | 首帧只建视口，不预建全图节点缓存；节点缓存按需构建 |
| **打点** | 进程启动（`main` 入口）到主窗口首帧的时长，app 内建计时器记录；不作为 criterion 基准 |

### 11.5 基准测试归属

| 基准 | 工具 | 说明 |
|---|---|---|
| B1（渲染帧时间） | app 内建帧计时器 | criterion 无法驱动 egui 帧循环 |
| B2（仿真吞吐） | `criterion` | 纯 CPU；`verilite-tests/benches/` |
| B3（加载时间） | `criterion` | 纯 CPU；含 `name_index` 一次性重建 |
| B4（启动时间） | app 内建启动计时器 | criterion 无法测进程启动 |
| B5（内存） | app 内建 RSS 采样 | criterion 不测 RSS |

---

## 12. 测试策略

### 12.1 单元测试

| 模块 | 覆盖 |
|---|---|
| `core::logic` | 四态真值表、`LogicVec` 运算 |
| `core::editor` | 增删改、级联删除、改名迁移、撤销/重做、`graph_revision` |
| `core::validate` | 全部校验项（含 §6.2.2 表） |
| `core::lower` | 两层嵌套、Clock 边界、多驱动、`removed_instance_keys`、`clock_boundary_warnings` |
| `core::project` | 序列化/反序列化、确定性（同输入两次保存字节一致）、版本拒绝 |
| `sim::eval` | 每原语求值、多驱动 X + Warning |
| `sim::schedule` | delta cycle、主时钟推进、无主时钟、`run_cycles` 上限 |
| `sim::reset` | 五步复位序列、同步/异步、无主时钟分支 |
| `frontend::parse` | V1—V5 样例（阶段 2） |
| `frontend::infer` | root/子模块 PortKind 推断（阶段 2） |
| `emit::mapper` | 逐 NodeKind 映射（阶段 3） |

### 12.2 golden 回归

- V1—V5 各一份 Icarus testbench，生成 golden 波形。
- `verilite-tests` 对比 Verilite 仿真波形与 golden。

### 12.3 fixture

- `verilite-tests/fixtures/export_roundtrip/<NodeKind>/`：图等价 fixture（25 kind / distinct 小计 31 份）。
- `verilite-tests/fixtures/export_roundtrip/Lut/`：功能等价 fixture（3 份）。
- 总计 distinct 34 份；磁盘 35 份（`Output/` 为 `Input/` 副本）。
- fixture 使用 §10.1.1 确定性序列化；可逐字节比对。
- `verilite-tests/benches/`：B2/B3 基准电路生成脚本 + JSON。

### 12.4 fuzz

- 目标：Verilog 解析器、图编辑 API。
- CI 每 PR 60s；nightly 1h。
- 无 panic（NFR-04）。

### 12.5 CI

- `cargo test`：全部单元测试 + golden 回归 + 互逆测试。
- `cargo deny`：许可证（NFR-11）。
- `python tools/check_doc.py`：文档机械校验（FR-TEST-01；A1—A13）。
- `criterion`：B2/B3/B5 基准。
- app 内建计时：B1/B4 在 CI nightly 记录基线（非阻塞，趋势观测）。

---

## 13. 阶段交付与里程碑

### 13.1 阶段 0（3.5—4 周）

| 交付 | 内容 |
|---|---|
| core 骨架 | `Logic4`、`LogicVec`、`CircuitGraph`、`Project`、`StimulusConfig`、`LayoutData`、`GraphEditor`、`validate`、`Project::to_json/from_json`（含 §10.1.1 确定性序列化）、`CommandHistory`、`Change`、`EntityRef` |
| GUI 骨架 | 积木画布（egui-snarl）、平移缩放、节点渲染、调色板、连线、撤销/重做、保存/加载 |
| 子图 | 新建/删除子图、子图实例化、子图管理面板 |
| 激励 | `StimulusConfig` 面板（按实例路径分组） |
| 校验 | 编辑 API 运行时拒绝子图源节点与 root 边界保留名 |
| 迁移 | 改名迁移（含 Submodule 前缀递归） |
| **FR-TEST-01** | `tools/check_doc.py` 首周交付；CI 强制执行 |

**验收**：拼出 20 种 P0 核心节点、保存/加载、撤销 100 步、子图实例化、多实例独立激励、`check_doc.py` 通过（A1—A13）；**FR-GUI-06 阶段 0 自测：500 节点帧时间 ≤ 33ms**。

### 13.2 阶段 1a（3—4 周）

| 交付 | 内容 |
|---|---|
| sim 内核 | `Simulator`、事件驱动、delta cycle、`BucketEvent::ClockEdge`、`run_cycles`、原语求值、波形历史、`SimInitError`/`StepError`/`RebuildError` |
| 降级 | `lower_to_flat`、`clock_boundary_warnings` |
| 仿真 GUI | 连线着色、波形视图、诊断面板、控制栏（单步/运行 N/暂停/复位/应用修改）、激励面板 |
| rebuild | pending 推导（`graph_revision != applied_revision`）、应用修改、状态延续 |
| 无主时钟 | `step_event`/`step_delta`；`run_cycles` 无主时钟走 `step_delta` |
| 复位 | 五步序列（含无主时钟分支） |
| 已删除实例键 | 面板、恢复/清理、加载诊断 |

**验收**：计数器仿真、波形正确、rebuild、多实例独立、Clock 边界实例级降效、`run_cycles` 上限拒绝、复位序列五步。

### 13.3 阶段 1b（1—1.5 周）

| 交付 | 内容 |
|---|---|
| P1 运算节点 | Mul/Shl/Shr/Eq/Neq/Lt/Le/Gt/Ge 仿真与渲染 |

### 13.4 阶段 2（3—4 周）

| 交付 | 内容 |
|---|---|
| frontend | Verilog 解析、展开、映射、推断、导入校验；`Ast`/`InferredPort` 定义与实现 |
| 自动布局 | 导入后按拓扑分层 |
| 层次导航 | 双击进入子图、面包屑返回 |
| 封装子模块 | 选中节点组 → 生成子图 |
| 编辑期多驱动警告 | `MultiDriver` Warning |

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

**验收**：golden 回归全绿；B1—B5 达标。

---

## 14. 风险与缓解

| 编号 | 风险 | 影响 | 缓解 | 阶段 |
|---|---|---|---|---|
| R-01 | `egui-snarl` 缩放/交互冲突 | 画布体验 | 阶段 0 前 0.5 周 spike；必要时外层自定义视口变换 | 0 |
| R-02 | `sverilogparse` 对 `always` 支持不足 | FR-VF-02 | 阶段 2 前 0.5 周 spike；备选自写最简子集解析 | 2 |
| R-03 | 四态 X / 位宽回传与 Icarus 不一致 | 结果争议 | 严格 IEEE 1364；需求 4.6.4 文档化；golden 对照 | 1a |
| R-04 | 降级后实例路径错位 | 回显错位 | FR-SIM-12 单测 + golden | 1a |
| R-05 | 大规模图渲染卡顿 | 交互 | 阶段 0 视口裁剪；阶段 1 文本缓存 | 0/1a |
| R-06 | 导出互逆失败 | FR-CG-06 | 需求 4.6.10 映射表；逐 NodeKind 互逆测试；Resize 两 mode 统一；root 源节点导出名固定；命名连接；不可推断报错；Enable 边界导入未交付报错 | 3 |
| R-07 | PortKind 回读推断漂移 | FR-CG-06 | 需求 4.6.11 推断算法 + 导出器义务；fixture 覆盖 Clock 边界；root 边界恒 Data | 2/3 |
| R-08 | B4 启动超时 | 首屏体验 | §11.4 后端探测超时 + 不加载上次项目 | 0 |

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
| D-08 | 项目文件扩展名 `.verilite.json` | 设计侧决定；需求侧仅要求「JSON 项目文件」 | 阶段 0 开工前确认 |

---

## 16. FR → 设计落点追溯表

### 16.1 追溯表

> 来源：需求 §4 全 71 条 FR。设计落点列引用本文档 § 或接口名。未落地的写「未落地 + 原因/阶段」。

| FR ID | 优先级/阶段 | 设计落点 | 覆盖状态 |
|---|---|---|---|
| FR-CG-01 | P0 / 0 | §4.2、§4.3、§4.4、§4.5、§4.8 | 已落地 |
| FR-CG-02 | P0 / 0 | §6.2.1 `GraphEditor`；§7.1 Command | 已落地 |
| FR-CG-03 | P0 / 0 | §6.2.1 `connect`；§6.2.2 位宽校验 | 已落地 |
| FR-CG-04 | P0 / 0 | §4.8 `LayoutData` | 已落地 |
| FR-CG-05 | P0 / 0 | §4.2 `CircuitGraph`；§4.4 `SubmoduleRef` | 已落地 |
| FR-CG-06 | P1 / 3 | §6.5 `emit`；§7.4；§12.3 fixture | 已落地 |
| FR-CG-07 | P0 / 0 | §6.2.1 undo/redo；§7.1 严格等价 | 已落地 |
| FR-CG-08 | P0 / 2 | §6.4 `import` → 自动布局（阶段 2） | 已落地（阶段 2） |
| FR-CG-09 | P0 / 0 | §4.4 `SubmoduleRef`；§6.2.2 接口映射校验 | 已落地 |
| FR-CG-10 | P0 / 0 | 需求 §7.5.2 矩阵；§7.4 端口名 | 已落地 |
| FR-CG-11 | P0 / 0 | §4.2 ID 类型；§6.2.2 校验 | 已落地 |
| FR-CG-12 | P0 / 0 | §4.4 `Boundary`；§6.2.2 root 边界校验；§7.4 | 已落地 |
| FR-CG-13 | P0 / 0 | §6.2.1 `delete_subgraph`；§6.2.2 `SubgraphReferenced` | 已落地 |
| FR-CG-14 | P0 / 0 | §4.2 `CircuitGraph.name`；§6.2.1 `create_subgraph` | 已落地 |
| FR-CG-15 | P0 / 0 | §6.2.1 `add_node` 校验；§6.2.2 | 已落地 |
| FR-CG-16 | P0 / 0 | §6.2.1 `rename_node`；§7.1 `RenameNode` | 已落地 |
| FR-SIM-01 | P0 / 1a | §4.1 `Logic4`/`LogicVec`；§12.1 单测 | 已落地 |
| FR-SIM-02 | P0 / 1a | §7.2 delta cycle；§6.3 `delta_limit` | 已落地 |
| FR-SIM-03 | P0 / 1a | §6.3 `Simulator`；§7.2 原语求值 | 已落地 |
| FR-SIM-04 | P2 / 4 | §13.6 BRAM/DSP 桩 | 未落地（阶段 4） |
| FR-SIM-05 | P0 / 1a | §6.3 接口；§6.6 `SimHandle` | 已落地 |
| FR-SIM-06 | P0 / 1a | §6.3 `WaveSlice`；§7.2 波形历史 | 已落地 |
| FR-SIM-07 | P0 / 1a | §4.4 `Dff`；§7.2 DFF 求值 | 已落地 |
| FR-SIM-08 | P0 / 1a | §7.5 多驱动求值 | 已落地 |
| FR-SIM-09 | P0 / 1a | §7.5 Z 语义；§4.6 未连接 | 已落地 |
| FR-SIM-10 | P0 / 1a | §6.3 `TimeCursor`；§4.7 `SimEvent` | 已落地 |
| FR-SIM-11 | P0 / 1a | §5.7 rebuild；§6.6 `EditorHandle::apply` | 已落地 |
| FR-SIM-12 | P0 / 1a | §6.2.3 `lower_to_flat` + `clock_boundary_warnings` | 已落地 |
| FR-SIM-13 | P1 / 2 | §7.5 编辑期多驱动 Warning；§9.2 | 已落地（阶段 2） |
| FR-SIM-14 | P1 / 1b | §13.3 P1 运算节点 | 已落地（阶段 1b） |
| FR-SIM-15 | P0 / 1a | §4.5 `RemovedInstanceKey`；§7.8 | 已落地 |
| FR-VF-01 | P0 / 2 | §6.4 `import`；§5.2 导入路径 | 已落地（阶段 2） |
| FR-VF-02 | P0 / 2 | §6.4；§7.6 DFF 归一化；需求 4.6.10 | 已落地（阶段 2） |
| FR-VF-03 | P0 / 2 | §7.6 层次保留 | 已落地（阶段 2） |
| FR-VF-04 | 已退役 | 需求 §4 标注已退役 | — |
| FR-VF-05 | P1 / 2 | §7.6 源码定位（阶段 2 P1） | 已落地（阶段 2） |
| FR-VF-06 | P2 / 3 | §7.6 行为级（阶段 3 P2） | 未落地（阶段 3） |
| FR-VF-07 | P0 / 2 | §6.4 `ImportError::Parse`；§7.6 | 已落地（阶段 2） |
| FR-VF-08 | P2 / 3 | 阶段 3 评估 | 未落地（阶段 3） |
| FR-VF-09 | P0 / 2 | §7.6 声明初值 | 已落地（阶段 2） |
| FR-VF-10 | P0 / 2 | §7.6 Resize 插入 | 已落地（阶段 2） |
| FR-VF-11 | P0 / 2 | §7.6 端口识别与推断；§6.4 `infer` | 已落地（阶段 2） |
| FR-GUI-01 | P0 / 0 | §7.7 节点渲染 | 已落地 |
| FR-GUI-02 | P0 / 0 | §7.7 调色板 | 已落地 |
| FR-GUI-03 | P0 / 0 | §7.7 连线交互 | 已落地 |
| FR-GUI-04 | P0 / 0 | §6.2.1 `set_params`；§7.7 属性面板；§9.2 诊断分派 | 已落地 |
| FR-GUI-05 | P0 / 0 | §7.7 坐标系统 | 已落地 |
| FR-GUI-06 | P0 / 0 | §7.7 视口裁剪；§11.2 阶段 0 自测 | 已落地 |
| FR-GUI-07 | P1 / 1a | §7.7 LOD 三档 | 已落地（阶段 1a） |
| FR-GUI-08 | P0 / 1a | §7.7 仿真回显 | 已落地（阶段 1a） |
| FR-GUI-09 | P0 / 1a | §7.7 控制栏；§6.6 `run_cycles`；§7.7 帧预算 | 已落地（阶段 1a） |
| FR-GUI-10 | P0 / 1a | §7.7 激励面板 | 已落地（阶段 1a） |
| FR-GUI-11 | P0 / 1a | §7.7 波形视图 | 已落地（阶段 1a） |
| FR-GUI-12 | P1 / 2 | §7.7 层次导航（阶段 2） | 已落地（阶段 2） |
| FR-GUI-13 | P1 / 2 | §7.7 聚焦与定位（阶段 2） | 已落地（阶段 2） |
| FR-GUI-14 | P2 / 4 | §13.6 小地图 | 未落地（阶段 4） |
| FR-GUI-15 | P1 / 1a | §7.7 节点内联查看 | 已落地（阶段 1a） |
| FR-GUI-16 | P0 / 1a | §7.7 诊断面板；§9.3 | 已落地（阶段 1a） |
| FR-GUI-17 | P0 / 0 | §7.7 撤销/重做快捷键 | 已落地 |
| FR-GUI-18 | P1 / 2 | §13.4 封装子模块 | 已落地（阶段 2） |
| FR-GUI-19 | P2 / 4 | §13.6 激励序列 | 未落地（阶段 4） |
| FR-GUI-20 | P0 / 0 | §6.2.1 `create_subgraph`；§7.7 | 已落地 |
| FR-GUI-21 | P1 / 1b | §13.3 P1 运算渲染 | 已落地（阶段 1b） |
| FR-GUI-22 | P0 / 0 | §7.7 StimulusConfig 面板 | 已落地 |
| FR-GUI-23 | P0 / 0 | §7.7 子图管理面板 | 已落地 |
| FR-GUI-24 | P0 / 1a | §7.8 已删除实例键面板 | 已落地（阶段 1a） |
| FR-PRJ-01 | P0 / 0 | §6.2.4 `Project::to_json/from_json`；§10.1.1；§5.6 | 已落地 |
| FR-PRJ-02 | P0 / 2 | §6.4 `import`；§7.6 | 已落地（阶段 2） |
| FR-PRJ-03 | P1 / 3 | §6.5 `emit` | 已落地（阶段 3） |
| FR-PRJ-04 | P1 / 3 | §10.2 版本迁移 | 已落地（阶段 3） |
| FR-PRJ-05 | P2 / 4 | §10.3 波形导出 | 未落地（阶段 4） |
| FR-TEST-01 | P0 / 0 | §12.5；`tools/check_doc.py` | 已落地 |

**覆盖统计**：已落地 64 / 未落地 5（FR-SIM-04、FR-VF-06、FR-VF-08、FR-GUI-14、FR-GUI-19、FR-PRJ-05 中 FR-VF-04 为退役）/ 退役 1。未落地项均为 P2 阶段 3/4 或行为级语法。

### 16.2 版本绑定

| 项 | 值 |
|---|---|
| 本文档版本 | v0.2 |
| 绑定的需求文档版本 | v0.5.12 |
| 绑定校验 | `check_doc.py` 的 **A11**：本文档头「绑定的需求文档版本」== 需求文档头「版本」 |
| 引用校验 | `check_doc.py` 的 **A12**：本文档引用的每个 FR ID 与 `需求 §x.y` 必须在需求文档中存在 |

**引入条件**：A11/A12 在本文档首次满足它们的同一版引入；在此之前它们不进入 CI。本文档 v0.2 已满足，A11/A12 可随 v0.2 进入 CI。

---

**一句话总结**：设计文档 v0.2 把需求文档 v0.5.12 的 71 条 FR 与 13 条 NFR 落到 6 个 crate + `tools/`、§4 的数据模型（含 ID 类型别名、`InstancePath` 序列化）、6 条数据流、7 组接口与 9 个关键子系统上；A 批 10 项阻断全部修复（ID 类型、`InstancePath` 序列化、确定性序列化、`step_*` 统一 `Result`、`ClockBoundaryUnconnected` 改纯查询、`BucketEvent::ClockEdge`、五步复位、11 个类型定义、`check_incremental(&Project, &Change)`、`pending` 唯一归属）；B 批 7 项 P0 断链修复（`WidthMismatch`/`DffParamsInvalid` 拆分、验证表补项、`DiagCode` 生产者、错误映射全变体、启动/帧计时、`run_cycles` 契约、阶段 4 验收）；C 批 10 项一致性修复（版本绑定、自计数、互逆、§ 约定、三套端口名、`OQ-A`→`D-02`、枚举引用、扩展名、`name_index` 一次性重建、错误类型清单）；新增 §10.1.1、§11.4、§16 三节；A11/A12 在本版满足后可进入 CI。阶段 0—3 合计 14.5—19.5 周。