# 位置信息 Span 与诊断定位

<cite>
**本文引用的文件**
- [span.rs](file://verilite-frontend/src/span.rs)
- [diag.rs](file://verilite-core/src/diag.rs)
- [lib.rs](file://verilite-core/src/lib.rs)
- [lex.rs](file://verilite-frontend/src/lex.rs)
- [parse.rs](file://verilite-frontend/src/parse.rs)
- [elaborate.rs](file://verilite-frontend/src/elaborate.rs)
</cite>

## 目录
1. [介绍](#介绍)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能注意事项](#性能注意事项)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)
10. [附录：最小示例路径](#附录最小示例路径)

## 介绍

本设计解决 Verilog 导入流程中的**源码位置保留与统一诊断定位**问题，对应需求 FR-VF-05（保留源码位置）与 FR-VF-07（提供文件 / 行 / 列）。整个前端的解析期只记录一个唯一可靠的原始定位量——**字节偏移**。行号与列号一律由 `Source::locate` 在需要时现算。为避免每条诊断都重新扫描全文计算行列，模块在构造 `Source` 时一次性收集所有行首偏移，从而把后续每次定位的开销降到对数级。

这样，从词法、语法、展开到支持性检查产出的诊断，都可以用统一的 `file / line / column` 形式呈现，并附带出错行原文片段，提升可阅读性与调试效率。

[本节不直接分析具体源文件，未附来源]

## 项目结构

`span.rs` 处于前端模块的最基础位置层，被词法器、语法解析器以及展开器共同引用。它对外只暴露两个结构体与少量方法：

| 类型 | 所在文件 | 作用 |
|---|---|---|
| `Span` | [span.rs:12-23](file://verilite-frontend/src/span.rs#L12-L23) | 源码区间，表示 `[start, end)` |
| `Source` | [span.rs:25-72](file://verilite-frontend/src/span.rs#L25-L72) | 文件名、全文、行首偏移表，并提供定位与取行片段 |
| `Token.span` | [lex.rs:106-108](file://verilite-frontend/src/lex.rs#L106-L108) | 每个 token 携带 `Span` |
| `Fail.into_diag` | [parse.rs:64-76](file://verilite-frontend/src/parse.rs#L64-L76) | 语法失败组装统一 `Diagnostic` |
| `SourceLoc` | [diag.rs:33-37](file://verilite-core/src/diag.rs#L33-L37) | 核心包导出的 1 基文件 / 行 / 列 |

```mermaid
graph TB
    SourceFile["源码文本"] --> Lex["词法器<br/>lex.rs"]
    Lex --> Tokens["Token 向量<br/>携带 Span"]
    Tokens --> Parse["语法解析器<br/>parse.rs"]
    Parse --> Ast["AST"]
    Ast --> Elaborate["展开器<br/>elaborate.rs"]
    Elaborate --> Project["项目模型"]
    SpanType["Span"] -.-> Lex
    SpanType -.-> Parse
    SourceType["Source<br/>span.rs"] -.-> Parse
    SourceType -.-> Elaborate
    Locate["Source.locate"] --> SourceLoc["核心 SourceLoc"]
    Diagnostics["Diagnostic<br/>包含 SourceLoc"] --> ParserDiag["解析器 Fail"]
    Diagnostics --> ElaborateDiag["展开诊断"]
```

**图示来源**
- [span.rs:1-73](file://verilite-frontend/src/span.rs#L1-L73)
- [lex.rs:106-108](file://verilite-frontend/src/lex.rs#L106-L108)
- [parse.rs:20-76](file://verilite-frontend/src/parse.rs#L20-L76)
- [elaborate.rs:52-62](file://verilite-frontend/src/elaborate.rs#L52-L62)
- [diag.rs:33-47](file://verilite-core/src/diag.rs#L33-L47)

**章节来源**
- [span.rs:1-73](file://verilite-frontend/src/span.rs#L1-L73)
- [lex.rs:1-108](file://verilite-frontend/src/lex.rs#L1-L108)
- [parse.rs:1-76](file://verilite-frontend/src/parse.rs#L1-L76)
- [elaborate.rs:1-62](file://verilite-frontend/src/elaborate.rs#L1-L62)
- [diag.rs:1-47](file://verilite-core/src/diag.rs#L1-L47)

## 核心组件

### Span：开区间语义

`Span { start, end }` 是一个不含右端点的字节区间。这种“左闭右开”约定有明确好处：

- 相邻 token 区间可直接拼接且不会重复覆盖字符。
- 长度就是 `end - start`。
- 空 span 可用 `start == end` 表达。

它在以下位置被使用：

| 使用点 | 说明 |
|---|---|
| 词法器 | 为每个 token 写入 `Span::new(start, at(j))` 或 EOF 处的边界 span |
| 解析器 | 通过 `token.span.start` / `prev_end()` 获取节点左右端点 |
| 展开器 | 把 AST 节点上的 `span` 交给 `source.locate(...)` 定位 |

**章节来源**
- [span.rs:12-23](file://verilite-frontend/src/span.rs#L12-L23)
- [lex.rs:275-426](file://verilite-frontend/src/lex.rs#L275-L426)
- [parse.rs:100-120](file://verilite-frontend/src/parse.rs#L100-L120)

### Source：文件名、全文与行首偏移表

`Source` 保存三类数据：

| 字段 | 含义 | 备注 |
|---|---|---|
| `file` | 文件名或标识符 | 随诊断消息输出 |
| `text` | 完整 UTF-8 源码字符串 | 按字节索引定位 |
| `line_starts` | 每行起始字节偏移 | 第 0 行为 `0`，其余递增；只读供内部分配 |

构造过程只做一次全文扫描：

1. 初始化 `line_starts = [0]`。
2. 用 `char_indices()` 遍历字节-字符对。
3. 遇到 `'\n'` 时，把下一行的开始位置 `i + 1` 追加进表。
4. 返回带有预计算行的 `Source`。

这样做的关键取舍是：**扫描全文只在加载输入时发生一次**，而每次报错都只需要查表，不必再逐行判断换行符。

**章节来源**
- [span.rs:25-45](file://verilite-frontend/src/span.rs#L25-L45)

### locate：从偏移到 1 基行列

`Source::locate` 把一个全局字节偏移转成核心包的 `SourceLoc`：

1. **越界钳制**：若传入 offset 超出 `text.len()`，就取 `self.text.len()`。这意味着 EOF 之后的诊断也仍然能落到最后一行末尾，而不是 panic。
2. **二分定位行**：对 `line_starts` 做 `binary_search`。命中表示 offset 正好在某行开头，直接使用该下标；否则得到插入位置 `i`，真实行下标为 `i - 1`。
3. **计算列**：从该行起点到 offset 的切片上调用 `chars().count()`，再加 1 得到 1 基列号。
4. **填充 `SourceLoc`**：`file` 来自 `Source.file`，`line = line_i + 1`，`column` 为步骤 3 的结果。

```mermaid
flowchart TD
    Enter["输入 offset"] --> Clamp["钳制到 text.len()"]
    Clamp --> Search["对 line_starts 做 binary_search"]
    Search --> Hit{"是否命中？"}
    Hit -->|是| UseIndex["行下标 i"]
    Hit -->|否| DecIndex["行下标 i - 1"]
    UseIndex --> RowStart["取出该行起点"]
    DecIndex --> RowStart
    RowStart --> ColCount["计算起点到 offset 的 chars 数量"]
    ColCount --> Column["列等于计数加一"]
    Column --> Loc["生成 SourceLoc"]
    Loc --> Exit["返回 1 基文件/行/列"]
```

**图示来源**
- [span.rs:47-64](file://verilite-frontend/src/span.rs#L47-L64)

**章节来源**
- [span.rs:47-64](file://verilite-frontend/src/span.rs#L47-L64)
- [diag.rs:33-37](file://verilite-core/src/diag.rs#L33-L37)

### snippet：取出错行片段

`Source::snippet(offset)` 用于诊断消息中展示出错行内容：

1. 同样先钳制 offset，避免越界。
2. 用相同二分逻辑找到该行起点。
3. 切出从起点到文末。
4. 找下一个 `'\n'`，以此决定行尾位置。
5. 去掉尾部 `\r`、空格和 tab，返回纯显示文本。

当 offset 已经越过文末时，`find('\n')` 会回退到 `rest.len()`，因此仍可安全返回整段剩余内容后再修剪尾部空白。

**章节来源**
- [span.rs:66-72](file://verilite-frontend/src/span.rs#L66-L72)

### 与核心包 SourceLoc 的结构对照

前端的 `Source.locate` 产出的是核心包重新导出的 `verilite_core::SourceLoc`。两者职责清晰：

| 对比项 | 前端 `Span` / `Source` | 核心包 `SourceLoc` |
|---|---|---|
| 原始定位量 | 字节偏移、UTF-8 文本、行首偏移表 | 已计算出的 1 基行列 |
| 主要用途 | 解析期与展开期的中间定位 | 诊断、图编辑等共享的位置信息 |
| 语义 | 以字节为基础，保留源码完整性 | 面向用户展示与分析的最终行列 |
| 行号基数 | 内部从 0 下标加 1 | 1 基 |
| 列号基数 | 基于 `chars()` 计数加 1 | 1 基 |

核心包通过 `pub use diag::{..., SourceLoc}` 把它重新导出，使 `verilite_core::SourceLoc` 成为跨 crate 的稳定位置类型。

**章节来源**
- [diag.rs:33-37](file://verilite-core/src/diag.rs#L33-L37)
- [lib.rs:18](file://verilite-core/src/lib.rs#L18)
- [span.rs:47-64](file://verilite-frontend/src/span.rs#L47-L64)

## 架构总览

下面的序列图展示了同一份 `Source` 如何被词法器、解析器与展开器共同使用，并最终产出带文件、行、列与片段的诊断。

```mermaid
sequenceDiagram
    participant Caller as "调用方"
    participant Source as "Source"
    participant Lex as "词法器 lex.rs"
    participant Parse as "解析器 parse.rs"
    participant Elaborate as "展开器 elaborate.rs"
    participant Core as "核心 Diagnostic"

    Caller->>Source: "new(文件名, 全文)"
    Source-->>Caller: "预构建行首偏移表"
    Caller->>Lex: "lex(text)"
    Lex-->>Caller: "Vec<Token>，每项含 Span"
    Caller->>Parse: "parse(Source)"
    Parse->>Source: "locate(span.start)"
    Source-->>Parse: "SourceLoc"
    Parse->>Core: "into_diag 创建 Diagnostic"
    Core-->>Parse: "错误码、消息、SourceLoc"
    Caller->>Elaborate: "elaborate(ast, Source)"
    Elaborate->>Source: "locate(reset.span.start)"
    Source-->>Elaborate: "SourceLoc"
    Elaborate->>Core: "unsupported_async_reset 诊断"
```

**图示来源**
- [span.rs:25-72](file://verilite-frontend/src/span.rs#L25-L72)
- [lex.rs:275-426](file://verilite-frontend/src/lex.rs#L275-L426)
- [parse.rs:20-76](file://verilite-frontend/src/parse.rs#L20-L76)
- [elaborate.rs:52-62](file://verilite-frontend/src/elaborate.rs#L52-L62)
- [diag.rs:33-47](file://verilite-core/src/diag.rs#L33-L47)

## 详细组件分析

### Span 语义与在 Token、AST 上的使用点

`Span` 是整条链路中最轻量的位置值类型，具备 `Clone`、`Copy`、`Eq`，可以低成本传递。词法器在每个 token 处构造区间；解析器读取 `token.span.start` 作为节点偏移；展开阶段则直接用 AST 节点上的 span 再次求行列。

| 场景 | 使用的 Span 信息 |
|---|---|
| 词法产物 | 关键字、标识符、数字、运算符、EOF 各有一个字节区间 |
| 语法节点 | 表达式、语句、模块、端口等区间的起止均来自 token |
| 诊断定位 | 一律取 `span.start`，必要时配合 `prev_end()` 保证区间不含分隔符 |

**章节来源**
- [span.rs:12-23](file://verilite-frontend/src/span.rs#L12-L23)
- [lex.rs:106-108](file://verilite-frontend/src/lex.rs#L106-L108)
- [lex.rs:275-426](file://verilite-frontend/src/lex.rs#L275-L426)
- [parse.rs:100-120](file://verilite-frontend/src/parse.rs#L100-L120)

### Source 构造与行首偏移表

构造函数的设计要点如下：

1. 接收任意可转换的文件名与源码。
2. 初始行首表为 `[0]`，因为第一行始终从字节 0 开始。
3. 用 `char_indices()` 遍历时同时拿到字节下标与字符本身。
4. 遇到换行符后，把紧随其后的字节位置加入行首表。
5. 不需要单独存储行数，行号可通过 `line_starts.len()` 推断。

此方案的时间复杂度为 O(n)，空间复杂度为 O(行数)。一旦完成，后续任何位置的行列查询都不再进入该循环。

**章节来源**
- [span.rs:25-45](file://verilite-frontend/src/span.rs#L25-L45)

### locate 的行为细节

`locate` 的三个关键性质值得强调：

| 性质 | 实现方式 | 影响 |
|---|---|---|
| 永不失败 | offset 先取 `offset.min(text.len())` | 即使下游误传 EOF 之后位置，也不会下标越界 |
| 精确命中行首 | `binary_search` 的 `Ok(i)` 分支 | 正好落在某行开头的情况直接返回正确行 |
| 非命中取上一行 | `Err(i) => i - 1` | 插入点减去 1 即为其所属行 |
| 列按字符数计 | `text[start..offset].chars().count()` | 多字节 UTF-8 字符不会被当作多个列 |

需要注意的是，列计算使用的是 Unicode 字符数而非字节数，因此中文、Emoji 或多字节字符会占 1 列，这符合编辑器中用户对“光标位置”的直觉。

**章节来源**
- [span.rs:47-64](file://verilite-frontend/src/span.rs#L47-L64)

### snippet 的处理边界

`snippet` 的目标不是返回完整文件，而是返回**出错行本身**，并移除影响展示的尾部空白：

1. 行起点由 `line_starts` 决定。
2. 行尾通过 `rest.find('\n')` 确定，不存在换行符时取 `rest.len()`。
3. 最终调用 `trim_end_matches(['\r', ' ', '\t'])` 清理回车、空格和制表符。
4. 若 offset 位于文件末尾，函数仍返回剩余内容的裁剪结果。

这一方法与 `parse.rs` 中的 `Fail::into_diag` 协同工作：先把 `snippet` 结果 `trim()` 判空，非空时才拼接到消息正文中，避免产生没有意义的冒号或多余空白。

**章节来源**
- [span.rs:66-72](file://verilite-frontend/src/span.rs#L66-L72)
- [parse.rs:64-76](file://verilite-frontend/src/parse.rs#L64-L76)

### 诊断统一入口：parse::Fail 与 elaborate 的两条链路

前端至少有两类典型调用点：

1. **解析器统一入口**：`parse` 的词法失败与语法失败都汇聚到 `Fail::into_diag(source)`。这个方法负责把 `Self.offset` 交给 `source.locate(...)`，并在消息里拼接 `文件:行:列` 与出错行片段。
2. **展开器的异步复位检查**：`elaborate::unsupported_async_reset` 从 `always` 块取 `async_reset.span.start`，再通过 `source.locate(...)` 生成带文件、行、列的错误诊断。

```mermaid
flowchart TD
    LexError["词法失败"] --> Fail["Fail::at(code, desc, offset)"]
    SyntaxError["语法失败"] --> Fail
    Fail --> IntoDiag["into_diag(source)"]
    IntoDiag --> Locate["source.locate(offset)"]
    Locate --> Diag["Diagnostic(file, line, column)"]
    IntoDiag --> Snippet["source.snippet(offset)"]
    Snippet --> Diag
    AsyncReset["展开不支持异步复位"] --> Locate
    Locate --> Diag
```

**图示来源**
- [parse.rs:20-76](file://verilite-frontend/src/parse.rs#L20-L76)
- [elaborate.rs:52-62](file://verilite-frontend/src/elaborate.rs#L52-L62)
- [span.rs:47-72](file://verilite-frontend/src/span.rs#L47-L72)

**章节来源**
- [parse.rs:20-76](file://verilite-frontend/src/parse.rs#L20-L76)
- [elaborate.rs:52-62](file://verilite-frontend/src/elaborate.rs#L52-L62)

## 依赖关系分析

```mermaid
classDiagram
    class Span {
        +usize start
        +usize end
        +new(start, end)
    }

    class Source {
        +String file
        +String text
        -Vec~usize~ line_starts
        +new(file, text)
        +locate(offset) SourceLoc
        +snippet(offset) str
    }

    class Token {
        +Tok tok
        +Span span
    }

    class SourceLoc {
        +String file
        +u32 line
        +u32 column
    }

    class Diagnostic {
        +Severity severity
        +DiagCode code
        +String message
        +Option~SourceLoc~ source
        +Option~InstancePath~ path
    }

    class Fail {
        +String desc
        +usize offset
        +DiagCode code
        +into_diag(source) Diagnostic
    }

    Source --> SourceLoc : "produce"
    Token --> Span : "contains"
    Fail --> Source : "locate and snippet"
    Fail --> Diagnostic : "build"
    SourceLoc --> Diagnostic : "optional location"
```

**图示来源**
- [span.rs:12-72](file://verilite-frontend/src/span.rs#L12-L72)
- [lex.rs:106-108](file://verilite-frontend/src/lex.rs#L106-L108)
- [parse.rs:52-76](file://verilite-frontend/src/parse.rs#L52-L76)
- [diag.rs:33-75](file://verilite-core/src/diag.rs#L33-L75)

### 依赖方向总结

| 依赖方向 | 说明 |
|---|---|
| `lex` → `Span` | 词法器产出带 `Span` 的 token 列表 |
| `parse` → `Span`、`Source` | 解析器消费 token span，并通过 `Source` 定位与取片段 |
| `elaborate` → `Span`、`Source` | 展开阶段直接从 AST 节点 span 求行列 |
| 前端 → 核心包 `SourceLoc` | 最终诊断使用核心包导出的位置类型 |
| `fail into_diag` → `Source::locate` | 统一诊断入口，避免各处重复写行列格式化 |

[本节不新增具体代码分析，以上来源已在上文列出]

## 性能注意事项

| 操作 | 时间复杂度 | 解释 |
|---|---|---|
| `Source::new` | O(n) | 一次完整扫描源码，只执行一次 |
| `Source::locate` | O(log r) + O(line) | `binary_search` 是对行数取对数；列计数按该行字符数线性进行 |
| `Source::snippet` | O(log r) + O(line) | 行查找同上；行切片扫描最多一条行 |
| 单次诊断 | 近似 O(log r + line) | 通常 far 小得多于全文 |
| n 条诊断 | O(n × (log r + average line)) | 与诊断数量不成全文线性放大关系 |

其中 `r` 为文件行数，`n` 为全文字节数。典型 Verilog 文件中单行长度远小于全文长度，因此每条诊断的成本非常低。真正的一次性代价集中在 `Source::new` 的行首表构建。

[本节提供通用性能说明，未分析新源文件]

## 故障排查指南

| 现象 | 可能原因 | 处理建议 |
|---|---|---|
| 行列总是指向文末 | 调用 `locate` 的偏移大于 `text.len()` | 确认 `span.start` / `span.end` 来自已有 token 或 AST 节点，不要随意增大 |
| 中文或 Emoji 列号看似偏大/偏小 | 列按 `chars().count()` 计算，不以字节计 | 这是预期行为，应与 IDE 的光标位置对齐 |
| 诊断没有行片段 | `snippet` 结果为空或只有空白 | 检查 `span` 是否指向换行符之后；`parse` 中会在非空时才拼接冒号和片段 |
| 行首位置异常 | 行首偏移表未包含某次换行 | 确认源码中的换行使用 `\n`，构造时按字符边界识别 |
| 多处诊断行列完全一致 | 多个 `Fail` 共享同一 offset | 分别检查词法错误或语法错误发生处的实际偏移 |
| 展开阶段行列不正确 | 使用了 AST 节点的错误边 | 优先使用声明节点或错误描述对应的 span 起点 |

**章节来源**
- [span.rs:47-72](file://verilite-frontend/src/span.rs#L47-L72)
- [parse.rs:64-76](file://verilite-frontend/src/parse.rs#L64-L76)

## 结论

`verilite-frontend/src/span.rs` 以极简设计解决了 Verilog 导入流程中的位置与诊断定位问题：

- 用字节偏移作为唯一可靠原始量。
- 用行首偏移表在构造时一次性算好行列索引。
- 用开区间 `Span` 让 token 与 AST 的区间组合自然清晰。
- 用 `locate` 提供永不失败的 1 基行列。
- 用 `snippet` 提供一致的出错行上下文。
- 把前端 `Span` / `Source` 与核心包 `SourceLoc` 分清楚：前者维护源码可溯源性，后者承担稳定输出契约。
- 通过 `parse::Fail::into_diag` 与展开器中的 `locate(...).into_diag(...)` 模式，形成统一诊断装配风格。

这套机制既满足 FR-VF-05 和 FR-VF-07，又在诊断数量增长时保持常量级的额外开销。

[本节为总结性内容，未直接分析特定源文件]

## 附录：最小示例路径

文档目标中要求的最小 Rust 示例，可按照以下源码路径逐步拼接实现：

| 步骤 | 参考路径 | 说明 |
|---|---|---|
| 构造 `Source` | [span.rs:25-45](file://verilite-frontend/src/span.rs#L25-L45) | 传入文件名与源码文本，内部构建行首偏移表 |
| 取得一段字节区间 | [span.rs:12-23](file://verilite-frontend/src/span.rs#L12-L23) | 用 `Span::new(start, end)` |
| 行首表构建 | [span.rs:31-44](file://verilite-frontend/src/span.rs#L31-L44) | 遍历字符并记录换行下一位置 |
| 定位行列 | [span.rs:47-64](file://verilite-frontend/src/span.rs#L47-L64) | 使用 `source.locate(offset)` |
| 取诊断行片段 | [span.rs:66-72](file://verilite-frontend/src/span.rs#L66-L72) | 使用 `source.snippet(offset)` |
| 统一诊断拼装 | [parse.rs:64-76](file://verilite-frontend/src/parse.rs#L64-L76) | 参考 `Fail::into_diag` |
| 展开诊断定位 | [elaborate.rs:52-62](file://verilite-frontend/src/elaborate.rs#L52-L62) | 参考 `unsupported_async_reset` |

如果需要最小可读程序骨架，可将这些片段组织为：读取输入文本 → `Source::new` → 用一个示例 `offset` 或 token `span.start` 调用 `locate` → 打印 `file / line / column` → 再用 `snippet` 打印出错行片段。该骨架直接复用仓库中原有的 `Source`、`Span` 与 `SourceLoc`，无需引入新的类型。

[本节仅给出路径指引，不包含代码内容]