### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L664, N14-L788); the refuse/ source stays red until the checker emits this code.

Rule: `u32 dec 2 - u32 dec 2` has `lo < 0`, so its mantissa must fit `i32`, and `[-4_294_967_295..=4_294_967_295]` does not (W2b): `Q25517 pct_form_not_built`. The outer store is absorbed by the refused site. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u32, dec: 2>, b: fixed<u32, dec: 2>) -> fixed<i32, dec: 2> { a - b }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:76`.

Fix (`accept/`): use 16-bit operands; the signed result crosses to `fixed<i32, dec: 2>` with `.to` (a decimal unsigned-origin value into a decimal signed fixed is the sign crossing).
