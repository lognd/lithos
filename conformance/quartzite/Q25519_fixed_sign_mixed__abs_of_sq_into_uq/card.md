### Q25519 fixed_sign_mixed
Status: current. Pending: written before the check is built (decision N14-L772); the refuse/ source stays red until the checker emits this code.

Rule: `abs` of an `sq` has the interval `0..=32768` but keeps `sq` origin; stored into a `uq` without `.to` it is `Q25519 fixed_sign_mixed`. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, 11>) -> fixed<u16, 11> { abs(a) }
```
Expected: `Q25519 fixed_sign_mixed` at `src/main.qz:1:45`.

Fix (`accept/`): write `.to(fixed<u16, 11>)` on the `abs`.
