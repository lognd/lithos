# Quartzite cards and conformance cases (v22)

Every bug class quartzite is built to catch has a card, and every code quartzite emits has a conformance case; the ones printed here are Parts A and B. Part A holds the bug-class cards (six parts: C bug, naive quartzite, expected error with layer, correct quartzite, correct C, why better), Part B the three-line cards (rule, refusing source, fix) of the other codes quartzite emits, Part C the codes this spec cites whose case belongs to another emitter. Each card ends with its test stanza, the `expect.toml` of the case.

## Case layout and conventions

- Path: `conformance/quartzite/<code>_<slug>/` holding `refuse/` (a minimal workspace that `lithos check` refuses with exactly the expected diagnostic), `accept/` (the same workspace with the one fix applied; `lithos check` emits no diagnostic of that code), `expect.toml` (the stanza below) and `card.md` (the card text).
- Source: `refuse/src/main.qz` is exactly the fence headed "Naive quartzite" (or "Refusing source"), and `accept/src/main.qz` is the fence headed "Correct quartzite" (or "Fix" applied to it). Line and column in `at` count from the first line of that fence. The workspace compiles `src/prelude.qz` before `main.qz`. A case whose predicate is over a profile fact writes the fact files it changes in `refuse/profile/` (and `accept/profile/`): a `.qzp` or `.qzf` file there replaces, for that workspace only, the shipped fact file of the same name (`stm32g474.qzf`, `cortex_m4.qzp`, `drv8323rs.qzf`), and a `.qzpatch` there applies over the shipped file it names, with its `because:` (16.1); every other fact file is the shipped one of the pinned toolchain release (decision N14-Q167).
- Prelude (`src/prelude.qz`, generated per workspace by the conformance tool from this list and that workspace's `main.qz`; the list is shared, the file is not): the lines `use cuprite:esc_a@r1.board_netlist as board;`, `policy { ..std.policy, task.deadline: period, startup.identity: check, pins.unused: pull_down }`, `let cause = board.reset_cause;`, the G.1 `runtime { .. }` block with its tick entry written `tick: periodic(board.tim6, at: 100kHz)` (10 us, so every `every`, `deadline` and `within` a card writes is a whole number of ticks, 13.1) and `supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s { .. }` whose leaves the conformance author fills from the case's run lines (a task released by an event or an event source for which 21.4 derives no maximum inter-arrival, such as `injection` of the `Q34815 event_rate_unbounded` case, is filled as a counted waiver, `leaf injection within 100ms assumed(because: "conformance fixture: the case drives the source while it runs", expires: "2099-12-31")`, never as a bare leaf, which would raise `Q34311 wdt_event_task_window_missing`, and never left out, which would raise `Q37210 unsupervised_context`; lithos 4.6 sets no horizon on `expires:`; decision N14-Q64), then naming the fixture board carry `refuse/carries/esc_a.json` (the cuprite `esc_a` example board with its netlist, chains `i_a`, `i_b`, `v_bus`, bridges `bridge_a`, `brake_a`, parts, `adc1`, `adc2`, `tim1` at a 170 MHz timer clock, `iwdg`, and no `require` row); the consts `cfg_d` (a `PidCfg`, 34.0, with `aw: back_calc(2Hz)` and `limits: -12V..=12V`), `kp`, `ki_ts`, `id_ref`, `theta`; the helpers a fence calls or names and does not define, bodiless as in G.1 (prelude): `fn svm(v: V<fixed<i16, frac: 11>>) -> Duty3;`, `fn slerp(a: rot3<f32, repr: quat>, b: rot3<f32, repr: quat>, t: f32) -> rot3<f32, repr: quat>;`, `fn use_alt(alt: m<f32>);`, `fn refine(e: A<f32>) -> A<f32>;`, `layout Stamped<T> { value: T, t: Instant<tick> }` and `layout QuatMsg { att: rot3<ieee f32, repr: quat> }`, and in its `policy` line `rot3.err_bound: 8ulp` (14); the input ports a task parameter names, with the element type the card states. No mode is declared (the program is the implicit single mode) unless `main.qz` declares modes. The prelude adapts to `main.qz`: it omits its `policy` line when `main.qz` writes a `policy` block (which then spreads `..std.policy` itself), its `runtime { .. }` block when `main.qz` writes a `runtime` block, the `pins.unused` entry of its `policy` line when the stanza comment says `# prelude: no unused` (decision N14-Q167; N14-Q195 made the former `unused pins:` line this policy entry), and it writes the runtime's `budget_timer` entry as `budget_timer: none assumed(because: "conformance fixture", expires: "2099-12-31")` when the stanza comment says `# prelude: no budget_timer` (a case under `policy { release.panic_sites: 0 }`, which 23.3 says a program with a `budget_timer` cannot reach), and its `supervise` line when `main.qz` writes a `supervise` root, when `main.qz` has no `every` or `on e` task and no handler that needs a leaf (21.4: the root would have no leaf, `Q37223 mode_without_live_leaf` on the implicit mode), or when the stanza comment says `# prelude: no root` (both runs); when `main.qz` declares modes it adds `task keepalive() { }`, `run keepalive() every 250ms budget 2us;` and `leaf keepalive;` in its root, so that no mode is without a live leaf except in the `Q37223 mode_without_live_leaf` case, and one `event <e>;` for each event that an `on` or `ignore` item of `main.qz` names, other than `fault_clear`. The mode fences write no `power` clause: no case writes `budget { duty: }` or an `energy` claim (20.6).
- Prelude `pwm` (named in the stanza comment `# prelude: pwm`): the prelude plus, in this order, `let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);`, `let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns);` and the same for `ph_b` (`g_bh`, `g_bl`, ch 2) and `ph_c` (`g_ch`, `g_cl`, ch 3), `let adc1 = board.adc1.take(trigger: tim1.update, offset: 0ns, sample_time: 0.5us);`, `let ia = adc1.ch(1).sense(from: board.i_a, bandwidth: 2kHz, alias_margin: 20dB);`, `let ib = adc1.ch(2).sense(from: board.i_b, bandwidth: 2kHz, alias_margin: 20dB);` (the G.1 lines).
- Board variants: a case that needs another board or a row names it in the stanza comment `# board: <board> + <row id>`; `<board>` is `esc_a` (default), `esc_a_io` (`esc_a` plus one peripheral of each kind on pins its `unused` line covers, which that line then no longer covers; decisions N14-Q165, N14-Q167): a push button `sw1` to ground on net `btn`, bound `as gpio.in_pu`; a push-pull LED net `led` bound `as gpio.out` with `safe(off: low)`; USART nets `uart1_tx`, `uart1_rx` to a header; an I2C bus `i2c1` (`sda1`, `scl1`, pull-ups on the logic rail) to a sensor part `imu` whose `level` interrupt output is net `imu_int` on an EXTI pin; the `drv` SPI nets `drv_sck`, `drv_mosi`, `drv_miso`, `drv_cs_n`; CAN nets `can1_tx`, `can1_rx` to a transceiver `xcvr`; a 32.768 kHz crystal `lse` on the LSE pins (the RTC clock); an analog input net `aux_in` (a divider from the logic rail) on an `adc2` pin with no `SenseChain`, the non-chain sensor whose `rails`, `noise`, `map` and `range` a program writes (decision N14-Q169); and one MCU pin in a `unused { }: nc;` line (so a program whose policy has no `pins.unused` is `Q07104 fact_unused_pin_policy_missing`). The fixture board file under `conformance/quartzite/_fixtures/` names the pins, each a row of the stm32g474 `af` table; a case cites nets, never pins, `esc_f` (the cuprite example with gates on FPGA pins and heartbeat net `board.hb`, t_hb_max 2.1 ms, t_hb_hold_off 20 ms) or `chiller_a` (a two-pump board for the fluorite `twin_pump` example (fluorite 8.5), timer `tim3`, net `pump_pwm` with `safe(off: low)`), and the fixture adds exactly that row with `proved_by quartzite:case.<unit>` (the case program is named `case`). A case whose source names `board.tim2` uses the `esc_a` variant that adds a capture timer `tim2`.
- Layer names the compiler stage of the base stage table (29.1: 0 fact DB, 1 CST/AST, 2 THIR typed, 3 context graph, 4 QMIR, 5 HAIR, 6 LIR, 8 link, 9 binary verifier) or the proving step of a CANON K3 role. `stage` in the stanza is the code's stage digit (CANON K30).
- Runner rule ([lithos 11.11](../../lithos/11_testing/11_11_conformance_suite.md)): a case passes when the refuse run emits exactly one diagnostic with that code at `at`, whose message contains every `message_contains` entry and whose witness fields match, and the accept run emits none of that code; other codes may appear in `accept/` only if listed in `allow`.


## Part A. Bug-class cards

### Q26502 saturation_unobserved -- the integrator that wound up (revises qz s34.6 B34.5)
Evidence: [A] ArduPilot@cea0812b8 (2013-07-02: "Limit Integrator wind-up when PID output is saturated"), [A] ArduPilot@80f8a28a6, [A] ArduPilot@e9fbf6db2.

C bug:
```c
i += ki * e * dt;                 // keeps integrating while the output is clamped
u = clamp(kp * e + i, -12, 12);   // i grows without bound; recovery overshoots
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>, pwm: Saturating<Pwm3>) {
    static integ: V<fixed<i16, frac: 11>> = 0V;
    let e = id_ref - (ia.read() orelse return);
    integ = integ + ki_ts * e;                  // integrates while pwm saturates
    pwm.duty(svm(kp * e + integ)) commit at tim1.update;
}
run current(ia, pwm) every 50us deadline 40us budget 18us;
```
Expected: `Q26502 saturation_unobserved`, layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles), at `src/main.qz:3:11`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>, pwm: Saturating<Pwm3>) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero;    // PidState default lifecycle (10.2, 34.0)
    let e = id_ref - (ia.read() orelse return);
    let v = std.control.pid(e, cfg_d, &st_d, pwm.sat);   // cfg_d.aw = back_calc(2Hz)
    pwm.duty(svm(v)) commit at tim1.update;
}
run current(ia, pwm) every 50us deadline 40us budget 18us;
```
Correct C:
```c
float u_raw = kp * e + i;
float u = clampf(u_raw, -12.0f, 12.0f);
i += (ki * e + kb * (u - u_raw)) * dt;   // back-calculation: the clamp feeds back into i
```
Why better: the clamp is a typed face of the PWM bundle, so an integrator downstream of it that ignores the face is a compile error instead of an overshoot found on the bench.

Test:
```toml
# prelude: pwm
schema = 1
code = "Q26502"
slug = "saturation_unobserved"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:3:11"
message_contains = ["integ", "Saturating"]
witness = {}
[accept]
allow = []
```

### Q26501 state_lifecycle_incomplete -- the integrator that remembered the last mode
Evidence: [A] ArduPilot@cb286f82 (entering Guided steered to the last held target because the target was not reset on mode entry); [A] PX4@77aaa2f6d (the first Offboard cycles followed a stale setpoint left by the previous mode).

C bug:
```c
void set_mode(mode_t m) { mode = m; }                  // pid_d.integ keeps the old mode's value
void current_loop(void) { u = pid_step(&pid_d, id_ref - i_d); }
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
mode boot entry { dormant [current]; on .arm -> align; }
mode align { on .aligned -> drive; on .disarm -> boot; }
mode drive { on .disarm -> boot; }
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>, pwm: Saturating<Pwm3>) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero on [mode.drive.entry, .disarm] -> init;
    let v = std.control.pid(id_ref - (ia.read() orelse return), cfg_d, &st_d, pwm.sat);
    pwm.duty(svm(v)) commit at tim1.update;
}
run current(ia, pwm) every 50us deadline 40us budget 18us;
```
Expected: `Q26501 state_lifecycle_incomplete`, layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles), at `src/main.qz:6:11`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
mode boot entry { dormant [current]; on .arm -> align; }
mode align { on .aligned -> drive; on .disarm -> boot; }
mode drive { on .disarm -> boot; }
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>, pwm: Saturating<Pwm3>) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero on [mode.align.entry, mode.drive.entry, .disarm] -> init;
    let v = std.control.pid(id_ref - (ia.read() orelse return), cfg_d, &st_d, pwm.sat);
    pwm.duty(svm(v)) commit at tim1.update;
}
run current(ia, pwm) every 50us deadline 40us budget 18us;
```
Correct C:
```c
void set_mode(mode_t m) { pid_reset(&pid_d); mode = m; }   // and in every other entry path
```
Why better: the reset list is checked against the mode graph, so adding a mode or an entry path cannot silently skip the reset.

Test:
```toml
# prelude: pwm
schema = 1
code = "Q26501"
slug = "state_lifecycle_incomplete"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:6:11"
message_contains = ["st_d", "mode.align.entry"]
witness = {}
[accept]
allow = []
```

### Q25508 nonfinite_into_state -- one NaN setpoint latched for the rest of the boot
Evidence: [A] PX4@7902349f7 (2026-10-10: one setpoint with a zero or NaN quaternion made the reference-model state NaN for the rest of the boot).

C bug:
```c
void on_setpoint(const float q[4]) { slerp(q_ref, q_ref, q, 0.1f); }   // a NaN in q stays in q_ref forever
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
task setpoint(cmd: Latest<QuatMsg>) {          // QuatMsg.att: rot3<ieee f32, repr: quat> from the bus
    static q_ref: rot3<f32, repr: quat> = .identity;
    let m = cmd.get() orelse return;
    q_ref = slerp(q_ref, m.att, 0.125);
}
run setpoint(q_cmd) every 4ms deadline 4ms budget 200us;
```
Expected: `Q25508 nonfinite_into_state`, layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles), at `src/main.qz:4:26`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
task setpoint(cmd: Latest<QuatMsg>) {
    static q_ref: rot3<f32, repr: quat> = .identity;
    let m = cmd.get() orelse return;
    let a = m.att.to(rot3<f32, repr: quat>, .check) orelse return;   // the trust-boundary gate (5 item 3)
    q_ref = slerp(q_ref, a, 0.125);
}
run setpoint(q_cmd) every 4ms deadline 4ms budget 200us;
```
Correct C:
```c
void on_setpoint(const float q[4]) {
    for (int k = 0; k < 4; k++) if (!isfinite(q[k])) return;
    slerp(q_ref, q_ref, q, 0.1f);
}
```
Why better: every path from a port into a `static` is found by the compiler, so a forgotten `isfinite` cannot exist.

Test:
```toml
schema = 1
code = "Q25508"
slug = "nonfinite_into_state"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:4:26"
message_contains = ["q_ref", "to(f32, .check)"]
witness = {}
[accept]
allow = []
```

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

### T20202 commit_point_missing -- the duty that landed mid-period
Evidence: [A] opentitan@b2a422bb (a duty switched at cycle end ignoring the phase delay could land mid-pulse), [A] opentitan@37602148 (parameters re-applied on any write), [A] litex@8383543 (width and period updates not atomic).

C bug:
```c
void speed_task(void) { TIM1->CCR1 = duty_a; }   // compare preload off: the new duty lands mid-period
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
task speed(cmd: Latest<pct<u16>>) {
    let d = cmd.get() orelse return;
    ph_a.duty(d);
}
run speed(duty_cmd) every 1ms deadline 1ms budget 50us;
```
Expected: `T20202 commit_point_missing`, layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles), at `src/main.qz:3:5`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
task speed(cmd: Latest<pct<u16>>) {
    let d = cmd.get() orelse return;
    ph_a.duty(d) commit at tim1.update;
}
run speed(duty_cmd) every 1ms deadline 1ms budget 50us;
```
Correct C:
```c
/* once at init: enable the compare preload of channel 1 so CCR1 is copied at the update event */
void speed_task(void) { TIM1->CCR1 = duty_a; }
```
Why better: the commit event is part of the write, and the compiler emits the preload setup, so the coherence bug class cannot be written.

Test:
```toml
# prelude: pwm
schema = 1
code = "T20202"
slug = "commit_point_missing"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:3:5"
message_contains = ["ph_a", "commit at"]
witness = {}
[accept]
allow = []
```

### Q33601 commit_group_split -- three phases updated in two periods
Evidence: [A] opentitan@b2a422bb, [A] litex@8383543 (multi-word PWM updates crossing as independent words).

C bug:
```c
TIM1->CCR1 = da; TIM1->CCR2 = db;   // an update event between these writes
TIM1->CCR3 = dc;                    // applies a and b one period before c
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero;
    let s = svm(std.control.pid(id_ref - (ia.read() orelse return), cfg_d, &st_d, pwm.sat));
    ph_a.duty(s[0]) commit at tim1.update;
    ph_b.duty(s[1]) commit at tim1.update;
    ph_c.duty(s[2]) commit at tim1.update;
}
run current(ia) every 50us deadline 40us budget 18us;
```
Expected: `Q33601 commit_group_split`, layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision), at `src/main.qz:5:5`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero;
    let s = svm(std.control.pid(id_ref - (ia.read() orelse return), cfg_d, &st_d, pwm.sat));
    pwm.duty(s) commit at tim1.update;
}
run current(ia) every 50us deadline 40us budget 18us;
```
Correct C:
```c
/* CCR1..3 are preloaded (OCxPE = 1): the three stores take effect together at the next update; no update-disable bit, which would drop the update's trigger output */
TIM1->CCR1 = da; TIM1->CCR2 = db; TIM1->CCR3 = dc;
```
Why better: the bundle is one value with one write, so a split write is refused instead of producing a one-period torque glitch.

Test:
```toml
# prelude: pwm
schema = 1
code = "Q33601"
slug = "commit_group_split"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:5:5"
message_contains = ["ph_a", "pwm"]
witness = {}
[accept]
allow = []
```

### Q34712 storm_unhandled -- the interrupt storm that starved the monitor
Evidence: [A] ArduPilot@17800322 (2026-10-03: a 4 MHz clock on a soft-serial EXTI line starved the RTOS timer, so the monitor thread never ran), [A] Betaflight@e5071ce4e (a latched NVIC IRQ re-entered without bound).

C bug:
```c
void EXTI9_5_IRQHandler(void) { softserial_edge(); }   // a noisy line runs this back to back; threads never run
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
source rx_edge: event(board.exti5) rate ..=9.6kHz;
fn on_edge() inside interrupt { }
rx_edge -> on_edge() budget 2us;
```
Expected: `Q34712 storm_unhandled`, layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision), at `src/main.qz:1:1`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
source rx_edge: event(board.exti5) rate ..=9.6kHz on .storm -> mask_for(1ms);
fn on_edge() inside interrupt { }
rx_edge -> on_edge() budget 2us;
```
Correct C:
```c
void EXTI9_5_IRQHandler(void) {
    uint32_t m = __get_BASEPRI(); __set_BASEPRI(TICK_PRI);   /* now(), 13.1: this core has no 64-bit load, so the tick is held off for the two loads */
    uint64_t s = tick_count << 16; __set_BASEPRI(m);         /* the stamp: the 64-bit tick count, as 48.16 */
    if (s + TOL < next_ok) {                                 /* ahead of the declared rate */
        EXTI->IMR1 &= ~EXTI_IMR1_IM5; arm_unmask(1); return; /* refuse: mask the line; 1 ms later the tick clears its pending bit, then unmasks it */
    }
    next_ok = (s > next_ok ? s : next_ok) + GAP;             /* next_ok: static uint64_t, 8 B (27.4a) */
    softserial_edge();
}
/* GAP = g_min / q.hi and TOL = (j + q.hi) / q.hi, in ticks x 65536, GAP rounded down and TOL up (21.3);
   no legal edge is refused and at most A(t) bodies run. arm_unmask(1) has the tick run, 1 ms later,
   EXTI->PR1 = EXTI_PR1_PIF5; EXTI->IMR1 |= EXTI_IMR1_IM5; in that order: an edge latched under the mask
   is dropped, never stamped late (21.3) */
```
Why better: arrival ahead of the declared rate is a fault class with a required handler; the check runs in the line's own entry and masks the line at the first arrival it refuses, so no level can starve it, and every row below is charged a bound the entry enforces.

Test:
```toml
schema = 1
code = "Q34712"
slug = "storm_unhandled"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:1:1"
message_contains = ["rx_edge", "storm"]
witness = {}
[accept]
allow = []
```

### C53701 settle_window -- the current sample taken before the amplifier settled
Evidence: [A] moteus@cfc363d (2026-05-07: reducing the sample time without the CSA settling regressed the default modulation depth).

C bug:
```c
#define DUTY_MAX 0.95f   /* the low-side window at 0.95 is 1.15 us; the CSA needs 2.26 us of window (2.76 us of settle and sample, 0.5 us of it after the valley) */
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 95%);
task current(ia: Sensor<auto>, pwm: Saturating<Pwm3>) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero;
    let v = std.control.pid(id_ref - (ia.read() orelse return), cfg_d, &st_d, pwm.sat);
    pwm.duty(svm(v)) commit at tim1.update;
}
run current(ia, pwm) every 50us deadline 40us budget 18us;
```
Expected: `C53701 settle_window`, layer: quartzite proving step as the CANON K6a commit owner (cuprite-owned row; the code's stage digit is cuprite's), CANON K2, at `src/main.qz:1:43`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>, pwm: Saturating<Pwm3>) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero;
    let v = std.control.pid(id_ref - (ia.read() orelse return), cfg_d, &st_d, pwm.sat);
    pwm.duty(svm(v)) commit at tim1.update;
}
run current(ia, pwm) every 50us deadline 40us budget 18us;
```
Correct C:
```c
#define DUTY_MAX 0.88f   /* 1 - (t_valid + t_dead) * 2 * f_pwm with the sample ending 0.5 us after the valley, recomputed by hand for every gain and sample time */
```
Why better: the window is a cuprite row proved from the take, the sense chain and the clamp, so a sample-time or gain change re-proves it instead of regressing silently.

Test:
```toml
# prelude: pwm
# board: esc_a + cuprite:esc_a.duty_max.i_a
schema = 1
code = "C53701"
slug = "settle_window"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:1:43"
message_contains = ["duty_max", "i_a"]
witness = {duty_max = "0.95", window = "1.15us", need = "2.26us"}
[accept]
allow = []
```

### C53702 regen_latency -- the over-voltage trip behind a filter
Evidence: [A] moteus@49eccf6 (the bus-voltage filter delay let a sharp regeneration pulse exceed the over-voltage limit).

C bug:
```c
vbus_f += 0.02f * (vbus - vbus_f);   /* about 1 ms filter at 20 us */
if (vbus_f > V_OV) brake_on();       /* the filter delays the trip past the bus limit */
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 95ns..=105ns);
let adc2 = board.adc2.take(continuous, sample_time: 0.5us); sensor vbus: adc adc2.ch(3) from board.v_bus bandwidth 5kHz alias_margin 20dB;   // free-running, as G.1 (one line, so the stanza's `at` keeps its line)
task regen(vbus: Sensor<auto>, brake: Pwm) {
    static vbus_f: V<f32> = 0V;
    let v = vbus.read() orelse return;
    vbus_f = vbus_f + 0.02 * (v - vbus_f);
if vbus_f > 31.2V { brake.duty(100%) commit at tim1.update; }
}
run regen(vbus, brake) every 20us deadline 20us budget 4us;
progress vbus_clamp: on v_bus within 125us when v_bus > 31.2V;
```
Expected: `C53702 regen_latency`, layer: quartzite proving step as the prover of the H14 `progress` row (cuprite-owned, CANON K4; stage digit cuprite's), at `src/main.qz:11:1`. By 12.7 the accept program's latency is 20 + 20 + 50 (one update per carrier period: `repeat` defaults to 1, 5.1a rule 10) + 31.8 + 1.1 = 122.9 us against the row's 125 us.

Correct quartzite (`accept/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 95ns..=105ns);
let adc2 = board.adc2.take(continuous, sample_time: 0.5us); sensor vbus: adc adc2.ch(3) from board.v_bus bandwidth 5kHz alias_margin 20dB;   // free-running, as G.1 (one line, so the stanza's `at` keeps its line)
task regen(vbus: Sensor<auto>, brake: Pwm) {
    let v = vbus.read() orelse return;
if v.hi > 31.2V { brake.duty(100%) commit at tim1.update; } else if v.lo < 30.5V { brake.duty(0%) commit at tim1.update; }   // trip on .hi at the row's `when` level, release on .lo above the 30V supply top (guard rule, cuprite 7.5 H14; 12.7); a filter only for telemetry
}
run regen(vbus, brake) every 20us deadline 20us budget 4us;
progress vbus_clamp: on v_bus within 125us when v_bus > 31.2V;
```
Correct C:
```c
if (vbus > V_OV) brake_on();          /* trip on the raw sample: latency = one ADC period + ISR */
vbus_f += 0.02f * (vbus - vbus_f);    /* filtered value for telemetry only */
```
Why better: the filter state is on the detection path the response-time proof walks, so its delay counts against the 125 us bound. The note `sink_polarity` (cuprite 7.5 guard rule, decision N14-C28) is the same refusal for the accept program with `out:` and `out_n:` exchanged on the brake channel (the main output on the bypass switch).

Test:
```toml
# board: esc_a + cuprite:esc_a.progress.vbus_clamp
schema = 1
code = "C53702"
slug = "regen_latency"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:11:1"
message_contains = ["vbus_clamp", "vbus_f"]
witness = {bound = "125us"}
[accept]
allow = []
```

### C53703 dead_time_short -- the brake channel with the phase channels' dead time
Evidence: [A] ODrive@1734f86 and [A] ODrive@f3a484d (brake-resistor dead-time violation check and a polarity bug).

C bug:
```c
set_deadtime(BRAKE_CH, 40);   /* ns, copied from the phase channels; the brake FETs turn off slower: shoot-through */
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 40ns..=50ns);
task regen(brake: Pwm) { brake.duty(0%) commit at tim1.update; }
run regen(brake) every 20us deadline 20us budget 4us;
```
Expected: `C53703 dead_time_short`, layer: quartzite proving step as the CANON K6a commit owner (cuprite-owned row; the code's stage digit is cuprite's), CANON K6b, at `src/main.qz:2:77`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 95ns..=105ns);
task regen(brake: Pwm) { brake.duty(0%) commit at tim1.update; }
run regen(brake) every 20us deadline 20us budget 4us;
```
Correct C:
```c
set_deadtime(BRAKE_CH, 100);  /* from the brake FETs' t_d_off + t_f - t_d_on + driver skew + margin, worked by hand */
```
Why better: the brake chopper is a bridge with its own derived dead-time row, so its channel is proved against its own FETs, not the phase FETs.

Test:
```toml
# board: esc_a + cuprite:esc_a.brake_a.dead_time
schema = 1
code = "C53703"
slug = "dead_time_short"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:2:77"
message_contains = ["brake_a", "t_dead_ctl"]
witness = {}
[accept]
allow = []
```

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

### Q17204 cal_relaxation_unexpired -- the current limit switched off for calibration
Evidence: [A] ODrive@a6587f8 (overcurrent during motor calibration; the fix ignored the current limit during calibration).

C bug:
```c
if (state != CALIBRATING && i > I_LIM) fault();   /* "for now we just ignore the current limit during calibration" */
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
mode boot entry { on .cal -> cal; on .arm -> drive; }
mode cal {
    relax i_bound: norm(i_dq) <= 45A assumed(cal_relaxation, because: "alignment overshoot", expires: "2027-06-30");
    on .cal_done -> boot;
}
mode drive { on .disarm -> boot; }
require i_bound: norm(i_dq) <= 30A observe [i_dq];
policy { ..std.policy, task.deadline: period, startup.identity: check, waivers: 1 }
```
Expected: `Q17204 cal_relaxation_unexpired`, layer: quartzite stage 1 (CST/AST: policy and waiver forms), at `src/main.qz:3:94`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
mode boot entry { on .cal -> cal; on .arm -> drive; }
mode cal {
    relax i_bound: norm(i_dq) <= 45A assumed(cal_relaxation, because: "alignment overshoot", expires: on mode_exit);
    on .cal_done -> boot;
}
mode drive { on .disarm -> boot; }
require i_bound: norm(i_dq) <= 30A observe [i_dq];
policy { ..std.policy, task.deadline: period, startup.identity: check, waivers: 1 }
```
Correct C:
```c
float lim = (state == CALIBRATING) ? I_LIM_CAL : I_LIM;   /* restored on every exit path, faults included */
if (i > lim) fault();
```
Why better: the relaxation is a counted waiver bounded by the mode, so it is visible in the build report and cannot outlive calibration.

Test:
```toml
schema = 1
code = "Q17204"
slug = "cal_relaxation_unexpired"
emitter = "quartzite"
stage = 1
[[refuse]]
at = "src/main.qz:3:94"
message_contains = ["i_bound", "on mode_exit"]
witness = {}
[accept]
allow = []
```

### Q33107 alive_before_validation -- the link kept alive by garbage
Evidence: [A] PX4@6d2620a41 (offboard liveness refreshed by messages whose payload was not valid, so the loss failsafe never triggered).

C bug:
```c
void on_offboard(const msg_t *m) {
    last_offboard_ms = now_ms();          /* liveness refreshed before the payload is checked */
    apply_thrust(m->thrust);              /* NaN thrust; the failsafe never fires */
}
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
task offboard(cmd: Latest<SetpointMsg>) {     // SetpointMsg.thrust: ieee f32 from the bus
    static thrust_ref: f32 = 0.0;
    let m = cmd.get() orelse return;
    alive;
    let t = m.thrust.to(f32, .check) orelse return;
    thrust_ref = t;
}
run offboard(sp_cmd) every 20ms deadline 20ms budget 200us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf offboard within 100ms; }
```
Expected: `Q33107 alive_before_validation`, layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision), at `src/main.qz:4:5`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
task offboard(cmd: Latest<SetpointMsg>) {
    static thrust_ref: f32 = 0.0;
    let m = cmd.get() orelse return;
    let t = m.thrust.to(f32, .check) orelse return;
    thrust_ref = t;
    alive;
}
run offboard(sp_cmd) every 20ms deadline 20ms budget 200us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf offboard within 100ms; }
```
Correct C:
```c
void on_offboard(const msg_t *m) {
    if (!isfinite(m->thrust)) return;
    apply_thrust(m->thrust);
    last_offboard_ms = now_ms();
}
```
Why better: liveness is a report placed after validation, checked on every path, so the watchdog sees the loss of good data, not only the loss of bytes.

Test:
```toml
schema = 1
code = "Q33107"
slug = "alive_before_validation"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:4:5"
message_contains = ["offboard", "alive"]
witness = {}
[accept]
allow = []
```

## Part B. Three-line cards

### Q34815 event_rate_unbounded
Rule: an external-edge or event-domain `source` (`domain angle(..)` or `domain speed(..)`) without `max_rate` (20.1, 21.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
source crank: event(board.tim2.capture) domain angle(marks: 60, gap: 2) on .storm -> escalate;
task injection(crank: event) { }
run injection(crank) at angle 10deg before tdc budget 40us;
```
Fix (`accept/`): write `rate ..=7000rpm` before `on .storm` on the `source` line (fixture board variant with `tim2`).

Test:
```toml
schema = 1
code = "Q34815"
slug = "event_rate_unbounded"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:1:1"
message_contains = ["crank", "max_rate"]
witness = {}
[accept]
allow = []
```

### Q34713 storm_stamp_unavailable
Rule: an external-edge `source` with `on_storm` whose arrival check has no stamp: the tick that advances the 64-bit count is not `periodic`, or its row is not above the vector's (21.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
source ir_edge: event(board.exti5) rate ..=115kHz on .storm -> mask_for(1ms);
fn on_ir() inside interrupt { }
ir_edge -> on_ir() budget 2us;
```
Fix (`accept/`): write `rate ..=9.6kHz` on the `source` line (at 115 kHz the vector's deadline, 8.696 us, is not longer than the prelude tick's 10 us period; at 9.6 kHz it is 104.2 us and the vector sits below the tick). The accept case is a 9.6 kHz sender: a line that really runs at 115 kHz keeps its `max_rate` and raises the tick above it, or writes `every >= d` on the arrow (21.3).

Test:
```toml
schema = 1
code = "Q34713"
slug = "storm_stamp_unavailable"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:1:1"
message_contains = ["ir_edge", "tick"]
witness = {}
[accept]
allow = []
```

### C53706 sense_fact_restated
Rule: a sensor bound `from board.<chain>` that authors a field the cuprite `sense_chain` carry exports (6). Layer: quartzite stage 0 (fact DB: reader check at the sensor binding, CANON K3; stage digit cuprite's).

Refusing source (`refuse/src/main.qz`):
```quartzite
let vbus = board.adc2.ch(3).sense(from: board.v_bus, range: 0V..=60V, bandwidth: 5kHz, alias_margin: 20dB);
task mon(vbus: Sensor<auto>) { let v = vbus.read() orelse return; }
run mon(vbus) every 20us deadline 20us budget 4us;
```
Fix (`accept/`): delete `range 0V..=60V`; the range is read from the chain.

Test:
```toml
schema = 1
code = "C53706"
slug = "sense_fact_restated"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:1:52"
message_contains = ["range", "v_bus"]
witness = {}
[accept]
allow = []
```

### Q33309 supply_event_unhandled
Rule: the board exports the `supply_event` `brownout` (`SupplyEvent@1`) and the program has no `fuses { bod: }` level (12.7). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
mode boot entry { on .arm -> drive; }
mode drive { on .disarm -> boot; }
mode safe_m safe { }
```
Fix (`accept/`): add `fuses { bod: 2.8V }` (an option-byte reset level of the part, 16.1).

Test:
```toml
# board: esc_a whose `vin` takes `supply_event` from a user-supplied pack with one row, `brownout` (cuprite 7.4)
schema = 1
code = "Q33309"
slug = "supply_event_unhandled"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:1:1"
message_contains = ["brownout"]
witness = {}
[accept]
allow = []
```

### Q27002 pin_pull_cleared
Rule: a program reconfigures, or writes the pull or mode field of, a pin the board binds `as gpio.in_pu` or `as gpio.in_pd` (5.1 Internal pulls, decision N14-Q165). Layer: quartzite stage 2 (THIR, typed). Board: `esc_a_io`.

Refusing source (`refuse/src/main.qz`):
```quartzite
let held = board.btn.output(initial: false);     // re-takes a pin the board binds as gpio.in_pu
```
Fix (`accept/`): keep the pin as the `Pin[Input]` it arrives as:
```quartzite
let held = board.btn;                             // arrives as Input with its pull-up (5.1)
```

Test:
```toml
# board: esc_a_io
schema = 1
code = "Q27002"
slug = "pin_pull_cleared"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:1:12"
message_contains = ["btn", "gpio.in_pu"]
witness = {}
[accept]
allow = []
```

### Q27303 claim_cal_dependent
Rule: a claim that holds for only part of a calibration field's declared interval (25.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
calibration motor_cal at flash.cal_page version 1 compat backward checksum crc32 switch page_flip on_invalid safe_hold { ki: f32 in 0..=200 from external("tuning") }
require i_bound: norm(i_dq) <= 30A observe [i_dq];      // refuted for ki above 150 in the fixture plant
mode normal entry { }
mode safe_hold safe { }
```
Fix (`accept/`): narrow the field to `ki: f32 in 0..=150 from external("tuning")`.

Test:
```toml
schema = 1
code = "Q27303"
slug = "claim_cal_dependent"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:1"
message_contains = ["i_bound", "ki"]
witness = {}
[accept]
allow = []
```

### Q88004 ecc_unsupported
Rule: an `ecc` store qualifier on a profile that declares no ECC RAM (25.2). Layer: quartzite stage 8 (link: placement).

Refusing source (`refuse/src/main.qz`):
```quartzite
task log() { static hist: [64]A ecc = .zero; }
```
Fix (`accept/`): drop `ecc`, or use `mirrored(complement)`.

Test:
```toml
schema = 1
code = "Q88004"
slug = "ecc_unsupported"
emitter = "quartzite"
stage = 8
[[refuse]]
at = "src/main.qz:1:32"
message_contains = ["hist", "ECC"]
witness = {}
[accept]
allow = []
```

### Q88005 region_overlap
Rule: an `extern region` that overlaps the memory map or a generated section (25.2). Layer: quartzite stage 8 (link: placement). The region is declared in a package fact file (25.2), so the case's refusing file is `refuse/src/boot.qzp` and its `main.qz` is empty.

Refusing source (`refuse/src/boot.qzp`):
```qzp
extern region boot_cfg: flash[0x0800_0000..0x0800_0800] owner external("bootloader") { read }
```
Fix (`accept/`): place it on the fixture's free page: `flash[0x0807_F800..0x0808_0000]`.

Test:
```toml
schema = 1
code = "Q88005"
slug = "region_overlap"
emitter = "quartzite"
stage = 8
[[refuse]]
at = "src/boot.qzp:1:1"
message_contains = ["boot_cfg", "overlap"]
witness = {}
[accept]
allow = []
```

### Q18208 mutant_survived
Rule: a mutant of the program (bound, comparison or constant) that no test or claim kills (28.5). Layer: quartzite stage 1 (build report of the mutation suite).

Refusing source (`refuse/src/main.qz`):
```quartzite
require i_bound: norm(i_dq) <= 30A observe [i_dq];
suite safety { mutate: [limits, comparisons, constants], kill_min: 100% }    // the fixture's only test drives 10 A
```
Fix (`accept/`): add the fixture test `t_overcurrent` that drives 30.1 A and expects the fault.

Test:
```toml
schema = 1
code = "Q18208"
slug = "mutant_survived"
emitter = "quartzite"
stage = 1
[[refuse]]
at = "src/main.qz:2:1"
message_contains = ["i_bound", "30A"]
witness = {}
[accept]
allow = []
```

### Q18209 check_not_run
Rule: a required check whose executed count is 0 (27.4). Layer: quartzite stage 1 (build report).

Refusing source (`refuse/src/main.qz`):
```quartzite
suite numerics { b2b: .bitexact, on: [] }
```
Fix (`accept/`): name the observables: `b2b: .bitexact, on: [i_dq, duty_abc]`.

Test:
```toml
schema = 1
code = "Q18209"
slug = "check_not_run"
emitter = "quartzite"
stage = 1
[[refuse]]
at = "src/main.qz:1:1"
message_contains = ["b2b", "0"]
witness = {}
[accept]
allow = []
```

### Q44302 release_eps_breach
Rule: the release image differs from the host build by more than the `rel_eps` terms allow (35.4, 39.1a). Layer: quartzite stage 4 (release relation against the run results).

Refusing source (`refuse/src/main.qz`):
```quartzite
unmodelled rel_eps { a6: param on i_dq = band(+-0.001A) source("authored") retire: twin }
variant release within(rel_eps);       // fixture TestResult@2: twin vs sim differ by 0.004 A
```
Fix (`accept/`): the band of the error analysis: `band(+-0.005A) source("rounding analysis, f32 ulp x op count")`.

Test:
```toml
schema = 1
code = "Q44302"
slug = "release_eps_breach"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:2:1"
message_contains = ["rel_eps", "a6"]
witness = {}
[accept]
allow = []
```

### Q26503 aw_kind_reserved
Rule: the anti-windup kind `conditional` (reserved, CANON K28) (34.0). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const cfg_c: PidCfg<A, V> = PidCfg(kp: 0.8[V/A], ki: 120[V/(A*s)], kd: 0[V*s/A], d_filter: .identity, aw: conditional, limits: -12V..=12V);
```
Fix (`accept/`): `aw: back_calc(2Hz)` or `aw: clamp`.

Test:
```toml
schema = 1
code = "Q26503"
slug = "aw_kind_reserved"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:1:107"
message_contains = ["conditional"]
witness = {}
[accept]
allow = []
```

### Q25510 b2b_ulp_on_recurrent_state
Rule: `b2b within n ulp` on a recurrent f32 observable (CANON K19) (28.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
task att() { static q_ref: rot3<f32, repr: quat> = .identity; }
suite numerics { b2b within 4 ulp on [att.q_ref] }
```
Fix (`accept/`): `b2b within(a6) on [att.q_ref]` with an authored `a6` band (28.1).

Test:
```toml
schema = 1
code = "Q25510"
slug = "b2b_ulp_on_recurrent_state"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:39"
message_contains = ["q_ref", "recurrent"]
witness = {}
[accept]
allow = []
```

### Q34245 loop_bound_hit_unhandled
Rule: a bounded loop in a deadline task whose bound-hit exit is neither handled nor waived (CANON K29). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task solve() {
    var err: A = 1A;
    while err > 1mA bound 16 { err = refine(err); }
}
run solve() every 1ms deadline 1ms budget 50us;
```
Fix (`accept/`): `while err > 1mA bound 16 assumed(benign, because: "converges in 6 steps on the declared range") { .. }`.

Test:
```toml
schema = 1
code = "Q34245"
slug = "loop_bound_hit_unhandled"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:5"
message_contains = ["bound 16"]
witness = {}
[accept]
allow = []
```

### Q33106 heartbeat_unrooted
Rule: a heartbeat net written anywhere other than the supervision root (21.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task blink() { board.hb.toggle(); }
run blink() every 1ms deadline 1ms budget 5us;
supervise root: Watchdog(board.iwdg) every 250ms heartbeat board.hb every 1ms startup 1.5s window 50% { leaf blink within 2ms; }
```
Fix (`accept/`): delete `board.hb.toggle();` (the root's `heartbeat` clause beats `hb`).

Test:
```toml
# board: esc_f + cuprite:esc_f.heartbeat
schema = 1
code = "Q33106"
slug = "heartbeat_unrooted"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:1:16"
message_contains = ["hb", "root"]
witness = {}
[accept]
allow = []
```

### C53807 panic_path_slow
Rule: CU-B2 row 1 refuted: with `break: .idle_levels` no break path is admitted, so the IWDG fallback bound exceeds `t_bridge_off_max` (23.5). Layer: quartzite proving step as the CANON K6a commit owner (cuprite-owned row; the code's stage digit is cuprite's), CANON K37 row 1.

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .idle_levels);
let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns);
task current(ph_a: Pwm) { ph_a.duty(0%) commit at tim1.update; }
run current(ph_a) every 50us deadline 40us budget 18us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf current; }
```
Fix (`accept/`): `break: .outputs_disabled`.

Test:
```toml
# board: esc_a + cuprite:esc_a.hard_fault
schema = 1
code = "C53807"
slug = "panic_path_slow"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:1:71"
message_contains = ["hard_fault", "idle_levels"]
witness = {bound = "8ms"}
[accept]
allow = []
```

### C53809 heartbeat_contract_unmet
Rule: CU-B2 row 2 refuted: `2 * d_hb + hb_jitter` exceeds `t_hb_max` (2.1 ms on the fixture) (21.4). Layer: quartzite proving step of the supervision root (cuprite-owned CANON K37 row 2; stage digit cuprite's).

Refusing source (`refuse/src/main.qz`):
```quartzite
task bus() { }
run bus() every 1ms deadline 1ms budget 100us;
supervise root: Watchdog(board.iwdg) every 250ms heartbeat board.hb every 2ms startup 1.5s window 50% { leaf bus within 2ms; }
```
Fix (`accept/`): `heartbeat board.hb every 1ms`.

Test:
```toml
# board: esc_f + cuprite:esc_f.heartbeat
schema = 1
code = "C53809"
slug = "heartbeat_contract_unmet"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:3:75"
message_contains = ["heartbeat", "t_hb_max"]
witness = {bound = "2.1ms"}
[accept]
allow = []
```

### F50607 speed_sync_refuted
Rule: the `speed_sync` row is refuted: a mode outside the row's `in_modes` list drives the pump speed inputs (N14-F21; the other leg is the one driving port dormant in a mode the row names) (6). Layer: quartzite proving step as the prover of the fluorite `speed_sync` row (fluorite-owned, CANON K65; stage digit fluorite's).

Refusing source (`refuse/src/main.qz`):
```quartzite
mode pumping entry { on .defrost -> defrost; }
mode defrost { on .done -> pumping; }
let tim3 = board.tim3.take(at: 25kHz +/- 1%, count: .edge, break: .outputs_disabled);
let pumps = tim3.ch(1).pwm(out: board.pump_pwm);      // net pump_pwm feeds the speed inputs of p2 and p3
task pump_ctl(cmd: Latest<pct<u16>>) { let d = cmd.get() orelse return; pumps.duty(d) commit at tim3.update; }
run pump_ctl(pump_cmd) every 10ms deadline 10ms budget 50us;
```
Fix (`accept/`): write `dormant [pump_ctl];` in `defrost` (`mode defrost { dormant [pump_ctl]; on .done -> pumping; }`), so only `pumping` releases `pump_ctl` (its channel keeps its last duty in `defrost`, 20.6).

Test:
```toml
# board: chiller_a + fluorite:twin_pump.speed_sync.loop.p2 in_modes [pumping]
schema = 1
code = "F50607"
slug = "speed_sync_refuted"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:2:6"
message_contains = ["speed_sync", "defrost"]
witness = {}
[accept]
allow = []
```

### Q43015 dead_time_missing
Rule: a complementary channel (`out_n:`) without `dead_time:` (5.1a rule 3). Layer: quartzite stage 4 (QMIR: resources and takes).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh);
```
Fix (`accept/`): add `dead_time: 95ns..=105ns`.

Test:
```toml
schema = 1
code = "Q43015"
slug = "dead_time_missing"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:2:46"
message_contains = ["out_n", "dead_time"]
witness = {}
[accept]
allow = []
```

### Q43016 pwm_rate_unrepresentable
Rule: no representable carrier frequency inside the take's `at:` interval (5.1a rule 1; fixture timer clock 170 MHz, center counting: 20000.0 Hz and 20004.7 Hz are the neighbours). Layer: quartzite stage 4 (QMIR: resources and takes).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20000.1Hz..=20000.2Hz, count: .center, break: .outputs_disabled);
```
Fix (`accept/`): `at: 20kHz +/- 0.5%`.

Test:
```toml
schema = 1
code = "Q43016"
slug = "pwm_rate_unrepresentable"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:1:32"
message_contains = ["at", "20000"]
witness = {}
[accept]
allow = []
```

### Q43017 dead_time_unrepresentable
Rule: no representable dead time inside the channel's `dead_time:` interval (5.1a rule 1; one tick is 5.9 ns at 170 MHz). Layer: quartzite stage 4 (QMIR: resources and takes).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 2ns..=3ns);
```
Fix (`accept/`): `dead_time: 95ns..=105ns`.

Test:
```toml
schema = 1
code = "Q43017"
slug = "dead_time_unrepresentable"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:2:77"
message_contains = ["dead_time", "2ns"]
witness = {}
[accept]
allow = []
```

### Q43018 sample_time_not_in_facet
Rule: an ADC take whose `sample_time:` is not one of the facet's `t_sample_options` (5.1a rule 8). Layer: quartzite stage 4 (QMIR: resources and takes).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let adc1 = board.adc1.take(trigger: tim1.update, offset: 0ns, sample_time: 0.3us);
```
Fix (`accept/`): `sample_time: 0.5us` (a facet option).

Test:
```toml
schema = 1
code = "Q43018"
slug = "sample_time_not_in_facet"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:2:76"
message_contains = ["sample_time", "0.3us"]
witness = {}
[accept]
allow = []
```

### Q37202 decision_watchdog_missing
Rule: `every` tasks and no `supervise` declaration while `std.policy` sets `supervision.watchdog: required` (21.4); a program with a root that names no leaf for a task is `Q37210 unsupervised_context` instead. Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task sampler() { }
run sampler() every 1ms deadline 1ms budget 20us;
```
Fix (`accept/`): append `supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf sampler; }` (the root of 21.4 on the fixture's `iwdg`; the alive bound of `sampler` is derived).

Test:
```toml
schema = 1
# prelude: no root
code = "Q37202"
slug = "decision_watchdog_missing"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:2:1"
message_contains = ["sampler", "supervise", "supervision.watchdog: optional"]
witness = {}
[accept]
allow = []
```

## Report cases

A report case (lithos 11.11, `conformance/quartzite/reports/<name>/`) has no code: its `expect_report.txt` holds the report lines named here, with byte and word figures masked.

| Case | Workspace | Lines held |
| --- | --- | --- |
| `g0a` | App G.0a on the fixture `_fixtures/blinky_r2/` | `runtime: baseline (no generated context)`; `levels 0 of 4`; the `floor` row with `crt0: none`, `stack guard via: bound only (no check point)` and `reset cause: not latched (bound, never read)` |
| `g0b` | App G.0b on the fixture `_fixtures/blinky_r1/` | `runtime: supervision (carried by beat, n = 4)`; `levels 1 of 4`; `stack guard via: canary (mpu absent)`; `waivers 1` |
| `g0c` | App G.0c on the same fixture | `runtime: tick, 1 level, monitor, supervision`; `levels 3 of 4`; `stack guard via: canary (mpu absent)` |
| `never_both_sleep_entry` | the firmware of lithos 14.5.8 (`fw/sensor_fw.qz`), once as printed (`idle: wfi`) and once with `idle: sleep(stop1)` and no `power_modes` carry bound | as printed: `imu_off_in_stop proved` (20.6, rule (b) alone); with the sleep entry: `imu_off_in_stop unproved: missing_fact`, and the release is refused `R26301 export_unproved`; with the sleep entry and the proof line's operands swapped: `imu_off_in_stop unproved: missing_fact`; with the sleep entry, a bound `power_modes` carry and one mode whose `power` row maps `u3` to `normal`: `imu_off_in_stop refuted` (rule (b) fails; the witness is that mode and `idle: sleep(stop1)`), and the release is refused `R26302 export_refuted_or_undergraded` (20.6) |
## Part C. Codes cited here whose case belongs to another emitter

These codes appear in this spec but are emitted by the kernel ledger join, the kernel checks or the test runner (CANON K3); their cases live under the directory of the code's letter (lithos 11.11 rule 2) and use a quartzite program as the triggering workspace where the trigger is quartzite's; `T50403 induced_delay_exceeded` alone is emitted by quartzite, the product whose loop it is, and its case lives under `conformance/quartzite/` (lithos 11.5, 11.11).

| Code | Emitter | Quartzite trigger in the case workspace |
|---|---|---|
| `C53722 dead_time_unproved` | kernel ledger join | `esc_a + cuprite:esc_a.bridge_a.dead_time` with a program that takes no channel on `bridge_a`'s gate pins (no proof) |
| `C53723 regen_latency_unproved` | kernel ledger join | `esc_a + cuprite:esc_a.progress.vbus_clamp` with a program that has no `progress vbus_clamp` claim |
| `C53724 settle_window_unproved` | kernel ledger join | `esc_a + cuprite:esc_a.duty_max.i_a` with a program that takes no ADC for `i_a` |
| `C53808 panic_path_unproved` | kernel ledger join | `esc_f + cuprite:esc_f.heartbeat` with a root that has no `heartbeat` clause |
| `F50608 speed_sync_unproved` | kernel ledger join | `chiller_a + fluorite:twin_pump.speed_sync.loop.p2` with a program that drives no pump port |
| `R26332 fit_unpinned` | kernel | `plant drive = cuprite:esc_a.drive_a;` (no `#fit=`) |
| `R26333 plant_edit_same_fit` | kernel | a plant body edited while the program keeps `#fit=2` |
| `R26324 eps_unaccounted` | kernel | `variant release within(rel_eps);` with an empty `unmodelled rel_eps { }` |
| `R26320 relation_direction` | kernel | a `side plant` model written in a quartzite file |
| `R26325 claim_not_transferable` | kernel | a `progress` claim required at a rung above `sim` in v0 |
| `R26327 widening_unretirable`, `R26328 widening_zero`, `R26326 fit_escapes_envelope`, `R26329 structure_change_in_fit_chain`, `R26330 narrow_not_enclosed`, `R26331 fit_serials_short`, `R26336 premise_reason_unchecked` | kernel | the `rel_eps` terms of G.1 with the one defect each code names |
| `R26204 proof_hand_written`, `R26205 carry_cycle`, `R26337 computed_from_missing` | kernel | the G.1 workspace with a hand-edited, cyclic or `computed_from`-less carry |
| `T50403 induced_delay_exceeded` | quartzite, the product whose loop it is (lithos 11.5) | the G.1 program under a co-simulation whose master-induced loop delay exceeds the delay the design was proved against (21.3) |
| `T50404 residual_open_at_level`, `T50405 fidelity_requirement_unmet`, `T50407 b2b_mismatch`, `T50603 spent_data_leak`, `T50801 replay_closed_loop`, `T50802 retire_unreproduced`, `T50803 retire_uncovered`, `T50804 engine_unpinned_for_retire`, `T50805 lowering_field_missing` | test runner (`lithos test`) | the G.1 program under the run the code names (28.1, 28.5) |

`Q44301 refines_counterexample` and `Q44303 model_mode_unreachable` are reserved for v0.5 (CANON K18) and get their cases with the v0.5 `model` form; no v0 workspace can emit them.
