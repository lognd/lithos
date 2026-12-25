### Q25304 int_runtime_slash
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a bare `/` of an unsigned fixed by a run-time unsigned fixed is `Q25304 int_runtime_slash` (O7), at the operator; the word on an unsigned fixed divisor is `Q25523`. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u16, frac: 11>, b: fixed<u16, frac: 11>) -> fixed<u16, frac: 11> { a / b }
```
Expected: `Q25304 int_runtime_slash` at `src/main.qz:1:84`.

Fix (`accept/`): choose a division word with a typed integer divisor: `a /~ n` with `n: int<1..=100>`.
