### Q25707 slice_notation_wrong
Status: current

Rule: wrong slice notation for the operand kind (quartzite 4.1, 14). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn low(x: u16) -> u4 { x[0..4] }
```
Expected: `Q25707 slice_notation_wrong` at `src/main.qz:1:25`.

Fix (`accept/`): write the bit slice `x[3:0]`.
