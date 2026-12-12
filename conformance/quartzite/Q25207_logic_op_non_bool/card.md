### Q25207 logic_op_non_bool
Status: current

Rule: and/or/not on a non-bool (quartzite 2.0, 4). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn both(a: u8, b: u8) -> bool { a and b }
```
Expected: `Q25207 logic_op_non_bool` at `src/main.qz:1:35`.

Fix (`accept/`): compare each operand to 0.
