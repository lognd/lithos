### Q25512 pct_literal_unitless
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a `pct` intermediate times an untyped place that is not a `const` (a non-constant bare number) is `Q25512 pct_literal_unitless`; a `const` integer is an exact factor. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: pct<u16>) -> pct<u16> {
    var k = 2;
    (a * a * k).to(pct<u16>, .round, .sat)
}
```
Expected: `Q25512 pct_literal_unitless` at `src/main.qz:3:6`.

Fix (`accept/`): make the factor a `const`, and `.to` the product with a range word.
