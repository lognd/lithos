# quad_fc

A quadcopter flight controller, written as a stress test: one board (`board/`) and its firmware
(`firmware/`). The design asks for far more than this toolchain build lowers. The board is complete
to the level `cup check` reads; the firmware is the part `qz build` accepts, and everything else is
written down in `firmware/gaps/` with the diagnostic it produced. No claim of correctness or safety
follows from a green build. The commands below were run on a copy of this directory (so that `.lithos/` and `derived/`, which git ignores, stay out of `examples/`). In the transcripts `N` stands for the count of `erc` rows and the `erc:E<n>` names listed may differ from yours: both change as electrical rules are built. In the transcripts `N` also stands for the number of checks not run (it grows as checks are added); yours may differ.

What the board holds (`board/quad_fc.cup`): an STM32G4-class MCU (fixture), an SPI IMU with a
data-ready line, an I2C barometer and magnetometer (address strap), an SPI NOR blackbox flash, a CAN
transceiver, ports for the battery, GPS, telemetry radio and RC receiver (UART) and CAN, an RC PWM
input, four ESC outputs, a 12..16.8 V to 5 V buck and a 3.3 V LDO, battery voltage divider and a
current input from the power board, a buzzer driver, two status LEDs, identity straps, boot
and debug (SWD), power modes, requirements, test points and a mechanical outline.

```
cup check
cuprite:quad_fc@a: not checked: driver_contention, erc:E10, erc:E11, erc:E12, erc:E13, erc:E14, erc:E15, erc:E16, erc:E19, erc:E2, erc:E20, erc:E25, erc:E26, erc:E5, erc:E6, erc:E8, mech, parasitic, pull_path, pull_rise_time, pull_sink_limit, pull_supply_budget, require, testpoint
cuprite:quad_fc@a: unchecked claims: 4 require rows, 16 other rows, and N erc rows; none of them changes the exit code
cuprite:quad_fc@a: note: driver_contention: net spi1_miso: output of mcu.pa6, imu.sdo not read
cuprite:quad_fc@a: note: driver_contention: net spi2_miso: output of mcu.pb14, flash.do not read
cuprite:quad_fc@a: note: driver_contention: net can_rxd: output of mcu.pa11, xcvr.rxd not read
cuprite:quad_fc@a -> .lithos/run/board/cuprite/quad_fc@a.board_netlist.lart
check: 0 error, 0 report; exit 0
```

`cup check` forms the netlist and checks that every `pin as periph.sig` is an alternate function of
that pin in the MCU facet (changing `mcu.pa5 as spi1.sck` to `spi1.mosi` gives
`C52201 pin_function_missing ... --> board/quad_fc.cup:98:31`, exit 1). The electrical rules still without code (the `erc:E<n>` rows), the
`require` rows (power budgets, I2C rise time, part temperature), test points, the mechanical
outline and the parasitics are not run, so none of those lines is checked.

`qz check` binds `firmware/` to that netlist:

```
pwm tim1: 400 Hz center, prescaler 3, reload 53125, compare resolution 1/53125, 0% and 100% held
commit rate_loop: pwm.duty -> tim1.ch(1, 2, 3) at tim1.update every 0.0025 s, 3 stores, not in phase (`every` run), no masked section, lands at most 0.0025 s after the store
commit rate_loop: m4.duty -> tim1.ch(4) at tim1.update every 0.0025 s, 1 store, not in phase (`every` run), no masked section, lands at most 0.0025 s after the store
adc adc1: continuous, sample time 0.0000005 s (code 3), conversion 37/49000000 s, a read is at most 99/98000000 s old (1 channel)
sense v_batt: adc1.ch(1) on mcu.pa0, result DR.RDATA, bandwidth 10 Hz, alias margin 20 dB
shared att: 4 bytes, .bss, one access, writers: none
shared sp: 4 bytes, .bss, one access, writers: none
shared mode: 4 bytes, .bss, one access, writers: guard, ceiling: level 3
fn mix4: built as unit fn.mix4, scalar parameters 2, results 1
fn mix3: built as unit fn.mix3, scalar parameters 2, results 3
carried, not lowered: layout
check: 0 error, 0 report; exit 0
```

`qz build` ends with exit 0 and writes `derived/quartzite/firmware/@default.elf`:

```
build: 0 error, 0 report; exit 0
not a release input: N checks not run
```

## What the firmware does (built)

- `tim1` as a 400 Hz center-aligned PWM carrier on four ESC pins; three channels are a `std.pwm3`
  group (95% cap), the fourth is a single channel.
- `rate_loop` every 1 ms: two `std.control.pid` loops (roll, pitch error, anti-windup against the
  group's saturation), mixed into a `Duty3` committed at `tim1.update`, and into a scalar `fixed<i16, frac: 13>` duty for motor 4 (`mix4`), committed to its single channel at the same event (decision [N14-L491](../../docs/spec/DECISIONS.md#n14-l491), not yet confirmed by the project owner).
  The commit is at the PWM update event (400 Hz center-aligned: 2.5 ms), so the 1 ms loop's duty lands at most
  2.5 ms after the store, as the `commit` lines say.
- `guard` every 10 ms: reads the battery sense chain and writes `mode = 2` (failsafe) under `lock`
  when the divided pin voltage is below 3300 mV.
- `status` every 500 ms: toggles an LED. A `watchdog` line over the three tasks on `board.iwdg`.
- `att`, `sp`: shared setpoint and attitude records; no writer is built (see below).

## Not built (see `firmware/gaps/sensors_and_links.qz.txt` for each line and its diagnostic)

- IMU (SPI part), barometer and magnetometer (I2C parts), GPS, telemetry and RC receiver (UART
  takes), CAN, blackbox flash (SPI part), RC PWM capture, data-ready and receive interrupts: every
  one is `not built by this toolchain`. So there is no attitude estimator, no RC setpoint writer, no
  logging, and `rate_loop` reads values nothing writes.
- Arming state machine and failsafe policy: no `enum`, no `hyst` store, no `within`, no restart
  clause on a `run` line. `mode` is an `i32` code and `guard` writes it; nothing reads it, and no
  actuator is switched off by it.
- Motor 4 is never driven; the DShot protocol and I3C have no spelling in the spec.
- The `test` file (`firmware/tests/battery_failsafe.qz`) has its names checked by `qz check`; `qz test` counts it as
  `not executed` (exit 3). It is the intended test, not a passing one.
- `cup check` lists `driver_contention` notes (here `spi1_miso`, `spi2_miso` and `can_rxd`, each with two outputs); it does not
  judge them. Whether those nets are safe is not checked.
- Not checked: 30 build checks (`stack_bound`, `rta`, `alive_bounds`, `blackbox`, ...), `require`,
  `progress` and `variant`, `erc` and `mech` on the board, the whole estimator numerics.
- Facet and fact files under `pkgs/lib.fc/` are fixtures: pin AF numbers, addresses, ratings and part
  numbers are not verified against the datasheet text. The `esc1..esc4` pins use `tim1.ch1..4` rows
  that are fixture values, not a real pin map.
- No `lithos.lock`, operator key, PCB layout, airframe model or bench data. The `<..>` hashes in
  `lithos.toml` are placeholders. No hardware run is recorded.

```
lithos.toml                           the only workspace manifest
board/quad_fc.cup                     the board (cuprite)
firmware/fc.qz                        runtime, claims, tasks, watchdog
firmware/prelude.qz                   constants, layouts, shared state, mixers
firmware/tests/battery_failsafe.qz    the intended low-battery test (not run)
firmware/gaps/*.qz.txt                the intended code the build does not lower, with diagnostics
pkgs/lib.fc                           fixture part facets (.cupp), chip facts (.qzf), register blocks (.qzp)
pkgs/lib.{generic,arm}                generic parts and the core's register blocks
```

## How the design is refined

- `require` rows in the board (budgets, I2C rise, part temperature) wait for the `erc` and
  `require` rules to run.
- The `.qzp` and `.qzf` values are marked fixtures; each is to be replaced from the datasheet.
- The gaps file is the worklist: each block becomes a real line when its diagnostic stops appearing.
