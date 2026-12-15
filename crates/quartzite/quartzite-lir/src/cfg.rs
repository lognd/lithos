//! Control-flow facts of one function, shared by the verifier and the interpreter: successors,
//! reachability, dominators and back edges.

use std::collections::HashMap;

use crate::unit::{LirFn, Op, Terminator, Value};

/// The control-flow graph of one function, over block indices (position in `LirFn::blocks`).
pub(crate) struct Cfg {
    /// Block number to index.
    pub index: HashMap<u32, usize>,
    /// Successor indices; a target naming no block is left out.
    pub succ: Vec<Vec<usize>>,
    /// Predecessor indices.
    pub pred: Vec<Vec<usize>>,
    /// Reachable from the entry block.
    pub reachable: Vec<bool>,
    /// `dom[b][d]`: `d` dominates `b` (reachable blocks only).
    dom: Vec<Vec<bool>>,
}

impl Cfg {
    pub fn new(f: &LirFn) -> Cfg {
        let n = f.blocks.len();
        let index: HashMap<u32, usize> = f
            .blocks
            .iter()
            .enumerate()
            .map(|(i, b)| (b.id, i))
            .collect();
        let mut succ = vec![Vec::new(); n];
        let mut pred = vec![Vec::new(); n];
        for (i, b) in f.blocks.iter().enumerate() {
            for t in term_targets(&b.term) {
                if let Some(&j) = index.get(&t)
                    && !succ[i].contains(&j)
                {
                    succ[i].push(j);
                    pred[j].push(i);
                }
            }
        }
        let mut reachable = vec![false; n];
        if n > 0 {
            let mut stack = vec![0usize];
            reachable[0] = true;
            while let Some(b) = stack.pop() {
                for &s in &succ[b] {
                    if !reachable[s] {
                        reachable[s] = true;
                        stack.push(s);
                    }
                }
            }
        }
        // Iterative dominator sets; small functions, so the simple algorithm.
        let mut dom: Vec<Vec<bool>> = (0..n)
            .map(|b| {
                if b == 0 {
                    (0..n).map(|d| d == 0).collect()
                } else {
                    reachable.clone()
                }
            })
            .collect();
        let mut changed = true;
        while changed {
            changed = false;
            for b in 1..n {
                if !reachable[b] {
                    continue;
                }
                let mut new: Vec<bool> = reachable.clone();
                for &p in pred[b].iter().filter(|p| reachable[**p]) {
                    for d in 0..n {
                        new[d] = new[d] && dom[p][d];
                    }
                }
                new[b] = true;
                if new != dom[b] {
                    dom[b] = new;
                    changed = true;
                }
            }
        }
        Cfg {
            index,
            succ,
            pred,
            reachable,
            dom,
        }
    }

    /// `d` dominates `b` (both reachable).
    pub fn dominates(&self, d: usize, b: usize) -> bool {
        self.reachable[b] && self.reachable[d] && self.dom[b][d]
    }

    /// The edge `from -> to` is a back edge: `to` dominates `from`.
    pub fn is_back_edge(&self, from: usize, to: usize) -> bool {
        self.dominates(to, from)
    }

    /// Loop headers: the targets of back edges, in block order.
    pub fn headers(&self) -> Vec<usize> {
        (0..self.succ.len())
            .filter(|&h| self.pred[h].iter().any(|&p| self.is_back_edge(p, h)))
            .collect()
    }

    /// Reducible: the reachable graph without its back edges is acyclic.
    pub fn reducible(&self) -> bool {
        let n = self.succ.len();
        // 0 unvisited, 1 on the stack, 2 done.
        let mut state = vec![0u8; n];
        for start in (0..n).filter(|b| self.reachable[*b]) {
            if state[start] != 0 {
                continue;
            }
            let mut stack = vec![(start, 0usize)];
            state[start] = 1;
            while let Some(&mut (b, ref mut k)) = stack.last_mut() {
                let forward: Vec<usize> = self.succ[b]
                    .iter()
                    .copied()
                    .filter(|&s| !self.is_back_edge(b, s))
                    .collect();
                if *k < forward.len() {
                    let s = forward[*k];
                    *k += 1;
                    match state[s] {
                        0 => {
                            state[s] = 1;
                            stack.push((s, 0));
                        }
                        1 => return false,
                        _ => {}
                    }
                } else {
                    state[b] = 2;
                    stack.pop();
                }
            }
        }
        true
    }

    /// Blocks reachable from the successors of `b` (`b` itself when it lies on a cycle).
    pub fn reachable_after(&self, b: usize) -> Vec<bool> {
        let mut seen = vec![false; self.succ.len()];
        let mut stack: Vec<usize> = self.succ[b].clone();
        while let Some(x) = stack.pop() {
            if !seen[x] {
                seen[x] = true;
                stack.extend(self.succ[x].iter().copied());
            }
        }
        seen
    }
}

/// Block numbers a terminator branches to.
pub(crate) fn term_targets(t: &Terminator) -> Vec<u32> {
    match t {
        Terminator::Jump(t) => vec![t.block],
        Terminator::Br {
            then, otherwise, ..
        } => vec![then.block, otherwise.block],
        Terminator::Ret(_) | Terminator::Trap(_) => Vec::new(),
    }
}

/// How an operation uses one operand (LV12, LV15).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    /// The address of a `load` or `store`.
    Address,
    /// An operand of `add` or `sub`.
    AddSub,
    /// An arm (not the condition) of `select`.
    SelectArm,
    /// The stored value of a `store`.
    Stored,
    /// An argument of a call.
    CallArg,
    /// The operand of `mask_restore`.
    MaskRestore,
    /// Any other use.
    Other,
}

/// The operands of an operation, in text order, with their roles.
pub(crate) fn op_uses(op: &Op) -> Vec<(Value, Role)> {
    use crate::unit::ArithOp;
    match op {
        Op::Iconst(_)
        | Op::Fconst(_)
        | Op::Addr { .. }
        | Op::SlotAddr(_)
        | Op::MaskRaise(_)
        | Op::Wait
        | Op::Barrier => Vec::new(),
        Op::Arith { op, a, b, .. } => {
            let r = if matches!(op, ArithOp::Add | ArithOp::Sub) {
                Role::AddSub
            } else {
                Role::Other
            };
            vec![(*a, r), (*b, r)]
        }
        Op::Div { a, b, .. }
        | Op::Bits { a, b, .. }
        | Op::Icmp { a, b, .. }
        | Op::Fcmp { a, b, .. }
        | Op::Float { a, b, .. } => vec![(*a, Role::Other), (*b, Role::Other)],
        Op::Unary { a, .. } | Op::SpSet(a) => vec![(*a, Role::Other)],
        Op::Select { cond, a, b } => vec![
            (*cond, Role::Other),
            (*a, Role::SelectArm),
            (*b, Role::SelectArm),
        ],
        Op::Load { addr, .. } => vec![(*addr, Role::Address)],
        Op::Store { addr, value, .. } => vec![(*addr, Role::Address), (*value, Role::Stored)],
        Op::Call { args, .. } => args.iter().map(|a| (*a, Role::CallArg)).collect(),
        Op::CallSet { callee, args, .. } => std::iter::once((*callee, Role::Other))
            .chain(args.iter().map(|a| (*a, Role::CallArg)))
            .collect(),
        Op::MaskRestore(v) => vec![(*v, Role::MaskRestore)],
    }
}

/// Whether an operation produces a result: every operation but `store`, `mask_restore`, `wait`,
/// `sp_set`, `barrier`; `None` for calls, whose result follows the callee.
pub(crate) fn op_has_result(op: &Op) -> Option<bool> {
    match op {
        Op::Store { .. } | Op::MaskRestore(_) | Op::Wait | Op::SpSet(_) | Op::Barrier => {
            Some(false)
        }
        Op::Call { .. } | Op::CallSet { .. } => None,
        _ => Some(true),
    }
}

/// The values an operation reads, in text order.
pub fn operands(op: &Op) -> Vec<Value> {
    op_uses(op).into_iter().map(|(v, _)| v).collect()
}

/// The values a terminator reads: the condition and the block arguments, in text order.
pub fn terminator_operands(t: &Terminator) -> Vec<Value> {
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
