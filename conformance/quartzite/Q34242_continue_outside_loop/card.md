### Q34242 continue_outside_loop
Status: current

Rule: continue after `orelse` or `catch` outside any loop in a task body (21.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task watch(ia: Sensor<auto>) {
    let v = ia.read() catch continue;
    _ = v;
}
run watch(ia) every 1ms deadline 1ms budget 10us;
```
Fix (`accept/`): `catch return` to give up this release (machine-applicable fix-it, 21.3; B21.19).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
# prelude: pwm
schema = 1
code = "Q34242"
slug = "continue_outside_loop"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:2:29"
message_contains = ["watch", "catch return"]
witness = {}
[accept]
allow = []
```
