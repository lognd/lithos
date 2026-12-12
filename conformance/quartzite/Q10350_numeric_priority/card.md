### Q10350 numeric_priority
Status: current

Rule: integer in a priority position (`priority: 3`, `#[priority(..)]`) (quartzite 20.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
#[priority(3)]
task ctl() { }
run ctl() every 10ms budget 5us;
```
Expected: `Q10350 numeric_priority` at `src/main.qz:1:12`.

Fix (`accept/`): delete the attribute: priority is derived (rule 18, 20.1).
