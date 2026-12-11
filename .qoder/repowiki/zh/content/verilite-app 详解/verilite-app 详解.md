# verilite-app 详解

<cite>
**本文引用的文件**   
- [Cargo.toml](file://verilite-app/Cargo.toml)
- [main.rs](file://verilite-app/src/main.rs)
- [lib.rs](file://verilite-app/src/lib.rs)
- [app.rs](file://verilite-app/src/app.rs)
- [bridge.rs](file://verilite-app/src/bridge.rs)
- [performance.rs](file://verilite-app/src/performance.rs)
- [startup.rs](file://verilite-app/src/startup.rs)
- [fonts.rs](file://verilite-app/src/fonts.rs)
- [waveform_export.rs](file://verilite-app/src/waveform_export.rs)
- [diag.rs](file://verilite-app/src/diag.rs)
- [error.rs](file://verilite-app/src/error.rs)
- [ui/mod.rs](file://verilite-app/src/ui/mod.rs)
- [ui/canvas.rs](file://perilite-app/src/ui/canvas.rs)
- [ui/control.rs](file://verilite-app/src/ui/control.rs)
- [ui/diag.rs](file://verilite-app/src/ui/diag.rs)
- [ui/echo.rs](file://verilite-app/src/ui/echo.rs)
- [ui/graphs.rs](file://verilite-app/src/ui/graphs.rs)
- [ui/inspector.rs](file://verilite-app/src/ui/inspector.rs)
- [ui/minimap.rs](file://verilite-app/src/ui/minimap.rs)
- [ui/palette.rs](file://perilite-app/src/ui/palette.rs)
- [ui/project.rs](file://perilite-app/src/ui/project.rs)
- [ui/properties.rs](file://perilite-app/src/ui/properties.rs)
- [ui/stimulus.rs](file://perilite-app/src/ui/stimulus.rs)
- [ui/wave.rs](file://perilite-app/src/ui/wave.rs)
- [ui/keys.rs](file://perilite-app/src/ui/keys.rs)
- [ui/shortcuts.rs](file://perilite-app/src/ui/shortcuts.rs)
</cite>

## 目录

1. 引言
2. 项目结构
3. 核心组件
4. 架构总览
5. 详细组件分析
6. 依赖关系分析
7. 性能考量
8. 故障排查指南
9. 结论

## 引言

`verilite-app` 是 Verilite 的桌面应用层，对外暴露 `VeriliteApp`、`load_project`、`EditorHandle`、`SimHandle`、`DEFAULT_FRAME_BUDGET`、`DEFAULT_RUN_CYCLES_MAX` 等公共入口，对内聚合 `editor`、`sim`、画布、控制栏、波形、属性、子图、激励、检视器和诊断面板。它不直接持有内核类型，而是通过 `bridge` 把编辑器与仿真器包装成 GUI 可用的通道；同时把错误统一映射为 `Diagnostic`，由 `diagnostic sink` 集中输出到底部诊断区。

## 项目结构

顶层 `[package]` 声明二进制造件名为 `verilite`，源码路径为 `src/main.rs`，并显式引入 `verilite-core`、`verilite-sim`、`verilite-frontend`、`verilite-emit`、`thiserror`、`anyhow`、`serde_json`、`eframe`、`egui`、`egui-snarl`、`egui_plot` 及 Linux 平台的 X11/Wayland feature。`lib.rs` 仅做模块声明与 `pub use` 再导出，不承载业务逻辑。

```mermaid
graph TB
    A["verilite(bin)<br/>src/main.rs"] --> B["VeriliteApp<br/>src/lib.rs"]
    B --> C["EditorHandle / SimHandle<br/>src/bridge.rs"]
    B --> D["FrameMeter / 布局调度<br/>src/app.rs"]
    C --> E["verilite-core"]
    C --> F["verilite-sim"]
    C --> G["verilite-emit"]
    C --> H["verilite-frontend"]
    B --> I["ui/* 面板"]
    I --> J["canvas / control / wave / stimulus"]
    I --> K["graphs / properties / inspector"]
    I --> L["project / palette / minimap / keys"]
    B --> M["fonts / startup / performance"]
    M --> N["Noto Sans SC 字体资源"]
```

**图示来源**
- [main.rs:1-33](file://verilite-app/src/main.rs#L1-L33)
- [lib.rs:1-20](file://verilite-app/src/lib.rs#L1-L20)
- [Cargo.toml:1-28](file://verilite-app/Cargo.toml#L1-L28)

**章节来源**
- [Cargo.toml:1-28](file://verilite-app/Cargo.toml#L1-L28)
- [lib.rs:1-20](file://verilite-app/src/lib.rs#L1-L20)

## 核心组件

| 组件 | 位置 | 职责 | 关键接口 |
|---|---|---|---|
| 程序入口 | `main.rs` | 选择 `dx12 \| vulkan` 渲染后端、安装字体、构造 `VeriliteApp` | `main()` |
| 应用状态 | `app.rs` | 持有全部面板句柄、测量帧时间、记录首帧耗时、空闲降频 | `VeriliteApp::new`、`ui()`、`first_frame_ms()` |
| 内核通信 | `bridge.rs` | 封装编辑器编辑期、网表降级、仿真步进与导入导出 | `EditorHandle`、`SimHandle`、`load_project` |
| 性能仪表 | `performance.rs` | 采样当前进程 RSS | `RssSampler::sample_bytes` |
| 启动计时 | `startup.rs` | 用 `OnceLock` 记录进程启动时刻 | `mark_startup()`、`started_at()` |
| 中文字体 | `fonts.rs` | 内嵌 `NotoSansSC-Regular.ttf` 并注册到比例/等宽族 | `install(&Context)` |
| 波形导出 | `waveform_export.rs` | 收集 net、渲染 VCD/CSS、写入文件并回写诊断 | `collect_signals`、`render_vcd`、`export_file` |
| 诊断汇聚 | `diag.rs` | 容量封顶 FIFO 队列、丢弃计数、遍历 | `DiagnosticSink` |
| 应用错误 | `error.rs` | 将 `ApplyError` 转为 `Diagnostic` | `to_diagnostic()` |

**章节来源**
- [main.rs:1-33](file://verilite-app/src/main.rs#L1-L33)
- [app.rs:1-200](file://verilite-app/src/app.rs#L1-L200)
- [bridge.rs:1-200](file://verilite-app/src/bridge.rs#L1-L200)
- [performance.rs:1-28](file://verilite-app/src/performance.rs#L1-L28)
- [startup.rs:1-12](file://verilite-app/src/startup.rs#L1-L12)
- [fonts.rs:1-41](file://verilite-app/src/fonts.rs#L1-L41)
- [waveform_export.rs:1-200](file://perilite-app/src/waveform_export.rs#L1-L200)
- [diag.rs:1-163](file://perilite-app/src/diag.rs#L1-L163)
- [error.rs:1-27](file://perilite-app/src/error.rs#L1-L27)

## 架构总览

```mermaid
graph TB
    subgraph "进程外壳"
        M["main()<br/>后端选择 + run_native"]
        S["startup.mark_startup()"]
    end

    subgraph "GUI 层"
        A["VeriliteApp"]
        U1["菜单与路径框<br/>ui.project"]
        U2["控制栏<br/>ui.control"]
        U3["调色板<br/>ui.palette"]
        U4["子图<br/>ui.graphs"]
        U5["画布与最小图<br/>ui.canvas"]
        U6["右栏页签<br/>ui.inspector"]
        U7["底部诊断<br/>ui.diag"]
        U8["底部波形<br/>ui.wave"]
    end

    subgraph "桥接层"
        EH["EditorHandle"]
        SH["SimHandle"]
        DS["DiagnosticSink"]
    end

    subgraph "内核"
        CORE["Project / GraphEditor / CommandHistory / Revision"]
        SIM["Simulator / StepOutcome"]
        FE["import()"]
        EM["emit()"]
    end

    M --> S --> A
    A --> U1
    A --> U2
    A --> U3
    A --> U4
    A --> U5
    A --> U6
    A --> U7
    A --> U8

    U1 --> EH
    U4 --> EH
    U5 --> EH
    U6 --> EH
    U2 --> EH
    U2 --> SH
    U8 --> SH
    EH --> DS
    SH --> DS
    EH --> CORE
    SH --> SIM
    SH --> FE
    U1 --> FE
    U1 --> EM
```

**图示来源**
- [main.rs:1-33](file://verilite-app/src/main.rs#L1-L33)
- [app.rs:200-432](file://verilite-app/src/app.rs#L200-L432)
- [bridge.rs:1-666](file://verilite-app/src/bridge.rs#L1-L666)
- [ui/mod.rs:1-17](file://verilite-app/src/ui/mod.rs#L1-L17)

## 详细组件分析

### 程序入口与渲染后端 `main.rs`

`main` 在编译阶段使用 `windows_subsystem = windows`，使发布版本不带控制台；随后立即调用 `verilite_app::mark_startup()`，把全局 `StartedAt` 记入一次单元。之后构造 `WgpuConfiguration`，把 instance descriptor 的 backends 设置为 DX12 与 Vulkan 的按位组合，Windows 下 DX12 不可用时由 Vulkan 尝试，软件适配回退由 wgpu/DirectX 驱动负责，而非在这里额外指定 WARP。NativeOptions 固定使用 `Wgpu` 渲染器，窗口初始大小 1280×800，标题为 `Verilite`。进入 `run_native` 闭包后先安装字体，再把构造好的 `VeriliteApp` 交给 eframe。

需要特别注意的是：该文件中没有单独设置 `verilite` bin 的二进制名称，实际名由 [Cargo.toml](file://verilite-app/Cargo.toml#L1-L28) 的 `[[bin]]` 段承担，`path` 指向 `src/main.rs`。因此「`verilite` bin 路径」应由构建系统的 manifest 说明，而不是复制进运行时逻辑。

```mermaid
flowchart TD
    Start(["Windows / CLI 主入口"]) --> Mark["mark_startup()<br/>记录启动时刻"]
    Mark --> Backend["设置 Backends = DX12 | VULKAN"]
    Backend --> Native["构建 NativeOptions：<br/>Wgpu、1280×800、标题 Verilite"]
    Native --> Run["eframe::run_native"]
    Run --> Font["install(Noto Sans SC)"]
    Font --> App["new(VeriliteApp)"]
    App --> Loop["进入 egui 帧循环"]
```

**图示来源**
- [main.rs:1-33](file://verilite-app/src/main.rs#L1-L33)
- [Cargo.toml:1-28](file://perilite-app/Cargo.toml#L1-L28)

**章节来源**
- [main.rs:1-33](file://verilite-app/src/main.rs#L1-L33)
- [Cargo.toml:1-28](file://perilite-app/Cargo.toml#L1-L28)

### 应用状态与面板聚合 `app.rs`

`VeriliteApp` 是当前帧的中心数据所有者。它把编辑器、可选的仿真句柄、诊断汇总器以及各面板放入同一结构体，避免让 UI 树通过大量引用互相串扰。其中重要字段包括：

| 字段 | 含义 |
|---|---|
| `editor` | 编辑器与工程状态的唯一可变句柄 |
| `sim` | `None` 表示尚未应用或已切换工程，所有仿真相关读取走 `Option` |
| `sink` | 全应用层诊断汇聚 |
| `canvas` | 节点画布、平移缩放、选择、迷你图 |
| `control` | 应用/丢弃/单步/运行/暂停/复位读数 |
| `wave` | 阶梯波面板与导出路径 |
| `properties` | 选中节点属性草稿 |
| `graphs` | 子图清单与引用计数 |
| `stimulus` | 时钟/复位/使能/输入源与向量 |
| `paths` | 工程、Verilog、导出路径三个可见文本框 |
| `inspector` | 属性/激励/已删除键三页签 |
| `current_graph` | 画布当前图与面包屑目标 |
| `nav` | FR-GUI-12 层次导航链 |
| `first_frame_ms` | 主进程到首帧 CPU 构建的毫秒数 |
| `startup_output` | B4 代理基准输出路径 |
| `frames` | EMA 1ms 与掉帧计数 |
| `last_input_at` | 空闲降频判断基准 |

`FrameMeter` 用一帧耗时更新均值、EMA（时间常数 1ms）、峰值与掉帧计数；超过 10ms 的单帧计入掉帧，F9 重置整表以便分阶段验收。`empty_project()` 保证冷启动总是先进空工程，不再恢复上次项目。

`ui()` 的每一帧依次执行：

1. 以 `Instant::now()` 起计本次 CPU 帧耗时。
2. 读入键和时间戳，有输入事件就刷新 `last_input_at`。
3. 处理 Ctrl+Z/Y 撤销/重做，并允许 F9 复位帧表。
4. 同步面包屑，绘制顶部菜单栏与次顶栏控制行。
5. 绘制底部诊断区，左列调色板与子图图，右侧三页签，底部波形区，中央画布。
6. 在画布之后取走双击进入的子图意图并切换 `current_graph`。
7. 在定位之后取走诊断区的“定位”请求，保持同帧高亮。
8. 把编辑器与仿真侧的诊断一次性推入 `sink`。
9. 记录帧耗时并按 2 秒无输入降到每 100ms 重绘一次。
10. 首次完成时记录 `first_frame_ms`，若设置了 `VERILITE_STARTUP_OUTPUT`，则写出 B4 proxy JSON 并关闭视图。

**章节来源**
- [app.rs:1-200](file://perilite-app/src/app.rs#L1-L200)
- [app.rs:200-432](file://verilite-app/src/app.rs#L200-L432)

### 与内核通信 `bridge.rs`

`bridge.rs` 是 GUI 与内核的唯一通道，也是 `step_error_diagnostic`、`StepError`、`RebuildError` 对外暴露给 UI 层的转发表。其关键设计点如下：

- `HISTORY_DEPTH = 100`，满足验收连续撤销 100 步。
- `DEFAULT_RUN_CYCLES_MAX = 1_000_000`，`Default_Run_Cycles_Max` 作为 `run_cycles(n)` 的上限。
- `DEFAULT_FRAME_BUDGET = 256`，单位与 `run_cycles` 的 `n` 一致，都是一次 `step_*`。
- `EditorHandle` 保存 `Project`、`CommandHistory`、`revision`、`applied_revision`、`applied_snapshot` 和 `diagnostics`。
- `apply()` 只做网表降级但不改 `applied_revision`；失败保留 pending，成功也不清 pending。
- `mark_applied()` 克隆快照并追平 `applied_revision`。
- `discard()` 恢复到上一次的 applied snapshot、清空 history 和 diagnostics。
- `open_project()` 换工程时把 revision、applied_revision、history 和 diagnostics 一起归零。
- `SimHandle::new()` 接受 `FlatNetlist`、`SimConfig`、`run_cycles_max`、`frame_budget`。
- `run_cycles(n)` 先做准入检查：超出上限返回 `RunCyclesLimitExceeded`，不改 `pending_remaining`；`n == 0` 直接结束运行。
- `advance_run()` 每帧调用一次，推进 `min(frame_budget, remaining)`，跑完清 `pending_remaining`；暂停即停止。
- `advance(steps)` 在有主时钟时用 `step_cycle`，否则 `step_delta`，出错时立即清空剩余并终止本次运行。
- `step_error_diagnostic()` 把 `DeltaLimitExceeded` 映射为 `DiagCode::DeltaLimit`，其余为 `Other`。
- `load_project()`、`load_project_file()`、`save_project_file()`、`import_verilog_file()`、`export_verilog_file()`、`load_stimulus_vector_file()` 都把 IO、解析、校验和内核拒绝都写入 `DiagnosticSink`。

```mermaid
sequenceDiagram
    participant GUI as "Control 面板"
    participant Bridge as "SimHandle"
    participant Core as "Simulator"
    participant Sink as "DiagnosticSink"

    GUI->>Bridge: "run_cycles(n)"
    Bridge->>Bridge: "n ≤ run_cycles_max?"
    alt "超限"
        Bridge-->>GUI: "Err(RunCyclesLimitExceeded)"
    else "允许"
        Bridge->>Bridge: "pending_remaining = n"
        Bridge->>Core: "step_cycle 或 step_delta"
        Core-->>Bridge: "StepOutcome 或 Err"
        alt "成功"
            Bridge->>Bridge: "remaining -= steps"
            Bridge-->>GUI: "Ok(outcome)"
        else "失败"
            Bridge->>Sink: "step_error_diagnostic(e)"
            Bridge-->>GUI: "Err(带诊断)"
        end
    end
```

**图示来源**
- [bridge.rs:1-200](file://perilite-app/src/bridge.rs#L1-L200)
- [bridge.rs:200-666](file://perilite-app/src/bridge.rs#L200-L666)

**章节来源**
- [bridge.rs:1-666](file://perilite-app/src/bridge.rs#L1-L666)

### 性能仪表 `performance.rs`、启动时序 `startup.rs`、字体 `fonts.rs`、波形导出 `waveform_export.rs`、诊断 `diag.rs`、错误 `error.rs`

| 模块 | 要点 |
|---|---|
| `performance.rs` | `RssSampler` 维护 `sysinfo::System` 与自身 PID，`sample_bytes()` 只刷新本进程内存；不适合作为高频 UI 采样器，主要用于测试或诊断任务。 |
| `startup.rs` | 静态 `STARTED` 为 `OnceLock<Instant>`，`mark_startup()` 与 `started_at()` 在进程生命周期内只初始化一次。 |
| `fonts.rs` | 使用 `include_bytes!` 内嵌 `NotoSansSC-Regular.ttf`，注册到比例与等宽字体族，并提供一个断言可覆盖中文样本的测试。 |
| `waveform_export.rs` | `collect_signals()` 从 `SimHandle::query_waveform` 取净网变化；`render_vcd()` 写出 `$date/$version/$timescale/$scope/$dumpvars`；`render_csv()` 带 tick、cycle、signal、value 四列；`export_file()` 校验路径、pending、句柄、root 图和图存在性后再落盘。 |
| `diag.rs` | `DEFAULT_CAPACITY = 10_000`，`push` 满则弹出队首并递增 `dropped`；`clear()` 清空缓冲也清零丢弃计数；提供遍历、长度、是否空、丢弃计数。 |
| `error.rs` | `ApplyError::Lower(LowerError)` 与 `Rebuild(RebuildError)` 均被 `to_diagnostic()` 转为错误诊断；`InvalidGraph` 携带原 `DiagCode`，其余统一为 `Other`。 |

```mermaid
flowchart TD
    Export["export_file(path, format, sim, editor, graph)"] --> PathOK{"路径非空？"}
    PathOK -->|否| FailPath["写入 Other 错误 → false"]
    PathOK -->|是| PendingOK{"编辑器未 pending？"}
    PendingOK -->|否| FailPending["写入 Other 错误 → false"]
    PendingOK -->|是| SimOK{"存在 SimHandle？"}
    SimOK -->|否| FailSim["写入 Other 错误 → false"]
    SimOK -->|是| RootOK{"graph 等于 root？"}
    RootOK -->|否| FailRoot["写入 Other 错误 → false"]
    RootOK -->|是| ExistsOK{"图中存在？"}
    ExistsOK -->|否| FailGraph["写入 Other 错误 → false"]
    ExistsOK -->|是| Collect["collect_signals()"]
    Collect --> Format{"格式"}
    Format -->|"VCD"| VCD["render_vcd()"]
    Format -->|"CSV"| CSV["render_csv()"]
    VCD --> Write["std::fs::write(path, text)"]
    CSV --> Write
    Write --> Ok(["写入成功 → true"])
    Write --> WriteErr(["IO 错误 → false"])
```

**图示来源**
- [waveform_export.rs:1-200](file://perilite-app/src/waveform_export.rs#L1-L200)

**章节来源**
- [performance.rs:1-28](file://perilite-app/src/performance.rs#L1-L28)
- [startup.rs:1-12](file://perilite-app/src/startup.rs#L1-L12)
- [fonts.rs:1-41](file://perilite-app/src/fonts.rs#L1-L41)
- [waveform_export.rs:1-200](file://perilite-app/src/waveform_export.rs#L1-L200)
- [diag.rs:1-163](file://perilite-app/src/diag.rs#L1-L163)
- [error.rs:1-27](file://perilite-app/src/error.rs#L1-L27)

### 公共 API

`lib.rs` 重新导出的公开能力如下：

| 符号 | 所在模块 | 作用 |
|---|---|---|
| `VeriliteApp` | `app.rs` | `eframe::App` 实现，窗口主态 |
| `load_project` | `bridge.rs` | 解析 JSON 工程并把诊断汇入 `DiagnosticSink` |
| `step_error_diagnostic` | `bridge.rs` | `StepError` → `Diagnostic` |
| `EditorHandle` | `bridge.rs` | 工程、网表降级、撤销栈、applied revision |
| `SimHandle` | `bridge.rs` | 仿真步进、重启建、信号/波形查询、激励向量 |
| `DEFAULT_FRAME_BUDGET` | `bridge.rs` | 默认 256 步/帧 |
| `DEFAULT_RUN_CYCLES_MAX` | `bridge.rs` | 默认 1,000,000 步 |
| `DiagnosticSink`、`DEFAULT_CAPACITY` | `diag.rs` | 诊断缓冲区 |
| `ApplyError` | `error.rs` | “应用修改”失败面 |
| `mark_startup` | `startup.rs` | 记录进程启动时刻 |

这些函数被菜单栏、控制面板、波形导出和导入逻辑共同复用，构成 app crate 的可嵌入契约。

**章节来源**
- [lib.rs:1-20](file://perilite-app/src/lib.rs#L1-L20)
- [bridge.rs:1-110](file://perilite-app/src/bridge.rs#L1-L110)

### 界面面板职责与交互

#### 画布 `ui/canvas.rs`

画布把 `CircuitGraph` 与 `egui-snarl` 双向同步。内部维护：

- `snarl`、`style`、`index`、`shown_graph`。
- 单选 `selected` 与多选 `group`；`selected_set()` 在分组非空时优先返回组。
- 世界与屏幕变换缓存、节点命中矩形、按下判定。
- 暂存拖拽后的节点位置，释放时才写回内核。
- 连线聚焦 `focus`，用于波形面板高亮当前 net。
- 多驱动冲突集合，每帧基于当前图重新计算。
- `Minimap` 和 `pending_enter` 双击子图意图。

LOD 阈值取自缩放比：小于 0.4 为远档、小于 1.2 为中档，其余为近档。`reset_view()` 递增 epoch 并重建 snarl 索引，防止换工程后误用上一份视口。视图记忆键采用 `"verilite-canvas-{epoch}-{graph}"`，同时隔离多张图和多个工程的视口状态。

交互涵盖：

- 平移缩放：由 viewer 提供，`scale()`/`lod()` 供 LOD 取值。
- 选择与多选：单击选节点，Shift 逐条加入/移除 `group`。
- 复制粘贴：属于编辑操作，需经 `GraphEditor` 提交。
- 封装：`Graphs` 取出 `selected_set()`，调 `encapsulate()`。
- 子图导航：双击 Submodule 节点置 `pending_enter`，由 `app.rs` 切换 `current_graph`。
- 节点拖拽拼接：viewer 内建立/断开连接，松开时回写，冲突端口用橙色标记并附加警告标签。
- 连线聚焦：点击连线取值片后，`focus` 留到下一帧被波形面板读取。

#### 控制面板 `ui/control.rs`

第二条顶栏，术语为「一步 = 一次 `step_*`」。它维护：

- `n`，默认 `DEFAULT_RUN_N = 100`，输入范围上限为 `RUN_N_MAX = DEFAULT_RUN_CYCLES_MAX`。
- `running`：`true` 时每帧调 `advance_run()`。
- `active`：本帧驱动变化的实例路径，用于高亮活跃节点。
- `reset_at` 与 `break_at`：分别对应复位竖线与“应用修改”导致的波形历史断裂。
- `feedback`：单步成功 3 帧的高亮反馈。

按钮语义：

| 按钮 | 前置条件 | 效果 |
|---|---|---|
| 应用修改 | 任意 | 降级、rebuild、`mark_applied`，失败保留 pending |
| 丢弃修改 | pending 为真 | 回到 applied snapshot，不动仿真时间 |
| 单步 | 有仿真且不在运行 | `step_event` |
| 运行 | 有仿真且不在运行 | 置 `n` 并进入续跑 |
| 暂停 | 运行中 | 清除 `running`，`pending_remaining` 留在句柄 |
| 复位 | 有仿真 | 置 `reset_at` 并推进复位序列 |

`is_pending()` 为真时会强制 `running = false`，因为此时画布显示新图而仿真仍跑旧网表。

#### 诊断面板 `ui/diag.rs`

底部面板按 `Error / Warning / Info` 三段列出 `DiagnosticSink` 中的条目，各段有计数与显隐开关。`StimulusKeyOrphaned` 行使用专用高亮色。每行提供“定位”按钮，解析不到实例便禁用该按钮。由于面板排在画布前面，真正选中要写成 `pending`，等 `app.rs` 在画布之后消费。

#### 回放与步进 `ui/echo.rs`

`echo` 是连线取值、四态配色与波形电平标尺的共享实现。`state_of()` 按全 Z、含 X、含 Z、全 0、全 1、混合的顺序归约总线。`label()` 对单位网出状态字母，已知且位宽≤64 的总线输出十进制值。`wave_level()` 把单比特 Z/X/0/1 映射为 0/2/1/3，总线走数值或 X 档。`endpoint_signal()`、`endpoint_value()` 通过根图路径与端口槽位查仿真 net；非 root 或未应用时返回 `None` 而不着色。

#### 拓扑图 `ui/graphs.rs`

左侧子图面板列出所有图、节点数和引用计数，支持新建、实例化、删除和封装。引用计数遍历全图的 `Submodule` 节点统计，必须与核心 `SubgraphReferenced` 保持一致；行序使用稳定排序，避免 egui 每帧位置抖动。新建和封装共用同一个草稿字段，空名都回落到自动生成的 `sub_{n}`，避免两条路径生成互不相同的名字。

#### 节点检视 `ui/inspector.rs`

右侧只有一列，用页签在属性、激励、已删除键之间切换。三个 label 分别是“属性”“激励”“已删除键”。

#### 全局导航 `ui/minimap.rs`

在右下角绘制 192×142 的概览，把节点尺寸近似为矩形，外扩 8% 内边距并至少 8px，按可用空间计算世界→屏幕映射；当宽高小于 96×92 时不绘图。`observe()` 累积节点尺寸，`set_viewport()` 记录当前视口，`take_jump()` 提供画布中心跳转，`contains()` 判断鼠标是否落在迷你图上。

#### 元件调色板 `ui/palette.rs`

P0 核心 20 种加 P1 运算 9 种，再加 BRAM/DSP 两种行为元件。root 图提供 Clock/Reset/Enable，子图过滤这三项。`default_params()` 保证拖出来的对象能被 `add_node` 立即接受。`role_color()` 按 Clock/Reset/Enable、边界、DFF/BRAM、Submodule、其他给出不同轮廓色。新节点默认名字为 `<kind小写>_<n>`，避开图中已有名。按钮使用 `click_and_drag` 以便产生拖拽载荷。

#### 工程面板 `ui/project.rs`

顶部一行包含工程路径框、Verilog 导入路径框、Verilog 导出路径框，以及对应按钮。打开工程和导入 Verilog 都先用临时 `DiagnosticSink` 收集全部诊断，成功后 `sink.clear()` 再注入新工程的诊断；失败则追加失败诊断，当前工程保持不变。`open()` 调用 `editor.open_project()`、清空 `sim`、重置画布视口、遗忘激励与子图状态，并把当前图切回新 root。

#### 属性面板 `ui/properties.rs`

只展示和编辑选中节点的名称与 `PrimitiveParams`。参数以字符串草稿保存，`Draft::to_params()` 做语法校验，非法值写 `ParamInvalid`；语义规则交给 core。可编辑类型包括 Const、LUT、DFF、Boundary、Slice、Concat、Resize、BRAM、DSP 等。应用时先改名再改参数，失败不会破坏当前草稿。

#### 激励面板 `ui/stimulus.rs`

右栏激励页签把 Clock/Reset/Enable/root 输入/子图输入分成五组。它从 root 递归扫描节点，遇到 `Submodule` 时把路径压栈并跳过环。`rows()` 按 `(Group, InstancePath)` 排序，确保面板行序稳定。对输入源提供 toggle 和位串写入；`toggle` 只对明确为 1 的值置 0，其余置 1，保证首次按下可见。根图有主时钟时，Input 在下一个上升沿生效；否则立即生效；子图输入如果时钟饿着，提示该实例时序逻辑不推进。向量加载走 `load_stimulus_vector_file()`，最终调用 `SimHandle::load_stimulus_vector()`，兼容失败时保留旧序列并输出诊断。

#### 已删除键 `ui/keys.rs`

列出 `removed_instance_keys`，只有当路径解析到的仍然是同一子图的 `Submodule` 时，“恢复”才启用。匹配结果使用与孤儿诊断相同的 `ORPHAN` 颜色。核心会再校验一次恢复与清理前提，app 侧的判断只控制按钮可用性。

#### 快捷键 `ui/shortcuts.rs`

`Shortcut` 提供 Undo、Redo 两个动作，键位为 Ctrl+Z、Ctrl+Y、Ctrl+Shift+Z。Alt 不参与，且必须在非文本焦点状态下才接管，以免吞掉文本编辑器的撤销。按键读取必须逐 `Event::Key` 拿 `modifiers`，不能用 egui 累计修饰符。返回值 `true/false` 告诉调用者是否消费了一次快捷键。

```mermaid
classDiagram
    class VeriliteApp {
        +editor : EditorHandle
        +sim : Option~SimHandle~
        +sink : DiagnosticSink
        +canvas : Canvas
        +control : Control
        +wave : Wave
        +properties : Properties
        +graphs : Graphs
        +stimulus : Stimulus
        +current_graph : GraphId
        +inspectors : Inspector
        +nav : Nav
        +frames : FrameMeter
        +first_frame_ms : Option~f32~
        +ui(ui, frame) void
        +new() VeriliteApp
        +first_frame_ms() Option~f32~
    }

    class EditorHandle {
        -project : Project
        -history : CommandHistory
        -revision : u64
        -applied_revision : u64
        -applied_snapshot : Project
        +new(project) EditorHandle
        +editor() GraphEditor
        +project() &Project
        +is_pending() bool
        +apply() Result~FlatNetlist~
        +mark_applied() void
        +discard() void
        +open_project(project) void
    }

    class SimHandle {
        -sim : Simulator
        -run_cycles_max : u64
        -frame_budget : u32
        -pending_remaining : Option~u64~
        +new(netlist, config, max, budget) Result~Self~
        +run_cycles(n) Result~StepOutcome~
        +advance_run() Result~StepOutcome~
        +step_cycle() Result~StepOutcome~
        +has_primary_clock() bool
        +time() TimeCursor
    }

    class FrameMeter {
        +observe(elapsed) void
        +ema_ms() f32
        +mean_ms() f32
        +peak_ms() f32
        +dropped() u64
        +frames() u64
        +reset() void
    }

    VeriliteApp --> EditorHandle : "持有"
    VeriliteApp --> SimHandle : "可选持有"
    VeriliteApp --> FrameMeter : "观测帧时间"
```

**图示来源**
- [app.rs:1-200](file://perilite-app/src/app.rs#L1-L200)
- [bridge.rs:1-200](file://perilite-app/src/bridge.rs#L1-L200)

**章节来源**
- [ui/canvas.rs:1-350](file://verilite-app/src/ui/canvas.rs#L1-L350)
- [ui/control.rs:1-200](file://perilite-app/src/ui/control.rs#L1-L200)
- [ui/diag.rs:1-135](file://perilite-app/src/ui/diag.rs#L1-L135)
- [ui/echo.rs:1-251](file://perilite-app/src/ui/echo.rs#L1-L251)
- [ui/graphs.rs:1-174](file://perilite-app/src/ui/graphs.rs#L1-L174)
- [ui/inspector.rs:1-35](file://perilite-app/src/ui/inspector.rs#L1-L35)
- [ui/minimap.rs:1-200](file://perilite-app/src/ui/minimap.rs#L1-L200)
- [ui/palette.rs:1-180](file://perilite-app/src/ui/palette.rs#L1-L180)
- [ui/project.rs:1-123](file://perilite-app/src/ui/project.rs#L1-L123)
- [ui/properties.rs:1-400](file://perilite-app/src/ui/properties.rs#L1-L400)
- [ui/stimulus.rs:1-400](file://perilite-app/src/ui/stimulus.rs#L1-L400)
- [ui/wave.rs:1-250](file://perilite-app/src/ui/wave.rs#L1-L250)
- [ui/keys.rs:1-58](file://perilite-app/src/ui/keys.rs#L1-L58)
- [ui/shortcuts.rs:1-77](file://perilite-app/src/ui/shortcuts.rs#L1-L77)

## 依赖关系分析

`verilite-app` 位于桌面外壳位置，向 `verilite-core`、`verilite-sim`、`verilite-frontend`、`verilite-emit` 单向依赖；内核层不需要知道 eframe、snarl 或 plot 的存在。错误方向相反，`error.rs` 只把 `ApplyError` 向上暴露，其余 UI 面板只读 `DiagnosticSink`，不做内核分支。

```mermaid
graph LR
    App["verilite-app"] --> Core["verilite-core"]
    App --> Sim["verilite-sim"]
    App --> Frontend["verilite-frontend"]
    App --> Emit["verilite-emit"]
    App --> Egui["eframe / egui / egui-snarl / egui_plot"]
    App --> Sys["sysinfo"]
    Core -.-> Emit
    Sim -.-> Core
```

**图示来源**
- [Cargo.toml:1-28](file://perilite-app/Cargo.toml#L1-L28)
- [lib.rs:1-20](file://perilite-app/src/lib.rs#L1-L20)

**章节来源**
- [Cargo.toml:1-28](file://perilite-app/Cargo.toml#L1-L28)
- [lib.rs:1-20](file://perilite-app/src/lib.rs#L1-L20)

## 性能考量

1. **帧预算**：默认 `DEFAULT_FRAME_BUDGET = 256`，`run_cycles(n)` 上限 `DEFAULT_RUN_CYCLES_MAX = 1_000_000`。两者单位一致，可直接比较。
2. **长运行分片**：`run_cycles` 一次请求不被拆分到历史剩余上，重复调用只会替换 `pending_remaining`。`advance_run()` 每帧最多推进 `frame_budget`。
3. **帧时间计量**：`FrameMeter` 用 1ms 指数滑动平均，10ms 以上算掉帧，空闲超过 2 秒降到 10Hz。注意它衡量的是 UI 构建与 tessellation 的 CPU 时间，不含 GPU 呈现。
4. **视口裁剪**：`Canvas::show()` 根据缩放计算世界可视域，只在界内的节点挂载到 `Snarl`，并在 viewer 回调里统计真正渲染的节点数。
5. **迹线上限**：`Wave::MAX_TRACES = 64`，避免波形图随 net 规模线性增长拖垮帧预算。
6. **诊断上限**：`DiagnosticSink` 默认 10,000 条，超出丢弃最旧条目并计数。
7. **进程内存**：`RssSampler` 每个采样周期都会刷新进程表，不应放在高频 UI 分支中。

[本节为通用性能指导，不直接分析特定代码片段，故不提供“章节来源”]

## 故障排查指南

### 渲染后端空白

**症状**：窗口出现但画面空白；日志无图形层信息。

**排查思路**：

1. 确认不是磁盘 IO 阻塞导致的“看起来白屏”，而是首帧已经构建。可在 `app.rs` 的首帧分支中输出 `first_frame_ms`，或直接打印 `FrameMeter::frames()`。
2. 后端顺序是 DX12 优先、Vulkan 回退，没有显式指定 WARP 兜底；若平台缺 DX12/Vulkan runtime，wgpu 底层可能失败。优先试 Windows Release，观察是否有系统级 driver 报告。
3. 检查是否存在多 GPU 场景，尤其是集显优先造成 wgpu 拿到低权限设备。
4. 如果窗口一闪而过，不要怀疑渲染，而是查看 `VERILITE_STARTUP_OUTPUT` 代理输出是否存在——B4 流程会在写入代理 JSON 后主动关闭窗口，正常退出也会如此。
5. 若无头测试只调 `ui()`，GPU 未创建是正常的，应改用 `FrameMeter` 和面板指标验证 CPU 时间。

**章节来源**
- [main.rs:1-33](file://perilite-app/src/main.rs#L1-L33)
- [app.rs:200-432](file://perilite-app/src/app.rs#L200-L432)

### 中文显示乱码或变方块

**症状**：菜单、属性、波形、诊断等处出现方块或问号。

**排查思路**：

1. 确认 `main` 已进入 `fonts::install(&cc.egui_ctx)`。
2. 字体源来自 `assets/fonts/NotoSansSC-Regular.ttf`。打包产物若缺失该文件或 `include_bytes!` 相对路径不生效，`FontDefinitions::font_data` 会是空的。
3. 确认字体注册到了 `Proportional` 与 `Monospace` 两个族，只插到 OneOf 中的某个族会让等宽控件依然缺字。
4. `cargo test` 中自带 `bundled_font_covers_chinese_ui_text`，可以复测 `ctx.has_glyphs` 是否能找到“打开工程保存工程导出”。
5. 如果仅是少量字形缺失，属于字体字库粒度问题，不是编码错误——文件仍以 UTF-8 读写，诊断面板的消息本身是 UTF-8 字节流。

**章节来源**
- [main.rs:25-33](file://perilite-app/src/main.rs#L25-L33)
- [fonts.rs:1-41](file://perilite-app/src/fonts.rs#L1-L41)

### 启动时延过长

**症状**：双击快捷方式后好几秒才出第一个界面。

**排查思路**：

1. `main` 第一步就是 `mark_startup()`，所以从进程创建到这一行的时间不计入 UI 首帧。
2. 真正报告的是 `first_frame_ms`，即从 `startup::started_at()` 到第一帧 UI 构建完成的时间。
3. 冷启动不加载上一次项目，空工程只插入根图 `top` 并设 `root = 0`，首次构建路径很短。
4. 如果确实慢，逐层看：窗口创建和 wgpu 探测、JSON/工程文件读取、Verilog 导入、网络表降级、网表 rebuild 到仿真器、第一次完整网格化和 tessellation。
5. `B4 main_to_first_ui_cpu_proxy` 通过环境变量只要求“代理 within budget”，并不证明窗口已被呈现，硬件验收仍需人工复核物理窗口时间。
6. `FrameMeter` 不反映这个区间，因为它从 `ui()` 内部起表；若只需 CPU 框架稳定性，改用 `first_frame_ms` 或单独计时器。

**章节来源**
- [startup.rs:1-12](file://perilite-app/src/startup.rs#L1-L12)
- [app.rs:120-200](file://perilite-app/src/app.rs#L120-L200)
- [app.rs:330-432](file://perilite-app/src/app.rs#L330-L432)

### B4 物理双击手势不可测

**症状**：自动化脚本报“无法测量双击进入子图”或手势置信度不足。

**排查思路**：

1. 双击进入的目标不是普通按钮，而是画布 viewer 内部 hit-test 得到的节点 ID；输入状态保存在 `Canvas::press` 和 `last_press` 里，释放帧再判间隔。
2. 换图会清空 `press`、`last_press` 和 `group`，因此双击的两次按下必须落在同一张图、同一个节点上。
3. 如果测试通过 `Nav::bar` 或直接赋 `current_graph` 跳图，就不会触发 `pending_enter`，属于另一条导航通道。
4. 双击判定依赖 egui 帧节奏和坐标精度，纯按键注入很难模拟真实间隔；若需回归，应使用受控的 `egui::RawInput`，按“按下—微小间隔—再次按下—释放”的顺序构造事件，并保持画布面积与缩放状态一致。
5. 验收口径建议拆成两步：A 用 API 断言双击事件到达 `take_enter()`；B 物理人机确认双击后的图已切换。不要在自动化里硬编像素容忍度。

**章节来源**
- [ui/canvas.rs:1-350](file://perilite-app/src/ui/canvas.rs#L1-L350)
- [app.rs:280-340](file://perilite-app/src/app.rs#L280-L340)

## 结论

`verilite-app` 的职责边界很清晰：`main.rs` 只负责进程外壳与渲染后端策略；`app.rs` 聚合面板、度量帧时间和首帧耗时；`bridge.rs` 把 `GraphEditor`、`CommandHistory`、`Revision`、`Simulator` 包装成安全的 GUI 通道，并统一把内核错误映射为诊断；各 `ui/*` 面板只表达“用户想做什么”，真正合法性交给 core。

设计上最值得注意的三条约束是：

1. 编辑期与应用态分离：`apply` 只降级，`mark_applied` 才算应用；失败不清 `pending`，`discard` 回到上一次的 applied snapshot。
2. 仿真运行可暂停、可续跑、每帧有限额：`pending_remaining` 由 `run_cycles` 决定，`advance_run` 只负责分片推进，不拥有取消权。
3. 所有 IO 失败、解析失败、内核拒绝都必须写入 `DiagnosticSink`，不冒泡到上层自行弹窗。

日常排障应优先看底部诊断区的严重级分段、`First frame` 与 `frame EMA/peak/dropped`，其次检查渲染后端、字体资源和 `VERILITE_STARTUP_OUTPUT`。对于需要稳定断言的动作，尽量通过 `lib.rs` 公开的应用状态和方法，而不是直接构造 eframe 帧对象。