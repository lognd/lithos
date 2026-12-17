//! First-order limits of the pull paths of an open-drain net (cuprite 7.5 E3, decision N14-C176).
//!
//! Several pulls in parallel are legal while the combined resistance stays inside the design
//! limits. Computed here, from declared facts only: the sink limit. Every driver pin of the net
//! that states `vol_max` and `iol` must be able to hold the net at `vol_max` while every pull
//! draws its largest current, `(v_rail_max - vol_max) / r_min` summed over the pulls, with `r_min`
//! the low end of the written band of a `generic.resistor` and `v_rail_max` the high end of the
//! `v_oc` of the port that feeds the rail on the pull's far pin. A fact that is not declared
//! makes the limit not computable (`Sink::Unknown`), never a pass. All arithmetic is exact.
//!
//! The rise time (`pull_rise`) and the supply budget (`pull_budget`) of the same pulls read the
//! helpers here (decision N14-C179).

use cuprite_front::{Board, Member, Net, Rail};
use regolith_num::Exact;

use crate::netlist::Pins;
use crate::transfer::{Band, band, generic_resistance};

/// The verdict on the sink limit of one net.
pub(crate) enum Sink {
    /// Every driver can hold the net with every pull at its strongest.
    Held,
    /// A driver cannot; the text is the refusal cause.
    Over(String),
    /// A fact the limit needs is not declared; the text names it.
    Unknown(String),
}

pub(crate) fn label(m: &Member) -> String {
    format!("{}.{}", m.part, m.pin)
}

/// `x` in milliamperes (or the canonical exact text in amperes when it does not terminate).
pub(crate) fn amps(x: &Exact) -> String {
    let milli = x
        .checked_mul(&Exact::from_int(1000))
        .ok()
        .and_then(|m| m.to_shortest_decimal().ok());
    match milli {
        Some(m) => format!("{m} mA"),
        None => format!("{} A", x.to_canonical()),
    }
}

/// The rail holding the far pin of `pull` (the other pin of the resistor).
pub(crate) fn rail_of<'a>(pull: &Member, board: &'a Board) -> Result<&'a Rail, String> {
    let far = if pull.pin == "p1" { "p2" } else { "p1" };
    let there = |p: &Member| p.part == pull.part && p.pin == far;
    board
        .rails
        .iter()
        .find(|r| r.pins().any(there))
        .ok_or_else(|| {
            format!(
                "the far pin `{}.{far}` of pull `{}` is on no rail",
                pull.part, pull.part
            )
        })
}

/// The high end of the `v_oc` of the ports that feed the rail holding the far pin of `pull`.
pub(crate) fn rail_vmax(pull: &Member, board: &Board) -> Result<Exact, String> {
    let rail = rail_of(pull, board)?;
    let mut top: Option<Exact> = None;
    for feed in rail.feeds() {
        let port = board.ports.iter().find(|p| p.name == feed.part);
        let Some(v_oc) = port.and_then(|p| p.fields.iter().find(|f| f.key == "v_oc")) else {
            return Err(format!(
                "rail `{}` is fed by `{}`, which declares no port `v_oc`",
                rail.name,
                label(feed)
            ));
        };
        let text = v_oc.value.replace("Vdc", "V");
        let Some(b) = band(&text, "V") else {
            return Err(format!(
                "`v_oc: {}` of `{}` is not a voltage band",
                v_oc.value, feed.part
            ));
        };
        if top.as_ref().is_none_or(|t| b.hi > *t) {
            top = Some(b.hi);
        }
    }
    top.ok_or_else(|| format!("rail `{}` has no feed", rail.name))
}

/// The written resistance band of the resistor part `m` names.
pub(crate) fn resistance(m: &Member, pins: &Pins) -> Result<Band, String> {
    let generic = pins
        .parts
        .get(&m.part)
        .filter(|r| r.facet.class == "resistor")
        .and_then(|r| r.generic.as_ref());
    let Some(g) = generic else {
        return Err(format!(
            "pull `{}` is no resistor part with a written resistance",
            label(m)
        ));
    };
    generic_resistance(&m.part, g)
}

/// `(r_min, v_rail_max)` of the pull `m`.
fn pull_values(m: &Member, board: &Board, pins: &Pins) -> Result<(Exact, Exact), String> {
    Ok((resistance(m, pins)?.lo, rail_vmax(m, board)?))
}

/// What a driver pin states: `(vol_max, iol)` in volts and amperes.
fn driver_levels(m: &Member, pins: &Pins) -> Option<Result<(Exact, Exact), String>> {
    let (part, pin) = pins.physical(m).ok()?;
    let attr = pins.parts.get(&part)?.facet.pin_attrs.get(&pin)?;
    if attr.drive != "open_drain" {
        return None;
    }
    let one = |key: &str, text: &str, base: &str| {
        band(text, base)
            .map(|b| b.nom)
            .ok_or_else(|| format!("driver `{}` states no `{key}`", label(m)))
    };
    Some(
        one("vol_max", &attr.sink.vol_max, "V")
            .and_then(|v| Ok((v, one("iol", &attr.sink.iol, "A")?))),
    )
}

fn checked(x: Result<Exact, regolith_num::NumError>, what: &str) -> Result<Exact, String> {
    x.map_err(|e| format!("the {what} overflows ({e})"))
}

/// The sink limit of `net` over its `pulls`.
pub(crate) fn sink_limit(net: &Net, pulls: &[&Member], board: &Board, pins: &Pins) -> Sink {
    let mut values = Vec::new();
    for m in pulls {
        match pull_values(m, board, pins) {
            Ok(v) => values.push(v),
            Err(e) => return Sink::Unknown(e),
        }
    }
    let mut drivers = 0_usize;
    for d in &net.members {
        let Some(levels) = driver_levels(d, pins) else {
            continue;
        };
        drivers += 1;
        let (vol, iol) = match levels {
            Ok(l) => l,
            Err(e) => return Sink::Unknown(e),
        };
        match drawn(&values, &vol) {
            Ok(i) if i > iol => {
                let names: Vec<String> = pulls.iter().map(|m| m.part.clone()).collect();
                return Sink::Over(format!(
                    "open-drain net `{}`: its pulls ({}) can draw {} at the lowest resistance and the highest rail voltage, more than the {} `iol` of driver `{}` at `vol_max` {} (note pull_sink_limit)",
                    net.name,
                    names.join(", "),
                    amps(&i),
                    amps(&iol),
                    label(d),
                    vol.to_canonical()
                ));
            }
            Ok(_) => {}
            Err(e) => return Sink::Unknown(e),
        }
    }
    if drivers == 0 {
        return Sink::Unknown(
            "no member of the net is a pin that states `drive: open_drain`".to_owned(),
        );
    }
    Sink::Held
}

/// The current the pulls `values` draw into a driver holding the net at `vol`.
fn drawn(values: &[(Exact, Exact)], vol: &Exact) -> Result<Exact, String> {
    let mut total = Exact::zero();
    for (r, v) in values {
        let drop = checked(v.checked_sub(vol), "pull drop")?;
        if drop.signum() <= 0 {
            continue;
        }
        let i = checked(drop.checked_div(r), "pull current")?;
        total = checked(total.checked_add(&i), "pull current sum")?;
    }
    Ok(total)
}
