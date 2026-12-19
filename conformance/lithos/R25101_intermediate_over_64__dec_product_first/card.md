### R25101 intermediate_over_64
Status: current. Pending: written before the check is built (decision N14-L788); the refuse/ source stays red until the checker emits this code.

Rule: width (W2) precedes the decimal mantissa limit (W2b): `fixed<u64, dec: 2> * fixed<u64, dec: 2>` is 128 bits, so the site reports `R25101 intermediate_over_64`, not `Q25517 pct_form_not_built`. Layer: kernel stage 2 (type spine).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u64, dec: 2>, b: fixed<u64, dec: 2>) -> fixed<u64, dec: 4> { a * b }
```
Expected: `R25101 intermediate_over_64` at `src/main.qz:1:76`.

Fix (`accept/`): use operands whose product fits 64 bits and a decimal mantissa of 32 bits (`u16 * u16` is `[0..=4_294_836_225]` at `10^-4`).
