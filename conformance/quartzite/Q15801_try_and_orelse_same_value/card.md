### Q15801 try_and_orelse_same_value
Status: current

Rule: try and orelse on one value (quartzite 15.5). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
error ReadError = Timeout;
fn read(raw: u8) -> u8!Timeout { if raw == 0 { return error.Timeout; } raw }
fn get(raw: u8) -> u8 { let v = try read(raw) orelse 0; v }
```
Expected: `Q15801 try_and_orelse_same_value` at `src/main.qz:3:33`.

Fix (`accept/`): drop the `try`; `orelse` handles the error here.
