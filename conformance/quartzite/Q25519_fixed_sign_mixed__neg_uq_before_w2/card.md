### Q25519 fixed_sign_mixed
Status: current. Pending: written before the check is built (decision N14-L781); the refuse/ source stays red until the checker emits this code.

Rule: the check order applies per site and sign (S3) precedes width (W2): `-a` of a `fixed<u64, frac: 0>` is `Q25519 fixed_sign_mixed`, not `R25101 intermediate_over_64`. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u64, frac: 0>) -> fixed<i64, frac: 0> { -a }
```
Expected: `Q25519 fixed_sign_mixed` at `src/main.qz:1:55`.

Fix (`accept/`): narrow the operand to a 32-bit unsigned fixed and cross with `.to(fixed<i64, frac: 0>)`.
