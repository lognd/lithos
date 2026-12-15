// SPDX-License-Identifier: MIT-0
//! `quartzite-rt`: startup and the vector table as one `LIR@1` unit, and from stage S3 the helpers
//! (lithos 14.4 IC-OBJ; quartzite 29.5.5; decision N14-Q231).
//!
//! Licence: the code this crate generates is copied into user images, so this file is MIT-0 (lithos
//! 14.7.1, decision N14-L394): no notice, no attribution.
//!
//! How a [`StartupSpec`] is read (29.5.5, decision N14-Q239): the unit is named `startup`, context
//! `boot`, declares the one space `space <space> bits <n> stack`, every span is
//! `generated(startup)`. `vectors[0]` names the reset function, the one function defined here. It
//! calls `early` once where the spec names one (decision N14-Q241), runs each `init` step as a word
//! loop over its linker-defined extent (step `extent_align`), calls `entry` once, then idles (`wait`
//! and a jump, or the jump alone). Value and block numbering follow the canonical text (LV10), so
//! `parse_unit(print_unit(u)) == u`.

use quartzite_lir::{
    ArithOp, Block, BoundKind, BoundRow, DataKind, IcmpPred, Init, Instr, IntMode, LirData, LirFn,
    LirSpace, LirTy, LirUnit, MemClass, Op, Param, Place, SpanPos, SpanRow, Symbol, Target,
    Terminator, Value,
};

/// One `init:` step of the `runtime` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InitStep {
    /// `zero(.bss)` of a region.
    Zero {
        /// The region.
        region: Symbol,
    },
    /// `copy(.data, from: ..)` into a region.
    Copy {
        /// The region.
        region: Symbol,
    },
}

/// The idle choice of the entry's tail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Idle {
    /// `wait` in the idle loop.
    Wait,
    /// A spin loop.
    Spin,
}

/// The input of the startup generator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupSpec {
    /// Architecture profile id.
    pub arch: Symbol,
    /// The address space (`stack`).
    pub space: Symbol,
    /// The vector list after the stack pointer word; `None` is an unused slot.
    pub vectors: Vec<Option<Symbol>>,
    /// The early phase of 24.2 (reset cause, watchdog re-arm, identity): a function `() -> void` of
    /// another unit, called once before the first `init` step (decision N14-Q241). `None`: the reset
    /// function is the one of decision N14-Q239, byte for byte.
    pub early: Option<Symbol>,
    /// The park function of a failed identity read (24.2, 16.2): a `noreturn` function `() -> void`
    /// of another unit. With it, `early` is `() -> i1`; a false result calls `park` and nothing
    /// else runs. `None`: `early` is `() -> void` as above.
    pub park: Option<Symbol>,
    /// The init steps, by region.
    pub init: Vec<InitStep>,
    /// The entry function.
    pub entry: Symbol,
    /// The idle choice.
    pub idle: Idle,
}

/// What the generator reads of the architecture profile: address bits and `extent_align`.
struct ArchFacts {
    bits: u8,
    extent_align: u64,
}

/// AVR: 16-bit addresses, `extent_align` 1 (LK8); every other v0 profile (Thumb): 32 and 4.
fn arch_facts(arch: &Symbol) -> ArchFacts {
    if arch.as_str().starts_with("avr") {
        ArchFacts {
            bits: 16,
            extent_align: 1,
        }
    } else {
        ArchFacts {
            bits: 32,
            extent_align: 4,
        }
    }
}

fn int_ty(bits: u64) -> LirTy {
    match bits {
        8 => LirTy::I8,
        16 => LirTy::I16,
        _ => LirTy::I32,
    }
}

/// Builds the reset function in text order, so values number as the canonical text does.
struct FnBuilder {
    next: u32,
    blocks: Vec<Block>,
    cur: Option<(Vec<Param>, Vec<Instr>)>,
}

impl FnBuilder {
    fn new() -> Self {
        Self {
            next: 0,
            blocks: Vec::new(),
            cur: None,
        }
    }

    /// The number the next opened block gets.
    fn next_block(&self) -> u32 {
        u32::try_from(self.blocks.len()).unwrap_or(u32::MAX)
    }

    fn fresh(&mut self, ty: LirTy) -> Param {
        let p = Param {
            value: Value(self.next),
            ty,
        };
        self.next += 1;
        p
    }

    /// Open a block with parameters of the given types; returns their values.
    fn open(&mut self, params: &[LirTy]) -> Vec<Value> {
        let ps: Vec<Param> = params.iter().map(|&t| self.fresh(t)).collect();
        let vs = ps.iter().map(|p| p.value).collect();
        self.cur = Some((ps, Vec::new()));
        vs
    }

    fn def(&mut self, ty: LirTy, op: Op) -> Value {
        let p = self.fresh(ty);
        self.push(Instr {
            result: Some(p),
            op,
        });
        p.value
    }

    fn push(&mut self, i: Instr) {
        if let Some((_, is)) = self.cur.as_mut() {
            is.push(i);
        }
    }

    fn close(&mut self, term: Terminator) {
        if let Some((params, instrs)) = self.cur.take() {
            let id = self.next_block();
            self.blocks.push(Block {
                id,
                params,
                instrs,
                term,
            });
        }
    }
}

fn target(block: u32, args: Vec<Value>) -> Target {
    Target { block, args }
}

fn lk(region: &Symbol, kind: &str, end: &str) -> Symbol {
    Symbol::new(format!("__lk.{region}.{kind}.{end}").as_str())
}

/// One `init` loop: header `b<h>(ptr[, src])`, body, exit block opened on return.
fn init_loop(
    fb: &mut FnBuilder,
    bounds: &mut Vec<BoundRow>,
    func: &Symbol,
    space: &Symbol,
    facts: &ArchFacts,
    step: &InitStep,
) {
    let aty = int_ty(u64::from(facts.bits));
    let wty = int_ty(facts.extent_align * 8);
    let (region, copy) = match step {
        InitStep::Copy { region } => (region, true),
        InitStep::Zero { region } => (region, false),
    };
    let kind = if copy { "data" } else { "bss" };
    let header = fb.next_block() + 1;
    // Entry: the start pointers.
    let lo = fb.def(
        aty,
        Op::Addr {
            sym: lk(region, kind, "lo"),
            offset: 0,
        },
    );
    let mut args = vec![lo];
    if copy {
        args.push(fb.def(
            aty,
            Op::Addr {
                sym: lk(region, kind, "load"),
                offset: 0,
            },
        ));
    }
    fb.close(Terminator::Jump(target(header, args.clone())));
    // Header.
    let ps = fb.open(&vec![aty; args.len()]);
    let hi = fb.def(
        aty,
        Op::Addr {
            sym: lk(region, kind, "hi"),
            offset: 0,
        },
    );
    let c = fb.def(
        LirTy::I1,
        Op::Icmp {
            pred: IcmpPred::Ult,
            a: ps[0],
            b: hi,
        },
    );
    fb.close(Terminator::Br {
        cond: c,
        then: target(header + 1, Vec::new()),
        otherwise: target(header + 2, Vec::new()),
    });
    bounds.push(BoundRow {
        func: func.clone(),
        block: header,
        bound: BoundKind::Extent {
            region: region.clone(),
            kind: if copy { DataKind::Data } else { DataKind::Bss },
            step: facts.extent_align,
        },
    });
    // Body.
    fb.open(&[]);
    let word = if copy {
        fb.def(
            wty,
            Op::Load {
                space: space.clone(),
                class: MemClass::Plain,
                addr: ps[1],
            },
        )
    } else {
        fb.def(wty, Op::Iconst(0))
    };
    fb.push(Instr {
        result: None,
        op: Op::Store {
            space: space.clone(),
            class: MemClass::Plain,
            addr: ps[0],
            value: word,
        },
    });
    let n = fb.def(aty, Op::Iconst(i128::from(facts.extent_align)));
    let next: Vec<Value> = ps
        .iter()
        .map(|&p| {
            fb.def(
                aty,
                Op::Arith {
                    op: ArithOp::Add,
                    mode: IntMode::Wrap,
                    a: p,
                    b: n,
                    site: None,
                },
            )
        })
        .collect();
    fb.close(Terminator::Jump(target(header, next)));
    // Exit.
    fb.open(&[]);
}

/// `call @<callee>()` of a function `() -> void`.
fn call_void(callee: &Symbol) -> Instr {
    Instr {
        result: None,
        op: Op::Call {
            callee: callee.clone(),
            args: Vec::new(),
        },
    }
}

/// The call of the early phase in `b0`. With a park function, the result of `early` is read, the
/// park block follows `b0` (the Thumb conditional branch reaches 256 bytes) and the code goes on in
/// block 2; the park block's jump to the idle loop is patched by the caller. Returns whether that
/// was done.
fn open_early(fb: &mut FnBuilder, spec: &StartupSpec) -> Option<Value> {
    let early = spec.early.as_ref()?;
    let Some(park) = &spec.park else {
        fb.push(call_void(early));
        return None;
    };
    let ok = fb.def(
        LirTy::I1,
        Op::Call {
            callee: early.clone(),
            args: Vec::new(),
        },
    );
    fb.close(Terminator::Br {
        cond: ok,
        then: target(2, Vec::new()),
        otherwise: target(1, Vec::new()),
    });
    fb.open(&[]);
    fb.push(call_void(park));
    fb.close(Terminator::Jump(target(0, Vec::new())));
    fb.open(&[]);
    Some(ok)
}

/// The startup unit: plain `LIR@1`, passes `verify_all` like any unit.
///
/// # Panics
/// When `spec.vectors` is empty or its first slot is `None`: the reset slot names the reset
/// function (29.5.5), so such a spec is a defect of the caller.
#[must_use]
pub fn startup_unit(spec: &StartupSpec) -> LirUnit {
    let facts = arch_facts(&spec.arch);
    let reset = spec
        .vectors
        .first()
        .cloned()
        .flatten()
        .expect("StartupSpec: the reset slot (vectors[0]) names the reset function");

    let mut fb = FnBuilder::new();
    let mut bounds = Vec::new();
    fb.open(&[]);
    let early_br = open_early(&mut fb, spec);
    for step in &spec.init {
        init_loop(&mut fb, &mut bounds, &reset, &spec.space, &facts, step);
    }
    fb.push(call_void(&spec.entry));
    let idle = fb.next_block() + 1;
    fb.close(Terminator::Jump(target(idle, Vec::new())));
    fb.open(&[]);
    if spec.idle == Idle::Wait {
        fb.push(Instr {
            result: None,
            op: Op::Wait,
        });
    }
    fb.close(Terminator::Jump(target(idle, Vec::new())));
    bounds.push(BoundRow {
        func: reset.clone(),
        block: idle,
        bound: BoundKind::Unbounded,
    });

    let mut blocks = fb.blocks;
    if early_br.is_some() {
        // The call of `park` is the last of its path: the idle loop has no call.
        blocks[1].term = Terminator::Jump(target(idle, Vec::new()));
    }
    let spans = blocks
        .iter()
        .flat_map(|b| {
            let lines = u32::try_from(b.instrs.len() + 1).unwrap_or(u32::MAX);
            let block = b.id;
            let func = reset.clone();
            (0..lines).map(move |line| SpanRow {
                func: func.clone(),
                at: quartzite_lir::BlockLine { block, line },
                pos: SpanPos::Generated(Symbol::new("startup")),
            })
        })
        .collect();

    let mut init = vec![Init::Addr {
        sym: Symbol::new("__lk.stack.hi"),
        offset: 0,
    }];
    let zero_word = vec![0_u8; usize::from(facts.bits / 8)];
    init.extend(spec.vectors.iter().map(|v| match v {
        Some(h) => Init::Addr {
            sym: h.clone(),
            offset: 0,
        },
        None => Init::Bytes(zero_word.clone()),
    }));

    LirUnit {
        name: Symbol::new("startup"),
        context: Symbol::new("boot"),
        spaces: vec![LirSpace {
            name: spec.space.clone(),
            bits: facts.bits,
            stack: true,
        }],
        data: vec![LirData {
            sym: Symbol::new("vectors"),
            space: spec.space.clone(),
            kind: DataKind::Rodata,
            place: Place::Default,
            vectors: true,
            align: u64::from(facts.bits / 8),
            init,
        }],
        fns: vec![LirFn {
            sym: reset,
            params: Vec::new(),
            result: None,
            noreturn: true,
            place: None,
            slots: Vec::new(),
            blocks,
        }],
        bounds,
        ranges: Vec::new(),
        windows: Vec::new(),
        spans,
    }
}
