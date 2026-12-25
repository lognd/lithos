### Q25505 fixed_scales_mixed
Status: current. Pending: written before the check is built (decision N14-L762); the refuse/ source stays red until the checker emits this code.

Rule: a signed fixed sum with unequal fraction widths `n` is two scales (8.1 sum table); equal `n` with different widths is an interval sum. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, frac: 11>, b: fixed<i16, frac: 12>) -> fixed<i32, frac: 12> { a + b }
```
Expected: `Q25505 fixed_scales_mixed` at `src/main.qz:1:82`.

Fix (`accept/`): align both operands with `.to(fixed<i32, frac: 12>)`; the equal-`n` sum in `fn g` is accepted.
