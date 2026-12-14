# ROWS-B-H -- package B-H (hematite), ticket DAGZFH1, r3 plan Wave B
Status: current

Files edited: docs/spec/hematite/HEMATITE_SPEC.md, HEMATITE_SPEC_part2.md, HEMATITE_SPEC_part3.md (16.1, 16.2, 18 row 9
only), README.md. Built on Wave A (A-H: lug load resolution, `use .. assumed`, `MassProps@1.surface`).
Not edited (Wave C or another package): DECISIONS.md, CODES.md, GLOSSARY.md, keywords.tsv, CANON.md, 3_a, cards/CARDS.md,
conformance/, hematite part3 section 19 (decision index), every file outside hematite/.
No gate ran. Nothing was parsed: no hematite parser exists in the tree. No git or frob command was run.
Arithmetic of every number added or changed was recomputed (python, section 6).

## 1. Premises checked before editing

| Row | Premise | Verdict | Evidence |
|---|---|---|---|
| N14-H57 | 13.1 restates shared productions, with two drifts (`require_row` has no `proved_by`; `policy_decl` wants `waivers` first) | CONFIRMED; first drift is a real restriction, second a stale copy | 2.4 and lithos N14-L98: a check row is closed by its kind's closing step only, so `proved_by` on it has no meaning. No decision row requires `waivers` first |
| N14-H58 | `heat_path` is a list with `from`/`to`; `a -> b -> c` is the shared edge spelling | CONFIRMED | 13.1 old `heat_path_decl`; lithos 3.3. A mate name is a bare ident and a datum is always qualified (2.2), so end datums fit as first/last node with no keyword |
| N14-H50 hole | `.. over <band>` missing from 13.1 | CONFIRMED | 5.7 had it, 13.1 did not; 4.8 also said "have no `over`". Both fixed |
| N14-H59 | hematite has `valid:` (material) and `valid { }` (dynamics) | CONFIRMED | 13.1 `mat_field` vs `dynamics_decl`; 3 sites |
| N14-H60 | `part_temp` is a bare head; clause order in the contract is ref, source, proved_by, at | CONFIRMED | ROWS-B-L1 N14-L346. `proved_by` and `source` are outside `expr_hash` (11.5), so the hematite row hash does not change |
| N14-H61 | `u:` on `Instrument` | CONFIRMED | 2 uses, v0.5 construct |
| N14-H62 | policy lives inside `assembly` | CONFIRMED | 8 example fences; all files hold one assembly |
| N14-H63 | 2.3 lists five grades against eight | CONFIRMED stale copy, no restriction | no decision restricts; hematite has leaf class `measured` (2.4), which the five-name list could not express |
| N14-H64 | twelve near-identical contact records in 15.5a | CONFIRMED | 12 in 15.5a, 6 in 15.5 (byte-identical within each group) |
| N14-H65 | `basis` required on `cte`/`density` overrides | CONFIRMED | 12.1 "every override carries `basis` and `source`"; 15 example lines |
| N14-H66 | unsupported GD&T keys are `R10201 syntax_unexpected` | CONFIRMED | 4.6 Coverage |
| N14-H67 | pad face written `.dry(h_contact = 1 / r_contact)` | CONFIRMED | 15.5a, inverse taken by hand in a `source` string |
| N14-H68 | "1.6" lists onboarding costs | hematite has no 1.6; the section is lithos 1.6 (B-L2 file) | written in hematite 12.2 and README; handoff below |
| N14-H70 | a stack with no `over` is evaluated over `temp_op` silently | CONFIRMED | old 4.5 bullet 5; 15.4 and 15.5 derivations include the term |
| N14-H71 | `paths: []` | CONFIRMED | 5.2, 15.0 |
| N14-M235 | 15.0 workspace is not reproducible from the text | CONFIRMED | no `[dependencies]`, no member, no paths; fixture packages are listed in CARDS.md head and exist nowhere as directories |
| plan 12 | hematite 15.5a cites fluorite 8.2 as proving 15 W | STALE after A-F | old text: "tabs at 103.0degC", "proves the rows with 2.7 K of margin"; fluorite 8.2 now refutes (116.5degC). Fixed |
| N14-L365 | `ddegC` retired | CONFIRMED (lithos 3.4:25) | hematite had 2 definitions and 12 prose uses. Respelled |

## 2. Decision rows (for DECISIONS.md)

| Id | Decision | Reason | Where |
|---|---|---|---|
| N14-H57 | Grammar 13.1 is a delta over the shared grammar, in the cuprite 7.3a style, with a restriction table (7 rows: `use`, check `require`, exported `require`, `at`, distribution, `policy`, `valid`). Removed local productions: `use_line`, `locator`, `dist_word`, `at_grade`, `carry_decl`, `unmodelled_decl`, `correlated_decl`, `policy_decl`. The `..x` spread is unrestricted (lithos 3.6). | compact_shared 4.1; a restated copy drifts | 13.1 |
| N14-H58 | `heat_path h = [<datum> ->] <node> -> <node> .. [-> <datum>] [over <band>];`. A node is a mate or `conduct(..)`; an end datum is a qualified name, first or last only (elsewhere `R10201 syntax_unexpected`). The list form with `from`/`to` is retired. An end datum beside a mate must be that mate's free datum (`H52003 stack_path_absent`). Closes the N14-H50 hole: `over <band>` is in 13.1 and 4.8 agrees. | one edge spelling (lithos 3.3); `from` loses a job | 2.1, 5.7, 4.8, 13.1, 13.2, 14.1 `H52014`, 15.1, 15.5, 15.5a |
| N14-H59 | `dynamics` writes `valid: { .. };` (the record key of `material`). No `valid { }` block. | N14-L348 | 2.1, 11.6, 13.1, 15.6 |
| N14-H60 | `require part_temp <part>: <lo>..=<hi> source ".." proved_by fluorite:<system> [at <grade>];`. `part_temp` is a std row kind, not a hematite head. A hematite row is a band on the whole part and takes no `ref`. Id, text and `expr_hash` unchanged. `part_temp.<part>` stays the band reference. | R1, R2, N14-L346 | 2.1, 11.5, 13.1, 13.2, 15.5a |
| N14-H61 | `Instrument { accuracy: <quantity> }` replaces `u:`: the expanded uncertainty of one reading, in the unit of the measured quantity; widens each side of a measured band. | plan decision 5; `u` reads as galena `u<w>` | 2.1, 2.4, 10.3, 13.1, 13.2 |
| N14-H62 | `policy { .. }` is file level, once, before the first `material`, `part` or `assembly`; any `[policy]` key, any order. The budget is the file's; the report prints the count per assembly. The placement inside `assembly` is retired. | R9, N14-L356 | 2.1, 12.2, 13.1, 15.0..15.6 (8 fences) |
| N14-H63 | 2.3 cites the grade chain of lithos 3.6 and restates nothing. No hematite restriction exists. A hematite row can carry `sketch`, `allocated`, `assumed`, `estimated`, `measured`, `proved`; `unspecified` and `contract` need constructs hematite lacks. | compact_shared 4.3 | 2.3 |
| N14-H64 | Named contact record: `contact <name> = { .. } [source ".."];` at assembly scope; read by `contact: <name>` or `contact: { ..<name>, <overrides> }`. May be incomplete; completeness is judged per mate after the spread. Text reuse, not identity: each mate keeps its own contact, characteristic rows and `joint` subject. A `source` after `}` covers every field with none of its own. | vet F7; 18 records become 3 | 2.1, 2.2, 5.3, 13.1, 13.2, 15.5, 15.5a |
| N14-H65 | `basis` is required on strength fields only (six strengths, `fatigue_curve`). On a physical property it is optional, recorded, read by no rule. `typ` on any property read by a row stays `H50301 allowable_without_basis`. | plan decision 19; vet F19, newbie A7 | 12.1, 13.1, 15.x (15 override lines) |
| N14-H66 | Nine zone keys parse on a datum: `straightness`, `circularity`, `cylindricity`, `parallelism`, `angularity`, `profile_line`, `profile_surface`, `circular_runout`, `total_runout`, form `<key>: <zone> [rfs\|mmc\|lmc] [in <drf>]`. No v0 semantics: the zone is a characteristic row marked `not modelled`, and every `stack`, `fit`, `clearance`, `cutout`, `floating_fastener`, `fixed_fastener` row that reads the datum's location, orientation or form is `unproved: zone_unsupported(<key>)`. Size-only, `mass` and strength rows are not affected. Composite position, projected zones, datum targets and material-boundary modifiers stay `R10201 syntax_unexpected`. | plan decision 18; vet F11 | 4.6, 10.4, 13.1, 13.2, 14.4, 16.1, 16.2 |
| N14-H67 | Contact interface `.face(r_contact: <band [m^2*K/W]>)`: one face of a filler that is a part; term `area / r_contact`. One end must be a datum of a `Polymer` or `Elastomer` part, else `H52005 contact_incomplete` (note `face_without_filler_part`). `roughness` not required. Assembly characteristic row `<mate>.face`. | vet F20 | 5.3, 10.4, 13.1, 14.1, 15.5a |
| N14-H68 | 12.2 states the first-week cost (allowable transcription, capability rows, one `verified_against` entry per tables package) and the no-licence path: `verified_against` is never required to run `lithos check`; without it each tables package read is one counted waiver and rows grade `assumed`. | vet F14, newbie Q2 | 12.2, 15.0, README |
| N14-H70 | One `over` rule: every fit; every stack of an assembly that declares `temp_op` (CTE-sensitive or not); every CTE-sensitive stack anywhere. Else `H50701 fit_without_temperature`. No implied temperature set. | poll P6 | 1.5, 2.1, 4.5, 7.1, 14.1, 15.4, 15.5 |
| N14-H71 | `paths: none` is the placement-only mate; `paths: []` is retired. The projection kinds are listed where first used. | poll P9 | 2.1, 5.2, 13.1, 13.2, 15.0 |
| N14-H72 (new id) | `ddegC` is no hematite unit; a temperature change is `K` in a difference slot or `delta(<q>)`. Applies N14-L365. | poll P1 | 0.3, 3.1, 15.1, 15.4, 15.5, 15.5a prose |
| N14-M235 | 15.0 prints the two `lithos init` lines, the `[dependencies]` and `[policy]` lines, a table of the three packages with the rows read and their values, and both `verified_against` cases. New 15.0b: L bracket of two blocks, two through holes, one load case, one `static` check (`bearing_stress`). 3.3 gains a block placement figure and axis table. New through cut `cylinder(axis: A [, d: D])` with no length: unbounded, legal only after `-`. `+` is stated as set union, overlap counted once. | newbie Q1, Q4, A1..A5 | 3.3, 13.1, 15.0, 15.0b, README |

## 3. Codes (for CODES.md and CARDS.md)

No new code. Message or trigger changes:

| Code | Change |
|---|---|
| `H50701 fit_without_temperature` | trigger widened (N14-H70); message names the three cases |
| `H52005 contact_incomplete` | covers `.face` with no `r_contact`, the record after a spread, note `face_without_filler_part` |
| `H52014 heat_path_end_unnamed` | message names the end datum as first or last node, not `from`/`to` |
| `H52003 stack_path_absent` | also: an end datum beside a mate that is not the mate's free datum |
| `H50301 allowable_without_basis` | no longer raised for a physical property with no `basis` |
| `R10201 syntax_unexpected` | no longer raised for the nine zone keys; raised for a lengthless `cylinder` outside `-`, a datum in the middle of a heat path |
| `H52401`, `H52402` | untouched here; plan decision 1 folds them into `R26301`/`R26302` in Wave C |

New `unproved:` reasons (N14-L357 table): `zone_unsupported(<key>)` (owner hematite; next step: counted waiver
`assumed(zone_unsupported, because:, expires:)` naming the bounding `+/-`, or keep the zone on the drawing only).
`axial_capacity_incomplete` and `fastener_mass_missing` (A-H) were missing from 14.4 and are now listed there.

## 4. Registry rows

keywords.tsv (hematite): add head `contact`; value `none` (`paths:`); enum `.face`; key `accuracy` (Instrument); nine
zone keys of N14-H66. Remove head `part_temp` (now a row kind), key `u`, clause words `from`/`to` in heat-path position.
Waiver slug: `zone_unsupported`. Report note: `face_without_filler_part`. Characteristic kinds: zone rows marked
`not modelled`; assembly row `<mate>.face`.

3.A retired spellings (one conformance case each):

| Old | New | Row |
|---|---|---|
| `heat_path h = [m1, conduct(..), m2];` | `heat_path h = m1 -> conduct(..) -> m2;` | N14-H58 |
| `heat_path h = from d1 [..] to d2;` | `heat_path h = d1 -> .. -> d2;` | N14-H58 |
| `part_temp lug: a..=b proved_by s [at g] source "..";` | `require part_temp lug: a..=b source ".." proved_by s [at g];` | N14-H60 |
| `policy { .. }` inside `assembly` | the same block before the first `assembly` | N14-H62 |
| `valid { .. }` in `dynamics` | `valid: { .. };` | N14-H59 |
| `u: <q>` on `Instrument` | `accuracy: <q>` | N14-H61 |
| `paths: []` | `paths: none` | N14-H71 |
| `<n>ddegC` | `<n>K` in a difference slot, else `delta(<n>K)` | N14-H72 |

Not retired (old text stays legal): `basis` on a physical property; an inline `contact: { .. }`; `.dry(h_contact: ..)` on
a pad face; a `cylinder` cut with `between:`.

## 5. Refused, not done, open

Refused or narrowed:
- Per-assembly `policy` was not kept as a second home. Cost: a file with two assemblies shares one budget (the report
  still counts per assembly). One assembly per file restores it. No example is affected.
- `for` patterns, fastener strength, deflection, part-to-part `disjoint`, spreading term (vet F4, F7 half, F8, F10, F22):
  owner item O8, not in this package. 15.5 and 15.5a still write six mates and six heat paths each.
- H52401/H52402 not folded (Wave C, plan decision 1). Report format `proved [assumed: authored]` not changed
  (P5 is N14-L370, B-L2; hematite 14.3 and every report fence follow when it lands).

Open, needs the owner:
- STEP import and LGPL. `feldspar.cad.step` needs OCCT (LGPL-2.1); N14-L345 bars a shipped artifact from needing a less
  permissive dependency. Stated as open in 1.3, part3 section 18 row 9 and README. Not decided here. Manifold
  (Apache-2.0) is the same question. Every STEP example (15.1, 15.4, 15.5, 15.5a, 15.6) is conditional on it. Note:
  ROWS-B-L2 line 82 words it as an exclusion already taken; hematite does not.

Open, spec holes found and not closed:
- Which primitive's section an `axial` or `bending` mode reads on a body of several primitives, and how `F` and the arm
  come from the load vector off a lug (7.4 defines the resolution for `lug` only). 15.0b therefore uses `bearing_stress`,
  the one non-lug mode with a worked precedent (15.3). Needs a decision row before any bracket bending example.
- The fixture packages `shop.example.materials` / `.process` exist as a list in CARDS.md only; no directory, no row file.
  15.0 prints the values it reads. C-3 should deliver them under conformance/.
- `min_grade = "assumed"` in the 15.0 `[policy]` is copied from lithos 14.5; whether plain `lithos check` needs it is
  not stated in lithos 10.2.
- 10.4 `stand` example reads an `.assumed` package and declares no `policy`; no row reads a property, so the count is
  taken as zero. Unverified.
- `.face` restricts by material kind (`Polymer`, `Elastomer`). A metal shim with a datasheet resistance stays `.dry`.

Handoffs (files outside this package that carry hematite source or wording):
- cards/CARDS.md and conformance/hematite/*.hem: every form of section 4; the `H51701` case (plan 12). C-3.
- lithos 1.3 step 5 (`bracket.hem`), 3.6:61 and :87, 3.7 hematite program, 13.9, 14.5: `part_temp`, in-assembly
  `policy`, list `heat_path`, `basis` on physical properties, `paths: []`. B-L1 says 3.7 was written from the contract
  and wants a re-read against this text.
- lithos 1.6: list the first-week cost of N14-H68 (B-L2).
- fluorite 8.2, cards: reads `k_mech.q<k>_to_sink` etc.; names and values unchanged by this package.
- cuprite 7.17, 7.3: `part_temp` wording (B-C, N14-C115).
- CANON K1, K45, K61: row-kind wording; K39: `basis` scope.
- Parity (part3 17): no row added for 15.0b; add one hand-calculation case.

## 6. Arithmetic checked

| Where | Check |
|---|---|
| 15.0b | `6000 / (5.8 * 3.9) = 265.252` (printed up, 265.26); `480 / 265.26 - 1 = 0.8095` (printed down, 0.80); 8 kN edit: `530.504` (530.51), margin `-0.0952` (printed down, -0.10). `t.lo` 3.9 = 4 mm less ISO 2768-m 0.1 mm (3..6 mm) |
| 15.0 table | H7 at 10 mm 0..+15 um, f7 -28..-13 um agree with the fence bands (10.000..10.015, 9.972..9.987); general class m limits agree with the +/- 0.3, 0.2 the text uses |
| 15.5a `.face` | `30e-6 / 0.2e-4 = 1.500`, `30e-6 / 0.1e-4 = 3.000` W/K: identical to the old `h_contact * area` (50000, 100000 x 30e-6). Report row and series sum unchanged |
| 15.5a vs fluorite 8.2 | `15 / 0.4652 = 32.24 K`, `15 / 0.5651 = 26.54 K`, difference 5.7 K = 122.2 - 116.5 (fluorite 8.2 edit table and verdict, as landed by A-F) |
| 15.4, 15.5 | adding `over boundary.temp_op` to `lid_gap` (15.4) and `ped_gap` (15.5) changes no number: both derivations already carried the single-material term over `temp_op` |
| named records | 15.5 `gp_ped`, 15.5a `gp_face`, `clamp`: field values byte-identical to the 18 records they replace, except `.face` (above) and `roughness` dropped from `gp_face` (no term reads it) |
| not rechecked | every number this package did not touch (15.1..15.6 derivations as landed) |
