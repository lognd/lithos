### Q37204 decision_fault_restart_escalate_missing

Status: current

Rule: a bare `on .fault -> restart` with no escalation schedule (B23.x card, 23.3) (quartzite 23.3, 23.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task thermo() { }
run thermo() every 100ms deadline 100ms budget 400us on .fault -> restart;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf thermo; }
```
Expected: `Q37204 decision_fault_restart_escalate_missing` at `src/main.qz:2:63`.

Fix (`accept/`): write `on .fault -> restart(max: 3, within: 10s, then: reset_system)`.

Test:
```toml
schema = 1
code = "Q37204"
slug = "decision_fault_restart_escalate_missing"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:2:63"
message_contains = ["restart", "max"]
witness = {}
[accept]
allow = []
```
