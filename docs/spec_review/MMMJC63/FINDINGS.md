# FINDINGS -- r4 design review, verified and applied (ticket MMMJC63)
Status: current

Up: [ROWS.md](ROWS.md). The review (toolchain models and test plan v0, written before any test) was read
against main at 81196ee. Each finding was checked against the text before anything was changed. "Verified"
means the cited text said what the review says. No code was written. Nothing was built or measured; no fence
of quartzite 29.5.7 was parsed by a tool.

| Finding | Verified | Done | Where |
|---|---|---|---|
| A1 no thin vertical path; first integration is the largest input | yes: the first plan's S6 was the first run across `LIR@1`, `Obj@1` and the image | plan rewritten: slice 1 is hand-written `LIR@1` to a verified image (skeleton, then Blinky by hand), 35 rows; `esc` is slice 2 | `docs/notes/test_plan_v0.md`; quartzite 29.1 build order (N14-Q233) |
| A2 models and plan one revision behind 29.5 | yes for the models and the plan (LV10, LI4, OB6, AN5). Not for 14.3 T23, which already said LV13 on main; 14.4 said "LV1 to LV9, LV11 to LV13" | models carry LV1 to LV15, LI1 to LI7, OB1 to OB7, LK1 to LK8, AN1 to AN6; selectors added and renamed (see the plan) | `design/toolchain.grmb`, `design/requirements.grmb`, `design/usecases/quartzite.grmb` |
| A3 no corpus home, no file forms, records without encoding | yes | 29.5.7: grammar, canonical layout, trace text, canonical JSON, `regions.toml`, `case.toml`, case directories, `vectors.tsv` | N14-Q230, N14-Q232, N14-L407 |
| A4 IC-LIR, IC-OBJ, IC-SOLVE have no signatures | yes | Rust blocks: IC-LIR and IC-OBJ in lithos 14.4, IC-SOLVE in lithos 4.10 (a kernel contract prints there) | N14-L405, N14-L406 |
| A5.1 annotation has `ranges[]` and `context`, `Obj@1` has neither | yes | `Obj@1` gains `unit`, `context`; `ranges[]` dropped in v0; AN5 reworded | N14-Q232 |
| A5.2 startup has no symbol for layout facts | yes: LV13 admitted items, functions and 41.10a symbols only | `__lk.<region>.<kind>.{lo,hi,load}`, `__lk.stack.{lo,hi}`; LK8, LV14; LI1 extents | N14-Q231 |
| A5.3 block copy is a helper of a later stage | yes | init loops inline in the startup unit, `bound .. extent` rows | N14-Q231 |
| A5.4 LI7 needs soft float at the first stage | yes | floats refused until S3; integer corpus for S1, S2 | N14-Q233 |
| A5.5 MC1 not exhaustive-feasible | yes | exhaustive to 2^24, else boundaries plus 2^20 sampled tuples; sourced vectors | N14-Q233 |
| A5.6 veneer calls | no change needed, as the review says | none | -- |
| A6 the interpreter as host `sim` engine breaks the layering | yes: 10.3 puts the engine "in `lithos-sim`", which links no compiler | not decided: owner question T8 with three options and a recommendation; 29.5.6 and 10.3 point to it; `sim` is slice 3 | `docs/notes/open_questions.md` T8 |
| B1 `quartzite-mid` holds the contract and stages 3 to 6 | yes | `quartzite-lir` and `quartzite-obj` | N14-L405 |
| B2 flow graph incomplete | yes. The review's "flows back to `driver`" would break the stage-order claims, since `noflow` is transitive | sink node `out`; flows driver to link, rt, lir; `noflow` to `mc` from every stage; node `emulator`; node `lir` | `design/toolchain.grmb` |
| B3 selectors with no designed observation | yes | "no process" split into a lint row and an annotation test; `build_units` seam; emulator chosen (N14-Q234); `Q88003`, `Q88005`, out_2 moved to slice 2; `StartupSpec` | plan, IC-OBJ |
| B4 contract rows ref sections with no Rust | yes | `sd_lir`, `sd_obj`, `sd_solve` ref the new blocks; grimble contracts stay undeclared until the crates exist (a contract needs a bound item) | `design/requirements.grmb` |
| C1 smaller | yes | `attr step` split into `build` and `corpus`; counts recomputed; out_8 `cc` hash erratum (N14-L408). `sd_solve` keeps its lint selector, marked outside the first slice | models, lithos 14.5.6 |

## Not done, on purpose

- The review's MC3 "move into the slice as a gate": not done. The independent disassembler is not chosen
  (licence class unknown); slice 1 uses sourced vectors per row instead (N14-Q233), and MC3 stays a slice 4 row.
- The host `sim` node of the code model: not added. No node stands for an undecided process (T8).
- `cc_oracle` in its own crate: not done. It stays in `quartzite-emit` behind a cargo feature; the IC-OBJ
  invariants say stage 9 names no backend.

## Things a reader should doubt

- The Thumb row list of 29.5.7 and the Pade degree of `expm` are proposals from memory of common practice,
  not derived from a source.
- The port B register addresses in the skeleton are UNVERIFIED and do not matter to the case.
- `extent_align` (4 on Thumb, 1 on AVR) is a new architecture-profile fact that 16.1 does not list yet.
- LV15 (opaque mask state) was added so that a trace need not print a machine-dependent value; no stage-6
  design was checked against it.
