//! AST lowering (IC-AST, lithos 13.4 "The AST"): trivia dropped, spans kept.
//!
//! The walk also runs the stage-1 checks that need body kinds and directive targets:
//! rule T (`R10211 terminator_mismatch`, grammar.ebnf.md Refusals step 3), the code-body
//! `key: value` refusal (`R10201 syntax_unexpected`, fix-it `key = value;`), and the kernel
//! directive table of lithos 3.2.2 (`R10202 directive_unknown`, `R10203
//! directive_target_invalid`).
//!
//! `R10202 directive_unknown` fires on a qualifier that names no product and, in a file of a
//! known language, on a bare name in neither the core table nor that language's registry
//! (3.2.2, N14-L262). Limits: a directive qualified with a product name is accepted unchecked,
//! and the targets of a per-language directive are not checked. A body whose kind the
//! registry does not fix (a control body outside code, a block written `name { }` outside code,
//! a `match` body, a brace inside a bracket group) is lowered with kind `None` and rule T is not
//! checked in it. A missing terminator is not reported here (only the wrong character). Fenced
//! doc examples are kept as doc text, not yet lowered to test items.

use crate::cst::{EntryKind, Node, NodeKind};
use crate::diag::Diagnostic;
use crate::expr::{Item, items};
use crate::keywords::{BodyKind, KeywordTable, Position, Product};
use crate::lexer::{Token, TokenKind};
use crate::pos::Span;

/// The lowered file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ast {
    /// The whole file.
    pub span: Span,
    /// `#![..]` directives on the file.
    pub directives: Vec<Directive>,
    /// `//!` scope docs of the file, one string per line, the marker and one space dropped.
    pub docs: Vec<String>,
    /// Top-level entries in source order.
    pub entries: Vec<AstEntry>,
}

/// One entry: an item, a `use`, a control form, a statement or a keyed entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AstEntry {
    /// The coarse class of the CST entry.
    pub kind: EntryKind,
    /// The item head (`fn`, `interrupt fn`), for an item.
    pub head: Option<String>,
    /// The declared name, for a named item.
    pub name: Option<String>,
    /// The key of a `key: value` entry.
    pub key: Option<String>,
    /// The parsed `use` header, for a `use` entry.
    pub use_header: Option<UseHeader>,
    /// `#[..]` directives attached to this entry, in order.
    pub directives: Vec<Directive>,
    /// `///` docs attached to this entry.
    pub docs: Vec<String>,
    /// The terminator written: `;`, `,` or none.
    pub terminator: Option<char>,
    /// The entry's body: an item's body, or the first brace of another entry.
    pub body: Option<Body>,
    /// The entry without its directives and docs: from its first significant token.
    pub span: Span,
}

/// A `{ }` body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
    /// The body kind rule T applies, when the registry fixes it.
    pub kind: Option<BodyKind>,
    /// `#![..]` directives on this scope.
    pub directives: Vec<Directive>,
    /// `//!` docs of this scope.
    pub docs: Vec<String>,
    /// Entries in source order.
    pub entries: Vec<AstEntry>,
    /// The braces included.
    pub span: Span,
}

/// A directive `#[name(args)]` or `#![name(args)]` (lithos 3.2.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Directive {
    /// The name, without its qualifier.
    pub name: String,
    /// The product qualifier (`galena` in `#[galena.keep]`).
    pub qualifier: Option<String>,
    /// `#![..]`: on the enclosing scope.
    pub inner: bool,
    /// The parenthesized arguments, parentheses included.
    pub args: Option<Span>,
    /// The whole directive.
    pub span: Span,
    /// For `#[allow(..)]`: its waiver record (lithos 4.6).
    pub waiver: Option<Waiver>,
}

/// The `Waiver{slug, site, because, expires}` record of an `#[allow(..)]` (lithos 13.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiver {
    /// The waived diagnostic's slug.
    pub slug: String,
    /// The span of the item it is on.
    pub site: Span,
    /// `because: ".."`, the string without quotes.
    pub because: Option<String>,
    /// `expires: ".."`, the string without quotes.
    pub expires: Option<String>,
    /// `when: <expr>`, the expression's span.
    pub when: Option<Span>,
}

/// `use product:subject[@rev][.name]* [as alias] [clauses]` (CANON K1); spelling only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UseHeader {
    /// The product before `:`.
    pub product: String,
    /// The subject after `:`.
    pub subject: String,
    /// `@<rev>`.
    pub rev: Option<String>,
    /// `#fit=<n>`.
    pub fit: Option<String>,
    /// The `.name` path after the subject.
    pub path: Vec<String>,
    /// `as <alias>`.
    pub alias: Option<String>,
    /// The header from `use` to before its `;`.
    pub span: Span,
}

/// The target classes of the kernel directives (lithos 3.2.2).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Targets {
    /// any item (`allow`, `deprecated`, `source`, `doc`).
    Items,
    /// items and blocks (`when`).
    ItemsBlocks,
    /// functions and blocks (`test`).
    Functions,
    /// a file or module, written `#![..]` (`profile`).
    FileModule,
}

const KERNEL_DIRECTIVES: &[(&str, Targets)] = &[
    ("allow", Targets::Items),
    ("deprecated", Targets::Items),
    ("when", Targets::ItemsBlocks),
    ("test", Targets::Functions),
    ("source", Targets::Items),
    ("doc", Targets::Items),
    ("profile", Targets::FileModule),
];

/// The per-language registry of lithos 3.2.2 (N14-L262): the bare names of a file's language.
fn language_directives(product: Product) -> &'static [&'static str] {
    match product {
        Product::Quartzite => &[
            "place",
            "fast_math",
            "align",
            "section",
            "must_use",
            "priority",
            "layout",
            "recursion",
            "errno",
            "errptr",
            "errptr_or_null",
            "contract",
            "litmus",
        ],
        Product::Galena => &["retime", "map", "partition"],
        Product::Cuprite | Product::Hematite | Product::Fluorite => &[],
    }
}

/// What a directive is attached to.
#[derive(Clone, Copy)]
enum Target<'a> {
    /// The file (an inner directive at top level).
    File,
    /// The scope of a block; `head` is the head of the item owning it, if any.
    Scope { head: Option<&'a str> },
    /// An entry; `head` is its item head when it is an item.
    Entry { item: bool, head: Option<&'a str> },
    /// No entry follows.
    Nothing,
}

/// Lower the CST of `src` (from [`crate::parse`]) to the AST, with the findings of the
/// lowering checks (rule T, code-body keys, directives).
pub fn lower(
    src: &str,
    cst: &Node,
    product: Option<Product>,
    table: &KeywordTable,
) -> (Ast, Vec<Diagnostic>) {
    let mut lw = Lower {
        src,
        after_list: false,
        product,
        table,
        out: Vec::new(),
    };
    let (directives, docs, entries) = lw.scope(cst, None, None);
    for d in &directives {
        lw.check_directive(d, Target::File);
    }
    let ast = Ast {
        span: cst.span,
        directives,
        docs,
        entries,
    };
    let mut out = lw.out;
    out.sort_by_key(|d| d.span.start);
    (ast, out)
}

/// The parts of one entry that rule T and body lowering read.
struct Shape<'s, 'n> {
    ek: EntryKind,
    sig: &'s [Item<'n>],
    head: Option<&'s str>,
    name: Option<&'s str>,
    key: Option<&'s str>,
    term_tok: Option<Token>,
}

struct Lower<'a> {
    src: &'a str,
    /// The previous entry was the head of a name list cut at its `,` (`state sn,` before
    /// `cs: q<2,14> = ..;`): the generic parse splits `head a, b: ..` there.
    after_list: bool,
    product: Option<Product>,
    table: &'a KeywordTable,
    out: Vec<Diagnostic>,
}

fn doc_text(src: &str, t: Token, marker: &str) -> String {
    let s = t.text(src).strip_prefix(marker).unwrap_or("");
    s.strip_prefix(' ').unwrap_or(s).trim_end().to_owned()
}

fn unquote(s: &str) -> String {
    s.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(s)
        .to_owned()
}

impl<'a> Lower<'a> {
    fn text(&self, t: Token) -> &'a str {
        t.text(self.src)
    }

    /// Lower the entries of a file or block node of body kind `kind` (`None`: not fixed).
    fn scope(
        &mut self,
        node: &Node,
        kind: Option<BodyKind>,
        owner: Option<&str>,
    ) -> (Vec<Directive>, Vec<String>, Vec<AstEntry>) {
        let mut directives = Vec::new();
        let mut docs = Vec::new();
        let mut entries = Vec::new();
        let mut pending_docs = Vec::new();
        for c in &node.children {
            match c {
                crate::cst::Element::Token(t) => match t.kind {
                    TokenKind::DocComment => pending_docs.push(doc_text(self.src, *t, "///")),
                    TokenKind::InnerDocComment => docs.push(doc_text(self.src, *t, "//!")),
                    _ => {}
                },
                crate::cst::Element::Node(n) => match n.kind {
                    NodeKind::InnerAttr => {
                        let d = self.directive(n, true);
                        if node.kind == NodeKind::Block {
                            self.check_directive(&d, Target::Scope { head: owner });
                        }
                        directives.push(d);
                    }
                    NodeKind::Entry(_) => {
                        let mut e = self.entry(n, kind);
                        let mut d = std::mem::take(&mut pending_docs);
                        d.append(&mut e.docs);
                        e.docs = d;
                        entries.push(e);
                    }
                    _ => {}
                },
            }
        }
        (directives, docs, entries)
    }

    fn entry(&mut self, n: &Node, kind: Option<BodyKind>) -> AstEntry {
        let NodeKind::Entry(ek) = n.kind else {
            unreachable!("an entry node")
        };
        let after_list = std::mem::take(&mut self.after_list);
        let mut directives = Vec::new();
        let mut docs = Vec::new();
        let mut sig: Vec<Item<'_>> = Vec::new();
        for c in &n.children {
            match c {
                crate::cst::Element::Token(t)
                    if t.kind == TokenKind::DocComment && sig.is_empty() =>
                {
                    docs.push(doc_text(self.src, *t, "///"));
                }
                crate::cst::Element::Token(t) if t.kind.is_trivia() => {}
                crate::cst::Element::Token(t) => sig.push(Item::Tok(*t)),
                crate::cst::Element::Node(a)
                    if sig.is_empty() && matches!(a.kind, NodeKind::Attr | NodeKind::InnerAttr) =>
                {
                    directives.push(self.directive(a, a.kind == NodeKind::InnerAttr));
                }
                crate::cst::Element::Node(m) => sig.push(Item::Node(m)),
            }
        }
        let span = match (sig.first(), sig.last()) {
            (Some(a), Some(b)) => Span::new(a.span().start, b.span().end),
            _ => Span::new(n.span.end, n.span.end),
        };
        let (head, name, key) = self.names(ek, &sig);
        let term_tok = sig
            .last()
            .and_then(|x| x.tok())
            .filter(|t| matches!(self.text(*t), ";" | ","));
        let terminator = term_tok.and_then(|t| self.text(t).chars().next());
        let shape = Shape {
            ek,
            sig: &sig,
            head: head.as_deref(),
            name: name.as_deref(),
            key: key.as_deref(),
            term_tok,
        };
        self.rule_t(&shape, kind, after_list);
        let body = self.bodies(&shape, kind);
        // brackets may hold braces with items in them: walk them for nested checks only
        for x in &sig {
            if let Item::Node(g) = x
                && matches!(g.kind, NodeKind::Group(_))
            {
                self.groups(g);
            }
        }
        let use_header = (ek == EntryKind::Use)
            .then(|| self.use_header(&sig))
            .flatten();
        self.after_list = terminator == Some(',')
            && sig.len() <= 3
            && sig[..sig.len() - 1]
                .iter()
                .all(|x| x.tok().is_some_and(|t| t.kind == TokenKind::Word));
        for d in &mut directives {
            if let Some(w) = &mut d.waiver {
                w.site = span;
            }
        }
        let e = AstEntry {
            kind: ek,
            head,
            name,
            key,
            use_header,
            directives,
            docs,
            terminator,
            body,
            span,
        };
        let target = if sig.is_empty() {
            Target::Nothing
        } else {
            Target::Entry {
                item: ek == EntryKind::Item,
                head: e.head.as_deref(),
            }
        };
        for d in &e.directives {
            self.check_directive(d, target);
        }
        e
    }

    /// The item head and name, or the key of a `key: value` entry.
    fn names(
        &self,
        ek: EntryKind,
        sig: &[Item<'_>],
    ) -> (Option<String>, Option<String>, Option<String>) {
        let src = self.src;
        let word = |i: usize| {
            sig.get(i)
                .and_then(|x| x.tok())
                .filter(|t| t.kind == TokenKind::Word)
                .map(|t| t.text(src))
        };
        let punct = |i: usize| {
            sig.get(i)
                .and_then(|x| x.tok())
                .filter(|t| t.kind == TokenKind::Punct)
                .map(|t| t.text(src))
        };
        // head, name, key
        let (mut head, mut name, mut key) = (None, None, None);
        if ek == EntryKind::Item
            && let (Some(p), Some(w0)) = (self.product, word(0))
        {
            let head_words = if let Some(w1) = word(1)
                && self.table.has(p, &format!("{w0} {w1}"), Position::Head2)
            {
                head = Some(format!("{w0} {w1}"));
                2
            } else {
                head = Some(w0.to_owned());
                1
            };
            let h = head.as_deref().unwrap_or_default();
            if !(self.table.is_nameless(p, h) && word(head_words).is_none()) {
                name = word(head_words).map(str::to_owned);
            }
        } else if ek == EntryKind::Other
            && let Some(w0) = word(0)
            && punct(1) == Some(":")
        {
            key = Some(w0.to_owned());
        }
        (head, name, key)
    }

    /// Rule T (`R10211 terminator_mismatch`) and the code-body `key: value` refusal on one
    /// entry of a body of kind `kind`.
    fn rule_t(&mut self, sh: &Shape<'_, '_>, kind: Option<BodyKind>, after_list: bool) {
        let src = self.src;
        let sig = sh.sig;
        let before_term = if sh.term_tok.is_some() {
            sig.len().checked_sub(2).and_then(|i| sig.get(i)).copied()
        } else {
            None
        };
        let after_brace = matches!(before_term, Some(Item::Node(b)) if b.kind == NodeKind::Block);
        // a `->` chain written at the top of the entry is a statement (fluorite `flownet`
        // chains, `{ chain; rules }`), and its record-or-statement reading needs the full PEG
        let chain = sig
            .iter()
            .any(|x| x.tok().is_some_and(|t| matches!(t.text(src), "->" | "<->")));
        // a declaration names something: `head name ..`, the name no clause word
        // (`supply_event from ..` is not one) and more than a name list (`state a, b: ..`)
        let declares = sh.name.is_some_and(|n| {
            self.product
                .is_some_and(|p| !self.table.has(p, n, Position::Clause))
        }) && sig.len() > 3;
        if let (Some(k), Some(t)) = (kind, sh.term_tok) {
            let written = t.text(src);
            if sh.ek == EntryKind::Item {
                if written == "," && !after_brace && declares {
                    self.out.push(Diagnostic::new(
                        "R10211",
                        t.span,
                        "a declaration ends at its `}` or with `;`, not `,`; write `;`",
                    ));
                }
            } else if sh.key.is_some()
                && k != BodyKind::Code
                && !after_brace
                && !chain
                && !after_list
            {
                // 3.1 principle 6: the hematite `body: .. on skeleton;` line of a part is a
                // rows line
                let rows_line = self.product == Some(Product::Hematite) && sh.key == Some("body");
                let want = if rows_line { ';' } else { k.terminator() };
                if !written.starts_with(want) {
                    self.out.push(Diagnostic::new(
                        "R10211",
                        t.span,
                        format!(
                            "an entry of a {} body ends with `{want}`, not `{written}`; write `{want}`",
                            k.name()
                        ),
                    ));
                }
            }
        }
        if kind == Some(BodyKind::Code)
            && let (Some(k), Some(Item::Tok(t))) = (sh.key, sig.first())
        {
            self.out.push(Diagnostic::syntax_unexpected(
                t.span,
                format!("a `key: value` entry in a code body; write `{k} = ..;`"),
            ));
        }
    }

    /// Lower the direct braces of an entry: an item's body is its last direct brace, any other
    /// direct brace of an item is a clause argument, a record. Returns the entry's body.
    fn bodies(&mut self, sh: &Shape<'_, '_>, kind: Option<BodyKind>) -> Option<Body> {
        let sig = sh.sig;
        let blocks: Vec<&Node> = sig
            .iter()
            .filter_map(|x| match x {
                Item::Node(b) if b.kind == NodeKind::Block => Some(*b),
                _ => None,
            })
            .collect();
        let first_word = sig
            .first()
            .and_then(|x| x.tok())
            .filter(|t| t.kind == TokenKind::Word)
            .map(|t| t.text(self.src));
        let mut body = None;
        for (i, b) in blocks.iter().enumerate() {
            let last = i + 1 == blocks.len();
            let (bk, owner) = match sh.ek {
                EntryKind::Item => match (self.product, last) {
                    (Some(p), true) => (
                        Some(self.table.body_kind(p, sh.head.unwrap_or_default())),
                        sh.head,
                    ),
                    _ => (Some(BodyKind::Record), None),
                },
                EntryKind::Control if first_word == Some("match") => (None, None),
                EntryKind::Control => (kind.filter(|k| *k == BodyKind::Code), None),
                EntryKind::Other if sh.key.is_some() => (
                    kind.filter(|k| *k != BodyKind::Code)
                        .map(|_| BodyKind::Record),
                    None,
                ),
                // a block written `name { }`
                EntryKind::Other | EntryKind::Lead
                    if kind == Some(BodyKind::Code)
                        && sig.len() <= 3
                        && first_word.is_some()
                        && i == 0 =>
                {
                    (Some(BodyKind::Code), None)
                }
                _ => (None, None),
            };
            let (dirs, ds, es) = self.scope(b, bk, owner);
            let lowered = Body {
                kind: bk,
                directives: dirs,
                docs: ds,
                entries: es,
                span: b.span,
            };
            if body.is_none() || (sh.ek == EntryKind::Item && last) {
                body = Some(lowered);
            }
        }
        body
    }

    /// Blocks inside bracket groups: lowered with no fixed kind, for their nested checks.
    fn groups(&mut self, g: &Node) {
        for c in g.nodes() {
            match c.kind {
                NodeKind::Block => {
                    let _ = self.scope(c, None, None);
                }
                NodeKind::Group(_) => self.groups(c),
                _ => {}
            }
        }
    }

    fn directive(&self, a: &Node, inner: bool) -> Directive {
        let its = items(a);
        // `#[` or `#![`, then name (`.` name)*, then an optional `( )` group, then `]`
        let mut words = Vec::new();
        let mut args = None;
        for x in its.iter().skip(1) {
            match x {
                Item::Tok(t) if t.kind == TokenKind::Word && args.is_none() => {
                    words.push(self.text(*t).to_owned());
                }
                Item::Node(g) if args.is_none() && matches!(g.kind, NodeKind::Group(_)) => {
                    args = Some(*g);
                }
                _ => {}
            }
        }
        let (qualifier, name) = match words.len() {
            0 => (None, String::new()),
            1 => (None, words.remove(0)),
            _ => {
                let name = words.pop().unwrap_or_default();
                (Some(words.join(".")), name)
            }
        };
        let waiver = (name == "allow" && qualifier.is_none())
            .then(|| args.map(|g| self.waiver(g)))
            .flatten();
        Directive {
            name,
            qualifier,
            inner,
            args: args.map(|g| g.span),
            span: a.span,
            waiver,
        }
    }

    /// The span of the directive's name (after `#[` or `#![`).
    fn name_span(d: &Directive) -> Span {
        let off = if d.inner { 3 } else { 2 };
        let start = d.span.start + off;
        let len = d.name.len() + d.qualifier.as_ref().map_or(0, |q| q.len() + 1);
        Span::new(start, start + u32::try_from(len).expect("short"))
    }

    fn waiver(&self, g: &Node) -> Waiver {
        let its = items(g);
        let inner = &its[1..its.len().saturating_sub(1)];
        let mut slug = String::new();
        let mut because = None;
        let mut expires = None;
        let mut when = None;
        // split at top-level commas
        let mut parts: Vec<&[Item<'_>]> = Vec::new();
        let mut start = 0;
        for (i, x) in inner.iter().enumerate() {
            if x.tok().is_some_and(|t| self.text(t) == ",") {
                parts.push(&inner[start..i]);
                start = i + 1;
            }
        }
        parts.push(&inner[start..]);
        for part in parts {
            let k = part.first().and_then(|x| x.tok()).map(|t| self.text(t));
            let colon = part
                .get(1)
                .and_then(|x| x.tok())
                .is_some_and(|t| self.text(t) == ":");
            let value = part.get(2..).unwrap_or(&[]);
            match (k, colon) {
                (Some("because"), true) => {
                    because = value
                        .first()
                        .and_then(|x| x.tok())
                        .map(|t| unquote(self.text(t)));
                }
                (Some("expires"), true) => {
                    expires = value
                        .first()
                        .and_then(|x| x.tok())
                        .map(|t| unquote(self.text(t)));
                }
                (Some("when"), true) => {
                    when = match (value.first(), value.last()) {
                        (Some(a), Some(b)) => Some(Span::new(a.span().start, b.span().end)),
                        _ => None,
                    };
                }
                (Some(w), false) if slug.is_empty() => w.clone_into(&mut slug),
                _ => {}
            }
        }
        Waiver {
            slug,
            site: Span::default(),
            because,
            expires,
            when,
        }
    }

    fn check_directive(&mut self, d: &Directive, target: Target<'_>) {
        let at = Self::name_span(d);
        if let Some(q) = &d.qualifier {
            let first = q.split('.').next().unwrap_or_default();
            if Product::from_name(first).is_none() {
                self.out.push(Diagnostic::new(
                    "R10202",
                    at,
                    format!(
                        "`{q}.{}`: `{first}` names no language, so no language registers this directive",
                        d.name
                    ),
                ));
            }
            return;
        }
        let Some((_, targets)) = KERNEL_DIRECTIVES.iter().find(|(n, _)| *n == d.name) else {
            // without a language there is no registry to check a bare name against
            if let Some(p) = self.product
                && !language_directives(p).contains(&d.name.as_str())
            {
                self.out.push(Diagnostic::new(
                    "R10202",
                    at,
                    format!(
                        "`{}` is registered by neither the core table nor this language \
                         (lithos 3.2.2)",
                        d.name
                    ),
                ));
            }
            return;
        };
        let is_fn = |h: Option<&str>| h.is_some_and(|h| h == "fn" || h.ends_with(" fn"));
        let ok = match (targets, target) {
            (_, Target::Nothing) | (Targets::FileModule, Target::Entry { .. }) => false,
            (Targets::FileModule, Target::File)
            | (Targets::ItemsBlocks, Target::Entry { .. } | Target::Scope { .. } | Target::File) => {
                true
            }
            (Targets::FileModule, Target::Scope { head }) => {
                head.is_some_and(|h| h.ends_with("module"))
            }
            (Targets::Items, Target::Entry { item, .. }) => item,
            (Targets::Functions, Target::Entry { item, head }) => item && is_fn(head),
            (Targets::Functions, Target::Scope { head }) => head.is_none() || is_fn(head),
            // `#![allow(..)]` waives on the whole scope
            (Targets::Items | Targets::Functions, Target::File)
            | (Targets::Items, Target::Scope { .. }) => d.name == "allow",
        };
        if !ok {
            let what = match targets {
                Targets::Items => "items",
                Targets::ItemsBlocks => "items and blocks",
                Targets::Functions => "functions and blocks",
                Targets::FileModule => "a file or module, written `#![..]`",
            };
            let on = match target {
                Target::Nothing => "nothing (no item follows it)",
                Target::File => "the file",
                Target::Scope { .. } => "the enclosing block",
                Target::Entry { item: true, .. } => "this item",
                Target::Entry { item: false, .. } => "a statement",
            };
            self.out.push(Diagnostic::new(
                "R10203",
                at,
                format!("`{}` is legal on {what}, not on {on}", d.name),
            ));
        }
    }

    fn use_header(&self, sig: &[Item<'_>]) -> Option<UseHeader> {
        let toks: Vec<Token> = sig.iter().filter_map(|x| x.tok()).collect();
        let t = |i: usize| toks.get(i).map(|t| self.text(*t));
        if t(2) != Some(":") {
            return None;
        }
        let product = t(1)?.to_owned();
        let subject = t(3)?.to_owned();
        let mut i = 4;
        let mut rev = None;
        let mut fit = None;
        let mut path = Vec::new();
        let mut alias = None;
        while let Some(x) = t(i) {
            match x {
                "@" => {
                    rev = t(i + 1).map(str::to_owned);
                    i += 2;
                }
                "#" if t(i + 1) == Some("fit") && t(i + 2) == Some("=") => {
                    fit = t(i + 3).map(str::to_owned);
                    i += 4;
                }
                "." => {
                    if let Some(w) = t(i + 1) {
                        path.push(w.to_owned());
                    }
                    i += 2;
                }
                "as" => {
                    alias = t(i + 1).map(str::to_owned);
                    break;
                }
                _ => break,
            }
        }
        let end = toks
            .iter()
            .rev()
            .find(|t| self.text(**t) != ";")
            .map_or(toks[0].span.end, |t| t.span.end);
        Some(UseHeader {
            product,
            subject,
            rev,
            fit,
            path,
            alias,
            span: Span::new(toks[0].span.start, end),
        })
    }
}
