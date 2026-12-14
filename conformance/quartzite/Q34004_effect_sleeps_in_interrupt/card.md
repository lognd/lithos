### Q34004 effect_sleeps_in_interrupt
Status: current

Rule: sleeps in an interrupt context (15.1, 20.2). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
source rx_edge: event(board.exti5) rate ..=9.6kHz on .storm -> mask_for(1ms);
shared flag: bool = false;
fn on_edge(f: shared bool) inside interrupt { sleep_until(f.read()); }
rx_edge -> on_edge(flag) budget 2us;
task setter(f: shared bool) { f.write(true); }
run setter(flag) every 10ms deadline 10ms budget 5us;
```
Fix (`accept/`): delete the `sleep_until` from the handler (15.1: an `inside interrupt` fn forbids `sleeps`).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34004"
slug = "effect_sleeps_in_interrupt"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:40"
message_contains = ["sleeps", "on_edge"]
witness = {}
[accept]
allow = []
```
