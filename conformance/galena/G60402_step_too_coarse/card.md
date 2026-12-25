# A9. `G60402 step_too_coarse`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A9. `G60402 step_too_coarse``.

- Bug class: A plant solver step too coarse for the switching frequency it must resolve.
- Evidence: [B] Typhoon HIL documentation, FAQ on the simulation time step (N > 10 acceptable, N > 100 high fidelity).
- Naive galena (`refuse/src/main.gln`):
```galena
module pmsm_plant(gates: bits<6> at cap_dom, i_abc: out vec<fixed<i15, frac: 12>, 3>) on step_dom side plant
    lower plant(cuprite:esc_f@r1.drive_a#fit=2) as solver#(ts: 10us, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)
    encloses within(derived);
```
- Fixtures: as `G50301 solver_step_overrun`, controller carrier 20 kHz.
- Expected: `G60402 step_too_coarse`, layer galena stage 6 (solver lowering, carrier/step ratio), emitter `galena`, at `src/main.gln:2:60`.
- Correct galena (`accept/src/main.gln`):
```galena
module pmsm_plant(gates: bits<6> at cap_dom, i_abc: out vec<fixed<i15, frac: 12>, 3>) on step_dom side plant
    lower plant(cuprite:esc_f@r1.drive_a#fit=2) as solver#(ts: 500ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)
    encloses within(derived);
```
- Why better: Below ten steps per carrier period the rig cannot represent the switching ripple the controller is tested against.
