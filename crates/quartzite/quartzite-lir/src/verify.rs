//! The verifier (29.5.1 Verifier; LV1 to LV15). A refusal is a defect of stage 6, never a user
//! diagnostic.
//!
//! [`verify_unit`] decides every clause that reads one unit: a name a unit uses and does not define
//! is left to [`verify_build`], which decides the clauses that read other units (LV4: callee and
//! signature, acyclic graph; LV11: callers of a `noreturn` function; LV13: the symbol exists with the
//! stated `bits`, no name defined twice). So no clause is judged twice.

use std::collections::{BTreeSet, HashMap, HashSet};

use regolith_diag::Symbol;

use crate::cfg::{Cfg, Role, op_has_result, op_uses, term_targets};
use crate::unit::{
    BoundKind, DataKind, ForeignSym, Init, InstrRef, IntMode, LirData, LirFn, LirTy, LirUnit, Op,
    Terminator, UnaryOp, Value, WindowKind,
};

/// A rule of the `LIR@1` verifier (29.5.1).
#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LirRule {
    /// SSA.
    LV1,
    /// Branch arguments match block parameters.
    LV2,
    /// Operand classes and widths; mode suffixes; canonical NaN `fconst`.
    LV3,
    /// Calls name a defined function or 41.10a symbol; acyclic call graph.
    LV4,
    /// Reducible CFG; one `bound` per loop header.
    LV5,
    /// Memory access names a declared space and one class.
    LV6,
    /// One `span` per instruction.
    LV7,
    /// Windows single-entry single-exit.
    LV8,
    /// `range` rows well formed.
    LV9,
    /// Canonical text.
    LV10,
    /// `noreturn` discipline; `unbounded` only in `noreturn`.
    LV11,
    /// Slot addresses do not escape.
    LV12,
    /// `addr` symbols and initialisers.
    LV13,
    /// Linker-defined symbols and `extent` bounds in the startup unit only.
    LV14,
    /// `mask_raise` result used only by `mask_restore`.
    LV15,
}

/// One refusal: the rule, the unit, where, and a free-text detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The rule broken.
    pub rule: LirRule,
    /// The unit.
    pub unit: Symbol,
    /// The instruction, when the rule names one.
    pub at: Option<InstrRef>,
    /// Detail for a human; not compared by tests.
    pub detail: String,
}

/// The per-unit clauses of LV1 to LV9 and LV11 to LV15.
pub fn verify_unit(unit: &LirUnit) -> Vec<Refusal> {
    let mut c = UnitCheck::new(unit);
    c.run();
    c.out
}

/// The whole-build clauses of LV4, LV11 and LV13; `units` in unit order.
pub fn verify_build(units: &[LirUnit], foreign: &[ForeignSym]) -> Vec<Refusal> {
    BuildCheck::new(units, foreign).run()
}

/// A build every unit of which passed [`verify_unit`] and the whole of which passed [`verify_build`].
/// Only [`verify_all`] makes one, so "verified before any backend runs" is a type fact.
#[derive(Debug, Clone, Copy)]
pub struct VerifiedBuild<'a> {
    units: &'a [LirUnit],
    foreign: &'a [ForeignSym],
}

impl<'a> VerifiedBuild<'a> {
    /// The units, in unit order.
    pub fn units(&self) -> &'a [LirUnit] {
        self.units
    }

    /// The 41.10a symbols of the build.
    pub fn foreign(&self) -> &'a [ForeignSym] {
        self.foreign
    }
}

/// [`verify_unit`] on each unit, then [`verify_build`].
///
/// # Errors
/// Every refusal found, when there is one.
pub fn verify_all<'a>(
    units: &'a [LirUnit],
    foreign: &'a [ForeignSym],
) -> Result<VerifiedBuild<'a>, Vec<Refusal>> {
    let mut all: Vec<Refusal> = units.iter().flat_map(verify_unit).collect();
    all.extend(verify_build(units, foreign));
    if all.is_empty() {
        Ok(VerifiedBuild { units, foreign })
    } else {
        Err(all)
    }
}

/// Width in bits of a type (`i1` is 1).
pub(crate) fn ty_bits(t: LirTy) -> u32 {
    match t {
        LirTy::I1 => 1,
        LirTy::I8 => 8,
        LirTy::I16 => 16,
        LirTy::I32 | LirTy::F32 => 32,
        LirTy::I64 | LirTy::F64 => 64,
    }
}

/// Class integer.
pub(crate) fn is_int(t: LirTy) -> bool {
    !is_float(t)
}

/// Class float.
pub(crate) fn is_float(t: LirTy) -> bool {
    matches!(t, LirTy::F32 | LirTy::F64)
}

/// The integer type of an address of `bits`.
fn addr_ty(bits: u8) -> Option<LirTy> {
    match bits {
        8 => Some(LirTy::I8),
        16 => Some(LirTy::I16),
        32 => Some(LirTy::I32),
        64 => Some(LirTy::I64),
        _ => None,
    }
}

/// A name of the form of a linker-defined symbol (29.5.1, LK8).
pub(crate) fn is_lk_name(s: &Symbol) -> bool {
    s.as_str().starts_with("__lk.")
}

/// A well-formed linker-defined symbol: `__lk.stack.lo|hi` or `__lk.<region>.<kind>.lo|hi|load`
/// (`load` for kind `data` only).
pub(crate) fn lk_parts(s: &Symbol) -> Option<LkSym> {
    let rest = s.as_str().strip_prefix("__lk.")?;
    let (head, end) = rest.rsplit_once('.')?;
    if head == "stack" {
        return match end {
            "lo" => Some(LkSym::StackLo),
            "hi" => Some(LkSym::StackHi),
            _ => None,
        };
    }
    let (region, kind) = head.rsplit_once('.')?;
    if region.is_empty() {
        return None;
    }
    let kind = match kind {
        "vectors" => crate::interp::SectionKind::Vectors,
        "code" => crate::interp::SectionKind::Code,
        "rodata" => crate::interp::SectionKind::Rodata,
        "data" => crate::interp::SectionKind::Data,
        "bss" => crate::interp::SectionKind::Bss,
        "noinit" => crate::interp::SectionKind::Noinit,
        _ => return None,
    };
    let which = match end {
        "lo" => LkEnd::Lo,
        "hi" => LkEnd::Hi,
        "load" if kind == crate::interp::SectionKind::Data => LkEnd::Load,
        _ => return None,
    };
    Some(LkSym::Extent {
        region: Symbol::new(region),
        kind,
        which,
    })
}

/// A linker-defined symbol, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LkSym {
    StackLo,
    StackHi,
    Extent {
        region: Symbol,
        kind: crate::interp::SectionKind,
        which: LkEnd,
    },
}

/// Which end of an extent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LkEnd {
    Lo,
    Hi,
    Load,
}

/// The address width of a function of a unit: the unit's `stack` space, else its first space.
fn fn_addr_bits(unit: &LirUnit) -> Option<u8> {
    unit.spaces
        .iter()
        .find(|s| s.stack)
        .or_else(|| unit.spaces.first())
        .map(|s| s.bits)
}

/// A call signature.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Sig {
    params: Vec<LirTy>,
    result: Option<LirTy>,
}

fn fn_sig(f: &LirFn) -> Sig {
    Sig {
        params: f.params.iter().map(|p| p.ty).collect(),
        result: f.result,
    }
}

/// Every call (`call` or `call_set` target) of a function: (block index, line, callee).
fn calls_of(f: &LirFn) -> Vec<(usize, usize, &Symbol)> {
    let mut out = Vec::new();
    for (bi, b) in f.blocks.iter().enumerate() {
        for (li, i) in b.instrs.iter().enumerate() {
            match &i.op {
                Op::Call { callee, .. } => out.push((bi, li, callee)),
                Op::CallSet { targets, .. } => {
                    out.extend(targets.iter().map(|t| (bi, li, t)));
                }
                _ => {}
            }
        }
    }
    out
}

fn is_call(op: &Op) -> bool {
    matches!(op, Op::Call { .. } | Op::CallSet { .. })
}

/// LV11: the call at (`bi`, `li`) is the last call of its function: no call follows it on any path.
fn is_last_call(f: &LirFn, cfg: &Cfg, bi: usize, li: usize) -> bool {
    if f.blocks[bi].instrs[li + 1..].iter().any(|i| is_call(&i.op)) {
        return false;
    }
    let after = cfg.reachable_after(bi);
    !f.blocks
        .iter()
        .enumerate()
        .any(|(k, b)| after[k] && b.instrs.iter().any(|i| is_call(&i.op)))
}

/// Check of a call against a signature (LV4); `None` when it matches.
fn sig_mismatch(
    sig: &Sig,
    args: &[Value],
    result: Option<LirTy>,
    types: &HashMap<u32, LirTy>,
) -> Option<String> {
    if sig.params.len() != args.len() {
        return Some(format!(
            "{} arguments to a function of {}",
            args.len(),
            sig.params.len()
        ));
    }
    for (k, (a, p)) in args.iter().zip(&sig.params).enumerate() {
        if let Some(t) = types.get(&a.0)
            && t != p
        {
            return Some(format!("argument {k} is {t:?}, the parameter {p:?}"));
        }
    }
    if sig.result != result {
        return Some(format!(
            "result {result:?}, the function returns {:?}",
            sig.result
        ));
    }
    None
}

/// The per-unit verifier.
struct UnitCheck<'u> {
    unit: &'u LirUnit,
    out: Vec<Refusal>,
    fns: HashMap<&'u Symbol, &'u LirFn>,
    data: HashMap<&'u Symbol, &'u LirData>,
    spaces: HashMap<&'u Symbol, u8>,
    stack_spaces: Vec<u8>,
    startup: bool,
}

/// Facts of one function during the per-unit check.
struct FnFacts {
    cfg: Cfg,
    types: HashMap<u32, LirTy>,
    /// Value to (block index, position): 0 for parameters, `i + 1` for the result of line `i`.
    defs: HashMap<u32, (usize, usize)>,
}

impl<'u> UnitCheck<'u> {
    fn new(unit: &'u LirUnit) -> UnitCheck<'u> {
        let mut fns = HashMap::new();
        for f in &unit.fns {
            fns.entry(&f.sym).or_insert(f);
        }
        let mut data = HashMap::new();
        for d in &unit.data {
            data.entry(&d.sym).or_insert(d);
        }
        let mut spaces = HashMap::new();
        for s in &unit.spaces {
            spaces.entry(&s.name).or_insert(s.bits);
        }
        UnitCheck {
            unit,
            out: Vec::new(),
            fns,
            data,
            spaces,
            stack_spaces: unit
                .spaces
                .iter()
                .filter(|s| s.stack)
                .map(|s| s.bits)
                .collect(),
            startup: unit.name.as_str() == "startup",
        }
    }

    fn refuse(&mut self, rule: LirRule, at: Option<InstrRef>, detail: impl Into<String>) {
        self.out.push(Refusal {
            rule,
            unit: self.unit.name.clone(),
            at,
            detail: detail.into(),
        });
    }

    fn run(&mut self) {
        self.names();
        self.data_items();
        let mut facts = Vec::new();
        for f in &self.unit.fns {
            let ff = self.function(f);
            facts.push(ff);
        }
        self.bounds(&facts);
        self.ranges(&facts);
        self.windows(&facts);
        self.spans();
    }

    /// LV13 (a name defined twice in the unit) and LV14 (no unit defines `__lk.`).
    fn names(&mut self) {
        let mut seen = HashSet::new();
        let unit = self.unit;
        let names = unit
            .data
            .iter()
            .map(|d| &d.sym)
            .chain(unit.fns.iter().map(|f| &f.sym));
        for n in names {
            if is_lk_name(n) {
                self.refuse(LirRule::LV14, None, format!("the unit defines `@{n}`"));
            }
            if !seen.insert(n) {
                self.refuse(LirRule::LV13, None, format!("`@{n}` is defined twice"));
            }
        }
    }

    /// LV13 and LV14 of `data` items.
    fn data_items(&mut self) {
        let unit = self.unit;
        let mut vectors = 0;
        for d in &unit.data {
            if d.vectors {
                vectors += 1;
                if !self.startup {
                    self.refuse(
                        LirRule::LV13,
                        None,
                        format!("`vectors` item `@{}` outside the startup unit", d.sym),
                    );
                } else if vectors > 1 {
                    self.refuse(
                        LirRule::LV13,
                        None,
                        format!("`vectors` on a second item `@{}`", d.sym),
                    );
                }
            }
            let Some(&bits) = self.spaces.get(&d.space) else {
                self.refuse(
                    LirRule::LV13,
                    None,
                    format!("`@{}` lies in undeclared space `{}`", d.sym, d.space),
                );
                continue;
            };
            if matches!(d.kind, DataKind::Bss | DataKind::Noinit)
                && !matches!(d.init.as_slice(), [Init::Zero(_)])
            {
                self.refuse(
                    LirRule::LV13,
                    None,
                    format!(
                        "`@{}`: a bss or noinit initialiser is one `zero <n>`",
                        d.sym
                    ),
                );
            }
            let word = u64::from(bits / 8);
            let mut offset = 0u64;
            for i in &d.init {
                match i {
                    Init::Bytes(b) => offset += b.len() as u64,
                    Init::Zero(n) => offset += n,
                    Init::Addr { sym, .. } => {
                        if !offset.is_multiple_of(word) {
                            self.refuse(
                                LirRule::LV13,
                                None,
                                format!("`@{}`: address word at offset {offset}", d.sym),
                            );
                        }
                        offset += word;
                        self.addr_symbol(sym, None, None);
                    }
                }
            }
        }
    }

    /// The per-unit clauses of an `addr @<sym>` (operation or initialiser): LV14 for `__lk.`, LV13
    /// for a symbol of this unit (exists; type of an operation).
    fn addr_symbol(&mut self, sym: &Symbol, result: Option<LirTy>, at: Option<InstrRef>) {
        if is_lk_name(sym) {
            if !self.startup {
                self.refuse(
                    LirRule::LV14,
                    at,
                    format!("linker-defined `@{sym}` outside the startup unit"),
                );
            } else if lk_parts(sym).is_none() {
                self.refuse(
                    LirRule::LV14,
                    at,
                    format!("`@{sym}` is no linker-defined symbol"),
                );
            }
            return;
        }
        let Some(ty) = result else { return };
        let want = if let Some(d) = self.data.get(sym) {
            self.spaces.get(&d.space).copied()
        } else if self.fns.contains_key(sym) {
            fn_addr_bits(self.unit)
        } else {
            return;
        };
        if let Some(bits) = want
            && addr_ty(bits) != Some(ty)
        {
            self.refuse(
                LirRule::LV13,
                at,
                format!("`addr @{sym}` is {ty:?}, its space has {bits} bits"),
            );
        }
    }

    #[allow(clippy::too_many_lines)] // one pass over the function, rule by rule
    fn function(&mut self, f: &LirFn) -> FnFacts {
        let cfg = Cfg::new(f);
        let mut types = HashMap::new();
        let mut defs = HashMap::new();
        let mut def = |this: &mut Self, v: Value, ty: LirTy, pos: (usize, usize)| {
            if types.insert(v.0, ty).is_some() {
                this.refuse(
                    LirRule::LV1,
                    None,
                    format!("@{}: v{} is defined twice", f.sym, v.0),
                );
            }
            defs.insert(v.0, pos);
        };
        for p in &f.params {
            def(self, p.value, p.ty, (0, 0));
        }
        for (bi, b) in f.blocks.iter().enumerate() {
            for p in &b.params {
                def(self, p.value, p.ty, (bi, 0));
            }
            for (li, i) in b.instrs.iter().enumerate() {
                if let Some(p) = i.result {
                    def(self, p.value, p.ty, (bi, li + 1));
                }
            }
        }
        let facts = FnFacts { cfg, types, defs };

        // LV12: a unit with a slot declares exactly one stack space.
        if !f.slots.is_empty() && self.stack_spaces.len() != 1 {
            self.refuse(
                LirRule::LV12,
                None,
                format!(
                    "@{} has slots and the unit declares {} stack spaces",
                    f.sym,
                    self.stack_spaces.len()
                ),
            );
        }

        for (bi, b) in f.blocks.iter().enumerate() {
            for (li, i) in b.instrs.iter().enumerate() {
                let at = Some(instr_ref(f, bi, li));
                for (v, _) in op_uses(&i.op) {
                    self.use_check(f, &facts, v, bi, li);
                }
                self.instr_types(&facts.types, i, at.as_ref());
                self.instr_unit_rules(f, &facts, bi, li, at);
            }
            let tl = b.instrs.len();
            let at = Some(instr_ref(f, bi, tl));
            for v in term_uses(&b.term) {
                self.use_check(f, &facts, v, bi, tl);
            }
            self.term_check(f, &facts, &b.term, at.as_ref());
        }
        self.slot_escape(f, &facts);
        self.mask_state(f, &facts);
        self.mask_paths(f, &facts);
        facts
    }

    /// LV1: `v` is defined and its definition dominates the use at (`bi`, `line`).
    fn use_check(&mut self, f: &LirFn, ff: &FnFacts, v: Value, bi: usize, line: usize) {
        let at = Some(instr_ref(f, bi, line));
        let Some(&(db, dp)) = ff.defs.get(&v.0) else {
            self.refuse(LirRule::LV1, at, format!("v{} is not defined", v.0));
            return;
        };
        if !ff.cfg.reachable[bi] {
            return;
        }
        let ok = if db == bi {
            dp <= line
        } else {
            ff.cfg.dominates(db, bi)
        };
        if !ok {
            self.refuse(
                LirRule::LV1,
                at,
                format!("the definition of v{} does not dominate this use", v.0),
            );
        }
    }

    /// LV2, LV3 (branch condition, return) and LV11 (`ret` in a `noreturn` function).
    fn term_check(&mut self, f: &LirFn, ff: &FnFacts, t: &Terminator, at: Option<&InstrRef>) {
        let targets: Vec<&crate::unit::Target> = match t {
            Terminator::Jump(t) => vec![t],
            Terminator::Br {
                cond,
                then,
                otherwise,
            } => {
                if let Some(ty) = ff.types.get(&cond.0)
                    && *ty != LirTy::I1
                {
                    self.refuse(LirRule::LV3, at.cloned(), "branch condition is not i1");
                }
                vec![then, otherwise]
            }
            Terminator::Ret(v) => {
                if f.noreturn {
                    self.refuse(LirRule::LV11, at.cloned(), "`ret` in a noreturn function");
                }
                let got = v.and_then(|v| ff.types.get(&v.0).copied());
                let bad = match (v, f.result) {
                    (None, None) => false,
                    (Some(_), Some(r)) => got.is_some_and(|g| g != r),
                    _ => true,
                };
                if bad {
                    self.refuse(
                        LirRule::LV3,
                        at.cloned(),
                        "`ret` does not match the result type",
                    );
                }
                Vec::new()
            }
            Terminator::Trap(_) => Vec::new(),
        };
        for tg in targets {
            let Some(&ti) = ff.cfg.index.get(&tg.block) else {
                self.refuse(LirRule::LV2, at.cloned(), format!("no block b{}", tg.block));
                continue;
            };
            let params = &f.blocks[ti].params;
            if params.len() != tg.args.len() {
                self.refuse(
                    LirRule::LV2,
                    at.cloned(),
                    format!(
                        "b{} takes {} arguments, given {}",
                        tg.block,
                        params.len(),
                        tg.args.len()
                    ),
                );
                continue;
            }
            for (a, p) in tg.args.iter().zip(params) {
                if ff.types.get(&a.0).is_some_and(|t| *t != p.ty) {
                    self.refuse(
                        LirRule::LV2,
                        at.cloned(),
                        format!("argument v{} to b{} is not {:?}", a.0, tg.block, p.ty),
                    );
                }
            }
        }
    }

    /// LV3: operand classes and widths, mode suffixes, canonical NaN, result presence.
    #[allow(clippy::too_many_lines)] // one arm per operation group of 29.5.1
    #[allow(clippy::many_single_char_names)] // `a`, `b`: the operands as the grammar names them
    fn instr_types(
        &mut self,
        types: &HashMap<u32, LirTy>,
        i: &crate::unit::Instr,
        at: Option<&InstrRef>,
    ) {
        let ty = |v: &Value| types.get(&v.0).copied();
        let res = i.result.map(|p| p.ty);
        let mut errs: Vec<String> = Vec::new();
        if let Some(has) = op_has_result(&i.op)
            && has != res.is_some()
        {
            errs.push("result prefix does not match the operation".to_owned());
        }
        // `same_int(a, b, r)`: operands and result one integer type.
        let same = |errs: &mut Vec<String>, ops: &[Option<LirTy>], class_int: bool| {
            let known: Vec<LirTy> = ops.iter().flatten().copied().collect();
            if known.windows(2).any(|w| w[0] != w[1]) {
                errs.push("operand types differ".to_owned());
            }
            if known.iter().any(|t| is_int(*t) != class_int) {
                errs.push("operand class does not match the operation".to_owned());
            }
        };
        match &i.op {
            Op::Iconst(n) => match res {
                Some(t) if is_int(t) => {
                    let w = ty_bits(t);
                    let lo = -(1i128 << (w - 1));
                    let hi = (1i128 << w) - 1;
                    if *n < lo || *n > hi {
                        errs.push(format!("iconst {n} outside {t:?}"));
                    }
                }
                Some(_) => errs.push("iconst of a float type".to_owned()),
                None => {}
            },
            Op::Fconst(bits) => match res {
                Some(LirTy::F32) => {
                    if *bits > u64::from(u32::MAX) {
                        errs.push("fconst wider than f32".to_owned());
                    } else {
                        let b = *bits;
                        let nan = (b >> 23) & 0xff == 0xff && b & 0x7f_ffff != 0;
                        if nan && b != 0x7fc0_0000 && b != 0xffc0_0000 {
                            errs.push("fconst NaN is not canonical".to_owned());
                        }
                    }
                }
                Some(LirTy::F64) => {
                    let b = *bits;
                    let nan = (b >> 52) & 0x7ff == 0x7ff && b & 0xf_ffff_ffff_ffff != 0;
                    if nan && b != 0x7ff8_0000_0000_0000 && b != 0xfff8_0000_0000_0000 {
                        errs.push("fconst NaN is not canonical".to_owned());
                    }
                }
                Some(_) => errs.push("fconst of an integer type".to_owned()),
                None => {}
            },
            Op::Addr { .. } => {
                if res.is_some_and(is_float) {
                    errs.push("addr of a float type".to_owned());
                }
            }
            Op::SlotAddr(_) => {
                if let Some(t) = res
                    && let [bits] = self.stack_spaces.as_slice()
                    && addr_ty(*bits) != Some(t)
                {
                    errs.push(format!(
                        "slot_addr is {t:?}, the stack space has {bits} bits"
                    ));
                }
            }
            Op::Arith {
                mode, a, b, site, ..
            } => {
                same(&mut errs, &[ty(a), ty(b), res], true);
                let trap = matches!(mode, IntMode::TrapS | IntMode::TrapU);
                if trap != site.is_some() {
                    errs.push("site does not match the mode".to_owned());
                }
            }
            Op::Div { a, b, .. } | Op::Bits { a, b, .. } => {
                same(&mut errs, &[ty(a), ty(b), res], true);
            }
            Op::Icmp { a, b, .. } => {
                same(&mut errs, &[ty(a), ty(b)], true);
                if res.is_some_and(|t| t != LirTy::I1) {
                    errs.push("icmp result is not i1".to_owned());
                }
            }
            Op::Fcmp { a, b, .. } => {
                same(&mut errs, &[ty(a), ty(b)], false);
                if res.is_some_and(|t| t != LirTy::I1) {
                    errs.push("fcmp result is not i1".to_owned());
                }
            }
            Op::Float { a, b, .. } => same(&mut errs, &[ty(a), ty(b), res], false),
            Op::Unary { op, a, site } => {
                let trap = matches!(op, UnaryOp::FtoiTrapS | UnaryOp::FtoiTrapU);
                if trap != site.is_some() {
                    errs.push("site does not match the operation".to_owned());
                }
                if let (Some(from), Some(to)) = (ty(a), res)
                    && !unary_ok(*op, from, to)
                {
                    errs.push(format!("{op:?} from {from:?} to {to:?}"));
                }
            }
            Op::Select { cond, a, b } => {
                if ty(cond).is_some_and(|t| t != LirTy::I1) {
                    errs.push("select condition is not i1".to_owned());
                }
                let known: Vec<LirTy> = [ty(a), ty(b), res].into_iter().flatten().collect();
                if known.windows(2).any(|w| w[0] != w[1]) {
                    errs.push("select arms differ".to_owned());
                }
            }
            Op::Load { .. } => {
                if res == Some(LirTy::I1) {
                    errs.push("load of i1".to_owned());
                }
            }
            Op::Store { value, .. } => {
                if ty(value) == Some(LirTy::I1) {
                    errs.push("store of i1".to_owned());
                }
            }
            Op::CallSet { callee, .. } => {
                if ty(callee).is_some_and(is_float) {
                    errs.push("call_set of a float value".to_owned());
                }
            }
            Op::MaskRaise(_) => {
                if res.is_some_and(|t| t != LirTy::I32) {
                    errs.push("mask_raise result is not i32".to_owned());
                }
            }
            Op::MaskRestore(v) => {
                if ty(v).is_some_and(|t| t != LirTy::I32) {
                    errs.push("mask_restore operand is not i32".to_owned());
                }
            }
            Op::SpSet(v) => {
                if ty(v).is_some_and(is_float) {
                    errs.push("sp_set of a float value".to_owned());
                }
            }
            Op::Call { .. } | Op::Wait | Op::Barrier => {}
        }
        for e in errs {
            self.refuse(LirRule::LV3, at.cloned(), e);
        }
    }

    /// LV4, LV6, LV11, LV12 (slot exists), LV13 and LV14 of one instruction.
    fn instr_unit_rules(
        &mut self,
        f: &LirFn,
        ff: &FnFacts,
        bi: usize,
        li: usize,
        at: Option<InstrRef>,
    ) {
        let i = &f.blocks[bi].instrs[li];
        let res = i.result.map(|p| p.ty);
        match &i.op {
            Op::Load { space, addr, .. } | Op::Store { space, addr, .. } => {
                match self.spaces.get(space) {
                    None => {
                        self.refuse(LirRule::LV6, at, format!("space `{space}` is not declared"));
                    }
                    Some(&bits) => {
                        if let Some(t) = ff.types.get(&addr.0)
                            && addr_ty(bits) != Some(*t)
                        {
                            self.refuse(
                                LirRule::LV6,
                                at,
                                format!("address is {t:?}, space `{space}` has {bits} bits"),
                            );
                        }
                    }
                }
            }
            Op::Addr { sym, .. } => self.addr_symbol(sym, res, at),
            Op::SlotAddr(k) => {
                if !f.slots.iter().any(|s| s.id == *k) {
                    self.refuse(LirRule::LV12, at, format!("no slot s{k}"));
                }
            }
            Op::Call { callee, args } => {
                if self.data.contains_key(callee) {
                    self.refuse(LirRule::LV4, at, format!("`@{callee}` is a data item"));
                } else if let Some(g) = self.fns.get(callee).copied() {
                    if let Some(e) = sig_mismatch(&fn_sig(g), args, res, &ff.types) {
                        self.refuse(LirRule::LV4, at.clone(), format!("call @{callee}: {e}"));
                    }
                    if g.noreturn && !(f.noreturn && is_last_call(f, &ff.cfg, bi, li)) {
                        self.refuse(
                            LirRule::LV11,
                            at,
                            format!(
                                "noreturn `@{callee}` is not the last call of a noreturn function"
                            ),
                        );
                    }
                }
            }
            Op::CallSet { targets, args, .. } => {
                if targets.is_empty() {
                    self.refuse(LirRule::LV4, at, "empty call_set");
                    return;
                }
                let local: Vec<&LirFn> = targets
                    .iter()
                    .filter_map(|t| self.fns.get(t).copied())
                    .collect();
                for t in targets {
                    if self.data.contains_key(t) {
                        self.refuse(LirRule::LV4, at.clone(), format!("`@{t}` is a data item"));
                    }
                }
                let sigs: Vec<Sig> = local.iter().map(|g| fn_sig(g)).collect();
                if sigs.windows(2).any(|w| w[0] != w[1]) {
                    self.refuse(
                        LirRule::LV4,
                        at.clone(),
                        "call_set members differ in signature",
                    );
                } else if let Some(s) = sigs.first()
                    && let Some(e) = sig_mismatch(s, args, res, &ff.types)
                {
                    self.refuse(LirRule::LV4, at.clone(), format!("call_set: {e}"));
                }
                if local.iter().any(|g| g.noreturn)
                    && !(f.noreturn && is_last_call(f, &ff.cfg, bi, li))
                {
                    self.refuse(
                        LirRule::LV11,
                        at,
                        "call_set of a noreturn function is not the last call of a noreturn function",
                    );
                }
            }
            _ => {}
        }
    }

    /// LV12: a value computed from a `slot_addr` is used only as an address, an operand of `add`,
    /// `sub`, `select`, a block argument or a call argument.
    fn slot_escape(&mut self, f: &LirFn, ff: &FnFacts) {
        let mut tainted: HashSet<u32> = HashSet::new();
        for b in &f.blocks {
            for i in &b.instrs {
                if let (Op::SlotAddr(_), Some(p)) = (&i.op, i.result) {
                    tainted.insert(p.value.0);
                }
            }
        }
        if tainted.is_empty() {
            return;
        }
        // Propagate through add, sub, select and block parameters to a fixed point.
        loop {
            let before = tainted.len();
            for b in &f.blocks {
                for i in &b.instrs {
                    let Some(p) = i.result else { continue };
                    let flows = match &i.op {
                        Op::Arith {
                            op: crate::unit::ArithOp::Add | crate::unit::ArithOp::Sub,
                            a,
                            b,
                            ..
                        }
                        | Op::Select { a, b, .. } => {
                            tainted.contains(&a.0) || tainted.contains(&b.0)
                        }
                        _ => false,
                    };
                    if flows {
                        tainted.insert(p.value.0);
                    }
                }
                self.flow_block_args(f, ff, &b.term, &mut tainted);
            }
            if tainted.len() == before {
                break;
            }
        }
        for (bi, b) in f.blocks.iter().enumerate() {
            for (li, i) in b.instrs.iter().enumerate() {
                for (v, role) in op_uses(&i.op) {
                    let allowed = matches!(
                        role,
                        Role::Address | Role::AddSub | Role::SelectArm | Role::CallArg
                    );
                    if tainted.contains(&v.0) && !allowed {
                        self.refuse(
                            LirRule::LV12,
                            Some(instr_ref(f, bi, li)),
                            format!("slot address v{} escapes", v.0),
                        );
                    }
                }
            }
            let bad = match &b.term {
                Terminator::Ret(Some(v)) => tainted.contains(&v.0),
                Terminator::Br { cond, .. } => tainted.contains(&cond.0),
                _ => false,
            };
            if bad {
                self.refuse(
                    LirRule::LV12,
                    Some(instr_ref(f, bi, b.instrs.len())),
                    "slot address escapes through a terminator",
                );
            }
        }
    }

    /// Taint the parameters of the targets of `t` whose argument is tainted.
    fn flow_block_args(&self, f: &LirFn, ff: &FnFacts, t: &Terminator, tainted: &mut HashSet<u32>) {
        let _ = self;
        let targets: Vec<&crate::unit::Target> = match t {
            Terminator::Jump(t) => vec![t],
            Terminator::Br {
                then, otherwise, ..
            } => vec![then, otherwise],
            _ => Vec::new(),
        };
        for tg in targets {
            let Some(&ti) = ff.cfg.index.get(&tg.block) else {
                continue;
            };
            for (a, p) in tg.args.iter().zip(&f.blocks[ti].params) {
                if tainted.contains(&a.0) {
                    tainted.insert(p.value.0);
                }
            }
        }
    }

    /// LV15: the result of `mask_raise` is used only by `mask_restore` or as a block argument whose
    /// parameter is used only so.
    fn mask_state(&mut self, f: &LirFn, ff: &FnFacts) {
        let mut tainted: HashSet<u32> = HashSet::new();
        for b in &f.blocks {
            for i in &b.instrs {
                if let (Op::MaskRaise(_), Some(p)) = (&i.op, i.result) {
                    tainted.insert(p.value.0);
                }
            }
        }
        if tainted.is_empty() {
            return;
        }
        loop {
            let before = tainted.len();
            for b in &f.blocks {
                self.flow_block_args(f, ff, &b.term, &mut tainted);
            }
            if tainted.len() == before {
                break;
            }
        }
        for (bi, b) in f.blocks.iter().enumerate() {
            for (li, i) in b.instrs.iter().enumerate() {
                for (v, role) in op_uses(&i.op) {
                    if tainted.contains(&v.0) && role != Role::MaskRestore {
                        self.refuse(
                            LirRule::LV15,
                            Some(instr_ref(f, bi, li)),
                            format!("mask state v{} used other than by mask_restore", v.0),
                        );
                    }
                }
            }
            let bad = match &b.term {
                Terminator::Ret(Some(v)) => tainted.contains(&v.0),
                Terminator::Br { cond, .. } => tainted.contains(&cond.0),
                _ => false,
            };
            if bad {
                self.refuse(
                    LirRule::LV15,
                    Some(instr_ref(f, bi, b.instrs.len())),
                    "mask state used by a terminator",
                );
            }
        }
    }

    /// LV15: no path from a `mask_raise` reaches a `ret` without the `mask_restore` of it (a
    /// `return` inside a masked region must leave the mask as it found it). A `trap` is not an
    /// exit of this rule: a panic goes to the panic path with the mask still raised, so a handler
    /// never sees the half-changed object. The depth of open raises is joined by the greatest
    /// over the paths into a block (fail closed); the refusal names the block of the exit.
    fn mask_paths(&mut self, f: &LirFn, ff: &FnFacts) {
        if !f
            .blocks
            .iter()
            .any(|b| b.instrs.iter().any(|i| matches!(i.op, Op::MaskRaise(_))))
        {
            return;
        }
        let n = f.blocks.len();
        let mut entry: Vec<Option<u8>> = vec![None; n];
        entry[0] = Some(0);
        let mut work = vec![0usize];
        while let Some(bi) = work.pop() {
            let mut depth = entry[bi].unwrap_or(0);
            for i in &f.blocks[bi].instrs {
                match i.op {
                    Op::MaskRaise(_) => depth = depth.saturating_add(1),
                    Op::MaskRestore(_) => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
            let term = &f.blocks[bi].term;
            if matches!(term, Terminator::Ret(_) | Terminator::Trap(_)) {
                if depth > 0 && ff.cfg.reachable[bi] && matches!(term, Terminator::Ret(_)) {
                    let b = &f.blocks[bi];
                    self.refuse(
                        LirRule::LV15,
                        Some(instr_ref(f, bi, b.instrs.len())),
                        format!(
                            "@{}: b{} ends in ret with a mask_raise not restored on a path to it",
                            f.sym, b.id
                        ),
                    );
                }
                continue;
            }
            for &s in &ff.cfg.succ[bi] {
                if entry[s].is_none_or(|d| d < depth) {
                    entry[s] = Some(depth);
                    work.push(s);
                }
            }
        }
    }

    /// LV5 (one bound per loop header, reducible), LV11 (`unbounded` in `noreturn` only), LV14
    /// (`extent` rows in the startup unit, step 1, 2 or 4).
    fn bounds(&mut self, facts: &[FnFacts]) {
        let unit = self.unit;
        for (f, ff) in unit.fns.iter().zip(facts) {
            if !ff.cfg.reducible() {
                self.refuse(
                    LirRule::LV5,
                    None,
                    format!("@{}: irreducible control flow", f.sym),
                );
            }
            for h in ff.cfg.headers() {
                let id = f.blocks[h].id;
                let n = unit
                    .bounds
                    .iter()
                    .filter(|b| b.func == f.sym && b.block == id)
                    .count();
                if n != 1 {
                    self.refuse(
                        LirRule::LV5,
                        None,
                        format!("@{} b{id} heads a loop and has {n} bound rows", f.sym),
                    );
                }
            }
        }
        for row in &unit.bounds {
            let Some((f, ff)) = unit.fns.iter().zip(facts).find(|(f, _)| f.sym == row.func) else {
                self.refuse(
                    LirRule::LV5,
                    None,
                    format!("bound row names no function `@{}`", row.func),
                );
                continue;
            };
            let header = ff
                .cfg
                .index
                .get(&row.block)
                .is_some_and(|h| ff.cfg.headers().contains(h));
            if !header {
                self.refuse(
                    LirRule::LV5,
                    None,
                    format!(
                        "bound row @{} b{} names no loop header",
                        row.func, row.block
                    ),
                );
            }
            match &row.bound {
                BoundKind::Unbounded if !f.noreturn => self.refuse(
                    LirRule::LV11,
                    None,
                    format!("`unbounded` in @{}, which is not noreturn", f.sym),
                ),
                BoundKind::Extent { step, .. } => {
                    if !self.startup {
                        self.refuse(
                            LirRule::LV14,
                            None,
                            "`extent` bound outside the startup unit",
                        );
                    }
                    if !matches!(step, 1 | 2 | 4) {
                        self.refuse(LirRule::LV14, None, format!("`extent` step {step}"));
                    }
                }
                _ => {}
            }
        }
    }

    /// LV9: `lo <= hi` inside the value's type.
    fn ranges(&mut self, facts: &[FnFacts]) {
        let unit = self.unit;
        for r in &unit.ranges {
            let ty = unit
                .fns
                .iter()
                .zip(facts)
                .find(|(f, _)| f.sym == r.func)
                .and_then(|(_, ff)| ff.types.get(&r.value.0).copied());
            let Some(t) = ty.filter(|t| is_int(*t)) else {
                self.refuse(
                    LirRule::LV9,
                    None,
                    format!("range @{} v{} names no integer value", r.func, r.value.0),
                );
                continue;
            };
            let w = ty_bits(t);
            let (min, max) = if r.lo >= 0 {
                (0, (1i128 << w) - 1)
            } else {
                (-(1i128 << (w - 1)), (1i128 << (w - 1)) - 1)
            };
            if r.lo > r.hi || r.lo < min || r.hi > max {
                self.refuse(
                    LirRule::LV9,
                    None,
                    format!(
                        "range @{} v{} {}..={} in {t:?}",
                        r.func, r.value.0, r.lo, r.hi
                    ),
                );
            }
        }
    }

    /// LV8: windows single-entry, single-exit; a `sequence` window holds no back edge and no call.
    fn windows(&mut self, facts: &[FnFacts]) {
        let unit = self.unit;
        for w in &unit.windows {
            let Some((f, ff)) = unit.fns.iter().zip(facts).find(|(f, _)| f.sym == w.func) else {
                self.refuse(
                    LirRule::LV8,
                    None,
                    format!("window names no function `@{}`", w.func),
                );
                continue;
            };
            if let Err(e) = window_ok(f, &ff.cfg, w) {
                self.refuse(LirRule::LV8, None, format!("@{} w{}: {e}", f.sym, w.id));
            }
        }
    }

    /// LV7: one `span` row per instruction and terminator; each row names one.
    fn spans(&mut self) {
        let unit = self.unit;
        let mut count: HashMap<(&Symbol, u32, u32), usize> = HashMap::new();
        for f in &unit.fns {
            for b in &f.blocks {
                for line in 0..=b.instrs.len() {
                    count.insert((&f.sym, b.id, u32::try_from(line).unwrap_or(u32::MAX)), 0);
                }
            }
        }
        for s in &unit.spans {
            match count.get_mut(&(&s.func, s.at.block, s.at.line)) {
                Some(n) => *n += 1,
                None => self.refuse(
                    LirRule::LV7,
                    None,
                    format!(
                        "span @{} b{}.{} names no instruction",
                        s.func, s.at.block, s.at.line
                    ),
                ),
            }
        }
        let mut wrong: Vec<_> = count.into_iter().filter(|(_, n)| *n != 1).collect();
        wrong.sort();
        for ((func, block, line), n) in wrong {
            self.out.push(Refusal {
                rule: LirRule::LV7,
                unit: unit.name.clone(),
                at: Some(InstrRef {
                    func: func.clone(),
                    block,
                    line,
                }),
                detail: format!("{n} span rows"),
            });
        }
    }
}

/// The position `@<fn> b<k>.<i>` of line `line` of the block at index `bi`.
fn instr_ref(f: &LirFn, bi: usize, line: usize) -> InstrRef {
    InstrRef {
        func: f.sym.clone(),
        block: f.blocks[bi].id,
        line: u32::try_from(line).unwrap_or(u32::MAX),
    }
}

fn term_uses(t: &Terminator) -> Vec<Value> {
    match t {
        Terminator::Jump(t) => t.args.clone(),
        Terminator::Br {
            cond,
            then,
            otherwise,
        } => std::iter::once(*cond)
            .chain(then.args.iter().copied())
            .chain(otherwise.args.iter().copied())
            .collect(),
        Terminator::Ret(v) => v.iter().copied().collect(),
        Terminator::Trap(_) => Vec::new(),
    }
}

/// LV3 of a one-operand operation from `from` to `to`.
fn unary_ok(op: UnaryOp, from: LirTy, to: LirTy) -> bool {
    match op {
        UnaryOp::Not => is_int(from) && from == to,
        UnaryOp::Fneg | UnaryOp::Fabs | UnaryOp::Fsqrt => is_float(from) && from == to,
        UnaryOp::Zext | UnaryOp::Sext => is_int(from) && is_int(to) && ty_bits(to) > ty_bits(from),
        UnaryOp::Trunc => is_int(from) && is_int(to) && ty_bits(to) < ty_bits(from),
        UnaryOp::Fcvt => is_float(from) && is_float(to) && from != to,
        UnaryOp::Bitcast => matches!(
            (from, to),
            (LirTy::I32, LirTy::F32)
                | (LirTy::F32, LirTy::I32)
                | (LirTy::I64, LirTy::F64)
                | (LirTy::F64, LirTy::I64)
        ),
        UnaryOp::ItofS | UnaryOp::ItofU => is_int(from) && is_float(to),
        UnaryOp::FtoiSatS | UnaryOp::FtoiSatU | UnaryOp::FtoiTrapS | UnaryOp::FtoiTrapU => {
            is_float(from) && is_int(to)
        }
    }
}

/// LV8 of one window.
fn window_ok(f: &LirFn, cfg: &Cfg, w: &crate::unit::WindowRow) -> Result<(), String> {
    let pos = |bl: crate::unit::BlockLine| -> Result<usize, String> {
        let bi = *cfg
            .index
            .get(&bl.block)
            .ok_or_else(|| format!("no block b{}", bl.block))?;
        if bl.line as usize > f.blocks[bi].instrs.len() {
            return Err(format!("no line b{}.{}", bl.block, bl.line));
        }
        Ok(bi)
    };
    let from = pos(w.from)?;
    let to = pos(w.to)?;
    let mut region = vec![false; f.blocks.len()];
    region[from] = true;
    if from == to {
        if w.from.line > w.to.line {
            return Err("ends before it starts".to_owned());
        }
    } else {
        let mut stack: Vec<usize> = cfg.succ[from].clone();
        while let Some(b) = stack.pop() {
            if region[b] {
                continue;
            }
            region[b] = true;
            if b != to {
                stack.extend(cfg.succ[b].iter().copied());
            }
        }
        if !region[to] {
            return Err("the last instruction is not reached from the first".to_owned());
        }
        for b in (0..f.blocks.len()).filter(|b| region[*b]) {
            if b != from && cfg.pred[b].iter().any(|p| cfg.reachable[*p] && !region[*p]) {
                return Err(format!("second entry at b{}", f.blocks[b].id));
            }
            if b != to && cfg.succ[b].iter().any(|s| !region[*s]) {
                return Err(format!("second exit at b{}", f.blocks[b].id));
            }
        }
    }
    if w.kind == WindowKind::Sequence {
        for b in (0..f.blocks.len()).filter(|b| region[*b]) {
            let blk = &f.blocks[b];
            let lo = if b == from { w.from.line as usize } else { 0 };
            let hi = if b == to {
                w.to.line as usize
            } else {
                blk.instrs.len()
            };
            if blk
                .instrs
                .iter()
                .enumerate()
                .any(|(k, i)| k >= lo && k <= hi && is_call(&i.op))
            {
                return Err("a sequence window holds a call".to_owned());
            }
            let term_in = hi >= blk.instrs.len();
            if term_in
                && term_targets(&blk.term).iter().any(|t| {
                    cfg.index
                        .get(t)
                        .is_some_and(|&s| region[s] && cfg.is_back_edge(b, s))
                })
            {
                return Err("a sequence window holds a back edge".to_owned());
            }
        }
    }
    Ok(())
}

/// A definition of the build's one name space.
#[derive(Debug, Clone, Copy)]
enum Def {
    Fn(usize, usize),
    Data(usize, usize),
    Foreign(usize),
}

/// The whole-build verifier.
struct BuildCheck<'b> {
    units: &'b [LirUnit],
    foreign: &'b [ForeignSym],
    names: HashMap<&'b Symbol, Def>,
    out: Vec<Refusal>,
}

impl<'b> BuildCheck<'b> {
    fn new(units: &'b [LirUnit], foreign: &'b [ForeignSym]) -> BuildCheck<'b> {
        BuildCheck {
            units,
            foreign,
            names: HashMap::new(),
            out: Vec::new(),
        }
    }

    fn refuse(
        &mut self,
        rule: LirRule,
        ui: usize,
        at: Option<InstrRef>,
        detail: impl Into<String>,
    ) {
        self.out.push(Refusal {
            rule,
            unit: self.units[ui].name.clone(),
            at,
            detail: detail.into(),
        });
    }

    fn run(mut self) -> Vec<Refusal> {
        self.define();
        for ui in 0..self.units.len() {
            self.unit(ui);
        }
        self.cycles();
        self.out
    }

    /// LV13: each name defined once in the build; the table of definitions.
    fn define(&mut self) {
        let mut foreign_names: HashMap<&Symbol, usize> = HashMap::new();
        for (k, f) in self.foreign.iter().enumerate() {
            foreign_names.entry(&f.sym).or_insert(k);
        }
        let mut owner: HashMap<&Symbol, usize> = HashMap::new();
        for (ui, u) in self.units.iter().enumerate() {
            let defs = u
                .data
                .iter()
                .enumerate()
                .map(|(k, d)| (&d.sym, Def::Data(ui, k)))
                .chain(
                    u.fns
                        .iter()
                        .enumerate()
                        .map(|(k, f)| (&f.sym, Def::Fn(ui, k))),
                );
            for (sym, def) in defs {
                if foreign_names.contains_key(sym) {
                    self.refuse(
                        LirRule::LV13,
                        ui,
                        None,
                        format!("`@{sym}` is also a 41.10a symbol"),
                    );
                    continue;
                }
                match owner.get(sym) {
                    Some(&prev) if prev != ui => {
                        self.refuse(
                            LirRule::LV13,
                            ui,
                            None,
                            format!(
                                "`@{sym}` is defined in unit `{}` too",
                                self.units[prev].name
                            ),
                        );
                    }
                    Some(_) => {} // twice in one unit: verify_unit refuses it
                    None => {
                        owner.insert(sym, ui);
                        self.names.insert(sym, def);
                    }
                }
            }
        }
        for (sym, k) in foreign_names {
            self.names.entry(sym).or_insert(Def::Foreign(k));
        }
    }

    fn defined_in(&self, ui: usize, sym: &Symbol) -> bool {
        let u = &self.units[ui];
        u.fns.iter().any(|f| &f.sym == sym) || u.data.iter().any(|d| &d.sym == sym)
    }

    fn sig_of(&self, d: Def) -> Option<Sig> {
        match d {
            Def::Fn(u, k) => Some(fn_sig(&self.units[u].fns[k])),
            Def::Foreign(k) => Some(Sig {
                params: self.foreign[k].params.clone(),
                result: self.foreign[k].result,
            }),
            Def::Data(..) => None,
        }
    }

    fn noreturn(&self, d: Def) -> bool {
        matches!(d, Def::Fn(u, k) if self.units[u].fns[k].noreturn)
    }

    #[allow(clippy::too_many_lines)] // the cross-unit clause of each operation that names a symbol
    fn unit(&mut self, ui: usize) {
        let u = &self.units[ui];
        for d in &u.data {
            for i in &d.init {
                if let Init::Addr { sym, .. } = i
                    && !is_lk_name(sym)
                    && !self.defined_in(ui, sym)
                    && !self.names.contains_key(sym)
                {
                    self.refuse(
                        LirRule::LV13,
                        ui,
                        None,
                        format!("`addr @{sym}` names no symbol"),
                    );
                }
            }
        }
        for f in &u.fns {
            let cfg = Cfg::new(f);
            let mut types = HashMap::new();
            for p in &f.params {
                types.insert(p.value.0, p.ty);
            }
            for b in &f.blocks {
                for p in &b.params {
                    types.insert(p.value.0, p.ty);
                }
                for i in &b.instrs {
                    if let Some(p) = i.result {
                        types.insert(p.value.0, p.ty);
                    }
                }
            }
            for (bi, b) in f.blocks.iter().enumerate() {
                for (li, i) in b.instrs.iter().enumerate() {
                    let at = Some(instr_ref(f, bi, li));
                    let res = i.result.map(|p| p.ty);
                    match &i.op {
                        Op::Call { callee, args } if !self.defined_in(ui, callee) => {
                            let Some(&def) = self.names.get(callee) else {
                                self.refuse(
                                    LirRule::LV4,
                                    ui,
                                    at,
                                    format!("`@{callee}` is not defined"),
                                );
                                continue;
                            };
                            let Some(sig) = self.sig_of(def) else {
                                self.refuse(
                                    LirRule::LV4,
                                    ui,
                                    at,
                                    format!("`@{callee}` is a data item"),
                                );
                                continue;
                            };
                            if let Some(e) = sig_mismatch(&sig, args, res, &types) {
                                self.refuse(
                                    LirRule::LV4,
                                    ui,
                                    at.clone(),
                                    format!("call @{callee}: {e}"),
                                );
                            }
                            if self.noreturn(def) && !(f.noreturn && is_last_call(f, &cfg, bi, li))
                            {
                                self.refuse(
                                    LirRule::LV11,
                                    ui,
                                    at,
                                    format!("noreturn `@{callee}` is not the last call of a noreturn function"),
                                );
                            }
                        }
                        Op::CallSet { targets, args, .. }
                            if targets.iter().any(|t| !self.defined_in(ui, t)) =>
                        {
                            let mut sigs = Vec::new();
                            let mut any_noreturn = false;
                            for t in targets {
                                let local = u
                                    .fns
                                    .iter()
                                    .position(|g| &g.sym == t)
                                    .map(|k| Def::Fn(ui, k));
                                match local.or_else(|| self.names.get(t).copied()) {
                                    Some(def) => match self.sig_of(def) {
                                        Some(s) => {
                                            any_noreturn |= self.noreturn(def);
                                            sigs.push(s);
                                        }
                                        None => self.refuse(
                                            LirRule::LV4,
                                            ui,
                                            at.clone(),
                                            format!("`@{t}` is a data item"),
                                        ),
                                    },
                                    None => self.refuse(
                                        LirRule::LV4,
                                        ui,
                                        at.clone(),
                                        format!("`@{t}` is not defined"),
                                    ),
                                }
                            }
                            if sigs.windows(2).any(|w| w[0] != w[1]) {
                                self.refuse(
                                    LirRule::LV4,
                                    ui,
                                    at.clone(),
                                    "call_set members differ in signature",
                                );
                            } else if let Some(s) = sigs.first()
                                && let Some(e) = sig_mismatch(s, args, res, &types)
                            {
                                self.refuse(LirRule::LV4, ui, at.clone(), format!("call_set: {e}"));
                            }
                            if any_noreturn && !(f.noreturn && is_last_call(f, &cfg, bi, li)) {
                                self.refuse(
                                    LirRule::LV11,
                                    ui,
                                    at,
                                    "call_set of a noreturn function is not the last call",
                                );
                            }
                        }
                        Op::Addr { sym, .. } if !is_lk_name(sym) && !self.defined_in(ui, sym) => {
                            let bits = match self.names.get(sym) {
                                None => {
                                    self.refuse(
                                        LirRule::LV13,
                                        ui,
                                        at,
                                        format!("`addr @{sym}` names no symbol"),
                                    );
                                    continue;
                                }
                                Some(Def::Fn(du, _)) => fn_addr_bits(&self.units[*du]),
                                Some(Def::Data(du, k)) => {
                                    let unit = &self.units[*du];
                                    let space = &unit.data[*k].space;
                                    unit.spaces
                                        .iter()
                                        .find(|s| &s.name == space)
                                        .map(|s| s.bits)
                                }
                                Some(Def::Foreign(k)) => Some(self.foreign[*k].space_bits),
                            };
                            if let (Some(bits), Some(t)) = (bits, res)
                                && addr_ty(bits) != Some(t)
                            {
                                self.refuse(
                                    LirRule::LV13,
                                    ui,
                                    at,
                                    format!("`addr @{sym}` is {t:?}, its space has {bits} bits"),
                                );
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    /// LV4: the call graph over all units is acyclic; a cycle is refused once, in the unit of its
    /// first function in unit order, then declaration order.
    fn cycles(&mut self) {
        let mut nodes: Vec<(usize, usize)> = Vec::new();
        let mut node_of: HashMap<(usize, usize), usize> = HashMap::new();
        for (ui, u) in self.units.iter().enumerate() {
            for k in 0..u.fns.len() {
                node_of.insert((ui, k), nodes.len());
                nodes.push((ui, k));
            }
        }
        let mut succ: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); nodes.len()];
        for (n, &(ui, k)) in nodes.iter().enumerate() {
            let u = &self.units[ui];
            for (_, _, callee) in calls_of(&u.fns[k]) {
                let target = u
                    .fns
                    .iter()
                    .position(|g| &g.sym == callee)
                    .map(|j| (ui, j))
                    .or_else(|| match self.names.get(callee) {
                        Some(Def::Fn(du, j)) => Some((*du, *j)),
                        _ => None,
                    });
                if let Some(t) = target.and_then(|t| node_of.get(&t)) {
                    succ[n].insert(*t);
                }
            }
        }
        let reach: Vec<Vec<bool>> = (0..nodes.len())
            .map(|s| {
                let mut seen = vec![false; nodes.len()];
                let mut stack: Vec<usize> = succ[s].iter().copied().collect();
                while let Some(x) = stack.pop() {
                    if !seen[x] {
                        seen[x] = true;
                        stack.extend(succ[x].iter().copied());
                    }
                }
                seen
            })
            .collect();
        let mut reported = vec![false; nodes.len()];
        for n in 0..nodes.len() {
            if !reach[n][n] || reported[n] {
                continue;
            }
            for m in 0..nodes.len() {
                if reach[n][m] && reach[m][n] {
                    reported[m] = true;
                }
            }
            let (ui, k) = nodes[n];
            let sym = self.units[ui].fns[k].sym.clone();
            self.refuse(
                LirRule::LV4,
                ui,
                None,
                format!("call-graph cycle through `@{sym}`"),
            );
        }
    }
}
