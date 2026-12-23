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

/// Check the content of a state bracket: `state_set ["->" state_set] ("," on_exit)* [","]`.
/// `close` is the span of the `]`, where a missing item is reported.
pub(crate) fn check(src: &str, inner: &[Item<'_>], close: Span) -> Result<(), Refusal> {
    let at = |p: usize| inner.get(p).map_or(close, |i| i.span());
    let text = |p: usize| inner.get(p).and_then(|i| i.tok()).map(|t| t.text(src));
    let is_word = |p: usize| {
        inner
            .get(p)
            .and_then(|i| i.tok())
            .is_some_and(|t| t.kind == TokenKind::Word)
    };
    let glued = |p: usize| p > 0 && at(p - 1).end == at(p).start;
    let set = |mut p: usize| -> Result<usize, Refusal> {
        loop {
            if !text(p).is_some_and(is_state) {
                return Err((at(p), "a state is a capitalized name"));
            }
            p += 1;
            if text(p) != Some("|") {
                return Ok(p);
            }
            p += 1;
        }
    };
    let outcome = |p: usize| -> Result<usize, Refusal> {
        match text(p) {
            Some("cancelled") => Err((at(p), "`cancelled` is not an outcome of an exit")),
            Some(".") if is_word(p + 1) && glued(p + 1) => Ok(p + 2),
            Some(_) if is_word(p) => Ok(p + 1),
            _ => Err((at(p), "an outcome is a name or `.case`")),
        }
    };
    let mut p = set(0)?;
    let mut arrow = false;
    if text(p) == Some("->") {
        arrow = true;
        p = set(p + 1)?;
    }
    loop {
        if p >= inner.len() {
            return Ok(());
        }
        if text(p) != Some(",") {
            return Err((at(p), "a state bracket holds one arrow and then exits"));
        }
        p += 1;
        if p >= inner.len() {
            return Ok(());
        }
        if text(p) != Some("on") {
            return Err((at(p), "an exit is `on <outcome> -> <states>`"));
        }
        if !arrow {
            return Err((at(p), "an exit needs the arrow of the normal return"));
        }
        p += 1;
        p = outcome(p)?;
        while text(p) == Some("|") {
            p = outcome(p + 1)?;
        }
        if text(p) != Some("->") {
            return Err((at(p), "an exit names the states it ends in with `->`"));
        }
        p = set(p + 1)?;
    }
}
