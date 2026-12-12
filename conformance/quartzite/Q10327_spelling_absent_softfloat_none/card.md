### Q10327 spelling_absent_softfloat_none
Status: current

Rule: absent word: softfloat: none (quartzite 2.6). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
budget { softfloat: none }
```
Expected: `Q10327 spelling_absent_softfloat_none` at `src/main.qz:1:21`.

Fix (`accept/`): write `softfloat: 0`.
