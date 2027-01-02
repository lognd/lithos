# 14.5 First vertical slice: the BLDC three-phase inverter

Status: current

Up: [14 Implementation plan](README.md) | Prev: [14.4 Interface contracts](14_4_interface_contracts.md) | Next: [14.6 Release plan and versioning](14_6_release_plan_and_versioning.md)

## 14.5.1 Why this slice (U-D38)

Blinky exercises one product. The inverter exercises every rule the fidelity ladder rests on: the ADC sample-window row (CANON K2), the dead-time split (K6), the panic path (K37), the regeneration `progress` row, staleness and re-derivation (K32, K33), the cycle check (K36), fits and narrowing (K5, K17), result levels (K12) and the release record. The cuprite, quartzite and galena specifications converge on this design and use its numbers (CANON K14: 20 kHz center-aligned PWM, CSA gain 20, `t_sample` 0.5 us, `t_dead_ctl` about 0.1 us; `duty_max_allowed` 0.906 before identification, 0.951 at the model value, for the quartzite take that exports the hold instant; 0.886 and 0.931 for an RTL sampler with `lead: 0s`, CANON K2).

Slice 1 (toolchain 0.1) is MCU-timer PWM: cuprite plus quartzite, no galena, hematite or fluorite. Slice 2 (toolchain 0.2) adds the FPGA variant `esc_f` (galena RTL PWM and heartbeat, K37 row 2), a hematite rotor and a fluorite thermal system, and turns the release verdict of the `esc_a` configuration to `passed` (`esc_f` is checked and built in v0 and refused at release, 14.5.7).

**The slice is the acceptance test of the handoff.** If an expected line below cannot be produced from this specification alone, the specification is defective, not the slice. Owner of the workspace and its expectations: T43; every product task's done-criteria include its share of these lines ([14.3](14_3_work_breakdown.md)).

## 14.5.2 Workspace `examples/bldc_esc/`

```
examples/bldc_esc/
  lithos.toml
  lithos.lock                        committed: [packages] for the five [dependencies] entries; [engines] feldspar-stats (out_6), one line per gated platform, the x86_64-linux line marked release; written by lithos update
  board/esc_a.cup                    cuprite 7.19 board esc_a rev r1 with the five slice edits (14.5.3)
  board/esc_a.kicad_pcb              the layout of slice edit 4 (14.5.3), slice 2 only
  firmware/prelude.qz                consts, the `DqRef` layout, `refs` and the helper functions the program names, with bodies (quartzite G.1 prelude; 14.5.4)
  firmware/esc.qz                    the quartzite program (14.5.4)
  fixtures/keys/slice.pub            the public half of operator `slice`; the private half is a CI secret, never in the tree
  firmware/tests/current_step.qz     the sim-level test of output 5
  derived/hematite/arm/rotor.dynamics.lart   Dynamics@1 for hematite:arm.rotor.dynamics, fit 0, hand-written and sealed (IP-6)
  fixtures/bench/s1.lart s2.lart s3.lart   sealed `bench_result` carries (TestResult@2, level bench), serials s1..s3 (output 6)
  pkgs/                              fixture packages lib.st, lib.ti, lib.example, lib.generic and lib.arm (14.5.5), each with a `[package]` manifest, facet files equal to conformance/cuprite/_fixtures/pkgs/, firmware fact files equal to conformance/quartzite/_fixtures/g4/
```

The members carry no manifest of their own (10.2 Package manifest; decision N14-L435).

`lithos.toml` (edition 0.1 grammar, [10 Tools](../10_tools/README.md)):

```toml
edition = "0.1"
[workspace]
members = ["board", "firmware"]
operators = { slice = { key = "ed25519:<fixture public key>", valid = "2026-01-01..=2099-12-31" } }
[toolchain]
lithos = "0.1.0"
build = { "x86_64-linux" = "sha256:<install manifest hash>", "aarch64-macos" = "sha256:<install manifest hash>" }
[dependencies]
"lib.st"      = { version = "0.1", path = "pkgs/lib.st" }
"lib.ti"      = { version = "0.1", path = "pkgs/lib.ti" }
"lib.example" = { version = "0.1", path = "pkgs/lib.example" }
"lib.generic" = { version = "0.1", path = "pkgs/lib.generic" }
"lib.arm"     = { version = "0.1", path = "pkgs/lib.arm" }
[quartzite]
version = "0"
[cuprite]
version = "0"
[sim]
backends = ["host"]
[policy]
waivers = 0
dep_waivers = 0
retire_waivers = 0
min_serials = 3
```

The `<... hash>` fields of the manifest stay placeholders in the committed file; the slice cases' `build` step writes them into the scratch copy from the install under test (14.5.6; the slice manifest has no `cc`, decision N14-L399); the lines of `lithos.lock` are written by `lithos update <package>` and, once on each gated host, `lithos update engine:feldspar-stats` (10.1; the x86_64-linux call gives `--release`, so its line carries `release`); they are values, not choices. No output step writes an `[engines]` line: on a host with no line out_6 is `M00120 engine_missing`.

## 14.5.3 The board

The board is the conformance fixture `conformance/cuprite/_fixtures/esc_a/` (the [cuprite 7.19, BLDC three-phase inverter](../../cuprite/7_19_complete_example.md) listing completed in place; `esc_a rev r1`), with five edits (IP-6):

1. `compose rotor = hematite:arm.rotor.dynamics#fit=2;` becomes `compose rotor = hematite:arm.rotor.dynamics#fit=0;`. The carry is `derived/hematite/arm/rotor.dynamics.lart` (4.8, The file), a `Dynamics@1` with the fields of [hematite 15.6](../../hematite/HEMATITE_SPEC_part2.md) (inertia posture `model_derived`), hand-written and committed with `lithos seal` (origin `authored`; 0.1 has no hematite machine carry for `adopt` to freeze). In slice 2 `hem check` publishes it.
2. The line `compose load = fluorite:chiller_loop.p1.dynamics#fit=0;` is removed.
3. The `supply_event from std.tables.dc24@snoaa13 [reverse, crank],` entry of port `vin` is removed; the port keeps its bands and its `on j_vin` binding; in `plant drive_a` the line `input e: supply_event at board.vin;` and the term `supply_sink` are removed with it.
4. In slice 1 the board gains `layout: none source "slice 1: the layout comparison starts in slice 2";` after `derating:` (cuprite 7.20 Release, layout state `none`). In slice 2 that line becomes `layout: kicad_pcb("board/esc_a.kicad_pcb", origin: [0mm, 0mm]);`; the file is the parity-corpus fixture `conformance/cuprite/_fixtures/kicad/10.0/esc_a.kicad_pcb` (imported from `cup export kicad esc_a`, placed per `mech { }`), so the release of slice 2 carries `layout: kicad_pcb sha256:..` (cuprite 7.20 Release) and slice 2 runs the layout comparison (the file needs a working `cup export kicad`).
5. The parts `r_vt`, `r_vb` and `r_id[2]` name `lib.example` resistor facets of the values their `generic.resistor` specs write (`part r_vt: lib.example.r_100k_0603_0p1pct;`, `part r_vb: lib.example.r_10k_0603_0p1pct;`, `part r_id[2]: lib.example.r_10k_0402_1pct;`), so no row of the slice grades `sketch` and the release of slice 2 meets no `R26308 sketch_at_release` (cuprite 7.12).

The rows the board publishes (ids per CANON K1): `cuprite:esc_a.duty_max.i_a`, `cuprite:esc_a.duty_max.i_b` (K2), `cuprite:esc_a.bridge_a.dead_time`, `cuprite:esc_a.brake_a.dead_time` (K6b, derived, margin 20 ns, `proved_by quartzite:esc.current` copied from row 1), `cuprite:esc_a.hard_fault` (K37 row 1, `bridge_off within 8ms`), `cuprite:esc_a.progress.vbus_clamp` (H14), `cuprite:esc_a.part_temp.q[0]` .. `q[5]`, `.part_temp.drv`, `.part_temp.mcu` (CU-B4), `cuprite:esc_a.drive_limit.motor_a.port` (CU-B3), and the named export `cuprite:esc_a.bridge_a.phase_limit` (`require phase_limit: i_phase(bridge_a) <= 30A source "FET and shunt sizing r1" proved_by quartzite:esc.current at assumed;`, the link from the firmware current limit to the FET loss band, cuprite 7.3). The board row `progress vbus_clamp` reads `within 125us` (the firmware path, quartzite G.1: period 20 us + deadline 20 us + commit wait 50 us + `v_bus` chain delay 31.8 us + conversion age 1.1 us = 122.9 us; python 20 + 20 + 50 + 31.831 + 1.1 = 122.931). Carries: `board_netlist`, `SenseChain@1` for `i_a`, `i_b`, `v_bus`, `DutyMaxAllowed@1` for `i_a`, `i_b`, `DriverConfig@1` for `drv`, `drv_b`, `Plant@1` for `drive_a`, `board_mech`.

## 14.5.4 The firmware

`firmware/esc.qz` is the program below (program `esc`; units `esc.current` and `esc.regen`), compiled after `firmware/prelude.qz`. Both files are the two fences of quartzite appendix G.1 (QZ-009). The prelude declares `pole_pairs`, `cfg_d`, `cfg_q`, `DqRef`, `refs`, `clarke_park`, `inv_park`, `svm`; the workspace's `firmware/prelude.qz` is the fence below with the three function bodies of the quartzite G.1 workspace `conformance/quartzite/_fixtures/g1_workspace/firmware/prelude.qz` in place of the three bodiless lines (T43 writes them; an image needs them); `i_dq`, `fault` and `v_bus` are entries of `interface O` of the plant the pin `drive` reads and `duty_abc` is the signal of its `input u` (cuprite 7.13); an observable name in a claim, a term or an expectation resolves against the program's plant pins (quartzite 35), and a name two pins export is written `<pin>.<observable>`; no other name in the two fences below is defined anywhere else. It uses the PWM and ADC claims of [quartzite s05](../../quartzite/01_core_language/s05_logic_levels_polarity_pins_and_ports.md), sensors bound to cuprite chains ([s12](../../quartzite/02_numerics_and_measurement/s12_sensors_and_measurement/00_intro.md)), commit points ([s20](../../quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md)), the `watchdog` line ([s21](../../quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md)), `std.control` ([s34](../../quartzite/07_systems_and_kernel/s34_lti_systems_s_domain_z_domain_realization_certif/00_intro.md)) and the release relation ([s39](../../quartzite/07_systems_and_kernel/s39_guarantees_and_assumptions/00_39_guarantees_and_assumptions.md)).

The bodies compute, in the program's fixed-point types (every rounding and saturation is written in the body, quartzite 3.1 and 8.1, decision N14-Q298: the two irrational constants are each rounded once to `fixed<i32, frac: 31>`, each sum of products is exact and narrowed once with `.round, .sat`, and each duty is exact up to one `.round`): `clarke_park(ia, ib, theta)`: `alpha = ia`, `beta = (ia + 2 * ib) / sqrt(3)`, `d = alpha * cos(theta) + beta * sin(theta)`, `q = beta * cos(theta) - alpha * sin(theta)`; `inv_park([vd, vq], theta)`: `alpha = vd * cos(theta) - vq * sin(theta)`, `beta = vd * sin(theta) + vq * cos(theta)`; `svm(v)`: `u_a = alpha`, `u_b = -alpha / 2 + sqrt(3) / 2 * beta`, `u_c = -alpha / 2 - sqrt(3) / 2 * beta`, `u_0 = -(max(u_a, u_b, u_c) + min(u_a, u_b, u_c)) / 2`, `duty_x = 1/2 + (u_x + u_0) / v_bus_nom`. `svm` does not clamp; `std.pwm3(.., max: 88%)` does, and reports saturation through `pwm.sat`. `Dq<T>` is the layout `{ d: T, q: T }`, `AlphaBeta<T>` is `{ alpha: T, beta: T }`, and `Duty3` is `{ a: fixed<i16, frac: 13>, b: fixed<i16, frac: 13>, c: fixed<i16, frac: 13> }`, each duty the fraction of the period as a signed ratio (`1` is 100%). The range -4 to 4 holds every value the interval engine can give `svm`, so `svm` writes no range word, and a duty outside `0%..=max` reaches the port, which clamps it and sets its face (decision N14-Q301).

`firmware/prelude.qz` (quartzite G.1 (prelude), verbatim; the workspace file adds the three bodies):

```quartzite
const pole_pairs: int<1..=32> = 7;
const v_bus_nom: V<fixed<i16, frac: 10>> = 24V;                 // svm normalises by this, not by the measured bus (lithos 14.5.4)
const cfg_d: PidCfg<A<fixed<i16, frac: 11>>, V<fixed<i16, frac: 11>>> = PidCfg(kp: 0.8[V/A], ki: 1200[V/(A*s)], kd: 0[V*s/A], d_filter: .identity, aw: back_calc(0.5Hz), limits: -12V..=12V);   // example values; a constructor call (2.5) with the fields of lithos 4.12 (ts derived; setpoint_weight not written: the error form)
const cfg_q: PidCfg<A<fixed<i16, frac: 11>>, V<fixed<i16, frac: 11>>> = PidCfg(kp: 0.8[V/A], ki: 1200[V/(A*s)], kd: 0[V*s/A], d_filter: .identity, aw: back_calc(0.5Hz), limits: -12V..=12V);
layout DqRef { id: A<fixed<i16, frac: 11>>, iq: A<fixed<i16, frac: 11>> }
shared refs: DqRef = DqRef(id: 0A, iq: 0A);             // written by the command path; zero until armed
fn clarke_park(ia: A<fixed<i16, frac: 11>> +/- auto, ib: A<fixed<i16, frac: 11>> +/- auto, theta: rot2<u16>) -> Dq<A<fixed<i16, frac: 11>>> +/- auto;
fn inv_park(v: [2]V<fixed<i16, frac: 11>>, theta: rot2<u16>) -> AlphaBeta<V<fixed<i16, frac: 11>>>;
fn svm(v: AlphaBeta<V<fixed<i16, frac: 11>>>) -> Duty3;
```

`firmware/esc.qz` (quartzite G.1 (program), with the slice-1 changes of IP-6 and IP-7 marked in comments, and the `proves` link of the named export `cuprite:esc_a.bridge_a.phase_limit`):

```quartzite
use cuprite:esc_a@r1.board_netlist as board;          // 2.1; the board carry (16.1)
policy { ..std.policy, startup.identity: check, pins.unused: pull_down, waivers: 0 }   // slice 1 has no `requires: ladder` line and no counted waiver (IP-7)
runtime {
    tick: periodic(board.tim6, at: 50kHz), cache: [art_i, art_d],   // regen's 20us period and the 250ms kick (12500 ticks); tim6 is a basic timer, periodic needs no compare; the ART caches are on (20.4)
    dispatch: [board.pendsv, board.spare(0)], budget_timer: board.tim7,
    stack: board.sram1[0x6000..0x8000], frames: board.sram1.static, init: [zero(.bss), copy(.data, from: flash)],
    vectors: board.image.app, idle: wfi, fpu: save_in_isr(false),
    panic: reset_after(blackbox), timing: measured,    // every architecture exception no context survives reaches the generated prologue (CANON K37 (a))
}
let cause = board.reset_cause;
plant drive = cuprite:esc_a.drive_a#fit=0;            // slice 1 pins fit 0 (IP-6); quartzite G.1 pins #fit=2
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);   // 5.1a; CANON K2 carrier premise; K37 break path admitted
let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns);   // solved dead time -> board.bridge_a.t_dead_ctl (CANON K6b)
let ph_b = tim1.ch(2).pwm(out: board.g_bh, out_n: board.g_bl, dead_time: 95ns..=105ns);
let ph_c = tim1.ch(3).pwm(out: board.g_ch, out_n: board.g_cl, dead_time: 95ns..=105ns);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 95ns..=105ns);   // chopper brake_a (cuprite 7.19): the main output drives the low, sinking switch (net role brake_sink, cuprite 7.3); board.brake_a.t_dead_ctl; its break joins the prologue (CANON K37 (a))
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);       // duty clamp = duty_max of the CANON K2 rows (worked numbers: 0.88 passes, 0.95 refutes)
let adc1 = board.adc1.claim(trigger: tim1.update, min_sample_time: 0.5us);   // board.t_after_valley = 0.5us (offset + min_sample_time: the hold instant, quartzite 5 item 8); board.i_a.t_sample = board.i_b.t_sample = 0.5us (CANON K2)
let adc2 = board.adc2.claim(continuous, min_sample_time: 0.5us);   // free-running (5.1a): read() returns the latest conversion, no wait
let ia = adc1.ch(1).sense(from: board.i_a, bandwidth: 2kHz, alias_margin: 20dB);   // chain facts from cuprite (CANON K3); carrier-synchronous (12.2); duty_max_allowed read (CANON K2)
let ib = adc1.ch(2).sense(from: board.i_b, bandwidth: 2kHz, alias_margin: 20dB);
let vbus = adc2.ch(3).sense(from: board.v_bus, bandwidth: 5kHz, alias_margin: 20dB);   // free-running: no window row (CANON K2)
let enc = board.tim3.count(per_rev: 4096);            // 12.1: the timer's encoder count as rot2<u16>; one register read, no wait
task current(ia: Sensor<auto>, ib: Sensor<auto>, enc: Sensor<auto>, r: Latest<DqRef>, pwm: Saturating<Pwm3>, cause: &ResetCause) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero;
    static st_q: PidState<V<fixed<i16, frac: 11>>> = .zero;
    let theta = enc.read().wind(pole_pairs);                              // B14.4: electrical angle
    let rf = r.get() orelse return;
    let i = clarke_park(ia.read() catch return, ib.read() catch return, theta);
    let vd = std.control.pid(rf.id - i.d, cfg_d, &st_d, pwm.sat);         // aw: back_calc(kb) (CANON K28); the error input is Q +/- auto (34.0)
    let vq = std.control.pid(rf.iq - i.q, cfg_q, &st_q, pwm.sat);
    pwm.duty(svm(inv_park([vd, vq], theta))) commit at tim1.update;       // T20202 commit_point_missing met; owner quartzite (CANON K6a); one grouped write
}
task regen(vbus: Sensor<auto>, brake: Pwm) {
    let v = vbus.read() catch return;
    unmodelled regen_eps { detect: delay on v_bus = band(expr(response_time.hi)) source(wcet.regen) retire: twin }   // cuprite 7.19 cites quartzite:esc.regen.terms.detect
    if v.hi > 31.2V { brake.duty(100%) commit at tim1.update; } else if v.lo < 30.5V { brake.duty(0%) commit at tim1.update; }   // H14 action, guard rule (cuprite 7.5 H14): set on .hi at the row's when level 31.2V (10.1), release on .lo below 30.5V, above the 30V supply top (12.7); the 125us bound: period 20 + deadline 20 + commit wait 50 + v_bus chain delay 31.8 + conversion age 1.1 = 122.9us (12.7)
}
adc1.eos -> run current(ia, ib, enc, refs, pwm, &cause) deadline 40us budget 18us;   // released by the sequence tim1.update triggered: T = 50us from the route, no tick (22.2)
run regen(vbus, brake) every 20us deadline 20us budget 4us;               // above current: derived levels (20.1)
watchdog board.iwdg every 250ms startup 1.5s window 50% { watch current; watch regen; }   // alive bounds derived (21.4): detection 250ms + T_hw; MCU-timer PWM: no heartbeat clause; CU-B2 row 1 proved by task current's prologue (23.5, CANON K37)

require i_bound: norm(i_dq) <= 30A observe [i_dq, duty_abc, fault] evidence i_bound_sweep proves cuprite:esc_a.bridge_a.phase_limit;   // closes at the posture of the sim test's result (11.3); slice 1 holds no result (4.6 absence)
progress vbus_clamp: on v_bus within 125us when v_bus > 31.2V;             // regen path, H14; matches cuprite 7.19's row (same bound, observable `v_bus`, same `when` arm, CANON K7)
unmodelled rel_eps {
    a1a_on:  dyn     on i_dq = band(+-0.5%) source("lib.st.stm32g474ceu6 timer and adc rows, authored") retire: twin,
    a1a_off: dyn     on i_dq = band(+-1%) source("lib.example.shunt_1m_2512 tolerance row, authored") retire: bench(conform),
    a1b:     dyn     on fault = band(0..=1) source("stm32g4 errata ES0430, authored") retire: bench(fault_inject),   // not excepted in slice 1 (IP-7)
    a2       = board.i_a.terms.offset,                                  // cited, owned by cuprite (CANON K3)
    t_adc    = board.i_a.terms.trigger_delay,                           // cited; not re-banded
    a5:      delay   on duty_abc = band(expr(max(0, response_time.hi - deadline_assumed) + jitter.hi)) source(wcet.current) retire: twin,   // CANON K9 A5 row
    a6:      param   on i_dq = exact source(proof(a6_manifest)) retire: proof,   // Proof@1 from the lowering_manifest derivation plus the zero-mismatch b2b run of this image (CANON K9, K32, K33)
    a7:      delay   on duty_abc = band(0ns..=2.5ns) source("board oscillator 50 ppm x 50 us carrier period, authored") retire: bench(clock),
}
variant release within(rel_eps);
```

The `requires: ladder [..] envelope { .. }` line of the full program is not part of slice 1 (IP-7). Proofs the program emits (CANON K1): `quartzite:esc.current.proof.settle_window.duty_max.i_a`, `.settle_window.duty_max.i_b`, `quartzite:esc.current.proof.dead_time.bridge_a.dead_time`, `.dead_time.brake_a.dead_time`, `quartzite:esc.current.proof.panic_path.hard_fault`, `quartzite:esc.regen.proof.regen_latency.progress.vbus_clamp`, `quartzite:esc.current.proof.i_bound` (proves `cuprite:esc_a.bridge_a.phase_limit`), `quartzite:esc.current.proof.a6_manifest`. Register carries (`Register@1`): `board.bridge_a.t_dead_ctl`, `board.brake_a.t_dead_ctl`, `board.t_after_valley`, `board.i_a.t_sample`, `board.i_b.t_sample`.

`firmware/tests/current_step.qz` holds `test current_step for esc runs [sim]` in the test grammar of [11 Testing](../11_testing/README.md): world `drive_avg` declared in the test file over the plant `drive` at its averaged rung (11.4; a literal `#fit=0` pin), `refs.id` steps from 0 A to 5 A at t = 1 ms, the run lasts 5 ms, expectation `abs(i_dq.d - refs.id) <= 0.5A` from t = 3 ms on, seed 1.

```quartzite
world drive_avg { plant drive = plant(cuprite:esc_a.drive_a#fit=0); }

test current_step for esc runs [sim] {
    world drive_avg;
    duration 5ms;
    seed 1;
    drive board.vin: 24Vdc;                       // the bus source of the plant (bus = c_bus + vin.z_src)
    drive refs.id: step(0A -> 5A, at: 1ms);
    expect settle: (abs(i_dq.d - refs.id) <= 0.5A) after 3ms;
}
```

The expectation is named `settle`, so the golden is accepted as `current_step.settle` ([lithos 11.14](../11_testing/11_14_goldens.md)).

## 14.5.5 Fixture constraints

The `lib.example` facets are fixture data written by T43 (values illustrative, every row with `source`), constrained so each expected line has one cause:
- `lib.example.fet_40v_2m5` has `qg` and no switching bands (cuprite 7.19; `C53726 switching_facts_missing` passes by the gate-charge bound of cuprite 7.3), with `qg.hi / idrive_n.lo + pd_skew.hi + margin` at most 95 ns at every `idrive_n` setting the `drv` register and `drv_b` reach (so both dead-time rows are proved at `t_dead_ctl.lo` = 100 ns and `t_dead_drv.lo` = 0).
- The CSA and ADC facets give the K14 numbers: `t_valid` model 1.13 us, `.wc` 2.26 us with `csa_settle` r = 1.0, hence, with the hold instant `board.t_after_valley` = 0.5 us the claim exports, `duty_max_allowed` = 1 - (2.26 + 0.5 - 0.5 + 0.1) us x 2 x 20 kHz = 0.906 (`.wc`) and 1 - (1.13 + 0.1) us x 40 kHz = 0.951 (model).
- The motor, bus and chopper facets give the H14 numbers of cuprite 7.19 (`v_bus.max` = 31.2 V + 10 A x 125.1 us / 376 uF = 34.5 V, inside 35 V within `d_det` 125 us; the lowest true trip 30.06 V lies above the 30 V supply band, and the clamp releases below 30.5 V, `C53729 regen_trip_in_supply_band` passes).
- `fixtures/bench/s1..s3.lart` are sealed `bench_result` carries (`TestResult@2`, level `bench`), one per serial, each with a `Trace@1` of the CSA step (test `csa_step`) whose settling is the model value. They are sealed hand-written carries, so the fit of out_6 carries the marker `hand_inputs` and narrows nothing (10.1, Identification); narrowing to r = 0 needs measured bench results, which 0.1 cannot write.

- The in-place completion of the board (cuprite 7.19) holds what the firmware reads: an oscillator part on a clock-role net (`board.osc`, read by term `a7` and the `tim1` carrier premise), a 5 V rail (`j_enc.3`) and a 3.3 V logic rail, each from a regulator with a `power_out` pin and each with a testpoint, the `drv` enable, nFAULT and SPI nets, the charge-pump and decoupling parts, SWD, `boot { strap(boot0) -> .flash }` and `unused mcu: analog;`.
- `tim1` runs from a 170 MHz timer clock, so the solved dead time is 17 ticks = 100.0 ns exactly and `board.bridge_a.t_dead_ctl` = `board.brake_a.t_dead_ctl` = 100.0 ns (a point band).
- `lib.st.stm32g474ceu6` states the timing example values quartzite G.1 lists (tick body 1.0 us, `adc1.eos` epilogue 0.5 us, `c_dispatch` 0.5 us, `hi` 0.1 us, `lo` 0, `c_bt` 0.125 us, `c_exp` 0.125 us, `c_mode` 0.125 us, generated section 0.25 us, `q` 0.006 us), so the RTA rows of G.1 are the ones printed there and out_1 exits 0.
- Every sealed fixture (the three bench carries, the rotor `Dynamics@1`) has operator `slice` and `expires: 2099-12-31`; the seals are made once by T43 and committed, so no slice output depends on the run date.
- `lib.example.bldc_24v` carries `motor.pole_pairs: 7` and `motor.encoder.per_rev: 4096` (both `.vendor`, exact), the values `pole_pairs` and `per_rev 4096` of the firmware; the fixture oscillator is a 50 ppm part (term `a7`).
- `cfg_d` and the `lib.example` motor facet are chosen so the closed current loop has a bandwidth of at least 1 kHz at every corner (the corners include the `svm` gain `v_bus / v_bus_nom` over `v_bus` 18 V..=30 V, 0.75..=1.25); the slice review checks that the `current_step` response is inside +/- 0.5 A within 1 ms of the step.
- `lib.example.fet_40v_2m5.dissipation` carries `valid: { i_phase: 0A..=30A, v_bus: 18V..=30V, f_pwm: 10kHz..=25kHz, t_pad: -40degC..=100degC, modulation: [svm] }`, the box the `phase_limit` export is checked against.
- The firmware facts are two packages (decision N14-Q283; N14-Q263): `lib.arm` (products `quartzite`) holds the architecture files `cortex_m4.qzp`, `nvic.qzp` and `scb.qzp`; `lib.st` (products `cuprite`, `quartzite`) holds, beside `facets.cupp`, `stm32g474.qzf` and the block file of every peripheral row it names. All are the files of `conformance/quartzite/_fixtures/g4/`, fixture values.
- Every `lib.example`, `lib.st` and `lib.ti` row the slice reads has origin `.vendor` and a min or max limit, except the typ-only rows cuprite 7.19 names (`t_settle_1pct` behind `csa_settle`, `pd_skew`), which grade `estimated`; the composed rotor (`derived/hematite/arm/rotor.dynamics.lart`, sealed) is leaf class `authored`, so a row that reads plant `drive` prints cause `authored` beside `premise`.
- Method grades of the proofs the slice reads (lithos 2.4.3; quartzite s39 table): `settle_window` and `dead_time` are inline `at wc` inequalities over the register and RTA carries, and `panic_path` is the exhaustive reachability of every architecture exception no context survives to the generated prologue over the compiled image: method grade `proved`; `i_bound` closes on a sim test result: `estimated`. The limit `duty_max_allowed` is a carry field, so its typ-only leaf counts (2.4.3, `scope`; decision N14-L42).

## 14.5.6 The eight expected outputs (`conformance/lithos/slice_bldc/`)

Each run of an output is one case directory (`out_3a` forged file, `out_3b` file removed and bound moved; `out_5a` test, `out_5b` accept and second run; `out_6a` three serials, `out_6b` two serials; one directory `out_<n>` for every other output) with the workspace delta (`edits.patch`, empty for out_1) and an `expect.toml` of `kind = "slice"` in the case format of [lithos 11.11](../11_testing/11_11_conformance_suite.md) (the format owner of every field; 14.1.7 cites it). A run that needs an earlier run's files writes them with `build` (11.11): out_5b runs one `python3 -I` script of the case that runs the out_5a command and then `lithos test --accept current_step.settle`, its `[run]` the second `test`; out_7 one script that runs the out_5a and out_6a commands. out_8 has no directory: it is gates 4 and 6 (11.15). Every slice case's `build` is `python3 -I prep.py <steps>`, the shared fixture `conformance/lithos/_fixtures/slice_prep/prep.py` (11.11, shared fixtures): step `base` writes the manifest hashes (14.5.2), runs `lithos init` in the git clone the runner made (11.11) and, on x86_64-linux with `--release`, `lithos update engine:feldspar-stats`; the further steps are verbs run in order, each followed by a commit (`check`; `test` and `accept` for out_5; `identify` for out_6; for out_7 `check identify check test accept check`, so the committed result is written after the fit). out_1 to out_4 run `base`; out_5a and out_6 `base check`; out_5b `base check test accept`. Record streams are compared with the dated fields masked (`as_of`, `vcs_revision`, `lock_hash`).

**out_1. `lithos check` on the slice as written.** Exit 0, the scheduling rounds of 10.1 (the round count is on stderr and is not compared), summary `open_obligations: 11`. The `hard_fault` row prints `proved grade=assumed [premise]` (grade `assumed`, cause `premise`; it passes the premise clause because its grade without the premise leaves is `proved`, 4.6); the two `duty_max` rows and the two `dead_time` rows print `proved grade=assumed [premise; estimated: sourced]` (they read the typ-only rows of 14.5.5, so they leave the premise clause) and are admitted by their `at assumed` (cuprite 7.19); none counts under `proved` in the summary line. The fixture's package rows and their grades are fixed in 14.5.5.

| Row | Outcome | By |
|---|---|---|
| `cuprite:esc_a.duty_max.i_a` | proved (`std.pwm3 max: 88%` <= `duty_max_allowed` 0.906; window at duty 0.88 is 3.0 us - `t_dead_ctl.hi` >= 2.26 us) | `quartzite:esc.current.proof.settle_window.duty_max.i_a` |
| `cuprite:esc_a.duty_max.i_b` | proved | `quartzite:esc.current.proof.settle_window.duty_max.i_b` |
| `cuprite:esc_a.bridge_a.dead_time` | proved | `quartzite:esc.current.proof.dead_time.bridge_a.dead_time` |
| `cuprite:esc_a.brake_a.dead_time` | proved | `quartzite:esc.current.proof.dead_time.brake_a.dead_time` |
| `cuprite:esc_a.hard_fault` | proved (panic path case (a), CANON K37) | `quartzite:esc.current.proof.panic_path.hard_fault` |
| `cuprite:esc_a.progress.vbus_clamp` | open: `C53723 regen_latency_unproved` at level `report` (`unproved: missing_evidence`: `fw_detect` retires at `twin` on `target(<mcu>)` and the tree holds no such result; closed in slice 2, 14.5.7) | -- |
| `cuprite:esc_a.bridge_a.phase_limit` | open: `R26301 export_unproved` at level `report` (`unproved: missing_evidence`: `i_bound`, the stated lowering `norm(i_dq) <= 30A`, names `evidence i_bound_sweep`, and the tree holds no result of it; closed in slice 2, 14.5.7) | -- |
| `cuprite:esc_a.part_temp.q[0]` .. `q[5]`, `.part_temp.drv`, `.part_temp.mcu`, `cuprite:esc_a.drive_limit.motor_a.port` | open: `C53905 thermal_intent_unproved` at level `report` (count 9, emitter kernel ledger join; `unproved: no_prover(fluorite)`: no fluorite member in slice 1) | -- |

No refusal code prints, and no report other than the eleven open rows and the `unmated` notes of cuprite 7.5 E2 (one per connector that drives a net; for `j_enc`: `unmated: j_enc (enc_a, enc_b): far-end levels not checked; floats when unmated: enc_b`; a note is not a `[[diagnostic]]` entry and no case pins it); the inline bus-bound row `cuprite:esc_a.progress.vbus_clamp.bus_bound` prints `unproved: bound(cuprite:esc_a.progress.vbus_clamp)` (an inline row, so not an open obligation and never a refusal of plain `check`, 10.1) until slice 2 proves the `progress` row (cuprite 7.5 H14). The ladder print (`--ladder`) lists the open bench terms `a1a_off`, `a1b`, `a2`, `a7` and no excepted term (slice 1 has no `requires: ladder` line, IP-7).

**out_2. Raise the clamp:** `std.pwm3(.., max: 95%)`. `lithos check` exit 1: `C53701 current_sampled_early` refuted for `cuprite:esc_a.duty_max.i_a` and `.i_b` (emitter quartzite, the prover the row names), witness `{duty_max = "0.95", window = "1.15us", need = "2.26us"}` (the window `1.25us - t_dead_ctl.hi` = 1.15 us against the required `t_valid.hi + t_sample.hi - t_after_valley.lo` = 2.26 us); `message_contains = ["duty_max", "i_a"]`. The out_1 rows other than the two `duty_max` rows are unchanged.

**out_3. A proof nobody derived:** the `edits.patch` of out_3a creates `derived/quartzite/esc/current.proof.thermal_intent.part_temp.mcu.lart` (a well-formed `Proof@1` with real hashes, `outcome: proved`, subject `quartzite:esc.current`; the file exists only inside the patch, since any `Proof@1` in the working tree is refused). `lithos check` exit 1: `R26204 proof_hand_written` naming the file (a `Proof@1` file outside `.lithos/`, where the run cache every run rebuilds lives; fix-it: delete the file); the row `cuprite:esc_a.part_temp.mcu` stays open as in out_1. Then change the board bound `require hard_fault: bridge_off within 10ms ..` (was 8 ms) with the forged file removed: `lithos check` exit 0; the row prints `proved grade=assumed [premise]`, its proof `quartzite:esc.current.proof.panic_path.hard_fault` re-derived in the same run against the moved `expr_hash` of `cuprite:esc_a.hard_fault`. (`R26310 proof_stale` is a `defect` case, lithos 11.11.)

**out_4. Make a cycle:** the `bridge_a` dead time becomes a function of the window bound, `dead_time: 95ns..=(105ns * board.i_a.duty_max_allowed)` on `ph_a`. `lithos check` exit 1: `R26205 carry_cycle` naming the loop `board.bridge_a.t_dead_ctl -> board.i_a.duty_max_allowed -> board.bridge_a.t_dead_ctl` (the carry ids of CANON K1 and K2) over `computed_from` (CANON K36); no proof in the loop is evaluated.

**out_5. `lithos test --level sim firmware`** runs `current_step` on the `host` backend. Exit 0. One `TestResult@2` with verdict pass, level `sim`, backend `host`, seed 1, `fidelity` printed `avg@50us/fit0`, and one `Trace@1` held inline (under 64 KiB). `lithos test --accept current_step.settle` writes the `golden` line for the trace in `lithos.lock` ([10 Tools](../10_tools/README.md)); a second run compares against it and passes.

**out_6. `lithos identify cuprite:esc_a.drive_a --from fixtures/bench/s1.lart fixtures/bench/s2.lart fixtures/bench/s3.lart`.** Exit 0. `feldspar.stats.fit` writes `Fit@1` `cuprite:esc_a.drive_a.fit` (generation 1) with `serials: 3` and the marker `hand_inputs` (sealed inputs, 10.1); nothing is narrowed and `duty_max_allowed` stays 0.906. With only `s1` and `s2`: `Fit@1` written with `R26331 fit_serials_short`, nothing narrowed, exit 1.

**out_7. `lithos check --release --readonly`** (state of out_1, with the committed-class carries of out_5 and out_6, as written on the same host and clone, committed: out_5's result then holds that host's `H_rel` in its request, quartzite s28, and that host's build hash, so it is recomputed and never left out, lithos 10.1, Readonly compare; on aarch64-macos this is a determinism run, the slice's release job runs on the `release` platform, 13.10). Exit 1: under `--release` the eleven open obligations are errors, and the inline bus-bound row `cuprite:esc_a.progress.vbus_clamp.bus_bound` (`unproved: bound(..)`) is `R26302 export_refuted_or_undergraded` (decision N14-L91). Writes `derived/ledger/release.lart` (IP-8) with `verdict: refused(..)` naming the lowest code `R26301 export_unproved` (Lowest code rule, 10.1: lowest by the five digits), `grades` counts (`hand_entered: 1`, out_6), `engines`, `numeric_profile`, `lock_hash`, `as_of` and `vcs_revision` recorded. Slice 2 adds the fluorite system proving every `part_temp` row and drops the `drive_limit` row (14.5.7); the same command then writes `verdict: passed`.

**out_8. Two hosts.** out_1 to out_7 run twice on x86_64-linux and, where gate 4 runs them on aarch64-macos (11.15), twice there, each from a clean clone. On one host the two runs give identical record streams and carry bytes (dated fields masked; CI gate 6). Where both hosts ran an output, its exit and its `[[ledger]]` and `[[diagnostic]]` entries are compared and must be equal (each host passes the one `expect.toml` of the output). Image bytes and carry bytes are not compared between the hosts (13.10): equal image bytes between hosts are not claimed and no gate compares them (quartzite assumption A3 covers one host platform), and a result records the `engine_hash` of the host it ran on (the toolchain build hash for the `host` backend of out_5, the `feldspar-stats` line of that platform for out_6; CANON K20), and the release record of out_7 records that host's `verifier` build hash; the slice manifest has no `cc` (14.5.2, decision N14-L399), so no `cc` hash is recorded (erratum N14-L408).

## 14.5.7 Slice 2 (toolchain 0.2)

Adds to the slice workspace the hematite rotor (replacing the adopted fixture, [hematite 15.6](../../hematite/HEMATITE_SPEC_part2.md)), the heatsink-wall enclosure `esc_sink` ([15.5a](../../hematite/HEMATITE_SPEC_part2.md), the assembly fluorite 8.2 reads) and the fluorite heatsink system ([fluorite 8.2](../../fluorite/FLUORITE_SPEC_part2.md)) proving the `esc_a` `part_temp` rows and the `hematite:esc_sink.part_temp` rows (the 8.2 listing as corrected by decision N14-F58 is refuted: `C53904 thermal_intent_refuted` on `q[0]` .. `q[5]` and `mcu`; slice 2 therefore takes the variant of 8.2 that passes, and its release cannot read `passed` on the refuted listing; the expected thermal lines of slice 2 are the ones that variant prints, and are not restated here); and, in a second workspace `examples/slice2_f/` whose manifest reads the slice's packages through `path` entries of `[dependencies]` (a workspace holds one configuration per board, cuprite 7.19; `members` lists directories, so one file of `board/` cannot be left out of a run), `board/esc_f.cup` (the [cuprite 7.19 `esc_f` variant](../../cuprite/7_19_complete_example.md)), the galena program of [galena 6.11](../../galena/6_11_complete_program.md) (`foc_current`, the K6a commit owner, PWM clamp `duty_lim` 0.88) and the quartzite `esc_f` program (bus master, regeneration prover, `watchdog` line with `heartbeat board.hb every 1ms`, proof `quartzite:esc_f.watchdog.proof.heartbeat_ceases.heartbeat`). Each of the two workspaces commits a `lithos.lock` written as in 14.5.2: `[packages]` for its `[dependencies]` entries and, per gated platform, an `[engines]` line of every engine its verbs run (the slice workspace: `feldspar-stats` and the `feldspar-*` packs its hematite and fluorite members derive with; `examples/slice2_f/`: `yosys`, `nextpnr-ecp5` and `ecppack` for `gln build`, and `verilator` where a galena `sim` or `twin(impl)` test runs), the x86_64-linux line marked `release`; a verb on a host with no line of an engine it must run is `M00120 engine_missing` (10.1). The committed `target(stm32g474ceu6, lockstep)` result of `fw_detect` and every `host` result need no line: an install backend's `engine_hash` is the toolchain build hash of the install that wrote the result, recorded and compared with no lock line, so no `engine_hash` keeps such a result from closing on another platform or after a later build of the pinned toolchain version (10.2, Engines); a quartzite result still closes only where the tree gives its request, which holds `H_rel`, again (below). The slice workspace's manifest sets `[policy] waivers = 1` (the `thermally_isolated` waiver of fluorite 8.2; fluorite has no source `policy` block), and `esc_a` in slice 2 drops the line `drive_limit motor_a.port: ..`: no pump is in the slice, and the row is proved in the fluorite 8.1 workspace (decision N14-L62). The release record reads `grades.waivers: 1` and `residuals_open.bench: 4` (`a1a_off`, `a1b`, `a2`, `a7`: open bench premises no `requires: ladder` line gates in the slice, lithos 10.1). Expected: every slice-1 row proved, `esc_f` heartbeat and window rows proved by `quartzite:esc_f.watchdog` and `galena:foc_current`, `cuprite:esc_f.bridge_a.phase_limit` open (`R26301 export_unproved`, `unproved: missing_evidence`: galena returns it for the row, galena 6.10; a report in plain `check`, an error under `--release`; cuprite 7.21, decision N14-C29) and the `esc_f` `part_temp` rows open (`C53905 thermal_intent_unproved`, `no_prover(fluorite)`: `examples/slice2_f/` has no fluorite member); because cuprite rows are judged in every release record (10.1, Selectors), `lithos check --release` in `examples/slice2_f/` refuses on that row, and the release of the `esc_a` configuration runs in the slice workspace, which holds no `esc_f` source, the galena program and the quartzite `esc_f` program being members of `examples/slice2_f/` only: `verdict: passed` there (the `esc_f` configuration is checked and built in v0, not released; decision N14-L83), and the tour of [1.3](../01_overview/1_3_tour.md) releasing in the same CI run.
Slice 2 also closes the two rows slice 1 leaves open for missing evidence (out_1): `cuprite:esc_a.progress.vbus_clamp` by a committed `twin` result of `fw_detect` on `target(stm32g474ceu6, lockstep)` (its request holds the slice-2 `H_rel`, quartzite s28, so the row closes only on a gated host that links the same image bytes, like the `i_bound_sweep` result below, whose request holds `H_rel` too, and the slice-2 tree is released on the `release` platform of the slice lock, x86_64-linux, 13.10; a PIL fixture of the slice CI: the real MCU against the host plant, 11.3; CANON K12: a `renode` result is evidence and closes no quartzite term; the term retired at `twin` grades `estimated` (CANON K9), so the row prints `proved grade=assumed [premise; estimated: model]` and is admitted by its `at assumed`, cuprite 7.19), and `cuprite:esc_a.bridge_a.phase_limit` by the committed result of the sim test `firmware/tests/i_bound_sweep.qz` that `i_bound`'s `evidence i_bound_sweep` names (the claim over every mode, the PWM clamp and a locked-rotor stall, on the `host` backend; the row grades at the posture of its evidence, `simulated(host, n)`, grade `estimated` with premises `assumed`, admitted because the export is written `at assumed`, cuprite 7.19; decision N14-L45).

## 14.5.8 The tour workspace (`examples/tour/`, toolchain 0.2)

The tour of [1.3](../01_overview/1_3_tour.md) is a fixture of its own (decision N14-L24). This section is the source of truth for its source files and manifests; the 1.3 listings are excerpts of them. The fixture data (`pkgs/`, `cad/lug.step`, `board/sensor_board.kicad_pcb`, `lithos.lock`, `build_tour.py`) ship in `conformance/shared/tour/fixtures/`, each package row as the table below constrains it. Its packages are the tour's own, written for it and never copied from `conformance/cuprite/_fixtures/pkgs/`: the tour's `lib.example` holds its purchased parts under the illustrative names listed below (the cuprite fixture tree spells parts by vendor package and keeps the mounting hole in `lib.generic`, cuprite 7.3b), and a facet resolves only through the workspace's own `[dependencies]` paths (10.2, Loading), so the two trees never meet (decision N14-L82). T43 owns it with the slice, and the acceptance case `conformance/shared/tour/` (kind `slice`, [11.11](../11_testing/11_11_conformance_suite.md)) pins the ledger of 1.3 step 7 and the release verdict. Where a file reuses a product example, its deltas are listed here; a drift between the two is a failed case, never a second truth. The project is a battery test board: a cell under test discharges through an electronic load `u1` (up to 45 W, which is why the bracket is water-cooled) while the firmware logs the cell voltage and stops the load below 3.1 V; an FPGA echoes a host UART.

```
examples/tour/
  lithos.toml                    workspace manifest (below); no member directory holds one (10.2, Members; decision N14-L439)
  lithos.lock                    committed: [packages] for every [dependencies] entry, with a verified_against line for std.tol.iso and std.fasteners; [engines] for feldspar-cad, feldspar-mech, feldspar-media and the ECP5 flow (yosys, nextpnr-ecp5, ecppack), one line per gated platform, the x86_64-linux line marked release; written by lithos update (update <package>, and update engine:<id> once on each gated host, with --release on x86_64-linux)
  fpga/top.gln                   the galena design top (below)
  board/sensor_board.cup         the board sensor_board rev c (below)
  board/sensor_board.kicad_pcb   the layout the board's layout line compares (made by T43 in KiCad from cup export kicad, cuprite 7.20)
  fw/sensor_fw.qz                the program sensor_fw (below)
  mech/bracket.hem               the listing of 1.3 step 5; for the release step the acceptance case's build command (11.11 build) adds the five drawing: entries of 1.3 with the hashes view characteristics prints
  dwg/BRK-100.pdf                written by the same build command (the form of hematite fixtures/build_dwg_fixtures.py): one page whose text prints the five A:<hash> tokens
  cooling/chiller_loop.flu       fluorite 8.1 with the four deletions below
  cad/lug.step                   the STEP body of the lug; its sha256 is in the Body@1 request
  pkgs/shop.example.materials  pkgs/shop.example.process  pkgs/lib.st  pkgs/lib.lattice  pkgs/lib.example  pkgs/lib.arm
```

```toml
edition = "0.1"

[workspace]
members = ["fpga", "board", "fw", "mech", "cooling"]

[toolchain]
lithos = "0.2.0"
build  = { "x86_64-linux" = "sha256:<install manifest hash>", "aarch64-macos" = "sha256:<install manifest hash>" }

[dependencies]
"std.tol.iso"            = "0.1"
"std.fasteners"          = "0.1"
"std.media"              = "0.1"
"std.pumps"              = "0.1"
"std.fittings"           = "0.1"
"std.valves"             = "0.1"
"std.meters"             = "0.1"
"shop.example.materials" = { version = "0.1", path = "pkgs/shop.example.materials" }
"shop.example.process"   = { version = "0.1", path = "pkgs/shop.example.process" }
"lib.st"                 = { version = "0.1", path = "pkgs/lib.st" }
"lib.lattice"            = { version = "0.1", path = "pkgs/lib.lattice" }
"lib.example"            = { version = "0.1", path = "pkgs/lib.example" }
"lib.arm"                = { version = "0.1", path = "pkgs/lib.arm" }

[galena]
design = "top"
version = "0"
[cuprite]
version = "0"
[quartzite]
version = "0"
[hematite]
version = "0"
[fluorite]
version = "0"

[sim]
backends = ["host"]

[policy]
waivers = 6
dep_waivers = 0
retire_waivers = 0
min_grade = "assumed"
```

The workspace ceiling `waivers = 6` is the cooling loop's: fluorite has no source `policy` block, and the loop reads six `.assumed` std rows (fluorite 8.1); galena, quartzite and hematite write their own ceilings in source. The std data packages the sources read (`std.tol.iso`, `std.fasteners`, `std.media`, `std.pumps`, `std.fittings`, `std.valves`, `std.meters`) have `[dependencies]` entries (10.2, Loading; decision N14-L63); std modules (`std.uart`, `..std.policy`) are compiler libraries and need none ([10.2](../10_tools/10_2_magnetite.md), Loading).

`fpga/top.gln`:

```galena
use cuprite:sensor_board@c.board_netlist as board;
use cuprite:sensor_board@c.pin_map as pins;            // read by the generated constraints; the design names no pin
policy { ..std.policy, transfer.on_full: explicit, waivers: 0, dep_waivers: 0 }

carry interface: Interface role value {               // an authored literal: Interface@1, computed_from: [] (CANON K8, K36)
    osc: in bool { io_standard: .lvcmos33, role: .clock } source "x1 oscillator, fpga ICD r1",   // role here is the port role, not the carry role
    tx: out bool { io_standard: .lvcmos33 },
    rx: in bool { io_standard: .lvcmos33 },
} source "fpga ICD r1";

fabric {
    clocks: { sys: { from: board.osc, pll: 50MHz, buffer: .global } },   // the band comes from the x1 freq row in board_netlist, never from this file (galena 6.7)
    reset: { sys_rst: { from: power_on, sync: sys, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
budget { lut: 2000, ff: 2000, bram: 1, dsp: 0, clock_buffer: 1, pll: 1, fmax: 50MHz }
shared dropped: u16 sat = 0;

inst uart0 = std.uart#(baud: 115_200)(tx: board.tx, rx: board.rx) on sys;   // std.uart synchronizes rx itself (galena 6.11)
uart0.link.recv -> echo_q: fifo#(depth: 64) on_full drop(count: dropped) -> uart0.link.send;
require baud_err: uart0.baud_error.wc <= 2%;                // the oscillator tolerance enters the proof
```

`board/sensor_board.cup` (pin names are the fixture facets' in `pkgs/lib.st`, `pkgs/lib.lattice` and `pkgs/lib.example`):

```cuprite
use lib.st.stm32g474ceu6 as mcu;
use lib.lattice.lfe5u_25f_6bg256c as fpga;
use lib.example.eload_45w as eload;             // electronic load with an integrated pass element: power states sink 0W..=45W, off 0W..=3W
use lib.example.tps63001 as bbreg;             // 3.3 V buck-boost from the cell, as cuprite 7.19
use lib.example.ldo_1v1 as ldo_1v1;
use lib.example.ldo_2v5 as ldo_2v5;
use lib.example.bno055 as imu;
use lib.example.osc_50m as osc;                // freq 50MHz +/- 50ppm: the band galena reads (decision N14-L38)
use lib.example.spi_nor_16m as cfg_flash;      // the FPGA configuration flash
use lib.example.buzzer_active_3v as buzz;
use lib.example.xt30;
use lib.example.jst_ph as jst_ph;
use lib.example.tc2030;
use lib.example.passives as px;                // the resistor, capacitor, inductor and mounting-hole facets named below
use galena:top.interface as fpga_if;

board sensor_board rev c {
    boundary { temp_amb: 15degC..=35degC source "product spec 4.2" }   // an authored band, not a carry (CANON K61); read as board.boundary.temp_amb
    derating: none;                                               // required: none, or a policy package
    layout: kicad_pcb("board/sensor_board.kicad_pcb", origin: [0mm, 0mm]);

    part u1: eload;
    part u2: mcu;
    part u3: imu;
    part u4: bbreg;
    part u5: ldo_1v1;
    part u6: ldo_2v5;
    part u7: fpga;
    part u8: cfg_flash;
    part x1: osc;
    part bz1: buzz;
    part mh1: px.mounting_hole_m3;
    part r_sda: px.r_2k2_0402;
    part r_scl: px.r_2k2_0402;
    part r_rst: px.r_10k_0402;
    part r_bt: px.r_1m_0402;                      // battery divider top
    part r_bb: px.r_1m_0402;                      // battery divider bottom: board.batt_div.ratio = r_bb / (r_bt + r_bb)
    part r_iset: px.r_10k_0402_01pct;             // sets the u1 sink current
    part r_initn: px.r_10k_0402;
    part r_done: px.r_10k_0402;
    part r_id0: px.r_10k_0402;                    // board identity strap, revision c (cuprite 7.3 Board identity)
    part r_id1: px.r_10k_0402;
    part r_len: px.r_10k_0402;                    // holds the load enable low before firmware runs (cuprite 7.3, safe)
    part r_bz: px.r_10k_0402;                     // holds the buzzer off before firmware runs
    part l1: px.l_2u2_0806;
    part c_in: px.c_4u7_0603;
    part c_out: px.c_22u_0805;
    part c_bat: px.c_100n_0402;
    part c_cap: px.c_100n_0402;
    part c_d2: px.c_100n_0402;
    part c_d3: px.c_100n_0402;
    part c_d5: px.c_1u_0402;
    part c_d6: px.c_1u_0402;
    part c_d7: px.c_100n_0402;
    part c_d8: px.c_100n_0402;
    part c_dx: px.c_100n_0402;
    connector j2: tc2030 { side: .top }                   // MCU SWD
    connector j3: jst_ph.receptacle(3) { side: .bottom }     // host UART to the FPGA: 1 tx, 2 rx, 3 gnd
    connector j4: jst_ph.receptacle(6) { side: .bottom }     // FPGA JTAG: 1 tck, 2 tms, 3 tdi, 4 tdo, 5 vref, 6 gnd
    correlated { r_sda.r, r_scl.r }                       // one reel

    port j1: Power.dc.in on xt30.receptacle { v_oc: 3.0Vdc..=4.2Vdc, i: 0A..=11A source "cell under test: 45W at the 4.2V top of charge",
                                             surge: { level: 6Vdc, duration: 1ms, z_src: 100mohm } source "cell lead hot-plug, fixture ICD r1",
                                             esd: none(because: "the cell lead runs inside the test fixture"), pins { vin: 1, gnd: 2 } }

    ref gnd: ground { j1.gnd, u1.gnd, u2.vss, u2.ep, u3.gnd, u3.ps0, u3.ps1, u3.com3, u4.gnd, u4.pgnd, u4.ep, u4.ps, u5.gnd, u6.gnd, u7.gnd, u7.cfg0, u7.cfg2, u8.gnd, x1.gnd, bz1.n, r_bb.p2, r_iset.p2, c_in.p2, c_out.p2, c_bat.p2, c_cap.p2, c_d2.p2, c_d3.p2, c_d5.p2, c_d6.p2, c_d7.p2, c_d8.p2, c_dx.p2, r_id0.p2, r_id1.p2, r_len.p2, r_bz.p2, j2.gnd, j3.3, j4.6 }
    ref chassis: chassis;
    bond gnd -> chassis at mh1;
    rail vbat from j1.vin { u1.sink, u4.in, u4.vina, u4.en, c_in.p1, r_bt.p1 }
    rail v3v3 from u4.out { u2.vdd, u2.vdda, u2.vbat, u3.vdd, u3.vddio, u3.boot_load, u4.fb, u5.in, u6.in, u7.vccio, u7.cfg1, u7.programn, u8.vcc, x1.vdd, x1.en, r_sda.p1, r_scl.p1, r_rst.p1, r_initn.p1, r_done.p1, c_out.p1, c_d2.p1, c_d3.p1, c_d7.p1, c_d8.p1, c_dx.p1, j2.vref, j4.5 }
        leak_allowed: 0uA..=50uA source "u4 facet: output clamp current tolerated with the regulator off";
    rail v1v1 from u5.out { u7.vcc, c_d5.p1 }
    rail v2v5 from u6.out { u7.vccaux, c_d6.p1 }

    net sda1: open_drain { u2.pb9 as i2c1.sda, u3.sda, r_sda.p2 }
    net scl1: open_drain { u2.pb8 as i2c1.scl, u3.scl, r_scl.p2 }
    net imu_nrst: push_pull { u2.pb7 as gpio.out active_low, u3.nreset, r_rst.p2 }
    net imu_cap: analog { u3.cap, c_cap.p1 }
    net sw1: analog { u4.l1, l1.p1 }
    net sw2: analog { u4.l2, l1.p2 }
    net swdio: push_pull { u2.pa13, j2.swdio }
    net swclk: push_pull { u2.pa14, j2.swclk }
    net nrst: open_drain { u2.nrst, j2.nrst }
    net batt_div: analog { u2.pa0 as adc1.in1, r_bt.p2, r_bb.p1, c_bat.p1 }   // the firmware's batt sensor reads it
    net buzzer: push_pull { u2.pb0 as gpio.out, bz1.p, r_bz.p1 } safe(off: low);
    net load_en: push_pull { u2.pb1 as gpio.out, u1.en, r_len.p1 } safe(off: low);   // the firmware stops the discharge below 3.1V; the pull-down holds the load off with no image
    net load_iset: analog { u1.iset, r_iset.p1 }
    net osc: push_pull { x1.out, fpga_if.osc, u7.p3 }                         // an fpga_if field binds to the one u7 ball on its net (cuprite 7.6)
    net tx: push_pull { fpga_if.tx, u7.c4, j3.1 }
    net rx: push_pull { fpga_if.rx, u7.d4, j3.2 }                             // j3.2 is the external driver (ERC row E2, cuprite 7.5)
    net cfg_sck: push_pull { u7.cclk, u8.sck }
    net cfg_cs: push_pull { u7.csspin, u8.cs_n }
    net cfg_mosi: push_pull { u7.mosi, u8.di }
    net cfg_miso: push_pull { u8.do, u7.miso }
    net initn: open_drain { u7.initn, r_initn.p2 }
    net done: open_drain { u7.done, r_done.p2 }
    net id0: strap { u2.pc13, r_id0.p1 }
    net id1: strap { u2.pc14, r_id1.p1 }
    identity: strap(u2.pc13, u2.pc14, levels: [low, low]);   // exported in board_netlist; read by the firmware's startup.identity: check (quartzite 16.2)
    net tck: push_pull { j4.1, u7.tck }
    net tms: push_pull { j4.2, u7.tms }
    net tdi: push_pull { j4.3, u7.tdi }
    net tdo: push_pull { u7.tdo, j4.4 }
    parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
    parasitic scl1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
    unused { u3.res_1, u3.res_2, u3.int, u3.xin32, u3.xout32 }: nc;
    unused u2: analog;
    boot u2 { mode: register(nSWBOOT0, nBOOT0, reset: 0b01) -> .flash, debug: swd, reset: u2.nrst }

    power_mode run { u1: sink, u2: run(sysclk: 170MHz), u3: normal, u7: active }
    power_mode sleep { u1: off, u2: stop1, u3: suspend, u7: active }

    require exclusive_imu: never_both(u3.normal, u2.stop1) proved_by quartzite:sensor_fw;
    require budget: v3v3.i_load <= u4.out.i_max over power_mode;
    require i2c_rise: sda1.rise_time.wc <= 300ns over power_mode;
    require i2c_rise_yield: yield(sda1.rise_time <= 300ns) >= 99.9% over power_mode at rss(3sigma);
    require part_temp u1: <= 85degC ref .pad source "load pad limit, thermal ICD r1" at assumed;   // row cuprite:sensor_board.part_temp.u1, proved by fluorite

    testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom, pitch: 2.54mm }
    testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom, pitch: 2.54mm }
    testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom, pitch: 2.54mm }
    testpoint tp_1v1: Probe { net: v1v1, class: .pad, side: .top }
    testpoint tp_2v5: Probe { net: v2v5, class: .pad, side: .top }
    testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 100MHz }
    testpoint tp_id0: Probe { net: id0, class: .pad, side: .top }
    testpoint tp_id1: Probe { net: id1, class: .pad, side: .top }

    mech {                                                // exported as cuprite:sensor_board@c.board_mech (cuprite 7.3, Mechanical block)
        outline: rect(60mm, 40mm) in frame.board source "layout r3 (authored)",
        mount_face: .bottom,
        thickness: 1.6mm +/- 0.16mm ~ norm(3sigma) source "fab class 2, IPC-6012",
        alpha_z: 50[ppm/K]..=70[ppm/K] source "FR4 ds", alpha_xy: 14[ppm/K]..=17[ppm/K] source "FR4 ds",
        bow_twist: 0mm..=0.55mm source "IPC-6012 0.75% of the 72.11mm diagonal",
        mounting_holes: { mh1: { pos: [4mm, 4mm], d: 3.2mm +/- 0.1mm source "drill table rev c", plated: true } },
        thermal_pads: { u1: { area: 400[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array under u1, calc rev c", pose: [30mm, 20mm] } },
        height_max: { mount_face: 6.5mm source "xt30 receptacle facet height plus 0.5mm seating", far_face: 0.1mm source "testpoint pads only on far face" },
        mass: 9g..=12g source "BOM roll-up rev c",
    }
    carry board_netlist: BoardNetlist role value = board.elaborate();
    carry pin_map: PinMap role value = board.pins(mcu: u2, fpga: u7);
    carry test_access: TestAccess role value = board.test_access();
    carry power_modes: PowerModes role value = board.power_modes();
}
```

`fw/sensor_fw.qz` (the 3.7 program with the tour's load line, the export proof and its policy, runtime and supervision written out):

```quartzite
use cuprite:sensor_board@c.board_netlist as board;
policy { ..std.policy, task.budget: explicit, task.deadline: period, startup.identity: check, pins.unused: analog, waivers: 1 }   // the bandwidth dc site is the one counted waiver

runtime {
    tick: periodic(board.tim6, at: 1kHz),
    cache: [art_i, art_d],                             // required on a part with a cache (quartzite 20.4)
    dispatch: [board.pendsv],
    budget_timer: board.tim7,
    stack: board.sram1[0x7000..0x8000],
    vectors: board.image.app,
    idle: wfi,
    fpu: save_in_isr(false),                           // required on a core with an FPU (quartzite 20.4)
    panic: reset_system,
    timing: measured,                                  // no static WCET in v0: WCET is the A5 term of the release relation (quartzite 0.1)
}
budget { flash: 60KiB, ram: 12KiB, stack: 2KiB, softfloat: 0 }

let batt = board.adc1.ch(1).sense(ref: board.vrefint, rails: 3, noise: 2count,
    bandwidth: .dc assumed(because: "a battery moves over minutes; sampled at 1 Hz", expires: "2099-12-31"),   // fixture date, as 14.5.5
    divider: board.batt_div.ratio,                    // Band<1> from the batt_div net's r_bt, r_bb
    map: |counts| (counts * ref / divider).div(4096, .round, to: mV<u16>));   // ratio = V_pin / V_batt (quartzite 16.3), so mv is the battery voltage
shared batt_mv: mV<u16> +/- auto = 0mV;               // the reading's bound travels with it
let cause = board.reset_cause;                        // bound at top level: meets startup.reset_cause: must_read of std.policy (quartzite 16.2)

task monitor(batt: Sensor<mV<u16> +/- auto>, mv: shared mV<u16> +/- auto, buzzer: Pin[Output], load: Pin[Output]) {
    static low: bool hyst(on: hi < 3100mV, off: lo > 3500mV, trip_within: 300mV) = false;
    static failed_reads: u16 = 0;
    let r = batt.read() within 2ms catch { failed_reads +|= 1; return; };
    mv.write(r);
    low.feed(r);
    load.set(not low);                                 // the discharge stops below 3.1V
    if low { buzzer.pulse(100ms); }
}

run monitor(batt, batt_mv, board.buzzer, board.load_en) every 1s budget 3ms frame 128B;   // policy task.deadline: period, so the deadline is 1s
watchdog board.iwdg every 250ms startup 1.5s window 50% {
    watch monitor within 2s;                            // the kick is derived from every leaf, never written
}
require batt_band: batt.err.wc.width <= 240mV;          // mv is the battery voltage: every error term is 1 / ratio^2 = 4 times the pin-scaled one
require imu_off_in_stop: never_both(board.u3.normal, board.u2.stop1) proves cuprite:sensor_board@c.exclusive_imu;
```

`cooling/chiller_loop.flu` is the listing of fluorite 8.1 with four deletions, none of which moves a printed number (the pump's 150 W enters the water whether or not its shaft is bound): the line `use cuprite:esc_a@r1.drive_limit as dl;`, the row `power: dl.motor_a.port at p1;`, the `shaft:` and `inertia:` fields of `p1`, and the line `carry p1.dynamics: Dynamics role value = pump_dynamics(primary.p1);`. The line `ta.rest -> plate.wall;` inside `thermal plate_path { .. }` is 8.1's own: it places the heat of the board's other parts (fluorite 2.4 and 3.4, board heat placed), which the package rows bound to at most 1 W per power mode. Its hand numbers are therefore 8.1's, sums included: `dp` proved against `<= 360kPa`, die 79.8 degC at `full` and 81.4 degC in `shut`, and 94.1 degC for the 60 W edit. Its waiver count is 8.1's too: the loop reads the six `.assumed` std rows of fluorite 8.1 (slug `assumed_row`), counted against the workspace `waivers = 6` (decision N14-L63).

Package rows (written by T43; every row with `source`; constrained so each tour line has one cause):

| Package | Rows the tour reads | Origin |
|---|---|---|
| `lib.st` | `stm32g474ceu6`: pins, power states `run(sysclk)`, `stop1`; ADC, `vrefint` band, `tim6`, `tim7`, `iwdg`, `sram1`, option bytes (as cuprite 7.19) | `.vendor`, guaranteed min and max |
| `lib.arm` | the `cortex_m4` architecture package: `cortex_m4.qzp`, `nvic.qzp`, `scb.qzp` (N14-Q283) | fixture values of `conformance/quartzite/_fixtures/g4/` |
| `lib.lattice` | `lfe5u_25f_6bg256c`: balls `c4`, `d4`, `p3`, configuration pins, `vcc`, `vccaux`, `vccio`, power state `active`, PLL VCO range, pad timing | `.vendor`, guaranteed min and max |
| `lib.example` | `eload_45w` (power states `sink` 0W..=45W, `off` 0W..=3W, pad `theta`), `tps63001`, `ldo_1v1`, `ldo_2v5`, `bno055`, `osc_50m` (`freq` 50MHz +/- 50ppm), `spi_nor_16m`, `buzzer_active_3v`, `xt30`, `jst_ph`, `tc2030`, `passives` (`r_2k2_0402` 1%, `r_10k_0402` 5%, `r_10k_0402_01pct` 0.1%, `r_1m_0402` 1%, every resistor `~ norm(3sigma)`; capacitors `-20%..+10% ~ uniform`; `l_2u2_0806`; `mounting_hole_m3`) | `.vendor`, guaranteed min and max, except the `bno055` typ-only timing rows, which grade `estimated` |
| `shop.example.materials` | `al_6061_t6_plate` | `.assumed` (the bracket's one counted waiver) |
| `shop.example.process` | `cnc_3axis`, `cnc_lathe` | `.shop_measured(..)` inside `expires:` |
| `std.media`, `std.pumps`, `std.fittings`, `std.valves` (the std 0.1 release the manifest pins) | `water`; `grundfos.cm3-4`; `elbow90`, `air_vent` and the correlation row `colebrook`; `constants` | `.assumed` in std 0.1 (illustrative bands; the six `assumed_row` waivers, decision N14-L82) |

The power states of every part other than `u1` dissipate at most 1 W in total in each power mode (the heat `ta.rest` places; decision N14-L49). The fixture facet `lfe5u_25f_6bg256c` lists only the balls the board names (a fixture reduction: cuprite v0 has no disposition line for the unused I/O of a part with no `af` table, Interfaces of decision N14-L70). Every pin name the board uses is present in its facet, the `vrefint` band of `lib.st` is at most +/- 0.5%, and `lib.st` gives `u2.pc13` and `u2.pc14` as GPIO pins.

Every dated item of the tour packages and sources expires `2099-12-31`, so no tour output depends on the run date (as 14.5.5).

Commands and expected exits are those of 1.3 (Workspace and commands). The acceptance case pins: the ledger excerpt of 1.3 step 7 (rows, outcome, grade, cause, `by`); `lithos check --release` exit 0 with `verdict: passed` and `grades.waivers: 8` (after the case's build command, the one command line `python3 -I build_tour.py` (11.11 `build`; a standard-library script of the case's `fixtures/`, copied into `ws/` with them), which runs `lithos derive`, `lithos check`, `qz build` and `gln build` in that order, the order of 1.3, then writes `dwg/BRK-100.pdf` and the five `drawing:` entries from the hashes `view characteristics` prints; the streams of the case's `expect_<verb>.json` files are taken before it (11.11, Runner); the pre-build state is the case `edit_0/`, an empty patch with no `build`, whose `check --release` exits 1 with `H52501 characteristics_uncited` naming `lug`, `spacer`, `standoff`, `cold_plate` and `bracket`, hematite 10.4); and the edit table of 1.3 step 7, one `conformance/shared/tour/edit_<n>/` per row.
