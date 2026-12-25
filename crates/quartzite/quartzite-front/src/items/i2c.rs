//! The I2C master claim of a top-level `let`: `board.<i2c>.claim(speed: 400kHz)` (quartzite 19.1,
//! N14-L471 and its follow-up row). A claim without `speed:` is `Q07207`. The speed becomes the
//! `TIMINGR` word by a lookup in the chip-data `timingr` table of the peripheral's block, never by
//! a solver: each row states a (kernel clock, speed) pair, the word, and the rise time, fall time
//! and filter settings the word was computed for. The claim refuses, fail closed:
//!
//! - a (kernel clock, speed) pair no row states: `Q07009 hardware_absent`;
//! - a board that states no `i2c_bus.<name>` rise or fall time: `Q07009 hardware_absent`;
//! - a board rise or fall time above the row's, or a rise time above the mode limit of the speed
//!   (Sm 1000 ns, Fm 300 ns, Fm+ 120 ns): `Q03517 elec_bus_rise_time`.
//!
//! The pins, the transfer path and every use of the handle are not built.

use regolith_diag::Symbol;
use regolith_num::Exact;
use regolith_syntax::Span;

use super::pwm::{absent, floor, kernel_band, once, undeclared, unsup};
use super::tree::{Arg, Val};
use super::usart::take_path;
use super::{Kind, R, Rd};
use crate::types::{I2cTake, Let, LetValue, PeripheralFact, TimingFact};

/// The `let` value of `board.<i2c>.claim(..)`; `None` when `v` is no I2C claim.
pub(super) fn read(rd: &mut Rd<'_>, v: &Val, lets: &[Let]) -> R<Option<LetValue>> {
    let Some(rest) = take_path(rd, v)? else {
        return Ok(None);
    };
    let name = Symbol::new(rest[0].clone());
    let Some(part) = rd.facts.peripheral(&name).cloned() else {
        return undeclared(rd, v.span, name.as_str(), "i2c");
    };
    let super::tree::V::Call(_, args) = &v.v else {
        return Ok(None);
    };
    if !name.as_str().starts_with("i2c") {
        return Ok(None);
    }
    let held = lets
        .iter()
        .find(|l| matches!(&l.value, LetValue::I2c(t) if t.peripheral == name));
    once(rd, v.span, &name, held.map(|l| &l.span))?;
    take(rd, &part, v.span, args).map(|t| Some(LetValue::I2c(t)))
}

/// The mode limit of the rise time, in nanoseconds, of a bus at `speed_hz` (quartzite 16.4, Q03517):
/// Sm 1000 (to 100 kHz), Fm 300 (to 400 kHz), Fm+ 120 (to 1 MHz); `None` above 1 MHz.
fn mode_limit_ns(speed_hz: u32) -> Option<i64> {
    match speed_hz {
        0..=100_000 => Some(1000),
        100_001..=400_000 => Some(300),
        400_001..=1_000_000 => Some(120),
        _ => None,
    }
}

/// An exact time in nanoseconds, for a message (`300`, `1000`, `87.5`).
fn ns(t: &Exact) -> String {
    let n = t
        .checked_mul(&Exact::from_int(1_000_000_000))
        .and_then(|x| x.to_shortest_decimal())
        .unwrap_or_else(|_| "?".to_owned());
    format!("{n} ns")
}

/// The whole hertz of an exact frequency; `None` when it is no whole number of Hz in `u32`.
pub(super) fn whole_hz(x: &Exact) -> Option<u32> {
    let n = floor(x, i64::from(u32::MAX));
    (Exact::from_int(n) == *x).then(|| u32::try_from(n).ok())?
}

/// The checks and the table lookup of an I2C master claim of `p`.
#[allow(clippy::too_many_lines)] // one refusal after another, each with its code
fn take(rd: &mut Rd<'_>, p: &PeripheralFact, span: Span, args: &[Arg]) -> R<I2cTake> {
    let name = &p.name;
    // Each argument but `speed:` is a form the spec does not give an I2C master claim.
    if let Some(a) = args.iter().find(|a| a.name.as_deref() != Some("speed")) {
        let arg = a.name.as_deref().unwrap_or("a positional argument");
        return Err(unsup(
            a.name_span.unwrap_or(span),
            arg,
            format!(
                "`{name}.claim(..)`: `{arg}` is not an I2C claim argument; an I2C master states `speed:` only (19.1)"
            ),
        ));
    }
    let [speed] = args else {
        // No `speed:` is Q07207; two are refused by name.
        if args.is_empty() {
            return Err(rd.user_note(
                "Q07207",
                span,
                format!("{name}: speed unspecified; write speed: 100kHz, 400kHz, .. (stage 0)"),
            ));
        }
        return Err(unsup(
            span,
            "speed",
            format!("`{name}.claim(..)`: `speed:` is written once"),
        ));
    };
    let asked = rd.qty(&speed.val, Kind::Freq)?;
    let Some(speed_hz) = whole_hz(&asked) else {
        return Err(rd
            .unsupported_val_as(&speed.val, "a whole number of Hz")
            .into());
    };
    // The block states the sequence and the table, or the claim has nothing to lower to.
    super::pwm::need(rd, span, name, "start_i2c")?;
    // The kernel clock is one point: a band is not a row key (fail closed).
    let (lo, hi) = kernel_band(rd, p, span)?;
    let Some(kernel_hz) = (lo == hi).then(|| whole_hz(&lo)).flatten() else {
        return Err(unsup(
            span,
            "claim",
            format!(
                "`{name}.claim(speed: ..)`: the kernel clock is a band, not one frequency; a `timingr` row states one"
            ),
        ));
    };
    let rows: Vec<TimingFact> = rd.facts.timings(&p.block).cloned().collect();
    let Some(row) = rows
        .iter()
        .find(|t| t.kernel_hz == lo && t.speed_hz == asked)
    else {
        let have: Vec<String> = rows
            .iter()
            .map(|t| format!("{:?} Hz at {:?} Hz", t.speed_hz, t.kernel_hz))
            .collect();
        return Err(absent(
            rd,
            span,
            name.as_str(),
            "part",
            &format!("a `timingr` row for {speed_hz} Hz at a {kernel_hz} Hz kernel clock"),
            &format!(
                "state the pair in the block's `timingr` table, or take a speed it has ({})",
                if have.is_empty() {
                    "none".to_owned()
                } else {
                    have.join(", ")
                }
            ),
        ));
    };
    let row = row.clone();
    // The board states the edge times of its bus, or the claim refuses by name (fail closed).
    let bus = rd.board.i2c_bus(name).cloned();
    let (Some(rise), Some(fall)) = (
        bus.as_ref().and_then(|b| b.rise.clone()),
        bus.as_ref().and_then(|b| b.fall.clone()),
    ) else {
        let missing = match bus.as_ref() {
            None => format!("i2c_bus.{name}"),
            Some(b) if b.rise.is_none() => format!("i2c_bus.{name}.rise"),
            Some(_) => format!("i2c_bus.{name}.fall"),
        };
        return Err(absent(
            rd,
            span,
            &missing,
            "board netlist",
            &format!("the {} the claim compares with row `{}`", missing, row.name),
            &format!(
                "state `i2c_bus: {{ {name}: {{ rise: <time>, fall: <time> }} }}` in the board netlist"
            ),
        ));
    };
    if rise > row.rise || fall > row.fall {
        let (what, got, limit) = if rise > row.rise {
            ("rise", &rise, &row.rise)
        } else {
            ("fall", &fall, &row.fall)
        };
        return Err(rd.user_note(
            "Q03517",
            span,
            format!(
                "{name}: bus {what} time {} is above the {} the timing row `{}` was computed for",
                ns(got),
                ns(limit),
                row.name
            ),
        ));
    }
    if let Some(limit) = mode_limit_ns(speed_hz) {
        let max = Exact::ratio(limit, 1_000_000_000).map_err(|e| super::pwm::internal(&e))?;
        if rise > max {
            return Err(rd.user_note(
                "Q03517",
                span,
                format!(
                    "{name}: bus rise time {} is above the mode limit of {} ns at {speed_hz} Hz",
                    ns(&rise),
                    limit
                ),
            ));
        }
    } else {
        return Err(unsup(
            span,
            "speed",
            format!(
                "`{name}.claim(..)`: {speed_hz} Hz is above 1 MHz; no I2C mode rise limit is stated"
            ),
        ));
    }
    Ok(I2cTake {
        peripheral: name.clone(),
        speed_hz,
        kernel_hz,
        row: row.name,
        timingr: row.word,
        rise: row.rise,
        fall: row.fall,
        anfoff: row.anfoff,
        dnf: row.dnf,
    })
}
