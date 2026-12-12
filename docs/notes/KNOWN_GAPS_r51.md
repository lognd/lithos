# lithos handoff r51 -- known gaps and stated costs (for implementers)
Status: current

Companion to lithos_handoff_r51.zip (350 files under handoff/). This file is not in the zip. Source: _work/nov14/apply51/R51_ADDENDUM.md (round 51; round 50 had S0 = 0, S1 = 1 (a one-string card defect) and D51 closed it; D51 itself was not re-audited, so two consecutive clean rounds were never reached). Everything below is a choice the spec states or a known open item; none is a hidden bug. Section numbers are the spec's.

## 1. Stated costs (the spec says so, with the code or section)

Quartzite / power and rails
- No supply floor is proved for a flash or EEPROM programming sequence; a transactional store keeps its previous record only while the core stays in its rated range. Below that range a store can be silently wrong and nothing detects it. Keeping the core in range is the author's `fuses { bod: }` level or an external supervisor.
- A profile cannot state `requires(supply >= v)`; an exported `brownout` is satisfied by any level of the part's table.
- `Rail<Rising>` never becomes `Rail<On>` and there is no `disable` call. Startup powers every rail a part is `on`, whether or not its task is ever released. A part `on rail` needs no `Rail` value in any context (16.2).
- An off-chip supervisor serviced by a pin is v0.5 (CANON K37): in v0 the program drives its pin as an `Output` and no rule checks its window.
- A `then: safe_state` escalation writes no actuator: PWM handles keep their last compare value and each `Output` its last level until a reset, while the watchdog keeps running. `then: reset_system` makes them safe.
- A fault the system survives makes no break write. A restartable or `mask_source` context's PWM handles keep their last compare value through its fault and restart.
- Bridge holders on routes CANON K37 (d) names as outside row 1 (a holder that stops or pauses because the system survives another context's fault, a `background` holder that stalls without a fault, a debug halt): row 1 prints `proved` for such a program and names no bound for them. A leaf-named stalled holder is detected after its alive bound plus `d` plus `T_hw.hi`, compared with no `t_bridge_off_max` (39.4). The watchdog bounds only that leaf-named stall.
- A mode transition writes no handle of a context it makes dormant: a bridge holder made dormant by an ordinary event leaves the bridge at its last compare value.
- No SPI gate driver runs a non-default `pwm_mode` in v0; there is no run-time PWM period change.
- On a timer that cannot hold 0% or 100%, `out` takes the other level for one timer clock per period at that end.
- A board author who wants a `safe`-net output to start at the other level has no spelling.
- A `limiter` / `rate_limit` result cannot feed a `+=` or a field of a record `state`.
- No tier checks the RTL gate-driver bring-up order (cuprite 7.21; `C53720 driver_bringup_sequence` is quartzite's).

Bench flow / fuses (lithos 11.6, 11.8, cuprite 7.20a)
- No image locks or protects a part in v0 except a part whose debug port locks itself at every reset (nRF52 rev 3+, nRF5340, Kinetis FSEC); v0 generates no opening sequence. The lock is the provisioning step (v0.5).
- Fuse and option-byte values reach a unit through the vendor programmer, never by a bench step or `qz flash`. On a part whose fuses are not an option word (any AVR) they are written before the unit's first bench sheet; a crystal-clock fuse can fail a firmware-absent band on a good unit. A value that removes debug or reset access is written after the last bench sheet.
- A bench entry records no fuse value.
- A part that locks or secures itself at every reset: a sheet planned without `--fw` passes no unit; a `--fw` sheet has a `flash` step (one erase and one programming of takt time per unit) and its 2a ends with a reset and a second mass erase. A Kinetis FSEC part is secured from the 2a erase to the `flash` step, so a run stopped before it does not resume. The self-locking class is taken from the part's name; two runners can disagree on an unlisted part.
- A supply-cutting step on such a board runs after `flash`; on a port-locking part it is not planned and a compliance `test` rule stays open (`T50502 compliance_test_unmeasured`).
- A UPDI AVR chip erase is taken as erasing data EEPROM whatever the EESAVE fuse, which the runner does not read. A record EESAVE kept still parses valid and is not read back (D51).
- The unit-level `lock` is `locked` when any debug port of a multi-port part (nRF5340) is. A lock verdict is `locked(level: 1)` for every lock a debug port reports.
- A `calibrate` step and the Stages neutral write run on a core halted mid-image: the bridge holds its last compare value for the protocol's duration.
- The fixture proving stage (lithos 11.11) is a test-build hook the spec names but does not specify; an implementation without it reports the K3 absence cases `uncased`.

Cuprite / galena / fluorite
- ENABLE can fall up to about 1 us before a high-side input is low on the generated panic path; `C53721 sleep_with_inputs_high` does not count it.
- Where a galena block drives the high-side inputs and quartzite owns ENABLE, a sleep entry needs a waiver.
- E8 / E10 read the external pull alone; a facet `reset` pull states no resistance, so a `safe` net on a pin whose facet reset pull opposes an external pull is refused (`C50201 undriven_input`, no waiver).
- A `brake` power-mode row is not checked against the motor's short-circuit current at speed.
- Galena: no text promises the re-enable outcome; the duty cone is limited to the bridge module; `G70302 trip_reset_missing` stops at every `inst`; a module wrapped without a model is a leaf checked by neither code; a pulse held in a `pulse_sync#` while the bridge is off is delivered after re-enable; `loop_latency` is read by no product in v0.
- Fluorite: a loop-bound refutation refutes the 3.7 parallel-flow model (a counterflow rejector near its limit can be refuted where its arrangement would pass); `refuted` needs a witness corner everywhere; `<alias>.rest` is a witness input and no `never_both` claim is read; on a refuted row an input that does not move the refuted value leaves the witness box open.
- The C53807 `__cuprite` card has no root line (its lockup / `.idle_levels` case has no stated root reading).
- 7.11 prints a run band slightly below the exact high end (about 78.23 mA exact vs 78 printed); no exported claim rests on it.

Lithos / release
- `check` is producer-free and computes no absent producer carry. After `lithos update engine:<id>` (toolchain 0.2) release step 0 ends the job until each carry it reads is re-derived, one subject at a time. `reproduce` reports such a carry as a disagreement.
- A sparse checkout that drops a locked carry fails `check` (`M00101 lock_mismatch`). A declined relock is reported by whatever the next `check` finds.

## 2. Known open items (declined, no text fixes them)

Round 51 (D51)
- Galena 6.10's other `G70301 safe_off_unproved` causes have no one-per-module rule; only the `enable` / `kill` check's count is stated (6.9).
- Galena A18's refuse shows a module with no pin-bound output, not a real fabric-only controller beside `G70301`.
- Cuprite cards C53810 / C53811 carry no `regmap` / `memmap`; their RTL PWM rests on a case-format clause (row 1 `proved_by galena:<unit>`).
- 12.3 l.17 names `Q33102 rail_off_access` for an on-rail part no context can reach; no refuse case exists.
- Fluorite 2.7 does not itself name the join's `C53905 thermal_intent_unproved` (8.1 and CANON K3 do).

Earlier rounds, still open
- Q49-04: no G.0 board netlist text; a first-program author builds the board from cuprite 7.19.
- L49-01: measure / capture / calibrate steps on a port-locking part (no release, `Q08103 release_panic_step_missing`). L49-03: a Kinetis image with no unlocked FCF record fails unnamed. nRF5340 flash hash per core.
- The repaired C53810 / C53811 boards are unrun (no tool): `ground gnd { r_hb.p2 }` and unbound `fpga` vccio pins assume no extra ERC code.
- No conformance case: a board-only sheet on a factory-fresh nRF52840 rev 3 / KL27 lot; a KL27 `--fw` EOL sheet with a supply-dip rule and a `calibrate` step; an ATtiny1616 data EEPROM across a chip erase; an STM32G0 `flash` step with factory-equal option bytes; an nRF5340 re-benched after both cores; a `facet_<name>` key replacing a section the package also has; a `bmp390 on rail` part; the sensored / sensorless handover; an MCU-timer board with an external supervisor toggled from a task.
- The C1 "can hold together" reading of `Q37223 mode_without_live_leaf` is checked by no model. 21.4 l.37's main-clause reading is decided in DECISIONS N14-Q138, not in 21.4's text.
- A returned self-locking unit without `--as-found` meets `blocked(locked(level: 1))`, not `blocked(as_found)`; the U1 mass erase keys on the operator's `--serial`.
- An nRF52 rev 3 board with a hot-plug compliance `test` rule never closes it. The `min_gap` export's `proved_by` is unspelled (galena 6.10).
- Nits: B16.5 heading (ATmega32U4 `RSTDISBL`); quartzite 27 l.97 `boot_bits: pending`; the `reproduce` Codes row lacks `M00120` / `M00122`; keywords `reset_system` nit; App D row 48 cites B5.3 for "glitch-free order".

## 3. Registry state at this snapshot

- Codes 1442; R1 bare code citations 730 (baseline; each new text must cite codes with their slug).
- Grammar blocks 1022 (all pass strict); markers 588; keyword rows 1343; inline spans 959 (392 refused baseline).
- Decisions added in D51: N14-Q145, N14-L172, N14-M193 (DECISIONS.md).
