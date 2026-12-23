//! E3 reads the enable of a driver at the case points (cuprite 7.5, decision N14-L904).
//!
//! A driver is gated when its facet `logic` row states a `when` (`y: { fn: buf, of: [a], when:
//! { oe: low } }`): outside it the output is high impedance. Two drivers of a `push_pull` net
//! contend where both are enabled. The level of an enable pin is read from its net:
//!
//! - tied: the net is a rail (high) or a ground (low), the same at every case point;
//! - axis: an `axis` gangs `<net>.level`, one value per point;
//! - program: any other net, whose level only a program fixes.
//!
//! Decided here: tied and axis levels (an overlap at a point is `C50301 driver_contention`) and
//! the `firmware_absent` level of a program net, which its pull and the facet `reset` of its
//! members give (an overlap there is `C50301`, a net with no such level is `unproved:
//! missing_fact <net>.level(firmware_absent)`). A possible overlap that needs a program net
//! at either level is `unproved: program_select(<net>)`, or, where an axis or an
//! `arbitrated_by` names the party, the name `join:E3_program_select` (the program proves it).
//! Not read: an enable that is a state of the part, not a pin; the overlap at the instant a
//! program switches the enables (v1).

use std::collections::BTreeMap;

use cuprite_front::{Board, Failure, Member, Net};

use crate::contention::{Role, attrs, role};
use crate::netlist::Pins;

/// The name `cup check` prints when the program or an arbiter owns the select (lithos 2.4.3).
pub(crate) const JOIN: &str = "join:E3_program_select";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Level {
    Low,
    High,
}

impl Level {
    fn word(w: &str) -> Option<Self> {
        match w {
            "low" => Some(Self::Low),
            "high" => Some(Self::High),
            _ => None,
        }
    }
}

/// Where a pin sits.
enum Home {
    Rail,
    Ground,
    Net,
    /// On no net.
    Open,
}

/// The net `part.pin` is on, and what kind of node it is.
fn home(board: &Board, part: &str, pin: &str) -> (String, Home) {
    let on = |m: &Member| m.part == part && m.pin == pin;
    if let Some(r) = board.rails.iter().find(|r| r.pins().any(on)) {
        return (r.name.clone(), Home::Rail);
    }
    if let Some(r) = board
        .refs
        .iter()
        .find(|r| r.kind == "ground" && r.members.iter().any(on))
    {
        return (r.name.clone(), Home::Ground);
    }
    match board.nets.iter().find(|n| n.members.iter().any(on)) {
        Some(n) => (n.name.clone(), Home::Net),
        None => (format!("{part}.{pin}"), Home::Open),
    }
}

/// The enables of a gated driver: each enable net and the level that enables the output.
fn gate_of(m: &Member, board: &Board, pins: &Pins) -> Vec<(String, Level)> {
    let Ok((part, pin)) = pins.physical(m) else {
        return Vec::new();
    };
    let Some(row) = pins.parts.get(&part).and_then(|p| p.facet.logic.get(&pin)) else {
        return Vec::new();
    };
    row.when
        .iter()
        .filter_map(|(k, v)| Some((home(board, &m.part, k).0, Level::word(v)?)))
        .collect()
}

/// A gated driver: its facet `logic` row states a `when` of pins at `low` or `high`.
pub(crate) fn is_gated(m: &Member, pins: &Pins) -> bool {
    let Ok((part, pin)) = pins.physical(m) else {
        return false;
    };
    pins.parts
        .get(&part)
        .and_then(|p| p.facet.logic.get(&pin))
        .is_some_and(|row| {
            !row.when.is_empty() && row.when.iter().all(|(_, v)| Level::word(v).is_some())
        })
}

/// What fixes the level of one enable net.
enum Fix {
    Tied(Level),
    /// The axis (index) and the gang (index) that set it.
    Axis(usize, usize),
    Program,
}

fn fix_of(board: &Board, name: &str, home: &Home) -> Fix {
    match home {
        Home::Rail => Fix::Tied(Level::High),
        Home::Ground => Fix::Tied(Level::Low),
        Home::Open => Fix::Program,
        Home::Net => {
            let entry = format!("{name}.level");
            board
                .axes
                .iter()
                .enumerate()
                .find_map(|(a, axis)| {
                    let g = axis.gangs.iter().position(|g| g.entry == entry)?;
                    Some(Fix::Axis(a, g))
                })
                .unwrap_or(Fix::Program)
        }
    }
}

/// The level a resistor member of a net pulls to: its far pin is on a rail or a ground.
fn resistor_pull(m: &Member, board: &Board, pins: &Pins) -> Option<Level> {
    if pins.parts.get(&m.part)?.facet.class != "resistor" {
        return None;
    }
    let far = if m.pin == "p1" { "p2" } else { "p1" };
    match home(board, &m.part, far).1 {
        Home::Rail => Some(Level::High),
        Home::Ground => Some(Level::Low),
        _ => None,
    }
}

/// The level `net` rests at with no program: its pulls and the `reset` of its members. `None`
/// when none is stated or two differ.
fn rest_level(net: &Net, board: &Board, pins: &Pins) -> Option<Level> {
    let mut seen: Vec<Level> = Vec::new();
    for m in &net.members {
        let (_, reset) = attrs(m, pins);
        let level = match (m.pull.as_deref(), reset) {
            (Some("up"), _) | (None, "high" | "pull_up") => Some(Level::High),
            (Some("down"), _) | (None, "low" | "pull_down") => Some(Level::Low),
            _ => resistor_pull(m, board, pins),
        };
        seen.extend(level);
    }
    let first = *seen.first()?;
    seen.iter().all(|l| *l == first).then_some(first)
}

/// A driver of a net, its enables (empty when it is not gated) and whether it is gated.
type Driver<'a> = (&'a Member, Vec<(String, Level)>, bool);

/// What a pair of drivers does to a net.
enum Pair {
    Disjoint,
    /// Both enabled at a case point the board states, or at rest before any program: refuse.
    Contend(String),
    /// Both enabled if a program sets the level; the net named, `named` when an axis names the party.
    Possible {
        net: String,
        named: bool,
    },
    /// Both could be enabled at rest: the level of this net is not stated.
    Floating(String),
}

/// The enable conditions of two drivers, merged; `None` when one net is needed at both levels.
fn merge(a: &[(String, Level)], b: &[(String, Level)]) -> Option<Vec<(String, Level)>> {
    let mut all: Vec<(String, Level)> = Vec::new();
    for (net, need) in a.iter().chain(b) {
        match all.iter().find(|(n, _)| n == net) {
            Some((_, have)) if have != need => return None,
            Some(_) => {}
            None => all.push((net.clone(), *need)),
        }
    }
    Some(all)
}

/// The axis points at which every ganged net holds its needed level, per axis; `None` if some
/// axis has no such point, else the first axis and point of each (the case that contends).
fn axis_points(board: &Board, needs: &BTreeMap<usize, Vec<(usize, Level)>>) -> Option<String> {
    let mut at = Vec::new();
    for (a, gangs) in needs {
        let axis = &board.axes[*a];
        let point = (0..axis.points.len()).find(|p| {
            gangs.iter().all(|(g, need)| {
                axis.gangs[*g].values.get(*p).and_then(|v| Level::word(v)) == Some(*need)
            })
        })?;
        at.push(format!("{}.{}", axis.name, axis.points[point]));
    }
    Some(at.join(", "))
}

/// Two drivers of `net`, `a` and `b`, each with its enables.
fn judge(
    net: &Net,
    a: &[(String, Level)],
    b: &[(String, Level)],
    board: &Board,
    pins: &Pins,
) -> Pair {
    let Some(all) = merge(a, b) else {
        return Pair::Disjoint;
    };
    let mut axes: BTreeMap<usize, Vec<(usize, Level)>> = BTreeMap::new();
    let mut open: Vec<(String, Level)> = Vec::new();
    let mut program = Vec::new();
    for (name, need) in &all {
        let place = board
            .nets
            .iter()
            .find(|n| &n.name == name)
            .map_or_else(|| tied_home(board, name), |_| Home::Net);
        match fix_of(board, name, &place) {
            Fix::Tied(level) if level != *need => return Pair::Disjoint,
            Fix::Tied(_) => {}
            Fix::Axis(x, g) => {
                axes.entry(x).or_default().push((g, *need));
                open.push((name.clone(), *need));
            }
            Fix::Program => {
                program.push(name.clone());
                open.push((name.clone(), *need));
            }
        }
    }
    let Some(points) = axis_points(board, &axes) else {
        return Pair::Disjoint;
    };
    if open.is_empty() {
        return Pair::Contend("with every enable tied at its enabling level".to_owned());
    }
    if program.is_empty() {
        return Pair::Contend(format!("at case point {points}"));
    }
    match at_rest(net, &open, board, pins) {
        Rest::Overlap => Pair::Contend("in firmware_absent".to_owned()),
        Rest::Floating(n) => Pair::Floating(n),
        Rest::Apart => Pair::Possible {
            net: program[0].clone(),
            named: !axes.is_empty(),
        },
    }
}

/// The home of an enable net that is no hand-written net: a rail or a ground by its name.
fn tied_home(board: &Board, name: &str) -> Home {
    if board.rails.iter().any(|r| r.name == name) {
        Home::Rail
    } else if board
        .refs
        .iter()
        .any(|r| r.kind == "ground" && r.name == name)
    {
        Home::Ground
    } else {
        Home::Open
    }
}

enum Rest {
    /// Every open enable rests at its enabling level.
    Overlap,
    /// One rests at the other level: the drivers are not enabled together at rest.
    Apart,
    /// No level is stated for this net, and none rests at the other level.
    Floating(String),
}

/// The `firmware_absent` case of the enables `open` of a pair of drivers on `net`.
fn at_rest(_net: &Net, open: &[(String, Level)], board: &Board, pins: &Pins) -> Rest {
    let mut floating = None;
    for (name, need) in open {
        let level = board
            .nets
            .iter()
            .find(|n| &n.name == name)
            .and_then(|n| rest_level(n, board, pins));
        match level {
            Some(l) if l != *need => return Rest::Apart,
            Some(_) => {}
            None => floating = floating.or_else(|| Some(name.clone())),
        }
    }
    floating.map_or(Rest::Overlap, Rest::Floating)
}

/// `C50301` at the second driver `b` of `net`.
fn contention(net: &Net, a: &Member, b: &Member, when: &str) -> Failure {
    let why = format!(
        "drivers `{}.{}` and `{}.{}` on net `{}` are enabled together {when} and the net states no `arbitrated_by`",
        a.part, a.pin, b.part, b.pin, net.name
    );
    Failure::user("C50301", &b.at, &[("cause", why.as_str())])
}

/// The unproved facts of E3 on the enables of `board`; names `join:E3_program_select` in
/// `board.skipped` where a party owns the select.
///
/// # Errors
/// `C50301 driver_contention` for the first net, in source order, whose drivers are enabled
/// together at a case point the board states or in `firmware_absent`, with no `arbitrated_by`.
pub(crate) fn check_enables(board: &mut Board, pins: &Pins) -> Result<Vec<String>, Failure> {
    let mut facts: Vec<String> = Vec::new();
    let mut join = false;
    for net in board.nets.iter().filter(|n| n.ty == "push_pull") {
        let drivers: Vec<Driver<'_>> = net
            .members
            .iter()
            .filter_map(|m| match role(&net.ty, m, pins) {
                Role::Driver => Some((m, Vec::new(), false)),
                Role::Gated => Some((m, gate_of(m, board, pins), true)),
                _ => None,
            })
            .collect();
        for (i, (a, ga, gated_a)) in drivers.iter().enumerate() {
            for (b, gb, gated_b) in &drivers[i + 1..] {
                if !(*gated_a || *gated_b) {
                    continue;
                }
                match judge(net, ga, gb, board, pins) {
                    Pair::Disjoint => {}
                    Pair::Contend(_) if net.arbitrated_by.is_some() => join = true,
                    Pair::Contend(when) => return Err(contention(net, a, b, &when)),
                    Pair::Possible { net: n, named } => {
                        if named || net.arbitrated_by.is_some() {
                            join = true;
                        } else {
                            push(&mut facts, format!("unproved: program_select({n})"));
                        }
                    }
                    Pair::Floating(n) => {
                        push(
                            &mut facts,
                            format!("unproved: missing_fact {n}.level(firmware_absent)"),
                        );
                    }
                }
            }
        }
    }
    if join {
        board.skipped.push(JOIN.to_owned());
    }
    Ok(facts)
}

fn push(all: &mut Vec<String>, fact: String) {
    if !all.contains(&fact) {
        all.push(fact);
    }
}
