### Q25509 nan_passes_range -- the NaN heading that passed the range check
Evidence: [A] ArduPilot@e08bc399 (NaN fails every comparison, so a NaN heading passed the range check and latched in the EKF).

C bug:
```c
if (hdg < -M_PI || hdg > M_PI) return;   // both comparisons are false for NaN
yaw_ref = hdg;                           // NaN accepted
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
task heading(h: Latest<f32 | nan>) {
    static yaw_ref: f32 = 0.0;
    let x = h.get() orelse return;
    if not (x in -3.1416..=3.1416) { return; }
    yaw_ref = x;
}
run heading(hdg) every 10ms deadline 10ms budget 100us;
```
Expected: `Q25509 nan_passes_range`, layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles), at `src/main.qz:4:8`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
task heading(h: Latest<f32 | nan>) {
    static yaw_ref: f32 = 0.0;
    let x = h.get() orelse return;
    match x {
        nan => return,
        v => { if v in -3.1416..=3.1416 { yaw_ref = v; } },
    }
}
run heading(hdg) every 10ms deadline 10ms budget 100us;
```
Correct C:
```c
if (!isfinite(hdg) || hdg < -M_PI || hdg > M_PI) return;
yaw_ref = hdg;
```
Why better: the `nan` arm is required by the type, so which way NaN goes is written down, not left to comparison semantics.

Test:
```toml
schema = 1
code = "Q25509"
slug = "nan_passes_range"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:4:8"
message_contains = ["x", "nan"]
witness = {}
[accept]
allow = []
```
