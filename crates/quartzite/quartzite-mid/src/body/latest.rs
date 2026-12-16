//! A `Latest<T>` view of a `shared` object in a task body (quartzite 12.5, 21.1; decision
//! N14-L454): `let <v> = <latest>.get() orelse return;`. An object no wider than the
//! architecture's `atomic_width` is one aligned item, so its `get` is one volatile-class load of
//! it: no lock, no masked region, and the access is neither invented, removed nor fused. The
//! object always holds its initial value, so `orelse return` is never taken and is removed.

use quartzite_lir::{LirTy, MemClass, Op, SpanPos, Symbol, UnaryOp};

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
        let ty = int_ty(u8::try_from(l.bytes * 8).unwrap_or(0)).ok_or_else(|| {
            let why = format!("`{}` is {} bytes, not 1, 2 or 4", l.object, l.bytes);
            unsupported(format!("the view `{name}`: {why}"))
        })?;
        let addr_ty = self.addr_ty;
        let sym = l.sym.clone();
        let addr = self.def(addr_ty, Op::Addr { sym, offset: 0 }, at);
        let space = self.space.clone();
        let class = MemClass::Volatile;
        let mut v = self.def(ty, Op::Load { space, class, addr }, at);
        if ty != LirTy::I32 {
            let op = Op::Unary {
                op: UnaryOp::Zext,
                a: v,
                site: None,
            };
            v = self.def(LirTy::I32, op, at);
        }
        self.latest.push((name.clone(), v, l.param));
        Ok(())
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
        let addr_ty = self.addr_ty;
        let sym = l.sym.clone();
        let addr = self.def(addr_ty, Op::Addr { sym, offset: 0 }, at);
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
