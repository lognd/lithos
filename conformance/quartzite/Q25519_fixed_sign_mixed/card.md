### Q25519 fixed_sign_mixed
Status: current. Pending: written before the check is built (decision N14-L762, N14-L773); the refuse/ source stays red until the checker emits this code.

Rule: a signed fixed with an unsigned fixed in one operation is a sign kind change; `.to(T)` is the crossing. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, frac: 11>, b: fixed<u16, frac: 11>) -> fixed<i32, frac: 11> { a + b }
```
Expected: `Q25519 fixed_sign_mixed` at `src/main.qz:1:82`.

Fix (`accept/`): cross with `.to(fixed<i32, frac: 11>)`.
