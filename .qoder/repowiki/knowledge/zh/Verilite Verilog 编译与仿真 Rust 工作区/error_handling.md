## 1. 整体方法

Verilite 是一个 Rust workspace，各 crate 通过 `Result<T, E>` 向上层传递带语义的错误；面向用户展示的错误则统一收敛到 `verilite_core::Diagnostic`（含 `Severity`、`DiagCode`、来源位置与实例路径），由 GUI 层的 `DiagnosticSink` 以有界队列汇聚后呈现。

错误体系分三层：
- **crate 内部**：每层自建 `enum` 错误类型，派生 `Debug/Clone/PartialEq/Eq` 并使用 `thiserror::Error`。见 `verilite-core/src/error.rs`、`verilite-sim/src/error.rs`。
- **跨层传播**：上层 crate 用 `#[from]` 将下层错误转换为自身变体，顶层 UI 不直接依赖内核库，仅通过 `bridge` re-export 的 `RebuildError` / `StepError` 区分失败面。见 `verilite-app/src/error.rs`、`verilite-app/src/bridge.rs`。
- **用户可观测面**：`Diagnostic` 是唯一被 UI 消费的诊断值；模拟单步步进结果走 `StepOutcome { events, diagnostics }` 而非 `Result`。见 `verilite-core/src/diag.rs`、`verilite-sim/src/outcome.rs`。

## 2. 关键文件

| 文件 | 作用 |
|---|---|
| `verilite-core/src/diag.rs` | `Severity` / `DiagCode` / `Diagnostic` / `SourceLoc` 定义，以及 `new/warning/info/error/at` API |
| `verilite-core/src/error.rs` | `EditError`、`LoadError`、`LowerError`（含 `InvalidGraph(Diagnostic)` 承载全量诊断） |
| `verilite-sim/src/error.rs` | `SimInitError`、`StepError`、`RebuildError`、`StimulusVectorError` |
| `verilite-app/src/error.rs` | `ApplyError`，并提供 `to_diagnostic()` 把 `LowerError::InvalidGraph` 还原为原 `DiagCode` |
| `verilite-app/src/diag.rs` | `DiagnosticSink`：有界（默认 10000，NFR-12）去重队列 + dropped 计数 |
| `verilite-app/src/bridge.rs` | GUI 与内核的唯一通道，re-export 内核错误类型供 UI 按变体判定失败原因 |
| `verilite-sim/src/outcome.rs` | `StepOutcome { events, diagnostics }`——步进结果非 `Result` 而是值携带诊断 |
| `verilite-frontend/src/lib.rs` | 只公开 `import` 与 `ImportError`，把 `parse/elaborate` 收口为 crate 内可见 |

## 3. 架构与约定

**a) 强类型错误枚举 + thiserror**
所有 crate 层错误均使用 `#[derive(thiserror::Error)] enum`，并通过 `#[error("…")]` 或 `#[error(transparent)]` / `#[from]` 组合。示例（`verilite-core/src/error.rs`）中 `EditError` 列出 `UnknownGraph`、`UnknownNode`、`UnknownWire`、`HistoryEmpty` 等具体失败分支；`LoadError` 透传 `serde_json::Error` 并显式表达版本不匹配；`LowerError` 携带 `CycleDetected(Vec<GraphId>)` 等结构化信息。

**b) 设计文档中的“不变”语义在代码中被注释保留**
- `SimInitError::DuplicateSignal` 的注释写明「能观测到的冲突只会在驱动表里」(sim/error.rs)。
- `StepError::RunCyclesLimitExceeded` 注释说明「口径与 DeltaLimitExceeded 同构：超限即整次请求拒绝，不钳制、不推进」。(sim/error.rs)
- `ApplyError` 注释写明「失败只作信号，app 不动 `applied_snapshot` / `applied_revision`，pending 因此保留 (§9.3)」。(app/error.rs)
- `StepOutcome` 注释写明 `diagnostics` 是本次步进的只读副本，累积队列由 `Simulator::drain_diagnostics` 取走，app 只 push 从 `take_diagnostics` 取回的结果，不重复 push 本字段 (§6.3)。(sim/outcome.rs)

**c) 应用修改失败的统一映射：`ApplyError::to_diagnostic()`**
`verilite-app/src/error.rs` 定义了 §6.7 约定的映射规则：`LowerError::InvalidGraph(diag)` 携带原始 `DiagCode` 透传，其余变体全部归为 `Diagnostic::error(DiagCode::Other, ...)`。这使得 UI 可以用 `DiagCode` 对错误做分组/排序，而不是依赖消息文本。

**d) 诊断收集与展示分离**
- `EditorHandle.diagnostics: Vec<Diagnostic>` 保存当前编辑会话的诊断；`take_diagnostics()` 用 `std::mem::take` 清空返回（bridge.rs）。
- `DiagnosticSink` 提供固定容量环形缓冲，超出时丢弃队首并递增 `dropped` 计数（diag.rs）。
- UI 面板 `ui/diag.rs` 负责渲染。该层消费的是 `Vec<Diagnostic>` 而非 `Error` 本身。

**e) 仿真侧不走 `Result` 而用 `StepOutcome`**
单次步进（`step_cycle` 等）返回 `StepOutcome`，其中 `diagnostics: Vec<Diagnostic>` 与 `events: Vec<SimEvent>` 并列。`SimInitError` 只在 `Simulator::new` 阶段出现（无法构造模拟器）。

**f) 前端仅暴露 `import` + `ImportError`**
`lib.rs` 明确：`parse` / `elaborate` / `instance_paths` 与五个内部模块自 T2-07 起收口为 crate 内可见，判据测试随之内移，对外契约只有 `import`。(verilite-frontend/src/lib.rs)

## 4. 约定与约束

- **每一层都有自己的错误枚举**：core 的 `EditError`/`LoadError`/`LowerError`、sim 的 `SimInitError`/`StepError`/`RebuildError`/`StimulusVectorError`、app 的 `ApplyError`。新增失败场景应在对应层扩展枚举，而非向上传播裸字符串。
- **跨层传播使用 `#[from]` + `#[error(transparent)]`**，使调用点可以 `?` 上抛而无需手动转换。
- **用户可见错误必须产生 `Diagnostic`**：`LowerError` 的 `InvalidGraph` 携带全量诊断数组，UI 端用 `Diagnostic::error(DiagCode::Other, msg)` 兜底其他分支。
- **`DiagCode` 是生产者清单**：新增诊断时应先声明新的 `DiagCode` 变体（ParseError、MultiDriver、DeltaLimit、WidthMismatch 等已在 `diag.rs` 声明），而非随意使用 `Other`。
- **`Severity` 只有 Error/Warning/Info 三种**，由 `Diagnostic::error/warning/info` 工厂函数创建。
- **`DiagnosticSink` 容量上限 10000（NFR-12）**，由 `with_capacity` 限定最小值 `max(capacity, 1)`，超限时丢弃队首并记录 `dropped_count()`。
- **运行 N 周期的准入检查在应用层 `SimHandle` 执行**，内核不产出 `RunCyclesLimitExceeded`；`DeltaLimitExceeded` 则由内核在单步边界处产出，二者同为「超限即整次请求拒绝，不钳制、不推进」。(sim/error.rs)
- **panic/unreachable/unwrap 的使用范围**：搜索结果集中在 `verilite-emit/tests`、基准与示例代码及少量 `unreachable!()` 分支（如 emit/naming），核心逻辑路径主要通过 `Result` 传播；测试代码大量使用 `unwrap_or_else(|e| panic!(…))` 表达夹具失败。
- **失败保持 pending 状态**：`ApplyError` 失败时不更新 `applied_snapshot` / `applied_revision`，保证撤销栈一致性（app/error.rs 注释）。