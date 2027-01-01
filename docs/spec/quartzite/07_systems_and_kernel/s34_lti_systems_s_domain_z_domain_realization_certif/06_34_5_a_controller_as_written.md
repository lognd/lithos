# 34.5 A controller, as written

Status: current

A fragment, not a complete program: the toleranced consts (`kt`, `j_m`, `b`, `l`), the hand matrices, `pwm_tf`, `adc_tf`, `x0_set`, the claims of `imu` and of the timer channel, and the `use` line are not shown. Also not shown: `const v_supply: V<f32> = 12V` and the bridge. `motor: Pwm` is one channel driving a locked-antiphase H-bridge, so 50% duty is 0 V and the controller's signed voltage converts to a duty as a ratio of two voltages (5.1a): `((u / v_supply + 1) / 2).to(pct<u16>, .round, .sat)`. With those items supplied the task builds.

```quartzite
pure fn pendulum(x: vec<f32, 2, units: [rad, rad/s]>, u: V<f32>) -> vec<f32, 2, units: [rad/s, rad/s/s]> {
    [x[1], (kt * u / j_m) - (g / l) * sin(x[0]) - (b / j_m) * x[1]]     // kt, j_m, b, l are toleranced consts; l = 1/3 m gives g / l = 29.41995 1/s^2, the G of 40.2
}
const plant = ss(A: a_hand, B: b_hand, C: c_hand, D: 0, valid: { x[0] in -15deg..=15deg }, residual: 0.05[rad/s^2]);  // the hand form (a_hand, b_hand, c_hand: the hand-derived matrices); std.control.linearize (section 40) derives it, see below
const k = derived std.control.lqr(plant, Q: diag([10, 1]), R: 1);               // rows: [V], cols: [rad, rad/s]; a producer (34.0, v0.5): a locked carry
const loop = (pwm_tf * plant * adc_tf * imu.tf).to(z, .zoh, ts: 1ms);   // the loop the compiler can see; pwm_tf, adc_tf: board.pwm_net.tf(a, b) and board.adc_net.tf(a, b) between each net's driver and load pins (16.4)
const cl = loop.closed_with(k);
const region = derived std.control.invariant_set(cl, limits: [u in -12V..=12V, x[0] in -15deg..=15deg], disturbance: 0.2[rad/s^2]);   // P from a float solve; c and the checks inline (34.4)

require cl_stable: cl.stable();                                                  // certificates 2-6, printed
require cl_margin: cl.phase_margin(delay: 0us..=attitude.response_time.hi) >= 45deg;      // certificate 7; the bound is written (Q26408 control_margin_bound_missing)
require starts_inside: region.contains_initial(x0_set);

shared left_region_n: u16 sat = 0;
task attitude(imu: Sensor<auto>, motor: Pwm) {
    static x: vec<f32, 2, units: [rad, rad/s]> kalman(plant, Q: diag([0.0001, 0.01]), R: from_sensor) = .zero;   // runtime covariance (10.2): no compile-time solve
    var u: V<fixed<i16, frac: 11>> sat(-12V..=12V) = 0V;                             // spans -16..16 V; stateless mode: per-release var is fine
    x.feed(imu.read() catch return);                                           // a kalman store is fed a measurement (10.2)
    if not region.contains(x) { motor.duty(50%) commit at board.tim1.update; return error.LeftRegion; }      // a typed outcome; invariance is the theorem
    u = -(k * x);
    motor.duty(((u / v_supply + 1) / 2).to(pct<u16>, .round, .sat)) commit at board.tim1.update;      // volts to duty (5.1a); a 1 ms writer into a 20 kHz PWM (T20202 commit_point_missing met, 20.1)
}
run attitude(imu, motor_ch) every 1ms deadline 1ms budget 200us on .error -> count(left_region_n);   // motor_ch: the channel claim, not shown; attitude is not watched here, so count needs no limit (20.1)
```

The hand `residual: 0.05[rad/s^2]` above carries no `approximates:`, so there is no model to compute a proved bound against: under `..std.policy` a hand `ss` that feeds `lqr` or `invariant_set` is `Q26309 model_hand_plant_unlinked` unless it is the derived `std.control.linearize(model, at: ..)` (40.2) or carries `approximates: model` (40.6). With `approximates:` the proved bound for this link (`l` = 1/3 m, so `g / l` is the G of 40.2; +/-15 deg) is 0.0876815 rad/s^2 for zero tolerance on `kt, j_m, b, l`, the nominal values of 40.2 and the default `residual_splits` of 64, published rounded up as 0.08769, and the hand 0.05 is then `Q26308 model_hand_residual_below_bound`; a hand 0.09 is accepted for those values. A hand `residual:` is judged against the bound the compiler computes for the tolerances and the `residual_splits` in force, not against the true supremum: with a tolerance on `l` that bound is larger and 0.09 can be `Q26308 model_hand_residual_below_bound`, and with `residual_splits: 1` it is 0.1214, so a hand value must be at least the printed bound.

Tiers: `cl_stable` and `cl_margin` are v0 (certificates 2-4, 6 and 7 are total). The `lqr` and `invariant_set` lines and `starts_inside` are v0.5 (the `feldspar-lti` producer); the v0 form of this program writes `k` as an authored const gain row with units `[V/rad, V*s/rad]` (14.2), which `cl_stable` and `cl_margin` check unchanged, and drops the region test from the task.

Nothing above is a new keyword. The loop composition is written by the user because "which net is the actuator path" is intent, not a datasheet fact; the rule-6 exception is deliberate (section 0.4's second test). A margin claim (`phase_margin`, `gain_margin`, `delay_margin`) whose loop contains no `net.tf` factor is `Q26409 control_loop_without_net`, cleared only by writing `loop_nets: none assumed(control_loop_without_net, because: "..", expires: "..")` on the claim (a counted waiver, 27.4); proving margins against `plant` alone, without the filter and converter poles, is the footgun this rule removes. Every margin claim writes its bound: `>= policy.control.phase_margin` or a bare `cl.phase_margin()` is `Q26408 control_margin_bound_missing` (`std.policy` holds no margin). `k` and `region` are `derived`: the compiler never runs `lqr` or the `P` solve; it reads their carries and errors when one is missing or stale (lock rules: 27.6).
