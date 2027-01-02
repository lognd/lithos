//! Stage 1: the item readers of the slice subset over the CST (package WP-F2). Nothing is public
//! here: `check_program` is the one entry.
//!
//! The subset is slice 2 plan 3.1: `use`, `policy`, `runtime`, `let`, `task`, `run`,
//! `watchdog`. The files of a program share one scope (decision N14-L443). `const`, `layout`,
//! `shared`, `fn` and `plant` are read for their shape and carried in `Items.unbuilt`; the mid stage
//! refuses them as not built (N14-L444, ticket ~4JFPNC2). Every other item head, clause, expression or type is
//! `FrontDefect::UnsupportedAt`: its form, file, line, column and a plain-words sentence (rule 1 of
//! plan section 4; decision N14-L417). A form outside the subset that starts a line where an item
//! or statement could start is read as a missing `;` before it, `R10201 syntax_unexpected` at the
//! place the `;` belongs. A name of the board resolves against the board binding and the fact
//! base, or is `R20201 name_unresolved`.

/// The byte range of a body finding as a span.
fn bspan((a, b): (usize, usize)) -> Span {
    Span::new(
        u32::try_from(a).unwrap_or(u32::MAX),
        u32::try_from(b).unwrap_or(u32::MAX),
    )
}

/// Push the findings of a typed `const` or `fn` body as diagnostics.
fn report_body_findings(rd: &mut Rd<'_>, ds: &[fnbody::Dg]) {
    for d in ds {
        if let Some(first) = d.also {
            let first = rd.span(bspan(first));
            let name = d
                .args
                .iter()
                .map(|(_, v)| v.as_str())
                .next()
                .unwrap_or_default();
            let err = rd.name_taken(name, &first, bspan(d.at), "this body");
            drop(err);
        } else if d.args.is_empty() {
            rd.user_note(d.code, bspan(d.at), d.note.clone());
        } else {
            let args: Vec<(&str, String)> = d.args.iter().map(|(k, v)| (*k, v.clone())).collect();
            rd.user(d.code, bspan(d.at), &args);
        }
    }
}

/// The first byte of `s` as a `usize`.
fn at_of(s: Span) -> usize {
    usize::try_from(s.start).unwrap_or(0)
}

mod adc;
mod body;
mod calls;
mod claims;
mod constval;
mod count;
mod decl;
mod duty;
mod elemorder;
pub mod fnbody;
pub mod fneval;
mod nonespell;
mod stateform;
pub use decl::{std_fn, std_module_items};
pub use duty::duties;
pub use pwm::compare as duty_compare;
mod i2c;
mod pct;
mod pct_initial;
mod policy;
mod pwm;
mod rat;
mod rich;
mod runtime;
mod sense;
mod spelling;
mod spi;
mod task;
mod tree;
mod usart;

use regolith_diag::{Code, Diagnostic, Symbol};
use regolith_num::Exact;
use regolith_syntax::{
    Element, KeywordTable, LineIndex, Node, NodeKind, Position, Product, Span, Token, TokenKind,
};

use crate::board::Board;
use crate::facts::FactDb;
use crate::types::{FrontDefect, FrontFailure, Items, Let, LetValue, Policy, Refusal};

pub(crate) use tree::{
    Arg, Tt, Unsup, V, Val, describe, entry_trees, is_punct, unsupported_at, value, word,
};

/// Why a reader stopped: a tool defect ends the program, a user finding ends the item.
#[derive(Debug)]
pub(crate) enum Stop {
    /// A broken invariant.
    Defect(FrontDefect),
    /// A form outside the subset, before it is located.
    Unsup(Unsup),
    /// A user diagnostic was pushed to [`Rd::diags`].
    User,
}

impl From<FrontDefect> for Stop {
    fn from(d: FrontDefect) -> Stop {
        Stop::Defect(d)
    }
}

impl From<Unsup> for Stop {
    fn from(u: Unsup) -> Stop {
        Stop::Unsup(u)
    }
}

/// A reader's result.
pub(crate) type R<T> = Result<T, Stop>;

/// The kind of a quantity of the subset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A duration, in seconds.
    Time,
    /// A frequency, in Hz.
    Freq,
    /// A voltage, in V.
    Volt,
    /// A current, in A.
    Amp,
    /// A ratio written in dB or %.
    Ratio,
}

/// The unit suffix of a quantity literal.
fn unit_of(text: &str) -> &str {
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(&c) = b.get(i) {
        let exponent = matches!(c, b'e' | b'E')
            && b.get(i + 1)
                .is_some_and(|n| n.is_ascii_digit() || matches!(n, b'+' | b'-'));
        if c.is_ascii_digit() || matches!(c, b'.' | b'_') {
            i += 1;
        } else if exponent {
            i += 2;
        } else {
            break;
        }
    }
    &text[i..]
}

/// The kind of a unit this toolchain reads and its scale to the base unit, `mul / den`.
fn scale_of(unit: &str) -> Option<(Kind, i64, i64)> {
    Some(match unit {
        "s" => (Kind::Time, 1, 1),
        "ms" => (Kind::Time, 1_000, 1),
        "us" => (Kind::Time, 1_000_000, 1),
        "ns" => (Kind::Time, 1_000_000_000, 1),
        "Hz" => (Kind::Freq, 1, 1),
        "kHz" => (Kind::Freq, 1, 1_000),
        "MHz" => (Kind::Freq, 1, 1_000_000),
        "GHz" => (Kind::Freq, 1, 1_000_000_000),
        "V" => (Kind::Volt, 1, 1),
        "mV" => (Kind::Volt, 1_000, 1),
        "A" => (Kind::Amp, 1, 1),
        "mA" => (Kind::Amp, 1_000, 1),
        "dB" => (Kind::Ratio, 1, 1),
        "%" => (Kind::Ratio, 100, 1),
        _ => return None,
    })
}

/// The state of one source file's reading.
pub(crate) struct Rd<'a> {
    /// The path a span prints.
    pub(crate) path: &'a str,
    /// The source text.
    pub(crate) src: &'a str,
    index: LineIndex,
    /// The board.
    pub(crate) board: &'a Board,
    /// The fact base.
    pub(crate) facts: &'a FactDb,
    /// The alias of the `use` line.
    pub(crate) alias: Option<String>,
    /// User findings, in source order.
    pub(crate) diags: Vec<Diagnostic>,
    /// The workspace `[policy]` ceilings; `None`: a program with no manifest.
    pub(crate) ceilings: Option<crate::types::Ceilings>,
    /// The names of task bodies that a later file may declare, checked at the end.
    pub(super) pending: Vec<rich::Pending>,
    /// The typed `const` items of the numeric subset, which a `fn` body names.
    pub(crate) bconsts: fnbody::Ctx,
    /// The `bool` `const` items read so far, which a task body names.
    pub(crate) bool_consts: Vec<(String, bool)>,
    /// The `Q34101` findings of the touches of a `shared` parameter: the finding, the task (filled by
    /// the task reader) and the parameter. The object is named by the run line, read later.
    pub(super) shared_touches: Vec<(usize, String, u32)>,
}

impl<'a> Rd<'a> {
    /// A reader of `src`.
    pub(crate) fn new(path: &'a str, src: &'a str, board: &'a Board, facts: &'a FactDb) -> Rd<'a> {
        Rd {
            path,
            src,
            index: LineIndex::new(src),
            board,
            facts,
            alias: None,
            diags: Vec::new(),
            ceilings: None,
            pending: Vec::new(),
            bconsts: fnbody::Ctx::default(),
            bool_consts: Vec::new(),
            shared_touches: Vec::new(),
        }
    }

    /// Read `src` from here on: spans are of that file, the findings accumulate.
    pub(crate) fn enter(&mut self, path: &'a str, src: &'a str) {
        self.path = path;
        self.src = src;
        self.index = LineIndex::new(src);
    }

    /// The `regolith-diag` span of `s`.
    pub(crate) fn span(&self, s: Span) -> regolith_diag::Span {
        let a = self.index.line_col(s.start);
        let b = self.index.line_col(s.end);
        regolith_diag::Span {
            file: self.path.to_owned(),
            line: a.line,
            col: a.col,
            end_line: b.line,
            end_col: b.col,
        }
    }

    /// Push a finding of `code` at `s` with its template arguments; returns [`Stop::User`].
    pub(crate) fn user(&mut self, code: &str, s: Span, args: &[(&str, String)]) -> Stop {
        let Ok(c) = code.parse::<Code>() else {
            return Stop::Defect(FrontDefect::Internal(format!("code {code} does not parse")));
        };
        let mut d = Diagnostic::new(c).span(self.span(s));
        for (k, v) in args {
            d = d.arg(*k, v.clone());
        }
        self.diags.push(d);
        Stop::User
    }

    /// Push a finding of `code` at `s` with a plain-words note; returns [`Stop::User`].
    pub(crate) fn user_note(&mut self, code: &str, s: Span, note: String) -> Stop {
        let at = self.span(s);
        self.diag_at(code, at, note);
        Stop::User
    }

    /// Push a finding of `code` at a printed span with a plain-words note.
    pub(crate) fn diag_at(&mut self, code: &str, at: regolith_diag::Span, note: String) {
        match code.parse::<Code>() {
            Ok(c) => self.diags.push(Diagnostic::new(c).span(at).note(note)),
            Err(_) => unreachable!("code literal {code}"),
        }
    }

    /// `C53126 block_name_taken` for `name` taken at `s` after `first` (N14-L443): both places
    /// are named, `scope` is what they share.
    pub(crate) fn name_taken(
        &mut self,
        name: &str,
        first: &regolith_diag::Span,
        s: Span,
        scope: &str,
    ) -> Stop {
        let place = |p: &regolith_diag::Span| format!("{}:{}", p.file, p.line);
        let (a, b) = (place(first), place(&self.span(s)));
        self.user(
            "C53126",
            s,
            &[
                ("a", a),
                ("b", b),
                ("scope", scope.to_owned()),
                ("name", name.to_owned()),
            ],
        )
    }

    /// `R20201 name_unresolved` for `name` at `s`.
    pub(crate) fn unresolved(&mut self, name: &str, s: Span) -> Stop {
        let at = self.index.line_col(s.start).to_string();
        self.user("R20201", s, &[("name", name.to_owned()), ("span", at)])
    }

    /// `R20201 name_unresolved` for a pin written `name` that the board knows only in another
    /// case: a pin is spelled in upper case, and the note names that spelling.
    pub(crate) fn unresolved_pin_case(&mut self, name: &str, s: Span) -> Stop {
        let at = self.index.line_col(s.start).to_string();
        let note = format!(
            "write the pin as `{}`; a pin name is in upper case",
            name.to_ascii_uppercase()
        );
        match "R20201".parse::<Code>() {
            Ok(c) => {
                let d = Diagnostic::new(c)
                    .span(self.span(s))
                    .arg("name", name.to_owned())
                    .arg("span", at)
                    .note(note);
                self.diags.push(d);
                Stop::User
            }
            Err(_) => unreachable!("code literal R20201"),
        }
    }

    /// The segments after the board alias of a `board.<..>` path; `R20201` when the first
    /// segment is not the alias of the `use` line.
    pub(crate) fn board_path<'p>(&mut self, segs: &'p [String], s: Span) -> R<&'p [String]> {
        match (segs.split_first(), &self.alias) {
            (Some((head, rest)), Some(alias)) if head == alias && !rest.is_empty() => Ok(rest),
            _ => Err(self.unresolved(&segs.join("."), s)),
        }
    }

    /// The one name after the alias, `board.<name>`.
    pub(crate) fn board_name(&mut self, v: &Val) -> R<Symbol> {
        match &v.v {
            V::Path(segs) => {
                let rest = self.board_path(segs, v.span)?;
                if rest.len() == 1 {
                    Ok(Symbol::new(rest[0].clone()))
                } else {
                    Err(self.unresolved(&segs.join("."), v.span))
                }
            }
            V::Word(w) => Err(self.unresolved(w, v.span)),
            _ => Err(self.unsupported_val(v).into()),
        }
    }

    /// `board.<peripheral>`, checked against the fact base.
    pub(crate) fn peripheral(&mut self, v: &Val) -> R<Symbol> {
        let name = self.board_name(v)?;
        if self.facts.peripheral(&name).is_some() {
            Ok(name)
        } else {
            let alias = self.alias.clone().unwrap_or_default();
            Err(self.unresolved(&format!("{alias}.{name}"), v.span))
        }
    }

    /// The refusal of a value outside the subset, naming its form.
    pub(crate) fn unsupported_val(&self, v: &Val) -> Unsup {
        self.unsupported_val_as(v, "a value of another form")
    }

    /// The refusal of a value outside the subset where `expected` is read (plain words).
    pub(crate) fn unsupported_val_as(&self, v: &Val, expected: &str) -> Unsup {
        let text = v.span.text(self.src);
        if let V::Binary(op, at, ..) = &v.v {
            return Unsup::new(
                op.clone(),
                *at,
                format!("`{op}` in `{text}`; this toolchain reads {expected} here"),
            );
        }
        let head: String = text
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        let form = if head.is_empty() {
            text.to_owned()
        } else {
            head
        };
        Unsup::new(
            form,
            v.span,
            format!("the value `{text}`; this toolchain reads {expected} here"),
        )
    }

    /// The located refusal of `u`, or `R10201 syntax_unexpected` at the end of the token before
    /// it when `u` starts a line and an item or a statement could start there: the `;` that ends
    /// the entry before it is missing (lithos 3, Syntax: parsing resumes at an item head that
    /// starts a line). `item` is the entry the reader was in.
    pub(crate) fn locate(&mut self, u: Unsup, item: &Node) -> Stop {
        let at = u.at.unwrap_or(item.span);
        if let Some(prev) = missing_semicolon(item, at, self.src) {
            let p = prev.text(self.src).to_owned();
            let next = describe_at(at, self.src);
            let gap = Span::new(prev.span.end, prev.span.end);
            let d = Diagnostic::new(match "R10201".parse::<Code>() {
                Ok(c) => c,
                Err(_) => return Stop::Defect(FrontDefect::Internal("code R10201".to_owned())),
            })
            .span(self.span(gap))
            .note(format!(
                "expected `;` after `{p}`: `{next}` on the next line starts a new item or statement"
            ));
            self.diags.push(d);
            return Stop::User;
        }
        Stop::Defect(FrontDefect::UnsupportedAt(Refusal {
            form: u.form,
            span: self.span(at),
            what: u.what,
        }))
    }

    /// `R10201 syntax_unexpected` when the statement `entry` of a body does not end in `;`
    /// (lithos 3, Syntax: every statement of a block not ending in `}` is terminated, the last one
    /// too); spanned
    /// at the end of its last token. False when the `;` is there.
    pub(crate) fn unterminated(&mut self, entry: &Node) -> bool {
        let mut toks = Vec::new();
        tokens(entry, &mut toks);
        let Some(&last) = toks.last() else {
            return false;
        };
        // A statement that ends in a block (`if .. { .. }`) needs no `;`.
        if matches!(last.text(self.src), ";" | "}") {
            return false;
        }
        let p = last.text(self.src).to_owned();
        let gap = Span::new(last.span.end, last.span.end);
        let at = self.span(gap);
        self.diag_at(
            "R10201",
            at,
            format!("expected `;` after `{p}`: every statement of a body ends in `;`"),
        );
        true
    }

    /// Every quantity literal of `v` has a unit this toolchain reads, else `R25313`. A unit
    /// expression in brackets (`0.8[V/A]`) is taken as written.
    pub(crate) fn units(&mut self, v: &Val) -> R<()> {
        match &v.v {
            V::Qty(t) => {
                let unit = unit_of(t);
                if unit.starts_with('[') || scale_of(unit).is_some() {
                    Ok(())
                } else {
                    Err(self.user("R25313", v.span, &[("unit", unit.to_owned())]))
                }
            }
            V::Call(_, args) => args.iter().try_for_each(|a| self.units(&a.val)),
            V::Method(base, _, args) => {
                self.units(base)?;
                args.iter().flatten().try_for_each(|a| self.units(&a.val))
            }
            V::List(items) => items.iter().try_for_each(|i| self.units(i)),
            V::Not(inner)
            | V::Neg(inner)
            | V::Suffixed(_, inner)
            | V::OrReturn(inner, ..)
            | V::Ref(inner) => self.units(inner),
            V::Binary(_, _, l, r) => {
                self.units(l)?;
                self.units(r)
            }
            V::Word(_)
            | V::Dot(_)
            | V::Path(_)
            | V::Index(..)
            | V::Spread(_)
            | V::Int(_)
            | V::Str(_)
            | V::Ty(_) => Ok(()),
        }
    }

    /// A quantity of `kind` in its base unit: seconds or Hz.
    pub(crate) fn qty(&mut self, v: &Val, kind: Kind) -> R<Exact> {
        let text = match &v.v {
            V::Qty(t) => t.clone(),
            V::Int(_) => {
                let (q, unit) = if kind == Kind::Time {
                    ("a duration", "ms")
                } else {
                    ("a frequency", "Hz")
                };
                return Err(self.user(
                    "R25201",
                    v.span,
                    &[
                        ("literal", v.span.text(self.src).to_owned()),
                        ("quantity", q.to_owned()),
                        ("unit", unit.to_owned()),
                    ],
                ));
            }
            _ => return Err(self.unsupported_val(v).into()),
        };
        let unit = unit_of(&text);
        let num = &text[..text.len() - unit.len()];
        let Some((k, den, mul)) = scale_of(unit) else {
            return Err(self.user("R25313", v.span, &[("unit", unit.to_owned())]));
        };
        if k != kind {
            return Err(self.user("R25301", v.span, &[("expr", text.clone())]));
        }
        let internal = |e: regolith_num::NumError| {
            Stop::Defect(FrontDefect::Internal(format!("{text}: {e:?}")))
        };
        let mag = Exact::from_decimal(num).map_err(internal)?;
        let scale = Exact::ratio(mul, den).map_err(internal)?;
        mag.checked_mul(&scale).map_err(internal)
    }
}

/// A file's (path, source) with the error and fn counts when its read began.
type FileMark<'a> = ((&'a str, &'a str), usize, usize);

/// The items of one program, read from its sources in order.
pub(crate) struct Reading<'a> {
    policy: Option<Policy>,
    runtime: Option<crate::types::Runtime>,
    lets: Vec<Let>,
    /// `let` names with a user finding: a claim naming one is not reported again.
    failed_lets: Vec<String>,
    tasks: Vec<crate::types::Task>,
    consts: Vec<crate::types::ConstItem>,
    layouts: Vec<crate::types::LayoutItem>,
    shared: Vec<crate::types::SharedItem>,
    fns: Vec<crate::types::FnItem>,
    errors: Vec<crate::outcome::ErrorItem>,
    /// Per file read: the file, and how many `error` items and `fn` items came before it.
    marks: Vec<FileMark<'a>>,
    /// The `unmodelled` sets, file-level and task-owned, and the claims (read, carried).
    unmodelled: Vec<crate::types::UnmodelledSet>,
    requires: Vec<crate::types::Require>,
    progress: Vec<crate::types::Progress>,
    variants: Vec<crate::types::Variant>,
    /// Tasks whose body has a user finding: a `run` or `watch` naming one is not reported again.
    failed_tasks: Vec<String>,
    /// Each with the path and text of its file.
    runs: Vec<((&'a str, &'a str), task::RawRun)>,
    root: Option<((&'a str, &'a str), task::RawRoot)>,
    /// The names declared at the top level, over every file.
    names: Vec<(String, regolith_diag::Span)>,
    /// The items that are read and not built, in source order: the mid refuses them.
    unbuilt: Vec<Refusal>,
    first_span: Option<regolith_diag::Span>,
    /// The `policy` item has a user finding: the checks that read the policy are not run, so its
    /// finding is the one reported.
    policy_failed: bool,
}

impl<'a> Reading<'a> {
    /// No items yet.
    pub(crate) fn new() -> Reading<'a> {
        Reading {
            policy: None,
            runtime: None,
            lets: Vec::new(),
            failed_lets: Vec::new(),
            tasks: Vec::new(),
            consts: Vec::new(),
            layouts: Vec::new(),
            shared: Vec::new(),
            fns: Vec::new(),
            errors: Vec::new(),
            unmodelled: Vec::new(),
            requires: Vec::new(),
            progress: Vec::new(),
            variants: Vec::new(),
            failed_tasks: Vec::new(),
            runs: Vec::new(),
            marks: Vec::new(),
            root: None,
            names: Vec::new(),
            unbuilt: Vec::new(),
            first_span: None,
            policy_failed: false,
        }
    }

    /// Read the top-level items of one file. `alias` is the alias of its `use` line.
    ///
    /// # Errors
    /// A form outside the subset; user findings go to `rd.diags`.
    pub(crate) fn read_file(&mut self, rd: &mut Rd<'a>, cst: &Node) -> Result<(), FrontDefect> {
        if self.first_span.is_none() {
            self.first_span = Some(rd.span(Span::new(0, 0)));
        }
        self.marks
            .push(((rd.path, rd.src), self.errors.len(), self.fns.len()));
        for n in cst.nodes() {
            let u = match n.kind {
                NodeKind::Entry(_) => None,
                NodeKind::InnerAttr => Some(Unsup::new(
                    "#![",
                    n.span,
                    "an inner attribute such as `#![profile(bringup)]`; this toolchain builds \
                     no profile, so delete the line and write each decision the profile would \
                     default (quartzite 27.3a): `task.deadline`, `startup.identity` and `waivers` \
                     in the policy, `let cause = board.reset_cause;`, `watchdog board.<w> ..`",
                )),
                NodeKind::Attr => Some(Unsup::new(
                    "#[",
                    n.span,
                    "an attribute `#[..]` on an item; this toolchain reads items without attributes",
                )),
                _ => Some(Unsup::new(
                    describe(&Tt::Block(n), rd.src),
                    n.span,
                    "a block outside an item; this toolchain reads `use`, `policy`, `runtime`, \
                     `let`, `task`, `run`, `watchdog`, `unmodelled`, `require`, `progress` and \
                     `variant` items",
                )),
            };
            let r = match u {
                Some(u) => Err(u.into()),
                None => self.item(rd, n),
            };
            match r {
                Ok(()) | Err(Stop::User) => {}
                Err(Stop::Unsup(u)) => {
                    if let Stop::Defect(d) = rd.locate(u, n) {
                        return Err(d);
                    }
                    // a missing `;`: the task the entry starts is reported, not its runs
                    let ts = entry_trees(n, rd.src);
                    if ts.first().and_then(|t| word(t, rd.src)) == Some("task")
                        && let Some(name) = ts.get(1).and_then(|t| word(t, rd.src))
                    {
                        self.failed_tasks.push(name.to_owned());
                    }
                }
                Err(Stop::Defect(d)) => return Err(d),
            }
        }
        Ok(())
    }

    /// One name of the program's scope; a second declaration is refused.
    fn declare(&mut self, rd: &mut Rd<'_>, head: &str, ts: &[Tt<'_>]) -> R<()> {
        const DECLARING: [&str; 9] = [
            "let",
            "task",
            "const",
            "layout",
            "shared",
            "plant",
            "fn",
            "unmodelled",
            "error",
        ];
        if !DECLARING.contains(&head) {
            return Ok(());
        }
        let Some((name, at)) = ts.get(1).and_then(|t| Some((word(t, rd.src)?, t.span()))) else {
            return Ok(()); // the item's reader refuses its shape
        };
        if head == "error" && self.errors.iter().any(|e| e.name == name) {
            return Ok(()); // a set named twice is `Q25812 error_set_name_clash`, found at `finish`
        }
        if let Some((_, first)) = self.names.iter().find(|(n, _)| n == name) {
            let first = first.clone();
            return Err(rd.name_taken(name, &first, at, "the program"));
        }
        self.names.push((name.to_owned(), rd.span(at)));
        Ok(())
    }

    /// What a name this program declares is, for the order of type arguments: an integer `const` is
    /// a constant, a `layout` is a type; any other name resolves to nothing here.
    fn class_of(&self, rd: &Rd<'_>, name: &str) -> Option<elemorder::Class> {
        if self.layouts.iter().any(|l| l.name.as_str() == name) {
            return Some(elemorder::Class::Type);
        }
        let konst = self.consts.iter().find(|c| c.name.as_str() == name)?;
        let integer = matches!(konst.value, Some(crate::types::ConstVal::Int(_)))
            || rd.bconsts.scalar(name).is_some_and(|(_, frac)| frac == 0);
        integer.then_some(elemorder::Class::Const)
    }

    /// Carry an item that is read and not built (the mid stage refuses it).
    fn defer(&mut self, rd: &Rd<'_>, head: &str, at: Span) {
        self.unbuilt.push(Refusal {
            form: head.to_owned(),
            span: rd.span(at),
            what: format!("the item `{head}` is read and not built: no image holds it yet"),
        });
    }

    /// `const`, `layout`, `shared`, `fn` and `plant`: the item is read and typed, and deferred (no
    /// image holds it yet).
    fn read_unbuilt(&mut self, rd: &mut Rd<'_>, head: &str, ts: &[Tt<'_>], span: Span) -> R<()> {
        let name = ts.get(1).and_then(|t| word(t, rd.src)).map(Symbol::new);
        match head {
            "const" => {
                let (ty, mut value) = read_binding(rd, ts, false, &self.layouts)?;
                let src = rd.src;
                let found =
                    rd.bconsts
                        .const_item(span.text(src), at_of(span), &fnbody::Opts::default());
                if !found.is_empty() {
                    report_body_findings(rd, &found);
                    return Err(Stop::User);
                }
                // a `.to` of an exact expression into a `fixed<iN, frac: f>` is its mantissa (N14-L449)
                if let (
                    None,
                    Some(crate::types::DeclTy::Scalar(crate::types::Ty::Num(n))),
                    Some(name),
                ) = (&value, &ty, &name)
                {
                    value = rd
                        .bconsts
                        .const_mant(name.as_str())
                        .and_then(|m| i64::try_from(m).ok())
                        .map(|mant| crate::types::ConstVal::Fixed { mant, frac: n.frac });
                }
                let evaluated = value.is_some();
                if let (Some(name), Some(crate::types::ConstVal::Bool(b))) = (&name, &value) {
                    rd.bool_consts.push((name.as_str().to_owned(), *b));
                }
                if let Some(name) = name {
                    self.consts.push(crate::types::ConstItem {
                        name,
                        ty,
                        value,
                        span: rd.span(span),
                    });
                }
                // an evaluated `const` is built: nothing in an image reads it before a body does
                if evaluated {
                    return Ok(());
                }
            }
            "shared" => {
                let (ty, value) = read_binding(rd, ts, true, &self.layouts)?;
                let evaluated = value.is_some();
                if let (Some(name), Some(ty)) = (name, ty) {
                    self.shared.push(crate::types::SharedItem {
                        name,
                        ty,
                        value,
                        span: rd.span(span),
                    });
                }
                // an evaluated `shared` is built: the mid lays it out (or refuses it by size)
                if evaluated {
                    return Ok(());
                }
            }
            "layout" => {
                let item = read_layout(rd, ts, span)?;
                self.layouts.push(item);
            }
            "fn" => {
                let mut f = decl::read_fn(rd, ts, span)?;
                // `fn name(..) -> T;` declares a signature and places nothing in an image; a call
                // of it is read by `calls` and is refused by a build (N14-M267)
                if f.body.is_none() {
                    self.fns.push(f);
                    return Ok(());
                }
                let src = rd.src;
                let run = rd
                    .bconsts
                    .fn_item(span.text(src), at_of(span), &fnbody::Opts::default());
                report_body_findings(rd, &run.diags);
                if let Some(s) = &run.summary {
                    f.typed = Some(s.finish(&|r| rd.span(bspan(r))));
                }
                let f_typed = f.typed.is_some();
                self.fns.push(f);
                if !run.diags.is_empty() {
                    return Err(Stop::User);
                }
                if let Some((at, what)) = run.not_built {
                    self.unbuilt.push(Refusal {
                        form: "fn".to_owned(),
                        span: rd.span(bspan(at)),
                        what: format!("not built: {what}"),
                    });
                    return Ok(());
                }
                // a typed body is built: it puts no code in an image until a body calls it, and a
                // call is lowered (or refused) at the call (N14-L449)
                if f_typed {
                    return Ok(());
                }
            }
            _ => read_plant(rd, ts)?,
        }
        self.defer(rd, head, ts[0].span());
        Ok(())
    }

    #[allow(clippy::too_many_lines)] // one arm per item kind
    fn item(&mut self, rd: &mut Rd<'a>, n: &Node) -> R<()> {
        let ts = entry_trees(n, rd.src);
        let Some(head) = ts.first().and_then(|t| word(t, rd.src)) else {
            return Err(unsupported_at(&ts, rd.src, ITEMS).into());
        };
        self.declare(rd, head, &ts)?;
        let declared = |w: &str| self.class_of(rd, w);
        if let Some(f) = elemorder::find(n.span.text(rd.src), &declared) {
            let at = n.span.start + u32::try_from(f.at).unwrap_or(0);
            let end = at + u32::try_from(f.len).unwrap_or(0);
            return Err(rd.user_note("Q25715", Span::new(at, end), f.why));
        }
        let spelling = || {
            nonespell::find(n.span.text(rd.src)).or_else(|| stateform::find(n.span.text(rd.src)))
        };
        if let Some(f) = spelling() {
            let at = n.span.start + u32::try_from(f.at).unwrap_or(0);
            let end = at + u32::try_from(f.len).unwrap_or(0);
            return Err(rd.user_note(f.code, Span::new(at, end), f.why));
        }
        if let Err((refuse, why)) = pct::check_item(n.span.text(rd.src)) {
            return Err(match refuse {
                pct::Refuse::Code(code) => rd.user_note(code, n.span, why),
                pct::Refuse::NotBuilt => Unsup::new("pct", n.span, why).into(),
            });
        }
        match head {
            "const" | "layout" | "shared" | "plant" | "fn" => {
                self.read_unbuilt(rd, head, &ts, n.span)
            }
            "error" => match crate::outcome::parse_error_item(n.span.text(rd.src), n.span.start) {
                Ok(e) => {
                    self.errors.push(e);
                    Ok(())
                }
                Err(crate::outcome::TypeError::Refused(f)) => {
                    let why = format!("{}: write `{}`", f.slug, f.fixit.as_deref().unwrap_or(""));
                    Err(rd.user_note(f.code, f.span, why))
                }
                Err(_) => {
                    Err(unsupported_at(&ts, rd.src, "`error <Name> = <member> | ..;`").into())
                }
            },
            "use" => Ok(()), // read from the AST `use` header by `check`
            "policy" => {
                let p = policy::read(rd, &ts, n.span).inspect_err(|e| {
                    if matches!(e, Stop::User) {
                        self.policy_failed = true;
                    }
                })?;
                if self.policy.replace(p).is_some() {
                    return Err(Unsup::new(
                        "policy",
                        n.span,
                        "a second `policy` item; this toolchain reads one per program",
                    )
                    .into());
                }
                Ok(())
            }
            "runtime" => {
                let r = runtime::read(rd, &ts, n.span)?;
                if self.runtime.replace(r).is_some() {
                    return Err(Unsup::new(
                        "runtime",
                        n.span,
                        "a second `runtime` item; this toolchain reads one per program",
                    )
                    .into());
                }
                Ok(())
            }
            "let" => {
                let l =
                    read_let(rd, &ts, n.span, &self.lets, &self.failed_lets).inspect_err(|e| {
                        if matches!(e, Stop::User)
                            && let Some(name) = ts.get(1).and_then(|t| word(t, rd.src))
                        {
                            self.failed_lets.push(name.to_owned());
                        }
                    })?;
                self.lets.push(l);
                Ok(())
            }
            "unmodelled" => {
                let s = claims::read_set(rd, &ts, n.span, None)?;
                self.unmodelled.push(s);
                Ok(())
            }
            "require" => {
                let r = claims::read_require(rd, &ts, n.span)?;
                self.requires.push(r);
                Ok(())
            }
            "progress" => {
                let p = claims::read_progress(rd, &ts, n.span)?;
                self.progress.push(p);
                Ok(())
            }
            "variant" => {
                let v = claims::read_variant(rd, &ts, n.span)?;
                self.variants.push(v);
                Ok(())
            }
            "task" => match task::read_task(rd, &ts, n.span) {
                Ok((t, sets)) => {
                    for s in &sets {
                        if self.unmodelled.iter().any(|o| o.name == s.name)
                            || self.names.iter().any(|(o, _)| o == s.name.as_str())
                        {
                            return Err(Unsup::new(
                                s.name.as_str(),
                                n.span,
                                format!(
                                    "`{}` declared twice: the files of a program share one scope",
                                    s.name
                                ),
                            )
                            .into());
                        }
                    }
                    self.tasks.push(t);
                    self.unmodelled.extend(sets);
                    Ok(())
                }
                Err(Stop::User) => {
                    if let Some(name) = ts.get(1).and_then(|t| word(t, rd.src)) {
                        self.failed_tasks.push(name.to_owned());
                    }
                    Err(Stop::User)
                }
                Err(d) => Err(d),
            },
            "run" => {
                let r = task::read_run(rd, &ts, n.span)?;
                self.runs.push(((rd.path, rd.src), r));
                Ok(())
            }
            "watchdog" => {
                let r = task::read_root(rd, &ts, n.span)?;
                if self.root.replace(((rd.path, rd.src), r)).is_some() {
                    return Err(Unsup::new(
                        "watchdog",
                        n.span,
                        "a second `watchdog` line; a program has one (quartzite 21.4)",
                    )
                    .into());
                }
                Ok(())
            }
            "unused" if ts.get(1).and_then(|t| word(t, rd.src)) == Some("pins") => {
                let new = "policy `pins.unused: ..`, or the board's `unused <part>: <mode>;`";
                let stop = rd.user(
                    "R10214",
                    n.span,
                    &[
                        ("old", "unused pins: ..".to_owned()),
                        ("id", "N14-Q195".to_owned()),
                        ("new", new.to_owned()),
                    ],
                );
                if let Some(d) = rd.diags.pop() {
                    rd.diags.push(d.fixit(regolith_diag::FixIt {
                        text: format!("write {new}"),
                        replace: None,
                    }));
                }
                Err(stop)
            }
            _ if ts.get(1).is_some_and(|t| is_punct(t, rd.src, "."))
                && ts.get(3).is_some_and(|t| is_punct(t, rd.src, "->")) =>
            {
                let r = task::read_event_run(rd, &ts, n.span)?;
                self.runs.push(((rd.path, rd.src), r));
                Ok(())
            }
            other => Err(Unsup::new(
                other,
                ts[0].span(),
                format!("the item `{other}`; this toolchain reads {ITEMS}"),
            )
            .into()),
        }
    }

    /// `Q25812`, `Q25813` and `Q25814` over the `error` items and the written sets of the
    /// signatures (quartzite 23.1), each at its file.
    fn check_error_sets(&self, rd: &mut Rd<'a>) {
        let mut types = Vec::new();
        let mut owner_fn = Vec::new();
        for (i, f) in self.fns.iter().enumerate() {
            for t in f
                .params
                .iter()
                .filter_map(|p| p.syntax.as_ref())
                .chain(&f.ret_syntax)
            {
                types.push(t);
                owner_fn.push(i);
            }
        }
        let file_of = |n: usize, pick: fn(&FileMark<'a>) -> usize| {
            self.marks.iter().rev().find(|m| pick(m) <= n).map(|m| m.0)
        };
        for f in crate::outcome::check_error_sets(&self.errors, &types) {
            let at = if f.code == "Q25813" {
                file_of(owner_fn[f.index], |m| m.2)
            } else {
                file_of(f.index, |m| m.1)
            };
            if let Some((path, src)) = at {
                rd.enter(path, src);
            }
            let span = rd.span(f.span);
            rd.diag_at(f.code, span, f.note);
        }
    }

    /// `R20201 name_unresolved` for a type name of an item that is no std type and no `layout`; a
    /// number type that is not built yet is the refusal of the first such name instead (~1KSZXQD).
    fn resolve_type_names(&self, rd: &mut Rd<'_>) -> Option<Refusal> {
        let layouts: Vec<Symbol> = self.layouts.iter().map(|l| l.name.clone()).collect();
        let mut unbuilt: Option<Refusal> = None;
        let mut at = |ty: &crate::types::DeclTy, span: &regolith_diag::Span| {
            let Some(n) = decl::unresolved(ty, &layouts) else {
                return;
            };
            let name = n.as_str();
            if decl::unbuilt_number(name) {
                unbuilt.get_or_insert_with(|| Refusal {
                    form: name.to_owned(),
                    span: span.clone(),
                    what: format!("the type `{name}` is not built"),
                });
                return;
            }
            let note = match decl::c_number_spelling(name) {
                Some(fix) => format!("`{name}` is written `{fix}` here"),
                None => {
                    format!("the type `{name}` is neither a std type nor a `layout` of the program")
                }
            };
            rd.diag_at("R20201", span.clone(), note);
        };
        for c in &self.consts {
            if let Some(t) = &c.ty {
                at(t, &c.span);
            }
        }
        for s in &self.shared {
            at(&s.ty, &s.span);
        }
        for l in &self.layouts {
            for f in &l.fields {
                at(&f.ty, &l.span);
            }
        }
        for f in &self.fns {
            for p in &f.params {
                at(&p.ty, &f.span);
            }
            if let Some(r) = &f.ret {
                at(r, &f.span);
            }
        }
        unbuilt
    }

    /// The items, cross-references resolved (`run` and `watch` to tasks, deadlines by policy).
    ///
    /// # Errors
    /// The user findings of every file, or a defect.
    pub(crate) fn finish(mut self, rd: &mut Rd<'a>) -> Result<Items, FrontFailure> {
        if let Some(r) = self.resolve_type_names(rd) {
            return Err(FrontFailure::Defect(FrontDefect::UnsupportedAt(r)));
        }
        self.check_error_sets(rd);
        rich::resolve(rd, &self.consts, &self.shared, &self.fns);
        let policy = self.policy.unwrap_or_else(|| Policy {
            entries: Vec::new(),
            waivers: 0,
            span: self
                .first_span
                .clone()
                .unwrap_or_else(|| rd.span(Span::new(0, 0))),
        });
        let failed = |t: &Symbol| self.failed_tasks.iter().any(|f| f == t.as_str());
        let run_names: Vec<Symbol> = self.runs.iter().map(|(_, r)| r.task().clone()).collect();
        let mut runs = Vec::new();
        for ((path, src), r) in self.runs {
            rd.enter(path, src);
            if failed(r.task()) || self.policy_failed {
                task::name_touched_objects(rd, &r);
                continue; // its task's finding is the one reported
            }
            match task::resolve_run(rd, r, &self.tasks, &self.lets, &self.shared, &policy) {
                Ok(r) => runs.push(r),
                Err(Stop::User) => {}
                Err(Stop::Defect(d)) => return Err(FrontFailure::Defect(d)),
                Err(Stop::Unsup(u)) => return Err(located(rd, u)),
            }
        }
        let root = match self
            .root
            .map(|((path, src), r)| {
                rd.enter(path, src);
                task::resolve_root(rd, r, &self.tasks, &run_names, &self.failed_tasks)
            })
            .transpose()
        {
            Ok(r) => r,
            Err(Stop::User) => None,
            Err(Stop::Defect(d)) => return Err(FrontFailure::Defect(d)),
            Err(Stop::Unsup(u)) => return Err(located(rd, u)),
        };
        // Stage 0 and kernel rows over the resolved policy (Q07216, R26344).
        if !self.policy_failed {
            policy::decisions(rd, &policy);
        }
        claims::check_variants(rd, &self.unmodelled, &self.variants);
        if !rd.diags.is_empty() {
            return Err(FrontFailure::User(std::mem::take(&mut rd.diags)));
        }
        if let Some(r) = policy::unbuilt(rd, &policy) {
            self.unbuilt.push(r);
        }
        Ok(Items {
            policy,
            runtime: self.runtime,
            lets: self.lets,
            tasks: self.tasks,
            runs,
            root,
            consts: self.consts,
            layouts: self.layouts,
            shared: self.shared,
            fns: self.fns,
            errors: self.errors,
            unmodelled: self.unmodelled,
            requires: self.requires,
            progress: self.progress,
            variants: self.variants,
            unbuilt: self.unbuilt,
        })
    }
}

/// The items a program of this toolchain holds, for a message.
const ITEMS: &str = "the items `use`, `policy`, `runtime`, `let`, `task`, `run`, `watchdog`, \
                     `unmodelled`, `require`, `progress` and `variant`";

/// The trees after the first top-level `=`.
fn after_eq<'t, 'n>(ts: &'t [Tt<'n>], src: &str) -> Option<(usize, &'t [Tt<'n>])> {
    let at = ts.iter().position(|t| is_punct(t, src, "="))?;
    Some((at, &ts[at + 1..]))
}

/// `const <name> [: <type>] = <value>;` and, `typed`, `shared <name>: <type> = <value>;`: the
/// declared type, its value checked against it.
fn read_binding(
    rd: &mut Rd<'_>,
    ts: &[Tt<'_>],
    typed: bool,
    layouts: &[crate::types::LayoutItem],
) -> R<(Option<crate::types::DeclTy>, Option<crate::types::ConstVal>)> {
    const SHAPE: &str = "`const <name>: <type> = <value>;` or `shared <name>: <type> = <value>;`";
    let named = ts.get(1).and_then(|t| word(t, rd.src)).is_some();
    let colon = ts.get(2).is_some_and(|t| is_punct(t, rd.src, ":"));
    match after_eq(ts, rd.src) {
        Some((at, rest)) if named && ((colon && at > 3) || (!typed && at == 2)) => {
            let v = value(rest, rd.src)?;
            rd.units(&v)?;
            if !colon {
                return Ok((None, constval::eval(rd, &v)?));
            }
            let ty = decl::read_ty(rd, &ts[3..at])?;
            if let crate::types::DeclTy::Scalar(crate::types::Ty::Num(n)) = &ty
                && n.dec >= 2
            {
                pct_initial::check(rd, n, &v)?;
            }
            decl::check_value(rd, &ty, &v, layouts)?;
            Ok((Some(ty), constval::eval(rd, &v)?))
        }
        _ => Err(unsupported_at(ts.get(1..).unwrap_or_default(), rd.src, SHAPE).into()),
    }
}

// frob:accept DUP002 because="read_layout, read_task and read_run each match their item's token shape; the shape text and the fields differ; drop when frob ~ZQQAAW6 ships"
/// `layout <name> { <field>: <type>, .. }`.
fn read_layout(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<crate::types::LayoutItem> {
    const SHAPE: &str = "`layout <name> { <field>: <type>, .. }`";
    let [_, name, Tt::Block(block)] = ts else {
        return Err(unsupported_at(ts.get(2..).unwrap_or_default(), rd.src, SHAPE).into());
    };
    let Some(name) = word(name, rd.src) else {
        return Err(unsupported_at(&ts[1..], rd.src, SHAPE).into());
    };
    let mut fields = Vec::new();
    for e in block.entries() {
        let f = entry_trees(e, rd.src);
        let field = f.first().and_then(|t| word(t, rd.src)).is_some();
        if !(field && f.len() > 2 && is_punct(&f[1], rd.src, ":")) {
            return Err(unsupported_at(&f, rd.src, SHAPE).into());
        }
        fields.push(decl::layout_field(rd, &f)?);
    }
    Ok(crate::types::LayoutItem {
        name: Symbol::new(name),
        fields,
        span: rd.span(span),
    })
}

/// `plant <name> = <carry subject>;`, its subject as written.
fn read_plant(rd: &Rd<'_>, ts: &[Tt<'_>]) -> R<()> {
    match after_eq(ts, rd.src) {
        Some((2, rest)) if !rest.is_empty() && word(&ts[1], rd.src).is_some() => Ok(()),
        _ => Err(unsupported_at(
            ts.get(1..).unwrap_or_default(),
            rd.src,
            "`plant <name> = <product>:<subject>#fit=<n>;`",
        )
        .into()),
    }
}

/// What a `let` of this toolchain binds, for a message.
const LET: &str = "`board.reset_cause`, a PWM claim, a converter claim, a channel read, an encoder count or a serial port claim";

/// `let <name> = board.reset_cause;` or a PWM claim (quartzite 5.1a).
fn read_let(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span, lets: &[Let], failed: &[String]) -> R<Let> {
    let (Some(name), true) = (
        ts.get(1).and_then(|t| word(t, rd.src)),
        ts.get(2).is_some_and(|t| is_punct(t, rd.src, "=")),
    ) else {
        return Err(unsupported_at(ts.get(1..).unwrap_or_default(), rd.src, LET).into());
    };
    let name = Symbol::new(name);
    let v = value(&ts[3..], rd.src)?;
    if let Some(value) = pwm::read(rd, &v, lets, failed)? {
        return Ok(Let {
            name,
            value,
            span: rd.span(span),
        });
    }
    if let Some(value) = adc::read(rd, &v, lets, failed)? {
        return Ok(Let {
            name,
            value,
            span: rd.span(span),
        });
    }
    if let Some(value) = sense::read(rd, &v, lets, failed)? {
        return Ok(Let {
            name,
            value,
            span: rd.span(span),
        });
    }
    if let Some(value) = count::read(rd, &v, lets)? {
        return Ok(Let {
            name,
            value,
            span: rd.span(span),
        });
    }
    if let Some(value) = bus_take(rd, &v, lets)? {
        return Ok(Let {
            name,
            value,
            span: rd.span(span),
        });
    }
    if let V::Call(segs, _) = &v.v
        && segs.len() > 2
        && segs.last().is_some_and(|s| s == "claim")
    {
        let take = segs.join(".");
        return Err(Unsup::new(
            "claim",
            v.span,
            format!("`{take}(..)`: a peripheral claim is not built (quartzite 5.1a)"),
        )
        .into());
    }
    let V::Path(segs) = &v.v else {
        return Err(rd.unsupported_val_as(&v, LET).into());
    };
    let rest = rd.board_path(segs, v.span)?;
    if rest != ["reset_cause"] {
        return Err(rd.unsupported_val_as(&v, LET).into());
    }
    if rd.facts.reset_cause().is_none() {
        let part = rd.facts.part().to_string();
        let facet = rd
            .facts
            .facet_span()
            .map_or_else(|| "the part facet".to_owned(), |f| f.file.clone());
        return Err(rd.user(
            "Q07009",
            v.span,
            &[
                ("name", segs.join(".")),
                ("layer", "part".to_owned()),
                ("owner", part),
                ("thing", "reset_cause record".to_owned()),
                ("file or carry", facet),
                ("where, if known", "no file of this fact set".to_owned()),
                (
                    "spelling that works here",
                    "delete the `let` line, or add a `reset_cause` record to the part facet"
                        .to_owned(),
                ),
            ],
        ));
    }
    Ok(Let {
        name,
        value: LetValue::ResetCause,
        span: rd.span(span),
    })
}

/// The claim of a serial bus peripheral (USART, SPI, I2C), or `None` when `v` is none of them.
fn bus_take(rd: &mut Rd<'_>, v: &Val, lets: &[Let]) -> R<Option<LetValue>> {
    if let Some(value) = usart::read(rd, v, lets)? {
        return Ok(Some(value));
    }
    if let Some(value) = spi::read(rd, v, lets)? {
        return Ok(Some(value));
    }
    i2c::read(rd, v, lets)
}

/// A refusal found after the items were read: every [`Unsup`] there carries its bytes.
fn located(rd: &Rd<'_>, u: Unsup) -> FrontFailure {
    let at = u.at.unwrap_or(Span::new(0, 0));
    FrontFailure::Defect(FrontDefect::UnsupportedAt(Refusal {
        form: u.form,
        span: rd.span(at),
        what: u.what,
    }))
}

/// The token before `at` when the entry `item` lacks a `;` there: `at` is a word that starts a
/// line, after a token of an earlier line, and is an item head of quartzite, `let`, `const`,
/// `state`, `var`, or the start of a statement (`<word> =`, `<word>.<word>`).
fn missing_semicolon(item: &Node, at: Span, src: &str) -> Option<Token> {
    let mut toks = Vec::new();
    tokens(item, &mut toks);
    let i = toks.iter().position(|t| t.span.start >= at.start)?;
    let tok = toks[i];
    let prev = *toks.get(i.checked_sub(1)?)?;
    if tok.span.start != at.start
        || tok.kind != TokenKind::Word
        || matches!(prev.text(src), ";" | "," | "{" | "}")
    {
        return None;
    }
    if !src
        .get(prev.span.end as usize..tok.span.start as usize)?
        .contains('\n')
    {
        return None;
    }
    let w = tok.text(src);
    let next = toks.get(i + 1).map(|t| t.text(src));
    let head = KeywordTable::builtin().has(Product::Quartzite, w, Position::Head)
        || matches!(w, "let" | "const" | "static" | "var");
    let stmt = matches!(next, Some("=" | "."))
        && toks
            .get(i + 1)
            .is_some_and(|n| n.span.start == tok.span.end || next == Some("="));
    (head || stmt).then_some(prev)
}

fn tokens(n: &Node, out: &mut Vec<Token>) {
    for c in &n.children {
        match c {
            Element::Token(t) if !t.kind.is_trivia() => out.push(*t),
            Element::Token(_) => {}
            Element::Node(m) => tokens(m, out),
        }
    }
}

/// The word (or first character) at `at`, for a message.
fn describe_at(at: Span, src: &str) -> String {
    let rest = src.get(at.start as usize..).unwrap_or_default();
    let w: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if w.is_empty() {
        rest.chars().next().map(String::from).unwrap_or_default()
    } else {
        w
    }
}
