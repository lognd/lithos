//! E3 `C50302 pull_path_count`, the zero case (cuprite 7.5 E3, decision N14-C168): an
//! `open_drain` net on which no member is a pull.
//!
//! A pull path is read from four sources: a member that is a resistor part (the external
//! pull; its far end is not followed), a member stated `as gpio.in_pu`, a member with a
//! `pull(..)` suffix, and a facet pin whose `reset` state is `pull_up` or `pull_down` when
//! the member states no function (the pull is present in the reset state). A member stating a
//! function replaces the reset state, so `as gpio.in` pulls nothing.
//!
//! Not read: the case axis (the net is read once, the case is named `any`), a series path to a
//! pull, and a net with a member that is a port role or a connector position (the pull may be
//! on the mated board): such a net is named `pull_path` in `board.skipped`, never refused.
//! The count above one is not read either (the pull of a second board and an internal plus an
//! external pull are legal, 7.5 E3).

use cuprite_front::{Board, Failure, Member, Net};

use crate::netlist::Pins;

/// What `m` is to the pull count of its net.
#[derive(PartialEq, Eq)]
enum Pull {
    /// A pull path.
    Is,
    /// Not a pull.
    Not,
    /// Its far side is not on this board, so a pull may be there.
    Unread,
}

/// `m` as a pull: the part is a resistor, or an internal pull is stated or present.
fn pull_of(m: &Member, board: &Board, pins: &Pins) -> Pull {
    if board.ports.iter().any(|p| p.name == m.part) {
        return Pull::Unread;
    }
    let Some(r) = pins.parts.get(&m.part) else {
        return Pull::Unread;
    };
    if matches!(r.facet.class.as_str(), "connector" | "cable") {
        return Pull::Unread;
    }
    if r.facet.class == "resistor" {
        return Pull::Is;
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

/// `C50302` for `net`: no member is a pull and every member is read.
fn refusal(net: &Net) -> Failure {
    Failure::user(
        "C50302",
        &net.name_at,
        &[("net", net.name.as_str()), ("case", "any")],
    )
}

/// E3 pull count over the first `hand_written` nets of `board` (the nets a `bus` derives follow
/// them and are not read) of type `open_drain`; names `pull_path` in `board.skipped`
/// when a net with no read pull has a member whose far side is not on the board.
///
/// # Errors
/// `C50302 pull_path_count` for the first open-drain net, in source order, with no pull.
pub(crate) fn check_pull_paths(
    board: &mut Board,
    pins: &Pins,
    hand_written: usize,
) -> Result<(), Failure> {
    let mut unread_seen = false;
    for net in board
        .nets
        .iter()
        .take(hand_written)
        .filter(|n| n.ty == "open_drain")
    {
        let roles: Vec<Pull> = net
            .members
            .iter()
            .map(|m| pull_of(m, board, pins))
            .collect();
        if roles.contains(&Pull::Is) {
            continue;
        }
        if roles.contains(&Pull::Unread) {
            unread_seen = true;
            continue;
        }
        return Err(refusal(net));
    }
    if unread_seen {
        board.skipped.push("pull_path".to_owned());
    }
    Ok(())
}
