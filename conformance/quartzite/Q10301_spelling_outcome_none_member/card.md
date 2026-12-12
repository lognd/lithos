### Q10301 spelling_outcome_none_member
Status: current

Rule: removed outcome spelling: a none member in a set (quartzite 2.6, 23.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
error LookupError = Missing;
fn find(k: u8) -> u8!(none | Missing) { if k == 0 { return none; } if k == 0xFF { return error.Missing; } k }
```
Expected: `Q10301 spelling_outcome_none_member` at `src/main.qz:2:23`.

Fix (`accept/`): write the none case as the leading `?`, `?u8!Missing`.
