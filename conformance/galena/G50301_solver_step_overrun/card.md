# A6. `G50301 solver_step_overrun`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A6. `G50301 solver_step_overrun``.

- Bug class: A generated plant solver whose schedule does not fit its step.
- Evidence: (no mined commit; rule from 6.4, Plant-solver lowering, rule L3).
- Naive galena (`refuse/src/main.gln`):
```galena
module pmsm_plant(gates: bits<6> at cap_dom, i_abc: out vec<fixed<i15, frac: 12>, 3>) on step_dom side plant
    lower plant(cuprite:esc_f@r1.drive_a#fit=2) as solver#(ts: 100ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 1), modes: table)
    encloses within(derived);
```
- Fixtures: `refuse/carries/cuprite_esc_f_drive_a_fit2.json` (`Plant@1`, `Fit@1`); `step_dom` at 100 MHz.
- Expected: `G50301 solver_step_overrun`, layer galena stage 5 (solver lowering budget), emitter `galena`, at `src/main.gln:2:98`.
- Correct galena (`accept/src/main.gln`):
```galena
module pmsm_plant(gates: bits<6> at cap_dom, i_abc: out vec<fixed<i15, frac: 12>, 3>) on step_dom side plant
    lower plant(cuprite:esc_f@r1.drive_a#fit=2) as solver#(ts: 500ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)
    encloses within(derived);
```
- Why better: A solver that overruns its step silently stretches simulated time; checking latency against `ts.cycles_in(step_dom, .down)` refuses it at build.
