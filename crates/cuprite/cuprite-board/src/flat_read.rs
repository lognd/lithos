//! The text of a board as the flat board reads it (cuprite 7.3, "The flat board"): tokens, and
//! the declarations of a scope, with the text kept where an entry is copied. A form that is not
//! read here gives `None`, and the board stays as it was read; it is never stepped over.

use std::collections::BTreeMap;

/// One token with its place in the text it came from.
#[derive(Clone, Debug)]
pub(crate) struct Tok {
    pub t: String,
    pub a: usize,
    pub b: usize,
}

/// The names, as `(first token, token after, path)`, that an entry speaks of.
pub(crate) type Names = Vec<(usize, usize, Vec<String>)>;

/// The words of an entry that end it with `;` alone.
const ROWS: [&str; 9] = [
    "require", "bond", "sequence", "identity", "derating", "layout", "assume", "carry", "todo",
];

fn is_word_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The end of a string literal that starts at `i`, or `None` where it is not closed.
fn string_end(b: &[u8], i: usize) -> Option<usize> {
    let mut j = i + 1;
    while j < b.len() {
        match b[j] {
            b'\\' => j += 2,
            b'"' => return Some(j + 1),
            _ => j += 1,
        }
    }
    None
}

fn run_of(b: &[u8], mut j: usize) -> usize {
    while j < b.len() && is_word_char(b[j]) {
        j += 1;
    }
    j
}

/// The end of the number that starts at `i`: `12k`, `3.3V`.
fn number_end(b: &[u8], i: usize) -> usize {
    let j = run_of(b, i);
    if b.get(j) == Some(&b'.') && b.get(j + 1).is_some_and(u8::is_ascii_digit) {
        run_of(b, j + 1)
    } else {
        j
    }
}

/// The end of the token that starts at `i` (not a string, a comment or a blank).
fn token_end(text: &str, i: usize) -> usize {
    let b = text.as_bytes();
    let c = b[i];
    if c.is_ascii_alphabetic() || c == b'_' {
        return run_of(b, i);
    }
    if c.is_ascii_digit() {
        return number_end(b, i);
    }
    for op in ["..=", "..", "->", "+/-"] {
        if text[i..].starts_with(op) {
            return i + op.len();
        }
    }
    i + text[i..].chars().next().map_or(1, char::len_utf8)
}

/// The tokens of a text; comments are dropped.
pub(crate) fn toks(text: &str) -> Vec<Tok> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        let end = match (c == b'"').then(|| string_end(b, i)).flatten() {
            Some(e) => e,
            None => token_end(text, i),
        };
        out.push(Tok {
            t: text[i..end].to_owned(),
            a: i,
            b: end,
        });
        i = end;
    }
    out
}

/// Whether the token is a name.
pub(crate) fn is_word(s: &str) -> bool {
    let mut it = s.bytes();
    it.next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && it.all(is_word_char)
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}

/// `+1` for an opening bracket, `-1` for a closing one.
pub(crate) fn delta(x: &str) -> i32 {
    match x {
        "{" | "(" | "[" => 1,
        "}" | ")" | "]" => -1,
        _ => 0,
    }
}

/// The token at `i`, empty beyond the end.
pub(crate) fn at<'a>(t: &'a [&str], i: usize) -> &'a str {
    t.get(i).copied().unwrap_or("")
}

/// The end and the segments of the path that starts at the word `i`; `q[0]` is one segment.
#[allow(clippy::many_single_char_names)] // a path walk: q, j and the cursors
pub(crate) fn path_at(t: &[&str], i: usize) -> (usize, Vec<String>) {
    let (mut q, mut j) = (Vec::new(), i);
    loop {
        let mut w = at(t, j).to_owned();
        j += 1;
        if at(t, j) == "[" && j + 2 < t.len() && is_digits(t[j + 1]) && t[j + 2] == "]" {
            w = format!("{w}[{}]", t[j + 1]);
            j += 3;
        }
        q.push(w);
        if at(t, j) != "." || j + 1 >= t.len() || !is_word(t[j + 1]) {
            return (j, q);
        }
        j += 1;
    }
}

/// A reader over the tokens of a text.
pub(crate) struct P<'a> {
    pub text: &'a str,
    pub t: Vec<Tok>,
    pub i: usize,
}

impl<'a> P<'a> {
    pub fn new(text: &'a str) -> Self {
        P {
            text,
            t: toks(text),
            i: 0,
        }
    }

    /// The offset in the text of the token to be read.
    pub fn here(&self) -> usize {
        self.t.get(self.i).map_or(self.text.len(), |x| x.a)
    }

    pub fn peek(&self, k: usize) -> &str {
        self.t.get(self.i + k).map_or("", |x| x.t.as_str())
    }

    pub fn next(&mut self) -> Option<String> {
        let x = self.t.get(self.i)?.t.clone();
        self.i += 1;
        Some(x)
    }

    pub fn eat(&mut self, xs: &[&str]) -> bool {
        let hit = xs.contains(&self.peek(0)) && self.i < self.t.len();
        self.i += usize::from(hit);
        hit
    }

    pub fn need(&mut self, x: &str) -> Option<()> {
        self.eat(&[x]).then_some(())
    }

    /// The text from the token `i` to the last one read.
    pub fn since(&self, i: usize) -> String {
        match (
            self.t.get(i),
            self.i.checked_sub(1).and_then(|k| self.t.get(k)),
        ) {
            (Some(a), Some(b)) if a.a <= b.b => self.text[a.a..b.b].to_owned(),
            _ => String::new(),
        }
    }

    /// The text of a balanced group that starts here.
    pub fn group(&mut self) -> Option<String> {
        let (a, mut d) = (self.i, 0);
        loop {
            d += delta(&self.next()?);
            if d == 0 {
                return Some(self.since(a));
            }
        }
    }

    /// The text up to one of the words, groups passed whole.
    pub fn until(&mut self, ends: &[&str]) -> Option<String> {
        let a = self.i;
        while !ends.contains(&self.peek(0)) {
            if delta(self.peek(0)) > 0 {
                self.group()?;
            } else {
                self.next()?;
            }
        }
        Some(if self.i > a {
            self.since(a)
        } else {
            String::new()
        })
    }

    /// A name, with its index where it has one: `q[0]`.
    pub fn word(&mut self) -> Option<String> {
        let mut w = self.next()?;
        if self.peek(0) == "[" && is_digits(self.peek(1)) && self.peek(2) == "]" {
            w = format!("{w}[{}]", self.peek(1));
            self.i += 3;
        }
        Some(w)
    }

    pub fn path(&mut self) -> Option<Vec<String>> {
        let mut q = vec![self.word()?];
        while self.peek(0) == "." {
            self.next()?;
            q.push(self.word()?);
        }
        Some(q)
    }
}

/// What a declaration is.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(crate) enum K {
    #[default]
    Net,
    Inst,
    Nc,
    Unused,
    Part,
    Port,
    Entry,
}

/// A member of a net: its path, and what stands behind it (`as x`, `active_low`).
pub(crate) type Member = (Vec<String>, String);

/// One declaration of a scope; the fields that its kind does not use stay empty.
#[derive(Default, Debug)]
pub(crate) struct Decl {
    pub kind: K,
    pub name: String,
    pub sort: String,
    pub role: String,
    pub members: Vec<Member>,
    /// The offset in the file of each member, in the order of `members`.
    pub marks: Vec<usize>,
    /// The offset in the file of the name.
    pub at: usize,
    pub frm: Vec<Vec<String>>,
    pub said: BTreeMap<String, String>,
    pub module: String,
    pub args: Vec<(String, String)>,
    pub raw: String,
    pub pins: String,
    pub disp: String,
    pub head: String,
    pub of: String,
    pub count: String,
    pub rec: String,
    pub tail: String,
    pub proto: String,
    pub on: String,
    pub toks: Vec<Tok>,
    pub text: String,
    pub new: String,
    pub names: Names,
}

impl Decl {
    /// A net declaration of the given sort.
    fn net(
        name: String,
        sort: String,
        members: Vec<Member>,
        marks: Vec<usize>,
        said: BTreeMap<String, String>,
    ) -> Self {
        Self {
            kind: K::Net,
            name,
            sort,
            members,
            marks,
            said,
            ..Self::default()
        }
    }
}

const CLAUSES: [&str; 2] = ["edge", "arbitrated_by"];
const TRAILERS: [&str; 4] = ["safe", "leak_allowed", "assumed", "source"];

fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn members(p: &mut P, marks: &mut Vec<usize>) -> Option<Vec<Member>> {
    let mut out = Vec::new();
    p.need("{")?;
    while !p.eat(&["}"]) {
        marks.push(p.here());
        let q = p.path()?;
        let a = p.i;
        if p.eat(&["as"]) {
            p.path()?;
            if p.eat(&["pull"]) {
                p.group()?;
            }
        }
        p.eat(&["active_low"]);
        let tail = if p.i > a {
            format!(" {}", p.since(a))
        } else {
            String::new()
        };
        out.push((q, tail));
        p.eat(&[","]);
    }
    Some(out)
}

fn clauses(p: &mut P) -> Option<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    while p.peek(0) != "{" {
        let (k, a) = (p.peek(0).to_owned(), p.i);
        if !CLAUSES.contains(&k.as_str()) {
            return None;
        }
        p.next()?;
        let mut ends = vec!["{"];
        ends.extend(CLAUSES);
        p.until(&ends)?;
        out.insert(k, norm(&p.since(a)));
    }
    Some(out)
}

fn trailers(p: &mut P, out: &mut BTreeMap<String, String>) -> Option<()> {
    while TRAILERS.contains(&p.peek(0)) {
        let (k, a) = (p.next()?, p.i - 1);
        if k == "leak_allowed" {
            p.until(&[";", "source"])?;
            if p.eat(&["source"]) {
                p.next()?;
            }
        } else if k == "source" {
            p.next()?;
        } else if p.peek(0) == "(" {
            p.group()?;
        }
        out.insert(k, norm(&p.since(a)));
    }
    p.eat(&[";"]);
    Some(())
}

fn net_decl(p: &mut P) -> Option<Decl> {
    let name = p.next()?;
    p.need(":")?;
    let sort = p.next()?;
    let sort = if sort == "inherited" {
        String::new()
    } else {
        sort
    };
    let mut said = clauses(p)?;
    let mut marks = Vec::new();
    let members = members(p, &mut marks)?;
    trailers(p, &mut said)?;
    Some(Decl::net(name, sort, members, marks, said))
}

fn rail_decl(p: &mut P) -> Option<Decl> {
    let name = p.next()?;
    p.need("from")?;
    let (mut frm, mut marks) = (Vec::new(), Vec::new());
    if p.eat(&["["]) {
        while !p.eat(&["]"]) {
            marks.push(p.here());
            frm.push(p.path()?);
            p.eat(&[","]);
        }
    } else {
        marks.push(p.here());
        frm.push(p.path()?);
    }
    let mut said = clauses(p)?;
    let mut list: Vec<Member> = frm.iter().map(|q| (q.clone(), String::new())).collect();
    list.extend(members(p, &mut marks)?);
    trailers(p, &mut said)?;
    Some(Decl {
        frm,
        ..Decl::net(name, "rail".to_owned(), list, marks, said)
    })
}

fn ref_decl(p: &mut P) -> Option<Decl> {
    let name = p.next()?;
    p.need(":")?;
    let role = p.next()?;
    let mut marks = Vec::new();
    let list = if p.peek(0) == "{" {
        members(p, &mut marks)?
    } else {
        Vec::new()
    };
    let mut said = BTreeMap::new();
    trailers(p, &mut said)?;
    Some(Decl {
        role,
        ..Decl::net(name, "ref".to_owned(), list, marks, said)
    })
}

fn inst_decl(p: &mut P) -> Option<Decl> {
    let name = p.next()?;
    p.need("=")?;
    let module = p.path()?.join(".");
    let raw = p.group()?;
    let mut q = P::new(&raw[1..raw.len() - 1]);
    let mut args = Vec::new();
    while !q.peek(0).is_empty() {
        let k = q.next()?;
        q.need(":")?;
        args.push((k, q.until(&[",", ""])?));
        q.eat(&[","]);
    }
    let tail = p.until(&[";"])?;
    p.next()?;
    let raw = if tail.is_empty() {
        raw
    } else {
        format!("{raw} {tail}")
    };
    Some(Decl {
        kind: K::Inst,
        name,
        module,
        args,
        raw,
        ..Decl::default()
    })
}

fn part_decl(p: &mut P, head: &str) -> Option<Decl> {
    let at = p.here();
    let (name, mut count) = (p.next()?, String::new());
    if p.eat(&["["]) {
        count = p.next()?;
        p.need("]")?;
    }
    if p.peek(0) == "=" {
        return None;
    }
    p.need(":")?;
    let a = p.i;
    p.path()?;
    if p.peek(0) == "(" {
        p.group()?;
    }
    let of = p.since(a);
    let rec = if p.peek(0) == "{" {
        p.group()?
    } else {
        String::new()
    };
    let a = p.i;
    while ["source", "when", "assumed"].contains(&p.peek(0)) {
        match p.next()?.as_str() {
            "when" => {
                p.path()?;
            }
            "assumed" => {
                p.group()?;
            }
            _ => {
                p.next()?;
            }
        }
    }
    let tail = if p.i > a {
        format!(" {}", p.since(a))
    } else {
        String::new()
    };
    p.eat(&[";"]);
    Some(Decl {
        kind: K::Part,
        name,
        at,
        head: head.to_owned(),
        of,
        count,
        rec,
        tail,
        ..Decl::default()
    })
}

fn port_decl(p: &mut P) -> Option<Decl> {
    let name = p.next()?;
    p.need(":")?;
    let proto = p.path()?.join(".");
    let mut on = String::new();
    if p.eat(&["on"]) {
        let a = p.i;
        p.path()?;
        if p.peek(0) == "(" {
            p.group()?;
        }
        on = p.since(a);
    }
    let rec = if p.peek(0) == "{" {
        p.group()?
    } else {
        String::new()
    };
    p.eat(&[";"]);
    Some(Decl {
        kind: K::Port,
        name,
        proto,
        on,
        rec,
        ..Decl::default()
    })
}

fn entry_decl(p: &mut P, h: &str, i: usize) -> Option<Decl> {
    if h == "series" || h == "bus" {
        return None;
    }
    entry_end(p, h)?;
    entry_of(p, h, i)
}

/// Reads the tokens of an entry up to its end, with its trailing `source`/`assumed` words.
fn entry_end(p: &mut P, h: &str) -> Option<()> {
    let (mut depth, mut x) = (0, String::new());
    while !(depth == 0 && (x == ";" || (x == "}" && !ROWS.contains(&h)))) {
        x = p.next()?;
        depth += delta(&x);
    }
    while x == "}" && ["source", "assumed"].contains(&p.peek(0)) {
        if p.next()? == "assumed" {
            p.group()?;
        } else {
            p.next()?;
        }
    }
    if x == "}" {
        p.eat(&[";"]);
    }
    Some(())
}

/// The entry that the tokens `i..p.i` make, its offsets relative to its first token.
fn entry_of(p: &P, h: &str, i: usize) -> Option<Decl> {
    let first = p.t.get(i)?.a;
    let last = p.t.get(p.i - 1)?.b;
    let toks = p.t[i..p.i]
        .iter()
        .map(|k| Tok {
            t: k.t.clone(),
            a: k.a - first,
            b: k.b - first,
        })
        .collect();
    Some(Decl {
        kind: K::Entry,
        name: h.to_owned(),
        toks,
        text: p.text[first..last].to_owned(),
        ..Decl::default()
    })
}

fn nc_decl(p: &mut P) -> Option<Decl> {
    let mut marks = Vec::new();
    let list = members(p, &mut marks)?;
    p.need(":")?;
    p.next()?;
    p.need(";")?;
    Some(Decl {
        kind: K::Nc,
        members: list,
        marks,
        ..Decl::default()
    })
}

fn unused_decl(p: &mut P) -> Option<Decl> {
    let name = p.next()?;
    let pins = if p.peek(0) == "{" {
        p.group()?
    } else {
        String::new()
    };
    p.need(":")?;
    let disp = p.next()?;
    p.need(";")?;
    Some(Decl {
        kind: K::Unused,
        name,
        pins,
        disp,
        ..Decl::default()
    })
}

/// The declarations between the braces that follow.
fn body(p: &mut P) -> Option<Vec<Decl>> {
    let mut out = Vec::new();
    p.need("{")?;
    while !p.eat(&["}"]) {
        let i = p.i;
        let h = p.next()?;
        let d = match h.as_str() {
            "net" => net_decl(p)?,
            "rail" => rail_decl(p)?,
            "ref" => ref_decl(p)?,
            "inst" => inst_decl(p)?,
            "unused" if p.peek(0) == "{" => nc_decl(p)?,
            "unused" => unused_decl(p)?,
            "part" | "connector" => part_decl(p, &h)?,
            "port" => port_decl(p)?,
            _ => entry_decl(p, &h, i)?,
        };
        out.push(d);
    }
    Some(out)
}

/// A module: its name and its declarations.
pub(crate) struct Module {
    pub name: String,
    pub body: Vec<Decl>,
}

/// A file: the lines copied to the flat board, the modules, the board.
pub(crate) struct Parsed {
    pub uses: Vec<String>,
    pub mods: Vec<Module>,
    pub name: String,
    pub rev: String,
    pub board: Vec<Decl>,
}

fn module(p: &mut P) -> Option<Module> {
    let name = p.next()?;
    p.need("(")?;
    while !p.eat(&[")"]) {
        p.next()?;
        p.need(":")?;
        p.until(&[",", ")"])?;
        p.eat(&[","]);
    }
    if p.eat(&["proves"]) {
        p.group()?;
        p.need("over")?;
        p.group()?;
    }
    Some(Module {
        name,
        body: body(p)?,
    })
}

/// Reads a file; `None` for a board with no instance to expand, or any form not read here.
pub(crate) fn parse(text: &str) -> Option<Parsed> {
    let mut p = P::new(text);
    let (mut uses, mut mods, mut board) = (Vec::new(), Vec::new(), None);
    while !p.peek(0).is_empty() {
        let i = p.i;
        match p.next()?.as_str() {
            "use" => {
                p.until(&[";"])?;
                p.next()?;
                uses.push(p.since(i));
            }
            "module" => mods.push(module(&mut p)?),
            "board" if board.is_none() => {
                let name = p.next()?;
                p.need("rev")?;
                let rev = p.next()?;
                board = Some((name, rev, body(&mut p)?));
            }
            "policy" | "test" | "system" | "harness" => {
                p.until(&["{"])?;
                p.group()?;
                uses.push(p.since(i));
            }
            _ => return None,
        }
    }
    let (name, rev, board) = board?;
    Some(Parsed {
        uses,
        mods,
        name,
        rev,
        board,
    })
}
