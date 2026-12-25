### R25001 narrowing_without_mode
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: the quotient of a division word is an interval at the dividend scale; stored into a narrower signed fixed of the same scale it is `R25001 narrowing_without_mode`. Layer: kernel stage 2 (type spine).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i32, frac: 11>, n: int<1..=100>) -> fixed<i16, frac: 11> { a /~ n }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:74`.

Fix (`accept/`): add the range word: `(a /~ n).to(fixed<i16, frac: 11>, .sat)`.
