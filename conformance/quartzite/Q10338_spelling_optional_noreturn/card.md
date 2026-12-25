### Q10338 spelling_optional_noreturn
Status: current

Rule: `?noreturn` (quartzite 2.6, 3.0). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn give_up() -> ?noreturn { panic(.bad_cfg) }
```
Expected: `Q10338 spelling_optional_noreturn` at `src/main.qz:1:17`.

Fix (`accept/`): write `noreturn`.
