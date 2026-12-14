# ROWS-B-L1 -- package B-L1 (ticket DAGZFH1, r3 plan Wave B)
Status: current

Files edited: docs/spec/lithos/03_syntax/3_3_declaration_grammar.md, 3_5_type_spine.md, 3_6_shared_forms.md,
3_7_per_language_idioms.md, grammar.ebnf.md. Outside the package list, one table row only: 3_4_quantities.md
"Difference vs absolute" (owner correction relayed by the coordinator, N14-L371 below).
No git operation was run. No CI gate ran. What was run: `tools/grammar/check_grammar.py` on a scratch tree holding
the edited grammar.ebnf.md, 3_3..3_7 and the registry tsv files (section 7). Wave C owns DECISIONS.md, CODES.md,
CANON, 3_a, keywords.tsv, units.tsv, cards, conformance.

## 1. Premises checked

| Row | Premise | Verdict | Evidence |
|---|---|---|---|
| N14-L346 | nine keyworded rows, three head shapes; `require` before the wrong one is a syntax error | CONFIRMED | 3.6 old "Keyworded row"; cuprite 7.3a "Obligation rows" (old text) |
| N14-L346 | fluorite `speed_sync` may be a head | FALSE | keywords.tsv: `fluorite speed_sync F key`. It is a demand row key, proved in place. Not a row kind; unchanged |
| N14-L346 | the claim is "an ordinary predicate" for every kind | PARTLY | `part_temp`, `duty_max`, `drive_limit` state a bound on a quantity the kind fixes (`<= 85degC`, a band). Written as: predicate, or a bound where the kind fixes the quantity |
| N14-L347 | three `source` placements | CONFIRMED | 3.6 old bullet (trailing entry), grammar `provenance`, grammar `suffix` |
| N14-L347 | L6 spread is admitted in a typed-noun body | CONFIRMED for syntax, UNSTATED for meaning | grammar `entry := .. spread sep ..` in every brace; 3.3 L6 "Used by: all". No text said what a spread of a typed noun copies. Stated now (3.6 Provenance, Spread) |
| N14-L347 | a chain node may take `source` after its `}` | FALSE before this edit | `node_src := .. clause* [brace]` had no suffix; `-> x: K { } source ".." -> y` did not parse. Fixed: `[brace suffix*]` |
| N14-L348 | three `valid` spellings | CONFIRMED | keywords.tsv: cuprite `valid` head, clause and key; quartzite `valid` clause (v0.5); hematite and fluorite key |
| N14-L349 | `case` and `axis` are new words | CONFIRMED | no `case` row and no cuprite `axis` head in keywords.tsv (hematite has an `axis` key: homonym row needed) |
| N14-L349 | one `case` clause per mode is enough | FALSE | section 3 writes two (`case pm.drive case trig_mux.ext`); CST check 7 allowed each clause once. Check 7 amended: `case` repeats once per axis |
| N14-L350 (R5) | "the grammar's clause words are the closed kernel set only (9 words)" | FALSE as worded | keywords.tsv has 92 kernel words in clause position and 255 / 76 / 70 / 97 / 25 product clause-or-callee words (quartzite, galena, cuprite, hematite, fluorite). 3.6 itself defines `proves`, `evidence`, `given`, `role`, `from`, `on`, `refines` as clauses. Written instead: the general kernel clause set is closed (15 words); configuration is a record; product clause words stay only for one-operand head-line relations and stop growing. The plan's own estimate (quartzite 282 -> about 145) agrees |
| N14-L351 | two register orders; galena access words are type qualifiers | CONFIRMED | grammar `<QUAL>` old row; `key` had no `@ off`, so `data @ 0x10: ..` did not parse. Fixed |
| N14-L352 | galena store mode `wrap`, quartzite type `wrapping uN` | CONFIRMED | keywords.tsv `galena wrap C clause state`; quartzite s04; kernel qualifier `wrapping` |
| N14-L353 | fluorite writes `assumed(..);` as a statement | NOT RE-READ | taken from compact_shared 2.8; the kernel rule is stated either way |
| N14-L354 | `std.facts` does not exist | CONFIRMED | no hit for `std.facts` in docs/spec before this edit |
| N14-L355 | 3.7 galena "blink" is not a blink | CONFIRMED | old fence: two clocks, debounce, `ff_sync`, UART echo, FIFO, two claims; imported an unprinted `dev_board@b` |
| A-L handoff | 3.5 lacks `sq`/`uq`; `use` production lacks `assumed` | first CONFIRMED, second FALSE | 3.5 said `fixed<i16, 4>`; grammar `use_decl` already had `["assumed"]` |

## 2. Decision rows (for DECISIONS.md)

| Id | Decision | Reason | Where |
|---|---|---|---|
| N14-L346 | Every exported obligation is `require <row_kind> [<subject>]: <claim> [ref ..] [source ".."] [proved_by <subj>] [at <grade>];`. Row kinds are a closed set registered in `std.rows@n` (`registry/row_kinds.tsv`), not grammar terminals: `hard_fault`, `heartbeat`, `duty_max`, `progress`, `drive_limit`, `part_temp`, `dead_time`, `loaded`. A row-kind word is reserved as a `require` name in every product. The claim is a predicate over std functions, or a bound on the quantity the kind fixes. Id shape `<subject id>.<row_kind>[.<subject>]` (K1) is kept. `temp_assumed` and `part_temp` are one kind, `part_temp`. Heads `temp_assumed`, `part_temp`, `drive_limit`, `dead_time` and the headless `require duty_max <= ..` are retired. Absence and refutation are `R26301 export_unproved` / `R26302 export_refuted_or_undergraded` with the row id (plan decision 1). | 5 of 9 kinds had their own head; one idea had two keywords; `assumed` was a 4-job word | lithos 3.3 (Obligation row), 3.6 (Exported rows and row kinds), grammar `row_item`, CST check 15 |
| N14-L347 | `source` has two placements: after a field, and after the `}` of a record or typed-noun body, where it covers every field (nested included) without its own; nearest wins. The trailing entry `source "..",` is retired. A spread `{ ..x, k: v }` is legal in every record and typed-noun body: `x` is a record or a typed noun of the same kind; the result is the body written out; copied fields keep value and covering source; name, chain position and `#fit` are not copied; each copy is an independent source of variation unless `correlated`. | examples repeated one datasheet string 3 times per element; twins were written in full | lithos 3.3 (Typed noun, L6), 3.6 Provenance, grammar `entry`, `node_src`, `refuse_provenance` |
| N14-L348 | The validity box is the record key `valid: { <axis>: a..=b }` in every product. The block `valid { }` and the clause `valid <box>;` are retired. One refusal: `R25901 outside_validity_domain`. | 3 spellings, 4 registry rows | lithos 3.3 (Validity box) |
| N14-L349 | Case axes. Declared (cuprite `axis`), derived (`power_mode`, `mating`, `silicon_rev`, `supply_event`, corner, ungoverned part states) and boundary axes are read alike. Exported in `board_netlist.axes`. Three words: `over <axis>` quantifies; `case <axis>.<point>` binds (a clause on a quartzite `mode`, repeatable once per axis; the key `case:` in a state record, a list for several axes); `when <axis>.<point>` selects. Unmapped points are `R26101 case_space_unmapped`. For `set_by: .program` the `case` clause is the proof duty. Retires quartzite `power pm.x`, fluorite `cases { }`, and the queued `throws`, not-fitted and board-revision axis forms. | one declaring form, one binding word, one quantifier | lithos 3.3 (Axis), 3.6 Case axes, CST check 7 |
| N14-L350 | A fact is written in one of three places. (1) A kernel clause; the general set is closed: `source proved_by proves evidence given at over within when case from on role refines` and the suffix `assumed(..)`. (2) A record entry or named argument for configuration; a clause chain whose words map one-to-one to the fields of the lowered record is written as the record. (3) A fact slot on a tabular row. A product clause word stays only for a one-operand relation on its head line with no default; a new one needs a row saying why a key fails. | records get spread, defaults and fmt order; register maps stay dense | lithos 3.6 Clauses, records and fact slots |
| N14-L351 | Shared register row: `[register] name [@ off]: Type access [= reset] <facts>;` in quartzite profiles and galena `regmap` entries (head word omitted in a `regmap`; offset omitted in an address-free map). The access word is the first fact and required. `rw ro wo w1c` stop being type qualifiers. | galena's `regmap` is the map quartzite drives | lithos 3.3 (Register row), 3.6, grammar `key`, `<QUAL>` |
| N14-L352 | Wrapping is the type `wrapping uN` (`wrapping iN`) in every product; the galena store mode `wrap` is retired. `+%`, `-%`, `+%=`, `-%=` are unchanged. Whether plain `+` is legal on a `wrapping` operand is the product's rule. | same family, opposite rules | lithos 3.3 (Binding), 3.5 |
| N14-L353 | `assume(..);` is the statement waiver and `assumed(..)` the suffix waiver in all five products. The suffix word written as a statement is a retired spelling. | fluorite drift | lithos 3.6 Obligations table |
| N14-L354 | `std.facts@n`: one table of fact words with columns `word`, `args` (`0`, `1`, `call` with typed arguments), `admits` (declaration kinds), `group` (exclusive group, may be required per kind), `repeat`, `meaning`, `section`, `tier`. Loaded before the parse like the unit table; unknown or misplaced fact words are stage 1 refusals with the near-miss test. In v0 only `std` supplies it. | each new part fact was a grammar edit | lithos 3.6, grammar `<FACT>`, CST check 14 |
| N14-L355 | 3.7 opens each language with its smallest whole program (quartzite blink, galena blink on the iCE40 kit board, cuprite LED board, hematite block and pin, fluorite chip on a heatsink); the product x.0 section is the checked copy. Idiom tables respelled to the r3 forms. | newbie_cup F1, F7: the old galena first program was not a blink and imported an unprinted board | lithos 3.7 |
| N14-L371 (id proposed; next free after L370) | Supersedes rule (2) of N14-L365. No `delta(..)` call. A plain scale-unit literal (`K`, `Pa`, `bar`, `psi`) takes its kind from the expected type: a difference-typed slot, field, parameter or annotation; or the other operand (compared with, added to or subtracted from a difference; added to an absolute). `<absolute> - <literal>` is decided by the result's expected type, else `R25301 kind_mismatch`. With no type context a literal is absolute; a free-standing difference is an annotated binding with the kind word `delta` in the type (`let d: K<delta> = 5K;`). `degC` and gauge units never spell a difference. Reports print `25K (delta)`. | owner: no explicit delta spelling; kind from the type | lithos 3.4 Spellings row, 3.5 Kind row and rules |

What `delta(..)` could say that is now said another way (nothing is inexpressible):
- an inline difference where neither operand nor slot fixes the kind (`p_in - 360kPa` unbound) now needs an annotated `let`;
- the literal no longer shows its kind at the site; safe because all four plain units have offset 0, so the number
  is the same under either kind and a wrong kind is a type error, never a wrong value.

## 3. Codes

| Code | Status | Message / change |
|---|---|---|
| `R25907 spread_cycle` | NEW (number proposed) | "`..<x>` reaches its own body through `<chain>`." |
| `R25908 spread_kind_differs` | NEW (number proposed) | "`..<x>` is a `<Kind a>`; this body is a `<Kind b>`. A spread copies a sibling of the same kind." |
| `R10201 syntax_unexpected` | reused, until the kernel retired-spelling code (N14-L358) exists | trailing `source "..",` entry (`refuse_provenance`); a row kind as its own head; fact-slot errors (check 14); row-kind errors (check 15); two `case` clauses on one axis |
| `R10212 keyword_near_miss` | scope widened | near-miss test also runs over `<FACT>` and over the row kinds |
| `R25901 outside_validity_domain` | scope widened | the one validity refusal in every product; cuprite `C53903` is a fold candidate |
| `R26101 case_space_unmapped` | reused | an unmapped point of a bound axis; a state with no point |
| `R26301`, `R26302` | text | print the row id `<subject id>.<row_kind>[.<subject>]`; per-kind codes become aliases (plan decision 1) |
| `R25301 kind_mismatch` | scope widened | `<absolute> - <literal>` with no type to fix the literal's kind; fix-it an annotated binding |
| `R25303 absolute_in_delta_position` | text | fix-it `25K`; drop "`delta(25K)`" (changes the A-L text for this code) |
| `Q10308 spelling_wrap_store_mode` | note | the same spelling is now retired in galena; step 6 row is quartzite-only today |

## 4. Registry rows

- New file `registry/row_kinds.tsv` (`std.rows@n`): columns `kind`, `owner`, `subject`, `claim`, `prover`, `section`; the 8 rows of the 3.6 table.
- New file `registry/facts.tsv` (`std.facts@n`): columns in N14-L354. Seed: the access group `ro rw wo w1c` (required on `register`, `regmap_entry`), then the quartzite profile fact words B-Q lists (N14-Q186) and the galena regmap words.
- keywords.tsv: add kernel clause `case`; cuprite head `axis` (homonym of the hematite key `axis`); remove galena qualifiers `rw ro wo w1c` (now facts); remove galena clause `wrap`; remove heads `temp_assumed`, `drive_limit`, `dead_time`, hematite `part_temp`; remove cuprite `valid` head and clause and quartzite `valid` clause (key only); kind word `delta` in type position (`K<delta>`); remove `delta` (std function, A-L row).
- units.tsv: unchanged from the A-L request.
- GLOSSARY: "row kind", "fact slot", "case axis", "case point"; "difference slot" (A-L) becomes "difference-typed position".

## 5. Retired spellings (3.A rows)

| Retired | Write | Row |
|---|---|---|
| `temp_assumed u1: 85degC ref .pad ..;` | `require part_temp u1: <= 85degC ref .pad ..;` | N14-L346 |
| `part_temp lug: a..=b ..;` | `require part_temp lug: a..=b ..;` | N14-L346 |
| `drive_limit p: 0W..=160W ..;` | `require drive_limit p: 0W..=160W ..;` | N14-L346 |
| `require duty_max <= x ..;` | `require duty_max: <= x ..;` | N14-L346 |
| `dead_time margin ..;` | `require dead_time: ..;` (claim text: B-C N14-C114) | N14-L346 |
| `{ k: v, source "..", }` | `{ k: v } source ".."` | N14-L347 |
| `valid { a: .. }`, `valid <box>;` | `valid: { a: .. }` | N14-L348 |
| `mode m power pm.x` | `mode m case pm.x` | N14-L349 |
| `cool: ta cases { run: full, sleep: idle }` | `cool: ta` and `states: [full: { case: ta.run }, idle: { case: ta.sleep }]` | N14-L349 |
| `led0: out bool io_standard lvcmos33 drive 8mA` | `led0: out bool { io_standard: .lvcmos33, drive: 8mA }` | N14-L350 |
| `register N @ off: T reset v ro` | `register N @ off: T ro = v` | N14-L351 |
| `n: ro T @ off = v` | `n @ off: T ro = v` | N14-L351 |
| `state x: u27 wrap = 0` | `state x: wrapping u27 = 0` | N14-L352 |
| `assumed(slug, ..);` as a statement | `assume(slug, ..);` | N14-L353 |
| `delta(5K)`, `delta(360kPa)` | `5K`, `360kPa` where a type fixes the kind; else `let d: K<delta> = 5K;` | N14-L371 |
| `fixed<i16, 4>` | `sq<m, n>` / `uq<m, n>` | N14-L369 (3.5 text) |

The A-L 3.A rows "the same outside a difference slot -> `delta(360kPa)`" are replaced by the N14-L371 row.

## 6. Open points

- 3_1 line 12 and 3_2 lines 20, 21 still print `ddegC`, `dPa`, `kdPa`; 3_4 "Comparing a band" and "No nominal" still say "a fluorite `rule`". Not in this package's list; no Wave B package lists 3_1, 3_2 or 3_4.
- `ddegF` (plan section 12): with kind-from-type the fit is an offset-0 Fahrenheit-size unit, Rankine (`degR`, 5/9 K). Needs a units.tsv row and a decision; not written into 3.4.
- 3.7 programs were written from the section 3 contract while B-Q, B-G, B-C, B-H, B-F were editing. To re-read against the landed product text: quartzite `runtime { ..board.runtime }` and `pins.unused: .pull_down` (G.0c still showed `unused pins:` and a full `runtime`); galena `target: lattice.ice40up@0`, `from: power_on`, the `budget` keys on iCE40, and `+%=` on a `wrapping` state; hematite file-level `policy { ..std.policy, waivers: 1 }`; cuprite `testpoint tp_gnd: Probe { ..tp_v5, net: gnd }`.
- `tools/grammar`: `<FACT>` loading, CST checks 14 and 15 and the `case` exception of check 7 are specified, not implemented. If a built-in seed case accepts a trailing `source "..",` entry it must flip (none failed in the run below).
- lithos 4_6:122 and 13_9:167-172 ("proved" for the refuted fluorite 8.2 example, plan section 12) are B-L2 files; untouched.
- `when <axis>.<point>` as the selecting word is stated from the audit example (`when build.left`); cuprite 7.4 is the owner of its legality.
- A package cannot add fact words in v0. A vendor profile with a fact `std` lacks waits for a std release; say if that is too tight.

## 7. What was run

`python -I tools/grammar/check_grammar.py <scratch tree>` with the edited grammar.ebnf.md, 3_3..3_7 and the registry tsv files:
closure 128 rules, 0 undefined, 0 unreachable, 0 left-recursive; seed cases 192/192; step 6 rows 17/17.
With the registry as it is in the worktree: 16 of 17 tagged fences of 3.3..3.7 parse; the one refusal is the galena
`regmap` fence of 3.6 (`status: Status ro;`), which needs the `ro rw wo w1c` fact rows. With those rows added in the
scratch copy: 17 of 17. A scratch file with `require part_temp u1: ..`, `axis ..`, `case:` keys, a chain-node
`source`, a typed-noun spread, `mode m case a.b case c.d { }` and `let d: K<delta> = 5K;` parsed after adding
`case` and `axis` rows. This is not the repository gate and covers no other chapter and no conformance corpus.
