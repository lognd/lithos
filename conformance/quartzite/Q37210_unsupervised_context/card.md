### Q37210 unsupervised_context

Status: current

Rule: a `watchdog` line that does not name a running context (21.4; lithos 4.11 template) (quartzite 21.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task sampler() { }
task logger() { }
run sampler() every 1ms deadline 1ms budget 20us;
run logger() every 100ms deadline 100ms budget 50us;
watchdog board.iwdg every 250ms startup 1.5s window 50% { watch sampler; }
```
Expected: `Q37210 unsupervised_context` at `src/main.qz:4:1`.

Fix (`accept/`): add `watch logger;` to the `watchdog` line (its alive bound is derived).

The workspace is the accept workspace of `Q37202_decision_watchdog_missing` plus a second task.

Test:
```toml
schema = 1
code = "Q37210"
slug = "unsupervised_context"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:4:1"
message_contains = ["logger", "watch"]
witness = {}
[accept]
allow = []
```
