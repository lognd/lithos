### Q10341 spelling_top_level_var
Status: current

Rule: top-level var (quartzite 2.6, 19.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
var count: u16 = 0;
task tick() { count +%= 1; }
run tick() every 10ms budget 5us;
```
Expected: `Q10341 spelling_top_level_var` at `src/main.qz:1:1`.

Fix (`accept/`): move it into the task as `state` (the suggestion of 19.1).
