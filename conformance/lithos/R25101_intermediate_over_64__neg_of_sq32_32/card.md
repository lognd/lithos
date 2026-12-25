### R25101 intermediate_over_64
Status: current. Pending: written before the check is built (decision N14-L788); the refuse/ source stays red until the checker emits this code.

Rule: `-x` of `fixed<i64, frac: 32>` has the interval `[-(2^63-1)..=2^63]`, which needs 65 bits: `R25101 intermediate_over_64`. `abs` of it is `[0..=2^63]`, width 64, and is accepted. Layer: kernel stage 2 (type spine).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i64, frac: 32>) -> fixed<i64, frac: 32> { -a }
```
Expected: `R25101 intermediate_over_64` at `src/main.qz:1:57`.

Fix (`accept/`): take `abs(a)` and cross to the unsigned fixed with `.to(fixed<u64, frac: 32>)`.
