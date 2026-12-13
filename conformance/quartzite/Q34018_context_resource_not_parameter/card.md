### Q34018 context_resource_not_parameter
Status: current

Rule: context <c> touches <r>, which is not in its parameter list; add a parameter and pass <r> on the run line or arrow (20.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared level: u8 = 0;
task show() {
    _ = level.read();
}
run show() every 10ms deadline 10ms budget 5us;
```
Fix (`accept/`): make it a parameter and pass it on the run line: `task show(l: shared u8)`, `run show(level) ..` (20.5 card).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34018"
slug = "context_resource_not_parameter"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:9"
message_contains = ["show", "level"]
witness = {}
[accept]
allow = []
```
