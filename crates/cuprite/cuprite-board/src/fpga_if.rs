//! `fpga_if` members in `cup check` (cuprite 7.5 E1, E2, E3, E11, 7.6; decisions N14-L900 and
//! N14-L916).
//!
//! The direction of an `fpga_if` port is carried only (`Interface@1.dir`); `cup check` reads no
//! carry. A board with an `fpga_if` member therefore sets join names that `lithos check` reads:
//! `join:E1_fpga_port_set` and `join:E11_io_standard` for any such board, and
//! `join:E2_fpga_port_direction` or `join:E3_fpga_port_direction` where the direction of a port
//! decides a row. A join name is not a claim and hides no member, so it does not make the netlist
//! incomplete. An `fpga_if` member is not a part; it is the port of the interface the ball is
//! bound to.

use cuprite_front::{Board, Member};

use crate::contention::{INPUT_ROWS, Role, role};
use crate::netlist::Pins;

const PORT_SET: &str = "join:E1_fpga_port_set";
const IO_STANDARD: &str = "join:E11_io_standard";
const DIR_INPUT: &str = "join:E2_fpga_port_direction";
const DIR_DRIVER: &str = "join:E3_fpga_port_direction";

/// Whether `m` is a member that could drive its net: a pin the direction of which is an output
/// or is not read. The ball of an `fpga` part is the port itself, so it is neither.
fn may_drive(ty: &str, m: &Member, pins: &Pins) -> bool {
    !is_ball(m, pins) && !pins.is_interface(m) && role(ty, m, pins) != Role::Passive
}

/// Whether `m` reads its net: an input row, or a pin the facet states `input: true`.
fn reads(m: &Member, pins: &Pins) -> bool {
    if is_ball(m, pins) || pins.is_interface(m) {
        return false;
    }
    if m.function
        .as_deref()
        .is_some_and(|f| INPUT_ROWS.contains(&f))
    {
        return true;
    }
    let Ok((part, name)) = pins.physical(m) else {
        return false;
    };
    pins.parts
        .get(&part)
        .and_then(|p| p.facet.pin_attrs.get(&name))
        .is_some_and(|a| a.input)
}

/// Whether `m` is a pin of an `fpga` part: the ball a port is bound to.
fn is_ball(m: &Member, pins: &Pins) -> bool {
    pins.parts
        .get(&m.part)
        .is_some_and(|p| p.facet.class == "fpga")
}

/// Add the join names of the `fpga_if` members of `board` to `board.skipped`, once each.
pub(crate) fn note_fpga_if(board: &mut Board, pins: &Pins) {
    let any = |list: &[Member]| list.iter().any(|m| pins.is_interface(m));
    let on_supply =
        board.rails.iter().any(|r| any(&r.members)) || board.refs.iter().any(|r| any(&r.members));
    let mut found = on_supply || board.nets.iter().any(|n| any(&n.members));
    let mut input = false;
    let mut driver = on_supply;
    for net in board.nets.iter().filter(|n| any(&n.members)) {
        found = true;
        let ports = net.members.iter().filter(|m| pins.is_interface(m)).count();
        let others = net.members.iter().any(|m| may_drive(&net.ty, m, pins));
        if ports > 1 || others {
            driver = true;
        } else if net.members.iter().any(|m| reads(m, pins)) {
            input = true;
        }
    }
    if !found {
        return;
    }
    let mut names = vec![PORT_SET, IO_STANDARD];
    if input {
        names.push(DIR_INPUT);
    }
    if driver {
        names.push(DIR_DRIVER);
    }
    for name in names {
        if !board.skipped.iter().any(|s| s == name) {
            board.skipped.push(name.to_owned());
        }
    }
}
