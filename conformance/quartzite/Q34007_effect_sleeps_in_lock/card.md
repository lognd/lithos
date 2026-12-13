### Q34007 effect_sleeps_in_lock
Status: current

Rule: sleeps in a lock body (15.1, 21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared flag: bool = false;
shared count: u8 = 0;
task drain(f: shared bool, c: shared u8) {
    lock c budget 5us { sleep_until(f.read()); c +|= 1; }
}
run drain(flag, count) background;
task setter(f: shared bool) { f.write(true); }
run setter(flag) every 10ms deadline 10ms budget 5us;
```
Fix (`accept/`): sleep before the lock: `sleep_until(f.read()); lock c budget 5us { c +|= 1; }`.

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34007"
slug = "effect_sleeps_in_lock"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:4:25"
message_contains = ["sleeps"]
witness = {}
[accept]
allow = []
```

Corrected by ticket ~C2NSS8F: every `lock` body carries `budget 5us`. Under the CARDS prelude runtime (`timing: measured`, a non-static posture) a lock body without a declared bound is `Q34601 timing_lock_body_unbounded` (21.1 "Lock bodies are bounded everywhere"), which the runs did not allow.
