//! E3 `C50302 pull_path_count`, the zero case (cuprite 7.5 E3, decision N14-C168): an
//! `open_drain` net on which no member is a pull.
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

use cuprite_front::{Board, Failure, Member, Net};

use crate::erc::Erc;
use crate::netlist::Pins;
use crate::pull_budget::{Budget, supply_budget};
use crate::pull_limits::{Sink, rail_of, sink_limit};
use crate::pull_rise::{Rise, rise_time};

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

/// A read part's own pull: a resistor whose far end is on a rail (a resistor to a ground or a
/// signal net is no pull, decisions N14-L595, N14-L799 item 6), or an internal pull stated or
/// present.
fn own_pull(m: &Member, r: &crate::netlist::Resolved, board: &Board) -> Pull {
    if r.facet.class == "resistor" {
        return if rail_of(m, board).is_ok() {
            Pull::Is
        } else {
            Pull::Not
        };
    }
    let internal = match m.function.as_deref() {
        _ if m.pull.is_some() => true,
        Some(f) => f == "gpio.in_pu",
        None => r
            .facet
            .pin_attrs
            .get(&m.pin)
            .is_some_and(|a| matches!(a.reset.as_str(), "pull_up" | "pull_down")),
    };
    if internal { Pull::Is } else { Pull::Not }
}

/// `m` as a pull: its far side, else its own pull.
fn pull_of(m: &Member, board: &Board, pins: &Pins) -> Pull {
    match (far_side_of(m, board, pins), pins.parts.get(&m.part)) {
        (Some(cause), _) => cause,
        (None, Some(r)) => own_pull(m, r, board),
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

/// The resistors of `net` that are no pull because their far end is on no rail, one clause each.
fn off_rail(net: &Net, board: &Board, pins: &Pins) -> Vec<String> {
    let is_resistor = |m: &&Member| {
        pins.parts
            .get(&m.part)
            .is_some_and(|r| r.facet.class == "resistor")
    };
    net.members
        .iter()
        .filter(is_resistor)
        .map(|m| {
            let far = if m.pin == "p1" { "p2" } else { "p1" };
            let at = net_of(board, &m.part, far).unwrap_or_else(|| "no net".to_owned());
            format!(
                "resistor `{}` is no pull: its far end `{at}` is not a rail",
                m.part
            )
        })
        .collect()
}

/// The cause of the zero case.
fn none_cause(net: &Net, board: &Board, pins: &Pins) -> String {
    let mut cause = format!(
        "open-drain net `{}` has no pull path in case `any`. Add one pull-up resistor from the net to its rail.",
        net.name
    );
    for why in off_rail(net, board, pins) {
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
}

impl Unchecked {
    fn names(self) -> impl Iterator<Item = &'static str> {
        [
            (self.rise_time, "pull_rise_time"),
            (self.supply_budget, "pull_supply_budget"),
            (self.sink_limit, "pull_sink_limit"),
            (self.pull_path, "pull_path"),
            (self.part_unread, "pull_part_unread"),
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
    for net in board.nets.iter().filter(|n| n.ty == "open_drain") {
        let roles: Vec<Pull> = net
            .members
            .iter()
            .map(|m| pull_of(m, board, pins))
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
            if mated || unread {
                left.pull_path |= mated;
                left.part_unread |= unread;
                continue;
            }
            return Err(refusal(net, &none_cause(net, board, pins)));
        }
        left.pull_path |= mated;
        left.part_unread |= unread;
        let many = pulls.len() > 1;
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

/// E3 `unproved` facts (decisions N14-L595, N14-L799): one per `open_drain` net, derived nets
/// included, with a far side this board does not read, in source order. Run after
/// `check_pull_paths` passed, so a refusal on this board's own pulls has come first.
pub(crate) fn note_unproved(board: &Board, pins: &Pins, erc: &mut Erc) {
    for net in board.nets.iter().filter(|n| n.ty == "open_drain") {
        let (mated, unread) = causes(net, board, pins);
        if let Some(fact) = unproved_fact(&net.name, mated, &unread) {
            erc.unproved("E3", &fact);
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
        assert!(rest_level(true, false) == Some(Rest::High));
    }

    #[test]
    fn high_pulling_drivers_rest_low() {
        assert!(rest_level(false, true) == Some(Rest::Low));
    }

    #[test]
    fn a_net_with_no_known_driver_rests_high() {
        assert!(rest_level(false, false) == Some(Rest::High));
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
        assert!(!internal_counts(Rest::High, Some("gpio.in"), None, "pull_up"));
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
