//! The state bracket of a type (grammar rule X9, quartzite): `Valve[Closed]`,
//! `Valve[Opening -> Open, on Stuck -> Fault]`. Stage 1 reads its shape only; what a state or an
//! exit means is the business of later stages.

use crate::expr::Item;
use crate::lexer::TokenKind;
use crate::pos::Span;

/// A refusal: where, and what.
pub(crate) type Refusal = (Span, &'static str);

/// True for the shape of a state name (`STATE` of the grammar): the case of a type name.
pub(crate) fn is_state(text: &str) -> bool {
    let mut cs = text.chars();
    cs.next().is_some_and(|c| c.is_ascii_uppercase()) && cs.all(|c| c.is_ascii_alphanumeric())
}

/// True when `text` is `DIGITS[State]`: the number token of `Dev @2[Open]`.
pub(crate) fn is_revision_state(text: &str) -> bool {
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    rest.len() < text.len()
        && rest
            .strip_prefix('[')
            .and_then(|r| r.strip_suffix(']'))
            .is_some_and(is_state)
}

/// Whether the bracket content `inner` (the items between `[` and `]`) is a state bracket to
/// check: it holds a depth-0 `->` or a `, on` exit. Anything else (`[Closed, Open]`, `[64]`) is
/// not read here.
pub(crate) fn is_candidate(src: &str, inner: &[Item<'_>]) -> bool {
    let text = |k: usize| inner.get(k).and_then(|i| i.tok()).map(|t| t.text(src));
    (0..inner.len()).any(|k| {
        text(k) == Some("->") || (text(k) == Some("on") && k > 0 && text(k - 1) == Some(","))
    })
}

/// Whether the bracket content `inner` is one state or states joined by `|` (`Closed`,
/// `Open | Closed`): the shape of a state bracket with no arrow.
pub(crate) fn is_state_set(src: &str, inner: &[Item<'_>]) -> bool {
    !inner.is_empty()
        && inner.iter().enumerate().all(|(k, it)| {
            it.tok().is_some_and(|t| {
                let text = t.text(src);
                if k % 2 == 0 {
                    t.kind == TokenKind::Word && is_state(text)
                } else {
                    text == "|"
                }
            })
        })
        && inner.len() % 2 == 1
}

/// A state bracket's items and the span of its `]`, where a missing item is reported.
struct Bracket<'a, 'b> {
    src: &'a str,
    inner: &'b [Item<'a>],
    close: Span,
}

impl Bracket<'_, '_> {
    fn at(&self, p: usize) -> Span {
        self.inner.get(p).map_or(self.close, |i| i.span())
    }

    fn text(&self, p: usize) -> Option<&str> {
        self.inner
            .get(p)
            .and_then(|i| i.tok())
            .map(|t| t.text(self.src))
    }

    fn is_word(&self, p: usize) -> bool {
        self.inner
            .get(p)
            .and_then(|i| i.tok())
            .is_some_and(|t| t.kind == TokenKind::Word)
    }

    fn glued(&self, p: usize) -> bool {
        p > 0 && self.at(p - 1).end == self.at(p).start
    }

    /// `state ("|" state)*`; the position after it. `lone` is the word that may stand in the
    /// place of the whole set: `_` before the arrow, `_` or `same` after it (N14-M242).
    fn set(&self, mut p: usize, after_arrow: bool) -> Result<usize, Refusal> {
        let lone = match self.text(p) {
            Some("_") => true,
            Some("same") => after_arrow,
            _ => false,
        };
        if lone {
            return match self.text(p + 1) {
                Some("|") => Err((
                    self.at(p + 1),
                    "`_` and `same` stand alone, never in a `|` list",
                )),
                _ => Ok(p + 1),
            };
        }
        loop {
            if !self.text(p).is_some_and(is_state) {
                let msg = match self.text(p) {
                    Some("same") if !after_arrow => "`same` stands after an arrow, alone",
                    Some("_" | "same") => "`_` and `same` stand alone, never in a `|` list",
                    _ => "a state is a capitalized name",
                };
                return Err((self.at(p), msg));
            }
            p += 1;
            if self.text(p) != Some("|") {
                return Ok(p);
            }
            p += 1;
        }
    }

    /// One outcome of an exit; the position after it.
    fn outcome(&self, p: usize) -> Result<usize, Refusal> {
        match self.text(p) {
            Some(".") if self.is_word(p + 1) && self.glued(p + 1) => Ok(p + 2),
            Some(_) if self.is_word(p) => Ok(p + 1),
            _ => Err((self.at(p), "an outcome is a name or `.case`")),
        }
    }

    /// `("," on outcome ("|" outcome)* "->" set)* [","]` from `p`.
    fn exits(&self, mut p: usize, arrow: bool) -> Result<(), Refusal> {
        loop {
            if p >= self.inner.len() {
                return Ok(());
            }
            if self.text(p) != Some(",") {
                return Err((self.at(p), "a state bracket holds one arrow and then exits"));
            }
            p += 1;
            if p >= self.inner.len() {
                return Ok(());
            }
            if self.text(p) != Some("on") {
                return Err((self.at(p), "an exit is `on <outcome> -> <states>`"));
            }
            if !arrow {
                return Err((self.at(p), "an exit needs the arrow of the normal return"));
            }
            p = self.outcome(p + 1)?;
            while self.text(p) == Some("|") {
                p = self.outcome(p + 1)?;
            }
            if self.text(p) != Some("->") {
                return Err((self.at(p), "an exit names the states it ends in with `->`"));
            }
            p = self.set(p + 1, true)?;
        }
    }
}

/// Check the content of a static bracket: `state_set ["->" state_set] ("," on_exit)* [","]`.
pub(crate) fn check(src: &str, inner: &[Item<'_>], close: Span) -> Result<(), Refusal> {
    let b = Bracket { src, inner, close };
    let mut p = b.set(0, false)?;
    let arrow = b.text(p) == Some("->");
    if arrow {
        p = b.set(p + 1, true)?;
    }
    b.exits(p, arrow)
}
