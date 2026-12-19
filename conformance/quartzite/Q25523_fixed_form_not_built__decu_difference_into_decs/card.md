### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L788); the refuse/ source stays red until the checker emits this code.

Rule: a decimal intermediate keeps `DECU` origin: `u16 dec 2 - u16 dec 2` is a signed interval of `DECU` origin, and stored into a `DECS` target without `.to` it is `Q25523 fixed_form_not_built` (DECS with DECU, named or not). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u16, dec: 2>, b: fixed<u16, dec: 2>) -> fixed<i32, dec: 2> { a - b }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:76`.

Fix (`accept/`): cross with `.to(fixed<i32, dec: 2>)`.
