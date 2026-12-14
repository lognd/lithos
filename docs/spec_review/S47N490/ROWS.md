# S47N490 -- spec r3 wave A: safety fixes and confirmed errors (index)
Status: current

Ticket ~S47N490, r3 plan Wave A. Six packages edited docs/spec in parallel; each wrote its
decision, code, registry and retired-spelling rows in its own file. Wave C applies them to
DECISIONS.md, CODES.md, keywords.tsv, 3.A, cards and conformance; none of those was edited here.

| Package | Rows | Files |
|---|---|---|
| A-L lithos | [ROWS-A-L.md](ROWS-A-L.md): N14-L365..L369 | lithos 3.4, 3.6 |
| A-H hematite | [ROWS-A-H.md](ROWS-A-H.md): N14-H52..H56, H69 | HEMATITE_SPEC, part2 |
| A-F fluorite | [ROWS-A-F.md](ROWS-A-F.md): N14-F58..F62, F71 | FLUORITE_SPEC, part2 |
| A-G galena | [ROWS-A-G.md](ROWS-A-G.md): GA-38, GA-39, GA-52 | galena 6.2, 6.9, 6.15 |
| A-C cuprite | [ROWS-A-C.md](ROWS-A-C.md): N14-C104..C107 | cuprite 7.5, 7.21, 7.3b |
| A-Q quartzite | [ROWS-A-Q.md](ROWS-A-Q.md): N14-Q184, Q185 | quartzite s38, 19 |

## Merge review (no new decision; each edit applies a row above)

- N14-F58: fluorite part3 section 9 criterion no longer says 8.2 proves every row; it states the
  refuted and proved rows and the 1.5 W edit row. cuprite 7.19 CU-B4 row: "97.3 degC" and
  "proves them" replaced by the 8.2 verdicts (tab 116.5 degC, `mcu` refuted, `drv` proved).
- N14-F62: fluorite part3 section 10 hand-calculation parity row gains the area check (text of
  ROWS-A-F section 6).
- N14-C104 / GA-38: galena 6.15 read the facet row `io_standards` (cuprite 7.3) while cuprite 7.3b
  introduced `io_banks`; galena 6.15 now reads `io_banks` (bank by `pins`, rail on `vccio`, band per
  direction), and the 7.3 facet-section row `io_standards` is replaced by `io_banks`. The spelling
  question against N14-C123 / N14-C125 stays open for B-C (ROWS-A-C).
- fluorite 8.2 `ta.rest` edit row: `tab` 120.005 degC printed outward as 120.1 (was 120.0).
- Re-derived independently (vertex enumeration, merge corners, widened edges as tabled): every
  8.2 state row, the witness values 90.8 / 88.4 (`pcb`) and 114.3 (`tab`), the edit rows 1.5 W, datasheet
  `Rth`, no `radiate`, 15.5 pad grade and `ta.rest`; hematite 15.2 transverse margin 0.0114 (printed 0.01).
- The A-F derivation scripts were not committed (no scripts under docs/spec_review/).

## Registry edits a gate required (provisional; Wave C re-checks and may renumber)

- CODES.md (`tools/codes_lint.py` found 12 unregistered cites): rows `H51702 in_plane_transverse_unmodelled`,
  `F51409 area_exceeds_surface`, `R25417 rel_of_zero_nominal`, `R26347 assumed_import_unmarked`,
  `R26348 assumed_import_mark_unused`; Contents counts; one generated stub case each under conformance/
  (else `conformance_lint` `missing` rises). `H51701 out_of_plane_unmodelled` row text not changed (C-2);
  its case `message_contains` still expects "+ transverse", which the N14-H53 message drops (C-3).
- grammar.ebnf.md `use_decl` gains `["assumed"]` (N14-L366; 9 hematite fences failed the strict gate).
- keywords.tsv rows fluorite `of` (key, clause) and the two keywords.md lines they generate
  (`check_keywords.py`: `of` unregistered in the fluorite 5.1 grammar).

Gates against main (worktree / main): gates.py codes_lint, codes_index, link_check, ascii_check,
keywords_check `{}` / `{}`; conformance_lint 7 / 8 / 1 on both; check_grammar.py new_fail 24 / 24,
seeds 192/192 both, pass 2763 / 2762; check_keywords.py glossary_missing 1 / 1; grimble check 911 / 911
findings.

Still stale outside this ticket (for Wave B/C): lithos 4_6:122 and 13_9:167..172 (ledger rows printed
`proved` by `esc_cooling`; 8.2 now refutes `q[0]` .. `q[5]` and `mcu`); fluorite cards and part3 retired units; cuprite 7.22:98, :121; CODES.md H51701 text.
