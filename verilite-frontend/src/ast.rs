//! 最简子集的语法树（需求 FR-VF-01 / 02 / 03 与 §4.6.4；设计 §7.6 的 `parse(source) → Ast`）。
//!
//! AST 只做**语法**，不做语义：位宽、参数求值、端口方向合并、`Resize` 插入、DFF 归一化、
//! PortKind 推断全部属 `elaborate`（设计 §6.4 / 需求 §4.6.11）。故这里保留原文形状：
//! 声明区间存成表达式而非整数（`[W-1:0]`），非 ANSI 端口存成名字表 + 模块体内的方向声明。

use crate::lex::Num;
use crate::span::Span;
use verilite_core::Edge;

/// 一个输入文件解析出来的全部模块，顺序即文件中的声明顺序（需求 FR-VF-11 的 primary 择位依据）。
#[derive(Debug, Clone, PartialEq)]
pub struct Ast {
    pub file: String,
    pub modules: Vec<Module>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ident {
    pub text: String,
    pub span: Span,
}

impl Ident {
    pub fn new(text: impl Into<String>, span: Span) -> Self {
        Self {
            text: text.into(),
            span,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Input,
    Output,
    /// `inout` 不属 P0 导入子集（需求 §9.1.1 把三态原语列为 P2），由解析器直接拒收。
    Inout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetKind {
    Wire,
    Reg,
}

/// `[msb:lsb]`。两端存表达式：参数化位宽（`[W-1:0]`）在本子集内合法，求值属 `elaborate`。
#[derive(Debug, Clone, PartialEq)]
pub struct Range {
    pub msb: Expr,
    pub lsb: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PortDecl {
    pub dir: Dir,
    /// ANSI 形式里的 `wire` / `reg` 标记；非 ANSI 的方向声明不带。
    pub kind: Option<NetKind>,
    pub range: Option<Range>,
    pub name: Ident,
    /// ANSI 端口的声明初值 `output reg [3:0] q = 0`（需求 FR-VF-09）。
    pub init: Option<Expr>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PortList {
    /// ANSI：`module m(input a, output reg [3:0] q = 0);`
    Ansi(Vec<PortDecl>),
    /// 非 ANSI：`module m(a, b, q);` 方向由模块体内的 `input a, b;` 给出。
    Names(Vec<Ident>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParamDecl {
    pub local: bool,
    pub name: Ident,
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NamedNet {
    pub name: Ident,
    pub range: Option<Range>,
    /// 声明初值（需求 FR-VF-09：`reg [3:0] q = 0;`）。
    pub init: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NetDecl {
    pub kind: NetKind,
    pub nets: Vec<NamedNet>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lvalue {
    pub base: Ident,
    pub sel: Option<Sel>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Sel {
    Bit(Box<Expr>),
    Part { msb: Box<Expr>, lsb: Box<Expr> },
}

/// 赋值左侧：单个信号，或一级拼接 `{a, b[3:0]}`。
#[derive(Debug, Clone, PartialEq)]
pub enum Lhs {
    One(Lvalue),
    Concat { items: Vec<Lhs>, span: Span },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assign {
    pub lhs: Lhs,
    pub rhs: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateKind {
    And,
    Nand,
    Or,
    Nor,
    Xor,
    Xnor,
    Not,
    Buf,
}

impl GateKind {
    pub fn word(self) -> &'static str {
        match self {
            GateKind::And => "and",
            GateKind::Nand => "nand",
            GateKind::Or => "or",
            GateKind::Nor => "nor",
            GateKind::Xor => "xor",
            GateKind::Xnor => "xnor",
            GateKind::Not => "not",
            GateKind::Buf => "buf",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Callee {
    Gate(GateKind),
    Module(Ident),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Conn {
    Positional(Expr),
    Named {
        port: Ident,
        /// `.a` 这种空连接（端口存在但不接）在 IEEE 里合法，本导入器视为未连接。
        expr: Option<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Instance {
    pub callee: Callee,
    /// `#(...)` 实例参数覆盖：位置式与 `.N(v)` 命名式的语法与端口连接一致，故复用 [`Conn`]。
    pub params: Vec<Conn>,
    /// 实例名。门级原语的实例名可省略（`and (w, a, b);`），省略时为 `None`。
    pub name: Option<Ident>,
    pub conns: Vec<Conn>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Nba {
    pub lhs: Lhs,
    pub rhs: Expr,
    pub span: Span,
}

/// `always @(posedge clk)` 的体（需求 FR-VF-02 只放行两种形状）。
#[derive(Debug, Clone, PartialEq)]
pub enum AlwaysBody {
    /// `q <= d;`
    Plain(Nba),
    /// `if (rst) q <= 0; else q <= d;` / `if (ce) q <= d;` 两种条件形状。
    Cond(Box<AlwaysCond>),
}

/// 条件形状的 `always` 体：纯语法读法 —— `taken` = `if` 分支（写过才有），
/// `update` = `else` 分支（写过才有）。复位 / 使能的判定连同常量比较一起交给
/// `elaborate`（需求 FR-VF-11 的算法）。
#[derive(Debug, Clone, PartialEq)]
pub struct AlwaysCond {
    pub cond: Expr,
    pub taken: Option<Nba>,
    pub update: Option<Nba>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Always {
    pub edge: Edge,
    pub clock: Ident,
    pub body: AlwaysBody,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Port(PortDecl),
    Net(NetDecl),
    Param(ParamDecl),
    Assign(Assign),
    Instance(Instance),
    Always(Always),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    pub name: Ident,
    pub params: Vec<ParamDecl>,
    pub ports: PortList,
    pub items: Vec<Item>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Plus,
    Minus,
    /// `!`：逻辑非，输出恒 1 bit（需求 §4.6.4 的 `LogicNot`）。
    Not,
    /// `~`：按位取反。
    BitNot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Band,
    Bor,
    Bxor,
    Shl,
    Shr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num {
        lit: Num,
        span: Span,
    },
    Name(Ident),
    Select {
        base: Ident,
        sel: Sel,
        span: Span,
    },
    Concat {
        items: Vec<Expr>,
        span: Span,
    },
    Unary {
        op: UnOp,
        arg: Box<Expr>,
        span: Span,
    },
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
        span: Span,
    },
    Ternary {
        cond: Box<Expr>,
        yes: Box<Expr>,
        no: Box<Expr>,
        span: Span,
    },
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Num { span, .. } => *span,
            Expr::Name(i) => i.span,
            Expr::Select { span, .. } => *span,
            Expr::Concat { span, .. } => *span,
            Expr::Unary { span, .. } => *span,
            Expr::Binary { span, .. } => *span,
            Expr::Ternary { span, .. } => *span,
        }
    }
}
