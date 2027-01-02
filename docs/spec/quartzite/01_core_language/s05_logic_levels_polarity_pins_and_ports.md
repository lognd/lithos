# 5. Logic levels, polarity, pins and ports

Status: current

## 5.1 Rules

Since 1.0: [8. Pins](../1.0/08_pins.md) goes before this text.

Three types, no implicit conversion between any pair:

| Type | Values | Source | Conversions |
| --- | --- | --- | --- |
| `bit` (= `u1`) | 0, 1 | register fields, packed layouts | `.level()` (1 is `hi`), free; to `bool` by comparison (`b == 1`); a one-bit field with yes/no meaning is declared `bool` in the layout (4.1), and `x[k]` on a `uN` is `bool` |
| `level` | `lo`, `hi` | pin input registers, port reads | `.bit()` free; `.asserted(pol)` needs a polarity |
| `bool` | `true`, `false` | logic | to `level` only through a pin or an explicit polarity |

- Polarity is declared once, in the cuprite board netlist, on the pin's net member (`u2.pb7 as gpio.out active_low`, 16.3; a `gpio.<dir>` member without `active_low` is active high). User code sees only `bool`: `nreset.assert()`, `nreset.release()`, `cs.set(true)`, `if btn.pressed()`. `pin.level()` gives the raw `level`. A pin used through `assert`, `release`, `set`, `pressed` or `asserted` whose net member has no `as gpio.<dir>` binding, and so no polarity, is `Q07101 pin_use_missing`.
- `initial` is mandatory for every output the program names, that is, holds as a `Pin[Output]` (by a `let`, a `run` or arrow argument, `.output(..)`, a call that drives `board.<pin>` itself (`board.cs.assert()`, B5.1) or a named argument of a port's `write(..)`; a pin a channel claim or a sensor's `reset: via(..)` consumes is none, 5.1a, 12.3, nor is a `rail` enable, which is a `Rail` (16.2); startup gives no other pin an `initial`, though its own steps set some (S4, 20.0)): a `gpio.out` member whose net carries a `safe(off: low | high)` clause, written or derived (cuprite 7.3), starts at that off level, its `initial`; any other output states it with `.output(initial: ..)` (`Q07102 fact_pin_initial_missing` if neither). The profile applies it in the glitch-free order (STM32: `ODR`, `OTYPER` and `PUPDR` before `MODER`; AVR: `PORT` before `DDR`, whose intermediate state is "pull-up enabled" for one instruction, a documented fact the profile states).
- `signal<pol>` is the type of a pin's reading. `and` or `or` on `signal`s of *different* polarity is `R25217 polarity_mixed`; on `bool`s it is ordinary logic.
- **Ports.** A whole-port read is `levels<N>`, never a `uN`. Indexing by a pin gives that pin's `signal`. A whole-port write is `board.<port>.write(led: true, nreset: false)`, `<port>` a GPIO port of the profile: one named `bool` argument per pin of that port, the same named-argument form as a register write (17.1); unlisted pins keep their value (masked RMW or set/clear registers). A bare integer written to a port is `R25218 bare_int_to_port`.
- **Output latch vs input register.** `pin.level()` reads the input synchronizer (`PINx`, `IDR`); `pin.driven()` reads the output latch (`PORTx`, `ODR`), type `drive`. `pin.conflict()` is `level() != driven().level()` on an output pin: the runtime answer to a short the netlist did not know.
- **Drive.** Open-drain and tri-state outputs have `drive = lo | hi | z`; push-pull `lo | hi`. `z` on push-pull is `Q23501 pin_drive_mode_unsupported`. Inputs have no drive; the pull is a netlist fact. Modes: `input pull_up | pull_down | floating | analog`, `output push_pull | open_drain`, `speed` (slew) the fastest the part offers, printed in the build report, `schmitt` where selectable. A net's `edge <band>` (cuprite 7.3a) is documentation: no quartzite rule reads it.
- Direction is a typestate: `board.pb5.output(initial: false)` consumes the pin and returns `Pin<PB5>[Output]`; `.input()` returns `Pin<PB5>[Input]`. A `gpio.out` member whose net carries a `safe(off: ..)` clause arrives as `Pin[Output]` already, at that off level; `.output(initial: ..)` on it is `Q27001 pin_initial_restated` (the initial level is a board fact, stated once). Reconfiguration releases and re-claims. `toggle()` lowers to the atomic toggle register where one exists.
- **A pull on a peripheral input (decision N14-Q197).** The pull of a pin bound to a peripheral signal is a board fact too: the member is written `u2.pa10 as usart1.rx pull(up)` (cuprite 7.3 `af`, decision N14-C81; `gpio.in_pu` is `gpio.in pull(up)`), cuprite counts it in E2 and E3, and the claim that routes the pin configures it: S4 writes the pull with the pin's alternate-function mode, in the profile's glitch-free order. A part facet that offers no pull in that function is `Q03501 pin_role_unavailable` on the claim. The claim has no `pull:` argument: a pull written in the program would be a second home for one fact (rule 6), and the rule below (`Q27002 pin_pull_cleared`) covers this member as it covers a GPIO one.
- **Internal pulls** (decision N14-Q165). A pin whose net member is bound `as gpio.in_pu` or `as gpio.in_pd` (cuprite 7.3 `af`, decision N14-C70) arrives as `Pin[Input]` with the part's internal pull-up or pull-down enabled: S4 (20.0) writes the pull before the pin's mode, in the profile's glitch-free order, so the pin never reads floating once S4 has reached it (before S4 the pin is at its reset state, which cuprite checks under `firmware_absent`). A pin bound `as gpio.in` arrives as `Pin[Input]` with no pull (`floating`). The pull is a board fact, like polarity and `initial`: cuprite counts it in E2 and E3 outside `firmware_absent`, so the program keeps it for the whole run. A program that reconfigures such a pin (`.output(..)`, `.analog()`, a channel or peripheral claim of the pin, a re-claim that changes its pull) or writes the pin's pull or mode register field is `Q27002 pin_pull_cleared` (fix: keep the pin as `Pin[Input]`, or change the binding in the cuprite board). A `gpio.in_pd` binding on a part whose GPIO has no internal pull-down (an AVR) is a binding the part's table cannot carry, `Q03501 pin_role_unavailable` (16.1).
- Pin interrupts by pin name: `board.btn.falling -> on_btn(..)` (section 22); a pin edge is an external-edge source, so the arrow writes `every >= d` or names a `source` with `rate` and `on .storm` (22.3). The compiler allocates the EXTI line or PCINT group and refuses two pins that share a line: `Q03302 exti_line_shared: btn (PB6) and enc_a (PA6) share EXTI line 6`, and the message lists candidate pins on free lines. The compiler never remaps a pin to resolve the conflict: the pin assignment is a netlist fact, and an automatic remap would change the board the program was checked against.
- A pin's edge (`board.btn.falling`) is also an event generator (section 22). An edge user on a net driven by a part output declared `level` (or `or_of(..)` flags) is `Q03307 arrow_edge_on_level_source`; the level form is `board.x.level(.asserted)`, and it drives a task unless every flag of the source can be cleared by an access reachable from a handler (22.3, B22.5).
- `out.pulse(d)` on a `Pin[Output]` asserts the output, holds it for a minimum wait `d` (13.1) and releases it; it is a `waits` call and allocates no timer. If the task faults or the system panics mid-pulse, the output goes to its net's `safe` state (16.2, 23.3), else to its `initial` state. A pulse that must not block its task is a PWM or one-shot timer claim (5.1a).
- **Complementary outputs** (the `out:` and `out_n:` pins of one timer channel driving a half bridge) are one resource: they are claimed together by one channel claim that writes `out_n:` and a mandatory `dead_time:` interval (5.1a). `out_n:` without `dead_time:` is `Q43015 dead_time_missing`; the two pins claimed by different handles (one by a channel claim, the other as a GPIO or by another claim) is `Q43003 resource_complementary_pair_split`. The solved dead time is the bridge's `board.<bridge>.t_dead_ctl` register carry, and the program, as the K6a commit owner when the PWM is an MCU timer, proves the bridge's cuprite H9 dead-time row against it (CANON K6a, K6b): a solved dead time below the row's bound is refuted `C53703 dead_time_short`. [I-49]

## 5.1a PWM and ADC claims

Since 1.0: [9. Blocks of the chip: claims and timers](../1.0/09_drivers.md), [9a. Readings: converters and sensors](../1.0/09a_readings.md) and [9c. Bridges, steppers and encoders](../1.0/09c_bridges_steps_encoders.md) go before this text.

A PWM is configured by a timer claim and channel claims, and an ADC by an ADC claim; the compiler owns prescaler, reload, compare resolution, the dead-time grid and the break mode, which are the facts CANON K2 (carrier), K6b (`t_dead_ctl`) and K37 (break path) read. Decision Q135: timer facts on the claim, outputs on the channel, intervals solved to the grid, a `pct<u16>` duty, and a claim written at the pin (rule 9; not sugar).

```
timer_claim    := "let" handle "=" "board." timer_ident ".claim(" "at:" freq_interval "," "count:" ( ".center" | ".edge" ) [ "," "repeat:" nat ] [ "," "break:" ( ".outputs_disabled" | ".idle_levels" ) ] ")" ";"
pwm_channel    := "let" handle "=" timer_handle ".ch(" nat ").pwm(" "out:" pin [ "," "out_n:" pin "," "dead_time:" time_interval ] [ "," "duty:" expr ] ")" ";"
pwm_bundle     := "let" handle "=" "std.pwm3(" pwm_handle "," pwm_handle "," pwm_handle [ "," "max:" pct_literal ] ")" ";"   // Pwm3: one duty write for three phases
duty_write     := pwm_handle ".duty(" pct_expr ")" "commit at" event_ref ";"
               | "commit {" duty_write_nocommit ("," duty_write_nocommit)* "} at" event_ref ";"     // atomic group; Q33601 commit_group_split if split
adc_claim      := "let" handle "=" "board." adc_ident ".claim(" ( "trigger:" event_ref | "continuous" ) "," "min_sample_time:" time_literal [ "," "clock:" freq_interval ] ")" ";"
```

Rules:
1. `at:` and `dead_time:` are intervals (`a..=b` or `x +/- r`, CANON K15); the compiler chooses a representable value inside each (the dead time from the block's `dead_time` record, 16.1b) and refuses an empty intersection: `Q43016 rate_unreachable`, `Q43017 dead_time_unrepresentable`. When more than one representable value lies inside an interval the compiler picks the one nearest the interval's midpoint, ties to the larger; the pick is printed. The solved frequency, prescaler, reload, dead time, compare resolution and each of `0%` and `100%` the claim does not hold (rule 6) are printed in the build report.
2. `count: .center` is the CANON K2 `align: .center` carrier and `.edge` is `align: .edge`; the K2 premise that `f_pwm` and the alignment equal the board's `drive(f_pwm, align)` mode is checked by the prover from this claim (a mismatch refutes `C53701 current_sampled_early`, note `carrier_mismatch`).
3. `out_n:` makes a complementary pair, needs `complementary(n)` in the timer row's `pwm:` list (16.1b) and requires `dead_time:`; `out_n:` without `dead_time:` is `Q43015 dead_time_missing`. The two pins of a complementary pair claimed separately is `Q43003 resource_complementary_pair_split` (5.1).
4. The solved dead time is the `Register@1` carry `board.<bridge>.t_dead_ctl` (a degenerate band, `computed_from: []`) of the bridge whose gates are on the channel's `out` / `out_n` nets, traced through series `passive` parts as cuprite E26 traces them (the cuprite `bridge` declaration found through the pin bindings; CANON K1, K6b). An `out:` or `out_n:` net driven (so traced) by a `gate_hi_out[i]` or `gate_lo_out[i]` pin of a bridge's or chopper's `driver` takes the timer pin on the net of that driver's `pwm_hi_in[i]` or `pwm_lo_in[i]` pin respectively (cuprite 7.3 `pin_roles`; on `esc_a`, `g_ah` through `drv` to `pwm_ah`, as cuprite 7.3 binds a chopper's `out:` to the gate net of `g_l`). Quartzite traces nothing itself: the gate nets and the driver's input nets of every channel are read from `roles` of `board_netlist` (cuprite 7.12, decision N14-C153). `out: board.<net>` with `<net>` in a `gate_hi[i]` or `gate_lo[i]` list takes the MCU member of the matching `pwm_hi[i]` or `pwm_lo[i]` net, else its own MCU member; the instance is the `<bridge>` of `board.<bridge>.t_dead_ctl`, and the side is what rule 7 reads for `duty_max`. A net in no list and with no MCU timer member is `R20201 name_unresolved`.
5. `break: .outputs_disabled` configures the timer's break state as outputs high-Z (the facet reset state) and admits the CANON K37 case (a) and (b) break paths; `.idle_levels` is legal and takes K37 case (c). The generated prologue of a panic response (23.5; a fault the system survives makes no break write) has as its first action the break-generation write of every timer claimed with `break:` (CANON K37 (a)). `break:` is written only on a timer whose facet has a break input (`Q07009 hardware_absent` otherwise, 16.1a); a claim without it admits no break path and takes K37 case (c), as `.idle_levels` does.
6. `duty(x)`: `x` is a `pct<u16>`, `pct<u8>` or binary fixed (`fixed<iN, frac: f>`, `q15`, `q31`) quantity whose exact interval lies in `0%..=max` (`Q25513 duty_out_of_range` otherwise, naming the interval, the bound and the fix; the compare is exact rational, no rounding of a bound) (`37.5%`; a bare `0.375` is `R25218 bare_int_to_port`), or for a `Pwm3` a `Duty3` (lithos 14.5.4; a typed ratio is no bare number) each of whose fields has an interval in `0%..=max` (decision N14-L582). A `Duty3` field that is a bare number is `R25218 bare_int_to_port`, a decimal or non-fixed field is `Q25523 fixed_form_not_built`, an `f32` field is `Q25502 implicit_int_float_conversion`, a `pct` field is `Q25517 pct_form_not_built`, binary integer or fixed fields at one scale outside `2^-1..2^-30` are `Q25518 duty3_scale_out_of_range`; a bare number inside a larger expression, as in `duty(d + 5)`, is `Q25512 percent_sign_missing`, not `R25218 bare_int_to_port`. A binary fixed duty is brought inside by `.to(fixed<int<0..=2^f>, frac: f>, .round, .sat)` (`fixed<int<0..=8192>, frac: 13>` is `0..=1`, decision N14-L580). A `Saturating` handle takes any such value of any interval with no interval check: it clamps and reports (rule 11), and a plain handle never clamps a value it has not proven; the port clamp is emitted in every case, as a second defense, and is never elided when the interval is proven (decision N14-L581). The clamp and compare conversion of a `Duty3` (rule 11) read the ratio `m / 2^13`, the clamp bound rounded toward the inside of `0%..=max` (decision N14-Q301); the timer profile lowers `0%` and `100%`, per count mode, output polarity and solved reload, to a compare value that holds `out` inactive or active for the whole period (`0%` drives `out` inactive and `out_n` active, `100%` the reverse); where none does (an AVR fast-PWM compare value at the counter minimum still pulses one timer clock; no compare value lies above a reload at the counter's maximum), it lowers that end to the nearest compare value, `out` takes the other level for one timer clock per period, and the end is not held (printed, rule 1, and `C53721 sleep_with_inputs_high` credits no write of it); every write lands at the named commit event (without `commit at` it is `T20202 commit_point_missing`); the compare resolution is a const on the handle and `R25009 fixed_precision_lost` is emitted only when a claim needs more.
7. `std.pwm3(a, b, c [, max: m])` returns a `Pwm3` whose `duty([x, y, z])` is one grouped write; writing one of its channels on its own is `Q33601 commit_group_split`. `max:` (default `100%`) is the duty clamp: every written duty is clamped to `0%..=m`; a plain `Pwm3` refuses a `Duty3` whose field interval leaves `0%..=m` (`Q25513 duty_out_of_range`, decision N14-L582) and only `Saturating<Pwm3>` clamps a written duty and reports it; the `Saturating<Pwm3>` port face (section 34, `Saturating<T>`) reports that clamp, and `m` is the `duty_max` the K6a commit owner proves against `board.<chain>.duty_max_allowed` (CANON K2; an authored literal, `computed_from: []`) where every channel's `out:` pin drives the high-side input (rule 4); where an `out_n:` pin does, the high-side on fraction is `100%` less that channel's duty, which the clamp does not bound, so the `duty_max` proved is `100%`. The effective clamp bound is the lesser of `max:` and `100%`; the clamp compares `floor(max * den)`, rounded toward the inside of `0%..=max`, and a `Saturating` face reports exactly when the written mantissa differs from the clamped value (decision N14-L643). A `Duty3` whose fields are binary at several scales is `Q25505 fixed_scales_mixed` and, at one scale outside `2^-1..2^-30` (an integer field included), `Q25518 duty3_scale_out_of_range` (decisions N14-L648, N14-L780); the field matrix of rule 6 decides the other faults. The lowering of a grouped write is the `duty<n>` store of each member in channel order (rule 11) and never suppresses the commit event (no update-disable bit: it drops the event's trigger outputs). The block's holding registers, latched by the one commit event, are the atomic group mechanism for an in-phase writer, which `Q33602 commit_after_event` proves done before the next event: it needs no masked section. A grouped write from a writer that is not in phase runs its stores in one masked section at the top handler level, and a section that can contain the commit event tears one period: it is printed with its torn-period bound.
8. `adc.claim(trigger:, min_sample_time:)`: `trigger` is a timer event (`tim1.update`); a sample starts at its trigger, so the claim has no `offset:` (writing one is refused at the key); the exported register value is `board.t_after_valley` = `min_sample_time` (the hold instant, the instant cuprite 7.5 H1 and CANON K2 define; band ends added, `computed_from: []`); `min_sample_time` must be one of the facet's `t_sample_options` (cuprite CU-F2; in the firmware facts, the block's `sample` record, 16.1b), else `Q43018 sample_time_too_long`; it is the chain's `t_sample` (`board.<chain>.t_sample`) for every `<this adc>.ch(n).sense(from: board.<chain>)` (section 12). `continuous` makes the converter free-running: `read()` on its channels returns the latest conversion without a wait, and the reading's age bound is `(k + 1) * t_conv - t_sample` for a sequence of `k` channels (a read just before a conversion completes returns the previous one; G.1: 2 x 0.8 - 0.5 = 1.1 us). The lowering sets the block's overwrite-on-overrun mode (a profile sequence), so the data register always holds the latest conversion.
9. `duty: p` on a channel claim is the duty the compare register holds when startup ends (S4, 20.0), before any context runs; absent, 0%. `board.led.pwm(at: 1kHz)` is a claim written at the pin (not sugar: the timer is resolved from the netlist at stage 0 and printed in the runtime ledger with the pin as its demander); a second `at:` on a claimed timer is `Q43001 claimed_twice`. The pin form takes the channel arguments of `pwm_channel` after `at:` and implies `count: .edge` (`board.led.pwm(at: 1Hz +/- 1%, duty: 50%)`). After a claim, `board.<tim>` is held by the claim handle: a register write through `board.<tim>` is a second claim, `Q43001 claimed_twice` (19.1).
10. `<timer>.update` is the claim's update event: with `count: .center` it fires at the carrier valley, the sample instant CANON K2 assumes: the centre of the window in which every channel's `out` is inactive, so with `out` on the high side the low side conducts there (decision N14-Q294). Which counter extreme that is belongs to the block: its `start`, `center` and `repeat` sequences give it (16.1b). With `.edge` it fires at the counter reload. `repeat: n` (default 1, `n >= 1`) makes it fire once every `n` carrier periods; commit events and the ADC trigger follow it. A channel handle names its own timer's update event as `<channel>.update`, so a duty write on a pin-form claim, which never names its timer, is `led.duty(d) commit at led.update;` (N14-M234).
11. A duty write lowers as follows (decision N14-Q293). (a) Its commit event is the update event of the written handle's own timer claim; another event is `Q03301 route_none`. (b) Each channel's duty is clamped to `0%..=max` (always emitted; on a plain handle the interval check of rule 6 has proven the clamp inactive), which sets the port's face (always neither on a plain handle): both bools when any channel of the write was clamped, neither otherwise; the face is the port's state after its last write, `{ false, false }` before the first, and is held in the owning task's static frame, so a `pid` call that precedes the write reads the face of the previous release. (c) The clamped duty becomes a compare value by the conversion of rule 9 (the nearest count, a tie up; `0%` and `100%` by rule 6) and is stored by the block's `duty<n>` sequence (16.1b), one whole-register store per channel; the dead-time field is written at the claim only. (d) A writer in phase with the event (20.1) needs no masked section (rule 7); a single store from a writer not in phase is atomic by itself, lands at the next event and is charged one event period (20.1); a grouped write from such a writer is the masked section of rule 7. (e) `out` and `out_n` each turn on one dead time after the other turns off, so the on time of `out` is the written duty less one dead time per period, a duty whose on time is at or below the dead time gives no pulse on `out`, and one whose off time is at or below it gives none on `out_n`; nothing is compensated and the face does not report it. (f) The build report prints, on the claim's line, the compare values at and beyond which each pulse is lost, and one line per write site: the writing context, the port and its channels, the event and its period, the number of stores, in phase or not (with the releasing event, or the longest wait), whether a masked section is used, the clamp, and `interval proven: yes/no; clamp kept` (decision N14-L581).

Codes (stage 4, family 430): `Q43015 dead_time_missing`, `Q43016 rate_unreachable`, `Q43017 dead_time_unrepresentable`, `Q43018 sample_time_too_long`. The commit-point rules (`commit at <event>`, `T20202 commit_point_missing`, `Q33601 commit_group_split`) are those of the run line (section 20).

Example (a three-phase bridge with a chopper on one timer and a synchronised current ADC):
```quartzite
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);
let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns);   // -> board.bridge_a.t_dead_ctl
let ph_b = tim1.ch(2).pwm(out: board.g_bh, out_n: board.g_bl, dead_time: 95ns..=105ns);
let ph_c = tim1.ch(3).pwm(out: board.g_ch, out_n: board.g_cl, dead_time: 95ns..=105ns);
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);       // duty clamp = duty_max of the CANON K2 rows
let adc1 = board.adc1.claim(trigger: tim1.update, min_sample_time: 0.5us);
```

## 5.2 Cards

**B5.1 -- the inverted enable.** [A] PX4@85b69860 (2017-06-23: active-low `nVDD_5V_PERIPH_EN` driven with the wrong polarity), RIOT@88896211 (2026-02-09: board LEDs active low unlike sibling boards), Marlin@62bd7346 (2015-03-06).

C:
```c
PORTB |= (1 << CS_PIN);        // "select" -- CS is active low; this deselects
spi_xfer(...);
PORTB &= ~(1 << CS_PIN);
```
Quartzite, naive: `board.cs.level_set(.hi);` -- there is no `level_set` on a pin with a declared polarity; the only setters are `assert/release/set(bool)`. If the net member of `cs` has no `as gpio.<dir>` binding: `Q07101 pin_use_missing: polarity of cs not declared`.

Quartzite, correct:
```quartzite
board.cs.assert();              // PORTB &= ~(1<<4), because the netlist says active_low
// .. the SPI transfer (12.4)
board.cs.release();
```
C, correct:
```c
#define CS_SELECT()   (PORTB &= ~(1 << CS_PIN))
#define CS_DESELECT() (PORTB |=  (1 << CS_PIN))
```
Why: C gets this right only by naming the macro after the intent, which Quartzite does for every pin automatically. Same `cbi`. A board revision that flips the net changes one line in the netlist.

**B5.2 -- mixed logic in a condition.** *(no mined evidence.)*

C:
```c
if ((PIND & (1<<nRDY)) && (PINB & (1<<DONE)))   // nRDY is active low: "not ready AND done"
```
Quartzite, naive: `if board.rdy.signal() and board.done.signal() { }` -- `R25217 polarity_mixed: 'and' on signals of different polarity (rdy, done); write .asserted() on both or compare levels (stage 2)`.

Quartzite, correct: `if board.rdy.asserted() and board.done.asserted() { }`.

Why: the pin reading carries its polarity, so the one place where combining raw signals is ambiguous is the one place the compiler stops. The ergonomic path is the shortest path.

**B5.3 -- the motor enable that glitched high at boot.** [A] hubris@7b66c22 (2025-09-19: GPIO init wrote MODER before AFR and briefly drove AF0, a glitch on I2C). [I-48]

C:
```c
DDRB |= (1 << EN);              // output first: pin is now driving the latch's reset value (low here, but high after a bootloader that set it)
PORTB &= ~(1 << EN);
```
Quartzite: `net motor_en: push_pull { u2.pb5 as gpio.out, .. } safe(off: low);` in the board netlist (cuprite; no `active_low`, so active high); `board.motor_en` arrives as `Pin[Output]` already, released at its off level. There is no user-written init order.

Why: the order is a chip fact (0.0 rule 6) and the initial value is a board fact (0.0 rule 16); both are declared once. A missing `initial` is refused (`Q07102 fact_pin_initial_missing`), so there is no output whose first state is whatever the latch held.

**B5.4 -- two pins on one EXTI line.** [A] linux@8eb2dfee9f (2019-05-10: a second GPIO bank could override the EXTI mux), linux@15f68f027e (2021-07-21: a button and a touchscreen IRQ on one EXTI input), zephyr@494e1734e (2017-12-07: EXTICR offsets shifted), RIOT@4ebf58d4 (commit title). STM32 EXTIx is shared across PAx/PBx/PCx.

C:
```c
HAL_GPIO_Init(GPIOA, &pin6_irq); HAL_GPIO_Init(GPIOB, &pin6_irq);   // second EXTICR write silently remaps line 6 to port B
```
Quartzite: `board.enc_a.rising -> ..; board.btn.falling -> ..;` with `enc_a = PA6`, `btn = PB6` is `Q03302 exti_line_shared: enc_a (PA6) and btn (PB6) share EXTI line 6; move one to a pin on another line (candidates: PB7, PC3) (stage 0)`.

Why: the line table is a chip fact; C has no check and the symptom is one interrupt that never fires. The fix is a netlist edit the reviewer sees, never a remap the compiler makes.

**B5.5 -- shoot-through.** [I-49] *(no public incident cited; universal in motor-drive bring-up.)*

C: `TIM1->CCER |= TIM_CCER_CC1E | TIM_CCER_CC1NE;   // BDTR dead time left at reset value 0`

Quartzite, naive (three spellings, three refusals):
- the low side driven apart from the high side: `let ph_a = tim1.ch(1).pwm(out: board.g_ah); let lo = board.g_al.output(initial: false);` -- `Q43003 resource_complementary_pair_split: g_ah and g_al are the complementary pair of tim1.ch(1); claim both with tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: ..) (stage 4)`;
- the pair without a dead time: `let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al);` -- `Q43015 dead_time_missing: out_n: on tim1.ch(1) requires dead_time: (stage 4)`;
- a dead time shorter than the bridge needs: `dead_time: 450ns..=550ns` on a bridge whose cuprite H9 row needs 2.4us -- `C53703 dead_time_short: bridge_a needs t_dead_ctl >= 2.4us; the solved dead time is 500ns`, refuted by the program as the K6a commit owner (CANON K6b).

Quartzite, correct:
```quartzite
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 3us..=3.3us);   // solved value printed; -> board.bridge_a.t_dead_ctl
```
C, correct: `TIM1->BDTR = (TIM1->BDTR & ~TIM_BDTR_DTG) | dtg_for(3us);` with a hand-derived `DTG` encoding.

Why: the pair is one thing in the hardware and one thing in the language; the dead time is required, solved by the compiler to the timer's grid, and proved against the bridge's dead-time row, not against a feeling.

**One saturating PWM channel (decision N14-L342).** A single PWM channel takes `max:` and offers the face `Saturating<Pwm>`, as `std.pwm3` does for three; `aw: clamp` on a controller that drives it needs no `sat` on the same binding. A controller output converts to a duty by `(v / v_supply).to(pct<u16>, .round, .sat)`: a dimensionless ratio converts to `pct` by the scaled-number rules of 8.1.

---
