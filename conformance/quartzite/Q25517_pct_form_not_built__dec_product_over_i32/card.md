### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: W2b product case: `i32 dec2 * i32 dec2` has a 64-bit-wide interval (W2 passes) whose lo < 0 fits no i32 (W2b refuses). The i16 product fits; the u16 product sits at the u32 boundary (65535 squared is 4_294_836_225). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i32, dec: 2>, b: fixed<i32, dec: 2>) -> fixed<i32, dec: 4> { a * b }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:76`.

Fix (`accept/`): narrow the operands (i16 or u16 decimals), or `.to` each operand first.
