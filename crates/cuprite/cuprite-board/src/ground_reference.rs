//! E12 on a net and on a rail (cuprite 7.5, decisions N14-L508, N14-L903): `C51201 ground_reference`.
//!
//! Read: each member pin of a net or of a rail is read against one ground `ref`, the one that
//! holds the pin's `v_ref`: the `v_ref` of its pin row, else the `v_ref` of its part, else the
//! one ground the part has (its `ground` pins sit in one ref, or in refs a `bond` chain joins). Two
//! refs are one ground when `bond` lines join them, directly or by a chain; a `net_tie` part or
//! a resistor or ferrite between two refs joins nothing without a `bond` (7.7: `bond` is the
//! only join). A net or rail whose member pins are read against two grounds no `bond` joins is
//! refused. A member pin of a part with two grounds no `bond` joins and no `v_ref` (or a `v_ref`
//! that names no `ground` pin) is `unproved: missing_fact <part>.<pin>.v_ref`; where the member
//! is on a rail, `rail_ground_reference` is named once in `board.skipped`. Not read: a connector
//! position (its far end is not a fact of this board), a part with no `ground` pin in a ref (it
//! reaches nothing). A net that reaches no ground, or one, is not refused: E12 refutes two.

use std::collections::BTreeMap;

use cuprite_front::{Board, Failure, Member, Pos};

use crate::netlist::Pins;

/// The name E12 leaves in the `not checked` line for a rail member it could not read.
const RAIL_NOTE: &str = "rail_ground_reference";

/// The class of a facet whose positions are a far end the board does not state.
const CONNECTOR: &str = "connector";

/// What E12 found on a board that it did not refuse.
#[derive(Debug, Default)]
pub(crate) struct Outcome {
    /// The row had a subject (a net or a rail).
    pub subject: bool,
    /// The `unproved: missing_fact <part>.<pin>.v_ref` facts, in source order, once each.
    pub unproved: Vec<String>,
}

/// Union-find over the indexes of `board.refs`; the root is the smallest index of a class.
struct Classes(Vec<usize>);

impl Classes {
    fn root(&mut self, i: usize) -> usize {
        let mut r = i;
        while self.0[r] != r {
            r = self.0[r];
        }
        r
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        self.0[a.max(b)] = a.min(b);
    }
}

/// The ground pins of each part that sit in a `ground` ref, as `(pin, index into board.refs)`.
fn ground_pins_of_parts(board: &Board, pins: &Pins) -> BTreeMap<String, Vec<(String, usize)>> {
    let mut out: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
    for (i, r) in board
        .refs
        .iter()
        .enumerate()
        .filter(|(_, r)| r.kind == "ground")
    {
        for m in &r.members {
            let Ok((part, pin)) = pins.physical(m) else {
                continue;
            };
            let Some(p) = pins.parts.get(&part) else {
                continue;
            };
            let ground = p
                .facet
                .pin_attrs
                .get(&pin)
                .is_some_and(|a| a.kind == "ground");
            if ground && p.facet.class != CONNECTOR {
                let held = out.entry(part).or_default();
                if !held.iter().any(|(q, j)| *q == pin && *j == i) {
                    held.push((pin, i));
                }
            }
        }
    }
    out
}

/// The `bond` classes of the refs of `board`.
fn bonded(board: &Board) -> Classes {
    let mut classes = Classes((0..board.refs.len()).collect());
    let index = |name: &str| board.refs.iter().position(|r| r.name == name);
    for b in &board.bonds {
        if let (Some(a), Some(c)) = (index(&b.a), index(&b.b)) {
            classes.join(a, c);
        }
    }
    classes
}

/// The ground a member pin is read against.
enum Reach {
    /// The pin reaches no ground ref: it contributes nothing.
    Nothing,
    /// The ref (an index of `board.refs`) that holds the pin's `v_ref`.
    Ref(usize),
    /// The part has two grounds no `bond` joins and the pin names none, or names a pin that is
    /// not a `ground` pin: unproved.
    Unread,
}

/// The ground of `pin` of `part`: its `v_ref`, else the `v_ref` of the part, else the one ground
/// the part has.
fn reach(
    part: &str,
    pin: &str,
    held: &BTreeMap<String, Vec<(String, usize)>>,
    classes: &mut Classes,
    pins: &Pins,
) -> Reach {
    let Some(entries) = held.get(part) else {
        return Reach::Nothing;
    };
    let facet = &pins.parts[part].facet;
    let own = facet.pin_attrs.get(pin).map_or("", |a| a.v_ref.as_str());
    let named = if own.is_empty() { &facet.v_ref } else { own };
    if named.is_empty() {
        let mut roots: Vec<usize> = entries.iter().map(|(_, i)| classes.root(*i)).collect();
        roots.sort_unstable();
        roots.dedup();
        return match roots.as_slice() {
            [] => Reach::Nothing,
            [one] => entries
                .iter()
                .map(|(_, i)| *i)
                .filter(|i| classes.root(*i) == *one)
                .min()
                .map_or(Reach::Nothing, Reach::Ref),
            _ => Reach::Unread,
        };
    }
    let is_ground = facet
        .pin_attrs
        .get(named)
        .is_some_and(|a| a.kind == "ground");
    if !is_ground {
        return Reach::Unread;
    }
    entries
        .iter()
        .filter(|(q, _)| *q == *named)
        .map(|(_, i)| *i)
        .min()
        .map_or(Reach::Nothing, Reach::Ref)
}

/// `C51201` for the net or rail `name`, naming the two refs.
fn refusal(name: &str, at: &Pos, g1: &str, g2: &str) -> Failure {
    let args = [("net", name), ("g1", g1), ("g2", g2)];
    Failure::user("C51201", at, &args)
}

/// Read the member pins of one net or rail: refuse two grounds, note the pins not read.
fn read_members<'a>(
    (name, at): (&str, &Pos),
    members: impl Iterator<Item = &'a Member>,
    on_rail: bool,
    state: &mut (&Board, &BTreeMap<String, Vec<(String, usize)>>, Classes),
    pins: &Pins,
    out: &mut Outcome,
) -> Result<bool, Failure> {
    let (board, held, classes) = state;
    let mut reached: Vec<usize> = Vec::new();
    let mut unread = false;
    for m in members {
        let Ok((part, pin)) = pins.physical(m) else {
            continue;
        };
        match reach(&part, &pin, held, classes, pins) {
            Reach::Nothing => {}
            Reach::Ref(i) => reached.push(i),
            Reach::Unread => {
                unread = true;
                let fact = format!("unproved: missing_fact {part}.{pin}.v_ref");
                if !out.unproved.contains(&fact) {
                    out.unproved.push(fact);
                }
            }
        }
    }
    reached.sort_unstable();
    reached.dedup();
    if let Some(&first) = reached.first() {
        let class = classes.root(first);
        if let Some(&other) = reached.iter().find(|&&i| classes.root(i) != class) {
            return Err(refusal(
                name,
                at,
                &board.refs[first].name,
                &board.refs[other].name,
            ));
        }
    }
    Ok(unread && on_rail)
}

/// E12 over the nets and then the rails of `board`, in source order: the first net or rail whose
/// member pins are read against two grounds no `bond` joins is refused. A rail member that could
/// not be read names `rail_ground_reference` in `board.skipped`, once.
///
/// # Errors
/// `C51201 ground_reference` at the name of the net or rail.
pub(crate) fn check_ground_references(board: &mut Board, pins: &Pins) -> Result<Outcome, Failure> {
    let held = ground_pins_of_parts(board, pins);
    let mut state = (&*board, &held, bonded(board));
    let mut out = Outcome::default();
    let mut rail_unread = false;
    for net in &board.nets {
        let at = (net.name.as_str(), &net.name_at);
        read_members(at, net.members.iter(), false, &mut state, pins, &mut out)?;
    }
    for rail in &board.rails {
        let at = (rail.name.as_str(), &rail.name_at);
        rail_unread |= read_members(at, rail.pins(), true, &mut state, pins, &mut out)?;
    }
    out.subject = !board.nets.is_empty();
    if rail_unread {
        board.skipped.push(RAIL_NOTE.to_owned());
    }
    Ok(out)
}
