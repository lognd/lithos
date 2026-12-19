### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a `pct` divided by an `f32` is `Q25517 pct_form_not_built` (O1 precedes O6). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: pct<u16>, b: f32) -> pct<u16> { a / b }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:41`.

Fix (`accept/`): divide by an exact integer constant and name the rational-scale result: `(a / 2).to(pct<u16>, .round)` is `0..=32768`.
