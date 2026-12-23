### Q25409 clamp_bounds_unproved -- the inverted clamp that held a bank
Evidence: [A] PX4@f63f2343f (a negative `lateral_accel_max` made `constrain(x, -max, max)` return +|max| for every input).

C bug:
```c
float lim = param_get(LAT_ACCEL_MAX);    // may be configured negative
acc = constrain(acc_cmd, -lim, lim);     // lo > hi: the result is always +|lim|
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
task lateral(cmd: Latest<MpS2>, lim: Latest<MpS2>) {
    static acc_ref: MpS2 = 0[m/s^2];
    let a = cmd.get() orelse return;
    let m = lim.get() orelse return;
    acc_ref = clamp(a, -m, m);
}
run lateral(acc_cmd, acc_lim) every 20ms deadline 20ms budget 100us;
```
Expected: `Q25409 clamp_bounds_unproved`, layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles), at `src/main.qz:5:24`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
task lateral(cmd: Latest<MpS2>, lim: Latest<MpS2>) {
    static acc_ref: MpS2 = 0[m/s^2];
    let a = cmd.get() orelse return;
    let m = lim.get() orelse return;
    if m >= 0[m/s^2] { acc_ref = clamp(a, -m, m); }   // lo <= hi proved on this path
}
run lateral(acc_cmd, acc_lim) every 20ms deadline 20ms budget 100us;
```
Correct C:
```c
float lim = param_get(LAT_ACCEL_MAX);
if (lim >= 0.0f) acc = constrain(acc_cmd, -lim, lim);
```
Why better: `lo <= hi` is a proof obligation of `clamp`, so a configuration that can invert the bounds is found at compile time.

Test:
```toml
schema = 1
code = "Q25409"
slug = "clamp_bounds_unproved"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:5:24"
message_contains = ["clamp", "lo <= hi"]
witness = {}
[accept]
allow = []
```
