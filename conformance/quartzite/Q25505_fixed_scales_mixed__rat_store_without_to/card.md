### Q25505 fixed_scales_mixed
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a rational-scale intermediate (`a / 3` has scale `2^-11 / 3`) stored with no `.to` is `Q25505 fixed_scales_mixed` for a signed fixed target (s08 store table, RAT row). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, frac: 11>) -> fixed<i16, frac: 11> { a / 3 }
```
Expected: `Q25505 fixed_scales_mixed` at `src/main.qz:1:57`.

Fix (`accept/`): name the conversion: `(a / 3).to(fixed<i16, frac: 11>, .round)` has the interval `-10923..=10922` and fits `i16`.
