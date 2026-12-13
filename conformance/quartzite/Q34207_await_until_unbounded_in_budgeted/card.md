### Q34207 await_until_unbounded_in_budgeted
Status: current

Rule: await_until without within in a budgeted context (21.1, 21.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared ready: bool = false;
task waiter(r: shared bool) {
    await r.read();
}
run waiter(ready) every 1ms deadline 1ms budget 20us;
task setter(r: shared bool) { r.write(true); }
run setter(ready) every 10ms deadline 10ms budget 5us;
```
Fix (`accept/`): bound the wait: `await r.read() within 500us orelse return;`.

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34207"
slug = "await_until_unbounded_in_budgeted"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:5"
message_contains = ["within"]
witness = {}
[accept]
allow = []
```
