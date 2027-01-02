//! One board to `BoardNetlist@1` (cuprite 7.12).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use cuprite_front::{
    Board, Facet, Failure, Inst, Member, Part, Port, Pos, Source, Strap, Unused, read_board,
    read_facets,
};
use regolith_carry::{
    Carry, Envelope, Header, NumericEnv, PROFILE_V1, ProducerId, Section, SectionName, Value,
    request_hash,
};
use regolith_hash::sha256;

use crate::generic::{Generic, generic};
use crate::layout::{Layout, model};

const PRODUCER: &str = "cuprite";
const NUMERIC_ENV: &str = "exact-rational/dyadic256";

/// A compiled board.
#[derive(Debug, Clone)]
pub struct Compiled {
    /// The board name.
    pub board: String,
    /// Its revision.
    pub rev: String,
    /// The sealed `BoardNetlist@1`.
    pub carry: Carry,
    /// Rows of the source that do not enter the netlist and were not checked.
    pub skipped: Vec<String>,
    /// Findings that are no refusal: a sense chain with no transfer map and why, a map read
    /// over unpicked generic parts.
    pub notes: Vec<String>,
    /// What a `layout: kicad_pcb(..)` line is compared with (cuprite 7.20); `None` without such
    /// a line. The `Err` is the construct the view does not build.
    pub layout: Option<Result<Layout, Failure>>,
    /// What the ERC rows reported besides refusals: unproved rows, empty subjects and whether
    /// the netlist was complete (cuprite 7.5, decision N14-L507).
    pub erc: crate::erc::Erc,
    /// The waivers the board counts against `[policy] waivers`: one for each instance of a
    /// module that carries one (cuprite 7.3).
    pub waivers: usize,
    /// The modules of the file that no board of it places, in source order (cuprite 7.3, decision
    /// N14-M257).
    pub unplaced: Vec<String>,
}

/// `text` as a quoted string.
pub(crate) fn quoted(text: &str) -> Value {
    let quoted = text.replace('\\', "\\\\").replace('"', "\\\"");
    Value::leaf(&format!("\"{quoted}\"")).expect("a quoted string is a leaf")
}

pub(crate) fn leaf(text: &str) -> Value {
    Value::leaf(text).unwrap_or_else(|_| quoted(text))
}

pub(crate) fn map<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::Map(entries.map(|(k, v)| (k.to_owned(), v)).into())
}

fn hash_value(bytes: &[u8]) -> Value {
    leaf(&sha256(bytes).to_prefixed())
}

/// A part resolved to its facet, or to the class pins of a `generic.<class>` part.
#[derive(Clone)]
pub(crate) struct Resolved {
    pub(crate) identity: String,
    pub(crate) facet: Rc<Facet>,
    pub(crate) generic: Option<Generic>,
}

pub(crate) fn unresolved(name: &str, at: &Pos) -> Failure {
    let line = format!("{}:{}", at.line, at.col);
    Failure::user("R20201", at, &[("name", name), ("span", &line)])
}

fn find<'a>(path: &[String], packages: &'a BTreeMap<&str, Vec<Facet>>) -> Option<&'a Facet> {
    let (name, package) = path.split_last()?;
    packages
        .get(package.join(".").as_str())?
        .iter()
        .find(|f| f.name == *name)
}

/// The member of a connector family with positions `1` to `n` (cuprite 7.3b).
fn member_of(family: &Facet, n: u32, identity: &str, at: &Pos) -> Result<Facet, Failure> {
    let wanted: Vec<String> = (1..=n.min(1024)).map(|i| i.to_string()).collect();
    if n == 0 || n > 1024 || !wanted.iter().all(|p| family.pins.contains(p)) {
        let what = format!("{n} positions of {}", family.pins.len());
        let args = [("id", identity), ("what", what.as_str())];
        return Err(Failure::user("C51301", at, &args));
    }
    let mut member = family.clone();
    member.pins = wanted;
    Ok(member)
}

/// The `refdes` declaration: a reference is `<prefix><number>` and names one component; a `parts`
/// key is an exported component (cuprite 7.20, decision N14-C149). Exported are the placed parts,
/// the testpoints and the parts of an `inst`, which is written `<inst>.<part>`.
fn check_refdes(board: &Board, pins: &Pins) -> Result<(), Failure> {
    let Some(r) = &board.refdes else {
        return Ok(());
    };
    let mut given: BTreeMap<&str, &str> = BTreeMap::new();
    for (path, reference, at) in &r.parts {
        let base = path.split('[').next().unwrap_or(path);
        let ported = board.ports.iter().any(|p| p.name == base);
        let exported = (pins.parts.contains_key(base) && !ported)
            || pins
                .parts
                .keys()
                .any(|k| k.starts_with(&format!("{path}[")))
            || board.testpoints.iter().any(|t| t == path)
            || board.insts.iter().any(|i| {
                path.strip_prefix(&i.name)
                    .is_some_and(|s| s.starts_with('.'))
            });
        if !exported {
            let what = format!("`parts` key `{path}` names no exported component");
            return Err(Failure::user("C53120", at, &[("what", &what)]));
        }
        let digits = reference.trim_start_matches(|c: char| c.is_ascii_uppercase());
        let prefix = reference.len() - digits.len();
        if prefix == 0 || digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            let what = format!("reference `{reference}` is not a prefix followed by a number");
            return Err(Failure::user("C53120", at, &[("what", &what)]));
        }
        if let Some(first) = given.insert(reference, path) {
            let what = format!("reference `{reference}` is given to `{first}` and `{path}`");
            return Err(Failure::user("C53120", at, &[("what", &what)]));
        }
    }
    Ok(())
}

/// A slot of alternates: the members share the `package` string and the pin set (cuprite 7.12).
fn members(
    part: &Part,
    board: &Board,
    packages: &BTreeMap<&str, Vec<Facet>>,
) -> Result<Vec<Resolved>, Failure> {
    let mut members = Vec::new();
    for alt in &part.alternates {
        let sub = Part {
            facet: alt.clone(),
            at: part.name_at.clone(),
            ..Part::default()
        };
        members.push(resolve(&sub, board, packages)?);
    }
    Ok(members)
}

fn any_of(
    part: &Part,
    board: &Board,
    packages: &BTreeMap<&str, Vec<Facet>>,
) -> Result<Resolved, Failure> {
    let members = members(part, board, packages)?;
    let first = &members[0];
    for m in &members[1..] {
        let what = if m.facet.package != first.facet.package {
            "package"
        } else if m.facet.pins != first.facet.pins {
            "pin set"
        } else {
            continue;
        };
        let args = [("id", part.name.as_str()), ("what", what)];
        return Err(Failure::user("C51301", &part.name_at, &args));
    }
    let identity = members
        .iter()
        .map(|m| m.identity.as_str())
        .collect::<Vec<_>>();
    Ok(Resolved {
        identity: format!("any_of({})", identity.join(", ")),
        facet: Rc::clone(&first.facet),
        generic: None,
    })
}

pub(crate) fn resolve(
    part: &Part,
    board: &Board,
    packages: &BTreeMap<&str, Vec<Facet>>,
) -> Result<Resolved, Failure> {
    if !part.alternates.is_empty() {
        return any_of(part, board, packages);
    }
    if part.facet[0] == "generic" {
        return generic(part);
    }
    let path: Vec<String> = match board.uses.iter().find(|(alias, _)| *alias == part.facet[0]) {
        Some((_, target)) => target.iter().chain(&part.facet[1..]).cloned().collect(),
        None => part.facet.clone(),
    };
    let mut identity = path.join(".");
    if let Some(n) = part.positions {
        identity = format!("{identity}({n})");
    }
    // `<facet>.<gender>` is the facet of the family.
    let facet = find(&path, packages).or_else(|| {
        let (gender, rest) = path.split_last()?;
        find(rest, packages).filter(|f| f.genders.contains(gender))
    });
    let Some(facet) = facet else {
        return Err(unresolved(&identity, &part.at));
    };
    let facet = match part.positions {
        Some(n) => member_of(facet, n, &identity, &part.at)?,
        None => facet.clone(),
    };
    Ok(Resolved {
        identity,
        facet: Rc::new(facet),
        generic: None,
    })
}

/// The parts of a board and the pins already placed in a member list.
pub(crate) struct Pins {
    pub(crate) parts: BTreeMap<String, Resolved>,
    placed: BTreeMap<(String, String), (String, Pos)>,
    /// The member list being placed (`net swdio`, `rail v3v3`, `ref gnd`, `nc`), for the message
    /// of a pin that is in two.
    list: String,
    /// Port name: the connector it binds and the position of each role.
    ports: BTreeMap<String, (String, BTreeMap<String, String>)>,
    /// The aliases of a `use galena:..` interface (cuprite 7.6): a member `<alias>.<port>` is a
    /// port of the interface, not a pin of a part.
    interface: BTreeSet<String>,
    /// Module instance name: its ports whose proto lists roles, with those roles (cuprite 7.3,
    /// decision N14-M247); a member `<inst>.<port>.<role>` of one of them is a role of the
    /// instance port, never a pin of a part.
    pub(crate) insts: BTreeMap<String, Vec<(String, &'static [&'static str])>>,
    /// The optional roles of each instance's ports (a member may name them).
    pub(crate) inst_optional: BTreeMap<String, Vec<(String, &'static [&'static str])>>,
    /// The parts inside the instances of the board, as `<inst>.<part>` (a path of a `boot`).
    inner: BTreeMap<String, Resolved>,
}

impl Pins {
    /// Whether `m` names a port of a galena interface (`fpga_if.<port>`).
    pub(crate) fn is_interface(&self, m: &Member) -> bool {
        self.interface.contains(&m.part)
    }

    pub(crate) fn facet(&self, name: &str, at: &Pos) -> Result<Rc<Facet>, Failure> {
        let part = self
            .parts
            .get(name)
            .or_else(|| self.inner.get(name))
            .ok_or_else(|| unresolved(name, at))?;
        Ok(Rc::clone(&part.facet))
    }

    /// The ports of module instance `inst` and their required roles.
    pub(crate) fn inst_ports(&self, inst: &str) -> &[(String, &'static [&'static str])] {
        self.insts.get(inst).map_or(&[], Vec::as_slice)
    }

    /// Whether pin `pin` of `part` is in a list (after `values`).
    pub(crate) fn is_placed(&self, part: &str, pin: &str) -> bool {
        self.placed.contains_key(&(part.to_owned(), pin.to_owned()))
    }

    /// Whether role `role` of port `port` is in a list (after `values`). A role of a
    /// connector-less port is placed under the port's own name.
    pub(crate) fn role_placed(&self, port: &str, role: &str) -> bool {
        match self.ports.get(port) {
            Some((connector, roles)) if connector.is_empty() => {
                roles.contains_key(role) && self.is_placed(port, role)
            }
            Some((connector, roles)) => roles
                .get(role)
                .is_some_and(|position| self.is_placed(connector, position)),
            None => false,
        }
    }

    /// The part pin `m` names: a port member `<port>.<role>` is its connector's position.
    pub(crate) fn physical(&self, m: &Member) -> Result<(String, String), Failure> {
        match self.ports.get(&m.part) {
            None => Ok((m.part.clone(), m.pin.clone())),
            Some((connector, roles)) => roles
                .get(&m.pin)
                .map(|position| (connector.clone(), position.clone()))
                .ok_or_else(|| unresolved(&format!("{}.{}", m.part, m.pin), &m.at)),
        }
    }

    /// `m` names a pin of a part, its function is one the pin has, and no other member list
    /// holds the pin.
    fn place(&mut self, m: &Member) -> Result<String, Failure> {
        let own = if self.is_interface(m) {
            true
        } else if let Some(ports) = self.insts.get(&m.part) {
            let named = m.pin.split_once('.').is_some_and(|(port, role)| {
                let optional = self
                    .inst_optional
                    .get(&m.part)
                    .map_or(&[][..], Vec::as_slice);
                ports
                    .iter()
                    .chain(optional)
                    .any(|(p, roles)| p == port && roles.contains(&role))
            });
            if !named {
                let what = format!("the member `{}.{}` of a module instance", m.part, m.pin);
                return Err(Failure::not_built(what, &m.at));
            }
            true
        } else {
            false
        };
        let (part, name) = if own {
            (String::new(), String::new())
        } else {
            self.physical(m)?
        };
        if own || part.is_empty() {
            // A port of an interface or a module instance, or a role of a connector-less port.
            let pin = format!("{}.{}", m.part, m.pin);
            self.claim((m.part.clone(), m.pin.clone()), &pin, &m.at)?;
            return Ok(pin);
        }
        let pin = format!("{part}.{name}");
        let facet = self.facet(&part, &m.at)?;
        if !facet.pins.contains(&name) {
            return Err(unresolved(&pin, &m.at));
        }
        if let Some(f) = &m.function {
            // the built-in rows (7.3 `af`) are every signal pin's; a peripheral signal is an
            // `af` row.
            let row = facet.af.get(&name).is_some_and(|r| r.contains(f));
            if !row && !BUILT_IN_ROWS.contains(&f.as_str()) {
                let args = [("pin", pin.as_str()), ("function", f), ("part", &part)];
                return Err(Failure::user("C52201", &m.at, &args));
            }
            if m.pull.is_some() && matches!(f.as_str(), "gpio.out" | "gpio.od" | "analog") {
                let args = [("pin", pin.as_str()), ("function", f), ("part", &part)];
                return Err(Failure::user("C52201", &m.at, &args));
            }
        }
        self.claim((part, name), &pin, &m.at)?;
        Ok(pin)
    }

    /// Records `key` as placed in the current list; a second list is refused, naming both.
    fn claim(&mut self, key: (String, String), pin: &str, at: &Pos) -> Result<(), Failure> {
        let here = (self.list.clone(), at.clone());
        match self.placed.entry(key) {
            std::collections::btree_map::Entry::Vacant(e) => {
                e.insert(here);
                Ok(())
            }
            std::collections::btree_map::Entry::Occupied(e) => {
                let (list, was) = e.get();
                if *list == here.0 {
                    return Ok(());
                }
                let what = format!(
                    "pin {pin} in two member lists: {list} ({}:{}:{}) and {} ({}:{}:{})",
                    was.path, was.line, was.col, here.0, at.path, at.line, at.col
                );
                Err(Failure::not_built(what, at))
            }
        }
    }

    fn members(&mut self, list: &[Member]) -> Result<Value, Failure> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        for m in list {
            let pin = self.place(m)?;
            if !seen.insert(pin.clone()) {
                continue;
            }
            let mut v = BTreeMap::new();
            v.insert("pin".to_owned(), leaf(&pin));
            if let Some(f) = &m.function {
                v.insert("as".to_owned(), leaf(f));
            }
            if m.function.is_some() || m.active_low {
                let active = if m.active_low { "low" } else { "high" };
                v.insert("active".to_owned(), leaf(active));
            }
            out.push(Value::Map(v));
        }
        Ok(Value::List(out))
    }
}

fn unique(
    out: &mut BTreeMap<String, Value>,
    name: &str,
    v: Value,
    at: &Pos,
) -> Result<(), Failure> {
    match out.insert(name.to_owned(), v) {
        None => Ok(()),
        Some(_) => Err(Failure::not_built(format!("`{name}` declared twice"), at)),
    }
}

/// The connectivity: `nets`, `rails`, `refs`.
fn wiring(board: &Board, pins: &mut Pins) -> Result<[Value; 3], Failure> {
    let mut nets = BTreeMap::new();
    for n in &board.nets {
        pins.list = format!("net {}", n.name);
        let mut v = BTreeMap::new();
        v.insert("type".to_owned(), leaf(&n.ty));
        v.insert("members".to_owned(), pins.members(&n.members)?);
        if let Some(off) = &n.safe {
            v.insert("safe".to_owned(), map([("off", leaf(off))]));
        }
        unique(&mut nets, &n.name, Value::Map(v), &n.at)?;
    }
    let mut rails = BTreeMap::new();
    for r in &board.rails {
        pins.list = format!("rail {}", r.name);
        let from = leaf(&pins.place(&r.from)?);
        let mut v = BTreeMap::from([
            ("from".to_owned(), from),
            ("members".to_owned(), pins.members(&r.members)?),
        ]);
        if !r.also.is_empty() {
            let also: Result<Vec<Value>, Failure> =
                r.also.iter().map(|m| Ok(leaf(&pins.place(m)?))).collect();
            v.insert("from_also".to_owned(), Value::List(also?));
        }
        unique(&mut rails, &r.name, Value::Map(v), &r.at)?;
    }
    let mut refs = BTreeMap::new();
    for r in &board.refs {
        pins.list = format!("ref {}", r.name);
        let v = map([
            ("kind", leaf(&r.kind)),
            ("members", pins.members(&r.members)?),
        ]);
        unique(&mut refs, &r.name, v, &r.at)?;
    }
    Ok([Value::Map(nets), Value::Map(rails), Value::Map(refs)])
}

/// `unused` and `nc`.
fn tied_off(board: &Board, pins: &mut Pins) -> Result<(Value, Vec<String>), Failure> {
    let mut unused = BTreeMap::new();
    let mut nc = Vec::new();
    for u in &board.unused {
        match u {
            Unused::Mode { part, mode, at } => {
                pins.facet(part, at)?;
                unique(&mut unused, part, leaf(mode), at)?;
            }
            Unused::Nc(list) => {
                "nc".clone_into(&mut pins.list);
                for m in list {
                    nc.push(pins.place(m)?);
                }
            }
        }
    }
    nc.sort();
    Ok((Value::Map(unused), nc))
}

fn boot(board: &Board, pins: &Pins) -> Result<Value, Failure> {
    let mut out = BTreeMap::new();
    for b in &board.boot {
        let facet = pins.facet(&b.part, &b.at)?;
        if b.debug != "none" && !facet.debug.contains(&b.debug) {
            return Err(unresolved(&b.debug, &b.at));
        }
        if b.reset != "none" {
            let ok = b.reset.rsplit_once('.').is_some_and(|(part, pin)| {
                pins.facet(part, &b.at)
                    .is_ok_and(|f| f.pins.iter().any(|p| p == pin))
            });
            if !ok {
                return Err(unresolved(&b.reset, &b.at));
            }
        }
        for net in &b.straps {
            let strap = board.nets.iter().any(|n| n.name == *net && n.ty == "strap");
            if !strap {
                return Err(unresolved(net, &b.at));
            }
        }
        let mut v = map([
            ("debug", leaf(&b.debug)),
            ("mode", leaf(&b.mode)),
            ("reset", leaf(&b.reset)),
        ]);
        if let Some(host) = &b.loaded_by {
            pins.facet(host, &b.at)?;
            if let Value::Map(m) = &mut v {
                m.insert("loaded_by".to_owned(), leaf(host));
            }
        }
        unique(&mut out, &b.part, v, &b.at)?;
    }
    Ok(Value::Map(out))
}

fn power_modes(board: &Board, pins: &Pins) -> Result<Value, Failure> {
    let mut modes = BTreeMap::new();
    for m in &board.modes {
        let mut on = BTreeMap::new();
        for e in &m.entries {
            let facet = pins.facet(&e.part, &e.at)?;
            if !facet.power_states.contains(&e.state) {
                return Err(unresolved(&format!("{}.{}", e.part, e.state), &e.at));
            }
            let mut v = BTreeMap::new();
            v.insert("state".to_owned(), leaf(&e.state));
            for (k, x) in &e.args {
                v.insert(k.clone(), leaf(x));
            }
            unique(&mut on, &e.part, Value::Map(v), &e.at)?;
        }
        unique(&mut modes, &m.name, Value::Map(on), &m.at)?;
    }
    Ok(Value::Map(modes))
}

fn text_map(entries: &[(String, String)]) -> Value {
    Value::Map(entries.iter().map(|(k, v)| (k.clone(), leaf(v))).collect())
}

fn list(items: &[String]) -> Value {
    Value::List(items.iter().map(|x| leaf(x)).collect())
}

/// The arguments of the mode heads that have them.
fn mode_args(board: &Board) -> BTreeMap<String, Value> {
    board
        .modes
        .iter()
        .filter(|m| !m.args.is_empty())
        .map(|m| (m.name.clone(), text_map(&m.args)))
        .collect()
}

/// Bind each port to its connector, placing the connector a port writes by facet.
fn bind_ports(
    board: &Board,
    facets: &BTreeMap<&str, Vec<Facet>>,
    declared: &mut BTreeSet<String>,
    pins: &mut Pins,
) -> Result<(), Failure> {
    for p in &board.ports {
        if !declared.insert(p.name.clone()) {
            let what = format!("`{}` declared twice", p.name);
            return Err(Failure::not_built(what, &p.at));
        }
        if p.on.is_empty() {
            // A connector-less edge port: its roles are the proto's own (7.2); no part holds them.
            let own = crate::rail_source::project_roles(board, &p.proto);
            let names: Vec<&str> = match p.proto.as_str() {
                "Power.dc.in" => vec!["vin", "gnd"],
                "OneShot.out" => vec!["fire", "rtn"],
                "Usb.device" | "Usb.host" => vec!["vbus", "gnd", "dp", "dn"],
                _ => own.unwrap_or_default(),
            };
            if names.is_empty() || !p.pins.is_empty() {
                let what = format!("a `{}` port without `on`", p.proto);
                return Err(Failure::not_built(what, &p.at));
            }
            let roles = names.iter().map(|r| ((*r).to_owned(), (*r).to_owned()));
            pins.ports
                .insert(p.name.clone(), (String::new(), roles.collect()));
            continue;
        }
        let connector = match p.on.as_slice() {
            [name] if p.positions.is_none() && pins.parts.contains_key(name) => name.clone(),
            path => {
                let part = Part {
                    name: p.name.clone(),
                    count: None,
                    facet: path.to_vec(),
                    positions: p.positions,
                    fields: Vec::new(),
                    at: p.at.clone(),
                    ..Part::default()
                };
                let resolved = resolve(&part, board, facets)?;
                pins.parts.insert(p.name.clone(), resolved);
                p.name.clone()
            }
        };
        if p.pins.is_empty() {
            return Err(Failure::not_built("a port without `pins`", &p.at));
        }
        let facet = pins.facet(&connector, &p.at)?;
        let mut roles = BTreeMap::new();
        for (role, position) in &p.pins {
            if !facet.pins.contains(position) {
                return Err(unresolved(&format!("{connector}.{position}"), &p.at));
            }
            if roles.insert(role.clone(), position.clone()).is_some() {
                let what = format!("port role `{role}` bound twice");
                return Err(Failure::not_built(what, &p.at));
            }
        }
        pins.ports.insert(p.name.clone(), (connector, roles));
    }
    Ok(())
}

/// The edge ports with their bands, each value as written.
fn ports(list: &[Port], pins: &Pins) -> Result<BTreeMap<String, Value>, Failure> {
    let mut out = BTreeMap::new();
    for p in list {
        let (connector, roles) = &pins.ports[&p.name];
        let mut fields = BTreeMap::new();
        for f in &p.fields {
            let mut v = BTreeMap::from([("value".to_owned(), leaf(&f.value))]);
            if let Some(s) = &f.source {
                v.insert("source".to_owned(), leaf(s));
            }
            unique(&mut fields, &f.key, Value::Map(v), &f.at)?;
        }
        let roles = roles.iter().map(|(k, v)| (k.clone(), leaf(v))).collect();
        let v = map([
            ("connector", leaf(connector)),
            ("fields", Value::Map(fields)),
            ("pins", Value::Map(roles)),
            ("proto", leaf(&p.proto)),
        ]);
        out.insert(p.name.clone(), v);
    }
    Ok(out)
}

/// The parameters a std pattern takes: the name and whether it must be written.
fn parameters(pattern: &str) -> &'static [(&'static str, bool)] {
    match pattern {
        "chopper" => &[("r", true), ("high", true), ("low", true), ("driver", true)],
        _ => &[
            ("driver", true),
            ("high", true),
            ("low", true),
            ("recovery", false),
        ],
    }
}

fn argument<'a>(inst: &'a Inst, name: &str) -> &'a [String] {
    inst.args
        .iter()
        .find(|(k, _)| k == name)
        .map_or(&[], |(_, v)| v)
}

/// A parameter given twice is refused (`C53108 module_param_missing`, decision N14-M245).
pub(crate) fn twice(inst: &Inst, module: &str) -> Result<(), Failure> {
    let mut seen = BTreeSet::new();
    match inst.args.iter().find(|(k, _)| !seen.insert(k.as_str())) {
        Some((k, _)) => {
            let args = [
                ("inst", inst.name.as_str()),
                ("module", module),
                ("param", k),
            ];
            Err(Failure::user("C53108", &inst.at, &args))
        }
        None => Ok(()),
    }
}

/// Every part parameter of a std pattern names placed parts.
fn check_inst(inst: &Inst, pins: &Pins) -> Result<(), Failure> {
    if inst.pattern == "one_shot" {
        // Its parameters and rows are read by `one_shot::check_one_shots`.
        return Ok(());
    }
    let known = parameters(&inst.pattern);
    if let Some((k, _)) = inst
        .args
        .iter()
        .find(|(k, _)| known.iter().all(|p| p.0 != k))
    {
        let module = format!("std.{}", inst.pattern);
        let args = [
            ("inst", inst.name.as_str()),
            ("module", &module),
            ("param", k),
        ];
        return Err(Failure::user("C53108", &inst.at, &args));
    }
    twice(inst, &format!("std.{}", inst.pattern))?;
    let module = format!("std.{}", inst.pattern);
    for (name, required) in known {
        let words = argument(inst, name);
        let placed = *name == "recovery" || words.iter().all(|w| pins.parts.contains_key(w));
        if (*required && words.is_empty()) || !placed {
            let args = [
                ("inst", inst.name.as_str()),
                ("module", &module),
                ("param", name),
            ];
            return Err(Failure::user("C53108", &inst.at, &args));
        }
    }
    check_lengths(inst)
}

/// `high` and `low` name the same number of elements.
fn check_lengths(inst: &Inst) -> Result<(), Failure> {
    let high = crate::bridge_netlist::elements(inst, "high").len();
    let low = crate::bridge_netlist::elements(inst, "low").len();
    if high != low {
        let what = "`high` and `low` lists of different lengths";
        return Err(Failure::not_built(what, &inst.at));
    }
    Ok(())
}

/// The derived net roles of the std pattern instances (cuprite 7.3, 7.12): per channel `i` the
/// nets from the driver's gate output to the FET gate and the nets on the driver's PWM inputs, and
/// the chopper's two gate nets.
fn roles(board: &Board, pins: &Pins) -> Result<BTreeMap<String, Value>, Failure> {
    let nets = pin_nets(board, pins);
    let mut out = BTreeMap::new();
    for inst in &board.insts {
        check_inst(inst, pins)?;
        if inst.pattern == "one_shot" {
            continue;
        }
        let mut rows = BTreeMap::new();
        if inst.pattern == "chopper" {
            for (role, param) in [("brake_sink", "low"), ("brake_bypass", "high")] {
                let fet = &argument(inst, param)[0];
                let gate = chopper_gate(fet, pins, inst)?;
                if let Some(n) = nets.get(&(fet.clone(), gate)) {
                    rows.insert(role.to_owned(), leaf(n));
                }
            }
        }
        channel_roles(inst, pins, &nets, &mut rows)?;
        if !rows.is_empty() {
            out.insert(inst.name.clone(), Value::Map(rows));
        }
    }
    Ok(out)
}

/// The net of each pin that a net holds.
pub(crate) fn pin_nets(board: &Board, pins: &Pins) -> BTreeMap<(String, String), String> {
    let mut out = BTreeMap::new();
    for n in &board.nets {
        for m in &n.members {
            if let Ok(pin) = pins.physical(m) {
                out.insert(pin, n.name.clone());
            }
        }
    }
    out
}

fn chopper_gate(fet: &str, pins: &Pins, inst: &Inst) -> Result<String, Failure> {
    let facet = pins.facet(fet, &inst.at)?;
    facet.pin_roles.get("gate").cloned().ok_or_else(|| {
        let what = format!("a chopper FET `{fet}` whose facet names no `gate` pin role");
        Failure::not_built(what, &inst.at)
    })
}

/// The pin of channel `i` of a driver role: element `i` of a list, or the one pin for channel 0.
pub(crate) fn channel_pin<'a>(facet: &'a Facet, role: &str, i: usize) -> Option<&'a String> {
    match facet.pin_role_lists.get(role) {
        Some(list) => list.get(i),
        None => facet.pin_roles.get(role).filter(|_| i == 0),
    }
}

/// `gate_hi[i]`, `gate_lo[i]`, `pwm_hi[i]`, `pwm_lo[i]`; a role the driver's facet does not name
/// is absent.
fn channel_roles(
    inst: &Inst,
    pins: &Pins,
    nets: &BTreeMap<(String, String), String>,
    rows: &mut BTreeMap<String, Value>,
) -> Result<(), Failure> {
    let Some(driver) = argument(inst, "driver").first() else {
        return Ok(());
    };
    let facet = pins.facet(driver, &inst.at)?;
    for (param, out, gate_role, pwm_role, input) in [
        ("high", "gate_hi_out", "gate_hi", "pwm_hi", "pwm_hi_in"),
        ("low", "gate_lo_out", "gate_lo", "pwm_lo", "pwm_lo_in"),
    ] {
        for (i, element) in crate::bridge_netlist::elements(inst, param)
            .iter()
            .enumerate()
        {
            if let Some(pin) = channel_pin(&facet, input, i)
                && let Some(net) = nets.get(&(driver.clone(), pin.clone()))
            {
                rows.insert(format!("{pwm_role}[{i}]"), leaf(net));
            }
            // Paralleled FETs share one gate net: the first FET's path is the channel's.
            let Some(fet) = element.first() else {
                continue;
            };
            let gate = pins.facet(fet, &inst.at)?.pin_roles.get("gate").cloned();
            if let (Some(pin), Some(gate)) = (channel_pin(&facet, out, i), gate) {
                let from = (driver.clone(), pin.clone());
                if let Some(path) = gate_path(pins, nets, &from, &(fet.clone(), gate)) {
                    rows.insert(format!("{gate_role}[{i}]"), list(&path));
                }
            }
        }
    }
    Ok(())
}

/// The nets from pin `from` to pin `to`, through series two-pin passives, `from`'s end first.
fn gate_path(
    pins: &Pins,
    nets: &BTreeMap<(String, String), String>,
    from: &(String, String),
    to: &(String, String),
) -> Option<Vec<String>> {
    let goal = nets.get(to)?;
    let mut paths = vec![vec![nets.get(from)?.clone()]];
    let mut seen = BTreeSet::from([paths[0][0].clone()]);
    let mut at = 0;
    while let Some(path) = paths.get(at).cloned() {
        at += 1;
        let here = path.last()?;
        if here == goal {
            return Some(path);
        }
        for ((part, pin), _) in nets.iter().filter(|(_, n)| *n == here) {
            let Some(p) = pins.parts.get(part) else {
                continue;
            };
            let series = matches!(p.facet.class.as_str(), "resistor" | "ferrite" | "inductor");
            if !series || p.facet.pins.len() != 2 {
                continue;
            }
            for other in p.facet.pins.iter().filter(|o| *o != pin) {
                if let Some(n) = nets.get(&(part.clone(), other.clone()))
                    && seen.insert(n.clone())
                {
                    let mut next = path.clone();
                    next.push(n.clone());
                    paths.push(next);
                }
            }
        }
    }
    None
}

/// `identity` of the carry: `none`, or the strap pins and their levels.
fn identity(strap: Option<&Strap>, board: &Board, pins: &Pins) -> Result<Value, Failure> {
    let Some(s) = strap else {
        return Ok(leaf("none"));
    };
    for operand in &s.operands {
        let found = match operand.split_once('.') {
            Some((part, pin)) => pins
                .facet(part, &s.at)
                .is_ok_and(|f| f.pins.iter().any(|p| p == pin)),
            None => board.nets.iter().any(|n| n.name == *operand),
        };
        if !found {
            return Err(unresolved(operand, &s.at));
        }
    }
    if s.levels.len() != s.operands.len() {
        let what = "a strap identity without one level per operand";
        return Err(Failure::not_built(what, &s.at));
    }
    let v = map([("levels", list(&s.levels)), ("pins", list(&s.operands))]);
    Ok(map([("strap", v)]))
}

/// `bond` rows: each joins two declared references at a placed part.
fn bonds(board: &Board, pins: &Pins) -> Result<Vec<Value>, Failure> {
    let mut out = Vec::new();
    for b in &board.bonds {
        for r in [&b.a, &b.b] {
            if !board.refs.iter().any(|x| x.name == *r) {
                return Err(unresolved(r, &b.at));
            }
        }
        pins.facet(&b.at_part, &b.at)?;
        out.push(map([
            ("a", leaf(&b.a)),
            ("at", leaf(&b.at_part)),
            ("b", leaf(&b.b)),
        ]));
    }
    Ok(out)
}

/// The `---values` fields of the board.
fn values(board: &Board, pins: &mut Pins) -> Result<BTreeMap<String, Value>, Failure> {
    let [nets, rails, refs] = wiring(board, pins)?;
    let (unused, nc) = tied_off(board, pins)?;
    let mut parts = BTreeMap::new();
    let mut physical = BTreeMap::new();
    for (name, p) in &pins.parts {
        let footprint = p.facet.footprint.as_deref().unwrap_or("none");
        let mut row = BTreeMap::from([
            ("class".to_owned(), leaf(&p.facet.class)),
            ("identity".to_owned(), leaf(&p.identity)),
        ]);
        let mut copper = BTreeMap::from([
            ("footprint".to_owned(), leaf(footprint)),
            ("identity".to_owned(), leaf(&p.identity)),
        ]);
        let (facet_hash, package) = match &p.generic {
            None => (hash_value(p.facet.text.as_bytes()), leaf(&p.facet.package)),
            Some(g) => {
                row.insert("spec".to_owned(), g.spec());
                copper.insert("value".to_owned(), leaf(&g.value));
                (leaf("none"), leaf(&g.package))
            }
        };
        row.insert("facet_hash".to_owned(), facet_hash);
        copper.insert("package".to_owned(), package);
        parts.insert(name.clone(), Value::Map(row));
        physical.insert(name.clone(), Value::Map(copper));
    }
    // H_phys (cuprite 7.12, Locking): the copper, not the facet rows and not the firmware
    // settings.
    let bonds = bonds(board, pins)?;
    let mut copper = BTreeMap::from([
        ("nets".to_owned(), nets.clone()),
        ("parts".to_owned(), Value::Map(physical)),
        ("rails".to_owned(), rails.clone()),
        ("refs".to_owned(), refs.clone()),
    ]);
    if !bonds.is_empty() {
        copper.insert("bonds".to_owned(), Value::List(bonds.clone()));
    }
    let mut out: BTreeMap<String, Value> = [
        ("boot", boot(board, pins)?),
        ("h_phys", hash_value(Value::Map(copper).print().as_bytes())),
        ("identity", identity(board.identity.as_ref(), board, pins)?),
        ("nets", nets),
        ("parts", Value::Map(parts)),
        ("power_modes", power_modes(board, pins)?),
        ("rails", rails),
        ("refs", refs),
        ("unused", unused),
    ]
    .map(|(k, v)| (k.to_owned(), v))
    .into();
    for (key, value) in [
        ("mode_args", mode_args(board)),
        ("ports", ports(&board.ports, pins)?),
        ("roles", roles(board, pins)?),
        ("sense_chain", crate::chain::sense_chains(board, pins)?),
    ] {
        if !value.is_empty() {
            out.insert(key.to_owned(), Value::Map(value));
        }
    }
    if !bonds.is_empty() {
        out.insert("bonds".to_owned(), Value::List(bonds));
    }
    if !nc.is_empty() {
        let list = Value::List(nc.iter().map(|p| leaf(p)).collect());
        out.insert("nc".to_owned(), list);
    }
    Ok(out)
}

fn seal(board: &Board, request: Section, values: &BTreeMap<String, Value>) -> Carry {
    let version = env!("CARGO_PKG_VERSION");
    let request_hash = request_hash(
        &request,
        &ProducerId::new(PRODUCER, version),
        &NumericEnv::new(NUMERIC_ENV),
        PROFILE_V1,
    );
    let subject = format!("cuprite:{}@{}", board.name, board.rev);
    let producer = format!("{PRODUCER} {version}");
    let zero = format!("sha256:{}", "0".repeat(64));
    let mut header = Header::new();
    for (k, v) in [
        ("kind", "BoardNetlist@1"),
        ("subject", &subject),
        ("role", "value"),
        ("origin", "derived"),
        ("posture", "model_derived"),
        ("status", "ok"),
        ("claim_mode", "describes"),
        ("producer", &producer),
        ("profile", PROFILE_V1.0),
        ("numeric_env", NUMERIC_ENV),
        ("platform_scope", "any"),
        ("request_hash", &request_hash.to_prefixed()),
        ("hash", &zero),
        ("self_hash", &zero),
    ] {
        header.set(k, v);
    }
    let envelope = Envelope {
        computed_from: Some(Vec::new()),
        ..Envelope::default()
    };
    let mut carry = Carry::new(header, envelope);
    let mut section = Section::new();
    for (k, v) in values {
        section.insert(k, v.clone());
    }
    carry.set_section(SectionName::Request, Some(request));
    carry.set_section(SectionName::Values, Some(section));
    carry.seal();
    carry
}

/// Compile the board of `source` against the facet files of its packages, each given with
/// its package name (`lib.st`).
///
/// # Errors
/// [`Failure::User`] for a wrong source (the reader's codes, `R20201 name_unresolved` for a
/// part, pin, facet or state that does not exist, `C52201 pin_function_missing`); [`Failure::NotBuilt`]
/// for a construct the netlist is not built from yet.
// frob:tests crates/cuprite/cuprite-board/tests/netlist.rs::the_fields_quartzite_reads_match_the_authored_fixture
// frob:tests crates/cuprite/cuprite-board/tests/netlist.rs::connectivity_moves_h_phys_and_a_power_mode_does_not
pub fn compile_board(
    source: Source<'_>,
    packages: &[(&str, Source<'_>)],
) -> Result<Compiled, Failure> {
    let mut seen = None;
    compile_flat(source, packages, &mut seen).map_err(|f| match seen {
        Some((flat, origin)) => f.remapped(
            |line, col| origin.locate(&flat, source.text, line, col),
            |t| t.replace("__", "."),
        ),
        None => f,
    })
}

/// `compile_board`, leaving the flat text and where its names stand in `seen` once it is made.
#[allow(clippy::too_many_lines)]
fn compile_flat(
    source: Source<'_>,
    packages: &[(&str, Source<'_>)],
    seen: &mut Option<(String, crate::flat::Origin)>,
) -> Result<Compiled, Failure> {
    let mut facets: BTreeMap<&str, Vec<Facet>> = BTreeMap::new();
    let mut flat = None;
    let mut board;
    let mut module_waivers = 0_usize;
    let mut waived_insts: Vec<String> = Vec::new();
    let mut said = crate::module_says::Said::default();
    // One reader call serves both passes: the text as written, then the flat text.
    loop {
        let text = flat.as_ref().map_or(
            source.text,
            |f: &(String, Vec<String>, crate::flat::Origin)| f.0.as_str(),
        );
        board = read_board(Source {
            path: source.path,
            text,
        })?;
        if flat.is_some() {
            break;
        }
        module_waivers = board.module_insts.iter().map(|i| i.waivers.len()).sum();
        waived_insts = crate::e16::waived_instances(&board);
        said = crate::module_says::said(&board);
        crate::e16::check_waivers(&board)?;
        crate::names::check_names(&board)?;
        for (name, file) in packages {
            facets.entry(name).or_default().extend(read_facets(*file)?);
        }
        crate::module_scope::check(&board, &facets)?;
        crate::module_wire::check(&board, &facets)?;
        flat = crate::flat::flatten(source.text, &|scope, part, pin| {
            crate::module_wire::pin_of(&board, &facets, scope, part, pin)
        });
        if flat.is_none() {
            break;
        }
    }
    let was_flat = flat.is_some();
    let mut open = Vec::new();
    if let Some((text, shut, origin)) = flat {
        open = shut;
        *seen = Some((text, origin));
    }
    let mut pins = Pins {
        parts: BTreeMap::new(),
        placed: BTreeMap::new(),
        list: String::new(),
        ports: BTreeMap::new(),
        insts: board
            .module_insts
            .iter()
            .filter_map(|i| {
                let body = board
                    .modules
                    .iter()
                    .find(|m| m.name == i.module)?
                    .body
                    .as_ref()?;
                let ports = crate::names::port_roles(body);
                let ports = ports
                    .into_iter()
                    .filter(|(p, _)| body.ports.iter().any(|x| x.name == *p && x.on.is_empty()));
                Some((
                    i.name.clone(),
                    ports.map(|(p, r)| (p.to_owned(), r)).collect(),
                ))
            })
            .collect(),
        inst_optional: board
            .module_insts
            .iter()
            .filter_map(|i| {
                let body = board
                    .modules
                    .iter()
                    .find(|m| m.name == i.module)?
                    .body
                    .as_ref()?;
                let ports = body
                    .ports
                    .iter()
                    .filter(|x| x.on.is_empty())
                    .map(|x| (x.name.clone(), crate::unconnected::optional_roles(&x.proto)))
                    .collect();
                Some((i.name.clone(), ports))
            })
            .collect(),
        interface: board
            .uses
            .iter()
            .filter(|(_, path)| path.first().is_some_and(|p| p.starts_with("galena:")))
            .map(|(alias, _)| alias.clone())
            .collect(),
        inner: BTreeMap::new(),
    };
    for inst in &board.module_insts {
        let body = board
            .modules
            .iter()
            .find(|m| m.name == inst.module)
            .and_then(|m| m.body.as_ref());
        for part in body.iter().flat_map(|b| &b.parts) {
            if let Ok(resolved) = resolve(part, &board, &facets) {
                pins.inner
                    .insert(format!("{}.{}", inst.name, part.name), resolved);
            }
        }
    }
    let mut declared = BTreeSet::new();
    for part in &board.parts {
        let resolved = resolve(part, &board, &facets)?;
        if !declared.insert(part.name.clone()) {
            let what = format!("part `{}` declared twice", part.name);
            return Err(Failure::not_built(what, &part.at));
        }
        match part.count {
            None => {
                pins.parts.insert(part.name.clone(), resolved);
            }
            Some(n) => pins
                .parts
                .extend((0..n).map(|i| (format!("{}[{i}]", part.name), resolved.clone()))),
        }
    }
    bind_ports(&board, &facets, &mut declared, &mut pins)?;
    crate::names::check_pins(&board, &pins)?;
    check_refdes(&board, &pins)?;
    crate::facet_consistency::check_facet_consistency(&board, &pins, &facets)?;
    crate::axis::check_axes(&board, &pins)?;
    crate::rows::check_rows(&board)?;
    crate::case_space::check_case_space(&board, &pins)?;
    let notes = crate::one_shot::check_one_shots(&board, &pins)?;
    board.skipped.extend(notes);
    crate::af_conflict::check_af(&board, &pins)?;
    let erc_notes = crate::contention::check_contention(&mut board, &pins)?;
    crate::net_type::check_net_types(&board, &pins)?;
    let enable_facts = crate::enable::check_enables(&mut board, &pins)?;
    crate::rail_source::check_rail_sources(&mut board, &pins)?;
    crate::rail_source::check_power_in_railed(&board, &pins)?;
    crate::rail_source::check_dnc_floats(&board, &pins)?;
    crate::internal_node::check_internal_nodes(&board, &pins)?;
    let hand_written = board.nets.len();
    crate::bus::expand_buses(&mut board, &pins)?;
    crate::pull_path::check_pull_paths(&mut board, &pins)?;
    let undriven = crate::undriven::check_undriven(&board, &pins, hand_written, &open)?;
    let mut e10 = crate::spi_mode::check_spi_modes(&mut board, &pins)?;
    e10.extend(crate::i2c_addr::check_i2c_addresses(&board, &pins)?);
    let e12 = crate::ground_reference::check_ground_references(&mut board, &pins)?;
    let values = values(&board, &mut pins)?;
    let values = if was_flat { dotted(values) } else { values };
    crate::unconnected::check_unconnected(&mut board, &pins, hand_written, &open)?;
    crate::fpga_if::note_fpga_if(&mut board, &pins);
    let mut slots = BTreeMap::new();
    for part in board.parts.iter().filter(|p| !p.alternates.is_empty()) {
        slots.insert(part.name.clone(), members(part, &board, &facets)?);
    }
    let layout = model(&board, &pins, source.path, &slots);
    let mut notes = crate::chain::chain_notes(&board, &pins);
    notes.extend(erc_notes);

    let mut request = Section::new();
    request.insert("source", hash_value(source.text.as_bytes()));
    let deps = packages
        .iter()
        .map(|(name, file)| ((*name).to_owned(), hash_value(file.text.as_bytes())))
        .collect();
    request.insert("facets", Value::Map(deps));

    let complete = crate::erc::is_complete(&board);
    let mut erc = crate::erc::Erc {
        complete,
        ..crate::erc::Erc::default()
    };
    crate::pull_path::note_unproved(&board, &pins, &mut erc);
    for fact in &enable_facts {
        erc.unproved("E3", fact);
    }
    crate::untyped_value::note_unproved(&board, &mut erc)?;
    crate::bridge_netlist::note_bridges(&mut board, &pins, &mut erc)?;
    for fact in &crate::rail_source::missing_from(&board) {
        erc.unproved("E4", fact);
    }
    for fact in &undriven {
        erc.unproved("E2", fact);
    }
    for fact in &e12.unproved {
        erc.unproved("E12", fact);
    }
    for fact in &e10 {
        erc.unproved("E10", fact);
    }
    for fact in &crate::e15::check_probe_facts(&board) {
        erc.unproved("E15", fact);
    }
    for fact in &crate::e16::check_class_unread(&board, &pins, &waived_insts) {
        erc.unproved("E16", fact);
    }
    if erc.complete && !e12.subject {
        erc.empty_subject("E12");
    }
    if was_flat {
        let d = |t: &mut String| *t = t.replace("__", ".");
        board.skipped.iter_mut().for_each(d);
        notes.iter_mut().for_each(d);
        erc.unproved.iter_mut().for_each(|(_, y)| d(y));
    }
    board.skipped.extend(said.named);
    let waivers = module_waivers
        + board.waivers.len()
        + board.insts.iter().map(|i| i.waivers.len()).sum::<usize>()
        + board.buses.iter().map(|b| b.waivers.len()).sum::<usize>();
    Ok(Compiled {
        waivers,
        carry: seal(&board, request, &values),
        board: board.name,
        rev: board.rev,
        skipped: board.skipped,
        notes,
        layout,
        erc,
        unplaced: said.unplaced,
    })
}

/// A value with `__` read as `.` in every key and leaf: the flat board's names are paths.
fn dotted_value(v: &Value) -> Value {
    match v {
        Value::Map(m) => Value::Map(
            m.iter()
                .map(|(k, x)| (k.replace("__", "."), dotted_value(x)))
                .collect(),
        ),
        Value::List(l) => Value::List(l.iter().map(dotted_value).collect()),
        Value::Leaf(l) if l.text().contains("__") => {
            Value::leaf(&l.text().replace("__", ".")).unwrap_or_else(|_| v.clone())
        }
        Value::Leaf(_) => v.clone(),
    }
}

/// The values of the flat board with the names of the instances' paths.
fn dotted(values: BTreeMap<String, Value>) -> BTreeMap<String, Value> {
    values
        .into_iter()
        .map(|(k, v)| (k.replace("__", "."), dotted_value(&v)))
        .collect()
}

/// The `af` rows every pin has (cuprite 7.3, decision N14-C81).
pub(crate) const BUILT_IN_ROWS: [&str; 7] = [
    "gpio.in",
    "gpio.in_pu",
    "gpio.in_pd",
    "gpio.out",
    "gpio.od",
    "gpio.any",
    "analog",
];
