### R25009 fixed_precision_lost
Status: current

Rule: a decimal constant is exact, so `0.1 * x` is the exact product `x / 10` and is not a float; stored into a `fixed` result (a `return`, a `let` or a field) it needs its rounding word (quartzite 3.1, owner ruling N8 (2026-12-17), D16 item 3). The `.to(T, .round)` form is accepted; the bare `return 0.1 * x;` is refused.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(x: fixed<i16, frac: 11>) -> fixed<i16, frac: 11> { return 0.1 * x; }
```
Expected: `R25009 fixed_precision_lost` at `src/main.qz:1:64`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn f(x: fixed<i16, frac: 11>) -> fixed<i16, frac: 11> { return (0.1 * x).to(fixed<i16, frac: 11>, .round); }
```
