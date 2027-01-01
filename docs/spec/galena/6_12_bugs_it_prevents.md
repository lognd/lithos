# 6.12 Bugs it prevents

Status: current

Up: [galena, chapter 6](README.md) | Prev: [6.11 A complete program](6_11_complete_program.md) | Next: [6.13 Diagnostics](6_13_diagnostics.md)

Each row names a bug class as shipped, what the incumbent flow does with it, and what galena does. Rows with an `[A]` tag carry a mined commit in which a public project shipped and then fixed the bug; their conformance cards (bug class, naive source, expected diagnostic, corrected source) are in [cards/CARDS.md](cards/CARDS.md), card id in the last column. Rows without a commit state a rule whose failure mode is the same in every flow.

| Bug as shipped today | Incumbent outcome | Galena outcome | Card |
|---|---|---|---|
| Domain leak through a path condition (`if go` with `go` from another clock) | legal SV; found by a CDC tool if one is run | `G30101 domain_crossing` at the node | A51 |
| Silent truncation `let x: u8 = a + b;` | lint warning, often off | `G22101 width_overflow` with a `.to(..)` fix-it | A44 |
| Reset polarity disagrees with the sensitivity list | simulates, fails on hardware | no spelling: a reset is not a value; `state` init is the reset value | -- |
| Register map drifts between RTL and firmware | found at bring-up | one `regmap` carry; a changed map is re-read by the next `check` | -- |
| Board revision flips a polarity | RTL edit in every consumer | zero RTL edits; the boundary polarity and the pin file are regenerated from `board_netlist` and `pin_map` (6.10, 6.15) | -- |
| 3.3V signal on an LVCMOS18 bank; pins typed into a constraint file by hand | vendor DRC late, or a damaged part | no spelling for pins in galena; a hand pin file is `G90103 raw_constraint`; cuprite's bank rule refuses the assignment (cuprite E11, v0.5) | A86 |
| `lint_off` left forever after the bug it hid was fixed | waiver accumulates silently | an unfulfilled waiver is an error; width codes are not waivable; waivers are budgeted | -- |
| Async FIFO depth 48 silently rounded to 64 | wrong full threshold, found under load | refused: depth must be a power of 2 (`G60201 fifo_depth_not_pow2`) | A69 |
| Raw `0` assigned where the ECC encoding of zero was meant | wrong syndrome, found in the field | `G22103 literal_into_encoding`; write `ecc.encode(0)` | A46 |
| Valid and data of a bus synchronized separately (toggle bridge skew) | intermittent corrupt words, found under load | `G30103 protocol_split_crossing`; the proto crosses as a unit | A53 |
| Formal assumes a protocol rule the simulation never checked | proof passes, silicon fails | one rule set via `given`: monitors in sim, constraints in BMC and induction | -- |
| Block RAM written and read from two clocks with an assumed read-during-write result | vendor-specific behaviour, found on one family | `G60301 read_during_write_across_domains`; only `read_during_write .refused`, with a collision fault in sim | A70 |
| False path pasted into the constraint file to silence a timing report | real path left unconstrained | `G90103 raw_constraint`, not waivable; false paths come only from crossing primitives; on the v0 ECP5 kit a primitive's line the kit cannot express is built without it and listed `constraint_not_emitted: <instance>` in the build report (6.15) | A86 |
| Firmware disable ignored while the block is running | found on the bench, or by the motor | `G70101 refines_counterexample` in the first simulation; `G70102 action_uncovered` until a test fires `disable` (rationale card below) | A72 |
| A new PWM duty lands mid-pulse: [A] lowRISC/opentitan@b2a422bb | one malformed pulse per update, found on a scope | a field read by a `{ consumes: .periodic }` input without `commit at` is `T20202 commit_point_missing`; with it the active register loads only at the event | A21 |
| PWM width and period cross as independent per-bit synchronizers, documented as not atomic: [A] enjoy-digital/litex@8383543 | a period with the new width and the old period, found under load | a commit `group` crosses as one `handshake` payload, never as independent synchronizers; a group whose fields sit in two write domains is `G30303 commit_group_split_domains` | A5 |
| Phase-counter parameters re-applied on any register write: [A] lowRISC/opentitan@37602148 | phase jumps on unrelated writes | holding rule: an active register is loaded at its event only when its holding register was written since the previous event (6.8) | A21 |
| Writes to a shared enable register cleared running channels: [A] lowRISC/opentitan@86db2898 | channels stop on a neighbour's write, outputs glitch | committed fields with a group per atomic set; every pin-bound output registered (`G50401 output_unregistered`) | A7 |
| Combinational PWM outputs glitched at reset: [A] enjoy-digital/litex@7b5515c | glitch on the gate driver at power-up | `G50401 output_unregistered`: a pin-bound output is a register or a std cell with a proved glitch-free model | A7 |
| A compare against a runtime-writable limit never fired and the counter wrapped: [A] stnolting/neorv32@51ad829 | a full 2^16 wrap when firmware lowers the limit below the count | an event derived from `cnt == limit_reg` with `limit_reg` writable without a commit is `G30302 event_from_uncommitted` | A4 |
| A disabled active-low channel drove `0` and so asserted its output: [A] stnolting/neorv32@7645363 | output asserted while "disabled" | `off_level` is read from the cuprite net, and the model must prove the outputs at `off` while disabled, in reset or tripped (`G70301 safe_off_unproved`) | A12 |
| Re-enable after a trip applies the pre-trip duty or a wound-up integrator | a current spike at re-arm, found on the bench | every committed field and `model` state in the duty cone is `reset_on` the watchdog trip (`G70302 trip_reset_missing`), and every `state` of the cone is held at its reset value while the bridge is off (`G70303 state_runs_while_off`); the cone and what neither code checks are 6.11.1.5's | A13 |
| A saturating narrowing crashed a synthesis plugin for operands wider than 31 bits: [A] CGainsWorks/fpga-pmsm-foc-controller@c953bc8 (low-weight) | tool crash or silent misbuild at one width | the `.sat` lowering is defined for every width and printed in the build report (6.13, Std form lowerings); an omitted round mode is `G22301 fixed_point_rounding_missing` | A1 |
| A float-to-fixed range formula was wrong and was corrected with asserts: [A] chmousset/hmmc@51fbd17 | overflow at an untested operating point | every state and accumulator width is proved from regolith intervals, else `G60401 range_unprovable` names the signal and the sufficient width | A8 |
| An SPI ADC reader shifted MISO on the wrong SCK level: [A] WangXuan95/FPGA-FOC@84188c6 | wrong samples at some SCK rates | `std.spi_adc` takes SPI mode and `f_sck_max` from the cuprite facet; a rate above the facet or too fast for the synchronizer is `G22303 spi_rate_exceeds_facet` | A3 |
| Brake-chopper dead time violated: [A] odriverobotics/ODrive@1734f86 and @f3a484d | shoot-through on the chopper leg | the chopper is a `std.half_bridge` and its CANON K6b `dead_time` row is proved like every leg's (`C53703 dead_time_short`) | A16 |

The incumbent column describes SystemVerilog with no CDC tool, lint or vendor timing exceptions added. A shop that runs those tools catches some of these rows by review and tooling; the table states that scope and does not grade such a flow row by row. What galena adds over such a flow is that the fact behind each check is read from the board, the part facet or the declaration, not restated in a review.

What a skeptic gives up: four-state X simulation (replaced by `dont_care` with choice-equivalence; a `mem` read that no write or `init` has reached, and a `state` read before the first reset edge, are `unproved: uninitialized_read` in formal, 6.3; every `state` has an `init` that the reset applies, so after the first reset edge no register is unreset), free-form generator code (elaboration is `const fn` over typed parameters with finite domains), typing pins and constraints into files, and the freedom to ship a block with a software face and no stated intent. What types and models do not catch: same-stage hazards and repeated-structure copy errors are still found by tests and simulation; branch-order mistakes are caught by refinement only where a model exists, so a model-free leaf datapath still relies on its tests.

## Rationale card: firmware disable ignored while the block runs

A one-channel PWM block with a register face and a fault input, as a module (not bound to pins; a pin-bound version registers `out_a` for `G50401 output_unregistered`, and one that drives a gate net takes the safe-off rules of [6.11.1](6_11_complete_program.md#6111-std-modules-for-control-designs)).

```galena
layout Ctrl: u32 { enable: bool, _: u31 }
layout Status: u32 { running: bool, tripped: bool, _: u30 }
layout Irq: u32 { tripped: bool w1c, _: u31 }
regmap Pwm { ctrl: Ctrl rw; status: Status ro; duty: u16 rw; irq: Irq rw; }   // duty sits in a u32 stride, upper 16 bits read zero; fields are declarations and end with `;` (6.8)

enum Phase { .idle, .run, .trip }

module pwm(regs: Pwm, fault: bool, out_a: out bool, trip_irq: out bool { irq: .level, clear: regs.irq.tripped }) on sys {
    model {
        state running: bool = false;
        state tripped: bool = false;
        action enable  when regs.ctrl.enable and not running and not tripped { running = true; }
        action disable when not regs.ctrl.enable and (running or tripped) { running = false; tripped = false; }
        action trip    when running and fault                            { running = false; tripped = true; }
        invariant exclusive: not (running and tripped);
    }
    impl refines model map { running = phase == .run, tripped = phase == .trip, } {
        state phase: Phase = .idle;
        state count: u16 = 0;                // stepped by +%= and compared by <, so a plain u16, not `wrapping u16` (6.3)
        count +%= 1;
        match phase {
            .idle => { if regs.ctrl.enable { phase = .run; } },
            .run  => { if fault { phase = .trip; } else if not regs.ctrl.enable { phase = .idle; } },
            .trip => { if not regs.ctrl.enable { phase = .idle; } },
        }
        regs.status = Status(running: phase == .run, tripped: phase == .trip);
        regs.irq.tripped.hw_set(phase == .trip);
        trip_irq = regs.irq.tripped.value;
        out_a = (phase == .run) and (count < regs.duty) and (not fault);
    }
}

test trip_trips for p runs [sim, twin(model), twin(impl)] {
    drive regs.ctrl.enable: seq(true);
    drive fault: seq(false, false, true);
    expect tripped: model.tripped == true within 3cycles;
}

test trip_stops_pwm for p runs [twin(impl)] {
    drive regs.ctrl.enable: seq(true);
    drive regs.duty: seq(60000);
    drive fault: seq(false, false, true);
    expect stops: out_a == false within 1cycles;
}

test disable_stops for p runs [sim, twin(model), twin(impl)] {
    drive regs.ctrl.enable: seq(true, true, false);
    expect off: model.running == false within 2cycles;
}

test disable_stops_pwm for p runs [twin(impl)] {
    drive regs.duty: seq(60000);
    drive regs.ctrl.enable: seq(true, true, false);
    expect off: out_a == false within 2cycles;
}
```
`p` is an instance of `pwm` in the design that uses it (`inst p = pwm(..)`).

Bug: the `.run` arm written as `.run => { if fault { phase = .trip; } },`: disable is ignored while running, the PWM keeps switching after firmware clears `enable`, and no type catches it. With the model in place, the first simulation that clears `enable` while running refutes it (here `disable_stops`), and a suite with only `trip_stops_pwm` reports the same gap from the other side as an uncovered action:

```
pwm.refines  refuted(witness: test disable_stops, cycle 3)   G70101 refines_counterexample
  impl: phase .run -> .run    ports: regs.ctrl.enable 1 -> 0, fault 0
  model: no stutter allowed: `disable` is enabled (not regs.ctrl.enable and (running or tripped))
  candidates: enable (guard: false), trip (guard fault: false), disable (enabled; impl did not take it)
  fix: .run => { if fault { phase = .trip; } else if not regs.ctrl.enable { phase = .idle; } }
p.model.disable  open  G70102 action_uncovered: no test fires it (unproved: missing_evidence)   [suite without disable_stops]
```

Why the lithos spelling is better: the guards make it explicit that an enabled action must be taken; in `.run` with `enable` cleared, `disable` is enabled, so staying in `.run` is not a stutter, and the shipped bug is a counterexample rather than a bench finding.

Test semantics this card relies on (the runner's timing rules are in 6.9, Tests): under `for p` the subject is the instance `p` alone and names in `drive` and `expect` are relative to it (`regs.ctrl.enable`, `model.running`); the bindings `p` has in its design (a bridge, a synchronizer, a reset stretch) are not part of the run, so the cycle counts above are the module's own. Model-visible expectations (`model.running`, `model.tripped`) run at every test level; `out_a` exists only in the impl, so its expectations run on `sim` and `twin(impl)`. A `for p` test never includes another instance. Every data input a test does not drive holds its type's zero; the clock and reset come from the runner's default for `sys` (the Undriven input row of 6.9, Tests). A test that drives a bare regmap field (`drive regs.ctrl.enable: seq(true)`) writes the field as software would (6.8: the holding register of a committed field); no bus transfer runs. `disable_stops` fires `disable` in all three forms (levels `sim` and `twin`); `twin(model)` is what firmware tests run against, and the same expectation on `twin(impl)` ties the two. `trip_trips` fires `enable` and then `trip`, so with `disable_stops` every action is `covered`; `disable_stops_pwm` and `trip_stops_pwm` check the output, which the model does not see. `count < regs.duty` compares `u16` with `u16`; there is no width to infer. The output gates on `fault` combinationally, so the trip test's one-cycle bound holds although the state change takes a cycle. Dropping the `.trip` arm is a non-exhaustive match (`G40102 match_not_exhaustive`).
