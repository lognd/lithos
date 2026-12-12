### Q10304 spelling_unit_product_dot
Status: current

Rule: unit product written with . (quartzite 2.6, 2.3). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
const t_max = 1.5[N.m];
```
Expected: `Q10304 spelling_unit_product_dot` at `src/main.qz:1:20`.

Fix (`accept/`): write the unit product with `*`, `[N*m]`.
