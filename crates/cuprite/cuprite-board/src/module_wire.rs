//! The five rules of a wire, read scope by scope (cuprite 7.3 "Two sides of one wire"), for
//! every module of the file, placed or not, and for the board:
//!
//! - (a) both sides of a wire say where it goes, and it ends at a pin: `C50101 unconnected_pin`;
//! - (b) a module joins nothing outside: `C53133 nets_joined_by_block`;
//! - (c) one kind, or `inherited`: `C53136 net_kind_conflict`, `C53138 net_type_missing`;
//! - (d) one list of sources: `C50401 supply_back_fed`;
//! - (e) what asks (`safe`, `edge`) agrees across the sides, `C53140 net_clauses_differ`; what
//!   excuses (`arbitrated_by`, `leak_allowed`, `assumed`) stands on the outermost side,
//!   `C53139 board_only_clause_in_module`; a ground against `safe(off: high)` is
//!   `C50201 undriven_input`.
//!
//! Before them, a pin in two nets of one scope (`C53146 pin_in_two_nets`), read on the pins as
//! written. Not read: a clause that carries a parameter of the module (the value of the
//! parameter is not put in), the optional roles of a proto written in the file (the scope is
//! then left alone), and the entries of a module other than `testpoint` when a net is asked
//! whether something names it.

use std::collections::{BTreeMap, BTreeSet};

use cuprite_front::{Board, Facet, Failure, Member, Part, Port, Pos, Unused};

use crate::netlist::resolve;
use crate::unconnected::{optional_roles, required_roles};

type Path = Vec<String>;
type Found = Vec<(Pos, Failure)>;

/// The first of `found` by place.
fn earliest(found: Found) -> Result<(), Failure> {
    match found.into_iter().min_by_key(|(at, _)| (at.line, at.col)) {
        Some((_, failure)) => Err(failure),
        None => Ok(()),
    }
}

/// One net, rail or reference of a scope.
struct Wire<'a> {
    name: &'a str,
    /// The kind of the net: `rail`, `ref`, a type, or empty where it is `inherited`.
    sort: String,
    name_at: &'a Pos,
    at: &'a Pos,
    /// The members in source order (a rail: its `from` entries first), each with its place.
    members: Vec<(Path, &'a Pos)>,
    frm: Vec<Path>,
    /// `safe ( off : high )`, tokens joined by one space; empty where not written.
    safe: String,
    edge: String,
    excuses: &'a [(String, Pos)],
}

/// One module body, or the board.
struct Scope<'a> {
    name: &'a str,
    body: &'a Board,
    is_module: bool,
    wires: Vec<Wire<'a>>,
    /// The pins of `unused { .. }: nc;`, each with its place.
    shut: BTreeMap<Path, &'a Pos>,
}

/// What a name of a scope is.
enum Kind<'a> {
    Part(&'a Part),
    Port(&'a Port),
    Inst,
    Std,
}

struct Ctx<'a> {
    file: &'a Board,
    facets: &'a BTreeMap<&'a str, Vec<Facet>>,
    scopes: Vec<Scope<'a>>,
    by_module: BTreeMap<&'a str, usize>,
    files: BTreeSet<&'a str>,
}

/// One side of a net inside: where the role is written, the scope and net, the instance.
struct Inner<'a> {
    at: &'a Pos,
    scope: usize,
    wire: usize,
    inst: &'a str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Word {
    Sort,
    Safe,
    Edge,
}

fn path_of(m: &Member) -> Path {
    let mut path = vec![m.part.clone()];
    if !m.pin.is_empty() {
        path.extend(m.pin.split('.').map(str::to_owned));
    }
    path
}

fn members_of<'a>(list: &[&'a Member]) -> Vec<(Path, &'a Pos)> {
    list.iter().map(|m| (path_of(m), &m.at)).collect()
}

fn safe_text(level: Option<&String>) -> String {
    level
        .map(|l| format!("safe ( off : {l} )"))
        .unwrap_or_default()
}

/// The wires of a body in source order.
fn wires_of(body: &Board) -> Vec<Wire<'_>> {
    let mut out = Vec::new();
    for n in &body.nets {
        let list: Vec<&Member> = n.members.iter().collect();
        out.push(Wire {
            name: &n.name,
            sort: if n.ty == "inherited" {
                String::new()
            } else {
                n.ty.clone()
            },
            name_at: &n.name_at,
            at: &n.at,
            members: members_of(&list),
            frm: Vec::new(),
            safe: safe_text(n.safe.as_ref()),
            edge: n.clauses.edge.clone().unwrap_or_default(),
            excuses: &n.clauses.excuses,
        });
    }
    for r in &body.rails {
        let list: Vec<&Member> = r.pins().collect();
        out.push(Wire {
            name: &r.name,
            sort: "rail".to_owned(),
            name_at: &r.name_at,
            at: &r.at,
            members: members_of(&list),
            frm: r.feeds().map(path_of).collect(),
            safe: safe_text(r.safe.as_ref()),
            edge: r.clauses.edge.clone().unwrap_or_default(),
            excuses: &r.clauses.excuses,
        });
    }
    for r in &body.refs {
        let list: Vec<&Member> = r.members.iter().collect();
        out.push(Wire {
            name: &r.name,
            sort: "ref".to_owned(),
            name_at: &r.name_at,
            at: &r.at,
            members: members_of(&list),
            frm: Vec::new(),
            safe: String::new(),
            edge: String::new(),
            excuses: &[],
        });
    }
    out.sort_by_key(|w| (w.at.line, w.at.col));
    out
}

fn shut_of(body: &Board) -> BTreeMap<Path, &Pos> {
    let mut out = BTreeMap::new();
    for u in &body.unused {
        if let Unused::Nc(list) = u {
            for m in list {
                out.entry(path_of(m)).or_insert(&m.at);
            }
        }
    }
    out
}

fn scope_of<'a>(name: &'a str, body: &'a Board, is_module: bool) -> Scope<'a> {
    Scope {
        name,
        body,
        is_module,
        wires: wires_of(body),
        shut: shut_of(body),
    }
}

fn at_of(p: &Pos) -> (u32, u32) {
    (p.line, p.col)
}

/// The pretty form of a clause for a message: `safe(off: high)`.
fn pretty(text: &str) -> String {
    text.replace(" ( ", "(")
        .replace(" : ", ": ")
        .replace(" )", ")")
}

fn dotted(path: &[String]) -> String {
    path.join(".")
}

impl<'a> Ctx<'a> {
    fn new(file: &'a Board, facets: &'a BTreeMap<&'a str, Vec<Facet>>) -> Self {
        let mut scopes = Vec::new();
        let mut by_module = BTreeMap::new();
        for m in &file.modules {
            if let Some(body) = &m.body {
                by_module.insert(m.name.as_str(), scopes.len());
                scopes.push(scope_of(&m.name, body, true));
            }
        }
        scopes.push(scope_of(&file.name, file, false));
        let files = file
            .uses
            .iter()
            .filter(|(_, path)| path.first().is_some_and(|p| p.contains(':')))
            .map(|(alias, _)| alias.as_str())
            .collect();
        Ctx {
            file,
            facets,
            scopes,
            by_module,
            files,
        }
    }

    fn kind(&self, si: usize, root: &str) -> Option<Kind<'a>> {
        let body = self.scopes[si].body;
        for p in &body.parts {
            let found = match p.count {
                Some(n) => (0..n).any(|i| root == format!("{}[{i}]", p.name)),
                None => p.name == root,
            };
            if found {
                return Some(Kind::Part(p));
            }
        }
        if let Some(p) = body.ports.iter().find(|p| p.name == root) {
            return Some(Kind::Port(p));
        }
        if body.module_insts.iter().any(|i| i.name == root) {
            return Some(Kind::Inst);
        }
        body.insts
            .iter()
            .any(|i| i.name == root)
            .then_some(Kind::Std)
    }

    /// A port of the module itself: its roles lead outside.
    fn is_own(&self, si: usize, root: &str) -> bool {
        self.scopes[si].is_module
            && matches!(self.kind(si, root), Some(Kind::Port(p)) if p.on.is_empty())
    }

    fn is_inst(&self, si: usize, root: &str) -> bool {
        matches!(self.kind(si, root), Some(Kind::Inst))
    }

    /// The (required, optional) roles of a port, unless its proto is written in the file.
    fn roles(&self, port: &Port) -> Option<(Vec<&'static str>, Vec<&'static str>)> {
        let head = port.proto.split('.').next().unwrap_or("");
        if self.file.protos.iter().any(|p| p.name == head) {
            return None;
        }
        let need = required_roles(&port.proto)?;
        Some((need.to_vec(), optional_roles(&port.proto).to_vec()))
    }

    /// The wire of the scope that holds the member `q`.
    fn holder(&self, si: usize, q: &[String]) -> Option<usize> {
        self.scopes[si]
            .wires
            .iter()
            .position(|w| w.members.iter().any(|(m, _)| m == q))
    }

    /// The nets inside that net `wi` of scope `si` meets.
    fn within(&self, si: usize, wi: usize) -> Vec<Inner<'a>> {
        let mut out: Vec<Inner<'a>> = Vec::new();
        for (q, at) in &self.scopes[si].wires[wi].members {
            let Some(inst) = self.scopes[si]
                .body
                .module_insts
                .iter()
                .find(|i| i.name == q[0])
            else {
                continue;
            };
            let Some(&mi) = self.by_module.get(inst.module.as_str()) else {
                continue;
            };
            let Some(n) = self.holder(mi, &q[1..]) else {
                continue;
            };
            if !out.iter().any(|k| k.inst == inst.name && k.wire == n) {
                out.push(Inner {
                    at,
                    scope: mi,
                    wire: n,
                    inst: &inst.name,
                });
            }
        }
        out
    }

    fn own_text(&self, si: usize, wi: usize, word: Word) -> &str {
        let w = &self.scopes[si].wires[wi];
        match word {
            Word::Sort => &w.sort,
            Word::Safe => &w.safe,
            Word::Edge => &w.edge,
        }
    }

    /// What the net, or the sides inside it, write: its kind or its clause; empty for nothing.
    fn said(&self, si: usize, wi: usize, word: Word) -> String {
        let own = self.own_text(si, wi, word);
        if !own.is_empty() {
            return own.to_owned();
        }
        for inner in self.within(si, wi) {
            let s = self.said(inner.scope, inner.wire, word);
            if !s.is_empty() {
                return s;
            }
        }
        String::new()
    }

    /// The pins of the net at and below this side, each once, with the scope they stand in.
    fn pins_on(&self, si: usize, wi: usize) -> Vec<(usize, Path)> {
        let mut seen: Vec<&Path> = Vec::new();
        let mut out = Vec::new();
        for (q, _) in &self.scopes[si].wires[wi].members {
            let pin = self.files.contains(q[0].as_str())
                || (self.kind(si, &q[0]).is_some()
                    && !self.is_inst(si, &q[0])
                    && !self.is_own(si, &q[0]));
            if pin && !seen.contains(&q) {
                seen.push(q);
                out.push((si, q.clone()));
            }
        }
        for inner in self.within(si, wi) {
            out.extend(self.pins_on(inner.scope, inner.wire));
        }
        out
    }

    /// The kind of a pin of a part, and whether it is one that makes its net `safe`.
    fn pin_info(&self, part: &Part, pin: &str) -> (String, bool) {
        pin_info(part, self.file, self.facets, pin)
    }

    /// The supply role that `<port>.v` reads.
    fn supply(&self, port: &Port) -> Option<&'static str> {
        let (need, _) = self.roles(port)?;
        let role = match port.proto.split('.').next().unwrap_or("") {
            "Power" => "vin",
            "Usb" => "vbus",
            _ => return None,
        };
        need.contains(&role).then_some(role)
    }

    /// Whether an entry of the module, or of one inside, names the net, or a side asks of it.
    fn named(&self, si: usize, wi: usize) -> bool {
        let w = &self.scopes[si].wires[wi];
        if self.entry_names(si, wi) || !w.safe.is_empty() || !w.edge.is_empty() {
            return true;
        }
        self.within(si, wi)
            .iter()
            .any(|i| self.named(i.scope, i.wire))
    }

    fn entry_names(&self, si: usize, wi: usize) -> bool {
        let w = &self.scopes[si].wires[wi];
        for row in &self.scopes[si].body.testpoint_rows {
            let Some(net) = &row.net else {
                continue;
            };
            let q: Path = net.split('.').map(str::to_owned).collect();
            if q[0] == w.name {
                return true;
            }
            for k in [2, 3] {
                if q.len() >= k && self.holder(si, &q[..k]) == Some(wi) {
                    return true;
                }
            }
            if self.names_by_supply(si, wi, &q) {
                return true;
            }
        }
        false
    }

    fn names_by_supply(&self, si: usize, wi: usize, q: &[String]) -> bool {
        let Some(Kind::Port(p)) = self.kind(si, &q[0]) else {
            return false;
        };
        if !self.is_own(si, &q[0]) || q.get(1).map(String::as_str) != Some("v") {
            return false;
        }
        let Some((need, extra)) = self.roles(p) else {
            return false;
        };
        if need.contains(&"v") || extra.contains(&"v") {
            return false;
        }
        match self.supply(p) {
            Some(role) => self.holder(si, &[q[0].clone(), role.to_owned()]) == Some(wi),
            None => false,
        }
    }

    /// Behind `nc` outside the net goes to `nc` whole: at most one pin, which may be left open,
    /// and nobody asks for or names the net.
    fn melts(&self, si: usize, wi: usize) -> bool {
        let pins = self.pins_on(si, wi);
        if pins.len() > 1 || self.named(si, wi) {
            return false;
        }
        for (v, q) in &pins {
            let Some(Kind::Part(part)) = self.kind(*v, &q[0]) else {
                continue;
            };
            let (kind, control) = self.pin_info(part, &dotted(&q[1..]));
            if kind == "power_in" || kind == "ground" || control {
                return false;
            }
        }
        true
    }

    /// The pins that feed the member `q` of the scope, seen from it.
    fn feeds(&self, si: usize, q: &[String]) -> Vec<String> {
        if self.is_own(si, &q[0]) {
            return Vec::new();
        }
        if !self.is_inst(si, &q[0]) {
            return vec![dotted(q)];
        }
        let got = self.behind(si, q);
        let mut out: Vec<String> = Vec::new();
        for x in got {
            let full = format!("{}.{x}", q[0]);
            if !out.contains(&full) {
                out.push(full);
            }
        }
        out
    }

    /// The pins, inside the instance of `q[0]`, that feed its member `q[1..]`.
    fn behind(&self, si: usize, q: &[String]) -> Vec<String> {
        let Some(inst) = self.scopes[si]
            .body
            .module_insts
            .iter()
            .find(|i| i.name == q[0])
        else {
            return Vec::new();
        };
        let Some(&mi) = self.by_module.get(inst.module.as_str()) else {
            return Vec::new();
        };
        let Some(n) = self.holder(mi, &q[1..]) else {
            return Vec::new();
        };
        let w = &self.scopes[mi].wires[n];
        let mut got = Vec::new();
        if w.sort == "rail" {
            for g in &w.frm {
                got.extend(self.feeds(mi, g));
            }
            return got;
        }
        for (g, _) in &w.members {
            if self.feeding(mi, g) {
                got.extend(self.feeds(mi, g));
            }
        }
        got
    }

    /// Whether the member `g` of a scope can feed the net it stands in.
    fn feeding(&self, si: usize, g: &[String]) -> bool {
        match self.kind(si, &g[0]) {
            Some(Kind::Inst) => true,
            Some(Kind::Part(part)) => self.pin_info(part, &dotted(&g[1..])).0 == "power_out",
            _ => false,
        }
    }
}

// ---- C53146

/// A pin in two nets of one scope, on the pins as written.
fn pins_twice(ctx: &Ctx<'_>) -> Found {
    let mut out = Vec::new();
    for (si, s) in ctx.scopes.iter().enumerate() {
        let mut all: Vec<(&str, &Path, &Pos)> = Vec::new();
        for w in &s.wires {
            all.extend(w.members.iter().map(|(q, at)| (w.name, q, *at)));
        }
        all.extend(s.shut.iter().map(|(q, at)| ("unused { .. }: nc", q, *at)));
        all.retain(|(_, q, _)| ctx.kind(si, &q[0]).is_some() || ctx.files.contains(q[0].as_str()));
        out.extend(twice_in(&all));
    }
    out
}

fn twice_in(all: &[(&str, &Path, &Pos)]) -> Found {
    let mut sorted: Vec<&(&str, &Path, &Pos)> = all.iter().collect();
    sorted.sort_by_key(|(_, _, at)| at_of(at));
    let mut first: BTreeMap<&Path, (&str, &Pos)> = BTreeMap::new();
    let mut out = Vec::new();
    for (list, q, at) in sorted {
        match first.get(q) {
            Some((was, _)) if was == list => {}
            Some((was, was_at)) => {
                let pin = dotted(q);
                let (a, b) = (
                    format!("{}:{}", was_at.line, was_at.col),
                    format!("{}:{}", at.line, at.col),
                );
                let args = [
                    ("pin", pin.as_str()),
                    ("net a", *was),
                    ("net b", *list),
                    ("line a", a.as_str()),
                    ("line b", b.as_str()),
                ];
                out.push(((*at).clone(), Failure::user("C53146", at, &args)));
            }
            None => {
                first.insert(q, (list, at));
            }
        }
    }
    out
}

// ---- the rules

fn unconnected(role: &str, port: &str, scope: &str, at: &Pos) -> (Pos, Failure) {
    let pin = format!("{port}.{role}");
    let args = [
        ("pin", pin.as_str()),
        ("part", scope),
        ("role", role),
        ("port", port),
        ("net", scope),
    ];
    (at.clone(), Failure::user("C50101", at, &args))
}

/// (a), the inner side: a required role of a port of the module that no net holds.
fn own_ports(ctx: &Ctx<'_>, si: usize, out: &mut Found) {
    let s = &ctx.scopes[si];
    if !s.is_module {
        return;
    }
    for p in s.body.ports.iter().filter(|p| p.on.is_empty()) {
        let Some((need, _)) = ctx.roles(p) else {
            continue;
        };
        for r in need {
            let q = vec![p.name.clone(), r.to_owned()];
            if ctx.holder(si, &q).is_none() && !s.shut.contains_key(&q) {
                out.push(unconnected(r, &p.name, s.name, &p.name_at));
            }
        }
    }
}

/// (a), both sides of one port of an instance.
fn port_sides(ctx: &Ctx<'_>, si: usize, inst: &str, inst_at: &Pos, mi: usize, out: &mut Found) {
    let (u, m) = (&ctx.scopes[si], &ctx.scopes[mi]);
    for p in m.body.ports.iter().filter(|p| p.on.is_empty()) {
        let Some((need, extra)) = ctx.roles(p) else {
            continue;
        };
        for r in need.iter().chain(&extra) {
            let o = vec![inst.to_owned(), p.name.clone(), (*r).to_owned()];
            let i = vec![p.name.clone(), (*r).to_owned()];
            let outer = ctx.holder(si, &o);
            let seen_out = outer.is_some() || u.shut.contains_key(&o);
            let inner = ctx.holder(mi, &i);
            let seen_in = inner.is_some() || m.shut.contains_key(&i);
            if !seen_out && (need.contains(r) || inner.is_some()) {
                out.push(unconnected(&dotted(&o[1..]), inst, u.name, inst_at));
            }
            if !seen_in && extra.contains(r) && outer.is_some() {
                out.push(unconnected(r, &p.name, m.name, &p.name_at));
            }
        }
    }
}

/// (b): the members outside that one net of the module meets, in source order.
fn outside_of<'a>(
    ctx: &Ctx<'a>,
    si: usize,
    inst: &str,
    mi: usize,
    n: usize,
) -> Vec<(&'a Pos, usize)> {
    let mut out = Vec::new();
    let inner = &ctx.scopes[mi].wires[n];
    for (wi, x) in ctx.scopes[si].wires.iter().enumerate() {
        for (q, at) in &x.members {
            if q[0] == inst && inner.members.iter().any(|(k, _)| k[..] == q[1..]) {
                out.push((*at, wi));
            }
        }
    }
    out.sort_by_key(|(at, _)| at_of(at));
    out
}

fn joined_by_block(ctx: &Ctx<'_>, si: usize, inst: &str, mi: usize, n: usize, out: &mut Found) {
    let found = outside_of(ctx, si, inst, mi, n);
    let Some((_, first)) = found.first() else {
        return;
    };
    let (u, m) = (&ctx.scopes[si], &ctx.scopes[mi]);
    for (at, wi) in &found[1..] {
        if wi != first {
            let args = [
                ("inst", inst),
                ("a", u.wires[*first].name),
                ("b", u.wires[*wi].name),
                ("scope", u.name),
                ("net", m.wires[n].name),
                ("module", m.name),
            ];
            out.push(((*at).clone(), Failure::user("C53133", at, &args)));
            return;
        }
    }
}

/// `C53138 net_type_missing`, its example filled with the pin that leads outside.
fn type_missing_at(net: &str, key: &[String], at: &Pos) -> Failure {
    let inst = if key[0].is_empty() { "inst" } else { &key[0] };
    let role = key[2..].join(".");
    let args = [
        ("net", net),
        ("name", net),
        ("type", "push_pull"),
        ("inst", inst),
        ("port", &key[1]),
        ("role", &role),
    ];
    Failure::user("C53138", at, &args)
}

/// (c): nothing outside the instance, nothing said inside.
fn type_missing(ctx: &Ctx<'_>, si: usize, inst: &str, mi: usize, n: usize, out: &mut Found) {
    let (u, m) = (&ctx.scopes[si], &ctx.scopes[mi]);
    let mut shut: Vec<(&Pos, Vec<String>)> = Vec::new();
    for (k, _) in &m.wires[n].members {
        let mut key = vec![inst.to_owned()];
        key.extend(k.iter().cloned());
        if let Some(at) = u.shut.get(&key)
            && ctx.is_own(mi, &k[0])
        {
            shut.push((at, key));
        }
    }
    let Some((at, key)) = shut.iter().min_by_key(|(p, _)| at_of(p)) else {
        return;
    };
    let nothing_outside = outside_of(ctx, si, inst, mi, n).is_empty();
    if nothing_outside && ctx.said(mi, n, Word::Sort).is_empty() && !ctx.melts(mi, n) {
        out.push(((*at).clone(), type_missing_at(m.wires[n].name, key, at)));
    }
}

/// The three rules that read one instance and its module.
fn pair(ctx: &Ctx<'_>, si: usize, inst: &cuprite_front::ModuleInst, out: &mut Found) {
    let Some(&mi) = ctx.by_module.get(inst.module.as_str()) else {
        return;
    };
    port_sides(ctx, si, &inst.name, &inst.name_at, mi, out);
    for n in 0..ctx.scopes[mi].wires.len() {
        joined_by_block(ctx, si, &inst.name, mi, n, out);
        type_missing(ctx, si, &inst.name, mi, n, out);
    }
}

/// (c) and (e): the sides that write a word write the same.
fn same_word(ctx: &Ctx<'_>, si: usize, wi: usize, word: Word, out: &mut Found) {
    let mut is_ = ctx.own_text(si, wi, word).to_owned();
    for inner in ctx.within(si, wi) {
        let s = ctx.said(inner.scope, inner.wire, word);
        if !s.is_empty() && !is_.is_empty() && s != is_ {
            out.push(differ(ctx, (si, wi), &inner, word, (&is_, &s)));
            break;
        }
        if is_.is_empty() {
            is_ = s;
        }
    }
}

fn differ(
    ctx: &Ctx<'_>,
    (si, wi): (usize, usize),
    inner: &Inner<'_>,
    word: Word,
    (a, b): (&str, &str),
) -> (Pos, Failure) {
    let (u, m) = (&ctx.scopes[si], &ctx.scopes[inner.scope]);
    let (outer, within) = (u.wires[wi].name, m.wires[inner.wire].name);
    let (a, b) = (pretty(a), pretty(b));
    let code = if word == Word::Sort {
        "C53136"
    } else {
        "C53140"
    };
    let args = [
        ("a", outer),
        ("scope", u.name),
        ("net", within),
        ("module", m.name),
        ("kind a", a.as_str()),
        ("kind b", b.as_str()),
        ("clause a", a.as_str()),
        ("clause b", b.as_str()),
    ];
    (inner.at.clone(), Failure::user(code, inner.at, &args))
}

/// (c): an `inherited` net with no port that leads outside.
fn inherited_alone(ctx: &Ctx<'_>, si: usize, wi: usize, port: bool, out: &mut Found) {
    let x = &ctx.scopes[si].wires[wi];
    if x.sort.is_empty() && !port {
        let key = [String::new(), "port".to_owned(), "role".to_owned()];
        out.push((x.name_at.clone(), type_missing_at(x.name, &key, x.name_at)));
    }
}

/// (e): a ground is always low, so `safe(off: high)` fails against it.
fn against_level(ctx: &Ctx<'_>, si: usize, wi: usize, out: &mut Found) {
    let x = &ctx.scopes[si].wires[wi];
    let bad = "safe ( off : high )";
    let mut facts: Vec<(String, String, (u32, u32))> =
        vec![(x.sort.clone(), x.safe.clone(), (0, 0))];
    for i in ctx.within(si, wi) {
        let (sort, safe) = (
            ctx.said(i.scope, i.wire, Word::Sort),
            ctx.said(i.scope, i.wire, Word::Safe),
        );
        facts.push((sort, safe, at_of(i.at)));
    }
    let sorts: BTreeSet<&str> = facts
        .iter()
        .map(|f| f.0.as_str())
        .filter(|s| !s.is_empty())
        .collect();
    let only_ref = sorts.len() == 1 && sorts.contains("ref");
    let asks = facts.iter().any(|f| f.1 == bad);
    let both = facts.iter().any(|f| f.0 == "ref" && f.1 == bad);
    if !(only_ref && asks && !both) {
        return;
    }
    let ref_at = facts.iter().find(|f| f.0 == "ref").map(|f| f.2);
    let bad_at = facts.iter().find(|f| f.1 == bad).map(|f| f.2);
    let (Some(a), Some(b)) = (ref_at, bad_at) else {
        return;
    };
    let (line, col) = a.max(b);
    let at = Pos {
        path: x.name_at.path.clone(),
        line,
        col,
    };
    let args = [
        ("net", x.name),
        ("mode", "firmware_absent"),
        ("pin", "safe(off: high)"),
        ("connector", x.name),
    ];
    out.push((at.clone(), Failure::user("C50201", &at, &args)));
}

/// (e): what excuses stands on the outermost side.
fn excuses(ctx: &Ctx<'_>, si: usize, wi: usize, out: &mut Found) {
    let (u, x) = (&ctx.scopes[si], &ctx.scopes[si].wires[wi]);
    for word in ["arbitrated_by", "leak_allowed", "assumed"] {
        let Some((_, at)) = x.excuses.iter().rev().find(|(w, _)| w == word) else {
            continue;
        };
        let args = [("clause", word), ("net", x.name), ("module", u.name)];
        out.push((at.clone(), Failure::user("C53139", at, &args)));
    }
}

/// (a): a net whose pins are all `nc` inside.
fn comes_to_no_pin(ctx: &Ctx<'_>, si: usize, wi: usize, out: &mut Found) {
    let x = &ctx.scopes[si].wires[wi];
    if !x.members.is_empty() && ctx.pins_on(si, wi).is_empty() {
        out.push(unconnected("", x.name, ctx.scopes[si].name, x.name_at));
    }
}

/// (d): the sources of a rail.
fn sources(ctx: &Ctx<'_>, si: usize, wi: usize, out: &mut Found) {
    let x = &ctx.scopes[si].wires[wi];
    for (q, at) in &x.members {
        if x.frm.contains(q) && ctx.is_inst(si, &q[0]) && ctx.feeds(si, q).is_empty() {
            let why = format!("nothing behind `{}` feeds `{}`", dotted(q), x.name);
            out.push((
                (*at).clone(),
                Failure::user("C50401", at, &[("cause", &why)]),
            ));
        }
    }
    let named: BTreeSet<String> = x.frm.iter().flat_map(|f| ctx.feeds(si, f)).collect();
    for (q, at) in &x.members {
        if x.frm.contains(q) || !ctx.is_inst(si, &q[0]) {
            continue;
        }
        if !ctx.feeds(si, q).iter().all(|f| named.contains(f)) {
            let why = format!("`{}` feeds `{}` too", dotted(q), x.name);
            out.push((
                (*at).clone(),
                Failure::user("C50401", at, &[("cause", &why)]),
            ));
        }
    }
}

/// One net of a scope against the sides inside it.
fn one_wire(ctx: &Ctx<'_>, si: usize, wi: usize, out: &mut Found) {
    let x = &ctx.scopes[si].wires[wi];
    let port = x
        .members
        .iter()
        .any(|(q, _)| !ctx.files.contains(q[0].as_str()) && ctx.is_own(si, &q[0]));
    same_word(ctx, si, wi, Word::Sort, out);
    inherited_alone(ctx, si, wi, port, out);
    same_word(ctx, si, wi, Word::Safe, out);
    same_word(ctx, si, wi, Word::Edge, out);
    against_level(ctx, si, wi, out);
    if port {
        excuses(ctx, si, wi, out);
    } else {
        comes_to_no_pin(ctx, si, wi, out);
    }
    if x.sort == "rail" {
        sources(ctx, si, wi, out);
    }
}

/// The rules of one scope.
fn scope_sides(ctx: &Ctx<'_>, si: usize, out: &mut Found) {
    own_ports(ctx, si, out);
    for inst in &ctx.scopes[si].body.module_insts {
        pair(ctx, si, inst, out);
    }
    for wi in 0..ctx.scopes[si].wires.len() {
        one_wire(ctx, si, wi, out);
    }
}

/// The waiver failures that a module body kept for after its wires.
fn deferred(ctx: &Ctx<'_>) -> Result<(), Failure> {
    let mut found: Vec<(&Pos, &Failure)> = Vec::new();
    for s in ctx.scopes.iter().filter(|s| s.is_module) {
        found.extend(
            s.body
                .nets
                .iter()
                .flat_map(|n| n.late.iter().map(|f| (&n.at, f))),
        );
        found.extend(
            s.body
                .rails
                .iter()
                .flat_map(|r| r.late.iter().map(|f| (&r.at, f))),
        );
    }
    match found.into_iter().min_by_key(|(at, _)| at_of(at)) {
        Some((_, failure)) => Err(failure.clone()),
        None => Ok(()),
    }
}

/// The kind of a pin of a part, and whether it is one that makes its net `safe`.
pub(crate) fn pin_info(
    part: &Part,
    file: &Board,
    facets: &BTreeMap<&str, Vec<Facet>>,
    pin: &str,
) -> (String, bool) {
    let Ok(resolved) = resolve(part, file, facets) else {
        return (String::new(), false);
    };
    if resolved.generic.is_some() {
        let fet = part.facet.get(1).is_some_and(|c| c == "fet");
        return ("passive".to_owned(), fet && pin == "g");
    }
    let facet = &resolved.facet;
    let kind = facet
        .pin_attrs
        .get(pin)
        .map(|a| a.kind.clone())
        .unwrap_or_default();
    let enable = facet.pin_attrs.get(pin).is_some_and(|a| a.role == "enable");
    let roles = ["gate", "base", "enable_in"];
    let control = roles
        .iter()
        .any(|r| facet.pin_roles.get(*r).is_some_and(|p| p == pin));
    (kind, enable || control)
}

/// The kind of a pin of a part of a scope (`""` for the board), looked up by name.
pub(crate) fn pin_of(
    file: &Board,
    facets: &BTreeMap<&str, Vec<Facet>>,
    scope: &str,
    part: &str,
    pin: &str,
) -> (String, bool) {
    let body = if scope.is_empty() {
        Some(file)
    } else {
        file.modules
            .iter()
            .find(|m| m.name == scope)
            .and_then(|m| m.body.as_deref())
    };
    body.and_then(|b| b.parts.iter().find(|p| p.name == part))
        .map_or((String::new(), false), |p| pin_info(p, file, facets, pin))
}

/// The five rules of a wire on every scope of the file.
///
/// # Errors
/// `C53146`, then `C50101`, `C53133`, `C53136`, `C53138`, `C53139`, `C53140`, `C50201` and
/// `C50401`, the first by place of those found; then a waiver failure kept from a module body.
pub(crate) fn check(file: &Board, facets: &BTreeMap<&str, Vec<Facet>>) -> Result<(), Failure> {
    let ctx = Ctx::new(file, facets);
    earliest(pins_twice(&ctx))?;
    let mut found = Vec::new();
    for si in 0..ctx.scopes.len() {
        scope_sides(&ctx, si, &mut found);
    }
    earliest(found)?;
    deferred(&ctx)
}
