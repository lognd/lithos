//! The reference interpreter's engine (29.5.1 LI1 to LI7): integer operations, the memory model of
//! LI6, the premise checks of LI3. Floats are refused until stage S3 (LI7).

use std::collections::HashMap;

use regolith_diag::Symbol;

use crate::cfg::Cfg;
use crate::interp::{
    AccessClass, FactRow, InterpError, InterpRun, InterpWorld, LirTrace, LirValue, RamMode,
    SectionKind, TraceEnd, TraceEvent,
};
use crate::unit::{
    ArithOp, BoundKind, DataKind, DivOp, IcmpPred, Init, IntMode, LirData, LirFn, LirUnit,
    MemClass, Op, Param, ShiftBitOp, Target, Terminator, UnaryOp, Value,
};
use crate::verify::{LkEnd, LkSym, is_float, lk_parts, ty_bits};

/// Run the interpreter.
pub(crate) fn run(
    run: &InterpRun<'_>,
    world: &mut dyn InterpWorld,
) -> Result<LirTrace, InterpError> {
    let units = run.build.units();
    if units.iter().any(holds_float) {
        return Err(InterpError::Unsupported("float"));
    }
    let mut m = Machine::new(run, units, world)?;
    let end = m.go()?;
    Ok(LirTrace {
        events: m.events,
        end,
    })
}

/// LI7: a unit holds a float operation or a float value.
fn holds_float(u: &LirUnit) -> bool {
    u.fns.iter().any(|f| {
        f.params.iter().any(|p| is_float(p.ty))
            || f.result.is_some_and(is_float)
            || f.blocks.iter().any(|b| {
                b.params.iter().any(|p| is_float(p.ty))
                    || b.instrs.iter().any(|i| {
                        i.result.is_some_and(|p| is_float(p.ty))
                            || matches!(
                                i.op,
                                Op::Fconst(_)
                                    | Op::Fcmp { .. }
                                    | Op::Float { .. }
                                    | Op::Unary {
                                        op: UnaryOp::Fneg
                                            | UnaryOp::Fabs
                                            | UnaryOp::Fsqrt
                                            | UnaryOp::Fcvt
                                            | UnaryOp::Bitcast
                                            | UnaryOp::ItofS
                                            | UnaryOp::ItofU
                                            | UnaryOp::FtoiSatS
                                            | UnaryOp::FtoiSatU
                                            | UnaryOp::FtoiTrapS
                                            | UnaryOp::FtoiTrapU,
                                        ..
                                    }
                            )
                    })
            })
    })
}

fn malformed<T>(msg: impl Into<String>) -> Result<T, InterpError> {
    Err(InterpError::MalformedCase(msg.into()))
}

fn mask(w: u32) -> u64 {
    if w >= 64 { u64::MAX } else { (1u64 << w) - 1 }
}

/// The two's complement reading of `bits` at width `w`.
fn signed(bits: u64, w: u32) -> i128 {
    let b = i128::from(bits & mask(w));
    if w > 0 && b >> (w - 1) & 1 == 1 {
        b - (1i128 << w)
    } else {
        b
    }
}

/// `n` modulo `2^w`.
#[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // masked to w <= 64 bits
fn wrap(n: i128, w: u32) -> u64 {
    (n as u128 as u64) & mask(w)
}

/// What a step did.
enum Step {
    Next,
    End(TraceEnd),
}

/// Where a memory area lies and what it is.
#[derive(Debug, Clone)]
struct Area {
    /// `None`: any space (a linker-defined extent).
    space: Option<Symbol>,
    lo: u64,
    hi: u64,
    kind: AreaKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AreaKind {
    /// A `data` item; `ram`: its bytes start unwritten in a `reset` run.
    Item { writable: bool, ram: bool },
    /// A linker-defined extent (startup only); `ram`: kind `data`, `bss` or `noinit`.
    Extent { ram: bool },
    /// The load image of a `data` extent (startup only), read-only.
    LoadImage,
}

impl Area {
    fn holds(&self, space: &Symbol, lo: u64, hi: u64) -> bool {
        self.space.as_ref().is_none_or(|s| s == space) && self.lo <= lo && hi <= self.hi
    }
}

/// A function of the build and its control-flow facts.
struct FnInfo<'a> {
    unit: &'a LirUnit,
    f: &'a LirFn,
    cfg: Cfg,
    /// Block index to its bound.
    bounds: HashMap<usize, &'a BoundKind>,
    /// Value to its range row.
    ranges: HashMap<u32, (i128, i128)>,
}

/// One activation.
struct Frame {
    func: usize,
    vals: HashMap<u32, LirValue>,
    block: usize,
    line: usize,
    /// Slot id to `[lo, hi)`.
    slots: HashMap<u32, (u64, u64)>,
    saved_sp: u64,
    /// Back edges taken per loop header since its last entry.
    loops: HashMap<usize, u64>,
}

struct Machine<'r, 'a> {
    run: &'r InterpRun<'a>,
    world: &'r mut dyn InterpWorld,
    fns: Vec<FnInfo<'a>>,
    by_name: HashMap<&'a Symbol, usize>,
    areas: Vec<Area>,
    bytes: HashMap<(Symbol, u64), u8>,
    load_bytes: HashMap<u64, u8>,
    stack_space: HashMap<usize, Symbol>,
    frames: Vec<Frame>,
    sp: u64,
    mask_level: u64,
    events: Vec<TraceEvent>,
    steps: u64,
}

impl<'r, 'a> Machine<'r, 'a> {
    fn new(
        run: &'r InterpRun<'a>,
        units: &'a [LirUnit],
        world: &'r mut dyn InterpWorld,
    ) -> Result<Machine<'r, 'a>, InterpError> {
        let mut fns = Vec::new();
        let mut by_name = HashMap::new();
        let mut stack_space = HashMap::new();
        for u in units {
            for f in &u.fns {
                let cfg = Cfg::new(f);
                let bounds = u
                    .bounds
                    .iter()
                    .filter(|b| b.func == f.sym)
                    .filter_map(|b| cfg.index.get(&b.block).map(|i| (*i, &b.bound)))
                    .collect();
                let ranges = u
                    .ranges
                    .iter()
                    .filter(|r| r.func == f.sym)
                    .map(|r| (r.value.0, (r.lo, r.hi)))
                    .collect();
                by_name.entry(&f.sym).or_insert(fns.len());
                if let Some(s) = u.spaces.iter().find(|s| s.stack) {
                    stack_space.insert(fns.len(), s.name.clone());
                }
                fns.push(FnInfo {
                    unit: u,
                    f,
                    cfg,
                    bounds,
                    ranges,
                });
            }
        }
        let mut m = Machine {
            run,
            world,
            fns,
            by_name,
            areas: Vec::new(),
            bytes: HashMap::new(),
            load_bytes: HashMap::new(),
            stack_space,
            frames: Vec::new(),
            sp: run.map.stack.hi,
            mask_level: 0,
            events: Vec::new(),
            steps: 0,
        };
        m.lay_out(units)?;
        Ok(m)
    }

    /// The address value of a symbol (LI1): the address map, or a linker-defined extent.
    fn sym_addr(&self, sym: &Symbol) -> Result<u64, InterpError> {
        if let Some(a) = self.run.map.symbols.get(sym) {
            return Ok(*a);
        }
        let map = self.run.map;
        let v = match lk_parts(sym) {
            Some(LkSym::StackLo) => Some(map.stack.lo),
            Some(LkSym::StackHi) => Some(map.stack.hi),
            Some(LkSym::Extent {
                region,
                kind,
                which,
            }) => map.extents.get(&(region, kind)).and_then(|e| match which {
                LkEnd::Lo => Some(e.lo),
                LkEnd::Hi => Some(e.hi),
                LkEnd::Load => e.load,
            }),
            None => None,
        };
        v.map_or_else(
            || malformed(format!("`@{sym}` is not in the address map")),
            Ok,
        )
    }

    /// The initial bytes of an item.
    fn initial_bytes(&self, u: &LirUnit, d: &LirData) -> Result<Vec<u8>, InterpError> {
        let bits = u
            .spaces
            .iter()
            .find(|s| s.name == d.space)
            .map_or(32, |s| u32::from(s.bits));
        let mut out = Vec::new();
        for i in &d.init {
            match i {
                Init::Bytes(b) => out.extend_from_slice(b),
                Init::Zero(n) => {
                    let n = usize::try_from(*n).or_else(|_| malformed("item too large"))?;
                    out.resize(out.len() + n, 0);
                }
                Init::Addr { sym, offset } => {
                    let v = self.sym_addr(sym)?.wrapping_add(*offset) & mask(bits);
                    out.extend_from_slice(&v.to_le_bytes()[..(bits / 8) as usize]);
                }
            }
        }
        Ok(out)
    }

    /// LI6: the items of the build at their addresses, the linker-defined extents, the load images.
    fn lay_out(&mut self, units: &'a [LirUnit]) -> Result<(), InterpError> {
        let reset = self.run.ram == RamMode::Reset;
        let mut data_items: Vec<(u64, Vec<u8>)> = Vec::new();
        for u in units {
            for d in &u.data {
                let Some(&lo) = self.run.map.symbols.get(&d.sym) else {
                    continue;
                };
                let init = self.initial_bytes(u, d)?;
                let hi = lo + init.len() as u64;
                let ram = d.kind != DataKind::Rodata;
                self.areas.push(Area {
                    space: Some(d.space.clone()),
                    lo,
                    hi,
                    kind: AreaKind::Item { writable: ram, ram },
                });
                if d.kind == DataKind::Data {
                    data_items.push((lo, init.clone()));
                }
                if !(reset && ram) {
                    for (k, b) in init.iter().enumerate() {
                        self.bytes.insert((d.space.clone(), lo + k as u64), *b);
                    }
                }
            }
        }
        for ((_, kind), e) in &self.run.map.extents {
            let ram = matches!(
                kind,
                SectionKind::Data | SectionKind::Bss | SectionKind::Noinit
            );
            self.areas.push(Area {
                space: None,
                lo: e.lo,
                hi: e.hi,
                kind: AreaKind::Extent { ram },
            });
            if let (SectionKind::Data, Some(load)) = (kind, e.load) {
                let len = e.hi.saturating_sub(e.lo);
                self.areas.push(Area {
                    space: None,
                    lo: load,
                    hi: load + len,
                    kind: AreaKind::LoadImage,
                });
                for k in 0..len {
                    self.load_bytes.insert(load + k, 0);
                }
                for (lo, init) in &data_items {
                    if (e.lo..e.hi).contains(lo) {
                        for (k, b) in init.iter().enumerate() {
                            let at = lo - e.lo + k as u64;
                            if at < len {
                                self.load_bytes.insert(load + at, *b);
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn info(&self, func: usize) -> &FnInfo<'a> {
        &self.fns[func]
    }

    fn top(&mut self) -> &mut Frame {
        self.frames.last_mut().expect("a running activation")
    }

    fn val(&self, v: Value) -> Result<LirValue, InterpError> {
        let fr = self.frames.last().expect("a running activation");
        fr.vals
            .get(&v.0)
            .copied()
            .map_or_else(|| malformed(format!("v{} has no value", v.0)), Ok)
    }

    /// Bind `p` to `bits` in the top activation; LI3 for its `range` row.
    fn set(&mut self, p: Param, bits: u64) -> Option<TraceEnd> {
        let w = ty_bits(p.ty);
        let bits = bits & mask(w);
        let func = self.frames.last().expect("a running activation").func;
        if let Some(&(lo, hi)) = self.fns[func].ranges.get(&p.value.0) {
            let x = if lo >= 0 {
                i128::from(bits)
            } else {
                signed(bits, w)
            };
            if x < lo || x > hi {
                return Some(TraceEnd::FactViolated(FactRow::Range {
                    func: self.fns[func].f.sym.clone(),
                    value: p.value.0,
                }));
            }
        }
        self.top()
            .vals
            .insert(p.value.0, LirValue { ty: p.ty, bits });
        None
    }

    /// Enter `func` with `args`.
    fn enter(&mut self, func: usize, args: &[LirValue]) -> Result<Option<TraceEnd>, InterpError> {
        let f = self.fns[func].f;
        if f.params.len() != args.len() || f.params.iter().zip(args).any(|(p, a)| p.ty != a.ty) {
            return malformed(format!("arguments do not match `@{}`", f.sym));
        }
        let saved_sp = self.sp;
        let mut slots = HashMap::new();
        for s in &f.slots {
            let align = s.align.max(1);
            let base = self
                .sp
                .checked_sub(s.size)
                .map(|a| a - a % align)
                .filter(|a| *a >= self.run.map.stack.lo)
                .map_or_else(|| malformed("the stack extent overflows"), Ok)?;
            self.sp = base;
            slots.insert(s.id, (base, base + s.size));
        }
        if !f.slots.is_empty() && !self.stack_space.contains_key(&func) {
            return malformed(format!("`@{}` has slots and no stack space", f.sym));
        }
        // A slot byte starts unwritten (premise `slot_init`).
        if let Some(space) = self.stack_space.get(&func).cloned() {
            for (lo, hi) in slots.values() {
                for a in *lo..*hi {
                    self.bytes.remove(&(space.clone(), a));
                }
            }
        }
        self.frames.push(Frame {
            func,
            vals: HashMap::new(),
            block: 0,
            line: 0,
            slots,
            saved_sp,
            loops: HashMap::new(),
        });
        for (p, a) in f.params.iter().zip(args) {
            if let Some(end) = self.set(*p, a.bits) {
                return Ok(Some(end));
            }
        }
        Ok(None)
    }

    fn go(&mut self) -> Result<TraceEnd, InterpError> {
        let entry = *self.by_name.get(self.run.entry).map_or_else(
            || malformed(format!("no function `@{}`", self.run.entry)),
            Ok,
        )?;
        if let Some(end) = self.enter(entry, self.run.args)? {
            return Ok(end);
        }
        loop {
            if self.steps >= self.run.step_limit {
                return Ok(TraceEnd::StepLimit);
            }
            self.steps += 1;
            let fr = self.frames.last().expect("a running activation");
            let (func, bi, li) = (fr.func, fr.block, fr.line);
            let f: &'a LirFn = self.fns[func].f;
            let block = &f.blocks[bi];
            let step = if li < block.instrs.len() {
                self.instr(func, bi, li)?
            } else {
                self.term(func, &block.term)?
            };
            if let Step::End(end) = step {
                return Ok(end);
            }
        }
    }

    fn advance(&mut self) -> Step {
        self.top().line += 1;
        Step::Next
    }

    /// Set the result of the current instruction and go on.
    fn result(&mut self, p: Option<Param>, bits: u64) -> Step {
        if let Some(p) = p
            && let Some(end) = self.set(p, bits)
        {
            return Step::End(end);
        }
        self.advance()
    }

    #[allow(clippy::too_many_lines, clippy::many_single_char_names)] // one arm per operation group
    fn instr(&mut self, func: usize, bi: usize, li: usize) -> Result<Step, InterpError> {
        let f: &'a LirFn = self.fns[func].f;
        let i = &f.blocks[bi].instrs[li];
        let res = i.result;
        let rw = res.map_or(64, |p| ty_bits(p.ty));
        let step = match &i.op {
            Op::Iconst(n) => self.result(res, wrap(*n, rw)),
            Op::Addr { sym, offset } => {
                let a = self.sym_addr(sym)?.wrapping_add(*offset);
                self.result(res, a)
            }
            Op::SlotAddr(k) => {
                let a = self
                    .frames
                    .last()
                    .and_then(|fr| fr.slots.get(k))
                    .map_or_else(|| malformed(format!("no slot s{k}")), |s| Ok(s.0))?;
                self.result(res, a)
            }
            Op::Arith {
                op,
                mode,
                a,
                b,
                site,
            } => {
                let (a, b) = (self.val(*a)?, self.val(*b)?);
                match arith(*op, *mode, a.bits, b.bits, ty_bits(a.ty)) {
                    Some(v) => self.result(res, v),
                    None => Step::End(TraceEnd::Trap(site.unwrap_or(0))),
                }
            }
            Op::Div { op, a, b, site } => {
                let (a, b) = (self.val(*a)?, self.val(*b)?);
                match div(*op, a.bits, b.bits, ty_bits(a.ty)) {
                    Some(v) => self.result(res, v),
                    None => Step::End(TraceEnd::Trap(*site)),
                }
            }
            Op::Bits { op, a, b } => {
                let (a, b) = (self.val(*a)?, self.val(*b)?);
                self.result(res, bits_op(*op, a.bits, b.bits, ty_bits(a.ty)))
            }
            Op::Icmp { pred, a, b } => {
                let (a, b) = (self.val(*a)?, self.val(*b)?);
                let w = ty_bits(a.ty);
                let (sa, sb) = (signed(a.bits, w), signed(b.bits, w));
                let r = match pred {
                    IcmpPred::Eq => a.bits == b.bits,
                    IcmpPred::Ne => a.bits != b.bits,
                    IcmpPred::Ult => a.bits < b.bits,
                    IcmpPred::Ule => a.bits <= b.bits,
                    IcmpPred::Slt => sa < sb,
                    IcmpPred::Sle => sa <= sb,
                };
                self.result(res, u64::from(r))
            }
            Op::Unary { op, a, .. } => {
                let a = self.val(*a)?;
                let w = ty_bits(a.ty);
                let v = match op {
                    UnaryOp::Not => !a.bits & mask(w),
                    UnaryOp::Zext | UnaryOp::Trunc => a.bits,
                    UnaryOp::Sext => wrap(signed(a.bits, w), rw),
                    _ => return Err(InterpError::Unsupported("float")),
                };
                self.result(res, v)
            }
            Op::Select { cond, a, b } => {
                let c = self.val(*cond)?;
                let v = if c.bits & 1 == 1 {
                    self.val(*a)?
                } else {
                    self.val(*b)?
                };
                self.result(res, v.bits)
            }
            Op::Load { space, class, addr } => {
                let a = self.val(*addr)?.bits;
                let w = res.map_or(0, |p| ty_bits(p.ty));
                match self.load(func, space, *class, a, w) {
                    Ok(v) => self.result(res, v),
                    Err(end) => Step::End(end),
                }
            }
            Op::Store {
                space,
                class,
                addr,
                value,
            } => {
                let a = self.val(*addr)?.bits;
                let v = self.val(*value)?;
                match self.store(func, space, *class, a, v) {
                    Some(end) => Step::End(end),
                    None => self.advance(),
                }
            }
            Op::Call { callee, args } => {
                let args = args
                    .iter()
                    .map(|a| self.val(*a))
                    .collect::<Result<Vec<_>, _>>()?;
                self.call(callee, &args, res)?
            }
            Op::CallSet {
                targets,
                callee,
                args,
                miss,
            } => {
                let c = self.val(*callee)?;
                let args = args
                    .iter()
                    .map(|a| self.val(*a))
                    .collect::<Result<Vec<_>, _>>()?;
                let w = ty_bits(c.ty);
                let mut hit = None;
                for t in targets {
                    if let Some(a) = self.run.map.symbols.get(t)
                        && a & mask(w) == c.bits
                    {
                        hit = Some(t);
                        break;
                    }
                }
                match hit {
                    Some(t) => self.call(t, &args, res)?,
                    None => Step::End(TraceEnd::Trap(*miss)),
                }
            }
            Op::MaskRaise(level) => {
                self.events.push(TraceEvent::MaskRaise { level: *level });
                let prev = self.mask_level;
                self.mask_level = u64::from(*level);
                self.result(res, prev)
            }
            Op::MaskRestore(v) => {
                self.mask_level = self.val(*v)?.bits;
                self.events.push(TraceEvent::MaskRestore);
                self.advance()
            }
            Op::Wait => {
                self.events.push(TraceEvent::Wait);
                self.advance()
            }
            Op::Barrier => {
                self.events.push(TraceEvent::Barrier);
                self.advance()
            }
            Op::SpSet(v) => {
                let addr = self.val(*v)?.bits;
                let addr_bits = self
                    .info(func)
                    .unit
                    .spaces
                    .iter()
                    .find(|s| s.stack)
                    .map_or(64, |s| s.bits);
                self.events.push(TraceEvent::SpSet { addr, addr_bits });
                self.advance()
            }
            Op::Fconst(_) | Op::Fcmp { .. } | Op::Float { .. } => {
                return Err(InterpError::Unsupported("float"));
            }
        };
        Ok(step)
    }

    /// A `call` to a function of the build or a 41.10a symbol.
    fn call(
        &mut self,
        callee: &Symbol,
        args: &[LirValue],
        res: Option<Param>,
    ) -> Result<Step, InterpError> {
        if let Some(&g) = self.by_name.get(callee) {
            return Ok(match self.enter(g, args)? {
                Some(end) => Step::End(end),
                None => Step::Next,
            });
        }
        if !self.run.build.foreign().iter().any(|f| &f.sym == callee) {
            return malformed(format!("`@{callee}` is no function"));
        }
        let Some(answer) = self.world.foreign(callee, args) else {
            return Ok(Step::End(TraceEnd::ScriptEnd));
        };
        self.events.push(TraceEvent::Foreign {
            sym: callee.clone(),
            args: args.to_vec(),
        });
        for (addr, bytes) in &answer.writes {
            let hi = addr + bytes.len() as u64;
            let space = self
                .areas
                .iter()
                .find(|a| matches!(a.kind, AreaKind::Item { .. }) && a.lo <= *addr && hi <= a.hi)
                .and_then(|a| a.space.clone())
                .or_else(|| self.slot_space(*addr, hi))
                .map_or_else(
                    || {
                        malformed(format!(
                            "a foreign write at {addr:#x} lies in no item or slot"
                        ))
                    },
                    Ok,
                )?;
            for (k, b) in bytes.iter().enumerate() {
                self.bytes.insert((space.clone(), addr + k as u64), *b);
            }
        }
        match (res, answer.result) {
            (None, None) => Ok(self.advance()),
            (Some(p), Some(v)) if v.ty == p.ty => Ok(self.result(Some(p), v.bits)),
            _ => malformed(format!("the scripted result of `@{callee}` does not match")),
        }
    }

    /// The stack space of the live slot holding `[lo, hi)`.
    fn slot_space(&self, lo: u64, hi: u64) -> Option<Symbol> {
        self.frames.iter().find_map(|fr| {
            fr.slots
                .values()
                .any(|(a, b)| *a <= lo && hi <= *b)
                .then(|| self.stack_space.get(&fr.func).cloned())
                .flatten()
        })
    }

    /// `[lo, hi)` lies wholly in a live slot of `space`.
    fn in_slot(&self, space: &Symbol, lo: u64, hi: u64) -> bool {
        self.slot_space(lo, hi).as_ref() == Some(space)
    }

    /// The area a `plain` access may use (LI6), or `None`.
    fn plain_area(&self, func: usize, space: &Symbol, lo: u64, hi: u64) -> Option<AreaKind> {
        let startup = self.info(func).unit.name.as_str() == "startup";
        self.areas
            .iter()
            .filter(|a| a.holds(space, lo, hi))
            .find(|a| startup || matches!(a.kind, AreaKind::Item { .. }))
            .map(|a| a.kind)
    }

    /// The item holding `[lo, hi)` in `space`, for a `volatile` access.
    fn item_area(&self, space: &Symbol, lo: u64, hi: u64) -> Option<AreaKind> {
        self.areas
            .iter()
            .find(|a| matches!(a.kind, AreaKind::Item { .. }) && a.holds(space, lo, hi))
            .map(|a| a.kind)
    }

    /// Read `[lo, hi)`; `Err` with the premise an unwritten byte breaks.
    fn read(
        &self,
        space: &Symbol,
        lo: u64,
        hi: u64,
        image: bool,
        slot: bool,
    ) -> Result<u64, TraceEnd> {
        let mut v = 0u64;
        for (k, a) in (lo..hi).enumerate() {
            let b = if image {
                self.load_bytes.get(&a).copied()
            } else {
                self.bytes.get(&(space.clone(), a)).copied()
            };
            let b = match b {
                Some(b) => b,
                None if slot => return Err(TraceEnd::FactViolated(FactRow::SlotInit)),
                None if self.unwritten_ram(space, a) => {
                    return Err(TraceEnd::FactViolated(FactRow::RamInit));
                }
                None => 0,
            };
            v |= u64::from(b) << (8 * k);
        }
        Ok(v)
    }

    /// In a `reset` run, an unwritten byte of a `data`, `bss` or `noinit` item or extent.
    fn unwritten_ram(&self, space: &Symbol, a: u64) -> bool {
        self.run.ram == RamMode::Reset
            && self.areas.iter().any(|ar| {
                ar.holds(space, a, a + 1)
                    && matches!(
                        ar.kind,
                        AreaKind::Item { ram: true, .. } | AreaKind::Extent { ram: true }
                    )
            })
    }

    fn write(&mut self, space: &Symbol, lo: u64, v: u64, w: u32) {
        for k in 0..u64::from(w / 8) {
            #[allow(clippy::cast_possible_truncation)] // one byte of v
            let b = (v >> (8 * k)) as u8;
            self.bytes.insert((space.clone(), lo + k), b);
        }
    }

    fn load(
        &mut self,
        func: usize,
        space: &Symbol,
        class: MemClass,
        a: u64,
        w: u32,
    ) -> Result<u64, TraceEnd> {
        let hi = a.saturating_add(u64::from(w / 8));
        let outside = TraceEnd::FactViolated(FactRow::AccessOutsideItem);
        match class {
            MemClass::Plain => {
                let slot = self.in_slot(space, a, hi);
                let area = if slot {
                    None
                } else {
                    self.plain_area(func, space, a, hi)
                };
                if !slot && area.is_none() {
                    return Err(outside);
                }
                self.read(space, a, hi, area == Some(AreaKind::LoadImage), slot)
            }
            MemClass::Volatile if self.item_area(space, a, hi).is_some() => {
                let v = self.read(space, a, hi, false, false)?;
                self.access(
                    AccessClass::Volatile,
                    false,
                    (space, self.space_bits(func, space)),
                    a,
                    w,
                    v,
                );
                Ok(v)
            }
            MemClass::Volatile | MemClass::Mmio1 => {
                let width = u8::try_from(w).unwrap_or(u8::MAX);
                let Some(v) = self.world.load(space, a, width) else {
                    return Err(TraceEnd::ScriptEnd);
                };
                let v = v & mask(w);
                let class = if class == MemClass::Mmio1 {
                    AccessClass::Mmio1
                } else {
                    AccessClass::Volatile
                };
                self.access(class, false, (space, self.space_bits(func, space)), a, w, v);
                Ok(v)
            }
        }
    }

    fn store(
        &mut self,
        func: usize,
        space: &Symbol,
        class: MemClass,
        a: u64,
        v: LirValue,
    ) -> Option<TraceEnd> {
        let w = ty_bits(v.ty);
        let hi = a.saturating_add(u64::from(w / 8));
        let outside = Some(TraceEnd::FactViolated(FactRow::AccessOutsideItem));
        match class {
            MemClass::Plain => {
                if !self.in_slot(space, a, hi) {
                    match self.plain_area(func, space, a, hi) {
                        Some(AreaKind::Item { writable: true, .. } | AreaKind::Extent { .. }) => {}
                        _ => return outside,
                    }
                }
                self.write(space, a, v.bits, w);
            }
            MemClass::Volatile if self.item_area(space, a, hi).is_some() => {
                if !matches!(
                    self.item_area(space, a, hi),
                    Some(AreaKind::Item { writable: true, .. })
                ) {
                    return outside;
                }
                self.write(space, a, v.bits, w);
                self.access(
                    AccessClass::Volatile,
                    true,
                    (space, self.space_bits(func, space)),
                    a,
                    w,
                    v.bits,
                );
            }
            MemClass::Volatile | MemClass::Mmio1 => {
                let width = u8::try_from(w).unwrap_or(u8::MAX);
                self.world.store(space, a, width, v.bits);
                let class = if class == MemClass::Mmio1 {
                    AccessClass::Mmio1
                } else {
                    AccessClass::Volatile
                };
                self.access(
                    class,
                    true,
                    (space, self.space_bits(func, space)),
                    a,
                    w,
                    v.bits,
                );
            }
        }
        None
    }

    /// The address width of `space` in the unit of `func` (LI2 prints `bits / 4` address digits).
    fn space_bits(&self, func: usize, space: &Symbol) -> u8 {
        self.info(func)
            .unit
            .spaces
            .iter()
            .find(|s| &s.name == space)
            .map_or(64, |s| s.bits)
    }

    fn access(
        &mut self,
        class: AccessClass,
        store: bool,
        (space, addr_bits): (&Symbol, u8),
        addr: u64,
        w: u32,
        value: u64,
    ) {
        self.events.push(TraceEvent::Access {
            class,
            store,
            space: space.clone(),
            addr_bits,
            addr,
            width: u8::try_from(w).unwrap_or(u8::MAX),
            value,
        });
    }

    fn term(&mut self, func: usize, t: &Terminator) -> Result<Step, InterpError> {
        match t {
            Terminator::Jump(tg) => self.branch(func, tg),
            Terminator::Br {
                cond,
                then,
                otherwise,
            } => {
                let c = self.val(*cond)?;
                self.branch(func, if c.bits & 1 == 1 { then } else { otherwise })
            }
            Terminator::Trap(n) => Ok(Step::End(TraceEnd::Trap(*n))),
            Terminator::Ret(v) => {
                let ret = v.map(|v| self.val(v)).transpose()?;
                self.ret(ret)
            }
        }
    }

    fn ret(&mut self, v: Option<LirValue>) -> Result<Step, InterpError> {
        let fr = self.frames.pop().expect("a running activation");
        self.sp = fr.saved_sp;
        if let Some(space) = self.stack_space.get(&fr.func).cloned() {
            for (lo, hi) in fr.slots.values() {
                for a in *lo..*hi {
                    self.bytes.remove(&(space.clone(), a));
                }
            }
        }
        let Some(caller) = self.frames.last() else {
            return Ok(Step::End(TraceEnd::Ret(v)));
        };
        let i = &self.fns[caller.func].f.blocks[caller.block].instrs[caller.line];
        match (i.result, v) {
            (None, _) => Ok(self.advance()),
            (Some(p), Some(v)) => Ok(self.result(Some(p), v.bits)),
            (Some(_), None) => malformed("a void return to a call with a result"),
        }
    }

    fn branch(&mut self, func: usize, tg: &Target) -> Result<Step, InterpError> {
        let args = tg
            .args
            .iter()
            .map(|a| self.val(*a))
            .collect::<Result<Vec<_>, _>>()?;
        let info = &self.fns[func];
        let Some(&to) = info.cfg.index.get(&tg.block) else {
            return malformed(format!("no block b{}", tg.block));
        };
        let from = self.frames.last().expect("a running activation").block;
        if let Some(bound) = info.bounds.get(&to) {
            let limit = match bound {
                BoundKind::Count(n) => Some(*n),
                BoundKind::Unbounded => None,
                BoundKind::Extent { region, kind, step } => {
                    let key = (region.clone(), section_of(*kind));
                    let e = self.run.map.extents.get(&key).map_or_else(
                        || malformed(format!("no extent {region}.{kind:?} in the address map")),
                        Ok,
                    )?;
                    Some(e.hi.saturating_sub(e.lo) / (*step).max(1))
                }
            };
            let back = info.cfg.is_back_edge(from, to);
            let sym = info.f.sym.clone();
            let block_id = info.f.blocks[to].id;
            let fr = self.top();
            if back {
                let n = fr.loops.entry(to).or_insert(0);
                *n += 1;
                if limit.is_some_and(|l| *n > l) {
                    return Ok(Step::End(TraceEnd::FactViolated(FactRow::Bound {
                        func: sym,
                        block: block_id,
                    })));
                }
            } else {
                fr.loops.insert(to, 0);
            }
        }
        let params = self.fns[func].f.blocks[to].params.clone();
        {
            let fr = self.top();
            fr.block = to;
            fr.line = 0;
        }
        for (p, a) in params.iter().zip(&args) {
            if let Some(end) = self.set(*p, a.bits) {
                return Ok(Step::End(end));
            }
        }
        Ok(Step::Next)
    }
}

fn section_of(k: DataKind) -> SectionKind {
    match k {
        DataKind::Rodata => SectionKind::Rodata,
        DataKind::Data => SectionKind::Data,
        DataKind::Bss => SectionKind::Bss,
        DataKind::Noinit => SectionKind::Noinit,
    }
}

/// `add sub mul` under a mode; `None` is a trap.
fn arith(op: ArithOp, mode: IntMode, a: u64, b: u64, w: u32) -> Option<u64> {
    let (sa, sb) = (signed(a, w), signed(b, w));
    let (ua, ub) = (i128::from(a & mask(w)), i128::from(b & mask(w)));
    let exact = |x: i128, y: i128| -> Option<i128> {
        match op {
            ArithOp::Add => x.checked_add(y),
            ArithOp::Sub => x.checked_sub(y),
            ArithOp::Mul => x.checked_mul(y),
        }
    };
    let (smin, smax) = (-(1i128 << (w - 1)), (1i128 << (w - 1)) - 1);
    let umax = i128::from(mask(w));
    match mode {
        IntMode::Wrap => {
            let r = match op {
                ArithOp::Add => a.wrapping_add(b),
                ArithOp::Sub => a.wrapping_sub(b),
                ArithOp::Mul => a.wrapping_mul(b),
            };
            Some(r & mask(w))
        }
        IntMode::SatS | IntMode::TrapS => {
            // |x|, |y| < 2^63, so the exact product fits i128.
            let r = exact(sa, sb)?;
            if (smin..=smax).contains(&r) {
                Some(wrap(r, w))
            } else if mode == IntMode::TrapS {
                None
            } else {
                Some(wrap(r.clamp(smin, smax), w))
            }
        }
        IntMode::SatU | IntMode::TrapU => {
            // An unsigned product of two 64-bit values can exceed i128: saturate it.
            let r = exact(ua, ub).unwrap_or(i128::MAX);
            if (0..=umax).contains(&r) {
                Some(wrap(r, w))
            } else if mode == IntMode::TrapU {
                None
            } else {
                Some(wrap(r.clamp(0, umax), w))
            }
        }
    }
}

/// `udiv urem sdiv srem` `.trap`; `None` is a trap.
fn div(op: DivOp, a: u64, b: u64, w: u32) -> Option<u64> {
    let (ua, ub) = (a & mask(w), b & mask(w));
    if ub == 0 {
        return None;
    }
    let (sa, sb) = (signed(a, w), signed(b, w));
    let smin = -(1i128 << (w - 1));
    match op {
        DivOp::Udiv => Some(ua / ub),
        DivOp::Urem => Some(ua % ub),
        DivOp::Sdiv if sa == smin && sb == -1 => None,
        DivOp::Sdiv => Some(wrap(sa / sb, w)),
        DivOp::Srem if sa == smin && sb == -1 => Some(0),
        DivOp::Srem => Some(wrap(sa % sb, w)),
    }
}

/// `and or xor shl lshr ashr`; a count at or above the width gives 0 or the sign fill.
fn bits_op(op: ShiftBitOp, a: u64, b: u64, w: u32) -> u64 {
    let m = mask(w);
    let (a, count) = (a & m, b & m);
    match op {
        ShiftBitOp::And => a & b & m,
        ShiftBitOp::Or => (a | b) & m,
        ShiftBitOp::Xor => (a ^ b) & m,
        ShiftBitOp::Shl | ShiftBitOp::Lshr if count >= u64::from(w) => 0,
        ShiftBitOp::Ashr if count >= u64::from(w) => {
            if signed(a, w) < 0 {
                m
            } else {
                0
            }
        }
        // count < w <= 64 here
        ShiftBitOp::Shl => (a << count) & m,
        ShiftBitOp::Lshr => a >> count,
        ShiftBitOp::Ashr => wrap(signed(a, w) >> count, w),
    }
}
