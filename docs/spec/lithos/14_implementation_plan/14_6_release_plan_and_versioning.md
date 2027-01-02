# 14.6 Release plan and versioning

Status: current

Up: [14 Implementation plan](README.md) | Prev: [14.5 First vertical slice](14_5_first_vertical_slice.md) | Next: [14.7 Licensing and documentation](14_7_licensing_and_docs.md)

## 14.6.1 Version kinds (U-D31)

Everything is 0.x. Each version kind exists because some hash or compatibility rule reads it; they are never conflated. Two that readers do conflate: a product tier `"1"` is a column of that product's cut table, not toolchain 1.0 (no 1.0 is planned in this edition), and a toolchain accepts its own specification edition and the one before it (lithos 10.2, Toolchain; decision N14-L382). **What exists today:** no toolchain version has been released; the table below and the plan of 14.6.2 describe releases that have not happened.

| Kind | Spelling | Bumps when |
|---|---|---|
| spec edition | `edition = "0.1"` in `lithos.toml`; this handoff is `lithos-spec 0.1` | a normative rule changes meaning: a K-rule edit, a grammar change, a retired spelling, a grade or outcome semantics change |
| toolchain version | `lithos 0.1.0`; semver before 1.0: minor = a scope cut landed, patch = fixes | every release; `[toolchain] lithos` pins it |
| product tier | `[quartzite] version = "0"` (`0`, `0.5`, `1`) | the product's cut table says so; one tier per compiler per toolchain release (decision Q115); a mismatch is `M00113 newer_release_needed` |
| carry format | first header line `lart 1` | a header or section change; readers read one older version and print "re-derive to upgrade"; carries with a `---custody` section are read at every format version of the 0.x line (14.6.6) |
| lock format | first line `lithos-lock 1` | a section change; same read-one-back rule |
| numeric profile | `regolith-profile 1` inside every `request_hash` (short form `v1`, decision N14-L220) | any pinned parameter change; a toolchain keeps every profile version it shipped and evaluates an older one (decision Q635) |
| kind schema | `SenseChain@1` | a schema change; the old registry row stays readable for one edition, and for carries with a `---custody` section for the whole 0.x line (14.6.6) |
| record stream | `"v": 1` on every protocol object | any schema change of IC-RECORDS, IC-PRODUCER or IC-COSIM |
| K-rule numbers | `K1` .. `K48`, `K60` .. `K72`, `K80` (`K49` .. `K59` and `K73` .. `K79` reserved) | never renumbered; a retired K keeps its number with the word "retired" |

## 14.6.2 Scope-cut toolchain plan (U-D32)

A release ships when its exit criterion holds; anything that does not make it moves to the next release by a cut, never ships half-done. Product contents per tier are the products' own cut tables: [quartzite s31](../../quartzite/05_build_policy_and_semantics/s31_scope_cuts_and_tiers.md), [galena 6.15](../../galena/6_15_v0_cut_and_tiers.md), [cuprite 7.21](../../cuprite/7_21_v0_cut_and_tiers.md), [hematite 16](../../hematite/HEMATITE_SPEC_part3.md), [fluorite 9](../../fluorite/FLUORITE_SPEC_part3.md); the family view is [1.4](../01_overview/1_4_tiers.md).

| Toolchain | Contents (tasks) | Exit criterion |
|---|---|---|
| 0.0.x (internal gate inside 0.1, ships nothing; decision N14-L327) | `regolith-syntax` with the grammar checker, units, the obligation spine, carry and hash with their vectors, the join, one product's stages 0 to 2 | the R corpus and the hash, carry and numeric vectors pass on every gated host |
|---|---|---|
| 0.1 | regolith core crates: num, units, uncertain, syntax, tir, hash, carry, store, diag, obligation, profile v1, checkers (without Krawczyk and root isolation), lti, network, sym (EOM, linearisation), time, structured, sched, query, records, proto, scenario, rng (T01-T15, T31-T34); `lithos-protocol`, `lithos-io`, `magnetite`, `lithos` core verbs plus `test --level sim` and `identify` (T16-T19); `cup` v0 with interchange (T20, T45); `qz` v0 (T21-T23); `lithos-sim` with the `host` backend (T24; the `verilator` backend, T25, is toolchain 0.2, 10.3); `feldspar-stats`, `feldspar-net` (`dc_op`, `ac_result`) (T29); std packages `std.control` (spec and quartzite impl), `std.tables`, `std.policy.*`, `std.materials` schema (T37); conformance corpus and runner (T30); architecture graph (T40); `ci-avr` harness (T41); CI gates (T42); `examples/bldc_esc` and `blinky` (T43) | slice 1 (14.5) prints out_1 to out_8 on both hosts; every code a slice output, an example or a card stanza of the released tier raises has a `full` case (an example of a later tier or profile does not count, decision N14-Q182), and the other codes of the shipped products are stub cases listed as `uncased` in the change report (11.11); `lithos check` meets the IR-6 budget; CI gates 1-7 green; parity suites of the shipped crates green |
| 0.2 | `gln` v0 with `sim` on the first-party IR evaluator (decision GA-55) and the Yosys / nextpnr / ecppack flow (T26, T44); `hem` v0 (T27) with `feldspar-cad`, `feldspar-mech`, `feldspar-fea` (T35); `flu` v0 (T28) with `feldspar-media`, `feldspar-trace`, `feldspar.network.op_point` (T36); the remaining std packages (T37); evidence verbs `bench plan | sheet | run | import`, `impact`, `coverage`, `adapter pin`, `cosim`, `view inspect`, `gc`, `reproduce` (T19); `renode` and `target(<mcu>)` backends (T25); slice 2 and the tour (T43) | slice 2 releases `passed`; the tour of 1.3 (board, firmware, FPGA, bracket, loop) releases on its `release` platform (lithos 10.1, Release recipe); parity suites of every product green |
| 0.3 | the v0.5 items with the most demand: the FPGA-HIL `rig(<name>)` backend (CANON K26), the driver half of dead time (K6b), galena `twin(impl)` on the IR evaluator (decision GA-55) and `eqy` equivalence, `regolith-lsp` (T39), `lithos build` dispatch, `vary`, `diff --with`, quartzite `extern "C"`, galena block export, the skeleton importers (lithos 1.6), root isolation after its profile gate (T11), `feldspar-lti`, `feldspar-linalg` (T38), `feldspar-tol`, `feldspar-alloc` (T35), quartzite static WCET on Cortex-M0+, M3, M4 | each item lands with its conformance cases and parity suite; v0.5 rows of each cut table move only as whole rows |
| later | v1 rows of each product cut table; `feldspar-sym`, `feldspar-cfd`; package registry with transport; graphite and the feldspar interpreter are cut, in no tier (owner decision N14-L343) | per row |

Every release ships its "rules added / codes retired / grades moved" change report and, when any code moved, the edition's RENUMBER table (decisions Q667, Q668).

## 14.6.3 Release procedure

1. Freeze: the release branch takes no feature PR; every gate of 14.6.5 green on both hosts.
2. Slice and tour: the release's acceptance workspaces print every expected line.
3. Tag: one workspace tag `v0.N.0`; the install tree is built per host and its manifest hash published (it is the `[toolchain].build` value users pin, decision Q188).
4. Archive per release: install trees, their manifest hashes, the conformance report, the parity report, the change report, the spec at the release tag (`docs/spec/`).
5. No GPL artifact is in any archive (14.7.3).

A user's own release follows the CI recipe of [10 Tools](../10_tools/README.md) (`check --release --readonly`, release build, `R26311 release_image_mismatch` on any difference, archive per selector).

## 14.6.4 Diagnostic-code policy and change reports

(U-D33, CANON K30.) (1) Within one edition a code is stable and means one thing. (2) Between editions a code may be renumbered or split, recorded in the edition's RENUMBER table; `lithos explain <old>` prints the new code for one edition. (3) A number is never reused for another meaning within the 0.x line. (4) One error mode, one code: a template with a varying reason is one code only when the reason is the closed-list word of an `unproved` row. (5) Slugs are the stable names users write in waivers; a slug rename is a retired spelling with a fix-it for one edition. A renumbering moves the case directory, the card stamp and the registry row in one scripted PR (`tools/cards.py stamp --ack`), so cards and cases never desynchronise.

## 14.6.5 CI gates

(U-D30.) In order of cost; gates 1-7 block a merge, gates 8-11 block a release tag. Gates 4, 5, 6 and 7 run on the gated host, x86_64-linux (aarch64-macos is supported, not a gate, decision N14-M237); where a row below says both hosts or each host, x86_64-linux alone satisfies it.

| Gate | Contents | Owner |
|---|---|---|
| 1 | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo deny` (licences, advisories), `tools/layer_lint.py` (rules R-a, R-b, R-d, R-e of 14.2), `tools/write_lint.py` (R-c), `tools/ic_lint.py`, the generated-file checks (14.1.2), the root-lock grep for the GPL adapter | T42, T40 |
| 2 | `lithos fmt --check` over every corpus and example workspace | T08 |
| 3 | unit tests per crate, the unit-exit name check (`tools/conformance_lint.py --unit`, 14.3.1); property tests: `uncertain` containment, `num` round trip, `syntax` lossless, `carry` parse/print idempotence and hash vectors | every kernel task |
| 4 | conformance cases for every registered code; registry completeness lint; `tools/codes_lint.py` over `docs/spec/`, `conformance/` and every diagnostic template | T30 |
| 5 | numeric-profile bit-identity: `conformance/profile/` output bytes equal on both hosts; a failure blocks the kernel release | T11 |
| 6 | determinism, on each host: every example and shared workspace checked twice from a clean clone; the two runs of one host give identical record streams and carry bytes (dated fields masked); nothing is compared between the hosts, by this gate or any other beyond gates 4 and 5: no carry byte and no image byte (lithos 11.15, 13.10) | T42 |
| 7 | double run of every producer and every emitter (C, SV, netlist): byte-identical bodies | T23, T29, T35, T36, T44, T45 |
| 8 | parity suites: fast ones per PR (informational before release), slow ones nightly (ngspice sweeps, Modelica, Verilator corpora); oracle versions pinned in `conformance/parity/engines.toml` | T30 and each owning task |
| 9 | fuzzing (`cargo-fuzz`, nightly): every product lexer and parser, the carry parser, the lock parser, the records decoder, the units parser; any panic is a defect | T08, T05, T17, T16, T02 |
| 10 | mutation (nightly): `cargo-mutants` on `regolith-uncertain`, `-obligation`, `-hash`, `-carry`, kill rate reported, gate at 80 percent; `lithos test --mutate faults` over the example workspaces (every injected fault caught by some expectation) | T42 |
| 11 | `ci-avr`: builds `test-only/lithos-sim-simavr` in its own workspace and runs the v0 AVR corpus; never produces a release artifact | T41 |

## 14.6.6 Compatibility promises (U-D34)

Since 1.0: [22b. Installing, editions and limits](../../quartzite/1.0/22b_installing_and_later_releases.md) goes before this text.

Promised across 0.x: derived carry files and lock files are read one version back; `measured`, adopted and sealed carries (every carry with a `---custody` section) are read at every format and schema version the 0.x line has shipped, and are never rewritten; `lithos.toml` keys are added, never removed, within an edition; the conformance corpus of edition n passes on toolchain n+1 unless the RENUMBER or retired-spelling tables name the change; the record stream `"v"` bumps on any schema change. Not promised: image bytes across compiler versions; the Rust API or ABI of any crate; `derived/` contents across editions (re-derive). A spec text edit that changes no meaning does not bump the edition.
