### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a `pct` divided by a run-time integer is `Q25517 pct_form_not_built` (O1; any divisor that is not a compile-time constant). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: pct<u16>, n: u16) -> pct<u16> { a / n }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:41`.

Fix (`accept/`): divide by an exact integer constant and name the rational-scale result: `(a / 2).to(pct<u16>, .round)` is `0..=32768`.
