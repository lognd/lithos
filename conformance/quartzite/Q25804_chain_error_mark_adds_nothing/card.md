### Q25804 chain_error_mark_adds_nothing
Status: current

Rule: !> on a step that adds nothing (marks exact) (quartzite 15.3). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn keep(v: u8) -> u8 { v }
fn same(raw: u8) -> u8 { raw !> keep }
```
Expected: `Q25804 chain_error_mark_adds_nothing` at `src/main.qz:2:30`.

Fix (`accept/`): mark the plain step `|>`.
