# A26. `T50805 lowering_field_missing`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A26. `T50805 lowering_field_missing``.

- Bug class: A backend run with an incomplete lowering manifest.
- Evidence: (no mined commit; rule from 6.9, Backend semantic profile).
- Naive galena (`refuse/src/main.gln`):
```galena
// refuse/carries/foc_current_verilator_manifest.json: LoweringManifest@1 { profile: verilator, states: 2, delays: ignored }   (x_initial, comb_eval, engine_hash absent)
```
- Expected: `T50805 lowering_field_missing`, layer galena run manifest (`LoweringManifest@1`), emitter `galena`, at `src/main.gln:1:56`.
- Correct galena (`accept/src/main.gln`):
```galena
// LoweringManifest@1 { profile: verilator, states: 2, x_assign, x_initial: random(seed), delays: ignored, specify: ignored, comb_eval: synthesis, engine_hash }
```
- Why better: A result whose semantics are not recorded cannot be compared or re-run; the manifest makes the backend's assumptions part of the evidence.
