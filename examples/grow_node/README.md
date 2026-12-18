# grow_node

A networked greenhouse and lab environment controller, written as a stress test of the language and the tools:
many bus and actuator kinds, one STM32G474-class controller (not verified against the datasheet text).
Most of the firmware is NOT expressible with the toolchain as built; `qz build` therefore produces an image of a
small core only. No claim of correctness or safety follows from a green build. The commands below were run on a
copy of this directory. In the transcripts `N` stands for the count of `erc` rows and the `erc:E<n>` names listed may differ from yours: both change as electrical rules are built. In the transcripts `N` also stands for the number of checks not run (it grows as checks are added); yours may differ.

```
cup check
cuprite:grow_node@r1: not checked: carry, correlated, driver_contention, erc:E10, erc:E11, erc:E12, erc:E13, erc:E14, erc:E15, erc:E16, erc:E19, erc:E2, erc:E20, erc:E25, erc:E26, erc:E5, erc:E6, erc:E8, mech, pull_path, pull_rise_time, pull_sink_limit, pull_supply_budget, rail_source, require, testpoint
cuprite:grow_node@r1: unchecked claims: 7 require rows, 15 other rows, and N erc rows; none of them changes the exit code
cuprite:grow_node@r1: note: driver_contention: net rs_rx: output of mcu.pa3 not read
cuprite:grow_node@r1: note: driver_contention: net can_rx: output of mcu.pa11 not read
cuprite:grow_node@r1 -> .lithos/run/board/cuprite/grow_node@r1.board_netlist.lart
check: 0 error, 0 report; exit 0
```

`qz check` binds the firmware to that netlist and ends `carried, not lowered: layout` /
`check: 0 error, 0 report; exit 0`. `qz build` ends `build: 0 error, 0 report; exit 0` /
`not a release input: N checks not run` and writes `derived/quartzite/firmware/@default.elf` (10500 bytes).
`qz test` reads the test, runs nothing and ends `tests: executed 0 (passed 0, failed 0), waived 0, refused 0, not executed 1`, with the test named and the reason, exit 3 (the emulator has no pin, timer, interrupt or plant model).

## What the board has (cuprite, board/grow_node.cup)

STM32G474-class MCU (LQFP-64 fixture facet), 12 V in, a 5 V buck and a 3.3 V LDO, I2C sensors (temperature and
humidity, CO2, light), a 24C64-class EEPROM, a stepper driver with SPI configuration and step/dir/enable/diag, a
DAC-controlled LED driver, a PWM fan with tachometer, a hobby servo, N-FET outputs for a heater and a pump (flyback
diode on the pump), an NTC on the heater plate, a soil probe on an ADC divider, a 12 V sense divider, a rotary encoder
with a button, an SPI display, an RS-485 transceiver, a CAN transceiver (port `can: Can.node`), a 32.768 kHz crystal
and a coin cell on vbat, two identity straps (pb2, pc5), a BOOT0 strap, SWD, power modes `run` and `sleep`, a `mech`
outline and test points. All part facets are `origin: .assumed`: authored for this example, not verified against
any datasheet.

## What the firmware has (quartzite, firmware/grow.qz)

Built and lowered: a 1 kHz tick on tim6, tim1 (1 kHz, step pulse on ch1, heater duty on ch2), tim8 (50 Hz, servo on
ch1), an ADC take on adc1 triggered by tim8 with three sense chains (soil, 12 V input, heater NTC divider), the encoder
count on tim3, a `control` task released by `adc1.eos` (heater runaway interlock and thermostat band, a PID value
that is computed but not applied, pump on a soil threshold), a `shade_ctl` task, and a watchdog supervision root.
The heater temperature is the NTC divider voltage (no temperature unit exists in the toolchain).

## Not checked or not lowered

Not built (written in firmware/not_built/*.draft, which qz does not read; each .draft file names the refusal it got in its own header):
- I3C. The spec has no I3C form at all; I2C is what the board uses.
- I2C bus take and the sensor `part(..)` takes, the part profiles they need, and so every sensor and the EEPROM.
- UART (RS-485 Modbus-style link), FDCAN node, DAC dimmer, SPI display, the SPI stepper driver, the fan PWM on tim2
  (a general-purpose timer cannot be taken), the tachometer capture, the RTC.
- The PID value does not drive the heater: it cannot reach a single channel; the heater runs a fixed
  thermostat band.
- Button interrupt, locks, modes, sleep and wake sources, the versioned configuration record (`layout .. version ..
  store two_slot`), identity and fault records.
- Tests: firmware/tests/heater_trip.qz is parsed and its names are checked against the design, but `qz test` does not execute it (counted as not executed, exit 3), so it
  proves nothing.
- In cuprite: `carry`, `correlated`, the `erc:E<n>` rows listed above, `mech`, `require` and `testpoint` are not checked, so no pull-up, rail
  budget, safe-state or thermal claim in the board has been verified; the heater `require progress` line names a claim
  nothing proves; the NTC has no temperature curve in v0 (its facet `r:` row is its 25 degC value).
- Unverified chip and part data: every pin number, alternate function number, vector number, base address and
  peripheral block in pkgs/lib.st and every part in pkgs/lib.grow is "not verified against the datasheet text".
  The peripheral blocks for spi, fdcan, dac, rtc, exti have a base address and one register only.
- Pin choices needing a different pin map: `gpio.in_pu` is refused, so the button has no internal pull-up in the model.
- No hardware run and no simulation run is recorded.

## How the design is refined

The sources record what is known and how it is to be tightened: `require .. at assumed source ".."` lines in the
board wait for a proof or a measurement; `origin: .assumed` facets wait for datasheet transcription; the
`firmware/not_built` drafts are the design as it should read once the toolchain builds the forms; the refusals are
named in the header of each draft. Replace a draft line with its built form and run the commands above to see the next
refusal.

```
lithos.toml                        the only workspace manifest, with the policy ceilings
board/grow_node.cup                the board (cuprite), requirements and mechanical outline
firmware/grow.qz                   the program: tick, timers, ADC, control, supervision
firmware/prelude.qz                constants and shared state
firmware/tests/heater_trip.qz      a test that is parsed but not run (see above)
firmware/not_built/*.draft         the design the toolchain does not build yet
pkgs/lib.{st,grow,generic}         part facets for the board, each a package with its own lithos.toml
pkgs/lib.{st,arm}                  chip facts for the firmware
```
