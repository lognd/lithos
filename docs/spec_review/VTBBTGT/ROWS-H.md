# ROWS-H -- package P-H (ticket ~VTBBTGT)
Status: current

Scope edited: docs/spec/{cuprite,galena,hematite,fluorite}/**, conformance/**. tools/grammar/** read and run,
not edited (no grammar change was needed). Inputs: audits r4 newbie, compact, poll_results, pessimist.
Row numbers N14-C151 and N14-C152 are proposed; the registry merge assigns or renumbers them. Rows marked
MERGE are edits to files outside this package (DECISIONS.md, CODES.md, lithos registry, quartzite cards).

## 1. Decision rows (for DECISIONS.md; MERGE)

| Row | Text | Reason | Where |
|---|---|---|---|
| N14-C151 | No tuple value in a cuprite facet. `elements: [p1 <-> p8, p2 <-> p7]` (the pin-pair value a `mate_table` uses, pair in role-pin order) replaces `elements: [(p1, p8), ..]`; a pair row is `pins: [a, b]` (a two-pin list, read `V(a) - V(b)`) and replaces `pins: (a, b)`. A multi-element diode or array writes `elements` only, never `paths` rows for the same elements (the `bat54c` excerpt is now `elements`). `elements` keeps two value shapes: a count in a `generic.resistor` spec, a pair list in a facet. Amends N14-C78, N14-C87. | r4 compact rank 2 and 3: `(a, b)` had no production (the shared PEG has no tuple; a product grammar may add no bracket form) and was the one standing spec/grammar conflict; four spellings of a pin pair | cuprite 7.3, 7.3b, 7.5, 7.22, cards |
| N14-C152 | Fixture facets under a real part name carry the identity only: `mpn: "FX-.."`, `maker: "fixture"`, a fixture `document` with `sha256: generated`, the pins the examples wire, fixture numbers chosen so the spec's worked numbers hold; no vendor number is asserted. The 7.19 `sensor_board` facet set is written in `conformance/cuprite/_fixtures/pkgs/`. A connector family facet lists the positions of its largest member; `<facet>.<gender>(n)` takes positions 1 .. n; `n` above the list, or a count on named positions, is `C51301 facet_mismatch`. | r4 newbie B1: the one printed STM32G4 board could not be checked; 7.3b "What ships" claimed packages that did not exist | cuprite 7.3b, 7.19; conformance/cuprite/_fixtures |

No new diagnostic code. `C51301 facet_mismatch` gains one trigger (N14-C152): CODES.md and 7.18 text MERGE if the
registry lists triggers.

## 2. What changed, by item

### 2.1 sensor_board checkable (newbie B1)
- New fixtures (FIXTURE VALUES, marked in each header): `lib.ti.tps63001drcr`, `lib.bosch.bno055`,
  `lib.jst.ph`, `lib.tag_connect.tc2030`, `lib.generic.mounting_hole_m3`, `lib.generic.cable_2c_12awg`;
  `lib.st.stm32g474ceu6` gains `vbat`, `pa5`, `pb3`, `pb7`, `pb9`, `i2c`, `boot`, `debug` rows;
  `lib.st/stm32g474.qzf` (firmware facet; parses under the `qzp` tag).
- Currents chosen to reproduce 7.11 Battery life: run rail parts 31mA..=73.46mA (u2 23..60, u3 8..13.46),
  sleep 0.18mA (u2 0.132, u3 0.048); regulator `v_out` 3.220V..=3.366V, `eta` 0.85..=0.95, `i_q` 0.02..0.05 mA.
- 7.19: `u2.vref_p` added to rail `v3v3` (the facet has the pin; it was unconnected); fixture paragraph rewritten.
- 7.3b What ships: lists what is written and what is not; fixture-value rule; BLDC "not printed" sentence corrected.
- `_examples`: `valid/7_19_sensor_board.cup` (v0 listing, new), `invalid/7_19_sensor_board.cup` (now the v0.5
  fence), index.toml entry (the old line range 66-197 was stale). conformance/cuprite/DEFECTS.md D20, D22 to D24.
- NOT closed: (a) `stm32g474.qzf` cannot carry `board.runtime`, `board.vrefint`, `board.reset_cause`, the sleep
  table, `revision_id`, interrupts or IP-block register files: no quartzite section prints the facet form for
  them. Quartzite owner: print those forms (16.1, 20.4, 12.2), then the fixture can be finished. Until then
  First programs 1 (blink) resolves `board.led` and the board, not the runtime spread. (b) no `bno055.qzf`
  (quartzite 12 prints it with retired `fixed<i16, 4>`). (c) the KiCad layout file is not in the tree.
  (d) facet keys the spec names but never prints (`regulator.eta`, `i2c`, `i2c_target`, mounting-hole
  `feature`/`d`/`conductive`, a clamp-current row for `leak_allowed`) follow the lib.fx forms: 7.3 should
  define them (DEFECTS D22).

### 2.2 7.3b pair form (compact 2, 3)
`(a, b)` removed everywhere: 7.3b, 7.3 (4 sites), 7.5, 7.22, cuprite cards (2 `elements`, 4 `pins`), lib.fx
(6), lib.example (2). Gate: cuprite spec blocks 407/408 -> 408/408; the `owner_edit_pending:nov14-r1` failure
at cuprite cards line 91 is gone.
- MERGE: delete the row `cuprite\cards\CARDS.md 91` from docs/spec_review/PK3D574/grammar_baseline.tsv.
- MERGE: DECISIONS.md N14-C78 and N14-C87 wording (`(a, b)` -> the forms above).

### 2.3 Poll fixes needing no owner decision
- S5.1 `sq<3,12>`: galena 6.2 now says the arguments are bit counts, never a range, and that `sq<m,n>` is not
  ARM/TI `Qm.n` (`sq<3,12>` = Q2.12; 16-bit Q3.12 = `sq<4,12>`; add one to `m` when copying); 6.11 first use
  carries width and range in its comment. The respelling options (a)/(b) of the poll stay an OWNER decision.
  MERGE: the same two sentences belong in lithos 3.5 rule on fixed point and the GLOSSARY `sq` row.
- S9.6: hematite 15.0 says the `assumed` import and `waivers: 1` are one fact (budget spent, not spare).
- S7.5: 7.19 First board comments say `derating: none` / `layout: none` are decisions that block no release
  (and what does). `_examples/valid/7_19_blink.cup` synced.
- S9.5: 15.0 `paths: none` line carries its meaning as a comment (no third spelling). Example copy synced.
- Not done (owner): waiver list (S9.6/S3.7/S2.4), `let d = 5K` refusal (S11.7), `none` respelling (S7.5),
  `Saturating` (S4.2), `over every power_mode` (S2.2). Not in scope: `R25413` fix-it text `write y.rel`
  (lithos 4.11; MERGE), 3.4 `div_rss` under `correlated` (lithos).

### 2.4 Stale cards and text
- H52002 (and the same defect in H52001, H52003, H52004, H51201): 10 `stack .. = gap(..)` lines in hematite
  cards and the 10 matching `.hem` case files gain `over boundary.temp_op` (N14-H70; each assembly declares
  `temp_op` and `temp_ref`). `at` positions unchanged (line start).
- hematite 15.0 and fluorite 8.0: `[assumed: authored]` -> `grade=assumed [authored]` (N14-L370).
- Q26501, Q26502 conformance copies (`card.md`, `main.qz`): `fixed<i16, 11>` -> `sq<5, 11>`; `at` columns
  unchanged (col 11, before the type).
  MERGE (quartzite agent): the same respelling in docs/spec/quartzite/cards/CARDS.md Q26501/Q26502, and the
  other conformance files that still write `fixed<..>` (C53701, Q20307, Q20309, Q25505, lithos T50405,
  T50407, T50805): not touched, since a column after the token may shift and Q25505 is about the spelling.
- C53904: cuprite 7.18 is already correct. MERGE: CODES.md row `C53904 thermal_intent_refuted` still says
  `temp_assumed` twice; copy the 7.18 template (`part_temp`).

### 2.5 `^` stays xor; powers are `pow(x, p/q)`
- hematite 7.x: lug interaction, Walker (N14-H78 text), Basquin `N`, `L10` written with `pow(..)`; one
  notation sentence at the power rule. fluorite: valve `Re_v`, the nominal `curve:` example, package
  `head_hi`/`head_lo` strings (cards, part2, conformance std_fixture.toml, F50501 card.md).
- Integer squares in worked arithmetic (`(30A)^2 x 2.4mohm`) stay as hand notation; the note says so.
- MERGE (lithos agent): 4.3, 4.7 and N14-L386 wording; DECISIONS N14-H78 prints `(S_a / S_max)^gamma`.

### 2.6 Duplicate constructs
Merged (no expressivity lost): tuple vs `<->` vs list (2.2); `bat54c` written two ways (now `elements`).
Not merged, with reason:
| compact item | Why not here |
|---|---|
| 4 resistance vs conductance (`r` edge, `h_contact`/`r_contact`) | loses the name cue; owner pick |
| 6 galena fact `in` | lithos/registry/facts.tsv row; MERGE: drop the row (the kernel `in` clause already parses it) |
| 7 galena `reset_on` vs `on .e -> reset` | GA-49 is a decided row; every regmap and state line of 6.11 uses it; needs a decision row |
| 8 K34 `source("..")` | CANON edit |
| 10 hematite "old text stays legal" pairs | B-H 4 kept them on purpose; owner |

## 3. Run
`python -I tools/grammar/check_grammar.py docs/spec --corpus conformance --quiet` before and after:
blocks 2831 -> 2833, pass 2809 -> 2812, new_fail 22 -> 21 (the cuprite cards block now passes; the 21 left are
galena cards 3264 `R10320` and 20 quartzite, none in this package). Corpus cuprite 416 -> 417, qzp 11 -> 12,
all pass. `tools/grammar/tests`: 3 tests OK. `.cupp` files are not read by the gate; the eight fixture
packages were parsed once as one `cuprite` fence in a scratch copy (pass). No `_work/` gate ran. Nothing was
compiled: no toolchain exists, so "checks" means by hand against the spec.
