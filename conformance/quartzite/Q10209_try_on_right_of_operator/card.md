### Q10209 try_on_right_of_operator
Status: current

Rule: `try` on the right of a tighter operator (a + try b) (quartzite 2.0). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
error ReadError = Timeout;
fn read(raw: f32) -> f32!Timeout { if raw < 0.0 { return error.Timeout; } raw }
fn sum(a: f32, raw: f32) -> f32!Timeout { a + try read(raw) }
```
Expected: `Q10209 try_on_right_of_operator` at `src/main.qz:3:47`.

Fix (`accept/`): bind the `try` first, `let r = try read(raw); a + r`.
