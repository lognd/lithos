### Q20301 spelling_as_outcome_conversion
Status: current

Rule: .as_outcome() (quartzite 2.6). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pass(raw: ?u8) -> ?u8 { raw.as_outcome() }
```
Expected: `Q20301 spelling_as_outcome_conversion` at `src/main.qz:1:32`.

Fix (`accept/`): delete the call.
