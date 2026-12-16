//! The inline solve of the CU-B7 firing rules (cuprite 7.3, decision N14-C139).
//!
//! The circuit read is one series loop: the supply rail, the `fire` and `arm` channels (each on
//! either side of the load, or both on one side) and the load's two port roles `fire` and
//! `rtn`, down to a ground reference. Every number is an exact rational; a band is compared by
//! cross-multiplication, so no division rounds. A fact the solve needs and the board lacks (a
//! channel `rds_on`, an off-state `i_dss`, the supply `v_oc`) skips that rule and is named in
//! the notes, never guessed.
//!
//! Case points: `firmware_absent` (every driver at its facet `reset` level) and `run` (a driven
//! gate may be either level). `ramping` rails, `supply_event` and `mating` states are not
//! enumerated here; the notes list them.

use cuprite_front::{Board, Failure, Inst, Port};
use regolith_num::Exact;
use regolith_units::UnitTable;

use crate::conduct::{Element, Groups, Kind, Levels, element, levels};
use crate::netlist::Pins;

/// The number and unit of `text` in `base` units, e.g. `200mA` in `A`.
fn quantity(text: &str, base: &str) -> Option<Exact> {
    let t = text.trim();
    let end = t
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '_'))
        .unwrap_or(t.len());
    let (number, symbol) = t.split_at(end);
    if number.is_empty() {
        return None;
    }
    let units = UnitTable::core().ok()?;
    let want = units.parse_unit(base).ok()?;
    let unit = units.parse_unit(symbol).ok().or_else(|| {
        // a kind suffix (`Vdc`) reads as the unit
        units.parse_unit(symbol.strip_suffix("dc")?).ok()
    })?;
    if unit.dim() != want.dim() {
        return None;
    }
    Exact::from_decimal(&number.replace('_', ""))
        .ok()?
        .checked_mul(unit.scale())
        .ok()
}

/// `lo..=hi` (or one value) in `base` units.
fn band(text: &str, base: &str) -> Option<(Exact, Exact)> {
    let flat: String = text.split_whitespace().collect();
    if let Some((lo, hi)) = flat.split_once("..=") {
        return Some((quantity(lo, base)?, quantity(hi, base)?));
    }
    let v = quantity(&flat, base)?;
    Some((v.clone(), v))
}

/// The value texts after each `key` of `flat` (a key may be a prefix such as `at_`).
fn values_of<'a>(flat: &'a str, key: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut rest = flat;
    while let Some(i) = rest.find(key) {
        let after = &rest[i + key.len()..];
        let Some(colon) = after.find(':') else {
            break;
        };
        let value = &after[colon + 1..];
        let end = value.find([',', '}', ']']).unwrap_or(value.len());
        out.push(&value[..end]);
        rest = &value[end..];
    }
    out
}

/// The hull of every `rds_on` temperature row of a channel, in ohm; a channel with no `switching`
/// row reads the `r` band of its switched `paths` row (7.3b `paths[i].r`, the ohmic band).
fn rds_on(el: &Element) -> Option<(Exact, Exact)> {
    let Some(switching) = el.facet.rows.get("switching") else {
        return band(el.r.as_deref()?, "ohm");
    };
    let flat: String = switching.split_whitespace().collect();
    let bands: Vec<(Exact, Exact)> = values_of(&flat, "at_")
        .into_iter()
        .filter_map(|v| band(v, "ohm"))
        .collect();
    let lo = bands.iter().map(|b| b.0.clone()).min()?;
    let hi = bands.iter().map(|b| b.1.clone()).max()?;
    Some((lo, hi))
}

/// The off-state drain leakage `i_dss` of a channel, in ampere.
fn i_dss(el: &Element) -> Option<(Exact, Exact)> {
    let flat: String = el.facet.rows.get("switching")?.split_whitespace().collect();
    band(values_of(&flat, "i_dss").first()?, "A")
}

/// The states (`closed`) a channel can be in at a case point; a channel closed by a user state
/// (a switch) is either. A pin with no group floats: either level.
fn states(el: &Element, pins: &Pins, groups: &Groups, rest: bool) -> Vec<bool> {
    if el.closers.is_empty() {
        return vec![false, true];
    }
    let (mut can_close, mut can_open) = (true, false);
    for pin in &el.closers {
        let l = groups
            .index(&el.part, pin)
            .map_or(Levels::both(), |i| levels(groups, pins, i, rest));
        let (close, open) = if el.p_channel {
            (l.low, l.high)
        } else {
            (l.high, l.low)
        };
        can_close &= close;
        can_open |= open;
    }
    let mut out = Vec::new();
    if can_open {
        out.push(false);
    }
    if can_close {
        out.push(true);
    }
    out
}

/// The channels in series from the load side `start`, to the rail or ground that ends them.
fn walk(
    groups: &Groups,
    mut at: usize,
    els: &[Element; 2],
    used: &mut [bool; 2],
) -> Option<(Vec<usize>, usize)> {
    let mut chain = Vec::new();
    loop {
        if groups.group(at).kind != Kind::Net {
            return Some((chain, at));
        }
        let mut hit = None;
        for (k, el) in els.iter().enumerate() {
            let ga = groups.index(&el.part, &el.a);
            let gb = groups.index(&el.part, &el.b);
            if used[k] || (ga != Some(at) && gb != Some(at)) {
                continue;
            }
            if hit.is_some() || ga == gb {
                return None;
            }
            hit = Some((k, if ga == Some(at) { gb? } else { ga? }));
        }
        let (k, next) = hit?;
        used[k] = true;
        chain.push(k);
        at = next;
    }
}

fn failure(inst: &Inst, what: &str) -> Failure {
    let args = [("inst", inst.name.as_str()), ("what", what)];
    Failure::user("C53816", &inst.at, &args)
}

fn show(x: &Exact) -> String {
    x.to_shortest_decimal().unwrap_or_else(|_| x.to_canonical())
}

/// Rules 2 and 3 for one instance; returns the notes for what was not read.
#[allow(clippy::too_many_lines)]
pub(crate) fn solve(
    inst: &Inst,
    port: &Port,
    board: &Board,
    parts: [&String; 2],
    pins: &Pins,
    groups: &Groups,
) -> Result<Vec<String>, Failure> {
    let field = |key: &str| {
        port.fields
            .iter()
            .find(|f| f.key == key)
            .map(|f| f.value.as_str())
    };
    let unread = |why: &str| Ok(vec![format!("one_shot_solve: {why}")]);
    let els = parts.map(|p| pins.parts.get(p).and_then(|r| element(p, &r.facet)));
    let [Some(fire), Some(arm)] = els else {
        return unread("no switched path");
    };
    let els = [fire, arm];
    let (Some(rb), Some(no_fire), Some(all_fire)) = (
        field("r_bridge").and_then(|t| band(t, "ohm")),
        field("i_no_fire").and_then(|t| quantity(t, "A")),
        field("i_all_fire").and_then(|t| quantity(t, "A")),
    ) else {
        return unread("port fields");
    };
    let (Some(ga), Some(gb)) = (
        groups.index(&port.name, "fire"),
        groups.index(&port.name, "rtn"),
    ) else {
        return unread("load roles not netted");
    };
    let mut used = [false; 2];
    let (Some((_, end_a)), Some((_, end_b))) = (
        walk(groups, ga, &els, &mut used),
        walk(groups, gb, &els, &mut used),
    ) else {
        return unread("topology");
    };
    if used != [true, true] {
        return unread("topology");
    }
    let rail = match (groups.group(end_a).kind, groups.group(end_b).kind) {
        (Kind::Rail, Kind::Ground) => end_a,
        (Kind::Ground, Kind::Rail) => end_b,
        _ => return unread("topology"),
    };
    let supply = groups.group(rail).members.first().and_then(|(p, _, _)| {
        let src = board.ports.iter().find(|q| q.name == *p)?;
        src.fields
            .iter()
            .find(|f| f.key == "v_oc")
            .and_then(|f| band(&f.value, "V"))
    });
    let [r0, r1] = [rds_on(&els[0]), rds_on(&els[1])];
    let named = |what: String| unread(&format!("{} ({what})", inst.name));
    let Some(v) = supply else {
        let feed = groups
            .group(rail)
            .members
            .first()
            .map_or_else(|| "no pin".to_owned(), |(p, pin, _)| format!("{p}.{pin}"));
        return named(format!(
            "no supply v_oc: the rail is fed by {feed}, which is no port with a v_oc band"
        ));
    };
    let (Some(r0), Some(r1)) = (r0, r1) else {
        let missing = if rds_on(&els[0]).is_none() {
            &els[0].part
        } else {
            &els[1].part
        };
        return named(format!(
            "no rds_on: part {missing} states no `switching` rds_on row and no `r` band on its switched `paths` row"
        ));
    };
    let r_lo = rb.0.checked_add(&r0.0).and_then(|x| x.checked_add(&r1.0));
    let r_hi = rb.1.checked_add(&r0.1).and_then(|x| x.checked_add(&r1.1));
    let (Ok(r_lo), Ok(r_hi)) = (r_lo, r_hi) else {
        return unread("arithmetic");
    };
    let mut notes = Vec::new();
    let mut run = [Vec::new(), Vec::new()];
    for (case, rest) in [("firmware_absent", true), ("run", false)] {
        let sf = states(&els[0], pins, groups, rest);
        let sa = states(&els[1], pins, groups, rest);
        for &f in &sf {
            for &a in &sa {
                if f && a {
                    let over = no_fire.checked_mul(&r_lo).is_ok_and(|limit| v.1 > limit);
                    if rest && over {
                        let what = format!(
                            "no_fire: load current {}V/{}ohm exceeds i_no_fire {}A in case {case} with no element held open",
                            show(&v.1),
                            show(&r_lo),
                            show(&no_fire)
                        );
                        return Err(failure(inst, &what));
                    }
                    continue;
                }
                let open: Vec<&Element> = [(&els[0], f), (&els[1], a)]
                    .into_iter()
                    .filter(|(_, closed)| !closed)
                    .map(|(el, _)| el)
                    .collect();
                let leaks: Vec<Exact> = open
                    .iter()
                    .filter_map(|el| i_dss(el).map(|b| b.1))
                    .collect();
                let Some(leak) = leaks.into_iter().min() else {
                    notes.push("one_shot_solve: i_dss".to_owned());
                    continue;
                };
                if leak > no_fire {
                    let what = format!(
                        "no_fire: load current {}A exceeds i_no_fire {}A in case {case} with {} open",
                        show(&leak),
                        show(&no_fire),
                        open[0].part
                    );
                    return Err(failure(inst, &what));
                }
            }
        }
        if !rest {
            run = [sf, sa];
        }
    }
    let both = run[0].contains(&true) && run[1].contains(&true);
    let short = all_fire.checked_mul(&r_hi).is_ok_and(|need| v.0 < need);
    if both && short {
        let what = format!(
            "under_fire: load current {}V/{}ohm is below i_all_fire {}A at the lowest supply",
            show(&v.0),
            show(&r_hi),
            show(&all_fire)
        );
        return Err(failure(inst, &what));
    }
    notes.sort();
    notes.dedup();
    Ok(notes)
}
