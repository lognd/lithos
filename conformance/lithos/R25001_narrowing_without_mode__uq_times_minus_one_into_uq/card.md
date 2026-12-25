### R25001 narrowing_without_mode
Status: current. Pending: written before the check is built (decision N14-L772); the refuse/ source stays red until the checker emits this code.

Rule: `*` by a negative exact constant keeps the unsigned fixed origin with a possibly negative interval (`[-65535..=0]`), exactly as the difference of two unsigned fixed; stored into an unsigned fixed it is `R25001 narrowing_without_mode`, no `Q25519`. Layer: kernel stage 2 (type spine).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u16, frac: 11>) -> fixed<u16, frac: 11> { a * -1 }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:57`.

Fix (`accept/`): add the range word: `(a * -1).to(fixed<u16, frac: 11>, .sat)`.
