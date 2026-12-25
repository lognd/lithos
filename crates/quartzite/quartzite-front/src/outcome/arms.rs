//! `match` arms over outcome values and the `error.Name` expression forms (quartzite 15.5, 23.1).
//! The reader is text based over one `match` expression or one error expression; spans are byte
//! offsets of the source, `base` being the offset of the first byte of the text.

use regolith_syntax::Span;

use super::TypeError;

/// A name bound by a pattern: `v` of `ok(v)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    /// The name.
    pub name: String,
    /// Where it is.
    pub span: Span,
}

/// The kinds of arm of a `match` on an outcome (23.1: three flat kinds and `_`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArmPattern {
    /// `ok(v)`, or `ok` bare (`ok => {}` for `void`).
    Ok(Option<Binding>),
    /// `none`.
    None,
    /// `error(e)`: any error, bound.
    ErrorAny(Binding),
    /// `error.Name` or `error.Name(v)`.
    ErrorMember {
        /// The member name.
        name: String,
        /// Where the name is.
        name_span: Span,
        /// The payload binding, when written.
        binding: Option<Binding>,
    },
    /// `_`.
    Wild,
}

/// A pattern with the span of its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    /// The text of the pattern.
    pub span: Span,
    /// The kind.
    pub kind: ArmPattern,
}

/// One arm: `pattern => body`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arm {
    /// From the pattern to the end of the body.
    pub span: Span,
    /// The pattern.
    pub pattern: Pattern,
    /// The body: an expression, or a `{ .. }` block with its braces.
    pub body: Span,
    /// Whether the body is a block.
    pub block: bool,
}

/// `match <scrutinee> { arms }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchSyntax {
    /// The whole expression.
    pub span: Span,
    /// The matched expression.
    pub scrutinee: Span,
    /// The arms, in order.
    pub arms: Vec<Arm>,
}

/// `error.Name` or `error.Name(x)` as an expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorExpr {
    /// The whole expression.
    pub span: Span,
    /// The member name.
    pub name: String,
    /// Where the name is.
    pub name_span: Span,
    /// The payload argument text between the parentheses, when written.
    pub payload: Option<Span>,
}

struct Cur<'a> {
    s: &'a str,
    base: u32,
}

impl Cur<'_> {
    fn span(&self, a: usize, b: usize) -> Span {
        let off = |n: usize| self.base + u32::try_from(n).unwrap_or(u32::MAX);
        Span::new(off(a), off(b))
    }

    fn unread(&self, at: usize) -> TypeError {
        TypeError::Unread(self.span(at, at))
    }

    /// `s[a..b]` without its surrounding whitespace, as offsets.
    fn trim(&self, a: usize, b: usize) -> (usize, usize) {
        let t = &self.s[a..b];
        let lead = t.len() - t.trim_start().len();
        (a + lead, a + lead + t.trim().len())
    }

    fn skip_ws(&self, mut i: usize) -> usize {
        while self.s[i..].starts_with(char::is_whitespace) {
            i += self.s[i..].chars().next().map_or(1, char::len_utf8);
        }
        i
    }

    /// The offset of the delimiter closing the one at `open`.
    fn close_of(&self, open: usize) -> Option<usize> {
        let mut depth = 0_i32;
        for (off, c) in self.s[open..].char_indices() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return Some(open + off);
            }
        }
        None
    }

    /// The first offset at or after `from` where `stop` holds at depth 0, else `end`.
    fn find_flat(&self, from: usize, end: usize, stop: impl Fn(&str) -> bool) -> usize {
        let mut depth = 0_i32;
        for (off, c) in self.s[from..end].char_indices() {
            let at = from + off;
            if depth == 0 && stop(&self.s[at..end]) {
                return at;
            }
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                _ => {}
            }
        }
        end
    }

    /// A word (`[A-Za-z0-9_]+`) at `i`: its end.
    fn word_end(&self, i: usize) -> usize {
        let rest = &self.s[i..];
        i + rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(rest.len())
    }

    /// `( name )` at `i` (an opening parenthesis): the binding and the offset after `)`.
    fn binding(&self, i: usize) -> Result<(Binding, usize), TypeError> {
        let close = self.close_of(i).ok_or_else(|| self.unread(i))?;
        let (a, b) = self.trim(i + 1, close);
        if a == b || self.word_end(a) != b {
            return Err(self.unread(i));
        }
        let binding = Binding {
            name: self.s[a..b].to_owned(),
            span: self.span(a, b),
        };
        Ok((binding, close + 1))
    }

    /// The pattern in `s[a..b]` (trimmed).
    fn pattern(&self, a: usize, b: usize) -> Result<Pattern, TypeError> {
        let word_to = self.word_end(a).min(b);
        let word = &self.s[a..word_to];
        let kind = match word {
            "_" if word_to == b => ArmPattern::Wild,
            "none" if word_to == b => ArmPattern::None,
            "ok" if word_to == b => ArmPattern::Ok(None),
            "ok" if self.s[word_to..].starts_with('(') => {
                let (bind, end) = self.binding(word_to)?;
                if end != b {
                    return Err(self.unread(a));
                }
                ArmPattern::Ok(Some(bind))
            }
            "error" if self.s[word_to..].starts_with('(') => {
                let (bind, end) = self.binding(word_to)?;
                if end != b {
                    return Err(self.unread(a));
                }
                ArmPattern::ErrorAny(bind)
            }
            "error" if self.s[word_to..].starts_with('.') => {
                let n0 = word_to + 1;
                let n1 = self.word_end(n0).min(b);
                if &self.s[n0..n1] == "none" {
                    return Err(super::none_member(self.span(n0, n1)));
                }
                if n0 == n1 {
                    return Err(self.unread(n0));
                }
                let binding = if n1 == b {
                    None
                } else if self.s[n1..].starts_with('(') {
                    let (bind, end) = self.binding(n1)?;
                    if end != b {
                        return Err(self.unread(n1));
                    }
                    Some(bind)
                } else {
                    return Err(self.unread(n1));
                };
                ArmPattern::ErrorMember {
                    name: self.s[n0..n1].to_owned(),
                    name_span: self.span(n0, n1),
                    binding,
                }
            }
            _ => return Err(self.unread(a)),
        };
        Ok(Pattern {
            span: self.span(a, b),
            kind,
        })
    }
}

/// A `match` expression from `text`, whose first byte is at offset `base` of the source.
///
/// # Errors
/// [`TypeError::Unread`] for text that is no `match` of this reader: an arm that is none of the
/// flat kinds, an arm without `=>` or a body.
pub fn parse_match(text: &str, base: u32) -> Result<MatchSyntax, TypeError> {
    let c = Cur { s: text, base };
    let start = c.skip_ws(0);
    let kw_end = c.word_end(start);
    if &text[start..kw_end] != "match" {
        return Err(c.unread(start));
    }
    let brace = c.find_flat(kw_end, text.len(), |r| r.starts_with('{'));
    let (s0, s1) = c.trim(kw_end, brace);
    if s0 == s1 || brace == text.len() {
        return Err(c.unread(kw_end));
    }
    let close = c.close_of(brace).ok_or_else(|| c.unread(brace))?;
    if !text[close + 1..].trim().is_empty() {
        return Err(c.unread(close + 1));
    }
    let mut arms = Vec::new();
    let mut i = brace + 1;
    loop {
        i = c.skip_ws(i);
        if i >= close {
            break;
        }
        let arrow = c.find_flat(i, close, |r| r.starts_with("=>"));
        if arrow == close {
            return Err(c.unread(i));
        }
        let (p0, p1) = c.trim(i, arrow);
        let pattern = c.pattern(p0, p1)?;
        let b0 = c.skip_ws(arrow + 2);
        let block = text[b0..close].starts_with('{');
        let b1 = if block {
            c.close_of(b0).ok_or_else(|| c.unread(b0))? + 1
        } else {
            let end = c.find_flat(b0, close, |r| r.starts_with(','));
            c.trim(b0, end).1
        };
        if b1 <= b0 {
            return Err(c.unread(b0));
        }
        arms.push(Arm {
            span: c.span(p0, b1),
            pattern,
            body: c.span(b0, b1),
            block,
        });
        i = c.skip_ws(b1);
        if text[i..close].starts_with(',') {
            i += 1;
        } else if i < close && !block {
            return Err(c.unread(i));
        }
    }
    Ok(MatchSyntax {
        span: c.span(start, close + 1),
        scrutinee: c.span(s0, s1),
        arms,
    })
}

/// `error.Name` or `error.Name(x)` from `text`, whose first byte is at offset `base`.
///
/// # Errors
/// [`TypeError::Unread`] for other text; [`TypeError::Refused`] for `error.none` (`Q10301 spelling_outcome_none_member`).
pub fn parse_error_expr(text: &str, base: u32) -> Result<ErrorExpr, TypeError> {
    let c = Cur { s: text, base };
    let (a, b) = c.trim(0, text.len());
    if !text[a..b].starts_with("error.") {
        return Err(c.unread(a));
    }
    let n0 = a + 6;
    let n1 = c.word_end(n0).min(b);
    if &text[n0..n1] == "none" {
        return Err(super::none_member(c.span(n0, n1)));
    }
    if n0 == n1 {
        return Err(c.unread(n0));
    }
    let payload = if n1 == b {
        None
    } else if text[n1..].starts_with('(') {
        let close = c.close_of(n1).ok_or_else(|| c.unread(n1))?;
        let (p0, p1) = c.trim(n1 + 1, close);
        if close + 1 != b || p0 == p1 {
            return Err(c.unread(n1));
        }
        Some(c.span(p0, p1))
    } else {
        return Err(c.unread(n1));
    };
    Ok(ErrorExpr {
        span: c.span(a, b),
        name: text[n0..n1].to_owned(),
        name_span: c.span(n0, n1),
        payload,
    })
}
