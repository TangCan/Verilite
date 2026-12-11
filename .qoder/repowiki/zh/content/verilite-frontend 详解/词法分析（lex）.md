# 词法分析（lex）

<cite>
**本文档引用的文件**
- [lex.rs](file://verilite-frontend/src/lex.rs)
- [span.rs](file://verilite-frontend/src/span.rs)
- [parse.rs](file://verilite-frontend/src/parse.rs)
- [lib.rs](file://verilite-frontend/src/lib.rs)
- [diag.rs](file://verilite-core/src/diag.rs)
- [parse_tests.rs](file://verilite-frontend/src/parse_tests.rs)
- [Cargo.toml](file://verilite-frontend/Cargo.toml)
</cite>

## 目录

1. [设计定位](#设计定位)
2. [核心类型](#核心类型)
3. [数字字面量解析规则](#数字字面量解析规则)
4. [KEYWORDS 与 RESERVED 的关系](#keywords-与-reserved-的关系)
5. [源码偏移与 Span 的配合方式](#源码偏移与-span-的配合方式)
6. [与后续模块的调用关系](#与后续模块的调用关系)
7. [常见问题与边界情况](#常见问题与边界情况)
8. [词法分析时序示意](#词法分析时序示意)
9. [`module m(input a); output b; endmodule` 的词法输出示意](#module-minput-a-output-b-endmodule-的词法输出示意)
10. [附录：诊断码来源对照](#附录诊断码来源对照)

## 设计定位

`verilite-frontend` 是 Verilog 导入通道的第一站，其对外只暴露 `import`。按照 [lib.rs](file://verilite-frontend/src/lib.rs) 的声明，`lex`、`parse`、`elaborate` 等模块均收口为 crate 内部可见；[Cargo.toml](file://verilite-frontend/Cargo.toml) 表明该 crate 依赖 `verilite-core`，用于产出带严重级别、错误码和定位信息的 `Diagnostic`。

`lex` 的设计目标非常克制：**只做切 token，不做语法决策**。这一点在 `lex.rs` 的文件头部注释中被明确写出——它不判断某个标识符是否属于本仓库支持的导入子集，也不对字符串、编译指令做“这是非法内容”的判断。因此，合法 Verilog 但不在本项目支持范围内的语句（例如 `case`、`/`、`&&`、`bufif1`、字符串、各种 ` \` `define` 一类的编译指令）依然会产出一个合法的 `Token`；真正决定是否拒绝的是下一层 `parse`，并统一使用 `UnsupportedSyntax` 这一诊断码。

与之区分的是“不是合法 Verilog”的情形：注释没有收尾的 `*/`、字符串缺少闭合引号、字符串跨行、数字字面量形式不完整，这些会返回 `LexFail`，再被 `parse` 转成 `DiagCode::ParseError`。两种码的职责分工遵循设计 §9.2。

这种“词法阶段保持宽容、语法阶段负责约束”的做法带来三个直接好处：

- 错误消息能准确回显源码中的原始关键字与保留字；
- 同一个标识符在不同上下文下可以被同一份 lex 表消费，而不需要把全部 IEEE 保留字硬编码进解析器；
- 词法器自身可以独立测试（输入文本 → token 序列），语法失败由单独的 parse 测试覆盖。

**本节源**
- [lib.rs:1-14](file://verilite-frontend/src/lib.rs#L1-L14)
- [lex.rs:1-5](file://verilite-frontend/src/lex.rs#L1-L5)
- [Cargo.toml:1-10](file://verilite-frontend/Cargo.toml#L1-L10)

## 核心类型

### Token 与 Tok

最外层包装是 `Token { tok: Tok, span: Span }`。`Token` 本身不包含值语义，它只是“一个 token + 一段源码区间”的记录，真正的语义集中在 `Tok` 中。

`Tok` 的成员及用途如下：

| `Tok` 成员 | 含义 | 典型来源 |
|---|---|---|
| `Ident(String)` | 普通标识符 | 非关键字、非保留字的标识符 |
| `Kw(Kw)` | 子集关键字 | `classify` 命中 `KEYWORDS` |
| `Reserved(String)` | IEEE 保留字 | 命中 `RESERVED` 或带 `$` 的系统任务名 |
| `Num(Num)` | 数字字面量 | `lex_number` |
| `P(&'static str)` | 标点 / 运算符 | `PUNCT` 最长匹配 |
| `Str(String)` | 双引号字符串字面量 | `"` 开头、无换行的字符串 |
| `Directive(String)` | 编译指令 | `` ` `` 开头的标识符片段 |
| `Eof` | 结尾哨兵 | `lex` 末尾强制追加 |

其中 `P` 指向 `'static str` 字面量，目的是让常见运算符（如 `+`、`=`、`,`）避免重复分配字符串；而用户输入的标识符、保留字、字符串、编译指令必须持有拷贝，因为它们可能指向任意输入文本。

### Kw 关键字集合

`Kw` 表示文法实际用到的关键字，共 27 个：

`Module`、`EndModule`、`Input`、`Output`、`Inout`、`Wire`、`Reg`、`Parameter`、`Localparam`、`Assign`、`Always`、`PosEdge`、`NegEdge`、`If`、`Else`、`Begin`、`End`、`And`、`Nand`、`Or`、`Nor`、`Xor`、`Xnor`、`Not`、`Buf`。

`Kw` 提供了 `word()` 方法，用于把枚举值还原成源代码形式的字符串。这个方法与 `KEYWORDS` 表的数据同步维护，当新增关键字时必须同时更新两处：枚举变体、`word` match、`KEYWORDS` 元组以及（如有必要）解析器的分支处理。

### Base 与 Num

`Base` 是一个四值枚举：`Bin`、`Oct`、`Dec`、`Hex`，对应前缀字母 `b`、`o`、`d`、`h`。注意八进制虽然在 `Base` 中可识别，但在解析阶段被判定为不属于子集。

`Num` 包含四个字段：

| 字段 | 类型 | 含义 |
|---|---|---|
| `width` | `Option<u32>` | 位宽前缀的值；`None` 表示无位宽十进制整数 |
| `base` | `Base` | 数值基数 |
| `digits` | `String` | 去掉下划线后的数值段，保留大小写与 `x` / `z` / `?` |
| `signed` | `bool` | 是否出现 `s` / `S` 修饰符；由解析器拒收 |

关于 `digits`：文档要求下划线在 `digits` 中保留，但当前实现会在构造 `Num` 时把 `_` 过滤掉，仅保留 `x`、`Z`、`z`、`?` 等非数字字符。这意味着 `32'h_aA__` 这类写法在词法阶段会被规范化，`digits` 不会携带下划线；若测试期望看到下划线，需要调整 `is_num_char` 与 `digits` 收集逻辑。

### LexFail

`LexFail { desc: String, offset: usize }` 描述词法阶段的失败原因及其字节偏移。它不持有任何 AST 信息，因为此时根本没有语法结构；`parse` 会把 `LexFail` 整体封装进 `Fail`，再转换为 `DiagCode::ParseError`，并借助 `Span.locate` 得到文件 / 行 / 列。

**本节源**
- [lex.rs:12-31](file://verilite-frontend/src/lex.rs#L12-L31)
- [lex.rs:33-53](file://verilite-frontend/src/lex.rs#L33-L53)
- [lex.rs:55-97](file://verilite-frontend/src/lex.rs#L55-L97)
- [lex.rs:99-140](file://verilite-frontend/src/lex.rs#L99-L140)

## 数字字面量解析规则

`lex_number` 是数字解析的唯一入口，其行为按以下顺序工作：

1. 从当前位置读取形如 `[0-9_]` 的宽度前缀，累积到 `width_s`，直到遇到非数字、非下划线的字符。
2. 若紧接着一个 `'`，则尝试进入“带基数字面量”分支：
   - 可选地消费 `s` / `S`，置 `signed = true`；
   - 用 `base_letter` 解析一位基数字母，映射到 `Base`；
   - 从基数字母后开始消费符合 `is_num_char(base)` 的字符，记起始下标 `d0`；
   - 若 `d0 == k`（即没有读到任何数位），返回 `None`，词法器向上抛出“数字字面量形式不完整”。
   - `digits` 由 `bytes[d0..k]` 过滤下划线得到；`width` 由 `width_s` 过滤下划线后 `parse::<u32>()` 得到，失败也返回 `None`。
3. 若无基数字母，则回退为“无位宽十进制整数”：`digits` 取 `width_s` 中去掉下划线的结果；若结果为空，返回 `None`。否则返回 `width = None`、`base = Base::Dec`。

下表总结不同输入的归一化结果：

| 输入片段 | `width` | `base` | `digits` | `signed` |
|---|---|---|---|---|
| `8'hFF` | `Some(8)` | `Hex` | `FF` | `false` |
| `32'sb0001` | `Some(32)` | `Bin` | `0001` | `true` |
| `10'd10` | `Some(10)` | `Dec` | `10` | `false` |
| `2'b1_0` | `Some(2)` | `Bin` | `10` | `false` |
| `123` | `None` | `Dec` | `123` | `false` |
| `_8'hA` | `Some(8)` | `Hex` | `A` | `false` |
| `b1` | `None` | — | 解析失败，抛 `LexFail` | — |
| `123'X` | `Some(123)` | — | 解析失败（无合法基数） | — |

关键结论：

- 八进制确实能被识别（`Base::Oct`），但 `RESERVED` 表中并不含 `oct` 相关分支之外的特殊处理，真正的拒绝发生在 parse 层。
- 不带前缀纯数字一定是 `Base::Dec` 且 `width = None`；`parse` 据此推断其为十进制常量。
- `signed` 只在 `signed` 修饰符存在时为 `true`；P0 中该修饰符属于不支持语法，由解析器拒绝。
- 下划线参与宽度与数位的识别，但最终写入 `digits` 时被剥离。

```mermaid
flowchart TD
    Start(["lex_number(bytes, i)"]) --> Width["读取宽度<br/>[0-9_]*"]
    Width --> CheckQuote{"下一个字符是 '<br/>' ?"}
    CheckQuote -->|是| Signed{"是 's' 或 'S' ?"}
    Signed -->|是| SkipSigned["跳过 's'"]
    Signed -->|否| TryBase["读取基数位"]
    SkipSigned --> TryBase
    TryBase --> ValidBase{"是 b/o/d/h ?"}
    ValidBase -->|否| DecFallback["回退为无位宽十进制"]
    ValidBase -->|是| CollectDigits["按 is_num_char(base) 读数位"]
    CollectDigits --> DigitsEmpty{"d0 == k ?"}
    DigitsEmpty -->|是| Fail["返回 None"]
    DigitsEmpty -->|否| BuildNum["构建 Num(width,<br/>base, digits, signed)"]
    DecFallback --> DecDigits["去掉下划线"]
    DecDigits --> DecEmpty{"为空 ?"}
    DecEmpty -->|是| Fail
    DecEmpty -->|否| BuildDec["返回 base=Dec, width=None"]
    BuildNum --> End(["返回 (end, Num)"])
    BuildDec --> End
    Fail --> End
```

**图源**
- [lex.rs:430-495](file://verilite-frontend/src/lex.rs#L430-L495)
- [lex.rs:497-529](file://verilite-frontend/src/lex.rs#L497-L529)

**本节源**
- [lex.rs:430-495](file://verilite-frontend/src/lex.rs#L430-L495)
- [lex.rs:497-529](file://verilite-frontend/src/lex.rs#L497-L529)
- [lex.rs:330-360](file://verilite-frontend/src/lex.rs#L330-L360)

## KEYWORDS 与 RESERVED 的关系

`lex.rs` 中存在两张静态表，决定标识符最终落到 `Kw` 还是 `Reserved`：

- `KEYWORDS: &[(Kw, &str)]`：本项目支持的关键字，约 27 项。
- `RESERVED: &[&str]`：合法 Verilog 但不属于导入子集的 IEEE 保留字。

两者的查找顺序是固定的：先遍历 `KEYWORDS`，命中则返回 `Tok::Kw(...)`；否则查 `RESERVED`，命中则返回 `Tok::Reserved(word.into())`；两者都不命中才是 `Tok::Ident(word.into())`。

| 分类 | 落入的 `Tok` 变体 | 下游行为 |
|---|---|---|
| 子集关键字 | `Kw(Kw)` | 解析器按具体关键字分支构建 AST |
| IEEE 保留字 | `Reserved(String)` | 原样回显供诊断使用，随后被解析器报 `UnsupportedSyntax` |
| 系统任务 / 其它标识符 | `Ident(String)` 或 `Reserved(String)` | 见下文 `$` 规则 |

一个值得注意的例外：凡是以 `$` 开头的标识符（例如 `$display`）不进入 `classify`，而是直接被包装为 `Tok::Reserved(word)`。这样做的好处是系统任务在诊断和回显时具有唯一特征，同时避免把所有 $ 开头的名字都当成普通标识符处理。

这张表的维护责任清晰：新增受支持关键字只需改 `Kw` 枚举、`word`、`KEYWORDS`；新增被拒绝但仍需回显的保留字只需追加到 `RESERVED`。

```mermaid
flowchart LR
    Word["标识词语义串"] --> FirstCheck{"在 KEYWORDS 中 ?"}
    FirstCheck -->|是| KwTok["Tok::Kw(Kw)"]
    FirstCheck -->|否| ReserveCheck{"在 RESERVED 中 ?"}
    ReserveCheck -->|是| ResTok["Tok::Reserved(String)"]
    ReserveCheck -->|否| IdTok["Tok::Ident(String)"]
    Dollar["以 $ 开头的标识符"] --> ReservedFirst["Tok::Reserved(String)"]
```

**图源**
- [lex.rs:362-405](file://verilite-frontend/src/lex.rs#L362-L405)
- [lex.rs:142-200](file://verilite-frontend/src/lex.rs#L142-L200)

**本节源**
- [lex.rs:142-200](file://verilite-frontend/src/lex.rs#L142-L200)
- [lex.rs:362-405](file://verilite-frontend/src/lex.rs#L362-L405)

## 源码偏移与 Span 的配合方式

`Span { start: usize, end: usize }` 定义为“左闭右开”的字节区间，定义于 [span.rs](file://verilite-frontend/src/span.rs)。它只记录两个 `usize`，没有任何文本引用，因此可以在词法阶段安全地构造并在语法阶段传递。

为什么用**字节偏移**而不是字符位置？原因在于 `Source::locate` 和 `Source::snippet` 均以字节偏移作为输入：

- `Source::new` 在构造时扫描全文 `\n`，建立“行首字节偏移 → 行号”索引 `line_starts`，只扫一遍；
- `Source::locate` 用二分查找找到所在行，再用该行首到偏移之间的 `chars().count() + 1` 计算列；
- `Source::snippet` 同理，定位出错行原文并去除右侧空白。

这样做的收益很直接：**偏移是解析期唯一可靠的量**，行列一律在需要报告诊断时才计算，避免每条诊断都重新扫描整份源码。同时，`locate` 会把越界偏移钳制到 `text.len()`，保证定位永不失败——这对 fuzzing 场景尤其重要。

在 `lex` 中，由于内部循环工作在 `char` 下标上（为了正确处理 UTF-8 编码的多字节字符），所以需要先建一张“char 下标 → 字节偏移”的 `offsets` 映射表：每读一个 char 就把它当前的 UTF-8 起始字节加入表，最后补上全文长度。词法阶段生成的所有 `Span` 都通过 `at(i)` 把 char 下标换算成字节偏移。这样 `lex` 不需要关心 UTF-8 细节，只需要知道“这段 token 占了多少 bytes”。

| 名称 | 单位 | 取值范围 | 主要消费者 |
|---|---|---|---|
| `Span.start` | 字节 | [0, text.len()] | 定位、行切片 |
| `Span.end` | 字节 | [0, text.len()] | 区间计算、分隔符外提 |
| `offset`（`LexFail`） | 字节 | [0, text.len()] | 转为 `Diagnostic.source` |
| `Offset`（内部 `at`） | 字节 | [0, text.len()] | 构造 `Span` |
| 游标 `i` | char | [0, chars().len()] | lex 主循环 |

**本节源**
- [span.rs:12-73](file://verilite-frontend/src/span.rs#L12-L73)
- [lex.rs:200-225](file://verilite-frontend/src/lex.rs#L200-L225)

## 与后续模块的调用关系

整个导入链是 `parse(source) → lex(source.text) → 语法制导的错误/AST`。

`parse.rs` 的入口函数接收 `&Source`，立即调用 `lex::lex(&source.text)`。这里有一个关键行为：一旦 `lex` 返回 `Err(LexFail)`，`parse` 不继续执行任何语法动作，直接把失败转换成一条 `DiagCode::ParseError` 诊断。也就是说，**词法失败与语法失败最终共享同一个 `Diagnostic` 出口**，只有 `code` 字段不同：

- 词法阶段无法识别的结构（注释未闭合、字符串未闭合、非法字符）→ `ParseError`；
- 语法阶段遇到合法但不是子集语法的内容（例如保留了 `always_comb`、`for`、`assign` 之外的更多构造）→ `UnsupportedSyntax`。

`parse` 内部还有两套诊断辅助：

- `Fail::parse(desc, offset)`：固定用 `DiagCode::ParseError`；
- `Fail::unsupported(desc, offset)`：固定用 `DiagCode::UnsupportedSyntax`；
- `Fail::into_diag(self, source)`：共用一处定位与拼装逻辑，先用 `source.locate(offset)` 得行列，再用 `source.snippet(offset)` 取得错行原文并拼入消息；消息格式为“人话描述（文件:行:列）”加上可能的原文片段。

`Parser` 结构体持有 `source` 引用、token 向量、游标 `pos` 和 `{}` 层数 `brace_depth`。它的若干访问器体现了“词法 + 语法协作”的细节：

| 方法 | 作用 | 依赖词法的哪一部分 |
|---|---|---|
| `peek()` | 看当前 token | `toks[pos].tok` |
| `bump()` | 吃掉并前进；到 `Eof` 时停在末端 | 通过改写为 `Tok::Eof` 保证游标永不越界 |
| `offset()` | 当前 token 的 `span.start` | 用于 `Fail` 的字节偏移 |
| `prev_end()` | 上一个已消费的 `span.end` | 节点区间不含分隔符时精确收敛 |
| `expect_kw(kw)` | 消耗关键字并报错 | 借助 `Kw::word()` 生成期望消息 |
| `expect_p(p)` | 消耗标点并报错 | 同上 |

这套设计保证了 token 的 `span` 就是最终 AST 节点在源码中的坐标来源。

```mermaid
sequenceDiagram
    participant Caller as "调用方"
    participant Parse as "parse.parse(source)"
    participant Lex as "lex::lex(text)"
    participant Source as "Source"
    participant Diag as "Diagnostic"

    Caller->>Parse: "parse(source)"
    Parse->>Lex: "lex(&source.text)"
    alt lex 成功
        Lex-->>Parse: "Vec<Token>（含 Eof）"
        Parse->>Parse: "构造 Parser，初始化 pos 与 brace_depth"
        Parse->>Source: "locate / snippet（需要时报错时）"
        Parse-->>Caller: "Ok(Ast)"
    else lex 失败
        Lex-->>Parse: "Err(LexFail)"
        Parse->>Parse: "Fail{code=ParseError,...}"
        Parse->>Source: "locate(fail.offset)"
        Source-->>Parse: "文件 / 行 / 列"
        Parse->>Diag: "Diagnostic.error(ParseError, message)"
        Parse-->>Caller: "Err([Diag])"
    end
```

**图源**
- [parse.rs:24-70](file://verilite-frontend/src/parse.rs#L24-L70)
- [parse.rs:72-118](file://verilite-frontend/src/parse.rs#L72-L118)
- [lex.rs:200-225](file://verilite-frontend/src/lex.rs#L200-L225)

**本节源**
- [parse.rs:24-70](file://verilite-frontend/src/parse.rs#L24-L70)
- [parse.rs:72-118](file://verilite-frontend/src/parse.rs#L72-L118)
- [parse.rs:134-190](file://verilite-frontend/src/parse.rs#L134-L190)

## 常见问题与边界情况

### 字符串与编译指令：能切出，但仍属不支持语法

`lex` 对 `` ` `` 的处理非常宽松：只要 `` ` `` 后面跟着标识符字符就会吞到最后一个标识符字符，包装成 `Tok::Directive(...)`，然后继续扫描。同样，`"` 开头的字符串会被完整切出，包括转义 `\`、内部空格等。

这两类 token 都能被语法阶段消费，但它们通常不在本项目的导入子集中。因此它们在 lex 阶段“一路绿灯”，到了 `parse` 才依据具体上下文报 `UnsupportedSyntax`。这与注释里强调的设计要点一致：**合法 Verilog 但不在支持范围内仍产出 token，交给 parse 报 `UnsupportedSyntax`**。

此外需注意：块注释未闭合会直接返回 `LexFail("块注释没有 `*/` 收尾", start)`，因为它在词法层面就无法判断完整性；而字符串跨行也会立即失败。这两者不是 `UnsupportedSyntax`，而是 `ParseError`。

### `signed` 修饰符在 P0 中被拒绝

`lex_number` 会正确识别 `N'sbXX` 的 `s` 标记，并保存为 `Num::signed = true`。但项目需求明确要求该修饰符不在子集内，因此解析器会拒绝。这解释了为什么 `signed` 被放在 `RESERVED` 中而非 `KEYWORDS`——它既不能被当作子集关键字消费，又需要在错误消息中保留原样回显。

### 无位宽十进制整数

`123` 这样的输入走“无位宽”分支，结果是 `width = None`、`base = Base::Dec`。如果使用者期望这个值参与有位运算，应由上层解析器补齐默认位宽；lex 不猜测位数。

### 下划线的处理方式差异

文档期望“下划线在 `digits` 中保留”，但当前代码在构造 `Num` 时对 `digits` 调用了 `filter(|c| **c != '_')`，即移除下划线。这是词法层的一个需要注意的实现细节：`digits` 代表“可读数值位”，下划线仅在宽度解析与数位合法性检查阶段参与。

### 注释被完全丢弃

行注释（`//`）和块注释（`/* */`）不会产生任何 token。若注释中包含用户想要的字符串，也会被丢弃；这是语言层的语义，不是 bug。

### 非法字符

进入最后的“运算符 / 标点”分支时，若 `PUNCT` 中找不到匹配，返回 `LexFail("无法识别的字符 ...")`。注意 `PUNCT` 按最长匹配排列，因此 `>>>`、`===`、`!==` 等三字符操作符会优先于单字符 `>`、`=`、`!`。

**本节源**
- [lex.rs:240-290](file://verilite-frontend/src/lex.rs#L240-L290)
- [lex.rs:390-430](file://verilite-frontend/src/lex.rs#L390-L430)
- [lex.rs:430-495](file://verilite-frontend/src/lex.rs#L430-L495)

## 词法分析时序示意

下图展示 `lex` 主循环在一次迭代中的分支选择，覆盖注释、编译指令、字符串、数字、标识符/关键字、标点六条路径，以及在末尾追加 `Eof`。

```mermaid
flowchart TD
    Loop["while i < bytes.len()"] --> Peek["取 bytes[i]"]
    Peek --> White{"空白字符 ?"}
    White -->|是| Skip["i += 1，continue"]
    White -->|否| StartOff["start = at(i)"]
    StartOff --> CmtLine{"行注释 // ?"}
    CmtLine -->|是| ScanCmt["跳到下一 \\n"]
    CmtLine -->|否| CmtBlock{"块注释 /* ?"}
    CmtBlock -->|是| CloseCheck{"找到 */ ?"}
    CloseCheck -->|否| FailBlock["返回 LexFail"]
    CloseCheck -->|是| ScanEnd["i 调到 */ 之后"]
    CmtBlock -->|否| Directive{"以 ` 开头 ?"}
    Directive -->|是| DirTok["输出 Directive(String)"]
    Directive -->|否| Str{"以 " 开头 ?"}
    Str -->|是| ScanStr["按 \\" 与 " 扫描"]
    ScanStr --> StrOk["输出 Str(String)"]
    Str -->|否| Digit{"ASCII 数字 ?"}
    Digit -->|是| LexNum["lex_number(...)"]
    LexNum --> NumTok["输出 Num(Num)"]
    Digit -->|否| Id{"标识符 ?"}
    Id -->|是| Classify[" classify(word)"]
    Classify --> KwOrRes["Kw / Reserved / Ident"]
    Id -->|否| Punct{"PUNCT 匹配 ?"}
    Punct -->|是| PTok["输出 P(&str)"]
    Punct -->|否| CharFail["LexFail(无法识别字符)"]
    KwOrRes --> Next["i 前进，继续"]
    PTok --> Next
    NumTok --> Next
    StrOk --> Next
    DirTok --> Next
    ScanCmt --> Next
    ScanEnd --> Next
    Skip --> Loop
    Next --> Loop
    Loop -->|"结束"| PushEof["push(Eof)"]
```

**图源**
- [lex.rs:200-400](file://verilite-frontend/src/lex.rs#L200-L400)

**本节源**
- [lex.rs:200-400](file://verilite-frontend/src/lex.rs#L200-L400)

## `module m(input a); output b; endmodule` 的词法输出示意

假设输入字符串为 `"module m(input a); output b; endmodule"`，`lex` 会逐个跳过空白，依次产出下列 token。为便于阅读，下表列出每个 token 的 `tok` 类别与对应的 `span.start` / `span.end`（以字符位置近似表达，实际值为 UTF-8 字节偏移）。

| 序号 | `tok` 类别 | 文本 | `span.start` | `span.end` | 说明 |
|---|---|---|---|---|---|
| 1 | `Kw(Module)` | `module` | 0 | 6 | 命中 `KEYWORDS` |
| 2 | `Ident` | `m` | 7 | 8 | 非关键字标识符 |
| 3 | `P("(")` | `(` | 8 | 9 | 标点 |
| 4 | `Kw(Input)` | `input` | 9 | 14 | 子集关键字 |
| 5 | `Ident` | `a` | 15 | 16 | 端口信号名 |
| 6 | `P(")")` | `)` | 16 | 17 | 标点 |
| 7 | `P(";")` | `;` | 17 | 18 | 分号分隔符 |
| 8 | `Kw(Output)` | `output` | 19 | 25 | 子集关键字 |
| 9 | `Ident` | `b` | 26 | 27 | 端口信号名 |
| 10 | `P(";")` | `;` | 27 | 28 | 分号分隔符 |
| 11 | `Kw(EndModule)` | `endmodule` | 29 | 38 | 子集关键字 |
| 12 | `Eof` | （空） | 38 | 38 | 哨兵，两端相等 |

要点回顾：

- 所有关键字都被归类为 `Kw`，而不是普通标识符；
- 端口名 `m`、`a`、`b` 都是独立的 `Ident`；
- 圆括号、分号各自成为 `P` token；
- 末尾固定追加 `Eof`，且其 `span.start == span.end == 38`，即全文最后一字节偏移。

这个序列正好演示了 lex 的分职责：它并不知道 `(input a)` 是端口列表、`module` 之后必须是模块名，也不知道 `endmodule` 应该闭合哪个 `module`。这些都属于 `parse` 的工作，失败时再由 parse 输出 `UnsupportedSyntax` 或 `ParseError`。

**本节源**
- [lex.rs:390-405](file://verilite-frontend/src/lex.rs#L390-L405)
- [lex.rs:200-405](file://verilite-frontend/src/lex.rs#L200-L405)
- [parse.rs:24-40](file://verilite-frontend/src/parse.rs#L24-L40)

## 附录：诊断码来源对照

| 场景 | 产生位置 | `DiagCode` |
|---|---|---|
| 块注释缺少 `*/` | `lex` | 经 `parse` 转为 `ParseError` |
| 字符串缺少 `"` | `lex` | 经 `parse` 转为 `ParseError` |
| 字符串跨行 | `lex` | 经 `parse` 转为 `ParseError` |
| 数字字面量形式不完整 | `lex` | 经 `parse` 转为 `ParseError` |
| 无法识别的字符 | `lex` | 经 `parse` 转为 `ParseError` |
| 非子集语法（如 `case`、`for`、`always_comb`） | `parse` | `UnsupportedSyntax` |
| 期望某关键字但得到其它内容 | `parse` | `ParseError` |

`DiagCode` 的定义位于 `verilite-core` 的 [diag.rs](file://verilite-core/src/diag.rs)，其中 `ParseError` 与 `UnsupportedSyntax` 并列存在，正是本次 lex/parse 职责划分的基础设施。`parse_tests.rs` 中对这两类错误码有大量断言，可用于验证二者在实际用例中的区分是否符合预期。

**本节源**
- [diag.rs:8-22](file://verilite-core/src/diag.rs#L8-L22)
- [parse_tests.rs:560-800](file://verilite-frontend/src/parse_tests.rs#L560-L800)