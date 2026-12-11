# crate 入口与 import() 契约

<cite>
**本文档引用的文件**
- [lib.rs](file://verilite-frontend/src/lib.rs)
- [import.rs](file://verilite-frontend/src/import.rs)
- [Cargo.toml](file://verilite-frontend/Cargo.toml)
- [parse.rs](file://verilite-frontend/src/parse.rs)
- [elaborate.rs](file://verilite-frontend/src/elaborate.rs)
- [span.rs](file://verilite-frontend/src/span.rs)
- [ast.rs](file://verilite-frontend/src/ast.rs)
- [lex.rs](file://verilite-frontend/src/lex.rs)
- [project.rs](file://verilite-core/src/project.rs)
- [validate.rs](file://verilite-core/src/validate.rs)
- [lib.rs](file://verilite-core/src/lib.rs)
- [bridge.rs](file://verilite-app/src/bridge.rs)
- [diag.rs](file://verilite-app/src/diag.rs)
- [t2_07_import.rs](file://verilite-tests/tests/t2_07_import.rs)
</cite>

## 目录
1. [引言](#引言)
2. [项目结构](#项目结构)
3. [核心公开符号](#核心公开符号)
4. [架构总览](#架构总览)
5. [import() 调用契约详解](#import-calling-contract)
6. [ImportError 语义分析](#importerror-semantics)
7. [端到端示例](#end-to-end-example)
8. [依赖关系与 crate 边界](#dependency-and-boundary)
9. [性能考量](#performance-considerations)
10. [故障排查指南](#troubleshooting-guide)
11. [结论](#conclusion)

## 引言

`verilite-frontend` 是 Verilite 项目的语法导入层：它把一段 Verilog 源码文本转换成一个「图结构工程」`Project`，并附带编辑期的诊断信息。整个 crate 的对外 API 被刻意收敛到极小——自 T2-07 起只有两个公开 `pub use`，其余全部为 crate 内可见的实现细节（`mod ast` / `mod lex` / `mod parse` / `mod elaborate` / `mod span` / `mod import`）。这一设计保证上层（`verilite-app`、`verilite-sim`、测试套件）只依赖一条稳定路径进入前端。

本文件聚焦以下问题：`lib.rs` 暴露了哪些符号；`import()` 的完整调用契约；`ImportError` 与 `verilite_core` 中 `LoadError` / `LowerError` 的区别为何；端到端如何构造 `Source` 并取回 `Project`；以及前端与下游 crate 的边界划分与常见故障。

## 项目结构

`verilite-frontend` 仅由少量 Rust 源文件构成，组织方式为「一个阶段一模块 + 公共入口收口」。

```mermaid
graph TB
    subgraph "verilite-frontend"
        lib_rs["src/lib.rs<br/>crate 入口"]
        import_rs["src/import.rs<br/>import() 入口"]
        parse_rs["src/parse.rs<br/>递归下降解析"]
        elaborate_rs["src/elaborate.rs<br/>Ast → Project 展开"]
        span_rs["src/span.rs<br/>Source / Span / locate"]
        ast_mod["src/ast.rs<br/>AST 节点定义"]
        lex_mod["src/lex.rs<br/>词法分析"]
    end

    subgraph "verilite-core"
        core_lib["src/lib.rs<br/>re-export"]
        project_rs["src/project.rs<br/>Project / LoadedProject"]
        validate_rs["src/validate.rs<br/>check_all"]
        layout_mod["src/layout.rs<br/>auto_layout"]
    end

    subgraph "verilite-app"
        bridge_rs["src/bridge.rs<br/>import_verilog_file"]
    end

    lib_rs --> import_rs
    import_rs --> lex_mod
    import_rs --> parse_rs
    import_rs --> elaborate_rs
    import_rs --> span_rs
    import_rs --> project_rs
    import_rs --> validate_rs
    import_rs --> layout_mod
    elaborate_rs --> ast_mod
    parse_rs --> ast_mod
    parse_rs --> lex_mod
    parse_rs --> span_rs
    elaborte_rs --> span_rs
    core_lib --> project_rs
    core_lib --> validate_rs
    bridge_rs --> import_rs
```

**图表来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)
- [parse.rs:1-60](file://verilite-frontend/src/parse.rs#L1-L60)
- [elaborate.rs:1-40](file://verilite-frontend/src/elaborate.rs#L1-L40)
- [span.rs:1-73](file://verilite-frontend/src/span.rs#L1-L73)

**小节来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [Cargo.toml:1-10](file://verilite-frontend/Cargo.toml#L1-L10)

## 核心公开符号

`lib.rs` 是 crate 的入口，其内容极短且意图明确：声明所有内部实现模块为私有，再转发两个公开符号。

| 公开符号 | 来源 | 用途 |
|---|---|---|
| `import` | `verilite_frontend::import` | 从 `.v` 文件读入、解析、展开、校验、布局的一体化入口 |
| `ImportError` | `verilite_frontend::ImportError` | 导入失败时的四类变体枚举 |
| `LoadedProject` | `verilite_core::project::LoadedProject` | 成功时返回的载体：`project` + `diagnostics` |

值得注意的是 `LoadedProject` 并非 frontend 自有类型，而是从 `verilite-core` 原样转发。这使 `LoadedProject` 在 frontend 与 core 两侧保持同一引用，避免两端各持一份拷贝。

```mermaid
classDiagram
    class Importer {
        <<module>>
        +import(path) Result~LoadedProject, ImportError~
    }
    class ImportedProject {
        +project: Project
        +diagnostics: Vec~Diagnostic~
    }
    class ImportErrors {
        <<enum>>
        Io(std::io::Error)
        Parse(Vec~Diagnostic~)
        Elaborate(Vec~Diagnostic~)
        Validate(Vec~Diagnostic~)
    }
    Importer --> ImportedProject : "成功时返回"
    Importer --> ImportErrors : "失败时返回"
```

**图表来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)

**小节来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [project.rs:1-60](file://verilite-core/src/project.rs#L1-L60)

## 架构总览

`import()` 是一条严格的单向流水线：文件 I/O → 词法分析 → 解析 → 异步复位检查 → 展开 → 全量校验 → 自动布局。任何一环失败都会短路返回，且**不做错误恢复**。

```mermaid
flowchart TD
    Start(["调用 import(path)"]) --> Read["std::fs::read_to_string(path)"]
    Read --> ReadOK{"读取成功？"}
    ReadOK -->|否| ErrIo["ImportError::Io"]
    ReadOK -->|是| NewSource["Source::new(文件名末段, text)"]
    NewSource --> Parse["parse(&source)"]
    Parse --> ParseOK{"解析成功？"}
    ParseOK -->|否| ErrParse["ImportError::Parse(Vec&lt;Diagnostic&gt;)"]
    ParseOK -->|是| AsyncCheck["async_reset_diagnostic(&ast, &source)"]
    AsyncCheck --> HasDiag{"发现异步复位？"}
    HasDiag -->|是| ErrValidate1["ImportError::Validate(vec![diag])"]
    HasDiag -->|否| Elaborate["elaborate(&ast, &source)"]
    Elaborate --> ElabOK{"展开成功？"}
    ElabOK -->|否| ErrElab["ImportError::Elaborate(Vec&lt;Diagnostic&gt;)"]
    ElabOK -->|是| CheckAll["validate::check_all(&project)"]
    CheckAll --> HasError{"存在 Severity::Error？"}
    HasError -->|是| ErrValidate2["ImportError::Validate(diagnostics)"]
    HasError -->|否| Layout["auto_layout(graph) for each graph"]
    Layout --> Ok(["返回 LoadedProject { project, diagnostics }"])
    ErrIo --> End(["结束"])
    ErrParse --> End
    ErrValidate1 --> End
    ErrElab --> End
    ErrValidate2 --> End
    Ok --> End
```

**图表来源**
- [import.rs:38-54](file://verilite-frontend/src/import.rs#L38-L54)
- [parse.rs:24-42](file://verilite-frontend/src/parse.rs#L24-L42)
- [elaborate.rs:40-45](file://verilite-frontend/src/elaborate.rs#L40-L45)

**小节来源**
- [import.rs:1-54](file://verilite-frontend/src/import.rs#L1-L54)

## import() 调用契约详解

### 函数签名与参数

| 项目 | 说明 |
|---|---|
| 函数名 | `import` |
| 参数 | `path: &Path` —— 待导入的 `.v` 文件路径 |
| 返回值 | `Result<LoadedProject, ImportError>` |
| 成功分支 | `Ok(LoadedProject { project, diagnostics })` |
| 失败分支 | `Err(ImportError::Io \| Parse \| Elaborate \| Validate)` |

需要特别指出：任务描述中出现的 `source: &Source` 是 **`parse()` 的参数**，而非 `import()` 的参数。`import()` 接收的是文件系统路径，负责内部自行构造 `Source`；`parse()` 与 `elaborate()` 才接收 `&Source`。这是理解该 crate 两重边界的钥匙。

### 内部处理步骤

1. **读取**：`std::fs::read_to_string(path)`，失败直接 `?` 传播为 `ImportError::Io`。
2. **构造 `Source`**：文件名字段取自路径末段（`file_name`），若不可用则回退为路径的 display 字符串。这样做是为了让诊断中的文件名与夹具测试中 `Source` 的命名口径一致。
3. **解析**：`parse(&source).map_err(ImportError::Parse)?`。
4. **异步复位预检**：调用 `elaborate::async_reset_diagnostic(&ast, &source)`。若 AST 中存在 `always @(... or posedge ...)` 形式的异步复位，立即构造一条 `DiagCode::ParamInvalid` 的诊断并包装为 `ImportError::Validate` 提前返回。这条路径绕过了真正的展开。
5. **展开**：`elaborate(&ast, &source)`，失败包装为 `ImportError::Elaborate`。
6. **全量校验**：`validate::check_all(&project)` 计算全部诊断；只要其中存在 `Severity::Error` 就整体拒收并返回 `ImportError::Validate`。
7. **自动布局**：遍历 `project.graphs.values_mut()`，对每张图调用 `auto_layout(graph)`，将其返回的位置表合并进 `graph.layout.positions`。注意：**布局只对成功产物写入**，且只在成功分支执行。
8. **构造结果**：`Ok(LoadedProject { project, diagnostics })`。

### 失败只返回第一条诊断

`parse()` 与 `elaborate()` 均约定返回 `Vec<Diagnostic>`，但在 `import()` 中被规约成**单条诊断**：

- `parse()` 的 `Fail::into_diag` 把一处失败转成 `Diagnostic`，并由 `Parser` 的每个失败点返回 `vec![fail.into_diag(source)]`。
- `elaborate()` 的实现为 `Ctx::new(ast, source).run().map_err(|d| vec![d])`，即把错误阶段的单条诊断包成向量。

因此调用方总是拿到长度 ≤ 1 的向量（除 `check_all` 可能返回多条 Warning 外）。这与文档需求「失败只返回第一条诊断（不做错误恢复）」保持一致，也意味着**诊断向量的长度本身就是一种契约**：`Parse` / `Elaborate` 变体的向量恒为 1 元素，而 `Validate` 变体可以是任意数量（但通常也只有 1 条 Error）。

```mermaid
flowchart TD
    P["parse(&source)"] --> PRes{"返回值"}
    PRes -->|"Ok(Ast)"| E["elaborate(&ast, &source)"]
    PRes -->|"Err(Vec&lt;Diagnostic&gt;)"| EP["ImportError::Parse(Vec&lt;Diagnostic&gt;)"]
    E --> ERes{"返回值"}
    ERes -->|"Ok(Project)"| V["validate::check_all(&project)"]
    ERes -->|"Err(Vec&lt;Diagnostic&gt;)"| VE["ImportError::Elaborate(Vec&lt;Diagnostic&gt;)"]
    V --> VRes{"有 Severity::Error ?"}
    VRes -->|"是"| VI["ImportError::Validate(Vec&lt;Diagnostic&gt;)"]
    VRes -->|"否"| L["auto_layout(graph)"]
    L --> R["LoadedProject { project, diagnostics }"]
```

**图表来源**
- [parse.rs:24-42](file://verilite-frontend/src/parse.rs#L24-L42)
- [elaborate.rs:40-45](file://verilite-frontend/src/elaborate.rs#L40-L45)
- [import.rs:38-54](file://verilite-frontend/src/import.rs#L38-L54)

**小节来源**
- [import.rs:38-54](file://verilite-frontend/src/import.rs#L38-L54)
- [parse.rs:24-42](file://verilite-frontend/src/parse.rs#L24-L42)
- [elaborate.rs:40-45](file://verilite-frontend/src/elaborate.rs#L40-L45)

## ImportError 语义分析

`ImportError` 是一个带有 `thiserror` 派生宏的枚举，用于统一承载四种导入失败来源：

| 变体 | 携带数据 | 语义 |
|---|---|---|
| `Io(std::io::Error)` | 原始 IO 错误 | 文件读失败。自带诊断吗？**没有**，由 app 按设计 §9.3 转换成一条 `Diagnostic` |
| `Parse(Vec<Diagnostic>)` | 解析期诊断列表 | 不是合法 Verilog（`DiagCode::ParseError`）或语法不受支持（`DiagCode::UnsupportedSyntax`） |
| `Elaborate(Vec<Diagnostic>)` | 展开期诊断列表 | AST 合法但无法转换为图结构 |
| `Validate(Vec<Diagnostic>)` | 校验期诊断列表 | 包括异步复位未交付、root 保留名冲突、多驱动等 |

### 与 LoadError / LowerError 的区别

三者分属不同的生命周期阶段，职责不重叠：

| 错误类型 | 所属 crate | 产生阶段 | 用途 |
|---|---|---|---|
| `ImportError` | verilite-frontend | 导入期（`.v` → 图） | 语法导入失败的统一出口 |
| `LoadError` | verilite-core | 持久化加载期（JSON → 图） | JSON 版本不匹配、字段缺失、JSON 解析错误、项目非法 |
| `LowerError` | verilite-core | 扁平化降阶期（图 → 平坦线网） | 降阶过程中的不变量破坏 |

关键区别在于：**`ImportError` 面向「编辑期输入」，`LoadError` / `LowerError` 面向「已落盘的工程数据」**。前端只做编辑期转换，不涉及运行时仿真；后端则处理持久化与降级。两者通过 `LoadedProject` 作为成功契约交接，而不是共享错误类型。

### 为何前端统一收敛到 Vec<Diagnostic>

因为上层的呈现层（`verilite-app` 的诊断面板）期望的是一个统一的 `Vec<Diagnostic>` 序列，而不是散落的多态错误。`ImportError` 只是用来区分**诊断产生的阶段**（以便 app 给出更精确的错误文案），实际承载的都是 `Vec<Diagnostic>`。对于 `Io` 这一特例——它天然携带不了诊断——app 侧就地生成一条 `Diagnostic::error(DiagCode::Other, ...)` 即可补齐，其余三类则原样透传、不做重复转换。这样既保留了阶段信息，又保证消费端看到的一致性。

**小节来源**
- [import.rs:20-54](file://verilite-frontend/src/import.rs#L20-L54)
- [lib.rs:28-32](file://verilite-core/src/lib.rs#L28-L32)
- [bridge.rs:427-490](file://verilite-app/src/bridge.rs#L427-L490)

## 端到端示例

下面的片段展示了最小可用的端到端流程：构造 `Span::Source`、调用 `import`、得到 `Project`、访问根图。

```rust
use std::path::PathBuf;
use verilite_frontend::{import, ImportError};
use verilite_core::{LoadedProject, DiagCode, Diagnostic, Severity};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1) 写一份临时 .v 文本
    let dir = std::env::temp_dir().join("verilite-tests");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("demo.v");
    std::fs::write(&path, "module top(input a, output y); assign y = a; endmodule\n")?;

    // 2) 调用 import()
    let loaded: LoadedProject = match import(&path) {
        Ok(l) => l,
        Err(e) => {
            // 3) 失败时诊断向量最多一条
            let errs = match e {
                ImportError::Io(_) => vec![],
                ImportError::Parse(ds) |
                ImportError::Elaborate(ds) |
                ImportError::Validate(ds) => ds,
            };
            for d in errs {
                eprintln!("{} ({}) {}", d.code, d.severity, d.message);
            }
            return Err(Box::new(e));
        }
    };

    // 4) 取 root 图
    let root_id = loaded.project.root;
    let root_graph = &loaded.project.graphs.get(&root_id)
        .expect("root 必然存在");
    println!("root graph name: {}", root_graph.name);

    Ok(())
}
```

要点说明：

- 使用 `Source::new(name, text)` 构造 `Source`，`name` 会出现在诊断的 `source.file` 字段中；`import()` 内部正是用 `path.file_name()` 做同样的事情。
- `Span` 是字节区间结构（`start` 含、`end` 不含），`Source::locate(offset)` 把字节偏移转成 1 基的行/列。
- 取 `project.root` 得到根 `GraphId`，再用 `project.graphs.get(&root)` 查根图；失败时 `get` 返回 `None`，但正常导入的 `project` 一定包含根图。
- `diagnostics` 字段里包含 `check_all` 的全部结果，**不一定为空**（例如多驱动 Net 只会有一条 `MultiDriver` Warning）。

测试套件中对此有更完整的断言覆盖：干净样例的 `diagnostics` 应为空集、`every_fixture_carries_exactly_what_check_all_reports` 要求入口带回的诊断与 `validate::check_all(project)` 逐条相等。

**小节来源**
- [span.rs:20-73](file://verilite-frontend/src/span.rs#L20-L73)
- [project.rs:20-40](file://verilite-core/src/project.rs#L20-L40)
- [t2_07_import.rs:60-100](file://verilite-tests/tests/t2_07_import.rs#L60-L100)

## 依赖关系与 crate 边界

### Frontend 依赖

`verilite-frontend` 的 `Cargo.toml` 声明了两个依赖：

| 依赖 | 用途 |
|---|---|
| `verilite-core` | 提供 `Diagnostic` / `Severity` / `SourceLoc` / `Project` / `LoadedProject` / `auto_layout` / `validate::check_all` 等 |
| `thiserror` | 为 `ImportError` 派生 `Display` / `Error` |

值得注意的是，frontend **不引用** `verilite-sim`，也不包含任何运行时仿真逻辑。输出是纯编辑期图结构，由 `verilite-core` 负责持久化（`to_json` / `from_json`）与版本降级（`migrate_v1_to_v2`）。仿真相关类型如 `ClockStimulus`、`InstancePath`、`SimEvent` 都定义在 `verilite-core` 中，供 frontend 在构建 `Project` 时填写 `stimulus` 字段。

### 与 app 的衔接

应用层通过 `bridge.rs` 中的 `import_verilog_file` 包裹前端入口：成功时把 `loaded.diagnostics` 推入 `DiagnosticSink` 并返回 `Some(project)`；失败时通过 `import_error_diagnostics` 把 `ImportError` 转成诊断后推入 Sink 并返回 `None`。这个「Sink 出参 + Option 结果」的模式是 app 层的统一约定。

```mermaid
sequenceDiagram
    participant Caller as "调用方 (App / Test)"
    participant Frontend as "verilite-frontend::import"
    participant Core as "verilite-core"
    participant App as "verilite-app::bridge"

    Caller->>Frontend: import(path)
    Frontend->>Core: std::fs::read_to_string(path)
    Core-->>Frontend: text 或 IoError
    Frontend->>Core: Source::new(file_name, text)
    Frontend->>Frontend: parse(&source)
    Frontend->>Frontend: elaborate::async_reset_diagnostic
    Frontend->>Core: elaborate(&ast, &source)
    Core-->>Frontend: Project
    Frontend->>Core: validate::check_all(&project)
    Core-->>Frontend: Vec<Diagnostic>
    Frontend->>Core: auto_layout(graph) per graph
    Core-->>Frontend: positions
    Frontend-->>Caller: LoadedProject 或 ImportError
    Caller->>App: import_verilog_file(path, sink)
    App->>Frontend: import(path)
    Frontend-->>App: Ok/Err
    App->>App: sink.push_many(...)
    App-->>Caller: Some(Project) 或 None
```

**图表来源**
- [import.rs:38-54](file://verilite-frontend/src/import.rs#L38-L54)
- [bridge.rs:427-490](file://verilite-app/src/bridge.rs#L427-L490)
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)

### 测试验收要点

`t2_07_import.rs` 验收了跨 crate 的唯一入口四条特性：① `LoadedProject.diagnostics` 与 `check_all(project)` 严格逐条相等；② 干净样例为空集、多驱动样例只带一条 `MultiDriver` Warning；③ 四类失败各归 `Io` / `Parse` / `Elaborate` / `Validate`，且 `Err` 侧向量恒为一条；④ root 保留名的拒收落在 `Validate`。这些断言共同构成了 `import()` 的对外契约约束。

**小节来源**
- [Cargo.toml:1-10](file://verilite-frontend/Cargo.toml#L1-L10)
- [bridge.rs:427-490](file://verilite-app/src/bridge.rs#L427-L490)
- [t2_07_import.rs:1-100](file://verilite-tests/tests/t2_07_import.rs#L1-L100)

## 性能考量

前端的关键性能特征是**无错快路径短、失败路径不回溯**：

- `Source::new` 只扫描一次全文构造行首偏移表（`line_starts`），后续 `locate` / `snippet` 都用二分查找（`binary_search`）完成行列定位，避免每条诊断重新扫全文。
- `parse` 是手写递归下降 + 表达式优先级爬升，不使用 parser generator，减少编译期开销并保持错误位置精确到字节。
- `elaborate` 采用两遍建图策略：先记驱动关系、再一次性解析端口连接，从而允许前向引用，代价是需要维护较复杂的状态机。
- `check_all` 在成功路径也会被调用并填充 `diagnostics` 字段，因此每次导入都会做一次全图遍历；若未来优化空间在此处，可考虑惰性计算，但当前语义要求「返回即等价于 `check_all` 的结果」。
- `auto_layout` 仅在成功分支执行，且不参与仿真语义，因此不会阻塞失败场景。

**小节来源**
- [span.rs:38-73](file://verilite-frontend/src/span.rs#L38-L73)
- [parse.rs:1-20](file://verilite-frontend/src/parse.rs#L1-L20)
- [elaborate.rs:1-40](file://verilite-frontend/src/elaborate.rs#L1-L40)
- [import.rs:38-54](file://verilite-frontend/src/import.rs#L38-L54)

## 故障排查指南

### 语法不支持 vs 非合法 Verilog

这是一个最容易混淆的点，也是测试中最常被断言的地方：

| 情况 | 诊断码 | 归属变体 | 原因 |
|---|---|---|---|
| 合法 Verilog，但不在导入子集内 | `DiagCode::UnsupportedSyntax` | `ImportError::Parse` | 例如逗号形式的门级原语 `notgate y, a, b;` |
| 根本不是合法 Verilog | `DiagCode::ParseError` | `ImportError::Parse` | 缺失关键字、语法不完整 |

两者的代码路径都在 `parse.rs` 的 `Fail` 构造器中区分：`unsupported(desc, offset)` 与 `parse(desc, offset)` 共用 `at` 形状但传入不同 `DiagCode`。

### 异步复位的特殊路径

若源码中出现 `always @(... or posedge <信号>)`，会在真正展开之前就被 `async_reset_diagnostic` 拦截，产生 `DiagCode::ParamInvalid` 的 `ImportError::Validate` 错误，消息形如「异步复位 `...` 的 P0 导入未交付」。这是一条**例外路径**，因为它发生在 `elaborate` 之前。

### root 保留名的两类命中

root 边界保留名（如 `clk`、`reset_n`、`enable`）有两种命中时机：

1. **无驱动**：展开期报「无驱动却被读取」，落在 `ImportError::Elaborate`，代码为 `ParamInvalid`。
2. **已被驱动**：走到底 `check_all` 的 `check_root_boundary`，落在 `ImportError::Validate`，消息形如 `root boundary \`...\` uses a reserved name`。

### 诊断汇入上层 DiagnosticSink 的方式

app 层标准做法是：

```rust
// 成功：把 LoadedProject.diagnostics 原样推入
sink.push_many(loaded.diagnostics);

// 失败：用 import_error_diagnostics 转换后再推入
sink.push_many(import_error_diagnostics(&e, path));
```

其中 `import_error_diagnostics` 对 `ImportError::Io` 单独生成一条 `DiagCode::Other` 的 Error，其余三类直接 clone 向量。**不要**在 app 层再次把 `ImportError` 翻译成别的形式，否则会出现重复诊断。

### 诊断向量长度的断言习惯

由于 `Parse` / `Elaborate` 恒为 1 元素、`Validate` 可能是多条，建议在上层这样断言：

```rust
match err {
    ImportError::Io(_) => &[],
    ImportError::Parse(ds) |
    ImportError::Elaborate(ds) |
    ImportError::Validate(ds) => ds,
}
```

**小节来源**
- [parse.rs:24-42](file://verilite-frontend/src/parse.rs#L24-L42)
- [elaborate.rs:47-70](file://verilite-frontend/src/elaborate.rs#L47-L70)
- [validate.rs:140-200](file://verilite-core/src/validate.rs#L140-L200)
- [bridge.rs:482-490](file://verilite-app/src/bridge.rs#L482-L490)

## 结论

`verilite-frontend` 的入口设计体现了清晰的层次划分：`lib.rs` 只转发 `import`、`ImportError` 与 `LoadedProject` 三个符号；`import()` 是一条固定的五步流水线（lex → parse → async-reset check → elaborate → check_all → auto_layout），失败一律短路并收敛为 `Vec<Diagnostic>`；`ImportError` 用四类变体区分诊断来源，但把 `Io` 之外的三类都承载为诊断向量，使上层呈现层可以统一消费。

它与 `verilite-core` 通过 `Project` / `LoadedProject` 传递图形数据结构，与 `verilite-sim` 完全解耦（不引用、不仿真）。诊断的最终归宿是 `verilite-app` 的 `DiagnosticSink`，由桥接函数 `import_error_diagnostics` 完成最后一公里的适配。掌握这四条关系（公开符号、`import` 管线、`ImportError` 分类、`DiagnosticSink` 汇合）即掌握了本 crate 的全部对外面。

[本节不直接分析具体源文件，故不附来源]