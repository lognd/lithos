//! A `Latest<T>` view of a `shared` object in a task body (quartzite 12.5, 21.1; decision
//! N14-L454): `let <v> = <latest>.get() orelse return;`. An object no wider than the
//! architecture's `atomic_width` is one aligned item, so its `get` is one volatile-class load of
//! it: no lock, no masked region, and the access is neither invented, removed nor fused. The
//! object always holds its initial value, so `orelse return` is never taken and is removed.

use quartzite_front::Rich;
use quartzite_lir::{LirTy, MemClass, Op, SpanPos, Symbol, UnaryOp};

use super::{Env, FnBuilder, int_ty, unsupported};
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
}

impl FnBuilder<'_> {
    /// `let <name> = <latest>.get() ..;`: the object's bytes as one `i32`, held for the body.
    pub(super) fn latest_get(
        &mut self,
        name: &Symbol,
        value: &Rich,
        env: &Env<'_>,
        task: &str,
        at: &SpanPos,
    ) -> Result<(), MidFailure> {
        let refuse = |why: String| unsupported(format!("task `{task}`: `{name}`: {why}"));
        let Rich::Get { param } = value else {
            return Err(refuse("not a `get` of a `Latest` view".to_owned()));
        };
        let l = env
            .latests
            .iter()
            .find(|l| l.param == *param)
            .ok_or_else(|| refuse(format!("parameter {param} is bound to no `shared` object")))?;
        let ty = int_ty(u8::try_from(l.bytes * 8).unwrap_or(0)).ok_or_else(|| {
            refuse(format!(
                "`{}` is {} bytes, not 1, 2 or 4",
                l.object, l.bytes
            ))
        })?;
        let addr_ty = self.addr_ty;
        let addr = self.def(
            addr_ty,
            Op::Addr {
                sym: l.sym.clone(),
                offset: 0,
            },
            at,
        );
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
        self.latest.push((name.clone(), v));
        Ok(())
    }
}
