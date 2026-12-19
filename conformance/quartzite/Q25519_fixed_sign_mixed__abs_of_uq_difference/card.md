### Q25519 fixed_sign_mixed
Status: current. Pending: written before the check is built (decision N14-L773); the refuse/ source stays red until the checker emits this code.

Rule: `abs` of a `uq`-origin value, named or an intermediate, is `Q25519 fixed_sign_mixed` even though `abs(a - b)` would be exact: `a - b` keeps the `uq` origin. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u8, 4>, b: fixed<u8, 4>) -> fixed<u16, 4> { abs(a - b) }
```
Expected: `Q25519 fixed_sign_mixed` at `src/main.qz:1:59`.

Fix (`accept/`): cross to `sq` with `.to(fixed<i16, 4>)` first, then `abs`, then `.to(fixed<u16, 4>)`.
