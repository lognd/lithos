### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a `pct` divided by a `pct` constant (`x / 2%`) is `Q25517 pct_form_not_built`; divided by the exact integer constant `2` it is a rational-scale intermediate, stored with `.to`. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(x: pct<u16>) -> pct<u16> { x / 2% }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:33`.

Fix (`accept/`): divide by the integer constant and name the result with `.to`: `(x / 2).to(pct<u16>, .round)`.
