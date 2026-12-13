### Q34215 wait_object_two_waiters
Status: current

Rule: two contexts that can wait on one event, queue or await c object (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
event ready;
task a(e: event) { await e within 1ms orelse return; }
task b(e: event) { await e within 1ms orelse return; }
task kick(e: event) { e.signal(); }
run a(ready) every 10ms deadline 10ms budget 5us;
run b(ready) every 10ms deadline 10ms budget 5us;
run kick(ready) every 5ms deadline 5ms budget 5us;
```
Fix (`accept/`): give the second waiter its own event (`event ready_b;`) and signal both (21.1: one waiter per object).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34215"
slug = "wait_object_two_waiters"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:20"
message_contains = ["ready"]
witness = {}
[accept]
allow = []
```
