### Q34305 wdt_kick_from_handler
Status: current

Rule: watchdog kick from a handler (21.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
source rx_edge: event(board.exti5) rate ..=9.6kHz on .storm -> mask_for(1ms);
fn on_edge() inside interrupt { board.iwdg.kick(); }
rx_edge -> on_edge() budget 2us;
```
Fix (`accept/`): delete the kick from the handler; name the tasks with `watch`.

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34305"
slug = "wdt_kick_from_handler"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:2:26"
message_contains = ["on_edge", "watch"]
witness = {}
[accept]
allow = []
```
