### Q37209 decision_task_deadline_missing

Status: current

Rule: a periodic run line with no `deadline` while `policy.task.deadline` is unset (B20.13) (quartzite 20.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task thermo() { }
run thermo() every 100ms budget 400us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf thermo; }
```
Expected: `Q37209 decision_task_deadline_missing` at `src/main.qz:2:1`.

Fix (`accept/`): write `deadline 20ms` (or name `task.deadline: period` in the policy).

Test:
```toml
schema = 1
code = "Q37209"
slug = "decision_task_deadline_missing"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:2:1"
message_contains = ["thermo", "deadline"]
witness = {}
[accept]
allow = []
```
