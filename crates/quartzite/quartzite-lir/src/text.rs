//! The canonical `LIR@1` text (29.5.7 Grammar, Canonical text; LV10).
//!
//! [`parse_unit`] reads the grammar of 29.5.7 strictly, then checks the numbering and row-order rules
//! (Canonical text items 1 to 3), then prints the unit and compares bytes: a text is canonical exactly
//! when printing what was parsed gives the same bytes (LV10).

use regolith_diag::Symbol;

use crate::names::Named;
use crate::unit::{
    ArithOp, Block, BlockLine, BoundKind, BoundRow, DataKind, DivOp, FcmpPred, FloatBinOp,
    IcmpPred, Init, Instr, IntMode, LirData, LirFn, LirSpace, LirTy, LirUnit, MemClass, Op, Param,
    Place, RangeRow, ShiftBitOp, Slot, SpanPos, SpanRow, Target, Terminator, UnaryOp, Value,
    WindowKind, WindowRow,
};
use crate::verify::{LirRule, Refusal};

/// Append formatted text and a newline to a text buffer. Appending to a `String` cannot fail,
/// so there is no result to drop (unlike `writeln!`, whose `fmt::Result` is vacuous here).
fn emit_line(buf: &mut String, args: std::fmt::Arguments<'_>) {
    emit(buf, args);
    buf.push('\n');
}

/// Append formatted text to a text buffer (infallible, as [`emit_line`]).
fn emit(buf: &mut String, args: std::fmt::Arguments<'_>) {
    buf.push_str(&args.to_string());
}

/// Parse one canonical unit. No rule but LV10 is judged here.
///
/// # Errors
/// A [`Refusal`] naming `LV10` on any text that is not canonical (29.5.7).
pub fn parse_unit(text: &[u8]) -> Result<LirUnit, Refusal> {
    let unit_name = header_unit_name(text);
    let refuse = |detail: String| Refusal {
        rule: LirRule::LV10,
        unit: unit_name.clone(),
        at: None,
        detail,
    };
    let s = std::str::from_utf8(text).map_err(|_| refuse("text is not UTF-8".to_owned()))?;
    let unit = Parser::new(s).unit().map_err(|e| refuse(e.0))?;
    check_numbering(&unit).map_err(|e| refuse(e.0))?;
    check_row_order(&unit).map_err(|e| refuse(e.0))?;
    if print_unit(&unit) != text {
        return Err(refuse(
            "printing the parsed unit gives other bytes".to_owned(),
        ));
    }
    Ok(unit)
}

/// Print a unit canonically; `print_unit(&parse_unit(t)?) == t` on every canonical `t`.
pub fn print_unit(unit: &LirUnit) -> Vec<u8> {
    let mut o = String::new();
    emit_line(&mut o, format_args!("lir 1"));
    emit_line(
        &mut o,
        format_args!("unit {} context {}", unit.name, unit.context),
    );
    for sp in &unit.spaces {
        let stack = if sp.stack { " stack" } else { "" };
        emit_line(
            &mut o,
            format_args!("space {} bits {}{stack}", sp.name, sp.bits),
        );
    }
    for d in &unit.data {
        let vectors = if d.vectors { " vectors" } else { "" };
        let init: Vec<String> = d.init.iter().map(init_text).collect();
        emit_line(
            &mut o,
            format_args!(
                "data @{} {} {} {}{vectors} align {} = {}",
                d.sym,
                d.space,
                d.kind,
                place_text(&d.place),
                d.align,
                init.join(", ")
            ),
        );
    }
    for f in &unit.fns {
        print_fn(&mut o, f);
    }
    for b in &unit.bounds {
        let bound = match &b.bound {
            BoundKind::Count(n) => n.to_string(),
            BoundKind::Unbounded => "unbounded".to_owned(),
            BoundKind::Extent { region, kind, step } => {
                format!("extent {region}.{kind} {step}")
            }
        };
        emit_line(
            &mut o,
            format_args!("bound @{} b{} {bound}", b.func, b.block),
        );
    }
    for r in &unit.ranges {
        emit_line(
            &mut o,
            format_args!("range @{} v{} {}..={}", r.func, r.value.0, r.lo, r.hi),
        );
    }
    for w in &unit.windows {
        let kind = match w.kind {
            WindowKind::Sequence => "sequence",
            WindowKind::ConstTime => "const_time",
        };
        emit_line(
            &mut o,
            format_args!(
                "window @{} w{} {kind} b{}.{} ..= b{}.{}",
                w.func, w.id, w.from.block, w.from.line, w.to.block, w.to.line
            ),
        );
    }
    for s in &unit.spans {
        let pos = match &s.pos {
            SpanPos::Source { path, line, col } => format!("{path}:{line}:{col}"),
            SpanPos::Generated(svc) => format!("generated({svc})"),
        };
        emit_line(
            &mut o,
            format_args!("span @{} b{}.{} {pos}", s.func, s.at.block, s.at.line),
        );
    }
    o.into_bytes()
}

fn place_text(p: &Place) -> &str {
    match p {
        Place::Default => "default",
        Place::Named(n) => n.as_str(),
    }
}

fn hex_text(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        emit(&mut s, format_args!("{b:02x}"));
    }
    s
}

fn addr_text(sym: &Symbol, offset: u64) -> String {
    if offset == 0 {
        format!("addr @{sym}")
    } else {
        format!("addr @{sym} + {offset}")
    }
}

fn init_text(i: &Init) -> String {
    match i {
        Init::Bytes(b) => hex_text(b),
        Init::Zero(n) => format!("zero {n}"),
        Init::Addr { sym, offset } => addr_text(sym, *offset),
    }
}

fn params_text(ps: &[crate::unit::Param]) -> String {
    ps.iter()
        .map(|p| format!("v{}: {}", p.value.0, p.ty))
        .collect::<Vec<_>>()
        .join(", ")
}

fn values_text(vs: &[Value]) -> String {
    vs.iter()
        .map(|v| format!("v{}", v.0))
        .collect::<Vec<_>>()
        .join(", ")
}

fn target_text(t: &Target) -> String {
    format!("b{}({})", t.block, values_text(&t.args))
}

fn print_fn(o: &mut String, f: &LirFn) {
    let result = f
        .result
        .map_or_else(|| "void".to_owned(), |t| t.to_string());
    let noreturn = if f.noreturn { " noreturn" } else { "" };
    let place = f
        .place
        .as_ref()
        .map(|p| format!(" place {}", place_text(p)))
        .unwrap_or_default();
    emit_line(
        o,
        format_args!(
            "fn @{}({}) -> {result}{noreturn}{place} {{",
            f.sym,
            params_text(&f.params)
        ),
    );
    for s in &f.slots {
        emit_line(
            o,
            format_args!("slot s{} {} align {}", s.id, s.size, s.align),
        );
    }
    for b in &f.blocks {
        emit_line(o, format_args!("b{}({}):", b.id, params_text(&b.params)));
        for i in &b.instrs {
            emit_line(o, format_args!("    {}", instr_text(i)));
        }
        emit_line(o, format_args!("    {}", term_text(&b.term)));
    }
    emit_line(o, format_args!("}}"));
}

fn term_text(t: &Terminator) -> String {
    match t {
        Terminator::Jump(t) => format!("jump {}", target_text(t)),
        Terminator::Br {
            cond,
            then,
            otherwise,
        } => format!(
            "br v{}, {}, {}",
            cond.0,
            target_text(then),
            target_text(otherwise)
        ),
        Terminator::Ret(None) => "ret".to_owned(),
        Terminator::Ret(Some(v)) => format!("ret v{}", v.0),
        Terminator::Trap(n) => format!("trap #{n}"),
    }
}

fn instr_text(i: &Instr) -> String {
    let op = op_text(&i.op, i.result.map(|p| p.ty));
    match i.result {
        Some(p) => format!("v{}: {} = {op}", p.value.0, p.ty),
        None => op,
    }
}

/// Digits of an `fconst`: the width of a float result type, else no leading zero.
fn fconst_text(bits: u64, ty: Option<LirTy>) -> String {
    match ty {
        Some(LirTy::F32) => format!("{bits:08x}"),
        Some(LirTy::F64) => format!("{bits:016x}"),
        _ => format!("{bits:x}"),
    }
}

fn site_text(site: Option<u32>) -> String {
    site.map(|n| format!(" site #{n}")).unwrap_or_default()
}

fn op_text(op: &Op, ty: Option<LirTy>) -> String {
    match op {
        Op::Iconst(n) => format!("iconst {n}"),
        Op::Fconst(bits) => format!("fconst {}", fconst_text(*bits, ty)),
        Op::Addr { sym, offset } => addr_text(sym, *offset),
        Op::SlotAddr(k) => format!("slot_addr s{k}"),
        Op::Arith {
            op,
            mode,
            a,
            b,
            site,
        } => format!("{}.{} v{}, v{}{}", *op, *mode, a.0, b.0, site_text(*site)),
        Op::Div { op, a, b, site } => {
            format!("{}.trap v{}, v{} site #{site}", *op, a.0, b.0)
        }
        Op::Bits { op, a, b } => format!("{} v{}, v{}", *op, a.0, b.0),
        Op::Icmp { pred, a, b } => format!("icmp.{} v{}, v{}", *pred, a.0, b.0),
        Op::Fcmp { pred, a, b } => format!("fcmp.{} v{}, v{}", *pred, a.0, b.0),
        Op::Float { op, a, b } => format!("{} v{}, v{}", *op, a.0, b.0),
        Op::Unary { op, a, site } => {
            format!("{} v{}{}", *op, a.0, site_text(*site))
        }
        Op::Select { cond, a, b } => format!("select v{}, v{}, v{}", cond.0, a.0, b.0),
        Op::Load { space, class, addr } => {
            format!("load {space} {} v{}", *class, addr.0)
        }
        Op::Store {
            space,
            class,
            addr,
            value,
        } => format!("store {space} {} v{}, v{}", *class, addr.0, value.0),
        Op::Call { callee, args } => format!("call @{callee}({})", values_text(args)),
        Op::CallSet {
            targets,
            callee,
            args,
            miss,
        } => {
            let ts: Vec<String> = targets.iter().map(|t| format!("@{t}")).collect();
            format!(
                "call_set [{}] v{}({}) miss #{miss}",
                ts.join(", "),
                callee.0,
                values_text(args)
            )
        }
        Op::MaskRaise(level) => format!("mask_raise {level}"),
        Op::MaskRestore(v) => format!("mask_restore v{}", v.0),
        Op::Wait => "wait".to_owned(),
        Op::SpSet(v) => format!("sp_set v{}", v.0),
        Op::Barrier => "barrier".to_owned(),
    }
}

/// The unit name of the header, for the refusal; empty when the header cannot be read.
fn header_unit_name(text: &[u8]) -> Symbol {
    let mut lines = text.split(|b| *b == b'\n');
    let _ = lines.next();
    lines
        .next()
        .and_then(|l| l.strip_prefix(b"unit "))
        .and_then(|rest| rest.split(|b| *b == b' ').next())
        .and_then(|n| std::str::from_utf8(n).ok())
        .map(Symbol::new)
        .unwrap_or_default()
}

/// A parse failure; becomes an LV10 refusal.
struct Bad(String);

type PResult<T> = Result<T, Bad>;

fn bad<T>(msg: impl Into<String>) -> PResult<T> {
    Err(Bad(msg.into()))
}

/// A cursor over one line.
struct Cur<'a> {
    s: &'a str,
    pos: usize,
}

impl<'a> Cur<'a> {
    fn new(s: &'a str) -> Cur<'a> {
        Cur { s, pos: 0 }
    }

    fn rest(&self) -> &'a str {
        &self.s[self.pos..]
    }

    fn at(&self, lit: &str) -> bool {
        self.rest().starts_with(lit)
    }

    fn eat(&mut self, lit: &str) -> bool {
        if self.at(lit) {
            self.pos += lit.len();
            true
        } else {
            false
        }
    }

    /// Consume the first spelling of `T` that starts the rest, giving its value.
    fn eat_in<T: Named>(&mut self) -> Option<T> {
        T::ALL.iter().copied().find(|v| self.eat(&v.to_string()))
    }

    fn lit(&mut self, lit: &str) -> PResult<()> {
        if self.eat(lit) {
            Ok(())
        } else {
            bad(format!("expected `{lit}` at `{}`", self.rest()))
        }
    }

    fn end(&self) -> PResult<()> {
        if self.pos == self.s.len() {
            Ok(())
        } else {
            bad(format!("unexpected `{}`", self.rest()))
        }
    }

    fn take_while(&mut self, f: impl Fn(u8) -> bool) -> &'a str {
        let start = self.pos;
        let bytes = self.s.as_bytes();
        while self.pos < bytes.len() && f(bytes[self.pos]) {
            self.pos += 1;
        }
        &self.s[start..self.pos]
    }

    /// `[A-Za-z_][A-Za-z0-9_.]*`.
    fn name(&mut self) -> PResult<Symbol> {
        let first = self.rest().as_bytes().first().copied();
        if !first.is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') {
            return bad(format!("expected a name at `{}`", self.rest()));
        }
        let n = self.take_while(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'.');
        Ok(Symbol::new(n))
    }

    /// `int`: decimal, no sign, no leading zero.
    fn int(&mut self) -> PResult<u64> {
        let d = self.take_while(|c| c.is_ascii_digit());
        if d.is_empty() || (d.len() > 1 && d.starts_with('0')) {
            return bad(format!("bad int `{d}`"));
        }
        d.parse().or_else(|_| bad(format!("int `{d}` too large")))
    }

    fn int32(&mut self) -> PResult<u32> {
        let n = self.int()?;
        u32::try_from(n).or_else(|_| bad(format!("int `{n}` too large")))
    }

    /// `sint`: `int` or `-` and a non-zero `int`.
    fn sint(&mut self) -> PResult<i128> {
        if self.eat("-") {
            let n = self.int()?;
            if n == 0 {
                return bad("`-0`");
            }
            Ok(-i128::from(n))
        } else {
            Ok(i128::from(self.int()?))
        }
    }

    /// Lower-case hex digits.
    fn hex(&mut self) -> PResult<&'a str> {
        let h = self.take_while(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c));
        if h.is_empty() {
            bad(format!("expected hex at `{}`", self.rest()))
        } else {
            Ok(h)
        }
    }

    fn value(&mut self) -> PResult<Value> {
        self.lit("v")?;
        Ok(Value(self.int32()?))
    }

    fn ty(&mut self) -> PResult<LirTy> {
        self.eat_in::<LirTy>()
            .map_or_else(|| bad(format!("expected a type at `{}`", self.rest())), Ok)
    }

    fn param(&mut self) -> PResult<Param> {
        let value = self.value()?;
        self.lit(": ")?;
        let ty = self.ty()?;
        Ok(Param { value, ty })
    }

    /// `[ x { ", " x } ]` up to `close`, which is consumed.
    fn list<T>(
        &mut self,
        close: &str,
        mut f: impl FnMut(&mut Self) -> PResult<T>,
    ) -> PResult<Vec<T>> {
        let mut out = Vec::new();
        if self.eat(close) {
            return Ok(out);
        }
        loop {
            out.push(f(self)?);
            if self.eat(close) {
                return Ok(out);
            }
            self.lit(", ")?;
        }
    }

    fn kind(&mut self) -> PResult<DataKind> {
        self.eat_in::<DataKind>()
            .map_or_else(|| bad(format!("expected a kind at `{}`", self.rest())), Ok)
    }

    fn place(&mut self) -> PResult<Place> {
        let n = self.name()?;
        Ok(if n.as_str() == "default" {
            Place::Default
        } else {
            Place::Named(n)
        })
    }

    fn target(&mut self) -> PResult<Target> {
        self.lit("b")?;
        let block = self.int32()?;
        self.lit("(")?;
        let args = self.list(")", Cur::value)?;
        Ok(Target { block, args })
    }

    fn block_line(&mut self) -> PResult<BlockLine> {
        self.lit("b")?;
        let block = self.int32()?;
        self.lit(".")?;
        let line = self.int32()?;
        Ok(BlockLine { block, line })
    }

    fn site(&mut self) -> PResult<u32> {
        self.lit(" site #")?;
        self.int32()
    }

    fn addr_tail(&mut self) -> PResult<(Symbol, u64)> {
        let sym = self.name()?;
        let offset = if self.eat(" + ") { self.int()? } else { 0 };
        Ok((sym, offset))
    }
}

/// The parser over the lines of a text.
struct Parser<'a> {
    lines: Vec<&'a str>,
    i: usize,
}

impl<'a> Parser<'a> {
    fn new(s: &'a str) -> Parser<'a> {
        let lines = match s.strip_suffix('\n') {
            Some(body) => body.split('\n').collect(),
            None => Vec::new(),
        };
        Parser { lines, i: 0 }
    }

    fn peek(&self) -> Option<&'a str> {
        self.lines.get(self.i).copied()
    }

    fn next_line(&mut self) -> PResult<&'a str> {
        let l = self
            .peek()
            .ok_or(Bad("unexpected end of text".to_owned()))?;
        self.i += 1;
        Ok(l)
    }

    // frob:accept DUP002 because="record fields are read or written in turn; the matches are shape only while the fields and messages differ; drop when frob ~ZQQAAW6 ships"
    fn unit(mut self) -> PResult<LirUnit> {
        if self.lines.is_empty() {
            return bad("empty text or no final line feed");
        }
        if self.next_line()? != "lir 1" {
            return bad("first line is not `lir 1`");
        }
        let mut c = Cur::new(self.next_line()?);
        c.lit("unit ")?;
        let name = c.name()?;
        c.lit(" context ")?;
        let context = c.name()?;
        c.end()?;
        let mut unit = LirUnit {
            name,
            context,
            spaces: Vec::new(),
            data: Vec::new(),
            fns: Vec::new(),
            bounds: Vec::new(),
            ranges: Vec::new(),
            windows: Vec::new(),
            spans: Vec::new(),
        };
        while let Some(l) = self.peek() {
            if let Some(rest) = l.strip_prefix("space ") {
                self.i += 1;
                unit.spaces.push(space_line(rest)?);
            } else if let Some(rest) = l.strip_prefix("data @") {
                self.i += 1;
                unit.data.push(data_line(rest)?);
            } else if let Some(rest) = l.strip_prefix("fn @") {
                self.i += 1;
                let f = self.function(rest)?;
                unit.fns.push(f);
            } else if let Some(rest) = l.strip_prefix("bound @") {
                self.i += 1;
                unit.bounds.push(bound_line(rest)?);
            } else if let Some(rest) = l.strip_prefix("range @") {
                self.i += 1;
                unit.ranges.push(range_line(rest)?);
            } else if let Some(rest) = l.strip_prefix("window @") {
                self.i += 1;
                unit.windows.push(window_line(rest)?);
            } else if let Some(rest) = l.strip_prefix("span @") {
                self.i += 1;
                unit.spans.push(span_line(rest)?);
            } else {
                return bad(format!("line `{l}` is no line of the grammar"));
            }
        }
        Ok(unit)
    }

    // frob:accept DUP002 because="record fields are read or written in turn; the matches are shape only while the fields and messages differ; drop when frob ~ZQQAAW6 ships"
    fn function(&mut self, header: &str) -> PResult<LirFn> {
        let mut c = Cur::new(header);
        let sym = c.name()?;
        c.lit("(")?;
        let params = c.list(")", Cur::param)?;
        c.lit(" -> ")?;
        let result = if c.eat("void") { None } else { Some(c.ty()?) };
        let noreturn = c.eat(" noreturn");
        let place = if c.eat(" place ") {
            Some(c.place()?)
        } else {
            None
        };
        c.lit(" {")?;
        c.end()?;
        let mut slots = Vec::new();
        while let Some(rest) = self.peek().and_then(|l| l.strip_prefix("slot s")) {
            self.i += 1;
            let mut c = Cur::new(rest);
            let id = c.int32()?;
            c.lit(" ")?;
            let size = c.int()?;
            c.lit(" align ")?;
            let align = c.int()?;
            c.end()?;
            slots.push(Slot { id, size, align });
        }
        let mut blocks = Vec::new();
        loop {
            let l = self.next_line()?;
            if l == "}" {
                break;
            }
            blocks.push(self.block(l)?);
        }
        if blocks.is_empty() {
            return bad(format!("function `{sym}` has no block"));
        }
        Ok(LirFn {
            sym,
            params,
            result,
            noreturn,
            place,
            slots,
            blocks,
        })
    }

    fn block(&mut self, header: &str) -> PResult<Block> {
        let mut c = Cur::new(header);
        c.lit("b")?;
        let id = c.int32()?;
        c.lit("(")?;
        let params = c.list(")", Cur::param)?;
        c.lit(":")?;
        c.end()?;
        let mut instrs = Vec::new();
        loop {
            let l = self.next_line()?;
            let body = l
                .strip_prefix("    ")
                .ok_or_else(|| Bad(format!("block b{id} has no terminator")))?;
            if let Some(term) = terminator(body)? {
                return Ok(Block {
                    id,
                    params,
                    instrs,
                    term,
                });
            }
            instrs.push(instr(body)?);
        }
    }
}

// frob:accept DUP002 because="record fields are read or written in turn; the matches are shape only while the fields and messages differ; drop when frob ~ZQQAAW6 ships"
fn space_line(rest: &str) -> PResult<LirSpace> {
    let mut c = Cur::new(rest);
    let name = c.name()?;
    c.lit(" bits ")?;
    let bits = match c.int()? {
        16 => 16,
        32 => 32,
        n => return bad(format!("space bits {n} is not 16 or 32")),
    };
    let stack = c.eat(" stack");
    c.end()?;
    Ok(LirSpace { name, bits, stack })
}

// frob:accept DUP002 because="record fields are read or written in turn; the matches are shape only while the fields and messages differ; drop when frob ~ZQQAAW6 ships"
fn data_line(rest: &str) -> PResult<LirData> {
    let mut c = Cur::new(rest);
    let sym = c.name()?;
    c.lit(" ")?;
    let space = c.name()?;
    c.lit(" ")?;
    let kind = c.kind()?;
    c.lit(" ")?;
    let place = c.place()?;
    let vectors = c.eat(" vectors");
    c.lit(" align ")?;
    let align = c.int()?;
    c.lit(" = ")?;
    let mut init = Vec::new();
    loop {
        if c.eat("zero ") {
            init.push(Init::Zero(c.int()?));
        } else if c.eat("addr @") {
            let (sym, offset) = c.addr_tail()?;
            init.push(Init::Addr { sym, offset });
        } else {
            let h = c.hex()?;
            init.push(Init::Bytes(hex_bytes(h)?));
        }
        if c.pos == c.s.len() {
            break;
        }
        c.lit(", ")?;
    }
    Ok(LirData {
        sym,
        space,
        kind,
        place,
        vectors,
        align,
        init,
    })
}

fn hex_bytes(h: &str) -> PResult<Vec<u8>> {
    if !h.len().is_multiple_of(2) {
        return bad(format!("odd hex bytes `{h}`"));
    }
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).or_else(|_| bad(format!("bad hex `{h}`"))))
        .collect()
}

fn bound_line(rest: &str) -> PResult<BoundRow> {
    let mut c = Cur::new(rest);
    let func = c.name()?;
    c.lit(" b")?;
    let block = c.int32()?;
    c.lit(" ")?;
    let bound = if c.eat("unbounded") {
        BoundKind::Unbounded
    } else if c.eat("extent ") {
        let rk = c.name()?;
        let (region, kind) = rk
            .as_str()
            .rsplit_once('.')
            .ok_or_else(|| Bad(format!("extent `{rk}` is not <region>.<kind>")))?;
        let kind = Cur::new(kind).kind_whole()?;
        c.lit(" ")?;
        let step = c.int()?;
        BoundKind::Extent {
            region: Symbol::new(region),
            kind,
            step,
        }
    } else {
        BoundKind::Count(c.int()?)
    };
    c.end()?;
    Ok(BoundRow { func, block, bound })
}

impl Cur<'_> {
    fn kind_whole(mut self) -> PResult<DataKind> {
        let k = self.kind()?;
        self.end()?;
        Ok(k)
    }
}

fn range_line(rest: &str) -> PResult<RangeRow> {
    let mut c = Cur::new(rest);
    let func = c.name()?;
    c.lit(" ")?;
    let value = c.value()?;
    c.lit(" ")?;
    let lo = c.sint()?;
    c.lit("..=")?;
    let hi = c.sint()?;
    c.end()?;
    Ok(RangeRow {
        func,
        value,
        lo,
        hi,
    })
}

fn window_line(rest: &str) -> PResult<WindowRow> {
    let mut c = Cur::new(rest);
    let func = c.name()?;
    c.lit(" w")?;
    let id = c.int32()?;
    c.lit(" ")?;
    let kind = if c.eat("sequence") {
        WindowKind::Sequence
    } else if c.eat("const_time") {
        WindowKind::ConstTime
    } else {
        return bad("window kind");
    };
    c.lit(" ")?;
    let from = c.block_line()?;
    c.lit(" ..= ")?;
    let to = c.block_line()?;
    c.end()?;
    Ok(WindowRow {
        func,
        id,
        kind,
        from,
        to,
    })
}

fn span_line(rest: &str) -> PResult<SpanRow> {
    let mut c = Cur::new(rest);
    let func = c.name()?;
    c.lit(" ")?;
    let at = c.block_line()?;
    c.lit(" ")?;
    let pos = if c.eat("generated(") {
        let svc = c.name()?;
        c.lit(")")?;
        c.end()?;
        SpanPos::Generated(svc)
    } else {
        let tail = c.rest();
        let (head, col) = tail
            .rsplit_once(':')
            .ok_or_else(|| Bad(format!("span position `{tail}`")))?;
        let (path, line) = head
            .rsplit_once(':')
            .ok_or_else(|| Bad(format!("span position `{tail}`")))?;
        if path.is_empty()
            || path
                .bytes()
                .any(|b| b == b' ' || b == b'\\' || !b.is_ascii_graphic())
        {
            return bad(format!("span path `{path}`"));
        }
        let line = whole_int32(line)?;
        let col = whole_int32(col)?;
        SpanPos::Source {
            path: path.to_owned(),
            line,
            col,
        }
    };
    Ok(SpanRow { func, at, pos })
}

fn whole_int32(s: &str) -> PResult<u32> {
    let mut c = Cur::new(s);
    let n = c.int32()?;
    c.end()?;
    Ok(n)
}

/// A terminator line, or `None` when the line is an instruction.
fn terminator(body: &str) -> PResult<Option<Terminator>> {
    let mut c = Cur::new(body);
    let t = if c.eat("jump ") {
        Terminator::Jump(c.target()?)
    } else if c.eat("br ") {
        let cond = c.value()?;
        c.lit(", ")?;
        let then = c.target()?;
        c.lit(", ")?;
        let otherwise = c.target()?;
        Terminator::Br {
            cond,
            then,
            otherwise,
        }
    } else if c.eat("ret") {
        if c.eat(" ") {
            Terminator::Ret(Some(c.value()?))
        } else {
            Terminator::Ret(None)
        }
    } else if c.eat("trap #") {
        Terminator::Trap(c.int32()?)
    } else {
        return Ok(None);
    };
    c.end()?;
    Ok(Some(t))
}

fn instr(body: &str) -> PResult<Instr> {
    let mut c = Cur::new(body);
    let result = if c.at("v") {
        let p = c.param()?;
        c.lit(" = ")?;
        Some(p)
    } else {
        None
    };
    let op = op(&mut c)?;
    c.end()?;
    Ok(Instr { result, op })
}

fn two(c: &mut Cur<'_>) -> PResult<(Value, Value)> {
    c.lit(" ")?;
    let a = c.value()?;
    c.lit(", ")?;
    let b = c.value()?;
    Ok((a, b))
}

fn class(c: &mut Cur<'_>) -> PResult<MemClass> {
    c.eat_in::<MemClass>()
        .map_or_else(|| bad("access class"), Ok)
}

#[allow(clippy::too_many_lines)] // one arm per operation word of the grammar
fn op(c: &mut Cur<'_>) -> PResult<Op> {
    let word = c.take_while(|b| b != b' ');
    let op = match word {
        "iconst" => {
            c.lit(" ")?;
            Op::Iconst(c.sint()?)
        }
        "fconst" => {
            c.lit(" ")?;
            let h = c.hex()?;
            let bits = u64::from_str_radix(h, 16).or_else(|_| bad(format!("fconst `{h}`")))?;
            Op::Fconst(bits)
        }
        "addr" => {
            c.lit(" @")?;
            let (sym, offset) = c.addr_tail()?;
            Op::Addr { sym, offset }
        }
        "slot_addr" => {
            c.lit(" s")?;
            Op::SlotAddr(c.int32()?)
        }
        "select" => {
            c.lit(" ")?;
            let cond = c.value()?;
            c.lit(", ")?;
            let a = c.value()?;
            c.lit(", ")?;
            let b = c.value()?;
            Op::Select { cond, a, b }
        }
        "load" => {
            c.lit(" ")?;
            let space = c.name()?;
            c.lit(" ")?;
            let class = class(c)?;
            c.lit(" ")?;
            let addr = c.value()?;
            Op::Load { space, class, addr }
        }
        "store" => {
            c.lit(" ")?;
            let space = c.name()?;
            c.lit(" ")?;
            let class = class(c)?;
            let (addr, value) = two(c)?;
            Op::Store {
                space,
                class,
                addr,
                value,
            }
        }
        "call" => {
            c.lit(" @")?;
            let callee = c.name()?;
            c.lit("(")?;
            let args = c.list(")", Cur::value)?;
            Op::Call { callee, args }
        }
        "call_set" => {
            c.lit(" [@")?;
            let mut targets = vec![c.name()?];
            while c.eat(", @") {
                targets.push(c.name()?);
            }
            c.lit("] ")?;
            let callee = c.value()?;
            c.lit("(")?;
            let args = c.list(")", Cur::value)?;
            c.lit(" miss #")?;
            let miss = c.int32()?;
            Op::CallSet {
                targets,
                callee,
                args,
                miss,
            }
        }
        "mask_raise" => {
            c.lit(" ")?;
            Op::MaskRaise(c.int32()?)
        }
        "mask_restore" => {
            c.lit(" ")?;
            Op::MaskRestore(c.value()?)
        }
        "sp_set" => {
            c.lit(" ")?;
            Op::SpSet(c.value()?)
        }
        "wait" => Op::Wait,
        "barrier" => Op::Barrier,
        _ => return dotted_op(c, word),
    };
    Ok(op)
}

/// The operations whose word is one of a family (`add.wrap`, `icmp.eq`, `zext`, ..).
fn dotted_op(c: &mut Cur<'_>, word: &str) -> PResult<Op> {
    if let Some((base, suffix)) = word.split_once('.') {
        if let Some(op) = ArithOp::from_name(base) {
            let mode =
                IntMode::from_name(suffix).map_or_else(|| bad(format!("mode `{suffix}`")), Ok)?;
            let (a, b) = two(c)?;
            let site = if matches!(mode, IntMode::TrapS | IntMode::TrapU) {
                Some(c.site()?)
            } else {
                None
            };
            return Ok(Op::Arith {
                op,
                mode,
                a,
                b,
                site,
            });
        }
        if let Some(op) = DivOp::from_name(base).filter(|_| suffix == "trap") {
            let (a, b) = two(c)?;
            let site = c.site()?;
            return Ok(Op::Div { op, a, b, site });
        }
        if base == "icmp" {
            let pred =
                IcmpPred::from_name(suffix).map_or_else(|| bad(format!("icmp `{suffix}`")), Ok)?;
            let (a, b) = two(c)?;
            return Ok(Op::Icmp { pred, a, b });
        }
        if base == "fcmp" {
            let pred =
                FcmpPred::from_name(suffix).map_or_else(|| bad(format!("fcmp `{suffix}`")), Ok)?;
            let (a, b) = two(c)?;
            return Ok(Op::Fcmp { pred, a, b });
        }
    }
    if let Some(op) = ShiftBitOp::from_name(word) {
        let (a, b) = two(c)?;
        return Ok(Op::Bits { op, a, b });
    }
    if let Some(op) = FloatBinOp::from_name(word) {
        let (a, b) = two(c)?;
        return Ok(Op::Float { op, a, b });
    }
    let unary = UnaryOp::from_name(word).map_or_else(|| bad(format!("operation `{word}`")), Ok)?;
    c.lit(" ")?;
    let a = c.value()?;
    let site = if matches!(unary, UnaryOp::FtoiTrapS | UnaryOp::FtoiTrapU) {
        Some(c.site()?)
    } else {
        None
    };
    Ok(Op::Unary { op: unary, a, site })
}

/// Canonical text items 1 and 2: blocks, slots, windows and values numbered in text order.
fn check_numbering(unit: &LirUnit) -> PResult<()> {
    for f in &unit.fns {
        for (k, s) in f.slots.iter().enumerate() {
            if s.id as usize != k {
                return bad(format!("@{}: slot s{} is not s{k}", f.sym, s.id));
            }
        }
        let mut next = 0u32;
        let mut def = |v: Value| -> PResult<()> {
            if v.0 == next {
                next += 1;
                Ok(())
            } else {
                bad(format!("@{}: value v{} is not v{next}", f.sym, v.0))
            }
        };
        for p in &f.params {
            def(p.value)?;
        }
        for (k, b) in f.blocks.iter().enumerate() {
            if b.id as usize != k {
                return bad(format!("@{}: block b{} is not b{k}", f.sym, b.id));
            }
            for p in &b.params {
                def(p.value)?;
            }
            for i in &b.instrs {
                if let Some(p) = i.result {
                    def(p.value)?;
                }
            }
        }
        let ids: Vec<u32> = unit
            .windows
            .iter()
            .filter(|w| w.func == f.sym)
            .map(|w| w.id)
            .collect();
        if ids.iter().enumerate().any(|(k, id)| *id as usize != k) {
            return bad(format!("@{}: windows are not w0, w1, ..", f.sym));
        }
    }
    Ok(())
}

/// Canonical text item 3: side-table rows in strict order.
fn check_row_order(unit: &LirUnit) -> PResult<()> {
    let pos = |f: &Symbol| {
        (
            unit.fns
                .iter()
                .position(|g| &g.sym == f)
                .unwrap_or(usize::MAX),
            f.clone(),
        )
    };
    let strictly = |keys: Vec<_>, what: &str| -> PResult<()> {
        if keys.windows(2).all(|w: &[_]| w[0] < w[1]) {
            Ok(())
        } else {
            bad(format!("{what} rows are not in canonical order"))
        }
    };
    strictly(
        unit.bounds
            .iter()
            .map(|b| (pos(&b.func), b.block, 0))
            .collect(),
        "bound",
    )?;
    strictly(
        unit.ranges
            .iter()
            .map(|r| (pos(&r.func), r.value.0, 0))
            .collect(),
        "range",
    )?;
    strictly(
        unit.windows
            .iter()
            .map(|w| (pos(&w.func), w.id, 0))
            .collect(),
        "window",
    )?;
    strictly(
        unit.spans
            .iter()
            .map(|s| (pos(&s.func), s.at.block, s.at.line))
            .collect(),
        "span",
    )
}
