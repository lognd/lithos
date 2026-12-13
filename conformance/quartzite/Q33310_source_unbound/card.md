### Q33310 source_unbound
Status: current

Rule: enabled source bound to no arrow (22.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
source rx_edge: event(board.exti5) rate ..=9.6kHz on .storm -> mask_for(1ms);
```
Fix (`accept/`): bind the source: `fn on_edge() inside interrupt { }` and `rx_edge -> on_edge() budget 2us;`.

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q33310"
slug = "source_unbound"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:1:1"
message_contains = ["rx_edge"]
witness = {}
[accept]
allow = []
```
