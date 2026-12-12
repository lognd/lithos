### Q25802 fallible_used_as_plain
Status: current

Rule: fallible value used as a plain value (quartzite 15.3, 23.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
error ReadError = Timeout;
fn read(raw: u8) -> u8!Timeout { if raw == 0 { return error.Timeout; } raw }
fn get(raw: u8) -> u8 { read(raw) }
```
Expected: `Q25802 fallible_used_as_plain` at `src/main.qz:3:25`.

Fix (`accept/`): handle it, `orelse 0`.
