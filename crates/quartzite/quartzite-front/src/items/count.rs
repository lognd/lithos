//! The encoder count of a top-level `let`: `board.<timer>.count(per_rev: n)` (quartzite 12.1).
//! The timer's two channels are the board's encoder nets; the claim sets the reload to `per_rev - 1`.

use regolith_diag::Symbol;
use regolith_syntax::Span;

use super::pwm::{absent, named, need, twice, unsup};
use super::tree::{V, Val};
use super::{R, Rd};
use crate::board::timer_function;
use crate::types::{CountTake, Let, LetValue, PwmPin, TimeCap};

/// The channels of a timer's encoder inputs, `tim3.ch1` and `tim3.ch2`.
const INPUTS: [u8; 2] = [1, 2];

/// The `let` value of `board.<timer>.count(..)`; `None` when `v` is no count claim.
pub(super) fn read(rd: &mut Rd<'_>, v: &Val, lets: &[Let]) -> R<Option<LetValue>> {
    let V::Call(segs, args) = &v.v else {
        return Ok(None);
    };
    if segs.len() != 3 || segs[2] != "count" {
        return Ok(None);
    }
    let rest = rd.board_path(segs, v.span)?;
    let timer = Symbol::new(rest[0].clone());
    let Some(part) = rd.facts.peripheral(&timer).cloned() else {
        return Ok(None);
    };
    if let Some(first) = lets
        .iter()
        .find(|l| matches!(&l.value, LetValue::Count(c) if c.timer == timer))
    {
        let alias = rd.alias.clone().unwrap_or_default();
        return Err(twice(rd, v.span, format!("`{alias}.{timer}`"), &first.span));
    }
    let [Some(per_rev)] = named(args, &["per_rev"], v.span)?[..] else {
        return Err(unsup(
            v.span,
            "count",
            "a count states `per_rev:` and nothing else",
        ));
    };
    let V::Int(count) = per_rev.val.v else {
        return Err(rd
            .unsupported_val_as(&per_rev.val, "a count of at least 2")
            .into());
    };
    if count < 2 {
        return Err(rd
            .unsupported_val_as(&per_rev.val, "a count of at least 2")
            .into());
    }
    // The counter holds `per_rev - 1`: a counter too narrow for it is the part's absence.
    let width = part.time_source.iter().find_map(|c| match c {
        TimeCap::Counter { width } => Some(*width),
        _ => None,
    });
    let reload = u32::try_from(count - 1)
        .ok()
        .filter(|r| width.is_some_and(|w| w >= 32 || r >> w == 0));
    let Some(reload) = reload else {
        return Err(absent(
            rd,
            per_rev.val.span,
            timer.as_str(),
            "part",
            &format!("counter holding {}", count - 1),
            "write a smaller `per_rev:`",
        ));
    };
    need(rd, v.span, &timer, "start_count")?;
    let ch1 = input(rd, &timer, INPUTS[0], v.span)?;
    let ch2 = input(rd, &timer, INPUTS[1], v.span)?;
    Ok(Some(LetValue::Count(CountTake {
        timer,
        per_rev: u32::try_from(count).unwrap_or(u32::MAX),
        reload,
        pins: [ch1, ch2],
    })))
}

/// The pin the board binds to channel `ch` of `timer`, with its alternate function number.
fn input(rd: &mut Rd<'_>, timer: &Symbol, ch: u8, span: Span) -> R<PwmPin> {
    let found = rd
        .board
        .timer_pins()
        .iter()
        .find(|t| timer_function(t.function.as_str()) == Some((timer.as_str(), ch, false)))
        .cloned();
    let function = format!("{timer}.ch{ch}");
    let Some(t) = found else {
        let mcu = rd.board.mcu().to_string();
        return Err(absent(
            rd,
            span,
            &format!("{mcu}.{function}"),
            "board",
            &format!("a net bound to {function}"),
            "bind the encoder nets to the timer's first two channels",
        ));
    };
    let Some(af) = rd.facts.pin_af(&t.pin, &t.function) else {
        let pin = t.pin.to_string();
        return Err(absent(
            rd,
            span,
            &pin,
            "part",
            &format!("alternate function {function}"),
            "wire the net to a pin whose `af` record states the function",
        ));
    };
    Ok(PwmPin {
        net: t.net,
        port: t.port,
        bit: t.bit,
        af,
    })
}
