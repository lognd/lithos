# 7.15 Bring-up plan

Status: current

Up: [cuprite index](README.md) | Prev: [7.14 PCB intent and layout check](7_14_pcb_intent_layout.md) | Next: [7.16 Views](7_16_views.md)

`bringup_plan` is derived and total from the netlist, the budget and the reference layer: rails before loads, in the derived sequence, with probes chosen from the refs and testpoints. It is the input to the bench procedure (written by `lithos bench plan`, chapter 11, 11.6, 11.8) and the parameter set of simulator scenarios.

| Step | Content |
|---|---|
| `unpowered` | expected open/short between every rail pair and ground from declared passives only, for a continuity check; a facet may add `unpowered_r` |
| one per rail, in derived sequence | current-limited supply setting (budget maximum of the step's mode), expected current interval, expected voltage enclosure, probe and reference |
| `firmware_absent` | safe outputs in the reset pin row and, where a `boot` mode is `register(..)` (an option word), the bootloader pin row; on a board with a declared bridge, every gate-driver input and enable net of every bridge and the heartbeat net (when CU-B2 row 2 is due) at its `off:` or pulled level, the `safe` loads of [7.3](7_3_board_model.md#rails-states-and-the-lattice) |
| compliance steps | one per `test` rule of a compliance pack ([7.5](7_5_erc_obligations.md)) |
| hand-off | the quartzite bring-up plan |
| fit capture steps | one per capture set a plant or sense-chain term needs (Test levels below) |

A team that wants a specific order may write one; it is checked against the derived order, never trusted over it:

```cuprite
bringup {
    step unpowered;
    step vbat;
    step v3v3;
    step firmware_absent;
}
```

A step name is `unpowered`, a rail name, `firmware_absent`, or the name of a derived compliance or fit-capture step of the table above; steps the author omits keep their derived place. An authored step that powers a rail before one it depends on, or names anything else, is `C53601 bringup_order_conflict`, printing the authored order beside the derived one.

`lithos bench plan` consumes the plan with `test_access` and the firmware bring-up plan (chapter 11, 11.6); the bench record returns as a signed bench result carry (`TestResult@2`, its traces `Trace@1`, posture `measured`). A measurement outside its enclosure is `fail(model_fault)` naming the facet or netlist claim it refutes; it reads against the design even when the cause is an assembly defect, unless the serial carries a nonconformance entry (decision Q167): `lithos bench run --nonconformance "<text>"` or the `nonconformance` column of the bench import sheet, both written before signing, or, for a finding after signing, a new signed entry for the same serial and procedure that carries the text and names the earlier entry's hash in an `about:` field (the earlier entry is never changed and stays evidence). A serial with an unsuperseded nonconformance entry is excluded from the design's evidence (chapter 11, 11.6, Unit defects; `T50212 serial_nonconforming`): a counted `assume(serial_nonconforming, ..)` must name it when it holds a failing entry, and must name every excluded serial when they are more than one fifth of the measured serials; every exclusion is printed in the release record (decision N14-C193); lithos stores only the text, and the disposition (use as is, rework, scrap) stays in the plant's quality system. Fault sites for simulator scenarios are every facet fault class plus `open` and `short_to(rail | ground)` on every external pin and pull element.

## Test levels for cuprite subjects


| Level | Backend | What it can close on cuprite subjects | Posture |
|---|---|---|---|
| sim (SIL) | `host` | logic, liveness of the bring-up plan; `retire: proof` terms re-checked; no world term | `simulated(host)` |
| twin (PIL) | `target(<mcu>[, lockstep])` | the `retire: twin` terms CANON K12 closes on `target(<mcu>)` | firmware observables `simulated(target)` (CANON K16) |
| bench rig (HIL) | `rig(<name>)` | controller-side `bench` residuals only; the rig plant is a model, `simulated(rig)`; never closes a plant term (CANON K10) | lowest of its observables |
| bench article | `bench(<article scope>)`: the real board and the real motor | the plant `realization`: `conforms` per observable in `O`; closes `retire: bench(<article scope>)` terms (dead-time distortion, chopper edge, noise floor) | `measured` |

`identify` runs fed by article bench captures produce `#fit=n+1` with `spent` and `covered_box`; a narrowing applies only inside `covered_box`, and a fit from fewer than `min_serials` serials narrows nothing (CANON K17).

The bring-up plan derives one fit capture step per distinct capture name `<c>` of a `retire: identify(<c>)` on a term of a board plant or sense chain (`csa_step`, `zero_current`, `thermal_run`, `bus_step` on the [7.19](7_19_complete_example.md) board), ordered after hand-off, naming the plant subject and `#fit` it feeds, the observables of `O` it records, the region of the `valid` box it must cover, and the effective `min_serials`; and one bench step per article scope named by a `retire: bench(<scope>)` (`dyno_article`, `gate_timing`, `fault_inject`), listing the terms it closes. A term whose capture set has no step cannot exist: the steps are derived from the terms, never authored.

**Module evidence (v0.5).** A bench entry records `module_keys: {<instance path>: sha256}`, the hash of each instantiated module's elaborated sub-netlist with the classes of its boundary nets. A `retire: bench(<scope>)` or `identify(<c>)` term whose read set lies inside one module instance may be closed on board B by an entry from board A with an equal module key when board B writes `evidence_from cuprite:<A>@<rev>.<instance> for [<term>, ..] because "..";`. The transferred grade is capped at `estimated` (the boundary differs), the row prints `transferred(module)`, and it is not a waiver.

Up: [cuprite index](README.md) | Prev: [7.14 PCB intent and layout check](7_14_pcb_intent_layout.md) | Next: [7.16 Views](7_16_views.md)
