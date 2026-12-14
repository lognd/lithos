# Ticket ~PK3D574, packages C-1 and C-2: registry merge and integration
Status: current

Up: [ROWS-T.md](ROWS-T.md) (toolchain), [ROWS-C3.md](ROWS-C3.md) (cards, corpus). Inputs: every pending
`docs/spec_review/*/ROWS*.md` (S47N490 wave A, DAGZFH1 wave B, X6J5VT2 overnight, PK3D574 T and C-3); older
ROWS files were already in DECISIONS.md (checked by id: every id anchored). No handoff `_work/` gate ran.

## 1. Merged

| Registry | What |
|---|---|
| DECISIONS.md | 209 rows: N14-L346..L371, L380..L399 (46), N14-C104..C150 (46, no C131), N14-Q184..Q222 (39), N14-H52..H79 (28), N14-F58..F79 (22), N14-M230..M236 (7), GA-38..GA-58 (21); standing-delegation paragraph; 7 cut rows amended (CUT-CU-1, CUT-GA-1, CUT-GA-2, CUT-HE-1, CUT-FL-5, CUT-L-3, CUT-L-4) |
| CODES.md | 35 codes registered (list in RENUMBER "r3 allocations"); "number provisional" notes dropped; Contents counts; `M00113`, `M00125` text for the optional `[toolchain].cc` (N14-L399) |
| conformance | 35 stub cases (`stage`, `emitter`, `section` from the defining table) |
| product code tables | `R25907`, `R25908` rows in lithos 4.11; `Q84423` row in quartzite s32 stage 8 |
| RENUMBER.md | section "r3 allocations": numbers, collision check, `R26346` single name, folds not yet applied |
| CANON.md | K1 row kinds (`part_temp`, `one_shot`, `loaded`); K4 `part_temp` rows, `off(<bridges>)`, two new edges (galena -> quartzite `impl_result` bitstream, quartzite -> cuprite `<part>.settings`); K8, K61 `part_temp`; K19 `fp_env.elem`; K30 rule 7 one fix rule per code |
| keywords.tsv, keywords.md | kernel clause `case`; cuprite head `axis`; quartzite clause `arms`; hematite head `contact`, key `accuracy`, nine zone keys, `body_unread`; fluorite `r`, `natural`, `l`, `thermally_isolated`; galena qualifiers `rw ro wo w1c` removed; cuprite and quartzite `unused` head naming `either`; generated block rewritten by `tools/keywords_check.py --write` |
| facts.tsv (new) | `std.facts` seed: access group `ro rw wo w1c`; galena regmap `in`, `commit`, `reset_on` |
| GLOSSARY.md | 25 rows: the new words; terms row kind, fact slot, case axis, case point, difference-typed position, assumed import, twin element, file policy; `dbar kdPa ddegC` row now says retired; two `case` rows respelled |
| 3.A | 101 retired-spelling rows (family-wide, quartzite, galena, cuprite, hematite, fluorite); the old rows that wrote `5ddegC`, `kdPa`, `0ddegC..=10ddegC`, `180kdPa` respelled |
| grammar.ebnf.md | `param` takes `[brace]` (port attribute record, GA-40); `type_post` tries `async(..)` before `NAME` |
| decision indexes | cuprite 7.22 section "r3 and overnight rounds"; galena 6.16 GA-38..GA-58 |

## 2. Conflicts (later owner decision wins)

- N14-L371 (owner: no `delta` spelling, kind from the type) supersedes rule (2) of N14-L365, the `delta(..)`
  spellings of N14-F71 (also amended by N14-F75, N14-F76) and the `delta(<q>)` form of N14-H72; each older row
  carries the note, and 3.A writes the annotated binding.
- N14-Q212: its reason said "owner instruction: no C, asm, intrinsics or USB in v0"; there was none (the dispatcher
  held the item). Written as "held by the dispatcher pending the owner"; amended by N14-Q217.
- `R26346`: one name; `read_set_incomplete` was never added (N14-L316). No renumber.

## 3. Not done

- Code folds of N14-L358 and plan decision 1 (about 66 codes to the retired table, cases to `archive/`).
- Quartzite keyword pruning and the full `facts.tsv` seed (ROWS-B-Q 5); cuprite and galena word removals
  (ROWS-B-C 4, ROWS-B-G 4); `row_kinds.tsv`; `units.tsv` (`ddegC`, `ddegF`, `degR`); lithos 1.5 mirror.
- CANON K17 `min_serials` as a policy key only: 3.6, GLOSSARY, 1.5, 4.11, keywords still write it in
  `envelope { }`; left unchanged so CANON and the text agree.
- Hematite section 19 register has no rows for N14-H52..H79; quartzite s33 lists no N14-Q rows.

## 4. Gates (this worktree; main in brackets)

| Gate | Result |
|---|---|
| `tools/gates.py docs/spec --conformance conformance` | codes_lint, codes_index, link_check, ascii_check, keywords_check pass (main: pass); conformance_lint `differential_required_missing` 7, `missing` 5, `unregistered_code` 1 (main: 7, 8, 1) |
| `tools/grammar/check_keywords.py docs/spec` | clean (main: `glossary_missing=1`) |
| `tools/grammar/check_grammar.py docs/spec --corpus conformance` | pass 2809/2831, seeds 192/192, step 6 17/17, `new_fail=22` (main: 24). The 22 are recorded in [grammar_baseline.tsv](grammar_baseline.tsv), the evidence run uses it as a ratchet (no new failure, no stale row). Each block fails on main as well: 16 corpus files (lithos R10105, R10107, R10202, R10203, R10207, R25415 x2; quartzite Q10339, Q19901, Q20307, Q20308, Q20315, Q25404 x2, Q26007, Q26403, Q28502 x2, app G example), the quartzite app G fence, galena CARDS R10320 (card refuse block not detected) and cuprite CARDS:606 (a tuple value that 7.3b prints and the PEG has no production for, ROWS-C3 6 item 1) |
| `grimble check` | ok; 912 findings (main 845: +66 `SYS015` unresolved in design/, untouched, not cached between runs; +1 `LOG001` for the `FACTS` print line of tools/grammar/check_grammar.py) |
