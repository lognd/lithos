### Q34010 effect_sleeps_in_atomic
Status: current

Rule: sleeps in an atomic body (15.1, 21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared flag: bool = false;
task idle_wait(f: shared bool) {
    atomic budget 2us { sleep_until(f.read()); }
}
run idle_wait(flag) background;
task setter(f: shared bool) { f.write(true); }
run setter(flag) every 10ms deadline 10ms budget 5us;
```
Fix (`accept/`): move the `sleep_until` out of the `atomic` body.

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34010"
slug = "effect_sleeps_in_atomic"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:25"
message_contains = ["sleeps"]
witness = {}
[accept]
allow = []
```
