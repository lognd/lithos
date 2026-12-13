### Q34107 hold_await_writer_holds_same
Status: current

Rule: await in a hold on a condition only its holders can satisfy (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared cfg: u8 = 0;
shared flag: bool = false;
task reader(c: shared u8, f: shared bool) {
    hold c within 2ms { await f.read() within 1ms orelse return; }
}
run reader(cfg, flag) every 10ms deadline 10ms budget 10us;
task writer(c: shared u8, f: shared bool) {
    hold c within 1ms { f.write(true); }
}
run writer(cfg, flag) every 20ms deadline 20ms budget 10us;
```
Fix (`accept/`): let the writer set `flag` outside the hold: `f.write(true);`.

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34107"
slug = "hold_await_writer_holds_same"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:4:25"
message_contains = ["flag", "cfg"]
witness = {}
[accept]
allow = []
```
