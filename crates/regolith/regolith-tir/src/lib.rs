//! `regolith-tir` (layer L4): name resolution, the typed IR over the type spine, `use` resolution and freshness.
//!
//! Specified by lithos 14.1 (interface contract IC-TIR, lithos 4.10; task T10); its edges are the rows of
//! lithos 14.2.2. Toolchain 0.1.
//!
//! The part of IC-TIR that slice 2 calls (ticket ~HPVA0FK, decision N14-L412; code of package WP-F1):
//! carry acceptance into [`FactBase`], [`resolve_use`], and [`resolve_and_type`] as far as `use`
//! resolution. Not here yet, because their argument types do not exist: the `records` argument of
//! [`FactBase::load`] (IC-RECORDS-SCHEMA), the `spine` argument of [`resolve_and_type`], `TirItem`,
//! `TirValue`, `freshness_all`. Typing of a product's items is the product front end's in slice 2
//! (`quartzite-front`, package WP-F2).
//!
//! Not checked here (named, not silently passed): `R26001 no_edge` (no edge table is loaded),
//! `R26005 carry_stale` by a recomputed `request_hash` (the request is not recomputed; a `[locked]`
//! hash mismatch is checked), `R26006 claim_refuted` (no checker re-run), `R26101 case_space_unmapped`.

use regolith_carry::{
    Carry, Integrity, KindRegistry, Lock, PROFILE_V1, hash, integrity, parse, print,
};
use regolith_diag::{Diagnostic, Symbol};
use regolith_syntax::{Ast, UseHeader};
use regolith_units::UnitTable;

/// Stage 0: the accepted carries, the unit table and the lock of one build.
#[derive(Debug, Clone)]
pub struct FactBase {
    carries: Vec<Carry>,
    lock: Option<Lock>,
}

impl FactBase {
    /// Accept the carries of a build. `lock` is `None` where the caller has no `lithos.lock`.
    ///
    /// Each carry is printed by the one canonical printer and read back through the acceptance
    /// matrix of `regolith-carry` (lithos 4.8), so a carry built in memory meets the same refusals
    /// as one read from a file. Every refused carry gives one diagnostic, in the order given.
    ///
    /// # Errors
    /// The kernel carry codes (`R008xx`, `R26002 registry_mismatch`) of every carry that fails
    /// acceptance.
    // frob:tests crates/regolith/regolith-tir/tests/freeze.rs::the_ic_tir_stub_signatures_are_the_frozen_ones
    // frob:tests crates/regolith/regolith-tir/tests/accept.rs::a_carry_that_fails_acceptance_is_refused_with_its_kernel_code
    pub fn load(
        carries: &[Carry],
        units: &UnitTable,
        lock: Option<&Lock>,
    ) -> Result<FactBase, Vec<Diagnostic>> {
        // The unit table is held by the T10 FactBase for record schemas; slice 2 reads no record.
        let _ = units;
        let registry = KindRegistry::builtin();
        let mut out = Vec::new();
        for c in carries {
            if let Err(e) = parse(&print(c), registry, &[PROFILE_V1]) {
                out.push(
                    e.to_diag()
                        .arg("subject", c.subject().to_owned())
                        .witness("subject", c.subject().to_owned()),
                );
            }
        }
        if out.is_empty() {
            Ok(FactBase {
                carries: carries.to_vec(),
                lock: lock.cloned(),
            })
        } else {
            Err(out)
        }
    }

    /// The accepted carries, in the order given to [`FactBase::load`].
    // frob:tests crates/regolith/regolith-tir/tests/freeze.rs::the_ic_tir_stub_signatures_are_the_frozen_ones
    // frob:tests crates/regolith/regolith-tir/tests/accept.rs::the_accepted_carries_keep_their_order
    pub fn carries(&self) -> &[Carry] {
        &self.carries
    }
}

/// One resolved `use` line: its alias bound to an accepted carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    /// The name after `as`.
    pub alias: Symbol,
    /// The subject as the `use` line spells it, `cuprite:sensor_board@b`.
    pub subject: String,
    /// The index of the carry in [`FactBase::carries`].
    pub carry: usize,
}

/// The typed IR of one program. Forward only: a later stage never retypes.
#[derive(Debug, Clone)]
pub struct Tir {
    uses: Vec<Binding>,
}

impl Tir {
    /// The resolved `use` lines, in source order.
    // frob:tests crates/regolith/regolith-tir/tests/freeze.rs::the_ic_tir_stub_signatures_are_the_frozen_ones
    // frob:tests crates/regolith/regolith-tir/tests/accept.rs::resolve_and_type_binds_every_use_in_source_order
    pub fn uses(&self) -> &[Binding] {
        &self.uses
    }
}

fn diag(code: &str, subject: &str) -> Diagnostic {
    Diagnostic::new(code.parse().expect("a registered literal code"))
        .arg("subject", subject.to_owned())
        .witness("subject", subject.to_owned())
}

/// The subject a `use` header names, without its record path: `cuprite:sensor_board@b`.
fn subject_of(u: &UseHeader) -> String {
    match &u.rev {
        Some(r) => format!("{}:{}@{r}", u.product, u.subject),
        None => format!("{}:{}", u.product, u.subject),
    }
}

/// Resolve one `use` header against the fact base.
///
/// The carry is the one whose `subject` equals the header's subject and whose kind's registry row
/// names the header's record (`.board_netlist` names `BoardNetlist@1`). The alias is the name
/// after `as`, else the record name. A found carry is read (2.4.6 checks 4 to 6): integrity, a
/// `failed` status, and the `[locked]` hash of the lock.
///
/// # Errors
/// `R26001 no_edge` to `R26007 carry_failed`, `R26101 case_space_unmapped`. Slice 2 emits
/// `R26003 subject_unresolved`, `R26004 carry_hand_edited`, `R26005 carry_stale` (lock only) and
/// `R26007 carry_failed`.
///
/// # Panics
/// Never: every code is a registered literal.
// frob:tests crates/regolith/regolith-tir/tests/freeze.rs::the_ic_tir_stub_signatures_are_the_frozen_ones
// frob:tests crates/regolith/regolith-tir/tests/accept.rs::a_use_binds_its_alias_to_the_carry_of_its_subject_and_record
pub fn resolve_use(u: &UseHeader, facts: &FactBase) -> Result<Binding, Vec<Diagnostic>> {
    let subject = subject_of(u);
    let named = |c: &Carry| match u.path.as_slice() {
        [] => true,
        [record] => KindRegistry::builtin()
            .lookup(c.kind())
            .is_ok_and(|row| row.names().iter().any(|n| n == record)),
        _ => false,
    };
    let Some(ix) = facts
        .carries
        .iter()
        .position(|c| c.subject() == subject && named(c))
    else {
        let mut d = diag("R26003", &subject);
        if let Some(record) = u.path.first() {
            d = d.witness("record", record.clone());
        }
        return Err(vec![d]);
    };
    let c = &facts.carries[ix];
    let mut out = Vec::new();
    match integrity(c) {
        Integrity::Intact => {}
        i => out.push(
            diag("R26004", &subject).reason(if i == Integrity::Malformed {
                "malformed"
            } else {
                "self_hash"
            }),
        ),
    }
    if c.header().get("status") == Some("failed") {
        out.push(diag("R26007", &subject));
    }
    if let Some(l) = facts
        .lock
        .as_ref()
        .and_then(|lock| lock.locked.iter().find(|l| l.id == subject))
    {
        let current = hash(c);
        if l.hash != current {
            out.push(diag("R26005", &subject).note(format!(
                "locked at {}, carry is {}",
                l.hash.to_prefixed(),
                current.to_prefixed()
            )));
        }
    }
    if !out.is_empty() {
        return Err(out);
    }
    let alias = u
        .alias
        .clone()
        .or_else(|| u.path.last().cloned())
        .unwrap_or_else(|| u.subject.clone());
    Ok(Binding {
        alias: Symbol::new(alias),
        subject,
        carry: ix,
    })
}

/// Resolve names and type one lowered file.
///
/// Slice 2 content: every top-level `use` is resolved by [`resolve_use`], in source order; the
/// diagnostics of every line are returned together. Item typing is the product front end's.
///
/// # Errors
/// The stage-2 kernel codes (`R20201 name_unresolved`, the `R25xxx` spine codes); in slice 2 the
/// codes of [`resolve_use`].
// frob:tests crates/regolith/regolith-tir/tests/freeze.rs::the_ic_tir_stub_signatures_are_the_frozen_ones
// frob:tests crates/regolith/regolith-tir/tests/accept.rs::resolve_and_type_binds_every_use_in_source_order
pub fn resolve_and_type(ast: &Ast, facts: &FactBase) -> Result<Tir, Vec<Diagnostic>> {
    let mut uses = Vec::new();
    let mut out = Vec::new();
    for u in ast.entries.iter().filter_map(|e| e.use_header.as_ref()) {
        match resolve_use(u, facts) {
            Ok(b) => uses.push(b),
            Err(mut ds) => out.append(&mut ds),
        }
    }
    if out.is_empty() {
        Ok(Tir { uses })
    } else {
        Err(out)
    }
}
