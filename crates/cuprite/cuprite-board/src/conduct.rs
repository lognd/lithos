//! Conduction paths (cuprite 7.3, decision N14-C109): the groups of pins a board joins, the
//! tracer from a pin back to the driver pins that can set it (rule 1 and the `logic` rows), and
//! the levels such a pin can hold at a case point.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use cuprite_front::{Board, Facet, PathRow};

use crate::netlist::Pins;

/// What a group of joined pins is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Net,
    Rail,
    Ground,
}

/// The members of one net, rail or reference, as `(part, pin)` names of the source.
pub(crate) struct Group {
    pub(crate) kind: Kind,
    pub(crate) members: Vec<(String, String, Option<String>)>,
}

/// Every group of a board and the group of each pin.
pub(crate) struct Groups {
    list: Vec<Group>,
    of: BTreeMap<(String, String), usize>,
}

/// The levels a pin can hold.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct Levels {
    pub(crate) low: bool,
    pub(crate) high: bool,
}

impl Levels {
    pub(crate) fn both() -> Levels {
        Levels {
            low: true,
            high: true,
        }
    }

    fn join(&mut self, o: Levels) {
        self.low |= o.low;
        self.high |= o.high;
    }
}

impl Groups {
    pub(crate) fn new(board: &Board) -> Groups {
        let mut g = Groups {
            list: Vec::new(),
            of: BTreeMap::new(),
        };
        for n in &board.nets {
            let members = n.members.iter();
            g.add(Kind::Net, members.map(|m| (m, m.pull.clone())));
        }
        for r in &board.rails {
            g.add(Kind::Rail, r.pins().map(|m| (m, m.pull.clone())));
        }
        for r in &board.refs {
            let kind = if r.kind == "ground" {
                Kind::Ground
            } else {
                Kind::Net
            };
            g.add(kind, r.members.iter().map(|m| (m, None)));
        }
        g
    }

    fn add<'a>(
        &mut self,
        kind: Kind,
        members: impl Iterator<Item = (&'a cuprite_front::Member, Option<String>)>,
    ) {
        let at = self.list.len();
        let mut list = Vec::new();
        for (m, pull) in members {
            self.of.insert((m.part.clone(), m.pin.clone()), at);
            list.push((m.part.clone(), m.pin.clone(), pull));
        }
        self.list.push(Group {
            kind,
            members: list,
        });
    }

    /// The index of the group that holds `part.pin`.
    pub(crate) fn index(&self, part: &str, pin: &str) -> Option<usize> {
        self.of.get(&(part.to_owned(), pin.to_owned())).copied()
    }

    pub(crate) fn group(&self, i: usize) -> &Group {
        &self.list[i]
    }
}

/// The rows of a facet that conduct without a gate or a PWL model (rule 1): an ohmic path.
fn ohmic(f: &Facet) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = f
        .paths
        .iter()
        .filter(|r| r.join.is_empty() && r.gate.is_none() && r.model.is_none())
        .map(|r| (r.a.clone(), r.b.clone()))
        .collect();
    let two_pin = matches!(
        f.class.as_str(),
        "resistor" | "ferrite" | "fuse" | "inductor" | "switch"
    );
    if f.paths.is_empty() && f.class == "resistor" && !f.elements.is_empty() {
        out.extend(f.elements.iter().cloned());
    } else if f.paths.is_empty() && two_pin {
        out.push(("p1".to_owned(), "p2".to_owned()));
    }
    out
}

/// The groups one ohmic row away from `part.pin`.
pub(crate) fn neighbours(g: &Groups, pins: &Pins, part: &str, pin: &str) -> Vec<usize> {
    let Some(res) = pins.parts.get(part) else {
        return Vec::new();
    };
    ohmic(&res.facet)
        .iter()
        .filter_map(|(a, b)| {
            let other = if a == pin {
                b
            } else if b == pin {
                a
            } else {
                return None;
            };
            g.index(part, other)
        })
        .collect()
}

/// The driver pins (`part.pin`) that can set group `start`: pins whose facet row drives, the
/// inputs of a `logic` output, and what an ohmic row passes. `skip` is the pin traced from.
pub(crate) fn drivers(
    g: &Groups,
    pins: &Pins,
    start: usize,
    skip: (&str, &str),
) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut todo = vec![start];
    while let Some(i) = todo.pop() {
        if !seen.insert(i) {
            continue;
        }
        for (part, pin, _) in &g.group(i).members {
            if (part.as_str(), pin.as_str()) == skip {
                continue;
            }
            let Some(res) = pins.parts.get(part) else {
                continue;
            };
            if let Some(l) = res.facet.logic.get(pin) {
                let inputs = l.of.iter().chain(l.sel.iter());
                todo.extend(inputs.filter_map(|p| g.index(part, p)));
            } else if res
                .facet
                .pin_attrs
                .get(pin)
                .is_some_and(|a| matches!(a.drive.as_str(), "push_pull" | "open_drain"))
            {
                out.insert(format!("{part}.{pin}"));
            }
            // an ohmic path ends at a rail or ground reference: what else sits on the reference is
            // not driven through the pull-down (cuprite 7.3, Conduction paths, rule 1)
            todo.extend(
                neighbours(g, pins, part, pin)
                    .into_iter()
                    .filter(|&n| g.group(n).kind == Kind::Net),
            );
        }
    }
    out
}

/// The levels group `start` can hold; `rest` reads every driver at its facet `reset` level
/// (`firmware_absent`), else a driver may hold either. A driver that rests high impedance leaves
/// the level to a member pull; with none, either.
pub(crate) fn levels(g: &Groups, pins: &Pins, start: usize, rest: bool) -> Levels {
    fn walk(
        g: &Groups,
        pins: &Pins,
        i: usize,
        rest: bool,
        seen: &mut BTreeSet<usize>,
    ) -> (Levels, bool) {
        let group = g.group(i);
        match group.kind {
            Kind::Ground => {
                return (
                    Levels {
                        low: true,
                        high: false,
                    },
                    true,
                );
            }
            Kind::Rail => {
                return (
                    Levels {
                        low: false,
                        high: true,
                    },
                    true,
                );
            }
            Kind::Net => {}
        }
        seen.insert(i);
        let mut acc = Levels::default();
        let mut firm = false;
        let mut pulls = Levels::default();
        for (part, pin, pull) in &group.members {
            match pull.as_deref() {
                Some("up") => pulls.high = true,
                Some("down") => pulls.low = true,
                _ => {}
            }
            let Some(res) = pins.parts.get(part) else {
                continue;
            };
            let f = &res.facet;
            if f.logic.contains_key(pin) {
                acc.join(Levels::both());
                firm = true;
            } else if let Some(a) = f
                .pin_attrs
                .get(pin)
                .filter(|a| matches!(a.drive.as_str(), "push_pull" | "open_drain"))
            {
                match (rest, a.reset.as_str()) {
                    (true, "low") => acc.low = true,
                    (true, "high") => acc.high = true,
                    (true, _) => continue,
                    (false, _) => acc.join(Levels::both()),
                }
                firm = true;
            }
            for n in neighbours(g, pins, part, pin) {
                if !seen.contains(&n) {
                    let (l, f) = walk(g, pins, n, rest, seen);
                    acc.join(l);
                    firm |= f;
                }
            }
        }
        if !firm && (pulls.low || pulls.high) {
            acc.join(pulls);
            firm = true;
        }
        if acc == Levels::default() {
            acc = Levels::both();
        }
        (acc, firm)
    }
    walk(g, pins, start, rest, &mut BTreeSet::new()).0
}

/// A switched `paths` row of a part, with the pins that close it.
pub(crate) struct Element {
    pub(crate) part: String,
    pub(crate) a: String,
    pub(crate) b: String,
    /// The pins whose level closes the row (`gate`, a pin key of `when`).
    pub(crate) closers: Vec<String>,
    /// A `p` channel closes on a low gate.
    pub(crate) p_channel: bool,
    /// The `r:` band of the switched `paths` row, as written.
    pub(crate) r: Option<String>,
    pub(crate) facet: Rc<Facet>,
}

/// The switched row of `part`: an explicit `paths` row with `gate` or `when`, else the class
/// default (`fet`, `switch`).
pub(crate) fn element(part: &str, f: &Rc<Facet>) -> Option<Element> {
    let row: Option<PathRow> = f
        .paths
        .iter()
        .find(|r| r.join.is_empty() && (r.gate.is_some() || !r.when.is_empty()))
        .cloned()
        .or_else(|| match f.class.as_str() {
            "fet" => Some(PathRow {
                a: f.pin_roles.get("drain")?.clone(),
                b: f.pin_roles.get("source")?.clone(),
                gate: Some(f.pin_roles.get("gate")?.clone()),
                ..PathRow::default()
            }),
            "switch" => Some(PathRow {
                a: "p1".to_owned(),
                b: "p2".to_owned(),
                when: vec![("pos".to_owned(), "closed".to_owned())],
                ..PathRow::default()
            }),
            _ => None,
        });
    let row = row?;
    let mut closers: Vec<String> = row.gate.iter().cloned().collect();
    closers.extend(
        row.when
            .iter()
            .filter(|(k, _)| f.pins.contains(k))
            .map(|(k, _)| k.clone()),
    );
    let switching: String = f
        .rows
        .get("switching")
        .map(|t| t.split_whitespace().collect())
        .unwrap_or_default();
    Some(Element {
        part: part.to_owned(),
        a: row.a,
        b: row.b,
        closers,
        p_channel: switching.contains("channel:.p"),
        r: row.r,
        facet: Rc::clone(f),
    })
}
