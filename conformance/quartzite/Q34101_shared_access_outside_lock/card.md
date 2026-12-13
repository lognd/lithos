### Q34101 shared_access_outside_lock
Status: current

Rule: shared object touched outside its lock (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared ntasks: u8 = 0;
task tally(n: shared u8) {
    n +|= 1;
}
run tally(ntasks) every 10ms deadline 10ms budget 5us;
```
Fix (`accept/`): touch it inside its lock: `lock n budget 5us { n +|= 1; }`.

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34101"
slug = "shared_access_outside_lock"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:5"
message_contains = ["ntasks"]
witness = {}
[accept]
allow = []
```

Corrected by ticket ~C2NSS8F: every `lock` body carries `budget 5us`. Under the CARDS prelude runtime (`timing: measured`, a non-static posture) a lock body without a declared bound is `Q34601 timing_lock_body_unbounded` (21.1 "Lock bodies are bounded everywhere"), which the runs did not allow.
