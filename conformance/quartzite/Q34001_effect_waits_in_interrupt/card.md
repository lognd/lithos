### Q34001 effect_waits_in_interrupt
Status: current

Rule: waits in an interrupt context (15.1, 20.2). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
source rx_edge: event(board.exti5) rate ..=9.6kHz on .storm -> mask_for(1ms);
event ready;
fn on_edge(e: event) inside interrupt { await e within 1ms orelse return; }
rx_edge -> on_edge(ready) budget 2us;
```
Fix (`accept/`): do not wait in the handler: signal the event and wait in a task (15.7 card B15.1).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34001"
slug = "effect_waits_in_interrupt"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:34"
message_contains = ["waits", "on_edge"]
witness = {}
[accept]
allow = []
```
