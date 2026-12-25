### Q25519 fixed_sign_mixed
Status: current. Pending: written before the check is built (decision N14-L773); the refuse/ source stays red until the checker emits this code.

Rule: `abs` of an unsigned-origin value, named or an intermediate, is `Q25519 fixed_sign_mixed` even though `abs(a - b)` would be exact: `a - b` keeps the unsigned fixed origin. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u8, frac: 4>, b: fixed<u8, frac: 4>) -> fixed<u16, frac: 4> { abs(a - b) }
```
Expected: `Q25519 fixed_sign_mixed` at `src/main.qz:1:77`.

Fix (`accept/`): cross to signed fixed with `.to(fixed<i16, frac: 4>)` first, then `abs`, then `.to(fixed<u16, frac: 4>)`.
