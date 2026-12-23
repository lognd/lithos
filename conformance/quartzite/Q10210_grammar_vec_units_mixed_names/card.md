### Q10210 grammar_vec_units_mixed_names
Status: current

Rule: named and positional entries mixed in one vec units list (quartzite 14.2, 40.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
type PendX = vec<f32, 2, units: [theta: rad, rad/s]>;
```
Expected: `Q10210 grammar_vec_units_mixed_names` at `src/main.qz:1:33`.

Fix (`accept/`): name every entry, `[theta: rad, omega: rad/s]`.
