### Q10328 spelling_same_bits_operator
Status: current

Rule: `x ==! y` instead of x.same_bits(y) (quartzite 2.6, 10.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn same(x: f32, y: f32) -> bool { x ==! y }
```
Expected: `Q10328 spelling_same_bits_operator` at `src/main.qz:1:37`.

Fix (`accept/`): write `x.same_bits(y)`.
