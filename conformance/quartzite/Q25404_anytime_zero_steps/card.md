### Q25404 anytime_zero_steps
Status: current

Rule: anytime within d leaves zero steps (quartzite 15.6). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
anytime fn refine(x: f32) -> f32 step budget 3us
{
    var y = x;
    loop { yield y; y = y * 0.5; }
}
task solve(x: Latest<f32>) { let v = x.get() orelse return; let r = refine(v) within 1us orelse return; }
run solve(x_in) every 10ms budget 100us;
```
Expected: `Q25404 anytime_zero_steps` at `src/main.qz:6:79`.

Fix (`accept/`): give the call a bound that admits a step (`within 40us`).

Note: With a 3 us step budget, `within 1us` leaves floor((1us - overhead) / (3us + cover + q)) = 0 steps whatever the cover (15.6).
