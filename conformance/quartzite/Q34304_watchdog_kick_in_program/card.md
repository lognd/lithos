### Q34304 watchdog_kick_in_program
Status: current

Rule: manual watchdog kick (21.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task blink() {
    board.iwdg.kick();
}
run blink() every 10ms deadline 10ms budget 5us;
```
Fix (`accept/`): delete the kick; the kick is derived from the alive reports (the `watchdog` line of the prelude has `watch blink;`).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34304"
slug = "watchdog_kick_in_program"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:2:5"
message_contains = ["kick", "watch"]
witness = {}
[accept]
allow = []
```
