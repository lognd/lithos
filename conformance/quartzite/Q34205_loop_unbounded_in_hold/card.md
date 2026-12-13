### Q34205 loop_unbounded_in_hold
Status: current

Rule: unbounded loop in a hold body (21.1, 21.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared m: u8 = 0;
shared ready: bool = false;
task fill(mm: shared u8, r: shared bool) {
    hold mm within 2ms budget 100us { while not r.read() { } }
}
run fill(m, ready) background;
```
Fix (`accept/`): bound the loop: `while not r.read() bound 8 { }` (a background task has no deadline, so no bound-hit handling, 21.3).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34205"
slug = "loop_unbounded_in_hold"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:4:39"
message_contains = ["m"]
witness = {}
[accept]
allow = []
```
