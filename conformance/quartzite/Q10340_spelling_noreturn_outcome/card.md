### Q10340 spelling_noreturn_outcome
Status: current

Rule: `noreturn!E` (quartzite 2.6, 3.0). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn give_up() -> noreturn!Timeout { panic(.bad_cfg) }
```
Expected: `Q10340 spelling_noreturn_outcome` at `src/main.qz:1:17`.

Fix (`accept/`): write `noreturn`.
