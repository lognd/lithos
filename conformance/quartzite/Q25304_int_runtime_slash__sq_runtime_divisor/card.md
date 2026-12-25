### Q25304 int_runtime_slash
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a bare `/` of a signed fixed by a run-time typed integer is `Q25304 int_runtime_slash` (O7), at the operator. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, frac: 11>, n: u16) -> fixed<i16, frac: 11> { a / n }
```
Expected: `Q25304 int_runtime_slash` at `src/main.qz:1:67`.

Fix (`accept/`): choose a division word: `a /~ n` with `n: int<1..=100>`.
