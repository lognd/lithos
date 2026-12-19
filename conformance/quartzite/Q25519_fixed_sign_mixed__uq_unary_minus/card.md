### Q25519 fixed_sign_mixed
Status: current. Pending: written before the check is built (decision N14-L773); the refuse/ source stays red until the checker emits this code.

Rule: unary minus of a `uq` is `Q25519 fixed_sign_mixed`; write `.to(sq)` first. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u16, 11>) -> fixed<i32, 11> { -a }
```
Expected: `Q25519 fixed_sign_mixed` at `src/main.qz:1:45`.

Fix (`accept/`): cross with `.to(fixed<i32, 11>)` before negating.
