# DAGZFH1 -- spec r3 wave B: compaction and admission (index and integration record)
Status: current

Ticket ~DAGZFH1, r3 plan Wave B. Seven packages edited docs/spec in parallel in one worktree; each
wrote its decision, code, registry and retired-spelling rows in its own file. Wave C applies them to
DECISIONS.md, CODES.md, CANON, keywords.tsv, 3.A, the decision indexes, cards and conformance; none of
those was edited here.

| Package | Rows | Files |
|---|---|---|
| B-L1 lithos syntax | [ROWS-B-L1.md](ROWS-B-L1.md): N14-L346..L355, L371 | lithos 3.3, 3.5, 3.6, 3.7, grammar.ebnf.md |
| B-L2 lithos rest | [ROWS-B-L2.md](ROWS-B-L2.md): N14-L356..L364, L370, L380..L385, M230..M232 | lithos 1.5..1.7, 4, 10, 13, 14, READMEs |
| B-C cuprite | [ROWS-B-C.md](ROWS-B-C.md): N14-C108..C145, M233 | cuprite 7.1..7.21 |
| B-G galena | [ROWS-B-G.md](ROWS-B-G.md): GA-40..GA-51, GA-53, GA-54 | galena 6.0..6.16, README |
| B-Q quartzite | [ROWS-B-Q.md](ROWS-B-Q.md): N14-Q186..Q213, M234 | quartzite, every group |
| B-H hematite | [ROWS-B-H.md](ROWS-B-H.md): N14-H57..H72, M235 | hematite |
| B-F fluorite | [ROWS-B-F.md](ROWS-B-F.md): N14-F63..F75 (F-D117..F-D128), M236 | fluorite |

## 1. Integration edits (after the seven packages)

Seams between packages, fixed in the text:

| Seam | Was | Now |
|---|---|---|
| carrier-set bank supply | galena 6.15 named "the cuprite port field" with no name | the `v_oc` band of the module's `Power.dc.in` port role (cuprite 7.2, N14-C142), exported as `board_netlist.io_banks.<bank>.vccio` |
| `cases.max` default | 4096 (cuprite 7.4) | 1024, provisional (decisions_overnight S13); no check was made that every 7.19 board fits |
| FPGA payload | quartzite 19.3 read `galena:top.bitstream` as a carry; galena 6.9 says the bitstream is a blob, not a carry | `from galena:top.impl_result.bitstream`: the blob the `impl_result` carry names |
| `loaded` row | quartzite said cuprite exports `require loaded <part>: ..` | derived row `cuprite:<board>.loaded.<part>`, never written (cuprite 7.3, 7.3a) |
| `host(.., over <bus>)` | a clause-led positional argument, which the grammar does not parse | `host(<part>, over: <bus>)` in cuprite 7.3, 7.3a and quartzite 19.3 (deviation from the plan's section 3 spelling) |
| `identity:` | quartzite 16.2 kept `strap([..], levels:)`, `otp(<part>, <field>, ..)` | cuprite's value-source spellings; `level(..)` marked unusable until cuprite has a `level` value source |
| row kinds | lithos 3.6 and the grammar listed 8 kinds; cuprite 7.3a has `phase_limit` and `one_shot`, and `duty_max` takes a chain | 10 kinds in 3.6, grammar.ebnf.md and 4.6; `duty_max <chain>`; 4.6 no longer lists `speed_sync` as a row keyword |
| difference units | `ddegC`, `dPa`, `kdPa`, `dbar` left in lithos 3.1, 3.2, 4.3, 10.1, 11.4, 11.6, 1.3, 14.5, cuprite 7.14 | plain units, kind from the position (N14-L365, N14-L371) |
| `delta(..)` | quartzite 0.3, 2.3, 2.6, 7 still wrote `delta(5K)` | `let d: K<delta> = 5K;` where no slot fixes the kind |
| `temp_assumed` | row and id segment left in lithos 1.3, 1.4, 1.6, 2.1..2.6, 4.6, 10.1, 13.2, 13.7, 13.9, 14.5, READMEs | `require part_temp ..`, id segment `part_temp` (87 sites); hematite rows in 1.3 and 2.6 gained `require` |
| print form N14-L370 | `proved [assumed: authored]` in fluorite, hematite, cuprite 7.19, lithos 1.3, 1.7, 2.4, quartzite 39.5 | `proved grade=assumed [authored]` (66 sites) |
| fluorite 8.2 | lithos 4.6, 13.9, hematite 15.5a, cuprite 7.19 spoke of 8.2 only | each says 8.2 is the fan-less negative listing and 8.2b (same system, a fan) proves the rows at 97.4degC |
| file `policy` refusals | fluorite said "the kernel waiver-ceiling refusal" | `R26344 waiver_ceiling_exceeded` (count above the file's number), `M00128 policy_exceeds_workspace` (file key above `[policy]`) |
| lithos 3.7 programs | quartzite on the unprinted `cuprite:blinky@r1`, `pins.unused: .pull_down`, `Output<PA5>`; cuprite board without `layout:`; idiom row with `sensor`, `interrupt fn` | `sensor_board@b`, `pull_down`, `Output`; `layout: none source ".."`; row respelled |
| lithos 3.4 | "Case mapping" row and two bullets used the retired `cases { }` clause and fluorite `rule` | `case:` key, `require` |
| cuprite README | table rows predated the wave | 7.3, 7.3a, 7.3b, 7.4, 7.19 rows name the new sections (7.22 is Wave C-1) |
| status lines | spec README and lithos 00_README changed their `Status:` line (frob DOC003, baselined by fingerprint) | `Status:` line restored byte for byte; the new text is a `What exists today:` paragraph |
| DECISIONS.md anchors | hematite 13.1 and fluorite 5.1 headings were renamed (4 dead links) | `<a id>` anchors with the old slugs |

Grammar (lithos grammar.ebnf.md), three edits:

- `row_item`: a subject that spells a clause word and is followed by `:`, `.` or `[` is a subject
  (`require part_temp q: ..` for a part named `q`; `q` is the posture clause word).
- `tail`: `brace suffix* [":" value ";" | ";"]`, so `unused u2 { pa1, pa2 }: analog;` and
  `unused { .. }: nc;` parse.
- Retired trailing `source "..",` entries (N14-L347) and a `;` after a `valid:` record entry were
  respelled in the fences of lithos 1.3, 2.6, 11.6, 14.5, cuprite 7.13, 7.19, hematite 15.5, 15.5a;
  elisions (`{ .., `, `, ..)`) were removed from cuprite 7.3b and quartzite 12.6.

## 2. Soundness

- `on .overrun -> skip_release(..)` (quartzite 20.2, N14-Q189). The v0 RTA does not charge the second
  budget of an overrun window. Now stated: every response-time row at or below the handler's level
  prints `proved grade=assumed [waiver]` with the leaf `<program>.<handler>.overrun_skip`, never the
  bare `proved`; the bound inside an overrun window is its own row, `unproved: missing_fact
  <handler>.overrun_interference`; a row that takes no waiver (a `hard_limit` row, a cuprite
  `one_shot`, `safe_state` or `loaded` obligation) whose proof reads such a response time is
  `unproved`. Open for the owner: whether the reaction should exist (ROWS-B-Q section 8 item 1).
- Bringup third class (quartzite 27.3a, N14-Q187, Q188, Q198). Now stated: a row that reads a default
  is grade `sketch`; a claim that would read a skipped check (alias, clipping) is `unproved:
  missing_fact`; a response-time row whose `Q34501` or `Q34502` was downgraded is `unproved:
  bound(<row>)` and no `Proof@1` with outcome `proved` is emitted for it or for a claim that reads it.
  Open for the owner: whether bringup may relax a timing refusal at all (ROWS-B-Q section 8 item 4).
- Dropped rules. Of 496 diagnostic codes on removed lines of the diff, none is left uncited outside
  the registries. One file shrank by more than 30 bytes: lithos 3.7 (the first programs were replaced,
  N14-L355; 19 idiom rows were respelled, read by their first cell only). Not checked: rules that carry no
  code and were reworded inside a long line.

## 3. Gates, this worktree against main

| Gate | main | this ticket | Cleared by |
|---|---|---|---|
| `tools/codes_lint.py` | pass | 72 cites of 31 unregistered codes (list below) | C-2 |
| `tools/codes_index.py check`, `link_check.py`, `ascii_check.py`, `keywords_check.py` | pass | pass | -- |
| `tools/conformance_lint.py` | 7 + 8 + 1 findings | the same 7 + 8 + 1 | C-3 |
| `tools/grammar/check_keywords.py` | `glossary_missing=1` | `glossary_missing=1 unregistered=15` | C-2 |
| `tools/grammar/gen_keywords.py --check` | differs 202 | differs 202 | C-2 |
| `tools/grammar/check_grammar.py --corpus` | see section 4 | see section 4 | C-2, C-3, one tool item |
| `grimble check` | ok, 0 findings | ok, 0 findings | -- |

Unregistered codes (each has its row in a ROWS-B file): `C53118`, `C53119`, `C53816`, `C53817`,
`M00128`, `Q06111`, `Q20318`, `Q20319`, `Q25612`, `Q25613`, `Q25714`, `Q27215`, `Q34030`, `Q34436`,
`Q34437`, `Q34438`, `Q34714`, `Q34715`, `Q34716`, `Q34717`, `Q34818`, `Q34819`, `Q37225`, `Q37226`,
`Q43019`, `Q43020`, `R10213`, `R10214`, `R20202`, `R25907`, `R25908`.

Unregistered keywords (check_keywords): hematite `accuracy`, `straightness`, `circularity`,
`cylindricity`, `parallelism`, `angularity`, `profile_line`, `profile_surface`, `circular_runout`,
`total_runout`; fluorite `case`, `thermally_isolated`, `r`; quartzite `case`, `arms`.

No registry file was edited: `lithos/registry/` is outside the ticket scope.

## 4. Grammar gate residue

`check_grammar.py docs/spec --corpus conformance`: main `rules=127 blocks=2787 pass=2763 new_fail=24`;
this ticket `rules=128 blocks=2813 pass=2741 new_fail=72`, seed cases 192/192 and step 6 rows 17/17 on
both. Not passing and not expected to fail, main against this ticket: spec fences 1 and 18, card fences
2 and 10, corpus files 15 and 38 (6 more corpus files are expected failures on both).

Spec fences that fail and what clears each (verified on a scratch copy of the registry with the rows
named here added: all but the two marked "tool" then parse):

| Fences | Cause | Cleared by |
|---|---|---|
| cuprite 7.19 (3), 7.6 (1); quartzite 16.3 (1) | `unused { .. }: nc;`: the `unused` head row must be `naming` `either` | C-2 |
| cuprite 7.4 (1) | `axis` has no cuprite head row | C-2 |
| cuprite 7.3 (1); quartzite 19.4 (1), 20.6 (1) | `case` has no clause row (cuprite, quartzite); `arms` no head row | C-2 |
| hematite 15.5, 15.5a (2) | `contact` has no hematite head row | C-2 |
| galena 6.8 (3), 6.12 (1); lithos 3.6 (1) | access words `rw ro wo w1c` after the type: fact rows (`<FACT>` is specified, not loaded by the tool) | C-2 and the `<FACT>` loader |
| galena 6.11 (1), 6.12 (same fence as above) | port attribute record in a module parameter list (`hb: bool at async(hb) { role: .heartbeat }`, GA-40): no `param` production takes the brace, and CST check 3 reads a record there as rows | tool: grammar `param` and CST check 3; not a registry item |
| quartzite app G (1) | fails on main too | not this ticket |

Corpus and cards: every new failure is the retired trailing entry `source "..",` (N14-L347): 17
galena and 6 hematite corpus files, 4 galena and 4 hematite card fences. C-3 respells them.

## 5. Left for Wave C and after

- C-1: every ROWS-B file; CANON K1, K4 (`galena -> quartzite` image blob, `quartzite -> cuprite`
  settings, quartzite -> galena band), K61 (`part_temp` id segment); cuprite 7.22, galena 6.16,
  quartzite s33.
- C-2: the 31 codes, the 15 keywords, the head, clause and fact rows of section 4, `std.rows` with 10
  kinds, units.tsv (`ddegC`, `dPa`, `dbar`, `ddegF`), keywords.md regeneration, 1.5.
- C-3: cards and conformance respelling (trailing `source`, `temp_assumed` ids, print form,
  quartzite `sensor` and reaction words, galena register order, fluorite `rule` and `cases`).
- Not assigned to any package: the listings of lithos 1.3 (tour), 2.6 and 14.5 (vertical slice) still
  use retired spellings the gate accepts while the registry holds the old words (galena interface
  clause chains `io_standard lvcmos33`, cuprite `ambient { }`, `ground gnd { }`, `no_connect { }`,
  `boot { .. option_bytes(..) }`, quartzite `sensor ..`, `unused pins:`, fluorite `cases { }`). They
  mirror examples/ and conformance/lithos, so they should move with C-3.
- Not verified: lithos 13.9 keeps the fan-less 8.2 numbers as its worked refusal (stated there); the
  `cases.max` fit of the 7.19 boards; any gate over the new `<FACT>`, check 14 and check 15 rules.
