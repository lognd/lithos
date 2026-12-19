### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a wrapping operator on an `sq` (or `uq`, decimal) is `Q25523 fixed_form_not_built`; shifts, bitwise, `+% -% +| -| *|` and remainder are refused in v0 (s08 8.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, 11>, b: fixed<i16, 11>) -> fixed<i16, 11> { a +% b }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:64`.

Fix (`accept/`): state the intent with an exact form or `.to`: `(a + b).to(fixed<i16, 11>, .wrap)`.
