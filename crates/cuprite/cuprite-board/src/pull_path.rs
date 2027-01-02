//! E3 `C50302 pull_path_count`, the zero case (cuprite 7.5 E3, decisions N14-C168, N14-L911,
//! N14-L923): an `open_drain` net of two pins or more on which no member is a pull; a net of one
//! pin has no reader and owes none.
//!
//! The rest level of the net is the level its drivers cannot make: a `drive: open_drain` driver
//! (or a closed switch contact to a ground) pulls low, so the net rests high and the pull goes to
//! a `rail`; a `drive: open_source` driver (or a closed contact to a rail) pulls high, so the net
//! rests low and the pull goes to a `ground`. Drivers of both directions are `C50301
//! driver_contention`; a driver whose direction is not stated is `unproved: missing_fact
//! <part>.<pin>.drive`. An internal pull counts only in the direction of the rest level.
//!
//! A pull path is read from four sources: a member that is a resistor part (the external
//! pull; its far end is not followed), a member stated `as gpio.in_pu`, a member with a
//! `pull(..)` suffix, and a facet pin whose `reset` state is `pull_up` or `pull_down` when
//! the member states no function (the pull is present in the reset state). A member stating a
//! function replaces the reset state, so `as gpio.in` pulls nothing.
//!
//! Several pulls are legal (7.5 E3, decisions N14-C176, N14-C179): the number is no limit. Three
//! limits of the pulls in parallel are computed from declared facts: the sink limit of each driver
//! (`pull_limits`), the supply budget of each rail against the `i` allowance of its weakest port
//! (`pull_budget`), and the rise time against the `rise_time_max` of a bus controller on the net
//! (`pull_rise`, refused `C51002`). A net with two pulls or more whose limit is not computable is
//! refused by name (note `pull_sink_limit`, `pull_supply_budget` or `pull_rise_time`); a single
//! pull names the limit unchecked. Named unchecked in `board.skipped`, once per board:
//! `pull_rise_time` (no member of the net states a bus limit, or one pull and a missing fact),
//! `pull_supply_budget` (one pull, no allowance), `pull_sink_limit` (one pull, no `iol`).
//!
//! Not read: the case axis (the net is read once, the case is named `any`), a series path to a
//! pull, and a net with a member that is a port role or a connector position (the pull may be
//! on the mated board): such a net is named `pull_path` in `board.skipped`, never refused, and
//! the pulls on the mated board are not added to the limits above.

use cuprite_front::{Board, Failure, Member, Net, OPEN_SOURCE};

use crate::erc::Erc;
use crate::netlist::Pins;
use crate::pull_budget::{Budget, supply_budget};
use crate::pull_limits::{Sink, rail_of, sink_limit};
use crate::pull_rise::{Rise, rise_time};

/// The level an `open_drain` net rests at: the level its drivers cannot make (decision N14-L911).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rest {
    /// Low-pulling drivers: the pull goes to a `rail`.
    High,
    /// High-pulling drivers: the pull goes to a `ground`.
    Low,
}

impl Rest {
    fn word(self) -> &'static str {
        match self {
            Rest::High => "high",
            Rest::Low => "low",
        }
    }

    /// What the pull goes to.
    fn reference(self) -> &'static str {
        match self {
            Rest::High => "rail",
            Rest::Low => "ground",
        }
    }
}

/// The rest level of a net with `low` pulling and `high` pulling drivers; `None` when both
/// directions are present (contention). No known driver rests high, as before the direction rule.
fn rest_level(low: bool, high: bool) -> Option<Rest> {
    match (low, high) {
        (true, true) => None,
        (false, true) => Some(Rest::Low),
        _ => Some(Rest::High),
    }
}

/// What the far pin of a resistor is on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Far {
    Rail,
    Ground,
    /// Any other net, or none.
    Net,
}

/// A resistor is a pull only when its far pin is on the reference of the rest level.
fn resistor_counts(rest: Rest, far: Far) -> bool {
    matches!(
        (rest, far),
        (Rest::High, Far::Rail) | (Rest::Low, Far::Ground)
    )
}

/// An internal pull in the direction of `rest`: a `pull(..)` suffix, else a stated function
/// (`gpio.in_pu`, `gpio.in_pd`), else, with no function stated, the `reset` state of the pin.
fn internal_counts(rest: Rest, function: Option<&str>, pull: Option<&str>, at_reset: &str) -> bool {
    let (suffix, row, state) = match rest {
        Rest::High => ("up", "gpio.in_pu", "pull_up"),
        Rest::Low => ("down", "gpio.in_pd", "pull_down"),
    };
    match (pull, function) {
        (Some(p), _) => p == suffix,
        (None, Some(f)) => f == row,
        (None, None) => at_reset == state,
    }
}

/// The far kind of resistor `m`, and the name of what its far pin is on.
fn far_of(m: &Member, board: &Board) -> (Far, String) {
    if let Ok(rail) = rail_of(m, board) {
        return (Far::Rail, rail.name.clone());
    }
    let far = if m.pin == "p1" { "p2" } else { "p1" };
    let on = |p: &Member| p.part == m.part && p.pin == far;
    if let Some(g) = board
        .refs
        .iter()
        .find(|r| r.kind == "ground" && r.members.iter().any(on))
    {
        return (Far::Ground, g.name.clone());
    }
    let at = net_of(board, &m.part, far).unwrap_or_else(|| "no net".to_owned());
    (Far::Net, at)
}

/// The drivers of a net by direction.
#[derive(Default)]
struct Drivers<'a> {
    low: Vec<&'a Member>,
    high: Vec<&'a Member>,
    /// `part.pin` of a driver whose direction is not stated.
    unknown: Vec<String>,
}

/// The direction of each driver member of `net`: `drive: open_drain` and a closed contact to a
/// ground pull low, `drive: open_source` and a closed contact to a rail pull high; an output
/// (`gpio.out`, `gpio.od`) with no `drive`, or a contact on neither, is unknown.
fn drivers<'a>(net: &'a Net, board: &Board, pins: &Pins) -> Drivers<'a> {
    let mut d = Drivers::default();
    for m in &net.members {
        let Ok((part, pin)) = pins.physical(m) else {
            continue;
        };
        let Some(r) = pins.parts.get(&part) else {
            continue;
        };
        if r.facet.class == "switch" {
            let far = if pin == "p1" { "p2" } else { "p1" };
            let on = |p: &Member| p.part == part && p.pin == far;
            if board
                .refs
                .iter()
                .any(|g| g.kind == "ground" && g.members.iter().any(on))
            {
                d.low.push(m);
            } else if board.rails.iter().any(|x| x.pins().any(on)) {
                d.high.push(m);
            } else {
                d.unknown.push(format!("{part}.{pin}"));
            }
            continue;
        }
        let drive = r.facet.pin_attrs.get(&pin).map_or("", |a| a.drive.as_str());
        match drive {
            "open_drain" => d.low.push(m),
            OPEN_SOURCE => d.high.push(m),
            "" if matches!(m.function.as_deref(), Some("gpio.out" | "gpio.od")) => {
                d.unknown.push(format!("{part}.{pin}"));
            }
            _ => {}
        }
    }
    d
}

/// `C50301` for a net whose drivers pull in both directions, at the first driver of the
/// direction opposite to the first driver in source order.
fn contention(net: &Net, d: &Drivers) -> Option<Failure> {
    let (Some(lo), Some(hi)) = (d.low.first(), d.high.first()) else {
        return None;
    };
    let low_first = net
        .members
        .iter()
        .position(|m| std::ptr::eq(m, *lo))
        .le(&net.members.iter().position(|m| std::ptr::eq(m, *hi)));
    let (first, second, what) = if low_first {
        (lo, hi, "pulls low and")
    } else {
        (hi, lo, "pulls high and")
    };
    let other = if low_first { "pulls high" } else { "pulls low" };
    let cause = format!(
        "open-drain net `{}` has drivers of both directions: `{}.{}` {what} `{}.{}` {other}; an open_drain driver and an open_source driver cannot share one net",
        net.name, first.part, first.pin, second.part, second.pin
    );
    Some(Failure::user("C50301", &second.at, &[("cause", &cause)]))
}

/// What `m` is to the pull count of its net.
#[derive(PartialEq, Eq)]
enum Pull {
    /// A pull path.
    Is,
    /// Not a pull.
    Not,
    /// The far side is another board's.
    Mated,
    /// The part is not read.
    PartUnread,
}

/// The far-side cause of `m`, when it has one.
fn far_side_of(m: &Member, board: &Board, pins: &Pins) -> Option<Pull> {
    let port = board.ports.iter().any(|p| p.name == m.part);
    far_side(
        port,
        pins.parts.get(&m.part).map(|r| r.facet.class.as_str()),
    )
}

/// A read part's own pull at `rest`: a resistor whose far end is on the reference of the rest
/// level (a resistor to the other reference or a signal net is no pull, decisions N14-L595,
/// N14-L799 item 6, N14-L911), or an internal pull in that direction, stated or present.
fn own_pull(m: &Member, r: &crate::netlist::Resolved, board: &Board, rest: Rest) -> Pull {
    let counts = if r.facet.class == "resistor" {
        resistor_counts(rest, far_of(m, board).0)
    } else {
        let at_reset = r
            .facet
            .pin_attrs
            .get(&m.pin)
            .map_or("", |a| a.reset.as_str());
        internal_counts(rest, m.function.as_deref(), m.pull.as_deref(), at_reset)
    };
    if counts { Pull::Is } else { Pull::Not }
}

/// `m` as a pull: its far side, else its own pull.
fn pull_of(m: &Member, board: &Board, pins: &Pins, rest: Rest) -> Pull {
    match (far_side_of(m, board, pins), pins.parts.get(&m.part)) {
        (Some(cause), _) => cause,
        (None, Some(r)) => own_pull(m, r, board, rest),
        (None, None) => Pull::PartUnread,
    }
}

/// `C50302` at the name of `net` with `cause` as its message.
fn refusal(net: &Net, cause: &str) -> Failure {
    Failure::user("C50302", &net.name_at, &[("cause", cause)])
}

/// The net (or ground reference) that holds `part.pin`, by name.
fn net_of(board: &Board, part: &str, pin: &str) -> Option<String> {
    let on = |m: &Member| m.part == part && m.pin == pin;
    let net = board
        .nets
        .iter()
        .find(|n| n.members.iter().any(on))
        .map(|n| n.name.clone());
    net.or_else(|| {
        board
            .refs
            .iter()
            .find(|r| r.members.iter().any(on))
            .map(|r| r.name.clone())
    })
}

/// The far-side member of `net_name` (a port role, connector or cable position, or a part not
/// read), as the connector to name in the declaration to add.
fn far_side_member(net_name: &str, board: &Board, pins: &Pins) -> Option<String> {
    let net = board.nets.iter().find(|n| n.name == net_name)?;
    net.members
        .iter()
        .find(|m| far_side_of(m, board, pins).is_some())
        .map(|m| pins.physical(m).map_or_else(|_| m.part.clone(), |(p, _)| p))
}

/// The resistors of `net` that are no pull, one clause each: the far end is on the wrong
/// reference or on no reference. A far end on a net with a far-side member adds the lines that
/// declare the supply (decision N14-L923 item 6).
fn off_reference(net: &Net, rest: Rest, board: &Board, pins: &Pins) -> Vec<String> {
    let is_resistor = |m: &&Member| {
        pins.parts
            .get(&m.part)
            .is_some_and(|r| r.facet.class == "resistor")
    };
    net.members
        .iter()
        .filter(is_resistor)
        .filter_map(|m| {
            let (far, at) = far_of(m, board);
            if resistor_counts(rest, far) {
                return None;
            }
            let why = match (rest, far) {
                (Rest::High, Far::Ground) => format!("its far end `{at}` is a ground, not a rail"),
                (Rest::Low, Far::Rail) => format!("its far end `{at}` is a rail, not a ground"),
                _ => format!("its far end `{at}` is not a {}", rest.reference()),
            };
            let mut clause = format!("resistor `{}` is no pull: {why}", m.part);
            let connector = far_side_member(&at, board, pins).filter(|_| far == Far::Net);
            if let Some(connector) = connector {
                clause = format!(
                    "{clause}; if `{at}` carries a supply that enters by `{connector}`, declare it: `port <NAME>: <Proto> on {connector} {{ .. }}` and `rail {at} from <NAME>.<ROLE> {{ .. }}`"
                );
            }
            Some(clause)
        })
        .collect()
}

/// The members of `net` with an internal pull in the opposite direction to the rest level.
fn wrong_internal(net: &Net, rest: Rest, pins: &Pins) -> Vec<String> {
    let other = match rest {
        Rest::High => Rest::Low,
        Rest::Low => Rest::High,
    };
    net.members
        .iter()
        .filter_map(|m| {
            let r = pins.parts.get(&m.part)?;
            if r.facet.class == "resistor" {
                return None;
            }
            let at_reset = r
                .facet
                .pin_attrs
                .get(&m.pin)
                .map_or("", |a| a.reset.as_str());
            let f = m.function.as_deref();
            let p = m.pull.as_deref();
            (!internal_counts(rest, f, p, at_reset) && internal_counts(other, f, p, at_reset)).then(
                || {
                    format!(
                        "`{}.{}` has an internal pull {}, which is no pull for a net that rests {}",
                        m.part,
                        m.pin,
                        if rest == Rest::High { "down" } else { "up" },
                        rest.word()
                    )
                },
            )
        })
        .collect()
}

/// The cause of the zero case.
fn none_cause(net: &Net, rest: Rest, board: &Board, pins: &Pins) -> String {
    let mut cause = format!(
        "open-drain net `{}` has no pull path in case `any` (the net rests {}). Add one resistor from the net to a {}.",
        net.name,
        rest.word(),
        rest.reference()
    );
    for why in off_reference(net, rest, board, pins)
        .into_iter()
        .chain(wrong_internal(net, rest, pins))
    {
        cause.push_str(" (");
        cause.push_str(&why);
        cause.push(')');
    }
    cause
}

/// The cause of a net with several pulls whose combined limit cannot be computed.
fn unknown_cause(net: &Net, pulls: &[&Member], note: &str, why: &str) -> String {
    let at: Vec<String> = pulls
        .iter()
        .map(|m| format!("{}.{}", m.part, m.pin))
        .collect();
    format!(
        "open-drain net `{}` has {} pull paths ({}) and their combined resistance limit is not computable: {why} (note {note}); state the missing fact or keep one pull",
        net.name,
        pulls.len(),
        at.join(", ")
    )
}

/// What the check names unchecked, once each per board.
#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // one flag per unchecked name; a set of names
struct Unchecked {
    /// A net with a pull passes with no rise-time bound.
    rise_time: bool,
    /// The same for a declared supply-current budget.
    supply_budget: bool,
    /// A single pull whose sink limit is not computable.
    sink_limit: bool,
    /// A net whose far side is not on this board.
    pull_path: bool,
    /// A member whose part is not read.
    part_unread: bool,
    /// The source limit of an `open_source` driver, rest low: no limit of the pulls is read.
    source_limit: bool,
}

impl Unchecked {
    fn names(self) -> impl Iterator<Item = &'static str> {
        [
            (self.rise_time, "pull_rise_time"),
            (self.supply_budget, "pull_supply_budget"),
            (self.sink_limit, "pull_sink_limit"),
            (self.pull_path, "pull_path"),
            (self.part_unread, "pull_part_unread"),
            (self.source_limit, "pull_source_limit"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
    }
}

/// E3 pull paths over every net of `board`, the nets a `bus` derives included (decision
/// N14-L799 item 3), of type `open_drain`: at least one pull, and the sink limit of the pulls
/// in parallel (decisions N14-C168, N14-C176). Names in `board.skipped` what it did not read.
///
/// # Errors
/// `C50302 pull_path_count` for the first open-drain net, in source order, that has no pull path,
/// whose pulls exceed the sink ability of a driver, or (two pulls or more) whose limit is not
/// computable from declared facts.
pub(crate) fn check_pull_paths(board: &mut Board, pins: &Pins) -> Result<(), Failure> {
    let mut left = Unchecked::default();
    // A net of one pin has no reader and owes no pull (7.5 E3).
    for net in board
        .nets
        .iter()
        .filter(|n| n.ty == "open_drain" && n.members.len() > 1)
    {
        let d = drivers(net, board, pins);
        if let Some(failure) = contention(net, &d) {
            return Err(failure);
        }
        let rest = rest_level(!d.low.is_empty(), !d.high.is_empty()).unwrap_or(Rest::High);
        let roles: Vec<Pull> = net
            .members
            .iter()
            .map(|m| pull_of(m, board, pins, rest))
            .collect();
        let mated = roles.contains(&Pull::Mated);
        let unread = roles.contains(&Pull::PartUnread);
        let pulls: Vec<&Member> = net
            .members
            .iter()
            .zip(&roles)
            .filter_map(|(m, r)| (*r == Pull::Is).then_some(m))
            .collect();
        if pulls.is_empty() {
            if mated || unread || !d.unknown.is_empty() {
                left.pull_path |= mated;
                left.part_unread |= unread;
                continue;
            }
            return Err(refusal(net, &none_cause(net, rest, board, pins)));
        }
        left.pull_path |= mated;
        left.part_unread |= unread;
        let many = pulls.len() > 1;
        if rest == Rest::Low {
            // The limits below read a rail; a pull to a ground has none of them computed.
            if many {
                return Err(refusal(
                    net,
                    &unknown_cause(
                        net,
                        &pulls,
                        "pull_source_limit",
                        "the source limit of an open_source driver is not read",
                    ),
                ));
            }
            left.source_limit = true;
            continue;
        }
        match sink_limit(net, &pulls, board, pins) {
            Sink::Held => {}
            Sink::Over(cause) => return Err(refusal(net, &cause)),
            Sink::Unknown(why) if many => {
                return Err(refusal(
                    net,
                    &unknown_cause(net, &pulls, "pull_sink_limit", &why),
                ));
            }
            Sink::Unknown(_) => left.sink_limit = true,
        }
        match supply_budget(net, &pulls, board, pins) {
            Budget::Held => {}
            Budget::Over(cause) => return Err(refusal(net, &cause)),
            Budget::Unknown(why) if many => {
                return Err(refusal(
                    net,
                    &unknown_cause(net, &pulls, "pull_supply_budget", &why),
                ));
            }
            Budget::Unknown(_) => left.supply_budget = true,
        }
        match rise_time(net, &pulls, board, pins) {
            Rise::Held => {}
            Rise::Over(failure) => return Err(failure),
            Rise::Unknown(why) if many => {
                return Err(refusal(
                    net,
                    &unknown_cause(net, &pulls, "pull_rise_time", &why),
                ));
            }
            Rise::NoLimit | Rise::Unknown(_) => left.rise_time = true,
        }
    }
    board.skipped.extend(left.names().map(str::to_owned));
    Ok(())
}

/// Which far-side cause a member is: a port role, or a position of a `connector` or `cable`
/// part, is another board's (`Mated`); a part that is not read (`class` is `None`) is
/// `PartUnread`. `None` for a part that is read and is neither.
fn far_side(port: bool, class: Option<&str>) -> Option<Pull> {
    match class {
        _ if port => Some(Pull::Mated),
        None => Some(Pull::PartUnread),
        Some("connector" | "cable") => Some(Pull::Mated),
        Some(_) => None,
    }
}

/// The E3 `unproved` fact of a net (decision N14-L799 item 2): its far-side pull, then the facet
/// of each part not read.
fn unproved_fact(net: &str, mated: bool, unread: &[&str]) -> Option<String> {
    let mut facts = Vec::new();
    if mated {
        facts.push(format!("{net}.far_side_pull"));
    }
    facts.extend(unread.iter().map(|p| format!("{p}.facet")));
    (!facts.is_empty()).then(|| format!("unproved: {}", facts.join(", ")))
}

/// The far-side causes of the members of `net`: whether one is mated, and the parts not read.
fn causes<'a>(net: &'a Net, board: &Board, pins: &Pins) -> (bool, Vec<&'a str>) {
    let mut mated = false;
    let mut unread: Vec<&str> = Vec::new();
    for m in &net.members {
        match far_side_of(m, board, pins) {
            Some(Pull::Mated) => mated = true,
            Some(Pull::PartUnread) if !unread.contains(&m.part.as_str()) => unread.push(&m.part),
            _ => {}
        }
    }
    (mated, unread)
}

/// Whether every pull of the net is read in one case only: an internal pull, or a resistor to a
/// rail that every feed switches (a `fet`, `bjt` or `switch` pin). Such a net is
/// `unproved: pull_case_axis` (decision N14-L923, table line 4).
fn case_axis_only(pulls: &[&Member], board: &Board, pins: &Pins) -> bool {
    let class = |m: &Member| pins.parts.get(&m.part).map(|r| r.facet.class.as_str());
    pulls.iter().all(|m| {
        if class(m) != Some("resistor") {
            return true;
        }
        rail_of(m, board).is_ok_and(|rail| {
            rail.feeds()
                .all(|f| matches!(class(f), Some("fet" | "bjt" | "switch")))
        })
    })
}

/// E3 `unproved` facts (decisions N14-L595, N14-L799, N14-L923): one per `open_drain` net, derived
/// nets included, in source order: the far-side pull and the facets not read, a driver with no
/// stated direction, then a pull read in one case only. Run after `check_pull_paths` passed, so a
/// refusal on this board's own pulls has come first.
pub(crate) fn note_unproved(board: &Board, pins: &Pins, erc: &mut Erc) {
    for net in board.nets.iter().filter(|n| n.ty == "open_drain") {
        let (mated, unread) = causes(net, board, pins);
        if let Some(fact) = unproved_fact(&net.name, mated, &unread) {
            erc.unproved("E3", &fact);
        }
        let d = drivers(net, board, pins);
        for pin in &d.unknown {
            erc.unproved("E3", &format!("unproved: missing_fact {pin}.drive"));
        }
        let rest = rest_level(!d.low.is_empty(), !d.high.is_empty()).unwrap_or(Rest::High);
        let pulls: Vec<&Member> = net
            .members
            .iter()
            .filter(|m| pull_of(m, board, pins, rest) == Pull::Is)
            .collect();
        let fact = "unproved: pull_case_axis";
        let seen = erc
            .unproved
            .iter()
            .any(|(row, why)| row == "E3" && why == fact);
        if !pulls.is_empty() && case_axis_only(&pulls, board, pins) && !seen {
            erc.unproved("E3", fact);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_port_is_mated() {
        assert!(far_side(true, Some("resistor")) == Some(Pull::Mated));
    }

    #[test]
    fn a_connector_is_mated() {
        assert!(far_side(false, Some("connector")) == Some(Pull::Mated));
    }

    #[test]
    fn a_cable_is_mated() {
        assert!(far_side(false, Some("cable")) == Some(Pull::Mated));
    }

    #[test]
    fn a_part_that_is_not_read_is_part_unread() {
        assert!(far_side(false, None) == Some(Pull::PartUnread));
    }

    #[test]
    fn a_read_part_is_not_far_side() {
        assert!(far_side(false, Some("mcu")).is_none());
    }

    #[test]
    fn a_port_is_mated_even_when_a_part_has_its_name_unread() {
        assert!(far_side(true, None) == Some(Pull::Mated));
    }

    #[test]
    fn the_fact_of_a_mated_net_is_its_far_side_pull() {
        assert_eq!(
            unproved_fact("n", true, &[]).as_deref(),
            Some("unproved: n.far_side_pull")
        );
    }

    #[test]
    fn the_fact_of_an_unread_part_is_its_facet() {
        assert_eq!(
            unproved_fact("n", false, &["x"]).as_deref(),
            Some("unproved: x.facet")
        );
    }

    #[test]
    fn both_causes_name_the_far_side_pull_first() {
        assert_eq!(
            unproved_fact("n", true, &["x", "y"]).as_deref(),
            Some("unproved: n.far_side_pull, x.facet, y.facet")
        );
    }

    #[test]
    fn a_net_with_neither_cause_has_no_fact() {
        assert!(unproved_fact("n", false, &[]).is_none());
    }

    #[test]
    fn both_unchecked_names_are_written_pull_path_first() {
        let left = Unchecked {
            pull_path: true,
            part_unread: true,
            ..Unchecked::default()
        };
        let names: Vec<&str> = left.names().collect();
        assert_eq!(names, ["pull_path", "pull_part_unread"]);
    }

    // E3dir (decisions N14-L911, N14-L923): the rest level and what counts as a pull in it.

    #[test]
    fn low_pulling_drivers_rest_high() {
        assert_eq!(rest_level(true, false), Some(Rest::High));
    }

    #[test]
    fn high_pulling_drivers_rest_low() {
        assert_eq!(rest_level(false, true), Some(Rest::Low));
    }

    #[test]
    fn a_net_with_no_known_driver_rests_high() {
        assert_eq!(rest_level(false, false), Some(Rest::High));
    }

    #[test]
    fn drivers_of_both_directions_have_no_rest_level() {
        assert!(rest_level(true, true).is_none());
    }

    #[test]
    fn a_resistor_to_the_reference_of_the_rest_level_counts() {
        assert!(resistor_counts(Rest::High, Far::Rail));
        assert!(resistor_counts(Rest::Low, Far::Ground));
    }

    #[test]
    fn a_resistor_to_the_wrong_reference_or_a_net_does_not_count() {
        assert!(!resistor_counts(Rest::High, Far::Ground));
        assert!(!resistor_counts(Rest::Low, Far::Rail));
        assert!(!resistor_counts(Rest::High, Far::Net));
        assert!(!resistor_counts(Rest::Low, Far::Net));
    }

    #[test]
    fn an_internal_pull_down_is_no_pull_at_rest_high() {
        assert!(!internal_counts(Rest::High, None, Some("down"), ""));
        assert!(!internal_counts(Rest::High, None, None, "pull_down"));
        assert!(!internal_counts(Rest::High, Some("gpio.in_pd"), None, ""));
    }

    #[test]
    fn an_internal_pull_up_is_a_pull_at_rest_high_only() {
        assert!(internal_counts(Rest::High, None, Some("up"), ""));
        assert!(internal_counts(Rest::High, Some("gpio.in_pu"), None, ""));
        assert!(internal_counts(Rest::High, None, None, "pull_up"));
        assert!(!internal_counts(Rest::Low, None, Some("up"), ""));
    }

    #[test]
    fn a_stated_function_replaces_the_reset_state() {
        assert!(!internal_counts(
            Rest::High,
            Some("gpio.in"),
            None,
            "pull_up"
        ));
        assert!(internal_counts(Rest::Low, Some("gpio.in_pd"), None, ""));
    }

    #[test]
    fn the_far_side_fact_is_printed_before_the_facet_fact() {
        assert_eq!(
            unproved_fact("n", true, &["x"]).as_deref(),
            Some("unproved: n.far_side_pull, x.facet")
        );
    }
}
