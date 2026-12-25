# Appendix A. Spelling cheat sheet

Up: [08 Appendices](README.md). Next: [Appendix B](app_b_cards_without_mined_or_incident_evidence.md).

One lookup table of "you mean / write / not" for the spellings of this specification. Every row is a summary of the section named in it; the section is normative, this table is not. The "Not" column lists the spelling a C programmer reaches for, or a spelling quartzite refuses.

## A.1 Core spellings

| You mean | Write | Not |
| --- | --- | --- |
| floor / ceil / nearest / exact integer division | `a /_ b`, `a /^ b`, `a /~ b`, `a /! b` | `a / b` |
| divmod | `(q, r) = a.divmod(b)` | `a /% b` |
| call a vendor C function | `extern "C" from "<h>" lib "<a>" ram n uses(..) { fn f(..) -> T budget d stack n effects(..); }` and `unsafe { f(..) }` (41.10a, v0) | an unchecked `extern` prototype |
| saturating / wrapping add | `a +\| b`, `a +% b`, `x +\|= 1` | `min(a + b, MAX)` |
| exact / saturating float op | `a +! b`, `a +\| b`; directed: `a.add(b, .toward_pos)` | |
| narrow with policy | `x.to(u8, .sat)`, `try x.to(u8, .check)` | `(uint8_t)x`, `as u8` |
| binding that always saturates | `var d: int<0..=1000> sat` | |
| hysteresis | `static hot: bool hyst(on: lo > 80degC, off: hi < 75degC, trip_within: 4K) = false; hot.feed(temp);` | state machine by hand |
| debounce | `static pressed: bool debounce(20ms) = false; pressed = btn.pressed();` | shift register and mask |
| low-pass / any LTI filter / median / Kalman | `static t: degC<f32> ema(tau: 2s) = ..;` / `sat filter(h_lp.to(z, .tustin(prewarp: none))) realization(.df2t) output(.end_of_release)` / `median(5)` / `kalman(F, H, Q, R)` | alpha by hand, filter objects |
| cross-release variable in a task | `static n: u16 = 0;` | `static` inside the function |
| a reading with its uncertainty | `shared v: mV<u16> +/- auto`; `if v.hi < 3000mV` | a tolerance in a comment |
| bit field, bit, concat | `x[7:4]`, `x[3]`, `hi ++ lo` | shifts and masks |
| modulo | `a % n` (floor, `0..=n-1`) | `((a % n) + n) % n` |
| float equality | `x in y +/- 1ulp`, `x in y +/- auto`, `x.same_bits(y)` | `x == y` |
| three-valued threshold | `match x.cmp(y +/- tol) { .below => .., .inside => .., .above => .. }` | `match x vs ..` |
| wrap-aware ordering | `a before b`, `a after b`, `a.dist(b) <= 50ms` | `a < b`, `(int32_t)(a - b) < 0` |
| deadline | `let d = deadline(50ms); if now() >= d` | `now > start + 50` |
| how old is it | `age_of(x) > 50ms` | `micros() - last_us` |
| units | `500ms`, `3.3V`, `16MHz`, `100kohm +/- 1%`, `9.81[m/s^2]` | `500`, `3300`, `16000000UL` |
| duration to ticks | `d.to(Ticks<C>, .ceil)` or `within d { }` | `(d + T - 1) / T` |
| constructor / register write / partial update | `Ctrl(mode: .pwm, en: true)`, `ucsr0c.write(..reset, ucsz: .bits8)`, `cfg.modify(f: v)` | `UCSR0C = 0x06`, builder closures |
| periodic task with resources | `task t(s: Sensor<mV>, x: shared u16) { }` + `run t(batt, n) every 10ms deadline 10ms budget 1ms;` | timer ISR, flag, globals, `volatile`, a priority number |
| timeout | `let v = f() within 2s orelse ..;` | manual deadline |
| CPU bound on a locked or masked body | `lock q budget 5us { .. }`, `atomic budget 2us { .. }` (`within` is wall clock only) | `lock q within 5us` |
| one sensor, many readers | `shared v: mV<u16> +/- auto = 0mV;` + `run std.publish(batt, v, wait: 2ms) every 100ms deadline 100ms budget 50us;` | `mux`, a reader per task |
| a function that does not return | `fn die(c: PanicCause) -> noreturn { fault(c) }` (checked: every path ends in a `noreturn` expression, 3.0) | `__attribute__((noreturn))` trusted, `-> never` |
| pin | `cs.assert()`, `cs.release()`, `if btn.pressed()` | `PORTB &= ~(1<<4)` |
| flag clear | `tifr0.clear(.tov0)` | `TIFR0 \|= (1<<TOV0)` |
| multi-register config | `tca0.config.write(wgmode: .single_slope, enable: true)` | three writes in the right order |
| 16-bit AVR register | `tim1.count = 0x1234;` | `ATOMIC_BLOCK { TCNT1 = .. }` |
| shared data | `lock x { x += 1; }`, `let v = x.read();`, `lock (a, b) { }` | `cli(); ...; sei();` |
| software FIFO | `shared q: queue<u8, 64>`; `q.push(b) orelse ..`; `q.pop() orelse continue` (lock-free only without `push_overwrite`) | a hand-rolled ring with head/tail indices |
| a part's interrupt line that stays asserted | `board.x.level(.asserted) -> run t(..)` | an edge ISR that misses events, or one that re-enters forever |
| what an absent part does | `let imu = board.i2c1.part(..) on .init_error -> degrade;` | an init that hangs or panics |
| what a task's error does | `run t(..) every 1s deadline 1s budget 1ms on .error -> count(errs);` | an ignored return code |
| supervised restart | `on .fault -> restart(max: 3, within: 10s, then: reset_system)` | a restart loop |
| jump to the bootloader | `exit to(board.dfu_boot) { boot_req.store(BootReq(magic: .dfu)); }` | a magic word at a hand-typed address |
| electrical angle | `theta_m.wind(POLE_PAIRS)` | `theta_m * POLE_PAIRS` on a raw `uint16_t` |
| wait for a condition in a task (the task suspends, other contexts run) | `await cond within d` (21.1) | flag polling; `sleep_until(..)` in a budgeted task (`Q34014 effect_sleeps_in_budgeted_task`) |
| stop the CPU until a condition (no other context has work) | `sleep_until(flag.read())` (21.1, 13.1) | `sei(); sleep_cpu();` |
| ADC with fault detection | `let s = board.adc1.ch(4).sense(.., rails: 3);` (`Q25606 sensor_rails_below_noise` for a declared noise of 2 counts or more, 12.2) + `match s.read() { ok(v) => .., error.Clipped(..) => .. }`; on a board with a cuprite sense chain, `let s = board.adc1.ch(4).sense(from: board.batt_chain);` reads the rails, gain and noise from the chain (12.1) | `if (raw >= 1020)`; restating a chain fact in firmware (`C53706 sense_fact_restated`) |
| a second master takes a bus | `mode fpga_boot case board.phase.config { dormant [logger]; }` (20.6) | pins set high-Z by hand and a comment |
| MCU loads an FPGA | `const bit: []u8 at flash = from galena:top.impl_result.bitstream;` + `fpga.load(bit) within 200ms` (19.3) | a bit-banged loader and a magic delay |
| fire a squib once | `let a = sq.arm(hold: 10s) within 50ms orelse ..; await fire_cmd ..; a.fire(for: 50ms);` (19.4) | two GPIO writes in one function |
| I2C / SPI part | `let imu = board.i2c1.part(bno055, at: 0x28, reset: via(..));` + `imu.gyro.read()` | register addresses, casts, mode numbers |
| interrupt on a vector / pin | `board.usart1.rxne -> h(rx, q) budget 2us;`, `board.btn.falling -> h(..) budget 2us every >= 10ms;` (a pin edge is rate-bounded, 22.3) | `ISR(USART1_RX_vect)`, EXTICR writes |
| timer-triggered ADC into a ring, consumed | `board.tim2.update -> board.adc0.scan(..) -> buf: ring<..> -> { half -> e; };` / `buf.take_half() orelse { .. }` | `TRGO`/`DMAMUX` writes, `HAL_ADC_Start_DMA` + callbacks |
| fallible chain / optional chain (one flat outcome, `?U!E`, 15.3) | `try x !> $.parse(Hdr) !> check($, max) \|> body_of` / `cfg !> $.wifi !> $.ssid orelse d` | three `if (.. < 0) return`, nested null checks |
| iterative solver | `sqrt_cordic(x) for 12 steps`, `solve(q) within 300us orelse ..` (with `step budget d` on the solver under `timing: measured`, 15.6) | `while (err > tol) step();` |
| rotation step / covariance / solve | `R = R + omega * dt;` / `P = (..).sym();` / `try A.cholesky(); L.solve(b)` | `R += dR`, `0.5*(P+P')`, `inverse(A) * b` |
| transfer function / discretize / certify | `const h_lp = 1 / (1 + s*tau);` / `h_lp.to(z, .tustin(prewarp: f), ts: 1ms)` / `require stable: cl.stable();` | hand-derived difference equation, MATLAB `c2d` pasted as numbers |
| config load / untrusted input | `eeprom.parse(Settings) orelse Settings.defaults()` / `x.parse(int<0..=max>)` | `eeprom_read_block` + checks, `assert` |
| watchdog | `supervise root: Watchdog(board.wdt) every 250ms startup 1s window 50% { leaf t1; leaf t2 within 2s; }` (21.4; the kick is derived) | `wdt_reset()` in the loop, a kick in a timer ISR (`Q34305 wdt_kick_from_handler`), a `watchdog .. check_in [..]` block (`Q10347 watchdog_block_retired`) |
| liveness of a free-running task | `alive;` after the validation arm of its input (21.4) | a heartbeat refreshed by every received message (`Q33107 alive_before_validation`) |
| what the runtime may use | `runtime { tick: periodic(board.tim6, at: 1kHz), .. }` | a HAL that takes TIMER0 silently |
| what the language may assume | `policy { ..std.policy }` | defaults nobody chose |
| what the program may cost | `budget { flash: 28KiB, stack: 1KiB, softfloat: 0 }` | `-Wstack-usage`, a spreadsheet |
| architecture claim | `require no_flow: (select a in arrows where a.from == logger and a.to == motor).empty();` | a slide |

## A.2 Control, power stage and evidence

| You mean | Write | Not |
| --- | --- | --- |
| a PWM timer | `let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);` (frequency an interval, solved to the grid and printed, 5) | prescaler, `ARR` and `BDTR` writes |
| a complementary PWM channel with dead time | `let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns);` | a `DTG` value worked out by hand; `out_n:` without `dead_time:` (`Q43015 dead_time_missing`) |
| a simple PWM pin | `board.led.pwm(at: 1kHz)` (a take of the pin's netlist timer) | a second `at:` on a taken timer (`Q43001 resource_taken_twice`) |
| a duty that lands at a period boundary | `ph_a.duty(37.5%) commit at tim1.update;` | a compare-register write from a slower task (`T20202 commit_point_missing`), a bare `0.375` (`R25218 bare_int_to_port`) |
| three phases at once, clamped | `let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);` + `pwm.duty(svm(v)) commit at tim1.update;` | three compare writes (`Q33601 commit_group_split`), a `DUTY_MAX` recomputed by hand |
| a current sample at the PWM valley | `let adc1 = board.adc1.take(trigger: tim1.update, offset: 0ns, sample_time: 0.5us);` + `let ia = adc1.ch(1).sense(from: board.i_a);` | `TRGO` and `JEXTSEL` writes; a sample time the ADC does not offer (`Q43018 sample_time_not_in_facet`) |
| a parameter from a slower context | `param kp: f32 from slow_task commit at control.release_start;` | a shared float read in the middle of a computation |
| an edge source that can storm | `source rx_edge: event(board.exti5) rate ..=9.6kHz on .storm -> mask_for(1ms);` | an EXTI ISR with no rate bound (`Q34712 storm_unhandled`) |
| an angle-domain trigger | `source crank: event(board.tim2.capture) domain angle(marks: 60, gap: 2) rate ..=7000rpm on .storm -> escalate;` + `run injection(crank) at angle 10deg before crank budget 40us;` | a capture ISR that schedules by hand |
| controller state across modes | `task current(..) { static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero on [mode.align.entry, mode.drive.entry, .disarm] -> init; .. }` (10.2; named outside the body as `current.st_d`) | an integrator that keeps the last mode's value (`Q26501 state_lifecycle_incomplete`) |
| a PID with anti-windup | `std.control.pid(id_ref - i.d, cfg_d, &st_d, pwm.sat)` with `aw: back_calc(kb)` in the `PidCfg` (34.0) | `i += ki * e * dt` under a clamped output (`Q26502 saturation_unobserved`) |
| a rate or torque limiter | `std.control.rate_limit(raw, up:, down:)`, `std.control.limiter(raw, max:, rate:, override:)`, each the whole right-hand side of a plain `=` to a whole `static` (10.2) | a hand-rolled slew limiter per loop |
| an IEEE float entering controller state | `let t = m.thrust.to(f32, .check) orelse return;` before the `static` update (9) | a bus float copied into a filter state (`Q25508 nonfinite_into_state`) |
| a range check that NaN cannot pass | `match` with an explicit `nan` arm (9) | `not (x in lo..=hi)` on `f32 \| nan` (`Q25509 nan_passes_range`) |
| a clamp | `clamp(x, lo, hi)` with `lo <= hi` proved (9) | `constrain(x, -max, max)` with `max` unchecked (`Q25409 clamp_bounds_unproved`) |
| a heartbeat to a fabric watchdog | `supervise root: Watchdog(board.iwdg) every 250ms heartbeat board.hb every 1ms startup 1.5s window 50% { .. }` (21.4) | a pin toggled from a timer ISR; a heartbeat outside the root (`Q33106 heartbeat_unrooted`) |
| re-arming a bridge tripped by the fabric | `regs.enable := .enabled` once the root is live (17) | a firmware constant for the reset value |
| calibration values | `calibration motor_cal at flash.cal_page version 1 compat backward checksum crc32 switch page_flip on .invalid -> safe_hold { kp: f32 in 0.1..=5.0 from external("tuning") }` (25) | a const table patched in the hex file |
| a limit relaxed during calibration | `relax i_bound: \|i_dq\| <= 45A assumed(cal_relaxation, because: "..", expires: on mode_exit);` inside the calibration `mode` (25) | `if (calibrating) skip_limit();`, an expiry other than `on mode_exit` (`Q17204 cal_relaxation_unexpired`) |
| a critical variable with a check copy | `static torque_cmd: [N*m]<f32> mirrored(complement) = 0[N*m];`, `ecc` after the type for ECC RAM (25) | a hand-kept inverted copy |
| the age of a retained timestamp | `if s.t.epoch == now().epoch and now() - s.t < 5s` (13, 25) | `millis() - stored_ms` after a reset; `.rebase(..)` across a reset epoch (`Q44802 age_across_reset`) |
| a plant model from the board | `plant drive = cuprite:esc_a.drive_a#fit=2;` (the fit pin is mandatory, 35) | plant parameters copied into firmware constants (`R26332 fit_unpinned`) |
| the release image against the host build | `unmodelled rel_eps { .. }` + `variant release within(rel_eps);` (35, 39) | "zero waivers" asserted in a README |
| tests that must catch a weakened limit | `suite safety { mutate: [limits, comparisons, constants], kill_min: 100% }` (28) | coverage percentages as a gate |
