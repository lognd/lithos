//! The rise time of the pulls of an open-drain net against the bus speed limit (cuprite 7.5 E3
//! and E10, decision N14-C179).
//!
//! The limit is the `rise_time_max` of the `i2c` record that a member's facet states for the bus
//! the member is `as`-bound to (`u2.sda as i2c1.sda`); a net no member states one for has no
//! limit to read and is named unchecked by the caller. The 30%-70% rise time is `0.8473 R C`
//! (the I2C definition, 7.5 E10), with `R` the weakest combination of the pulls (every pull at
//! the high end of its band, in parallel) and `C` the high ends of the declared `parasitic` lines of the
//! net, added, plus the `c_pin` of every member that is not a resistor, a connector or a port. A pull
//! whose resistance is not written, or whose far pin is on no rail, is left out of `R`: that
//! only raises the bound. A fact the bound needs that is not declared makes it not computable
//! (`Rise::Unknown`), never a pass. All arithmetic is exact.

use cuprite_front::{Board, Failure, Member, Net};
use regolith_num::Exact;

use crate::netlist::Pins;
use crate::pull_limits::{rail_of, resistance};
use crate::transfer::band;

/// The 30%-70% factor of an RC edge, `ln(7/3)` as the specification states it.
const FACTOR: &str = "0.8473";

/// The verdict on the rise time of one net.
pub(crate) enum Rise {
    /// No member of the net states a bus rise-time limit.
    NoLimit,
    /// The weakest pull rises inside the limit.
    Held,
    /// The weakest pull rises too slowly (`C51002`).
    Over(Failure),
    /// A fact the bound needs is not declared; the text names it.
    Unknown(String),
}

/// `(bus, mode, limit text)` of the tightest `rise_time_max` a member of `net` states.
fn limit_of(net: &Net, pins: &Pins) -> Result<Option<(String, String, Exact)>, String> {
    let mut best: Option<(String, String, Exact)> = None;
    for m in &net.members {
        let Some(bus) = m.function.as_deref().and_then(|f| f.split_once('.')) else {
            continue;
        };
        let Some(rec) = pins
            .parts
            .get(&m.part)
            .and_then(|r| r.facet.i2c.get(bus.0))
            .filter(|r| !r.rise_time_max.is_empty())
        else {
            continue;
        };
        let Some(b) = band(&rec.rise_time_max, "s") else {
            return Err(format!(
                "`rise_time_max: {}` of `{}` is not a time",
                rec.rise_time_max, m.part
            ));
        };
        if best.as_ref().is_none_or(|(_, _, t)| b.lo < *t) {
            best = Some((bus.0.to_owned(), rec.mode.clone(), b.lo));
        }
    }
    Ok(best)
}

/// The `c` of every `parasitic` line that names `net`, as written.
fn pieces<'a>(net: &Net, board: &'a Board) -> Result<Vec<&'a str>, String> {
    let rows: Vec<&str> = board
        .parasitics
        .iter()
        .filter(|p| p.net == net.name)
        .filter_map(|p| p.c.as_deref())
        .collect();
    if rows.is_empty() {
        return Err(format!(
            "net `{}` states no `parasitic` row with a `c` (7.3)",
            net.name
        ));
    }
    Ok(rows)
}

/// The high end of the capacitance one `parasitic` line states.
fn piece(row: &str, net: &Net) -> Result<Exact, String> {
    band(row, "F")
        .map(|b| b.hi)
        .ok_or_else(|| format!("`parasitic {}`: `c: {row}` is not a capacitance", net.name))
}

/// `total` and `x`, added.
fn plus(total: &Exact, x: &Exact) -> Result<Exact, String> {
    total
        .checked_add(x)
        .map_err(|e| format!("the capacitance sum overflows ({e})"))
}

/// The high ends of the bands `rows` state, added.
fn high_ends(rows: &[&str], net: &Net) -> Result<Exact, String> {
    rows.iter()
        .try_fold(Exact::zero(), |t, r| plus(&t, &piece(r, net)?))
}

/// The capacitance of `net`: its `parasitic` plus the `c_pin` of its member pins, high ends.
fn capacitance(net: &Net, board: &Board, pins: &Pins) -> Result<Exact, String> {
    let mut total = high_ends(&pieces(net, board)?, net)?;
    for m in &net.members {
        let Some(part) = pins.parts.get(&m.part) else {
            continue;
        };
        let skip = board.ports.iter().any(|p| p.name == m.part)
            || matches!(
                part.facet.class.as_str(),
                "resistor" | "connector" | "cable"
            );
        if skip {
            continue;
        }
        let (part_name, pin) = pins
            .physical(m)
            .map_err(|_| format!("`{}.{}`", m.part, m.pin))?;
        let text = pins
            .parts
            .get(&part_name)
            .and_then(|r| r.facet.pin_attrs.get(&pin))
            .map_or("", |a| a.c_pin.as_str());
        let Some(c) = band(text, "F") else {
            return Err(format!(
                "`{}.{}` states no `c_pin` in its facet",
                m.part, m.pin
            ));
        };
        total = total
            .checked_add(&c.hi)
            .map_err(|e| format!("the capacitance sum overflows ({e})"))?;
    }
    Ok(total)
}

/// The weakest combination of `pulls`: every readable pull on a rail at the high end of its band,
/// in parallel.
fn weakest(pulls: &[&Member], board: &Board, pins: &Pins) -> Result<Exact, String> {
    let mut conductance = Exact::zero();
    for m in pulls {
        if rail_of(m, board).is_err() {
            continue;
        }
        let Ok(r) = resistance(m, pins) else {
            continue;
        };
        let g = Exact::from_int(1)
            .checked_div(&r.hi)
            .and_then(|g| conductance.checked_add(&g))
            .map_err(|e| format!("the pull conductance overflows ({e})"))?;
        conductance = g;
    }
    if conductance.signum() <= 0 {
        return Err("no pull states a resistance and sits on a rail".to_owned());
    }
    Exact::from_int(1)
        .checked_div(&conductance)
        .map_err(|e| format!("the pull resistance overflows ({e})"))
}

/// `x` seconds in nanoseconds, or the exact text in seconds when it does not terminate.
fn nanos(x: &Exact) -> String {
    let n = x
        .checked_mul(&Exact::from_int(1_000_000_000))
        .ok()
        .and_then(|n| n.to_shortest_decimal().ok());
    n.map_or_else(|| format!("{} s", x.to_canonical()), |n| format!("{n} ns"))
}

/// The rise-time verdict on `net` over its `pulls`.
pub(crate) fn rise_time(net: &Net, pulls: &[&Member], board: &Board, pins: &Pins) -> Rise {
    let (bus, mode, limit) = match limit_of(net, pins) {
        Ok(Some(l)) => l,
        Ok(None) => return Rise::NoLimit,
        Err(why) => return Rise::Unknown(why),
    };
    let bound = capacitance(net, board, pins).and_then(|c| {
        let r = weakest(pulls, board, pins)?;
        let k = Exact::from_decimal(FACTOR).map_err(|e| e.to_string())?;
        let t = k
            .checked_mul(&r)
            .and_then(|x| x.checked_mul(&c))
            .map_err(|e| format!("the rise time overflows ({e})"))?;
        Ok(t)
    });
    match bound {
        Err(why) => Rise::Unknown(why),
        Ok(t) if t <= limit => Rise::Held,
        Ok(t) => Rise::Over(Failure::user(
            "C51002",
            &net.name_at,
            &[
                ("bus", bus.as_str()),
                ("net", net.name.as_str()),
                ("t", nanos(&t).as_str()),
                ("mode", mode.as_str()),
                ("limit", nanos(&limit).as_str()),
            ],
        )),
    }
}
