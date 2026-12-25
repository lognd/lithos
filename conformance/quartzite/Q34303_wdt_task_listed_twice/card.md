### Q34303 wdt_task_listed_twice
Status: current

Rule: context named by two `watch` entries (21.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task blink() { }
run blink() every 10ms deadline 10ms budget 5us;
watchdog board.iwdg every 250ms startup 1.5s { watch blink; watch blink; }
```
Fix (`accept/`): name the context once: `{ watch blink; }`.

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34303"
slug = "wdt_task_listed_twice"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:61"
message_contains = ["blink"]
witness = {}
[accept]
allow = []
```
