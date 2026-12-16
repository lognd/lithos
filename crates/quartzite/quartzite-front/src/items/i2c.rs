//! The I2C master take of a top-level `let`: `board.<i2c>.take(speed: 400kHz)` (quartzite 19.1).
//! What is built is the check of the form: a take without `speed:` is `Q07207`. A take that states
//! `speed:` is refused, because the spec does not say how a bus speed becomes the I2C timing
//! register (19.1 and the 16.1b sequence table are silent): the rule is an open spec gap and is
//! not invented here. The pins, the transfer path and every use of the handle are not built either.

use regolith_diag::Symbol;

use super::pwm::{undeclared, unsup};
use regolith_syntax::Span;

use super::tree::{Arg, V, Val};
use super::usart::take_path;
use super::{R, Rd};
use crate::types::LetValue;

/// The `let` value of `board.<i2c>.take(..)`; `None` when `v` is no I2C take.
pub(super) fn read(rd: &mut Rd<'_>, v: &Val) -> R<Option<LetValue>> {
    let Some(rest) = take_path(rd, v)? else {
        return Ok(None);
    };
    let name = Symbol::new(rest[0].clone());
    if rd.facts.peripheral(&name).is_none() {
        return undeclared(rd, v.span, name.as_str(), "i2c");
    }
    let V::Call(_, args) = &v.v else {
        return Ok(None);
    };
    if !name.as_str().starts_with("i2c") {
        return Ok(None);
    }
    form(rd, &name, v.span, args).map(Some)
}

/// The refusal of an I2C master take: `Q07207` without `speed:`, else the form not built.
fn form(rd: &mut Rd<'_>, name: &Symbol, span: Span, args: &[Arg]) -> R<LetValue> {
    // Each argument but `speed:` is a form the spec does not give an I2C master take.
    if let Some(a) = args.iter().find(|a| a.name.as_deref() != Some("speed")) {
        let arg = a.name.as_deref().unwrap_or("a positional argument");
        return Err(unsup(
            a.name_span.unwrap_or(span),
            arg,
            format!(
                "`{name}.take(..)`: `{arg}` is not an I2C take argument; an I2C master states `speed:` only (19.1)"
            ),
        ));
    }
    // Bus parameters are written (19.1): the speed is the one an I2C master states.
    if args.is_empty() {
        return Err(rd.user_note(
            "Q07207",
            span,
            format!("{name}: speed unspecified; write speed: 100kHz, 400kHz, .. (stage 0)"),
        ));
    }
    Err(unsup(
        span,
        "take",
        format!(
            "`{name}.take(speed: ..)`: the speed-to-timing rule is not defined by the spec (19.1, 16.1b), \
             so the I2C timing register is not derived and an I2C take is not built"
        ),
    ))
}
