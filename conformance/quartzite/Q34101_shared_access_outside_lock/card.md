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

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc` (the fragment follows the firmware preamble; ticket ~KG76GYR, N14-L467). Accept: `lock n budget 5us { n +|= 1; }` is one load, a saturating add and one store, elided under the one-core `atomic_width` rule. Refuse: the same statement outside the lock names the parameter `n` and the object `ntasks` it is bound to by the run line.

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
