# Verilite 前端样式系统：原生 Rust + eframe 风格

## 一、使用的框架与技术选型

Verilite 的界面是**纯 Rust 原生桌面 GUI**，没有 Web 前端，因此不存在 CSS / SCSS / Tailwind 等样式资源。

- 窗口与主循环：`eframe`（`verilite-app/Cargo.toml` 中 `eframe.workspace = true`，并启用 `x11`、`wayland` 后端）
- 布局与绘制：`egui`（`egui.workspace = true`），用于侧边栏、调色板、画布、属性面板、波形图、诊断面板等所有交互控件
- 图组件库：`egui-snarl`（`egui-snarl.workspace = true`，提供节点拓扑图的拖拽布局）
- 绘图/图表：`egui_plot`（`egui_plot.workspace = true`），用于仿真波形显示

在 `Cargo.toml` 的 workspace 依赖中还可看到 `egui_theme_*` 未直接出现在该 workspace 内；项目采用 egui **默认亮色主题 + 手动覆盖部分颜色**的方式，不通过 `Theme` 配置文件集中管理视觉。

## 二、关键文件与资源

| 文件 | 职责 |
| --- | --- |
| `verilite-app/src/app.rs` | `VeriliteApp` 实现 `eframe::App`，组织各面板（`canvas`, `control`, `wave`, `properties`, `graphs`, `stimulus` 等）到同一 Egui UI |
| `verilite-app/src/fonts.rs` | 安装 Noto Sans SC 内置字体（`assets/fonts/NotoSansSC-Regular.ttf`），同时注册到 `FontFamily::Proportional` 与 `Monospace` |
| `verilite-app/src/ui/palette.rs` | 调色板清单（P0 20 项 + P1 9 项 + behavior 2 项）、节点标签、以及按角色分类的**信号色** |
| `verilite-app/src/ui/canvas.rs` | 电路图画布渲染（连线、选中态、光标、缩放） |
| `verilite-app/src/ui/wave.rs` | 仿真波形图（egui_plot） |
| `verilite-app/src/ui/control.rs` | 控制面板中的颜色与尺寸常量 |
| `verilite-app/src/ui/diag.rs` | 诊断面板布局与文本展示 |
| `verilite-app/src/ui/minimap.rs` | 最小化概览图 |
| `verilite-app/assets/fonts/OFL.txt` | 字体许可说明 |

## 三、架构与约定

### 3.1 无外部样式表，一切用 Rust 代码声明

- 颜色全部以 `egui::Color32::from_rgb(r, g, b)` 字面量形式写入 Rust 常量或 match 分支中，集中在 `palette.rs` 的 `role_color(kind)` 按节点角色分配信号色（时钟/复位/使能 → 深棕 `90,70,30`；IO → `35,60,90`；DFF/BRAM → `65,45,85`；Submodule → `30,70,65`；其余 → `48,48,52`）。
- 文字/边框/背景等基础外观走 egui 默认主题，局部覆盖少量颜色（见 `control.rs`、`diag.rs`、`echo.rs` 中的 `Color32::from_rgb` 用法）。
- 字体不是系统字体：`fonts.rs` 把 TTF 以 `include_bytes!` 内嵌进二进制，并通过 `install(&ctx)` 注册到全局 `Context`，测试 `bundled_font_covers_chinese_ui_text` 断言中文字形存在。

### 3.2 设计术语“配色”被抽象为 `palette.rs`

`palette.rs` 承担了三件事：
1. `P0_KINDS` / `P1_KINDS` / `BEHAVIOR_KINDS` —— 调色板可发布点的节点种类常量
2. `kind_label(kind)` —— 每个节点的中文/英文标签来源
3. `role_color(kind)` —— 统一的信号着色策略

该文件注释明确引用需求文档条目（如 FR-GUI-02、FR-GUI-21、FR-CG-15），表明其内容是对需求的实现映射，而不是随意选择的主题。

### 3.3 响应式策略

egui 是**立即模式 GUI**，布局由代码描述：`ui.vertical()`、`ui.horizontal()`、`ScrollArea`、`CollapsingSection`、`TabView` 等组合出分层面板。没有媒体查询、breakpoint 或 CSS 媒体规则。窗口缩放会按比例影响字体与控件尺寸，由 egui 内部 DPI/font scale 处理。

### 3.4 目录组织

- `verilite-app/src/ui/` 下按功能模块划分 UI 子面板（canvas、diagram、graph、inspector、minimap、palette、project、properties、stimulus、wave 等），每个 `.rs` 文件是一个 `struct + impl Ui` 方法。
- 应用组装层 `app.rs` 聚合这些子面板并实现 `eframe::App`。

## 四、已观察到的约束（来自代码证据）

1. **字体必须内嵌且覆盖中文字符**：`fonts.rs` 将 `NotoSansSC-Regular.ttf` 以 `include_bytes!` 打包；对应单元测试断言 `打开工程保存工程导出` 等 CJK 字符能在 Proportional/Monospace 族中被渲染——新增字体资源需同步更新该断言范围。
2. **调色板节点清单受需求编号锁定**：`P0_KINDS`（20 项）与 `P1_KINDS`（9 项）的顺序和数量分别对应需求 §7.9、§1.2、FR-GUI-21；新增运算类节点应追加到 P1 数组而非改动 P0。
3. **Clock/Reset/Enable 仅允许出现在 root**：`kinds_for(project, graph)` 在非 root 图中过滤掉这三类，形成 root 31 项、子图 28 项的差异，这是由 `Project.root == graph` 判定的行为边界。
4. **信号色按节点角色统一分配**：所有可见网表的信号颜色经过 `role_color`，新增 `NodeKind` 时若不在匹配分支末尾的 `_ =>` 兜底命中，将保持默认 `48,48,52`，需在 `PaletteItem` / 相关展示处补充语义色以保证可读性。
5. **无边框/CSS 配置**：仓库中不存在任何 `.css` / `.scss` / `.sass` / `.less` / `.styl` 文件，也不存在 `tailwind.config.*`、`postcss.config.*`、`stylelint`、`.editorconfig` 中与样式相关的规则——这是当前仓库的既定事实（由 Glob/Grep 搜索结果确认）。

## 五、总结

Verilite 的前端美学方案是：**原生 Rust + eframe/egui 的即时模式 UI**，没有 Web 技术栈。视觉风格以 egui 默认主题为基底，用 Rust 常量集中定义调色板、字号与字体（内嵌 Noto Sans SC），并按节点角色给网表信号着色。它不需要 CSS、Tailwind 或构建期样式编译工具链；任何新的视觉变量都应放入 `src/ui/palette.rs` 或对应的面板文件中，并以 egui API (`Color32`、`FontData`、`Ui`) 的形式直接表达。