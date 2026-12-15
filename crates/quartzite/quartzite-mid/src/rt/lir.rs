//! A function builder for the generated units. Blocks are allocated in any order and filled in any
//! order; [`Func::finish`] numbers blocks and values in text order (29.5.7 Canonical text items 1, 2),
//! so `parse_unit(print_unit(u)) == u`.

use std::collections::BTreeMap;

use quartzite_lir::{
    Block, BlockLine, BoundKind, BoundRow, Instr, LirFn, LirTy, Op, Param, SpanPos, SpanRow,
    Symbol, Target, Terminator, Value,
};

struct Blk {
    params: Vec<Param>,
    instrs: Vec<Instr>,
    term: Option<Terminator>,
}

/// One function under construction.
pub(crate) struct Func {
    sym: Symbol,
    noreturn: bool,
    result: Option<LirTy>,
    blocks: BTreeMap<u32, Blk>,
    bounds: Vec<(u32, BoundKind)>,
    next_block: u32,
    next_value: u32,
    cur: u32,
}

/// A finished function with its `bound` and `span` rows.
pub(crate) struct Built {
    pub(crate) func: LirFn,
    pub(crate) bounds: Vec<BoundRow>,
    pub(crate) spans: Vec<SpanRow>,
}

impl Func {
    /// A function `() -> void`, with `b0` open.
    pub(crate) fn new(sym: Symbol, noreturn: bool) -> Func {
        let mut f = Func {
            sym,
            noreturn,
            result: None,
            blocks: BTreeMap::new(),
            bounds: Vec::new(),
            next_block: 0,
            next_value: 0,
            cur: 0,
        };
        f.block(&[]);
        f
    }

    /// The function returns a value of `ty` (`() -> ty`).
    pub(crate) fn returning(mut self, ty: LirTy) -> Func {
        self.result = Some(ty);
        self
    }

    fn fresh(&mut self, ty: LirTy) -> Param {
        let p = Param {
            value: Value(self.next_value),
            ty,
        };
        self.next_value += 1;
        p
    }

    /// Allocate a block with parameters of the given types; returns its id and their values.
    pub(crate) fn block(&mut self, params: &[LirTy]) -> (u32, Vec<Value>) {
        let ps: Vec<Param> = params.iter().map(|&t| self.fresh(t)).collect();
        let vs = ps.iter().map(|p| p.value).collect();
        let id = self.next_block;
        self.next_block += 1;
        self.blocks.insert(
            id,
            Blk {
                params: ps,
                instrs: Vec::new(),
                term: None,
            },
        );
        (id, vs)
    }

    /// Continue in block `b`.
    pub(crate) fn switch(&mut self, b: u32) {
        self.cur = b;
    }

    fn cur(&mut self) -> &mut Blk {
        self.blocks
            .get_mut(&self.cur)
            .expect("the current block is allocated")
    }

    /// An operation with a result.
    pub(crate) fn def(&mut self, ty: LirTy, op: Op) -> Value {
        let p = self.fresh(ty);
        self.cur().instrs.push(Instr {
            result: Some(p),
            op,
        });
        p.value
    }

    /// An operation without a result.
    pub(crate) fn emit(&mut self, op: Op) {
        self.cur().instrs.push(Instr { result: None, op });
    }

    /// `iconst n` of type `ty`.
    pub(crate) fn konst(&mut self, ty: LirTy, n: u64) -> Value {
        self.def(ty, Op::Iconst(i128::from(n)))
    }

    /// End the current block.
    pub(crate) fn term(&mut self, t: Terminator) {
        self.cur().term = Some(t);
    }

    /// `jump b<k>(args)`.
    pub(crate) fn jump(&mut self, block: u32, args: Vec<Value>) {
        self.term(Terminator::Jump(Target { block, args }));
    }

    /// `br c, b<t>(), b<e>()`.
    pub(crate) fn br(&mut self, cond: Value, then: u32, otherwise: u32) {
        self.term(Terminator::Br {
            cond,
            then: Target {
                block: then,
                args: Vec::new(),
            },
            otherwise: Target {
                block: otherwise,
                args: Vec::new(),
            },
        });
    }

    /// A `bound` row on the loop header `b`.
    pub(crate) fn bound(&mut self, b: u32, kind: BoundKind) {
        self.bounds.push((b, kind));
    }

    /// Number blocks and values in text order; every instruction and terminator gets a
    /// `generated(<service>)` span row.
    ///
    /// # Panics
    /// When a block was left without a terminator: a defect of the generator.
    #[allow(clippy::too_many_lines)] // one renumbering pass
    pub(crate) fn finish(self, service: &str) -> Built {
        let order: BTreeMap<u32, u32> = self
            .blocks
            .keys()
            .enumerate()
            .map(|(i, &k)| (k, u32::try_from(i).expect("block count fits u32")))
            .collect();
        let mut vals: BTreeMap<u32, u32> = BTreeMap::new();
        let mut n = 0u32;
        let mut number = |v: Value, vals: &mut BTreeMap<u32, u32>| {
            vals.insert(v.0, n);
            n += 1;
        };
        for b in self.blocks.values() {
            for p in &b.params {
                number(p.value, &mut vals);
            }
            for i in &b.instrs {
                if let Some(r) = i.result {
                    number(r.value, &mut vals);
                }
            }
        }
        let v = |x: Value| Value(vals[&x.0]);
        let tgt = |t: &Target| Target {
            block: order[&t.block],
            args: t.args.iter().map(|&a| v(a)).collect(),
        };
        let mut blocks = Vec::new();
        let mut spans = Vec::new();
        let service = Symbol::new(service);
        for (k, b) in self.blocks {
            let id = order[&k];
            let term = match b.term.expect("every generated block is terminated") {
                Terminator::Jump(t) => Terminator::Jump(tgt(&t)),
                Terminator::Br {
                    cond,
                    then,
                    otherwise,
                } => Terminator::Br {
                    cond: v(cond),
                    then: tgt(&then),
                    otherwise: tgt(&otherwise),
                },
                Terminator::Ret(r) => Terminator::Ret(r.map(v)),
                Terminator::Trap(s) => Terminator::Trap(s),
            };
            let instrs: Vec<Instr> = b
                .instrs
                .into_iter()
                .map(|i| Instr {
                    result: i.result.map(|p| Param {
                        value: v(p.value),
                        ty: p.ty,
                    }),
                    op: map_op(i.op, &v),
                })
                .collect();
            let lines = u32::try_from(instrs.len() + 1).expect("line count fits u32");
            for line in 0..lines {
                spans.push(SpanRow {
                    func: self.sym.clone(),
                    at: BlockLine { block: id, line },
                    pos: SpanPos::Generated(service.clone()),
                });
            }
            blocks.push(Block {
                id,
                params: b
                    .params
                    .iter()
                    .map(|p| Param {
                        value: v(p.value),
                        ty: p.ty,
                    })
                    .collect(),
                instrs,
                term,
            });
        }
        let mut bounds: Vec<BoundRow> = self
            .bounds
            .into_iter()
            .map(|(b, bound)| BoundRow {
                func: self.sym.clone(),
                block: order[&b],
                bound,
            })
            .collect();
        bounds.sort_by_key(|b| b.block);
        Built {
            func: LirFn {
                sym: self.sym,
                params: Vec::new(),
                result: self.result,
                noreturn: self.noreturn,
                place: None,
                slots: Vec::new(),
                blocks,
            },
            bounds,
            spans,
        }
    }
}

/// Rename every value operand of `op`.
fn map_op(op: Op, v: &impl Fn(Value) -> Value) -> Op {
    match op {
        Op::Arith {
            op,
            mode,
            a,
            b,
            site,
        } => Op::Arith {
            op,
            mode,
            a: v(a),
            b: v(b),
            site,
        },
        Op::Div { op, a, b, site } => Op::Div {
            op,
            a: v(a),
            b: v(b),
            site,
        },
        Op::Bits { op, a, b } => Op::Bits {
            op,
            a: v(a),
            b: v(b),
        },
        Op::Icmp { pred, a, b } => Op::Icmp {
            pred,
            a: v(a),
            b: v(b),
        },
        Op::Fcmp { pred, a, b } => Op::Fcmp {
            pred,
            a: v(a),
            b: v(b),
        },
        Op::Float { op, a, b } => Op::Float {
            op,
            a: v(a),
            b: v(b),
        },
        Op::Unary { op, a, site } => Op::Unary { op, a: v(a), site },
        Op::Select { cond, a, b } => Op::Select {
            cond: v(cond),
            a: v(a),
            b: v(b),
        },
        Op::Load { space, class, addr } => Op::Load {
            space,
            class,
            addr: v(addr),
        },
        Op::Store {
            space,
            class,
            addr,
            value,
        } => Op::Store {
            space,
            class,
            addr: v(addr),
            value: v(value),
        },
        Op::Call { callee, args } => Op::Call {
            callee,
            args: args.into_iter().map(v).collect(),
        },
        Op::CallSet {
            targets,
            callee,
            args,
            miss,
        } => Op::CallSet {
            targets,
            callee: v(callee),
            args: args.into_iter().map(v).collect(),
            miss,
        },
        Op::MaskRestore(x) => Op::MaskRestore(v(x)),
        Op::SpSet(x) => Op::SpSet(v(x)),
        other @ (Op::Iconst(_)
        | Op::Fconst(_)
        | Op::Addr { .. }
        | Op::SlotAddr(_)
        | Op::MaskRaise(_)
        | Op::Wait
        | Op::Barrier) => other,
    }
}
