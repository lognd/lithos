### Q25208 bitwise_op_on_bool
Status: current

Rule: bitwise operator on bool (quartzite 2.0, 4). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn either(a: bool, b: bool) -> bool { a | b }
```
Expected: `Q25208 bitwise_op_on_bool` at `src/main.qz:1:41`.

Fix (`accept/`): write `or`.
