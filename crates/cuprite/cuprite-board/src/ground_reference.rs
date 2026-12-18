//! E12 on a net (cuprite 7.5, decision N14-L508): `C51201 ground_reference`.
//!
//! Read: a net reaches the ground of each `ref .. : ground` that holds a `ground`-kind pin of a
//! part with a member on the net. Two refs are one ground when `bond` lines join them, directly
//! or by a chain; a `net_tie` part or a resistor or ferrite between two refs joins nothing
//! without a `bond` (7.7: `bond` is the only join). Not read: a `rail` (its return is E4 and
//! the E5 solve), a connector position (its far end is not a fact of this board), a part with
//! no `ground` pin in a ref (it reaches nothing). A net that reaches no ground, or one, is not
//! refused: E12 refutes two.

use std::collections::BTreeMap;

use cuprite_front::{Board, Failure, Net};

use crate::netlist::Pins;

/// The class of a facet whose positions are a far end the board does not state.
const CONNECTOR: &str = "connector";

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

/// The refs of kind `ground` of each part, as indexes into `board.refs`, ascending.
fn ground_refs_of_parts(board: &Board, pins: &Pins) -> BTreeMap<String, Vec<usize>> {
    let mut out: BTreeMap<String, Vec<usize>> = BTreeMap::new();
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
                if !held.contains(&i) {
                    held.push(i);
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

/// `C51201` for `net`, naming the two refs.
fn refusal(net: &Net, g1: &str, g2: &str) -> Failure {
    let args = [("net", net.name.as_str()), ("g1", g1), ("g2", g2)];
    Failure::user("C51201", &net.name_at, &args)
}

/// E12 over the nets of `board`, in source order: the first net that reaches two grounds no
/// `bond` joins is refused. Returns whether the row had a subject (a net).
///
/// # Errors
/// `C51201 ground_reference` at the name of the net.
pub(crate) fn check_ground_references(board: &Board, pins: &Pins) -> Result<bool, Failure> {
    let held = ground_refs_of_parts(board, pins);
    let mut classes = bonded(board);
    for net in &board.nets {
        let mut reached: Vec<usize> = Vec::new();
        for m in &net.members {
            let Ok((part, _)) = pins.physical(m) else {
                continue;
            };
            reached.extend(held.get(&part).into_iter().flatten().copied());
        }
        reached.sort_unstable();
        reached.dedup();
        let Some(&first) = reached.first() else {
            continue;
        };
        let class = classes.root(first);
        if let Some(&other) = reached.iter().find(|&&i| classes.root(i) != class) {
            return Err(refusal(
                net,
                &board.refs[first].name,
                &board.refs[other].name,
            ));
        }
    }
    Ok(!board.nets.is_empty())
}
