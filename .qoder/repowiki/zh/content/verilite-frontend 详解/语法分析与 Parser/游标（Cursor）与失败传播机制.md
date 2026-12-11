# 游标（Cursor）与失败传播机制

<cite>
**本文档引用的文件**
- [parse.rs](file://verilite-frontend/src/parse.rs)
- [lib.rs](file://verilite-frontend/src/lib.rs)
- [lex.rs](file://verilite-frontend/src/lex.rs)
- [span.rs](file://verilite-frontend/src/span.rs)
- [diag.rs](file://verilite-core/src/diag.rs)
- [parse_tests.rs](file://verilite-frontend/src/parse_tests.rs)
</cite>

## 目录

1. [引言](#引言)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能考量](#性能考量)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)
10. [附录](#附录)

## 引言

`verilite-frontend` 是 Verilog 导入管线的前端，负责把文本源码转换成 `ast`。本文件 `parse.rs` 实现的是「手写递归下降 + 表达式优先级爬升」的解析器，其核心是一个**仅向前、不可回退的游标（cursor）**。

本文档聚焦于游标的内部数据结构、只读探测与消耗型 API 的语义边界、错误如何通过 `Result<_, Diagnostic>` 向上传播，以及 span（字节区间）如何从 token offset 翻译为 `Span` 并用于诊断定位。需要强调的是：P0 版本**不做错误恢复**——解析在第一个错误处立即停止，调用方只收到一条诊断。

## 项目结构

`parse.rs` 位于 `verilite-frontend/src`，通过 crate 内模块被 `import`（顶层入口 `import.rs`）与测试模块 `parse_tests.rs` 引用；`lib.rs` 仅暴露 `import` 这一对外 API，其余自 T2-07 起收口为 crate 内可见。

```mermaid
graph TB
    subgraph "verilite-frontend"
        Import["import.rs<br/>对外入口 import()"]
        Lib["lib.rs<br/>pub use import"]
        Parse["parse.rs<br/>Parser / Cursor"]
        Lex["lex.rs<br/>Tok / Token / lex()"]
        SpanMod["span.rs<br/>Source / Span"]
        Ast["ast.rs<br/>Ast / Module / Expr ..."]
    end
    subgraph "verilite-core"
        Diag["diag.rs<br/>DiagCode / Diagnostic / SourceLoc"]
    end
    Import --> Parse
    Import --> SpanMod
    Parse --> Lex
    Parse --> SpanMod
    Parse --> Ast
    Parse --> Diag
    Lib --> Import
```

**图表来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [parse.rs:1-30](file://verilite-frontend/src/parse.rs#L1-L30)
- [span.rs:1-20](file://verilite-frontend/src/span.rs#L1-L20)
- [diag.rs:1-75](file://verilite-core/src/diag.rs#L1-L75)

**章节来源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [parse.rs:1-30](file://verilite-frontend/src/parse.rs#L1-L30)

## 核心组件

### Parser 与 Fail：两个共享不变式的结构体

`Parser<'a>` 持有当前解析器的全部状态，是整个解析过程的驱动者：

| 字段 | 类型 | 含义 |
| --- | --- | --- |
| `source` | `&'a Source` | 原文章节引用，提供 `locate()` / `snippet()` |
| `toks` | `Vec<Token>` | 词法器产出的完整 token 序列，`Token = { tok, span }` |
| `pos` | `usize` | 当前消费指针，始终指向**下一个待读取**位置 |
| `brace_depth` | `usize` | `{}` 层数计数，限制拼接嵌套为一级 |

不变式：

1. `pos` 永远满足 `0 ≤ pos ≤ toks.len()`，且当 `pos == toks.len()` 时 `peek()` 必然返回 `Tok::Eof`。
2. `brace_depth` 在进入 `{` 之前递增、退出闭合前递减，保证 `reject_nested_concat()` 能正确拦截 `{a, {b, c}}` 这类二级拼接。
3. 所有构造节点使用的 `Span` 都取 `start..prev_end()` 形式的**开区间**，因此分号、逗号等分隔符不会被包进子树的 span。

辅助结构 `Fail` 承载一处语法失败的全部元信息：可读描述 `desc`、出错字节偏移 `offset`、`DiagCode::ParseError` 或 `UnsupportedSyntax`。它只有三个公开构造函数：`parse()`、`unsupported()` 和统一的 `at()`，其中 `at()` 是所有构造汇合点，确保偏移由 `Fail::into_diag` 统一交给 `Source::locate` 翻译。

`Fail::into_diag` 是关键转换点：它调用 `source.locate(offset)` 得到 `SourceLoc { file, line, column }`，然后拼接出形如「消息（文件名:行:列）」的诊断正文，再调用 `source.snippet(offset)` 取出所在行原文作为上下文片段，最后用 `Diagnostic::error(code, message)` 构造结果并把 `SourceLoc` 挂到 `diag.source` 上。

**章节来源**
- [parse.rs:28-40](file://verilite-frontend/src/parse.rs#L28-L40)
- [parse.rs:42-73](file://verilite-frontend/src/parse.rs#L42-L73)
- [parse.rs:80-94](file://verilite-frontend/src/parse.rs#L80-L94)

### 游标：O(1) 访问 token 与零开销定位

游标本身并不是独立类型，而是 `Parser` 上的一组方法族。它们全部基于 `self.toks[self.pos]` 直接下标访问，因此每次访问都是 **O(1)**，不需要滑动窗口或链表。

| 方法 | 返回值 | 语义说明 |
| --- | --- | --- |
| `peek()` | `&Tok` | 读取当前位置的 token 类型，不移动指针 |
| `peek_next()` | `&Tok` | 读取下一位置的 token，若已越界则钳制到末尾，保证永不 panic |
| `offset()` | `usize` | 返回当前 token 的 `span.start`，即它在源文件中的**字节偏移** |
| `cur_span()` | `Span` | 返回当前 token 的整段 span |
| `prev_end()` | `usize` | 返回上一个已消费 token 的 `span.end`；已在 `pos.saturating_sub(1)` 上做安全退一 |
| `bump()` | `Tok` | **消费**当前 token 并前进；到达末尾时停在 `Eof` 不再前进，故游标永不越界 |

`bump()` 的实现值得特别注意：它先用 `mem::replace` 把 `toks[pos].tok` 原地替换为 `Tok::Eof` 后再推进 `pos`。这一设计带来两点收益：

1. 对已经读过的 token 做二次 `peek()` 会得到 `Eof`，从而天然阻止任何「回读越界」的路径。
2. 即使解析器在 EOF 附近继续尝试消耗（例如 `module` 体内循环走到末尾），也不会让 `pos` 超出 `toks.len()`，避免了切片下标越界 panic。

`peek_next()` 同样做了防御：`(self.pos + 1).min(self.toks.len() - 1)` 保证索引始终合法，即便数组为空也能安全求值。

`is_p` / `is_kw` / `is_ident` 是只读探针，分别匹配字面量标点、关键字与标识符；`eat_p` / `eat_kw` 在前置判断为真时才调 `bump()`，返回 `bool`。`expect_p` / `expect_kw` 则是「必须成功」的版本：先拍快照记录 `cur_span()`，若 `eat_*` 失败则返回 `Unexpected` 类型的 `Fail`，携带期望字形而非实际 token。

```mermaid
flowchart TD
    Start(["调用 eat_p(p)"]) --> Check{"peek() == P(p) ?"}
    Check -->|是| Bump["调用 bump()<br/>mem::replace 换 Eof 并 pos++"]
    Check -->|否| RetFalse["返回 false"]
    Bump --> RetTrue["返回 true"]
    RetFalse --> End(["结束"])
    RetTrue --> End
```

**图表来源**
- [parse.rs:110-125](file://verilite-frontend/src/parse.rs#L110-L125)

**章节来源**
- [parse.rs:95-160](file://verilite-frontend/src/parse.rs#L95-L160)
- [lex.rs:110-130](file://verilite-frontend/src/lex.rs#L110-L130)

### 顶层入口 parse：从词法到 AST 的一次性打包

`parse(source)` 是整个解析单元的对外入口，流程非常线性：

1. 调用 `lex::lex(&source.text)`。若词法阶段就失败，立刻构造一个把 `DiagCode` 固定为 `DiagCode::ParseError` 的 `Fail`，包装成单元素 `Vec<Diagnostic>` 返回。
2. 若词法成功，以 `pos = 0`、`brace_depth = 0` 构造 `Parser`。
3. 调用 `parser.file()`，并用 `map_err` 把内部的单个 `Fail` 转成 `Vec<Diagnostic>`。

注意 `parse` 返回的是 `Vec<Diagnostic>` 而不是 `Result<_, Diagnostic>` —— 内部各 `parse_*` 方法统一返回 `PResult<T> = Result<T, Fail>`，`parse` 负责把第一条失败提升为上层可消费的向量形式。这种「单一失败即短路」的策略贯穿全解析器。

`file()` 方法本身也返回 `PResult<Ast>`：它循环扫描 token，忽略非 `module` 定义外的内容，直到遇到 `Tok::Eof` 或 `Tok::Directive`。如果完全没有 `module`，会返回一条特定文案的错误（要求至少一个模块）。模块体的收尾检查同样如此：循环内一旦碰到 `Tok::Eof`，立刻返回「缺 `endmodule`」的诊断，`break` 之后的逻辑不会继续构造 `Ast`。

**章节来源**
- [parse.rs:20-38](file://verilite-frontend/src/parse.rs#L20-L38)
- [parse.rs:301-350](file://verilite-frontend/src/parse.rs#L301-L350)

## 架构总览

下图展示 `parse()` 到首个 `Diagnostic` 产出的完整调用链，覆盖词法失败、语法定位与 span 翻译三个关键路径。

```mermaid
sequenceDiagram
    participant Caller as "调用方<br/>import / tests"
    participant Parse as "parse()"
    participant Lex as "lex::lex()"
    participant Parser as "Parser / file()"
    participant Fail as "Fail::into_diag()"
    participant Source as "Source::locate()"

    Caller->>Parse: parse(source)
    Parse->>Lex: lex(&source.text)
    alt 词法阶段失败
        Lex-->>Parse: Err(LexFail)
        Parse->>Parse: 构造 Fail{ code: DiagCode::ParseError }
        Parse->>Fail: into_diag(source)
        Fail->>Source: locate(offset)
        Source-->>Fail: SourceLoc(file,line,column)
        Fail-->>Parse: Diagnostic(error)
        Parse-->>Caller: Err(vec![Diagnostic])
    else 词法成功
        Lex-->>Parse: Ok(toks)
        Parse->>Parser: file()
        Parser->>Parser: expect_kw(Kw::Module) 等逐级下钻
        alt 遇到未期望 token
            Parser->>Fail: unexpected(expected)
            Fail-->>Parser: Fail{ desc, offset, code }
            Parser-->>Parse: Err(Fail)
            Parse->>Fail: into_diag(source)
            Fail->>Source: locate(offset) + snippet(offset)
            Fail-->>Parse: Diagnostic(error)
            Parse-->>Caller: Err(vec![Diagnostic])
        else 正常完成
            Parser-->>Parse: Ok(Ast)
            Parse-->>Caller: Ok(Ast)
        end
    end
```

**图表来源**
- [parse.rs:20-38](file://verilite-frontend/src/parse.rs#L20-L38)
- [parse.rs:42-73](file://verilite-frontend/src/parse.rs#L42-L73)
- [parse.rs:301-350](file://verilite-frontend/src/parse.rs#L301-L350)
- [span.rs:40-72](file://verilite-frontend/src/span.rs#L40-L72)

### 为什么不做错误恢复

代码注释明确写了「P0 不做错误恢复：解析停在第一个错误处」。原因有三：

1. **确定性**：只报第一条错误，测试与回归可以稳定断言唯一诊断，避免错误数量波动导致 flaky 用例。
2. **错位风险小**：因为游标一旦进入 `Err` 分支就不再消费 token，上层调用链一路 `?` 短路返回，后续 token 不会被错误地解释，从而把「错位报错位置」的概率降到最低。
3. **简单优先**：错误恢复需要保存多个回溯点（例如跳过整个块），而子集文法规模有限，单错误短路足以满足需求 FR-VF-07。

需要注意的边界情况：`parse` 返回 `Vec<Diagnostic>`，但 P0 承诺只有一条；`parse_tests.rs` 中 `fail_diag` 直接用 `assert_eq!(diags.len(), 1, ...)` 强制这一契约。

**章节来源**
- [parse.rs:1-7](file://verilite-frontend/src/parse.rs#L1-L7)
- [parse_tests.rs:35-70](file://verilite-frontend/src/parse_tests.rs#L35-L70)

## 详细组件分析

### 游标推进时序

以下时序图刻画了一次典型的 `if (...) <= ... ;` 分支解析过程：`stmt` → `nba_stmt` → `lhs` → `sel_opt` → `expr`，每一步都在合适的位置拍快照，随后才 `bump()`。

```mermaid
sequenceDiagram
    participant S as "stmt()"
    participant N as "nba_stmt()"
    participant L as "lhs()"
    participant E as "expr()"

    S->>S: peek() 判断 if
    S->>N: expect_p("(")
    S->>E: expr()
    E->>E: unary → primary → bump
    E-->>S: Expr
    S->>N: expect_le() 消耗 "<="
    N->>N: expect_p(";") 拍 cur_span → prev_end
    N->>N: bump() 吃掉分号后 pos++
    N-->>S: Nba{span: start..prev_end}
    S-->>S: wrap in Stmt::Cond
```

**图表来源**
- [parse.rs:880-920](file://verilite-frontend/src/parse.rs#L880-L920)
- [parse.rs:800-840](file://verilite-frontend/src/parse.rs#L800-L840)
- [parse.rs:100-135](file://verilite-frontend/src/parse.rs#L100-L135)

### consume 型 API 细节与 EOF 防护

- `ident()`：先拍 `cur_span()`，再判断 `peek()` 是否为 `Tok::Ident`；命中则克隆字符串并 `bump()`，否则返回 `unexpected("标识符")`。
- `expect_p` / `expect_kw`：与 `ident` 一致，只是期望字面量或关键字，失败时给出带具体字形的提示，例如「期望`,`，得到 …」或「关键字 `=`」。
- `expr_concat` / `lhs_concat`：消费 `{...}` 拼接块，闭括号作为 `close` 快照参与 span 计算；遇到 `}` 缺失时会走到 `expect_p` 并回到最外层返回 `Err(Fail)`。

关于 EOF 防护的关键点集中在 `bump()`：当 `pos + 1 >= self.toks.len()` 时不推进 `pos`，因此游标会停留在末尾。下游任意「再次读取」都会拿到已被替换成 `Eof` 的占位 token，从而触发 `Tok::Eof` 分支（例如 `file()` 主循环的 break、`module()` 结尾的「缺 `endmodule`」判断）。

```mermaid
flowchart TD
    Enter(["bump() 被调用"]) --> Replace["mem::replace: 用 Tok::Eof 暂存原 tok"]
    Replace --> Check{"pos + 1 < len ?"}
    Check -->|是| Inc["pos += 1"]
    Check -->|否| Stay["pos 不动，留在末尾"]
    Inc --> Return["返回原 tok"]
    Stay --> Return
    Return --> Done(["返回"])
```

**图表来源**
- [parse.rs:118-125](file://verilite-frontend/src/parse.rs#L118-L125)

**章节来源**
- [parse.rs:162-200](file://verilite-frontend/src/parse.rs#L162-L200)
- [parse.rs:1140-1200](file://verilite-frontend/src/parse.rs#L1140-L1200)
- [parse.rs:315-345](file://verilite-frontend/src/parse.rs#L315-L345)

### Span 与诊断定位的翻译链

token 自身携带 `Span { start, end }`（来自词法器），解析期只需记录 `start` 并通过 `prev_end()` 获取右边界，形成半开区间。真正翻译成「文件 / 行 / 列」靠的是 `Source::locate`：

1. 构建 `Source` 时一次性扫描全文，收集每行开头的字节偏移表 `line_starts`。
2. `locate(offset)` 先对 `offset` 做 `min(text.len())` 钳制，再用 `binary_search` 反查行号，最后按字符数算列（而非按字节），因此中文/宽字符也能正确计列。
3. `snippet(offset)` 从行首跳到 `\n`，再 `trim_end_matches(['\r',' ','\t'])` 取出无尾白白的行原文。

`Fail::into_diag` 把两者串联：`describe(peek())` 产出人话形式（如 `` 标识符 `x` ``、`` `<=` ``、`文件结尾`），拼成诊断正文，再通过 `source.locate` 填充 `diag.source`。测试 `every_diagnostic_carries_file_line_and_column_in_the_message` 同时断言 `loc.file == "bad.v"` 且消息中包含 `（bad.v:行:列）`。

**章节来源**
- [span.rs:1-73](file://verilite-frontend/src/span.rs#L1-L73)
- [parse.rs:56-73](file://verilite-frontend/src/parse.rs#L56-L73)
- [parse.rs:1185-1205](file://verilite-frontend/src/parse.rs#L1185-L1205)
- [parse_tests.rs:790-815](file://verilite-frontend/src/parse_tests.rs#L790-L815)

### 嵌套深度与拼接限制

`brace_depth` 只在两处修改：`lhs()` 进入 `{` 时 `+1` 并包裹 `lhs_concat`，`primary()` 进入 `{` 时 `+1` 并包裹 `expr_concat`，各自在返回前 `−1`。配合 `reject_nested_concat()`，只要 `brace_depth > 0` 就拒绝「拼接套拼接」；`reject_replication()` 结合 `peek()` / `peek_next()` 检测 `{N{a}}` 形式的复制拼接。这些检查返回 `Fail::unsupported(...)`，属于「合法 Verilog 但不属导入子集」的情形，码为 `DiagCode::UnsupportedSyntax`。

```mermaid
stateDiagram-v2
    [*] --> 空闲
    空闲 --> 解析中 : "file() 开始"
    解析中 --> 解析中 : "消费 module / item / expr"
    解析中 --> 遇错 : "eat_p / expect_p / ident 失败"
    解析中 --> 完成 : "到达 Eof 且模块完整"
    遇错 --> 完成 : "short-circuit 返回第一条诊断"
    完成 --> [*]
```

**图表来源**
- [parse.rs:301-350](file://verilite-frontend/src/parse.rs#L301-L350)
- [parse.rs:1145-1210](file://verilite-frontend/src/parse.rs#L1145-L1210)

### 构造函数与顶层入口的关系

`Parser` 没有单独的 `new` 方法，而是在 `parse()` 内联构造；`file()` 是 `Parser` 上唯一的「顶层解析」入口，对应 `file & ast` 概念。`with_error_recovery` 在当前仓库中**不存在**——搜索 `with_error_recovery` 与 `error_recovery` 均无命中。这意味着不存在「开启/关闭错误恢复」的配置项，P0 的短路策略是硬编码的。

```mermaid
classDiagram
    class Parser {
        +source: &Source
        +toks: Vec~Token~
        +pos: usize
        +brace_depth: usize
        +peek() Tok
        +peek_next() Tok
        +offset() usize
        +cur_span() Span
        +prev_end() usize
        +bump() Tok
        +is_p(p) bool
        +eat_p(p) bool
        +expect_p(p) PResult
        +is_kw(kw) bool
        +eat_kw(kw) bool
        +expect_kw(kw) PResult
        +ident() PResult
        +file() PResult
        +module() PResult
        +item(out) PResult
    }
    class Fail {
        +desc: String
        +offset: usize
        +code: DiagCode
        +parse(desc, offset) Fail
        +unsupported(desc, offset) Fail
        +at(code, desc, offset) Fail
        +into_diag(source) Diagnostic
    }
    class Source {
        +file: String
        +text: String
        +line_starts: Vec~usize~
        +new(file, text) Source
        +locate(offset) SourceLoc
        +snippet(offset) str
    }
    class Diagnostic {
        +severity: Severity
        +code: DiagCode
        +message: String
        +source: Option~SourceLoc~
        +path: Option~InstancePath~
        +error(code, message) Diagnostic
    }
    Parser --> Fail : "产生"
    Fail --> Diagnostic : "into_diag"
    Fail --> Source : "locate + snippet"
    Parser --> Source : "借用"
```

**图表来源**
- [parse.rs:80-94](file://verilite-frontend/src/parse.rs#L80-L94)
- [parse.rs:42-73](file://verilite-frontend/src/parse.rs#L42-L73)
- [span.rs:30-72](file://verilite-frontend/src/span.rs#L30-L72)
- [diag.rs:13-75](file://verilite-core/src/diag.rs#L13-L75)

**章节来源**
- [parse.rs:1-30](file://verilite-frontend/src/parse.rs#L1-L30)
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [parse.rs:80-94](file://verilite-frontend/src/parse.rs#L80-L94)

## 依赖关系分析

`parse.rs` 的依赖方向很清晰：向上依赖词法（`lex`）、位置（`span`）与诊断码（`verilite_core`），向下生成 AST 类型。

```mermaid
graph LR
    Parse["parse.rs"] --> Lex["lex.rs<br/>Tok / Kw / Base / Token / lex()"]
    Parse --> Span["span.rs<br/>Source / Span"]
    Parse --> Ast["ast.rs<br/>全部 AST 节点"]
    Parse --> Core["verilite-core<br/>DiagCode / Diagnostic / Edge"]
    Tests["parse_tests.rs"] --> Parse
    Import["import.rs"] --> Parse
```

**图表来源**
- [parse.rs:9-16](file://verilite-frontend/src/parse.rs#L9-L16)
- [lex.rs:1-20](file://verilite-frontend/src/lex.rs#L1-L20)
- [span.rs:1-10](file://verilite-frontend/src/span.rs#L1-L10)

不存在循环依赖：`parse` 不反向引用 `ast` 以外的上层模块；`ast` 也不引用 `parse`。`lex` 只依赖 `span`，`span` 只依赖 `verilite-core` 的 `SourceLoc`，单向链条完整。

**章节来源**
- [parse.rs:9-16](file://verilite-frontend/src/parse.rs#L9-L16)
- [lex.rs:1-20](file://verilite-frontend/src/lex.rs#L1-L20)

## 性能考量

- **O(1) 游标访问**：所有 `peek` / `offset` / `cur_span` / `peek_next` 都是通过 `Vec` 下标，没有迭代器或查找。
- **span 映射惰性化**：行列仅在 `Fail::into_diag` 中被计算一次，且 `Source` 的行首表在构造时一次性算好，避免了每条诊断重新扫全文。
- **token 就地替换**：`bump()` 使用 `mem::replace` 原地换掉 token，避免分配临时 `Vec`；`Tok::Eof` 占位保证了越界保护的成本是常数。
- **短路与提前返回**：`file()` / `module()` 遇到 `Tok::Eof` 立即 `break`，不会无谓遍历剩余 token。
- **空间成本**：`toks` 是一次性分配完整的词法产物，整体 O(n)。若输入极大，瓶颈主要在 `lex` 而非解析。

## 故障排查指南

### 常见问题一：错位报错位置

**症状**：诊断指向了错误的行列或 token。

**原因定位思路**：

1. 确认报错处的 `Fail` 由哪条路径构造。如果是 `unexpected`，偏移取的是 `self.offset()`，即**当前 token 的起点**，语义是「这里该有某物，却得到了别的」。
2. 如果是 `directive_fail` / `reserved_fail`，偏移传的是调用点记录的 `start`（通常是块起点），此时消息中可能包含更丰富的上下文。
3. 若怀疑 span 范围不对，检查该节点的 span 是否使用了 `Span::new(start, self.prev_end())` —— `prev_end()` 依赖上一个已成功消费的 token，若中间缺少 `bump()`，span 会偏短。

**验证手段**：`parse_tests.rs` 中 `compiler_directive_is_rejected` 断言 `diag.source.unwrap().line == 1`；`unknown_character_is_a_syntax_error_with_line_and_column` 断言 `(line, column) == (2, 15)`；`missing_semicolon_points_at_the_next_token` 断言行号为 3 且消息含 `` `;` ``。

### 常见问题二：未消耗的 token 残留

**症状**：解析成功但 AST 与实际源码不符，或调试时看到多余的 token 未被识别。

**根因**：某个 `parse_*` 分支在 `eat_p` / `eat_kw` 返回 `false` 后既没有 `return Err(...)` 也没有吞掉该 token 就直接 `break` 循环，导致循环退出时 `pos` 停留在异常 token 处，上层 `file()` 的 `Tok::Eof` 判断走不到，最终落到「顶层只允许 `module` 定义」之类的兜底错误。

**修复要点**：所有 `eat_p` 分支都必须有明确的 `if !self.eat_p(...)` 处理分支，并在其中 `break`、`continue` 或返回错误。对比 `param_block`、`port_list`、`ansi_ports` 的写法，它们都以 `if !self.eat_p(",") { break }` 收尾。

### 常见问题三：嵌套深度超出限制时的行为

**现象**：输入 `{a, {b, c}}` 或 `{N{a}}` 时报错。

**行为**：`reject_nested_concat()` 检测到 `brace_depth > 0`，立即返回 `Fail::unsupported`；`reject_replication()` 通过 `at_replication()` 检测到 `Num/Ident` 后紧跟 `{`，同样返回 `UnsupportedSyntax`。二者都不推进游标，错误立刻冒泡，`file()` 捕获后终止解析。

**注意**：`brace_depth` 是 `Parser` 字段，跨语句边界共享，因此同一个模块内的多次拼接之间不会互相干扰（每次 `{}` 解析前后严格对称增减）。

### 常见问题四：EOF 附近的崩溃或静默

**现象**：`module m(input a); assign a = 1'b0;` 缺少 `endmodule` 时报告错误而非 panic。

**机制**：`module()` 的循环中先 `peek()`，若为 `Tok::Eof` 则返回「缺 `endmodule`」错误；此后 `prev_end()` 用 `saturating_sub(1)` 保底，`bump()` 不越界。`peek_next()` 用 `.min(len()-1)` 保底。三者共同构成 EOF 区的三重保险。

**验证**：`missing_endmodule_is_a_syntax_error_at_end_of_file` 断言诊断为 `ParseError`、消息含 `endmodule`、行号为 3。

**章节来源**
- [parse_tests.rs:752-780](file://verilite-frontend/src/parse_tests.rs#L752-L780)
- [parse.rs:315-345](file://verilite-frontend/src/parse.rs#L315-L345)
- [parse.rs:1145-1210](file://verilite-frontend/src/parse.rs#L1145-L1210)

## 结论

`parse.rs` 的游标设计以最小代价实现了三种目标：**O(1) 的 token 访问**、**精确的 span 区间**、以及**一次失败即短路**的传播路径。`Parser` 的 `pos` 指针与 `bump()` 的原地 Eof 占位共同保证了游标永不越界；`Fail::into_diag` 把字节偏移经 `Source::locate` 翻译为人类可读的文件:行:列，并以 `diag.source` 附加结构化定位；`DiagCode::ParseError` 与 `UnsupportedSyntax` 的二分则让「语法错误」与「子集外用法」在诊断层面泾渭分明。由于不存在 `with_error_recovery`，P0 版本的错误恢复能力为零——这既是取舍也是约束：调用方拿到唯一 `Diagnostic` 后无法继续解析，但也因此避免了错误恢复可能带来的错位放大问题。

## 附录

### 相关设计文档索引

- 设计 §7.6：手写递归下降 + 优先级爬升的路线选择。
- 设计 §9.2：`UnsupportedSyntax` 与 `ParseError` 两类诊断码分工。
- 设计 §4.6.4：运算符、常量与保留字子集清单，是 `excluded_binop` 与 `check_lit` 的依据。
- 需求 FR-VF-07：诊断须附带文件/行/列与出错行原文。
- 需求 FR-VF-01/02：导入子集的语法范围，决定各类 `Fail::unsupported` 文案。

### 典型用例速查

| 输入形态 | 期望结果 | 诊断码 | 参考测试 |
| --- | --- | --- | --- |
| 合法的 `module` 实例化 | 解析成功，AST 含实例 | — | `v1_module_instantiation_uses_named_connections` |
| 编译指令 `` `define `` | 解析失败 | `UnsupportedSyntax` | `compiler_directive_is_rejected` |
| 模块实例缺少实例名 | 解析失败 | `ParseError` | `unnamed_module_instance_is_a_syntax_error` |
| 缺少 `endmodule` | 解析失败 | `ParseError` | `missing_endmodule_is_a_syntax_error_at_end_of_file` |
| 缺少分号 | 解析失败 | `ParseError` | `missing_semicolon_points_at_the_next_token` |
| 未识别字符 | 解析失败 | `ParseError` | `unknown_character_is_a_syntax_error_with_line_and_column` |
| 未结束的块注释 | 解析失败 | `ParseError` | `unterminated_block_comment_is_a_syntax_error` |
| 空文件 | 解析失败 | `ParseError` | `empty_file_is_a_syntax_error` |

**章节来源**
- [parse_tests.rs:1-30](file://verilite-frontend/src/parse_tests.rs#L1-L30)
- [parse_tests.rs:752-815](file://verilite-frontend/src/parse_tests.rs#L752-L815)