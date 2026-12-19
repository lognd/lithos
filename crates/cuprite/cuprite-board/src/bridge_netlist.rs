//! E26 clauses 1 to 4 (cuprite 7.5, decisions N14-L623, N14-L646, N14-C33):
//! `C52601 bridge_netlist_mismatch`.
//!
//! Read, per `std.half_bridges` and `std.chopper` instance: (1) the gate of every FET of `high[i]`
//! is driven only by `gate_hi_out[i]` of the driver, of `low[i]` only by `gate_lo_out[i]`, traced
//! through series two-pin passives; (2) every wired `gate_*_out` pin of the driver reaches a gate of
//! the bridge; (3) a `gate_driver` part that is no bridge's driver drives no FET gate; (4) power
//! topology: one drain net `B` (not a ground) for every `high`, the source net of `high[i]` is the
//! drain net of `low[i]`, distinct per channel and from `B`, every `low[i]` source reaches one
//! net `S` (through the L646 series path) other than `B` and the phase nodes, `phase_sh[i]` sits on
//! the phase node, a chopper's `r` spans the high FET's drain and source.
//!
//! One diagnostic per bridge: the first failing FET gate in the order of `high` then `low` for the
//! gate clauses, else the first power-topology failure (note `power_topology`). A fact the netlist
//! does not hold (a pin role the facet omits, a pin no list holds) is `unproved`, never a pass.
//! Not read: the gate-hold clause (5, `C52602 gate_float`), a gate path through a rail or ref.
#![allow(
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::too_many_lines
)]

use std::collections::{BTreeMap, BTreeSet};

use cuprite_front::{Board, Failure, Inst, Pos};

use crate::netlist::{Pins, channel_pin, pin_nets};

const CODE: &str = "C52601";
const GATE_OUTS: [(&str, &str); 2] = [("high", "gate_hi_out"), ("low", "gate_lo_out")];

/// What the pass leaves on the compile: facts it could not read and the names it did not check.
#[derive(Default)]
pub(crate) struct Report {
    /// Why E26 is `unproved` on this board; empty when it read every fact.
    pub(crate) unproved: Vec<String>,
    /// `not checked` names (`bridge_phase_pin:<bridge>`).
    pub(crate) notes: Vec<String>,
}

type Pin = (String, String);

/// One declared bridge: its driver and the elements of `high` and `low`.
struct Bridge<'a> {
    inst: &'a Inst,
    driver: String,
    high: Vec<Vec<String>>,
    low: Vec<Vec<String>>,
}

/// Every net, rail and ref as one group of pins, in this order.
struct Groups {
    of: BTreeMap<Pin, usize>,
    name: Vec<String>,
    ground: Vec<bool>,
    members: Vec<Vec<(Pin, bool)>>,
}

impl Groups {
    fn new(board: &Board, pins: &Pins) -> Groups {
        let mut g = Groups {
            of: BTreeMap::new(),
            name: Vec::new(),
            ground: Vec::new(),
            members: Vec::new(),
        };
        for n in &board.nets {
            g.add(pins, &n.name, false, n.members.iter());
        }
        for r in &board.rails {
            g.add(pins, &r.name, false, r.pins());
        }
        for r in &board.refs {
            g.add(pins, &r.name, r.kind == "ground", r.members.iter());
        }
        g
    }

    fn add<'a>(
        &mut self,
        pins: &Pins,
        name: &str,
        ground: bool,
        members: impl Iterator<Item = &'a cuprite_front::Member>,
    ) {
        let i = self.name.len();
        let mut held = Vec::new();
        for m in members {
            if let Ok(pin) = pins.physical(m) {
                self.of.entry(pin.clone()).or_insert(i);
                held.push((pin, m.pull.is_some()));
            }
        }
        self.name.push(name.to_owned());
        self.ground.push(ground);
        self.members.push(held);
    }
}

/// The pass state: the netlist views and the report being built.
struct Ctx<'a> {
    pins: &'a Pins,
    nets: BTreeMap<Pin, String>,
    at: BTreeMap<Pin, Pos>,
    on_net: BTreeMap<String, Vec<Pin>>,
    groups: Groups,
    report: Report,
}

/// One `gate_*_out` pin that reaches a gate: the part, its label and where it is written.
struct Out {
    part: String,
    label: String,
    pin: Pin,
}

impl Ctx<'_> {
    fn unproved(&mut self, why: String) {
        if !self.report.unproved.contains(&why) {
            self.report.unproved.push(why);
        }
    }

    fn pos(&self, pin: &Pin, fallback: &Pos) -> Pos {
        self.at.get(pin).unwrap_or(fallback).clone()
    }

    /// The label of the `gate_*_out` pin `pin` of `part`: `drv.gate_lo_out[1]`.
    fn out_label(&self, part: &str, pin: &str) -> Option<String> {
        let facet = &self.pins.parts.get(part)?.facet;
        if facet.class != "gate_driver" {
            return None;
        }
        for (_, role) in GATE_OUTS {
            if let Some(list) = facet.pin_role_lists.get(role)
                && let Some(i) = list.iter().position(|p| p == pin)
            {
                return Some(format!("{part}.{role}[{i}]"));
            }
            if facet.pin_roles.get(role).is_some_and(|p| p == pin) {
                return Some(format!("{part}.{role}"));
            }
        }
        None
    }

    /// Every `gate_*_out` pin on the nets reachable from `net` through series two-pin passives.
    fn drivers_of(&self, net: &str) -> Vec<Out> {
        let mut seen = BTreeSet::from([net.to_owned()]);
        let mut todo = vec![net.to_owned()];
        let mut out = Vec::new();
        while let Some(here) = todo.pop() {
            for (part, pin) in self.on_net.get(&here).into_iter().flatten() {
                if let Some(label) = self.out_label(part, pin) {
                    out.push(Out {
                        part: part.clone(),
                        label,
                        pin: (part.clone(), pin.clone()),
                    });
                }
                let Some(p) = self.pins.parts.get(part) else {
                    continue;
                };
                let series = matches!(p.facet.class.as_str(), "resistor" | "ferrite" | "inductor");
                if !series || p.facet.pins.len() != 2 {
                    continue;
                }
                for other in p.facet.pins.iter().filter(|o| *o != pin) {
                    if let Some(n) = self.nets.get(&(part.clone(), other.clone()))
                        && seen.insert(n.clone())
                    {
                        todo.push(n.clone());
                    }
                }
            }
        }
        out.sort_by(|a, b| (&a.part, &a.label).cmp(&(&b.part, &b.label)));
        out
    }

    /// The pin of FET `fet`'s role `role`, or `None` with the fact named `unproved`.
    fn fet_pin(&mut self, fet: &str, role: &str) -> Option<Pin> {
        let facet = self.pins.parts.get(fet).map(|p| p.facet.clone());
        let Some(pin) = facet.and_then(|f| f.pin_roles.get(role).cloned()) else {
            self.unproved(format!("missing_fact {fet}.pin_roles.{role}"));
            return None;
        };
        if !self.pins.is_placed(fet, &pin) {
            self.unproved(format!("missing_fact {fet}.{role}"));
            return None;
        }
        Some((fet.to_owned(), pin))
    }

    /// The group of pin `pin`, or `None` with the fact named `unproved`.
    fn group(&mut self, pin: &Pin, what: &str) -> Option<usize> {
        let g = self.groups.of.get(pin).copied();
        if g.is_none() {
            self.unproved(format!("missing_fact {what}"));
        }
        g
    }
}

fn diagnostic(at: &Pos, args: &[(&str, &str)], note: Option<&str>) -> Failure {
    match Failure::user(CODE, at, args) {
        Failure::User(v) => Failure::User(
            v.into_iter()
                .map(|d| match note {
                    Some(n) => d.note(n),
                    None => d,
                })
                .collect(),
        ),
        other @ Failure::NotBuilt { .. } => other,
    }
}

pub(crate) fn elements(inst: &Inst, param: &str) -> Vec<Vec<String>> {
    if let Some((_, rows)) = inst.elements.iter().find(|(k, _)| k == param) {
        return rows.clone();
    }
    inst.args
        .iter()
        .find(|(k, _)| k == param)
        .map_or_else(Vec::new, |(_, v)| {
            v.iter().map(|w| vec![w.clone()]).collect()
        })
}

fn bridges<'a>(board: &'a Board, pins: &Pins) -> Vec<Bridge<'a>> {
    let mut out = Vec::new();
    for inst in &board.insts {
        if !matches!(inst.pattern.as_str(), "half_bridges" | "chopper") {
            continue;
        }
        let driver = inst
            .args
            .iter()
            .find(|(k, _)| k == "driver")
            .and_then(|(_, v)| v.first());
        let Some(driver) = driver.filter(|d| pins.parts.contains_key(*d)) else {
            continue;
        };
        out.push(Bridge {
            inst,
            driver: driver.clone(),
            high: elements(inst, "high"),
            low: elements(inst, "low"),
        });
    }
    out
}

/// Run the pass and fold its result into the compile: unproved reasons into `erc`, names into `skipped`.
pub(crate) fn note_bridges(
    board: &mut Board,
    pins: &Pins,
    erc: &mut crate::erc::Erc,
) -> Result<(), Failure> {
    let r = check_bridge_netlists(board, pins)?;
    for why in &r.unproved {
        erc.unproved("E26", why);
    }
    board.skipped.extend(r.notes);
    Ok(())
}

/// Clauses 1 to 4 over every bridge of `board`.
pub(crate) fn check_bridge_netlists(board: &Board, pins: &Pins) -> Result<Report, Failure> {
    let nets = pin_nets(board, pins);
    let mut at = BTreeMap::new();
    let mut on_net: BTreeMap<String, Vec<Pin>> = BTreeMap::new();
    for n in &board.nets {
        for m in &n.members {
            if let Ok(pin) = pins.physical(m) {
                at.entry(pin.clone()).or_insert_with(|| m.at.clone());
                on_net.entry(n.name.clone()).or_default().push(pin);
            }
        }
    }
    for m in board
        .rails
        .iter()
        .flat_map(cuprite_front::Rail::pins)
        .chain(board.refs.iter().flat_map(|r| r.members.iter()))
    {
        if let Ok(pin) = pins.physical(m) {
            at.entry(pin).or_insert_with(|| m.at.clone());
        }
    }
    let mut cx = Ctx {
        pins,
        nets,
        at,
        on_net,
        groups: Groups::new(board, pins),
        report: Report::default(),
    };
    let all = bridges(board, pins);
    let mut out: Vec<Failure> = Vec::new();
    for b in &all {
        out.extend(check_bridge(&mut cx, b));
    }
    out.extend(check_strays(&mut cx, &all));
    if out.is_empty() {
        return Ok(cx.report);
    }
    let mut all = Vec::new();
    for f in out {
        match f {
            Failure::User(v) => all.extend(v),
            other @ Failure::NotBuilt { .. } => return Err(other),
        }
    }
    Err(Failure::User(all))
}

/// Clauses 1 to 3 for one bridge, then clause 4 when they pass.
fn check_bridge(cx: &mut Ctx, b: &Bridge) -> Option<Failure> {
    let driver = &b.driver;
    let facet = cx.pins.parts[driver].facet.clone();
    let name = b.inst.name.as_str();
    let mut reached: BTreeSet<Pin> = BTreeSet::new();
    let mut gate_nets: BTreeSet<String> = BTreeSet::new();
    // clause 1, in the order of `high` then `low`
    for (side, (_, role)) in GATE_OUTS.iter().enumerate() {
        let rows = if side == 0 { &b.high } else { &b.low };
        for (i, element) in rows.iter().enumerate() {
            let expect = channel_pin(&facet, role, i).cloned();
            if expect.is_none() {
                cx.unproved(format!("missing_fact {driver}.pin_roles.{role}"));
            }
            for fet in element {
                let Some(gate) = cx.fet_pin(fet, "gate") else {
                    continue;
                };
                let Some(net) = cx.nets.get(&gate).cloned() else {
                    cx.unproved(format!("missing_fact {fet}.gate"));
                    continue;
                };
                gate_nets.insert(net.clone());
                let outs = cx.drivers_of(&net);
                reached.extend(outs.iter().map(|o| o.pin.clone()));
                let want = expect.as_ref().map(|p| (driver.clone(), p.clone()));
                let label = want
                    .as_ref()
                    .and_then(|w| cx.out_label(&w.0, &w.1))
                    .unwrap_or_else(|| format!("{driver}.{role}[{i}]"));
                let wrong = outs.iter().find(|o| Some(&o.pin) != want.as_ref());
                if let Some(o) = wrong {
                    if want.is_none() {
                        continue;
                    }
                    let at = cx.pos(&o.pin, &b.inst.at);
                    let pin = format!("{fet}.gate");
                    let args = [
                        ("bridge", name),
                        ("pin", &pin),
                        ("net", &net),
                        ("actual", &o.label),
                        ("expected", &label),
                    ];
                    return Some(diagnostic(&at, &args, None));
                }
                let driven = want
                    .as_ref()
                    .is_some_and(|w| outs.iter().any(|o| &o.pin == w));
                if !driven && let Some(w) = want {
                    if !cx.pins.is_placed(&w.0, &w.1) {
                        cx.unproved(format!("missing_fact {driver}.{}", w.1));
                    } else if cx.nets.contains_key(&w) {
                        let at = cx.pos(&(fet.clone(), gate.1.clone()), &b.inst.at);
                        let pin = format!("{fet}.gate");
                        let args = [
                            ("bridge", name),
                            ("pin", &pin),
                            ("net", &net),
                            ("actual", "no gate-driver output"),
                            ("expected", &label),
                        ];
                        return Some(diagnostic(&at, &args, None));
                    } else {
                        cx.unproved(format!("missing_fact {driver}.{}", w.1));
                    }
                }
            }
        }
    }
    // clause 2 and the bridge-driver half of clause 3
    for (_, role) in GATE_OUTS {
        let pins_of: Vec<String> = match facet.pin_role_lists.get(role) {
            Some(l) => l.clone(),
            None => facet.pin_roles.get(role).cloned().into_iter().collect(),
        };
        for pin in pins_of {
            let key = (driver.clone(), pin.clone());
            let Some(net) = cx.nets.get(&key).cloned() else {
                continue;
            };
            if reached.contains(&key) {
                continue;
            }
            let label = cx.out_label(driver, &pin).unwrap_or_default();
            let at = cx.pos(&key, &b.inst.at);
            let foreign = foreign_gate(cx, &net);
            let expected = format!("a gate of bridge {name} or nc");
            let actual = foreign.unwrap_or_else(|| format!("no gate of bridge {name}"));
            let args = [
                ("bridge", name),
                ("pin", &label),
                ("net", &net),
                ("actual", &actual),
                ("expected", &expected),
            ];
            return Some(diagnostic(&at, &args, None));
        }
    }
    power_topology(cx, b)
}

/// A FET gate reached from the net of a driver pin that is no gate of bridge `b`.
fn foreign_gate(cx: &Ctx, net: &str) -> Option<String> {
    let mut seen = BTreeSet::from([net.to_owned()]);
    let mut todo = vec![net.to_owned()];
    while let Some(here) = todo.pop() {
        for (part, pin) in cx.on_net.get(&here).into_iter().flatten() {
            let Some(p) = cx.pins.parts.get(part) else {
                continue;
            };
            if p.facet.pin_roles.get("gate") == Some(pin) {
                return Some(format!("{part}.gate"));
            }
            let series = matches!(p.facet.class.as_str(), "resistor" | "ferrite" | "inductor");
            if series && p.facet.pins.len() == 2 {
                for other in p.facet.pins.iter().filter(|o| *o != pin) {
                    if let Some(n) = cx.nets.get(&(part.clone(), other.clone()))
                        && seen.insert(n.clone())
                    {
                        todo.push(n.clone());
                    }
                }
            }
        }
    }
    None
}

/// Clause 3: a `gate_driver` part that is no bridge's driver drives a FET gate, or a bridge
/// driver drives a FET that is in no bridge.
fn check_strays(cx: &mut Ctx, all: &[Bridge]) -> Vec<Failure> {
    let drivers: BTreeSet<&str> = all.iter().map(|b| b.driver.as_str()).collect();
    let in_bridge: BTreeSet<&str> = all
        .iter()
        .flat_map(|b| b.high.iter().chain(&b.low).flatten())
        .map(String::as_str)
        .collect();
    let mut out = Vec::new();
    let mut said: BTreeSet<String> = BTreeSet::new();
    let gates: Vec<Pin> = cx
        .pins
        .parts
        .iter()
        .filter(|(_, p)| p.facet.class != "gate_driver")
        .filter_map(|(part, p)| {
            let pin = p.facet.pin_roles.get("gate")?;
            Some((part.clone(), pin.clone()))
        })
        .collect();
    for gate in gates {
        let Some(net) = cx.nets.get(&gate).cloned() else {
            continue;
        };
        for o in cx.drivers_of(&net) {
            let stray = !drivers.contains(o.part.as_str());
            if !stray && in_bridge.contains(gate.0.as_str()) {
                continue;
            }
            if !said.insert(format!("{}|{}", o.label, gate.0)) {
                continue;
            }
            let (bridge, expected) = if stray {
                (
                    o.part.clone(),
                    "no gate-driver output outside a std.half_bridges driver".to_owned(),
                )
            } else {
                let owner = all.iter().find(|b| b.driver == o.part);
                let bridge = owner.map_or(o.part.as_str(), |b| b.inst.name.as_str());
                (bridge.to_owned(), format!("a FET of bridge {bridge}"))
            };
            if !stray {
                // already refused as clause 2 of the owning bridge
                continue;
            }
            let at = cx.pos(&o.pin, &Pos::default());
            let pin = format!("{}.gate", gate.0);
            let args = [
                ("bridge", bridge.as_str()),
                ("pin", &pin),
                ("net", &net),
                ("actual", &o.label),
                ("expected", &expected),
            ];
            out.push(diagnostic(&at, &args, None));
        }
    }
    out
}

/// The part and pin on the far side of series pin `pin` of `part`: a resistor or ferrite with
/// two pins, or the force pair of a four-terminal shunt, with no `model` row.
fn series_other(cx: &Ctx, part: &str, pin: &str) -> Option<String> {
    let facet = &cx.pins.parts.get(part)?.facet;
    if !matches!(facet.class.as_str(), "resistor" | "ferrite") {
        return None;
    }
    if facet.paths.iter().any(|p| p.model.is_some()) {
        return None;
    }
    if let Some(force) = facet.pin_role_lists.get("force") {
        if force.len() != 2 {
            return None;
        }
        return force
            .iter()
            .find(|f| *f != pin)
            .filter(|_| force.iter().any(|f| f == pin))
            .cloned();
    }
    if facet.pins.len() != 2 || !facet.pins.iter().any(|p| p == pin) {
        return None;
    }
    facet.pins.iter().find(|p| *p != pin).cloned()
}

/// The group `S_i` that the source net `start` of a low FET reaches through the L646 series path.
fn trace(cx: &Ctx, start: usize, own: &BTreeSet<Pin>) -> usize {
    let mut g = start;
    let mut seen = BTreeSet::from([g]);
    loop {
        if cx.groups.ground[g] {
            return g;
        }
        let mut series: Vec<(String, String)> = Vec::new();
        let mut stop = false;
        for (pin, pull) in &cx.groups.members[g] {
            if own.contains(pin) || *pull {
                continue;
            }
            let class = cx
                .pins
                .parts
                .get(&pin.0)
                .map_or("", |p| p.facet.class.as_str());
            if class == "capacitor" {
                continue;
            }
            match series_other(cx, &pin.0, &pin.1) {
                Some(other) => series.push((pin.0.clone(), other)),
                None => stop = true,
            }
        }
        let [(part, other)] = series.as_slice() else {
            return g;
        };
        let next = cx.groups.of.get(&(part.clone(), other.clone()));
        match next {
            Some(&n) if !stop && seen.insert(n) => g = n,
            _ => return g,
        }
    }
}

/// Clause 4 for one bridge.
fn power_topology(cx: &mut Ctx, b: &Bridge) -> Option<Failure> {
    let name = b.inst.name.as_str();
    let note = Some("power_topology");
    let driver_facet = cx.pins.parts[&b.driver].facet.clone();
    let n = b.high.len().min(b.low.len());
    // the groups: drain and source of every FET, per element
    let mut high: Vec<Vec<(String, usize, usize)>> = Vec::new();
    let mut low: Vec<Vec<(String, usize, usize)>> = Vec::new();
    for (rows, out) in [(&b.high, &mut high), (&b.low, &mut low)] {
        for element in rows {
            let mut row = Vec::new();
            for fet in element {
                let d = cx.fet_pin(fet, "drain");
                let s = cx.fet_pin(fet, "source");
                let (Some(d), Some(s)) = (d, s) else {
                    continue;
                };
                let gd = cx.group(&d, &format!("{fet}.drain"));
                let gs = cx.group(&s, &format!("{fet}.source"));
                if let (Some(gd), Some(gs)) = (gd, gs) {
                    row.push((fet.clone(), gd, gs));
                }
            }
            out.push(row);
        }
    }
    let complete = high.iter().zip(&b.high).all(|(r, e)| r.len() == e.len())
        && low.iter().zip(&b.low).all(|(r, e)| r.len() == e.len());
    if !complete || n == 0 {
        return None;
    }
    let pos = |cx: &Ctx, fet: &str, role: &str| -> Pos {
        let pin = cx.pins.parts[fet].facet.pin_roles.get(role).cloned();
        pin.map_or_else(
            || b.inst.at.clone(),
            |p| cx.pos(&(fet.to_owned(), p), &b.inst.at),
        )
    };
    let refuse =
        |cx: &Ctx, fet: &str, role: &str, group: usize, actual: String, expected: String| {
            let at = pos(cx, fet, role);
            let pin = format!("{fet}.{role}");
            let net = cx.groups.name[group].clone();
            let args = [
                ("bridge", name),
                ("pin", pin.as_str()),
                ("net", net.as_str()),
                ("actual", actual.as_str()),
                ("expected", expected.as_str()),
            ];
            Some(diagnostic(&at, &args, note))
        };
    let gname = |cx: &Ctx, g: usize| cx.groups.name[g].clone();
    // B: one drain net for every high FET
    let first = &high[0][0];
    let bus = first.1;
    for row in &high {
        for (fet, d, _) in row {
            if *d != bus {
                let (a, e) = (
                    format!("net {}", gname(cx, *d)),
                    format!("net {}, the drain net of {}", gname(cx, bus), first.0),
                );
                return refuse(cx, fet, "drain", *d, a, e);
            }
        }
    }
    if cx.groups.ground[bus] {
        let a = format!("ground {}", gname(cx, bus));
        let e = "a supply net, not a ground".to_owned();
        return refuse(cx, &first.0, "drain", bus, a, e);
    }
    // the phase node of channel i
    let mut phase: Vec<usize> = Vec::new();
    for i in 0..n {
        let p = high[i][0].2;
        for (fet, _, s) in &high[i] {
            if *s != p {
                let a = format!("net {}", gname(cx, *s));
                let e = format!("net {}, the source net of {}", gname(cx, p), high[i][0].0);
                return refuse(cx, fet, "source", *s, a, e);
            }
        }
        for (fet, d, _) in &low[i] {
            if *d != p {
                let a = format!("net {}", gname(cx, *d));
                let e = format!("net {}, the source net of {}", gname(cx, p), high[i][0].0);
                return refuse(cx, fet, "drain", *d, a, e);
            }
        }
        if p == bus || phase.contains(&p) {
            let a = format!("net {}", gname(cx, p));
            let e = "a net distinct from B and from the other channels' phase nodes".to_owned();
            return refuse(cx, &high[i][0].0, "source", p, a, e);
        }
        phase.push(p);
    }
    // S: the return net of every low FET
    let own: BTreeSet<Pin> = low
        .iter()
        .flatten()
        .filter_map(|(fet, _, _)| {
            let pin = cx.pins.parts[fet].facet.pin_roles.get("source")?;
            Some((fet.clone(), pin.clone()))
        })
        .collect();
    let mut ret: Option<(usize, String)> = None;
    for row in low.iter().take(n) {
        for (fet, _, s) in row {
            let r = trace(cx, *s, &own);
            let Some((want, who)) = &ret else {
                ret = Some((r, fet.clone()));
                continue;
            };
            if r != *want {
                let a = format!("net {}", gname(cx, r));
                let e = format!("net {}, the return net of {}", gname(cx, *want), who);
                return refuse(cx, fet, "source", *s, a, e);
            }
        }
    }
    if let Some((s, who)) = &ret
        && (*s == bus || phase.contains(s))
    {
        let a = format!("net {}", gname(cx, *s));
        let e = "a return net other than B and the phase nodes".to_owned();
        return refuse(cx, who, "source", *s, a, e);
    }
    // the sense pin of each phase node
    let mut sensed = true;
    for (i, p) in phase.iter().enumerate() {
        let Some(sh) = channel_pin(&driver_facet, "phase_sh", i) else {
            sensed = false;
            break;
        };
        let key = (b.driver.clone(), sh.clone());
        let g = cx.groups.of.get(&key).copied();
        match g {
            Some(g) if g != *p => {
                let at = cx.pos(&key, &b.inst.at);
                let pin = format!("{}.phase_sh[{i}]", b.driver);
                let net = gname(cx, g);
                let a = format!("net {net}");
                let e = format!("net {}, the phase node of channel {i}", gname(cx, *p));
                let args = [
                    ("bridge", name),
                    ("pin", pin.as_str()),
                    ("net", net.as_str()),
                    ("actual", a.as_str()),
                    ("expected", e.as_str()),
                ];
                return Some(diagnostic(&at, &args, note));
            }
            Some(_) => {}
            None => cx.unproved(format!("missing_fact {}.{sh}", b.driver)),
        }
    }
    if !sensed {
        cx.report.notes.push(format!("bridge_phase_pin:{name}"));
    }
    chopper_r(cx, b, &high, note)
}

/// A chopper's `r`, where given, spans the drain and the source of the high FET.
fn chopper_r(
    cx: &mut Ctx,
    b: &Bridge,
    high: &[Vec<(String, usize, usize)>],
    note: Option<&str>,
) -> Option<Failure> {
    if b.inst.pattern != "chopper" {
        return None;
    }
    let r = b
        .inst
        .args
        .iter()
        .find(|(k, _)| k == "r")
        .and_then(|(_, v)| v.first())?;
    let part = cx.pins.parts.get(r)?;
    let facet = part.facet.clone();
    let (fet, d, s) = &high[0][0];
    let mut ends = Vec::new();
    for pin in facet.pins.iter().take(2) {
        if let Some(g) = cx.groups.of.get(&(r.clone(), pin.clone())) {
            ends.push((pin.clone(), *g));
        } else {
            cx.unproved(format!("missing_fact {r}.{pin}"));
            return None;
        }
    }
    let spans = ends.len() == 2
        && ((ends[0].1 == *d && ends[1].1 == *s) || (ends[0].1 == *s && ends[1].1 == *d));
    if spans || ends.len() != 2 {
        return None;
    }
    let bad = usize::from(ends[0].1 == *d || ends[0].1 == *s);
    let key = (r.clone(), ends[bad].0.clone());
    let at = cx.pos(&key, &b.inst.at);
    let pin = format!("{r}.{}", ends[bad].0);
    let net = cx.groups.name[ends[bad].1].clone();
    let a = format!("net {net}");
    let e = format!(
        "nets {} and {}, the drain and source of {fet}",
        cx.groups.name[*d], cx.groups.name[*s]
    );
    let args = [
        ("bridge", b.inst.name.as_str()),
        ("pin", pin.as_str()),
        ("net", net.as_str()),
        ("actual", a.as_str()),
        ("expected", e.as_str()),
    ];
    Some(diagnostic(&at, &args, note))
}
