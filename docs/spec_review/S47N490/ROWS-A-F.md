# ROWS-A-F -- package A-F (ticket S47N490, r3 plan Wave A)
Status: current

Files edited: docs/spec/fluorite/FLUORITE_SPEC.md (0, 2.4, 3.3), FLUORITE_SPEC_part2.md (5.1, 6.1, 7.1, 8 intro, 8.0, 8.1/8.4/8.5 respell, 8.2).
Not edited: FLUORITE_SPEC_part3.md, cards, README (out of package scope; handoffs in section 6).
No gate ran; nothing was parsed. No git operation was run.
Numbers of 8.2 and 8.0 come from derivation scripts (python 3.12 + numpy; not kept in the repository, which holds no
scripts under docs/spec_review/ -- they stayed in the session scratchpad of the merge agent):
`python edits82.py listing|e1|e2|e3|e5|e6|e9|e10|e13|e15|lowheat|oldareas|oldareas2`, `python geom.py`.
Method: vertex enumeration of every band, merge hull, box-widening fixed point, cut-edge rule, radiation lower/upper
value (spec 2.4, 3.3). Check: `oldareas` reproduces the pre-edit table (tab 97.223, hs 70.680, pcb 69.709, wall 67.769,
heatsink dT 9.649..20.680, radiation 0.5204/0.5982), so the script implements the rules the old numbers were made with.

## 1. Premises checked

| Row | Premise | Verdict | Evidence |
|---|---|---|---|
| N14-F58 | 8.2 areas and board film do not fit the hematite body | CONFIRMED | hematite 15.5a: base 84 x 54 x 3 mm floor, lid 84.4 x 54.4 x 22.2 mm; outside 0.0145 m^2, inside 0.0110 m^2 (geom.py); board outline is 80 x 50 mm (cuprite 7.19:365), film 0.016..0.024 W/K, not 0.8..1.2 |
| N14-F58 | also found | NEW | old text ran `safe` with 0.3 W at `pcb`; the fixture gives drv 0.1 W + mcu 0.4 W = 0.5 W. Now 0.5 W |
| N14-F59 | hematite exports a surface area | CONFIRMED | hematite diff in this worktree: `MassProps@1.surface: {area, faces: {<datum>}}`, only `.hi` a bound (N14-H56) |
| N14-F59 | `F51409` free | CONFIRMED in fluorite files | 7.1 ends at `F51408`; CODES.md not read for collisions (Wave C) |
| N14-F61 | parallel merge is exact | CONFIRMED by script | drive corner, 2^8 unmerged vs 2^3 merged: max difference of upper enclosures 2.8e-14 K |
| N14-F62 | parity row is in section 10 | file is part3, outside this package | text for part3:30 in section 6 |
| N14-F71 | glued units in the two files | 34 tokens, all respelled | 0 left except the retirement sentence in section 0 |

## 2. Decision rows (for DECISIONS.md)

| Id | Decision | Reason | Where |
|---|---|---|---|
| N14-F58 | 8.2 is restated on the areas the hematite body has: board film `convect(area: 0.008[m^2], h: 2..3)`, inner wall film 0.010 m^2, outer wall film and radiation 0.014 m^2, wall film box 0.5K..=60K, `safe` heat 0.5 W at `pcb`. Verdicts are re-derived and not tuned: `q[0]`..`q[5]` refuted (tab 116.5degC > 100degC, `drive`), `mcu` refuted (pcb 91.5degC bound, 90.8degC witness > 85degC), `drv` and `pt.pad` proved. Two edit rows added: the old areas bound to the body (`F51409`), and a 1.5 W FET row that proves (tab 90.9degC). Every numeric edit row re-derived. | E2: 0.06/0.08 m^2 on a 0.0145 m^2 box and a 40x board film; the pass rested on them | fluorite 8.2 |
| N14-F59 | `convect` and `radiate` take `of: <m>.<part>[.<datum>]` or a list; `<m>` a `MassProps@1` import. `F51409 area_exceeds_surface` (error): (a) an edge `area.hi` above the sum of its named entries' `.hi`; (b) per system and edge kind, the sum of bound `area.hi` above the sum of the distinct named entries. The binding bounds the literal and does not raise its grade. No `of:`: legal, note `area_unbound(<edge>)`. | decision 11 of the r3 plan; no rule tied `area` to a body | fluorite 2.4 (Surface binding), 5.1, 6.1, 7.1 |
| N14-F60 | 8.0 gains three notes (interface resistance; datasheet rise validity; `assumed` still passes) and two edit rows (series interface edge: 57.1degC; rated-point box 60K..=80K: cut edge, bound 100.0degC, `unproved: bound(keep.hold)`). | newbie and vet audits: the one-edge chain reads as junction-to-air | fluorite 8.0 |
| N14-F61 | `bound: .lower` records joining the same two nodes merge into one lower edge (`g.lo` = sum) before the 2^k enumeration; `k` and `lower_edge_combos_max` count lower edges after the merge. Records keep their interior nodes, path boxes and names. `.lower` with `.upper` never merge. | decision 14; exact (hull unchanged), 8.2 drops from 256 to 8 solves per corner | fluorite 3.3 (Merge hull), 7.1 `F51407` text |
| N14-F62 | The hand-calculation parity row covers the area check: every bound `area` of 8.0..8.5 against its export, each area edit row a conformance case. Stated in the section 8 intro; the section 10 row itself is in part3 (handoff). | plan row | fluorite 8 intro; part3:30 pending |
| N14-F71 | `kdPa`, `dbar`, `ddegC` retired in fluorite per N14-L365. Difference slots: element `dp`, demand `dp` and `surge`, `valid.d_temp`. Elsewhere `delta(..)`: `subcooling(..) >= delta(5K)`, `dp(a -> b) <= delta(360kPa)`. | poll P1 | fluorite 0, 8.1, 8.2, 8.4, 8.5 |

## 3. Codes and notes

| Code | Status | Message / change |
|---|---|---|
| `F51409 area_exceeds_surface` | NEW, error, v0 | "`<edge>` claims `area` up to `<a>`, above the `<limit>` that `<surfaces>` publish (`MassProps@1.surface`, `.hi`); lower the area, name the faces it really lies on, or correct the body in hematite"; per-kind form: "the `<convect|radiate>` edges of `<system>` bound to `<surfaces>` claim `<a>` in all, above `<limit>`" |
| `F51407 lower_records_exceeded` | CHANGED text | counts distinct lower edges after the parallel merge; prints the record count as `<n>` |
| note `area_unbound(<edge>)` | NEW note slug | a `convect` or `radiate` edge with no `of:`; printed on every row reading a node of the net |
| `R20201 name_unresolved`, `R25301 kind_mismatch` | reused | `of:` naming no part or face; `of:` alias not a `MassProps@1` import |
| `C53904`, `C53905`, `H52402`, `F50401` | reused | 8.2 expected diagnostics changed (section 5) |

## 4. Registry rows and retired spellings

- keywords.tsv: `of` (named argument of fluorite `convect`, `radiate`; sense "surface binding"); grammar nonterminals `surface_ref`, `surface_path`.
- GLOSSARY: "surface binding"; "parallel merge (thermal)".
- 3.A: `360kdPa` -> `360kPa`, `10dbar` -> `10bar`, `5ddegC` -> `5K` in a difference slot; `delta(..)` in a claim (rows already listed by A-L; no new row).
- Unmerged enumeration of parallel lower records is not a spelling; no 3.A row.

## 5. 8.2 results (50degC corner, degC, printed outward)

| State | tab | hs | pcb | wall | widened |
|---|---|---|---|---|---|
| drive | 116.5 | 89.9 | 91.5 | 89.5 | pcb__air, air__wall |
| brake | 116.2 | 89.7 | 91.0 | 89.3 | same |
| coast | 58.3 | 57.8 | 58.6 | 57.7 | + hs__temp_amb |
| safe | 54.8 | 54.8 | 55.8 | 54.8 | + hs__temp_amb |

Radiation 0.0910 / 0.1156 W/K (50degC), 0.0437 lower at -20degC. Witness with radiation at its upper value: tab 114.3, pcb 88.4.
Edit rows whose result changed kind: datasheet Rth edge (was unproved bound, now refuted FETs + proved mcu, dT 20.92 K inside the 20 K edge);
delete `pcb_to_wall` (was unproved bound 85.7, now `F50401` on both cut edges); delete `radiate` (was `F50401` + `F51405`, now bounds only,
`drv` and `pt.pad` unproved); 5 W row (was refuted 143.5, now `F50401` on `wall__temp_amb`); lateral edge and `rest` rows (were proved, now refuted).

## 6. Open points and handoffs

- OWNER/B-F: fluorite part3 line 6 says a feature ships only when an example closes every claim. 8.2 as corrected is refuted for seven rows; only the 1.5 W edit row closes. Either cuprite 7.19 lowers the FET row or hematite 15.5a grows the wall. Not decided here (plan decision 11: refuted verdicts stay).
- Cross-file text now stale (not in this package): cuprite 7_19:441 ("97.3 degC <= 100 degC", twice); lithos 4_6:122 and 13_9:20, :42 (rows "proved by" esc_cooling); hematite 15.5a `part_temp pad .. proved_by fluorite:esc_cooling` still holds (pad proved). fluorite cards/CARDS.md and part3 still carry `kdPa`, `dbar`, `ddegC` (C-3, B-F).
- part3:30 (N14-F62), text to apply: "| hand calculations (section 8) | every printed number and every edit-row result of 8.0 to 8.5; every `convect` and `radiate` `area` that has an `of:` against the `MassProps@1.surface` entry it names, and each `F51409 area_exceeds_surface` edit row | the kernel enclosure contains the hand value and is no wider than the printed outward rounding plus one ulp of the profile; the area check refuses exactly the listed rows |". part3:198 (R7) still true. part3:34 already names vertex enumeration.
- Hematite (A-H): 15.5a does not print `surface` values. 8.2 states fixture values `base.surface.area.hi` 0.0128 m^2 (primitives at upper sizes, ISO 2768-m assumed for untoleranced sizes: 12728 mm^2) and `lid.surface.area` 0.0205 m^2 (producer; open-box estimate 20462 mm^2). 15.5a should print the same or 8.2 follows it. The import path `use hematite:esc_sink.mass_props as m;` and the reading `m.<part>` are assumed; hematite must confirm the subject id of a per-part `MassProps@1`.
- Witness and radiation: 3.1 calls a written-band corner exact, but the radiation lower value is a linearisation, not an exact input. Every refutation claimed in 8.2 was checked to hold with the radiation edge at its upper value too. 3.1 should say which value a witness corner takes (proposed: the upper value). Not changed here.
- Heatsink band 0.30..0.50 W/K for a 28 x 28 x 25 mm envelope is optimistic by about 3x against catalogue parts of that size. Left as the fixture's datasheet figure (not in E2); a realistic band makes every FET row worse.
- Per-part form of check (b) was not written: the sum is per system and kind, so two edges can still over-claim one part while another part has slack. Tightening needs a rule for lists; left for B-F.
- `[policy]`-free: no policy key was added. `area_unbound` is a note; a release policy that refuses it is an owner question (O10 class).
- B-F: `of:` and `surface_ref` enter the 5.1 delta grammar; 5.2 keyword table has no `of` row yet; the `states: [x: { ta: mode }]` form in 8.2 is unchanged (N14-F67).
