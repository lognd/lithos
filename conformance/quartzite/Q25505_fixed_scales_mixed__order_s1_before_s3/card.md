### Q25505 fixed_scales_mixed
Status: current. Pending: written before the check is built (decision N14-L781); the refuse/ source stays red until the checker emits this code.

Rule: scale (S1) is checked before sign (S3): unequal `n` and unequal sign reports `Q25505 fixed_scales_mixed`, never `Q25519 fixed_sign_mixed` (check order at one site). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, frac: 11>, b: fixed<u16, frac: 12>) -> fixed<i32, frac: 12> { a + b }
```
Expected: `Q25505 fixed_scales_mixed` at `src/main.qz:1:82`.

Fix (`accept/`): align scale and sign together with `.to(fixed<i32, frac: 12>)` on both operands.
