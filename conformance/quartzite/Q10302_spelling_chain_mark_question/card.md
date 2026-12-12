### Q10302 spelling_chain_mark_question
Status: current

Rule: ?> chain mark (quartzite 2.6, 15.3). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn keep(v: u8) -> u8 { v }
fn first(raw: ?u8) -> ?u8 { raw ?> keep }
```
Expected: `Q10302 spelling_chain_mark_question` at `src/main.qz:2:33`.

Fix (`accept/`): write the chain mark `!>`.
