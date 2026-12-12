### Q10329 spelling_inferred_arg_dotdot
Status: current

Rule: `Sensor<..>` instead of `Sensor<auto>` (quartzite 2.6, 15.5). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn keep_sensor(s: Sensor<..>) { }
```
Expected: `Q10329 spelling_inferred_arg_dotdot` at `src/main.qz:1:26`.

Fix (`accept/`): write `Sensor<auto>`.
