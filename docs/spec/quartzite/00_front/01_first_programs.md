# First programs (G.0, front copy)
Status: current as a statement of the language; see "Build status" below for what this toolchain builds.

Up: [00_front](README.md) | Prev: [How to read this document](how_to_read_this_document.md) | Next: [0. Goal, rules, key ideas](s00_goal_rules_key_ideas/00_0_goal_rules_key_ideas.md)

Decision N14-M234. Four complete programs, the board each runs on, what a first build may leave out, an Arduino-to-quartzite table and a quick reference. Every construct is defined in the section cited beside it; nothing here adds a rule. The cost study of three blink shapes (what each takes from the part) stays in [Appendix G.0](../08_appendices/app_g_worked_examples.md).

## What exists today

- No toolchain has been released ([lithos 1.4](../../lithos/01_overview/1_4_tiers.md)). Built from this repository, `qz check` and `qz build` run on the workspace `examples/blinky` for a subset of the language; `qz flash` and `qz test` do not run yet.
- The current toolchain builds no profile: it refuses the inner attribute `#![profile(bringup)]` that opens the programs below. `examples/blinky/blinky/blinky.qz` is a form it builds, with the decisions written out.
- A program needs a cuprite board: line 1 of every program imports one (16.1). A board stub, a `todo;` cuprite board that holds only the MCU, its `boot` record and the nets the program takes, is admitted in v0 (decision N14-Q218): its form and what a release asks of it are cuprite's (cuprite 7.2 "Stub boards", decision N14-C148), quartzite reads its carry as any other, and a fact the stub lacks is the ordinary missing-fact outcome of the row that reads it.
- A program needs firmware profiles for its MCU (16.1). v0 ships those that section 1 and Appendix G use: the STM32G474 package `lib.st.stm32g474ceu6` and one Cortex-M0+ fixture. Another part means writing its profile by hand in v0 (decision Q76).
- So the programs below run on the one board whose full source is printed: `sensor_board` rev b of [cuprite 7.19](../../cuprite/7_19_complete_example.md#sensor-board) (an STM32G474CEU6, an LED on `pa5`, a UART on `pa9`/`pa10`, a battery divider on ADC1 input 1). Workspace layout and `lithos.toml` are [lithos 1.7](../../lithos/01_overview/1_7_starting_a_new_design.md). That board's source is printed; the firmware facet `stm32g474.qzf` (16.1) and some library facets the board `use`s are neither printed here nor all in the fixture tree, so a reader cannot yet resolve `board.runtime` and its like by hand: the listings below teach the language and their printed results are the spec's statement, not a run; the table below says which are runs.

- A program that builds and prints nothing is `examples/hello`; its README lists what is not built.

A bare section number in this file (`21.4`, `10.2`) is a quartzite section; `lithos 1.7` and `cuprite 7.2` name the other two languages. To find one: `grep -rnE "^#+ 21\.4" docs/spec`.

## Build status (read first)

Checked against the toolchain built from this repository. Every refusal below is `qz: not built` (exit 3): it names the construct and carries no diagnostic code.

| Program | Today | What the toolchain says |
| --- | --- | --- |
| 1. Blink | builds as `examples/blinky` (profile line deleted, each decision written out) | as printed: `'#![' is not built ...: an inner attribute such as '#![profile(bringup)]'; this toolchain builds no profile, so delete the line and write each decision` |
| 2. Button | does not build | `'Input' is not built ...: the parameter type 'Input'`; `state .. debounce(20ms)` and `btn.pressed()` are not built either |
| 3. Analog read and print | does not build | the closure bar of the `map:` argument is not built; the built `sense` form is `sense(from:, bandwidth:, alias_margin:)`, as in `examples/apogee_fc` |
| 4. Fade | does not build | `'board' is not built ...` at `board.led.pwm(..)`; the built take is `<timer>.ch(n).pwm(out: ..)` |

The printed listings are the language the spec defines; a row that does not build is a gap in the toolchain, not an error in the listing.

Commands ([lithos 10](../../lithos/10_tools/)): `qz build` (check and compile; prints the build report), `qz flash` (write the image through the board's `debug:` access), `qz test --level sim` (run the tests on the host, on the `LIR@1` interpreter; no host C compiler is needed, 29.5.6, provisional).

## 1. Blink

```quartzite
#![profile(bringup)]                                  // a first spin: open decisions become report lines (27.3a)
use cuprite:sensor_board@b.board_netlist as board;    // the board: pins, nets, rails (16.1)
policy { ..std.policy }                               // the language's opinions, named once (27.5)
task blink(led: Output) { state on: bool = false; on = not on; led.set(on); }
run blink(board.led) every 500ms budget 20us;
```

- `task` is a body; `run` starts it with its schedule. `every 500ms` releases the body every 500 ms: there is no `delay` and no `loop`.
- `state` keeps its value between releases (a C `static`); `var` would be reset at every release (10.2).
- `led.set(true)` means "on". Whether that is a high or a low pin is the board's fact (`as gpio.out`, `active_low`; 5.1).
- `budget 20us` is the CPU time one release may use. A release that runs longer is a fault, not a slow blink. Start generous: the build report prints the measured time after `qz test`.
- The release blink below writes `startup 100ms`; the buildable `examples/blinky` writes `startup 1.5s` and a startup-identity waiver that expires 2027-12-31.
- The board's `led` net is written `safe(off: low)`, so the LED starts off and goes off on a panic (23.3). A net without it is `Q07103 fact_pin_safe_missing`.

## 2. Button

`sensor_board` has no button. Copy the board as `first_btn rev a` and add (the part is `btn1`, the net `btn`):

```cuprite
    part btn1: generic.switch { r_on: <= 100mohm, i: >= 10mA, v: >= 5V }
    net btn: open_drain { u2.pb4 as gpio.in pull(up) active_low, btn1.p1 }   // internal pull-up; pressed reads low
    // and add btn1.p2 to the members of the `ref gnd: ground { .. }` line
```

```quartzite
#![profile(bringup)]
use cuprite:first_btn@a.board_netlist as board;
policy { ..std.policy, input.bounce: ..=10ms }        // generic.switch states no bounce; this is the program's bound (10.2)
task button(btn: Input, led: Output) {
    state pressed: bool debounce(20ms) = false;        // 4 samples at 5 ms: the count is derived from the run line
    state on: bool = false;
    let was = pressed;
    pressed = btn.pressed();
    if pressed and not was { on = not on; led.set(on); }
}
run button(board.btn, board.led) every 5ms budget 10us;
```

- This is polling, and it is the recommended form: `debounce` is a store mode and needs a period (B10.2).
- `btn.pressed()` is `true` when the button is pressed, because the board says `active_low`. `INPUT_PULLUP` is the board's `pull(up)`.
- The interrupt form, for comparison. It toggles on the first edge and drops edges closer than 10 ms:

```quartzite
fn on_btn(led: Output) inside interrupt { state on: bool = false; on = not on; led.set(on); }
board.btn.falling -> on_btn(board.led) every >= 10ms budget 2us;
```

- **`every >= 10ms` is not a period.** On an arrow it is a rate limit: arrivals closer together than 10 ms are masked and dropped (22.3). `every 10ms` on a `run` line is a period. The `>=` reads "at least 10 ms apart".
- A handler may not wait, print or allocate (`Q34001 effect_waits_in_interrupt` and its siblings, 15.1).

## 3. Analog read and print

```quartzite
#![profile(bringup)]
use cuprite:sensor_board@b.board_netlist as board;
policy { ..std.policy }
let batt = board.adc1.ch(1).sense(ref: board.vrefint, divider: board.batt_div.ratio,      // pa0 is bound `as adc1.in1` on the board
               map: |counts| (counts * ref / divider).div(4096, .round, to: mV<u16>));
let uart = board.usart1.take(baud: 115_200, frame: .8n1, tx_queue: 64, tx: board.pa9, rx: board.pa10);
let (tx, rx) = uart.split();
task report(batt: Sensor<mV<u16> +/- auto>, out: Usart<Tx>) {
    let v = batt.read() within 2ms orelse return;     // (mV<u16> +/- e)!Timeout: a late conversion skips this report
    out.print("batt {v:mV}\n");                       // prints the value and its bound: 3812 +/- 74 mV
}
run report(batt, tx) every 1s budget 3ms;
```

- A sensor is a take on a channel (12.1): `board.adc1.ch(1).sense(..)` returns a `Sensor`. Which pin is channel 1 is the board's line `u2.pa0 as adc1.in1`.
- `ref:` is the ADC reference and `divider:` the resistor ratio, both read from the board, never typed as numbers (rule 6). `map:` turns counts into a unit; its one rounding is named (`.round`).
- `T!E` is "a `T` or an error of `E`"; `orelse return` handles the error by ending this release. `+/- auto` is the reading's error bound, computed by the compiler and printed.
- Under `bringup` three arguments are defaulted and listed in the report: `rails: 0` (no clipping detection), `noise:` (the ADC profile's figure) and `bandwidth:` (no alias check). A release build wants them written (12.1, 12.2).
- `print` is called from a task. It waits while the transmit queue is full, so it is refused in a handler.

## 4. Fade

The LED pin must be a timer output. Copy the board as `first_fade rev a` and change one member:

```cuprite
    net led: push_pull { u2.pa5 as tim2.ch1, r_led.p1, r_ledpd.p1 } safe(off: low);
```

```quartzite
#![profile(bringup)]
use cuprite:first_fade@a.board_netlist as board;
policy { ..std.policy }
const steps: [8]pct<u16> = [0%, 2%, 5%, 12%, 25%, 45%, 70%, 100%];
let led = board.led.pwm(at: 1kHz +/- 1%, duty: 0%);   // a take written at the pin: the timer is found from the board (5.1a rule 9)
task fade(l: Pwm) {
    state i: int<0..=7> = 0;
    l.duty(steps[i]) commit at l.update;              // a duty write names when it lands: the timer's next update (20.1)
    i = (i + 1) % 8;
}
run fade(led) every 100ms budget 20us;
```

- Which pins can do PWM is the board's binding plus the part facet (`Q03501 pin_role_unavailable` otherwise).
- A fixed brightness needs no task: `duty: 25%` on the take and no code runs after startup.
- `int<0..=7>` is an integer with its range in the type; `steps[i]` needs no bounds check because `i` cannot leave `0..=7` (3.1).
- `pct<u16>` literals are written `25%`; a bare `0.25` is `R25218 bare_int_to_port`.

## What bringup left out

Words in the release form: a `supervise` line names the watchdog and the tasks that must report alive (`leaf` marks one); a waiver is a counted, dated `assumed(..)` that lets a check pass with a stated reason; `startup identity` is the check that this image is on this board revision; `shared` is state two contexts touch; `commit at` names when a write lands. [GLOSSARY](../../GLOSSARY.md) has each.

`#![profile(bringup)]` builds without the lines below and lists each under `bringup:` in the report (27.3a). A release build refuses the profile (`Q10002 bringup_at_release`); `lithos fix --decide` writes every line with the value the build used. Blink, release form:

```quartzite
use cuprite:sensor_board@b.board_netlist as board;
policy { ..std.policy, task.deadline: period,
         startup.identity: unchecked assumed(because: "sensor_board has no identity strap", expires: "2027-06-30"),
         waivers: 1 }
runtime { ..board.runtime }
let cause = board.reset_cause;
task blink(led: Output) { state on: bool = false; on = not on; led.set(on); }
run blink(board.led) every 500ms budget 20us;
supervise root: Watchdog(board.iwdg) every 250ms startup 100ms { leaf blink; }
```

| Line | What it decides | Without it, outside bringup |
| --- | --- | --- |
| `task.deadline: period` | each periodic task must finish before its next release (20.1) | `Q37209 decision_task_deadline_missing` |
| `startup.identity: ..` | whether startup checks that this image is on this board revision (16.2); a board with no identity strap admits only the `unchecked` waiver | `Q07216 decision_startup_identity_missing` |
| `waivers: 1` | the ceiling on counted waivers; every `assumed(..)` is one (27.4) | the waiver is refused. The root manifest must allow it too: `[policy] waivers = 1` or more in `lithos.toml`, else `M00128 policy_exceeds_workspace` ([lithos 10.2](../../lithos/10_tools/10_2_magnetite.md)) |
| `runtime { ..board.runtime }` | what the generated runtime may consume: tick timer, dispatch vectors, budget timer, stack, startup init, idle, panic policy (20.4). The spread takes the record the part profile ships; G.0c in Appendix G writes every entry out | `Q34401 runtime_entry_missing`, one per entry |
| `let cause = board.reset_cause;` | the reset cause is read, not ignored (16.2) | `Q37203 decision_reset_cause_unread` |
| `supervise root: ..` | the watchdog, and which tasks must report alive; the kick is generated (21.4) | `Q37202 decision_watchdog_missing` |
| `pins.unused: pull_down` (policy) | what unconnected MCU pins are set to (16.2); not needed here, the board says `unused u2: analog;` | `Q07104 fact_unused_pin_policy_missing` |

Never defaulted, in any profile: a `budget` on every `run` line and handler arrow, units, the rounding of a `map:`, `commit at` on a duty write, and every type, effect, lock and placement rule.

## Arduino to quartzite

| Arduino | Quartzite | Section |
| --- | --- | --- |
| `setup()` | top-level takes and `run` lines; startup is generated | 19.1, 24.2 |
| `loop()` | none. `run t(..) every d;` for periodic work; a `background` task with `loop { await ..; }` for reactive work | 20.1 |
| `delay(500)` | none: there is no busy wait. The period is on the `run` line; `led.pulse(100ms)` holds an output for a time | 20.1, 5.1 |
| `millis()` | `now()`, an `Instant`; differences are durations with units | 13.1 |
| `pinMode(13, OUTPUT)` | nothing in the program: the board binds `u2.pa5 as gpio.out` and the task receives an `Output` | 5.1, 16.3 |
| `pinMode(2, INPUT_PULLUP)` | the board member `as gpio.in pull(up)` | 5.1 |
| `digitalWrite(13, HIGH)` | `led.set(true)`: `true` is "on", the board holds the polarity | 5.1 |
| `digitalRead(2)` | `btn.pressed()`; the raw pin is `btn.level()` | 5.1 |
| `attachInterrupt(2, f, FALLING)` | `board.btn.falling -> f(..) every >= 10ms budget 2us;` | 20.2, 22 |
| `volatile` and `noInterrupts()` | `shared x: T = v;` and `lock x { .. }`; the mask level is derived | 21.1 |
| a `static` local | `state` | 10.2 |
| `analogRead(A0)` | a `sense` take, then `s.read()`: a value with a unit and an error bound, or an error | 12.1 |
| `analogWrite(9, 128)` | `board.led.pwm(at: 1kHz +/- 1%, duty: 50%)`; later `l.duty(d) commit at l.update;` | 5.1a |
| `Serial.begin(115200)` | `board.usart1.take(baud: 115_200, frame: .8n1, tx_queue: 64, ..)` | 19.1 |
| `Serial.println(x)` | `tx.print("{x}\n")`, from a task | 19.1 |
| `Wire` and a sensor library | `board.i2c1.part(bno055, at: 0x28, ..)`, then `imu.gyro.read()`; needs the part's profile | 12.3 |
| `EEPROM.put` | a `store` record with `verify` | 25 |
| `wdt_reset()` | none: `supervise root` derives the kick from the tasks that report alive | 21.4 |
| `#define F_CPU`, register names | never typed: the part profile and the board carry them (rule 6) | 16.1 |

## Quick reference

Constructs a first program meets:

| Write | Meaning | Section |
| --- | --- | --- |
| `use cuprite:<board>@<rev>.board_netlist as board;` | import the board | 16.1 |
| `policy { ..std.policy, k: v }` | opinions the program names; `..` spreads std's | 27.5 |
| `runtime { ..board.runtime, k: v }` | what the runtime may take | 20.4 |
| `let x = <expr>;` / `const x = <expr>;` | run-time and compile-time immutables | 19.1 |
| `shared x: T = v;` + `lock x { }` | state two contexts touch | 21.1 |
| `task t(p: T) { .. }` | a body; parameters are everything it reaches | 20.1 |
| `run t(args) every d budget c;` | a periodic instance | 20.1 |
| `run t(args) background;` | lowest level, no deadline | 20.1 |
| `e -> run t(args) budget c;` | released by an event | 22.2 |
| `fn f(p: T) inside interrupt { .. }` + `src -> f(args) budget c;` | a handler on a vector | 20.2 |
| `state x: T = v;` / `var x: T = v;` | kept across releases / per release | 10.2 |
| `state b: bool debounce(20ms) = false;` | a store mode: the filter is in the binding | 10.2 |
| `state low: bool hyst(on: hi < 3100mV, off: lo > 3500mV, trip_within: 300mV) = false;` + `low.feed(r);` | hysteresis on a bounded reading | 10.2 |
| `3mV`, `500ms`, `25%`, `1kHz +/- 1%`, `a..=b` | quantities, tolerances, intervals | 7, 11 |
| `mV<u16>`, `int<0..=7>`, `[8]T` | unit and storage; ranged integer; array | 7, 3, 14.0 |
| `T!E`, `?T` | a `T` or an error; a `T` or none | 23.1 |
| `e orelse v`, `e orelse return`, `try e` | handle; propagate | 15.5 |
| `f() within 2ms` | a wall-clock deadline that yields `Timeout` | 21.1 |
| `x.to(T, .round)`, `.sat`, `.check` | named rounding and range conversion; no `as` | 8.1 |
| `board.<adc>.ch(n).sense(..)`, `board.<bus>.part(..)` | sensor takes | 12.1 |
| `board.<uart>.take(..)`, `uart.split()`, `tx.print(..)` | a UART | 19.1 |
| `board.<pin>.pwm(at: f, duty: d)`, `l.duty(d) commit at l.update;` | PWM | 5.1a |
| `on .fault -> restart(max: 3, within: 10s, then: reset_system)` | a reaction, after the thing it happens to | 23.3 |
| `supervise root: Watchdog(board.iwdg) every d startup d { leaf t; }` | the watchdog | 21.4 |
| `x assumed(because: "..", expires: "..")` | a counted waiver | 27.4 |
| `require name: <claim>;` | a compile-time claim | lithos 3.6 |

Codes a first program meets (each message carries its fix):

| Code | Cause |
| --- | --- |
| `Q34401 runtime_entry_missing` | the program needs a `runtime` entry it did not declare |
| `Q37209 decision_task_deadline_missing` | a periodic `run` with no deadline and no `task.deadline` policy |
| `Q34706 task_on_error_missing` | a task can fail and its run line has no `on .error` |
| `Q25802 fallible_used_as_plain` | a `T!E` used as a `T`; add `orelse` or `try` |
| `Q34018 context_resource_not_parameter` | a task names `board.x` or a `shared` directly; pass it as a parameter |
| `Q43001 resource_taken_twice`, `Q43005 linear_value_used_twice` | one pin, timer or handle used by two owners |
| `R25610 stateful_mode_on_var` | a store mode on a `var`; write `state` |
| `Q25613 store_mode_feed_spelling` | `=` into a `hyst` (or `.feed` into a `debounce`) |
| `Q07203 decision_input_bounce_missing`, `Q25608 debounce_below_bounce` | no bounce bound for a switch; a debounce shorter than it |
| `Q27211 decision_hyst_trip_tolerance_missing` | a `hyst` on a bounded reading with no `trip_within:` |
| `T20202 commit_point_missing` | a duty write with no `commit at` |
| `Q25303 sensor_map_rounding_missing` | a `map:` with no named rounding |
| `Q07202 decision_adc_bandwidth_missing` | a `sense` take with no `bandwidth:` (defaulted under bringup) |
| `Q07101 fact_pin_polarity_missing`, `Q07102 fact_pin_initial_missing`, `Q07103 fact_pin_safe_missing` | the board lacks a pin fact the program relies on |
| `Q03501 pin_role_unavailable` | the pin cannot do what the take asks |
| `Q34001 effect_waits_in_interrupt` | a handler waits (a `print`, a bus read) |
| `Q34501 rta_deadline_miss` | the schedule does not fit; the message prints the three largest terms and their source (21.3) |
| `Q25209 condition_not_bool`, `R25218 bare_int_to_port` | an integer where a `bool` or a quantity is wanted |
| `Q37202 decision_watchdog_missing`, `Q37203 decision_reset_cause_unread`, `Q07216 decision_startup_identity_missing` | open decisions; report lines under bringup |
| `Q10002 bringup_at_release` | a release build of a bringup program |
| `Q10001 tier_construct_not_in_tier` | a construct of a later tier; the message names the 31.1 row and its v0 rule |
