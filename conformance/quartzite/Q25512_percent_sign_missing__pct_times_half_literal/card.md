### Q25512 percent_sign_missing
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a `pct` times a non-integer constant is `Q25512 percent_sign_missing` (`p * 0.5`: write `50%` or divide by 2). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: pct<u16>) -> pct<u16> { a * 0.5 }
```
Expected: `Q25512 percent_sign_missing` at `src/main.qz:1:33`.

Fix (`accept/`): write the ratio as a percent and name the product: `(a * 50%).to(pct<u16>, .round, .sat)`.
