# fluorite conformance corpus: defects

Status: current

Gaps found while transcribing [fluorite cards](../../docs/spec/fluorite/cards/CARDS.md) into this directory (layout: [lithos 11.11](../../docs/spec/lithos/11_testing/11_11_conformance_suite.md)). Nothing was run: no compiler exists yet. Nothing below was filled by guessing.

## Manifest

RESOLVED by N14-L175 (lithos 11.11 Case manifest): the runner writes the case manifest and merges the keys a printed `lithos.toml` writes, so the two-line manifests below are compatible with it (ticket CB4ZWRM). Was: the cards print no `lithos.toml`. Each runnable case carries the two-line form the cuprite cards use (`edition = "0.1"`, `[<product>] version`). It lacks the `[workspace]`, `[toolchain]` and `[policy]` keys that [10.2](../../docs/spec/lithos/10_tools/10_2_magnetite.md) requires (`M00125 manifest_incomplete`), so either the runner supplies them or every case needs them added. No case has a `lithos.lock`.

## Std fixture has no stated workspace layout (38 cases name `std` rows)

The `std@fixture` rows are written once to `_fixtures/std_fixture/std_fixture.toml`. 11.11 says to copy fixtures into each case, but no path or package form is given, so they were not copied. The cards also leave the other `std` rows the sources name to the toolchain.

- `F10001_construct_outside_tier`
- `F50201_flow_reference_missing`
- `F50202_gauge_reference_missing`
- `F50203_datum_element_missing`
- `F50204_chain_open`
- `F50205_elevation_not_closed`
- `F50206_path_ambiguous`
- `F50207_high_point_unvented`
- `F50301_regime_undecided`
- `F50302_flow_reversal_undeclared`
- `F50303_phase_kind_mismatch`
- `F50304_mach_exceeds_incompressible`
- `F50501_pump_curve_nominal`
- `F50502_shaft_port_unbound`
- `F50601_op_point_not_unique`
- `F50602_no_steady_state`
- `F50603_event_unbounded`
- `F50604_event_from_two_phase`
- `F50605_trace_discretisation_unconverged`
- `F50606_share_unowned`
- `F50608_speed_sync_unproved`
- `F50801_medium_without_mixer`
- `F50901_moist_air_pressure_missing`
- `F50902_barometric_pressure_missing`
- `F51001_table_without_bound`
- `F51002_property_error`
- `F51201_theta_ja_unwaived`
- `F51301_fouling_missing`
- `F51402_heat_direction`
- `F52001_demand_counterexample`
- `F52003_demand_restated`
- `F52004_heat_unrejected`
- `F52009_rule_counterexample`
- `F52010_row_unproved`
- `F52101_demand_uninspectable`
- `F52301_dynamics_inputs_missing`
- `F52501_required_field_missing`
- `F52502_field_unsourced`

## Loader behaviour the runner must supply

The cards' case format gives `carries.toml` loader defaults (`board_heat`, `rows`, `property_envelope_<medium>` derived by the pinned `feldspar-media`). They are not materialized in the files.

## Not transcribed

- `F50607 speed_sync_refuted`: held by the quartzite suite (no stanza).
- `R26326 fit_escapes_envelope` (fluorite variant): its path is `conformance/lithos/`.
- `C53904_thermal_intent_refuted` was transcribed from the cuprite cards, which hold it.

## Weak checks

`message_contains` values are mostly the filled-in placeholders of the CODES.md templates, so they could not be checked against CODES.md; only literal template text is checkable before a compiler exists. `at` positions were checked to fall inside the named file.

## After ticket CD8T17G

- N14-F53 adds the `F50602 no_steady_state` reason `hold_chained`; the spec names a corpus stanza
  for it but gives no sources, so `F50602_no_steady_state__hold_chained` is not written.
