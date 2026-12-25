### Q25519 fixed_sign_mixed
Status: current. Pending: written before the check is built (decision N14-L772); the refuse/ source stays red until the checker emits this code.

Rule: `abs` of a signed fixed has the interval `0..=32768` but keeps signed fixed origin; stored into an unsigned fixed without `.to` it is `Q25519 fixed_sign_mixed`. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, frac: 11>) -> fixed<u16, frac: 11> { abs(a) }
```
Expected: `Q25519 fixed_sign_mixed` at `src/main.qz:1:57`.

Fix (`accept/`): write `.to(fixed<u16, frac: 11>)` on the `abs`.
