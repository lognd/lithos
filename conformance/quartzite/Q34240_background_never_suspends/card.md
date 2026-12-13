### Q34240 background_never_suspends
Status: current

Rule: background body with a path through its loop that never suspends (20.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn filter_step();
task filt() {
    loop { filter_step(); }
}
run filt() background;
```
Fix (`accept/`): suspend on every path: `loop { filter_step(); sleep(1ms); }` (B20.11 card).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34240"
slug = "background_never_suspends"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:5"
message_contains = ["filt"]
witness = {}
[accept]
allow = []
```
