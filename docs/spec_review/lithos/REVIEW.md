# Spec review: lithos umbrella and regolith kernel (ticket ~ST650DQ)

Status: current

Date: 2026-12-12. Slice: `docs/spec/lithos/` plus its agreement with `docs/spec/CODES.md`,
`DECISIONS.md`, `GLOSSARY.md`. Priority: what blocks the 0.1 vertical slice (14.5) and the
conformance runner (11.11). Rule of the handoff, section 3: a finding has a scenario from the
text as written, and the edit prefers deletion. Items of `docs/notes/KNOWN_GAPS_r51.md` are not
repeated. The spec was not edited.

Severity: S0 design cannot work; S1 contradiction, unimplementable rule, missing owner, unsound
claim; S2 everything else (brief).

## 0. Coverage (read this before trusting the counts)

The slice is about 2.5 MB; it was not all read.

- Read in full: 14.5, 11.11, 4.6, 11.15, the T30 / T43 rows and sections of 14.3, 14.1.7.
- Read in part (targeted greps): 10.1 (identify, seal, adopt, readonly compare, release recipe),
  10.2 (manifest tables), 11.2, 11.3, 11.4, 11.5, 11.8, 4.8, 4.11, CANON K1, and outside the
  slice cuprite 7.19 / 7.12 / 7.3b and quartzite appendix G.1 where 14.5 rests on them.
- Not read: 1.x, 2.x (except greps of 2.4), 3.x, 4.1-4.5, 4.7, 4.9, 4.10, 4.12, 11.6, 11.7,
  11.10, 11.12-11.14, 13.x, 14.2, 14.4, 14.6-14.9, most of CANON, RENUMBER, keywords.
- Mechanical checks (scripts, not gates; the handoff gate scripts were not delivered):
  - every `<letter><5 digits> <slug>` cite under `lithos/` against CODES.md: 0 slug mismatches
    and 0 unregistered codes outside RENUMBER.md, 3_a_retired_spellings.md and the vacant list
    of CANON K30 (1335 live rows parsed of 1442 table rows; the other 107 are retired / vacant);
  - every `N14-*`, `U-D*`, `IP-*`, `L6-D*` id cited under `lithos/` has a DECISIONS.md row: 0 missing;
  - crate names of 14.2, 14.3, 14.4 are all in 14.1; `IC-*` ids of 14.3 and 14.4 are the same set;
  - the two quartzite fences of 14.5.4 against quartzite appendix G.1: prelude identical; program
    differs in 7 lines, each a stated slice change or a comment;
  - numbers of 14.5 recomputed by hand: 0.906, 0.951, 122.9 us, 34.5 V, 17 ticks = 100.0 ns,
    12500 ticks, window 1.15 us vs need 2.26 us, the count 11, the `at` lines 43 and 55 and
    column 90 of the 11.11 runner stanzas: all agree.

Counts: S0 = 0, S1 = 10 (2 at reduced confidence, marked), S2 = 12.

## 1. S1 findings

### L-01 The slice manifest has no `lib.generic` entry; out_1 cannot exit 0

- Where: 14.5.2 (`lithos.toml`, the `pkgs/` line, the `lithos.lock` line); cuprite 7.19 lines
  280-283; cuprite 7.3b "What ships"; 14.5.8.
- Scenario: the slice board is the fixture `esc_a` with four edits, none of which touches
  `part mh1: lib.generic.mounting_hole_m3;` .. `mh4`. Cuprite 7.3b: no part library ships;
  `lib.generic` is a fixture package. 14.5.8: "a facet resolves only through the workspace's own
  `[dependencies]` paths". The slice manifest lists `lib.st`, `lib.ti`, `lib.example` only, so
  `lithos check` (out_1) cannot resolve `lib.generic.mounting_hole_m3` and refuses; expected: exit 0.
- Edit (14.5.2):
  - old: `"lib.example" = { version = "0.1", path = "pkgs/lib.example" }` (in the slice manifest)
  - new: the same line followed by `"lib.generic" = { version = "0.1", path = "pkgs/lib.generic" }`
  - old: `committed: [packages] for the three [dependencies] entries`
  - new: `committed: [packages] for the four [dependencies] entries`
  - old: `fixture packages lib.st.stm32g474ceu6, lib.ti.drv8323rs, lib.example.* (14.5.5)`
  - new: `fixture packages lib.st.stm32g474ceu6, lib.ti.drv8323rs, lib.example.*, lib.generic.mounting_hole_m3 (14.5.5)`

### L-02 `world drive_avg;` names a world nothing declares; out_5 cannot run

- Where: 14.5.4, the `current_step` fence and the sentence before it; 11.2 (`world w;` "a named
  world (11.4)"); 11.4 (`world name { }`).
- Scenario: 14.5.4 says no name in the fences is defined anywhere else, and no fence or fixture
  declares `world drive_avg { .. }` (the word occurs once in the whole spec). `lithos test
  --level sim firmware` meets an unresolved name; expected: exit 0 and one `TestResult@2`.
  The plant is already the program's `plant drive` (cuprite 7.19: `bridge = bridge_a(averaged)`).
- Edit (deletion; `world` is optional in 11.2):
  - old: `    world drive_avg;                               // the plant `drive` at its averaged rung` -> delete the line
  - old: `holds `test current_step runs [sim]` in the test grammar of [11 Testing](../11_testing/README.md): world = the plant `drive` at its averaged rung, `refs.id` steps`
  - new: `holds `test current_step for esc runs [sim]` in the test grammar of [11 Testing](../11_testing/README.md): the model is the program's `plant drive` (averaged, cuprite 7.19), `refs.id` steps`
- Not verified: whether a `sim` test with no `world` meets `T50503 world_model_absent` (11.4); if
  it does, the fix is a declared world in the test file instead, and 11.4 must say how a world
  names the program's plant.

### L-03 The slice case format cannot express five of the eight outputs

- Where: 14.5.6 first paragraph; 11.11 (Case kinds, schema rows `verb`, `[run]`, `exit`, Runner
  rule); 14.3 T43.
- Scenario: a slice case is one `edits.patch`, one `[run]` and one `exit`, run on a fresh
  scratch copy. As written:
  - out_3 is two states and two runs (forged file: exit 1; file removed and bound moved: exit 0);
  - out_5 is three runs (`test`, `test --accept`, `test` again);
  - out_6 is `identify` (exit 0), "the next `lithos check`", and a two-serial variant (exit 1);
  - out_7 needs "the committed-class carries of out_5 and out_6, as written on the same host
    and clone, committed"; those carries hold `H_rel` and a build hash, so no corpus patch can
    hold them and a fresh scratch copy does not have them;
  - out_8 is a CI comparison (gates 4 and 6), not a run; it has no `[run]`, yet T43 must
    produce `slice_bldc/out_1` to `out_8` and `[run]`, `exit` are required for kind `slice`;
  - the `verb` row of the schema has no `identify`.
  A T30 runner written from 11.11 cannot run out_3, out_5, out_6, out_7 or out_8.
- Edit (no new schema key; uses the existing `build` key, which 11.11 already admits for slice cases):
  - 14.5.6, old: `Each output is a directory with the workspace delta (`edits.patch`, empty for out_1) and an `expect.toml``
  - new: `Each run of an output is one case directory (`out_3a`, `out_3b`; `out_5a` test, `out_5b` accept and second run; `out_6a` three serials, `out_6b` two serials; one directory for every other output) with the workspace delta (`edits.patch`, empty for out_1) and an `expect.toml`; a run that needs an earlier run's files names them in `build` (out_5b: the out_5a command; out_7: one `python3 -I` script of the case that runs the out_5a and out_6a commands, 11.11 `build`); out_8 has no directory: it is gates 4 and 6 (11.15)`
  - 11.11 `verb` row, old: `` `derive`, `lock`; `` -> new: `` `derive`, `lock`, `identify`; ``
  - 14.3 T43, old: `` `conformance/lithos/slice_bldc/out_1` to `out_8` `` -> new: `` the `conformance/lithos/slice_bldc/` cases of out_1 to out_7 ``
- Not verified: whether the readonly compare of out_7 needs the scratch copy to be a git
  checkout with the carries committed ("committed" is used but 11.11 never says the scratch copy
  is a repository).

### L-04 `code`, `slug`, `emitter`, `stage` are required of every stanza; slice, report and differential cases have none

- Where: 11.11, `expect.toml` schema table.
- Scenario: out_1 prints no refusal code; its `expect.toml` (kind `slice`) has no primary code.
  The table says `code` "yes", `slug` "yes; a mismatch with the registry fails the case",
  `emitter` "yes", `stage` "yes; a value that is not the digit fails the stanza lint". The lint
  fails out_1, the tour case and every report stanza (`schema = 1, kind = "report", verb, args`),
  or the author invents a code.
- Edit: in the Required column of the rows `code`, `slug`, `emitter`, `stage`:
  old `yes` -> new `yes (diagnostic, defect); no otherwise`.

### L-05 14.1.7 states a second, weaker runner rule and a `[run]` shape 11.11 refuses; T30 is done against 14.1.7

- Where: 14.1.7 last paragraph; 14.3 T30 "Done when"; 11.11 schema and Runner rule.
- Scenario 1: 14.1.7: a `T` code "names a `lithos test` run with a seed in a `[run]` table
  (`verb = "test"`, `level`, `seed`)". 11.11: `[run]` is for slice and differential cases and
  holds `verb` and `args`; a test case writes `args = ["--level", "sim", "--seed", ..]` at top
  level; "a key that is not a row of this table fails the stanza lint". A `T` case written per
  14.1.7 fails the lint of 11.11.
- Scenario 2: 14.1.7's pass rule has no "no other `error` or `report` diagnostic" clause and no
  exit-class check. T30 is done when "the runner reproduces the pass/fail rule of 14.1.7", so a
  runner that passes a refuse run printing three extra errors meets T30.
- Edit (deletion):
  - 14.1.7, delete: `A case passes when the refuse run emits exactly one diagnostic with that code at `at`, whose message contains every `message_contains` entry and whose witness fields match, and the accept run emits none of that code.`
  - 14.1.7, delete: `; a `T` code names a `lithos test` run with a seed in a `[run]` table (`verb = "test"`, `level`, `seed`)`
  - 14.3 T30, old: `the pass/fail rule of 14.1.7` -> new: `the Runner rule of 11.11`

### L-06 The `T50406 within_across_resampler` runner stanza cannot run as written

- Where: 11.11, Runner stanzas, second stanza; 14.5.8; 11.5 `cosim imu_loop` listing.
- Scenario: the case is "the tour workspace plus `firmware/tests/imu_loop.qz`". The tour's
  members are `fpga`, `board`, `fw`, `mech`, `cooling`: there is no `firmware` member, so the
  file is outside every member. The listing names `lib.bosch.bno055` (the tour depends on
  `lib.example` only, and 14.5.8 says the trees never meet), `fw.i2c1` and an IMU twin (the
  tour program `sensor_fw` takes no I2C and has no IMU sensor), and the test `imu_hang_recovers`
  (not a tour test). The refuse run prints name-resolution refusals, not exactly `T50406 within_across_resampler`
  at `firmware/tests/imu_loop.qz:4:5`. The tour is toolchain 0.2, so
  this case can also never be `full` at 0.1, while 14.3 forbids a stub for a code a stanza raises.
- Edit (deletion): delete the T50406 paragraph and stanza from 11.11 Runner stanzas; in the
  sentence above them, old `The four `T` codes` -> new `Three of the four `T` codes`, and delete
  `, except `T50406 within_across_resampler`, which starts from the tour workspace (14.5.8)`;
  add after it `` `T50406 within_across_resampler` has its galena case only. `` In CODES.md, the
  `T50406 within_across_resampler` row, old case cell
  `conformance/galena/T50406_within_across_resampler/;conformance/lithos/T50406_within_across_resampler/`
  -> new `conformance/galena/T50406_within_across_resampler/`.

### L-07 11.15 forbids CI the verbs gate 4 must run

- Where: 11.15 last paragraph; 11.11 `verb` row and T-block table; 14.5.6; 14.5.8.
- Scenario: "CI holds no write credential and never runs `derive`, `lock`, `adopt`, `seal`,
  `sync` or a `bench` verb", and the next sentence speaks of "these gates". Gate 4 runs every
  conformance case: `T50213 rig_undeclared` (`bench import --rig bench9`), `T50301 custody_missing`
  (`bench import`), cases with verb `derive`, `lock`, `bench plan`; the tour
  case runs `derive` first and its `build` runs `lithos derive`; out_5 `test --accept` and out_6
  `identify` write `lithos.lock` and committed-class carries. A CI built to the sentence cannot
  run gate 4; a CI that runs gate 4 breaks the sentence.
- Edit, old: `CI holds no write credential and never runs `derive`, `lock`, `adopt`, `seal`, `sync` or a `bench` verb ([lithos 10.1](../10_tools/10_1_lithos_cli.md), What CI never does).`
  new: `CI holds no write credential and runs `derive`, `lock`, `adopt`, `seal`, `sync` and `bench` verbs only inside the scratch copies of gate 4 (11.11), never on a checked-out tree ([lithos 10.1](../10_tools/10_1_lithos_cli.md), What CI never does).`

### L-08 (confidence medium) The slice operator's `signs` list does not cover the result fixtures the runner stanzas seal with it

- Where: 14.5.2 manifest (`signs = ["bench_result", "dynamics"]`); 11.11 Runner stanzas
  ("Result fixtures are sealed `TestResult@2` carries in `carries/` (operator `slice` ..)");
  10.2 (`signs`: "array of carry kinds"); 4.11 `R00810 signature_invalid` ("whose kind the
  key's `signs` list does not name ..; covers .. the `---custody` record of an adopted or
  sealed carry").
- Scenario: the T50405 fidelity_requirement_unmet / T50407 b2b_mismatch / T50805 fixtures are sealed `sim` and `twin` `TestResult@2`
  carries under operator `slice`. Kinds are `Kind@n` (4.8); `bench_result` and `dynamics` are
  neither, and no text maps a `signs` word to a kind. Reading A: `bench_result` means a
  bench-level `TestResult@2`, so the sealed sim and twin fixtures are `R00810 signature_invalid`
  (exit class 5) and all three cases fail. Reading B: it means any
  `TestResult@2`, and they pass. Two runners disagree.
- Edit (deletion; an absent `signs` is "every signable kind"): in the 14.5.2 manifest,
  old `valid = "2026-01-01..=2099-12-31", signs = ["bench_result", "dynamics"] }` -> new
  `valid = "2026-01-01..=2099-12-31" }`.
- Not verified: the full `signs` vocabulary (11.6 and 10.2 Keys were not read end to end); if a
  list of words exists there, this is S2 and only the fixture sentence needs the kind word.

### L-09 `esc_a` holds unpicked `generic.resistor` parts, so `R26308 sketch_at_release` fires where 14.5 expects none

- Where: 14.5.3 (four edits), 14.5.6 out_7, 14.5.7; cuprite 7.19 lines 271, 272, 279; cuprite
  7.12; 4.6 grade table (`sketch`).
- Scenario: `r_vt`, `r_vb` (the `v_bus` divider) and `r_id[2]` are `generic.resistor { .. }`
  with no facet, and the slice lists no adopted `part_pick`. Cuprite 7.12: such a part "grades
  the instance and every claim that reads it `sketch`" and "at `--release` is `R26308 sketch_at_release`
  naming the instance".
  - out_7 says the errors are the eleven open obligations and the bus-bound row; four `R26308 sketch_at_release`
  records also print (the named lowest code `R26301 export_unproved` is
    unaffected).
  - 14.5.7 expects `cuprite:esc_a.progress.vbus_clamp` to print `proved [assumed: premise;
    estimated: model]` and the release to write `verdict: passed`; the row reads the `v_bus`
    chain, so it grades `sketch` and the release is refused.
- Edit (14.5.3, a fifth slice edit; cuprite 7.19 is not touched): old `with four edits (IP-6):`
  -> new `with five edits (IP-6):`, and add `5. The `generic.resistor` parts `r_vt`, `r_vb` and
  `r_id[2]` name `lib.example` facets of the same values (`part r_vt: lib.example.r_100k_0603_01pct;`
  and so on), so no slice row grades `sketch` (cuprite 7.12).` Update `the four slice edits
  (14.5.3)` in 14.5.2 to `five`.
- Not verified: the parts of module `esc_a_support` are not printed anywhere; if it holds
  `generic.*` parts the same edit must cover them.

### L-10 (low end of S1) CODES.md gives a galena section as the defining section of 19 kernel, test and producer codes

- Where: CODES.md rows `R10320 wave_lanes_ragged`,
  `R26205 carry_cycle`,
  `R26301 export_unproved`,
  `R26306 unspecified_at_release`,
  `R26320 relation_direction`,
  `R26324 eps_unaccounted`,
  `R26327 widening_unretirable`,
  `R26328 widening_zero`,
  `R26329 structure_change_in_fit_chain`,
  `R26332 fit_unpinned`,
  `R26336 premise_reason_unchecked`,
  `R26337 computed_from_missing`,
  `T10103 test_unbounded`,
  `T20103 wave_args_unbound`,
  `T20202 commit_point_missing`,
  `T50405 fidelity_requirement_unmet`,
  `T50406 within_across_resampler`,
  `T50805 lowering_field_missing`,
  `P00206 adapter_tool_unlisted`; CODES.md "Defining section is the file that states
  the rule and the fix-it"; 4.11; 11.11 (`section` of a generated stub); 14.3 T30.
- Scenario: out_1 prints `R26301 export_unproved` in a 0.1 toolchain that ships no galena;
  `lithos explain` and the stub `section` field (generated from this index) send the reader to
  `galena/6_13_diagnostics.md`. 4.11 states the rule, the template and the fix-it of that code
  (and 4.6 the levels). T30 must regenerate CODES.md byte-identically, and no text states a
  rule under which the generator prefers a galena file over the kernel section that owns the
  code, so the criterion cannot be met from the spec.
- Edit: in each of the 19 rows replace the defining-section cell
  `[6_13_diagnostics.md](galena/6_13_diagnostics.md)` by the owning lithos section:
  `[4_11_diagnostic_registry.md](lithos/04_regolith/4_11_diagnostic_registry.md)` for the `R`
  and `P` rows, `[11_5_cosimulation.md](lithos/11_testing/11_5_cosimulation.md)` for the `T`
  rows (the `T` block, 11.5).
- Not verified: each of the 19 against its 4.11 / 11.5 row (only `R26301 export_unproved` and
  `R26205 carry_cycle` were opened); `T20202 commit_point_missing` is product-emitted and may
  rightly stay on a product section.

## 2. S2 (brief)

1. 14.5.6 lists the `[[diagnostic]]` fields without `level`; 11.11 (the format owner) has it. Delete the field lists from 14.5.6 and cite 11.11.
2. 11.11: "a key that is not a row of this table fails the stanza lint", but `row`, `outcome`, `grade`, `cause`, `by`, `subject`, `count`, `level` are named only in prose. Add them to the `exit, [[ledger]], [[diagnostic]]` row.
3. 11.11 directory rule 4: `at` paths "name files under `src/`"; the runner stanzas use `firmware/esc.qz`. Narrow rule 4 to "files of the case workspace".
4. 11.2 lists `step(a -> b)`; 14.5.4 and galena 6.11 (10 uses) write `step(a -> b, at: t)`. Old `` `step(a -> b)` `` -> new `` `step(a -> b[, at: t])` ``.
5. out_5 pins `fidelity` printed `avg@50us/fit0`; 11.3 defines `fidelity` as a digest, and the alias form appears only as "e.g. `sw@50us/fit2`" in quartzite G.1. Either drop the printed alias from out_5 or define it once in 11.3.
6. 14.5.2's tree omits files the text uses: the `esc_a_support` module file, `fixtures/forged/` (out_3), `board/esc_a.kicad_pcb` (edit 4), `derived/`.
7. Backend spelling: `target(stm32g474)` (8 uses under lithos and quartzite, including the T50407 and T50805 fixtures) vs `target(stm32g474ceu6, lockstep)` (14.5.7, 2 uses). One form.
8. GLOSSARY.md has no row for `uncased`, the premise clause, method grade, `fixed<T, n>` (the only `fixed` rows are the quartzite image record and hematite `Fixed`) or the case kinds. A reader who guesses `fixed<i16, 11>` as "11 bits" is not corrected anywhere in the slice.
9. Unverified, for the quartzite reviewer: `A<fixed<i16, 11>>` holds about +/- 16 A (quartzite s08: `q15 * q15` is `fixed<i32, 30>`), while the slice claim and the FET box are 30 A and `ia.read()` is passed to it with no store mode.
10. Unverified: `fixtures/bench/s1..s3.lart` are sealed "once by T43", day one; 11.6 says a `bench_result` records `image: H_rel` in its header. 14.5.5 does not say what `image` those fixtures carry or whether `identify` reads it.
11. Unverified: the T50405 fidelity_requirement_unmet / T50407 fixtures hold "the out_5 result", whose request holds `H_rel` of the implementation's own image; a corpus fixture cannot hold it before the compiler exists (11.11 says cases use fixtures, never scripts). Likely needs a `build` step like L-03.
12. 14.1.2: `spec/` "byte-identical to handoff/"; this repository keeps the spec at `docs/spec/`. A repo choice, not a spec defect; the hash check of 14.1.2 needs the path.

## 3. What was not verified

- No gate script was run (not delivered). No card outside the four 11.11 runner stanzas was checked.
- The regolith chapters 4.1-4.5, 4.7, 4.9, 4.10, 4.12 and all of chapter 13, 14.2 and 14.4 were
  not read; "0 findings" there means "not reviewed", not "clean".
- L-08, L-10 and S2 items 9-11 rest on partial reading and are marked.
