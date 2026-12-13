### Q33301 event_source_bound_twice
Status: current

Rule: event source consumed by a second arrow (22.2). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
source rx_edge: event(board.exti5) rate ..=9.6kHz on .storm -> mask_for(1ms);
fn on_a() inside interrupt { }
fn on_b() inside interrupt { }
rx_edge -> on_a() budget 2us;
rx_edge -> on_b() budget 2us;
```
Fix (`accept/`): delete the second arrow and its handler; one source feeds one arrow (22.2).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q33301"
slug = "event_source_bound_twice"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:5:1"
message_contains = ["rx_edge"]
witness = {}
[accept]
allow = []
```
