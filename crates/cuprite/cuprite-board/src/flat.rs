//! The flat board (cuprite 7.3, "The flat board"): a function from the board as read to a board
//! without instances. The step works on the text of the file and gives the text of the flat
//! board, which the netlist is then built from; `__` stands in a name where the tool writes `.`
//! (`ch_a__rs` for `ch_a.rs`), and the caller maps it back.
//!
//! `None` means the file is left as it was read: no instance to expand, a form that is not read
//! here (a `proto` in the file, a `series` or `bus` entry, `part .. = select`), or a module that
//! is missing. Names, ports and the rules of a wire are checked before this step runs.

#![allow(clippy::many_single_char_names)] // short names for the spans, modules and pins of one walk

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::flat_entry::analyse;
use crate::flat_read::{Decl, K, P, Parsed, parse, path_at, toks};
use crate::unconnected::{optional_roles, required_roles};

/// The kind of a pin of a part of a scope (by scope name, part name, pin), and whether it
/// makes its net `safe`.
#[derive(Clone, Copy)]
pub(crate) struct Info<'a> {
    /// The board as first read.
    pub(crate) board: &'a cuprite_front::Board,
    /// The facets of the packages.
    pub(crate) facets: &'a BTreeMap<&'a str, Vec<cuprite_front::Facet>>,
}

type Path = Vec<String>;
type Args = BTreeMap<String, String>;
/// A pin of a net on the flat board: part, pin, what stands behind it.
type Pin = (String, String, String);

const ASKS: [&str; 2] = ["edge", "safe"];
const OPS: [&str; 5] = ["+", "-", "*", "/", "+/-"];

/// One module or the board, read once.
#[derive(Default)]
struct Scope {
    key: String,
    body: Vec<Decl>,
    nets: Vec<usize>,
    insts: Vec<usize>,
    has: BTreeMap<String, usize>,
    own: BTreeSet<usize>,
    shut: Vec<Path>,
    made: BTreeSet<String>,
    entries: Vec<usize>,
}

/// A net of the flat board.
struct Net {
    name: String,
    sort: String,
    role: String,
    frm: Vec<String>,
    said: BTreeMap<String, String>,
    members: Vec<Pin>,
}

/// A part of the flat board: path, kind, record, tail, count, head word.
struct PartRow {
    path: String,
    of: String,
    rec: String,
    tail: String,
    count: String,
    head: String,
}

/// What the flat board holds so far.
#[derive(Default)]
struct Out {
    parts: Vec<PartRow>,
    ports: Vec<[String; 4]>,
    nets: Vec<Net>,
    open: Vec<(String, String)>,
    /// Flat nets that one pin may hold: a net inside an instance, or one with a side open (`nc`).
    shut: Vec<String>,
    unused: Vec<[String; 3]>,
    entries: Vec<String>,
    tails: Vec<(String, String)>,
    /// (path, net of the scope) to the flat net, or `None` where it melted into `nc`.
    placed: BTreeMap<(String, String), Option<String>>,
}

/// Where the names of the flat board stand in the file as it was written: the offset of a part
/// (by flat name), of a pin (part, pin), of the one pin of a net (by flat name).
#[derive(Default, Debug)]
pub(crate) struct Origin {
    parts: BTreeMap<String, usize>,
    pins: BTreeMap<(String, String), usize>,
    lone: BTreeMap<String, usize>,
}

struct Flat<'a> {
    origin: RefCell<Origin>,
    scopes: Vec<Scope>,
    mods: BTreeMap<String, usize>,
    files: BTreeSet<String>,
    info: Info<'a>,
}

fn prefix(path: &str) -> String {
    if path.is_empty() {
        String::new()
    } else {
        format!("{path}.")
    }
}

fn join_toks(s: &str) -> String {
    toks(s)
        .into_iter()
        .map(|k| k.t)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The names that a declaration gives: `q[0]` .. for `part q[6]: ..`.
fn words(d: &Decl) -> Option<Vec<String>> {
    if d.count.is_empty() {
        return Some(vec![d.name.clone()]);
    }
    let n: usize = d.count.parse().ok()?;
    Some((0..n).map(|i| format!("{}[{i}]", d.name)).collect())
}

fn scope_of(key: &str, module: bool, mut body: Vec<Decl>) -> Option<Scope> {
    let mut s = Scope {
        key: key.to_owned(),
        ..Scope::default()
    };
    for (i, d) in body.iter_mut().enumerate() {
        match d.kind {
            K::Net => {
                s.nets.push(i);
                s.made.insert(d.name.clone());
            }
            K::Inst if !d.module.starts_with("std.") => s.insts.push(i),
            K::Entry => {
                analyse(d)?;
                s.entries.push(i);
                if !d.new.is_empty() {
                    s.made.insert(d.new.clone());
                }
            }
            K::Nc => {
                for (q, _) in &d.members {
                    if !s.shut.contains(q) {
                        s.shut.push(q.clone());
                    }
                }
            }
            _ => {}
        }
        if matches!(d.kind, K::Part | K::Port | K::Inst) {
            for w in words(d)? {
                s.has.insert(w, i);
            }
        }
        if module && d.kind == K::Port && d.on.is_empty() {
            required_roles(&d.proto)?;
            s.own.insert(i);
        }
    }
    s.body = body;
    Some(s)
}

/// Whether no module holds itself.
fn acyclic(f: &Flat, si: usize, stack: &mut Vec<usize>) -> bool {
    if stack.contains(&si) {
        return false;
    }
    stack.push(si);
    let ok = f.scopes[si].insts.iter().all(|&i| {
        f.mods
            .get(&f.scopes[si].body[i].module)
            .is_some_and(|&m| acyclic(f, m, stack))
    });
    stack.pop();
    ok
}

/// The aliases of `use galena:..` lines.
fn files_of(uses: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for u in uses {
        let t: Vec<String> = toks(u).into_iter().map(|k| k.t).collect();
        if t.first().map(String::as_str) != Some("use") || !t.iter().any(|x| x == ":") {
            continue;
        }
        let alias = t.iter().position(|x| x == "as").and_then(|i| t.get(i + 1));
        if let Some(a) = alias.or_else(|| t.iter().rev().find(|x| *x != ";")) {
            out.insert(a.clone());
        }
    }
    out
}

/// The text of a part value with the parameters replaced, in brackets where an operator
/// stands beside a value that has one.
fn words_of(text: &str, args: &Args) -> String {
    if args.is_empty() {
        return text.to_owned();
    }
    let t = toks(text);
    let (mut out, mut last) = (String::new(), 0);
    for (i, x) in t.iter().enumerate() {
        let Some(v) = args.get(&x.t) else { continue };
        let after = t.get(i + 1).map(|k| k.t.as_str());
        if (i > 0 && t[i - 1].t == ".") || after == Some(":") {
            continue;
        }
        let beside: BTreeSet<&str> = [i.checked_sub(1).and_then(|k| t.get(k)), t.get(i + 1)]
            .into_iter()
            .flatten()
            .map(|k| k.t.as_str())
            .filter(|s| OPS.contains(s))
            .collect();
        let held = toks(v);
        let holds: BTreeSet<&str> = held
            .iter()
            .map(|k| k.t.as_str())
            .filter(|s| OPS.contains(s))
            .collect();
        let both: BTreeSet<&str> = beside.union(&holds).copied().collect();
        let only_plus_minus = both.len() == 1 && both.contains("+/-");
        out.push_str(&text[last..x.a]);
        if !beside.is_empty() && !holds.is_empty() && !only_plus_minus {
            out.push('(');
            out.push_str(v);
            out.push(')');
        } else {
            out.push_str(v);
        }
        last = x.b;
    }
    out + &text[last..]
}

/// `safe ( off : low )` as `safe(off: low)`.
fn as_written(text: &str) -> String {
    text.replace(" ( ", "(")
        .replace(" : ", ": ")
        .replace(" )", ")")
        .replace(" ..= ", "..=")
        .replace(" .. ", "..")
}

/// The path that `arbitrated_by` names, or `None` where it is a program.
fn arbiter(text: &str) -> Option<Path> {
    let t: Vec<String> = toks(text).into_iter().map(|k| k.t).collect();
    let r: Vec<&str> = t.iter().map(String::as_str).collect();
    let (j, q) = path_at(&r, 1);
    (r.get(j) != Some(&":")).then_some(q)
}

fn dotted(m: &Pin) -> String {
    if m.1.is_empty() {
        m.0.clone()
    } else {
        format!("{}.{}", m.0, m.1)
    }
}

impl Flat<'_> {
    fn decl(&self, si: usize, di: usize) -> &Decl {
        &self.scopes[si].body[di]
    }

    /// The scope that the instance declaration is of.
    fn module_of(&self, si: usize, h: usize) -> Option<usize> {
        let d = self.decl(si, h);
        if d.kind != K::Inst {
            return None;
        }
        self.mods.get(&d.module).copied()
    }

    fn is_own(&self, si: usize, hi: Option<usize>) -> bool {
        hi.is_some_and(|h| self.scopes[si].own.contains(&h))
    }

    /// The roles of the proto of a port, required and then optional.
    fn all_roles(p: &Decl) -> Vec<&'static str> {
        let mut r = required_roles(&p.proto)
            .map(<[_]>::to_vec)
            .unwrap_or_default();
        r.extend(optional_roles(&p.proto));
        r
    }

    /// The supply role that `<port>.v` reads.
    fn supply(p: &Decl) -> Option<&'static str> {
        let r = match p.proto.split('.').next().unwrap_or("") {
            "Power" => "vin",
            "Usb" => "vbus",
            _ => return None,
        };
        Self::all_roles(p).contains(&r).then_some(r)
    }

    /// The net of the scope that holds the member.
    fn holder(&self, si: usize, q: &[String]) -> Option<usize> {
        let u = &self.scopes[si];
        u.nets
            .iter()
            .copied()
            .find(|&n| u.body[n].members.iter().any(|(m, _)| m == q))
    }

    /// The nets inside that the net meets: (module scope, net, instance).
    fn within(&self, si: usize, xi: usize) -> Vec<(usize, usize, usize)> {
        let u = &self.scopes[si];
        let mut out: Vec<(usize, usize, usize)> = Vec::new();
        for (q, _) in &u.body[xi].members {
            let Some(&h) = u.has.get(&q[0]) else { continue };
            let Some(m) = self.module_of(si, h) else {
                continue;
            };
            let Some(n) = self.holder(m, &q[1..]) else {
                continue;
            };
            if !out.iter().any(|k| k.2 == h && k.1 == n) {
                out.push((m, n, h));
            }
        }
        out
    }

    fn args_of(&self, si: usize, h: usize) -> Args {
        self.decl(si, h).args.iter().cloned().collect()
    }

    /// What the net or the sides inside it write: its kind, or its clause.
    fn said(&self, si: usize, xi: usize, word: &str) -> String {
        let x = self.decl(si, xi);
        let own = if word == "sort" {
            x.sort.clone()
        } else {
            x.said.get(word).map(|t| join_toks(t)).unwrap_or_default()
        };
        if !own.is_empty() {
            return own;
        }
        for (m, n, b) in self.within(si, xi) {
            let s = self.said(m, n, word);
            if !s.is_empty() {
                let args = self.args_of(si, b);
                return if word == "sort" {
                    s
                } else {
                    join_toks(&words_of(&s, &args))
                };
            }
        }
        String::new()
    }

    /// The pins of the net at and below this side, each once: (scope, path).
    fn pins_on(&self, si: usize, xi: usize) -> Vec<(usize, Path)> {
        let u = &self.scopes[si];
        let mut mine: Vec<(usize, Path)> = Vec::new();
        for (q, _) in &u.body[xi].members {
            let hi = u.has.get(&q[0]).copied();
            let pin = self.files.contains(&q[0])
                || hi.is_some_and(|h| u.body[h].kind != K::Inst && !self.is_own(si, Some(h)));
            if pin && !mine.iter().any(|(_, p)| p == q) {
                mine.push((si, q.clone()));
            }
        }
        for (m, n, _) in self.within(si, xi) {
            mine.extend(self.pins_on(m, n));
        }
        mine
    }

    /// Whether an entry of its module, or of one inside, names the net, or a side asks of it.
    fn named(&self, si: usize, xi: usize) -> bool {
        let u = &self.scopes[si];
        let x = &u.body[xi];
        for &e in &u.entries {
            for (_, _, q) in &u.body[e].names {
                if self.names_net(si, xi, q) {
                    return true;
                }
            }
        }
        ASKS.iter().any(|w| x.said.contains_key(*w))
            || self
                .within(si, xi)
                .iter()
                .any(|&(m, n, _)| self.named(m, n))
    }

    fn names_net(&self, si: usize, xi: usize, q: &[String]) -> bool {
        let u = &self.scopes[si];
        if q[0] == u.body[xi].name
            || [2, 3]
                .iter()
                .any(|&k| q.len() >= k && self.holder(si, &q[..k]) == Some(xi))
        {
            return true;
        }
        let hi = u.has.get(&q[0]).copied();
        let Some(h) = hi.filter(|&h| u.own.contains(&h)) else {
            return false;
        };
        q.get(1).map(String::as_str) == Some("v")
            && !Self::all_roles(&u.body[h]).contains(&"v")
            && Self::supply(&u.body[h])
                .is_some_and(|s| self.holder(si, &[q[0].clone(), s.to_owned()]) == Some(xi))
    }

    /// The kind of a pin of a part of a scope, and whether it is a control pin.
    fn pin_of(&self, si: usize, part: usize, pin: &[String]) -> (String, bool) {
        crate::module_wire::pin_of(
            self.info.board,
            self.info.facets,
            &self.scopes[si].key,
            &self.decl(si, part).name,
            &pin.join("."),
        )
    }

    /// Behind `nc` outside, the net goes to `nc` whole: at most one pin, which may be left
    /// open, and nobody asks for or names the net.
    fn melts(&self, si: usize, xi: usize) -> bool {
        let pins = self.pins_on(si, xi);
        if pins.len() > 1 || self.named(si, xi) {
            return false;
        }
        for (v, q) in &pins {
            let Some(&h) = self.scopes[*v].has.get(&q[0]) else {
                continue;
            };
            if self.decl(*v, h).kind == K::Part {
                let (kind, control) = self.pin_of(*v, h, &q[1..]);
                if kind == "power_in" || kind == "ground" || control {
                    return false;
                }
            }
        }
        true
    }

    /// The pins that feed the member `q` of the scope, seen from it.
    fn feeds(&self, si: usize, q: &[String]) -> Vec<String> {
        let u = &self.scopes[si];
        let hi = u.has.get(&q[0]).copied();
        if self.is_own(si, hi) {
            return Vec::new();
        }
        let Some(h) = hi.filter(|&h| u.body[h].kind == K::Inst) else {
            return vec![q.join(".")];
        };
        let Some(m) = self.module_of(si, h) else {
            return Vec::new();
        };
        let Some(n) = self.holder(m, &q[1..]) else {
            return Vec::new();
        };
        let x = self.decl(m, n);
        let mut got: Vec<String> = Vec::new();
        if x.sort == "rail" {
            for g in &x.frm {
                got.extend(self.feeds(m, g));
            }
        } else {
            for (g, _) in &x.members {
                if self.feeds_through(m, g) {
                    got.extend(self.feeds(m, g));
                }
            }
        }
        let mut seen = BTreeSet::new();
        got.retain(|x| seen.insert(x.clone()));
        got.iter().map(|x| format!("{}.{x}", q[0])).collect()
    }

    /// Whether a member of a non-rail net passes a feed on: an instance, or a pin that sources.
    fn feeds_through(&self, m: usize, g: &[String]) -> bool {
        let Some(&k) = self.scopes[m].has.get(&g[0]) else {
            return false;
        };
        match self.decl(m, k).kind {
            K::Inst => true,
            K::Part => self.pin_of(m, k, &g[1..]).0 == "power_out",
            _ => false,
        }
    }

    /// The pins that feed a rail: those behind its `from`; behind `inherited`, those inside.
    fn fed_by(&self, si: usize, xi: usize) -> Vec<String> {
        let u = &self.scopes[si];
        let x = &u.body[xi];
        let named: Vec<Path> = if x.sort.is_empty() {
            x.members
                .iter()
                .filter(|(q, _)| u.has.get(&q[0]).is_some_and(|&h| u.body[h].kind == K::Inst))
                .map(|(q, _)| q.clone())
                .collect()
        } else {
            x.frm.clone()
        };
        let mut out: Vec<String> = Vec::new();
        for f in &named {
            for y in self.feeds(si, f) {
                if !out.contains(&y) {
                    out.push(y);
                }
            }
        }
        out
    }

    /// The pins of the net in their order: what a net inside holds stands where the role stood.
    fn gather(&self, si: usize, path: &str, xi: usize) -> Vec<Pin> {
        let (u, pre) = (&self.scopes[si], prefix(path));
        let (mut out, mut seen): (Vec<Pin>, BTreeSet<(String, usize)>) =
            (Vec::new(), BTreeSet::new());
        for (mi, (q, tail)) in u.body[xi].members.iter().enumerate() {
            let hi = u.has.get(&q[0]).copied();
            if let Some(h) = hi.filter(|&h| u.body[h].kind == K::Inst) {
                let Some(m) = self.module_of(si, h) else {
                    continue;
                };
                if let Some(n) = self
                    .holder(m, &q[1..])
                    .filter(|&n| seen.insert((u.body[h].name.clone(), n)))
                {
                    let inner = format!("{pre}{}", u.body[h].name);
                    out.extend(self.gather(m, &inner, n));
                }
            } else if !self.is_own(si, hi) {
                let part = if hi.is_none() {
                    q[0].clone()
                } else {
                    format!("{pre}{}", q[0])
                };
                let pin = q[1..].join(".");
                if !out.iter().any(|y| y.0 == part && y.1 == pin) {
                    if let Some(&at) = u.body[xi].marks.get(mi) {
                        let key = (w(&part), pin.clone());
                        self.origin.borrow_mut().pins.entry(key).or_insert(at);
                    }
                    out.push((part, pin, tail.clone()));
                }
            }
        }
        out
    }

    /// A side of the net inside an instance ends at `nc`: the role is written down as open.
    fn side_shut(&self, si: usize, xi: usize) -> bool {
        let u = &self.scopes[si];
        u.body[xi].members.iter().any(|(q, _)| {
            let Some(&h) = u.has.get(&q[0]).filter(|&&h| u.body[h].kind == K::Inst) else {
                return false;
            };
            let Some(m) = self.module_of(si, h) else {
                return false;
            };
            self.holder(m, &q[1..]).is_none_or(|n| self.side_shut(m, n))
        })
    }

    /// Records the flat net for the net and for the nets inside that it meets.
    fn settle(&self, out: &mut Out, si: usize, path: &str, xi: usize, n: Option<&str>) {
        let u = &self.scopes[si];
        out.placed.insert(
            (path.to_owned(), u.body[xi].name.clone()),
            n.map(str::to_owned),
        );
        for (q, _) in &u.body[xi].members {
            let Some(&h) = u.has.get(&q[0]) else { continue };
            let Some(m) = self.module_of(si, h) else {
                continue;
            };
            let Some(y) = self.holder(m, &q[1..]) else {
                continue;
            };
            let p = format!("{}{}", prefix(path), u.body[h].name);
            if !out
                .placed
                .contains_key(&(p.clone(), self.decl(m, y).name.clone()))
            {
                self.settle(out, m, &p, y, n);
            }
        }
    }

    /// What a name of the scope at the path is called on the flat board: (name, fields).
    fn flat_name(&self, out: &Out, si: usize, path: &str, q: &[String]) -> Option<(String, Path)> {
        let (u, pre) = (&self.scopes[si], prefix(path));
        let hi = u.has.get(&q[0]).copied();
        let mut q = q;
        let mut net = u.nets.iter().copied().find(|&n| u.body[n].name == q[0]);
        let tail: Vec<String>;
        if net.is_none() && self.is_own(si, hi) && q.len() > 1 {
            let h = &u.body[hi?];
            if Self::all_roles(h).contains(&q[1].as_str()) {
                net = self.holder(si, &q[..2]);
                tail = q[2..].to_vec();
                q = &q[1..];
            } else if q[1] == "v" {
                net = Self::supply(h).and_then(|s| self.holder(si, &[q[0].clone(), s.to_owned()]));
                tail = q[1..].to_vec();
            } else {
                tail = q[1..].to_vec();
            }
            net?;
        } else if net.is_none() && hi.is_some_and(|h| u.insts.contains(&h)) {
            let m = self.module_of(si, hi?)?;
            if q.len() == 1 {
                return Some((format!("{pre}{}", q[0]), Vec::new()));
            }
            return self.flat_name(out, m, &format!("{pre}{}", q[0]), &q[1..]);
        } else {
            tail = q[1..].to_vec();
        }
        let _ = q;
        if let Some(n) = net {
            let flat = out
                .placed
                .get(&(path.to_owned(), u.body[n].name.clone()))
                .cloned()
                .flatten()?;
            return Some((flat, tail));
        }
        (u.has.contains_key(&q[0]) || u.made.contains(&q[0]))
            .then(|| (format!("{pre}{}", q[0]), tail))
    }

    /// The `said` of a flat net, with the parameters of the scope put in.
    fn said_of(
        &self,
        out: &Out,
        (si, xi): (usize, usize),
        path: &str,
        args: &Args,
    ) -> BTreeMap<String, String> {
        let x = self.decl(si, xi);
        let mut said = BTreeMap::new();
        for (w, t) in &x.said {
            said.insert(w.clone(), words_of(t, args));
            let named = if w == "arbitrated_by" {
                arbiter(t)
            } else {
                None
            };
            if let Some((a, b)) = named.and_then(|q| self.flat_name(out, si, path, &q)) {
                let fields = b.iter().fold(String::new(), |s, k| s + "." + k);
                said.insert(
                    w.clone(),
                    format!("arbitrated_by {}{fields}", a.replace('.', "__")),
                );
            }
        }
        said
    }

    /// The clauses that ask something, from the outermost side that writes one.
    fn asks(
        &self,
        at: (usize, usize),
        sort: &str,
        args: &Args,
        said: &mut BTreeMap<String, String>,
    ) {
        for w in ASKS {
            let s = self.said(at.0, at.1, w);
            if !said.contains_key(w) && !s.is_empty() {
                said.insert(w.to_owned(), as_written(&words_of(&s, args)));
            }
            if sort == "ref" || (sort == "rail" && w == "edge") {
                said.remove(w);
            }
        }
    }

    /// The nets whose outermost side is here, then the instances.
    fn expand(&self, out: &mut Out, si: usize, path: &str, args: &Args) {
        let (u, pre) = (&self.scopes[si], prefix(path));
        for q in &u.shut {
            let h = u.has.get(&q[0]).copied();
            if h.is_none_or(|h| u.body[h].kind != K::Inst && !u.own.contains(&h)) {
                out.open.push((format!("{pre}{}", q[0]), q[1..].join(".")));
            }
        }
        for &xi in &u.nets {
            if out
                .placed
                .contains_key(&(path.to_owned(), u.body[xi].name.clone()))
            {
                continue;
            }
            self.expand_net(out, (si, xi), path, args);
        }
        for &d in &u.insts {
            let Some(m) = self.module_of(si, d) else {
                continue;
            };
            let inner: Args = self
                .decl(si, d)
                .args
                .iter()
                .map(|(k, v)| (k.clone(), words_of(v, args)))
                .collect();
            self.expand(out, m, &format!("{pre}{}", u.body[d].name), &inner);
        }
    }

    fn expand_net(&self, out: &mut Out, (si, xi): (usize, usize), path: &str, args: &Args) {
        let (u, pre) = (&self.scopes[si], prefix(path));
        let x = &u.body[xi];
        let port = x
            .members
            .iter()
            .any(|(q, _)| self.is_own(si, u.has.get(&q[0]).copied()));
        let got = self.gather(si, path, xi);
        if port && self.melts(si, xi) {
            out.open.extend(got.into_iter().map(|m| (m.0, m.1)));
            self.settle(out, si, path, xi, None);
            return;
        }
        let mut frm: Vec<String> = self
            .fed_by(si, xi)
            .iter()
            .map(|y| format!("{pre}{y}"))
            .collect();
        let mut sort = self.said(si, xi, "sort");
        if sort != "rail" {
            frm.clear();
        } else if frm.is_empty() {
            "analog".clone_into(&mut sort);
        }
        let mut said = self.said_of(out, (si, xi), path, args);
        self.asks((si, xi), &sort, args, &mut said);
        let first: Vec<Pin> = frm
            .iter()
            .flat_map(|f| got.iter().filter(move |m| dotted(m) == *f))
            .cloned()
            .collect();
        let rest = got.iter().filter(|m| !frm.contains(&dotted(m))).cloned();
        let members: Vec<Pin> = first.into_iter().chain(rest).collect();
        let n = Net {
            name: format!("{pre}{}", x.name),
            sort,
            role: x.role.clone(),
            frm,
            said,
            members,
        };
        let name = n.name.clone();
        let safe = n.said.contains_key("safe");
        if (!path.is_empty() || self.side_shut(si, xi)) && !safe {
            out.shut.push(w(&name));
        }
        if let [(part, pin, _)] = n.members.as_slice() {
            let at = self
                .origin
                .borrow()
                .pins
                .get(&(w(part), pin.clone()))
                .copied();
            if let Some(at) = at {
                self.origin.borrow_mut().lone.insert(w(&name), at);
            }
        }
        if !n.members.is_empty() || !["", "ground"].contains(&n.role.as_str()) {
            out.nets.push(n);
        }
        self.settle(out, si, path, xi, Some(&name));
    }
}

fn w(x: &str) -> String {
    x.replace('.', "__")
}

fn pin_text(m: &Pin) -> String {
    if m.1.is_empty() {
        w(&m.0)
    } else {
        format!("{}.{}", w(&m.0), m.1)
    }
}

impl Flat<'_> {
    /// The text of an entry with flat names, written with `__`.
    fn replaced(&self, out: &Out, d: &Decl, si: usize, path: &str, args: &Args) -> Option<String> {
        let u = &self.scopes[si];
        let mut spots: Vec<(usize, usize, Option<&[String]>)> = d
            .names
            .iter()
            .map(|(i, j, q)| (*i, *j, Some(q.as_slice())))
            .collect();
        if !d.new.is_empty() {
            let i = (1..3).find(|&k| d.toks.get(k).is_some_and(|t| t.t == d.new))?;
            spots.push((i, i + 1, None));
        }
        spots.sort_by_key(|s| (s.0, s.1));
        let mut text = String::new();
        let mut last = d.toks.first()?.a;
        for (i, j, q) in spots {
            let (a, b) = (d.toks.get(i)?.a, d.toks.get(j - 1)?.b);
            let new = match q {
                None => w(&format!("{}{}", prefix(path), d.new)),
                Some(q) if q.len() == 1 && args.contains_key(&q[0]) => {
                    text.push_str(&d.text[last..a]);
                    text.push_str(&args[&q[0]]);
                    last = b;
                    continue;
                }
                Some(q) => {
                    let far = q.len() > 1 && q[0] == "board" && !u.has.contains_key("board");
                    let Some((n, rest)) =
                        self.flat_name(out, si, path, if far { &q[1..] } else { q })
                    else {
                        continue;
                    };
                    let fields = rest.iter().fold(String::new(), |s, x| s + "." + x);
                    format!("{}{}{fields}", if far { "board." } else { "" }, w(&n))
                }
            };
            text.push_str(&d.text[last..a]);
            text.push_str(&new);
            last = b;
        }
        let end = d.toks.last()?.b;
        text.push_str(d.text.get(last..end)?);
        Some(text)
    }

    /// Parts, ports and the other entries, with the names they have on the flat board.
    fn write(&self, out: &mut Out, si: usize, path: &str, args: &Args) -> Option<()> {
        let (u, pre) = (&self.scopes[si], prefix(path));
        for (i, d) in u.body.iter().enumerate() {
            match d.kind {
                K::Part => {
                    self.origin
                        .borrow_mut()
                        .parts
                        .insert(w(&format!("{pre}{}", d.name)), d.at);
                    out.parts.push(PartRow {
                        path: format!("{pre}{}", d.name),
                        of: d.of.clone(),
                        rec: words_of(&d.rec, args),
                        tail: words_of(&d.tail, args),
                        count: d.count.clone(),
                        head: d.head.clone(),
                    });
                }
                K::Port if !u.own.contains(&i) => {
                    let root = d.on.split('.').next().unwrap_or("");
                    let on = if u.has.contains_key(root) {
                        w(&format!("{pre}{}", d.on))
                    } else {
                        d.on.clone()
                    };
                    out.ports.push([
                        format!("{pre}{}", d.name),
                        d.proto.clone(),
                        on,
                        words_of(&d.rec, args),
                    ]);
                }
                K::Unused => {
                    out.unused
                        .push([format!("{pre}{}", d.name), d.pins.clone(), d.disp.clone()]);
                }
                K::Entry => {
                    let t = self.replaced(out, d, si, path, args)?;
                    out.entries.push(t);
                }
                K::Inst if !u.insts.contains(&i) => {
                    let text = format!("inst {} = {}{};", d.name, d.module, d.raw);
                    let mut e = Decl {
                        kind: K::Entry,
                        name: "inst".to_owned(),
                        toks: toks(&text),
                        text,
                        ..Decl::default()
                    };
                    analyse(&mut e)?;
                    e.names.retain(|k| k.0 != 3);
                    let t = self.replaced(out, &e, si, path, args)?;
                    out.entries.push(t);
                }
                _ => {}
            }
        }
        for &i in &u.insts {
            let d = &u.body[i];
            let mut tail = P::new(&d.raw);
            tail.group()?;
            if !tail.peek(0).is_empty() {
                let t = tail.until(&[""])?;
                out.tails.push((format!("{pre}{}", d.name), t));
            }
            let inner: Args = d
                .args
                .iter()
                .map(|(k, v)| (k.clone(), words_of(v, args)))
                .collect();
            let m = self.module_of(si, i)?;
            self.write(out, m, &format!("{pre}{}", d.name), &inner)?;
        }
        Some(())
    }

    /// The text of the flat board.
    fn text(out: &Out, uses: &[String], name: &str, rev: &str) -> String {
        let mut o = vec![
            "// The flat board, made by the flat step: `__` stands where the tool writes `.`."
                .to_owned(),
        ];
        o.extend(uses.iter().cloned());
        o.push(format!("board {name} rev {rev} {{"));
        o.extend(out.entries.iter().map(|t| format!("  {t}")));
        for p in &out.parts {
            let count = if p.count.is_empty() {
                String::new()
            } else {
                format!("[{}]", p.count)
            };
            let rec = if p.rec.is_empty() {
                String::new()
            } else {
                format!(" {}", p.rec)
            };
            let end =
                if !p.rec.is_empty() && !p.tail.contains("assumed") && !p.tail.contains("when") {
                    ""
                } else {
                    ";"
                };
            o.push(format!(
                "  {} {}{count}: {}{rec}{}{end}",
                p.head,
                w(&p.path),
                p.of,
                p.tail
            ));
        }
        for [p, proto, on, rec] in &out.ports {
            let on = if on.is_empty() {
                String::new()
            } else {
                format!(" on {on}")
            };
            let rec = if rec.is_empty() {
                ";".to_owned()
            } else {
                format!(" {rec}")
            };
            o.push(format!("  port {}: {proto}{on}{rec}", w(p)));
        }
        for n in &out.nets {
            o.push(net_line(n));
        }
        for [p, pins, disp] in &out.unused {
            let pins = if pins.is_empty() {
                String::new()
            } else {
                format!(" {pins}")
            };
            o.push(format!("  unused {}{pins}: {disp};", w(p)));
        }
        if !out.open.is_empty() {
            let l: Vec<String> = out
                .open
                .iter()
                .map(|(a, b)| pin_text(&(a.clone(), b.clone(), String::new())))
                .collect();
            o.push(format!("  unused {{ {} }}: nc;", l.join(", ")));
        }
        o.push("}".to_owned());
        o.join("\n") + "\n"
    }
}

/// The words that open a net of the flat board: its kind, name and sources.
fn net_head(n: &Net) -> String {
    let k = n.frm.len().min(n.members.len());
    let f: Vec<String> = n.members[..k].iter().map(pin_text).collect();
    if n.sort == "rail" {
        let from = if f.len() == 1 {
            f[0].clone()
        } else {
            format!("[{}]", f.join(", "))
        };
        format!("rail {} from {from}", w(&n.name))
    } else if n.sort == "ref" {
        format!("ref {}: ground", w(&n.name))
    } else {
        format!("net {}: {}", w(&n.name), n.sort)
    }
}

/// The clauses of a net: those that go before its members and those that go after.
fn net_clauses(n: &Net) -> (String, String) {
    let pick = |ks: &[&str]| -> String {
        ks.iter()
            .filter_map(|k| n.said.get(*k))
            .fold(String::new(), |s, v| s + " " + v)
    };
    let tail = pick(&["leak_allowed", "safe", "assumed", "source"]);
    let end = if tail.is_empty() {
        String::new()
    } else {
        format!("{tail};")
    };
    (pick(&["edge", "arbitrated_by"]), end)
}

/// One net of the flat board as a line.
fn net_line(n: &Net) -> String {
    if n.members.is_empty() {
        return format!("  ref {}: {};", w(&n.name), n.role);
    }
    let k = n.frm.len().min(n.members.len());
    let rest: Vec<String> = n.members[k..].iter().map(|m| pin_text(m) + &m.2).collect();
    let (mid, end) = net_clauses(n);
    format!("  {}{mid} {{ {} }}{end}", net_head(n), rest.join(", "))
}

/// Reads and expands; the flat text, or `None` to leave the file as it was read.
pub(crate) fn flatten(text: &str, info: Info<'_>) -> Option<(String, Vec<String>, Origin)> {
    let parsed = parse(text)?;
    if !parsed
        .board
        .iter()
        .any(|d| d.kind == K::Inst && !d.module.starts_with("std."))
    {
        return None;
    }
    let Parsed {
        uses,
        mods,
        name,
        rev,
        board,
    } = parsed;
    let mut f = Flat {
        origin: RefCell::default(),
        scopes: Vec::new(),
        mods: BTreeMap::new(),
        files: files_of(&uses),
        info,
    };
    for m in mods {
        f.mods.insert(m.name.clone(), f.scopes.len());
        f.scopes.push(scope_of(&m.name, true, m.body)?);
    }
    let top = f.scopes.len();
    f.scopes.push(scope_of("", false, board)?);
    if !acyclic(&f, top, &mut Vec::new()) {
        return None;
    }
    let mut out = Out::default();
    f.expand(&mut out, top, "", &Args::new());
    f.write(&mut out, top, "", &Args::new())?;
    for (p, tail) in &out.tails {
        for n in out
            .nets
            .iter_mut()
            .filter(|n| n.name.starts_with(&format!("{p}.")))
        {
            n.said
                .entry("assumed".to_owned())
                .or_insert_with(|| tail.clone());
        }
    }
    let text = Flat::text(&out, &uses, &name, &rev);
    Some((text, out.shut, f.origin.into_inner()))
}

/// The offset of the 1-based line and column of a text.
fn offset_of(text: &str, line: u32, col: u32) -> Option<usize> {
    let lines = text
        .split_inclusive('\n')
        .take(line.checked_sub(1)? as usize);
    Some(lines.map(str::len).sum::<usize>() + col.checked_sub(1)? as usize)
}

/// The run of name characters and dots that starts at the offset.
fn run_at(text: &str, at: usize) -> &str {
    let rest = text.get(at..).unwrap_or("");
    let len = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
        .unwrap_or(rest.len());
    &rest[..len]
}

/// The 1-based line and column of the offset of a text.
fn line_col(text: &str, at: usize) -> (u32, u32) {
    let before = text.get(..at).unwrap_or("");
    let line = before.matches('\n').count() + 1;
    let col = at - before.rfind('\n').map_or(0, |i| i + 1) + 1;
    (
        u32::try_from(line).unwrap_or(u32::MAX),
        u32::try_from(col).unwrap_or(u32::MAX),
    )
}

impl Origin {
    /// Where the name at `line`, `col` of the flat text stands in `file`: line, column and the
    /// length of the name there. `None` for a spot that is not a part, a pin or a net of one pin.
    pub(crate) fn locate(
        &self,
        flat: &str,
        file: &str,
        line: u32,
        col: u32,
    ) -> Option<(u32, u32, u32)> {
        let word = run_at(flat, offset_of(flat, line, col)?);
        let at = match word.split_once('.') {
            Some((part, pin)) => *self.pins.get(&(part.to_owned(), pin.to_owned()))?,
            None => *self.parts.get(word).or_else(|| self.lone.get(word))?,
        };
        let (l, c) = line_col(file, at);
        Some((l, c, u32::try_from(run_at(file, at).len()).unwrap_or(1)))
    }
}
