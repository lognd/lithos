# ROWS-B-F -- package B-F (ticket DAGZFH1, r3 plan Wave B)
Status: current

Files edited: docs/spec/fluorite/FLUORITE_SPEC.md (0, 1.2, 2.1, 2.2, 2.4, 2.5, 2.7, 2.9, 2.10, 3.1-3.4),
FLUORITE_SPEC_part2.md (5.1, 5.2, 6.1-6.3, 7.1, 7.2, 8 intro, 8.0, new 8.0b, 8.1, 8.2, new 8.2b, 8.3, 8.4, 8.5),
FLUORITE_SPEC_part3.md (9, 10, 12 rows F-D117..F-D128, 13 row R16, appendix B), README.md.
Not edited: cards/CARDS.md (C-3), conformance/, registries, any file outside fluorite/.
No gate ran; nothing was parsed. No git operation was run.
Arithmetic: scripts in the session scratchpad, not in the repository (python 3 + numpy):
`bf/solve82.py` and `bf/edits82.py` (the A-F solver, copied unchanged; `edits82.py listing` reproduces the 8.2 table,
`e1r` the resistance edit row), `bf/fan82.py listing|wit|fet3|pad15 1.0 1.5` (8.2b), `bf/loop80b.py` (8.0b).

## 1. Premises checked

| Row | Premise | Verdict | Evidence |
|---|---|---|---|
| N14-F63 | the local productions differ from lithos 3 by staleness | CONFIRMED for `use`, `source`, `carry`, value forms; RESTRICTION for the evaluation `at` | 3.1 and F-D91 restrict `at wc`/`at rss` to `dp` and `power` rows; no decision row restricts the other three |
| N14-F64 | a `rule` is a scoped `require` | CONFIRMED | lithos 3.7:374 says so; lithos 3.6:82 `require name: expr ..` is the shape |
| N14-F65 | fluorite writes the suffix word as a statement | CONFIRMED | old 5.1 `thermal_decl := .. (assumed_call ";")*`; lithos 3.6:88 `assume(slug, <one named arg>, because:, expires:)` fits `nodes:` |
| N14-F66 | a `source` after `}` and `..x` parse in a typed-noun body | CONFIRMED in the shared EBNF (`suffix := .. "source" locator`, `entry := .. spread ..`); the per-noun admission is B-L1's N14-L347 | grammar.ebnf.md:61, :80, :85 |
| N14-F67 | 2.7: does any `cases` map need more than one key per state? | NO | 2.7 gave three sources that "must agree", one mode per state and alias; a `cases` clause is a function state -> mode, which is one key per state. Two aliases already needed the key form |
| N14-F68 | fluorite reads `[policy]` only | CONFIRMED | 2.10 "fluorite has no source `policy` block"; `policy.fluorite.affinity_ratio` was workspace-only |
| N14-F69 | `accuracy:` vs hematite `u:`; `measures:` enum vs path | fluorite already writes `accuracy:`; hematite `Instrument` is v0.5 with no field list in HEMATITE_SPEC.md (line 108) | `measures:` made derivable from the `std.meters` `kind` row instead of respelled |
| N14-F70 | `[K/W]` is refused in `g` | CONFIRMED | 2.4 table, 8.0 edit row 1 |
| N14-F73 | `airflow` box on `g` | section 9 already listed "the `airflow` hypothesis on `convect`/`g`"; the 5.1 grammar admitted it on `convect` only | part3 section 9, v0.5 column |
| N14-F72 | cuprite still writes `temp_assumed` in this worktree | TRUE at edit time (B-C in flight) | fluorite follows plan R2 / N14-C115 by contract (plan section 3) |
| 8.2 | refuted as A-F left it | CONFIRMED by rerun | `edits82.py listing`: tab 116.432, hs 89.889, pcb 91.439, wall 89.499 |

## 2. Decision rows (for DECISIONS.md)

| Id | Decision | Reason | Where |
|---|---|---|---|
| N14-F63 | Fluorite 5.1 is a delta over the shared grammar plus one restriction table (9 rows). 57 productions become 43; `use_decl`, `subject_ref`, `source_str`, `carry_decl`, `value`, `record`, `list`, `call`, `arg`, `enum_word`, `drift_call`, `assumed_call`, `nodes_arg`, `rule_decl`, `cases_clause`, `unmodelled` and the per-key `element_field` alternatives are gone. A shared form not in the table is admitted whole (the `{x, Y}` use list, `#fit=` pins, locator calls, the `assumed` import mark). | plan decision 3; compact_shared 4.1 | fluorite 5.1 |
| N14-F64 | The flownet limit row is `require <name>: <claim>;`. Head `rule` retired. No `at`, `proved_by`, `proves`, `given`, `over`, `evidence` on it in v0. `F52009 rule_counterexample` keeps number and slug; its message says "`require` row". | plan decision 5 | fluorite 2.1, 3.1, 3.2, 5.1, 5.2, 6.3, 7.1 |
| N14-F65 | The net waiver is the statement `assume(thermally_isolated, nodes: [..], because:, expires:);`. `assumed(..)` is a suffix only (sink row, fouling value, `g`/`r` edge argument). | lithos 3.6 | fluorite 2.4, 2.9, 5.1, 7.1, 8.2 |
| N14-F66 | (a) A `source` after the `}` of a record or element covers every field inside with none of its own; inner wins. (b) An element body may open with `..<element>`: same kind, same system, either order, the source not itself a spread; later fields replace; `shaft`, `fit_gen` and state overrides are not copied; two subjects and two leaf sets remain. 8.1: 47 `source` clauses -> 26, listing 5830 -> 4791 characters. | plan R8; compact_shared 2.3 | fluorite 2.1, 2.2, 5.1, 8.0b, 8.1, 8.4 |
| N14-F67 | A state binds its board mode with `case: <alias>.<mode>` or a list, one entry per alias. The `cases { <mode>: <state> }` clause and the `<alias>: <mode>` state key are retired. `F52007 demand_axis_mismatch` now means: mode not a `heat` key, or one alias bound twice. `R26101 case_space_unmapped` unchanged in meaning. | plan R3 | fluorite 2.7, 3.1, 3.4, 5.1, 7.1, 7.2, 8.0-8.4 |
| N14-F68 | File-level `policy { waivers, min_grade, affinity_ratio }` before `system`. It bounds the one system of the file, tightens and never loosens `[policy]`. `affinity_ratio` is read from the file block first, then `policy.fluorite.affinity_ratio`. | plan R9; vet F18 | fluorite 2.1, 2.7, 2.9, 2.10, 5.1, 8.0b, 8.1, 8.5 |
| N14-F69 | `accuracy:` is the family uncertainty key. `Meter` `measures:` is written only where the `std.meters` `kind` row admits more than one quantity; a word the row does not admit is `R25301 kind_mismatch`. | plan decision 5; compact_shared 2.9 | fluorite 2.2, 8.1 |
| N14-F70 | Edge `r(<band [K/W]> source ".." [, valid ..])` = `g(1/R.hi..=1/R.lo)`, inverted by the kernel with outward rounding. `[K/W]` in `g` or `[W/K]` in `r` is `R25301 kind_mismatch` with the other spelling as fix-it. 8.0 is written with `r`. | plan decision 13; newbie B2 | fluorite 0, 2.4, 3.3, 5.1, 5.2, 8.0, 8.0b, 8.2, 8.2b |
| N14-F72 (new) | Cuprite's part-temperature row is read as `part_temp` (`use cuprite:<board>@<rev>.part_temp as ta;`); proof id keyword set is `part_temp | drive_limit`; a cuprite part and a hematite part of one name take the existing owner-prefix rule. The board's ambient band is its `boundary.temp_amb`; the carry field stays `bounds.ambient`. | plan R2, N14-C115, N14-C117 | fluorite 1.2, 3.1, 3.4, 6.1-6.3, 7.1, 7.2, 8.x, README |
| N14-F73 (new) | A `g` or `r` edge may take `valid: { airflow: boundary.<axis> }` (was `convect` only). | datasheets give heatsink resistance against air speed; section 9 already named it | fluorite 2.4, 5.1 (`edge_box`), 8.2b |
| N14-F74 (new) | 8.2 is the negative case (refuted, unchanged numbers). 8.2b is the same system `esc_cooling` with `airflow_fins: 2[m/s]..=4[m/s]` and `hs -> r(1.0[K/W]..=1.5[K/W] .., valid: { airflow: boundary.airflow_fins })`: every row proved (`tab` 97.4degC <= 100, `pcb` 72.7degC <= 85). Section 9 criterion and README name 8.2b as the closing example. | plan section 12; A-F open point 1 | fluorite 8.2, 8.2b, 8.3, 9, README |
| N14-F75 (new) | No `delta(..)` in fluorite: `require sub: subcooling(plate.out) >= 5K;`, `dp(a -> b) <= 360kPa`. Amends N14-F71. | owner correction relayed during the package | fluorite 0, 8.1 |
| N14-M236 | 8.0b: standalone loop (tank, workspace pump row `aq.pumps."d5_12v"`, water block, radiator), with `lithos.toml`, package manifest, row file, hand numbers and 8 edit rows. Appendix B lines for UA, NPSH, gauge vs absolute rewritten for a newcomer. | newbie C1, C2 | fluorite 8.0b, appendix B |

## 3. Codes

| Code | Status | Change |
|---|---|---|
| `F52007 demand_axis_mismatch` | CHANGED text | "state `<s>` writes `case: <alias>.<m>`, and `<m>` is not a `heat` key of `<alias>` (its modes are `<list>`)"; or "state `<s>` binds `<alias>` twice (`<m1>`, `<m2>`); a state runs one mode of a board". The "state not in `boundary.states`" mode is gone with the clause |
| `F52009 rule_counterexample` | CHANGED text | "`require` row `<r>` fails at ..". Slug keeps `rule`. Candidate for the plan decision 1 fold into `F52001 demand_counterexample` (C-2); not folded here |
| `F52003 demand_restated` | CHANGED text | "`require` row `<r>` restates demand row `<row>`" |
| `F51408 coupling_undeclared` | CHANGED text | fix-it writes `assume(thermally_isolated, nodes: [..], ..);` |
| `F51102 limit_restated` | CHANGED text | "imported `part_temp` row" |
| `F51201`, `F51403` | CHANGED text | name `r(..)` beside `g(..)` |
| `R26101 case_space_unmapped` | fluorite fill changed | "give the state a `case: <alias>.<mode>` key" |
| `R26347`, `R26348` | cited | assumed import mark on `use std.media.water assumed;` |
| waiver ceiling refusal for a file `policy` | NOT ALLOCATED | fluorite cites "the kernel waiver-ceiling refusal (lithos 4.6, 10.2)"; B-L2 N14-L356 names the code |
| no new F code | | `r`, spread, `case:`, `policy` reuse `R25301`, `R20201`, `R10201`, `F52502`, `F52007` |

## 4. Registry rows and retired spellings (for C-1, C-2)

- keywords.tsv, fluorite: add `r` (edge call), `case` (state key; kernel word), `policy` (file block; kernel), `require` (flownet row; kernel), `assume` (net statement; kernel), `edge_box` is a nonterminal only. Remove fluorite rows `rule`, `cases`. `measures` stays (now optional).
- 3.A rows: fluorite `rule <n>: <e>;` -> `require <n>: <e>;`; `cool: <a> cases { m: s } ..` -> `case: <a>.<m>` on state `s`; state key `<alias>: <mode>` -> `case: <alias>.<mode>`; statement `assumed(thermally_isolated, ..);` -> `assume(thermally_isolated, ..);`; `use cuprite:<b>.temp_assumed` -> `.part_temp`; `delta(<q>)` -> `<q>`.
- 3.A homonym table: the `rule` row loses its fluorite half.
- GLOSSARY: "sourced resistance edge (`r`)", "twin element (spread)", "file policy (fluorite)".
- CANON: K61 text names `temp_assumed`; K1 proof-id keyword list (C-1 with N14-C115).

## 5. Numbers added (all inputs illustrative; assumed values named)

8.2b, `temp_amb` 50degC, degC, printed outward (`fan82.py listing 1.0 1.5`):

| State | tab | hs | pcb | wall | widened |
|---|---|---|---|---|---|
| drive | 97.4 | 70.9 | 72.7 | 70.8 | pcb__air, air__wall |
| brake | 97.3 | 70.7 | 72.4 | 70.7 | same |
| coast | 51.6 | 51.1 | 52.2 | 51.2 | same |
| safe | 50.7 | 50.7 | 51.9 | 50.9 | + wall__temp_amb |

At -20degC: tab at most 28.7, outer film dT at most 22.1 K. Radiation 0.0910 / 0.1062 W/K. Edit rows: `r(1.4..1.8)` tab 100.9 (witness 100.3); 3 W FET rows tab 106.6 (106.0); 15.5 pad grade tab 103.1 (102.6).
Assumed in 8.2b: the forced-air band 1.0..1.5 K/W and the 2..4 m/s axis (chosen to close with 2.6 K margin; no catalogue part read); that the fan runs in every state; everything A-F assumed in 8.2 (areas, hematite `surface` values, path bands, the `mass_props` import path).

8.0b (`loop80b.py`): flow 0.1324..0.2079 L/s (printed 0.13..0.21); `C.lo` 548.9 W/K; radiator `UA_eff.lo` 24.95, `G_rej.lo` 19.99 W/K; `T_in.hi` 33.40 (33.5); wall 34.90; chip 44.90 (45.0) <= 60; NPSH 9.62 - 0.8 = 8.82 m; p <= 131.8 kPa. 120 W edit: chip 64.50 (64.6).
Assumed in 8.0b: every element figure; water `rho` 992..1000, `cp.lo` 4178, `p_sat` 7.4 kPa (the 8.1 fixture values); the row-file shape `pkgs/aq/pumps.toml` (taken from conformance/fluorite/_fixtures/std_fixture/std_fixture.toml; lithos 10.2 prints no row-file format); that `use aq.pumps assumed;` binds the table so `derived pumps.band(..)` reads through it; that the `hold` row prints `proved` and the `flow` and `npsh` rows `proved(bound)`.
8.0 with `r`: 40 + 5 * 2.4 = 52.0; the print stays 52.1degC because the inverted conductance is rounded down (stated in the text).

## 6. Refused or not done

- `F52009` not folded into `F52001` (plan decision 1 is Wave C).
- Report print form `proved grade=assumed` (plan P5, N14-L370) not applied: about 40 print sites in fluorite keep `proved [assumed: authored]` until lithos 4.6 fixes the form.
- The `unproved:` reason list of 2.9 stays local; the shared table (N14-L357) did not exist at edit time.
- `at <grade>` on a flownet `require` (a per-row minimum) not admitted: owner item O8 (per-check `min_grade`).
- Historical decision rows F-D1..F-D116 keep their wording (`temp_assumed`, `cases`, `rule`); F-D117..F-D128 amend them.
- cards/CARDS.md still carries `kdPa`, `ddegC`, `dbar` (159), `temp_assumed` (79), `rule`, `cases`: C-3.

## 7. Open points and handoffs

- B-C / C-1: fluorite now imports `cuprite:<board>@<rev>.part_temp`. If cuprite keeps the carry name `temp_assumed`, N14-F72 reverts by one replace. `bounds.theta_jp` is still carried as a conductance; 8.1 notes cuprite may write K/W (N14-C130).
- B-L2: name the refusal for a file `policy` above `[policy]` and for a waiver count above a file ceiling; say how a per-file ceiling composes with the workspace total.
- B-L1: `require <name>: <claim>` inside a product block scoped to that block's nodes; plain difference literals in claims (`subcooling(..) >= 5K`) must type by the other operand; `case:` as a record key beside the `case` clause.
- Hole, lithos 3.6 assumed-import mark: a row read by a full path with no `use` (`derived std.pumps.band(..)`, a fitting word, the default Colebrook row, `valves.constants`) has no line to carry `assumed`. 8.1 marks `water` only, and five of its six `.assumed` rows are unmarked at the use site. Options: require `use std.pumps assumed;` for any package table read, or accept the file `policy { waivers: 6 }` as the visible count. Not decided.
- Cross-file text stale after this package: lithos 3.7 fluorite program (old `rule`, `cases`, `kdPa`, per-field sources), lithos 4_6:122 and 13_9 (8.2 "proved": true again for the shipped file 8.2b, but cuprite 7_19:441 "97.3 degC" should read 97.4 and cite the fan), hematite 15.5a `proved_by fluorite:esc_cooling` (holds for 8.2b), conformance `_examples/valid/FLUORITE_SPEC_part2_L*.flu` (line-keyed extracts; the listings moved and changed).
- The fan is a hypothesis: nothing proves it runs (risk R16). A quartzite obligation on the axis (tach, stall) would be a new `Obligation@1` kind; owner scope.
- 8.2b resistance 1.0..1.5 K/W for a 28 x 28 x 25 mm envelope is optimistic against catalogue parts, as A-F noted for the natural figure; a real part needs a larger fin stack and a hematite revision.
- Spread: no form removes a copied optional field; the rule "copy from the element with fewer fields" covers 8.1. A removal word was considered and left out.
