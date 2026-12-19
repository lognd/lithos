### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L788); the refuse/ source stays red until the checker emits this code.

Rule: unary minus of a `pct` is `Q25517 pct_form_not_built` (O1 precedes O2); `p * -1` is a negative `pct`-origin intermediate stored only by `.to`, and never makes `-p` legal. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: pct<u16>) -> pct<u16> { -a }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:33`.

Fix (`accept/`): do not negate a percent; keep the signed quantity in a binary `fixed`.
