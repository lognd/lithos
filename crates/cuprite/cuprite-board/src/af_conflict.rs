//! E-facet `C52202 af_conflict` (cuprite 7.3 `af`): one peripheral signal on two pins, one pin
//! bound to two functions, and a strap on a pad that carries a programmed boot fact.

use std::collections::BTreeMap;

use cuprite_front::{Board, Failure, Pos};

use crate::netlist::{BUILT_IN_ROWS, Pins};

/// Refuses a second pin for a signal, a second function for a pin, and a strap net on a
/// signal pad of a part whose `boot` record is programmed.
pub(crate) fn check_af(board: &Board, pins: &Pins) -> Result<(), Failure> {
    let mut functions: BTreeMap<(String, String), String> = BTreeMap::new();
    let mut signals: BTreeMap<(String, String), String> = BTreeMap::new();
    for n in &board.nets {
        for m in &n.members {
            let Some(f) = &m.function else { continue };
            if !pins.parts.contains_key(&m.part) {
                continue;
            }
            let Ok((part, name)) = pins.physical(m) else {
                continue;
            };
            bind(&mut functions, &mut signals, (&part, &name), f, &m.at)?;
        }
    }
    for b in board.boot.iter().filter(|b| b.programmed) {
        strap_pads(board, pins, &b.part)?;
    }
    Ok(())
}

fn bind(
    functions: &mut BTreeMap<(String, String), String>,
    signals: &mut BTreeMap<(String, String), String>,
    pin: (&str, &str),
    f: &str,
    at: &Pos,
) -> Result<(), Failure> {
    let (part, name) = pin;
    let label = format!("{part}.{name}");
    let was = functions
        .entry((part.to_owned(), name.to_owned()))
        .or_insert_with(|| f.to_owned());
    if was != f {
        let what = format!("pin {label} claims both {was} and {f}");
        return Err(conflict(&what, f, &label, at));
    }
    if BUILT_IN_ROWS.contains(&f) {
        return Ok(());
    }
    let other = signals
        .entry((part.to_owned(), f.to_owned()))
        .or_insert_with(|| name.to_owned());
    if other != name {
        let what = format!("pins {part}.{other} and {label} both claim {f}");
        return Err(conflict(&what, f, &label, at));
    }
    Ok(())
}

/// A `strap` net member on a pad that also has a peripheral signal row.
fn strap_pads(board: &Board, pins: &Pins, part: &str) -> Result<(), Failure> {
    let Ok(facet) = pins.facet(part, &Pos::default()) else {
        return Ok(());
    };
    for n in board.nets.iter().filter(|n| n.ty == "strap") {
        for m in n.members.iter().filter(|m| m.part == part) {
            let signal = facet
                .af
                .get(&m.pin)
                .is_some_and(|row| row.iter().any(|f| !BUILT_IN_ROWS.contains(&f.as_str())));
            if signal {
                let pad = format!("{part}.{}", m.pin);
                let what = format!("pad {pad} is a strap and a programmed boot pad");
                return Err(conflict(&what, &n.name, &pad, &m.at));
            }
        }
    }
    Ok(())
}

fn conflict(what: &str, sig: &str, pin: &str, at: &Pos) -> Failure {
    Failure::user("C52202", at, &[("what", what), ("sig", sig), ("pin", pin)])
}
