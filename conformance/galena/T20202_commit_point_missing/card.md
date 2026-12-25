# A21. `T20202 commit_point_missing`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A21. `T20202 commit_point_missing``.

- Bug class: A PWM duty register applied mid-period (no commit event).
- Evidence: [A] lowRISC/opentitan@b2a422bb (a new duty could land mid-pulse; fixed by switching only at a legal boundary).
- Naive galena (`refuse/src/main.gln`): the release half of the [6.11.2](../../../docs/spec/galena/6_11_complete_program.md#6112-the-program-bldc-current-loop-in-fabric) listing (its line 1, `use cuprite:esc_f@r1.board_netlist as board;`, through the closing `}` of test `trip_holds_through_bus_and_reset_faults`, line 177), with line 46 replaced by:
```galena
        duty_lim:       fixed<u16, frac: 16> rw = 0.88 in 0.0..=0.88 reset_on wd.trip;   // no commit at: read by the periodic duty: inputs of std.half_bridge
```
- Expected: `T20202 commit_point_missing`, layer galena stage 2 (commit holds, cross-product rule), emitter `galena`, at `src/main.gln:46:9`.
- Correct galena (`accept/src/main.gln`): the same release half as printed in 6.11.2, whose line 46 is:
```galena
        duty_lim:       fixed<u16, frac: 16> rw = 0.88 in 0.0..=0.88 commit at pwm.valley reset_on wd.trip;   // authored range: the K2 clamp (6.11.3 step 4)
```
- Why better: The commit event is a declared fact of the field, so the holding register and its crossing are derived and the duty changes only at the valley.
