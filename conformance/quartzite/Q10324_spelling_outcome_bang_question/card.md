### Q10324 spelling_outcome_bang_question
Status: current

Rule: removed outcome spelling T!? (quartzite 2.6, 23.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pick(raw: u8) -> u8!? { if raw == 0 { return none; } raw }
```
Expected: `Q10324 spelling_outcome_bang_question` at `src/main.qz:1:23`.

Fix (`accept/`): write `?u8`.
