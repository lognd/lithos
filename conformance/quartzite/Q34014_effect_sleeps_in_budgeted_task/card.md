### Q34014 effect_sleeps_in_budgeted_task
Status: current

Rule: sleeps in a budgeted task; write await <cond> within d (a task wait), sleep_until stops the CPU (15.1, 21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared flag: bool = false;
task waiter(f: shared bool) {
    sleep_until(f.read());
}
run waiter(flag) every 1ms deadline 1ms budget 20us;
task setter(f: shared bool) { f.write(true); }
run setter(flag) every 10ms deadline 10ms budget 5us;
```
Fix (`accept/`): suspend instead: `await f.read() within 500us orelse return;` (the fix the message names, 21.1).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34014"
slug = "effect_sleeps_in_budgeted_task"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:5"
message_contains = ["sleeps", "await"]
witness = {}
[accept]
allow = []
```
