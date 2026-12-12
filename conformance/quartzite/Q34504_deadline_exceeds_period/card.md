### Q34504 deadline_exceeds_period

Status: current

Rule: a written `deadline d` above the period of its `every` run line (21.3, decision 33.74: D <= T in v0 and v0.5) (quartzite 21.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task slow() { }
run slow() every 100ms deadline 115ms budget 1ms;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf slow; }
```
Expected: `Q34504 deadline_exceeds_period` at `src/main.qz:2:24`.

Fix (`accept/`): write a deadline at most the period: `deadline 100ms`.

Test:
```toml
schema = 1
code = "Q34504"
slug = "deadline_exceeds_period"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:2:24"
message_contains = ["slow", "115ms", "100ms"]
witness = {}
[accept]
allow = []
```
