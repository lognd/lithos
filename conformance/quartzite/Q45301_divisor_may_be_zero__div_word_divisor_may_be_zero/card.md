### Q45301 divisor_may_be_zero
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a division word whose divisor interval contains zero is `Q45301 divisor_may_be_zero` (stage 4, reported only after a clean stage 2), at the divisor. Layer: quartzite stage 4 (QMIR).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, frac: 11>, n: u16) -> fixed<i16, frac: 11> { a /~ n }
```
Expected: `Q45301 divisor_may_be_zero` at `src/main.qz:1:70`.

Fix (`accept/`): bound the divisor away from zero: `n: int<1..=100>`.
