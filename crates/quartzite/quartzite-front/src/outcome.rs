//! Outcome types and `error` items (quartzite 15.5, 23.1; decisions N14-M241 to N14-M251).
//! The reader is text based over one type or one item; spans are byte offsets of the source.

use regolith_syntax::Span;

mod arms;
mod sets;

pub use arms::{
    Arm, ArmPattern, Binding, ErrorExpr, MatchSyntax, Pattern, parse_error_expr, parse_match,
};
pub use sets::{SetFinding, check_error_sets};

/// A type as written, with spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeSyntax {
    /// The text of the type in the source.
    pub span: Span,
    /// The form.
    pub kind: TypeKind,
}

/// The forms of a type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    /// A name with its arguments, as written: `u8`, `V<fixed<i16, frac: 11>>`.
    Named(String),
    /// A prefix constructor over the ok type: `&`, `&mut`, `[]`, `[N]`, `secret`.
    Ctor {
        /// The prefix as written, without spaces.
        prefix: String,
        /// The operand.
        inner: Box<TypeSyntax>,
    },
    /// `( T )`, kept as written.
    Paren(Box<TypeSyntax>),
    /// `?T`: an outcome with an empty set.
    Optional(Box<TypeSyntax>),
    /// `T!E` and `?T!E`.
    Outcome {
        /// A leading `?`.
        optional: bool,
        /// The ok type.
        ok: Box<TypeSyntax>,
        /// The set after `!`.
        errs: ErrSet,
    },
}

/// The set after `!`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrSet {
    /// From `!` to the end of the set.
    pub span: Span,
    /// The form.
    pub kind: ErrKind,
}

/// The forms of an error set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrKind {
    /// `!auto`.
    Auto,
    /// One member or set name.
    One(String),
    /// `!(A | B)`.
    Group(Vec<ErrMember>),
}

/// One name of an error set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrMember {
    /// The name.
    pub name: String,
    /// Where it is.
    pub span: Span,
}

/// A syntax refusal with a registered code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The code, `Q10208`.
    pub code: &'static str,
    /// The slug, `type_outcome_union_unparenthesized`.
    pub slug: &'static str,
    /// Where.
    pub span: Span,
    /// The fix-it text, when the spec gives one.
    pub fixit: Option<String>,
}

/// Why a type was not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeError {
    /// A spec-stated syntax refusal.
    Refused(Finding),
    /// Text that is no type form of this reader.
    Unread(Span),
}

/// A type from `text`, whose first byte is at offset `base` of the source.
///
/// # Errors
/// [`TypeError::Refused`] for a spelling the spec refuses, [`TypeError::Unread`] otherwise.
pub fn parse_type(text: &str, base: u32) -> Result<TypeSyntax, TypeError> {
    let mut p = P {
        s: text,
        i: 0,
        base,
    };
    let t = p.outcome()?;
    p.ws();
    if p.i != text.len() {
        return Err(p.unread());
    }
    Ok(t)
}

type Res<T> = Result<T, TypeError>;

/// A cursor over the text of one type or item.
struct P<'a> {
    s: &'a str,
    i: usize,
    base: u32,
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

impl P<'_> {
    fn span(&self, a: usize, b: usize) -> Span {
        let off = |n: usize| self.base + u32::try_from(n).unwrap_or(u32::MAX);
        Span::new(off(a), off(b))
    }

    fn unread(&self) -> TypeError {
        TypeError::Unread(self.span(self.i, self.i))
    }

    fn peek(&self) -> Option<char> {
        self.s[self.i..].chars().next()
    }

    fn ws(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: char) -> bool {
        self.ws();
        let hit = self.peek() == Some(c);
        if hit {
            self.i += c.len_utf8();
        }
        hit
    }

    /// The word at the cursor (letters, digits, `_`), without moving.
    fn word_at(&self) -> &str {
        let rest = &self.s[self.i..];
        let n = rest.find(|c: char| !is_word(c)).unwrap_or(rest.len());
        &rest[..n]
    }

    /// A dotted path of words.
    fn path(&mut self) -> &str {
        let from = self.i;
        while self.peek().is_some_and(|c| is_word(c) || c == '.') {
            self.i += 1;
        }
        &self.s[from..self.i]
    }

    fn refuse(
        &self,
        (code, slug): (&'static str, &'static str),
        (a, b): (usize, usize),
        fix: String,
    ) -> TypeError {
        TypeError::Refused(Finding {
            code,
            slug,
            span: self.span(a, b),
            fixit: Some(fix),
        })
    }

    /// The offset in the text of the end of `t`.
    fn end_of(&self, t: &TypeSyntax) -> usize {
        (t.span.end - self.base) as usize
    }

    /// `['?'] ctor ['!' set]`.
    fn outcome(&mut self) -> Res<TypeSyntax> {
        self.ws();
        let start = self.i;
        let optional = self.eat('?');
        let ok = self.ctor()?;
        self.ws();
        if self.peek() == Some('!') {
            let errs = self.errset(start)?;
            return Ok(TypeSyntax {
                span: self.span(start, self.i),
                kind: TypeKind::Outcome {
                    optional,
                    ok: Box::new(ok),
                    errs,
                },
            });
        }
        if optional {
            return Ok(TypeSyntax {
                span: self.span(start, self.end_of(&ok)),
                kind: TypeKind::Optional(Box::new(ok)),
            });
        }
        Ok(ok)
    }

    /// The operand of a prefix constructor: `['?'] ctor`.
    fn operand(&mut self) -> Res<TypeSyntax> {
        self.ws();
        let start = self.i;
        if self.eat('?') {
            let inner = self.ctor()?;
            return Ok(TypeSyntax {
                span: self.span(start, self.end_of(&inner)),
                kind: TypeKind::Optional(Box::new(inner)),
            });
        }
        self.ctor()
    }

    fn ctor_over(&mut self, start: usize, prefix: String) -> Res<TypeSyntax> {
        let inner = self.operand()?;
        Ok(TypeSyntax {
            span: self.span(start, self.end_of(&inner)),
            kind: TypeKind::Ctor {
                prefix,
                inner: Box::new(inner),
            },
        })
    }

    fn ctor(&mut self) -> Res<TypeSyntax> {
        self.ws();
        let start = self.i;
        match self.peek() {
            Some('&') => {
                self.i += 1;
                self.ws();
                let mut prefix = "&".to_owned();
                if self.word_at() == "mut" {
                    self.i += 3;
                    "&mut".clone_into(&mut prefix);
                }
                self.ctor_over(start, prefix)
            }
            Some('[') => {
                let close = self.s[self.i..].find(']').ok_or_else(|| self.unread())?;
                let inner: String = self.s[self.i + 1..self.i + close]
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect();
                if !inner.chars().all(is_word) {
                    return Err(self.unread());
                }
                self.i += close + 1;
                self.ctor_over(start, format!("[{inner}]"))
            }
            Some('(') => {
                self.i += 1;
                let inner = self.outcome()?;
                if !self.eat(')') {
                    return Err(self.unread());
                }
                Ok(TypeSyntax {
                    span: self.span(start, self.i),
                    kind: TypeKind::Paren(Box::new(inner)),
                })
            }
            _ if self.word_at() == "secret"
                && self.s[self.i + 6..].starts_with(char::is_whitespace) =>
            {
                self.i += 6;
                self.ctor_over(start, "secret".to_owned())
            }
            _ => self.named(),
        }
    }

    /// A name with its arguments, as written.
    fn named(&mut self) -> Res<TypeSyntax> {
        let start = self.i;
        if self.path().is_empty() {
            return Err(self.unread());
        }
        if self.peek() == Some('<') {
            let mut depth = 0_i32;
            let mut arg = self.i + 1;
            let mut end = None;
            for (off, c) in self.s[self.i..].char_indices() {
                let at = self.i + off;
                match c {
                    '<' | '(' | '[' => depth += 1,
                    '>' | ')' | ']' => depth -= 1,
                    ',' if depth == 1 => {
                        self.dotdot(start, arg, at)?;
                        arg = at + 1;
                    }
                    _ => {}
                }
                if depth == 0 {
                    self.dotdot(start, arg, at)?;
                    end = Some(at + 1);
                    break;
                }
            }
            self.i = end.ok_or_else(|| self.unread())?;
        }
        Ok(TypeSyntax {
            span: self.span(start, self.i),
            kind: TypeKind::Named(self.s[start..self.i].to_owned()),
        })
    }

    /// `Q10329 spelling_inferred_arg_dotdot` for the argument `s[a..b]` when it is `..`.
    fn dotdot(&self, name_from: usize, a: usize, b: usize) -> Res<()> {
        let arg = &self.s[a..b];
        if arg.trim() != ".." {
            return Ok(());
        }
        let at = a + arg.find("..").unwrap_or(0);
        let fix = format!("{}auto{}", &self.s[name_from..at], &self.s[at + 2..=b]);
        Err(self.refuse(
            ("Q10329", "spelling_inferred_arg_dotdot"),
            (at, at + 2),
            fix,
        ))
    }

    /// The set after `!`; `start` is where the whole type began (for a fix-it).
    fn errset(&mut self, start: usize) -> Res<ErrSet> {
        let bang = self.i;
        self.i += 1;
        self.ws();
        let lone = self.peek().is_none_or(|c| ",;){}=>".contains(c));
        if lone {
            let fix = format!("{}!auto", self.s[start..bang].trim_end());
            return Err(self.refuse(
                ("Q10318", "spelling_inferred_set_lone_bang"),
                (bang, bang + 1),
                fix,
            ));
        }
        match self.peek() {
            Some('?') => {
                let fix = format!("{}?", self.s[start..bang].trim_end());
                Err(self.refuse(
                    ("Q10324", "spelling_outcome_bang_question"),
                    (bang, self.i + 1),
                    fix,
                ))
            }
            Some('(') => self.group(bang),
            _ => self.one_set(start, bang),
        }
    }

    /// `!(A | B)`.
    fn group(&mut self, bang: usize) -> Res<ErrSet> {
        self.i += 1;
        let mut ms = Vec::new();
        loop {
            self.ws();
            let at = self.i;
            let name = self.path().to_owned();
            if name.is_empty() {
                return Err(self.unread());
            }
            if name == "none" {
                return Err(none_member(self.span(at, self.i)));
            }
            ms.push(ErrMember {
                name,
                span: self.span(at, self.i),
            });
            if self.eat(')') {
                break;
            }
            if !self.eat('|') {
                return Err(self.unread());
            }
        }
        Ok(ErrSet {
            span: self.span(bang, self.i),
            kind: ErrKind::Group(ms),
        })
    }

    /// `!auto`, `!Name`; a `|` after the name is the unparenthesized union.
    fn one_set(&mut self, start: usize, bang: usize) -> Res<ErrSet> {
        let at = self.i;
        let name = self.path().to_owned();
        if name.is_empty() {
            return Err(self.unread());
        }
        let end = self.i;
        self.ws();
        if self.peek() == Some('|') {
            let mut last = end;
            while self.eat('|') {
                self.ws();
                if self.path().is_empty() {
                    return Err(self.unread());
                }
                last = self.i;
                self.ws();
            }
            let fix = format!("{}({})", &self.s[start..at], &self.s[at..last]);
            return Err(self.refuse(
                ("Q10208", "type_outcome_union_unparenthesized"),
                (at, last),
                fix,
            ));
        }
        self.i = end;
        let kind = if name == "auto" {
            ErrKind::Auto
        } else {
            ErrKind::One(name)
        };
        Ok(ErrSet {
            span: self.span(bang, end),
            kind,
        })
    }
}

// frob:accept DUP002 because="ErrorMember is a plain record; the match spans its fields and the next declaration; drop when frob ~ZQQAAW6 ships"
/// One member of an `error` item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorMember {
    /// The member or set name.
    pub name: String,
    /// Where it is.
    pub span: Span,
    /// The payload text between the parentheses, when written.
    pub payload: Option<String>,
}

impl ErrorMember {
    /// Whether the member carries a payload.
    #[must_use]
    pub fn has_payload(&self) -> bool {
        self.payload.is_some()
    }
}

/// `error <Name> = <member> | ..;`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorItem {
    /// The set name.
    pub name: String,
    /// Where the name is.
    pub name_span: Span,
    /// The members and composed sets, in order.
    pub members: Vec<ErrorMember>,
    /// The item.
    pub span: Span,
}

/// An `error` item from `text`, whose first byte is at offset `base`.
///
/// # Errors
/// [`TypeError::Unread`] for text that is no `error` item.
pub fn parse_error_item(text: &str, base: u32) -> Result<ErrorItem, TypeError> {
    let mut p = P {
        s: text,
        i: 0,
        base,
    };
    p.ws();
    let start = p.i;
    if p.word_at() != "error" {
        return Err(p.unread());
    }
    p.i += 5;
    p.ws();
    let n0 = p.i;
    let name = p.word_at().to_owned();
    if name.is_empty() {
        return Err(p.unread());
    }
    p.i += name.len();
    let name_span = p.span(n0, p.i);
    if !p.eat('=') {
        return Err(p.unread());
    }
    let mut members = Vec::new();
    loop {
        members.push(p.error_member()?);
        if p.eat(';') {
            break;
        }
        if !p.eat('|') {
            return Err(p.unread());
        }
    }
    let span = p.span(start, p.i);
    p.ws();
    if p.i != text.len() {
        return Err(p.unread());
    }
    Ok(ErrorItem {
        name,
        name_span,
        members,
        span,
    })
}

impl P<'_> {
    /// `Name` or `Name(<payload>)`.
    fn error_member(&mut self) -> Result<ErrorMember, TypeError> {
        self.ws();
        let at = self.i;
        let name = self.path().to_owned();
        if name.is_empty() {
            return Err(self.unread());
        }
        if name == "none" {
            return Err(none_member(self.span(at, self.i)));
        }
        let mut payload = None;
        if self.peek() == Some('(') {
            let mut depth = 0_i32;
            let mut close = None;
            for (off, c) in self.s[self.i..].char_indices() {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    close = Some(self.i + off);
                    break;
                }
            }
            let close = close.ok_or_else(|| self.unread())?;
            payload = Some(self.s[self.i + 1..close].trim().to_owned());
            self.i = close + 1;
        }
        Ok(ErrorMember {
            name,
            span: self.span(at, self.i),
            payload,
        })
    }
}

/// `Q10301 spelling_outcome_none_member` at the `none` spelled as a member of an error set.
pub(crate) fn none_member(span: Span) -> TypeError {
    TypeError::Refused(Finding {
        code: "Q10301",
        slug: "spelling_outcome_none_member",
        span,
        fixit: Some("write the optional `?T` for an absent value".to_owned()),
    })
}
