//! E3 on a net's declared type (cuprite 7.3 `net`, decisions N14-C62 and N14-C80):
//! `C50303 net_type_mismatch`. A net declared `open_drain` owes no push-pull driver and a net
//! declared `push_pull` owes at least one. Read: the drivers on the net and those reached along
//! series paths (an ohmic row), and through a level-shifting FET (its gate on a rail or a
//! ground), which passes only the low level, so a push-pull driver behind it is open-drain on
//! the far side. A peripheral `i2c` function drives open-drain whatever its facet row says.
//! Not read: connectors and unmated ports, other peripheral functions, `open_source` drivers.

use std::collections::BTreeSet;

use cuprite_front::{Board, Failure, Member, Net};

use crate::conduct::{Groups, Kind, element, neighbours};
use crate::contention::attrs;
use crate::netlist::Pins;

/// How a driver pulls the net.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Model {
    PushPull,
    OpenDrain,
}

/// The drivers found for one net: `(part.pin, model)` in the order reached.
type Found = Vec<(String, Model)>;

/// The output model of member `m`, when it is a driver this check reads.
fn model_of(m: &Member, pins: &Pins) -> Option<Model> {
    let (drive, _) = attrs(m, pins);
    match m.function.as_deref() {
        // a stated output with no `drive` row is a missing fact, left to the pull-path check
        Some("gpio.out") => stated(drive),
        Some("gpio.od") => Some(Model::OpenDrain),
        Some(f) if f.starts_with("i2c") => Some(Model::OpenDrain),
        Some(_) => None,
        None => stated(drive),
    }
}

/// The model a facet `drive` row states, none when it states push-pull or open-drain by no row.
fn stated(drive: &str) -> Option<Model> {
    match drive {
        "push_pull" => Some(Model::PushPull),
        "open_drain" => Some(Model::OpenDrain),
        _ => None,
    }
}

/// The group across a level-shifting FET from `part.pin`, when `part` is one.
fn across_fet(g: &Groups, pins: &Pins, part: &str, pin: &str) -> Option<usize> {
    let facet = &pins.parts.get(part)?.facet;
    if facet.class != "fet" {
        return None;
    }
    let el = element(part, facet)?;
    let other = if el.a == pin {
        &el.b
    } else if el.b == pin {
        &el.a
    } else {
        return None;
    };
    let on_supply = el.closers.iter().all(|c| {
        g.index(part, c)
            .is_some_and(|i| g.group(i).kind != Kind::Net)
    });
    if on_supply && !el.closers.is_empty() {
        g.index(part, other)
    } else {
        None
    }
}

/// The groups one step from `part.pin`, each with whether it sits behind a level shifter.
fn steps(g: &Groups, pins: &Pins, part: &str, pin: &str) -> Vec<(usize, bool)> {
    let series = neighbours(g, pins, part, pin)
        .into_iter()
        .filter(|&i| g.group(i).kind == Kind::Net)
        .map(|i| (i, false));
    let shifted = across_fet(g, pins, part, pin).map(|i| (i, true));
    series.chain(shifted).collect()
}

/// The drivers that reach group `start`.
fn reach(board: &Board, g: &Groups, pins: &Pins, start: usize) -> Found {
    let mut found = Found::new();
    let mut seen = BTreeSet::new();
    let mut todo = vec![(start, false)];
    while let Some((i, shifted)) = todo.pop() {
        let Some(net) = board.nets.get(i) else {
            continue;
        };
        if !seen.insert((i, shifted)) {
            continue;
        }
        for m in &net.members {
            let label = format!("{}.{}", m.part, m.pin);
            match model_of(m, pins) {
                Some(Model::PushPull) if !shifted => found.push((label, Model::PushPull)),
                // an open-drain driver on another net across a resistor is a pull node, not a
                // driver of this one
                Some(Model::OpenDrain) if i == start || shifted => {
                    found.push((label, Model::OpenDrain));
                }
                Some(Model::PushPull) => found.push((label, Model::OpenDrain)),
                _ => {}
            }
            let next = steps(g, pins, &m.part, &m.pin);
            todo.extend(next.into_iter().map(|(n, s)| (n, s || shifted)));
        }
    }
    found
}

/// The names of the drivers of `found` with `model`, in the order reached.
fn named(found: &Found, model: Model) -> String {
    let list: Vec<&str> = found
        .iter()
        .filter(|(_, m)| *m == model)
        .map(|(p, _)| p.as_str())
        .collect();
    list.join(", ")
}

/// `C50303` at the name of `net`.
fn mismatch(net: &Net, pins: &str, model: &str, suggested: &str) -> Failure {
    let args = [
        ("net", net.name.as_str()),
        ("type", net.ty.as_str()),
        ("pins", pins),
        ("model", model),
        ("suggested", suggested),
    ];
    Failure::user("C50303", &net.name_at, &args)
}

/// The refusal of `net` given the drivers that reach it, none when the type fits.
fn judge(net: &Net, found: &Found) -> Option<Failure> {
    let push = named(found, Model::PushPull);
    let open = named(found, Model::OpenDrain);
    match net.ty.as_str() {
        "open_drain" if !push.is_empty() => Some(mismatch(net, &push, "push_pull", "push_pull")),
        "push_pull" if push.is_empty() && !open.is_empty() => {
            Some(mismatch(net, &open, "open_drain", "open_drain"))
        }
        _ => None,
    }
}

/// E3 on the declared type of every hand-written net of `board`.
///
/// # Errors
/// `C50303 net_type_mismatch` for the first net, in source order, whose drivers do not fit.
pub(crate) fn check_net_types(board: &Board, pins: &Pins) -> Result<(), Failure> {
    let g = Groups::new(board);
    for (i, net) in board.nets.iter().enumerate() {
        if let Some(refusal) = judge(net, &reach(board, &g, pins, i)) {
            return Err(refusal);
        }
    }
    Ok(())
}
