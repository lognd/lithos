//! The SPI master claim of a top-level `let`: `board.<spi>.claim()` and `claim(sck: .., max: ..)`
//! (quartzite 19.1, 12.4, 16.1b; N14-L478 and its follow-up row).
//!
//! With no argument the claim enables the peripheral clock and yields the clocked handle: the gate in
//! the part facet's `gate:` field, set in startup S4 like any claimed peripheral's, and nothing else.
//!
//! With `sck:` and `max:` the bus is also clocked. `max:` is the part's limit (12.4 `bus spi { max: }`;
//! until `.part(..)` is built the claim states it, and `.part` will move both). The divisor is the
//! least entry of the block's `divide` table with `kernel / divisor <= sck`, found by exact
//! comparison and never by nearest: the bus is never faster than asked (R1). The claim refuses,
//! fail closed, in this order:
//!
//! - an argument but `sck:` and `max:`, or one written twice: not built, by name;
//! - no `sck:`: `Q07208 decision_spi_sck_missing`; no `max:`: `Q07009 hardware_absent`;
//! - `sck:` above `max:`, before any rounding: `Q03512 elec_spi_clock_above_max`;
//! - a block without `start_spi`, `spi_cfg` or the `divide` entry of its divisor parameter, and a
//!   kernel clock the board does not state: `Q07009`;
//! - no divider with `kernel / divisor <= sck` (the slowest the block gives is still faster):
//!   `Q07009`, naming the slowest clock.
//!
//! A kernel clock that is a band is judged at its fast end. The pins, the chip select, the clock
//! polarity and phase, the word size and every use of the handle are written on `.part(..)` and not
//! built.

use regolith_diag::Symbol;
use regolith_num::Exact;
use regolith_syntax::Span;

use super::i2c::whole_hz;
use super::pwm::{absent, kernel_band, need, once, undeclared, unsup};
use super::tree::{Arg, V, Val};
use super::{Kind, R, Rd};
use crate::types::{Let, LetValue, PeripheralFact, SpiBus, SpiTake};

/// The `let` value of `board.<spi>.claim()`; `None` when `v` is no SPI claim.
pub(super) fn read(rd: &mut Rd<'_>, v: &Val, lets: &[Let]) -> R<Option<LetValue>> {
    let V::Call(segs, args) = &v.v else {
        return Ok(None);
    };
    let [_, bus, verb] = &segs[..] else {
        return Ok(None);
    };
    if verb != "claim" || !bus.starts_with("spi") {
        return Ok(None);
    }
    rd.board_path(segs, v.span)?;
    let name = Symbol::new(bus.clone());
    let Some(part) = rd.facts.peripheral(&name).cloned() else {
        return undeclared(rd, v.span, name.as_str(), "spi");
    };
    let held = lets
        .iter()
        .find(|l| matches!(&l.value, LetValue::Spi(s) if s.peripheral == name));
    once(rd, v.span, &name, held.map(|l| &l.span))?;
    take(rd, &part, v.span, args).map(|t| Some(LetValue::Spi(t)))
}

/// The checks of a claim of `part`: a clock gate to enable and, with arguments, the bus clocking.
fn take(rd: &mut Rd<'_>, part: &PeripheralFact, span: Span, args: &[Arg]) -> R<SpiTake> {
    let name = &part.name;
    // Each argument but `sck:` and `max:` is a form the spec does not give a claim: the rest of the
    // bus parameters are on `.part(..)`.
    if let Some(a) = args
        .iter()
        .find(|a| !matches!(a.name.as_deref(), Some("sck" | "max")))
    {
        let arg = a.name.as_deref().unwrap_or("a positional argument");
        return Err(unsup(
            a.name_span.unwrap_or(span),
            arg,
            format!(
                "`{name}.claim(..)`: `{arg}` is not an SPI claim argument; the claim states `sck:` and `max:` and the rest of the bus parameters are written on `.part(..)` (19.1)"
            ),
        ));
    }
    for key in ["sck", "max"] {
        if args
            .iter()
            .filter(|a| a.name.as_deref() == Some(key))
            .count()
            > 1
        {
            return Err(unsup(
                span,
                key,
                format!("`{name}.claim(..)`: `{key}:` is written once"),
            ));
        }
    }
    // The claim enables the peripheral clock (19.1): a row with no `gate:` has none to enable.
    if part.gate.is_none() {
        return Err(absent(
            rd,
            span,
            name.as_str(),
            "part facet",
            "a `gate:` field on the peripheral row (the clock `board.spiN.claim()` enables)",
            "state the clock-enable field of the peripheral in the part facet",
        ));
    }
    let arg = |key: &str| args.iter().find(|a| a.name.as_deref() == Some(key));
    let (sck, max) = (arg("sck"), arg("max"));
    if sck.is_none() && max.is_none() {
        return Ok(SpiTake {
            peripheral: name.clone(),
            bus: None,
        });
    }
    let Some(sck) = sck else {
        return Err(rd.user_note(
            "Q07208",
            span,
            format!("{name}: sck unspecified; write sck: 8MHz, at most the part's max (12.4)"),
        ));
    };
    let Some(max) = max else {
        return Err(absent(
            rd,
            span,
            "max",
            "claim",
            "the part's `max:` clock the `sck:` is checked against",
            "write `max: <frequency>` from the part's `bus spi { max: .. }` (12.4); an unstated limit is never assumed",
        ));
    };
    let asked = whole_hz_arg(rd, &sck.val)?;
    let limit = whole_hz_arg(rd, &max.val)?;
    // `sck:` above the part's limit is an author error, not a rounding matter (refused first).
    if asked.1 > limit.1 {
        return Err(rd.user_note(
            "Q03512",
            span,
            format!(
                "{name}: sck {} Hz is above the part's max {} Hz",
                asked.0, limit.0
            ),
        ));
    }
    bus(rd, part, span, &asked.1, &limit.1).map(|b| SpiTake {
        peripheral: name.clone(),
        bus: Some(b),
    })
}

/// A frequency argument as a whole number of Hz: its value and its exact form.
fn whole_hz_arg(rd: &mut Rd<'_>, v: &Val) -> R<(u32, Exact)> {
    let x = rd.qty(v, Kind::Freq)?;
    match whole_hz(&x) {
        Some(n) => Ok((n, x)),
        None => Err(rd.unsupported_val_as(v, "a whole number of Hz").into()),
    }
}

/// An exact frequency for a message: the shortest decimal, else the canonical ratio.
fn hz_text(x: &Exact) -> String {
    x.to_shortest_decimal().unwrap_or_else(|_| x.to_canonical())
}

/// The divisor of `sck` for the block of `part`: the least listed divider with
/// `kernel / divider <= sck` at the fast end of the kernel clock band.
fn bus(rd: &mut Rd<'_>, part: &PeripheralFact, span: Span, sck: &Exact, max: &Exact) -> R<SpiBus> {
    let name = &part.name;
    need(rd, span, name, "start_spi")?;
    need(rd, span, name, "spi_cfg")?;
    let block = part.block.clone();
    let cfg = rd
        .facts
        .sequence(&block, &Symbol::new("spi_cfg"))
        .cloned()
        .ok_or_else(|| super::pwm::internal_msg("spi_cfg vanished"))?;
    let divide = cfg
        .params
        .get(1)
        .and_then(|p| rd.facts.divide(&block, p))
        .cloned();
    let Some(divide) = divide else {
        return Err(absent(
            rd,
            span,
            block.as_str(),
            "part",
            "a `divide` entry for the divisor parameter of `spi_cfg` (its second parameter)",
            "state `divide { <param>: { field: <REGISTER>.<FIELD>, by: [..] } }` in the block",
        ));
    };
    let (lo, hi) = kernel_band(rd, part, span)?;
    for (field, by) in divide.by.iter().enumerate() {
        let d =
            Exact::from_int(i64::try_from(*by).map_err(|_| super::pwm::internal_msg("divider"))?);
        let fits = sck
            .checked_mul(&d)
            .map_err(|e| super::pwm::internal(&e))
            .map(|x| hi <= x)?;
        // the least divider that fits; a zero divider (a table error) is skipped, never divided by
        if fits && *by > 0 {
            let achieved = |k: &Exact| k.checked_div(&d).map_err(|e| super::pwm::internal(&e));
            return Ok(SpiBus {
                requested: sck.clone(),
                max: max.clone(),
                div: *by,
                field: u64::try_from(field)
                    .map_err(|_| super::pwm::internal_msg("divider index"))?,
                achieved_hi: achieved(&hi)?,
                achieved_lo: achieved(&lo)?,
                cfg_steps: cfg.steps.len(),
            });
        }
    }
    let slowest = divide.by.iter().copied().max().unwrap_or(0);
    let slow = i64::try_from(slowest)
        .ok()
        .filter(|n| *n > 0)
        .and_then(|n| hi.checked_div(&Exact::from_int(n)).ok());
    Err(absent(
        rd,
        span,
        name.as_str(),
        "part",
        &format!(
            "a divider that gives {} Hz or less at a kernel clock of {} Hz",
            hz_text(sck),
            hz_text(&hi)
        ),
        &format!(
            "the slowest clock the block gives is {} Hz; ask for at least that, or take a slower kernel clock",
            slow.map_or_else(|| "none".to_owned(), |s| hz_text(&s))
        ),
    ))
}
