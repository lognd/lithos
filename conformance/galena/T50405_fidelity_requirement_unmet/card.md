# A23. `T50405 fidelity_requirement_unmet`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A23. `T50405 fidelity_requirement_unmet``.

- Bug class: A test that needs dead time modelled, run against a plant that omits it.
- Evidence: (no mined commit; rule from 6.9, Fidelity inputs, and CANON K34).
- Naive galena (`refuse/src/main.gln`):
```galena
test dt_check for rig_top runs [bench(rig(ecp5_rig))] at fidelity covers [dead_time] { }   // ..; plant omits dead_time
```
- Expected: `T50405 fidelity_requirement_unmet`, layer galena fidelity derivation (CANON K34), emitter `galena`, at `src/main.gln:1:67`.
- Correct galena (`accept/src/main.gln`):
```galena
test dt_check for rig_top runs [bench(rig(ecp5_rig))] at fidelity covers [quantisation] { }   // ..; or a plant that models dead time
```
- Why better: The fidelity digest records what the run modelled, so a claim about dead time cannot be closed by a run that never simulated it.
