### Q25505 fixed_scales_mixed
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: rational-scale intermediates combine only at an equal reduced scale: `2^-11 / 3` and `2^-11 / 5` differ, so `x / 3 + x / 5` is `Q25505 fixed_scales_mixed`. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(x: fixed<i16, frac: 11>) -> fixed<i32, frac: 11> { x / 3 + x / 5 }
```
Expected: `Q25505 fixed_scales_mixed` at `src/main.qz:1:57`.

Fix (`accept/`): `.to` each term first: `-10923..=10922` plus `-6554..=6553` is `-17477..=17475`.
