### Q25519 fixed_sign_mixed
Status: current. Pending: written before the check is built (decision N14-L773); the refuse/ source stays red until the checker emits this code.

Rule: unary minus of an unsigned fixed is `Q25519 fixed_sign_mixed`; write `.to` a signed fixed first. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u16, frac: 11>) -> fixed<i32, frac: 11> { -a }
```
Expected: `Q25519 fixed_sign_mixed` at `src/main.qz:1:57`.

Fix (`accept/`): cross with `.to(fixed<i32, frac: 11>)` before negating.
