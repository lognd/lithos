//! The SPI master take of a top-level `let`: `board.<spi>.take()` (quartzite 19.1, "Clocks and
//! power"): the take enables the peripheral clock and yields the clocked handle. That is all it
//! lowers to: the gate in the part facet's `gate:` field, set in startup S4 like any taken
//! peripheral's (N14-L478). Every argument is refused with its name: the bus parameters (`sck:`,
//! `bit_order:`, `word:`, the chip select) are written on `.part(..)` (19.1, `Q07208`), and the
//! block data to lower them (an SPI block, the clock-to-divisor rule) is not in the spec. The pins,
//! the transfer path and every use of the handle are not built either.

use regolith_diag::Symbol;
use regolith_syntax::Span;

use super::pwm::{absent, twice, undeclared, unsup};
use super::tree::{Arg, V, Val};
use super::usart::take_path;
use super::{R, Rd};
use crate::types::{Let, LetValue, PeripheralFact, SpiTake};

/// The `let` value of `board.<spi>.take()`; `None` when `v` is no SPI take.
pub(super) fn read(rd: &mut Rd<'_>, v: &Val, lets: &[Let]) -> R<Option<LetValue>> {
    let Some(rest) = take_path(rd, v)? else {
        return Ok(None);
    };
    let name = Symbol::new(rest[0].clone());
    if !name.as_str().starts_with("spi") {
        return Ok(None);
    }
    let Some(part) = rd.facts.peripheral(&name).cloned() else {
        return undeclared(rd, v.span, name.as_str(), "spi");
    };
    if let Some(first) = lets
        .iter()
        .find(|l| matches!(&l.value, LetValue::Spi(s) if s.peripheral == name))
    {
        let alias = rd.alias.clone().unwrap_or_default();
        return Err(twice(rd, v.span, format!("`{alias}.{name}`"), &first.span));
    }
    let V::Call(_, args) = &v.v else {
        return Ok(None);
    };
    take(rd, &part, v.span, args).map(|t| Some(LetValue::Spi(t)))
}

/// The checks of a take of `part`: no argument, and a clock gate to enable.
fn take(rd: &mut Rd<'_>, part: &PeripheralFact, span: Span, args: &[Arg]) -> R<SpiTake> {
    let name = &part.name;
    // Each argument is a form the spec does not give a take: the bus parameters are on `.part(..)`.
    if let Some(a) = args.first() {
        let arg = a.name.as_deref().unwrap_or("a positional argument");
        return Err(unsup(
            a.name_span.unwrap_or(span),
            arg,
            format!(
                "`{name}.take(..)`: `{arg}` is not an SPI take argument; the take states none and the bus parameters are written on `.part(..)` (19.1)"
            ),
        ));
    }
    // The take enables the peripheral clock (19.1): a row with no `gate:` has none to enable.
    if part.gate.is_none() {
        return Err(absent(
            rd,
            span,
            name.as_str(),
            "part facet",
            "a `gate:` field on the peripheral row (the clock `board.spiN.take()` enables)",
            "state the clock-enable field of the peripheral in the part facet",
        ));
    }
    Ok(SpiTake {
        peripheral: name.clone(),
    })
}
