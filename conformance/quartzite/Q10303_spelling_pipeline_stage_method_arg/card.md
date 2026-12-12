### Q10303 spelling_pipeline_stage_method_arg
Status: current

Rule: method stage call without $ (parse(Hdr)) (quartzite 2.6, 15.3). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
layout Hdr: be { kind: u8, len: u8 }
fn kind_of(buf: [2]u8) -> u8 { let h = buf !> parse(Hdr) orelse return 0; h.kind }
```
Expected: `Q10303 spelling_pipeline_stage_method_arg` at `src/main.qz:2:47`.

Fix (`accept/`): write the method stage on `$`, `$.parse(Hdr)`.
