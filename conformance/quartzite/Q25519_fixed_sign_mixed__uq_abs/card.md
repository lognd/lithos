### Q25519 fixed_sign_mixed
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: `abs` of a `uq` is `Q25519 fixed_sign_mixed` (the call is the identity); `abs` of an `sq` is `[0..=max(abs(lo), abs(hi))]` with `sq` origin. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u16, 11>) -> fixed<u16, 11> { abs(a) }
```
Expected: `Q25519 fixed_sign_mixed` at `src/main.qz:1:45`.

Fix (`accept/`): delete the call on a `uq`; on an `sq`, `abs(a)` stores into an `i32` slot of the same scale.
