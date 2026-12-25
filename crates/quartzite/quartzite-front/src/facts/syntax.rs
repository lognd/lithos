//! The forms of a fact file (quartzite 16.1b) over the shared lexer: top-level entries, records,
//! head rows, and the step expressions of a `sequence`. Nothing here gives a value a meaning;
//! `build` does.

use regolith_diag::{Code, Diagnostic, Span};
use regolith_syntax::{LineIndex, Token, TokenKind, lex};

use crate::types::{FrontDefect, FrontFailure, Refusal};

/// The profile heads of 16.1b outside the slice subset (slice 2 plan 3.2): refused by name.
const REFUSED_HEADS: &[&str] = &["group", "mode", "bus", "channel", "erratum"];

/// A value of an entry or a record item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum V {
    /// A word (`threshold`, `tim6`, `true`).
    Word(String),
    /// A decimal literal with or without a glued unit (`32`, `170MHz`, `2ms`).
    Num(String),
    /// A `0x` or `0b` literal, as its value.
    Int(u64),
    /// A string literal, quotes removed.
    Str(String),
    /// `.bss`: a member with no base.
    Lead(String),
    /// `a.b`.
    Dot(Box<V>, String),
    /// `f(args)`; a named argument has its name.
    Call(Box<V>, Vec<(Option<String>, V)>),
    /// `a[i]`.
    Index(Box<V>, Box<V>),
    /// `lo..hi` (`false`) or `lo..=hi` (`true`).
    Range(Box<V>, Box<V>, bool),
    /// `first by step`: an arithmetic run.
    By(Box<V>, Box<V>),
    /// `[a, b]`.
    List(Vec<V>),
    /// `{ k: v, k => v, k { .. }, w }`: an item with no value is a bare word or call.
    Rec(Vec<Item>),
}

/// One item of a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Item {
    /// The key, or the whole item when it has no value.
    pub key: V,
    /// The value after `:`, `=>` or the braced record after the key.
    pub val: Option<V>,
    /// Byte offset of the item.
    pub at: u32,
    /// Byte offset of the value after `:` or `=>`, else of the item.
    pub val_at: u32,
}

/// A register field or register type: `bool rw`, `u4`, `u32 rw`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FieldDecl {
    /// The name; `_` is a gap.
    pub name: String,
    /// The type word.
    pub ty: String,
    /// The access word.
    pub access: Option<String>,
}

/// A step expression of a sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum E {
    /// An integer literal.
    Int(u64),
    /// `true` or `false`.
    Bool(bool),
    /// A dotted path of words.
    Path(Vec<String>),
    /// A binary operator and its operands.
    Bin(String, Box<E>, Box<E>),
    /// A prefix operator.
    Un(String, Box<E>),
}

/// One statement of `steps { .. }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Step {
    /// `target = value;`.
    Write(E, E),
    /// `await target == value within d;`.
    Await(E, E, String),
}

/// A top-level form of a fact file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Form {
    /// `key: value;` or `key { .. }` (the value is then a record).
    Entry { key: String, val: V },
    /// `addrspace name { .. }`.
    Space { name: String, body: V },
    /// `region name: space[lo..hi] { caps }`.
    Region { name: String, place: V, body: V },
    /// `peripheral name: BLOCK @ base { k: v; .. }`.
    Peripheral {
        name: String,
        block: String,
        base: V,
        body: V,
    },
    /// `register NAME @ off: Type { fields };` or `register NAME @ off: u32 rw;`.
    Register {
        name: String,
        offset: V,
        fields: Vec<FieldDecl>,
        whole: Option<FieldDecl>,
        /// The `= <value>` of the row, with the offset of its `=`.
        reset: Option<(u64, u32)>,
    },
    /// `sequence name(params) [clauses] { steps { .. } }`.
    Sequence {
        name: String,
        params: Vec<String>,
        clauses: Vec<V>,
        steps: Vec<Step>,
    },
    /// `search ..;`, kept as its first word.
    Search { what: String },
}

/// A form with the byte offset of its first token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct At {
    /// The form.
    pub form: Form,
    /// Byte offset.
    pub at: u32,
}

/// A parsed file: its path, line index and forms in the order written.
pub(crate) struct Parsed {
    /// The path a diagnostic prints.
    pub path: String,
    /// Offsets to lines.
    pub lines: LineIndex,
    /// The forms.
    pub forms: Vec<At>,
}

impl Parsed {
    /// The diagnostic span of byte `at`.
    pub(crate) fn span(&self, at: u32) -> Span {
        span_of(&self.path, &self.lines, at)
    }
}

fn span_of(path: &str, lines: &LineIndex, at: u32) -> Span {
    let lc = lines.line_col(at);
    Span {
        file: path.to_owned(),
        line: lc.line,
        col: lc.col,
        end_line: lc.line,
        end_col: lc.col,
    }
}

/// A registered code by its text; the codes this module names are rows of CODES.md.
///
/// # Panics
/// On a literal that is not a code: every caller passes a constant of CODES.md.
pub(crate) fn code(text: &str) -> Code {
    text.parse().expect("a registered code literal")
}

/// Why one file did not parse.
pub(crate) enum ParseError {
    /// A token the form does not allow, with its offset.
    Unexpected(u32, String),
    /// A form outside the slice subset: the offset of its first token, the form as written and
    /// what is not read, in plain words.
    Unsupported(u32, String, String),
    /// A lexical error at the offset.
    Lexical(u32),
    /// A reset value that is not an unsigned integer literal of the row (`Q07010`): the offset
    /// of the value and what is wrong.
    Reset(u32, String),
}

/// Parse one file.
pub(crate) fn parse_file(path: &str, bytes: &[u8]) -> Result<Parsed, FrontFailure> {
    let Ok(src) = std::str::from_utf8(bytes) else {
        let d = Diagnostic::new(code("R10101"))
            .arg("file", path)
            .span(Span {
                file: path.to_owned(),
                line: 1,
                col: 1,
                end_line: 1,
                end_col: 1,
            });
        return Err(FrontFailure::User(vec![d]));
    };
    let lines = LineIndex::new(src);
    let toks: Vec<Token> = lex(src)
        .into_iter()
        .filter(|t| !t.kind.is_trivia())
        .collect();
    let mut p = P {
        src,
        toks: &toks,
        i: 0,
    };
    match p.file() {
        Ok(forms) => Ok(Parsed {
            path: path.to_owned(),
            lines,
            forms,
        }),
        Err(ParseError::Unsupported(at, form, what)) => {
            Err(FrontFailure::Defect(FrontDefect::UnsupportedAt(Refusal {
                form,
                span: span_of(path, &lines, at),
                what,
            })))
        }
        Err(ParseError::Unexpected(at, what)) => {
            let d = Diagnostic::new(code("R10201"))
                .arg("token", what)
                .span(span_of(path, &lines, at));
            Err(FrontFailure::User(vec![d]))
        }
        Err(ParseError::Lexical(at)) => {
            let d = Diagnostic::new(code("R10101")).span(span_of(path, &lines, at));
            Err(FrontFailure::User(vec![d]))
        }
        Err(ParseError::Reset(at, what)) => {
            let d = Diagnostic::new(code("Q07010"))
                .arg("what", what)
                .span(span_of(path, &lines, at));
            Err(FrontFailure::User(vec![d]))
        }
    }
}

type R<T> = Result<T, ParseError>;

struct P<'s, 't> {
    src: &'s str,
    toks: &'t [Token],
    i: usize,
}

impl P<'_, '_> {
    fn peek_at(&self, k: usize) -> Option<(TokenKind, &str)> {
        self.toks
            .get(self.i + k)
            .map(|t| (t.kind, t.text(self.src)))
    }

    fn text(&self, k: usize) -> &str {
        self.peek_at(k).map_or("", |(_, s)| s)
    }

    fn is(&self, k: usize, s: &str) -> bool {
        matches!(self.peek_at(k), Some((TokenKind::Punct | TokenKind::Word, t)) if t == s)
    }

    fn at(&self) -> u32 {
        self.toks
            .get(self.i)
            .or_else(|| self.toks.last())
            .map_or(0, |t| t.span.start)
    }

    fn unexpected<T>(&self) -> R<T> {
        // A token the lexer refused is `R10101 lexical_invalid` wherever the parser meets it.
        if matches!(
            self.peek_at(0),
            Some((
                TokenKind::Error | TokenKind::BadNumber | TokenKind::Unknown,
                _
            ))
        ) {
            return Err(ParseError::Lexical(self.at()));
        }
        let what = self
            .peek_at(0)
            .map_or_else(|| "end of file".to_owned(), |(_, s)| s.to_owned());
        Err(ParseError::Unexpected(self.at(), what))
    }

    fn eat(&mut self, s: &str) -> bool {
        if self.is(0, s) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, s: &str) -> R<()> {
        if self.eat(s) {
            Ok(())
        } else {
            self.unexpected()
        }
    }

    fn word(&mut self) -> R<String> {
        match self.peek_at(0) {
            Some((TokenKind::Word, w)) => {
                let w = w.to_owned();
                self.i += 1;
                Ok(w)
            }
            Some((TokenKind::Error | TokenKind::BadNumber | TokenKind::Unknown, _)) => {
                Err(ParseError::Lexical(self.at()))
            }
            _ => self.unexpected(),
        }
    }

    fn file(&mut self) -> R<Vec<At>> {
        let mut out = Vec::new();
        while self.i < self.toks.len() {
            let at = self.at();
            let form = self.form()?;
            out.push(At { form, at });
        }
        Ok(out)
    }

    fn form(&mut self) -> R<Form> {
        let start = self.at();
        let head = self.word()?;
        let refused = |head: String| {
            let what = format!(
                "the fact form `{head}`; this toolchain reads entries, `addrspace`, `region`, \
                 `peripheral`, `register`, `sequence` and `search`"
            );
            Err(ParseError::Unsupported(start, head, what))
        };
        if REFUSED_HEADS.contains(&head.as_str()) {
            return refused(head);
        }
        let named = matches!(self.peek_at(0), Some((TokenKind::Word, _)));
        match head.as_str() {
            "addrspace" if named => {
                let name = self.word()?;
                let body = self.rec()?;
                self.eat(";");
                Ok(Form::Space { name, body })
            }
            "region" if named => {
                let name = self.word()?;
                self.expect(":")?;
                let place = self.value()?;
                let body = if self.is(0, "{") {
                    self.rec()?
                } else {
                    V::Rec(Vec::new())
                };
                self.eat(";");
                Ok(Form::Region { name, place, body })
            }
            "peripheral" if named => {
                let name = self.word()?;
                self.expect(":")?;
                let block = self.word()?;
                self.expect("@")?;
                let base = self.value()?;
                let body = self.rec()?;
                self.eat(";");
                Ok(Form::Peripheral {
                    name,
                    block,
                    base,
                    body,
                })
            }
            "register" if named => self.register(),
            "sequence" if named => self.sequence(),
            "search" if named => {
                let what = self.word()?;
                while !self.eat(";") {
                    if self.i >= self.toks.len() {
                        return self.unexpected();
                    }
                    self.i += 1;
                }
                Ok(Form::Search { what })
            }
            _ => {
                if self.eat(":") {
                    let val = self.value()?;
                    self.expect(";")?;
                    Ok(Form::Entry { key: head, val })
                } else if self.is(0, "{") {
                    let val = self.rec()?;
                    self.eat(";");
                    Ok(Form::Entry { key: head, val })
                } else if named {
                    // A head word this subset does not know (`clock`, `cache`, `pin`, ..).
                    refused(head)
                } else {
                    self.unexpected()
                }
            }
        }
    }

    fn register(&mut self) -> R<Form> {
        let name = self.word()?;
        self.expect("@")?;
        let offset = self.postfix()?;
        self.expect(":")?;
        let ty = self.word()?;
        let (fields, whole) = if self.eat("{") {
            let mut fields = Vec::new();
            while !self.eat("}") {
                let fname = self.word()?;
                self.expect(":")?;
                let fty = self.word()?;
                let access = if matches!(self.peek_at(0), Some((TokenKind::Word, _))) {
                    Some(self.word()?)
                } else {
                    None
                };
                fields.push(FieldDecl {
                    name: fname,
                    ty: fty,
                    access,
                });
                if !self.eat(",") && !self.is(0, "}") {
                    return self.unexpected();
                }
            }
            (fields, None)
        } else {
            let access = self.word()?;
            (
                Vec::new(),
                Some(FieldDecl {
                    name: name.clone(),
                    ty,
                    access: Some(access),
                }),
            )
        };
        let reset = if self.is(0, "=") {
            let at = self.at();
            self.i += 1;
            let v = self.reset_value()?;
            if self.is(0, "=") {
                return Err(ParseError::Reset(
                    self.at(),
                    "a second `=` on one register row".to_owned(),
                ));
            }
            Some((v, at))
        } else {
            None
        };
        self.expect(";")?;
        Ok(Form::Register {
            name,
            offset,
            fields,
            whole,
            reset,
        })
    }

    /// The integer literal after the `=` of a register row (decision N14-L524): a hex, binary or
    /// plain decimal literal; a unit, a sign, a name or no value is a syntax refusal and a literal
    /// past 64 bits is refused as unsupported, never wrapped.
    fn reset_value(&mut self) -> R<u64> {
        let at = self.at();
        if let Some((TokenKind::Hex | TokenKind::Bin | TokenKind::Number, s)) = self.peek_at(0) {
            let digits = s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            let numeric = s.starts_with(|c: char| c.is_ascii_digit());
            let is_dec = !s.starts_with("0x") && !s.starts_with("0X") && !s.starts_with("0b");
            if digits && numeric && (!is_dec || s.chars().all(|c| c.is_ascii_digit() || c == '_')) {
                return match int_of(s) {
                    Some(v) => {
                        self.i += 1;
                        Ok(v)
                    }
                    None => Err(ParseError::Reset(
                        at,
                        format!("the reset value `{s}` does not fit 64 bits"),
                    )),
                };
            }
        }
        let what = self.peek_at(0).map_or_else(
            || "no value after `=`".to_owned(),
            |(_, s)| format!("`{s}` is not an unsigned integer literal"),
        );
        Err(ParseError::Reset(at, what))
    }

    fn sequence(&mut self) -> R<Form> {
        let name = self.word()?;
        self.expect("(")?;
        let mut params = Vec::new();
        while !self.eat(")") {
            params.push(self.word()?);
            if !self.eat(",") && !self.is(0, ")") {
                return self.unexpected();
            }
        }
        let mut clauses = Vec::new();
        while !self.is(0, "{") {
            if self.i >= self.toks.len() {
                return self.unexpected();
            }
            clauses.push(self.postfix()?);
        }
        self.expect("{")?;
        let mut steps = Vec::new();
        while !self.eat("}") {
            let at = self.at();
            let block = self.word()?;
            if block != "steps" {
                let what = format!(
                    "the sequence block `{block}`; this toolchain reads `steps {{ .. }}` only"
                );
                return Err(ParseError::Unsupported(at, block, what));
            }
            self.expect("{")?;
            while !self.eat("}") {
                steps.push(self.step()?);
            }
        }
        self.eat(";");
        Ok(Form::Sequence {
            name,
            params,
            clauses,
            steps,
        })
    }

    fn step(&mut self) -> R<Step> {
        if self.is(0, "await") {
            self.i += 1;
            let target = self.expr()?;
            self.expect("==")?;
            let equals = self.expr()?;
            self.expect("within")?;
            let d = match self.peek_at(0) {
                Some((TokenKind::Number, s)) => s.to_owned(),
                _ => return self.unexpected(),
            };
            self.i += 1;
            self.expect(";")?;
            return Ok(Step::Await(target, equals, d));
        }
        let target = self.expr()?;
        self.expect("=")?;
        let value = self.expr()?;
        self.expect(";")?;
        Ok(Step::Write(target, value))
    }

    // Step expressions: `|` < `&` < `<<` < `+` < `*` < prefix `~` < primary. One level per
    // operator, left associative; the subset decides later which operators it keeps.
    fn expr(&mut self) -> R<E> {
        self.bin(0)
    }

    fn bin(&mut self, level: usize) -> R<E> {
        const LEVELS: &[&[&str]] = &[&["|"], &["&"], &["<<", ">>"], &["+", "-"], &["*"]];
        if level == LEVELS.len() {
            return self.unary();
        }
        let mut lhs = self.bin(level + 1)?;
        loop {
            let op = self.text(0).to_owned();
            if matches!(self.peek_at(0), Some((TokenKind::Punct, _)))
                && LEVELS[level].contains(&op.as_str())
            {
                self.i += 1;
                let rhs = self.bin(level + 1)?;
                lhs = E::Bin(op, Box::new(lhs), Box::new(rhs));
            } else {
                return Ok(lhs);
            }
        }
    }

    fn unary(&mut self) -> R<E> {
        if self.is(0, "~") || self.is(0, "!") || self.is(0, "not") {
            let op = self.text(0).to_owned();
            self.i += 1;
            return Ok(E::Un(op, Box::new(self.unary()?)));
        }
        if self.eat("(") {
            let e = self.expr()?;
            self.expect(")")?;
            return Ok(e);
        }
        match self.peek_at(0) {
            Some((TokenKind::Hex | TokenKind::Bin | TokenKind::Number, _)) => {
                let v = self.int_token()?;
                Ok(E::Int(v))
            }
            Some((TokenKind::Word, "true")) => {
                self.i += 1;
                Ok(E::Bool(true))
            }
            Some((TokenKind::Word, "false")) => {
                self.i += 1;
                Ok(E::Bool(false))
            }
            Some((TokenKind::Word, _)) => {
                let mut path = vec![self.word()?];
                while self.is(0, ".") && matches!(self.peek_at(1), Some((TokenKind::Word, _))) {
                    self.i += 1;
                    path.push(self.word()?);
                }
                Ok(E::Path(path))
            }
            _ => self.unexpected(),
        }
    }

    fn int_token(&mut self) -> R<u64> {
        let Some((kind, s)) = self.peek_at(0) else {
            return self.unexpected();
        };
        let v = match kind {
            TokenKind::Hex | TokenKind::Bin | TokenKind::Number => int_of(s),
            _ => None,
        };
        match v {
            Some(v) => {
                self.i += 1;
                Ok(v)
            }
            None => self.unexpected(),
        }
    }

    // Values of entries and records.
    fn value(&mut self) -> R<V> {
        let lo = self.postfix()?;
        let incl = if self.is(0, "..=") {
            true
        } else if self.is(0, "..") {
            false
        } else if self.eat("by") {
            return Ok(V::By(Box::new(lo), Box::new(self.postfix()?)));
        } else {
            return Ok(lo);
        };
        self.i += 1;
        let hi = self.postfix()?;
        Ok(V::Range(Box::new(lo), Box::new(hi), incl))
    }

    fn postfix(&mut self) -> R<V> {
        let mut v = self.primary()?;
        loop {
            if self.is(0, ".") && matches!(self.peek_at(1), Some((TokenKind::Word, _))) {
                self.i += 1;
                let m = self.word()?;
                v = V::Dot(Box::new(v), m);
            } else if self.eat("(") {
                let mut args = Vec::new();
                while !self.eat(")") {
                    let named =
                        matches!(self.peek_at(0), Some((TokenKind::Word, _))) && self.is(1, ":");
                    let name = if named {
                        let n = self.word()?;
                        self.i += 1;
                        Some(n)
                    } else {
                        None
                    };
                    args.push((name, self.value()?));
                    if !self.eat(",") && !self.is(0, ")") {
                        return self.unexpected();
                    }
                }
                v = V::Call(Box::new(v), args);
            } else if self.eat("[") {
                let i = self.value()?;
                self.expect("]")?;
                v = V::Index(Box::new(v), Box::new(i));
            } else {
                return Ok(v);
            }
        }
    }

    fn primary(&mut self) -> R<V> {
        let Some((kind, s)) = self.peek_at(0) else {
            return self.unexpected();
        };
        match kind {
            TokenKind::Word => Ok(V::Word(self.word()?)),
            TokenKind::Number => {
                let s = s.to_owned();
                self.i += 1;
                Ok(V::Num(s))
            }
            TokenKind::Hex | TokenKind::Bin => Ok(V::Int(self.int_token()?)),
            TokenKind::String => {
                let t = s.trim_matches('"').to_owned();
                self.i += 1;
                Ok(V::Str(t))
            }
            TokenKind::Punct if s == "[" => {
                self.i += 1;
                let mut items = Vec::new();
                while !self.eat("]") {
                    items.push(self.value()?);
                    if !self.eat(",") && !self.is(0, "]") {
                        return self.unexpected();
                    }
                }
                Ok(V::List(items))
            }
            TokenKind::Punct if s == "{" => self.rec(),
            TokenKind::Punct
                if s == "." && matches!(self.peek_at(1), Some((TokenKind::Word, _))) =>
            {
                self.i += 1;
                Ok(V::Lead(self.word()?))
            }
            TokenKind::Error | TokenKind::BadNumber | TokenKind::Unknown => {
                Err(ParseError::Lexical(self.at()))
            }
            _ => self.unexpected(),
        }
    }

    fn rec(&mut self) -> R<V> {
        self.expect("{")?;
        let mut items = Vec::new();
        while !self.eat("}") {
            let at = self.at();
            let key = self.postfix()?;
            let mut val_at = at;
            let val = if self.eat(":") || self.eat("=>") {
                val_at = self.at();
                Some(self.value()?)
            } else if self.is(0, "{") {
                Some(self.rec()?)
            } else {
                None
            };
            items.push(Item {
                key,
                val,
                at,
                val_at,
            });
            if !self.eat(",") && !self.eat(";") && !self.is(0, "}") {
                return self.unexpected();
            }
        }
        Ok(V::Rec(items))
    }
}

/// The integer of a `0x`, `0b` or plain decimal literal; `_` separators allowed.
pub(crate) fn int_of(s: &str) -> Option<u64> {
    let t: String = s.chars().filter(|c| *c != '_').collect();
    if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).ok()
    } else if let Some(b) = t.strip_prefix("0b").or_else(|| t.strip_prefix("0B")) {
        u64::from_str_radix(b, 2).ok()
    } else {
        t.parse().ok()
    }
}
