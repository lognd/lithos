# apogee_fc

A rocket flight computer: dual barometers, a high-g accelerometer, two e-match pyro channels, a
deployment servo, GPS and radio, SPI flash, a buzzer and a battery monitor. It is a stress test of the
language and the toolchain: the design is written as a user would write it, and wherever the
toolchain refuses or cannot lower a piece, the piece is left as a marked gap below.

`cup check` and `qz build` end with exit 0. No claim of correctness or safety follows from that: most
of the design is carried, not checked or not lowered (see below). All chip, part and igniter data is
fixture data, not verified against the datasheet text. The commands below were run on a copy of this
directory. In the transcripts `N` stands for the count of `erc` rows and the `erc:E<n>` names listed may differ from yours: both change as electrical rules are built. In the transcripts `N` also stands for the number of checks not run (it grows as checks are added); yours may differ.

```
cup check
cuprite:apogee_fc@r1: not checked: carry, driver_contention, erc:E10, erc:E11, erc:E12, erc:E13, erc:E14, erc:E15, erc:E16, erc:E19, erc:E2, erc:E20, erc:E25, erc:E26, erc:E5, erc:E6, erc:E8, pull_path, pull_rise_time, pull_sink_limit, pull_supply_budget, require, testpoint
cuprite:apogee_fc@r1: unchecked claims: 4 require rows, 11 other rows, and N erc rows; none of them changes the exit code
cuprite:apogee_fc@r1: note: driver_contention: net spi1_miso: output of u_baro_b.sdo, u_imu.sdo, u_mcu.pa6 not read
cuprite:apogee_fc@r1: note: driver_contention: net spi2_miso: output of u_flash.do, u_mcu.pb14 not read
cuprite:apogee_fc@r1: note: driver_contention: net gps_tx: output of u_gps.tx, u_mcu.pa3 not read
cuprite:apogee_fc@r1: note: driver_contention: net radio_tx: output of u_radio.tx, u_mcu.pb11 not read
cuprite:apogee_fc@r1 -> .lithos/run/board/cuprite/apogee_fc@r1.board_netlist.lart
check: 0 error, 0 report; exit 0
```

`qz check` binds the program to that netlist (exit 0): a 50 Hz timer carrying the servo output, a
triggered ADC with three sense chains (battery, continuity a, continuity b), one `shared` word, two
tasks and a watchdog tree. `qz build` writes `derived/quartzite/firmware/@default.elf` (7428 bytes):

```
build: 0 error, 0 report; exit 0
unchecked claims: 1 require, 1 progress, 0 variant claims are read, not proved; 3 observed names, 2 resolve to nothing in the program or the board (no Plant@1 carry is read, so none is refused): pyro_a_arm, pyro_a_fire; 1 evidence names are not checked; none of them changes the exit code
not a release input: N checks not run
```

`qz check` prints the same `unchecked claims` line on stderr; it does not change the exit code.

`qz test` reads the test, runs nothing and ends `tests: executed 0 (passed 0, failed 0), waived 0, refused 0, not executed 1`, with the test named and the reason, exit 3 (the emulator has no pin, timer, interrupt or plant model).

## Layout

```
lithos.toml                  workspace manifest
board/apogee_fc.cup          the board (cuprite): parts, ports, nets, rails, power modes, sense chains, pyro one-shots
firmware/apogee.qz           the program: ADC monitor, flight tick, watchdog line, carried claims
firmware/prelude.qz          constants, the `Fix` layout and the shared word
firmware/tests/pad_wait.qz   a simulation test (written, not built)
firmware/gaps/*.gap          the flight-state machine and the bus claims as designed; qz does not read them
pkgs/lib.avionics            part facets written for this board (fixtures)
pkgs/lib.{st,ti,generic,arm,jst,tag_connect}   chip and part facets from the other examples, lib.st extended
```

## What the board expresses

- Two pyro channels, each a `std.one_shot` (cuprite CU-B7) with a series fire FET and an arm element:
  channel A arms through a second FET, channel B through a user-set arm switch. `cup check` reports no refusal and prints no
  `one_shot_solve` note for either channel, so the firing rules (single point, no fire, under fire) ran on the fixture
  facts and found no fault. That is not a safety result: the facts are fixtures, the cases are the ones the rule
  enumerates, and the `require one_shot` rows are not evaluated. The rule reads each
  gate through a buffer with a pull-down and a low reset level: a bare
  gate pull-down made the check report a false single point through the ground group.
- ADC continuity sensing on each channel and a battery divider, as sense chains.
- Redundant barometers on I2C and SPI, an SPI accelerometer, an SPI flash, GPS and radio on UARTs, a
  servo header, a piezo buzzer, identity straps, a power-mode pair (`flight`, `beacon`).
- `require one_shot ... proved_by quartzite:apogee` for both channels, written, not run by `cup check`.

## How the design is refined

- `require .. proved_by quartzite:apogee`: the board names the firmware unit that has to discharge it.
- `require arm_before_fire`, `progress batt_low` and `unmodelled baro_eps` in the program: claims, a
  bound and an error band, each with its retirement step. The toolchain reads them; it does not check them.
- `firmware/tests/pad_wait.qz`: the first test, a pad with no fire command; its names are checked against the design by `qz check`, and it is not built.
- Part facets carry `reviewed:` rows labelled as fixtures; replace them with datasheet-checked values.

## Not checked or not lowered

- `cup check` does not run: `carry`, the `erc:E<n>` rows listed above, `pull_path`, `pull_rise_time`, `pull_sink_limit`,
  `pull_supply_budget`, `require`, `testpoint`. The `require one_shot ...` rows are not evaluated as
  requirements, so no pyro-safety claim of the board is discharged. Do not read the absence of a note as proof.
- `qz build`: N checks are not run; the build is not a release input. `layout` is carried, not lowered.
- Not built by `qz` (each refused with `not built`): the OneShot handle (`board.pyro_a.one_shot()`), the
  I2C, SPI and USART claims and `part` profiles, `mode` and `event`, `test`, comparisons of plain
  integers, `fn` results, a continuous multi-channel ADC claim, ADC channels above 9. So the pyro
  fire and arm sequence, the six-phase state machine, the Mach lockout, the sensor fusion, logging,
  telemetry, the buzzer and brown-out handling are NOT in the image. The flight-state machine as designed is in
  `firmware/gaps/flight_machine.qz.gap`, unchecked.
- The image holds a battery and continuity monitor, a 50 Hz servo timer, a tick counter and a watchdog tree.
- Several board rules are carried without effect: net `arbitrated_by` and a port `source` trailer are
  refused by `cup` (comments mark where they were dropped).
- The I2C pull-up, rise-time, voltage and power-budget claims are written in the board and not run.
- `cup check` lists `driver_contention` notes (here the nets `spi1_miso`, `spi2_miso`, `gps_tx` and `radio_tx`, each with two or
  more outputs); it does not judge them. Whether those nets are safe is not checked.
- No SPI register block exists in the tree; `pkgs/lib.st/spi_v2.qzp` is a one-register placeholder.
- No hardware run, no bench data, no `lithos.lock`, no PCB layout. Do not use this to fire anything.
