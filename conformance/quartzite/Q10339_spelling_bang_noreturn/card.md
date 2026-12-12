### Q10339 spelling_bang_noreturn
Status: current

Rule: `!noreturn` as an empty error set (quartzite 2.6, 3.0). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn ident(v: u8) -> u8!noreturn { v }
```
Expected: `Q10339 spelling_bang_noreturn` at `src/main.qz:1:22`.

Fix (`accept/`): an empty error set is plain `-> u8`.
