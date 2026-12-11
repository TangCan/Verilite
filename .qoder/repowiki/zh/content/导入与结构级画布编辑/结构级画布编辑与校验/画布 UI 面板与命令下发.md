# 画布 UI 面板与命令下发

<cite>
**本文档引用的文件**
- [app.rs](file://verilite-app/src/app.rs)
- [bridge.rs](file://verilite-app/src/bridge.rs)
- [canvas.rs](file://verilite-app/src/ui/canvas.rs)
- [palette.rs](file://verilite-app/src/ui/palette.rs)
- [minimap.rs](file://verilite-app/src/ui/minimap.rs)
- [properties.rs](file://verilite-app/src/ui/properties.rs)
- [project.rs](file://verilite-app/src/ui/project.rs)
</cite>

## 目录
1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能注意事项](#性能注意事项)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)

## 简介

本文档聚焦于 `verilite-app` 中「UI 面板 → 内核命令」的完整链路：用户在画布、调色板、属性面板上的操作，如何被转换为对 `GraphEditor` 的命令（增删节点、连线、移动位置），再经 `EditorHandle` 这个**唯一通道**同步或异步下传，最终驱动仿真句柄 `SimHandle`。

文档覆盖以下方面：
- `VeriliteApp` 的面板聚合结构与 `EditorHandle` 生命周期绑定方式；
- `ui/canvas.rs` 的鼠标拖拽碰撞判断、平移缩放、多选框绘制、复制粘贴、子图导航与 minimap 联动；
- `ui/palette.rs` 拖拽新建节点的调用链；
- `ui/minimap.rs` 缩略图渲染数据源与点击跳转映射；
- `ui/properties.rs` 选中节点参数的实时回写与双向绑定；
- `ui/project.rs` 工程文件的打开/保存入口；
- `bridge.rs` 的核心契约：`EditorHandle`、`SimHandle`、`run_cycles` 上限与分片续跑。

## 项目结构

`verilite-app` 采用按功能域组织的方式：顶层模块承载应用状态（`app.rs`）与 GUI/内核桥接（`bridge.rs`），`src/ui/` 下每个文件对应一个 egui 面板，所有面板通过可变借用 `EditorHandle` 向内核下发命令，通过 `Option<&SimHandle>` 读取已应用网表的仿真值。

```mermaid
graph TB
    subgraph "应用层"
        App["VeriliteApp<br/>面板聚合"]
    end

    subgraph "UI 面板层"
        Canvas["Canvas<br/>画布"]
        Palette["Palette<br/>调色板"]
        Minimap["Minimap<br/>缩略图"]
        Props["Properties<br/>属性面板"]
        Project["Project<br/>工程栏"]
    end

    subgraph "桥接层"
        EH["EditorHandle<br/>命令批"]
        SH["SimHandle<br/>仿真步进"]
    end

    subgraph "内核层"
        GE["GraphEditor<br/>变更与撤销栈"]
        Proj["Project<br/>图/节点/端口"]
        Sim["Simulator<br/>执行器"]
    end

    App --> Canvas
    App --> Props
    App --> Project
    Canvas --> Palette
    Canvas --> Minimap
    Canvas --> EH
    Props --> EH
    Project --> EH
    Palette --> Canvas
    EH --> GE
    EH --> Proj
    EH --> SH
    SH --> Sim
```

**图表来源**
- [app.rs:1-200](file://verilite-app/src/app.rs#L1-L200)
- [canvas.rs:1-200](file://verilite-app/src/ui/canvas.rs#L1-L200)
- [bridge.rs:1-200](file://verilite-app/src/bridge.rs#L1-L200)

**本节来源**
- [app.rs:1-200](file://verilite-app/src/app.rs#L1-L200)

## 核心组件

### VeriliteApp 面板聚合结构

`VeriliteApp` 是所有 egui 窗口的根，字段即各面板实例，通过 `egui::Panel::*` 布局：

| 字段 | 类型 | 职责 |
| --- | --- | --- |
| `editor` | `EditorHandle` | 唯一内核命令通道，持有 `Project` 与撤销历史 |
| `sim` | `Option<SimHandle>` | 已应用网表的仿真句柄，`None` 表示尚未应用或工程已切换 |
| `sink` | `DiagnosticSink` | 面板诊断队列，每帧取走汇入诊断面板 |
| `diag` | `Diag` | 诊断输出面板 |
| `canvas` | `Canvas` | 主视图画布 |
| `control` | `Control` | 控制栏（运行/暂停/步进/重设） |
| `wave` | `Wave` | 波形面板 |
| `properties` | `Properties` | 右侧属性面板 |
| `graphs` | `Graphs` | 图层级与多视图面板 |
| `stimulus` | `Stimulus` | 激励向量面板 |
| `paths` | `project::Paths` | 顶栏三个路径框（工程 / Verilog / Verilog 导出） |
| `inspector` | `Inspector` | 右栏当前页签 |
| `current_graph` | `GraphId` | 当前活动图 ID |
| `nav` | `Nav` | 层次导航链（面包屑 + 双击进入） |
| `frames` | `FrameMeter` | 帧时间计量（EMA / 峰值 / 掉帧计数） |

生命周期关键点：
- `new()` 用 `empty_project()` 构造初始空工程（冷启动不加载上次项目），并插入一个根图 `top`。
- `ui()` 每帧先读输入时间与事件，更新 `last_input_at`；若按下 F9 则重置 `FrameMeter`。
- 每帧调用 `shortcuts::handle(ui.ctx(), &mut self.editor)`，把快捷键（撤销/重做等）直接作用到 `EditorHandle`。
- 每帧对齐导航链：`self.nav.sync(self.current_graph)`。
- 菜单面板内部调用 `project::show(...)`，传入各面板的可变引用以便换工程时一起复位。

**本节来源**
- [app.rs:1-200](file://verilite-app/src/app.rs#L1-L200)

### EditorHandle：命令批与快照机制

`EditorHandle` 是 GUI 与内核之间的唯一通道，其关键字段与设计契约如下：

| 字段 | 含义 |
| --- | --- |
| `project` | 当前工作工程（可能含未应用编辑） |
| `history` | `CommandHistory`，深度 100（满足连撤 100 步验收） |
| `revision` | 修改后自增的版本号 |
| `applied_revision` | 上次成功应用时的版本号 |
| `applied_snapshot` | 成功应用时的 `Project` 克隆，用于 `discard()` 回滚 |
| `diagnostics` | 编辑期暂存诊断，逐帧由 `take_diagnostics()` 取走 |

核心契约：

1. **编辑器访问**：`editor()` 返回 `GraphEditor`，在 `Project`、`history`、`revision`、`diagnostics` 之上创建可编辑视图，任何 `add_node/connect/move_node/disconnect` 都会写回 `project` 与撤销栈，同时递增 `revision`。
2. **降级不提交**：`apply()` 只把 `Project` 降级为 `FlatNetlist`，不改变 `applied_revision`。这是为了让“状态延续失败”时仍能保留 pending 与旧快照。
3. **提交**：`mark_applied()` 才真正保存快照并把 `applied_revision` 追平 `revision`。
4. **撤销**：`discard()` 恢复快照 + 清 history + 复位 revision + 清 diagnostics。
5. **换工程**：`open_project(project)` 归零 revision 与 applied_revision、清空诊断、重建历史，并把快照锚到新工程——保证第一次 `discard()` 不会清掉已加载的工程。

`is_pending()` 以 `revision != applied_revision` 判定；`revision()` / `applied_revision()` 供界面显示。

**本节来源**
- [bridge.rs:1-200](file://verilite-app/src/bridge.rs#L1-L200)

### SimHandle：分片续跑与准入上限

`SimHandle` 封装 `verilite_sim::Simulator`，暴露的接口按**步**计量：有主时钟一步 = 一个周期（`step_cycle`），无主时钟一步 = 一个 delta（`step_delta`）。

| 成员 | 默认值 | 说明 |
| --- | --- | --- |
| `run_cycles_max` | `DEFAULT_RUN_CYCLES_MAX` = 1,000,000 | 单次 `run_cycles(n)` 的准入上限（FR-GUI-09） |
| `frame_budget` | `DEFAULT_FRAME_BUDGET` = 256 | 单帧预算步数 |
| `pending_remaining` | `None` | 分片续跑的剩余步数，`None` 表示没有进行中的运行 |

- `with_defaults(netlist)`：控制栏「应用修改」在无句柄时的入口，统一使用默认配置，避免 `SimConfig` 与两条上限外泄到 UI。
- `run_cycles(n)`：**准入先于任何推进**。若 `n > run_cycles_max` 直接报错且不改动 `pending_remaining`，这样既不做钳制（否则 GUI 显示的 N 会与实际不一致），也不打断已经在跑的分片。当 `n == 0` 时清空 `pending_remaining` 并返回空 outcome。非 0 时用 `Some(n)` 覆盖上一次的剩余，随后调用 `advance_run()`。
- `advance_run()`：每帧调一次，推进 `min(frame_budget, remaining)` 步；`remaining - steps == 0` 时置为 `None`，否则保留剩余。
- `StepError::DeltaLimitExceeded` 等错误会置 `pending_remaining = None` 终止本次运行，但**已推进步与网表状态保留**（§6.6、§9.4）。

**本节来源**
- [bridge.rs:1-200](file://verilite-app/src/bridge.rs#L1-L200)
- [bridge.rs:200-500](file://verilite-app/src/bridge.rs#L200-L500)

## 架构总览

下图展示一次典型「从调色板拖入节点」的完整时序，包括命令批量下传与标记流程。

```mermaid
sequenceDiagram
    participant U as "用户"
    participant P as "Palette(show)"
    participant C as "Canvas.show()"
    participant D as "accept_palette_drop()"
    participant E as "EditorHandle"
    participant H as "GraphEditor"
    participant M as "mark_applied"

    U->>P: 拖拽按钮
    P->>P: set_drag_payload(PaletteItem)
    U->>D: 释放到画布区域
    D->>D: world_at(screen) 换算世界坐标
    D->>E: editor().add_node(graph, kind, name, params)
    E->>H: add_node(...)
    H-->>E: Ok(id)
    D->>E: editor().move_node(graph, id, [x,y])
    E->>H: move_node(...)
    H-->>E: Ok
    D->>D: selected = Some(id)
    Note over E,H: 此时 revision++，is_pending() = true
    U->>M: 点击「应用修改」
    M->>E: apply() → FlatNetlist
    E->>E: mark_applied()
    E->>E: applied_snapshot = project.clone()<br/>applied_revision = revision
```

**图表来源**
- [palette.rs:140-180](file://verilite-app/src/ui/palette.rs#L140-L180)
- [canvas.rs:300-420](file://verilite-app/src/ui/canvas.rs#L300-L420)
- [bridge.rs:60-180](file://verilite-app/src/bridge.rs#L60-L180)

## 详细组件分析

### Canvas：画布交互核心

`Canvas` 是 `CircuitGraph` 与 `egui-snarl` 的双向同步枢纽，维护两套索引：`HashMap<NodeId, SnarlNodeId>` 把内核节点映射到 snarl 节点，并缓存上一帧的世界矩形集合 `node_rects` 用于命中测试。

#### 关键状态字段

| 字段 | 用途 |
| --- | --- |
| `shown_graph` | 上一次渲染的图，变化时重建 snarl 索引 |
| `selected` | 单选节点 ID |
| `group` | Shift+点击成组选中的节点列表 |
| `transform` | viewer 回调内捕获的 `(scale, translation)` |
| `node_rects` | 上一帧各节点的世界矩形，供命中测试 |
| `press` | 本帧按下时的屏幕位置与命中节点，留到释放帧判定点击 |
| `pending_moves` | 拖拽途中暂存的节点位置，松手那帧一次性写回内核 |
| `focus` | 波形聚焦用的 net ID |
| `echo_rects` | 本帧连线取值片的 `(net, Rect)`，既是观测口径也是命中靶子 |
| `conflicts` | 本帧判定的多驱动冲突端口集合 |
| `minimap` | 缩略图视图状态 |
| `pending_enter` | 双击进入子图的意图（取走即清） |
| `epoch` | 工程代际，用于隔离各工程的视口存储键 |

#### 鼠标拖拽识别（像素碰撞）

点击判定的核心逻辑在 `detect_click_selection`：

1. 限定只认画布区域内的按下，其它面板（属性面板等）的点击不得取消画布选中。
2. 按下帧记录 `(pos, hit)` 到 `press`，并计算双击：命中同一个节点且间隔小于 `DOUBLE_CLICK_WINDOW = 0.3` 秒，若是 Submodule 实例则生成 `pending_enter`。
3. 释放帧判断位移是否超过 `4.0 / scale` 像素，超过视作拖拽而非点击。
4. 连线片优先命中：落到连线返回值就只切波形聚焦，不清选中；落到空白处则取消选中。
5. Shift+点击增减成组、不动单选。

命中测试使用 `hit_test_node`，**反向遍历** `node_rects`（因为后收集者在上）找第一个包含世界点的矩形。`world_at(screen)` 通过当前变换 `(scale, translation)` 把屏幕点反算为世界点。

注意：`minimap.contains(pos)` 命中时会提前清空 `press` 与 `last_press`，避免缩略图点击误触发双击进入。

#### 多选框与复制粘贴

多选（Shift+点击逐个加入）的结果在 `group()` 暴露，`selected_set()` 优先返回 `group`，为空时才回退 `selected`。删除节点时 `sync_from_core` 中会 `retain` 过滤掉野 ID，确保成组只含真实存在的节点。

复制/粘贴的选中集保存/粘贴流程：选择状态集中在 `selected` 与 `group` 两个字段，删除节点时自动清理野 ID；属性面板单独管理 `selected`，成组不参与属性编辑（见 `ui::properties` 设计约定）。

#### 平移缩放与 LOD

`SnarlStyle` 设置 `min_scale = 0.1`、`max_scale = 4.0`（满足需求 scale ≥ 1.2 可达且有余量）。LOD 三档阈值固定为 0.4 / 1.2：

| LOD | scale 范围 | 行为 |
| --- | --- | --- |
| Far | < 0.4 | 端口名清空、仅轮廓+信号色 |
| Mid | 0.4 ~ 1.2 | 绘制端口名 |
| Near | ≥ 1.2 | 绘制节点体内容 |

#### 子图导航（进入/返回）

双击进入子图的处理要点：
- 双击意图**只在按下帧计算**，而不是释放帧——这样「第二击后拖出节点」也算成进入，符合 FR-GUI-12。
- 不使用 egui 的 `button_double_clicked`，因为它按屏幕位移累计点击数，不关心命中的是不是同一节点；而「双击进入」判的是实例节点本身。
- 目标必须是 Submodule 实例且 `project.graphs` 中存在该子图，否则返回 `None`，宁可什么都不做也不切到空图。
- `take_enter()` 取走即清，由调用方（app）改 `current_graph`。

#### Minimap 视口联动

`show()` 的最后阶段：
- `snarl.show(&mut viewer, ...)` 返回 `viewport_world` 与 `viewport_screen`，写入 `minimap.set_viewport(world, screen)`。
- `minimap.observe(&viewer.observed_sizes)` 累积节点世界尺寸，作为缩略图中矩形尺寸的来源。
- 下次绘制时 `jump_to` 由 `minimap.take_jump()` 提供，`Viewer::current_transform` 用它把画布的 `TSTransform.translation` 校准到缩略图点击位置，实现「点击跳转 → 画布平移」。

**本节来源**
- [canvas.rs:1-200](file://verilite-app/src/ui/canvas.rs#L1-L200)
- [canvas.rs:300-420](file://verilite-app/src/ui/canvas.rs#L300-L420)
- [canvas.rs:500-900](file://verilite-app/src/ui/canvas.rs#L500-L900)

### Palette：调色板拖拽新建节点

`palette.rs` 定义了三类节点清单：
- `P0_KINDS`：20 种核心节点；
- `P1_KINDS`：9 种 P1 运算（不计入 §7.9 的「20 种」口径）；
- `BEHAVIOR_KINDS`：BRAM / DSP 两种行为节点。

`kinds_for(project, graph)` 在 root 图额外过滤掉 `Clock/Reset/Enable`（FR-CG-15），因此 root 31 项、子图 28 项。

`default_params(kind)` 为每种 `NodeKind` 构造使 `add_node` 端口自洽的参数：`Input/Output` → `PrimitiveParams::Boundary { port_kind: Data }`；`Const` → `LogicVec::filled(1, Zero)`；`Lut` → n_inputs=2 且长度为 4 的表；`Dff` → Posedge / None / init=None；`Slice` → msb=lsb=0；`Concat` → `[1,1]`；`Resize` → target_width=1 / ZeroExtend；`Bram/Dsp` 分别给 depth=16,width=8 与 width=8。

`fresh_name(project, graph, kind)` 生成 `<kind 小写>_<n>` 形式且不重复。

`show()` 的关键实现：每个 `Button` 必须显式 `.sense(egui::Sense::click_and_drag())`——默认 button 只有 click sense，不足以触发 egui 的拖拽载荷；dragging 时把光标设为 `Grab`；最后 `response.dnd_set_drag_payload(PaletteItem(kind))`。

完整调用链总结：

```mermaid
flowchart TD
    A["user drag on palette button"] --> B["dnd_set_drag_payload(PaletteItem)"]
    B --> C{"release inside canvas?"}
    C -->|No| X["no-op, next frame click detection runs"]
    C -->|Yes| D["accept_palette_drop()"]
    D --> E["world_at(screen) 换算世界坐标"]
    E --> F{"Submodule? 找到目标图"}
    F -->|否| G["fresh_name + default_params"]
    F -->|是| G
    G --> H["editor.editor().add_node(...)"]
    H --> I{"Ok(id)?"}
    I -->|否| J["返回 true 但不选中"]
    I -->|是| K["editor.editor().move_node(...)"]
    K --> L["selected = Some(id)"]
    L --> M["write_back 提交 MoveNode 命令"]
```

**图表来源**
- [palette.rs:1-180](file://verilite-app/src/ui/palette.rs#L1-L180)
- [canvas.rs:300-420](file://verilite-app/src/ui/canvas.rs#L300-L420)

**本节来源**
- [palette.rs:1-180](file://verilite-app/src/ui/palette.rs#L1-L180)

### Minimap：缩略图渲染与点击跳转

`Minimap` 的状态与数据流：

| 字段 | 含义 |
| --- | --- |
| `node_sizes` | `HashMap<NodeId, Vec2>`，按帧取 max 的尺寸缓存 |
| `viewport` | 上一帧的世界视口 |
| `viewport_screen` | 上一帧对应的屏幕视口 |
| `panel` | 缩略图面板的屏幕矩形 |
| `nodes` | 本帧节点世界矩形列表 |
| `wires` | 连线数量 |
| `viewport_rect` | 可视窗口世界矩形 |
| `pending_center` | 待跳转的中心点 |

数据源采集：
- `observe(sizes)` 接收 `Viewer::final_node_rect` 收集的 `(NodeId, Vec2)` 尺寸；只接受有限且为正的尺寸，并用 `or_insert(...).max(...)` 随画面刷新扩大尺寸。
- `set_viewport(world, screen)` 仅当两者都是有限正矩形时保留。

点击跳转映射：
- `Mapping::screen_to_world(point)` 把缩略图内点反查为画布世界坐标；
- `take_jump()` 吐出 `(pending_center, viewport_screen)`，被 `Canvas::show()` 消费；
- `Viewer::current_transform` 在 `TSTransform` 上改写 translation，令 `to_global.translation = screen.center().to_vec2() - center.to_vec2() * scaling`，从而实现点击跳转到正确的世界位置。

边界处理：`panel_rect` 要求最终尺寸至少 96×92；`finite_rect` 拒绝含 NaN/Inf 的矩形；首帧没有变换时全量挂载以避免 snarl auto-fit 只看到被裁剪的局部。

**本节来源**
- [minimap.rs:1-200](file://verilite-app/src/ui/minimap.rs#L1-L200)

### Properties：属性面板的双向绑定

`properties.rs` 的设计目标是**草稿式**：egui 字符串只承担「输入载体」，`Draft::to_params` 只做语法解析，语义非法值交给 core 校验（例如 `DffParamsInvalid` / `LutXTableUnsupported` / `WidthMismatch` / `ParamInvalid`）。

`Fields` 枚举描述可按 `NodeKind` 分化的可编辑字段，覆盖 `None / Const / Lut / Dff / Boundary / Slice / Concat / Resize / Bram / Dsp`。`Draft::from_node(node)` 把 `Node` 参数**格式化**为 egui 控件能消费的文本（位串反转 MSB 在前、LUT 真值表展开、Concat 位宽以逗号连接等），`Draft::to_params` 再**解析**回 `PrimitiveParams`。

`Properties` 的结构体持 `editing: Option<(GraphId, NodeId)>` 与 `draft: Option<Draft>`：
- `show()` 中用 `(graph, id)` 作 key，当 key 变化或 draft 为空时才重新构造 `Draft`，这保证了**跨图/换节点时不残留旧字段草稿**。
- 名称与字段全部写在 `ScrollArea` 里；名称行直接 mutate `draft.name`。
- 「应用」按钮调用 `apply(editor, sink, graph, id, &draft)`：先 `to_params()`，解析错就地推 `ParamInvalid` 诊断并 return；成功则 `editor.editor().update_node(graph, id, &draft.name, params)`，随后把编辑诊断取走并入 Sink。

注意：`apply()` 本身**不调用 `mark_applied()`**。它是普通编辑命令，撤销栈会自动吞掉 `update_node`，`is_pending()` 自然保持 `true`，直到用户点击控制栏的「应用修改」才会真正提交。这是「属性面板即时生效 vs 全局提交」的分离：属性面板只改模型状态，是否应用到网表由上层决定。

**本节来源**
- [properties.rs:1-200](file://verilite-app/src/ui/properties.rs#L1-L200)
- [properties.rs:200-513](file://verilite-app/src/ui/properties.rs#L200-L513)

### Project：工程栏入口

`project.rs` 的 `Paths` 持有三个可见路径字符串：`project`、`verilog`、`verilog_export`。`show()` 渲染三个 `TextEdit` 与对应按钮：

| 按钮 | 行为 |
| --- | --- |
| 保存工程 | `bridge::save_project_file(editor.project(), &paths.project, sink)` |
| 打开工程 | `bridge::load_project_file(&paths.project, &loaded)`，成功后 `sink.clear()` 再填入新诊断，然后 `open(...)` |
| 导入 Verilog | `bridge::import_verilog_file(&paths.verilog, &loaded)`，成功后同样 `open(...)` |
| 导出 Verilog | `bridge::export_verilog_file(editor.project(), *current_graph, &paths.verilog_export, sink)` |

失败的打开/导入**原样追加诊断到原有 Sink**，不丢弃已有信息；成功的打开/导入会 `sink.clear()` 后再填入新工程的诊断。

`open(p, editor, sim, canvas, current_graph, stimulus, graphs)` 的职责：
- `let root = p.root;`
- `editor.open_project(p)` — 换入新工程、归零 revision/history；
- `*sim = None` — 旧网表失效；
- `canvas.reset_view()` — 递增 epoch 并清空 snarl 索引与视口；
- `stimulus.forget_project()`、`graphs.forget_project()` — 清除工程专属视图状态；
- `*current_graph = root` — 回到新工程根图。

设计注释明确指出：需求与设计都未规定对话框选路，阶段 0 先把路径做成**显式输入**，成败一律出诊断，不在 UI 侧造文件策略。

**本节来源**
- [project.rs:1-123](file://verilite-app/src/ui/project.rs#L1-L123)

### Bridge：核心契约与命令时机

`bridge.rs` 对外暴露的两个核心句柄构成 GUI/内核的唯一通道：

1. **`EditorHandle`** —— 命令批与撤销。`editor()` 返回的 `GraphEditor` 会同时写 `Project`（可编辑视图）、`CommandHistory`（撤销栈）以及 `diagnostics`（暂存诊断）。`apply()` 只做降级，`mark_applied()` 才更新快照与 applied_revision。
2. **`SimHandle`** —— 仿真步进与分片。`run_cycles(n)` 准入上限 1,000,000，`advance_run()` 每帧推进 `min(frame_budget, remaining)` 步。

命令批量下传的同步与异步时机：

| 操作 | 同步还是异步 | 时机 |
| --- | --- | --- |
| 节点增删/连线/断开 | **同步** | 发生在面板的某个 egui widget 事件回调内（如 `accept_palette_drop`、`write_back`、`properties::apply`） |
| 节点位置迁移 | **合并为一次提交** | `write_back()` 用 `pending_moves` 暂存，仅在 `dragging == false` 的松手帧统一 `drain()` 后一次 `move_node` |
| 连线拓扑增量修正 | **同步** | `write_back()` 对比 `desired_wires` 与 `snarl.wires()`，逐项 connect/disconnect |
| 波形回显 / 信号查询 | **同步** | 通过 `&SimHandle` 只读指针访问 `query_signal`，不占用编辑器可变借用 |
| 仿真步进 | **跨帧异步** | `run_cycles` 分片 + `advance_run` 逐帧续跑，挂起状态由 `pending_remaining` 表达 |

重要细节：
- 拖动时位置**逐帧不改写内核**，只用 `pending_moves` 暂存——因为逐帧写回会让一次拖拽吃掉几十层撤销栈，Ctrl+Z 就会退化成「撤销 1/20 次拖拽」。
- 内核没有记录位置的节点按默认 `[0,0]` 比较，避免为新建节点凭空产生一条 `MoveNode` 命令。
- 断开的连线通过**反查**：遍历 `project.graphs[&graph].wires`，用 `pin_ids` 查到 snarl 下的引脚序号，确认目标仍在 wanted 中却不在 actual 中，再调用 `disconnect`。
- 连接线两端 pin 序号需要借助 `pin_ids` 在 `g.nodes[node].ports` 中按方向筛选排序后 `position` 得到，因为 snarl 的 input/output 槽位就是端口在该方向内的下标。

**本节来源**
- [bridge.rs:1-200](file://verilite-app/src/bridge.rs#L1-L200)
- [bridge.rs:200-500](file://verilite-app/src/bridge.rs#L200-L500)
- [bridge.rs:500-800](file://verilite-app/src/bridge.rs#L500-L800)
- [canvas.rs:500-900](file://verilite-app/src/ui/canvas.rs#L500-L900)

## 依赖关系分析

`EditorHandle` 是唯一面向内核的依赖入口，面板层对它形成单向依赖；仿真句柄只读接入，避免 UI 直接依赖 `verilite_sim`。

```mermaid
graph LR
    App["VeriliteApp"] --> EH["EditorHandle"]
    Canvas["Canvas"] --> EH
    Canvas --> SH["SimHandle"]
    Palette["Palette"] -.-> Canvas
    Properties["Properties"] --> EH
    Project["ProjectBar"] --> EH
    EH --> GE["GraphEditor"]
    EH --> Proj["Project"]
    EH --> Hist["CommandHistory"]
    EH --> Diag["diagnostics"]
    SH --> Sim["Simulator"]
    SH --> Config["SimConfig"]
```

**图表来源**
- [app.rs:1-200](file://verilite-app/src/app.rs#L1-L200)
- [bridge.rs:1-200](file://verilite-app/src/bridge.rs#L1-L200)

**本节来源**
- [app.rs:1-200](file://verilite-app/src/app.rs#L1-L200)
- [bridge.rs:1-200](file://verilite-app/src/bridge.rs#L1-L200)

## 性能注意事项

- **视口裁剪**：`snarl` 不做节点级裁剪，因此 `visible_world()` 配合 `mount_set()` 由画布自己控制挂载集合。首帧无变换时全量挂载，以保证 auto-fit 能找到内容。
- **LOD 三档**：Far 档不画端口名、`show_body` 返回假值从而跳过 body，减少每节点体内容的构建。
- **渲染计数**：`Viewer::node_frame` 里 `rendered += 1`，`show()` 末尾记录到 `self.rendered`，`rendered_node_count()` 可验证「真正进入 viewer 回调的节点数等于挂载集合」，从而证明视口裁剪代价没有回流到未挂载节点。
- **连接顺序稳定**：`draw_echo_chips` 中对 `wires.values().collect()` 后排序（`(from.0, from.1, to.0)`），因为 `HashMap` 迭代顺序每帧变，稳定顺序才能让命中测试、叠层内容与 `echo_chip_count` 保持一致。
- **每帧重算冲突集合**：`conflicts` 不缓存到编辑动作上，而是每次 show 从当前图重算 `validate::multi_driven_ports(g)`，保证高亮与诊断面板的 MultiDriver Warning 同轨、不会漂移。
- **Idle 降频**：`app.rs` 中 `last_input_at` 连续 2s 无输入会把重绘降到 10Hz（`IDLE_REDRAW_MS = 100`），由框架层的 `last_input_at` 配合 `FrameMeter` 驱动。

## 故障排查指南

### 拖拽无响应（未命中端口）

现象：从调色板拖到画布上，但没有节点出现。

排查步骤：
1. 确认释放点落在画布区域内：`accept_palette_drop` 用 `rect.contains(pos)` 检查 `ui.max_rect()`，超出立即返回 `false`。
2. 确认没落在缩略图上：`self.minimap.contains(pos)` 命中时会提前 `return false`。
3. 确认确实收到了 Payload：`egui::DragAndDrop::take_payload::<PaletteItem>(ui.ctx())` 返回 `None` 时同样 `return false`。
4. Submodule 分支若无可用目标图会直接 `return true`（不抛错），此时拖拽被消费但也不建节点，需检查是否存在其他图。
5. `palette::default_params` 生成的参数若与目标 `NodeKind` 不匹配，`add_node` 可能返回 Err，此时代码路径会走到 `if let Ok(id)` 之外，导致未被选中——需对照 `palette.rs` 的 `default_params` 分支核对。

相关代码路径参考：[canvas.rs:320-420](file://verilite-app/src/ui/canvas.rs#L320-L420)、[palette.rs:1-180](file://verilite-app/src/ui/palette.rs#L1-L180)

### 多选框闪烁（帧内多次请求重绘）

现象：在画布内按住拖拽时出现异常闪烁或抖动。

原因分析：
- egui 的 label 默认开启 selectable，其拖拽选区会吞掉 snarl 的节点拖动（已在 `Canvas::show` 中通过 `ui.style_mut().interaction.selectable_labels = false` 关闭）。
- 如果某面板或自定义 widget 触发了 `request_repaint()`，可能导致同一帧重绘两次，使视觉抖动。
- 注意 `note: press` 跨帧保存，如果 `minimap` 里的点击误触发 `press = None`，松开时会被当成无效点击。

排查建议：
- 检查是否在 `draw_echo_chips` 以外的地方调用了 `request_repaint`。
- 确认缩略图点击是否意外清掉了 `press` 与 `last_press`（`detect_click_selection` 开头的第一条命中分支）。

相关代码路径参考：[canvas.rs:380-500](file://verilite-app/src/ui/canvas.rs#L380-L500)、[canvas.rs:500-600](file://verilite-app/src/ui/canvas.rs#L500-L600)

### 属性面板不刷新（未调用 mark_applied）

现象：在属性面板改完名称/参数并点「应用」，但仿真回显/网表没有更新。

原因：`properties::apply()` **只调用 `update_node`，不会调用 `mark_applied()`**。这是预期设计：属性面板只改变模型状态，是否应用到网表由上层决定是否提交。

正确做法：
- 若希望新值参与仿真，需点击控制栏的「应用修改」，它才会走 `bridge::save_project_file` 前置的 `EditorHandle::apply()` + `mark_applied()` 路径，更新 `applied_snapshot` 并让 `sim.rebuild` 有机会拿到新网表。
- 若想撤销属性修改，可用 Ctrl+Z（经过 `shortcuts::handle` 转给 `EditorHandle`），因为 `update_node` 已被记入 `CommandHistory`。

相关代码路径参考：[properties.rs:440-513](file://verilite-app/src/ui/properties.rs#L440-L513)、[bridge.rs:60-180](file://verilite-app/src/bridge.rs#L60-L180)

### Minimap 与画布坐标偏移

现象：点击缩略图后，画布平移到了错误的位置。

排查：
1. `Mapping::new` 要求 `world` 与 `screen` 都是有限正矩形，任一不符合（NaN/Inf/负面积）返回 `None`，此时 `set_viewport` 不保留旧视图。
2. `show()` 只有在 `viewer.viewport_world` 与 `viewer.viewport_screen` 都非空时才会 `set_viewport`；`take_jump()` 要求 `pending_center` 和 `viewport_screen` 都存在，任一缺失都返回 `None` 被忽略。
3. `current_transform` 用 `screen.center().to_vec2() - center.to_vec2() * scaling` 校正 translation——若 scaling 为 0 或 `center` 为 NaN，会得到异常平移。
4. `first_frame` 无变换时，`visible_world` 返回 `None`，此时 `mount_set` 全量挂载，保证 auto-fit 能工作。

相关代码路径参考：[minimap.rs:1-200](file://verilite-app/src/ui/minimap.rs#L1-L200)、[canvas.rs:380-420](file://verilite-app/src/ui/canvas.rs#L380-L420)

### run_cycles 超限

现象：点击「运行 N」提示超限。

原因：`SimHandle::run_cycles` 对 `n > run_cycles_max`（默认 1,000,000）**直接报错且不修改 `pending_remaining`**——这是刻意的，不做钳制是为了让 GUI 显示的 N 与实际推进步数一致，也不会打断已在进行的分片续跑。

解决：减小 N，或检查是否有正在运行的任务（`pending_remaining.is_some()` 时表示暂停中，需要先清剩余）。

相关代码路径参考：[bridge.rs:100-200](file://verilite-app/src/bridge.rs#L100-L200)

## 结论

`verilite-app` 的画布 UI 体系围绕三条主线组织：

1. **命令下行链**：`Canvas` / `Palette` / `Properties` → `EditorHandle.editor()` → `GraphEditor` → `Project` + `CommandHistory`。所有写入都同步发生在 egui widget 事件回调内，撤销栈自动记录；位置类写入通过 `pending_moves` 在松手帧合并提交，避免污染撤销栈。
2. **仿真上行链**：`SimHandle` 通过 `run_cycles` 准入上限与 `frame_budget` 分片续跑，`pending_remaining` 表达暂停态；`advance_run` 每帧推进 `min(frame_budget, remaining)` 步，失败时保留已推进状态并清剩余。
3. **视图解耦链**：`Canvas` 用 `epoch` + 图 ID 作为 egui memory 的视口键，隔离工程；`Minimap` 用 `Mapping` 在世界坐标与屏幕坐标间做双射转换，通过改写 `TSTransform.translation` 完成点击跳转。

这一设计把「何时提交到网表」「何时只停留在编辑态」的决策清晰分离到 `apply` / `mark_applied` 这一对方法上，同时用 `is_pending()` 作为统一的视觉与业务判断信号。