//! `bus` lines (cuprite 7.21 row (2), v0.5, decision N14-C15): a bus joins the `interfaces`
//! groups of one signal proto and expands, before the carry is built, to one named net per proto
//! signal. The role pairing is `C53113 bus_role_unpaired`; a hand net that holds a pin the bus
//! already places is `C53114 bus_signal_redeclared` (decision N14-C102).

use std::collections::BTreeMap;

use cuprite_front::{Board, Bus, BusMember, Failure, Member, Net, Pos};

use crate::netlist::{Pins, unresolved};

/// A signal proto a `bus` may join: its two faces, the signals it derives and their net type
/// (cuprite 7.6, shipped protos).
struct Proto {
    name: &'static str,
    faces: [&'static str; 2],
    signals: &'static [&'static str],
    ty: &'static str,
}

const PROTOS: [Proto; 3] = [
    Proto {
        name: "I2c",
        faces: ["controller", "target"],
        signals: &["sda", "scl"],
        ty: "open_drain",
    },
    Proto {
        name: "Spi",
        faces: ["controller", "target"],
        signals: &["sck", "mosi", "cs", "miso"],
        ty: "push_pull",
    },
    Proto {
        name: "Uart",
        faces: ["dte", "dce"],
        signals: &["txd", "rxd", "rts", "cts"],
        ty: "push_pull",
    },
];

/// The face that pairs with `role`, or `None` when `role` is no face of the proto.
fn counter(proto: &Proto, role: &str) -> Option<&'static str> {
    let [a, b] = proto.faces;
    match role {
        r if r == a => Some(b),
        r if r == b => Some(a),
        _ => None,
    }
}

fn proto_of<'a>(bus: &Bus) -> Result<&'a Proto, Failure> {
    PROTOS
        .iter()
        .find(|p| p.name == bus.proto)
        .ok_or_else(|| Failure::not_built(format!("`bus` of proto `{}`", bus.proto), &bus.at))
}

/// Every role of a bus has a member that plays its counter role.
fn check_pairing(bus: &Bus, proto: &Proto) -> Result<(), Failure> {
    for m in &bus.members {
        let Some(other) = counter(proto, &m.role) else {
            let what = format!("bus role `{}` of proto `{}`", m.role, proto.name);
            return Err(Failure::not_built(what, &m.at));
        };
        if !bus.members.iter().any(|x| x.role == other) {
            let args = [
                ("bus", bus.name.as_str()),
                ("role", m.role.as_str()),
                ("proto", proto.name),
                ("counter", other),
            ];
            return Err(Failure::user("C53113", &m.at, &args));
        }
    }
    Ok(())
}

/// The `(signal, pin)` pairs one member places: its facet group, replaced by its own list.
fn placements(
    bus: &Bus,
    proto: &Proto,
    m: &BusMember,
    pins: &Pins,
) -> Result<Vec<(String, String)>, Failure> {
    let facet = pins.facet(&m.part, &m.at)?;
    let Some(group) = facet.interfaces.get(&m.interface) else {
        return Err(unresolved(&format!("{}.{}", m.part, m.interface), &m.at));
    };
    if group.proto != format!("{}.{}", proto.name, m.role) {
        let what = format!(
            "`bus {}` member `{}` of an interface of proto `{}`",
            bus.name, m.role, group.proto
        );
        return Err(Failure::not_built(what, &m.at));
    }
    let mut out = group.signals.clone();
    for (signal, pin) in &m.pins {
        match out.iter_mut().find(|(s, _)| s == signal) {
            Some(slot) => slot.1.clone_from(pin),
            None => return Err(unresolved(&format!("{}.{signal}", m.interface), &m.at)),
        }
    }
    if let Some((signal, _)) = out
        .iter()
        .find(|(s, _)| !proto.signals.contains(&s.as_str()))
    {
        let what = format!("signal `{signal}` of an interface of a `bus`");
        return Err(Failure::not_built(what, &m.at));
    }
    Ok(out)
}

/// The nets of one bus, in signal order of the proto, and the pins each derived net places.
fn derive(
    bus: &Bus,
    pins: &Pins,
    placed: &mut BTreeMap<(String, String), String>,
) -> Result<Vec<Net>, Failure> {
    let proto = proto_of(bus)?;
    check_pairing(bus, proto)?;
    let mut by_signal: BTreeMap<&str, Vec<Member>> = BTreeMap::new();
    for m in &bus.members {
        for (signal, pin) in placements(bus, proto, m, pins)? {
            let Some(key) = proto.signals.iter().find(|s| **s == signal) else {
                continue;
            };
            if bus.except.contains(&signal) {
                continue;
            }
            let net = format!("{}.{signal}", bus.name);
            placed.insert((m.part.clone(), pin.clone()), net);
            by_signal.entry(key).or_default().push(Member {
                part: m.part.clone(),
                pin,
                at: m.at.clone(),
                ..Member::default()
            });
        }
    }
    let at: &Pos = &bus.at;
    Ok(proto
        .signals
        .iter()
        .filter_map(|s| {
            by_signal.remove(s).map(|members| Net {
                name: format!("{}.{s}", bus.name),
                ty: proto.ty.to_owned(),
                members,
                safe: None,
                arbitrated_by: None,
                at: at.clone(),
                name_at: at.clone(),
                ..Net::default()
            })
        })
        .collect())
}

/// Expand every `bus` of `board` into its derived nets.
///
/// # Errors
/// `C53113 bus_role_unpaired` for a role with no counterpart, `C53114 bus_signal_redeclared`
/// for a member of a hand net that a bus places; `R20201 name_unresolved` for a part or group
/// that does not exist; [`Failure::NotBuilt`] for a proto or interface shape not read.
pub(crate) fn expand_buses(board: &mut Board, pins: &Pins) -> Result<(), Failure> {
    let mut placed = BTreeMap::new();
    let mut derived = Vec::new();
    for bus in &board.buses {
        derived.extend(derive(bus, pins, &mut placed)?);
    }
    for net in &board.nets {
        for m in &net.members {
            if let Some(name) = placed.get(&(m.part.clone(), m.pin.clone())) {
                let signal = name.split_once('.').map_or("", |(_, s)| s);
                let bus = name.split_once('.').map_or("", |(b, _)| b);
                let args = [("bus", bus), ("signal", signal)];
                return Err(Failure::user("C53114", &m.at, &args));
            }
        }
    }
    board.nets.extend(derived);
    Ok(())
}
