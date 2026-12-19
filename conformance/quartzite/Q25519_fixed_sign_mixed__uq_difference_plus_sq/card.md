### Q25519 fixed_sign_mixed
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: origin rule: `(a - b)` of `uq` keeps `uq` origin though signed; adding an `sq` `c` mixes origins at the `+`. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u16, 11>, b: fixed<u16, 11>, c: fixed<i16, 11>) -> fixed<i32, 11> { (a - b) + c }
```
Expected: `Q25519 fixed_sign_mixed` at `src/main.qz:1:83`.

Fix (`accept/`): cross with `.to(fixed<i32, 11>)` (the interval `-65535..=65535` fits), then add.
