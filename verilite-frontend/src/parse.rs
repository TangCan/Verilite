//! 最简子集的语法解析：手写递归下降 + 表达式优先级爬升（设计 §7.6 的 `parse(source) → Ast`）。
//!
//! 不引 parser generator，路线依据见设计 §14.2。两类诊断码的分工见设计 §9.2：
//! **合法 Verilog 但不属导入子集** → `UnsupportedSyntax`；**不是合法 Verilog** → `ParseError`。
//! P0 不做错误恢复：解析停在第一个错误处，诊断带文件 / 行 / 列（需求 FR-VF-07）与出错行原文。
//!
//! AST 只到语法为止：位宽、参数求值、PortKind 推断、`Resize` 插入、DFF 归一化都属 `elaborate`
//! （设计 §6.4、需求 FR-VF-10 / 11）。

use crate::ast::*;
use crate::lex::{self, Base, Kw, Num, Tok, Token};
use crate::span::{Source, Span};
use verilite_core::{DiagCode, Diagnostic, Edge};

type PResult<T> = Result<T, Fail>;

/// 解析一个输入文件的全部模块。失败时返回**第一条**诊断，由调用方汇入 `DiagnosticSink`。
pub fn parse(source: &Source) -> Result<Ast, Vec<Diagnostic>> {
    let toks = match lex::lex(&source.text) {
        Ok(toks) => toks,
        Err(fail) => {
            let fail = Fail {
                desc: fail.desc,
                offset: fail.offset,
                code: DiagCode::ParseError,
            };
            return Err(vec![fail.into_diag(source)]);
        }
    };
    let mut parser = Parser {
        source,
        toks,
        pos: 0,
        brace_depth: 0,
    };
    parser.file().map_err(|fail| vec![fail.into_diag(source)])
}

/// 一处语法失败：人话描述 + 出错字节偏移 + 两类码之一。
struct Fail {
    desc: String,
    offset: usize,
    code: DiagCode,
}

impl Fail {
    fn parse(desc: impl Into<String>, offset: usize) -> Self {
        Self::at(DiagCode::ParseError, desc, offset)
    }

    fn unsupported(desc: impl Into<String>, offset: usize) -> Self {
        Self::at(DiagCode::UnsupportedSyntax, desc, offset)
    }

    /// 三个构造口共用一处形状：码由调用点选，定位一律交给 [`Fail::into_diag`]。
    fn at(code: DiagCode, desc: impl Into<String>, offset: usize) -> Self {
        Self {
            desc: desc.into(),
            offset,
            code,
        }
    }

    fn into_diag(self, source: &Source) -> Diagnostic {
        let loc = source.locate(self.offset);
        let mut message = format!("{}（{}:{}:{}）", self.desc, loc.file, loc.line, loc.column);
        let snippet = source.snippet(self.offset).trim();
        if !snippet.is_empty() {
            message.push('：');
            message.push_str(snippet);
        }
        let mut diag = Diagnostic::error(self.code, message);
        diag.source = Some(loc);
        diag
    }
}

/// `always` 块内的一条语句。分号由非阻塞赋值自己吃掉，`if` 语句不带尾分号。
enum Stmt {
    Nba(Nba),
    Cond(Box<CondStmt>),
}

struct CondStmt {
    cond: Expr,
    taken: Option<Nba>,
    update: Option<Nba>,
}

struct Parser<'a> {
    source: &'a Source,
    toks: Vec<Token>,
    pos: usize,
    /// 当前所在的 `{}` 层数：子集只允许一级拼接（需求 §4.6.4）。
    brace_depth: usize,
}

impl<'a> Parser<'a> {
    // ---------- 游标 ----------

    fn peek(&self) -> &Tok {
        &self.toks[self.pos].tok
    }

    fn peek_next(&self) -> &Tok {
        &self.toks[(self.pos + 1).min(self.toks.len() - 1)].tok
    }

    fn offset(&self) -> usize {
        self.toks[self.pos].span.start
    }

    fn cur_span(&self) -> Span {
        self.toks[self.pos].span
    }

    /// 上一个已消费 token 的右端。在吃掉分隔符之前调用可让节点区间不含分隔符。
    fn prev_end(&self) -> usize {
        self.toks[self.pos.saturating_sub(1)].span.end
    }

    /// 取走当前 token 并前进；停在 `Eof` 时不再前进，故游标永不越界。
    fn bump(&mut self) -> Tok {
        let tok = std::mem::replace(&mut self.toks[self.pos].tok, Tok::Eof);
        if self.pos + 1 < self.toks.len() {
            self.pos += 1;
        }
        tok
    }

    fn is_p(&self, p: &str) -> bool {
        matches!(self.peek(), Tok::P(x) if *x == p)
    }

    fn eat_p(&mut self, p: &str) -> bool {
        if self.is_p(p) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect_p(&mut self, p: &str) -> PResult<Span> {
        let span = self.cur_span();
        if self.eat_p(p) {
            Ok(span)
        } else {
            Err(self.unexpected(&format!("`{p}`")))
        }
    }

    fn is_kw(&self, kw: Kw) -> bool {
        matches!(self.peek(), Tok::Kw(x) if *x == kw)
    }

    fn eat_kw(&mut self, kw: Kw) -> bool {
        if self.is_kw(kw) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect_kw(&mut self, kw: Kw) -> PResult<Span> {
        let span = self.cur_span();
        if self.eat_kw(kw) {
            Ok(span)
        } else {
            Err(self.unexpected(&format!("关键字 `{}`", kw.word())))
        }
    }

    fn is_ident(&self) -> bool {
        matches!(self.peek(), Tok::Ident(_))
    }

    fn ident(&mut self) -> PResult<Ident> {
        let span = self.cur_span();
        if let Tok::Ident(text) = self.peek() {
            let text = text.clone();
            self.bump();
            return Ok(Ident { text, span });
        }
        Err(self.unexpected("标识符"))
    }

    fn unexpected(&self, expected: &str) -> Fail {
        Fail::parse(
            format!("期望{expected}，得到{}", describe(self.peek())),
            self.offset(),
        )
    }

    fn dir_kw(&self) -> Option<Dir> {
        match self.peek() {
            Tok::Kw(Kw::Input) => Some(Dir::Input),
            Tok::Kw(Kw::Output) => Some(Dir::Output),
            _ => None,
        }
    }

    fn net_kind_kw(&mut self) -> Option<NetKind> {
        if self.eat_kw(Kw::Wire) {
            Some(NetKind::Wire)
        } else if self.eat_kw(Kw::Reg) {
            Some(NetKind::Reg)
        } else {
            None
        }
    }

    fn gate_kw(&self) -> Option<GateKind> {
        let kw = match self.peek() {
            Tok::Kw(k) => *k,
            _ => return None,
        };
        Some(match kw {
            Kw::And => GateKind::And,
            Kw::Nand => GateKind::Nand,
            Kw::Or => GateKind::Or,
            Kw::Nor => GateKind::Nor,
            Kw::Xor => GateKind::Xor,
            Kw::Xnor => GateKind::Xnor,
            Kw::Not => GateKind::Not,
            Kw::Buf => GateKind::Buf,
            _ => return None,
        })
    }

    /// `inout` 与三态相关，P0 不收（需求 §9.1.1 把控制门原语列为 P2）。
    fn reject_inout(&self) -> PResult<()> {
        if self.is_kw(Kw::Inout) {
            return Err(Fail::unsupported(
                "`inout` / 三态端口不在 P0 导入子集内（需求 §9.1.1 把三态与控制门原语列为 P2）",
                self.offset(),
            ));
        }
        Ok(())
    }

    fn init_opt(&mut self) -> PResult<Option<Expr>> {
        if self.eat_p("=") {
            Ok(Some(self.expr()?))
        } else {
            Ok(None)
        }
    }

    /// 子集外的保留字：给一条指名字形与出路的说明，而不是笼统的「不支持」。
    fn reserved_fail(word: &str, off: usize) -> Fail {
        let desc = if word.starts_with('$') {
            format!(
                "系统任务 / 函数 `{word}` 不在导入子集内（需求 §4.6.4 排除系统函数；仿真输入由激励面板给出）"
            )
        } else {
            match word {
                "signed" | "unsigned" => "带符号数不在导入子集内（需求 §4.6.4：P0 不支持 signed）".to_owned(),
                "integer" | "real" | "realtime" | "time" | "event" => {
                    "该变量类型不在导入子集内（需求 §4.6.4 只接受 `wire` / `reg`）".to_owned()
                }
                "case" | "casex" | "casez" | "endcase" | "default" => {
                    "`case` 语句不在导入子集内（需求 FR-VF-02）；多路选择请用 `?:`".to_owned()
                }
                "initial" => "寄存器初值请用声明初值 `reg [3:0] q = 0;`（需求 FR-VF-09），`initial` 块不在导入子集内（需求 FR-VF-02）".to_owned(),
                "for" | "forever" | "repeat" | "wait" | "while" => {
                    "循环与 `wait` 不在导入子集内（需求 FR-VF-02）".to_owned()
                }
                "function" | "endfunction" | "task" | "endtask" => {
                    "函数与任务不在导入子集内（需求 §4.6.4）".to_owned()
                }
                "generate" | "endgenerate" | "specify" | "endspecify" | "macromodule" => {
                    "`generate` / `specify` 块不在导入子集内（需求 FR-VF-01）".to_owned()
                }
                "defparam" | "specparam" => {
                    "该参数赋值形式不在导入子集内；实例参数请用 `#(...)`".to_owned()
                }
                "bufif0" | "bufif1" | "notif0" | "notif1" => {
                    "控制门原语属 P2（需求 §9.1.1），P0 只导入 8 种门级原语".to_owned()
                }
                "cmos" | "nmos" | "pmos" | "tran" | "rtran" => {
                    "开关级原语不在导入子集内（需求 §9.1.1）".to_owned()
                }
                _ => format!("保留字 `{word}` 不在导入子集内（需求 FR-VF-01 / 02、§4.6.4）"),
            }
        };
        Fail::unsupported(desc, off)
    }

    /// 子集不含预处理（需求 FR-VF-01 只列模块、实例、原语与 `assign`）。
    fn directive_fail(directive: &str, off: usize) -> Fail {
        Fail::unsupported(
            format!("编译指令 `{directive}` 不在导入子集内（需求 FR-VF-01 的子集不含预处理）"),
            off,
        )
    }

    // ---------- 文件与模块 ----------

    fn file(&mut self) -> PResult<Ast> {
        let mut modules = Vec::new();
        loop {
            if matches!(self.peek(), Tok::Eof) {
                break;
            }
            if self.is_kw(Kw::Module) {
                modules.push(self.module()?);
                continue;
            }
            if let Tok::Directive(directive) = self.peek() {
                return Err(Self::directive_fail(directive, self.offset()));
            }
            return Err(Fail::parse(
                format!("顶层只允许 `module` 定义，得到{}", describe(self.peek())),
                self.offset(),
            ));
        }
        if modules.is_empty() {
            return Err(Fail::parse(
                "文件里没有任何 `module` 定义（需求 FR-VF-01：导入对象至少是一个模块）",
                self.offset(),
            ));
        }
        Ok(Ast {
            file: self.source.file.clone(),
            modules,
        })
    }

    fn module(&mut self) -> PResult<Module> {
        let start = self.expect_kw(Kw::Module)?.start;
        let name = self.ident()?;
        let mut params = Vec::new();
        if self.is_p("#") {
            params.append(&mut self.param_block()?);
        }
        let ports = if self.is_p("(") {
            self.port_list()?
        } else {
            PortList::Ansi(Vec::new())
        };
        // 1364 老形式允许把参数表写在端口表之后：`module m(a, b) #(parameter W = 4);`
        if self.is_p("#") {
            params.append(&mut self.param_block()?);
        }
        self.expect_p(";")?;
        let mut items = Vec::new();
        loop {
            if self.eat_p(";") {
                continue;
            }
            if matches!(self.peek(), Tok::Eof) {
                return Err(Fail::parse(
                    format!("`module {}` 缺 `endmodule` 收尾", name.text),
                    self.offset(),
                ));
            }
            if self.is_kw(Kw::EndModule) {
                let end = self.cur_span().end;
                self.bump();
                return Ok(Module {
                    name,
                    params,
                    ports,
                    items,
                    span: Span::new(start, end),
                });
            }
            self.item(&mut items)?;
        }
    }

    /// 模块头的参数声明表 `#(parameter W = 4, …)`，`parameter` 关键字可省略。
    fn param_block(&mut self) -> PResult<Vec<ParamDecl>> {
        self.expect_p("#")?;
        self.expect_p("(")?;
        let mut out = Vec::new();
        if !self.is_p(")") {
            loop {
                let start = self.offset();
                let local = if self.eat_kw(Kw::Localparam) {
                    true
                } else {
                    self.eat_kw(Kw::Parameter);
                    false
                };
                let name = self.ident()?;
                self.reject_param_range()?;
                self.expect_p("=")?;
                let value = self.expr()?;
                out.push(ParamDecl {
                    local,
                    name,
                    value,
                    span: Span::new(start, self.prev_end()),
                });
                if !self.eat_p(",") {
                    break;
                }
            }
        }
        self.expect_p(")")?;
        Ok(out)
    }

    fn reject_param_range(&self) -> PResult<()> {
        if self.is_p("[") {
            return Err(Fail::unsupported(
                "带位宽说明的 `parameter`（`parameter [3:0] N = 1`）不在导入子集内；参数只作常量表达式使用",
                self.offset(),
            ));
        }
        Ok(())
    }

    fn port_list(&mut self) -> PResult<PortList> {
        self.expect_p("(")?;
        if self.eat_p(")") {
            return Ok(PortList::Ansi(Vec::new()));
        }
        let ansi = self.dir_kw().is_some() || self.is_kw(Kw::Inout);
        let out = if ansi {
            self.ansi_ports()?
        } else {
            self.named_ports()?
        };
        self.expect_p(")")?;
        Ok(out)
    }

    /// ANSI 端口表：方向可延续，`input a, b` 里第二个名字共用前面的方向与位宽。
    fn ansi_ports(&mut self) -> PResult<PortList> {
        let mut decls = Vec::new();
        let mut shared: Option<(Dir, Option<NetKind>, Option<Range>)> = None;
        loop {
            self.reject_inout()?;
            if let Some(dir) = self.dir_kw() {
                let start = self.offset();
                self.bump();
                let kind = self.net_kind_kw();
                let range = self.range_opt()?;
                let name = self.ident()?;
                let init = self.init_opt()?;
                decls.push(PortDecl {
                    dir,
                    kind,
                    range: range.clone(),
                    name,
                    init,
                    span: Span::new(start, self.prev_end()),
                });
                shared = Some((dir, kind, range));
            } else {
                let name = self.ident()?;
                let init = self.init_opt()?;
                let (dir, kind, range) = match shared.clone() {
                    Some(v) => v,
                    None => return Err(self.unexpected("端口方向")),
                };
                let span = Span::new(name.span.start, self.prev_end());
                decls.push(PortDecl {
                    dir,
                    kind,
                    range,
                    name,
                    init,
                    span,
                });
            }
            if !self.eat_p(",") {
                break;
            }
        }
        Ok(PortList::Ansi(decls))
    }

    /// 非 ANSI 端口表：只给名字，方向由模块体内的 `input` / `output` 声明给出。
    fn named_ports(&mut self) -> PResult<PortList> {
        let mut names = Vec::new();
        loop {
            names.push(self.ident()?);
            if !self.eat_p(",") {
                break;
            }
        }
        Ok(PortList::Names(names))
    }

    // ---------- 模块体 ----------

    fn item(&mut self, out: &mut Vec<Item>) -> PResult<()> {
        let start = self.offset();
        self.reject_inout()?;
        if let Some(dir) = self.dir_kw() {
            self.bump();
            let kind = self.net_kind_kw();
            let range = self.range_opt()?;
            loop {
                let name = self.ident()?;
                let init = self.init_opt()?;
                out.push(Item::Port(PortDecl {
                    dir,
                    kind,
                    range: range.clone(),
                    name,
                    init,
                    span: Span::new(start, self.prev_end()),
                }));
                if !self.eat_p(",") {
                    break;
                }
            }
            self.expect_p(";")?;
            return Ok(());
        }
        if self.net_kind_ahead() {
            let kind = if self.is_kw(Kw::Wire) {
                NetKind::Wire
            } else {
                NetKind::Reg
            };
            self.bump();
            let shared = self.range_opt()?;
            let mut nets = Vec::new();
            loop {
                let name = self.ident()?;
                let own = self.range_opt()?;
                let init = self.init_opt()?;
                nets.push(NamedNet {
                    name,
                    range: own.or_else(|| shared.clone()),
                    init,
                });
                if !self.eat_p(",") {
                    break;
                }
            }
            let span = Span::new(start, self.prev_end());
            self.expect_p(";")?;
            out.push(Item::Net(NetDecl { kind, nets, span }));
            return Ok(());
        }
        if self.is_kw(Kw::Parameter) || self.is_kw(Kw::Localparam) {
            let local = self.is_kw(Kw::Localparam);
            self.bump();
            loop {
                let name = self.ident()?;
                self.reject_param_range()?;
                self.expect_p("=")?;
                let value = self.expr()?;
                out.push(Item::Param(ParamDecl {
                    local,
                    name,
                    value,
                    span: Span::new(start, self.prev_end()),
                }));
                if !self.eat_p(",") {
                    break;
                }
            }
            self.expect_p(";")?;
            return Ok(());
        }
        if self.eat_kw(Kw::Assign) {
            loop {
                let lhs_start = self.offset();
                let lhs = self.lhs()?;
                self.expect_eq()?;
                let rhs = self.expr()?;
                out.push(Item::Assign(Assign {
                    lhs,
                    rhs,
                    span: Span::new(lhs_start, self.prev_end()),
                }));
                if !self.eat_p(",") {
                    break;
                }
            }
            self.expect_p(";")?;
            return Ok(());
        }
        if self.eat_kw(Kw::Always) {
            let always = self.always(start)?;
            out.push(Item::Always(always));
            return Ok(());
        }
        if self.is_ident() || self.gate_kw().is_some() {
            let instance = self.instance()?;
            out.push(Item::Instance(instance));
            return Ok(());
        }
        if let Tok::Directive(directive) = self.peek() {
            return Err(Self::directive_fail(directive, start));
        }
        if let Tok::Reserved(word) = self.peek() {
            return Err(Self::reserved_fail(word, start));
        }
        if self.is_kw(Kw::Begin)
            || self.is_kw(Kw::End)
            || self.is_kw(Kw::If)
            || self.is_kw(Kw::Else)
        {
            return Err(Fail::unsupported(
                "`begin` / `end` / `if` / `else` 只能出现在 `always` 块内（需求 FR-VF-02）",
                start,
            ));
        }
        Err(Fail::parse(
            format!("模块体内不允许{}", describe(self.peek())),
            start,
        ))
    }

    fn net_kind_ahead(&self) -> bool {
        self.is_kw(Kw::Wire) || self.is_kw(Kw::Reg)
    }

    fn instance(&mut self) -> PResult<Instance> {
        let start = self.offset();
        let callee = match self.gate_kw() {
            Some(gate) => {
                self.bump();
                Callee::Gate(gate)
            }
            None => Callee::Module(self.ident()?),
        };
        let mut params = Vec::new();
        if self.is_p("#") {
            if matches!(callee, Callee::Gate(_)) {
                return Err(Fail::unsupported(
                    "门级原语的延迟 / 强度说明 `#(...)` 不在导入子集内（需求 §9.1.1 的 8 种原语按无延迟形式导入）",
                    self.offset(),
                ));
            }
            params = self.param_conns()?;
        }
        let name = if self.is_ident() {
            Some(self.ident()?)
        } else {
            None
        };
        if name.is_none() && matches!(callee, Callee::Module(_)) {
            return Err(Fail::parse(
                "模块实例化必须有实例名：`mod inst (.a(x));`",
                self.offset(),
            ));
        }
        let conns = self.paren_conns()?;
        self.expect_p(";")?;
        Ok(Instance {
            callee,
            params,
            name,
            conns,
            span: Span::new(start, self.prev_end()),
        })
    }

    fn param_conns(&mut self) -> PResult<Vec<Conn>> {
        self.expect_p("#")?;
        self.paren_conns()
    }

    fn paren_conns(&mut self) -> PResult<Vec<Conn>> {
        self.expect_p("(")?;
        let mut out = Vec::new();
        if !self.is_p(")") {
            loop {
                out.push(self.conn()?);
                if !self.eat_p(",") {
                    break;
                }
            }
        }
        self.expect_p(")")?;
        Ok(out)
    }

    fn conn(&mut self) -> PResult<Conn> {
        if !self.eat_p(".") {
            return Ok(Conn::Positional(self.expr()?));
        }
        let port = self.ident()?;
        if !self.is_p("(") {
            return Ok(Conn::Named { port, expr: None });
        }
        self.bump();
        let expr = if self.is_p(")") {
            None
        } else {
            Some(self.expr()?)
        };
        self.expect_p(")")?;
        Ok(Conn::Named { port, expr })
    }

    // ---------- always ----------

    fn always(&mut self, start: usize) -> PResult<Always> {
        const SINGLE_EDGE: &str = "`always` 的敏感表只接受单一边沿形式 `@(posedge clk)` / `@(negedge clk)`（需求 FR-VF-02）；组合敏感表与电平敏感的 `always` 不在导入子集内";
        self.expect_p("@")?;
        if self.is_p("*") {
            return Err(Fail::unsupported(SINGLE_EDGE, self.offset()));
        }
        self.expect_p("(")?;
        if self.is_p("*") {
            return Err(Fail::unsupported(SINGLE_EDGE, self.offset()));
        }
        let edge_start = self.offset();
        let edge = if self.eat_kw(Kw::PosEdge) {
            Edge::Posedge
        } else if self.eat_kw(Kw::NegEdge) {
            Edge::Negedge
        } else {
            return Err(Fail::unsupported(SINGLE_EDGE, edge_start));
        };
        let clock = self.ident()?;
        let async_reset = if self.eat_kw(Kw::Or) {
            if !self.eat_kw(Kw::PosEdge) {
                return Err(Fail::unsupported(SINGLE_EDGE, self.offset()));
            }
            Some(self.ident()?)
        } else {
            None
        };
        if !self.is_p(")") {
            return Err(Fail::unsupported(
                format!(
                    "敏感表只接受单一边沿信号，此处另有{}；异步复位 `always @(posedge clk or posedge rst)` 在 P0 导入报错（需求 §4.6.10），同步复位请写 `always @(posedge clk) if (rst) … else …`",
                    describe(self.peek())
                ),
                self.offset(),
            ));
        }
        self.expect_p(")")?;
        let body = self.always_body()?;
        Ok(Always {
            edge,
            clock,
            async_reset,
            body,
            span: Span::new(start, self.prev_end()),
        })
    }

    fn always_body(&mut self) -> PResult<AlwaysBody> {
        let start = self.offset();
        match self.stmt()? {
            Stmt::Nba(nba) => Ok(AlwaysBody::Plain(nba)),
            Stmt::Cond(cond) => Ok(AlwaysBody::Cond(Box::new(AlwaysCond {
                cond: cond.cond,
                taken: cond.taken,
                update: cond.update,
                span: Span::new(start, self.prev_end()),
            }))),
        }
    }

    fn stmt(&mut self) -> PResult<Stmt> {
        if let Tok::Reserved(word) = self.peek() {
            // `case` / `initial` / `for` 一类写在 `always` 里是合法 Verilog，只是不属子集。
            return Err(Self::reserved_fail(word, self.offset()));
        }
        if self.eat_kw(Kw::Begin) {
            let inner = self.stmt()?;
            if self.eat_kw(Kw::End) {
                return Ok(inner);
            }
            return Err(Fail::unsupported(
                "`begin` / `end` 块里只允许一条语句且必须以 `end` 收尾（需求 FR-VF-02 只放行两种 `always` 形状）",
                self.offset(),
            ));
        }
        if self.is_p("#") {
            return Err(Fail::unsupported(
                "`always` 块内的延迟控制 `#10` 不在导入子集内（需求 FR-VF-02）",
                self.offset(),
            ));
        }
        if self.eat_kw(Kw::If) {
            self.expect_p("(")?;
            let cond = self.expr()?;
            self.expect_p(")")?;
            let taken_off = self.offset();
            let taken = Some(self.nba_branch(taken_off)?);
            let update = if self.eat_kw(Kw::Else) {
                let update_off = self.offset();
                Some(self.nba_branch(update_off)?)
            } else {
                None
            };
            return Ok(Stmt::Cond(Box::new(CondStmt {
                cond,
                taken,
                update,
            })));
        }
        Ok(Stmt::Nba(self.nba_stmt()?))
    }

    /// `if` / `else` 的一个分支：恰好一条非阻塞赋值（`begin` 包装可省）。
    fn nba_branch(&mut self, off: usize) -> PResult<Nba> {
        match self.stmt()? {
            Stmt::Nba(nba) => Ok(nba),
            Stmt::Cond(_) => Err(Fail::unsupported(
                "`if` 的分支里再套 `if`（`else if` 链）不在导入子集内（需求 FR-VF-02）",
                off,
            )),
        }
    }

    fn nba_stmt(&mut self) -> PResult<Nba> {
        let start = self.offset();
        let lhs = self.lhs()?;
        let rhs = self.expect_le()?;
        self.expect_p(";")?;
        Ok(Nba {
            lhs,
            rhs,
            span: Span::new(start, self.prev_end()),
        })
    }

    // ---------- 左值 ----------

    fn lhs(&mut self) -> PResult<Lhs> {
        let start = self.offset();
        if self.is_p("{") {
            self.reject_nested_concat()?;
            self.bump();
            self.brace_depth += 1;
            let parsed = self.lhs_concat(start);
            self.brace_depth -= 1;
            return parsed;
        }
        let base = self.ident()?;
        let sel = self.sel_opt()?;
        Ok(Lhs::One(Lvalue {
            span: Span::new(start, self.prev_end()),
            base,
            sel,
        }))
    }

    fn lhs_concat(&mut self, start: usize) -> PResult<Lhs> {
        self.reject_replication()?;
        let mut items = Vec::new();
        loop {
            items.push(self.lhs()?);
            if !self.eat_p(",") {
                break;
            }
        }
        let close = self.expect_p("}")?;
        Ok(Lhs::Concat {
            items,
            span: Span::new(start, close.end),
        })
    }

    fn sel_opt(&mut self) -> PResult<Option<Sel>> {
        if self.is_p("[") {
            self.sel_after_bracket().map(Some)
        } else {
            Ok(None)
        }
    }

    /// 游标停在 `[` 上：读 `[i]` 或 `[msb:lsb]`（需求 §4.6.4 的两种选择形式）。
    fn sel_after_bracket(&mut self) -> PResult<Sel> {
        self.expect_p("[")?;
        let first = self.expr()?;
        if self.eat_p(":") {
            let lsb = self.expr()?;
            self.expect_p("]")?;
            return Ok(Sel::Part {
                msb: Box::new(first),
                lsb: Box::new(lsb),
            });
        }
        if self.is_p("+:") || self.is_p("-:") {
            return Err(Fail::unsupported(
                "索引部分选 `a[i +: w]` 不在导入子集内（需求 §4.6.4 只接受 `a[i]` 与 `a[msb:lsb]`）",
                self.offset(),
            ));
        }
        self.expect_p("]")?;
        Ok(Sel::Bit(Box::new(first)))
    }

    fn range_opt(&mut self) -> PResult<Option<Range>> {
        if !self.is_p("[") {
            return Ok(None);
        }
        let open = self.expect_p("[")?;
        let msb = self.expr()?;
        self.expect_p(":")?;
        let lsb = self.expr()?;
        let close = self.expect_p("]")?;
        Ok(Some(Range {
            msb,
            lsb,
            span: Span::new(open.start, close.end),
        }))
    }

    // ---------- 赋值右侧的运算符 ----------

    /// `assign` 与声明初值的 `=`；复合赋值单独报错，免得被判成语法错误。
    fn expect_eq(&mut self) -> PResult<Span> {
        let span = self.cur_span();
        if self.eat_p("=") {
            return Ok(span);
        }
        if let Some(fail) = self.compound_assign() {
            return Err(fail);
        }
        Err(self.unexpected("`=`"))
    }

    /// `always` 内的 `<=`；阻塞赋值与复合赋值各给定向说明。
    fn expect_le(&mut self) -> PResult<Expr> {
        if self.is_p("=") {
            return Err(Fail::unsupported(
                "`always` 块内只接受非阻塞赋值 `<=`（需求 FR-VF-02），此处是阻塞赋值 `=`",
                self.offset(),
            ));
        }
        if let Some(fail) = self.compound_assign() {
            return Err(fail);
        }
        self.expect_p("<=")?;
        self.expr()
    }

    fn compound_assign(&self) -> Option<Fail> {
        let p = match self.peek() {
            Tok::P(p) => *p,
            _ => return None,
        };
        if !matches!(p, "+=" | "-=" | "*=" | "/=" | "%=" | "&=" | "|=" | "^=") {
            return None;
        }
        Some(Fail::unsupported(
            format!(
                "复合赋值 `{p}` 不在导入子集内（需求 FR-VF-02：`assign` 用 `=`，`always` 内用 `<=`）"
            ),
            self.offset(),
        ))
    }

    // ---------- 表达式 ----------

    fn expr(&mut self) -> PResult<Expr> {
        self.ternary()
    }

    fn ternary(&mut self) -> PResult<Expr> {
        let start = self.offset();
        let cond = self.binary(0)?;
        if !self.eat_p("?") {
            return Ok(cond);
        }
        let yes = self.expr()?;
        self.expect_p(":")?;
        let no = self.ternary()?;
        Ok(Expr::Ternary {
            cond: Box::new(cond),
            yes: Box::new(yes),
            no: Box::new(no),
            span: Span::new(start, self.prev_end()),
        })
    }

    /// 优先级由小到大：`|` `^` `&` 等值 关系 移位 加减（需求 §4.6.4 的运算符闭集，IEEE 同级表）。
    fn binary(&mut self, min_prec: u8) -> PResult<Expr> {
        let start = self.offset();
        let mut lhs = self.unary()?;
        loop {
            let step = match self.binop() {
                Some((prec, op)) if prec >= min_prec => (prec, op),
                Some(_) => break,
                None => {
                    if let Some(fail) = self.excluded_binop() {
                        return Err(fail);
                    }
                    break;
                }
            };
            self.bump();
            let rhs = self.binary(step.0 + 1)?;
            lhs = Expr::Binary {
                op: step.1,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: Span::new(start, self.prev_end()),
            };
        }
        Ok(lhs)
    }

    fn binop(&self) -> Option<(u8, BinOp)> {
        let p = match self.peek() {
            Tok::P(p) => *p,
            _ => return None,
        };
        let op = match p {
            "|" => (0, BinOp::Bor),
            "^" => (1, BinOp::Bxor),
            "&" => (2, BinOp::Band),
            "==" => (3, BinOp::Eq),
            "!=" => (3, BinOp::Ne),
            "<" => (4, BinOp::Lt),
            "<=" => (4, BinOp::Le),
            ">" => (4, BinOp::Gt),
            ">=" => (4, BinOp::Ge),
            "<<" => (5, BinOp::Shl),
            ">>" => (5, BinOp::Shr),
            "+" => (6, BinOp::Add),
            "-" => (6, BinOp::Sub),
            "*" => (7, BinOp::Mul),
            _ => return None,
        };
        Some(op)
    }

    /// 合法 Verilog、但被需求 §4.6.4 从闭集里排除的二目 / 复合运算符。
    fn excluded_binop(&self) -> Option<Fail> {
        let p = match self.peek() {
            Tok::P(p) => *p,
            _ => return None,
        };
        let desc = match p {
            "/" | "%" => "除法 `/` 与取余 `%` 不在导入子集内（需求 §4.6.4 的运算符闭集不含它们）",
            "**" => "幂运算 `**` 不在导入子集内（需求 §4.6.4）",
            "&&" | "||" => "逻辑与 `&&` / 逻辑或 `||` 不在导入子集内（需求 §4.6.4）；条件位置请用按位 `&` / `|`",
            "===" | "!==" => "case 等值 `===` / `!==` 不在导入子集内（需求 §4.6.4 只列 `==` / `!=`）",
            ">>>" => "算术右移 `>>>` 不在导入子集内（需求 §4.6.4；P0 不支持 signed）",
            "~^" | "^~" => "同或 `~^` / `^~` 不在导入子集内（需求 §4.6.4）；请用 `!(a ^ b)` 或 `xnor` 门原语",
            "~&" | "&~" => "`~&` / `&~` 复合归约运算符不在导入子集内（需求 §4.6.4）",
            _ => return None,
        };
        Some(Fail::unsupported(desc, self.offset()))
    }

    fn unary(&mut self) -> PResult<Expr> {
        let start = self.offset();
        let op = match self.peek() {
            Tok::P("~") => UnOp::BitNot,
            Tok::P("!") => UnOp::Not,
            Tok::P("-") => UnOp::Minus,
            Tok::P("+") => UnOp::Plus,
            Tok::P(p @ ("&" | "|" | "^" | "~&" | "&~" | "~^" | "^~")) => {
                return Err(Fail::unsupported(
                    format!(
                        "归约 / 复合归约运算符 `{p}`（如 `&a`）不在导入子集内（需求 §4.6.4 排除归约运算符）；多位判断请用位选或等值比较"
                    ),
                    start,
                ))
            }
            _ => return self.primary(),
        };
        self.bump();
        let arg = self.unary()?;
        Ok(Expr::Unary {
            op,
            arg: Box::new(arg),
            span: Span::new(start, self.prev_end()),
        })
    }

    fn primary(&mut self) -> PResult<Expr> {
        let span = self.cur_span();
        let start = span.start;
        match self.bump() {
            Tok::Num(lit) => {
                self.check_lit(&lit, start)?;
                Ok(Expr::Num { lit, span })
            }
            Tok::Ident(text) => {
                let name = Ident { text, span };
                if self.is_p("[") {
                    let sel = self.sel_after_bracket()?;
                    return Ok(Expr::Select {
                        base: name,
                        sel,
                        span: Span::new(start, self.prev_end()),
                    });
                }
                if self.is_p("(") {
                    return Err(Fail::unsupported(
                        format!(
                            "函数调用 `{}(…)` 不在导入子集内（需求 §4.6.4 排除函数与系统函数）",
                            name.text
                        ),
                        self.offset(),
                    ));
                }
                Ok(Expr::Name(name))
            }
            Tok::P("(") => {
                let inner = self.expr()?;
                self.expect_p(")")?;
                Ok(inner)
            }
            Tok::P("{") => {
                self.reject_nested_concat()?;
                self.brace_depth += 1;
                let parsed = self.expr_concat(start);
                self.brace_depth -= 1;
                parsed
            }
            Tok::P("[") => Err(Fail::parse(
                "位选与被选对象必须挂在信号名上（`a[i]` / `a[msb:lsb]`）",
                start,
            )),
            Tok::P("'") => Err(Fail::unsupported(
                "不带位宽的字面量（`'b1010`）不在导入子集内（需求 §4.6.4 要求写成 `N'bX` / `N'hX` / `N'dX` 或十进制）",
                start,
            )),
            Tok::Str(_) => Err(Fail::unsupported(
                "字符串字面量不在导入子集内（需求 §4.6.4 排除字符串）",
                start,
            )),
            Tok::Directive(directive) => Err(Self::directive_fail(&directive, start)),
            Tok::Reserved(word) => Err(Self::reserved_fail(&word, start)),
            other => Err(Fail::parse(
                format!("此处不是合法表达式，得到{}", describe(&other)),
                start,
            )),
        }
    }

    fn expr_concat(&mut self, start: usize) -> PResult<Expr> {
        self.reject_replication()?;
        let mut items = Vec::new();
        loop {
            items.push(self.expr()?);
            if !self.eat_p(",") {
                break;
            }
        }
        let close = self.expect_p("}")?;
        Ok(Expr::Concat {
            items,
            span: Span::new(start, close.end),
        })
    }

    fn at_replication(&self) -> bool {
        // 游标停在 `{` 之后的第一项上：`{N{a}}` 的 `N` 是数字或参数名，后面紧跟又一个 `{`。
        matches!(self.peek(), Tok::Num(_) | Tok::Ident(_))
            && matches!(self.peek_next(), Tok::P("{"))
    }

    fn reject_replication(&self) -> PResult<()> {
        if self.at_replication() {
            return Err(Fail::unsupported(
                "复制拼接 `{N{a}}` 不在导入子集内（需求 §4.6.4 只列一级拼接 `{a, b}`）",
                self.offset(),
            ));
        }
        Ok(())
    }

    fn reject_nested_concat(&self) -> PResult<()> {
        if self.brace_depth > 0 {
            return Err(Fail::unsupported(
                "拼接只允许一级（需求 §4.6.4：`{a, b}` 可，`{a, {b, c}}` 不可）",
                self.offset(),
            ));
        }
        Ok(())
    }

    /// 字面量子集（需求 §4.6.4）：十进制与 `N'bX` / `N'hX` / `N'dX`，不含八进制与 signed。
    fn check_lit(&self, lit: &Num, off: usize) -> PResult<()> {
        if lit.signed {
            return Err(Fail::unsupported(
                "带符号字面量 `N'sbX` 不在导入子集内（需求 §4.6.4：P0 不支持 signed）",
                off,
            ));
        }
        if lit.base == Base::Oct {
            return Err(Fail::unsupported(
                "八进制字面量 `N'oX` 不在导入子集内（需求 §4.6.4 只列十进制与 `N'bX` / `N'hX` / `N'dX`）",
                off,
            ));
        }
        if lit.width == Some(0) {
            return Err(Fail::parse("字面量的位宽不能为 0", off));
        }
        Ok(())
    }
}

/// 诊断文本里对 token 的人话称呼。
fn describe(tok: &Tok) -> String {
    match tok {
        Tok::Ident(name) => format!("标识符 `{name}`"),
        Tok::Kw(kw) => format!("关键字 `{}`", kw.word()),
        Tok::Reserved(word) => format!("保留字 `{word}`"),
        Tok::Num(_) => "数字字面量".to_owned(),
        Tok::P(p) => format!("`{p}`"),
        Tok::Str(_) => "字符串字面量".to_owned(),
        Tok::Directive(directive) => format!("编译指令 `{directive}`"),
        Tok::Eof => "文件结尾".to_owned(),
    }
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
