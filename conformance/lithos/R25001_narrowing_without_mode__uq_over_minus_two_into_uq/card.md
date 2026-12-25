### R25001 narrowing_without_mode
Status: current. Pending: written before the check is built (decision N14-L772); the refuse/ source stays red until the checker emits this code.

Rule: `/` by a negative exact constant `c` is `(-x) / |c|` with the origin kept: the interval is `[-65535..=0]` at `2^-12`, stored into an unsigned fixed it is `R25001 narrowing_without_mode`. Layer: kernel stage 2 (type spine).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u16, frac: 11>) -> fixed<u16, frac: 12> { a / -2 }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:57`.

Fix (`accept/`): add the range word: `(a / -2).to(fixed<u16, frac: 12>, .sat)`.
