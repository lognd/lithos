### Q25708 matrix_structure_word_missing
Status: current

Rule: store into a structured matrix type without a structure word (quartzite 14.2). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn cov(a: mat<f32, 3, 3>) -> spd<f32, 3>!auto { let p: spd<f32, 3> = a; p }
```
Expected: `Q25708 matrix_structure_word_missing` at `src/main.qz:1:70`.

Fix (`accept/`): write the structure word, `try a.to_spd()`.
