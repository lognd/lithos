### Q34203 loop_unbounded_in_budgeted
Status: current

Rule: unbounded loop in a budgeted context (21.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared ready: bool = false;
task poll(r: shared bool) {
    loop { if r.read() { break; } }
}
run poll(ready) every 1ms deadline 1ms budget 20us;
```
Fix (`accept/`): give the loop a trip bound with a handled or waived bound-hit exit: `while not r.read() bound 8 assumed(benign, ..) { }` (21.3).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34203"
slug = "loop_unbounded_in_budgeted"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:5"
message_contains = ["loop"]
witness = {}
[accept]
allow = []
```
