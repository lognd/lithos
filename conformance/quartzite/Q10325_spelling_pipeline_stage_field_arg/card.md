### Q10325 spelling_pipeline_stage_field_arg
Status: current

Rule: field stage without $ (field(.f)) (quartzite 2.6, 15.3). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
layout Ctrl: u8 { mode: u2, en: bool, _: u5 }
fn mode_of(c: Ctrl) -> u2 { c |> field(.mode) }
```
Expected: `Q10325 spelling_pipeline_stage_field_arg` at `src/main.qz:2:34`.

Fix (`accept/`): write the field stage on `$`, `$.mode`.
