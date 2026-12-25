### R25001 narrowing_without_mode
Status: current. Pending: written before the check is built (decision N14-L772); the refuse/ source stays red until the checker emits this code.

Rule: the difference of two unsigned fixed is `[-65535..=65535]` of unsigned fixed origin (a signed interval); stored into an unsigned fixed it is `R25001 narrowing_without_mode`. Layer: kernel stage 2 (type spine).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u16, frac: 11>, b: fixed<u16, frac: 11>) -> fixed<u16, frac: 11> { a - b }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:82`.

Fix (`accept/`): add the range word: `(a - b).to(fixed<u16, frac: 11>, .sat)`.
