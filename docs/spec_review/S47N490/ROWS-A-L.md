# ROWS-A-L -- package A-L (ticket S47N490, r3 plan Wave A)
Status: current

Files edited: docs/spec/lithos/03_syntax/3_4_quantities.md, 3_6_shared_forms.md (Imports only).
Nothing was parsed or run; no gate ran. No git operation was run.
Wave C owns DECISIONS.md, CODES.md, 4_11, CANON, 3_a, units.tsv, keywords.tsv, cards, conformance.

## 1. Premises checked

| Row | Premise | Verdict | Evidence |
|---|---|---|---|
| N14-L365 | glued `d` delta units exist and `kdPa` is a stacked form | CONFIRMED | 3_4 Spellings row "Delta vs absolute" (`ddegC`, `dPa`); 3_2 line 21 ("`kdPa` is the one stacked form"); 4_3 lines 21, 22, 42; units.tsv lines 21, 24, 56 |
| N14-L366 | `.assumed` rows are counted waivers with no mark at the `use` | CONFIRMED, premise corrected | 4_6 line 61 (slug `assumed_row`, one waiver per distinct row per reading unit); 3_7 line 211 has the cue only in a comment. Correction: origin is a field of the ROW (keywords.md line 1175), not of the package, so "required when the package origin is `.assumed`" is not well defined. The rule is written per binding and per file (section 2) |
| N14-L367 | bare `.nominal` refused in a `require`, legal inside a Band expression | CONFIRMED | 3_4 rule "No nominal in a proof" (old text), DECISIONS Q78, CODES `R25413 nominal_in_proof` |
| N14-L368 | `div_wc` refuted as written | CONFIRMED | exact range 9.9/40.2..=10.1/39.8 = 0.246269..=0.253769, width 0.007500 > 0.006 |
| N14-L369 | `q<m, n>` beside an existing `uq<m, n>` | CONFIRMED, location differs | neither spelling was in lithos 3.4 or 3.5; both are defined in galena/6_2_type_spine.md line 15 ("including the sign bit for `q`"). Also used in galena 6_4, 6_8, 6_11, 6_16, cards, quartzite app_g, DECISIONS |

## 2. Decision rows (for DECISIONS.md)

| Id | Decision | Reason | Where |
|---|---|---|---|
| N14-L365 | No unit token marks a difference. `ddegC`, `ddegF`, `dPa`, `kdPa`, `dbar`, `dpsi` are retired. The kind comes from the position: (1) a slot whose schema type is a difference (`dp:`, `d_temp:`, `rise:`, `temp_rise:`, `trip_within:`) reads a literal in a plain scale unit (`K`, `Pa`, `bar`, `psi`, any prefix) as a difference; (2) elsewhere a difference literal is `delta(<q>)`; (3) absolute - absolute is a difference. `degC` and gauge units never spell a difference (`R25303 absolute_in_delta_position`); `delta(..)` in an absolute position is `R25301 kind_mismatch`. Reports and `fmt` print `delta(25K)` outside a difference slot. Amends Q545, N14-L262, N14-L319 (spelling only; the kind algebra is unchanged). | poll r3 S11.1: `kdPa` read as kilo-deci-pascal (10x, silent); `dbar` is the decibar | lithos 3.4 Spellings |
| N14-L366 | `use <package path> [as <alias>] assumed;`. The mark is required when a declaration in the file reads, through the bound name, a leaf-supplying row of origin `.assumed` (`R26347 assumed_import_unmarked`), and refused when no such row is read (`R26348 assumed_import_mark_unused`). Legal only on a package data path; not carried by `pub use`; `fmt` neither adds nor drops it. Counts and grades are unchanged (4.6). | poll r3 S9.6: 4 of 6 readers called a file waiver-free that rests on assumed material rows | lithos 3.6 Imports |
| N14-L367 | `.nominal` anywhere in a claim position (`require`, fluorite `rule`, hematite check `require`, `expect`) is `R25413 nominal_in_proof`, bare or nested. New Band accessor `y.rel` = `y / y.nominal - 1`, a `Band<1>`; zero nominal is `R25417 rel_of_zero_nominal`. Outside a claim the Q78 rule is unchanged. Amends Q78. | poll r3 S1.6 (W 67%): "bare" is not visible | lithos 3.4 accessor table, rule, example |
| N14-L368 | 3.4 example `div_wc` limit 0.6% -> 0.8%; the comment states it proves, prints the range and says 0.6% is refuted. | E6: the row was refuted as written | lithos 3.4 last fence |
| N14-L369 | Fixed point is `sq<m, n>` (signed) and `uq<m, n>`; for `sq`, `m` includes the sign bit; width `m + n`; ranges `-2^(m-1)..=2^(m-1)-2^-n` and `0..=2^m-2^-n`. Every report row, hover and view prints width and range (`sq<3, 12> (15 bits, -4..=4-2^-12)`). Bare `q<m, n>` is retired; `fmt` rewrites it. | poll r3 S5.1: `q<3,12>` read as 16 bits, -8..8 | lithos 3.4 Spellings (new row) |

## 3. Codes (numbers proposed; Wave C allocates and checks collisions)

| Code | Status | Message / change |
|---|---|---|
| `R25417 rel_of_zero_nominal` | NEW (next free after `R25416 stat_in_bound_position`) | "`<y>.rel` needs a nonzero nominal; `<y>.nominal` is 0. State the claim on `.wc` in `<unit>`." |
| `R26347 assumed_import_unmarked` | NEW | "`<alias>` supplies `<n>` rows of origin `.assumed` (`<row>`, ..), each a counted waiver. Write `use <path> as <alias> assumed;`." |
| `R26348 assumed_import_mark_unused` | NEW | "`use .. assumed` but no row of origin `.assumed` is read through `<alias>`. Drop `assumed`." |
| `R25413 nominal_in_proof` | CHANGED scope | add: any `.nominal` inside a claim position, nested included; fix-it list gains `.rel` |
| `R25303 absolute_in_delta_position` | CHANGED text | template and example: "write the difference as `25K`" (slot) or "`delta(25K)`"; no `ddegC`. Also now covers a gauge unit in a difference slot. 4_11 line 178, CODES line 1198, 3_5 line 32, 10_1 line 499 |
| `R25301 kind_mismatch` | reused | `delta(..)` value in an absolute position |

Collision seen: `R26346` carries two names in the tree (`correction_without_refutation`, `read_set_incomplete`). Not from this package; Wave C resolves before allocating R26347, R26348.

## 4. Registry rows

- units.tsv: remove `dPa`, `dbar`, `dpsi`, `ddegC`, `ddegF` (and the `kdPa` stacking note); kinds `pressure delta`, `temperature delta` stay as kinds with no unit token.
- keywords.tsv: `delta` (std function, lithos 3.4, builds a difference literal); `assumed` gains sense "`use` suffix: import mark" (lithos 3.6); `sq` (type head, fixed point signed); `uq` cited from lithos 3.4; `q` (type head) removed; `rel` (Band accessor).
- GLOSSARY: "difference slot" (a field whose schema type is a difference kind); "assumed import".

## 5. Retired spellings (3.A rows)

| Retired | Write | Why |
|---|---|---|
| `360kdPa`, `10dbar`, `5dpsi`, `5ddegC`, `9ddegF` in a difference slot | `360kPa`, `10bar`, `5psi`, `5K` | N14-L365; slot carries the kind |
| the same outside a difference slot | `delta(360kPa)`, `delta(5K)` | N14-L365 |
| `use shop.example.materials as mat;` reading an `.assumed` row | `use shop.example.materials as mat assumed;` | N14-L366 |
| `(y / y.nominal - 1)` in a claim | `y.rel` | N14-L367 |
| `q<m, n>` | `sq<m, n>` | N14-L369 |

3.A rows to reverse or rewrite (they point at the now-retired form): line 18 (`5K` as a delta -> `5ddegC`; now `5K` in a slot, `delta(5K)` elsewhere), line 19 (`kdPa` drop), line 166 (`0ddegC..=10ddegC`), line 234 (`180kdPa`).

## 6. Open points and handoffs

- `ddegF`: there is no absolute Fahrenheit unit (N14-L262), so no plain unit exists for the slot rule. Proposed: `degF` becomes a difference-only scale unit (`rise: 9degF`, `delta(9degF)`). Not written into 3.4; needs a row.
- Difference-slot list: 3.4 names `dp:`, `d_temp:`, `rise:`, `temp_rise:`, `trip_within:` as examples. The normative set is every schema field typed as a difference kind; each product must mark those fields in its schema (A-F N14-F71, B-H, B-Q, B-C).
- `div_wc` 0.8%: 0.0075 is the exact range. The kernel's affine form takes a conservative step at the division (3.4 `y.wc` row); a first-order affine estimate gives about 0.0076, under 0.008. C-3 should pin the kernel's printed width in the conformance case; not computed by a tool here.
- `div_rss` under `correlated { r1, r2 }`: the two relative drifts cancel in the ratio, so the statistical spread is near 0 and the row holds trivially. Left as is; a better teaching example would drop the group.
- B-L1: grammar.ebnf.md `use` production gains `[ "assumed" ]`; 3_5 gets the `sq`/`uq` kernel type text (ranges and print rule are in the 3.4 row), and lines 11, 18, 32 respelled; 3_2 lines 20, 21 (unit kind table) and 3_1 line 12 (`5ddegC`) respelled; 3_7 line 211 (`use .. as mat;` -> `assumed`), lines 318..356 (`kdPa`, `dbar`, `ddegC`); 3_6 Escape index (line 97) may cite the import mark.
- Other files still carrying retired forms: 1_3_tour.md 282, 284; 4_3 lines 16..53; 4_11 line 178; 10_1 line 499; 11_4 lines 77, 78; 11_6 lines 230, 234; 3_8 Q545 row; vectors/vector_k7_01.json line 79 (`5ddegC`: a hash vector, changes once); galena 6_2 (A-G GA-52), 6_4, 6_8, 6_11, 6_16; quartzite app_g (B-Q).
- 3.6 still shows `temp_assumed` rows in the Imports fence (R2, B-L1 N14-L346); untouched here by scope.
