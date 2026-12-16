//! A `Latest<T>` view of a `shared` object in a task body (quartzite 12.5, 21.1; decision
//! N14-L454): `let <v> = <latest>.get() orelse return;`. An object no wider than the
//! architecture's `atomic_width` is one aligned item, so its `get` is one volatile-class load of
//! it: no lock, no masked region, and the access is neither invented, removed nor fused. The
//! object always holds its initial value, so `orelse return` is never taken and is removed.

use quartzite_lir::{LirTy, MemClass, Op, SpanPos, Symbol, UnaryOp, Value};

use super::{Env, FieldBind, FnBuilder, int_ty, unsupported};
use crate::types::MidFailure;

/// What a `Latest<T>` parameter is bound to (IC-QZ bump N14-L454, additive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LatestBind {
    /// The parameter's index in the task.
    pub param: u32,
    /// The shared object's name in the source, for a message.
    pub object: Symbol,
    /// The item of the unit `rt.shared`, `@rt.shared.<name>`.
    pub sym: Symbol,
    /// The size of the object in bytes: 1, 2 or 4.
    pub bytes: u64,
    /// The number fields of the object's `layout`, with their offsets (IC-QZ bump N14-L460,
    /// additive); empty for an object that is no `layout`.
    pub fields: Vec<FieldBind>,
    /// A context more urgent than the task that holds this binding names the object too (IC-QZ
    /// bump N14-L467, additive): between two accesses of a `lock` body it may run.
    pub preempted: bool,
}

/// The binding of the `Latest` parameter `param`, or the refusal that names the let.
pub(super) fn find<'a>(
    env: &Env<'a>,
    param: u32,
    task: &str,
    name: &Symbol,
) -> Result<&'a LatestBind, MidFailure> {
    let hit = env.latest_binds.iter().find(|l| l.param == param);
    hit.ok_or_else(|| {
        let why = format!("parameter {param} is bound to no `shared` object");
        unsupported(format!("task `{task}`: `{name}`: {why}"))
    })
}

impl FnBuilder<'_> {
    /// `let <name> = <latest>.get() ..;`: the object's bytes as one `i32`, held for the body.
    pub(super) fn latest_get(
        &mut self,
        name: &Symbol,
        l: &LatestBind,
        at: &SpanPos,
    ) -> Result<(), MidFailure> {
        let what = format!("the view `{name}`");
        let v = self.load_object(l, &what, Some(UnaryOp::Zext), at)?;
        self.latest.push((name.clone(), v, l.param));
        Ok(())
    }

    /// The address of the object of `l`.
    fn object_addr(&mut self, l: &LatestBind, at: &SpanPos) -> Value {
        let addr_ty = self.addr_ty;
        let sym = l.sym.clone();
        self.def(addr_ty, Op::Addr { sym, offset: 0 }, at)
    }

    /// One volatile-class load of the whole object of `l`, widened to an `i32` by `ext` (none:
    /// left as loaded). `what` names the access in a refusal.
    fn load_object(
        &mut self,
        l: &LatestBind,
        what: &str,
        ext: Option<UnaryOp>,
        at: &SpanPos,
    ) -> Result<Value, MidFailure> {
        let ty = int_ty(u8::try_from(l.bytes * 8).unwrap_or(0)).ok_or_else(|| {
            let why = format!("`{}` is {} bytes, not 1, 2 or 4", l.object, l.bytes);
            unsupported(format!("{what}: {why}"))
        })?;
        let addr = self.object_addr(l, at);
        let space = self.space.clone();
        let class = MemClass::Volatile;
        let v = self.def(ty, Op::Load { space, class, addr }, at);
        let Some(op) = ext.filter(|_| ty != LirTy::I32) else {
            return Ok(v);
        };
        let widen = Op::Unary {
            op,
            a: v,
            site: None,
        };
        Ok(self.def(LirTy::I32, widen, at))
    }
}

impl FnBuilder<'_> {
    /// `<shared>.write(e);`: one volatile-class store of the object's bytes (21.1, N14-L466). The
    /// lock of the general form is elided: the object is no wider than `atomic_width`, so the
    /// store is one single-copy-atomic access on the one core, with compiler-barrier semantics.
    pub(super) fn shared_write(
        &mut self,
        l: &LatestBind,
        value: &crate::body::Expr,
        env: &Env<'_>,
        at: &SpanPos,
    ) -> Result<(), MidFailure> {
        let ty = int_ty(u8::try_from(l.bytes * 8).unwrap_or(0)).ok_or_else(|| {
            let why = format!("`{}` is {} bytes, not 1, 2 or 4", l.object, l.bytes);
            unsupported(format!("the write to `{}`: {why}", l.object))
        })?;
        let mut v = self.expr(value, env, at)?;
        if ty != LirTy::I32 {
            let op = Op::Unary {
                op: UnaryOp::Trunc,
                a: v,
                site: None,
            };
            v = self.def(ty, op, at);
        }
        let addr = self.object_addr(l, at);
        let space = self.space.clone();
        let class = MemClass::Volatile;
        self.effect(
            Op::Store {
                space,
                class,
                addr,
                value: v,
            },
            at,
        );
        Ok(())
    }
}

/// The accesses of the `shared` parameter `param` that a body makes: each `Expr::Shared` read
/// and each `SharedWrite` store (21.1, N14-L467).
fn accesses(body: &[crate::body::Stmt]) -> usize {
    use crate::body::Stmt;
    body.iter()
        .map(|s| match s {
            Stmt::SharedWrite { value, .. } => 1 + reads(value),
            Stmt::Assign { value, .. } | Stmt::Let { value, .. } | Stmt::PinSet { value, .. } => {
                reads(value)
            }
            Stmt::If {
                cond, then, els, ..
            } => reads(cond) + accesses(then) + accesses(els),
            Stmt::Lock { body, .. } => accesses(body),
            _ => 0,
        })
        .sum()
}

/// The `Expr::Shared` reads in an expression.
fn reads(e: &crate::body::Expr) -> usize {
    use crate::body::Expr;
    match e {
        Expr::Shared { .. } => 1,
        Expr::Not(a) | Expr::Neg(a) | Expr::Kernel(_, a) => reads(a),
        Expr::Conv { value, .. } => reads(value),
        Expr::Bin(_, a, b) | Expr::Cmp(_, a, b) | Expr::Rem(a, b) => reads(a) + reads(b),
        Expr::Div { num, den, .. } => reads(num) + reads(den),
        Expr::Bool(_) | Expr::State(_) | Expr::Const(_) | Expr::Local(_) => 0,
    }
}

impl FnBuilder<'_> {
    /// `lock <shared> { .. }` (21.1, N14-L467): the object's lock is elided when the body makes no
    /// more than one access (one load or one store is single-copy atomic, no region needed), or
    /// when no context more urgent than this one names the object, so nothing runs between the
    /// accesses of the one core (the ceiling of the object is the level of this context, so the
    /// raise masks nothing: 21.1 Masked region). Else the raise to the ceiling is needed, which is
    /// not built.
    pub(super) fn lock_check(
        l: &LatestBind,
        body: &[crate::body::Stmt],
        task: &str,
    ) -> Result<(), MidFailure> {
        if l.preempted && accesses(body) > 1 {
            return Err(unsupported(format!(
                "task `{task}`: `lock` of `{}` with more than one access while a more urgent \
                 context names it: the raise to its ceiling (the `masking` of the architecture) \
                 is not built",
                l.object
            )));
        }
        Ok(())
    }

    /// `<shared>` read inside its `lock`: one volatile-class load of the whole object, widened to
    /// an `i32` (sign-extended for a signed type); a `bool` stays an `i8`.
    pub(super) fn shared_read(
        &mut self,
        env: &Env<'_>,
        param: u32,
        ty: crate::body::Ty,
        at: &SpanPos,
    ) -> Result<Value, MidFailure> {
        let l = find(env, param, env.unit.as_str(), &Symbol::new("read"))?;
        let ext = match ty {
            crate::body::Ty::Num(n) if n.lo < 0 => Some(UnaryOp::Sext),
            crate::body::Ty::Num(_) => Some(UnaryOp::Zext),
            crate::body::Ty::Bool => None,
        };
        let what = format!("the read of `{}`", l.object);
        self.load_object(l, &what, ext, at)
    }
}
