//! E16 `net_class_unread` per pin (cuprite 7.5, decision N14-L919).
//!
//! The trigger is a pin, not a class. A signal pin that is an input, or that states neither an
//! input fact nor a `drive`, with no `role`, in no `af`, `interfaces`, `i2c_target`, `spi` or
//! `pin_roles` entry and on no bus net, whose net has no testpoint, connector, port or boundary
//! scan, leaves E16 `unproved: net_class_unread:<part>`, printed once per part whatever its
//! class. A pin name is never read as a role. `role: none` states an ordinary data input.
//!
//! No facet key states a boundary scan yet, so a net is never read through one here: the pin is
//! left unread (fail closed).

use std::collections::BTreeSet;

use cuprite_front::{Board, Facet, Failure};

use crate::netlist::Pins;

/// Functions of a member (`as <proto>N.<signal>`) that put its net on a bus.
const BUS_PROTOS: [&str; 6] = ["i2c", "spi", "uart", "usart", "can", "fdcan"];

/// Functions that state an input on a general-purpose pin.
const INPUT_FUNCTIONS: [&str; 3] = ["gpio.in", "gpio.in_pu", "gpio.in_pd"];

/// Whether `facet` reads pin `pin` some way other than a net: a `role`, an `af`, an interface,
/// an I2C address strap, a select pin or a `pin_roles` entry.
fn read_by_facet(facet: &Facet, pin: &str) -> bool {
    facet.af.contains_key(pin)
        || facet
            .interfaces
            .values()
            .any(|i| i.signals.iter().any(|(_, p)| p == pin))
        || facet
            .i2c_target
            .as_ref()
            .is_some_and(|t| t.strap.contains_key(pin))
        || facet.spi.cs == pin
        || facet.pin_roles.values().any(|p| p == pin)
        || facet
            .pin_role_lists
            .values()
            .any(|l| l.iter().any(|p| p == pin))
}

/// Whether the net `name` with `members` is a bus net.
fn on_bus(board: &Board, name: &str, functions: &[Option<&str>]) -> bool {
    functions.iter().flatten().any(|f| {
        f.split_once('.')
            .is_some_and(|(proto, _)| BUS_PROTOS.iter().any(|b| proto.starts_with(b)))
    }) || board.buses.iter().any(|b| {
        name.strip_prefix(&b.name)
            .is_some_and(|r| r.starts_with('.'))
    })
}

/// The instances of the modular text that carry an `assumed(net_unreachable, ..)`.
pub(crate) fn waived_instances(board: &Board) -> Vec<String> {
    board
        .module_insts
        .iter()
        .filter(|i| !i.waivers.is_empty())
        .map(|i| i.name.clone())
        .collect()
}

/// Whether the net `name` (flat: `<inst>__<net>`) is one of the nets a waiver on an instance
/// covers: its name begins with the instance path and a dot, and no other (decision N14-L901).
fn covered(name: &str, waived: &[String]) -> bool {
    let dotted = name.replace("__", ".");
    waived.iter().any(|w| {
        dotted
            .strip_prefix(w.as_str())
            .is_some_and(|r| r.starts_with('.'))
    })
}

/// The parts that leave E16 `net_class_unread`, in part order, one entry per part.
pub(crate) fn check_class_unread(board: &Board, pins: &Pins, waived: &[String]) -> Vec<String> {
    let mut unread = BTreeSet::new();
    for net in &board.nets {
        if covered(&net.name, waived) {
            continue;
        }
        let functions: Vec<Option<&str>> =
            net.members.iter().map(|m| m.function.as_deref()).collect();
        if on_bus(board, &net.name, &functions) {
            continue;
        }
        let tapped = board.testpoint_nets.iter().any(|(_, n)| *n == net.name)
            || net.members.iter().any(|m| {
                board.ports.iter().any(|p| p.name == m.part)
                    || pins
                        .parts
                        .get(&m.part)
                        .is_some_and(|r| r.facet.class == "connector")
            });
        if tapped {
            continue;
        }
        for m in &net.members {
            let Some(r) = pins.parts.get(&m.part) else {
                continue;
            };
            let Some(attr) = r.facet.pin_attrs.get(&m.pin) else {
                continue;
            };
            if attr.kind != "signal" || !attr.role.is_empty() || read_by_facet(&r.facet, &m.pin) {
                continue;
            }
            let input = attr.input
                || !attr.vih_min.is_empty()
                || !attr.vil_max.is_empty()
                || m.function
                    .as_deref()
                    .is_some_and(|f| INPUT_FUNCTIONS.contains(&f));
            if input || attr.drive.is_empty() {
                unread.insert(m.part.clone());
            }
        }
    }
    unread
        .into_iter()
        .map(|p| format!("unproved: net_class_unread:{p}"))
        .collect()
}

/// The one slug an `assumed(..)` on an instance or a bus admits (decision N14-L901).
const INSTANCE_WAIVER_SLUG: &str = "net_unreachable";

/// `R25905 waiver_unused` for an `assumed(..)` on an instance or a bus that names any slug but
/// `net_unreachable`: the waiver admits no finding there (decision N14-L901).
///
/// The covered-net list and `R25906 waiver_binding_changed` need the body nets of a module
/// instance, which this reader does not expand yet (fail closed: no net is covered).
pub(crate) fn check_waivers(board: &Board) -> Result<(), Failure> {
    let held = board
        .module_insts
        .iter()
        .flat_map(|m| m.waivers.iter())
        .chain(board.insts.iter().flat_map(|i| i.waivers.iter()))
        .chain(board.buses.iter().flat_map(|b| b.waivers.iter()));
    for w in held {
        if w.slug != INSTANCE_WAIVER_SLUG {
            let site = format!("{}:{}", w.at.line, w.at.col);
            let args = [("site", site.as_str()), ("slug", w.slug.as_str())];
            return Err(Failure::user("R25905", &w.at, &args));
        }
    }
    Ok(())
}
