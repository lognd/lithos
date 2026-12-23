### Q10342 spelling_top_level_state
Status: current

Rule: `state` at top level; move it into the task or handler body, or declare `shared` (quartzite 2.6, 19.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
state count: u16 = 0;
task tick() { count +%= 1; }
run tick() every 10ms budget 5us;
```
Expected: `Q10342 spelling_top_level_state` at `src/main.qz:1:1`.

Fix (`accept/`): move the `static` into the task body.
