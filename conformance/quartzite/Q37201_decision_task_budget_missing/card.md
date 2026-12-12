### Q37201 decision_task_budget_missing

Status: current

Rule: a run line with no `budget` while `policy.task.budget` is `explicit` (std.policy; B27.1) (quartzite 27.1, 27.7). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task monitor() { }
run monitor() every 1s deadline 1s;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf monitor; }
```
Expected: `Q37201 decision_task_budget_missing` at `src/main.qz:2:1`.

Fix (`accept/`): write `budget 3ms` on the run line.

Test:
```toml
schema = 1
code = "Q37201"
slug = "decision_task_budget_missing"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:2:1"
message_contains = ["monitor", "budget"]
witness = {}
[accept]
allow = []
```
