### Q25519 fixed_sign_mixed
Status: current. Pending: written before the check is built (decision N14-L762, N14-L773); the refuse/ source stays red until the checker emits this code.

Rule: an `sq` with a `uq` in one operation is a sign kind change; `.to(T)` is the crossing. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, 11>, b: fixed<u16, 11>) -> fixed<i32, 11> { a + b }
```
Expected: `Q25519 fixed_sign_mixed` at `src/main.qz:1:64`.

Fix (`accept/`): cross with `.to(fixed<i32, 11>)`.
