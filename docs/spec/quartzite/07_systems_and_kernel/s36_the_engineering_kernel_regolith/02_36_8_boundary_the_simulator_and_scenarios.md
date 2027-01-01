# 36.8 Boundary: the simulator and tests

Status: current

Up: [36](00_36_the_engineering_kernel_regolith.md). Prev: [36.6 cards and 36.7](01_36_6_cards.md). Next: [37](../s37_expressiveness_from_blinky_to_a_kernel.md).

Simulation splits in three by ownership: the simulator is a product, the test grammar is the kernel's, and quartzite binds the grammar to its own names. The shared catalogue of the test form, levels, world and fault vocabulary is [the testing chapter](../../../lithos/11_testing/README.md); this section fixes only quartzite's side of the boundary.

- **The simulator is a separate product**, lithos-sim, MIT-licensed, over regolith. It owns the event kernel, the cosim master, the shrinker, snapshots, the backend adapters and its report. Backends: `host`, the `verilator` process adapter and the `renode` adapter in v0 (`renode` ships with the second toolchain release, beside galena); the galena IR backend and the `rig(<name>)` backend in v0.5 (CANON K26). It consumes what quartzite emits (the `sim_image`, `sim_obligations`), the `board_netlist`, `dynamics` and `Plant@1` carries and the test sources; it emits `TestResult@2`, `Trace@1`, `counterexample` and `coverage` carries. No compiler links it and it links no compiler; it never links a producer or GPL code. Parallelism is across independent runs: every random draw is Philox4x32-10 keyed `(seed, run, stream_id)` with `stream_id` the hash of the stream's stable declared name, so a run replays alone on any worker count and adding a noise source never shifts another stream. A verdict that changes on identical `(inputs, seed, run, backend)` is `fail(tool_defect)`: there is no flaky verdict, no pass-on-retry and no quarantine.
- **simavr and GPL isolation.** The AVR instruction-level backend is an adapter over simavr (GPL-3), built as a separate Cargo workspace under `test-only/lithos-sim-simavr` with its own lock file, excluded from the root workspace, built only by the dedicated AVR CI job, never published and never part of a release artifact. It talks to lithos-sim over a process boundary using the lithos cosim wire format (length-prefixed JSON frames over stdio: `step`, `peek`, `poke`, `irq`, `snapshot`, `restore`, `trace`). The root workspace's licence gate refuses any GPL dependency, and a CI check fails if the adapter's crate name appears in the root lock. This is the mechanism by which the family's rule holds: shipped software is MIT, and GPL code lives only in a separate test-only artifact that never links into MIT code.
- **Tests are the shared `test` form** (the regolith scenario core): `test name [for subject] [runs [levels]] { world w; duration d; seed s; drive ..; latent ..; fault ..; expect ..; }`, with `world` and `bind` blocks as containers. Quartzite binds it to a program's names and registers its fault site classes in the regolith fault registry: `mcu` (`reset(cause)`, `stack_overflow`, `flash_ecc(addr)`, `interrupt_storm(vector, rate)`) and the control side of `actuator` (`stall`, `slew_limit(r)`, `encoder_loss(ch)`, `encoder_noise(rate)`, `brake_fail`); it reads the bus, net, power and clock site classes cuprite declares (`nack`, `stretch(d)`, `hang(..)`, `stuck_low`, `wrong_identity(v)`, `corrupt(bits)`, `brownout`, `rail_droop(v, d)`, ...). A quartzite `fault` statement lowers onto the same registry rows the simulator and the bench read. The kernel's rules, which quartzite enforces on every test it compiles:
  - a test with no `seed`, run where no suite and no `--seed` gives one, is `R26612 seed_missing` (B36.5);
  - every `transducer` in a `bind` states `noise:` (a process such as `ou(mean:, sigma:, tau:)` for correlated noise, `.declared` for the part facet's own rows, or `none` with `assumed(noise_model_missing, because: "..", expires: "..")`); a noise source without a noise model is `R26613 noise_model_missing` (B36.6);
  - every `fault` resolves against the board and the program's parts to a site of the fault value's class; a fault target of the wrong kind is `R26614 fault_target_kind` (B36.7);
  - a temporal `expect` (`eventually`, `until`) with no `within` and no test `duration` is `R26615 expect_unbounded` (B36.8).

```quartzite
world thermo_room {
    latent t_amb: degC = ou(mean: 22degC, sigma: 3degC, tau: 20min);           // the outside world, before any transducer
}
bind thermo_imu {
    board.imu.temp: transducer(from: facet, latent: world.t_amb, noise: ou(mean: 0degC, sigma: 0.3degC, tau: 2s));   // world -> transducer -> MCU
}
test thermo_bus_hang for app runs [sim] {
    seed 0x5EED_0001;
    world thermo_room;
    duration 60s;
    fault i2c(board.imu.addr): nack during 30s..=31s;
    fault i2c1.sda: stuck_low at 40s for 5ms;
    expect stuck_reported: eventually (thermo.error == error.BusStuck) within 250ms after i2c1.sda.stuck_low.start;   // event a happens: does the controller respond?
    expect duty_bounded: always board.heater.duty in 0%..=100%;                                         // actuator side
}
```

  `lithos test thermo_bus_hang --runs 1000` runs it 1000 times in parallel; run 7312 of a failing set replays alone with `--seed 0x5EED_0001` and its run index.
- **Results are carries.** A `TestResult@2` (one verdict from the kernel enum: `pass`, `pass(noted)`, `fail(witness)`, `fail(model_fault)`, `fail(tool_defect)`, `inconclusive(..)`, `incomplete(..)`, `blocked(..)`; plus coverage and traces) is a carry of role `value` at posture `simulated(<backend>, runs)`, which grades `estimated`: its values (a simulated response time, a coverage figure) are data a build may print or compare, never a proof. Simulated or measured evidence offered for an obligation that needs a `Proof@1` is `R26611 evidence_below_proved` (B36.4). Section 28 fixes what each test level proves, how residuals retire and how a release reads the ladder; this section fixes only the boundary.

---
