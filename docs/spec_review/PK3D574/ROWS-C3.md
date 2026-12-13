# Ticket ~PK3D574, package C-3: cards, conformance, board_study respelling; grammar-tool items
Status: current

Registry merge of the same ticket: [ROWS-C12.md](ROWS-C12.md).

Scope: conformance/**, board_study/**, tools/grammar/**, docs/spec/*/cards/**. Not edited: docs/spec/lithos,
docs/spec/quartzite (non-cards), docs/notes, registries. No git write; no gate of the handoff's _work/ ran.
Sections 4 to 6 are the per-product fork reports (G, HF, CQ), kept as written.

## 1. Gate counts

`python -I tools/grammar/check_grammar.py docs/spec --corpus conformance`:

| Run | blocks | pass | new_fail | spec/cards BLOCKS (cup, flu, gln, hem, qz) | CORPUS (cup, flu, gln, hem, qz) |
|---|---|---|---|---|---|
| before (worktree base 9cf3fed) | 2814 | 2742 | 72 | 400/408, 128/128, 226/237, 137/143, 200/203 | 414/414, 117/117, 297/314, 126/132, 675/696 |
| after, spec as is | 2831 | 2619 | 212 | 356/408, 128/128, 204/241, 143/145, 198/203 | 369/416, 119/119, 273/318, 133/135, 674/696 |
| after, with the section 2 edits on a scratch copy | 2831 | 2796 | 35 | 405/408, 128/128, 240/241, 143/145, 198/203 | 416/416, 119/119, 318/318, 133/135, 674/696 |

The rise in the middle row comes from the corpus now using spellings that the spec has decided (N14-L351 register
row, GA-40 port records, N14-C118 `unused {..}: nc`, `case`) but the registry and PEG do not load yet. With the
section 2 edits, 35 failures remain, and the
corpus has fewer failures than before (72 -> 35). Seeds 192/192 and step 6 17/17 in every run.

`tools/gates.py docs/spec --conformance conformance`, before -> after: codes_lint unregistered 81 -> 85,
link_check escapes_root 0 -> 3, and conformance_lint `missing` 8 -> 5. The new codes_lint cites (`Q84423`,
`Q94421`) and the 3 escaping links (`../notes/toolchain_design.md`, `open_questions.md` in lithos 14.3 and
quartzite 29.5) come from the concurrent lithos/quartzite edits, not from this package. codes_index,
ascii_check and keywords_check rc=0. conformance_lint `differential_required_missing` stays at 7 and
`unregistered_code` at 1.
tools/grammar unit tests: 3/3 OK (new `test_load_facts.py`).

## 2. Grammar items: tool done; spec and registry edits proposed (owners: lithos editor, C-2)

Tool (tools/grammar, done):
- `check_grammar.py`: `<FACT>` loader `load_facts` reads `lithos/registry/facts.tsv` (N14-L354) and adds
  fact words to `<CLAUSE>`, scoped by a `product` column when present. It prints `FACTS rows=`. The galena regmap
  CST seed switches to the shared register row order once facts load. CST check 14 is not implemented.
- `cst_checks.py` check 3: a brace inside a `param` (port attribute record, galena 6.3, GA-40) is a record
  (`,` entries), not the module body.

Spec (grammar.ebnf.md, outside this scope; verified on a scratch copy):
- `param := ".." [postfix] | refuse_underscore | !SUBJECT LABEL ":" type clause* [brace] &("," | ")") | arg`
  (adds `[brace]`: the port attribute record, 6.11 `hb: bool at async(hb) { role: .heartbeat }`, 6.12
  `trip_irq: out bool { irq: .level, clear: .. }`).
- `type_post := type_prim ("at" ("async" "(" NAME ")" | NAME) | ..)*`. With NAME tried first, `at async`
  consumes `async` as a domain name and leaves `(hb)` behind, so any param that has `at async(..)` followed by a
  record fails. This is an ordered-choice defect.

Registry (C-2):
- New `registry/facts.tsv` with at least the access group `ro rw wo w1c`, and removal of the galena `qualifier`
  rows `rw ro wo w1c`. This clears galena 6.8 (3 fences), 6.12 and lithos 3.6:234.
- cuprite and quartzite `unused` head rows change from `naming` `named` to `either`. This clears the cuprite
  7.19 (3) and 7.6 fences, quartzite 16.3, and the lithos 14.5 fence `unused { .. }: nc;` the toolchain agent
  reported. The spec defines the form (N14-C118) and the PEG already parses it, so no tool change is needed.
- Still open after that: cuprite `axis` head (7.4), `case` clause (cuprite 7.3, cuprite cards, quartzite s19,
  s20, C53709), hematite `contact` head (15.5, 15.5a and two examples), quartzite app G:235 (also failing on main).

## 3. conformance/lithos (parent)

- `R26326_fit_escapes_envelope__fluorite`: `360kdPa` -> `360kPa`, `8kdPa..=12kdPa` -> `8kPa..=12kPa` (N14-L365).
- `R26320`, `R26324`, `R26329`, `R26332`: `q<` -> `sq<` in sources and cards (12 sites, N14-L369, GA-52).
- `slice_bldc` out_1, out_2, out_3a: row ids `cuprite:esc_a.temp_assumed.<x>` -> `cuprite:esc_a.part_temp.<x>`
  and the proof id or path segment `thermal_intent.part_temp` (3.6 row id `<subject id>.<row_kind>[.<subject>]`,
  N14-L346). The `request_hash`, `hash` and `self_hash` values in out_3a/edits.patch were not recomputed. They
  are stale if they were ever computed, and K7 needs a tool. lithos 14.5, 4.6, 10.1, 13.x still print the old
  ids (B-L2 note).
- The six `T504xx`/`T50805` board copies of esc_a were respelled by fork CQ (byte-identical to each other).
- Galena-in-cuprite cases `C53722_dead_time_unproved__galena`, `C53808_panic_path_unproved__galena` and their
  cards (cuprite CARDS, C53810/C53811 card.md): `role heartbeat` -> `{ role: .heartbeat }`, regmap rows in the
  N14-L351 order.

Reported, not bent:
- `T50805_lowering_field_missing` keeps `fp_env.libm`. N14-L390 replaces it with the `fp_env.elem` list, but
  11.11 and 11.5 still print `libm`, and no `elem` row format (function, `impl`, `basis`) is printed that the
  accept manifest could carry. Respell once 11.11 and K19 print the form.
- `hash/vector_k7_01.json` sources `5ddegC`, `9ddegF`, `1ddegF` and `hash/composite_vector_01.json` `ambient`:
  kernel vectors copied byte for byte from the spec vectors (2GJAT8A). Retire them when the spec vector files and
  units.tsv drop `ddegC` and `ddegF` (`degR` row still missing, N14-H79).
- The `ddegF` replacement (`degR` or `K`) has no units.tsv row yet.

## 4. Fork G: galena

### C-3 fork G: galena cards and conformance respell (ticket ~PK3D574)

Scope edited: conformance/galena/** and docs/spec/galena/cards/CARDS.md only. No git, no frob.
Scripts (scratchpad/c3g/): examples.py (re-copy _examples from the spec), listing.py (6.11.2 listing
cases + fabric fixture), respell.py (regex respell + expect.toml `at` remap), syncat.py (copy moved `at`
into CARDS.md and card.md), prose6.py (line refs of the six listing cards).

#### Applied

| Item | Count (sources + CARDS fences + card.md fences) |
|---|---|
| _examples re-copied from current spec fences; index.toml `line` updated | 17 files changed of 34 (file names keep the old `_L<n>` id; 6_7 L98 is now line 141, L120 line 163, others +-2) |
| 6.11.2 release-half cases re-copied from the current listing (C53701, C53703, C53807, G22304, G70303, T20202), one-line edit re-applied in the new spelling | 12 files; release half is now lines 1..177 (was 176) |
| fabric fixture `_fixtures/fabric/src/fabric.gln` re-copied from 6.11.2; 52 identical case copies replaced | 53 |
| fabric clock entry -> `{ from:, pll:, buffer: }` | 67 |
| fabric reset entry -> `{ from:, sync:, stages:, stretch: }` | 70 |
| interface field clause chain -> attribute record | 30 |
| trailing `source "..",` -> `} source "..";` (N14-L347) | 12 |
| `q<` -> `sq<` (GA-52) | 123 |
| regmap row -> `name [@ off]: Type access [= v] [in r] facts;` (GA-49) | 89 |
| port `role x` -> `{ role: .x }` (GA-40) | 20 |
| `mem` clause chain -> record (GA-40) | 12 |
| `pipe` head -> `module .. latency n ii m` (GA-45) | 18 |
| `relax .. for path a -> b` -> `require multicycle(a -> b, n) when g` (GA-47) | 6 |
| `noreset init v` -> `= v noreset` (GA-46) | 3 |
| store mode `wrap` dropped; every site already steps with `+%=`, so plain `T` (ordered counter, GA-48; G60101 compares `c <= 9`, `wrapping` would be `R25214 wrap_ordered`) | 34 |
| `profile: verilator` -> `profile: galena`, carry file `foc_current_sim_manifest.json` | 6 |
| expect.toml `at` recomputed (and copied into CARDS.md / card.md stanzas and Expected lines) | 16 cases |
| prose: `role heartbeat`, `buffer global`, `noreset init` row, layer "(relax)" -> "(multicycle claim)" (6.13 name), G70109 inline source, six listing cards' line numbers | -- |
| new cards A116 `G70110 device_model_guard_overlap`, A117 `G70111 regfield_range_multiword` + full case dirs | 2 |
| J970NWZ conformance item 1 (G30204 card.md "at least twice as fast") | 1 |

#### Gates

`check_grammar.py docs/spec --corpus conformance/galena`: galena failing blocks (spec + cards + corpus)
27 before -> 80 after (corpus galena 231/274). Every new failure is one of the two parser items the parent owns:
access fact word after the type (`ctrl: Ctrl rw;`, no `<FACT>` loader / facts.tsv): 47; port attribute record in a
module parameter list (`hb: bool at async(hb) { role: .heartbeat }`, `irq: out bool { irq: .level, clear: .. }`): 32.
The one other is pre-existing: CARDS.md:3269 `R10320 wave_lanes_ragged` refuse fence not recognised as a card
refuse block (tool context detection). conformance_lint: G full 84, stub 0, missing 0; no galena error
(6 `refuse_over_40_lines` warnings on the listing cases, as before). Edited trees are ASCII.

#### Spec silent or wrong (reported, cases not bent)

1. 6.13 Card column for G70110, G70111 still holds the decision ids; should read A116, A117 (galena spec owner).
2. G70110: 6.10 prints no export spelling for `device_model` (regmap has `carry regmap = x.schema();`). A116 assumes a
   module with a regmap and a model exports it (6.8 "Carries and the firmware view"); span (`6:9`, second action)
   and message words are this card's choice.
3. G70111: span (the field name) and message words are this card's choice; 6.8:97 gives the rule only.
4. `LoweringManifest@1.profile` value for the galena evaluator is unnamed in 6.9 (`galena` used).
5. G90101 span: the retired `at .. via pll` clause has no single word now; span moved to the `pll:` key (3:38).
   G90102 span now starts inside `.regional(..)` (3:115); a reviewer may prefer the `buffer:` key.
6. J970NWZ item 3 (second G30204 refuse case at a less-than-twice-as-fast destination) not added: G30204 is
   prose-only (DEFECTS "Unrunnable"), and a stanza holds one `[[refuse]]` per case directory convention here.
7. _examples file names keep the stale `_L<n>` suffix (renaming would delete originals); `line =` is current.
8. GA-48 lists `wrapping uN`/`iN` only; galena `wrapping int<a..=b>` is noted as an extension in ROWS-B-G; no
   case uses it now.

## 5. Fork HF: hematite, fluorite

### C-3 fork HF: hematite and fluorite cards and conformance (ticket ~PK3D574)

Scope edited: conformance/hematite/**, conformance/fluorite/**, docs/spec/{hematite,fluorite}/cards/CARDS.md.
No git, no frob. Scripts: scratchpad/hf/xf.py (respell), hf/examples.py (example refresh).

#### Spellings applied (counts are source sites; cards fences and case files both counted)

| Old | New | Row | Sites |
|---|---|---|---|
| `<n>kdPa` | `<n>kPa` | N14-L365, N14-F71/F75 | 432 |
| `<n>dbar` | `<n>bar` | N14-L365 | 16 |
| `<n>ddegC` | `<n>K` (all in `d_temp`/`subcooling` difference slots) | N14-L365 | 12 src + 2 toml |
| `temp_assumed` (use paths, carry keys `temp_assumed_q`, messages, witness rows, prose) | `part_temp` | N14-F72, N14-C115 | 69 src + 95 toml/prose + 5 card prose |
| fluorite `rule <n>:` | `require <n>:` | N14-F64 | 10 + 1 prose |
| state key `ta: <m>` | `case: ta.<m>` | N14-F67 | 267 |
| `cool: .. cases { .. }` | `case:` on the state (F52007 case rewritten; card FL prose) | N14-F67 | 2 |
| statement `assumed(thermally_isolated, ..)` | `assume(..)` | N14-F65 | 2 prose |
| `use std.media.<m>;` (fixture rows are `.assumed`) | `use std.media.<m> assumed;` | N14-L366 | 152 |
| `use shop.example.materials as mat;` | `.. as mat assumed;` (only where `mat.` is read) | N14-H69 | 244 |
| `policy { .. }` inside `assembly` | file level, line before `assembly` (`at` lines shifted: 4) | N14-H62 | 244 |
| `heat_path h = [..]` / `from a [..] to b` | `a -> .. -> b` | N14-H58 | 28 |
| `part_temp x: b proved_by s source ".";` | `require part_temp x: b source "." proved_by s;` | N14-H60 | 4 |
| Instrument `u:`; mid-record `, source "..",` | `accuracy:`; `} source ".."` | N14-H61, N14-L347 | 8 + 8 |
| report print `proved [assumed: authored]` | `proved grade=assumed [authored]` | N14-L370 | 1 |

`at` columns re-pointed: F50206 29:24->27, H52011 39:29->30, H52012 25:44->41 (cases and card stanzas).
No `ddegF`, `dpsi`, `dPa`, `delta(` site existed in scope, so `degR` was not needed.

#### Cases

- H51701: message_contains `"+ transverse"` -> `"face normal"`; rule text per N14-H53; accept was wrong under
  N14-H53 (adding `transverse` no longer clears a face-normal component): accept now `f: [0N, 10kN, 0N]`.
- H51702 in_plane_transverse_unmodelled: stub -> full case (refuse `f: [0N, 10kN, 2kN]` without `transverse`,
  accept with `+ transverse`, `transverse_efficiency: 0.60..=0.70`; margin 0.0536 ult / 0.197 limit, derivation in
  the new card section). Stub files kept in `H51702_.../archive/`.
- F52007 demand_axis_mismatch: `cases` clause retired; refuse now `coast: { case: ta.cruise }` (mode not a heat key),
  at 6:81; card rule rewritten.
- Examples: 15 `_examples` files re-transcribed from the current spec fences (index `line`/section updated; file
  names keep their old `L<n>`); added 8.0b (L385), 8.2b (L665), 15.0b (L476).
- Fixture: `conformance/hematite/_fixtures/shop_fixture.toml` (shop.example.materials / .process: names, origin,
  kind, product form, every capability value the CARDS head prints).

#### Gates

- check_grammar `--corpus conformance/hematite --corpus conformance/fluorite`: CORPUS fluorite 117/117, hematite
  133/135 (before: hematite 126/132 incl. stubs); cards fences hematite 143/145, fluorite 128/128. Remaining 4
  (spec 15.5, 15.5a and their two examples) fail only on `contact` with no hematite head row (C-2 registry).
- conformance_lint: no hematite/fluorite finding; H full 63 stub 3, F full 54 stub 1.

#### Spec defects / silent points (reported, cases not bent)

1. hematite 4.x table row (HEMATITE_SPEC.md:132) and 10.3 (:709) still print Instrument with a mid-record
   `source "..",` entry, which N14-L347 retired; cases use `{ .. } source ".."`.
2. Fixture `Material@1` rows: the spec prints no property values (15.0 says the file overrides `cte` and
   `density`); about 20 cases (H50202, H50401, H50701, H52001-H52017 family, ...) compute over `temp_op` and read
   `cte` from the unprinted row (PLAN 9 S10 card finding). Needs printed fixture values or inline `cte:`.
3. N14-H73: nine cases bind STEP bodies (`feldspar.cad.step`): H50801, H50901, H51901, H51902, H51904, H52104,
   H52105, H52301, H52302. With no reader in v0/v0.5 their codes cannot fire (rows are `unproved:
   step_reader_absent`); needs a tier or a decision. Not changed.
4. fluorite: rows read by full path with no `use` (`derived std.pumps.band`, fittings, Colebrook) have no line to
   carry `assumed` (ROWS-B-F 7, open); only `std.media` imports were marked.
5. `F52007` old mode "state not in boundary.states" has no case after the change; the "alias bound twice" mode
   has no case.
6. conformance/lithos/differential/{hem_enclosure_noclaims, flu_loop_noclaims} and conformance/lithos sources
   were not touched (outside scope); lint still lists them under differential_required_missing.

## 6. Fork CQ: cuprite, quartzite, board_study

### C-3 fork CQ (cuprite, quartzite, board_study) -- ticket ~PK3D574

Scope edited: conformance/cuprite/**, conformance/quartzite/**, docs/spec/cuprite/cards/CARDS.md,
docs/spec/quartzite/cards/CARDS.md, board_study/** (sources only; findings .md left as history), plus the six
byte-identical conformance/lithos/T5040{5,7}_*, T50805_*/{accept,refuse}/board/esc_a.cup (parent request; still identical).
No git write, no frob. Scripts (scratchpad): c3_respell.py, c3_layout.py, c3_pass3.py, c3_esc.py, c3_examples.py.

#### Done

- Mechanical respell (source files; md: fences and backtick spans only): `ambient{temp:}` -> `boundary{temp_amb:}` (626),
  `board.ambient.temp` (16), `ground g {}` -> `ref g: ground {}` (374), `no_connect {}` -> `unused {}: nc;` (162),
  `bridge b: half_bridges(..)` -> `inst b = std.half_bridges(..)` (215), `fault_recovery` folded into `recovery:` (22),
  `bridge_off` -> `off(<bridges>)` (212), `hard_fault(b)` -> `hard_fault b: off(b)`, `require duty_max c: <=` (44),
  `require drive_limit`, `require part_temp p: <=` (70) and ids `temp_assumed` -> `part_temp`, `require dead_time: margin >=`,
  `cal: { driver: { at:, hold: }, zero_current: {..} };`, `valid: { k: r }` (46), boot `boot <part> {}`, `register(..)`,
  `fixed -> .s`, `debug: <kind>`, `strap(.., levels:)`, facet `internal_nodes` -> `paths` `join` rows; quartzite reactions
  `on .fault/.error/.init_error/.storm ->`, `restart(max:, within:)`, `count(c, consecutive:)`, `alive:` in the action,
  `on .fault -> init`, `state .. = v on [..] -> init`, `fn f(..) inside interrupt`, `mode .. case pm.x`,
  `assumed(benign, ..)`, `hyst(on:, off:)` + `.feed(..)`, `4ddegC` -> `4K`, `angle(marks:, gap:)`, `rate ..=r`,
  `tick: periodic(..)`, `init: [..]`, register row order, `sensor .. adc ..` -> `let n = <ch>.sense(..)` (26),
  `unused pins:` -> policy `pins.unused: pull_down`; retired trailing entry `source "..",` (only where the previous line
  ends with `,` or `{`; a `source` line after a value is that value's clause and stays).
- N14-C133: `layout: none source "case fixture";` added to 305 case boards, 23 board_study boards (upduino_v3_sj16 has no
  derating line, not touched).
- Every expect.toml `at` remapped through the edit (125 + manual C53706 x2, C53713, C53714, C53727); 419 `at` tokens
  re-checked against the old token (remaining differences are statement-start renames only).
- message_contains: `no_connect` -> `unused`, `ambient` -> `boundary`, `fault_recovery` -> `recovery`, row ids.
- esc_a: _fixtures/esc_a, C53728/29/30 (accept = fixture, refuse = one-line mutation), _examples/invalid/7_19_esc_a.cup
  re-taken from cuprite 7.19 (std.chopper with q_br FETs, one power_mode line); index lines 250-408 -> 393-552.
- _examples re-synced from their spec fences: quartzite 32 files, cuprite 2 (+ index lines); s20_063 has no match.
- cuprite CARDS.md: all 604 case fences re-synced from the conformance files they mirror.
- New: conformance/cuprite/C50103_internal_node_split/ (was in CARDS, directory missing).
- New: conformance/cuprite/_fixtures/pkgs/lib.generic/facets.cupp (`led_green_0603`, `hdr_2p` from 7.3b).
- Card prose: Q34706, Q37208, Q07104, Q34004, Q34426, Q34713, Q34815, Q25604, C53717, C53727, C50101__internal_node; quartzite
  CARDS prelude (`pins.unused` in the policy line).

#### Gates

`check_grammar.py docs/spec --corpus conformance/cuprite --corpus conformance/quartzite`:
- before (main-equivalent, from the full run): cuprite corpus 414/414 (408 + 6 lithos esc_a), quartzite 675/696 (incl.
  lithos .qz), cuprite cards 365/366, quartzite cards 52/52.
- after: cuprite corpus 361/408, quartzite 627/642, cuprite cards 320/366, quartzite cards 52/52.
- after, on a scratch registry with two C-2 rows (`unused` head `naming either` for cuprite and quartzite; a `case`
  clause row for cuprite and quartzite): cuprite corpus 408/408, quartzite 630/642, cuprite cards 365/366.
  So every new failure is C-2: `unused {..}: nc;` (47 corpus, 45 cards) and `mode .. case pm.x` (3).
- Remaining quartzite 12 corpus failures predate this package (Q10339, Q19901, Q20307, Q20308, Q20315, Q25404 x2, Q26007,
  Q26403, Q28502 x2, _examples app_g_113 = app G fence that fails on main).
- conformance_lint: missing 5, differential_required_missing 7, unregistered_code 1 (Q10401, retired; not mine);
  warnings refuse_over_40_lines (esc_a refuse copies, as before).
- ASCII: 684 changed files, 0 non-ASCII.

#### Not done / spec wrong or silent (report, case not bent)

1. cuprite CARDS.md:606 (`fx_` resistor-array facet): `elements: [(a1, k), (a2, k)]` is the form cuprite 7.3b (l.213)
   prints, but the shared PEG has no tuple value (grammar.ebnf.md `destructure`: "there is no tuple type or value").
   Spec/grammar conflict: needs a decision (list-of-lists, or a tuple production). Left as is.
2. `cuprite:blinky@r1` / `@r2` (quartzite App G G.0, lithos 1.7): the paragraph names no MCU part or facet, no package, no
   LED, resistor or supply parts; the fixture cannot be written without inventing them. Not created.
   `_fixtures/blinky_r1/`, `_fixtures/blinky_r2/` stay absent (CARDS report cases g0a..c name them).
3. lib.generic: 7.3b places `mounting_hole_m3` and `cable_2c_12awg` in the package but prints neither; listing hashes
   are abbreviated (`3b7e..a41c`), written as `sha256: generated` (the lib.example convention).
4. Retired-spelling conformance cases (one per 3.A row): not written; the kernel retired-spelling code (N14-L358) is not
   allocated yet (C-1/C-2). The 50 refuse files of `spelling_*` cases were deliberately left in old spellings.
5. Q34815 `message_contains = ["crank", "max_rate"]` and CODES text still say `max_rate` / `domain speed` (C-2).
6. Stub cards Q347xx, Q34313, Q34235/36 explain in prose why no source exists, naming retired words; left as history.
7. board_study semantic re-checks of 5E5KJS4 l.58 (switch nodes, ULPI arrays, rgb_din, LIN RX, Rs422 cross, Signal.in,
   dc_ups `from: source`) not done: not a respelling. atmega32u4_proto now writes `register(bootrst, reset: 0)`, but
   N14-L166 says AVR fuses are never an option word: that boot line needs a pilot decision.
8. cuprite _examples/index.toml keeps the file name `valid/7_3_temp_assumed.cup`.
