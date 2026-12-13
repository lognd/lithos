### Q34213 loop_suspending_unbounded_in_budget
Status: current

Rule: suspending loop with no trip bound in a budgeted context (21.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
event tick_ev;
task poll(e: event) {
    loop { await e within 1ms orelse break; }
}
run poll(tick_ev) every 10ms deadline 10ms budget 20us;
task kick(e: event) { e.signal(); }
run kick(tick_ev) every 2ms deadline 2ms budget 5us;
```
Fix (`accept/`): write a trip bound: `loop bound 8 assumed(benign, ..) { .. }` (the message fix-it of 21.3, with the bound-hit exit waived).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34213"
slug = "loop_suspending_unbounded_in_budget"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:5"
message_contains = ["poll", "bound"]
witness = {}
[accept]
allow = []
```
