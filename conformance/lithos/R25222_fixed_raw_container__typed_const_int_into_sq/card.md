### R25222 fixed_raw_container
Status: current. Pending: written before the check is built (decision N14-L788); the refuse/ source stays red until the checker emits this code.

Rule: a typed `const` integer stored into a binary fixed or decimal is the run-time INT row, never the literal row (a literal is BARE): `R25222 fixed_raw_container`. Layer: kernel stage 2 (type spine).

Refusing source (`refuse/src/main.qz`):
```quartzite
const n: i16 = 5;
fn f() -> fixed<i16, frac: 11> { n }
```
Expected: `R25222 fixed_raw_container` at `src/main.qz:2:34`.

Fix (`accept/`): write the constant as a literal (`5.0`), a fixed `const`, or `T.from_bits(x)` for raw bits.
