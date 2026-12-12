### Q25801 pipe_head_fallible
Status: current

Rule: fallible value at the head of a |> chain (quartzite 15.3). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn keep(v: u8) -> u8 { v }
fn first(raw: ?u8) -> ?u8 { raw |> keep }
```
Expected: `Q25801 pipe_head_fallible` at `src/main.qz:2:33`.

Fix (`accept/`): carry the none case with `!>`.
