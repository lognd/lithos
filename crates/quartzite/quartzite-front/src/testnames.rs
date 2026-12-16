//! The name checks of a member's `tests/` sources (quartzite 28.4, decision N14-L469).
//!
//! A test file is lexed, parsed and lowered by the caller; this reads its items by token tree and
//! resolves every name it uses against the design: the board (`board.<net | port | rail | sense
//! chain | peripheral>`), the program (tasks and their parameters, `shared`, `let`, `const`,
//! `layout`, `fn`), the file's own `probe` and `world` items and the test's own bindings. It
//! reads no value, types nothing and runs nothing: the test runner is not built, and
//! `test_items` stays named as not checked.
//!
//! - `R20201 name_unresolved`: a name that resolves to nothing (up to three nearest names printed).
//! - `Q18212 expect_not_probe`: an `expect` reads a name of the program or the board that is
//!   neither a declared probe nor a test-local value.
//!
//! Not resolved: the `for <subject>` clause (a workspace has no program name to resolve it
//! against), the stimulus of a `drive`, the initializer of a `let`, and any statement head this
//! reader does not know.

use std::collections::BTreeSet;

use regolith_diag::{Code, Diagnostic, Symbol};
use regolith_syntax::{KeywordTable, LineIndex, Node, Product, Span, TokenKind, lower, parse};

use crate::board::Board;
use crate::facts::FactDb;
use crate::items::{Tt, entry_trees, is_punct, word};
use crate::types::{Checked, File};

/// Words of an `expect` expression that are operators, temporal words or literals, not names.
const EXPECT_WORDS: [&str; 24] = [
    "after",
    "within",
    "in",
    "always",
    "never",
    "eventually",
    "until",
    "once",
    "and",
    "or",
    "not",
    "true",
    "false",
    "conforms",
    "over",
    "at",
    "matches",
    "golden",
    "confidence",
    "every",
    "cycles",
    "resets",
    "stat",
    "sigma",
];

/// The roots of a path that name no item: the std library, the bring-up probe and bench rig.
const RESERVED_ROOTS: [&str; 3] = ["std", "probe", "bench"];

/// Calls whose arguments are not names of the design: `reaches(<state>)`.
const OPAQUE_CALLS: [&str; 1] = ["reaches"];

/// The `R20201` and `Q18212` findings of the test sources of one member, in source order. A source
/// that does not parse is not read (the caller refuses it first).
///
/// `facts` resolves the peripherals of the board (`board.i2c1`); `checked` is the member's
/// program, whose names a test may drive or read.
// frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_test_name_check_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/quartzite-front/tests/testnames.rs::an_unknown_name_in_a_test_is_refused_with_its_place
pub fn check_test_names(
    tests: &[File<'_>],
    checked: &Checked,
    board: &Board,
    facts: &FactDb,
) -> Vec<Diagnostic> {
    let scope = Scope::of(checked, board, facts);
    let mut parsed = Vec::new();
    for t in tests {
        let Ok(text) = std::str::from_utf8(t.bytes) else {
            continue;
        };
        let q = Some(Product::Quartzite);
        let p = parse(text, q);
        if !p.diagnostics.is_empty()
            || !lower(text, &p.cst, q, KeywordTable::builtin()).1.is_empty()
        {
            continue;
        }
        parsed.push((t.path, text, p.cst));
    }
    // Probes and worlds are file items every test may name, whichever file holds them.
    let (mut probes, mut worlds) = (BTreeSet::new(), BTreeSet::new());
    for (_, text, cst) in &parsed {
        for n in cst.entries() {
            let ts = entry_trees(n, text);
            let name = ts.get(1).and_then(|t| word(t, text)).map(str::to_owned);
            match (ts.first().and_then(|t| word(t, text)), name) {
                (Some("probe"), Some(name)) => {
                    probes.insert(name);
                }
                (Some("world"), Some(name)) => {
                    worlds.insert(name);
                }
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    for (path, text, cst) in &parsed {
        let mut r = Reader {
            path,
            text,
            index: LineIndex::new(text),
            scope: &scope,
            probes: &probes,
            worlds: &worlds,
            locals: BTreeSet::new(),
            edges: BTreeSet::new(),
            diags: Vec::new(),
        };
        for n in cst.entries() {
            r.item(n);
        }
        out.append(&mut r.diags);
    }
    out
}

/// What a name of a test may resolve to outside the test.
struct Scope<'a> {
    alias: String,
    board: &'a Board,
    facts: &'a FactDb,
    /// The names the program declares.
    program: BTreeSet<String>,
    /// Each task and its parameters.
    tasks: Vec<(String, Vec<String>)>,
}

impl<'a> Scope<'a> {
    fn of(checked: &Checked, board: &'a Board, facts: &'a FactDb) -> Scope<'a> {
        let i = &checked.items;
        let mut program: BTreeSet<String> = BTreeSet::new();
        program.extend(i.lets.iter().map(|x| x.name.to_string()));
        program.extend(i.tasks.iter().map(|x| x.name.to_string()));
        program.extend(i.consts.iter().map(|x| x.name.to_string()));
        program.extend(i.layouts.iter().map(|x| x.name.to_string()));
        program.extend(i.shared.iter().map(|x| x.name.to_string()));
        program.extend(i.fns.iter().map(|x| x.name.to_string()));
        let tasks = i
            .tasks
            .iter()
            .map(|t| {
                (
                    t.name.to_string(),
                    t.params.iter().map(|p| p.name.to_string()).collect(),
                )
            })
            .collect();
        Scope {
            alias: board.alias().to_string(),
            board,
            facts,
            program,
            tasks,
        }
    }

    /// Whether `name` is a net, port, rail, sense chain or peripheral of the board.
    fn board_has(&self, name: &str) -> bool {
        let s = Symbol::new(name);
        self.board.has_name(&s) || self.facts.peripheral(&s).is_some()
    }

    /// Every name a test could have written in place of a board name.
    fn board_names(&self) -> Vec<String> {
        self.board.names().iter().map(ToString::to_string).collect()
    }
}

/// One path as written: its segments and where it starts and ends.
struct Path {
    segs: Vec<String>,
    span: Span,
    /// The span of each segment.
    at: Vec<Span>,
}

impl Path {
    fn text(&self) -> String {
        self.segs.join(".")
    }
}

struct Reader<'a> {
    path: &'a str,
    text: &'a str,
    index: LineIndex,
    scope: &'a Scope<'a>,
    probes: &'a BTreeSet<String>,
    worlds: &'a BTreeSet<String>,
    /// The bindings of the test being read.
    locals: BTreeSet<String>,
    /// `<site>.<value>` of each fault of the test: `<site>.<value>.start` and `.release` are
    /// readable test-local values (lithos 11.4).
    edges: BTreeSet<String>,
    diags: Vec<Diagnostic>,
}

impl Reader<'_> {
    fn span(&self, s: Span) -> regolith_diag::Span {
        let (a, b) = (self.index.line_col(s.start), self.index.line_col(s.end));
        regolith_diag::Span {
            file: self.path.to_owned(),
            line: a.line,
            col: a.col,
            end_line: b.line,
            end_col: b.col,
        }
    }

    /// `R20201 name_unresolved` for `name`, its nearest names among `known`.
    fn unresolved(&mut self, name: &str, s: Span, known: &[String]) {
        let near = nearest(name.rsplit('.').next().unwrap_or(name), known);
        let at = self.index.line_col(s.start).to_string();
        let mut d = Diagnostic::new(code("R20201"))
            .span(self.span(s))
            .arg("name", name.to_owned())
            .arg("span", at);
        if !near.is_empty() {
            let list: Vec<String> = near.iter().map(|n| format!("`{n}`")).collect();
            d = d.note(format!("Nearest: {}.", list.join(", ")));
        }
        self.diags.push(d);
    }

    /// `Q18212 expect_not_probe` for `name`, which the design has.
    fn not_probe(&mut self, name: &str, s: Span, what: &str) {
        let d = Diagnostic::new(code("Q18212"))
            .span(self.span(s))
            .note(format!(
                "`{name}` is {what}, not a declared probe or a value of this test; \
                 declare `probe <name>: <event>;` before the test and expect on it"
            ));
        self.diags.push(d);
    }

    /// Every name an unresolved test name could have been.
    fn known(&self) -> Vec<String> {
        let mut v: Vec<String> = self.scope.program.iter().cloned().collect();
        v.extend(self.probes.iter().cloned());
        v.extend(self.locals.iter().cloned());
        v
    }

    fn item(&mut self, n: &Node) {
        let ts = entry_trees(n, self.text);
        match ts.first().and_then(|t| word(t, self.text)) {
            Some("probe") => self.probe(&ts),
            Some("test") => self.test(&ts),
            _ => {}
        }
    }

    /// `probe <name>: <event>;` the paths of the event.
    fn probe(&mut self, ts: &[Tt<'_>]) {
        let from = if ts.get(2).is_some_and(|t| is_punct(t, self.text, ":")) {
            3
        } else {
            return;
        };
        self.scan(&ts[from..], Mode::Event);
    }

    fn test(&mut self, ts: &[Tt<'_>]) {
        let Some(Tt::Block(body)) = ts.last() else {
            return;
        };
        self.locals.clear();
        self.edges.clear();
        // `forall x: Domain` binds `x` in the body.
        for (i, t) in ts.iter().enumerate() {
            if word(t, self.text) == Some("forall")
                && let Some(x) = ts.get(i + 1).and_then(|t| word(t, self.text))
            {
                self.locals.insert(x.to_owned());
            }
        }
        // Bindings first: a `let` below the `expect` that reads it is a later error elsewhere.
        self.bind(body);
        self.body(body);
    }

    /// The test-local names of a body, in every nested block.
    fn bind(&mut self, body: &Node) {
        for e in body.entries() {
            let ts = entry_trees(e, self.text);
            let head = ts.first().and_then(|t| word(t, self.text));
            match head {
                Some("let" | "var" | "const" | "latent") => {
                    if let Some(x) = ts.get(1).and_then(|t| word(t, self.text)) {
                        self.locals.insert(x.to_owned());
                    }
                }
                Some("forall") => {
                    if let Some(x) = ts.get(1).and_then(|t| word(t, self.text)) {
                        self.locals.insert(x.to_owned());
                    }
                    if let Some(Tt::Block(b)) = ts.last() {
                        self.bind(b);
                    }
                }
                Some("fault") => {
                    let at = ts.iter().position(|t| is_punct(t, self.text, ":"));
                    if let Some(at) = at {
                        let mut site = path_at(&ts[1..at], self.text);
                        // `fault label = site: value activation`
                        if let Some(eq) = ts[..at].iter().position(|t| is_punct(t, self.text, "="))
                        {
                            if let Some(l) = ts.get(1).and_then(|t| word(t, self.text)) {
                                self.locals.insert(l.to_owned());
                            }
                            site = path_at(&ts[eq + 1..at], self.text);
                        }
                        let value = ts.get(at + 1).and_then(|t| word(t, self.text));
                        if let (Some(site), Some(value)) = (site, value) {
                            self.edges.insert(format!("{}.{value}", site.text()));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn body(&mut self, body: &Node) {
        for e in body.entries() {
            let ts = entry_trees(e, self.text);
            match ts.first().and_then(|t| word(t, self.text)) {
                Some("world") => self.world(&ts),
                Some("drive") => self.drive(&ts),
                Some("fault") => self.fault(&ts),
                Some("expect") => self.expect(&ts),
                Some("forall") => {
                    if let Some(Tt::Block(b)) = ts.last() {
                        self.body(b);
                    }
                }
                _ => {}
            }
        }
    }

    /// `world <name>;` names a `world` item of the test files.
    fn world(&mut self, ts: &[Tt<'_>]) {
        let Some(t) = ts.get(1) else { return };
        if let Some(w) = word(t, self.text)
            && !self.worlds.contains(w)
        {
            let known: Vec<String> = self.worlds.iter().cloned().collect();
            self.unresolved(w, t.span(), &known);
        }
    }

    /// `drive <path>: <stimulus>;` the target is a port of the board or a name of the program.
    fn drive(&mut self, ts: &[Tt<'_>]) {
        let Some(colon) = ts.iter().position(|t| is_punct(t, self.text, ":")) else {
            return;
        };
        if let Some(p) = path_at(&ts[1..colon], self.text) {
            self.target(&p);
        }
        // a stimulus may name a net of the board (a `signal`, a proto wave)
        self.scan(&ts[colon + 1..], Mode::Stimulus);
    }

    /// `fault [label =] <site>: <value> <activation>;` the site is a name of the board or program.
    fn fault(&mut self, ts: &[Tt<'_>]) {
        let Some(colon) = ts.iter().position(|t| is_punct(t, self.text, ":")) else {
            return;
        };
        let from = ts[..colon]
            .iter()
            .position(|t| is_punct(t, self.text, "="))
            .map_or(1, |e| e + 1);
        if let Some(p) = path_at(&ts[from..colon], self.text) {
            self.target(&p);
        }
    }

    /// A `drive` or `fault` target.
    fn target(&mut self, p: &Path) {
        let head = p.segs[0].as_str();
        if head == self.scope.alias {
            let Some(net) = p.segs.get(1) else { return };
            if !self.scope.board_has(net) {
                let known = self.scope.board_names();
                self.unresolved(&p.text(), p.span, &known);
            }
        } else if let Some((_, params)) = self.scope.tasks.iter().find(|(t, _)| t == head) {
            if let Some(param) = p.segs.get(1)
                && !params.contains(param)
            {
                let known = params.clone();
                self.unresolved(&p.text(), p.span, &known);
            }
        } else if !(self.scope.program.contains(head)
            || self.locals.contains(head)
            || self.scope.board_has(head)
            || RESERVED_ROOTS.contains(&head))
        {
            let mut known = self.known();
            known.extend(self.scope.board_names());
            self.unresolved(&p.text(), p.span, &known);
        }
    }

    /// `expect <name>: <expression>;`
    fn expect(&mut self, ts: &[Tt<'_>]) {
        let from = if ts.get(2).is_some_and(|t| is_punct(t, self.text, ":")) {
            3
        } else {
            return;
        };
        self.scan(&ts[from..], Mode::Expect);
    }

    /// The paths of an expression, each resolved by `mode`.
    fn scan(&mut self, ts: &[Tt<'_>], mode: Mode) {
        let mut i = 0;
        while i < ts.len() {
            match &ts[i] {
                Tt::Group(_, inner, _) => self.scan(inner, mode),
                Tt::Tok(t)
                    if t.kind == TokenKind::Word
                        && !(i > 0 && is_punct(&ts[i - 1], self.text, ".")) =>
                {
                    let (p, next) = read_path(ts, i, self.text);
                    i = next;
                    let call = matches!(
                        ts.get(i),
                        Some(Tt::Group(regolith_syntax::Delim::Paren, ..))
                    );
                    let named =
                        ts.get(i).is_some_and(|t| is_punct(t, self.text, ":")) && p.segs.len() == 1;
                    if named {
                        continue;
                    }
                    if call && let Some(Tt::Group(_, inner, _)) = ts.get(i) {
                        // `f(..)` calls the function `f`; `a.b.m(..)` calls method `m` of `a.b`
                        let opaque =
                            p.segs.len() == 1 && OPAQUE_CALLS.contains(&p.segs[0].as_str());
                        if p.segs.len() > 1 {
                            let obj = Path {
                                segs: p.segs[..p.segs.len() - 1].to_vec(),
                                span: p.span,
                                at: p.at.clone(),
                            };
                            self.resolve(&obj, mode);
                        }
                        if !opaque {
                            self.scan(inner, mode);
                        }
                        i += 1;
                        continue;
                    }
                    self.resolve(&p, mode);
                    continue;
                }
                _ => {}
            }
            i += 1;
        }
    }

    /// One path of an expression.
    fn resolve(&mut self, p: &Path, mode: Mode) {
        let head = p.segs[0].as_str();
        if mode == Mode::Stimulus && head != self.scope.alias {
            return;
        }
        if EXPECT_WORDS.contains(&head) && p.segs.len() == 1 {
            return;
        }
        if self.locals.contains(head) || self.probes.contains(head) {
            return;
        }
        if RESERVED_ROOTS.contains(&head) {
            return;
        }
        let text = p.text();
        if mode == Mode::Expect
            && p.segs.len() >= 3
            && matches!(p.segs.last().map(String::as_str), Some("start" | "release"))
            && self.edges.contains(&p.segs[..p.segs.len() - 1].join("."))
        {
            return;
        }
        if head == self.scope.alias {
            let Some(net) = p.segs.get(1) else { return };
            if !self.scope.board_has(net) {
                let known = self.scope.board_names();
                self.unresolved(&text, p.span, &known);
            } else if mode == Mode::Expect {
                self.not_probe(&text, p.span, "a name of the board");
            }
            return;
        }
        let in_program = self.scope.program.contains(head);
        let on_board = self.scope.board_has(head);
        if mode == Mode::Expect && (in_program || on_board) {
            let what = if in_program {
                "program state"
            } else {
                "a name of the board"
            };
            self.not_probe(&text, p.span, what);
        } else if (mode == Mode::Event && !(in_program || on_board)) || mode == Mode::Expect {
            let known = self.known();
            self.unresolved(&text, p.span, &known);
        }
    }
}

/// What a scanned expression is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// An `expect` body: only probes, test-locals and fault edges are readable.
    Expect,
    /// A probe event: any name of the board or the program resolves.
    Event,
    /// A `drive` stimulus: only a path under the board alias is read.
    Stimulus,
}

/// The path of the trees `ts` when they are exactly `word (. word)*`.
fn path_at(ts: &[Tt<'_>], text: &str) -> Option<Path> {
    let (p, next) = read_path(ts, 0, text);
    (next == ts.len() && !p.segs.is_empty() && word(ts.first()?, text).is_some()).then_some(p)
}

/// The path that starts at `ts[i]`, a word, and the index after it.
fn read_path(ts: &[Tt<'_>], i: usize, text: &str) -> (Path, usize) {
    let mut segs = Vec::new();
    let mut at = Vec::new();
    let mut k = i;
    let mut span = ts[i].span();
    while let Some(w) = ts.get(k).and_then(|t| word(t, text)) {
        segs.push(w.to_owned());
        at.push(ts[k].span());
        span = Span::new(span.start, ts[k].span().end);
        if ts.get(k + 1).is_some_and(|t| is_punct(t, text, "."))
            && ts.get(k + 2).and_then(|t| word(t, text)).is_some()
        {
            k += 2;
        } else {
            k += 1;
            break;
        }
    }
    (Path { segs, span, at }, k)
}

fn code(s: &str) -> Code {
    match s.parse() {
        Ok(c) => c,
        Err(_) => unreachable!("code literal {s}"),
    }
}

/// The edit distance of two names.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = (prev + usize::from(ca != *cb)).min(row[j] + 1).min(cur + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

/// Up to three of `known` within a third of the name's length, nearest first.
fn nearest(name: &str, known: &[String]) -> Vec<String> {
    let limit = (name.chars().count() / 3).max(2);
    let mut v: Vec<(usize, &String)> = known
        .iter()
        .map(|k| (distance(name, k), k))
        .filter(|(d, _)| *d <= limit)
        .collect();
    v.sort();
    v.dedup();
    v.into_iter().take(3).map(|(_, k)| k.clone()).collect()
}
