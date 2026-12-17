//! The supply budget of the pulls of an open-drain net (cuprite 7.5 E3, decision N14-C179).
//!
//! With the net held at 0 V by a driver, each resistor pull draws at most `v_rail_max / r_min`
//! from its rail (the high end of the `v_oc` of the ports that feed it over the low end of the
//! written band). The draws on one rail are summed and must not exceed the `i` allowance of the
//! weakest port that feeds the rail. This reads the pulls alone; the whole rail load stays with
//! the power budget (7.11). A fact that is not declared (a pull with no written resistance, a
//! rail no port feeds, a port with no `i`) makes the budget not computable
//! (`Budget::Unknown`), never a pass. All arithmetic is exact.

use cuprite_front::{Board, Member, Net};
use regolith_num::Exact;

use crate::netlist::Pins;
use crate::pull_limits::{amps, label, rail_of, rail_vmax, resistance};
use crate::transfer::band;

/// The verdict on the supply budget of one net.
pub(crate) enum Budget {
    /// Every rail can source what its pulls draw.
    Held,
    /// A rail cannot; the text is the refusal cause.
    Over(String),
    /// A fact the budget needs is not declared; the text names it.
    Unknown(String),
}

/// The weakest `i` allowance of the ports that feed `rail`, with the feeding pin it is from.
fn allowance(rail: &cuprite_front::Rail, board: &Board) -> Result<(Exact, String), String> {
    let mut weakest: Option<(Exact, String)> = None;
    for feed in rail.feeds() {
        let port = board.ports.iter().find(|p| p.name == feed.part);
        let Some(i) = port.and_then(|p| p.fields.iter().find(|f| f.key == "i")) else {
            return Err(format!(
                "rail `{}` is fed by `{}`, which declares no port `i` allowance",
                rail.name,
                label(feed)
            ));
        };
        let Some(b) = band(&i.value, "A") else {
            return Err(format!(
                "`i: {}` of `{}` is not a current",
                i.value, feed.part
            ));
        };
        if weakest.as_ref().is_none_or(|(w, _)| b.hi < *w) {
            weakest = Some((b.hi, feed.part.clone()));
        }
    }
    weakest.ok_or_else(|| format!("rail `{}` has no feed", rail.name))
}

/// The supply-budget verdict on `net` over its `pulls`.
pub(crate) fn supply_budget(net: &Net, pulls: &[&Member], board: &Board, pins: &Pins) -> Budget {
    let mut per_rail: Vec<(&cuprite_front::Rail, Exact)> = Vec::new();
    for m in pulls {
        let drawn = rail_of(m, board).and_then(|rail| {
            let r = resistance(m, pins)?;
            let v = rail_vmax(m, board)?;
            let i = v
                .checked_div(&r.lo)
                .map_err(|e| format!("the pull current overflows ({e})"))?;
            Ok((rail, i))
        });
        let (rail, i) = match drawn {
            Ok(x) => x,
            Err(why) => return Budget::Unknown(why),
        };
        match per_rail.iter_mut().find(|(r, _)| r.name == rail.name) {
            Some((_, total)) => match total.checked_add(&i) {
                Ok(t) => *total = t,
                Err(e) => return Budget::Unknown(format!("the pull current sum overflows ({e})")),
            },
            None => per_rail.push((rail, i)),
        }
    }
    for (rail, total) in &per_rail {
        let (limit, port) = match allowance(rail, board) {
            Ok(l) => l,
            Err(why) => return Budget::Unknown(why),
        };
        if *total > limit {
            return Budget::Over(format!(
                "open-drain net `{}`: its pulls can draw {} from rail `{}` at the lowest resistance and the highest rail voltage, more than the {} `i` allowance of port `{port}` (note pull_supply_budget)",
                net.name,
                amps(total),
                rail.name,
                amps(&limit)
            ));
        }
    }
    Budget::Held
}
