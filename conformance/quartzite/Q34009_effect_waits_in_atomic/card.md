### Q34009 effect_waits_in_atomic
Status: current

Rule: waits in an atomic body (incl. hold) (15.1, 21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
event ready;
shared count: u8 = 0;
task drain(e: event, c: shared u8) {
    atomic budget 2us { await e within 1ms orelse return; }
    lock c budget 5us { c +|= 1; }
}
run drain(ready, count) background;
```
Fix (`accept/`): move the wait out of the `atomic` body.

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34009"
slug = "effect_waits_in_atomic"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:4:25"
message_contains = ["waits"]
witness = {}
[accept]
allow = []
```

Corrected by ticket ~C2NSS8F: every `lock` body carries `budget 5us`. Under the CARDS prelude runtime (`timing: measured`, a non-static posture) a lock body without a declared bound is `Q34601 timing_lock_body_unbounded` (21.1 "Lock bodies are bounded everywhere"), which the runs did not allow.
