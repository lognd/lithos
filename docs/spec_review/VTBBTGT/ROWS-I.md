# Ticket ~VTBBTGT, integration: r4 registry merge
Status: current

Up: [ROWS-Q.md](ROWS-Q.md), [ROWS-L.md](ROWS-L.md), [ROWS-H.md](ROWS-H.md) (the three package records). Previous
merge: [PK3D574 ROWS-C12](../PK3D574/ROWS-C12.md). No handoff `_work/` gate ran.

## 1. Merged

| Registry | What |
|---|---|
| DECISIONS.md | 14 rows: N14-L400..L404, N14-Q223..Q229, N14-C151, N14-C152 (the proposed ids were free; no renumber, no cited id changed). N14-L400 is a dispatcher decision; N14-Q227 is **Applied, awaiting confirmation** (T7). Marks on N14-L386, N14-L387, N14-H78 (Walker printed as `pow`), Q397, Q45, 33.58, N14-Q14, N14-Q26, Q75, Q423, Q679, N14-C78, N14-C87, N14-Q221, N14-Q222. Standing-delegation paragraph names the r4 round |
| CODES.md | `Q94503 region_bound_exceeds_budget` (new, stage 9, report; Contents 772); `Q84421`, `Q84422` retiered v0 (`Q84421` reasons: undefined weak, common); `Q20302` message says no trigger remains; `R25303` text copied from 4.11 (the row was cut mid-sentence); `R25414` ladder position; `C53904` `part_temp`; `C51301` connector-count trigger |
| quartzite s32 | stage 9 `Q94503` row; stage 2 `Q20302` row points at the N14-L358 fold; s33 33.58 amended |
| conformance | stub `quartzite/Q94503_region_bound_exceeds_budget/`; `H51401` card synced to the spec card (`pow`) |
| RENUMBER.md | section "r4 allocations" |
| GLOSSARY.md | rows `bounds.heat`, `cool`, cross compiler, toolchain, `temp_assumed` (retired), `theta_jp`, `ref .pad`, four `ambient`, `t_pad`; new cuprite `part_temp`, `pow`, `sq<m, n>`; 41.10a tier v0 in three rows |
| keywords.tsv, keywords.md | 41.10a words tier v0; cuprite `part_temp` head registered; `temp_assumed`, `ambient` meanings say retired; hand rows respelled; generated block rewritten |
| 3.A | value `x^..` -> `pow(..)` (N14-L400); facet `(a, b)` pair forms (N14-C151); board `ambient` rows respelled |
| lithos 3.5 | `sq<m, n>` arguments are bit counts, not ARM/TI `Qm.n` (ROWS-H 2.3) |
| `x^` powers | quartzite s09 `x^(p/q)` (2), hematite Basquin, fluorite film law (2), lithos 4.3 `sigma * t^4`. Every fence and source file was scanned: the `^` left are unit exponents, comments, integer squares in worked arithmetic and formula notation (allowed by N14-L400) |
| seams | lithos 10.3 `host` (N14-Q227), 14.3 T23 (S1..S4, LV1..LV13), 14.4 IC-LIR rule ranges, 1.6 41.10a tier; quartzite cards Q26501, Q26502 `sq<5, 11>` (positions unchanged) |
| grammar_baseline.tsv (PK3D574) | the cuprite cards line 91 row deleted (the block now passes) |
| review records | 219 links in seven old `docs/spec_review/*/ROWS.md` were written relative to docs/spec; rewritten to `../../spec/..`. These were the 216 `missing_file` findings of `link_check.py docs` (present on main; the gate runs on docs/spec only) |

No grammar, CANON or facts.tsv change was needed.

## 2. Gates (this worktree; main c1a4a3e in brackets)

| Gate | Result |
|---|---|
| `tools/gates.py docs/spec --conformance conformance` | codes_lint, codes_index, link_check, ascii_check, keywords_check pass (main: pass); conformance_lint 7/5/1 (main: 7/5/1) |
| `tools/grammar/check_keywords.py docs/spec` | clean (main: clean) |
| `tools/grammar/check_grammar.py ... --corpus conformance` | pass 2812/2833, `new_fail=21` (main 2809/2831, 22); with the PK3D574 baseline: `new_fail=0 stale_baseline=0` |
| `link_check.py docs`, `ascii_check.py docs` | `missing_file` 0 (main 216), 7 `escapes_root` (links to the repo README and conformance, both on main); ascii clean |
| tools unit tests | OK |
| `grimble check` | ok, 912 findings (same count as the PK3D574 record) |

## 3. Left open

- N14-L358 folds (with `Q20302`) and the `fixed<i16, 11>` respell in quartzite s08, s34, app A, app G, the other cards,
  lithos 14.5, and conformance C53701, Q20307, Q20309, Q25505, T50405, T50407, T50805.
- galena `in` row of facts.tsv (compact item 6): no decision row drops it.
- ROWS-Q 3: 14.8 back-end risk rows, 14.5/14.6 0.1 exit, 16.1 profile facts (`fn_addr`, `fp_default_nan`, ABI shims),
  the `LIR@1` corpus cases, open_questions T7 (docs/notes, another ticket).
- ROWS-L 4 items 1..7; ROWS-H 2.1 (a)..(d) and the owner items; `R25413` fix-it text; examples/.
- `LICENSE-MIT-0` does not exist; not created (owner's call).
