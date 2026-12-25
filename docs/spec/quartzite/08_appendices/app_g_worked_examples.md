# Appendix G. Worked examples

Up: [08 Appendices](README.md). Prev: [Appendix F](app_f_design_decisions_and_alternatives/00_appendix_f_design_decisions_and_alternatives.md). Next: [08 Appendices](README.md).

The quartzite half of the one BLDC example every facet cites (cuprite 7.19 boards `esc_a` and `esc_f`, galena 6.11 `foc_current`, lithos 14.5 vertical slice), and an EPS assist task. Every construct is defined in the section cited beside it; the expected diagnostics of each line are those of its section. Proof ids follow CANON K1. The conformance cases that use these programs ("the G.1 workspace") are in [cards/CARDS.md](../cards/CARDS.md).

## G.0 The smallest programs (v0)

A newcomer's four programs (blink, button, analog read and print, fade), each with its board source, the lines a first build may omit and an Arduino-to-quartzite table are the front copy of this section, [First programs](../00_front/01_first_programs.md) (decision N14-M234). What follows here is the cost study: one waveform, three program shapes, and what each takes from the part.

Three programs that produce the same 1 Hz waveform on `board.led`, cheapest first, on a Cortex-M0+ part (4 priority levels, `masking: source_set`, `cycle_counter: none`). Each is complete after its `use` line; the board carry supplies the pin's binding and `safe` level (5.1, 16.1, 16.2 (d)). The ledger lines are what the build report prints (27.4a; byte figures illustrative). The board `cuprite:blinky@r1` is the fixture `conformance/quartzite/_fixtures/blinky_r1/`, defined by this paragraph, and the three programs are the report cases `conformance/quartzite/reports/g0a/`, `g0b/` and `g0c/` (lithos 11.11), whose `expect_report.txt` holds the `runtime:` line and the ledger cells named below, byte figures masked. The fixture is that Cortex-M0+ part with `tim14`, `tim16`, `iwdg` and `wwdg`, no flash-interface cache and no MPU, `identity: strap([mcu.pb0], levels: [low])`, option bytes that start no watchdog (`iwdg.start: software`) and entry state `reset`; `board.led` is the pin `mcu.pa5`, bound `as gpio.out` (type `Pin<PA5>[Output]`, 19.1), on the net `led` written `safe(off: low)` and held low before firmware runs by a pull-down to `gnd` (cuprite 7.3; the LED is an actuator, 23.3), so a GPIO use drives it (G.0b, G.0c). G.0a uses the fixture `cuprite:blinky@r2` (`_fixtures/blinky_r2/`), the same board with `mcu.pa5` bound `as tim14.ch1` instead and strap level `high`, so the claim routes it (16.2 (c)).

**G.0a Hardware only: the baseline image, no handler.**

```quartzite
use cuprite:blinky@r2.board_netlist as board;
policy { ..std.policy, startup.identity: check, pins.unused: pull_down }
runtime { stack: board.sram[0x0F00..0x1000], idle: wfi, panic: halt }
let cause = board.reset_cause;                    // consumed at startup (16.2)
let t = board.tim14.claim(at: 1Hz +/- 1%, count: .edge);
let led = t.ch(1).pwm(out: board.led, duty: 50%);   // duty from the end of startup (5.1a); the timer drives the pin and no code runs after startup
```

Ledger: `runtime: baseline (no generated context)`; taken: tim14 (program claim), the pin; vectors bound 0; levels 0 of 4; generated RAM 0 B; floor: vector table, trap, clock, pins, panic region; crt0: none (no section is non-empty); stack guard via: bound only (no check point: no vector is bound, so `wfi` never returns); reset cause: not latched (bound, never read). On a board whose carry has `identity: none` the policy line is `startup.identity: unchecked assumed(because: "..", expires: "..")` with `waivers: 1` (16.2). No budget exists, so no monitor and no `timing:` entry; no task and no handler, so `std.policy` asks for no `watchdog` line.

**G.0b Pure interrupt: the baseline plus carried supervision (service 5), with the monitor declined (one counted waiver, 20.0).**

```quartzite
use cuprite:blinky@r1.board_netlist as board;
policy { ..std.policy, startup.identity: check, pins.unused: pull_down, waivers: 1 }
runtime { stack: board.sram[0x0F00..0x1000], init: [zero(.bss)], idle: wfi, panic: reset_system, timing: measured,
          budget_timer: none assumed(because: "one 2us handler at 2 Hz", expires: "2027-06-30"),
          measure_timer: board.tim16 }            // test builds only: this core has no cycle counter (28.4)
let cause = board.reset_cause;
let t = board.tim14.claim(at: 2Hz +/- 1%, count: .edge);
fn on_half(led: Pin<PA5>[Output]) inside interrupt { static on: bool = false; on = not on; led.set(on); }
board.tim14.update -> on_half(board.led) budget 2us as beat;   // the profile path; t.update names the same source (22.3)
watchdog board.iwdg every 2s startup 100ms { watch beat; }
```

Ledger: `runtime: supervision (carried by beat, n = 4)`; taken: tim14 and its vector (program), iwdg (watchdog); levels 1 of 4; no tick, no dispatch, no monitor; generated RAM 2 B (the carrier count and the mark of the watched handler); stack guard via: canary (mpu absent), checked at each return to idle; reset cause: not latched; waivers 1. The interrupt controller enters `on_half`; `wfi` idles; there is no scheduler in the image. `beat` is a watched handler (21.4) and carries the kick, so no tick is taken; its alive bound is derived from the timer's stated period, `max(2s, 500ms + J + R)` = 2 s (21.4), so no bound is written. What this line detects is a stopped timer, a masked vector or a handler that does not return; it is the weakest legal `watchdog` line, and the watched task of G.0c is the form that watches work.

**G.0c The `std.policy` task form: tick, one level, monitor, supervision.**

```quartzite
use cuprite:blinky@r1.board_netlist as board;
policy { ..std.policy, task.deadline: period, startup.identity: check, pins.unused: pull_down }
runtime { tick: periodic(board.tim14, at: 1kHz), dispatch: [board.spare(0)], budget_timer: board.tim16,
          stack: board.sram[0x0E00..0x1000], frames: board.sram.static, init: [zero(.bss)],
          idle: wfi, panic: reset_after(blackbox), timing: measured }   // measure_timer defaults to the budget_timer
let cause = board.reset_cause;
task blink(led: Pin<PA5>[Output]) { static on: bool = false; on = not on; led.set(on); }
run blink(board.led) every 500ms budget 20us;   // binding cause decides the reset cause (16.2); the report prints it
watchdog board.iwdg every 250ms startup 100ms { watch blink; }
```

Ledger: `runtime: tick, 1 level, monitor, supervision`; taken: tim14 and tim16 with their vectors, spare(0), iwdg; levels 3 of 4 (expiry, tick, dispatch); the kick is a step of the tick row (21.4) and takes no level; stack guard via: canary (mpu absent), checked at each dispatch; reset cause: not latched. The dispatch level is on `board.spare(0)`, not PendSV, because this core masks by source and PendSV has no enable bit (21.1). 1000 tick entries per second toggle a pin twice a second: the cost column of the ledger is where the reader sees that G.0a or G.0b is the cheaper program.

A program-written busy wait is not one of the shapes: the language has no busy wait to build one from (18). From v0.5 a `background` super-loop may wait on a `polled` or `busy` tick (20.4), each a ledger row; G.0d shows both.

## G.0d The floor on a tiny part (v1 architecture facts, v0.5 tick policies)

The same waveform on a hypothetical part `tiny8` of the smallest class 31.1.42 admits: 256 words of flash, 16 B of RAM, a 2-level hardware return stack, no interrupts; an RC oscillator at 4 MHz +/- 1 % and a 1 MHz instruction clock; one 8-bit free-running `tmr0` whose prescaler is shared with the watchdog; reset flags readable, none clearable. Board `cuprite:tiny_blink@r1`: `board.led` on `mcu.gp2`, bound and pulled as `mcu.pa5` on `blinky@r1`, `identity: none`. No fixture ships before v1; word and byte figures are illustrative, the counts and durations are derived below. The profile facts (16.1):

```qzp
interrupts: none;
call_stack: hardware(depth: 2);
frames: static;
vector_table: none;
peripheral cpu: CORE { time_source: [spin(resolution: 1cycles)]; }
peripheral tmr0: TMR0_8 @ 0x01 { time_source: [counter(width: 8)]; prescaler: shared(wdt); }
```

**The empty program: the floor itself.**

```quartzite
use cuprite:tiny_blink@r1.board_netlist as board;
policy { ..std.policy, startup.identity: unchecked assumed(because: "no strap and no revision register on tiny8", expires: "2027-06-30"), pins.unused: pull_down, waivers: 1 }
fuses { wdt: off }
runtime { idle: loop }
let cause = board.reset_cause;
```

```text
runtime: baseline (no generated context)                              tiny8
  resource          taken by    demanded by   cost
  floor             --          --            reset entry 0 w; clock 1 w (calibration load); pins 2 w; idle 1 w;
                                              vector table: none (interrupts: none); trap: none; crt0: none; panic: unreachable;
                                              stack guard via: depth bound (0 of 2 levels); reset cause: not latched (bound, never read)
  ram (generated)   --          --            0 B of 16 B
  flash (generated) --          --            4 w of 256 w
  not taken         tmr0, prescaler, wdt, gp0-gp3
```

There is no `stack:` and no `panic:` entry: the call stack is hardware and no fault vector or panic site exists, so either entry would be `Q34402 runtime_entry_unused` (20.0). Every one of the four instructions has a named demander, and no hardware resource and no RAM is taken.

**Blink on the polled counter.** `tmr0` at prescale 32 counts 32 us, so 500 ms is 15625 counts exactly (at prescale 256 it would be 1953.125 counts, `Q34808 tick_resolution_rounds_deadline`). A minimum wait is 15625 + 1 counts (13.1). The counter wraps every 256 x 32 us = 8.192 ms; the poll gap `g` is the wait loop itself, 12 cycles = 12 us, below the wrap (P1 of 20.4). Each half period lasts 500.000 to 500.044 ms (`(ceil(d / T) + 1) * T + g`, 13.1), times the oscillator band. `main` is the program's only context, so it is straight-line thread-mode code with no frame (20.4), and a `background` task is neither an `every` nor an `on e` task, so `std.policy` asks for no `watchdog` line (21.4).

```quartzite
use cuprite:tiny_blink@r1.board_netlist as board;
policy { ..std.policy, startup.identity: unchecked assumed(because: "no strap and no revision register on tiny8", expires: "2027-06-30"), pins.unused: pull_down, waivers: 1 }
fuses { wdt: off }
runtime { tick: polled(board.tmr0, at: 31.25kHz) }
let cause = board.reset_cause;
task main(led: Pin<GP2>[Output]) { loop { led.set(true); sleep(500ms); led.set(false); sleep(500ms); } }
run main(board.led) background;
```

```text
runtime: tick (polled)                                                tiny8
  resource          taken by       demanded by    cost
  tmr0              runtime.tick   sleep x2       31.25 kHz polled (prescale 32), 8 bit, wraps 8.192 ms; no vector
  prescaler         runtime.tick   tmr0           split shared(wdt); wdt off by fuse
  cpu               runtime.tick   sleep x2       poll gap 12 us; 100 % of thread mode while waiting
  call stack        --             --             depth 1 of 2 (main -> wait)
  floor             --             --             reset entry 0 w; clock 1 w; pins 3 w; idle: none (main never returns);
                                                  absent as above; stack guard via: depth bound (1 of 2 levels)
  ram (generated)   --             tick 3 B (last count 1 B, remaining 2 B)           3 B of 16 B
  flash (generated) --             floor 4 w, wait 14 w                               18 w of 256 w
  waits             sleep 500ms -> 15625 + 1 counts of 32 us; lasts 500.000..500.044 ms (x 0.99..1.01 clock)
  not taken         wdt, gp0, gp1, gp3
```

**The same blink on the busy provider.** One line changes; 500 ms is 500 000 instruction cycles, with no phase pad, and `tmr0` stays free:

```quartzite
runtime { tick: busy(board.cpu) }
```

```text
runtime: tick (busy)                                                  tiny8
  resource          taken by       demanded by    cost
  cpu               runtime.tick   sleep x2       500 000 cycles per wait (bundle checked at stage 9); no vector
  call stack        --             --             depth 1 of 2 (main -> spin)
  floor             --             --             reset entry 0 w; clock 1 w; pins 3 w; idle: none (main never returns);
                                                  absent as above; stack guard via: depth bound (1 of 2 levels)
  ram (generated)   --             tick 3 B (three loop counters)                     3 B of 16 B
  flash (generated) --             floor 4 w, spin 11 w                               15 w of 256 w
  waits             sleep 500ms -> 500 000 cycles; lasts 500.000 ms (x 0.99..1.01 clock)
  not taken         tmr0, prescaler, wdt, gp0, gp1, gp3
```

The ledger prices the choice: here `busy` is 3 words smaller and has no phase term; `polled` leaves thread mode free to poll other conditions between reads. The full-part end of the same language is section 1 with the ledger of 27.4a: services 1 to 6 entered, each resource a row; no shipped example enters service 7 beside them, and a two-core part is v1 (31.1.31).

## G.1 BLDC FOC current loop, PWM on an MCU timer (`esc`; v0, CANON K18)

The program is two files. `firmware/prelude.qz`, G.1 (prelude), declares every name the program uses and does not define; `firmware/esc.qz` is the program. `i_dq`, `fault` and `v_bus` are entries of `interface O` of the plant the pin `drive` reads and `duty_abc` is the signal of its `input u` (cuprite 7.13); an observable name in a claim, a term or an expectation resolves against the program's plant pins, and a name two pins export is written `<pin>.<observable>` (35); `vbus` is the sensor bound to the chain that observes `v_bus`. From the board carry `cuprite:esc_a` (16.2, cuprite 7.19) the program reads: `identity: strap([mcu.pc13, mcu.pc14], levels: [low, low])` (for `startup.identity: check`), the encoder pins `mcu.pb4 as tim3.ch1` and `mcu.pb5 as tim3.ch2` (for `let enc = board.tim3.count(..)`), and the chains and nets named below; G.1b additionally reads the derived role `fabric_done` of `esc_f` (17.2a).

G.1 (prelude):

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

The three function bodies are pure fixed-point arithmetic and are shipped with the conformance workspace (`conformance/quartzite/_fixtures/g1_workspace/firmware/prelude.qz`, the "G.1 workspace" of CARDS); their signatures above are normative.

G.1 (program):

```quartzite
use cuprite:esc_a@r1.board_netlist as board;          // 2.1; the board carry (16.1)
policy { ..std.policy, startup.identity: check, pins.unused: pull_down, waivers: 1 }   // a1b excepted: an ordinary exception (CANON K10); retire_waivers stays 0
runtime {
    tick: periodic(board.tim6, at: 50kHz), cache: [art_i, art_d],   // regen's 20us period and the 250ms kick (12500 ticks); tim6 is a basic timer, periodic needs no compare; the ART caches are on (20.4)
    dispatch: [board.pendsv, board.spare(0)], budget_timer: board.tim7,
    stack: board.sram1[0x6000..0x8000], frames: board.sram1.static, init: [zero(.bss), copy(.data, from: flash)],
    vectors: board.image.app, idle: wfi, fpu: save_in_isr(false),
    panic: reset_after(blackbox), timing: measured,    // every architecture exception no context survives reaches the generated prologue (CANON K37 (a))
}
let cause = board.reset_cause;
plant drive = cuprite:esc_a.drive_a#fit=2;            // day 1 may pin cuprite:esc_a.drive_a_avg#fit=1 (CANON K1); one line changes
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);   // 5.1a; CANON K2 carrier premise; K37 break path admitted
let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns);   // solved dead time -> board.bridge_a.t_dead_ctl (CANON K6b)
let ph_b = tim1.ch(2).pwm(out: board.g_bh, out_n: board.g_bl, dead_time: 95ns..=105ns);
let ph_c = tim1.ch(3).pwm(out: board.g_ch, out_n: board.g_cl, dead_time: 95ns..=105ns);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 95ns..=105ns);   // chopper brake_a (cuprite 7.19): the main output drives the low, sinking switch (net role brake_sink, cuprite 7.3); board.brake_a.t_dead_ctl; its break joins the prologue (CANON K37 (a))
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);       // duty clamp = duty_max of the CANON K2 rows (worked numbers: 0.88 passes, 0.95 refutes)
let adc1 = board.adc1.claim(trigger: tim1.update, offset: 0ns, min_sample_time: 0.5us);   // board.t_after_valley = 0.5us (offset + min_sample_time: the hold instant, 5 item 8); board.i_a.t_sample = board.i_b.t_sample = 0.5us (CANON K2)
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
    let i = clarke_park(ia.read() orelse return, ib.read() orelse return, theta);
    let vd = std.control.pid(rf.id - i.d, cfg_d, &st_d, pwm.sat);         // aw: back_calc(kb) (CANON K28); the error input is Q +/- auto (34.0)
    let vq = std.control.pid(rf.iq - i.q, cfg_q, &st_q, pwm.sat);
    pwm.duty(svm(inv_park([vd, vq], theta))) commit at tim1.update;       // T20202 commit_point_missing met; owner quartzite (CANON K6a); one grouped write
}
task regen(vbus: Sensor<auto>, brake: Pwm) {
    let v = vbus.read() orelse return;
    unmodelled regen_eps { detect: delay on v_bus = band(expr(response_time.hi)) source(wcet.regen) retire: twin }   // cuprite 7.19 cites quartzite:esc.regen.terms.detect
    if v.hi > 31.2V { brake.duty(100%) commit at tim1.update; } else if v.lo < 30.5V { brake.duty(0%) commit at tim1.update; }             // H14 action; .hi: clamp when the bus may be above (10.1); trip on .hi at the row's `when` level 31.2V, release on .lo below 30.5V, above the 30V supply top (.lo never exceeds the true bus; cuprite 7.5 H14 guard rule, 12.7); the 125us bound: period 20 + deadline 20 + commit wait 50 + v_bus chain delay 31.8 + conversion age 1.1 = 122.9us (12.7)
}
adc1.eos -> run current(ia, ib, enc, refs, pwm, &cause) deadline 40us budget 18us;   // released by the sequence tim1.update triggered: T = 50us from the route, no tick (22.2)
run regen(vbus, brake) every 20us deadline 20us budget 4us;               // above current: derived levels (20.1)
watchdog board.iwdg every 250ms startup 1.5s window 50% { watch current; watch regen; }   // alive bounds derived (21.4): detection 250ms + T_hw; MCU-timer PWM: no heartbeat clause; CU-B2 row 1 proved by task current's prologue (23.5, CANON K37)

require i_bound: norm(i_dq) <= 30A observe [i_dq, duty_abc, fault] evidence i_bound_sweep proves cuprite:esc_a.bridge_a.phase_limit;   // closes at the posture of the sim test's result (lithos 11.3); the same line as lithos 14.5.4
progress vbus_clamp: on v_bus within 125us when v_bus > 31.2V;             // regen path, H14; matches cuprite 7.19's row (same bound, observable `v_bus`, same `when` arm, CANON K7)
unmodelled rel_eps {
    a1a_on:  dyn     on i_dq = band(+-0.5%) source("lib.st.stm32g474ceu6 timer and adc rows, authored") retire: twin,
    a1a_off: dyn     on i_dq = band(+-1%) source("lib.example.shunt_1m_2512 tolerance row, authored") retire: bench(conform),
    a1b:     dyn     on fault = band(0..=1) source("stm32g4 errata ES0430, authored") retire: bench(fault_inject),   // excepting it is 1 against `waivers` (CANON K10)
    a2       = board.i_a.terms.offset,                                  // cited, owned by cuprite (CANON K3)
    t_adc    = board.i_a.terms.trigger_delay,                           // cited; not re-banded
    a5:      delay   on duty_abc = band(expr(max(0, response_time.hi - deadline_assumed) + jitter.hi)) source(wcet.current) retire: twin,   // CANON K9 A5 row
    a6:      param   on i_dq = exact source(proof(a6_manifest)) retire: proof,   // Proof@1 from the lowering_manifest derivation plus the zero-mismatch b2b run of this image (CANON K9, K32, K33)
    a7:      delay   on duty_abc = band(0ns..=2.5ns) source("board oscillator 50 ppm x 50 us carrier period, authored") retire: bench(clock)
}
variant release within(rel_eps);
requires: ladder [i_bound: residuals_closed_except [a1b]] envelope { max_hil_debt: 0.2 }
```

What the rules give for this fragment: `regen` (D = 20 us) is one task level above `current` (D = 40 us), so the two `dispatch` vectors are both used; the handlers are the `adc1.eos` release epilogue and the periodic tick; the kick rides the tick. The response-time rows follow from the example profile values of the fixture package `lib.st.stm32g474ceu6` (the G.1 workspace), which are section 1's example values scaled by 0.5, in us: tick body 1.0, `adc1.eos` epilogue 0.5, `c_dispatch` 0.5, entry and exit `hi` 0.1 (`lo` 0), `c_bt` 0.125, `c_exp` 0.125, the runtime's longest generated section 0.25 (the `B` of every row), count quantum `q` 0.006, and `c_mode` 0.125 (no section 1 value; G.1 declares no mode, so no step region is a `B` candidate). With the covers of 20.4 (`N` counts each higher handler's entries over the window plus one unit at each of its boundaries: start, end and each preemption by a higher task) and the recurrence of 21.3: tick C 1.237, R 1.487 (T = D = 20); `adc1.eos` epilogue C 1.073 (N = 3), R 2.560 (T = D = 50); `regen` C 5.284 (N = 6), J 1.487, R 7.844, R + J 9.331 <= 20; `current` C 20.404 (N = 16: tick 2 + 5, `adc1.eos` 1 + 5, `regen` activations 3), J 2.560, R 34.769, R + J 37.329 <= 40, margin 2.7; U = 0.756. Scaling every profile value by `k`, `current` fails first, at `k` = 1.24 of these values; on section 1's unscaled values (`k` = 2) the build prints `Q34501 rta_deadline_miss: current may miss its 40us deadline: R + J = 60.5us`. The values are example values (App E); the bring-up plan measures the entry intervals and the `timing: measured` budgets (28.4); the dispatcher, tick and expiry costs stay profile values. The veteran's alternative is also legal: `adc1.eos -> foc_isr(..) budget 18us as loop;` with `watch loop`, one exception entry per period and no `restart`; the ledger prices both.
**What a first spin of G.1 may omit (decision N14-M234).** Under `#![profile(bringup)]` (27.3a): the `runtime` block (read as `runtime { ..board.runtime }`), `startup.identity` and `pins.unused` in the policy, `let cause` (and the `cause` parameter of `current`), and the `watchdog` line (the break path of G.1 is CANON K37 case (a), which does not rest on the watchdog). In any build that makes no release claim: `plant drive`, `require i_bound`, `progress vbus_clamp`, the `unmodelled rel_eps` set, `variant release within(..)` and the `requires: ladder .. envelope` line; each cuprite row they prove then stays `unproved` on the board, which blocks only `--release`. Never omitted, in any profile: `dead_time:`, `break:` and `max:` on the claims (CANON K2, K6, K37), `trigger:`, `offset:` and `min_sample_time:` on the ADC claim, `commit at` on each duty write, `budget` on every run line and arrow, and `from board.<chain>` on each `sense` claim.

Proof ids this program emits (CANON K1): `quartzite:esc.current.proof.settle_window.duty_max.i_a`, `quartzite:esc.current.proof.settle_window.duty_max.i_b`, `quartzite:esc.current.proof.dead_time.bridge_a.dead_time`, `quartzite:esc.current.proof.dead_time.brake_a.dead_time`, `quartzite:esc.current.proof.panic_path.hard_fault`, `quartzite:esc.regen.proof.regen_latency.progress.vbus_clamp`, `quartzite:esc.current.proof.i_bound` (proves `cuprite:esc_a.bridge_a.phase_limit`), `quartzite:esc.current.proof.a6_manifest`. Registers it writes (CANON K1, K2, K6b): `board.bridge_a.t_dead_ctl` and `board.brake_a.t_dead_ctl` (both the solved 5.1a dead time, equal because both channels are on `tim1`), `board.t_after_valley` (0.5 us: offset 0 ns plus `min_sample_time`, the hold instant of 5.1a rule 8) and `board.i_a.t_sample`, `board.i_b.t_sample` (0.5 us). Port bindings (CANON K4 footnote): `quartzite:esc.current.pwm` and `quartzite:esc.current.brake` name the claim handles `pwm` and `brake`; a claim handle is addressed under the unit that proves its bridge's K6a rows (`current`, the commit owner of `tim1`), whichever task writes it.

Ladder (derived, printed by `lithos check --ladder`): SIL (`sim`, `host`) closes logic and the nonfinite monitor; PIL (`twin`, `target(stm32g4, lockstep)`) runs b2b (bit-equality evidence, grade `estimated`; a6 retires to `exact` only with both the manifest derivation and a zero-mismatch run of this release image, CANON K9) and moves a5 and t_adc to `estimated` (posture `simulated(target)`, CANON K16); HIL (`bench`, `rig(foc_rig)`, v0.5) closes controller-side residuals only; real-article bench closes a1a_off, a2, a7 and plant realization. a1b is not a premise (its retire names a level): it is an excepted term, 1 against `policy { waivers }`, still in `bench_residuals`, `hil_debt` and `gating_debt` (so against `max_hil_debt`, CANON K10, K35). t_adc retires at `twin` per its cuprite row (cuprite 7.19) (`proof` only for a static trigger offset). `fidelity` alias e.g. `sw@50us/fit2`.

## G.1b The same drive with PWM in fabric (`esc_f`)
Fragment: the board `use` line (`use cuprite:esc_f@r1.board_netlist as board;`), `policy` and `runtime` are G.1's. Board `esc_f` (cuprite 7.19): the gates are FPGA pins, so this program has no PWM claim; galena's `foc_current` is the K6a commit owner and quartzite is the bus master, the H14 prover and the CU-B2 row 2 prover.
```quartzite
use galena:foc_current.regmap as regs over fpga_link;   // fpga_link: the 12.3 driver on spi1 (nets bus_sck, bus_cs_n, bus_mosi, bus_miso); toolchain 0.2 lowers it                 // galena's regmap carry (CANON K8): field reset values and commit events are galena's (galena 6.8)
let adc2 = board.adc2.claim(continuous, min_sample_time: 0.5us);   // free-running (5.1a)
let vbus = adc2.ch(3).sense(from: board.v_bus, bandwidth: 5kHz, alias_margin: 20dB);    // free-running MCU ADC: no window row (CANON K2)
task bus(cmd: Latest<DriveCmd>) {                     // Latest<T>: 12.5
    let c = cmd.get() orelse return;
    regs.refs.write(id_ref: c.id_ref, iq_ref: c.iq_ref);   // galena commit group `refs`: one grouped write (Q33601 commit_group_split if split)
    if c.arm { regs.gains.write(kp: c.kp, ki: c.ki); regs.theta_off := c.theta_off; regs.enable := .enabled; }   // re-arm (17.2a, 23.5): every reset and every trip return enable to .disabled; the trip also returns gains and theta_off to their reset value 0 (galena 6.11 regmap, `reset_on wd.trip`), so they are rewritten before enable, the order galena 6.11.3 step 2 states (theta_off is the electrical zero from re-alignment; refs are rewritten every release above, duty_lim resets to its 0.88 clamp, brake_duty is task regen's)
}
task regen(vbus: Sensor<auto>) {
    let v = vbus.read() orelse return;
    unmodelled regen_eps { detect: delay on v_bus = band(expr(response_time.hi)) source(wcet.regen) retire: twin }
    if v.hi > 31.2V { regs.brake_duty := 0.99.to(fixed<u16, frac: 16>, .floor) within 10us orelse panic(.brake_link); } else if v.lo < 30.5V { regs.brake_duty := 0.0.to(fixed<u16, frac: 16>, .floor) within 10us orelse panic(.brake_link); }             // one fpga_link transaction each (17.2a, N14-M214): a 32-bit frame, 3.2us at the 10MHz f_sck_max of galena 6.11, at most 6.1us at the MCU's 5.3MHz divider; the driver never retries, so a failed write faults regen; H14 action on esc_f: the brake chopper's setpoint (galena 6.11; fixed<u16, frac: 16> (galena fixed<u16, frac: 16>) tops out below 1.0); never regs.enable := .disabled, which also gates the chopper (17.2a)
}
run bus(cmd) every 1ms deadline 1ms budget 100us;
run regen(vbus) every 20us deadline 20us budget 4us;                // the transaction is a `waits` suspension (S_i <= 6.1us, 21.3), charged in R_i, not in the budget
watchdog board.iwdg every 250ms heartbeat board.hb every 1ms startup 1.5s window 50% { watch bus; watch regen; }   // RTL PWM: CU-B2 row 2 is due and proved by the watchdog line (21.4)
progress vbus_clamp: on v_bus within 125us when v_bus > 31.2V;            // cuprite esc_f's H14 row, proved_by quartzite:esc_f.regen: 12.7's sum is G.1's 122.9us, since the register write ends inside regen's response (<= D = 20us), so the frame adds no term; the commit wait is galena's commit event (N14-Q164)
```
A write to a `regs` field needs no `commit at` in quartzite: the field's own `commit at` (galena 6.8) meets `T20202 commit_point_missing`, and its commit event is galena's (20.1). Proofs this program emits (CANON K1): `quartzite:esc_f.watchdog.proof.heartbeat_ceases.heartbeat` (`2 * 1ms + hb_jitter <= 2.1ms`, `1.5s >= 20ms`, premise `iwdg.start: software`; 21.4) and `quartzite:esc_f.regen.proof.regen_latency.progress.vbus_clamp`.

## G.2 EPS assist torque (v0)
G.2 is a fragment; its `use`, `policy`, `runtime`, modes (`run`, which is the `entry` mode, and `safe_hold`, which `eps_cal` enters on an invalid page, 25.1; neither stops `assist`; the profile range `flash.cal` is taken to span the pages `switch page_flip` writes, as s25 requires of an `at` range) and `watchdog` line are those of a program like G.1.
```quartzite
unit nm_per_s = N*m/s;                                // 2.3 unit declaration: a compound unit as a type head
calibration eps_cal at flash.cal version 1 compat backward checksum crc32 switch page_flip on .invalid -> safe_hold {
    assist_gain: f32 in 0..=3.0 from external("eol_tuning"), max_rate: nm_per_s<f32> in 1[N*m/s]..=50[N*m/s] from external("eol_tuning") }
task assist(tq: Sensor<auto>) {
    static torque_cmd: [N*m]<f32> mirrored(complement) = 0[N*m] on [mode.run.entry, mode.safe_hold.entry, .nonfinite] -> init;
    let t = tq.read().to(f32, .check) orelse return error.TorqueSensor;   // Q25508 nonfinite_into_state gate
    let raw = eps_cal.assist_gain * t;
    torque_cmd = std.control.limiter(raw, max: -8[N*m]..=8[N*m], rate: eps_cal.max_rate);
}
run assist(tq) every 1ms deadline 1ms budget 300us;
unmodelled eps_sense { torque_sensor = board.tq.terms.latency }
variant release within(eps_sense);
```
Mutation suite on the limiter (28.5). Plant fault boundaries stay vehicle-level and are not displaceable.

## G.3 Ladder of G.1 across two releases (illustrative numbers)
| release | A5 retire | bench_residuals | hil_debt (about) | gating_debt (about) | waivers / retire_waivers |
|---|---|---|---|---|---|
| v_n | `twin` (estimated; no static WCET) | 4 (a1a_off, a1b, a2, a7); a5 open at `twin` | 0.31 | 0.31 (no premises) | 1 (a1b) / 0 |
| v_n+1 | `proof` (a core admitted for static WCET, v0.5, 21.3 and 39.1a, with `current` and `regen`, their vectors and the data they read placed `#[place(fast)]` in CCM SRAM so no cache or flash stall is in their path; a5 `exact` when a static WCET `Proof@1` shows response_time within deadline, CANON K9) | 4 | 0.19 | 0.19 | 1 (a1b) / 0 |

Reduction comes from A5 moving to `proof`, not from waivers; the a1b waiver is constant across releases. `hil_debt` is the CANON K35 sum (margin <= 0 gives `inf`). v_n is refused at release (`gating_debt` 0.31 > `max_hil_debt` 0.2, CANON K35); v_n+1 is admitted.
