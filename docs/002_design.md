# Verilite 设计文档

**版本**：v0.30（与需求文档 v0.5.13 配套）
**绑定需求版本**：v0.5.13
**状态**：架构基线。对应阶段 0—3 的可实施设计。
**上游依据**：`docs/001_requirement.md` v0.5.13；`docs/CHANGELOG.md`。

---

## 1. 概览

### 1.1 文档目的

本文档把 `001_requirement.md` 中的功能需求与约束，落到可实施的技术架构、数据结构、接口与数据流上。凡本文档与需求文档冲突，以需求文档为准；本文档只回答「怎么做」，不重新回答「做什么」。

### 1.2 设计原则

| 原则 | 含义 | 需求依据 / 设计侧依据 |
|---|---|---|
| **单一真相源** | `CircuitGraph` 是电路结构的唯一真相 | 需求 §6.3 |
| **内核零 GUI 依赖** | `verilite-core`、`verilite-sim` 不依赖 GUI 库 | NFR-02 |
| **导出与降级互逆** | 导出器不合并/优化节点 | FR-CG-06、需求 §6.3 |
| **校验入口唯一** | 编辑、加载、导入走同一套不变量校验 | OQ-58、FR-PRJ-01、FR-VF-01 |
| **激励与结构分离** | `StimulusConfig` 承载激励 | OQ-17 |
| **失败保留旧状态** | rebuild 失败保留旧网表；加载失败拒绝 | FR-SIM-11、FR-PRJ-01 |
| **成功也回传诊断** | 校验通过的路径同样需要把 Warning/Info 送回 app | OQ-50、FR-GUI-16、FR-GUI-24 |
| **验收阶段可行** | 每阶段验收项引用的 `DiagCode`/类型/接口，必须在该节交付表中**字面出现** | 设计侧自检规则（§9.2「阶段可行性约束」） |
| **可机械校验** | 可脚本化自检项由 `check_doc.py` 强制执行 | FR-TEST-01 |

### 1.3 § 与断言引用约定

- **裸 `§x.y`** 指本文档；**`需求 §x.y`** 指 `001_requirement.md`。
- 引用需求条款、FR/NFR/OQ 编号时必须写「需求」前缀。
- **断言编号定义处**：**A 系列**只在需求 §9.5 与 CHANGELOG 附录 A 定义（现役强制集逐字见需求 FR-TEST-01）；**K 系列（K1—K7）唯一定义处为 `003_tasks.md` §18**，CHANGELOG 附录 A 只登记指针（需求 §10 OQ-96）。本文档引用时写「需求的 Ax」或「任务的 Kx」，不引入新编号，**不使用 `A1—An` 区间记法**，也不把评审清单的条目号当断言号。**断言集共 23 条 = A 系列 16 条机械项 + K 系列 7 条**；「A1—A8、A9a、A10、A4c」只是家族简写，**不得用作计数**（它把 A4c 重复计入 A4，且漏计 A1 附 / A4a / A4b / A6 前置 / A7 反向）。
- 本文档不重定义需求侧「唯一定义处」的类型与枚举；设计侧仅补充「使用形态与差异说明」。
- **文末产物**：本文档必须以「一句话总结」段收尾，含本版改动、勘误与提交前断言；文件末尾必须有换行符。二者由 `check_doc.py` 校验。

### 1.4 与需求文档的关系

- 需求文档定义「是什么」与「验收标准」；本文档定义「用什么结构、什么接口、什么流程实现」。
- 设计变更若影响验收标准，必须先改需求文档；若只影响内部实现，在本文件记录即可。
- 本文档版本必须绑定需求文档当前版本；绑定关系见 §16.2。

---

## 2. 技术栈与运行时

### 2.1 语言与工具链

| 项 | 选择 | 理由 |
|---|---|---|
| 语言 | Rust（stable，edition 2021） | 内存安全、零成本抽象 |
| 构建 | Cargo workspace | 多 crate 单仓库 |
| 异步运行时 | **不引入** | P0 全部同步 |
| 错误处理 | `thiserror`（库）+ `anyhow`（仅 app 内部） | 结构化错误 + 人读诊断 |
| 序列化 | `serde` + `serde_json` | 项目文件 JSON（OQ-01） |
| 小向量 | `smallvec` | `LogicVec`、端口列表 |
| 基准 | `criterion`（B2/B3）+ app 内建计时（B1/B4/B5） | 见 §11.5、§12.5 |

### 2.2 GUI 框架

| 项 | 选择 | 依据 |
|---|---|---|
| 窗口/渲染 | `eframe` + `egui` | OQ-05 |
| 节点画布 | `egui-snarl` | OQ-05；**R-01 spike（阶段 0 前 0.5 周）** |
| 波形绘制 | `egui_plot`（阶梯线） | OQ-02（D-01） |
| 国际化 | `rust-embed` 内嵌文案 | NFR-09 |
| 主题 | egui 内置明/暗 | NFR-10 |

### 2.3 渲染后端

- 优先 `wgpu` → DX12；回退 Vulkan；再回退 WARP adapter。
- **启动与回退策略见 §11.4；阶段 0 spike 验证（R-08）**。

### 2.4 平台与打包

- 目标：Windows 10/11 x64，单 exe；CRT 静态链接。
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

**禁止的依赖**（CI 校验）：core 依赖 GUI 或内部 crate；sim 依赖 frontend；emit 依赖 sim/frontend；`check_doc.py` 依赖 Rust 工具链。

### 3.3 层次职责

| 层 | 职责 | 不做什么 |
|---|---|---|
| `verilite-core` | 数据模型、图编辑 API、不变量校验、降级、LayoutData、Logic4/LogicVec、Project 持久化 | 不解析 Verilog、不仿真、不渲染、不导出 Verilog、不访问 `DiagnosticSink` |
| `verilite-sim` | 事件驱动仿真、原语求值、波形历史 | 不读 `CircuitGraph`（只吃 `FlatNetlist`）、不依赖 GUI、不持久化 |
| `verilite-frontend` | Verilog 解析、映射、端口 PortKind 推断、导入校验入口 | 不仿真、不导出、不渲染、不访问 `DiagnosticSink` |
| `verilite-emit` | `CircuitGraph` → Verilog、端口名与导出顺序 | 不仿真、不解析 |
| `verilite-app` | GUI、交互、翻译用户操作；持有 `pending` 推导、`applied_snapshot`、`DiagnosticSink` | 不实现仿真、不实现图编辑规则 |
| `verilite-tests` | golden、fixture、等价断言、互逆测试 | 不承载产品逻辑 |
| `tools/check_doc.py` | 文档机械校验 | 不构建、不运行 Rust |

### 3.4 核心不变量落点

| 不变量 | 落点 |
|---|---|
| `CircuitGraph` 是唯一真相 | 所有修改走 `GraphEditor`；`FlatNetlist` 是派生 |
| 导出/降级互逆 | `verilite-emit` 与 `verilite-core::lower` 共享端口名规则（§7.4） |
| 校验入口唯一 | `verilite-core::validate`，被编辑、加载、导入共同调用 |
| 激励与结构分离 | `StimulusConfig` 在 Project 级；`lower` 时按 `InstancePath` 填入 |
| 主时钟唯一 | `GraphEditor` 运行时校验 + `validate` 复检 |
| root 边界恒 Data | `GraphEditor` 拒绝非 Data；`validate` 复检 |
| Submodule 命名连接 | `verilite-emit` 固定 `.port(wire)` |
| 端口名三套规则 | 需求 §7.7 规则一/二/三；实现落点 §7.4 |
| 成功路径也回传诊断 | `from_json`/`import` 返回 `LoadedProject { project, diagnostics }`（§6.2.4、§6.4）；编辑路径经 `EditorHandle::take_diagnostics`（§6.6）；仿真路径经 `SimHandle::take_diagnostics`（§6.6） |
| **失败路径也回传诊断** | 自带 `Vec<Diagnostic>` 的 `LoadError::InvalidProject` / `ImportError::Validate` / `ImportError::Parse` / `ImportError::Elaborate` 直接汇入；不自带 `Vec<Diagnostic>` 的 `LoadError::Json` / `LoadError::VersionMismatch` / `ImportError::Io` 由 app 转诊断；全部由 app 汇入 Sink（§5.2、§5.6、§9.3） |

---

## 4. 数据模型

### 4.0 ID 类型别名

> **设计侧定义**。需求侧尚未定义 ID 别名；待需求 §7.8 补入后本节改为引用。在此之前，本节即唯一定义处。

```rust
pub type GraphId    = u64;
pub type NodeId     = u64;
pub type WireId     = u64;
pub type PortId     = u64;
pub type FlatNodeId = u32;
pub type SignalId   = u32;
```

**JSON 形态**（详见 §10.1.1）：作为 JSON 值时 `number`；作为 map 键时十进制字符串。

### 4.1 类型总览

| 类型 | 所属 crate | 角色 |
|---|---|---|
| `Logic4` / `LogicVec` | core | 四态值 / 位向量 |
| `Project` / `CircuitGraph` | core | 多图容器 / 单张电路 |
| `LoadedProject` | core | 加载/导入成功的载体：`Project` + 诊断全量（定义见 §6.2.4） |
| `Node` / `NodeKind` / `PrimitiveParams` | core | 节点与原语参数（定义见需求 §7.8） |
| `Port` / `Wire` / `LayoutData` | core | 端口 / 连线 / 布局 |
| `StimulusConfig` / `InstancePath` / `RemovedInstanceKey` | core | 激励配置 |
| `FlatNetlist` / `NodeStimulus` | core | 降级产物 |
| `SimEvent` / `Diagnostic` / `DiagCode` | core | 事件与诊断（DiagCode 见需求 §7.8） |
| `PortKind` / `Direction` / `Edge` / `ResetKind` / `ResizeMode` | core | 枚举（见需求 §7.8） |
| `EditError` / `LoadError` / `LowerError` | core | core 层错误 |
| `Simulator` / `SimConfig` / `StepOutcome` / `StepError` / `SimInitError` / `RebuildError` / `WaveSlice` / `TimeCursor` | sim | 仿真内核 |
| `ImportError` | frontend | 导入错误 |
| `EmitError` | emit | 导出错误 |
| `ApplyError` | app | 应用修改错误 |

### 4.2 Project 与 CircuitGraph

```rust
pub struct Project {
    pub graphs: HashMap<GraphId, CircuitGraph>,
    pub root: GraphId,
    pub stimulus: StimulusConfig,
    pub version: u32,
    pub next_graph_id: u64,
}

pub struct CircuitGraph {
    pub id: GraphId,
    pub name: String,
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

**约束**：ID 均为 `u64` 单调递增永不复用（FR-CG-11）；`name_index` 不序列化，加载后一次性重建（O(节点数)，计入 B3 预算）；`CircuitGraph.name` Project 内唯一（FR-CG-14）；`Node.name` 同图内唯一。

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
- **`Dff.init` 与 `reset_value` 位宽必须等于 DFF 数据位宽**；否则 `DffParamsInvalid`（FR-SIM-07）。
- `Dff` 归一化：`reset_value == init ⇒ None`（OQ-42）。
- **`reset: None` 时 `reset_value` 必须为 `None`**；否则 `DffParamsInvalid`。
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
- 分隔符 `/`；节点名不得含 `/`、`[`、`]`，由 `validate` 拒绝（`ParamInvalid`）。
- **`RemovedInstanceKey` 无时间戳**；加载时对无匹配实例条目立即诊断 `StimulusKeyOrphaned`（OQ-50）；编辑期删除实例后经工程级复检同样发出，恢复 / 清理条目后复检不再发出（§7.8）。
- **同一子图被父图多次实例化时，各 `InstancePath` 独立激励**（SC-10，需求 §4.6.9）。
- 序列化形态见 §10.1.1。

### 4.6 FlatNetlist

```rust
pub struct FlatNetlist {
    pub nodes: HashMap<FlatNodeId, FlatNode>,
    pub signals: HashMap<SignalId, Signal>,
    pub drivers: HashMap<SignalId, Vec<FlatNodeId>>,
    pub loads: HashMap<SignalId, Vec<FlatEndpoint>>,
    pub ends: HashMap<FlatEndpoint, SignalId>,
    pub instance_paths: HashMap<FlatNodeId, InstancePath>,
    pub stimulus: HashMap<InstancePath, NodeStimulus>,
}

/// 端口限定的连线端点：`port` 是 `FlatNode.ports` 的下标。
pub struct FlatEndpoint { pub node: FlatNodeId, pub port: u8 }

pub enum NodeStimulus {
    Clock { period_cycles: u64, primary: bool, running: bool },
    Reset { active_low: bool, value: Logic4 },
    Enable { value: Logic4 },
    Input(LogicVec),
}

pub struct Signal { pub width: u32 }
```

**约束**：`FlatNetlist` 是仿真内核唯一输入；降级时解析 `Project.stimulus` 按 `InstancePath` 填入；已删除实例键不填入，除非重新实例化匹配；`FlatNodeId`/`SignalId` 是降级分配的 `u32`，与 `NodeId` 不同域。 **连接索引（设计侧补充，需求 §7.3 只列最小字段）**：`drivers` 只登记 net 的驱动侧节点，够 §7.5 判多驱动，但**不够传播**——`propagate_downstream(signal, delta)` 要知道「哪些节点的哪个端口接在这根 net 上」，而 `FlatNode.ports` 只有端口元数据、不含 net，`Signal` 又按 OQ-34 不得带 `driver` 字段。故降级同趟再产出两张互逆索引：`loads[net] = [被驱动端口]` 是传播的唯一入口，`ends[(node, port)] = net` 是端点到 net 的正查表（求值取输入、写回找输出都靠它）。两者都可由降级期的连线还原，不新增真相源（`CircuitGraph` 仍是电路结构的唯一真相，需求 §6.3）。需求 §7 是「数据模型要点」，仅 §7.8 / §7.9 声明唯一定义处，故本补充按 §1.4「只影响内部实现即在本文记录」处理：不改需求文档、不改验收标准。

### 4.7 SimEvent 与 Diagnostic

> **`DiagCode` 定义见需求 §7.8**。本文档仅补充各变体的生产者与严重级（§9.2）。

```rust
pub struct SimEvent {
    pub time: u64,                 // tick
    pub cycle: Option<u64>,
    pub delta: u32,
    pub phase: Phase,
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
    pub viewport: Viewport,
    pub bookmarks: Vec<Bookmark>,
}
```

**约束**：不参与仿真语义；`Node` 不含位置字段（FR-CG-04）；完整序列化。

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
    LoadedProject --> Project
    LoadedProject --> Diagnostic
```

### 4.10 错误类型

```rust
// verilite-core/src/error.rs
pub enum EditError {
    Diagnostic(Diagnostic),   // 只作失败信号；携带 check_incremental_all 结果中的首条 Severity::Error
    UnknownGraph(GraphId),
    UnknownNode(NodeId),
    UnknownWire(WireId),
    HistoryEmpty,
}

pub enum LoadError {
    Json(serde_json::Error),                              // app 转诊断
    VersionMismatch { found: u32, expected: u32 },        // app 转诊断
    InvalidProject(Vec<Diagnostic>),                      // 仅当含 Severity::Error 时返回；全量诊断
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
    RunCyclesLimitExceeded { requested: u64, max: u64 },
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

**约定**：校验类失败一律通过 `Diagnostic` 携带原 `DiagCode`；`StepError` 由 app 转 `Diagnostic` 并**暂停仿真**。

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
    LOWER -->|降级后查询| W["clock_boundary_warnings"]
    W -->|Warning| DIAG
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
    participant Sink as DiagnosticSink(app)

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
    FE->>V: check_all(&Project)
    V-->>FE: Vec<Diagnostic>
    alt 无 Error
        FE-->>App: Ok(LoadedProject { project, diagnostics })
        App->>Sink: push 全部 diagnostics（含 Warning/Info）
        App->>App: 切换当前视图到新 Project
    else 含 Error
        FE-->>App: ImportError::Validate(diagnostics)
        App->>Sink: push 全部 diagnostics
    end
```

**关键决策**：导入必须经过 `validate`，未通过不改动当前 `Project`（FR-VF-01）；单模块 `.v` 即 root；root 尚无 primary 时按声明顺序置第一个 Clock 为 primary（OQ-52、OQ-61）；**root 端口名识别集见需求 FR-VF-11**；子模块端口按用法推断，不可唯一推断时报 `ParamInvalid`（需求 §4.6.11）；**成功路径通过 `LoadedProject.diagnostics` 回传诊断，失败路径通过 `ImportError::Validate(diagnostics)` 携带诊断；两者都由 app 汇入 Sink**（core/frontend 不直接访问 Sink）。

### 5.3 拼接编辑路径

```mermaid
sequenceDiagram
    participant U as 用户
    participant App as verilite-app
    participant EH as EditorHandle
    participant E as GraphEditor
    participant V as validate
    participant Sink as DiagnosticSink(app)

    U->>App: 拖入节点 / 连线 / 改参数 / 改名 / 删除
    App->>EH: editor()
    EH-->>E: GraphEditor（借用 project/history/revision/diagnostics）
    App->>E: 调用对应方法
    E->>E: 构造 Change（轻量）
    E->>V: check_incremental_all(&Project, &change)
    V-->>E: Vec<Diagnostic>
    E->>E: 追加到借用的 diagnostics（EditorHandle 所有）
    alt 无 Error
        E->>E: 构造 Command 并 apply + push（清 redo 栈）
        E->>E: *revision += 1
        E-->>App: Ok(返回值)
    else 含 Error
        E-->>App: Err(EditError::Diagnostic)（仅作失败信号，不 apply）
    end
    App->>EH: take_diagnostics()（每帧）
    EH-->>App: Vec<Diagnostic>（含 Error + Warning/Info）
    App->>Sink: push_many
```

**关键决策**：所有 GUI 修改走 `GraphEditor`（FR-CG-02）；`check_incremental_all(&Project, &Change)` 需要跨图查引用，参数必须是 `&Project`；撤销/重做基于 Command 逆操作，携带被删除对象完整快照，保证严格等价（FR-CG-07、需求 §9.2.2）；**`revision` 由 `EditorHandle` 唯一拥有，`GraphEditor` 只借用自增**；**编辑期全部诊断（含 Error）经 `GraphEditor` 的 `diagnostics` 借用暂存，由 `EditorHandle::take_diagnostics` 每帧取走汇入 Sink**；`EditError::Diagnostic` 只作失败信号与即时 UI 反馈，**app 不再单独 push `EditError::Diagnostic`**，避免与暂存重复。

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
            App->>Sim: step_event / step_delta / step_cycle
            Sim-->>App: Result<StepOutcome, StepError>
            App->>Sim: query_signal / query_waveform
            Sim-->>App: &LogicVec / WaveSlice
            App->>GUI: 绘制
        end
    else 失败
        App->>App: 诊断面板
    end
```

**关键决策**：降级成功但 Clock 边界未连接时，**降级成功**，Warning 由 `clock_boundary_warnings` 产生并汇入诊断（FR-SIM-12、OQ-59）；无主时钟图 `step_cycle` 返回 `Err(NoPrimaryClock)`；`rebuild` 失败保留旧网表（FR-SIM-11）。

### 5.5 导出路径

```mermaid
sequenceDiagram
    participant App as verilite-app
    participant Emit as verilite-emit
    participant N as naming
    participant M as Mapper

    App->>Emit: emit(&Project, graph_id)
    Emit->>N: 端口名规则二/三 + 导出顺序
    N-->>Emit: 端口名映射
    Emit->>M: 逐 NodeKind 映射（需求 §4.6.10）
    alt 全部可推断且导入能力已交付
        M-->>Emit: Verilog 文本
        Emit-->>App: Ok
    else 不可推断 PortKind / Enable 边界导入未交付
        M-->>Emit: Err(EmitError::ParamInvalid / EnableBoundaryUnsupported)
        Emit-->>App: Err
    end
```

### 5.6 保存/加载路径

```mermaid
sequenceDiagram
    participant App as verilite-app
    participant P as Project
    participant V as validate
    participant Sink as DiagnosticSink(app)

    App->>P: to_json(&self)
    P-->>App: String（pretty + 键排序，见 §10.1.1）
    App->>P: from_json(&str) → Result<LoadedProject, LoadError>
    alt JSON 解析失败
        P-->>App: Err(LoadError::Json)
        App->>Sink: push 转换后的诊断
    else JSON 解析成功
        P->>P: 检查 version
        alt 版本不匹配
            P-->>App: Err(LoadError::VersionMismatch)
            App->>Sink: push 转换后的诊断
        else 版本匹配
            P->>P: 一次性重建 name_index
            P->>V: check_all(&Project)
            V-->>P: Vec<Diagnostic>
            alt 无 Error
                P-->>App: Ok(LoadedProject { project, diagnostics })
                App->>Sink: push 全部 diagnostics（含 Warning/Info）
            else 含 Error
                P-->>App: Err(LoadError::InvalidProject(diagnostics))
                App->>Sink: push 全部 diagnostics
            end
        end
    end
```

**关键决策**：加载后执行与编辑 API 同一套校验（OQ-58）；`version` 不匹配 P0 = 拒绝加载 + `VersionMismatch`；`name_index` 加载后一次性重建；**仅当诊断含 `Severity::Error` 时拒绝加载**；**成功路径通过 `LoadedProject.diagnostics` 回传诊断，失败路径通过 `LoadError::InvalidProject(diagnostics)` 携带诊断；`LoadError::Json` / `LoadError::VersionMismatch` 由 app 转诊断——三者都由 app 汇入 Sink**。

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
    EH->>EH: revision += 1
    App->>App: is_pending() == true
    App->>App: 暂停仿真
    U->>App: 点击「应用修改」
    App->>L: (&Project, root)
    alt 降级失败
        L-->>App: LowerError
        App->>App: 保留旧网表与 pending，诊断面板报错
    else 降级成功（只降级，不提交）
        L-->>App: FlatNetlist
        App->>S: rebuild(netlist)（无句柄则 Simulator::new）
        S->>S: init_check 在任何改动之前
        alt 延续成功
            S->>S: 按 InstancePath 匹配旧状态；历史与事件桶整块作废
            S-->>App: Ok
            App->>EH: mark_applied()：applied_snapshot = project.clone(); applied_revision = revision
            App->>App: break_at = 当前 tick；forget_run()；复位标记清除
        else 延续失败
            S-->>App: Err(RebuildError::IncompatibleNetlist)
            App->>App: 旧句柄原样放回；不提交，pending 保留，诊断面板报错
        end
    end
```

**关键决策**：

- `pending` 唯一归属 app `EditorHandle`；判定 `revision != applied_revision`。**GUI 每帧顶部先判 `is_pending()` 即暂停**，不等「应用修改」：pending 期间画布上是新图、句柄跑的是旧网表，再推进就把两者错开。
- **匹配键：`InstancePath`（末段即节点名；`FlatNode` 无 name 字段）**。
- **匹配上的 DFF 保留状态；匹配不上（改名、位宽变了）初始化为 X 而不是 `init`**——`init` 是上电初值，「新网表里没有这个实例」不等于「它从没上过电」。**运算/LUT/Const 保持参数**（由新网表重算或重播种）；**Clock/Reset/Enable 从 `FlatNetlist.stimulus` 恢复**（需求 §4.6.2）。
- **Input 的待生效值不携带旧内核队列**：排队值是激励的派生态（`eval::seed` 按 `NodeStimulus::Input` 现算，排队期间该 net 取 Z），而面板写的正是 `Project.stimulus`。携带旧队列会把用户刚写入的目标值盖掉，故「保留待生效值」在实现上等于**按新网表的激励重新排队**（D-11）。
- **波形历史 P0 清空并标记断点**：断点是 app 侧的 tick 标记（与 §7.7 的复位竖线同一机制、颜色相异），内核不为此新增接口；首次建句柄没有「被清空的历史」，不标。
- **事件桶整块作废后重锚**：桶里排的是旧 net 的 delta 事件与旧激励写入，换网表后一条都不该再落地；重排以当前 tick 为**上升沿**，与 `new()` 的 tick 0 上升沿同一口径（`eval::seed` 把运行中的主时钟播种为低）。
- **结构校验在任何改动之前**：`rebuild` 与 `Simulator::new` 共用同一组 `init_check`；不合法即整次拒绝，失败后旧状态一字未动（§9.3「rebuild 失败保留旧网表」）。
- **降级与提交分两步**：`EditorHandle::apply()` 只降级出网表，`mark_applied()` 才推进 `applied_revision`。合一的话，rebuild 被拒时 pending 已被清、用户改动无处可退（§6.6）。
- 撤销/rebuild **不回滚仿真时间**：`tick` 与 `cycle` 都沿用；周期变了之后新的 `cycle` 增量按新周期计，本版不重算历史周期号。

---

## 6. 接口设计

### 6.1 公共 API 概览

| crate | 公共模块 | 主要类型/函数 |
|---|---|---|
| `verilite-core` | `logic`、`graph`、`project`、`editor`、`validate`、`netlist`、`stimulus`、`layout`、`diag`、`naming`、`error` | `Logic4`、`LogicVec`、`CircuitGraph`、`Project`、`LoadedProject`、`GraphEditor`、`validate::check`、`validate::check_all`、`validate::check_incremental`、`validate::check_incremental_all`、`FlatNetlist`、`lower_to_flat`、`clock_boundary_warnings`、`InstancePath`、`LayoutData`、`Diagnostic`、`naming`、`port_specs`、`PortSpec`、`EditError`、`LoadError`、`LowerError` |
| `verilite-sim` | `sim`、`eval`、`schedule`、`history`、`error` | `Simulator`、`SimConfig`、`StepOutcome`、`StepError`、`SimInitError`、`RebuildError`、`WaveSlice`、`TimeCursor` |
| `verilite-frontend` | —（自 T2-07 收口：`ast`、`lex`、`parse`、`span`、`elaborate`、`import` 六个模块全部降为 crate 内可见，口径见 §6.4「收口时点」条；端口推断与 Resize 插入落在 `elaborate` 内，不另设 `infer`） | `import`、`ImportError`、`LoadedProject`（`pub use verilite_core::LoadedProject;` 再导出） |
| `verilite-emit` | `emit`、`naming` | `emit`、`EmitError` |
| `verilite-app` | `app`、`ui`、`bridge`、`error`、`diag` | `VeriliteApp`、`SimHandle`、`EditorHandle`、`ApplyError`、`DiagnosticSink` |
| `tools/check_doc.py` | — | CLI（**检查对象 001/002/003 三份**；**A 系列 16 条机械项 + K 系列 7 条 = 23 条**，口径见 CHANGELOG 附录 A 与 `003_tasks.md` §18；A5b 待源码、A9b 人工、A11/A12/A13 待需求定义，均不计入） |

### 6.2 `verilite-core`

#### 6.2.1 图编辑 API（`GraphEditor`）

```rust
pub struct GraphEditor<'a> {
    project: &'a mut Project,
    history: &'a mut CommandHistory,
    revision: &'a mut u64,                       // 唯一计数器在 EditorHandle，此处只借用自增
    diagnostics: &'a mut Vec<Diagnostic>,        // 编辑期全部诊断（含 Error）暂存；由 EditorHandle::take_diagnostics 取走
}

impl<'a> GraphEditor<'a> {
    pub fn add_node(&mut self, graph: GraphId, kind: NodeKind, name: &str, params: PrimitiveParams) -> Result<NodeId, EditError>;
    pub fn remove_node(&mut self, graph: GraphId, id: NodeId) -> Result<(), EditError>;
    pub fn rename_node(&mut self, graph: GraphId, id: NodeId, new_name: &str) -> Result<(), EditError>;
    pub fn set_params(&mut self, graph: GraphId, id: NodeId, params: PrimitiveParams) -> Result<(), EditError>;
    pub fn move_node(&mut self, graph: GraphId, id: NodeId, pos: [f32; 2]) -> Result<(), EditError>;

    pub fn connect(&mut self, graph: GraphId, from: (NodeId, PortId), to: (NodeId, PortId)) -> Result<WireId, EditError>;
    pub fn disconnect(&mut self, graph: GraphId, wire: WireId) -> Result<(), EditError>;

    pub fn create_subgraph(&mut self, name: &str) -> Result<GraphId, EditError>;
    pub fn delete_subgraph(&mut self, graph: GraphId) -> Result<(), EditError>;
    pub fn instantiate_submodule(&mut self, parent: GraphId, child: GraphId, name: &str) -> Result<NodeId, EditError>;

    pub fn set_clock(&mut self, path: InstancePath, s: ClockStimulus) -> Result<(), EditError>;
    pub fn set_reset(&mut self, path: InstancePath, s: ResetStimulus) -> Result<(), EditError>;
    pub fn set_enable(&mut self, path: InstancePath, s: EnableStimulus) -> Result<(), EditError>;
    pub fn set_input(&mut self, path: InstancePath, value: LogicVec) -> Result<(), EditError>;

    pub fn recover_removed_key(&mut self, key: &RemovedInstanceKey) -> Result<(), EditError>;
    pub fn clear_removed_key(&mut self, key: &RemovedInstanceKey) -> Result<(), EditError>;

    pub fn undo(&mut self) -> Result<(), EditError>;
    pub fn redo(&mut self) -> Result<(), EditError>;
    pub fn can_undo(&self) -> bool;
    pub fn can_redo(&self) -> bool;
}
```

**语义**：

- 每个方法先构造 `Change`（轻量），调用 `validate::check_incremental_all(&Project, &Change)`，把**全部诊断（含 Error）**追加到 `self.diagnostics`；无 Error 时构造 `Command`、`apply`、`push`、`*revision += 1`；含 Error 时返回 `EditError::Diagnostic`（只作失败信号，**不 apply**；携带 `check_incremental_all` 结果中的**首条** `Severity::Error`；全量诊断在 `EditorHandle.diagnostics`）。
- **`undo`/`redo` 同样 `*revision += 1`**（否则撤销后 pending 不更新）。
- `rename_node` 触发 `StimulusConfig` 键迁移（FR-CG-16）；Submodule 改名是前缀递归迁移。
- `remove_node` 触发级联删除；对 Submodule 实例不删子图（OQ-15）；同时将该实例的 `InstancePath` 加入 `removed_instance_keys`（见 §7.1 `RemoveNode.added_removed_key`）。
- `set_params` 对 `Dff` 执行归一化与位宽校验；不合法报 `DffParamsInvalid`。对 `Lut` 检查真值表是否含 X；含 X 报 `LutXTableUnsupported`。
- `add_node` 对 `Clock/Reset/Enable` 在子图报 `SourceNodeNotRoot`；root 第二个 primary 报 `PrimaryClockConflict`；root 边界非 Data 或保留名报 `ParamInvalid`。
- `recover_removed_key` 与 `clear_removed_key` 是 FR-GUI-24「恢复」/「清理」的唯一内核入口：两者都**只丢弃 `removed_instance_keys` 条目，不回填激励值**（值在删除时已随快照移除，§7.1 `RemoveNode.removed_stimulus_keys`）。「恢复」的准入 = 路径当前解析到的节点是 `NodeKind::Submodule` 且其 `SubmoduleRef.graph == key.graph`（§7.8 匹配口径），不满足报 `ParamInvalid` 并返回 `EditError::Diagnostic`；「清理」不做该前置。**不新增 `Change` 变体**：两者复用 `Change::StimulusSet { path }`，其 `incremental_scope` 是工程级、回落到全量 `check_project`，故条目移除后该路径不再出 `StimulusKeyOrphaned`（§9.2）。二者都是 `Command::DropRemovedKey { index, key }`：记 `Vec` 下标，undo 原位插回。
- **无 `commit` 方法**：pending 由 `EditorHandle` 通过 `revision` 与 `applied_revision` 比较推导。

**端口形状表（`port_specs` / `PortSpec`，T2-03 起公开）**：

```rust
pub struct PortSpec {
    pub name: String,
    pub direction: Direction,
    pub width: u32,
    pub kind: PortKind,
}

pub fn port_specs(
    graphs: &HashMap<GraphId, CircuitGraph>,
    kind: NodeKind,
    params: &PrimitiveParams,
) -> Vec<PortSpec>;
```

- **唯一定义处**：节点的端口名、方向、槽位顺序与默认位宽只由本函数给出，`add_node` / `set_params` / `instantiate_submodule` 与 `verilite-frontend` 的 `elaborate` 共用同一份；端口名仍按 §6.2.5 `naming::node_port_name` 生成，本函数不另立命名规则。这是 §6.2.2 `check_submodule_port` 能逐项比对的前提——两侧若各写一份形状表，校验就退化成自说自话。
- **取图集而非 `&Project`**：`Submodule` 的端口形状要看子图边界，而 `elaborate` 建图期间子图尚未并入 `Project`，故入参是**已完成子图**的图集。建图顺序因此是「先建子图、再建父图」，父图读到的图集不含半成品。
- **默认位宽可被调用方改写**：返回的是默认形状（如 `Slice` 的输入默认 `msb + 1` 位、`Dff` 的数据端口默认 1 位），调用方按实际信号位宽改写 `width` 字段；**名字、方向与槽位顺序不得改写**，否则 §6.2.5 的命名规则与 §6.2.2 的校验口径就断了。`elaborate` 只改 `width`。

#### 6.2.2 不变量校验（`validate`）

```rust
pub mod validate {
    // 全部诊断，不判定成败
    pub fn check_all(project: &Project) -> Vec<Diagnostic>;

    // 当且仅当存在 Severity::Error 时返回 Err；Err 的 Vec 携带本次全部诊断（含 Warning/Info）
    pub fn check(project: &Project) -> Result<(), Vec<Diagnostic>>;

    // 单次变更的全部诊断，不判定成败
    pub fn check_incremental_all(project: &Project, change: &Change) -> Vec<Diagnostic>;

    // 仅 Severity::Error 构成 Err；Warning/Info 不构成失败
    pub fn check_incremental(project: &Project, change: &Change) -> Result<(), Diagnostic>;

    pub fn check_root_boundary(project: &Project, graph: GraphId, node: &Node) -> Result<(), Diagnostic>;
    pub fn check_submodule_port(project: &Project, parent: GraphId, node: &Node) -> Result<(), Diagnostic>;
}
```

| 校验项 | `DiagCode` | 严重级 | 处置 |
|---|---|---|---|
| 源节点位置（Clock/Reset/Enable 只在 root） | `SourceNodeNotRoot` | Error | 拒绝 |
| root primary 唯一 | `PrimaryClockConflict` | Error | 拒绝 |
| root 边界 `port_kind` 必须为 Data | `ParamInvalid` | Error | 拒绝 |
| root 边界名不得使用保留名集 | `ParamInvalid` | Error | 拒绝 |
| Submodule 端口 PortKind 与子图边界一致（算法见需求 §4.6.11） | `ParamInvalid` | Error | 拒绝 |
| 子图被引用时删除 | `SubgraphReferenced` | Error | 拒绝；诊断含引用位置 |
| LUT 真值表含 X | `LutXTableUnsupported` | Error | 拒绝 |
| DFF 参数归一化（init/reset_value/edge/enable） | `DffParamsInvalid` | Error | 拒绝 |
| DFF init/reset_value 位宽 ≠ 数据位宽 | `DffParamsInvalid` | Error | 拒绝 |
| DFF `enable=true` 但无 Enable 源驱动（阶段 1a） | `ParamInvalid` | Error | 拒绝 |
| 连线位宽不匹配 | `WidthMismatch` | Error | 拒绝 |
| `InstancePath` 含禁用字符或键冲突 | `ParamInvalid` | Error | 拒绝 |
| `next_*_id` 单调递增 | `Other` | Error | 拒绝 |
| `name` 图内唯一、`CircuitGraph.name` Project 内唯一 | `Other` | Error | 拒绝 |
| 多驱动（编辑期，P1/阶段 2） | `MultiDriver` | Warning | 不阻止连接；GUI 高亮 |
| `InstancePath` 与 `StimulusConfig` 一致性 | `StimulusKeyOrphaned` | Info | 不拒绝；加载与编辑期提示 |

**语义**：

- `check_all` 返回全部诊断（含 Warning/Info），**不判定成败**；加载与导入路径调它，结果随 `LoadedProject.diagnostics` 返回（成功）或 `LoadError::InvalidProject` / `ImportError::Validate` 携带（失败），由 **app** 汇入 `DiagnosticSink`；core/frontend 不直接访问 Sink。
- `check` = `check_all` 的 Error 过滤包装：**当且仅当存在 `Severity::Error` 时返回 `Err`**，`Err` 的 `Vec` 携带本次全部诊断（含 Warning/Info）；只有 Warning/Info 时返回 `Ok(())`。
- `check_incremental_all` 返回单次变更的全部诊断，**不判定成败**；编辑路径调它，结果由 `GraphEditor` 暂存到 `diagnostics`，最终由 `EditorHandle::take_diagnostics` 取走汇入 Sink。
- `check_incremental` 是 `check_incremental_all` 的 Error 过滤包装：仅 `Severity::Error` 构成 `Err`。
- 表中「处置」列**以「拒绝」开头**当且仅当严重级为 `Error`；「不阻止连接」「不拒绝」均不以「拒绝」开头，只产生 Warning/Info，**不得进入 `Err` 判定**。

#### 6.2.3 降级（`lower_to_flat` + `clock_boundary_warnings`）

```rust
pub fn lower_to_flat(project: &Project, root: GraphId) -> Result<FlatNetlist, LowerError>;

// Clock 边界未连接不作为 LowerError；改为纯查询
pub fn clock_boundary_warnings(netlist: &FlatNetlist) -> Vec<Diagnostic>;
```

**语义**：

- 深度优先展开，生成 `FlatNode`、`Signal`、`drivers`。
- 解析 `Project.stimulus` 按 `InstancePath` 填入；`removed_instance_keys` 中无匹配实例条目不填入。
- **Clock 边界未连接：降级成功**；`clock_boundary_warnings` 返回 `ClockBoundaryUnconnected` Warning 列表；sim 层对该实例 DFF 按「clk 恒 Z→X，DFF 保持」处理（FR-SIM-12、OQ-59）。
- 层次成环：`LowerError::CycleDetected`。

#### 6.2.4 `Project` 加载/保存

```rust
pub struct LoadedProject {
    pub project: Project,
    pub diagnostics: Vec<Diagnostic>,   // check_all 全量结果，含 Warning/Info
}

impl Project {
    pub fn to_json(&self) -> Result<String, serde_json::Error>;
    pub fn from_json(s: &str) -> Result<LoadedProject, LoadError>;
    pub fn current_version() -> u32;
}
```

序列化约定见 §10.1.1。

**语义**：

- `from_json` 成功时返回 `LoadedProject`：`diagnostics` 是 `check_all` 全量结果，**必须由调用方（app）汇入 `DiagnosticSink`**；core 不直接访问 Sink。
- 仅当 `diagnostics` 中含 `Severity::Error` 时返回 `Err(LoadError::InvalidProject(diagnostics))`；**`Err` 分支的诊断同样由 app 汇入 Sink**。
- `from_json` 的 `LoadError::Json` / `LoadError::VersionMismatch` 变体**不自带 `Vec<Diagnostic>`**，由 app 按 §9.3「app 转换」条转为 `Diagnostic` 后 push。
- `to_json` 不做校验，只序列化。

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

实现与三套规则对应见 §7.4。

#### 6.2.6 `CommandHistory`

```rust
pub struct CommandHistory {
    undo: VecDeque<Box<dyn Command>>,
    redo: VecDeque<Box<dyn Command>>,
    max_depth: usize,   // 100
}

impl CommandHistory {
    pub fn new(max_depth: usize) -> Self;
    pub fn push(&mut self, cmd: Box<dyn Command>);
    pub fn undo(&mut self, project: &mut Project) -> Result<(), EditError>;
    pub fn redo(&mut self, project: &mut Project) -> Result<(), EditError>;
    pub fn can_undo(&self) -> bool;
    pub fn can_redo(&self) -> bool;
    pub fn clear(&mut self);
    pub fn len(&self) -> usize;
}
```

**语义**：

- `push`：入 undo 队尾，**并清空 redo 栈**（新编辑使旧 redo 分支失效）；超 `max_depth` 时丢弃 **undo 队首**（最旧），不拒绝 push。
- `undo`：弹 undo 队尾 → `cmd.undo(project)` → 压入 redo 队尾；空栈返回 `Err(EditError::HistoryEmpty)`。
- `redo`：弹 redo 队尾 → `cmd.apply(project)` → 压回 undo 队尾；空栈返回 `Err(EditError::HistoryEmpty)`。
- `len()`：返回 **undo 栈深度**（不含 redo）；`can_undo`/`can_redo` 即对应栈非空。
- `clear()`：两栈皆清；由 `EditorHandle::discard` 调用。
- `revision` 自增不在本类型内：由 `GraphEditor::undo/redo` 执行（§6.2.1）。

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

    // 三个方法统一 Result；都可能返回 StepError
    pub fn step_event(&mut self) -> Result<StepOutcome, StepError>;
    pub fn step_delta(&mut self) -> Result<StepOutcome, StepError>;
    pub fn step_cycle(&mut self) -> Result<StepOutcome, StepError>;

    pub fn query_signal(&self, id: SignalId) -> &LogicVec;
    pub fn query_waveform(&self, id: SignalId) -> WaveSlice<'_>;
    pub fn drain_events(&mut self) -> Vec<SimEvent>;
    pub fn drain_diagnostics(&mut self) -> Vec<Diagnostic>;
    pub fn run_reset_sequence(&mut self) -> Result<StepOutcome, StepError>;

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

- `step_event`：推进一个事件；空队列是正常静止态，返回 `StepOutcome::empty()`（**不报 `DeltaLimitExceeded`**）；`DeltaLimitExceeded` 只在 delta 计数达上限时返回。
- `step_delta`：当前 tick 内推进一个 delta；同样 `Result`。
- `step_cycle`：推进一个主时钟周期（2 tick）；无主时钟 `Err(NoPrimaryClock)`。
- `rebuild`：按 `InstancePath` 匹配旧状态；**匹配上的 DFF 保留状态；匹配不上初始化为 X（不是 `init`）；运算/LUT/Const 保持参数；Input 的待生效值按新网表 `FlatNetlist.stimulus` 重新排队（排队值是激励的派生态，不携带旧内核队列）；Clock/Reset/Enable 从 `FlatNetlist.stimulus` 恢复**（需求 §4.6.2）。**结构校验（`init_check`）在任何改动之前**，与 `new` 同一组检查；失败 = `Err(RebuildError::IncompatibleNetlist)` 且旧状态一字未动。成功则**时间游标一格不回滚、波形历史整块清空、事件桶整块作废后以当前 tick 为重锚上升沿**——断点标记归 app（§5.7、§7.7）。
- `run_reset_sequence`：按需求 §4.6.6 五步执行；返回 `Result<StepOutcome, StepError>`，步骤 3/5 的推进**走带 delta_limit 计数的内部推进**，超限立即 `Err(DeltaLimitExceeded)` 并保留状态。
- **`run_cycles` 不在内核接口**：由 app `SimHandle` 组合 `step_cycle`/`step_delta` 实现（FR-SIM-05）。
- **`run_reset_sequence` 是设计侧对 FR-SIM-05 接口枚举的扩展**：复位序列第 1 步 `write_init` 是内核私有操作，公共 `step_*` 无法组合，故必须留在内核（与 `run_cycles` 相反）。需求 FR-SIM-05 描述列尚未列入该方法，**待需求侧登记**；在此之前以本节 + 需求 §4.6.6 五步为实现依据。
- **`StepOutcome.diagnostics` 是本次步进的诊断副本（只读视图）；累积队列由 `drain_diagnostics` 取走。app 只 push `SimHandle::take_diagnostics` 的结果，不重复 push `StepOutcome.diagnostics`。**

### 6.4 `verilite-frontend`

```rust
pub fn import(path: &Path) -> Result<LoadedProject, ImportError>;

pub enum ImportError {
    Io(std::io::Error),
    Parse(Vec<Diagnostic>),
    Elaborate(Vec<Diagnostic>),
    Validate(Vec<Diagnostic>),   // 仅当含 Severity::Error 时返回
}
```

**P0 公共接口只有 `import`**（对外承诺不变）。原计划由 `infer` 模块承载的 `InferredPort`/`infer_*` **不再单设**：T2-05 的端口推断落在 `elaborate` 内（口径见 §7.6「子图边界 PortKind 推断」条）。**理由**：推断要读建图期的线网驱动表（Output 纯直通判定）与 `always` 映射时收集的用法证据，两者都是 `elaborate` 的私有中间态；抽成独立模块要么把这些中间态公开、要么在 `Project` 上二次重建证据，两条都比就地推断更脆。`InferredPort`/`infer_*` 在需求与本文件里**从未给出签名或字段定义**，只是占位名，且本条原文即写明「P0 签名不引用」，故取消它不改任何对外承诺。

**阶段 2 的在途接口（T2-02 交付，T2-07 已收口）**：`parse` 与其配套类型曾在阶段 2 公开，供 §5.2 的 `elaborate` 与集成测试使用；`import` 交付后已收口——不改变上一条对外承诺。

```rust
pub fn parse(source: &Source) -> Result<Ast, Vec<Diagnostic>>;
```

- **模块划分**：`ast`（语法树：只有形状，不含推断结论）、`lex`（词法）、`span`（`Source` 与 `Span`）、`parse`（`lex` + 递归下降）、`elaborate`（`Ast` → `Project`，T2-03 / T2-04 / T2-05 / T2-06 已交付，端口推断与 Resize 插入含在内）。`Ast` 落点是 `ast`：语法树先于端口推断存在。**不设 `infer` 模块**，理由见上「P0 公共接口只有 `import`」条。
- **收口时点（T2-07 已交付）**：`parse` / `elaborate` / `instance_paths` 与上述五个模块已降为 crate 内可见，对外只剩 `import`、`ImportError` 与 `pub use verilite_core::LoadedProject;` 的再导出（调用方取返回类型不必再直接依赖 core）。**收口抽掉的隐含前提不是可见性而是测试布局**——「集成测试能用 `verilite_frontend::parse`」随之不成立，故 `verilite-frontend/tests/parse.rs` 与 `tests/elaborate.rs` 两份判据测试内移为 `src/parse_tests.rs`、`src/elaborate_tests.rs`（宿主文件里 `#[cfg(test)] #[path = "…"] mod tests;`），文件名与内容逐字保留（git 认成 rename）、只改 crate 内路径前缀；frontend 的判据由此从「集成」变「单元」、套件数净减 2。收口同时逼出一次死代码清理：`Ident::new` / `Span::join` 全仓零引用即删除，`Dir::Inout` 永不被构造故删变体，`instance_paths` 与其私有 `walk` 只被内移的层次判据使用故降 `#[cfg(test)]`——留着 `pub` 就等于没收口。
- **P0 一次只报第一条**：解析在首个失败点停止，不做错误恢复、不跳过续扫，故失败时诊断向量的长度恒为 1。
- **定位必填**：`Diagnostic.source` 一律填 `SourceLoc`，`message` 内嵌「（文件:行:列）」并在其后附该偏移所在行的原文。解析期只携带字节偏移，偏移→行 / 列由 `Source` 构造时一次算好的行首偏移表现算，避免每条诊断重扫全文。
- **两个 `DiagCode` 的划分口径**：**不是合法 Verilog**（期望 token 不匹配、缺 `;`、非法字符、注释未闭合、空文件）才是 `ParseError`；**合法 Verilog 但不在导入子集内**一律 `UnsupportedSyntax`。两者同为 Error、生产者同为 frontend::parse，与 §9.2 一致。
- **拒收即报错，不静默降级**：子集外的构造一律出一条诊断并写明需求出处，不映射为近似节点（需求 FR-VF-01 的「零新增 IR」反向保证边界与样例集一对一）。

**阶段 2 的在途接口（T2-03 交付，T2-04 / T2-05 / T2-06 续写，T2-07 已收口）**：`elaborate` 与 `instance_paths` 同 `parse` 一样曾在阶段 2 公开，供 `import` 与集成测试使用，收口情况见上一条。

```rust
pub fn elaborate(ast: &Ast, source: &Source) -> Result<Project, Vec<Diagnostic>>;
pub fn instance_paths(project: &Project) -> Vec<(InstancePath, GraphId)>;
```

- **失败只带第一条**：与 `parse` 同口径——展开在首个失败点停止，不做错误恢复、不跳过续扫，故 `Err` 的诊断向量长度恒为 1。`ImportError::Elaborate(Vec<Diagnostic>)` 因此在本阶段只装一条，`import` 落地后也不改这个长度口径。
- **`source` 只用于定位**：`Ast` 的 `Span` 只带字节偏移，`elaborate` 自身不读文件；`Source` 提供偏移→行 / 列与该行原文，诊断的 `source` 字段与 message 内嵌格式与 `parse` 逐字相同（见上「定位必填」条）。
- **`instance_paths` 的路径口径**：从 `project.root` 深度优先遍历，只列 `NodeKind::Submodule` 节点，路径是各级 `Node.name` 链（root 层节点即单段路径），与 §6.2.3 `lower_to_flat` 的 `InstancePath` 同源；同层按 `NodeId` 升序，遇已在栈上的子图即跳过（不报环，环在展开期已拒收）。**实例路径是降级后叶子路径的前缀**：`lower_to_flat` 给每个非 Submodule 叶子节点的路径是「实例路径 + 该节点名」，故两者可直接按前缀对齐。
- **本阶段不产出的东西**：不做自动布局（属 T2-08）。**`Resize` 自 T2-06 起插入**（口径见 §7.6「宽度适配与 Resize 插入」条）。**边界 `PortKind` 自 T2-05 起不再一律 `Data`**：root 边界仍恒 `Data`（三类源已是源节点、不再是边界），子图边界按用法推断（口径见 §7.6「子图边界 PortKind 推断」条），父图 `Submodule` 端口随子图边界同步。子图边界推断出的 Clock/Reset **不写激励**——其值来自父图连线（需求 §4.6.9 的「纯连接」语义），`stimulus` 仍只含 root 源节点。**`Project.stimulus` 自 T2-04 起不再为空**：root 的保留名输入端口已识别为源节点并写入激励默认值（口径见 §7.6「root 端口名识别与 primary 置位」条），但 `inputs` 仍为空——Input 的待生效值属需求 §4.6.1 的编辑期语义，导入侧不猜初值。详见 §7.6「展开口径」末条。

**语义**：

- 成功时返回 `LoadedProject`：`diagnostics` 是 `check_all` 全量结果，**必须由调用方（app）汇入 `DiagnosticSink`**；frontend 不直接访问 Sink。
- 仅当 `diagnostics` 中含 `Severity::Error` 时返回 `Err(ImportError::Validate(diagnostics))`；**`Err` 分支的诊断同样由 app 汇入 Sink**。
- `ImportError::Io` 变体**不自带 `Vec<Diagnostic>`**，由 app 按 §9.3「app 转换」条转为 `Diagnostic` 后 push；`ImportError::Parse` / `ImportError::Elaborate` / `ImportError::Validate` 自带 `Vec<Diagnostic>`，由 app 直接汇入 Sink，不重复转换。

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

**Async-Reset Dff 边界**：导出可读、回读报错（由 frontend 产生 `ImportError::Validate` 携带 `ParamInvalid`，**不产生 `EmitError`**）；**不计入 FR-CG-06 互逆范围**（OQ-83）。该规则与 §7.4 一致。

### 6.6 `verilite-app` 与内核交互契约

```rust
pub const DEFAULT_RUN_CYCLES_MAX: u64 = 1_000_000;  // 需求 FR-GUI-09「运行 N」上限
pub const DEFAULT_FRAME_BUDGET: u32 = 256;          // §7.7 的每帧预算 M

pub struct SimHandle {
    sim: Simulator,
    run_cycles_max: u64,   // 默认取 DEFAULT_RUN_CYCLES_MAX（app 配置，等于需求 FR-GUI-09 的「运行 N」上限 10^6）
    frame_budget: u32,     // 默认取 DEFAULT_FRAME_BUDGET（§7.7 的每帧预算 M，单位 = 一次 `step_*` 调用）
    pending_remaining: Option<u64>,  // 分片续跑剩余步数
}

impl SimHandle {
    pub fn new(netlist: FlatNetlist, config: SimConfig, run_cycles_max: u64, frame_budget: u32) -> Result<Self, SimInitError>;
    pub fn step_event(&mut self) -> Result<StepOutcome, StepError>;
    pub fn step_delta(&mut self) -> Result<StepOutcome, StepError>;
    pub fn step_cycle(&mut self) -> Result<StepOutcome, StepError>;
    pub fn run_cycles(&mut self, n: u64) -> Result<StepOutcome, StepError>;
    pub fn advance_run(&mut self) -> Result<StepOutcome, StepError>;
    pub fn pending_cycles(&self) -> Option<u64>;
    pub fn query_signal(&self, id: SignalId) -> &LogicVec;
    pub fn query_waveform(&self, id: SignalId) -> WaveSlice<'_>;
    pub fn take_events(&mut self) -> Vec<SimEvent>;
    pub fn take_diagnostics(&mut self) -> Vec<Diagnostic>;
    pub fn rebuild(&mut self, netlist: FlatNetlist) -> Result<(), RebuildError>;   // 转内核 `Simulator::rebuild`：换网表但保留状态；失败时句柄不变（§5.7）
    pub fn run_reset_sequence(&mut self) -> Result<StepOutcome, StepError>;
    pub fn has_primary_clock(&self) -> bool;
    pub fn time(&self) -> TimeCursor;
}

/// §6.7 的 `StepError` → `DiagCode` 映射在 app 侧的落地入口。
pub fn step_error_diagnostic(e: &StepError) -> Diagnostic;

pub struct EditorHandle {
    project: Project,
    history: CommandHistory,
    revision: u64,
    applied_revision: u64,
    applied_snapshot: Project,   // mark_applied() 时保存；discard() 恢复
    diagnostics: Vec<Diagnostic>, // GraphEditor 暂存（含 Error）；take_diagnostics 取走
}

impl EditorHandle {
    pub fn new(project: Project) -> Self;   // revision = applied_revision = 0；applied_snapshot = project.clone()；history = CommandHistory::new(100)；diagnostics = vec![]
    pub fn editor(&mut self) -> GraphEditor<'_>;
    pub fn project(&self) -> &Project;
    pub fn is_pending(&self) -> bool;            // revision != applied_revision
    pub fn revision(&self) -> u64;
    pub fn applied_revision(&self) -> u64;
    pub fn apply(&mut self) -> Result<FlatNetlist, ApplyError>;   // 只降级出网表，不提交；提交动作是 `mark_applied()`，由 app 在 rebuild 成功后调用
    pub fn mark_applied(&mut self);       // applied_snapshot = project.clone(); applied_revision = revision
    pub fn discard(&mut self);             // 恢复 applied_snapshot + 清 history + revision = applied_revision + 清 diagnostics
    pub fn take_diagnostics(&mut self) -> Vec<Diagnostic>;   // 每帧由 app 取走，汇入 DiagnosticSink
}
```

**约束**：

- GUI 只通过 `SimHandle`/`EditorHandle` 与内核交互。
- **`run_cycles` 只在 `SimHandle`**（app 层组合语义）；准入、分片与剩余计数的完整契约见本节末「`run_cycles` 的准入与分片契约」，帧预算 M 的 UI 侧描述在 §7.7。
- **`pending` 唯一归属 `EditorHandle`**：`revision != applied_revision`。
- **`discard` 语义**：恢复 `applied_snapshot` + 清空 history + `revision = applied_revision` + 清空 `diagnostics`；内存代价是每次提交一份 `Project` 克隆，计入 B5。**UI 入口是控制栏的「丢弃修改」**，只在 pending 时可用（§7.7）；它只回退编辑这一侧——句柄、仿真时间与波形标记都不归它动。
- **「应用修改」= 降级 → 延续 → 提交三步**：`apply()` 只降级，`SimHandle::rebuild` 成功才 `mark_applied()`；任一步失败都不提交，旧句柄继续跑旧网表、`pending` 留在顶栏（§5.7、§9.3）。
- **启动即非 pending**：`new` 后 `is_pending() == false`；`applied_snapshot` 初值必须是传入 `project` 的克隆，否则首次 `discard()` 会清空已加载项目。
- **编辑期诊断回传通道**：`GraphEditor` 借用 `EditorHandle.diagnostics`，把每次 `check_incremental_all` 的结果（含 Error）追加；app 每帧调 `take_diagnostics()` 取走并汇入 `DiagnosticSink`；**app 不再单独 push `EditError::Diagnostic`**。
- **仿真诊断回传通道**：app 每帧调 `SimHandle::take_diagnostics()` 汇入 Sink；**不重复 push `StepOutcome.diagnostics`**。
- `EditorHandle` 不转发 `StepError`；`StepError` 由 app 转 `Diagnostic` 并暂停仿真。

**`run_cycles` 的准入与分片契约**：

- **计量单位是步数**：`n` 与 `pending_remaining` 计的都是**步**，一步 = 一次 `step_*` 调用——有主时钟时一步 = 一个周期（`step_cycle`），无主时钟时一步 = 一个 delta（`step_delta`，需求 FR-GUI-09「运行 N = N 次 `step_delta`」）。`frame_budget`（M）同为此单位，故 `min(M, remaining)` 两侧可直接比较。
- **准入判定先于任何推进**：`run_cycles(n)` 第一步比 `n > run_cycles_max`；判定只在 `SimHandle`，内核无此概念（§6.3）。`run_cycles_max` 即需求 FR-GUI-09 的「运行 N」上限 10^6，**UI 输入框之外还须有这层机械 enforcement**，否则程序化调用可绕过输入约束。
- **超上限 → 整次请求拒绝**：`Err(StepError::RunCyclesLimitExceeded { requested: n, max: run_cycles_max })`。**不钳制**——把 n 悄悄改成 max 会使 GUI 显示的「运行 N」与实际推进步数不符。口径与 `DeltaLimitExceeded` 同构：超限即 `Err`，不把超限的那一步落到网上（§6.3、§7.2）。
- **拒绝是无副作用的**：不推进任何一步、不改 `tick` 与网表状态、不产生 `StepOutcome`，且**不改 `pending_remaining`**——已在续跑中的分片不会因一次被拒的请求被打断或清零。错误按 §6.7 转 `Other` / Error 诊断，汇入路径同 §9.3 的 `StepError` 条。
- **上限不累计**：判定只看**本次请求**的 n，历史已推进步数与既有 `pending_remaining` 都不参与；因准入先于置位，`pending_remaining` 恒 ≤ `run_cycles_max`。
- **通过准入后**：按 `has_primary_clock()` 选定 `step_cycle` / `step_delta`（选线本身不会撞上 `NoPrimaryClock`——无主时钟走 `step_delta`；该错只可能由 `step_cycle` 产生，故**主时钟存在但被激励停着**时，分片第一步仍会撞上它并按下条终止本次运行，需求 §4.6.5 的空转不算周期口径由此保持），把 `pending_remaining` 置为 `Some(n)`——**取代**上一次未跑完的剩余，不与其相加——再推进本帧的 `min(frame_budget, n)` 步并返回其 `StepOutcome`；剩余步数由 `pending_cycles()` 只读暴露。
- **跨帧续跑入口是 `advance_run()`**：app 每帧调用一次，内部推进 `min(frame_budget, remaining)` 步；`remaining` 归零时把 `pending_remaining` 置 `None`；**没有进行中的运行（`pending_remaining == None`）时返回 `Ok(StepOutcome::empty())` 且不报错**——「暂停即停」即 GUI 停止调用即停止推进，无需取消接口。
- **`n == 0`**：不进入分片，`pending_remaining` 置 `None`，返回 `StepOutcome::empty()`（静止态口径同 §6.3 的 `step_event`）。
- **运行中出错即终止本次运行**：`run_cycles` 或 `advance_run` 内某一步返回 `StepError`（`NoPrimaryClock` / `DeltaLimitExceeded`）时立即上抛该错误，并把 `pending_remaining` 置 `None`；**已推进的步与网表状态保留**（§9.4），不自动续跑。

**落地补充（T1a-06）**：

- 一帧内多步的 `StepOutcome` **按步序合并**——`events` 与 `diagnostics` 逐串 append，步序即 §7.2 的确定性顺序，合并段不重排。
- `take_events` / `take_diagnostics` 转发内核两个队列的 drain 语义（取走即清空）；`query_signal` 对未登记 ID 返回空向量而不 panic，`query_waveform` 同理由内核侧兜底。
- §6.7 的 `StepError` → `DiagCode` 映射由 `step_error_diagnostic` 单点实现，`DeltaLimitExceeded` 取 `DeltaLimit`、其余两变体取 `Other`，均为 Error；调用方据此暂停仿真，无需自己匹配变体。
- `run_cycles_max` / `frame_budget` 的默认值以 `DEFAULT_RUN_CYCLES_MAX` / `DEFAULT_FRAME_BUDGET` 两个常量给出，GUI 的 N 输入上限与控制栏预算都取它们，不在 UI 侧另写字面量。

### 6.7 错误类型与 `DiagCode` 映射

本表**必须覆盖所有错误枚举的全部变体**。

| 错误类型 | 变体 | 触发点 | `DiagCode` | 严重级 |
|---|---|---|---|---|
| `EditError` | `Diagnostic` | 编辑 API 校验失败（只作失败信号，携带**首条** `Severity::Error`；全量诊断在 `EditorHandle.diagnostics`） | 携带原 `DiagCode` | Error |
| `EditError` | `UnknownGraph` | 引用不存在图 | `Other` | Error |
| `EditError` | `UnknownNode` | 引用不存在节点 | `Other` | Error |
| `EditError` | `UnknownWire` | 引用不存在连线 | `Other` | Error |
| `EditError` | `HistoryEmpty` | undo/redo 边界 | `Other` | Info |
| `LoadError` | `Json` | JSON 解析失败 | `ParseError` | Error |
| `LoadError` | `VersionMismatch` | 版本不匹配 | `VersionMismatch` | Error |
| `LoadError` | `InvalidProject` | 加载校验失败（含 Error） | 携带原 `DiagCode` | Error |
| `LowerError` | `UnknownGraph` | 引用不存在图 | `Other` | Error |
| `LowerError` | `CycleDetected` | 层次成环 | `Other` | Error |
| `LowerError` | `InvalidGraph` | 降级校验失败 | 携带原 `DiagCode` | Error |
| `SimInitError` | `NoNodes` | 空网表 | `Other` | Error |
| `SimInitError` | `DuplicateSignal` | 信号 ID 冲突 | `Other` | Error |
| `StepError` | `NoPrimaryClock` | 无主时钟调 `step_cycle` | `Other` | Error（GUI 提示改用 `step_event`） |
| `StepError` | `DeltaLimitExceeded` | delta 超限 | `DeltaLimit` | Error；**暂停仿真** |
| `StepError` | `RunCyclesLimitExceeded` | app `SimHandle::run_cycles` 准入判定 `n > run_cycles_max`（整次请求拒绝，§6.6） | `Other` | Error；**暂停仿真** |
| `RebuildError` | `IncompatibleNetlist` | 新网表不兼容 | `Other` | Error |
| `ApplyError` | `Lower` | `lower_to_flat` 失败 | 同 `LowerError` | Error |
| `ApplyError` | `Rebuild` | `rebuild` 失败 | 同 `RebuildError` | Error |
| `ImportError` | `Io` | 文件读取失败 | `Other` | Error |
| `ImportError` | `Parse` | 解析失败 | `ParseError` / `UnsupportedSyntax` | Error |
| `ImportError` | `Elaborate` | 展开失败 | 携带原 `DiagCode`（`elaborate` 自带诊断，按 §6.4「三类自带」由 app 直接汇入、不规定 code；实测给出的是 `ParamInvalid`） | Error |
| `ImportError` | `Validate` | 导入校验失败（含 Error）/ Async-Reset Dff 回读 | 携带原 `DiagCode`（Async-Reset 回读为 `ParamInvalid`） | Error |
| `EmitError` | `UnknownGraph` | 引用不存在图 | `Other` | Error |
| `EmitError` | `ParamInvalid` | PortKind 不可推断 | `ParamInvalid` | Error |
| `EmitError` | `EnableBoundaryUnsupported` | Enable 边界导入未交付 | `ParamInvalid` | Error |
| `EmitError` | `LutXTableUnsupported` | Lut 表含 X | `LutXTableUnsupported` | Error |

**约定**：

- `StepError` 一律由 app 转 `Diagnostic` 并暂停仿真。
- `LowerError` **不含** `ClockBoundaryUnconnected`。
- `UnknownPortKind` 为保留变体，P0 无生产者；PortKind 非法一律 `ParamInvalid`。
- `Other` 的严重级**按产生点定级**（本表逐行给出），不进入 §9.2 一致性校验。

### 6.8 Traits 与辅助类型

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

pub enum EntityRef { Node(NodeId), Wire(WireId), Port(PortId), Graph(GraphId) }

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
    pub fn push_many(&mut self, ds: impl IntoIterator<Item = Diagnostic>);
    pub fn iter(&self) -> impl Iterator<Item = &Diagnostic>;
    pub fn dropped_count(&self) -> u64;
    pub fn clear(&mut self);
}
```

**约束**：

- `Primitive` 用于原语求值，新增原语不改调度循环（NFR-07）。
- `Evaluator` 由 sim 实现，core 不依赖 sim。
- `Command::undo` 必须保证严格等价。
- **`Change` 是 `Command` 去掉 undo 快照的轻量描述，只用于 `check_incremental_all` / `check_incremental`；`Command` 才携带快照。**

---

## 7. 关键子系统设计

### 7.1 图编辑与撤销/重做

**Command 变体**：`AddNode`、`RemoveNode`、`RenameNode`、`SetParams`、`MoveNode`、`Connect`、`Disconnect`、`CreateSubgraph`、`DeleteSubgraph`、`InstantiateSubmodule`、`SetStimulus`、`DropRemovedKey`。

两个载重变体的字段形态（散文，不是可直接编译的 Rust）：

```text
RemoveNode { graph, id, node_snapshot, removed_wires, removed_ports, removed_layout, removed_stimulus_keys, added_removed_key: Option<RemovedInstanceKey> }
DeleteSubgraph { graph, graph_snapshot, removed_instance_keys }
```

其余变体保持散文，实现时按需补字段。

**历史**：`CommandHistory { undo, redo, max_depth: 100 }`（§6.2.6）。

**严格等价保证**：

- undo 时按原 ID 插回。
- 被删除对象（节点、连线、端口、LayoutData、StimulusConfig 键、`removed_instance_keys` 条目）保存完整快照。
- `RenameNode` 的 undo 反向迁移名称。
- `DeleteSubgraph` 的 undo 恢复被级联清理的 `removed_instance_keys`（FR-CG-13）。
- **`RemoveNode` 删除 Submodule 实例时新增的 `removed_instance_keys` 条目必须记录在 `added_removed_key`，undo 时移除（§7.8）；删除非 Submodule 节点时为 `None`。**
- **`DropRemovedKey { index, key }`（§6.2.1 的「恢复」/「清理」）记 `Vec` 下标而非仅记 key**：undo 时 `insert(index, key)` 原位放回，否则同一路径多条不同 graph 的条目会因 push 到末尾而改变顺序，破坏严格等价。

**校验顺序**：构造 `Change` → `check_incremental_all(&Project, &Change)` → **全部诊断（含 Error）追加到 `diagnostics` 暂存** → 无 Error 时构造 `Command`、`apply`、`push`（清 redo 栈）、`*revision += 1`；含 Error 时返回 `EditError::Diagnostic` 作失败信号，不 apply。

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
    ClockEdge { phase: Phase },
    ResetAssert,
    ResetRelease,
}
```

**主循环骨架**：

```rust
fn step_event(&mut self) -> Result<StepOutcome, StepError> {
    let Some(ev) = self.scheduler.pop_earliest() else {
        // 空队列 = 正常静止态
        return Ok(StepOutcome::empty());
    };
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

**delta cycle**：同 tick 内按 `delta` 升序；组合传播产生 `delta + 1`；`delta >= delta_limit` 返回 `DeltaLimitExceeded`。

**主时钟推进**：`step_cycle` 起始消费 `next_clock_edge` 并重新排入 `buckets`；推进 2 tick；无主时钟 `Err(NoPrimaryClock)`。

**波形历史**：每信号 `VecDeque<(u64, LogicVec)>`，容量 `history_capacity`；`query_waveform` 返回切片视图。

**内核落地补充（T1a-02 已交付，阶段 1a）**：以下是 §7.2 骨架的可实施口径，实现见 `verilite-sim/src/simulator.rs` / `scheduler.rs` / `eval.rs`。

- **静止态判据**：`buckets` 与 `next_clock_edge` **同时**为空才算静止；该状态下 `step_event` 返回 `Ok(StepOutcome::empty())`，不报 `DeltaLimitExceeded`（需求 §4.6.4）。
- **沿排产只有一个槽位**：`next_clock_edge` 是单值，故只有**主时钟**的沿被排产；非 primary Clock 的排产规则本文未定义，内核当前对其显式空转（不驱动 clk、不排沿），已登记为 §15 **D-09**。
- **停止的主时钟不排沿**：`running: false` 时既不进初始化也不进 `step_cycle`（后者报 `NoPrimaryClock`）——需求 §4.6.5 规定 tick 由事件推进，无沿即无周期可推进。
- **delta 上限在弹出时判定**：弹出事件的 `delta >= delta_limit` 立即 `Err(DeltaLimitExceeded { tick })`，故超限事件不会被应用到 net 值上。
- **组合收敛判据**：源写入（时钟沿 / 激励 / 复位）立即落地并记事件；`propagate_downstream` 只把「解析结果 ≠ 当前生效值」的下游 net 以 `delta + 1` 排进同 tick 的桶，**同值即停**——这是 delta 不无限增长的原因，也是 `delta_limit` 只在真组合环上才触发的前提。
- **初始化不发事件**：`Simulator::new` 只解析 net、写波形历史与诊断；事件语义是「一次变化」，初值是仿真的起点而非跳变（需求 §7.4）。
- **未交付原语必须可见**：求值未交付的驱动节点，其输出 net 按 X 解析，并按 `NodeKind` 各发一条 `DiagCode::Other` Warning，不得静默降级成 Z 或某个确定值；多驱动冲突按 net 各发一条 `DiagCode::MultiDriver` Warning，消息带驱动节点 ID 列表，`path` 取首个驱动节点的实例路径。
- **确定性排序**：`loads` 传播、`commit_pending_inputs` 的排队 Input、`reset_sources` 的复位源均按 ID 升序处理；出现多个 primary Clock 时按实例路径字典序取第一个——HashMap 的迭代顺序不得进入事件流（与 R-04 同源）。
- **`StepOutcome` 是副本**：本次步进的 `events` / `diagnostics` 以复制方式返回，累积队列仍由 `drain_events` / `drain_diagnostics` 一次取走（§6.3 语义条），app 不得把两者叠加喂给 Sink。

**P1 运算落地补充（T1b-01 已交付，阶段 1b）**：9 种 P1 运算的求值口径按需求 §4.6.4 的位宽规则表，实现见 `verilite-sim/src/prim.rs`。

- **两操作数按较宽者对齐，缺口补 X**：位宽不匹配不静默截断，而是让「没对齐」留在读数上（与 §7.5 的 X 传播同一口径）。
- **`Mul` 只取目标位宽的低 N 位**：乘积高位不进输出 net；任一操作数含 X/Z 时输出全 X，不做位级部分求值。
- **移位量是任意位宽的数据端口**：`Shl` / `Shr` 的数据位宽 = 输出位宽；移位量含 X/Z 时输出全 X；移位量不小于目标位宽即全部移出，输出全 0；空出的位补 0，符号扩展不在本版范围。
- **比较类输出恒 1 bit**：`Eq` / `Neq` / `Lt` / `Le` / `Gt` / `Ge` 从高位扫到低位定序，任一操作数含 X/Z 即为未知；输出 net 若宽于 1 bit，只有最低位是确定值，其余补 X，不伪装成 0。
- **未交付仍然必须可见**：`ResizeMode::SignExtend` 排 P1（需求 §4.6.4）而本版不实现，与 `Bram` / `Dsp` / `Submodule` 同样走上一条的「输出按 X 解析 + 按原语类别各发一条 Warning」口径，不得降级成确定值。

**Clock 边界未连接**：由 `clock_boundary_warnings` 在降级后产出；sim 层对该实例 DFF 按「clk 恒 Z→X，DFF 保持」处理。

**复位序列**（按需求 §4.6.6 五步）：

```rust
fn run_reset_sequence(&mut self) -> Result<StepOutcome, StepError> {
    // 步骤 1：写入所有 DFF init
    for node in self.dff_nodes() { self.write_init(node); }
    // 步骤 2：置所有 Reset 源为有效电平
    for r in self.reset_sources() {
        let active = if r.active_low { Logic4::Zero } else { Logic4::One };
        self.drive_signal(r.signal, active);
    }
    // 步骤 3：有主时钟时推进 2 tick（带 delta_limit）
    if self.has_primary_clock() {
        self.advance_ticks_with_limit(2)?;
    }
    // 步骤 4：释放 Reset 源
    for r in self.reset_sources() {
        let inactive = if r.active_low { Logic4::One } else { Logic4::Zero };
        self.drive_signal(r.signal, inactive);
    }
    // 步骤 5：delta 收敛（带 delta_limit；超限立即 Err）
    self.converge_with_limit()?;
    Ok(self.drain_outcome())
}
```

**补充**：无主时钟时执行 1、2、4、5，跳过 3；异步复位立即生效，同步复位不生效；「复位」不重置 tick 计数；波形标记复位时刻为垂直参考线（app 层绘制）；**复位中 delta 超限 → `Err(DeltaLimitExceeded)` + 暂停仿真 + 诊断**。

### 7.3 图→网表降级

```
fn lower(project, root) -> Result<FlatNetlist, LowerError>:
    flat = FlatNetlist::new()
    visited = HashSet<GraphId>
    expand(project, root, [], flat, visited)?
    fill_stimulus(project, flat)
    return Ok(flat)

fn expand(project, graph_id, path, flat, visited) -> Result<(), LowerError>:
    if graph_id in visited: return Err(CycleDetected)
    visited.insert(graph_id)
    graph = project.graphs[graph_id]
    for node in graph.nodes:
        match node.kind:
            Submodule(ref) =>
                instance_path = path + [node.name]
                expand(project, ref.graph, instance_path, flat, visited)?
            _ =>
                flat_node = make_flat_node(node, graph, path)
                flat.nodes.insert(flat_node.id, flat_node)
                flat.instance_paths.insert(flat_node.id, path + [node.name])
    for wire in graph.wires:
        net = unify_net(flat, graph, wire, path)   // 同一段电气连接合成一个 SignalId
        flat.drivers[net].push(from_node)          // 驱动侧节点，§7.5 多驱动判据
        flat.loads[net].push(to_endpoint)          // 被驱动端口，传播入口
        flat.ends[from_endpoint] = net             // 驱动端点所在 net
        flat.ends[to_endpoint] = net             // 被驱动端点所在 net
    visited.remove(graph_id)
    Ok(())

fn fill_stimulus(project, flat):
    for (path, s) in project.stimulus.clock:
        if matches_instance(flat, path): flat.stimulus.insert(path, Clock(s))
    // 同 reset/enable/inputs
    for key in project.stimulus.removed_instance_keys:
        // 不填入；由 app 在加载时诊断
```

**关键决策**：子图实例化路径由 `Node.name` 链构成（`SubmoduleRef` 不含 `instance_name`）；`FlatNodeId`/`SignalId` 是降级分配的 `u32`；`Signal` 由 Wire 隐式生成，**同一段电气连接（一个源端口到多个宿端口）合并为一个 net**，否则 `drivers[net].len()` 恒为 1、多驱动永不成立；`drivers` 收集多驱动，`loads` / `ends` 收集传播入口与端点正查表（§4.6 连接索引）；**Clock 边界未连接不阻止降级**，由 `clock_boundary_warnings` 在降级后查询。

### 7.4 端口名与导出

**三套规则**（需求 §7.7 为规范）：

| 规则 | 用途 | 实现位置 |
|---|---|---|
| 规则一：节点端口名 | 图等价比较 | `core::naming::node_port_name` |
| 规则二：root 源节点模块端口名 | 导出 Verilog 顶层 `input` | `core::naming::root_source_port_name` + `emit::naming` |
| 规则三：边界模块端口名 | 导出 Verilog 顶层 `input`/`output` | `core::naming::boundary_port_name` + `emit::naming` |

**规则三细节**（OQ-67）：边界 Input/Output 模块端口名 = 该节点的 `Node.name`；必须为合法 Verilog 标识符 `[A-Za-z_][A-Za-z0-9_$]*`；编辑 API 校验；root 图全部边界不得使用保留名集。

**规则二细节**（OQ-54）：primary Clock → `clk`；非 primary Clock → `clk_<n>`（n 从 1 起，按 NodeId 升序）；Reset → `rst`/`rst_<n>`；Enable → `en`/`en_<n>`。

**导出顺序**（OQ-75）：① 源节点（仅 root）按规则二；② 非 Data 边界（仅子图）按 PortKind（Clock→Reset→Enable）再 NodeId 升序；③ Data 边界按 NodeId 升序。

**Submodule 实例化形式**（OQ-72）：一律 `.port(wire)` 命名连接，不用位置连接；端口名按规则三。

**不可推断 PortKind 的处理**：导出前检查子图边界 PortKind 是否可由需求 §4.6.11 算法唯一确定；不确定则 `EmitError::ParamInvalid`。

**Enable 边界导入未交付**：`EmitError::EnableBoundaryUnsupported`（OQ-83 收窄为 Enable only）。

**Async-Reset Dff 边界**：导出可读、回读报错（由 frontend 产生 `ImportError::Validate` 携带 `ParamInvalid`，**不产生 `EmitError`**）；**不计入 FR-CG-06 互逆范围**（OQ-83）。该规则与 §6.5 一致。

### 7.5 多驱动求值规则

**数据**：`FlatNetlist.drivers: HashMap<SignalId, Vec<FlatNodeId>>`。

**求值规则**：

- `drivers[signal].len() == 0`：信号取 Z（FR-SIM-09）。
- `drivers[signal].len() == 1`：取驱动值。
- `drivers[signal].len() > 1`：
  - 所有驱动值逐位相同 → 取该值。
  - 否则 → 输出 X；产 `MultiDriver` Warning；诊断携带冲突源 `Vec<FlatNodeId>`（FR-SIM-08）。
- 编辑期（P1/阶段 2）：GUI 高亮冲突端口；发 `MultiDriver` Warning；不阻止连接（FR-SIM-13）。编辑期 Warning 与 Error 一起经 `GraphEditor.diagnostics` 暂存，由 `EditorHandle::take_diagnostics` 汇入 Sink（§6.6）。

### 7.6 Verilog 前端与映射

**解析器选型**：**已定——自写最简子集解析**（T2-01 spike 结论见 §14.2，D-02 随之关闭，见 §15），不引第三方 Verilog parser：`sverilogparse` 的模块 AST 只有 `ports / defs / assigns / cells` 四个字段，装不下 FR-VF-02 的 `always @(posedge clk)`，且其依赖链在本机不可构建（§14.2 证据一、证据二）。本节以下「映射流程」与「关键决策」两条口径不变，只是 `parse(source) → Ast` 这一步的实现由外部 crate 换为自写解析器。

**映射流程**：`parse(source) → Ast`；`elaborate(Ast) → Project`（单模块即 root；端口识别；子模块推断；DFF 归一化；Resize 插入）；`validate`。

**关键决策**：单模块 `.v` 即 root；**root 端口名识别集见需求 FR-VF-11**；root 尚无 primary 时按声明顺序置第一个 Clock 为 primary；子模块端口按用法推断（**算法见需求 §4.6.11**），不可唯一推断报 `ParamInvalid`；DFF 归一化 `reset_value == init ⇒ None`；Resize 插入按位宽判 mode。

**解析面（T2-02 已交付）**：`lex` + 递归下降，接受形状限于需求 §9.1.2 与需求 §4.6.4 的闭集——module 头（ANSI 与非 ANSI 两种端口风格，`#(parameter ...)` 块）、8 种门级原语（需求 §9.1.1）、模块实例化（位置式与命名式连接，`#(...)` 参数覆盖与端口连接同形）、net 声明（`wire`/`reg` + `[msb:lsb]` + `reg` 初值）、`assign`、`always @(posedge|negedge <sig>)` 的两种体（`Plain`：`q <= d;`；`Cond`：`if (c) q <= <常量>; else q <= <表达式>;`）。二元运算优先级由低到高为 `|`、`^`、`&`、`== !=`、`< <= > >=`、`<< >>`、`+ -`、`*`（左结合），一元 `~ !` 高于全部二元，三元 `?:` 最低且右结合；位选 `a[i]`、切片 `a[msb:lsb]`、一级拼接 `{a, b}`。

**`begin` / `end` 的等价口径**：只包住**恰好一条**语句时按等价拼写接受，多于一条即 `UnsupportedSyntax`。这不是放宽需求 FR-VF-02 的两种 `always` 形状——`begin`/`end` 在形状判定上不留痕迹，解析结果与不写它时逐字相同。

**解析不做推断**：参数求值、位宽推断与 Resize 插入、PortKind 推断、DFF 归一化、多驱动与唯一性校验一律留给 §5.2 的 `elaborate` 与 `validate`。AST 因此只记形状——`if` / `else` 两支各写了哪条赋值分开存（`taken` / `update`），复位还是使能由 elaborate 按需求 FR-VF-11 判。**解析器不猜的理由**：需求 §4.6.10 的归一化规则（复位常量 == 声明初值 ⇒ `reset_value` 取 `None`）要求同时看到声明与 `always` 体，解析阶段手里只有一半信息。

**展开口径（T2-03 已交付，T2-04 / T2-05 / T2-06 续写）**：`elaborate` 把 `Ast` 变成 `Project`，以下十二条是它的实施口径。上面「映射流程」与「关键决策」两条的**目标**不变，其中尚未交付的部分在末条显式列出，不冒充已完成。

- **顶层判定**：顶层 = **从未被任何模块实例化过的模块**。恰好一个即 root；零个（全部模块都被实例化，说明有环）或多于一个（多顶层）都出 `DiagCode::Other` 并列出候选模块名。模块名重复定义同样出 `Other`——`Ast` 允许同名模块并存，展开期必须拒收，否则后定义的会静默盖掉先定义的。
- **root 端口名识别与 primary 置位（T2-04 已交付）**：识别只作用于 **root 图的 `input` 端口**，按需求 FR-VF-11 的识别集分类——`clk`/`clock`/`clk_<n>` → `Clock`，`rst`/`reset`/`nrst`/`resetn`/`rst_<n>` → `Reset`，`en`/`enable`/`ce`/`en_<n>` → `Enable`。识别集与 §6.2.5 `naming::is_reserved` 的保留名集是同一批名字（需求 §7.7 规则三），故实现先用它做门禁再分类，不另写一份名单。**命中者建源节点而不是边界节点**：需求 §4.6.11 规定 root 边界恒 `Data`、子图内不得有 `Clock`/`Reset`/`Enable` 节点，故 root 的时钟/复位/使能语义只能由源节点表达；源节点参数为 `PrimitiveParams::None`、单个 1 位 `Out` 端口（端口形状表见 §6.2.1），同名线网因此恒 1 位。**声明位宽不是 1 即出 `ParamInvalid`**——源节点恒 1 位，不静默取 bit 0。**`output` 端口不参与识别**：需求 §4.6.10 把三类源导出为顶层 `input`，故 `output clk` 仍是 `Data` 边界，由加载校验按保留名拒收（需求 §7.7 规则三的三处拒绝点之一，T2-07 接入 `check_all`），展开期不重复拒收。**子图的同名端口不按名字识别**：V5 的 `v5_reg_slice.clk` 走按用法推断（T2-05 已交付，见下条），名字识别只作用于 root。激励按需求 §4.6.7 / §4.6.9 写默认值进 `Project.stimulus`，键为 `InstancePath::root(节点名)`：`Clock` 取 `period_cycles = 1`、`running = true`，**primary 只给模块端口声明顺序里的第一个 Clock**（OQ-61；非 ANSI 端口表以**端口表顺序**为准，不是体内 `input` 声明顺序）；`Reset` 取 `active_low = false`、`value = 0`（非激活电平）；`Enable` 取 `value = 1`。**极性不从源码推断**：`nrst`/`resetn` 一类名字只决定 `PortKind`，`active_low` 一律默认 `false`，由用户在激励面板改（需求 FR-GUI-22）；`if (!rst_n)` 这类取反条件在上面「`always` → `Dff`」条里本就拒收（复位条件必须是单个信号名）。零个 Clock 合法（需求 §4.6.5），此时 `stimulus.clock` 为空、无 primary，推进改走 `step_delta`。
- **子图边界 PortKind 推断（T2-05 已交付）**：推断只作用于**子图边界**，root 边界恒 `Data`（需求 §4.6.11）。三条规则：**① Clock**——信号出现在 `always @(posedge|negedge <sig>)` 的敏感列表即推断为 `Clock`；该条的规范落点是需求 FR-VF-11 的验收列「V5 子模块 clk 推断为 Clock 边界」与 003 T2-05 的任务描述——需求 §4.6.11 的算法列表只枚举了 Reset / Enable / Output 三条、未列 Clock，本版按 FR-VF-11 验收列实现，**不改需求**。**② Reset**——`if (p) q <= C; else q <= d;` 且 C 为常量的条件信号 `p` 推断为 `Reset`；C 为常量由上面「`always` → `Dff`」条保证，非常量右值先出 `UnsupportedSyntax`。**③ Output 纯直通传递**——Output 边界的每 bit 恰一个驱动、全部来自**同一个**边界 Input、且位号逐位对齐时，取该 Input 推断出的 kind，否则落 `Data`；多驱动、位序重排、经任何运算节点驱动都落在「否则」里。驱动记的是线网引用（`assign` 允许前向引用），故先经与建线同一条 `resolve` 路径走到真实端口，`buf` 零节点别名因此也算直通。**Enable 分支在 P0 导入侧不可达**：需求 §4.6.10 的关键约束把 enable 导入排 P1，`if (p) q <= d;` 在 `always` 映射处先出 `UnsupportedSyntax`，故子图推不出 Enable 边界；Enable 边界只能由画布编辑产生，其导出义务由需求 §4.6.11「子图含 Enable 边界而 Enable 导入能力未交付时，导出报 `ParamInvalid`」管辖，属阶段 3 的 T3-05，本版不写这条死分支。**不可唯一推断即出 `ParamInvalid`**：同一端口收到互相竞争的正向推断（如既在敏感列表里又是复位条件）时拒收，消息逐条回显识别提示与源码位置（`file:line:column`），不静默落 `Data`；同一种 kind 被用到多次不算竞争。把时钟当数据读**不构成竞争推断**——它由需求 §7.5.2 兼容矩阵在 `validate` 侧拒收，展开期不重复判。**推断时点**：整张图的语句读完、`connect_pending` 之后一次定稿，且在本图并入图集之前——父图 `Submodule` 的端口形状由 §6.2.1 `port_specs` 从子图边界读，子图先定稿父图才不会把 `Data` 的旧值焊进实例端口，需求 §4.6.11「父图 Submodule 节点对应端口 PortKind 由子图边界节点决定」由此自动成立，无需第二处同步代码。**推断不建源节点**：子图内仍不得出现 `Clock`/`Reset`/`Enable` 节点，改的只是边界节点的 `Boundary{port_kind}` 与其端口 `kind` 两处（只改一处会让 §6.2.2 `check_submodule_port` 与兼容矩阵读到旧值）。**模块落点**：推断落在 `elaborate` 内，不另设原计划的 `infer` 模块，理由见 §6.4。
- **两遍建图**：第一遍只登记「每个 bit 由哪个输出端口的第几位驱动」，第二遍才把待连端口解析成 `Wire`。理由是 Verilog 允许前向引用（`assign a = b;` 写在 `b` 的驱动之前），一遍建图会把尚未登记的源当成无驱动。未声明即被读到的信号按 IEEE 默认隐式 1 位 `wire`；**隐式 wire 若无任何驱动却被读到**，出 `ParamInvalid` 而不是静默接 Z——Z 是仿真期的未连接语义（需求 §4.6），不是导入期的合法结果。
- **参数特化与图身份**：图的身份是 `模块名 + 特化环境`，环境**只存与默认值不同的参数**，故默认实例化的图名就是模块名，同一模块的相同环境共用一张子图。不同环境各占一张，图名为 `模块名#参数名=值,…`（按参数名排序）；`#` 与 `=` 都不是合法标识符字符，故特化名不可能与任何模块名相撞——§6.2.2 `check_project` 把重名图判 Error，而同一模块的不同特化必须各占一张图。实例化递归栈上出现重复模块即出 `Other` 并给出实例链。
- **参数替换**：参数在表达式里按**上下文位宽**折叠成常量节点（补码位串，LSB 在前；超过 64 位的高位按符号位延展），故 `[W-1:0]` 与 `N = W * 2` 这类派生声明可求值；默认值按声明顺序求值，头参数表在前、体内 `parameter` 声明在后，已被实例覆盖的名字不再取默认。**参数不能作为赋值目标**，违者出 `ParamInvalid`。
- **门级原语降级**（需求 §4.6.8）：`buf` 是**零节点别名**——不建节点，直接把两侧记成同一个源，第二遍解析到真实端口；`nand` / `nor` / `xnor` 降为「对应正逻辑门 + `Not`」两节点。门的扇入不是 2（`not` / `buf` 不是 1）即出 `UnsupportedSyntax`：需求 §9.1.1 的 8 种原语在本子集里只接受这个形状，多扇入不静默拆成树。
- **表达式 → 节点树**：等位宽运算的全部数据端口取上下文位宽（位宽不等处先按下一条插 `Resize`）；**比较类输出恒 1 位而输入保持操作数位宽**（需求 §4.6.4）；三元 `c ? a : b` 映射为 `Mux`，因 `Mux` 语义是 `sel ? in1 : in0`，故 `b` 接 `in0`、`a` 接 `in1`、`c` 接 `sel`；位选 / 切片映射为 `Slice`，其输入位宽取**源信号的真实位宽**而非切片宽度；拼接映射为 `Concat`，`in0` 在最高位侧。无位宽字面量取上下文位宽，故常量永不需要 Resize。一串按 LSB→MSB 排列的源位先按「同源且位号连续」归并成段：一段直连或经 `Slice`，多段经 `Concat`。
- **宽度适配与 Resize 插入（T2-06 已交付）**：位宽不等处不再一律拒收，而是按需求 §4.6.4 / FR-VF-10 插入 `Resize`——**源窄于目标取 `ZeroExtend`、源宽于目标取 `Truncate`**，P0 无 signed 故**永不取 `SignExtend`**（该 mode 排 P1，画布编辑仍可造出，仿真侧按 §9.3 的「输出按 X 解析 + 按原语类别各发一条 Warning」处理）。插入点只有两处：`operand`（表达式操作数）与 `assign`（RHS 对左侧目标位宽）。**LHS→RHS 位宽回传不需要新机制**——`width_of` 对二元运算返回 `a.max(b).max(want)`，而 `assign` 把目标位宽当 `want` 传下去，故 `assign c[8:0] = a[7:0] + b[7:0]` 的两个 8 位操作数各插一个 8→9 的 `ZeroExtend`、`Add` 三端口皆 9 位，嵌套表达式递归适用。两条实现约束：**① 输入端口位宽必须改写**——§6.2.1 `port_specs` 把 `Resize` 输入硬编码为 1 位，插入时按真实源位宽改写 `specs[0].width`（与 `Slice` 同一手法），否则 `check_wire` 判不匹配；**② 输入必须走待连端口队列而不是直接建线**——待适配的源可能是线网别名（`buf`）或位选视图，交给第二遍的 `wire_runs` 先按需插 `Slice` 再喂进 Resize，故 `assign y[7:0] = a[3:0];`（`a` 为 8 位）得到 `Slice`(8→4) + `Resize`(4→8) 两级。**适配只作用于表达式源，不改写赋值目标**：实例**输入**连接走 `operand` 故自动适配；实例**输出**连接接的是信号名或位选，子图端口位宽与父图目标位宽都由声明定死、两侧都不是表达式上下文，故仍出 `WidthMismatch`（文案「输出侧不做宽度适配」）。这条窄读的规范依据是需求 §4.6.4 的位宽表与回传规则讲的都是表达式、FR-VF-10 验收列只点名 V2 与 `assign c[8:0]=a[7:0]+b[7:0]`，没有一条要求适配层次输出边界。无位宽字面量与参数名取上下文位宽，故永不需要 Resize；**有**位宽字面量窄于目标时仍要补零。`push_pending` 与 `connect_pending` 里的位宽检查自本版起是内部不变量（调用方传进来的视图都已适配），不是第三个插入点。
- **`always` → `Dff`**：`Plain` 体（`q <= d;`）建 `ResetKind::None` 的 `Dff`；`Cond` 体（`if (c) q <= <常量>; else q <= <表达式>;`）建 `ResetKind::Sync`，`c` 接 `rst`、`else` 支接 `d`，并按需求 §4.6.10 归一化——**复位常量与声明初值相同即 `reset_value` 取 `None`**。四种形状出 `UnsupportedSyntax`：`if` 缺配对 `else`（那是使能形状，P0 不支持 enable 导入）、赋值目标不是单个信号、`if` / `else` 两支赋给不同信号、`if` 支右值不是常量；复位条件不是单个信号名同样拒收。`init` 取**端口声明与体内 `reg` 声明两处初值的并**（V4 的 `output [7:0] q;` 不带初值而 `reg [7:0] q = 0;` 带），逐 bit 无初值即 `Logic4::X`。`negedge` 保留其沿，不改写成 `posedge`。
- **多驱动不仲裁**：同一 bit 被多个源驱动时**保留为多条 `Wire`**，不在展开期选一个、也不合成 X——仲裁是仿真期的事（§7.5），编辑期由 §6.2.2 按目的端口计数出 `MultiDriver` Warning（需求 FR-SIM-13）。§9.2 的生产者与严重级因此逐字未改。
- **本阶段不做的事**：`import` 与 `check_all` 集成（T2-07）、自动布局（T2-08）。故本版产出的 `Project` 里 **root 边界恒 `PortKind::Data`、子图边界按用法推断**、`stimulus` 只含 root 源节点的默认值（`inputs` 为空）、节点位置为默认值。**位宽不等自 T2-06 起插 `Resize` 而不是拒收**（口径见上一条），V2 的 `assign wide[7:0] = sum;`（源 4 位、目标 8 位）已由「应当失败」的拒收锚点翻转为「插出 `Resize{8, ZeroExtend}`」的正向判据，**V1—V5 五份夹具由此首次全部展开通过**。

### 7.7 GUI 架构与语义缩放

**分层**：`VeriliteApp → SimHandle / EditorHandle / Canvas / Control / Wave / Diag / Stim`；Canvas 用 `egui-snarl`，Wave 用 `egui_plot`。

**面板落点（阶段 0 起，1a 扩至三页签 + 两条顶栏 + 两条底栏）**：左 = 调色板 `ui::palette` + 子图管理 `ui::graphs`，右 = 检视器 `ui::inspector`（页签：属性 `ui::properties` / 激励 `ui::stimulus` / 已删除键 `ui::keys`），底 = 诊断 `ui::diag` + 波形 `ui::wave`（两条底栏按声明序由外向内收，故诊断落在窗口最底、波形在其上、画布之下），中 = 画布 `ui::canvas`。顶 = `Panel::top("menu")` 菜单栏（标题行与快捷键提示在 app 内联，阶段 0 唯一成模块的是工程文件栏 `ui::project`）+ 第二条 `Panel::top("control")` 控制栏（1a 新增，见下）。工程文件栏把路径做成显式输入框 + 保存工程 / 打开工程两个按钮：需求 FR-PRJ-02 只规定「可另存项目」且落在阶段 2，001 / 002 均未规定选路交互（对话框、快捷键、默认路径、扩展名择路皆未定），故阶段 0 不造文件策略，只把 §13.1 交付的「保存 / 加载」接在 `bridge::save_project_file` / `bridge::load_project_file` 上，读写失败一律出诊断（当前无 IO 专用 `DiagCode`，取 `Other`），成败不改模型。打开工程走 `EditorHandle::open_project`：换入新 `Project` 的同时重建 `CommandHistory` 并把 `revision` / `applied_revision` 归零——旧工程的命令撤不到新工程上；画布侧同步 `Canvas::reset_view()`（整块重建，见 C-9 / C-11：snarl 索引、视口变换、暂存拖拽位置都属于旧模型）。按钮名与属性面板的「保存」区分开，避免 UI 文本碰撞。子图管理列全部图（name + 节点数 + 引用计数），入口为新建 / 点图名打开 / 实例化 / 删除：root 不出删除入口，当前图与 root 的实例化置灰（两者必成环，环到阶段 1a 降级期 `LowerError::CycleDetected` 才报）；引用计数扫的就是 core 判 `SubgraphReferenced` 时用的 `NodeKind::Submodule` 集合，新建与删除的成败一律由 core 定，诊断经 `EditorHandle::take_diagnostics` 回 `DiagnosticSink`（FR-GUI-20 / FR-GUI-23 / FR-CG-13）。激励面板（`ui::stimulus`）按实例路径分五组列出 Clock / Reset / Enable / root 输入 / 子图边界输入（FR-GUI-22、需求 §4.6.9）：路径由 app 侧从 root 向下遍历 `NodeKind::Submodule` 边生成，按 `(分组, 路径)` 排序，**不得用 `naming::emission_order` 枚举图内节点**——它只排源节点与边界节点，Submodule 不在其中，用了会把整棵实例子树漏掉；成环时按栈跳过，与 core 同口径。无条目的行显示需求 §4.6.9 的默认值（primary 落在首个无条目的 Clock 节点、Reset 显示非激活电平、Enable 显示 1、无条目 Input 显示 X）；子图边界输入的 Clock-kind 边界在父图无连线驱动时，**该实例的全部边界输入行**统一标注「该实例时序逻辑不推进」——按实例判定而非按边界判定（需求 §4.6.5）；root 输入的生效时机文案随 root 是否存在 primary 时钟在「下一主时钟上升沿生效」与「立即生效（图内无主时钟）」间切换（§4.6.1）。字段一律直读直写 core（`set_clock` / `set_reset` / `set_enable` / `set_input`），重复键、多 primary 等拒绝口径不在 UI 复现，由 core 出 `ParamInvalid` / `PrimaryClockConflict` / `StimulusKeyOrphaned`，经 `EditorHandle::take_diagnostics` 回 `DiagnosticSink`；周期 `DragValue` 拖动期间只攒中间值、松手帧提交一次，免得一次拖动刷出几十条撤销命令；位串语法失败的草稿留在面板里等用户改，不写内核。右栏取页签而非并列：1280×800 下并列把画布压到 440px 宽，垂直并列又让两块面板都不够高（FR-GUI-04 / FR-GUI-22）。诊断面板（`ui::diag`，FR-GUI-16）在底栏按 `Severity` 固定三档分段——错误→警告→提示，段头给该段条数与显隐开关，**关掉只不画、不删条目**；头部另有总条数、`DiagnosticSink::dropped_count` 的丢弃计数与「清空」（只清 Sink，不动模型）。每行显示 `DiagCode` 与 message，行尾「定位」把 `d.path` 重新 `resolve_path`：解析不到（已改名 / 已删）即置灰，命中则切当前图并选中该节点——**诊断是历史，落点每次重新解析，不缓存 `NodeId`**。定位的选中必须落在画布之后：`Canvas::show` 见 `shown_graph` 变了就清 `selected`，而底栏声明在 `CentralPanel` 之前，故面板只记请求、由 app 在画布绘制后取走（`Diag::take_locate`）。`StimulusKeyOrphaned` 行的高亮色与 FR-GUI-24 面板取同一个常量，两处指的是同一条诊断，不允许各定一色。编辑期动作产生的诊断在帧末才经 `EditorHandle::take_diagnostics` 汇入 Sink，**故本帧的编辑在底栏要到下一帧才可见**（无头测试须读收束后的第二帧）。第三页签「已删除键」（`ui::keys`，FR-GUI-24）按 `[path] (graph n)` 列出 `removed_instance_keys`：「清理」恒可用，「恢复」仅在 §6.2.1 的准入门成立时可用，两者都只丢标记、不回填激励值；无匹配条目附一行「重新实例化同路径同子图即可恢复」的说明。面板不复现成败判定——UI 侧的匹配只用于置灰，core 的 `recover_removed_key` 再判一次，判定口径以 core 为准（与 `graphs` 面板的引用计数同例：同一口径两处实现，漂移风险由 core 兜底）。

**控制栏（`ui::control`，FR-GUI-09）**：菜单栏下第二条顶栏，一行七个入口加读数：`应用修改 / 丢弃修改 / 单步 / N / 运行 / 暂停 / 复位`。「丢弃修改」不是新决策：需求 §4.6.2 给 pending 态写了「应用修改」与「丢弃修改」两个出口，FR-GUI-09 的入口清单只列了前者，落码按 §4.6.2 补齐。**步进口径与 §6.6 同一个「步」**：单步有主时钟走 `step_cycle`、无主时钟走 `step_event`；N 是 `DragValue(1..=RUN_N_MAX)`，`RUN_N_MAX` 直接取 §6.6 的 `DEFAULT_RUN_CYCLES_MAX`，UI 先给界、句柄仍是最终裁判（超上限整次拒绝，§6.6）。**运行态的帧序**：`show()` 顶部先 `advance_run()` 续跑一片，再画按钮，剩余归零（`pending_cycles()` 为 `None`）即自动退出运行态——不退出会把单步与运行两个按钮永久灰着。暂停只置 false、不取消句柄里的剩余（暂停即停，§6.6），再点「运行」重新置目标而不与剩余相加。**pending 一出现即暂停**：`show()` 顶部先判 `editor.is_pending()`，为真就退出运行态——不等「应用修改」，因为 pending 期间画布是新图、句柄跑的是旧网表（§5.7）。「应用修改」走降级 → 延续 → 提交三步，成功才 `mark_applied()` 并把当前 tick 记入 `break_at`（首次建句柄不记，没有可清空的历史），失败则旧句柄原样放回、`pending` 不动。**置灰门**：单步 / N / 运行只在「有句柄且非运行态」可用，暂停只在运行态可用，**丢弃修改只在 pending 可用**（没有未应用的编辑时它无事可做，留着只会让人误以为能撤销仿真），应用修改与复位恒可用（无句柄时点击不动作）。**丢弃只回退编辑**：`discard()` 之后句柄、`tick`、DFF 状态与 `break_at` / `reset_at` 一概不动——它与「应用修改」任一步失败保留旧网表是同一条不变量的两面（§6.6），差别只在旧状态是**退回快照**还是**继续往下跑**。**运行期间由本栏 `request_repaint()`**：§11.2 的空闲降频把重绘压到 10Hz，不主动请求就看不见分片推进。**复位按需求 §4.6.6 跑五步且不重置 tick**：按下时刻记入 `reset_at` 供波形画竖线，只有「应用修改」换上新句柄才清掉——时间轴随网表一起作废，同处的 `forget_run()` 一并清掉读数、活跃集合与运行态。**单步反馈按帧不按秒**：`FEEDBACK_FRAMES = 3` 帧的「刚步进」强文本；按秒的标记在无头测试里判不出来（`Context::run_ui` 的时间由注入事件决定）。**活跃高亮每帧收口**：帧末从 `take_events()` 取带 `path` 的事件汇成集合交画布描边，只说「本帧改动了谁」，不跨帧累积。pending 提示「模型已改，未应用」只以颜色表达，**不进 `DiagCode`**——它不是错误，§9.2 无对应码。

**仿真回显（`ui::echo`，FR-GUI-08）**：连线取**降级后 net 的生效值**着色，未应用（pending）的编辑不参与：回显说的是「仿真跑的是什么」，不是「图上画的是什么」。多比特 net 归约成**五档**，判据自上而下取第一个命中：全 Z → 浮空；含 X → 未知；含 Z 且与 0/1 混合 → 未知；全 0 → 0；全 1 → 1；0/1 混合 → **总线**。前五档是需求 FR-GUI-08 的 0/1/X/Z 加总线，总线档是落地时补的一档：混合已知既不是 0 也不是 1，借 X 的红会被读成冲突。五档的字形与颜色两两相异（单测强制，防止合并档位「看起来也算着色」）。文字：单位号与未知 / 浮空写四态字母，已知总线写十进制（`bits[0]` 是 LSB，需求 §7.2），位宽 > 64 不折算（`LogicVec` 的 64 位小缓冲放不下），退回字母。**着色只在 root 图生效**：画布显示的是**图**而不是某一次实例，同一子图被实例化多次时 net 不唯一，实例路径的选择排阶段 1b（FR-GUI-12 层次导航）。端点 → net 的端口槽位取该端口在 `Node.ports` 里的下标，与降级期 `lower` 的 `endpoint_of` 同一口径（§4.6）；实例路径按降级期口径由节点名拼成，**故改名后须重新「应用修改」才取得到值**。

**连线取值片由 app 侧叠层绘制（§14.1 C-12）**：`egui-snarl` 0.12 的 `SnarlViewer::has_wire_widget` / `show_wire_widget` 在整个 crate 内**没有任何调用点**（死钩子，实现它一个字也不会画），连线上的文字只能画在 snarl 之外。口径：`Snarl::show` 返回后，Canvas 用 C-7 收集的节点世界矩形与 C-3 记录的视口变换，把每条线两端点的世界中点换算回屏幕，画进 `Order::Foreground` 图层（保证压在 snarl 内容之上）。**叠层只画不注册 widget**，点击由 Canvas 按本帧记录的矩形自己命中——注册 widget 会吃掉 snarl 的引脚与连线交互（与 C-5 / C-7 同因）。命中优先级高于节点选中：点连线是波形聚焦唯一的入口，点到节点或空白则连同聚焦一起清掉。远档（LOD 远）不画片，故远档也不可聚焦：那一档读的是电平分布，不是逐根连线。矩形表按 `(from 节点, from 端口, to 节点)` 排序固定，`HashMap` 的迭代顺序每帧变，不排序则命中结果与本帧片数都不稳定。

**波形视图（`ui::wave`，FR-GUI-11）**：底栏靠画布一侧的 `egui_plot` 0.37 折线图（D-01 结论）。迹线取**已应用网表**的 `query_waveform`，一根 net 一条，以驱动端（输出端口）的名字命名，**按 net ID 升序**——与 §7.2 的事件排序同口径，面板不再自己排一遍；横轴是 tick，一步 = 一次 `step_*` 调用（§6.6）。阶梯线不是 `egui_plot` 的图元类型：每次变化写成「旧电平持续到此刻 + 垂直跳到新电平」两个点，折线按点直连即成阶梯（`Line` 无平滑开关，竖段不会被磨圆）。`MAX_TRACES = 64`：迹线数随网表规模线性增长，不设上限会把帧预算花在画图上（NFR-03 B1），超出时按 net ID 升序取前 64 条且**聚焦那条始终保留**。**聚焦是高亮不是过滤**：聚焦迹线换色加粗、其余照旧画——把别的迹线藏起来会让「波形随仿真推进」在下一帧看起来像回归。时间标记竖线取控制栏的 `reset_at` 与 `break_at` 两个 tick（需求 §4.6.6 复位不重置 tick、§4.6.2 历史清空并标记断点），各画一条、颜色相异；只有带 tick 的标记才成线，两者同时存在就是两条。「断点 @ N」标签与竖线同源。**聚焦晚一帧生效**：波形面板声明在画布之前（app 与无头测试同序），画布帧末写的聚焦下一帧才被读到，与 §7.7「本帧的编辑在底栏要到下一帧才可见」同因。纵轴两套刻度共用一根轴：单位号 net 走四态电平（自下而上 Z/0/X/1），总线走十进制值，读数时以 trace 名字里的位宽为准——阶段 1a 只有一个 net 空间，两套刻度不冲突，分轴排阶段 1b。

**LOD 三档**：远（scale < 0.4）轮廓+信号色；中（0.4 ≤ scale < 1.2）端口名+位宽；近（scale ≥ 1.2）真值表+DFF 状态+常量+子模块参数。

**坐标系统**：世界坐标 `[f32; 2]` 存于 `LayoutData.positions`；屏幕坐标由 `Viewport { center, scale }` 变换；命中测试按屏幕像素最小半径 8px。**画布侧该变换由 `egui-snarl` 内部持有**，app 只读取 scale 用于 LOD 分档、并把 8px 换算为世界单位，读取通道与换算口径见 §14.1 C-3 / C-4。

**视口裁剪**：只渲染与视口相交的节点和连线（NFR-03 B1）；文本缓存按节点缓存。

**帧预算与 run_cycles 分片**：每帧预算 M（默认 256，单位 = 一次 `step_*` 调用）；「运行 N」点击时由 app `SimHandle::run_cycles` 做准入并推进第一片，其后每帧调 `SimHandle::advance_run` 续跑（各推进 `min(M, remaining)` 步，剩余跨帧保留，暂停即停）；有主时钟分片推进 `step_cycle`，无主时钟分片推进 `step_delta`；**N 超 `run_cycles_max` 时整次请求拒绝**（`StepError::RunCyclesLimitExceeded`，不钳制、一步不推进，§6.6），控制栏 N 输入的 10^6 上限即该值（需求 FR-GUI-09）。控制栏在运行态每帧**先续跑后画按钮**，并主动 `request_repaint()` 绕开 §11.2 的空闲降频；剩余步数在句柄里，暂停不需要取消接口。

**诊断汇入**：每帧由 app 调用 `EditorHandle::take_diagnostics()` 与 `SimHandle::take_diagnostics()`，合并后 `DiagnosticSink::push_many`；`from_json`/`import` 成功后把 `LoadedProject.diagnostics` 一次性 push_many；`from_json`/`import` 失败时把 `LoadError::InvalidProject` / `ImportError::Validate` / `ImportError::Parse` / `ImportError::Elaborate` 携带的诊断一次性 push_many；`LoadError::Json` / `LoadError::VersionMismatch` / `ImportError::Io` 由 app 转诊断后 push；**app 不单独 push `EditError::Diagnostic`，也不重复 push `StepOutcome.diagnostics`**。

### 7.8 已删除实例键与孤图

**语义**：删除实例时 `InstancePath` 加入 `removed_instance_keys`（带 GraphId）；重新实例化按 `(InstancePath, GraphId)` 匹配恢复；**不匹配不恢复**；加载项目时对无匹配条目立即发 `StimulusKeyOrphaned`（Info），编辑期删除实例、恢复 / 清理键走工程级复检同样发出（§9.2）；子图删除时级联清理；未实例化子图不提供单独试跑（OQ-51）。

**条目消费的两条路径**：`instantiate_submodule` 在 apply 时自动消费匹配条目；`add_node(NodeKind::Submodule)` **不消费**——它只挂一个指向已有图的实例，core 没有义务替用户决定要不要接回旧激励。这条差异就是「恢复」入口存在的理由，也决定了它只可能生效于 `add_node` 路径。

**GUI**：FR-GUI-24 面板（`ui::keys`）列出条目，入口为 `GraphEditor::recover_removed_key`（若当前有匹配实例）与 `GraphEditor::clear_removed_key`；无匹配条目标红并附诊断。**两个入口都只丢标记**：被删实例的激励键在删除时已随快照移除（§7.1 `RemoveNode.removed_stimulus_keys`），恢复不回写任何值，只表示「不再视为已删除」。

### 7.9 校验入口（编辑/加载/导入同一套）

```mermaid
flowchart LR
    Edit["编辑 API"] --> VI["validate::check_incremental_all"]
    Load["Project::from_json"] --> VA["validate::check_all"]
    Import["frontend::import"] --> VA
    VI --> RD["全部诊断（含 Error）追加到 EditorHandle.diagnostics"]
    RD --> RI["含 Error ⇒ Err(EditError::Diagnostic)，不 apply"]
    RD --> RW["无 Error ⇒ apply + push + revision += 1"]
    VA --> RA["含 Error ⇒ 拒绝加载/导入，诊断随 Err 返回"]
    VA --> RO["无 Error ⇒ Ok(LoadedProject) + 诊断随 Ok 返回"]
    RA --> RS["app 汇入 DiagnosticSink"]
    RO --> RS
```

**约束**：

- 三个入口调用同一 `validate` 函数族。
- 编辑 API 用 `check_incremental_all`（单次变更快速路径），全部诊断（含 Error）由 `GraphEditor` 暂存；加载与导入用 `check_all`，诊断随 `LoadedProject.diagnostics` 返回（成功路径）或 `LoadError::InvalidProject` / `ImportError::Validate` 携带（失败路径）。
- 加载后立即 `check_all`，诊断全部返回给调用方；**仅当含 `Severity::Error` 时拒绝加载**（`LoadError::InvalidProject`）。导入同理（`ImportError::Validate`）。
- **core/frontend 不直接访问 `DiagnosticSink`**；Sink 在 app 层，由 app 汇入；**成功与失败路径诊断都由 app 汇入**。
- **`check` / `check_incremental` 是 Error 过滤包装，P0 无 GUI 调用点，供测试与后续只判成败的调用点使用。**

---

## 8. 并发与线程模型

### 8.1 P0：主线程驱动

- egui immediate mode，主循环每帧调用 `VeriliteApp::update`。
- 仿真由主线程驱动：每帧按用户操作调用 `SimHandle::step_*`，运行中的分片每帧调一次 `SimHandle::advance_run`。
- 每帧预算 M（默认 256）；`run_cycles` 置目标并推进第一片，`advance_run` 跨帧续跑并保留剩余步数（§6.6）。
- 波形历史读取是只读查询，不阻塞。
- 每帧末尾调 `EditorHandle::take_diagnostics()` 与 `SimHandle::take_diagnostics()`，合并后汇入 `DiagnosticSink`。

### 8.2 P1：工作线程预留

- 若 B2 实测不达标，把 `Simulator` 移到工作线程。
- 主线程通过 `crossbeam-channel` 发命令，工作线程回结果。
- 波形历史用 `Arc<RingBuffer>` 共享。
- 接口不变，`SimHandle` 内部实现切换。

---

## 9. 错误处理与诊断

### 9.1 分层错误

| 层 | 错误类型 | 处理策略 |
|---|---|---|
| core 图编辑 | `EditError` | GUI 高亮 + 诊断面板（**仅 `EditError::Diagnostic` 不单独 push**；其余变体由 app 转诊断后 push） |
| core 降级 | `LowerError` | app 层转诊断后 push；失败保留旧网表 |
| core 加载 | `LoadError` | 拒绝加载 + 诊断（`LoadError::Json` / `LoadError::VersionMismatch` 由 app 转诊断后 push；`LoadError::InvalidProject` 的诊断由 app 汇入 Sink） |
| sim | `StepError` / `RebuildError` / `SimInitError` | GUI 提示 + 诊断；`StepError` 一律暂停仿真；`RebuildError` / `SimInitError` 由 app 转诊断后 push |
| frontend | `ImportError` | 拒绝导入 + 诊断（`ImportError::Validate` / `ImportError::Parse` / `ImportError::Elaborate` 自带 `Vec<Diagnostic>`，由 app 汇入 Sink；`ImportError::Io` 由 app 转诊断后 push） |
| emit | `EmitError` | 拒绝导出 + 诊断（由 app 转诊断后 push） |
| app | `ApplyError` | 保留 pending + 诊断（由 app 转诊断后 push） |

### 9.2 `DiagCode` 生产者与严重级

| `DiagCode` | 生产者 | 严重级 |
|---|---|---|
| `ParseError` | frontend::parse、core::Project::from_json | Error |
| `MultiDriver` | sim 求值（FR-SIM-08）、编辑期（FR-SIM-13） | Warning |
| `DeltaLimit` | sim::step_* / run_reset_sequence | Error |
| `UnknownPortKind` | **保留变体，P0 无生产者**；PortKind 非法一律 `ParamInvalid` | —（保留） |
| `UnsupportedSyntax` | frontend::parse | Error |
| `WidthMismatch` | core::validate | Error |
| `VersionMismatch` | core::Project::from_json | Error |
| `LutXTableUnsupported` | core::editor::set_params、core::validate、emit | Error |
| `SubgraphReferenced` | core::editor::delete_subgraph、core::validate | Error |
| `PrimaryClockConflict` | core::editor、core::validate | Error |
| `StimulusKeyOrphaned` | core::validate（加载/导入 + 编辑期工程级复检：`NodeRemoved` / `SubgraphDeleted` / `StimulusSet`） | Info |
| `SourceNodeNotRoot` | core::editor、core::validate | Error |
| `DffParamsInvalid` | core::editor::set_params、frontend::elaborate、core::validate | Error |
| `ClockBoundaryUnconnected` | `core::lower::clock_boundary_warnings` | Warning |
| `ParamInvalid` | core::editor、core::validate、frontend::elaborate、emit | Error |
| `Other` | 兜底（按产生点定级，见 §6.7） | Error/Info（按产生点） |

**`WidthMismatch` 生产者只保留 `core::validate`**：`EmitError` 无位宽变体；导出位宽问题归 `ParamInvalid`。

**一致性约束（check_doc.py 可校验）**：§6.2.2 表中出现的每个 `DiagCode`，其「严重级」列必须与 §9.2 同码严重级**逐字相同**；「处置」列**以「拒绝」开头**当且仅当严重级为 `Error`（「不拒绝」「不阻止连接」均不以「拒绝」开头）。`Other`（按产生点定级，见 §6.7）与 `UnknownPortKind`（保留变体，无生产者）不参与本校验。

**诊断回传约束（成功与失败路径）（check_doc.py 可校验）**：文档中凡声称「汇入 `DiagnosticSink`」的路径，其函数（无论成功或失败分支）必须存在 `Vec<Diagnostic>` 载体（如 `LoadedProject.diagnostics`、`LoadError::InvalidProject(diagnostics)`、`GraphEditor.diagnostics` + `EditorHandle::take_diagnostics`、`SimHandle::take_diagnostics`、`StepOutcome.diagnostics`）；本约束用于把「成功与失败都回传诊断」原则钉住。

**阶段可行性约束（check_doc.py 可校验）**：§13.x 各节验收项引用的每个反引号 `DiagCode`、类型与接口，必须在该节交付表（含 prose）中**字面出现**（简称不算）；显式标注「在阶段 X 验收」的引用不计入本节。无验收行的节不适用。**匹配口径**：`T.field` 归约到宿主类型 `T`（如 `LoadedProject.diagnostics` → `LoadedProject`）；`A::b` 按全名匹配；`A::b/c` 斜杠合写拆成 `A::b` 与 `A::c` 分别匹配。中文能力名（如「诊断面板」）与 FR/OQ/NFR 编号不参与本校验。

**汇入完备性（check_doc.py 可校验）**：§6.7 表中每个 `枚举::变体`，必须在 §9.3 汇入路径中找到**有效归属**——要么被某条的全名/合写展开命中，要么其所属枚举被裸名列入且该枚举无变体被单独排除。`EditError::Diagnostic` 允许归属为「不 push，已在暂存」。**有效归属判定**：按 `；` 把每条切成段，逐段分类为归属段 / 委托段；段内再按从句细分，**排除从句（「除…之外」）优先于段分类**——同段内即使给出 push 动作，排除从句中的变体仍不计入该段归属。命中段必须对该变体给出 push 动作（直接 push 或经 app 转换后 push）；仅出现在排除从句或委托段（「自带…走…条」）中的出现**不计入归属**。委托必须写条名、不写位置，且被委托条必须字面列出该变体。

**自带声明一致性（check_doc.py 可校验）**：凡文档对 §6.7 表中 9 个错误枚举的变体声称「自带/不自带 `Vec<Diagnostic>`」（含以裸枚举名对全部变体的声称），必须与枚举定义相符。**判定口径**：从 §4.10（`EditError` / `LoadError` / `LowerError` / `SimInitError` / `StepError` / `RebuildError` / `ApplyError`）、§6.4（`ImportError`）、§6.5（`EmitError`）的定义提取各变体 payload 类型，payload 为 `Vec<Diagnostic>` 判为「自带」，否则判为「不自带」；再与声称极性逐条比对。极性按「自带」前是否紧邻「不」判定——「不自带」含子串「自带」，不得用 substring 命中。排除从句（「除…之外」）中的出现不构成自带性声称。**书写约束**：自带性声称必须写作「自带 `Vec<Diagnostic>`」或「不自带 `Vec<Diagnostic>`」，极性词紧邻类型字面（不得写「自带诊断」「不自带的」）；列举元素必须是 `枚举::变体` 全名或上述 9 个枚举的裸名，**不得用裸变体名**——`Diagnostic` 既是类型名又是 `EditError` 的变体名，裸名归约会误判；列举须紧邻标记（左或右皆可），以 `/` 或 `、` 连接，中间只允许「的」「变体」「（」「）」。**作用域**：本校验只覆盖 §1—§15 正文，排除 §9.2 五条断言自身；§16 起（含文末总结）不参与。非错误枚举（`NodeStimulus` / `Change` / `EntityRef` 等）不作为本校验的声称主体。**违规检测（两阶段）**：宽触发——作用域内**按 `；` 与 `。` 切句后**任一句出现「自带」且同句列举了 9 个错误枚举的枚举名或变体名（含裸变体名）者，必须能按上述书写约束提取出声称，且**该标记紧邻列举中的每个元素都须被声称覆盖**（全名归约为 1 条，裸枚举名归约为其全部变体）；整句提取不出任何声称、或列举中有元素未被覆盖（裸变体名、非错误枚举名），均判**形式违规 FAIL**，不得静默跳过；严比对——提取出的声称再逐条与枚举定义比极性，不符判**内容 FAIL**。裸变体名只用于宽触发，不参与内容比对。

### 9.3 诊断生命周期

- `Diagnostic` 最终汇入 app 层 `DiagnosticSink`；环形缓冲 10000，超限丢最旧并计数（NFR-12）。
- 汇入路径：
  - 加载/导入成功：`LoadedProject.diagnostics` → `Sink::push_many`。
  - 加载/导入失败：`LoadError::InvalidProject(diagnostics)` / `ImportError::Validate(diagnostics)` / `ImportError::Parse(diagnostics)` / `ImportError::Elaborate(diagnostics)` → `Sink::push_many`。
  - 编辑：`GraphEditor` 追加到 `EditorHandle.diagnostics`（含 Error）→ 每帧 `take_diagnostics` → `Sink::push_many`；**app 不再单独 push `EditError::Diagnostic`**，避免与暂存重复。
  - 仿真：`SimHandle::take_diagnostics` → `Sink::push_many`；**app 不重复 push `StepOutcome.diagnostics`**。
  - 降级后：`clock_boundary_warnings` → `Sink::push_many`。
  - **app 转换**：§9.1 各错误枚举中除 `EditError::Diagnostic` 之外、且不自带 `Vec<Diagnostic>` 的变体（`EditError::UnknownGraph` / `EditError::UnknownNode` / `EditError::UnknownWire` / `EditError::HistoryEmpty`、`LoadError::Json` / `LoadError::VersionMismatch`、`LowerError`、`StepError`、`RebuildError`、`SimInitError`、`ApplyError`、`EmitError`、`ImportError::Io`）由 app 转 `Diagnostic` 后 → `Sink::push_many`；自带 `Vec<Diagnostic>` 的 `LoadError::InvalidProject` / `ImportError::Validate` / `ImportError::Parse` / `ImportError::Elaborate` 走「加载/导入失败」条，不重复转换；**唯一不 push 的是 `EditError::Diagnostic`**（已在 `EditorHandle.diagnostics` 中）。
- GUI 诊断面板可点击定位到节点；解析错误可定位到源码行（P1）。定位入口按 `resolve_path` 现算，解析不到的行置灰（§7.7）。
- `StimulusKeyOrphaned` 在加载时与编辑期工程级复检产生，Info 级，不阻止加载也不使编辑失败，但会出现在诊断面板与 FR-GUI-24 面板高亮。

### 9.4 失败恢复

| 场景 | 恢复策略 |
|---|---|
| 编辑校验失败 | 不改状态；诊断面板提示（全部诊断（含 Error）已进 `EditorHandle.diagnostics`，`EditError::Diagnostic` 只作失败信号与即时 UI 反馈） |
| 加载 JSON/版本失败 | 拒绝加载；当前 `Project` 不变（`LoadError::Json` / `LoadError::VersionMismatch` 由 app 转诊断后进 Sink） |
| 加载校验失败 | 拒绝加载；当前 `Project` 不变（`LoadError::InvalidProject(diagnostics)` 已进 Sink） |
| 导入校验失败 | 不改当前 `Project`；诊断面板提示（`ImportError::Validate(diagnostics)` 已进 Sink） |
| 降级失败 | 保留旧网表；`pending` 保持；诊断面板提示 |
| rebuild 失败 | 保留旧网表；`pending` 保持；诊断面板提示 |
| delta 超限（含复位中） | 返回 `DeltaLimitExceeded`；app 转诊断并暂停仿真 |
| `run_cycles` 超上限 | 返回 `RunCyclesLimitExceeded`；整次请求拒绝，一步不推进、`pending_remaining` 与网表状态不变；app 转诊断并暂停仿真（§6.6） |
| 无主时钟调 `step_cycle` | 返回 `NoPrimaryClock`；GUI 提示改用 `step_event` |

---

## 10. 持久化

### 10.1 项目文件格式

项目文件扩展名 `.verilite.json`（设计侧决定，D-08；需求仅要求「JSON 项目文件」）。

```json
{
  "version": 1,
  "root": 0,
  "next_graph_id": 2,
  "graphs": {
    "0": {
      "id": 0, "name": "top",
      "nodes": { "0": { "kind": "Clock", "name": "clk_src", "ports": [], "params": "None" } },
      "wires": {}, "ports": {},
      "layout": { "positions": { "0": [100.0, 100.0] }, "collapsed": [], "viewport": { "center": [0.0, 0.0], "scale": 1.0 }, "bookmarks": [] },
      "next_node_id": 1, "next_wire_id": 0, "next_port_id": 0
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

> **注**：本示例刻意含孤键（`[rst]`/`[en]`/`[d]`/`[counter]` 在示例图中无匹配实例）以展示 `StimulusKeyOrphaned` 的产生；正常项目无此诊断。

### 10.1.1 ID 与键的序列化约定

**ID 形态**：作为 JSON **值**时为 `number`（`"root": 0`）；作为 map **键**时为十进制字符串（`"graphs": { "0": {...} }`）。

**`InstancePath` 形态**：手工实现 `Serialize`/`Deserialize`，序列化为字符串 `"[outer/inner/node]"`；反序列化去首尾 `[` `]`，按 `/` 切分；空路径 `"[]"` 不合法（`validate` 拒绝）；节点名不得含 `/`、`[`、`]`（`ParamInvalid`）；`RemovedInstanceKey.path` 同形。

**`Logic4` / `LogicVec` 形态**：`Logic4` 为 `"Zero"`/`"One"`/`"X"`/`"Z"`；`LogicVec` 为 `{ "width": u32, "bits": [Logic4, ...] }`。

**确定性序列化**：`serde_json::to_string_pretty`；所有 map 键序列化时按键排序输出；无尾随空格；**目的：使项目文件保存→加载→保存字节一致**（FR-PRJ-01）。

**fixture 等价判定**：**按需求 §9.2.1 结构比较**（Lut 按需求 §9.2.3 功能等价），**不比字节**。

**不序列化字段**：`CircuitGraph.name_index`（`#[serde(skip)]`）。

**必须存在的字段**：`version`；缺失视为 `LoadError::Json`。

### 10.2 版本迁移

- P0：`version` 不匹配 = 拒绝 + `VersionMismatch`。
- P1（阶段 3）：`migrate_v1_to_v2` 等；迁移后立即 `validate`。

### 10.3 波形导出

- P2：VCD/CSV（FR-PRJ-05）；时间戳与 tick 一致；`cycle` 作为辅助列。

---

## 11. 性能策略

### 11.1 仿真性能

| 目标 | 策略 |
|---|---|
| B2：1000 节点 × 10000 周期 ≤ 1s | 事件驱动；只求值受影响节点；`FlatNetlist` 用 `Vec` 索引 |
| delta 上限 | 默认 1000；达上限报错 |
| 波形历史 | 环形缓冲；按变化点存储（FR-SIM-06） |

### 11.2 渲染性能

| 目标 | 策略 |
|---|---|
| B1：1000 节点、2000 连线，帧时间 ≤ 16ms | 视口裁剪；文本缓存；LOD 三档 |
| **FR-GUI-06 阶段 0 自测：500 节点，帧时间 ≤ 33ms** | 阶段 0 用内置帧计时器验证 |
| 缩放/平移 | 世界坐标 → 屏幕坐标；命中半径 8px |
| 大图 | 节点包围盒预计算；连线低分段贝塞尔 |

### 11.3 内存

| 目标 | 策略 |
|---|---|
| B5：B2 运行 10000 周期后 RSS ≤ 500MB | 波形历史环形缓冲；`FlatNetlist` 紧凑布局；避免每事件分配；`EditorHandle.applied_snapshot` 计入预算 |
| B3：项目加载 ≤ 1s | JSON 流式解析；`name_index` 加载后一次性重建 |

### 11.4 启动策略（B4：≤ 2s）

| 策略 | 说明 |
|---|---|
| **不加载上次项目** | 冷启动直接进空工程/欢迎页；最近项目异步加载 |
| **wgpu 后端探测** | DX12 → Vulkan → WARP；每后端超时（默认 500ms），超时降级 |
| **字体/纹理懒加载** | 首帧只加载主字体；图标集与波形纹理按需 |
| **`egui-snarl` 首帧简化** | 首帧只建视口，不预建节点缓存 |
| **打点** | `main` 入口到主窗口首帧时长，app 内建计时器记录 |

### 11.5 基准测试归属

| 基准 | 工具 | 说明 |
|---|---|---|
| B1（渲染帧时间） | app 内建帧计时器 | criterion 无法驱动 egui 帧循环 |
| B2（仿真吞吐） | `criterion` | 纯 CPU |
| B3（加载时间） | `criterion` | 纯 CPU；含 `name_index` 一次性重建 |
| B4（启动时间） | app 内建启动计时器 | criterion 无法测进程启动 |
| B5（内存） | app 内建 RSS 采样 | criterion 不测 RSS |

---

## 12. 测试策略

### 12.1 单元测试

| 模块 | 覆盖 |
|---|---|
| `core::logic` | 四态真值表、`LogicVec` 运算 |
| `core::editor` | 增删改、级联删除、改名迁移、撤销/重做、`revision` 自增（含 undo/redo）、`diagnostics` 暂存 |
| `core::validate` | §6.2.2 全部校验项；`check_all` / `check_incremental_all` 不判定成败；`check` / `check_incremental` 仅 Error 失败；`StimulusKeyOrphaned` Info 不拒绝 |
| `core::lower` | 两层嵌套、Clock 边界、多驱动、`removed_instance_keys`、`clock_boundary_warnings` |
| `core::project` | 序列化/反序列化、确定性（同输入两次保存字节一致）、版本拒绝、`LoadedProject.diagnostics` 含 Info、`LoadError::InvalidProject(diagnostics)` 携带全量；`LoadError::Json` / `VersionMismatch` 由 app 转诊断 |
| `sim::eval` | 每原语求值（11 种 P0 运算 + 9 种 P1 运算 + LUT）、位宽规则与 X/Z 传播、多驱动 X + Warning |
| `sim::schedule` | delta cycle、主时钟推进、无主时钟、空队列返回空 `StepOutcome` |
| `sim::reset` | 五步复位序列、同步/异步、无主时钟分支、delta 超限返回 Err |
| `frontend::parse` | V1—V5 五份样例（需求 §9.1.2）解析为 `Ast`：模块头的 ANSI / 非 ANSI 两种端口风格、8 种门级原语、位置式与命名式实例化连接、`assign`、`always` 的两种体、运算符优先级与结合性；拒收样例逐条断言 `ParseError` 或 `UnsupportedSyntax` 及文件 / 行 / 列；`begin` / `end` 单语句等价拼写（阶段 2，T2-02 已交付） |
| `frontend::elaborate` | V1—V5 五份样例全部展开为 `Project`（V2 自 T2-06 起在隐式扩展处插 `Resize`，不再是拒收锚点）：层次保留与 `instance_paths`、参数特化去重与图名、门级原语降级、表达式节点树、`always` → `Dff` 与需求 §4.6.10 归一化、多驱动保留为多条 wire；root 保留名 `input` 端口识别为 `Clock`/`Reset`/`Enable` 源节点、激励默认值与 primary 按端口声明顺序置位；子图边界按用法推断 `PortKind`（敏感列表 → Clock、复位条件 → Reset、Output 纯直通传递）、父图实例端口同步、竞争推断出 `ParamInvalid` 且回显识别提示、推断经降级贯通到时钟边界警告；宽度适配按位宽判 mode（窄→宽 `ZeroExtend`、宽→窄 `Truncate`）、LHS→RHS 回传与嵌套递归、位选源先 `Slice` 再 `Resize`、实例输入侧适配而输出侧仍拒收；拒收样例逐条断言 `DiagCode` 与文件 / 行 / 列（阶段 2，T2-03 / T2-04 / T2-05 / T2-06 已交付，**63** 个用例，正向判据全部零豁免） |
| `frontend::import` | 成功时返回 `LoadedProject`；`diagnostics` 与 `check_all` 结果逐项一致（干净样例为空集；多驱动样例含 `MultiDriver` Warning）；失败时 `ImportError::Validate(diagnostics)` / `ImportError::Parse(diagnostics)` / `ImportError::Elaborate(diagnostics)` 携带全量（阶段 2；多驱动样例 P1）。**T2-07 已交付**：判据落 `verilite-tests/tests/t2_07_import.rs` **7** 个用例——五份夹具的 `diagnostics` 与 `check_all` 逐项相等且为空集、多驱动样例 Ok + 恰一条 `MultiDriver` Warning 且无 Error、`Io` / `Parse` / `Elaborate` / `Validate` 四类失败各按其形状命中、`Err` 分支向量长度恒 1 且 `source.file` 是 basename。本行「多驱动样例 P1」的标注与 T2-07 属 P0 之间的口径归属已在 §13.4 的 T2-07 行与 CHANGELOG 登记，留给作者定 |
| `emit::mapper` | 逐 NodeKind 映射（阶段 3） |

### 12.2 golden 回归

V1—V5 各一份 Icarus testbench，生成 golden 波形；`verilite-tests` 对比 Verilite 仿真波形与 golden。

**阶段 1a 先落一份计数器 golden**：`verilite-tests/fixtures/waveform/counter4.v` 是定义这张表的 Icarus testbench（`always #1 clk = ~clk`，每个上升沿 `$strobe` 一行），`counter4.golden.txt` 是表本身——16 行 = 16 个上升沿，第 N 行对应 Verilite 的 tick `2N`（`period_cycles = 1` 时一周期两 tick，首个上升沿落在 tick 0），DFF 上电 bootstrap 那一行不入沿序。比对在 `verilite-tests/tests/phase1a_counter.rs`，除取值外还判沿间隔，故 tick 口径错也过不去。**表目前是手推的**：开发机无 iverilog（PATH / MSYS2 / scoop 皆无），WSL 建不起实例（虚拟机平台不支持）、podman machine 未启动，故「跑一遍 testbench 交叉核对」列为外部待办，属本文 §14 风险表 R-03 那条缓解措施的未做完的一半。**口径固定为表是基准**：Verilite 与 Icarus 不一致时先改内核对齐 IEEE 1364，不得改表迁就仿真结果；重新生成即 testbench 头部注释里的那条 `iverilog` + `vvp` 命令。

### 12.3 fixture

- `verilite-tests/fixtures/export_roundtrip/<NodeKind>/`：图等价 fixture（25 kind / distinct 小计 31 份）。
- `verilite-tests/fixtures/export_roundtrip/Lut/`：功能等价 fixture（3 份）。
- 总计 distinct 34 份；磁盘 35 份（`Output/` 为 `Input/` 副本）。
- **项目文件用 §10.1.1 确定性序列化；等价判定按需求 §9.2.1 结构比较，不比字节**。
- `verilite-tests/benches/`：B2/B3 基准电路生成脚本 + JSON。
- `verilite-tests/fixtures/waveform/`：阶段 1a 计数器 golden 表与定义它的 Icarus testbench（`counter4.golden.txt` / `counter4.v`，口径见 §12.2）。
- `verilite-tests/fixtures/verilog/`：阶段 2 的 V1—V5 五份 Verilog 样例（需求 §9.1.2 的 V1 半加器、V2 4 位行波进位加法器、V3 4 位计数器、V4 8 位移位寄存器、V5 两层嵌套），是解析、展开、渲染仿真与导出往返共用的同一批输入，`verilite-frontend` 与 `verilite-tests` 的测试按路径读取、不各留副本。

### 12.4 fuzz

- 目标：Verilog 解析器、图编辑 API。
- CI 每 PR 60s；nightly 1h；无 panic（NFR-04）。

### 12.5 CI

- `cargo test`：全部单元测试 + golden 回归 + 互逆测试。
- `cargo deny`：许可证（NFR-11）。
- `python tools/check_doc.py`：文档机械校验（FR-TEST-01；**检查对象 001/002/003 三份**；**23 条 = A 系列 16 条机械项 + K 系列 7 条**，口径见 CHANGELOG 附录 A 与 `003_tasks.md` §18；A5b 待源码、A9b 人工、A11/A12/A13 待需求定义后启用）。
- `criterion`：**B2/B3** 基准。
- app 内建计时：**B1/B4/B5** 在 CI nightly 记录基线（**CI 门禁非阻塞**，趋势观测）。**达标判定属阶段 4 人工验收，见 §13.6 与需求 §8.2**——「CI 门禁非阻塞」与「验收须达标」是两个口径，并不矛盾（需求 §10 OQ-97）。

---

## 13. 阶段交付与里程碑

### 13.1 阶段 0（3.5—4 周）

| 交付 | 内容 |
|---|---|
| core 骨架 | `Logic4`、`LogicVec`、`CircuitGraph`、`Project`、`LoadedProject`、`StimulusConfig`、`LayoutData`、`GraphEditor`（`revision: &mut u64`、`diagnostics: &mut Vec<Diagnostic>`）、`validate`（`check_all` / `check_incremental_all`，`check` / `check_incremental` 为 Error 过滤包装）、`Project::to_json/from_json`（返回 `LoadedProject`；失败时 `LoadError::InvalidProject` 携带全量，`LoadError::Json` / `VersionMismatch` 由 app 转诊断；§10.1.1 确定性序列化）、`CommandHistory`、`Change`、`EntityRef` |
| GUI 骨架 | 积木画布（egui-snarl）、平移缩放、节点渲染、调色板、连线、撤销/重做、保存/加载；每帧 `take_diagnostics` 汇入 `DiagnosticSink`；加载成功与失败路径的诊断都汇入 `DiagnosticSink`；`LoadError::Json` / `VersionMismatch` 由 app 转诊断后汇入 `DiagnosticSink` |
| 子图 | 新建/删除子图、子图实例化、子图管理面板 |
| 激励 | `StimulusConfig` 面板（按实例路径分组） |
| 校验 | 编辑 API 运行时拒绝子图源节点与 root 边界保留名 |
| 迁移 | 改名迁移（含 Submodule 前缀递归） |
| **FR-TEST-01** | `tools/check_doc.py` 首周交付；CI 强制执行；**检查对象 001/002/003 三份，23 条断言（A 系列 16 + K 系列 7）全部可执行且 0 FAIL** |

**验收**：拼出 20 种 P0 核心节点、保存/加载、撤销 100 步、子图实例化、多实例独立激励、**加载成功时 `LoadedProject.diagnostics` 逐项进入 `DiagnosticSink`（阶段 0 合法项目为空集）；加载失败时 `LoadError::InvalidProject` 携带的诊断全部进入 `DiagnosticSink`；`LoadError::Json` / `VersionMismatch` 由 app 转诊断后进入 `DiagnosticSink`**（孤键非空样例与面板可见性在阶段 1a 验收）、`check_doc.py` 通过；**FR-GUI-06 阶段 0 自测：500 节点帧时间 ≤ 33ms**。

### 13.2 阶段 1a（3—4 周）

| 交付 | 内容 |
|---|---|
| sim 内核 | `Simulator`、事件驱动、delta cycle、`BucketEvent::ClockEdge`、原语求值、波形历史、`SimInitError`/`StepError`/`RebuildError`、`run_reset_sequence` |
| 降级 | `lower_to_flat`、`clock_boundary_warnings` |
| 仿真 GUI | 连线着色、波形视图、诊断面板（FR-GUI-16）、控制栏（单步/运行 N/暂停/复位/应用修改/丢弃修改）、激励面板 |
| 控制栏 / 回显 / 波形落点 | `ui::control` 七入口 + 每帧 `advance_run` 续跑 + 运行态自请求帧；`ui::echo` 五档归约（含总线档，五档字形与颜色两两相异）；连线取值片由 app 侧 `Order::Foreground` 叠层自绘并手动命中（§14.1 C-12）；`ui::wave` 阶梯线 + `MAX_TRACES = 64` + 聚焦为高亮不过滤 |
| rebuild | pending 推导（`revision != applied_revision`）与 pending 即暂停、应用修改的「降级 → `Simulator::rebuild` → `mark_applied`」三步、状态延续（匹配上的 DFF 保留状态；匹配不上 → X；Input 按新网表激励重新排队；源节点从 `FlatNetlist.stimulus` 恢复）、历史清空 + `break_at` 断点标记、失败保留旧网表与 pending |
| 无主时钟 | `step_event`/`step_delta`；`run_cycles` 无主时钟按 `step_delta` 计步（需求 FR-GUI-09「运行 N = N 次 `step_delta`」） |
| 运行 N 准入 | `SimHandle::run_cycles` 置目标 + `advance_run` 跨帧续跑 + `pending_cycles` 只读剩余；`n > run_cycles_max` → `StepError::RunCyclesLimitExceeded { requested, max }`，整次拒绝（§6.6） |
| 复位 | 五步序列（含无主时钟分支）；`run_reset_sequence -> Result` |
| 已删除实例键 | 面板 `ui::keys`、恢复 / 清理两入口 `recover_removed_key` / `clear_removed_key`（只丢标记，不回填激励值）、加载与编辑期诊断（`StimulusKeyOrphaned`）；诊断面板（FR-GUI-16）按 `Severity` 分段 + 一键定位 |
| `discard` | `applied_snapshot` 恢复 + 清 history + `revision = applied_revision` + 清 diagnostics；控制栏「丢弃修改」为其唯一 UI 入口，只在 pending 可用，丢弃不动句柄与仿真时间 |

**验收**：计数器仿真（逐条对 §12.2 的 golden 表，含沿间隔）、波形正确、rebuild、多实例独立、Clock 边界实例级降效、复位序列五步、`discard` 恢复快照（含「丢弃修改」入口的置灰门）、含孤键项目加载成功且 `StimulusKeyOrphaned` 在诊断面板可见、`run_cycles` 分片剩余步数跨帧保留、`run_cycles` 超 `run_cycles_max` 返回 `RunCyclesLimitExceeded` 且不改状态、点连线取值片后波形聚焦到该 net、暂停后一帧也不推进、运行中每帧推进步数不超过帧预算、pending 出现即暂停且一帧不推进、应用修改后 DFF 状态与仿真时间延续且波形标出断点、rebuild 被拒时旧网表与 pending 均保留。

### 13.3 阶段 1b（1—1.5 周）

P1 运算节点：Mul/Shl/Shr/Eq/Neq/Lt/Le/Gt/Ge 仿真与渲染。

| 交付 | 内容 |
|---|---|
| P1 原语求值 | `verilite-sim` 的 `prim` 模块承担 9 种 P1 运算的求值：操作数按较宽者对齐、缺口补 X，`Mul` 取低 N 位，移位量是任意位宽的数据端口，比较类输出恒 1 bit；位宽规则出自需求 §4.6.4，落地口径记在本文 §7.2「P1 运算落地补充」 |
| 调色板 | `ui::palette::P1_KINDS` 把 9 种 P1 运算节点追加进根图与子图调色板（根图 29 项 / 子图 26 项），拖出即建对应 `NodeKind` 的节点；P1 运算不进需求 §7.9 的 20 种清单 |
| 渲染与编辑 | 画布按 §7.7 出节点标题与引脚文字；属性面板出「类型」行，改名经 `apply_draft` 落盘；参数编辑口径见下 |

**验收**：9 种 P1 运算节点可拖出、渲染、参数编辑，仿真单测通过。拖出与渲染分别由 `palette_drop`、`canvas_render` 集成测试判据；仿真单测的判据是走「应用修改」的降级→内核路径取值（`sim_panel` 的 `every_p1_operator_simulates_through_the_apply_path`），而非直接构造网表喂内核。

**参数编辑的本版口径**：9 种 P1 运算节点的参数恒为 `PrimitiveParams::None`，属性面板据此显示「该类型无可编辑参数」，可编辑字段只剩实例名与画布位置。本文 §6.2.1 的编辑器接口没有端口位宽写入入口，故编辑期这 9 种节点的端口一律 1 bit，net 位宽由降级并查集取成员端口的最大值（§6.2.3）。阶段 1b 的「参数可编辑」因此收敛为「改名可保存且面板不再显示为未交付」，位宽编辑另列待办。

### 13.4 阶段 2（3—4 周）

frontend：Verilog 解析、展开、映射、推断、导入校验；`Ast` 定义与实现（端口推断落在 `elaborate`，不设 `InferredPort`，见 §6.4）；自动布局；层次导航；封装子模块；编辑期多驱动警告（`MultiDriver`，经 `EditorHandle::take_diagnostics` 回传）。

| 交付 | 内容 |
|---|---|
| Verilog 解析（T2-02） | `lex` + `parse` 两个模块承担 §7.6 的 `parse(source) → Ast`：V1—V5 五份样例（§12.3）全部解析通过，覆盖 ANSI / 非 ANSI 两种端口风格、8 种门级原语、模块实例化、`assign` 与两种 `always` 形状；子集外的构造按 §6.4 的划分口径出 `ParseError` 或 `UnsupportedSyntax`，每条带文件 / 行 / 列与该行原文。判据落点 `verilite-frontend/src/parse_tests.rs`（50 个用例：23 条正向、27 条拒收与定位；T2-07 收口时由 `verilite-frontend/tests/parse.rs` 内移） |
| Verilog 展开（T2-03） | `elaborate` 模块承担 §7.6 的 `elaborate(Ast) → Project`：V1 / V3 / V4 / V5 四份样例（§12.3）展开为 `Project`，层次经 `SubmoduleRef` 保留、`instance_paths` 可查询且是降级后叶子路径的前缀；V2 在 T2-03 交付时于 `assign` 的位宽缺口处按需求 FR-VF-10 出 `WidthMismatch` 并点名 Resize 属 T2-06，不静默截断——**该拒收已随 T2-06 翻转为插入 Resize，见下方「宽度适配」行**。判据落点 `verilite-frontend/src/elaborate_tests.rs`（T2-03 交付时 **37** 个用例：5 条夹具判据、2 条层次与实例路径、4 条参数特化、10 条数据路径映射、16 条拒收与定位） |
| 子图边界推断（T2-05） | `elaborate` 按需求 §4.6.11 / FR-VF-11 推断**子图**边界 `PortKind`：`always` 敏感列表 → `Clock`、`if (p) q <= 常量; else q <= d;` 的条件 → `Reset`、Output 由驱动它的边界 Input **纯直通**（每 bit 恰一驱动、同一 Input、位号对齐）传递，否则 `Data`；父图 `Submodule` 端口经 §6.2.1 `port_specs` 自动随子图边界同步，无第二处同步代码。竞争推断出 `ParamInvalid` 并逐条回显识别提示与 `file:line:column`，不静默落 `Data`。V5 的 `v5_reg_slice.clk` 推断为 `Clock` **边界**（子图内仍无源节点）、`u_slice.clk` 实例端口同步为 `Clock`，**V5 的最后一类豁免撤销，全部 55 个用例改为零豁免断言**（`assert_sound` 与按字符串列名的豁免机制一并删除）。Enable 分支在 P0 导入侧不可达（需求 §4.6.10 把 enable 导入排 P1），有一条判据专门钉住该形状在子图里仍出 `UnsupportedSyntax`。推断出的 `Clock` 边界经 `lower_to_flat` 后接上父图时钟即不触发 FR-SIM-12 的 `ClockBoundaryUnconnected`，留空 `.clk()` 则恰出一条——推断结果贯通到仿真侧。判据落点同上文件，由 **46** 增至 **55** 个用例（新增 **9** 条：复位条件推断、Output 直通传递、非对齐位不算直通、多驱动不算直通、竞争推断拒收与提示、同 kind 多次不算竞争、root 非保留名馈线触发兼容矩阵拒收、子图 enable 形状仍拒收、推断经降级贯通到时钟边界警告） |
| root 端口识别（T2-04） | `elaborate` 按需求 FR-VF-11 把 **root 图的保留名 `input` 端口**建成 `Clock`/`Reset`/`Enable` **源节点**而不是边界（需求 §4.6.11 的「root 边界恒 Data」与「子图内不得有源节点」两条由此同时保持），并写激励默认值：`Clock` 的 `period_cycles = 1` / `running = true`、**primary 只给端口声明顺序里的第一个**，`Reset` 高有效停在 0，`Enable` 为 1。V3 / V4 导入后为 root，`clk`（及 V4 的 `rst`）识别成功且 primary 置位，两例的 `check_all` 断言由「两类豁免」收紧为**零豁免**；V5 在 T2-04 交付时只认顶层 `clk`，子图同名端口仍是 Data 边界，故只剩一类豁免——**该豁免已随 T2-05 撤销，见下行**。判据落点同上文件，T2-04 交付时由 **37** 增至 **46** 个用例（新增 **9** 条：识别集全 12 名逐名断言、primary 按端口表顺序而非体内声明顺序、无保留名即无源无激励、近似名不识别、Reset/Enable 默认值、子图同名端口不识别、多位保留名出 `ParamInvalid`、`output` 保留名留给加载校验拒收、primary 经 `lower_to_flat` 进网表） |
| 宽度适配（T2-06） | `elaborate` 按需求 §4.6.4 / FR-VF-10 在位宽不等处插入 `Resize`：源窄于目标取 `ZeroExtend`、源宽于目标取 `Truncate`，P0 无 signed 故永不取 `SignExtend`。插入点是 `operand` 与 `assign` 两处；LHS→RHS 位宽回传由 `width_of` 的 `a.max(b).max(want)` 天然成立，`assign c[8:0]=a[7:0]+b[7:0]` 的两个操作数各插一个 8→9 `ZeroExtend`、`Add` 输出 9 位。`Resize` 输入端口位宽按真实源位宽改写（§6.2.1 `port_specs` 表里默认 1 位），输入走待连端口队列故位选源先经 `Slice`。**适配只作用于表达式源**：实例输入连接自动适配，实例输出连接接的是赋值目标、两侧位宽由声明定死，仍出 `WidthMismatch`。**任务标题里的 DFF 归一化（`reset_value == init ⇒ None`）早在 T2-03 就已实现**，本轮复核未重写，只把「V3 从 0 起跑」从结构断言升级为仿真断言。**V1—V5 五份夹具首次全部展开通过**，V2 的拒收判据翻转为插入判据、`elaborate_err` 辅助函数随之删除。判据落点 `verilite-frontend/src/elaborate_tests.rs` 由 **55** 增至 **63** 个用例（新增 **8** 条：宽源截断、LHS→RHS 回传到两个加数、嵌套表达式逐层插入、有位宽字面量补零、无位宽字面量永不插入、位选源先 Slice 再 Resize、DFF 操作数适配到寄存器位宽、实例输出侧仍拒收）；跨 crate 的导入→降级→仿真验收落 `verilite-tests/tests/t2_06_resize.rs`（**4** 个用例：V2 的 4 位和零扩展进 8 位端口、9 位加法进位落到 bit 8（255+1=256 / 255+255=510）、Truncate 只留低 4 位、V3 第 0 周期 `q=0` 且逐沿加一到 15 再回卷）。该 crate 已同时依赖 core / sim / frontend / emit，故**未新增任何依赖**，`Cargo.lock` 仍 314 packages |
| 导入校验集成（T2-07） | `import` 集成 `validate::check_all`（§6.4）：读文件 → `parse` → `elaborate` → `check_all`，四类失败各归 `ImportError::Io` / `Parse` / `Elaborate` / `Validate`，**只有含 `Severity::Error` 才整次拒收**；成功与失败两侧的诊断一律由 app 汇入 `DiagnosticSink`（§9.3 的「加载/导入成功」「加载/导入失败」「app 转换」三条），`ImportError::Io` 不自带 `Vec<Diagnostic>`、按 §6.7 取 `Other` 由 app 转换。app 侧入口 = `bridge::import_verilog_file` + 顶栏独立的 verilog 路径框（与工程 JSON 路径分框：两者格式不同，共用会让「打开工程」读到 `.v` 时报一条与用户意图无关的 JSON 解析错）；失败返回 `None`，当前 `Project` 逐字节不变（需求 FR-VF-01）。**同版完成 §6.4 的收口**（对外只剩 `import`、`ImportError` 与 `LoadedProject` 再导出），`verilite-core` / `verilite-sim` / `verilite-emit` 零改动。**判据形状全部按实测写、不按推断写**：`verilite-tests/tests/t2_07_import.rs` **7** 条（五份夹具的 `diagnostics == check_all(&project)` 且为空集、多驱动样例 `assign y = a; assign y = b;` **导入成功**且带恰一条 `MultiDriver` Warning 无 Error、缺失文件 → `Io`（`kind == NotFound`）、**有驱动**的 `module top(input a, output clk); assign clk = a;` → `Validate` + `ParamInvalid`「root boundary `clk` uses a reserved name」（`validate.rs` 的保留名检查）、**无驱动**的 `module top(output clk); endmodule` → `Elaborate`（展开期先撞「`clk[0]` 无驱动却被读取」，根本走不到校验）、`Parse` / `Elaborate` 的 `Err` 向量长度恒 **1** 且 `source.file` 是 basename）——**同一份保留名源文本因有没有驱动落到两个不同 `Err` 变体**，故 §7.6「由加载校验按保留名拒收（T2-07 接入 `check_all`）」那条只在被驱动的形状上兑现，与「展开期不重复拒收」不冲突（`Elaborate` 那条报的是「输出无驱动」这条独立规则）；T2-04 快照设想的「一条判据」因此写成两条。`verilite-app/tests/verilog_import.rs` **6** 条判 GUI 侧那一跳：成功导入替换工程且面板显示 `诊断 (0)`、Warning 不拒收（3 节点工程换进来）、校验失败面板出「错误（1）」且 `editor.project()` 与导入前逐字节相等、读失败出 `Other` 且消息可见、导入后 `sim` 归 `None` 且 snarl 索引换成新工程、缩放跨工程残留的实测现状（见 §15 D-13）。**本轮实测证伪的两处预设已按现状登记**：需求 §9.3.2「FR-VF-01 导入校验」的三个拒收点里 `SourceNodeNotRoot` / `PrimaryClockConflict` 两条从 `.v` 到不了（§15 D-12）；§6.7 原把 `ImportError::Elaborate` 的 DiagCode 写成 `Other`，与 §6.4「三类自带」矛盾且被实测证伪，本版改为携带原 `DiagCode` |

> **判据路径口径（T2-07 收口）**：本表 T2-02 / T2-03 / T2-06 三行的判据落点按内移后的 `verilite-frontend/src/parse_tests.rs`、`src/elaborate_tests.rs` 登记；各版本总结段里 `verilite-frontend/tests/*.rs` 的历史提法逐字保留，不改写历史。

**验收**：V1—V5 渲染仿真、root 时钟源识别、子模块端口推断、单模块导入为 root、编辑期 `MultiDriver` Warning 可见。**本版进度**：解析（T2-02）、展开（T2-03）、root 端口识别（T2-04）、子图边界推断（T2-05）、宽度适配（T2-06）与导入校验集成（T2-07）已交付，「root 时钟源识别」「单模块导入为 root」「子模块端口推断」三项验收面已兑现，其余两项（V1—V5 渲染仿真、编辑期 `MultiDriver` Warning 可见）仍待 T2-08~T2-12；**V1—V5 五份夹具自 T2-06 起全部可展开，其中 V2 / V3 与两个内联形状已跑通导入→降级→仿真**，「V1—V5 渲染仿真」现在只差自动布局（T2-08）与 GUI 串演（T2-12），**`import` 入口已落地**。**T2-07 不单独关闭本表五项验收面中的任何一项**——它兑现的是需求侧 FR-VF-01 的「导入必须经过校验、未通过不改动当前 `Project`」，那是第一次有真入口可断言这条。

### 13.5 阶段 3（4—6 周）

emit：逐 NodeKind 映射、端口名规则、导出顺序；互逆测试（25 kind 图等价 + 1 kind Lut 功能等价）；版本迁移。

**验收**：25 kind 图等价 + 1 kind Lut 功能等价互逆全绿；版本迁移可用。

### 13.6 阶段 4（持续）

BRAM/DSP 桩；小地图；激励序列；波形导出 VCD/CSV。

**验收**：golden 回归全绿；**B1—B5 达标（人工签收，依据 nightly 基线；CI 门禁不阻塞，见 §12.5、需求 §10 OQ-97）**。

---

## 14. 风险与缓解

| 编号 | 风险 | 影响 | 缓解 | 阶段 |
|---|---|---|---|---|
| R-01 | `egui-snarl` 缩放/交互冲突 | 画布体验 | **已 spike，结论见 §14.1：可行，无需外层自定义视口变换**；须关闭 `selectable_labels`、显式设定缩放区间，视口裁剪与撤销语义由 app 侧兜住（C-9 / C-10） | 0 |
| R-02 | `sverilogparse` 对 `always` 支持不足 | FR-VF-02 | **已 spike，结论见 §14.2：其模块 AST 无过程块落点，且依赖链在本机不可构建——缓解措施已执行完毕，技术路线取本行原备选「自写最简子集解析」（§7.6），由 T2-02 起落码** | 2 |
| R-03 | 四态 X / 位宽回传与 Icarus 不一致 | 结果争议 | 严格 IEEE 1364；需求 §4.6.4 文档化；golden 对照 | 1a |
| R-04 | 降级后实例路径错位 | 回显错位 | FR-SIM-12 单测 + golden | 1a |
| R-05 | 大规模图渲染卡顿 | 交互 | 阶段 0 视口裁剪；阶段 1 文本缓存 | 0/1a |
| R-06 | 导出互逆失败 | FR-CG-06 | 需求 §4.6.10 映射表；逐 NodeKind 互逆测试；Resize 两 mode 统一；root 源节点导出名固定；命名连接；不可推断报错；Enable 边界导入未交付报错 | 3 |
| R-07 | PortKind 回读推断漂移 | FR-CG-06 | 需求 §4.6.11 推断算法 + 导出器义务；fixture 覆盖 Clock 边界；root 边界恒 Data | 2/3 |
| R-08 | B4 启动超时 | 首屏体验 | §11.4 后端探测超时 + 不加载上次项目 | 0 |
| R-09 | 成功/失败路径诊断被静默丢弃 | FR-GUI-24 / OQ-50 落空 | `LoadedProject.diagnostics` + `LoadError::InvalidProject(diagnostics)` + `LoadError::Json`/`VersionMismatch` 由 app 转诊断 + `EditorHandle::take_diagnostics` + `SimHandle::take_diagnostics` + §9.2「诊断回传约束（成功与失败路径）」 | 0 |
| R-10 | 阶段验收引用未交付能力 | 阶段无法签收 | §9.2「阶段可行性约束」；每个 `DiagCode`/类型/接口必须在该节交付表（含 prose）字面出现 | 0 |

### 14.1 R-01 spike 结论（T0-10 / T0-11 / T0-12 / T0-13，阶段 0）

**总结论：可行。缩放、平移、节点拖拽、连线均由 `egui-snarl` 0.12 原生提供，不需要外层自定义视口变换。** 但落地必须满足下列 13 项约束，其中 C-1 是 R-01 所指「交互冲突」的真实形态。

**C-1 必须关闭 `selectable_labels`（否则节点拖不动）**：egui 0.36 默认把 `Label` 变成可选中文本，其选区拖拽会吞掉 snarl 的节点拖动——实测抓在节点标题**文字上**拖拽完全无效，抓标题**空白处**才有效。在调用 `Snarl::show` 前置 `ui.style_mut().interaction.selectable_labels = false` 后，标题区域全部可拖。

**C-2 必须显式设定缩放区间**：`SnarlStyle` 默认 `max_scale = 2.0` 过窄，且首帧 auto-fit 会按内容尺寸把 scale 顶到上限（实测 2 节点、世界间距 200 → scale 3.145）。本项目取 `min_scale = 0.1`、`max_scale = 4.0`，覆盖 §7.7 三档阈值 0.4 / 1.2。**首帧 scale 随内容变化**，T0-12 若要稳定的初始档位须显式设定初始视图。

**C-3 LOD 的 scale 只能在 viewer 回调内读取**：`Snarl` 无公开的 scale/transform getter，`SnarlViewer::current_transform` 的 `TSTransform` 也未在 `egui_snarl` 下重导出。可用通道是 viewer 回调内的 `ui.ctx().layer_transform_to_global(ui.layer_id())`——`.scaling` 即 LOD 分档用的 scale，`.translation` 即平移。**帧结束后用 `layer_id_at` 查不到该变换**，故 scale 必须由 viewer 记录后交给 Canvas，不能在帧末查询。

**C-4 viewer 的 `Ui` 是世界坐标**：`ui.max_rect()` 直接等于节点世界矩形，`ui.pixels_per_point()` 恒为 1.0（snarl 用 layer 变换而非 ppp 实现缩放）。因此 §7.7「命中测试按屏幕像素最小半径 8px」在 viewer 内须换算为 `8.0 / scale` 世界单位。

**C-5 画布内的投放区不能注册 widget（否则收不到调色板载荷）**：`Snarl::show` 已在整个画布矩形上注册背景拖拽交互，之后在同一矩形上 `ui.interact(..., Sense::hover())` 得到的 `Response::hovered()` **恒为 false**，故 `Response::dnd_release_payload` 永不触发（实测载荷确实存在、`any_released()` 为真，只有 hover 位被挡）。正确通道是不注册任何 widget，直接判「本帧有释放 + 释放点落在 `ui.max_rect()` 内」后取 `egui::DragAndDrop::take_payload::<PaletteItem>(ctx)`。另：调色板按钮须显式 `Button::sense(Sense::click_and_drag())`，默认 `ui.button` 只有 click sense，不产生拖拽载荷。

**C-6 断连手势是右键点引脚，不是拖到空白处**：snarl 把「引脚拖拽释放到空白」定义为打开上下文菜单（`has_dropped_wire_menu` / `show_dropped_wire_menu`），**不删线**；真正的断连入口是右键引脚触发 `drop_inputs` / `drop_outputs`。因此 §7.7 的连线交互须按此手势实现，且 snarl→core 的断连回写以「core 有、snarl 无」的差集为准。

**C-7 节点矩形上不得再注册交互 widget，点击要跨两帧判**：在 `final_node_rect` 里对节点矩形 `ui.interact(rect, Sense::click())` 会吃掉引脚右键，断连手势随之失效（与 C-5 同源：snarl 已占用该区域的交互）。该回调只收集矩形、不注册任何 widget，选中判定改由 Canvas 自己在按下帧记 `press`、在释放帧比对命中节点。另注：egui 在**释放帧**就清掉 `press_origin`，所以「按下点」必须上一帧存下来，不能当帧从 `Response` 反查。

**C-8 缩放比逐帧收敛，变换未落定前引脚命中区与绘制位置错位**：一次滚轮之后 snarl 的 scale 还会连续漂好几帧才停（实测两节点夹具：1.545 → 1.803 → 2.062）。漂移窗口内，落在**画出来的**引脚圆心上的释放点不被接受，被接受的落点偏移约 +10 屏幕像素（scale 1.88–2.02 区间实测），圆心四周 ±5px 内全部失败；等 scale 连续两帧不变后，三档任意缩放比下引脚连线都正常。因此：① 无头测试取坐标前必须收束到 scale 稳定；② LOD 档位与视口裁剪用的变换是**上一帧**捕获的（C-3），缩放过程中档位滞后 1–2 帧，人手速下等价于一帧内，不作缺陷处理；③ §7.7「缩放后连线命中准确」的验收口径是收敛后的静止态。

**C-9 snarl 不做视口裁剪，裁剪只能由挂载集合控制**：实测 20 节点（15 个在屏外）仍有 20 次进入 viewer 回调，500 节点全量进入——`Snarl` 不为节点做可见性剔除。由此三条派生约束：① **首帧必须全量挂载**，auto-fit 只看得见已挂载内容且只在首帧发生一次（删掉 36/40 个节点后 scale 仍停在 0.78625，不会重算），首帧就裁会把初始档位钉死在局部；② **挂载集合不得为空**：变换只能在 viewer 回调里读（C-3），一个节点都不挂就读不到新变换，视口永久卡在旧位置，故视口落在空白处时保留离视口中心最近的 1 个节点，且当前选中节点强制保留以免拖拽中途被裁掉；③ 已挂载但出屏的节点**不产生绘制输出**，故「渲染数」是屏内节点数的代理，不能当作挂载数用。

**C-10 画布回写的节点位置必须按手势合并**：snarl 给新插入节点的位置是 `[0.0, 0.0]`，与 core 的「`positions` 无记录」不等价，逐帧按 `Option` 比较会给每个新建节点凭空提交一条 `MoveNode`；一次拖拽逐帧回写更会吃掉几十层撤销栈——实测 core 加一个节点后只收一帧，撤销栈顶就变成 `MoveNode`，Ctrl+Z 撤不掉那个节点。正确口径：与 `positions.get(id).copied().unwrap_or([0.0, 0.0])` 比较，位置先入待提交表，只在松手帧（`pointer.any_down() == false`）一次性提交，一次拖拽恰好一条命令。

**C-11 snarl 的视口状态挂在 `show()` 的 id 上，每张图必须有自己的 id**：多张图共用 `"verilite-canvas"` 时，即便 `Snarl::new()` 已重建、core 侧节点全部挂载（实测 2/2 进回调、引脚圆与节点轮廓照常画出），切过去的那张图也不再 auto-fit——`scale` 恒为 1.0、`layer_transform_to_global` 取不到变换，且**节点标题与端口名一个字都不画**；把 id 改成 `verilite-canvas-{graph}` 后同一夹具首帧即 auto-fit 到 3.34、标题齐全。两条推论：① id 按图分片顺带让每张图保住自己的视口，故 T2-09「返回后父图视口恢复」不得退回共用 id；② 切图时 Canvas 侧缓存的变换必须一并清掉（`transform = None`），否则首帧会拿上一张图的缩放去做 LOD 分档与裁剪。

**C-12 `egui-snarl` 0.12 的 wire widget 钩子是死代码**：`SnarlViewer::has_wire_widget` 与 `show_wire_widget` 在整个 crate 里**没有任何调用点**（0.12.0 逐文件核对，只有 trait 默认实现），实现它们不会画出一个字，也不会得到任何点击事件。故 §7.7 的连线取值回显只能由 app 自绘：`Snarl::show` 返回后，用 C-7 收集的节点世界矩形 + C-3 记录的视口变换把世界中点换算到屏幕，画进 `Order::Foreground` 图层，命中测试自己按矩形判。**不得改成在 `show_wire_widget` 里画**——那是把一个不存在的通道当依据。连带口径：叠层不注册 widget（C-5 / C-7 同源风险），远档不画片。

**C-13 刚由禁用变亮的按钮，下一帧的点击不被认领**：egui 0.36 的 `Response::clicked()` 由 `clicked_by(PointerButton)` 决定，而 CLICKED 标志要求**按下帧**该 widget 的 id 已被判为悬停，悬停判定用的是**上一帧**的布局结果。于是「同一帧点『运行』让『暂停』由灰变亮，紧接下一帧按下 + 释放」点不着：实测按下帧 `pointer.button_clicked(Primary)` 为真、`interact_pos` 正落在按钮矩形内，而 `clicked_by(Primary)` 为假、该 widget 的 `hovered()` 亦为假。真人操作天然多给一帧，手感无影响；**无头交互测试必须在换态帧之后先跑一帧再取落点点击**（现有 `click_bar` 的取落点帧正好充当该帧）。派生约束：置灰判定与点击判定同帧完成的面板，其状态机跨两帧推进，测试与验收都不得假设「一帧点、下一帧就停」。

**实测帧预算（无头只含 egui UI pass，不含 tessellation 与 GPU 呈现）**：500 节点夹具首帧全量挂载，auto-fit 后 scale 被 min_scale 0.1 钳住，稳定帧挂载 399（余下 101 个在屏外，C-9 的裁剪生效）。本组数值是 1a 的最终布局（两条顶栏 + 右栏三页签 + 诊断与波形两条底栏）下重测，画布仍是 650px 宽。**夹具一**：500 个无连线 Const、未「应用修改」——release 六次运行均值 **2.49—3.41ms** / 峰值 **3.49—5.16ms** / 掉帧 0；同一夹具缩放到近档只挂 1 个节点后均值 0.07—0.11ms；debug 构建均值 26.8—29.4ms / 峰值 30.9—38.9ms，近档 1.22—1.27ms。**夹具二（v0.20 随 T1a-08 新增）**：500 节点两两连成 250 根线、建起仿真句柄并步进四步，停在 scale 0.434 的中档，全 500 节点挂载、**250 张取值片 + 64 条波形迹线**同时在场——release 三次运行均值 **6.09—6.57ms** / 峰值 **8.39—10.82ms** / 掉帧 0—2；debug 均值 46.7ms。两档之差**不能全部归给回显**：夹具二比夹具一多挂 101 个节点、且停在中档（端口名照画），量的是「回显叠层 + 波形 + 中档节点」的合计。即便如此，1a 的全部绘制量仍远在 33ms 内。区间是多次运行的实测散布，不是估计。故 FR-GUI-06 的「500 节点 ≤ 33ms」以 **release 构建 + 生产 `FrameMeter`** 为验收口径（§11.5），debug 数值只作开发参考；端到端含呈现的 B1 仍须真机窗口量。

**版本绑定（R-01 副产物）**：`egui-snarl` 0.12 依赖 egui 0.36，故 `eframe` 锁 0.36（**不是** 0.37）；`egui_plot` 须取 0.37（0.36 会拉入 egui 0.35，导致依赖树出现两份 egui）。

**egui 0.36 破坏性变更（影响 §6.1 app 骨架）**：`App::ui(&mut Ui, &mut Frame)` 取代 `update`；`egui::Panel::{top, bottom, left, right}` 取代 `TopBottomPanel` 等；`.default_size()` 取代 `.default_height()`；`Context::run_ui` 取代 `Context::run`。

**wgpu 30 后端配置（影响 §2.3）**：`InstanceDescriptor` 无 `Default`（需要 display handle），后端优先级须改写 `WgpuConfiguration::default()` 内的 `WgpuSetup::CreateNew`，不能自行构造。

**验证方式与其局限**：开发机桌面处于锁屏状态，无法目视验收窗口外观；spike 改为无头驱动 `Context::run_ui` 并检查 `FullOutput.shapes`，7 条测试落在 `verilite-app/tests/zoom_spike.rs`（缩放增/减、缩放区间覆盖三档、平移、节点拖拽回写、视图变换不污染 `LayoutData`、scale 读取通道）。两条测试基础设施约束：snarl 的节点矩形存在 egui memory 中，**跨帧必须复用同一 `Context`**；连线渲染为嵌在 `Shape::Vec` 内的 `Path`，计数须递归。**窗口外观与真实鼠标手感仍待人工签收。**

### 14.2 R-02 spike 结论（T2-01，阶段 2 开工前）

**总结论：`sverilogparse` 不满足 FR-VF-02，前端技术路线定为本文 §14 R-02 的原备选——自写最简子集解析，落点 T2-02（§7.6）；D-02 随本版关闭（§15）。下面两条证据相互独立，任一条单独成立即足以否掉该 crate；第二条不止针对它，是本机的环境约束。**

**证据一：该 crate 的 AST 形态装不下过程块**（docs.rs `sverilogparse` 0.3 的公开条目，本版抓取）。crate 自述是 "A structural verilog parser written in Rust"，根结构体文档为 "Packages all content in structural verilog, in an unmodified manner"；入口 `SVerilog::parse_str` 返回的 `SVerilog` 只带一个 `modules` 表，元素为 `(Substr, SVerilogModule)`，而 `SVerilogModule` 的公开字段只有四个：`ports`、`defs`、`assigns`、`cells`。需求 §9.1.2 的 V2 / V3 / V5 与 FR-VF-02 要求的 `always @(posedge clk)` 单条非阻塞赋值加同步复位 `if/else` 是过程性构造，这套 AST 里没有任何节点能承载它们。所以「支持不足」的形态不是解析得差，而是解析结果表达不出来——与本文 §14 R-02 的措辞相比，实际结论更强。另有一条次级口径问题：其错误通道给的是自由格式文本，与需求 FR-VF-07 要求的文件 / 行 / 列定位不同源，即便证据一不成立也仍要在它外面再包一层错误转换。

**证据二：该 crate 在本机不可构建，故 spike 的「实测解析」半程未跑成**（本版实测）。把 `sverilogparse` 0.3 加为 `verilite-frontend` 的 dev-dependency 会拉入 19 个包，构建止于其依赖 `stacker` 的 build script：C 工具链把它的 `src/arch/windows.c` 读成密文，报 C4819 编码警告加 C2059 / C2018 / C3872 三个语法错，出错字节是 0x40 / 0x1f / 0x15 一类不可能出现在 C 源码里的值。根因是本机对 vendored crate 源码的静态加密——`rustc` 读得到明文，Read / Bash / Python 与 C 编译器读到的是密文，而本项目约定**不绕过该加密**。由此得到一条比 R-02 宽得多的派生约束：**任何带 C 构建步骤的依赖在本机一律构建失败**。本项目现有依赖树全为纯 Rust，不受影响；后续新增依赖（含 parser generator 一族，`pest` 正经 `stacker` 走 C）须先把这条当硬门槛。**因此本版没有「`sverilogparse` 遇到 `always` 究竟给什么错误」的实测数据**：按需求 §9.1.2 写好的 V1—V5 加一份故意写坏的样例夹具从未执行成功，已随本版删除，不留半截测试。

**自写子集的成本口径**（本文 §14 与 003 §8 的复杂度分级不动，T2-02 仍 L、T2-03 仍 XL 需二次拆分；本版只补判据）：文法取需求 FR-VF-01 / 02 / 03 与 §9.1.2 的闭集——模块声明与端口方向、`parameter`、`wire` / `reg` 及其声明初值、八种门级原语与子模块实例化、`assign`、位选与部分选、`always @(posedge clk)` 内的单条非阻塞赋值与同步复位 `if/else`，超出即拒收并给文件 / 行 / 列（FR-VF-07）。落码形态为词法表 + 递归下降，不引 parser generator（理由见证据二）；行列由 token 自带偏移算出，不靠事后从错误文本里找。规模上有一条反向约束：FR-VF-01 规定该子集**零新增 IR**，即文法每扩张一处，`core` 的 IR 与 `validate` 同批要跟着扩，所以自写解析器的边界与需求 §9.1.2 的样例集是一对一的，不存在「先写通用 Verilog 前端再裁剪」的省事路径。

**依赖树与代码现状**（本 spike 的净效果是不新增依赖）：`sverilogparse` 已从 `verilite-frontend` 的 dev-dependencies 移除，`Cargo.lock` 回到 **314 packages** 且不含 `sverilogparse` / `pest` / `stacker` 条目；`verilite-frontend` 的依赖仍是 `verilite-core` + `thiserror`，`src/lib.rs` 仍是占位实现——阶段 2 的解析器从这里开始写。本版零代码改动（spike 的加依赖与删依赖互相抵消，工作树回到 v0.23 的状态），四道门禁复跑无回归，数值见文末总结断言。

---

## 15. 开放设计点

| 编号 | 问题 | 当前倾向 | 决策期限 |
|---|---|---|---|
| D-01 | 波形库最终选型 | **已确认**：`egui_plot` 0.37 折线画阶梯线（§2.2、§7.7 波形视图）——阶梯不是图元类型，每次变化补「旧电平持续到此刻 + 垂直跳变」两点，折线直连即成；版本锁 0.37 的理由见 §14.1 版本绑定 | **已关闭**（阶段 1a 开工前，T1a-08 落码） |
| D-02 | `sverilogparse` 是否满足需求 | **已确认：不满足**——其模块 AST 无过程块落点，且依赖链在本机不可构建（§14.2 两条证据）；路线取原备选「自写最简子集解析」（§7.6），由 T2-02 起落码 | **已关闭**（阶段 2 开工前，T2-01 spike） |
| D-03 | 仿真线程模型 | P0 主线程；P1 工作线程 | 阶段 1a 结束前评估 B2 |
| D-04 | LOD 阈值 | 远 < 0.4，近 ≥ 1.2 | 阶段 1a 调优 |
| D-05 | 波形历史容量 | 默认 10000 每信号 | 阶段 1a 结束前评估 B5 |
| D-06 | 项目文件 JSON 是否压缩 | P0 不压缩；P2 评估 | 阶段 4 |
| D-07 | 行为级 Verilog 范围 | 阶段 3 再评估 | 阶段 3 开工前 |
| D-08 | 项目文件扩展名 `.verilite.json` | **已确认**：`.verilite.json`（§10.1） | **已关闭**（阶段 0 开工前） |
| D-09 | 非 primary Clock 的沿排产与对齐 | `Scheduler.next_clock_edge` 只有一个槽位，当前只排主时钟的沿、非 primary Clock 不排沿（其 clk 恒 Z）；需求 §4.6.7 只给了 `period_cycles` 的单位，未给多时钟的排产与对齐语义 | 阶段 1a 结束前（T1a-03 的 DFF 敏感沿需要） |
| D-10 | `run_cycles` 超上限处置：返回值 / 错误变体 / 是否保留剩余计数 | **已确认**：整次请求拒绝 `StepError::RunCyclesLimitExceeded { requested, max }`，**不钳制**、不改 `pending_remaining`；跨帧续跑另有入口 `advance_run`，剩余步数经 `pending_cycles` 只读暴露（§6.6、§6.7、§9.4） | **已关闭**（T1a-06 开工前） |
| D-12 | 需求 §9.3.2「FR-VF-01 导入校验」列的三个导入拒收点，T2-07 实测只有保留名一条能从 `.v` 到达 | `SourceNodeNotRoot`（子图含 Clock）与 `PrimaryClockConflict`（双 primary）两条形状从 `.v` 到不了：子图里的 `always @(posedge clk)` 只建 `Dff`、`Clock` 源节点只落 root；`input clk, input clock` 的两个 Clock 源节点都在 root，而 primary 按需求 FR-VF-11 只给端口声明顺序的第一个——两种形状实测均为 **Ok + 0 诊断**。两条码在 `check_all` 里都活着，core 单测用手工构造的 `Project` 各测两条（`check_all` 与 `check_incremental` 各一），缺的是「哪个入口能给出那个形状」。触发入口待勘：或归编辑期 GUI 连接 / JSON 载入，或由 T2-11 / T2-12 覆盖。**不改需求那条验收行**——「验收列只增不减」只钉需求 §4 的 FR 行、不钉需求 §9.3.2，且改它越过「功能需求零改动」的授权 | 阶段 2 收尾（T2-12）前，或作者另行指定 |
| D-13 | 换工程（打开工程 / 导入 Verilog）时画布视口是否重置 | `Canvas::reset_view()` 重建 `Snarl` 与 `transform`，但 snarl 的视口状态存在 egui memory 里、键是 `verilite-canvas-<graph>`（§14.1 C-11「每图一个 `show()` id」）；换工程后 graph 仍是 0，id 不变，故上一份缩放被原样读回，`ui::project::open()` 注释里的「画布视图一起重建」实际只对句柄与 snarl 索引成立。`verilite-app/tests/verilog_import.rs` 有一条判据如实钉住该现状、不把它写成规定。出路两条：给 id 追加一个随 `reset_view()` 自增的 epoch（要同步改 §14.1 C-11 的 id 口径），或在本文 §7.7 画布段与 §13.1 明确「缩放跨工程保留」是有意的 | 阶段 2 收尾（T2-12）前 |
| D-11 | rebuild 时 Input 的「待生效值」如何保留 | **已确认**：排队值是 `StimulusConfig` 的派生态，rebuild 按**新网表激励**重新排队，不携带旧内核队列（携带会盖掉用户刚写入的目标值）；需求 §4.6.2 该句按此解释，文字零改动（§5.7、§6.3） | **已关闭**（阶段 1a T1a-10） |

> **开工前门**：「决策期限」为**阶段 N 开工前**的条目（D-01 / D-02 / D-07 / D-08 / D-10）是**开工前置**，须在对应阶段第一个任务动工前有结论。**D-08 已关闭**（§10.1 已定 `.verilite.json`），故**阶段 0 无未决的开工前设计点**；**D-10 已关闭**（§6.6 已定 `run_cycles` 超上限处置），故 T1a-06 无未决开工前设计点；**D-01 已关闭**（`egui_plot` 0.37 阶梯线已随 T1a-08 落码，见 §7.7 波形视图；需求 §10 OQ-02 本就标注非阻塞），故**阶段 1a 无未决的开工前设计点**；**D-02 已关闭**（T2-01 spike 结论见 §14.2，路线已落 §7.6），故**阶段 2 无未决的开工前设计点**；D-07 留阶段 3 评估。本表此前无人承接开工前门，v0.16 补本注明确口径；本版按同一口径登记 D-02 的关闭。

---

## 16. FR → 设计落点追溯

### 16.1 追溯表

> 来源：需求 §4 全 71 条现役 FR（FR-VF-04 已退役，不计入表体）。设计落点列引用本文档 § 或接口名。未落地的写「未落地 + 阶段」。

| FR ID | 优先级/阶段 | 设计落点 | 覆盖状态 |
|---|---|---|---|
| FR-CG-01 | P0 / 0 | §4.2、§4.3、§4.4、§4.5、§4.8 | 已落地 |
| FR-CG-02 | P0 / 0 | §6.2.1 `GraphEditor`；§7.1 | 已落地 |
| FR-CG-03 | P0 / 0 | §6.2.1 `connect`；§6.2.2 位宽校验 | 已落地 |
| FR-CG-04 | P0 / 0 | §4.8 `LayoutData` | 已落地 |
| FR-CG-05 | P0 / 0 | 需求 §7.8 `SubmoduleRef`；§4.2 `CircuitGraph` | 已落地 |
| FR-CG-06 | P1 / 3 | §6.5 `emit`；§7.4；§12.3 fixture | 已落地（阶段 3） |
| FR-CG-07 | P0 / 0 | §6.2.1 undo/redo；§7.1 严格等价 | 已落地 |
| FR-CG-08 | P0 / 2 | §6.4 `import` → 自动布局 | 已落地（阶段 2） |
| FR-CG-09 | P0 / 0 | 需求 §7.8 `SubmoduleRef`；§4.4；§6.2.2 接口映射校验 | 已落地 |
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
| FR-SIM-05 | P0 / 1a | §6.3 接口；§6.6 `SimHandle`（`run_cycles` 在 app 层；`run_reset_sequence` 待需求侧登记） | 已落地 |
| FR-SIM-06 | P0 / 1a | §6.3 `WaveSlice`；§7.2 波形历史 | 已落地 |
| FR-SIM-07 | P0 / 1a | §4.4 `Dff`；§7.2 DFF 求值 | 已落地 |
| FR-SIM-08 | P0 / 1a | §7.5 多驱动求值 | 已落地 |
| FR-SIM-09 | P0 / 1a | §7.5 Z 语义；§4.6 未连接 | 已落地 |
| FR-SIM-10 | P0 / 1a | §6.3 `TimeCursor`；§4.7 `SimEvent` | 已落地 |
| FR-SIM-11 | P0 / 1a | §5.7 rebuild；§6.6 `EditorHandle::apply` | 已落地 |
| FR-SIM-12 | P0 / 1a | §6.2.3 `lower_to_flat` + `clock_boundary_warnings` | 已落地 |
| FR-SIM-13 | P1 / 2 | §7.5 编辑期多驱动 Warning；§9.2；§6.6 `EditorHandle::take_diagnostics` | 已落地（阶段 2） |
| FR-SIM-14 | P1 / 1b | §13.3 P1 运算节点 | 已落地（阶段 1b） |
| FR-SIM-15 | P0 / 1a | §4.5 `RemovedInstanceKey`；§7.8 | 已落地 |
| FR-VF-01 | P0 / 2 | §6.4 `import`；§5.2 | 已落地（阶段 2） |
| FR-VF-02 | P0 / 2 | §6.4；§7.6 DFF 归一化；需求 §4.6.10 | 已落地（阶段 2） |
| FR-VF-03 | P0 / 2 | §7.6 层次保留 | 已落地（阶段 2） |
| FR-VF-05 | P1 / 2 | §7.6 源码定位（阶段 2 P1） | 已落地（阶段 2） |
| FR-VF-06 | P2 / 3 | §7.6 行为级（阶段 3 P2） | 未落地（阶段 3） |
| FR-VF-07 | P0 / 2 | §6.4 `ImportError::Parse`；§7.6 | 已落地（阶段 2） |
| FR-VF-08 | P2 / 3 | 阶段 3 评估 | 未落地（阶段 3） |
| FR-VF-09 | P0 / 2 | §7.6 声明初值 | 已落地（阶段 2） |
| FR-VF-10 | P0 / 2 | §7.6 Resize 插入 | 已落地（阶段 2） |
| FR-VF-11 | P0 / 2 | §7.6 端口识别与推断（阶段 2） | 已落地（阶段 2） |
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
| FR-GUI-24 | P0 / 1a | §7.8 已删除实例键面板；§9.3 孤键诊断可见 | 已落地（阶段 1a） |
| FR-PRJ-01 | P0 / 0 | §6.2.4 `Project::to_json` / `from_json`（返回 `LoadedProject`）；§10.1.1；§5.6 | 已落地 |
| FR-PRJ-02 | P0 / 2 | §6.4 `import`；§7.6 | 已落地（阶段 2） |
| FR-PRJ-03 | P1 / 3 | §6.5 `emit` | 已落地（阶段 3） |
| FR-PRJ-04 | P1 / 3 | §10.2 版本迁移 | 已落地（阶段 3） |
| FR-PRJ-05 | P2 / 4 | §10.3 波形导出 | 未落地（阶段 4） |
| FR-TEST-01 | P0 / 0 | §1.3 断言口径；§6.1 CLI；§12.5 CI；§13.1 交付（**23 条 / 三份文档**）；`tools/check_doc.py` | 已落地 |

**覆盖统计**：表内 71 条现役 FR——已落地 **65**、未落地 **6**（FR-SIM-04、FR-VF-06、FR-VF-08、FR-GUI-14、FR-GUI-19、FR-PRJ-05）；FR-VF-04 已退役，不计入表体。未落地项均为 P2 阶段 3/4 或行为级语法。

### 16.2 版本绑定

| 项 | 值 |
|---|---|
| 本文档版本 | v0.30 |
| **绑定需求版本**（头部独立行） | v0.5.13 |
| 绑定校验 | 需求侧断言 **A11**：本文档头部「绑定需求版本」== 需求文档头「版本」。**A11 尚未在需求 §9.5 定义；待定义后启用。** |
| 引用校验 | 需求侧断言 **A12**：本文档引用的每个 FR ID 与 `需求 §x.y` 必须在需求文档中存在。**A12 尚未在需求 §9.5 定义；待定义后启用。** |
| 错误映射校验 | 需求侧断言 **A13**：§6.7 表必须覆盖所有错误枚举的全部变体。**A13 尚未在需求 §9.5 定义；待定义后启用。** |

**引入条件**：A11/A12/A13 必须先在需求 §9.5 + FR-TEST-01 验收列 + CHANGELOG 附录定义，再在本文档引用；在此之前三者**不进入 CI**，本文档只按上表口径描述。

### 16.3 OQ → 设计落点

> 本表穷尽全文引用的 OQ（当前 26 个）。选型类 OQ 的选型依据另见 §2.1 / §2.2。

| OQ | 设计落点 |
|---|---|
| OQ-01 | §2.1、§10.1 |
| OQ-02 | §2.2、§7.7 波形视图 |
| OQ-05 | §2.2、§7.7 |
| OQ-15 | §6.2.1 `remove_node` |
| OQ-17 | §4.4、§4.5、§6.2.3、§7.2 |
| OQ-29 | §4.5、§6.2.3、§7.8 |
| OQ-33 | §4.6、§6.2.3 |
| OQ-34 | §6.2.3 |
| OQ-35 | §4.4 |
| OQ-42 | §4.4、§6.2.2 |
| OQ-44 | §4.5、§7.8 |
| OQ-50 | §4.5、§7.8、§9.3 |
| OQ-51 | §7.8 |
| OQ-52 | §5.2、§7.6 |
| OQ-54 | §7.4 |
| OQ-58 | §5.6、§6.2.2、§6.2.4、§6.4 |
| OQ-59 | §5.4、§6.2.3、§7.2 |
| OQ-61 | §5.2、§7.6 |
| OQ-67 | §7.4 |
| OQ-70 | §6.5、§7.4、§7.6 |
| OQ-72 | §3.4、§7.4 |
| OQ-75 | §7.4 |
| OQ-82 | §4.4、§6.2.2 |
| OQ-83 | §6.5、§7.4 |
| OQ-96 | §1.3、§6.1、§12.5、§13.1 |
| OQ-97 | §12.5、§13.6 |

---

**一句话总结**：设计文档 v0.30 是**阶段 2 第六个实现任务 T2-07（`import()` 集成 `validate::check_all` + 对外接口收口）的落地登记**版本，与需求 v0.5.13 配套：本版**不改需求、不改 §16.1 的 FR 落点与覆盖状态、§9.2 / §9.3 逐字未改、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」的对外承诺逐字未改、§7.6 的解析器选型 / 映射流程 / 关键决策 / 解析面 / `begin`-`end` 等价口径 / 解析不做推断六段与十二条展开口径逐字未改、§13.4 的 T2-02~T2-06 五行除判据路径外逐字未改、`verilite-core` 一行代码都没新写**，只做七组改动——① §6.1 crate 表删掉 frontend 行的「阶段 2 在途 `Source`、`Ast`、`parse`、`elaborate`、`instance_paths`」对外清单，改为登记收口后的 `import` / `ImportError` 与 `LoadedProject` 再导出；② §6.4 的三条在途 / 收口条款改为完成时，并把收口的真实代价写在测试布局上（两份判据测试内移为 crate 内 `#[cfg(test)]` 模块，frontend 判据从「集成」变「单元」、套件数净减 2）与随之的死代码清理（`Ident::new` / `Span::join` 删除、`Dir::Inout` 删变体、`instance_paths` 降 `#[cfg(test)]`）；③ §6.7 表 `ImportError::Elaborate` 的 DiagCode 由 `Other` 改为「携带原 `DiagCode`」——原写法与同文档 §6.4「三类自带 `Vec<Diagnostic>`、app 直接汇入」互相矛盾，并被实测证伪（展开诊断带的是 `ParamInvalid`），属**文档漂移而非实现偏离**；④ §12.1 的 `frontend::import` 行由预告改为已交付并给出 **7** 个用例与分类；⑤ §13.4 增一行 T2-07 交付记录、表后加一条判据路径口径注、把三处失效的 `verilite-frontend/tests/*.rs` 落点改为内移后的文件、改写验收进度句（摘掉「`import` 入口（T2-07）仍未落地」）；⑥ §15 增 D-12（需求 §9.3.2 的三个导入拒收点实测只有保留名一条能从 `.v` 到达）与 D-13（换工程时 snarl 存在 egui memory 里的视口不随 `reset_view()` 重置）两条开放设计点，并把 §16.2「本文档版本」由 v0.28 订正为 v0.30（v0.29 级联时漏改，本版一并补）；⑦ 本段总结，并**恢复「§9.2 五条『check_doc.py 可校验』约束无脚本可跑」的登记句**——该句最后出现在 v0.22 段的本文段里，v0.23~v0.29 七版逐级写丢，读者按当前版本读会以为这五条已被门禁覆盖。**门禁读数由此不变仍是如实值：23 条全绿不覆盖诊断管线口径。****核心口径**：`import` 的四类失败分别归 `ImportError::Io` / `Parse` / `Elaborate` / `Validate`，**只有含 `Severity::Error` 才整次拒收**，成功与失败两侧的诊断都由 app 汇入 Sink（§9.3 三条路径逐字沿用，本版零改动）；`Io` 取 `Other` 是 §6.7 表本来就写的，不是权宜。**判据形状一律先跑一次性探针打真实 API、再写测试**，本轮两条预设因此被推翻：一是「`module top(output clk)` 一条就够测 `Validate`」——实测**同一份保留名源文本因有没有驱动落到两个不同 `Err` 变体**（无驱动 → `Elaborate`「`clk[0]` 无驱动却被读取」，有驱动 → `Validate`「root boundary `clk` uses a reserved name」），所以 §7.6 那条「由加载校验按保留名拒收（T2-07 接入 `check_all`）」只在被驱动的形状上兑现，与「展开期不重复拒收」不冲突；二是「`notgate y, a, b;` 会给展开期操作数多于一个」——门级原语在解析器里与模块实例化走同一个产生式，端口连接必须是圆括号列表，逗号形式在解析期就拒收。附带两条实测确认：`Err` 分支向量长度恒 1 的既有口径成立、不必改；干净夹具的 `LoadedProject.diagnostics` 与 `check_all` 逐项相等且为空集，多驱动样例**导入成功**并带一条 `MultiDriver` Warning——这与 §12.1 预写的判据行逐字吻合，也让 003 T2-07 判据后半句「与 `check_all` 一致」成为一个可断言的等式。还有一条要作者表态：§12.1 那行结尾的「多驱动样例 P1」标注与 T2-07 属 P0 之间的关系，本版按「提前写成断言」登记，不擅自改判据归属。**本版门禁实测**：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets -j 2 -- -D warnings`、`cargo test --workspace -j 2`（**29 套件 / 515 passed / 0 失败**：app 单测 **51** + app 集成 **136**（12 套件，含本版新增 `verilog_import` **6** 条）+ core 单测 121 + sim 单测 72 + frontend 单测 **113**（`parse_tests` 50 + `elaborate_tests` 63）+ verilite-tests 集成 **22**（4 套件，含本版新增 `t2_07_import` **7** 条），另有 **9 个 0 用例套件**）、`python tools/check_doc.py`（**断言集 23 条 PASS / FAIL 0 / SKIP 0**，额外项 A5b=PASS、A6 git 基线=PASS）全绿；`Cargo.lock` 仍 314 packages、**未新增任何依赖**；文末总结段存在；末尾换行符 True。**§9.2 的五条「check_doc.py 可校验」约束（一致性约束 / 诊断回传约束 / 阶段可行性约束 / 汇入完备性 / 自带声明一致性）在 `check_doc.py` 里零实现**——脚本读 002 只有三处用途（收集 `R-xx` 行、K7 的标题集、末尾打印版本号），`sec_text('6.7')` / `sec_text('9.2')` / `ImportError` / `Vec<Diagnostic>` 全文零命中；`check_doc.py` 现实现 A 系列 16 条 + K 系列 7 条 = 23 条，不含这五条，其脚本状态见 `003_tasks.md` §12 与本文件 §16.1 FR-TEST-01 行。本登记句自 v0.23 起在本文段写丢，本版恢复；把它补成断言要同时改需求 FR-TEST-01 的「23 条」口径，属功能需求变更，不由本版代决。**以下为 v0.29 的口径（本版逐字沿用，未作改动）**：设计文档 v0.29 是**阶段 2 第五个实现任务 T2-06（DFF 归一化复核 + Resize 插入）的落地登记**版本，与需求 v0.5.13 配套：本版**不改需求、不改 §16.1 的 FR 落点与覆盖状态、§9.2 / §9.3 逐字未改、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」的对外承诺逐字未改、§7.6 的解析器选型 / 映射流程 / 关键决策 / 解析面 / `begin`-`end` 等价口径 / 解析不做推断六段逐字未改、T2-03 九条展开口径中的七条逐字未改**，只做六组改动——① §7.6 增一条「宽度适配与 Resize 插入」（展开口径由十一条增为十二条），末条「本阶段不做的事」摘掉 T2-06 并把「位宽不等一律出 `WidthMismatch`」更正为「插 `Resize`」、记下 V2 判据的翻转，「表达式 → 节点树」条加一句指向新条的交叉引用；② §6.1 crate 表与 §6.4 模块划分 / 在途接口 / 本阶段不产出共四处的交付标记同步到 T2-06；③ §12.1 的 elaborate 行改为五份夹具全部展开 + **63** 个用例，并**删除 T2-05 遗留的 `frontend::infer` 行**（该模块已显式取消，覆盖面早已并入 elaborate 行）；④ §12.3 的 Verilog 夹具读取方补上 `verilite-tests`；⑤ §13.4 增一行交付记录、给 T2-03 行的 V2 拒收句加时点限定、改写验收进度句；⑥ 本段总结。**核心口径**：源窄于目标取 `ZeroExtend`、源宽于目标取 `Truncate`，P0 无 signed 故**永不取 `SignExtend`**；插入点只有 `operand` 与 `assign` 两处，LHS→RHS 位宽回传由 `width_of` 的 `a.max(b).max(want)` 天然成立、不是新机制；`Resize` 输入端口位宽必须按真实源位宽改写（`port_specs` 表里硬编码 1 位），输入必须走待连端口队列，故位选源先经 `Slice` 再进 `Resize`。**适配只作用于表达式源，不改写赋值目标**——实例输入连接走 `operand` 故自动适配，实例输出连接两侧位宽都由声明定死、仍出 `WidthMismatch`；这条窄读的依据是需求 §4.6.4 的位宽表与回传规则讲的都是表达式、FR-VF-10 验收列只点名 V2 与 `assign c[8:0]=a[7:0]+b[7:0]`。**任务标题里的 DFF 归一化早在 T2-03 就已实现**，本轮复核未重写，只把「V3 从 0 起跑」升级为仿真断言。**V1—V5 五份夹具首次全部展开通过**，`verilite-frontend/tests/elaborate.rs` 由 55 增至 **63** 个用例（正向判据全部零豁免），跨 crate 仿真验收新增 `verilite-tests/tests/t2_06_resize.rs` **4** 个用例（零扩展、9 位进位落到 bit 8、Truncate、V3 上电即 0 且逐沿加一）；该 crate 已同时依赖 core / sim / frontend / emit，故**未新增任何依赖**，`Cargo.lock` 仍 314 packages。**以下为 v0.28 的口径（本版逐字沿用，未作改动）**：设计文档 v0.28 是**阶段 2 第四个实现任务 T2-05（子模块边界 PortKind 推断）的落地登记**版本，与需求 v0.5.13 配套：本版**不改需求、不改 §16.1 的 FR 落点与覆盖状态、§9.2 / §9.3 逐字未改、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」的对外承诺逐字未改、§7.6 原有的六段解析口径与 T2-03 九条展开口径中的八条逐字未改**，只做五件事——在 §7.6 增一条「子图边界 PortKind 推断」（展开口径由十条增为十一条）并把末条「本阶段不做的事」里的 T2-05 摘掉、把「全部边界节点仍是 Data」更正为「root 恒 Data、子图按用法推断」，把 §6.4 原计划的 `infer` 模块取消并写明理由（`InferredPort`/`infer_*` 从未有签名定义，推断要读建图期私有中间态），把 §6.1 / §6.4 / §12.1 / §13.1 四处的交付标记与职责同步到 T2-05，并在 §13.4 增一行交付记录、给 T2-04 行的豁免与用例数加时点限定、改写验收进度句。**核心口径**：推断只作用于**子图边界**，root 边界恒 Data；`always` 敏感列表 → Clock、`if (p) q <= 常量; else q <= d;` 的条件 → Reset、Output 由驱动它的边界 Input **纯直通**传递（每 bit 恰一驱动、同一 Input、位号逐位对齐），否则 Data；Clock 那条的规范落点是 FR-VF-11 的验收列与 003 T2-05 的任务描述，需求 §4.6.11 的算法列表未枚举它，本版按验收列实现而不改需求。**Enable 分支在 P0 导入侧不可达**——需求 §4.6.10 把 enable 导入排 P1，`if (p) q <= d;` 先出 `UnsupportedSyntax`，故不写死分支；Enable 边界的导出拒收属阶段 3 的 T3-05。竞争推断出 `ParamInvalid` 并逐条回显识别提示与源码位置，不静默落 Data；同 kind 多次不算竞争，把时钟当数据读不算竞争推断（交兼容矩阵在 validate 侧拒收）。推断在 `connect_pending` 之后、本图并入图集之前一次定稿，父图 `Submodule` 端口经 `port_specs` 自动同步，无第二处同步代码；改的是边界节点 params 与端口 kind **两处**。V5 的最后一类豁免由此撤销，`verilite-frontend/tests/elaborate.rs` 由 46 增至 **55** 个用例且**全部零豁免**，按字符串列名的豁免机制连同 `assert_sound` 一并删除。**以下为 v0.27 的口径（本版逐字沿用，未作改动）**：设计文档 v0.27 是**阶段 2 第三个实现任务 T2-04（root 端口名识别与 primary 时钟置位）的落地登记**版本，与需求 v0.5.13 配套：本版**不改需求、不改 §16.1 的 FR 落点与覆盖状态、§9.2 / §9.3 逐字未改、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」逐字未改、§7.6 原有的六段解析口径与 T2-03 九条展开口径中的八条逐字未改**，只做四件事——在 §7.6 增一条「root 端口名识别与 primary 置位」并把末条「本阶段不做的事」里的 T2-04 摘掉，把 §6.4 在途接口段的「本阶段不产出的东西」由「`stimulus` 为空」更正为「只含 root 源节点默认值、`inputs` 仍为空」，把 §6.1 / §6.4 / §12.1 三处的 `elaborate` 交付标记由 T2-03 扩到 T2-03 / T2-04，并在 §13.4 增一行交付记录、给 T2-03 行的用例数加时点限定、改写验收进度句。**核心口径**：识别只作用于 **root 图的 `input` 端口**，命中者建 `Clock`/`Reset`/`Enable` **源节点**而不是边界——需求 §4.6.11 的「root 边界恒 Data」与「子图内不得有源节点」两条由此同时保持；识别集复用 §6.2.5 `naming::is_reserved` 的同一批名字，不另写名单；声明位宽不是 1 出 `ParamInvalid`，不静默取 bit 0；`output` 保留名不参与识别，留给加载校验拒收（T2-07 接入 `check_all`）；子图同名端口不识别（T2-05）。激励默认值按需求 §4.6.7 / §4.6.9 写入 `Project.stimulus`，键为 `InstancePath::root(节点名)`，**primary 只给模块端口声明顺序里的第一个 Clock**（OQ-61，非 ANSI 以端口表顺序为准）；`active_low` 一律默认 `false`，**极性不从 `nrst`/`resetn` 一类名字推断**，由用户在激励面板改（需求 FR-GUI-22）。**判据读数**：`verilite-frontend/tests/elaborate.rs` 由 **37** 增至 **46** 个用例（新增 **9** 条），V3 / V4 的 `check_all` 断言由「两类豁免」收紧为**零豁免**，V5 只剩子图边界推断一类豁免；四门禁全绿（`cargo fmt --all --check`、`cargo clippy --workspace --all-targets -j 2 -- -D warnings`、`cargo test --workspace -j 2` **28 套件 / 481 passed / 0 failed**、`python tools/check_doc.py` **23 PASS / 0 FAIL**）。`Cargo.lock` 仍 **314 packages**，未新增第三方依赖。**以下为 v0.26 的口径（本版逐字沿用，未作改动）**：设计文档 v0.26 是**阶段 2 第二个实现任务 T2-03（`elaborate(Ast) → Project`）的落地登记**版本，与需求 v0.5.13 配套：本版**不改需求、不改 §16.1 的 FR 落点与覆盖状态、§9.2 / §9.3 逐字未改、§6.4 的 `ImportError` 定义与「P0 公共接口只有 `import`」逐字未改、§7.6 原有的「解析器选型」「映射流程」「关键决策」「解析面」「`begin` / `end` 等价口径」「解析不做推断」六段逐字未改**，只做四件事——把 §6.2.1 的端口形状表由私有实现提为公开契约，把 §6.4 的在途接口由 `parse` 扩到 `elaborate` / `instance_paths`，把 §7.6 由「解析面是什么」续写到「展开口径是什么」，并把 §12.1 / §13.4 两处阶段 2 占位换成实测落点。**① §6.2.1 新增「端口形状表」**：`PortSpec` 与 `port_specs(graphs: &HashMap<GraphId, CircuitGraph>, kind, params) -> Vec<PortSpec>` 自 T2-03 起公开，`GraphEditor` 的 `add_node` / `set_params` / `instantiate_submodule` 与 frontend 的 `elaborate` 共用同一份。**为什么必须公开而不是各写一份**：§6.2.2 的 `check_submodule_port` 要逐项比对父图实例端口与子图边界，两侧若各有形状表，校验就退化成自说自话；端口名仍由 §6.2.5 `naming::node_port_name` 生成，本函数不另立命名规则。同段钉死两条形态口径：入参取**图集**而非 `&Project`（`elaborate` 建图期间子图尚未并入 `Project`，故建图顺序是先子图后父图，父图读到的图集不含半成品）；调用方**只可改写 `width`**，名字 / 方向 / 槽位顺序不得改写。**② §6.4 在途接口扩到 `elaborate` / `instance_paths`**：两个签名与 `parse` 一样只在本阶段公开，T2-07 交付 `import` 后连同五个模块一起降为 `pub(crate)`，对外承诺不变。同段四条口径：失败只带第一条（与 `parse` 同口径，故 `ImportError::Elaborate` 在本阶段恒装一条）；`source` 只用于定位、诊断格式与 `parse` 逐字相同；`instance_paths` 的路径是各级 `Node.name` 链、与 §6.2.3 `lower_to_flat` 同源，**实例路径是降级后叶子路径的前缀**（叶子路径 = 实例路径 + 该节点名），同层按 `NodeId` 升序、遇已在栈上的子图即跳过；本阶段不产出激励、不推断边界 `PortKind`、不插 `Resize`、不做布局。**③ §7.6 新增「展开口径」九条**：顶层判定（从未被实例化的模块，零个或多个都出 `Other`，模块名重复定义同样拒收）、两遍建图（前向引用；隐式 1 位 wire；无驱动却被读到出 `ParamInvalid` 而非静默接 Z）、参数特化与图身份（环境只存与默认值不同的参数，故默认实例化的图名就是模块名；特化名 `模块名#参数名=值,…`，`#` 与 `=` 不是合法标识符字符故不可能与模块名相撞）、参数替换（按上下文位宽折叠成常量，参数不能作赋值目标）、门级原语降级（`buf` 零节点别名、`nand`/`nor`/`xnor` 两节点、扇入不合形状即 `UnsupportedSyntax`）、表达式→节点树（比较类输出恒 1 位、三元的 `b→in0`/`a→in1`、`Slice` 取源信号真实位宽、`Concat` 的 `in0` 在最高位侧、同源连续位归并成段）、`always`→`Dff`（四种 `UnsupportedSyntax` 形状 + 需求 §4.6.10 归一化 + `init` 取端口声明与体内 `reg` 声明两处初值的并）、多驱动不仲裁（保留为多条 wire，仲裁在仿真期、Warning 在编辑期）、本阶段不做的事（T2-04/05/06/07/08 逐项列名）。**其中两条是本版才钉死的口径，不是补写设计**：一是**图名规则**——原设计只说「层次经 `SubmoduleRef` 保留」，没说同一模块的不同参数特化如何各占一张图，而 §6.2.2 把重名图判 Error，不钉死就会在 V5 一类多特化样例上直接撞校验；二是**位宽不等的处置**——原「关键决策」写「Resize 插入按位宽判 mode」，但 Resize 属 T2-06，本版明确在 T2-06 之前**一律出 `WidthMismatch` 并点名 T2-06 / 需求 FR-VF-10**，不静默截断也不静默补零，V2 的 `assign` 缺口（源 4 位、目标 8 位）因此是**应当失败**的判据锚点而不是缺陷。**④ §12.1 / §13.4 换成实测落点**：单测表增 `frontend::elaborate` 行，阶段 2 交付表增「Verilog 展开（T2-03）」行，判据落点 `verilite-frontend/tests/elaborate.rs` 的 **37** 个用例（5 条夹具判据、2 条层次与实例路径、4 条参数特化、10 条数据路径映射、16 条拒收与定位）；§13.4 的验收行补一句进度，写明其余四项验收面仍待 T2-04~T2-12，展开产出的 `Project` 尚不能渲染仿真。**交付事实**：`verilite-frontend/src/elaborate.rs` 一个模块（**1795** 行），`verilite-core` 只把既有的 `port_specs` / `PortSpec` 由 crate 内提为公开并重取图集入参，**未新增任何第三方依赖**（`Cargo.lock` 仍 314 packages）。四份可展开样例的实测结构：V1 root **11** 节点 / **14** wire、子图 `v1_nand_cell` **11** 节点 / **11** wire（2 个 `And` + 5 个 `Not`），且 V1 的 `check_all` **零 Error**；V3 **5** 节点 / **5** wire、`Dff` 的 `init` 为 4 位全零、`reset_value` 为 `None`；V4 **7** 节点、`Dff` 为 `Sync` 复位且 `reset_value` 归一化为 `None`、`init` 为 8 位全零，`Concat` 两段位宽 [7, 1]、`Slice` 为 `{msb:6, lsb:0}` 且输入 8 位；V5 **3** 张图、`instance_paths` 恰为 `[u_and] → v5_and2` 与 `[u_slice] → v5_reg_slice`，叶子 `Dff` 的 `init` 为 2 位 X。**一处判据豁免必须写明**：V3 / V4 / V5 的 `check_all` 会报「root 边界用了保留名」与「Data 连到 Clock / Reset」两类 Error，它们分别是 T2-04 与 T2-05 的交付面，本版**在测试里逐条列名豁免**（四个字符串），而不是把结构不变量检查整体关掉；V1 另有一条完全不豁免的 `check_all` 零 Error 断言。**本版没有推进的东西**：阶段 2 的验收面（V1—V5 渲染仿真、root 时钟源识别、子模块端口推断、单模块导入为 root、编辑期 `MultiDriver` Warning 可见）仍完整待交付；`Project.stimulus` 为空、边界全 `Data`、节点位置为默认值，故展开结果还不能喂给 GUI 或内核。**D-09 第六次登记，仍过期未决**：其期限写「阶段 1a 结束前」，阶段 1a / 1b / T2-01 / T2-02 / T2-03 均已交付而它仍开放。本版把它与展开的关系写清：`elaborate` 对 `always @(posedge clk)` 只建 `Dff` 并把 `clk` 接到其时钟端口，**不排任何沿**，故单时钟样例（V1—V5 全是）不受它影响；真正缺的仍是**对齐语义**——同一图内两个带激励、`period_cycles` 不同的 Clock，相位起点是否都取 tick 0。需求 §4.6.7 只给了单位没给对齐，本版不擅自补一条（那会改动仿真语义，不属「功能需求零改动」的授权范围）。**它现在缺的是一次决策，不是第七次登记。****提交前断言（v0.26 实测）**：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets -j 2 -- -D warnings`、`cargo test --workspace -j 2`（**28 个测试套件 / 472 passed / 0 failed**，较 v0.25 的 435 恰好多出本版 37 个用例）、`python tools/check_doc.py`（**23 条断言 PASS**，001 v0.5.13 / 002 v0.26 / 003 v0.15）全绿；并行度须保持 2（本机默认并行度下链接器因内存不足失败，属机器限制而非代码问题）；本文末尾换行符 True、文末总结为单物理行。**代码入库状态更正**：阶段 0 / 1a / 1b / T2-01 / T2-02 的实现已随 commit `dcbdf11` 入库，此前各版总结里「代码仍未入库、HEAD 仍是文档基线 dd30628」一句自本版起不再成立；本版 T2-03 的 `elaborate.rs` / `tests/elaborate.rs` 与 `verilite-core` 的两处公开化改动尚在工作树，与本次文档级联同批提交。**以下为 v0.25 的口径（本版逐字沿用，未作改动）**：设计文档 v0.25 是**阶段 2 首个实现任务 T2-02（Verilog 最简子集解析）的落地登记**版本，与需求 v0.5.13 配套：本版**不改需求、不动任务表的任何任务行、不改 §16.1 的 FR 落点与覆盖状态、§9.3 逐字未改、§6.4 的 `ImportError` 定义逐字未改**，只做四件事——把 §6.4 的「P0 公共接口只有 `import`」补上阶段 2 的在途接口口径，把 §7.6 由「路线已定」写到「解析面是什么」，把 §12.1 / §12.3 / §13.4 三处阶段 2 占位换成实测落点，并登记一条词法正确性修复。**① §6.4 新增「阶段 2 的在途接口」**：`pub fn parse(source: &Source) -> Result<Ast, Vec<Diagnostic>>` 与 `ast` / `lex` / `span` / `parse` 四个模块在本阶段公开，供 §5.2 的 `elaborate` 与集成测试使用，**T2-07 交付 `import` 后降为 crate 内可见收口**；「P0 公共接口只有 `import`」这条对外承诺逐字不变，本版写的是在途状态而非新承诺。同节钉死三条报错口径：P0 在首个失败点停止、不做错误恢复也不跳过续扫，故失败时诊断向量的长度恒为 1；`Diagnostic.source` 必填，message 内嵌「（文件:行:列）」再附该偏移所在行原文，偏移→行 / 列由 `Source` 构造时一次算好的行首偏移表现算（解析期只带字节偏移）；**两个码的划分口径**是「不是合法 Verilog」（期望 token 不匹配、缺 `;`、非法字符、注释未闭合、空文件）才 `ParseError`，**合法 Verilog 但不在导入子集内**一律 `UnsupportedSyntax`——与 §9.2 的生产者列与严重级逐字相符，且两者都是 Error、都不带恢复语义。**② `Ast` 的模块落点由 `infer` 更正为 `ast`**：语法树先于端口推断存在，`infer` 只承载 `InferredPort` / `infer_*`（T2-05），§6.1 概览行的公共模块清单同步补 `ast` / `lex` / `span`。这不是补写设计，是先有实现暴露出 §6.4 原句把两件事写在了一起。**③ §7.6 补三条实施口径**：接受形状闭集（含八档二元优先级与三元的右结合）、`begin` / `end` 只包住恰好一条语句时按**等价拼写**接受、**解析不做推断**。后两条需要展开：`begin` / `end` 在形状判定上不留痕迹，解析结果与不写它时逐字相同，故这不是放宽需求 FR-VF-02 的两种 `always` 形状，而是承认同一形状的两种写法；AST 把 `if` / `else` 两支各写了哪条赋值分开存，复位还是使能由 elaborate 按需求 FR-VF-11 判，**解析器不猜的理由**是需求 §4.6.10 的归一化规则（复位常量 == 声明初值 ⇒ `reset_value` 取 `None`）要求同时持有声明与 `always` 体，解析阶段手里只有一半信息。**④ 样例夹具入库**：`verilite-tests/fixtures/verilog/` 五份（需求 §9.1.2 的 V1 半加器、V2 4 位行波进位加法器、V3 4 位计数器、V4 8 位移位寄存器、V5 两层嵌套）成为阶段 2 解析、展开、渲染仿真与导出往返共用的同一批输入，前端测试按路径读取、不各留副本。**V4 的一处样例内容修正**：其复位分支原写 `8'b11111111`，与声明初值 `8'b00000000` 不一致——按需求 FR-VF-02，「复位分支常量必须等于声明初值，否则报 `DffParamsInvalid`」说的正是这种写法，夹具若留这个值就只能是报错样例而不是通过样例，本版改成全零并在夹具头注释里写明归一化口径。**一处顺带修的词法缺陷**：`4'sb0001` 这类「宽度 + `'s` + 基数」的字面量原先在识别 `s` 之前先看基数位，会被误读；本版改为宽度→可选 `s`→基数→数字依次读，**有符号字面量仍属子集外、仍出 `UnsupportedSyntax`**——修的是词法正确性，不是放宽文法。**提交前断言（v0.25 实测）**：§16.1 表体 **71** 行 = 已落地 **65** + 未落地 **6**（未落地集不变：FR-SIM-04、FR-VF-06、FR-VF-08、FR-GUI-14、FR-GUI-19、FR-PRJ-05；本版未触碰该表）；§15 表体 **11** 行（D-01—D-11）其中标注已关闭 **5** 行，**D-09 仍过期未决**（期限写「阶段 1a 结束前」，本版交付的解析器与非 primary Clock 的沿排产无关，不顺延、不隐没）；§16.3 **26** 行、全文 `OQ-` 引用集合 ⊆ 表集合（差集空），本版新增文本**未引入任何 OQ 引用**；版本绑定三处一致（头部「版本」v0.25、头部「绑定需求版本」v0.5.13、§16.2 本文档版本 v0.25）；**本版未新增任何错误枚举的自带性声称**，§9.2 五条「check_doc.py 可校验」规则中「一致性约束」一条本版未改 §6.2.2 任何行、「汇入完备性」与「自带声明一致性」两条因 §6.4 / §9.3 零改动而不适用，其余两条本版不新增规则；**阶段可行性约束**（人工）：§13.4 新交付表引用的 `lex` / `parse` / `Ast` / `ParseError` / `UnsupportedSyntax` 全部字面出现在本节 §13.4 prose 与 §7.6 / §6.4 中，无只在验收行出现的标识符；文末总结段存在且为单物理行、末尾换行符 True；`cargo fmt --all --check`、`cargo clippy --workspace --all-targets -j 2 -- -D warnings`、`cargo test --workspace -j 2`（**27 个测试套件 / 435 passed / 0 failed**，较 v0.24 的 385 恰好多出本版 `verilite-frontend/tests/parse.rs` 的 50 个用例）、`python tools/check_doc.py`（**23 条断言 PASS**）全绿；并行度须保持 2（本机默认并行度下链接器因内存不足失败，属机器限制而非代码问题）。**未做的事如实登记**：`parse` 之后没有任何 `Project` 产出（自 T2-03 起），参数化位宽 `[W-1:0]` 只记录表达式不求值，`WidthMismatch` / `ParamInvalid` / `DffParamsInvalid` 三条诊断在本版一次也不会产生，阶段 2 的验收面（V1—V5 渲染仿真、root 时钟源识别、子模块端口推断）仍完整待交付。 **以下为 v0.24 的口径（本版逐字沿用，未作改动）**：设计文档 v0.24 是**阶段 2 开工前置 T2-01（`sverilogparse` spike）的结论登记**版本，与需求 v0.5.13 配套：本版**不改需求、不改任务表、不动 §16.1 的 FR 落点与覆盖状态、§9.3 逐字未改、零代码改动**，只做三件事——把 R-02 的缓解措施从「spike 待做」改写成「spike 已做、结论为不足」，把 §7.6 的解析器选型由 D-02 占位换成一条已定的技术路线，并据此关闭 §15 的 D-02。**新增 §14.2，结论是 `sverilogparse` 不满足 FR-VF-02，路线取 §14 R-02 的原备选「自写最简子集解析」**，两条证据相互独立：证据一是该 crate 的公开 AST 形态——`SVerilog::parse_str` 只能给出 `modules`，`SVerilogModule` 只有 `ports / defs / assigns / cells` 四个字段，需求 §9.1.2 的 V2 / V3 / V5 与 FR-VF-02 要的 `always @(posedge clk)` 在其中没有落点，即解析结果表达不出来；证据二是本机实测构建失败——加它当 dev-dependency 拉入 19 个包，构建止于 `stacker` 的 build script，C 工具链把 `src/arch/windows.c` 当密文读（C4819 加 C2059 / C2018 / C3872，出错字节 0x40 / 0x1f / 0x15）。**证据二顺带登记了一条比 R-02 宽得多的环境约束：任何带 C 构建步骤的依赖在本机一律构建失败**（现有依赖树全为纯 Rust，不受影响；后续加依赖含 `pest` 一族须把它当硬门槛）。**本版如实写下 spike 没做完的部分**：「`sverilogparse` 遇到 `always` 究竟给什么错误」没有实测数据——V1—V5 加故意写坏样例的夹具从未执行成功、已随本版删除，不留半截测试；结论只建立在「公开 API 形态 + 本机不可构建」两条上，不冒充解析实验。**§7.6 的「映射流程」与「关键决策」两条口径本版逐字未动**，只把 `parse(source) → Ast` 的实现由外部 crate 换为自写解析器，这是 §14.2 结论的最小落点。**成本分级不动**：T2-02 仍 L、T2-03 仍 XL 需二次拆分，§14 风险表与 003 §8 任务表的复杂度列零改动——自写子集的文法闭集由 FR-VF-01 的「零新增 IR」反向钉住，扩张文法等于同时扩张 IR 与校验，不存在裁剪省事的路径。**§15 开工前门注同步**：D-02 关闭后阶段 2 无未决的开工前设计点，D-07 仍留阶段 3 评估；**D-09 继续过期未决**，本版做的 Verilog 前端选型与非 primary Clock 的沿排产无关，不顺延、不隐没。**依赖树净效果为零**：`Cargo.lock` 314 packages，无 `sverilogparse` / `pest` / `stacker`；`verilite-frontend` 依赖仍是 `verilite-core` + `thiserror`，`src/lib.rs` 仍是占位实现。**提交前断言（v0.24 实测）**：§15 表体 **11** 行（D-01—D-11）行数未变，其中标注**已关闭**的为 **5** 行（D-01 / D-02 / D-08 / D-10 / D-11，本版新增 D-02 一行），其余 **6** 行仍开放，**D-09 的期限「阶段 1a 结束前」已过期而仍未决**；§14 风险表 **10** 行（R-01—R-10）行数未变，R-01 / R-02 两行现均为「已 spike，结论见 §14.1 / §14.2」；§16.1 表体 71 行 = 已落地 **65** + 未落地 **6**（未落地集不变：FR-SIM-04、FR-VF-06、FR-VF-08、FR-GUI-14、FR-GUI-19、FR-PRJ-05；本版未触碰该表）；§16.3 **26 行**、本版新增文本**未引入任何 OQ 引用**；版本绑定三处一致（头部「版本」v0.24、头部「绑定需求版本」v0.5.13、§16.2 本文档版本 v0.24）；§4.10 `StepError` 变体数 **3** == §6.7 的 `StepError` 行数 **3**，`RebuildError` **1** == **1**（本版两枚举均未改）；**汇入完备性**（§9.2 五条之一，人工）：本版不新增任何错误变体或 DiagCode，判**通过**；**自带声明一致性**（人工）：本版新增文本不含任何含「自带」的句子，判**通过**；**阶段可行性**（人工）：本版新增文本的反引号标识符全部是外部 crate 的 API 名（`SVerilog`、`SVerilogModule`、`ports` / `defs` / `assigns` / `cells`）或既有需求编号，不引用任何本项目未交付的接口名，判**通过**；**§14.2 引用的两条外部事实均可复核**：docs.rs 条目与本机 build script 报错，后者已随依赖移除消失于工作树，故其复现路径记录在 §14.2 正文（加依赖即复现）。**门禁实测（本版零代码改动，四道全绿）**：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets -j 2 -- -D warnings`、`cargo test --workspace -j 2`（**26 个测试套件 / 385 passed / 0 failed**）、`python tools/check_doc.py`（**23 条断言 PASS**）；并行度须降到 2（本机默认并行度下链接器因内存不足失败，属机器限制而非代码问题）；文末总结段为单物理行、末尾换行符 True。 **以下为 v0.23 的口径（本版逐字沿用，未作改动）**：设计文档 v0.23 是**阶段 1b（T1b-01 / T1b-02 / T1b-03）落地登记**版本，与需求 v0.5.13 配套：本版**不改需求、不改 §16.1 的 FR 落点与覆盖状态、§9.3 逐字未改**，只做三件事——把 9 种 P1 运算的求值口径从需求位宽表翻译成实现事实、把 §13.3 的一句话验收扩成可核对的交付表、给「参数编辑」这条判据划定本版真正兑现的范围。**§7.2 新增「P1 运算落地补充」五条**（实现见 `verilite-sim/src/prim.rs`）：两操作数按较宽者对齐、缺口补 X，位宽不匹配不静默截断（与 §7.5 的 X 传播同一口径）；`Mul` 只取目标位宽的低 N 位，任一操作数含 X/Z 则输出全 X；`Shl` / `Shr` 的移位量是任意位宽的数据端口，移位量含 X/Z 输出全 X、移位量不小于目标位宽即全部移出而输出全 0、空出的位补 0 且不做符号扩展；6 种比较类输出恒 1 bit，从高位扫到低位定序，输出 net 宽于 1 bit 时只有最低位是确定值、其余补 X 而不伪装成 0；`ResizeMode::SignExtend` 排 P1（需求 §4.6.4）而本版不实现，与 `Bram` / `Dsp` / `Submodule` 同样走「输出按 X 解析 + 按原语类别各发一条 Warning」的未交付可见口径。**§12.1** 的 `sim::eval` 行由「11 种 P0 运算」改「11 种 P0 运算 + 9 种 P1 运算 + LUT」。**§13.3** 交付表补三行（P1 原语求值 / 调色板 / 渲染与编辑），验收行保留原四要素并点名每条判据落在哪个测试文件，另加一段「参数编辑的本版口径」。**参数编辑为什么收窄**：9 种 P1 运算节点的参数恒为 `PrimitiveParams::None`，属性面板据此显示「该类型无可编辑参数」，可编辑字段只剩实例名与画布位置；本文 §6.2.1 的编辑器接口没有端口位宽写入入口，故编辑期这 9 种节点的端口一律 1 bit，net 位宽由降级并查集取成员端口的最大值（§6.2.3）——「参数可编辑」照 v0.22 及以前的字面判是判不动的，本版把它落为「改名经 `apply_draft` 可保存 + 面板不再显示为未实现」，端口位宽编辑另列待办，不在本版谎报。**§16.1 未改，但本版让其中两行由预告变实测**：表体「已落地（阶段 1b）」两行（FR-SIM-14 / FR-GUI-21）自 HEAD 的 v0.16 基线起就是这么写的，属按阶段预告而非交付登记；本版阶段 1b 真交付后它们成立。同一列里「已落地（阶段 2）」14 行与「已落地（阶段 3）」3 行对应的 `verilite-frontend` / `verilite-emit` 目前仍是单行占位实现，预告与实测的差别已登记为文档待办（见 CHANGELOG `[Unreleased]` 的 Notes），本版不做批量改写——状态列不该被拿来冒充进度，等阶段 2 / 3 真交付时一次性对齐。**提交前断言（v0.23 实测）**：§16.1 表体 71 行 = 已落地 **65** + 未落地 **6**（未落地集不变：FR-SIM-04、FR-VF-06、FR-VF-08、FR-GUI-14、FR-GUI-19、FR-PRJ-05；本版未触碰该表）；§16.3 **26 行**、本版新增文本**未引入任何 OQ 引用**；§15 **11** 行（D-1—D-11）本版未改，其中 **D-09 的期限「阶段 1a 结束前」已过期而仍未决**——本版做的是 P1 运算求值，与非 primary Clock 的沿排产无关，它继续开放且需要决策，不随本版顺延而隐没。版本绑定三处一致（头部「版本」v0.23、头部「绑定需求版本」v0.5.13、§16.2 本文档版本 v0.23）；§4.10 `StepError` 变体数 **3** == §6.7 的 `StepError` 行数 **3**，`RebuildError` **1** == **1**（本版两枚举均未改）；**汇入完备性**（§9.2 五条之一，人工）：本版不新增任何错误变体，P1 求值的未交付路径全部复用既有 Warning，判**通过**；**自带声明一致性**（人工）：本版新增文本不含任何含「自带」的句子，判**通过**；**阶段可行性**（人工）：本版在 §13.3 交付表与验收行新增的反引号标识符 `P1_KINDS` / `apply_draft` / `prim` / `PrimitiveParams::None` 全部字面出现在代码或本文既有段落，无只出现在验收行的标识符，判**通过**；§14.1 帧预算数值不变（本版只把 9 种 P1 运算加进调色板：根图 29 项 / 子图 26 项，一栏变长而不改画布挂载数）；**代码状态**：9 种 P1 求值已落码（`prim` 模块的多路分派），内核侧单测 `the_p1_operators_drive_their_output_net` 逐段核对输出 net 取值；GUI 侧四条判据分落 `palette_drop`（拖出后属性面板给「该类型无可编辑参数」）、`canvas_render`（标题与引脚文字进画布）、`node_editing`（P1 节点改名可持久化）、`sim_panel` 的 `every_p1_operator_simulates_through_the_apply_path`（走「应用修改」的降级→内核路径逐条核对 9 个输出 net 取值与位宽，并断言诊断里不出现未交付文案、单步后取值不漂移），而非直接构造网表喂内核；内核侧「未交付必须可见」的探针已从借 P1 节点触发改指 `Bram`，该不变量在本版没有变松。**全量门禁实测**：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets -j 2 -- -D warnings`、`cargo test --workspace -j 2`（**26 个测试套件 / 385 passed / 0 failed**：app 单测 **51** + app 集成 **130**（含 `sim_panel` **15**）+ core 单测 121 + sim 单测 **72** + verilite-tests 集成 **11**；并行度须降到 2，本机默认并行度下链接器因内存不足失败，属机器限制而非代码问题）、`python tools/check_doc.py`（**23 条断言 PASS**）全绿；文末总结段存在；末尾换行符 True。 **以下为 v0.22 的口径（本版逐字沿用，未作改动）**：设计文档 v0.22 是**T1a-11（阶段 1a 测试 + 验收）落地登记**版本，与需求 v0.5.13 配套：本版**不改需求、不改 §16.1 的 FR 落点与覆盖状态、§9.3 逐字未改**，只做两件 T1a-11 逼出来的事——补一处需求写了而设计漏了的 UI 入口，和把 golden 对照的真实状态写清。**§7.7 控制栏段由六入口改七入口**：需求 §4.6.2 给 pending 态写了「应用修改」/「丢弃修改」两个出口，FR-GUI-09 的入口清单只列了前者，v0.21 及以前按 FR-GUI-09 抄，于是「丢弃修改」在两份文档里都没有落点、代码里也没有按钮；本版补齐并给出置灰门（只在 pending 可用）与「丢弃只回退编辑」的边界——句柄、`tick`、DFF 状态、`break_at` / `reset_at` 都不归它动。**§6.6** `discard` 约束条点名它的唯一 UI 入口，并与「应用修改失败保留旧网表」并置为同一不变量的两面。**§12.2 新增计数器 golden 段**：表 `counter4.golden.txt`（16 个上升沿，第 N 行 = tick `2N`）由 testbench `counter4.v` 定义，比对在 `phase1a_counter.rs` 且连沿间隔一起判；**本机跑不了 Icarus**（无 iverilog，WSL 虚拟机平台不支持，podman machine 未启动），表是手推的，交叉核对列外部待办（本文 §14 R-03），并固定「不一致先改内核对齐 IEEE 1364，不改表迁就」。**§12.3** 补 `verilite-tests/fixtures/waveform/` 一行。**§13.2** 交付行与验收行同步（控制栏入口清单、`ui::control` 七入口、`discard` 行的 UI 入口、验收行两处括号注）。**提交前断言（v0.22 实测）**：§16.1 表体 71 行 = 已落地 **65** + 未落地 **6**（未落地集不变：FR-SIM-04、FR-VF-06、FR-VF-08、FR-GUI-14、FR-GUI-19、FR-PRJ-05；本版未触碰该表）；§16.3 **26 行**、本版新增文本**未引入任何 OQ 引用**；版本绑定三处一致（头部「版本」v0.22、头部「绑定需求版本」v0.5.13、§16.2 本文档版本 v0.22）；§4.10 `StepError` 变体数 **3** == §6.7 的 `StepError` 行数 **3**，`RebuildError` **1** == **1**（本版两枚举均未改）；控制栏入口数 **7** 与 `ui::control` 代码里的控件数逐一对应（`应用修改` / `丢弃修改` / `单步` / `N` / `运行` / `暂停` / `复位`），由 `sim_panel` 的 `discarding_restores_the_applied_project_and_leaves_the_sim_alone` 一条同时锁住置灰门与丢弃边界；**汇入完备性**（§9.2 五条之一，人工）：本版不新增错误变体，「丢弃修改」无失败路径（`discard()` 不返回值），判**通过**；**自带声明一致性**（人工）：本版新增文本不含任何含「自带」的句子，判**通过**；**阶段可行性**（人工）：本版在 §13.2 新增的反引号标识符 `discard` / `ui::control` 均为该表既有标识符，验收行两处括号注不含新标识符（`counter4.golden.txt` 的口径写在 §12.2 正文而非验收行）；§9.2 一致性约束本版未改 §6.2.2 与 §9.2，人工比对 0 FAIL；§14.1 帧预算数值不变（本版只多一个按钮，顶栏一行宽度不变、挂载元素数不改变分档）；**代码状态**：「丢弃修改」已落码（`ui::control`，`add_enabled(editor.is_pending(), …)`），阶段 1a golden 对照已落码（`verilite-tests/tests/phase1a_counter.rs` 4 条 + 两份 fixture）；全量门禁实测：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets -j 2 -- -D warnings`、`cargo test --workspace -j 2`（app 单测 **51** + app 集成 **126** + core 单测 121 + sim 单测 **66** + verilite-tests 集成 **11**，0 失败）、`python tools/check_doc.py`（**23 条断言 PASS**）全绿；`cargo test --release -p verilite-app --test frame_budget -j 2` 3 条全绿（T1a-11 要求 release 档复测帧预算）；文末总结段存在；末尾换行符 True。**§9.2 其余四条「check_doc.py 可校验」规则中「规则发现」一条本版未复核**（本版不新增规则）；四条均**无脚本可跑**——`check_doc.py` 现实现 A 系列 16 条 + K 系列 7 条，不含这四条，其脚本状态见 `003_tasks.md` §12 与本文件 §16.1 FR-TEST-01 行。**以下为 v0.21 的口径（本版逐字沿用，未作改动）**：设计文档 v0.21 是**T1a-10（rebuild 与状态延续）实现同步**版本，与需求 v0.5.13 配套：本版**不改需求、不改 §16.1 的 FR 落点与覆盖状态、§9.3 逐字未改**，只把 rebuild 落码时才确定的口径登记回来，并把 §5.7 与需求 §4.6.2 之间一处无法照字面实现的句子结论化。**§5.7** 时序图改「降级 → 延续 → 提交」三段并补出延续失败分支；关键决策由 5 条扩到 9 条，新增四条是实现逼出的口径而非新决策：**pending 每帧顶部即暂停**（不等「应用修改」）、**Input 待生效值按新网表激励重新排队**（排队值是 `StimulusConfig` 派生态，携带旧队列会盖掉用户刚写入的值，见 D-11）、**事件桶整块作废后以当前 tick 重锚上升沿**（与 `new()` 的 tick 0 上升沿同口径）、**降级与提交分两步**（否则 rebuild 被拒时 pending 已清，改动无处可退）；另把「匹配不上 → X 而非 `init`」的理由与「结构校验在任何改动之前」写进条目。**§6.3** `rebuild` 语义条与落码对齐（X 而非 `init`、激励派生态、历史与桶整块作废、失败零副作用）。**§6.6**：`EditorHandle::apply()` 改注**只降级不提交**并新增 `mark_applied()`；`SimHandle::rebuild` 删去 v0.19 的「随 T1a-10 交付（内核尚未实现）」标注——该接口本版已实现并可用；约束列表新增「应用修改三步」一条，`discard` 的内存代价措辞由「每 apply」改「每次提交」。**§7.7**：控制栏段补 pending 即暂停与三步提交及 `break_at` 的来源，波形段把单条复位竖线改为**复位 / 断点两条**（`Marks`，颜色相异，无 tick 的标记不画线）。**§13.2** rebuild 交付行与验收行按上述补四条判据。**§15 新增 D-11 并直接标已关闭**。**提交前断言（v0.21 实测）**：§16.1 表体 71 行 = 已落地 **65** + 未落地 **6**（未落地集不变：FR-SIM-04、FR-VF-06、FR-VF-08、FR-GUI-14、FR-GUI-19、FR-PRJ-05；本版未触碰该表，FR-SIM-11 的「§5.7 rebuild；§6.6 `EditorHandle::apply`」两处在本版均有对应段落，且 §6.6 的 `apply` 现注明它不提交、提交入口是 `mark_applied`，落点仍然成立）；§15 开放设计点 **11** 行（D-1—D-11，本版 +1 且直接关闭），阶段 1a 无未决开工前设计点；版本绑定三处一致（头部「版本」v0.21、头部「绑定需求版本」v0.5.13、§16.2 本文档版本 v0.21）；§4.10 `StepError` 变体数 **3** == §6.7 的 `StepError` 行数 **3**，`RebuildError` 变体数 **1** == §6.7 的 `RebuildError` 行数 **1**（本版两枚举均未改）；**汇入完备性**（§9.2 五条之一，人工）：本版不新增错误变体，rebuild 失败经 `ApplyError::Rebuild` 由 §9.3 的「app 转换」条取得归属，判**通过**；**自带声明一致性**（人工）：本版新增文本不含任何含「自带」的句子；`RebuildError::IncompatibleNetlist(String)` 的 payload 是格式化后的错误文本，仍属 §9.3「不自带」集合内既有声称，判**通过**；**阶段可行性**（人工）：本版在 §13.2 新增的反引号标识符 `revision` / `applied_revision` / `Simulator::rebuild` / `mark_applied` / `FlatNetlist.stimulus` / `break_at` 全部字面出现在 §5.7 / §6.3 / §6.6 / §7.7 正文，验收行新增四条不含只出现在验收行的标识符；§9.2 一致性约束本版未改 §6.2.2 与 §9.2，人工比对 0 FAIL；§14.1 帧预算数值不变（本版未改 1a 布局，波形标记行只多一个标签）；**代码状态**：内核 `Simulator::rebuild` 与 app 的 `SimHandle::rebuild` / `EditorHandle::mark_applied` / `ui::control` 三步提交 / `ui::wave` 两条标记竖线均已落码，003 T1a-10 的三条判据由 `verilite-app` 的 `sim_panel` 集成测试逐条命中（pending 即暂停、应用修改后状态延续且标断点、失败保留旧网表与 pending），内核侧另有 5 条 rebuild 单测、app 侧另有 2 条句柄转发单测；全量门禁实测：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets -j 2 -- -D warnings`、`cargo test --workspace -j 2`（app 单测 **51** + app 集成 **125** + core 单测 121 + sim 单测 **66** + verilite-tests 集成 7，0 失败）、`python tools/check_doc.py`（**23 条断言 PASS**）全绿；文末总结段存在；末尾换行符 True。**§9.2 其余四条「check_doc.py 可校验」规则中「规则发现」一条本版未复核**（本版不新增规则）；四条均**无脚本可跑**——`check_doc.py` 现实现 A 系列 16 条 + K 系列 7 条，不含这四条，其脚本状态见 `003_tasks.md` §12 与本文件 §16.1 FR-TEST-01 行。**以下为 v0.20 的口径（本版逐字沿用，未作改动）**：设计文档 v0.20 是**T1a-08（控制栏 / 仿真回显 / 波形视图）实现同步**版本，与需求 v0.5.13 配套：本版**不改需求、不改 §16.1 的 FR 落点与覆盖状态、§9.3 逐字未改**，只把 T1a-08 落码时才确定的 GUI 口径与两条第三方事实登记回来。**§7.7 新增四段**：①「控制栏」——六个入口（`应用修改 / 单步 / N / 运行 / 暂停 / 复位`）、运行态的帧序（每帧先 `advance_run` 续跑再画按钮，剩余归零即自动退出运行态，否则单步与运行两个按钮永久置灰）、置灰门（单步 / N / 运行要「有句柄且非运行态」，暂停要运行态，应用修改与复位恒可用）、运行期间由本栏自行 `request_repaint()`（否则 §11.2 的 10Hz 空闲降频让人看不见分片推进）、复位按需求 §4.6.6 跑五步且**不重置 tick** 而记 `reset_at` 供波形画竖线、换网表即 `forget_run()`、`FEEDBACK_FRAMES = 3` 按帧不按秒、活跃集合每帧从事件队列收口不跨帧累积、pending 提示只给颜色**不进 `DiagCode`**；②「仿真回显」——五档归约（全 Z→浮空 / 含 X→未知 / 含 Z 与 0-1 混合→未知 / 全 0 / 全 1 / 0-1 混合→**总线**），总线档是需求四态之外补的一档（混合已知借 X 的红会被读成冲突），五档字形与颜色两两相异由单测强制，着色只在 root 图生效、端口槽位取 `Node.ports` 下标、改名后须重新应用才取得到值；③「连线取值片由 app 侧叠层绘制」——依据见 C-12；④「波形视图」——迹线以驱动端命名并按 net ID 升序（与 §7.2 事件排序同口径）、阶梯线由「旧电平持续到此刻 + 垂直跳变」两点补齐、`MAX_TRACES = 64` 且聚焦那条始终保留、**聚焦是高亮不是过滤**、聚焦晚一帧生效（与诊断面板「下一帧可见」同因）、单位号四态刻度与总线十进制共用一根纵轴。**§14.1 新增两条约束**（11 → 13 项）：**C-12** `egui-snarl` 0.12 的 `SnarlViewer::has_wire_widget` / `show_wire_widget` 在全 crate **无调用点**（死钩子，实现它一个字也不画），连线文字只能由 app 在 `Snarl::show` 之后自绘进 `Order::Foreground` 并自己按矩形命中，且叠层**不注册 widget**（注册即复现 C-5 / C-7 的交互吞噬）；**C-13** egui 0.36 的 CLICKED 标志要求按下帧该 widget 已被判为悬停，而悬停判定取上一帧布局，故**刚由禁用变亮的按钮下一帧点不动**（实测按下帧 `button_clicked(Primary)` 为真、`interact_pos` 落在矩形内，而 `clicked_by(Primary)` 为假），真人无感、无头测试须在换态后先跑一帧。**§13.2** 交付表增「控制栏 / 回显 / 波形落点」一行，验收行补三条：点连线取值片后波形聚焦到该 net、暂停后一帧也不推进、运行中每帧推进步数不超过帧预算。**§14.1 帧预算在 1a 最终布局下重测**：原 500 节点夹具稳定帧挂载 420 → **399**（底栏多出波形面板，画布变矮），release 七次运行均值 2.49—3.41ms / 峰值 3.49—5.16ms / 掉帧 0；新增**夹具二**（500 节点两两连成 250 根线 + 仿真句柄 + 中档全挂载 + **250 张取值片与 64 条迹线**同时在场）release 均值 6.09—6.57ms / 峰值 8.39—10.82ms，两档夹具的差额**不单独归因给回显**（挂载数与 LOD 档位同时变了），但足以说明 1a 的全部新增绘制量仍远在 33ms 预算内。**§15 D-01 关闭**：`egui_plot` 0.37 折线画阶梯线的选型已随 T1a-08 落码，阶段 1a 无未决的开工前设计点。**代码侧勘误**：`ui::wave` 模块注释原写「`ui::canvas` 的 wire widget」，C-12 查明该钩子是死代码，措辞已改为 app 侧叠层。**提交前断言（v0.20 实测）**：§16.1 表体 71 行 = 已落地 **65** + 未落地 **6**（未落地集不变：FR-SIM-04、FR-VF-06、FR-VF-08、FR-GUI-14、FR-GUI-19、FR-PRJ-05；本版未触碰该表，FR-GUI-08 / 09 / 11 三行的「已落地（阶段 1a）」在本版获得对应的段落标题「仿真回显」「控制栏」「波形视图」）；§14.1 约束条目 **13** 条（C-1—C-13），与总结论句「下列 13 项约束」一致（v0.19 为 11 条，本版新增 2 条）；取值档位数 **5**（`ui::echo::State` 变体数）与 §7.7 仿真回显段的五档判据逐条对应，字形与颜色两两相异由 `the_five_tints_are_pairwise_distinct` 单测强制；版本绑定三处一致（头部「版本」v0.20、头部「绑定需求版本」v0.5.13、§16.2 本文档版本 v0.20）；§4.10 `StepError` 变体数 **3** == §6.7 的 `StepError` 行数 **3**（本版未改 §4.10 与 §6.7）；**汇入完备性**（§9.2 五条之一，人工）：本版不新增任何错误变体，控制栏的 pending 提示明确「不进 `DiagCode`」，§9.3 未改，判**通过**；**自带声明一致性**（人工）：本版新增文本不含任何含「自带」的句子，判**通过**；**阶段可行性**（人工）：本版在 §13.2 新增交付行里的反引号标识符 `advance_run` / `MAX_TRACES` 均在同节交付表或 §6.6 / §7.7 内字面出现，验收行新增的三条**不含新标识符**，无只出现在验收行的标识符；`FrameMeter` 沿用 §11.5 既有口径；§9.2 一致性约束（§6.2.2 严重级/处置 ↔ §9.2 同码）本版**未改 §6.2.2 与 §9.2 任何行**，判 0 FAIL；**代码状态**：`ui::echo` 五档归约、`ui::control` 六入口与运行态帧序、`ui::wave` 阶梯线与 `MAX_TRACES`、`ui::canvas` 取值片叠层与手动命中均已落码，`verilite-app` 的 `sim_panel` 集成测试 **10** 条覆盖 003 T1a-08 的三条判据（单步 / 运行 / 暂停可用、波形随仿真推进、点连线后波形聚焦），`frame_budget` 集成测试 **3** 条含本版新增的夹具二；全量门禁实测：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets -j 2 -- -D warnings`、`cargo test --workspace -j 2`（app 单测 47 + app 集成 122 + core 单测 121 + sim 单测 61 + verilite-tests 集成 7，0 失败）、`python tools/check_doc.py`（**23 条断言 PASS**）全绿；文末总结段存在；末尾换行符 True。**§9.2 其余四条「check_doc.py 可校验」规则中「规则发现」一条本版未复核**（本版不新增规则）；四条均**无脚本可跑**——`check_doc.py` 现实现 A 系列 16 条 + K 系列 7 条，不含这四条，其脚本状态见 `003_tasks.md` §12 与本文件 §16.1 FR-TEST-01 行。**以下为 v0.19 的口径（本版逐字沿用，未作改动）**：设计文档 v0.19 是**T1a-06（`SimHandle`）实现同步**版本，与需求 v0.5.13 配套：本版**不改需求、不改 §16.1 的 FR 落点与覆盖状态、§9.3 逐字未改**，只把 T1a-06 落码时才确定的接口与一处口径精确化登记回来。**§6.6 接口块与实现对齐**：新增 `DEFAULT_RUN_CYCLES_MAX = 1_000_000` 与 `DEFAULT_FRAME_BUDGET = 256` 两个默认常量（GUI 的 N 输入上限与每帧预算都取它们，不在 UI 侧另写字面量）；新增 app 侧单点转换 `step_error_diagnostic(e: &StepError) -> Diagnostic`，§6.7 的三行映射由此单点实现，调用方不必自己 match 变体；`rebuild` 显式标注**随 T1a-10 交付**——内核 `Simulator::rebuild` 尚未实现，本版不声称该接口已可用。**§6.6 增「落地补充」四条**：一帧内多步的 `StepOutcome` 按步序合并（`events` / `diagnostics` 逐串 append、不重排，§7.2 的确定性顺序在分片后仍成立）；`take_events` / `take_diagnostics` 转发内核队列的 drain 语义；`query_signal` 对未登记 ID 返回空向量而不 panic；两个默认值以常量给出。**口径精确化（实现逼出，非新决策）**：v0.18 契约第 6 条写「`run_cycles` 自身不会返回 `NoPrimaryClock`」，该句只在**选线**意义下成立——主时钟存在却被激励停着时（需求 §4.6.5 的空转不算周期），分片第一步的 `step_cycle` 仍报该错，并按契约第 9 条终止本次运行、清剩余；现改写为「选线本身不撞上该错，`NoPrimaryClock` 只可能由 `step_cycle` 产生」，两条契约由此不再互相打脸。**验收可判定性**：003 T1a-06 的三条判据（剩余跨帧保留且归零后为 `None` / 无主时钟按 `step_delta` 计步而直接 `step_cycle` 报 `NoPrimaryClock` / 超上限整次拒绝且不改 `pending_cycles()` 与 `time()`）在 `verilite-app` 的 `bridge` 单测中逐条命中，另补停钟终止、`n == 0`、`DiagCode` 映射、构造失败四条。**以下为 v0.18 的口径（本版逐字沿用，未作改动）**：设计文档 v0.18 是**上游门收口**版本，与需求 v0.5.13 配套：`003_tasks.md` §12 的 **OQ ②**（`run_cycles` 超上限处置）在本版结论，**需求零改动、§16.1 的 FR 落点与覆盖状态零改动、§9.3 逐字未改**，本版改动集中在**推进契约**与其下游同步。**§4.10**：`StepError` 新增第三变体 `RunCyclesLimitExceeded { requested: u64, max: u64 }`——**不复用 `DeltaLimitExceeded`**，两者触发层与计量单位都不同（前者在 app 准入、按步计；后者在内核弹出判定、按 delta 计），合并会让 §6.7 的 `DiagCode` 映射无法区分。**§6.6** 新增「`run_cycles` 的准入与分片契约」九条：上限判的是**单次请求的 n**（不与历史已推进步数累计，故 `pending_remaining` 恒 ≤ `run_cycles_max`）；超上限**整次拒绝、不钳制**（钳制会使 GUI 显示的「运行 N」与实际推进步数不符；口径与 §7.2「超限事件不应用到网上」同构）；拒绝**无副作用**（不推进一步、不改 `tick` / 网表 / `pending_remaining`，正在续跑的分片不被打断）；`n == 0` 返回静止态且不进入分片；运行中某一步出错则终止本次运行、清剩余但**保留已推进的状态**（§9.4）。**为让「剩余跨帧保留」成为可判定行为，本版补了三处接口**——`advance_run()`（跨帧续跑入口，无进行中的运行时返回 `Ok(StepOutcome::empty())` 且不报错，「暂停即停」即 GUI 停止调用）、`pending_cycles()`（剩余步数只读读数）、`frame_budget` 字段（M 进构造参数）。同时把 §7.7 / §8.1 里 `min(M, remaining)` 的**单位混用**改齐：v0.17 的 M 记「事件数」而 remaining 记「周期数」，两者本就不可比较，现统一为**一次 `step_*` 调用 = 一步**，并明确 `run_cycles` 的 n 按 `has_primary_clock()` 取 `step_cycle`（周期）或 `step_delta`（delta 步，需求 FR-GUI-09）。**这三处不是文字修订而是真实接口缺口**：v0.17 只写了「剩余跨帧保留」，却没有跨帧续跑的入口，也没有任何读数能判定剩余是否保留——② 的结论把它逼了出来。**其余同步**：§6.7 增该变体一行（`DiagCode` 取 `Other`、Error、暂停仿真；`Other` 按产生点定级，明令不进 §9.2 一致性校验）；§7.7 帧预算段与 §8.1 主线程段改指 `advance_run`；§9.4 增「`run_cycles` 超上限」失败恢复行；§13.2 交付表增「运行 N 准入」行、无主时钟行改述为「按 `step_delta` 计步」、验收行补分片剩余与超上限两条；§15 增 **D-10** 并直接标**已关闭**，开工前门注同步。**新变体不需要改 §9.3**：其汇入归属由「app 转换」条里裸 `StepError` 覆盖（该枚举无变体被单独排除），自带性上它 payload 为两个 `u64` 即「不自带」，与该条既有声称一致——两条口径均人工比对，见下。**以下为 v0.17 的四块内容（本版逐字沿用，未改其口径）**——**① 画布与布局（阶段 0 GUI）**：新增 §14.1 记 R-01 spike 结论 C-1~C-11（`selectable_labels`、缩放区间 0.1/4.0、LOD scale 只能在 viewer 回调内读、世界坐标与 8px 换算、投放区不得注册 widget、断连是右键引脚、节点矩形不吃点击、缩放逐帧收敛、snarl 不做视口裁剪、位置回写按手势合并、每图一个 `show()` id），并给出 eframe 0.36 / `egui_plot` 0.37 版本绑定、egui 0.36 破坏性变更、wgpu 30 后端配置与无头验证的锁屏局限；§14 R-01 行由「待 spike」改为「已 spike」；§7.7 坐标系统补变换归属，面板落点段扩写工程文件栏 / 子图管理 / 激励面板三块口径。**② 仿真内核（T1a-02 / T1a-05）**：§7.2 增「内核落地补充」十条（静止态判据、`next_clock_edge` 单槽位、停止主时钟不排沿、delta 上限在弹出时判定、组合收敛「同值即停」、初始化不发事件、未交付原语按 X 出 `Other` Warning、多驱动出带驱动列表的 `MultiDriver` Warning、按 ID 升序的确定性排序、`StepOutcome` 是副本），§6.2.3 / §7.3 补连接索引 `FlatEndpoint` / `loads` / `ends` 与「一段电气连接合成一个 net」的判据，§15 新增 **D-09**（非 primary Clock 的沿排产与对齐未定义）。**③ 诊断面板与已删除实例键（T1a-09 / FR-GUI-16 / FR-GUI-24）**：§6.2.1 增 `recover_removed_key` / `clear_removed_key` 两入口与「恢复」准入门，并写明不新增 `Change` 变体、复用 `Change::StimulusSet { path }` 回落工程级复检的理由；§7.1 增 `Command::DropRemovedKey { index, key }` 与其记 `Vec` 下标的严格等价依据；§7.7 补 `ui::diag` 四条口径（`Severity` 固定三档分段且关掉不删条目、定位每次重新 `resolve_path`、选中须落在画布之后、编辑期诊断帧末汇入故下一帧可见）与第三页签 `ui::keys`；§7.8 拆出「条目消费的两条路径」（`instantiate_submodule` 自动消费、`add_node(NodeKind::Submodule)` 不消费），并写明恢复 / 清理**都不回填激励值**；§9.2 `StimulusKeyOrphaned` 生产者由「加载/导入」扩为「加载/导入 + 编辑期工程级复检」，§6.2.2 处置列、§9.3 两条、§13.2 交付行同步。**④ 台账**：§16.3 补 **OQ-34** 行（§6.2.3 引用 `Signal` 不得带 `driver`），表前注 25 → **26**。**提交前断言（v0.18 实测）**：§16.1 表体 71 行 = 已落地 **65** + 未落地 **6**（未落地集不变：FR-SIM-04、FR-VF-06、FR-VF-08、FR-GUI-14、FR-GUI-19、FR-PRJ-05，本版未触碰该表）；§16.3 **26 行**、全文 `OQ-` 引用集合 ⊆ 表集合（差集空），本版新增文本**未引入任何 OQ 引用**（D-10 行只写节号与 FR ID），表内 OQ-33 / OQ-35 / OQ-44 / OQ-70 四行仍只在表内出现（HEAD 既有状态）；版本绑定三处一致（头部「版本」v0.18、头部「绑定需求版本」v0.5.13、§16.2 本文档版本 v0.18）；`A1—An` 区间记法用作计数或断言集书写 **0 处**（仅 §1.3 禁用条款 1 处元提及）；§4.10 `StepError` 变体数 **3**，与 §6.7 表的 `StepError` 行数 **3** 相等（`NoPrimaryClock` / `DeltaLimitExceeded` / `RunCyclesLimitExceeded`，A13「§6.7 覆盖全部变体」口径在本枚举上人工成立）；**汇入完备性**（§9.2 五条之一，人工）：新变体由 §9.3「app 转换」条的裸 `StepError` 取得归属，`StepError` 无变体被单独排除，命中段给出「由 app 转 `Diagnostic` 后 → `Sink::push_many`」的 push 动作，判**通过**；**自带声明一致性**（人工）：新变体 payload 为 `requested: u64` + `max: u64`，判「不自带」，与 §9.3 该条把裸 `StepError` 列入「不自带」集合的既有声称一致，判**通过**，且本版未新增任何含「自带」的句子；**阶段可行性**（人工）：本版在 §13.2 验收行新增的反引号标识符 `run_cycles` / `run_cycles_max` / `RunCyclesLimitExceeded` 全部字面出现在同节交付表（「运行 N 准入」行），无只出现在验收行的新标识符；§9.2 一致性约束（§6.2.2 严重级/处置 ↔ §9.2 同码）本版**未改 §6.2.2 任何行**，新增的 §6.7 行取 `Other`，按该节约定不参与，判 0 FAIL；§14.1 帧预算数值仍为 1a 布局下重测的实测区间（本版无代码改动，未重测）；文末总结段存在；末尾换行符 True；`cargo fmt --all --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`python tools/check_doc.py`（23 条断言 PASS）全绿。**§9.2 其余四条「check_doc.py 可校验」规则中「规则发现」一条本版未复核**（本版不新增规则）；四条均**无脚本可跑**——`check_doc.py` 现实现 A 系列 16 条 + K 系列 7 条，不含这四条，其脚本状态见 `003_tasks.md` §12 与本文件 §16.1 FR-TEST-01 行。**提交前断言（v0.19 实测）**：§16.1 表体 71 行 = 已落地 **65** + 未落地 **6**（未落地集不变：FR-SIM-04、FR-VF-06、FR-VF-08、FR-GUI-14、FR-GUI-19、FR-PRJ-05；本版未触碰该表）；§16.3 **26 行**、全文 `OQ-` 引用集合 ⊆ 表集合（差集空），本版新增文本**未引入任何 OQ 引用**；版本绑定三处一致（头部「版本」v0.19、头部「绑定需求版本」v0.5.13、§16.2 本文档版本 v0.19）；§4.10 `StepError` 变体数 **3** == §6.7 的 `StepError` 行数 **3** == 代码侧 `verilite-sim/src/error.rs` 的 `StepError` 变体数 **3**（本版新变体已落码，A13「§6.7 覆盖全部变体」在该枚举上人工成立，脚本未校验）；**汇入完备性**（§9.2 五条之一，人工）：本版未改 §9.3，`RunCyclesLimitExceeded` 仍由「app 转换」条的裸 `StepError` 取得归属，且 §6.6 现给出该转换的单点入口 `step_error_diagnostic`，判**通过**；**自带声明一致性**（人工）：本版新增文本不含任何含「自带」的句子，`StepError` 仍在该条的「不自带」集合内，判**通过**；**阶段可行性**（人工）：本版未改 §13.2 任何行，新增标识符 `step_error_diagnostic` / `DEFAULT_RUN_CYCLES_MAX` / `DEFAULT_FRAME_BUDGET` 只出现在 §6.6，不与任何验收行脱节；§9.2 一致性约束本版未改 §6.2.2 与 §9.2，人工比对 0 FAIL；§14.1 帧预算数值不变（本版改 `verilite-app` / `verilite-sim` 代码但未改 1a 布局，`frame_budget` 集成测试未重跑）；文末总结段存在；末尾换行符 True；`cargo fmt --all --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`（须降低并行度：本机默认并行度下链接器因内存不足失败，属机器限制而非代码问题）、`python tools/check_doc.py`（**23 条断言 PASS**）全绿；`cargo test -p verilite-app --lib` 33 个单测全绿，其中本版新增 8 个 `SimHandle` 单测。**§9.2 其余四条「check_doc.py 可校验」规则中「规则发现」一条本版未复核**（本版不新增规则）；四条均**无脚本可跑**——`check_doc.py` 现实现 A 系列 16 条 + K 系列 7 条，不含这四条，其脚本状态见 `003_tasks.md` §12 与本文件 §16.1 FR-TEST-01 行。
