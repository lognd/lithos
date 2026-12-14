### Q34310 wdt_window_no_max_interarrival
Status: current

Rule: written alive bound (`leaf t within d`) on a task with no derived maximum inter-arrival (21.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
source rx_edge: event(board.exti5) rate ..=9.6kHz on .storm -> mask_for(1ms);
task sample() { }
rx_edge -> run sample() deadline 1ms budget 5us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s { leaf sample within 100ms; }
```
Fix (`accept/`): make the bound a counted waiver: `leaf sample within 100ms assumed(because: .., expires: ..)` (21.4; the CARDS prelude form).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34310"
slug = "wdt_window_no_max_interarrival"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:4:65"
message_contains = ["sample"]
witness = {}
[accept]
allow = []
```
