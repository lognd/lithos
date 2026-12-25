### Q10320 spelling_empty_type_never
Status: current

Rule: `never` instead of noreturn (quartzite 2.6, 3.0). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn give_up() -> never { panic(.bad_cfg) }
```
Expected: `Q10320 spelling_empty_type_never` at `src/main.qz:1:17`.

Fix (`accept/`): write `noreturn`.
