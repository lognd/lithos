### Q10318 spelling_inferred_set_lone_bang
Status: current

Rule: lone trailing `!` instead of `!auto` (quartzite 2.6, 15.5). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
error ReadError = Timeout;
fn read(raw: u8) -> u8 ! { if raw == 0 { return error.Timeout; } raw }
```
Expected: `Q10318 spelling_inferred_set_lone_bang` at `src/main.qz:2:24`.

Fix (`accept/`): write the inferred set `!auto`.
