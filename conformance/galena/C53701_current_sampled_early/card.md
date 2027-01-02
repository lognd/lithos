# A15. `C53701 current_sampled_early`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A15. `C53701 current_sampled_early``.

- Bug class: A duty clamp that leaves the low-side ADC window shorter than the sense chain needs.
- Evidence: (no mined commit; rule from 6.11.1.2, 6.11.3 step 4, and CANON K2).
- Naive galena (`refuse/src/main.gln`): the release half of the [6.11.2](../../../docs/spec/galena/6_11_complete_program.md#6112-the-program-bldc-current-loop-in-fabric) listing (its line 1, `use cuprite:esc_f@r1.board_netlist as board;`, through the closing `}` of test `trip_holds_through_bus_and_reset_faults`, line 177), with line 46 replaced by:
```galena
        duty_lim:       fixed<u16, frac: 16> rw = 0.88 in 0.0..=0.95 commit at pwm.valley reset_on wd.trip;   // authored range 0..=0.95
```
- Fixtures: cuprite `esc_f` rows: `require duty_max <= board.i_a.duty_max_allowed proved_by galena:foc_current`, `t_valid.hi` 2.26 us; `board.i_a.t_sample` 0.5 us.
- Expected: `C53701 current_sampled_early`, layer galena stage 7, prover of the CANON K2 row (RTL PWM), emitter `galena`, at `src/main.gln:46:56`.
- Correct galena (`accept/src/main.gln`): the same release half as printed in 6.11.2, whose line 46 is:
```galena
        duty_lim:       fixed<u16, frac: 16> rw = 0.88 in 0.0..=0.88 commit at pwm.valley reset_on wd.trip;   // authored range: the K2 clamp (6.11.3 step 4)
```
- Why better: The clamp that firmware or fabric enforces is checked against the board's settling numbers, so a duty range that blinds the current sensor is refused before it is measured as noise.
