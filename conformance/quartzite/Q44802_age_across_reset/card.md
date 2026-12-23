### Q44802 age_across_reset -- the stale value that looked fresh after a watchdog reset
Evidence: [A] ArduPilot@bf080274 (2026-09-10: after an in-flight watchdog reset the uptime clock restarts at 0, so an age test passed against a never-received terrain altitude).

C bug:
```c
if (alt_ms == 0 || millis() - alt_ms < 5000) use_alt(alt);   /* millis() restarted at 0 after the reset */
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
task terrain() {
    #[place(retained)]
    static last_alt: Retained<Stamped<m>> = .empty;     // Stamped<T> { value: T, t: Instant<tick> }
    let s = last_alt.read() orelse return;
    if now() - s.t.rebase(now().epoch) < 5s { use_alt(s.value); }
}
run terrain() every 100ms deadline 100ms budget 1ms;
```
Expected: `Q44802 age_across_reset`, layer: quartzite stage 4 (QMIR: value provenance across the reset epoch), at `src/main.qz:5:16`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
task terrain() {
    #[place(retained)]
    static last_alt: Retained<Stamped<m>> = .empty;
    let s = last_alt.read() orelse return;
    if s.t.epoch == now().epoch and now() - s.t < 5s { use_alt(s.value); }
}
run terrain() every 100ms deadline 100ms budget 1ms;
```
Correct C:
```c
if (alt_boot == boot_count && alt_ms != 0 && millis() - alt_ms < 5000) use_alt(alt);
```
Why better: an instant carries the epoch it was read in, so an age across a reset needs an explicit epoch guard instead of a coincidence of counter values.

Test:
```toml
schema = 1
code = "Q44802"
slug = "age_across_reset"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:5:16"
message_contains = ["s.t", "reset"]
witness = {}
[accept]
allow = []
```
