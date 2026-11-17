//! Verilog 最简子集的词法（需求 §4.6.4 运算符与常量清单、§9.1.1 原语清单；设计 §7.6）。
//!
//! 词法器**不判断子集是否允许**：它只把源码切成带偏移的 token。子集外的合法 Verilog
//! （`case`、`/`、`&&`、`bufif1`、字符串、编译指令……）照样产出 token，由 `parse` 报
//! `UnsupportedSyntax`，语法本身不成立的由 `parse` 报 `ParseError`——两种码的分工见设计 §9.2。

use crate::span::Span;

/// 文法用到的关键字。子集外的 IEEE 保留字走 [`Tok::Reserved`]，不进本枚举。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kw {
    Module,
    EndModule,
    Input,
    Output,
    Inout,
    Wire,
    Reg,
    Parameter,
    Localparam,
    Assign,
    Always,
    PosEdge,
    NegEdge,
    If,
    Else,
    Begin,
    End,
    And,
    Nand,
    Or,
    Nor,
    Xor,
    Xnor,
    Not,
    Buf,
}

impl Kw {
    pub fn word(self) -> &'static str {
        match self {
            Kw::Module => "module",
            Kw::EndModule => "endmodule",
            Kw::Input => "input",
            Kw::Output => "output",
            Kw::Inout => "inout",
            Kw::Wire => "wire",
            Kw::Reg => "reg",
            Kw::Parameter => "parameter",
            Kw::Localparam => "localparam",
            Kw::Assign => "assign",
            Kw::Always => "always",
            Kw::PosEdge => "posedge",
            Kw::NegEdge => "negedge",
            Kw::If => "if",
            Kw::Else => "else",
            Kw::Begin => "begin",
            Kw::End => "end",
            Kw::And => "and",
            Kw::Nand => "nand",
            Kw::Or => "or",
            Kw::Nor => "nor",
            Kw::Xor => "xor",
            Kw::Xnor => "xnor",
            Kw::Not => "not",
            Kw::Buf => "buf",
        }
    }
}

/// 带位宽前缀的字面量底数。八进制不在子集内（需求 §4.6.4 只列 `N'bX` / `N'hX` / `N'dX`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    Bin,
    Oct,
    Dec,
    Hex,
}

/// 数字字面量：`width` 为 `None` 时是无位宽十进制整数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Num {
    pub width: Option<u32>,
    pub base: Base,
    /// 去掉下划线后的数字串，保留原始大小写与 `x` / `z` / `?`。
    pub digits: String,
    /// `N'sbXX` 的 `s` 标记：`signed` 不在子集内（需求 §4.6.4），由解析器拒收。
    pub signed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    Ident(String),
    Kw(Kw),
    /// 子集外的 IEEE 保留字，原文保留在里侧供诊断引用。
    Reserved(String),
    Num(Num),
    P(&'static str),
    Str(String),
    /// `` `define`` 一类编译指令。
    Directive(String),
    Eof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub tok: Tok,
    pub span: Span,
}

/// 词法失败：描述 + 出错字节偏移。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexFail {
    pub desc: String,
    pub offset: usize,
}

impl LexFail {
    pub fn new(desc: impl Into<String>, offset: usize) -> Self {
        Self {
            desc: desc.into(),
            offset,
        }
    }
}

const KEYWORDS: &[(Kw, &str)] = &[
    (Kw::Module, "module"),
    (Kw::EndModule, "endmodule"),
    (Kw::Input, "input"),
    (Kw::Output, "output"),
    (Kw::Inout, "inout"),
    (Kw::Wire, "wire"),
    (Kw::Reg, "reg"),
    (Kw::Parameter, "parameter"),
    (Kw::Localparam, "localparam"),
    (Kw::Assign, "assign"),
    (Kw::Always, "always"),
    (Kw::PosEdge, "posedge"),
    (Kw::NegEdge, "negedge"),
    (Kw::If, "if"),
    (Kw::Else, "else"),
    (Kw::Begin, "begin"),
    (Kw::End, "end"),
    (Kw::And, "and"),
    (Kw::Nand, "nand"),
    (Kw::Or, "or"),
    (Kw::Nor, "nor"),
    (Kw::Xor, "xor"),
    (Kw::Xnor, "xnor"),
    (Kw::Not, "not"),
    (Kw::Buf, "buf"),
];

/// 合法 Verilog 但不属本项目导入子集的保留字（需求 FR-VF-01 / 02、§4.6.4、§9.1.1）。
const RESERVED: &[&str] = &[
    "always_comb",
    "always_ff",
    "always_latch",
    "assert",
    "automatic",
    "bufif0",
    "bufif1",
    "case",
    "casex",
    "casez",
    "cell",
    "cmos",
    "config",
    "deassign",
    "default",
    "defparam",
    "design",
    "disable",
    "edge",
    "endcase",
    "endconfig",
    "endfunction",
    "endgenerate",
    "endprimitive",
    "endspecify",
    "endtable",
    "endtask",
    "event",
    "for",
    "force",
    "forever",
    "function",
    "generate",
    "gentype",
    "highz0",
    "highz1",
    "ifnone",
    "import",
    "incdir",
    "include",
    "initial",
    "integer",
    "interface",
    "join",
    "liblist",
    "library",
    "macromodule",
    "medium",
    "nmos",
    "pull0",
    "pull1",
    "pulldown",
    "pullup",
    "rcmos",
    "real",
    "realtime",
    "release",
    "repeat",
    "rnmos",
    "rpmos",
    "rtrcmos",
    "rtran",
    "rtranif0",
    "rtranif1",
    "scalared",
    "sequence",
    "signed",
    "small",
    "specify",
    "specparam",
    "strong0",
    "strong1",
    "struct",
    "supply0",
    "supply1",
    "table",
    "task",
    "time",
    "tran",
    "tranif0",
    "tranif1",
    "tri",
    "tri0",
    "tri1",
    "triand",
    "trior",
    "trireg",
    "type",
    "typedef",
    "union",
    "unsigned",
    "vectored",
    "wait",
    "weak0",
    "weak1",
    "while",
];

/// 运算符与标点，按最长匹配排在前面。
const PUNCT: &[&str] = &[
    ">>>", "===", "!==", "~&", "~^", "^~", "&~", "<<", ">>", "<=", ">=", "==", "!=", "&&", "||",
    "**", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<->", "+:", "-:", "(", ")", "[", "]",
    "{", "}", ",", ";", ":", ".", "#", "@", "'", "=", "?", "+", "-", "*", "/", "%", "&", "|", "^",
    "~", "!", "<", ">",
];

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn digit_value(c: char) -> Option<u32> {
    c.to_digit(16)
}

/// 全文切 token。`Vec<Token>` 末尾恒有一个 [`Tok::Eof`]。
pub fn lex(text: &str) -> Result<Vec<Token>, LexFail> {
    let bytes: Vec<char> = text.chars().collect();
    // char 下标 → 字节偏移：诊断的行列按字节偏移算，故需要一张映射表。
    let mut offsets = Vec::with_capacity(bytes.len() + 1);
    let mut off = 0usize;
    for &c in &bytes {
        offsets.push(off);
        off += c.len_utf8();
    }
    offsets.push(off);
    let at = |i: usize| -> usize { *offsets.get(i).unwrap_or(&off) };

    let mut out = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let c = bytes[i];
        if c == ' ' || c == '\t' || c == '\r' || c == '\n' || c == '\u{0b}' || c == '\u{0c}' {
            i += 1;
            continue;
        }
        let start = at(i);
        // 注释
        if c == '/' && i + 1 < bytes.len() && bytes[i + 1] == '/' {
            while i < bytes.len() && bytes[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < bytes.len() && bytes[i + 1] == '*' {
            let mut j = i + 2;
            let mut closed = false;
            while j + 1 < bytes.len() {
                if bytes[j] == '*' && bytes[j + 1] == '/' {
                    closed = true;
                    break;
                }
                j += 1;
            }
            if !closed {
                return Err(LexFail::new("块注释没有 `*/` 收尾", start));
            }
            i = j + 2;
            continue;
        }
        // 编译指令
        if c == '`' {
            let mut j = i + 1;
            while j < bytes.len() && is_ident_char(bytes[j]) {
                j += 1;
            }
            let word: String = bytes[i..j].iter().collect();
            out.push(Token {
                tok: Tok::Directive(word),
                span: Span::new(start, at(j)),
            });
            i = j;
            continue;
        }
        // 字符串字面量
        if c == '"' {
            let mut j = i + 1;
            loop {
                if j >= bytes.len() {
                    return Err(LexFail::new("字符串字面量没有收尾的双引号", start));
                }
                if bytes[j] == '\\' {
                    j += 2;
                    continue;
                }
                if bytes[j] == '"' {
                    j += 1;
                    break;
                }
                if bytes[j] == '\n' {
                    return Err(LexFail::new("字符串字面量跨行", start));
                }
                j += 1;
            }
            let raw: String = bytes[i..j].iter().collect();
            out.push(Token {
                tok: Tok::Str(raw),
                span: Span::new(start, at(j)),
            });
            i = j;
            continue;
        }
        // 数字与位宽字面量
        if c.is_ascii_digit() {
            let (end, num) = lex_number(&bytes, i).ok_or_else(|| {
                LexFail::new(
                    "数字字面量形式不完整（子集允许十进制与 `N'bX` / `N'hX` / `N'dX`）",
                    start,
                )
            })?;
            out.push(Token {
                tok: Tok::Num(num),
                span: Span::new(start, at(end)),
            });
            i = end;
            continue;
        }
        // 标识符与关键字；`$display` 一类的系统任务名归入 Reserved，由解析器定向拒收
        if is_ident_start(c) || (c == '$' && i + 1 < bytes.len() && is_ident_char(bytes[i + 1])) {
            let mut j = i + 1;
            while j < bytes.len() && is_ident_char(bytes[j]) {
                j += 1;
            }
            let word: String = bytes[i..j].iter().collect();
            let tok = if word.starts_with('$') {
                Tok::Reserved(word)
            } else {
                classify(&word)
            };
            out.push(Token {
                tok,
                span: Span::new(start, at(j)),
            });
            i = j;
            continue;
        }
        // 运算符 / 标点
        let mut matched = None;
        for p in PUNCT {
            let plen = p.chars().count();
            if i + plen <= bytes.len() {
                let cand: String = bytes[i..i + plen].iter().collect();
                if cand == **p {
                    matched = Some((*p, plen));
                    break;
                }
            }
        }
        match matched {
            Some((p, plen)) => {
                out.push(Token {
                    tok: Tok::P(p),
                    span: Span::new(start, at(i + plen)),
                });
                i += plen;
            }
            None => {
                let desc = format!(
                    "无法识别的字符 `{c}`（导入子集只接受 ASCII 标识符、数字与 Verilog 运算符）"
                );
                return Err(LexFail::new(desc, start));
            }
        }
    }
    out.push(Token {
        tok: Tok::Eof,
        span: Span::new(at(bytes.len()), at(bytes.len())),
    });
    Ok(out)
}

fn classify(word: &str) -> Tok {
    for (kw, text) in KEYWORDS {
        if *text == word {
            return Tok::Kw(*kw);
        }
    }
    if RESERVED.contains(&word) {
        return Tok::Reserved(word.to_owned());
    }
    Tok::Ident(word.to_owned())
}

/// 从 `i`（必为 ASCII 数字）起读一个数字字面量。返回下一个 char 下标与结构。
fn lex_number(bytes: &[char], i: usize) -> Option<(usize, Num)> {
    let mut j = i;
    let mut width_s = String::new();
    while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == '_') {
        width_s.push(bytes[j]);
        j += 1;
    }
    // 带基数的形式：`N'b1010` / `4'sb0001`（`s` 标记由解析器拒收，这里只负责读出来）
    if j + 1 < bytes.len() && bytes[j] == '\'' {
        let mut k = j + 1;
        let mut signed = false;
        if matches!(bytes[k], 's' | 'S') {
            signed = true;
            k += 1;
        }
        if let Some(base) = base_letter(bytes.get(k).copied()) {
            k += 1;
            let d0 = k;
            while k < bytes.len() && is_num_char(bytes[k], digit_start(base)) {
                k += 1;
            }
            if k == d0 {
                return None;
            }
            let digits: String = bytes[d0..k].iter().filter(|c| **c != '_').collect();
            let width = width_s.chars().filter(|c| *c != '_').collect::<String>();
            let width = if width.is_empty() {
                None
            } else {
                Some(width.parse::<u32>().ok()?)
            };
            return Some((
                k,
                Num {
                    width,
                    base,
                    digits,
                    signed,
                },
            ));
        }
    }
    // 无位宽十进制整数
    let digits: String = width_s.chars().filter(|c| *c != '_').collect();
    if digits.is_empty() {
        return None;
    }
    Some((
        j,
        Num {
            width: None,
            base: Base::Dec,
            digits,
            signed: false,
        },
    ))
}

fn base_letter(c: Option<char>) -> Option<Base> {
    match c?.to_ascii_lowercase() {
        'b' => Some(Base::Bin),
        'o' => Some(Base::Oct),
        'd' => Some(Base::Dec),
        'h' => Some(Base::Hex),
        _ => None,
    }
}

fn digit_start(base: Base) -> u32 {
    match base {
        Base::Bin => 2,
        Base::Oct => 8,
        Base::Dec => 10,
        Base::Hex => 16,
    }
}

fn is_num_char(c: char, radix: u32) -> bool {
    if c == '_' || c == '?' {
        return true;
    }
    if c == 'x' || c == 'X' || c == 'z' || c == 'Z' {
        return true;
    }
    c.is_ascii_alphanumeric() && digit_value(c).map(|v| v < radix).unwrap_or(false)
}
