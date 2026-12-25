### Q37202 decision_watchdog_missing
Rule: `every` tasks and no `watchdog` line while `std.policy` sets `supervision.watchdog: required` (21.4); a program whose `watchdog` line does not name a task is `Q37210 unsupervised_context` instead. Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task sampler() { }
run sampler() every 1ms deadline 1ms budget 20us;
```
Fix (`accept/`): append `watchdog board.iwdg every 250ms startup 1.5s window 50% { watch sampler; }` (the line of 21.4 on the fixture's `iwdg`; the alive bound of `sampler` is derived).

Test:
```toml
schema = 1
# prelude: no watchdog
code = "Q37202"
slug = "decision_watchdog_missing"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:2:1"
message_contains = ["sampler", "watchdog", "supervision.watchdog: optional"]
witness = {}
[accept]
allow = []
```
