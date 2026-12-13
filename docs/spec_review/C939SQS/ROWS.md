# ROWS for ticket ~C939SQS (spec edits batch 4)

Status: current

Scope applied in this ticket: lithos 1, 2, 3 (not keywords.md, registry/), 13, 14 (not 14.5), 10.3-10.5,
11.6-11.8. Inputs: audits the front audit (Parts A, B, C), the crates audit, the crates design (audit crates_design, scratchpad),
the security audit (parts touching these files), the regolith S0 design 1.7 and 2.3 (consequential edits).
Back: [spec review index](../lithos/REVIEW.md).

Everything below that is not in the scope above is for the editor who owns DECISIONS.md, CODES.md
and the rest of docs/spec/lithos. Text in `old` / `new` is exact.

## 1. Decision rows (range N14-L200..L259; N14-L203 and N14-L218 are not used by the spec text: L203 was merged into L216)

| id | decision | rationale | lives in |
|---|---|---|---|
| <a id="n14-l200"></a>N14-L200 | The record kinds and their fields, and the summary and diagnostic objects, are stated once, in lithos 10.1 (Exit codes and machine output; The records protocol); 13.8 and 13.11 point there and say what records mean. A proof is sent only as a `proof` record. | 13.8 and 13.11 printed a second schema that disagreed with 10.1 (`refuted` vs `graded`, no `open_obligations`, `causes` missing); a `carry` record of kind `Proof@1` beside a `proof` record trips `R26207 carry_id_duplicate` (front F13-01, F13-09) | [lithos 13.8](../../spec/lithos/13_compiler/13_8_carries_at_the_seams.md), [lithos 13.11](../../spec/lithos/13_compiler/13_11_diagnostics.md) |
| <a id="n14-l201"></a>N14-L201 | `<prod> check` runs every stage the product uses (quartzite 0 to 9: emission, the pinned `cc`, link and the stage 9 verifier) in memory and writes no image; `<prod> build` is the same run that also writes the image and `build_report`. "No compiler build" in 10.1 means no `build` verb. | `panic_path` and the stage 9 proofs are over the linked image and slice out_1 expects them from plain `check`; 13.9 already listed stages 4 to 9 under `qz check` (front F13-03) | [lithos 13.2](../../spec/lithos/13_compiler/13_2_pipeline_at_a_glance.md) |
| <a id="n14-l202"></a>N14-L202 | The K7 semantic hash is defined in `regolith-syntax` and called at stage 2 with a resolver `regolith-tir` supplies; no hash exists before stage 2. | qualified paths and the unit table are stage 2 information (front F13-07; crates S1-6) | [lithos 13.4](../../spec/lithos/13_compiler/13_4_stage_1_cst_and_ast.md) |
| <a id="n14-l204"></a>N14-L204 | Narrows U-D26: the registry build checks duplicates only; a code whose tier is at or below the toolchain's and whose product ships in it fails CI gate 4 without a conformance case. | as written no 0.1 kernel could build before every code of every tier had a case (front F13-06) | [lithos 13.1](../../spec/lithos/13_compiler/13_1_scope_and_status.md) |
| <a id="n14-l205"></a>N14-L205 | A carry's file is `<root>/<product>/<subject path>.<name>.lart`: subject segments joined by `/`, a board `@<rev>` kept, `#fit=<n>` dropped, then the carry name; a carry whose id is its subject (`Plant@1`) takes its last segment as name; `<root>` is `derived/` for committed carries and `.lithos/run/<member>/` for product-published carries and proofs. | the id-to-path rule was stated three ways and the product-published root contradicted 10.1 Publish (front CH2-02, CH2-04, F3-06) | [lithos 2.4.1](../../spec/lithos/02_boundaries/2_4_interface_catalogue.md), [lithos 3.6](../../spec/lithos/03_syntax/3_6_shared_forms.md) |
| <a id="n14-l206"></a>N14-L206 | `board.<x>` in an id abbreviates `cuprite:<board>[@<rev>].<x>`; the subject of such a carry is the board whoever writes it; the writer is in `producer`. Route names `plant.<name>`, `dynamics.<name>` are labels; ids are CANON K1. | the `Register@1` header subject had three readings and the K8 hash covers the header (front CH2-10, CH2-02) | [lithos 2.4.1](../../spec/lithos/02_boundaries/2_4_interface_catalogue.md) |
| <a id="n14-l207"></a>N14-L207 | A subject of an adopted, sealed or measured carry whose product has no member in the workspace resolves against the carry file. Orphaned is `R26003 subject_unresolved` everywhere (13.3 said `R26005 carry_stale`). | slice out_1 reads an adopted hematite rotor with no hematite member; two codes for one reason (front CH2-12) | [lithos 2.4.1](../../spec/lithos/02_boundaries/2_4_interface_catalogue.md), [lithos 13.3](../../spec/lithos/13_compiler/13_3_stage_0_fact_base.md) |
| <a id="n14-l208"></a>N14-L208 | A named export is published as an `Obligation@1` carry (role intent) with id `<exporter subject>.<name>`, `expr_hash`, `proved_by`, `at`, no `bounds` or `named_carries`; the nine-keyword closure is for keyworded rows only; the prover reads it as an `i` carry and writes its `expr_hash` in `proves`. An `arbitrated_by` on a net is the named export `<board subject>.<net>.arbitrated_by`. | a named export had no kind, record or home for its `expr_hash`; 3.6 and 13.7 already called it an `Obligation@1` (front CH2-01 S0, CH2-20). Needs CANON K1/K8 wording (section 3) and cuprite 7.3a confirmation of the arbitrated_by address | [lithos 2.4.5](../../spec/lithos/02_boundaries/2_4_interface_catalogue.md), [lithos 2.5](../../spec/lithos/02_boundaries/2_5_deciding_where_a_feature_goes.md) |
| <a id="n14-l209"></a>N14-L209 | quartzite `plant <n> = <subject>#fit=<k>;` and cuprite `compose <n> = <subject>#fit=<k>;` are pinned read forms that are a `use` in every respect (the twelve checks run on them); a `Plant@1` may compose pinned `Dynamics@1` by name; a plant input port binding is a binding, not a carry. | ch2 said one `use` form and forbade every other read, against the slice and CANON K4 (front CH2-09) | [lithos 2.1](../../spec/lithos/02_boundaries/2_1_model_in_one_page.md) |
| <a id="n14-l210"></a>N14-L210 | A kernel interface contract (IC-NUM to IC-LEDGER, IC-TIME to IC-LSP) has its only Rust block in lithos 4.10; lithos 14.4 holds the freeze procedure, one index row per kernel contract and the wire and workspace blocks (IC-RECORDS, IC-PRODUCER, IC-COSIM, IC-IO, IC-MAGNETITE). A `pub` name printed in two blocks is a defect (`tools/ic_lint.py`, gate 1). Amends IP-10: "the blocks of 14.4" reads "the blocks of 4.10 and 14.4". | the two copies disagreed on names or signatures in 16 block groups, among them the profile string every `request_hash` contains; a contract with two texts cannot be frozen | [lithos 14.4](../../spec/lithos/14_implementation_plan/14_4_interface_contracts.md#1441-what-an-interface-contract-is), [lithos 4.10](../../spec/lithos/04_regolith/4_10_module_inventory.md) |
| <a id="n14-l211"></a>N14-L211 | The direct-dependency table of 14.2.2 is exhaustive and normative; a crate's layer is derived (`1 + max` over its dependencies) and printed by `tools/layer_lint.py --print`. The lint fails when a workspace crate has a normal or build dependency the table does not list, when the table has a cycle, or when the printed layers differ from the fence of 14.2.1. A dev-dependency may name any workspace crate that does not depend on the crate under test. No other text assigns a layer number. Amends IP-9 ("at layer L5" reads "above `regolith-tir`). | the layer numbers were a hand copy of the edge table and were wrong in 12 places; the longest chain has ten crates, so no eight-layer assignment exists | [lithos 14.2](../../spec/lithos/14_implementation_plan/14_2_dependency_dag_and_layers.md#1421-build-order-layers) |
| <a id="n14-l212"></a>N14-L212 | Homes of the types several crates share: `Span`, `Symbol`, `ProductLetter`, `Letter` in `regolith-diag`; `ProfileVersion` (the type) in `regolith-hash`, its one value `PROFILE` in `regolith-profile`; `SourceBox` in `regolith-uncertain`; `Mat`, `Poly` in `regolith-structured`; `Tf`, `Ss`, `Certificate` in `regolith-lti`; `CarryRef`, `Lock` in `regolith-carry`; `FactBase` in `regolith-tir`. `regolith-uncertain` carries its own elementary partials and never calls `regolith-sym`. `regolith-obligation` reads `lithos-protocol` record types. | each home is the lowest crate whose own signatures need the type; every other choice needed a same-layer or upward edge | [lithos 4.10](../../spec/lithos/04_regolith/4_10_module_inventory.md#shared-types), [lithos 14.2](../../spec/lithos/14_implementation_plan/14_2_dependency_dag_and_layers.md#1422-direct-dependencies-the-edges) |
| <a id="n14-l213"></a>N14-L213 | The lock type is `regolith_carry::Lock`, parsed and printed there as functions of bytes; `LockView` is retired. `lithos-io` owns the lock file protocol only. `magnetite` depends on `regolith-hash`, `regolith-diag` and `regolith-carry`. Amends IP-11. | the kernel (`freshness`, `join`, `engine_check`) reads the lock and may not depend on `magnetite` or `lithos-io`; `regolith-carry` pulls no writer, so products that link the resolver still link none | [lithos 4.10](../../spec/lithos/04_regolith/4_10_module_inventory.md#ic-carry-regolith-carry), [lithos 14.1](../../spec/lithos/14_implementation_plan/14_1_repo_and_crates.md#1413-kernel-and-workspace-crates) |
| <a id="n14-l214"></a>N14-L214 | A task has two exits. Unit exit, its done-criterion: `cargo test -p <crate>` green on both hosts, with a `<code>_<slug>__refuse` and a `<code>_<slug>__accept` test in the owner crate for every code the task owns (`tools/conformance_lint.py --task Tnn --unit`). Integration exit: the `full` cases of those codes pass through the runner; it is owned by T19 and gate 4. The walking skeleton (stub `lithos`, the runner, a `cup` front stub) precedes every kernel task above the lexer. T30 promotes kernel stubs to `full` in a 0.1 product language. Amends U-D36 and the "Done means conformance" line of lithos 14. | a conformance case runs only through `lithos <verb> --format json`, which is the last task; 246 of 276 kernel cases are stubs and the 19 full ones are in 0.2 languages, so no kernel task could go green as written | [lithos 14.3](../../spec/lithos/14_implementation_plan/14_3_work_breakdown.md#1431-how-to-read-a-task) |
| <a id="n14-l215"></a>N14-L215 | (APPLIED IN PART: everything except the `design/` clause, which stays U-D39 until Logan decides; section 4) Repository layout: `docs/spec/` is the one normative text (no `spec/` mirror, no byte-identity check against a handoff tree; the shipped original is `archive/`); crates are flat under `crates/`; `design/*.grmb` are authored grimble models and there is no `lithos.arch.md` and no generated mirror; data a crate reads lives in that crate and is generated from the spec seeds, regeneration checked byte for byte. Amends U-D35, U-D39 and lithos 14.7.4. | the spec is edited through decision rows, so it cannot equal a frozen handoff; the repository follows frob's organisation and authors its models in grimble | [lithos 14.1](../../spec/lithos/14_implementation_plan/14_1_repo_and_crates.md#1412-monorepo-layout-u-d35), [lithos 14.7](../../spec/lithos/14_implementation_plan/14_7_licensing_and_docs.md#1476-frob-and-grimble) |
| <a id="n14-l216"></a>N14-L216 | A product registers words, units and codes as data rows in the owning kernel crate (`regolith-syntax/data/keywords/<letter>.toml`, `regolith-units/data/fragments/<letter>.toml`, `regolith-diag/registry/<letter>.toml`); each crate's `build.rs` calls the crate's merge function and a collision fails the build. `impl FrontEnd` supplies only code: body grammars, check kinds, relation restrictions, producer and checker signatures. Amends U-D16 ("in code" reads "as data rows, and in code for grammars"). | a regolith build may not see a product crate (R-d), so a merge over `impl FrontEnd` values could never run at kernel build; the merged keyword registry is already one data file in the spec | [lithos 4.10](../../spec/lithos/04_regolith/4_10_module_inventory.md#ic-lex-ic-cst-ic-ast-regolith-syntax), [lithos 13.1](../../spec/lithos/13_compiler/13_1_scope_and_status.md) |
| <a id="n14-l217"></a>N14-L217 | `regolith-store` opens no file for writing: it resolves, reads and plans (`get`, `gc_plan`); `lithos_io::Writer::put_blob` and `apply_gc` are the only blob writes. Rule R-c is checked by `tools/write_lint.py` over `crates/*/src/` with no exception list. | `Store::put` put a `File::create` in a kernel crate, against R-c and IC-IO | [lithos 4.10](../../spec/lithos/04_regolith/4_10_module_inventory.md#ic-store-regolith-store), [lithos 14.2](../../spec/lithos/14_implementation_plan/14_2_dependency_dag_and_layers.md#1423-rules-u-d3-each-enforced-in-ci) |
| <a id="n14-l218"></a>N14-L218 | Every registered code has one owner task, in the generated table `registry/code_owner.tsv` (family defaults and overrides of lithos 14.3.6); a done line names codes through it. | "every CLI-owned case" and five like phrases named no checkable set | [lithos 14.3](../../spec/lithos/14_implementation_plan/14_3_work_breakdown.md#1436-code-ownership) |
| <a id="n14-l219"></a>N14-L219 | Task order: scaffold and lints, T07, T16 (records), T30 (runner), T01, T04, T02, T08, then the walking skeleton (checkpoint 0), then the kernel in dependency order, then products. T11, T16, T18, T19, T20, T30, T31, T34 are split into halves named `a` and `b`. Amends U-D37 (the path gains the skeleton) and drops the day-one counts. | the stated order broke its own Consumes column in six places and put the only integration test last | [lithos 14.3](../../spec/lithos/14_implementation_plan/14_3_work_breakdown.md#1435-critical-path-u-d37) |
| <a id="n14-l220"></a>N14-L220 | The profile version is the string `regolith-profile 1`; those bytes enter every `request_hash`. Its short form `v1` (the text after `regolith-profile `, prefixed `v`) is what a record, a report line and the producer request member `profile` print. | three spellings existed and one of them is hashed | [lithos 4.7](../../spec/lithos/04_regolith/4_7_numeric_profile.md), [lithos 14.6](../../spec/lithos/14_implementation_plan/14_6_release_plan_and_versioning.md) |
| <a id="n14-l221"></a>N14-L221 | The diagnostic JSON object carries `emitter` and `witness`; `Diagnostic.args` are named. | the runner compares both (lithos 11.11) and the object had neither | [lithos 4.10](../../spec/lithos/04_regolith/4_10_module_inventory.md#ic-diag-regolith-diag), [lithos 13.11](../../spec/lithos/13_compiler/13_11_diagnostics.md) |
| <a id="n14-l222"></a>N14-L222 | IC-COSIM framing: `u32` little-endian byte count then UTF-8 JSON, max 16 MiB, request/reply, `hello` and `load` frames, typed error reply. Proposed; chapter 11 states none: the chapter 11 owner should confirm. | no round-trip test was writable (crates S1-13) | [lithos 14.4](../../spec/lithos/14_implementation_plan/14_4_interface_contracts.md) |
| <a id="n14-l223"></a>N14-L223 | Retires Q136: quartzite v0 reads a quadrature timer with `sensor enc: count <timer> per_rev <n>` (quartzite 12.1). | the slice firmware and quartzite 12.1 use the take Q136 said did not exist (front CH1-F03 S0) | [lithos 1.4](../../spec/lithos/01_overview/1_4_tiers.md), [lithos 1.5](../../spec/lithos/01_overview/1_5_words_met_early.md) |
| <a id="n14-l224"></a>N14-L224 | An `unmodelled` body is a record body: `lithos fmt` writes the trailing comma when multi-line; K34 reads `term ("," term)* [","]`. | 3.3 L5 and K34 disagreed and the slice source was non-canonical either way (front F3-02). Needs the 14.5.4 / quartzite G.1 comma (section 3) | [lithos 3.6](../../spec/lithos/03_syntax/3_6_shared_forms.md) |
| <a id="n14-l225"></a>N14-L225 | `tools/grammar/` was not delivered; until it is rebuilt no fence is claimed to parse and the baseline is empty. | the grammar claimed an oracle nobody has (front F3-05) | [grammar.ebnf.md](../../spec/lithos/03_syntax/grammar.ebnf.md) |
| <a id="n14-l226"></a>N14-L226 | The PEG control and expression terminals (`if match for while loop return break continue select derived`) are not names in a value position; such a use is `R10102 reserved_word_as_name`. | the PEG tried them before `NAME` with no named code (front F3-10) | [lithos 3.2](../../spec/lithos/03_syntax/3_2_lexical_grammar.md) |
| <a id="n14-l227"></a>N14-L227 | A fluorite `demand` with no `refines` leaves the rows it would prove open with reason `no_prover` (a report in plain `check`). | 1.7 order of work otherwise made plain `check` exit 1 for the whole napkin phase (front CH1-F09). Also needs the same sentence in 10.1 step 3 (section 3) | [lithos 1.7](../../spec/lithos/01_overview/1_7_starting_a_new_design.md) |
| <a id="n14-l228"></a>N14-L228 | An external non-math pack runs only as an `[adapters.<id>]` entry until it has an engine id; any other run is `P00205 adapter_undeclared`. | an unpinned executable's results were accepted (security S15; fails closed) | [lithos 10.5](../../spec/lithos/10_tools/10_5_feldspar.md) |

Placeholder mapping used in the spec text: crates_design IP-X<n> = N14-L(209+n) (IP-X1 = N14-L210 .. IP-X12 = N14-L221). IP-X6 (N14-L215) is applied only in part: see section 4.

## 2. CODES.md changes

| change | old | new |
|---|---|---|
| R10102 meaning | `one of the 14 G words (`and`, `or`, `not`, `in`, `before`, `after`, `implies`, `true`, `false`, `none`, `auto`, `use`, `let`, `const`) in a name position` | `one of the 18 G words (.. `const`, `orelse`, `try`, `else`, `within`) or a PEG control or expression terminal (`if match for while loop return break continue select derived`, N14-L226) in a name position` |
| new row (front F3-04) | -- | `R10107 line_end_or_tab_noncanonical` : a CR before LF or a TAB outside strings, reported once per file at level `report`, fix-it `lithos fmt` (3.2), v0, defining section 13_11, case stub |
| new row (front F3-04) | -- | `R25415 interval_half_open_quantity` : `a..b` on a non-integer quantity, level `report`, fix-it `..=` (3.4, CANON K15), v0, defining section 4_11, case stub |

Paired spec text, to land with the two rows (held back here because codes_lint refuses an unregistered code):
- 03_syntax/3_2_lexical_grammar.md old: `reported once per file at level `report`,` new: `reported once per file as `R10107 line_end_or_tab_noncanonical` (level `report`, fix-it `lithos fmt`),`
- 03_syntax/3_4_quantities.md old: `is a `report` (` (the half-open sentence) new: `is `R25415 interval_half_open_quantity`, level `report` (`
- 13_compiler/13_11_diagnostics.md old: ``R10103 unit_bare_si_prefix` to `R10106 name_case_invalid`` new: ``R10103 unit_bare_si_prefix` to `R10107 line_end_or_tab_noncanonical``
- also add `* text eol=lf` to the repository `.gitattributes` (14.1 layout; this repo is developed on Windows).

## 3. Out-of-scope edits (exact old -> new)

1. 04_regolith/4_10_module_inventory.md: apply the crates design (audit crates_design, scratchpad) section 4.2 (E-4.10-1 .. E-4.10-18) verbatim, with IP-X<n> -> N14-L(209+n); it is copied below. It moves `fmt`, `ObligationRow`, `Lock`, `scan_proof_files`' types into 4.10. Until it lands, 14.4 (this ticket) no longer prints those names, so they have no Rust block.
2. DECISIONS.md: rows of section 1; IP-9 old `is a kernel crate at layer L5` new `is a kernel crate above `regolith-tir``; IP-10 old `the blocks of 14.4` new `the blocks of 4.10 and 14.4`; IP-11 amended by N14-L213; U-D16 amended by N14-L216 (`in code` -> `as data rows, and in code for grammars`); U-D26 narrowed by N14-L204; U-D36, U-D37 amended by N14-L214, N14-L219; Q136 retired by N14-L223; U-D47 link to `14_4_interface_contracts.md#ic-ledger-regolith-obligation-t15` still resolves (an `<a id>` kept in the 14.4 index) but should move to `04_regolith/4_10_module_inventory.md#ic-ledger-regolith-obligation`.
3. CANON K1 (N14-L208): after `the seven cuprite keywords;` add `a named export (`require <name>: .. proved_by ..`, 2.4.5) is also an `Obligation@1`, id `<exporter subject>.<name>`, with no `bounds` or `named_carries`;`. CANON K8 `Obligation@1` row: same sentence. (N14-L206): K1 add ``board.<x>` in an id abbreviates `cuprite:<board>[@<rev>].<x>`; its subject is the board, its writer is `producer`.`
4. GLOSSARY.md:904 old `an exported or keyworded row with no proof because its prover is not in the workspace; counted in `open_obligations`` new `an exported or keyworded row with no proof at level `report` in plain `check`: its prover is not in the workspace, or it returned `unproved: missing_evidence`; counted in `open_obligations``; :906 old `exported or keyworded rows with no proof because their prover is not in the workspace (level `report`)` new as 1.5 now reads (`at level `report` in plain `check`: the prover is not in the workspace (`no_prover(..)`), or it returned `unproved: missing_evidence` for a test result not yet in the tree (lithos 10.1, Workspace check step 3)`) (CH1-F02 S0).
5. 10_tools/10_1_lithos_cli.md step 3: old `(reason `no_prover(<product>:<unit>)`; the row counts in `open_obligations`), and also when the prover returned `unproved: missing_evidence`` new `(reason `no_prover(<product>:<unit>)`), and also when the prover returned `unproved: missing_evidence`` and append to that sentence `; both count in `open_obligations``; add `a fluorite `demand` with no `refines` is no prover for the rows it would prove (N14-L227)` (CH1-F02, CH1-F09).
6. 10.1 `lithos test` card row Tier: old ``--level sim` core [0.1]; every other level and flag evidence [0.2]` new ``--level sim` with `--readonly`, `--seed`, `--keep-going` and `--accept` (sim goldens) core [0.1]; every other level and flag evidence [0.2]`; verb index row `test` (other levels and flags) accordingly (CH1-F01 S0).
7. 10.1 Per-compiler surface: state `derived/quartzite/<program>/@default.bin` as the image of the `<default>` selector (CH1-F16). 10.1 records table `dependency_set` old ``claim`, `nodes` [node id]` new ``claim`, `nodes` [node id], `edges` [[node id, node id]]` and CLI action `in-memory incremental bookkeeping (U-D13); written to `.lithos/run/` for `lithos why`` (F13-09).
8. 04_regolith/4_8_carries.md:12 old `(`R00802 header_order_invalid` for a missing, repeated or out-of-order field)` new `(`R00802 header_order_invalid` for a field its role uses (2.4.2) that is missing, or a repeated or out-of-order field)` (CH2-18).
9. 14_5_first_vertical_slice.md: add the trailing comma after `retire: bench(clock)` in the multi-line `unmodelled rel_eps { .. }` body (N14-L224; same in quartzite G.1); `safe(off: low)` (two lines) and `levels: [low, low]` -> `.low` (3.1 principle 6: a closed-set value is `.member`) or register the cuprite level words (open choice, F3-12); out_6 `cuprite:esc_a.drive_a.fit.1` -> `cuprite:esc_a.drive_a.fit` (generation 1) (CH2-23).
10. registry/keywords.tsv (via its generator): tier of quartzite `state`, `plant` -> `v0`, hematite `part` -> `v0`, and a 1.4 sentence on what the tier column means (CH1-F04; open if the column is informational).
11. regolith_s0_design 1.7: the 4.11 row and `conformance/lithos/R00805_number_not_exact/card.md` message text (not in this scope).

## 4. Open for Logan

- IP-X6 (N14-L215), the `design/` half: whether `design/*.grmb` is authored (the repo instructions) and U-D39 (`lithos.arch.md` normative, `.grmb` generated) is reversed. Applied here: the rest of the layout (`docs/spec/` the one normative copy, flat `crates/`, data files in their crate). Kept as U-D39 says: the `design/` line of 14.1.2, `tools/arch_to_grmb.py`, T40's products, 14.7.6.
- security S7 (producer isolation by OS sandbox, fail closed with `M00129 isolation_unavailable`): a real policy choice (it stops producers on hosts without a sandbox). Not applied.
- security S8 (symlinks under `--out`, `M00130 path_refused`) and S14 (producer table authoritative over a response's claims, `R00814 posture_exceeds_producer`) in 10.5:55: fail-closed text is ready in the security audit; held back only because both need new CODES rows. Recommend apply with the rows.
- security S13 (a source `policy { }` may only tighten `[policy]`; 2.2:39 says it overrides): policy choice; touches 2.2 (mine), 10.2, 4.7.
- 14.4 IC-COSIM framing (N14-L222) is new text; the chapter 11 owner should confirm.

## 5. Findings rejected or amended (with reason)

- F3-01, F13-02: settled by batch 3 (N14-L185); not redone.
- F13-11: the `phase_limit` half rejected: 13.9's workspace is `esc_f` and has no such export (the audit read 14.5's `esc_a`). Applied: a sentence that the seam 10 row is left out.
- F13-05: applied as N14-L216 (crates_design IP-X7) instead of the audit's wording.
- F3-12 lambda (`|params| -> T { body }`): the form is no longer in 3.3 (no edit). 13.4 item row: cites the PEG rule now.
- CH1-F07 (5 mOhm), CH2-02's 14.5 path: already fixed in main; the 1.4 replace applied where the text was still present.
- CH2-10: the two-column split of Table A rejected; one rule line (N14-L206) settles the subject.
- CH2-11: amended: the `Plant@1` carry is `scope`; an authored plant term caps the grade through its own leaf. The `:89` clause kept, reworded.
- CH2-19: kept the word `bench_result` as an alias of a level `bench` `TestResult@2` rather than renaming in 14.5 and 10.1.
- CH2-25 `R00803` vs `R26002` split: not applied (already split by 2.4.4's first sentence: kind word vs stored type).
- crates S2-3 (five characters): the line was in the deleted 14.4 IC-DIAG block; route to 4.10 if it also says five. S2-15, S2-16, S2-17: not touched (as crates_design).
- crates_design D-CASE-1: already handled in batch 1 (N14-L173..L179); not redone.

## 6. crates_design section 4.2 (for 4.10, verbatim with ids mapped)

#### `04_regolith/4_10_module_inventory.md`

**E-4.10-1** (4_10:7).
- old: `lists the same contracts with the task that produces each and the tasks that consume it; the shapes there and here are one contract, and a change to either is the same contract bump.`
- new: `indexes these contracts with the task that produces each, the tasks that consume it and its cases, and holds the wire and workspace contracts; it prints no kernel signature. The blocks below are the only text of the kernel contracts (N14-L210).`

**E-4.10-2** (4_10:9), append to "How to read an interface contract":
- new: ` An error type a block annotates with a code implements `Into<Diagnostic>`, and that conversion is the only place the code is named. A type name used by two or more crates has its home in the Shared types table below; every other type a block names without defining is the owning task's (IP-10).`

**E-4.10-3** (4_10:40).
- old: `Neighbours that are not regolith and that regolith never depends on: `lithos-protocol` (the NDJSON record, producer and cosim wire schemas, [13. Compiler](../13_compiler/README.md)), `lithos-io` (the one file writer), `magnetite` (manifest, packages, keys) and `lithos-cli`
- new: `Neighbours that are not regolith: `lithos-protocol` (the NDJSON record, producer and cosim wire schemas, [13. Compiler](../13_compiler/README.md); serde types only, read by `regolith-obligation`), and three that regolith never depends on: `lithos-io` (the one file writer), `magnetite` (manifest, packages, keys) and `lithos-cli`

**E-4.10-4** Replace 4_10:42-57 (the `### Build layers` body: the sentence, the fence and the
paragraph after it; keep the heading, two links point at `#build-layers`) with:

```
### Build layers

The dependency table and the layers derived from it are [14.2](../14_implementation_plan/14_2_dependency_dag_and_layers.md); this section repeats neither. No `regolith-*` crate depends on a product crate, on `lithos-io` or on `magnetite` (rule R-d), and no product crate depends on another product's crates (decision U-D3).

### Shared types

| Type | Home crate | Used by |
|---|---|---|
| `Span`, `Symbol`, `ProductLetter`, `Letter` | `regolith-diag` | every crate that names a source position, an identifier or a product |
| `Sha256`, `ProfileVersion` | `regolith-hash` | syntax (`semantic_hash`), carry (`request_hash`, `parse`), profile (the value `PROFILE`) |
| `SourceId`, `SourceBox`, `Dist` | `regolith-uncertain` | sym, records, checkers, profile |
| `Mat<T>`, `Poly<T>` | `regolith-structured` | profile, sym, lti, checkers |
| `Tf<D>`, `Ss`, `Certificate` | `regolith-lti` | network, checkers |
| `BlobRef` | `regolith-store` | carry, lithos-io |
| `Carry`, `CarryRef`, `Lock`, `LockEntry` | `regolith-carry` | tir, query, obligation, lithos-io, magnetite |
| `FactBase` | `regolith-tir` | products, lsp |
| `Diagnostic`, `Code` | `regolith-diag` | every crate that reports |
```

**E-4.10-5** IC-NUM. Add one line after `pub fn enclose(..)` and replace the round-trip clause.
- new line: `pub struct ExactExpr { terms: Vec<Exact> }                       // a sum with at most one term per pi power`
- old (Invariants): `` `from_decimal(to_shortest_decimal(x)) == x` and the reverse byte for byte (golden corpus) ``
- new: `` for every `x` with `pi_pow == 0` and a denominator `2^a 5^b`, `from_decimal(to_shortest_decimal(x)) == x`; for every canonical decimal string `s`, `to_shortest_decimal(from_decimal(s)) == s` byte for byte; any other `x` prints as `p/q` or `p/q*pi^k` (the rational string of IC-HASH) (corpus `conformance/profile/decimal_10k.txt`) ``
- old (comment on `enclose`): `// mixed pi powers and irrational values; never a float`
- new: `// mixed pi powers; never a float`

**E-4.10-6** IC-UNITS: no signature change (4_10 wins over 14_4). In the comment of 4_10:91:
- old: `// from data/units.toml plus product fragments, merged at kernel build`
- new: `// from data/units.toml plus data/fragments/<letter>.toml, merged by build.rs through UnitTable::load (N14-L216)`

**E-4.10-7** IC-BAND. `narrows_ok` and `drift` gain their type parameter; constructors and
`SourceBox` are added; `correlate` leaves the `impl` (it has no `self`). Replace 4_10:115-125
(from `impl<Q> Band<Q> {` to the `drift` line) with:

```rust
pub struct SourceBox { axes: Vec<(SourceId, Interval<Exact>)> }      // a box over named sources; sorted by SourceId
pub struct SourceTable { .. }                                        // SourceId -> Source; one per compilation
pub enum ElemFn { Recip, Sqrt, Exp, Ln, Sin, Cos, Atan, Abs, Pow(i32) }   // the engine's own partials (4.4); nothing here calls regolith-sym
impl<Q> Band<Q> {
    pub fn exact(x: Exact, unit: Unit) -> Band<Q>;
    pub fn from_source(x0: Exact, s: &Source, unit: Unit) -> Band<Q>;
    pub fn add(&self, o: &Band<Q>) -> Band<Q>;  pub fn sub(&self, o: &Band<Q>) -> Band<Q>;   // shared sources cancel exactly
    pub fn scale(&self, k: &Exact) -> Band<Q>;
    pub fn mul<R, S>(&self, o: &Band<R>) -> Band<S>;  pub fn div<R, S>(&self, o: &Band<R>) -> Result<Band<S>, BandError>;   // fresh remainder, conservative
    pub fn apply<R>(&self, f: ElemFn) -> Result<Band<R>, BandError>;                         // fresh remainder, conservative
    pub fn linear<R>(x0: Exact, partials: &[(Band<()>, Exact)], remainder: Exact, unit: Unit) -> Band<R>;   // a caller that has exact partials (regolith-sym) builds the band
    pub fn nominal(&self) -> Exact;
    pub fn wc(&self) -> Interval<Exact>;
    pub fn sens(&self) -> Vec<Sens>;
    pub fn stat(&self, k_sigma: Exact, sources: &SourceTable) -> Result<Interval<Exact>, BandError>;   // R25409 stat_without_distribution, R25411 ksigma_on_asymmetric, R25412 rss_confidence_missing
    pub fn q(&self, p: Exact, sources: &SourceTable) -> Result<Interval<Exact>, BandError>;            // inline for all-norm or all-lognorm
    pub fn coefficient(&self, s: &SourceId) -> Exact;                // dObs/ds_k, read by K35
}
pub fn correlate(group: &[SourceId]) -> CorrelationGroup;
pub fn narrows_ok<Q>(new: &Band<Q>, old: &Band<Q>, instrument_res: &Interval<Exact>, serial_hull: &Interval<Exact>, covered_box: &SourceBox) -> Result<(), NarrowBreach /* R26330 narrow_not_enclosed */>;
pub fn drift<Q>(a: Interval<Exact>, life: &Interval<Exact>) -> Band<Q>;   // life: the boundary.life axis as a span
```

**E-4.10-8** IC-LEX, IC-CST, IC-AST. Replace 4_10:135-148 (the Rust fence body) with:

```rust
// owned by T08 (IC-LEX, IC-CST)
pub enum WordClass { ItemHead, ClauseWord { introducer: Symbol }, Reserved /* the 14 G words and orelse try else within */ }
pub struct WordRow { word: Symbol, class: WordClass, product: Option<ProductLetter> /* None: a kernel word */ }
pub fn merge_words(core: &str, fragments: &[(ProductLetter, &str)]) -> Result<Vec<WordRow>, RegistrationError>;   // called by build.rs over data/keywords/; a collision without a homonym row (3.2) is Err, so a build failure
pub fn words() -> &'static [WordRow];                             // the merged table of this kernel build
pub struct KeywordTable { items: Vec<WordRow>, grammars: Vec<BodyGrammar> }   // one product's view: kernel rows, its own rows, its grammars
pub fn lex(src: &[u8]) -> TokenStream;                            // never fails: bad bytes become error tokens (R10101 lexical_invalid)
pub fn parse(tokens: &TokenStream, table: &KeywordTable) -> Cst;  // error-tolerant; error nodes span bad tokens; resumes at the next item keyword
pub fn print(cst: &Cst) -> Vec<u8>;                               // byte-identical to the source
pub fn fmt(cst: &Cst, layout: &LayoutTable) -> Vec<u8>;           // trivia only; applies exactly the retired-spelling fix-its
// owned by T09 (IC-AST, IC-FRONTEND)
pub trait FrontEnd {
    fn product(&self) -> ProductLetter;  fn extension(&self) -> &str;  fn grammars(&self) -> &[BodyGrammar];
    fn check_kinds(&self) -> &[CheckKindRow];  fn relation_restrictions(&self) -> &RelationTable;
    fn producers(&self) -> &[ProducerSig];  fn checkers(&self) -> &[CheckerSig];
}
pub fn register(front: &dyn FrontEnd) -> Result<KeywordTable, RegistrationError>;   // at product start: every head word of the product's rows has exactly one grammar
pub fn lower(cst: &Cst) -> (Ast, Vec<Diagnostic>);                // spans kept; retired spellings reported with a machine-applicable fix-it
pub trait ResolveCtx { fn qualify(&self, name: &Path, at: Span) -> Option<CanonicalPath>; }   // implemented by regolith-tir; a test implements it over a map
pub fn semantic_hash(node: &AstNode, ctx: &dyn ResolveCtx, profile: ProfileVersion) -> Sha256;   // CANON K7 rules (1)-(6); ProfileVersion is regolith_hash's
pub fn parse_term(cst: &CstNode) -> Result<TermDecl, Diagnostic>; // CANON K34
```

and in the Responsibility line of 4_10:132:
- old: `the CANON K34 term grammar, front-end registration.`
- new: `the CANON K34 term grammar, the merged word table (data rows per product, N14-L216) and front-end registration of grammars.`

**E-4.10-9** IC-TIR. Replace 4_10:158-161 with the block below, and see E-14.3-4 for the
"Day one" consequence (S1-1). The members named here are the floor of the T10 freeze PR, not its
whole content.

```rust
pub struct FactBase { .. }                                        // stage 0 (13.3): accepted carries, narrowed records, the unit and kind tables, the profile, the lock
impl FactBase { pub fn load(carries: &[Carry], records: &[Record], units: &UnitTable, lock: &Lock) -> Result<FactBase, Vec<Diagnostic>>; }
pub struct ValueId(u32);  pub struct ItemId(u32);
pub struct TirValue { repr: Repr, dim: Dim, kind: KindId, domain: Domain, frame: Option<FrameId>, band: BandClass, shape: Shape, span: Span }
pub struct TirItem { id: ItemId, head: Symbol, name: CanonicalPath, values: Vec<ValueId>, children: Vec<ItemId>, span: Span }
pub struct Tir { .. }
impl Tir {
    pub fn items(&self) -> &[TirItem];  pub fn item(&self, id: ItemId) -> &TirItem;  pub fn value(&self, id: ValueId) -> &TirValue;
    pub fn band(&self, id: ValueId) -> Option<&Band<()>>;  pub fn uses(&self) -> &[Binding];  pub fn sources(&self) -> &SourceTable;
}
pub fn resolve_and_type(ast: &Ast, facts: &FactBase, spine: &SpineRules) -> Result<Tir, Vec<Diagnostic>>;
pub fn resolve_use(u: &UseHeader, facts: &FactBase) -> Result<Binding, Vec<Diagnostic>>;   // R26001 no_edge-R26007 carry_failed, R26101 case_space_unmapped
pub fn freshness_all(uses: &[UseHeader], facts: &FactBase) -> Vec<Diagnostic>;           // one batched R26005 carry_stale before other stage-2 work
```

(The `R26201 intent_reads_use`-`R26205 carry_cycle` range leaves the `resolve_use` comment: by
the 11_11 emitter row those are `kernel(ledger_join)` codes, owned by T15. See section 7.)

**E-4.10-10** IC-SYM (4_10:187), the S0-4 cycle.
- old: `Callers in v0: the compilers that emit `Dynamics@1` (hematite, fluorite, the cuprite plant composer) and `regolith-uncertain` (closed-form partials);`
- new: `Callers in v0: the compilers that emit `Dynamics@1` (hematite, fluorite, the cuprite plant composer) and `regolith-lti`; `regolith-uncertain` never calls this crate (a caller with exact partials builds the band through `Band::linear`);`
- and in `04_regolith/4_9_kernel_libraries.md` line 51, old: `exact differentiation (the source of `.sens` partials for closed forms)` -> new: `exact differentiation (exact partials for a compiler that derives a closed form; the band engine has its own elementary partials, 4.4)`
- old (Codes sentence of 4_10:187): `` Codes: `R26338 dynamics_hand_unlinked`, `R26339 dynamics_algebraic_loop`, `R26340 sym_fuel_exceeded`. ``
- new: `` Codes: `R26339 dynamics_algebraic_loop`, `R26340 sym_fuel_exceeded` (`R26338 dynamics_hand_unlinked` compares two plants and a `computed_from` link, which this crate never sees: it is `regolith-obligation::check_relation`). ``

**E-4.10-11** IC-STORE. Replace 4_10:290-296 (the fence body) with:

```rust
pub struct BlobRef { pub sha256: Sha256, pub bytes: u64, pub uri: Option<Uri> }
pub struct Store { root: PathBuf /* .lithos/store */, remote: Option<Uri> }
impl Store {
    pub fn path_of(&self, h: &Sha256) -> PathBuf;                  // where lithos_io::Writer::put_blob writes; this crate opens no file for writing (N14-L217)
    pub fn get(&self, r: &BlobRef) -> Result<Vec<u8>, StoreError>; // M00106 store_ref_missing, M00118 store_hash_mismatch
    pub fn gc_plan(&self, pinned: &HashSet<Sha256>) -> GcPlan;     // never lists a member of `pinned`; the caller fills `pinned` from every spent set and retire row (K21)
}
```

**E-4.10-12** IC-CARRY. Add after the `KindRegistry` lines (4_10:281-282), inside the fence:

```rust
// the lock (CANON K21; text form: 10.1, lithos.lock). The one lock type of the workspace (N14-L213).
pub struct Lock { locked: Vec<LockedLine>, packages: Vec<LockEntry>, engines: Vec<EngineLine>, store: Option<StoreLine>, computed: Vec<ComputedLine> }   // `lithos-lock 1`
impl Lock {
    pub fn parse(bytes: &[u8]) -> Result<Lock, Vec<Diagnostic>>;    // M00108 lock_conflict_markers; a function of bytes
    pub fn print(&self) -> Vec<u8>;                                // canonical: sections in order, each sorted, one entry per line; parse(print(l)) == l
    pub fn lock_hash(&self) -> Sha256;                             // sha256 of the lines from `[locked]` to the line before `[computed]` (decision Q795)
}
```

and replace `LockView` by `Lock` at 4_10:280, 322, 333; in the K21 row of the CANON table
(4_10:425):
- old: `` `regolith-store`; the lock reader `LockView` in `regolith-carry` (the writer is `lithos-io`) ``
- new: `` `regolith-store`; the lock type `Lock` (parse, print, `lock_hash`) in `regolith-carry`; the lock file protocol in `lithos-io` ``

and in the Invariants line of IC-CARRY append: `` `parse` and `print` of a carry and of the lock never open a file. ``

**E-4.10-13** IC-PROFILE (4_10:244).
- old: `pub const PROFILE: ProfileVersion = ProfileVersion("regolith-profile 1");`
- new: `pub const PROFILE: ProfileVersion = ProfileVersion("regolith-profile 1");   // the type is regolith_hash::ProfileVersion; these bytes enter every request_hash; short form "v1" (N14-L220)`

**E-4.10-14** IC-LEDGER. Add after the `Claim` line (4_10:306), from 14_4:252:

```rust
pub struct ObligationRow { id: SubjectId, keyword: Symbol, expr_hash: Sha256, named_carries: Vec<CarryRef>, bounds: Bounds, proved_by: ProverRef, at: Option<Grade>, hard_limit: bool }  // Obligation@1 (K8)
```
and in 4_10:322 add the comment `// ProductRecords: the lithos-protocol record set of one product run`.

**E-4.10-15** IC-DIAG (4_10:347, 349), S1-12.
- old: `pub struct Diagnostic { code: Code, args: Vec<Arg>, span: Option<Span>,`
- new: `pub struct Diagnostic { code: Code, args: Vec<(Symbol, Arg)> /* the witness fields, by name */, emitter: Emitter, span: Option<Span>,`
- old: `// {"v":1,"code":..,"slug":..,"severity":..,"span":{..},"message":..,"fixit":{"text":..,"replace":{..}},"notes":[..]}`
- new: `// {"v":1,"code":..,"slug":..,"severity":..,"emitter":..,"span":{..},"message":..,"witness":{<name>:<rendered value>,..},"fixit":{"text":..,"replace":{..}},"notes":[..]}`
- add a line after `Registry`: `pub struct Span { file: Symbol, line: u32, col: u32, len: u32 }  pub struct Symbol(..);  pub enum ProductLetter { Q, G, C, H, F }   // the shared vocabulary (Shared types)`
- the same `emitter` and `witness` members are added to the object in 13_11 (the JSON paragraph near line 52) and to the `diagnostic` row of the 10_1 records table.

**E-4.10-16** IC-RNG (4_10:402): no change (rng now depends on hash, E-14.2-2).

**E-4.10-17** IC-LSP (4_10:409), S1-15. Add a fence:

```rust
pub fn serve(front: &dyn FrontEnd, check: &dyn Fn(&WorkspaceView) -> Vec<Diagnostic>, io: LspIo) -> Result<(), LspError>;   // `check` is the product's own check entry; the server calls no product crate
```

**E-4.10-18** Inventory table (4_10:18), syntax row: old `` the K34 term grammar, `impl FrontEnd` `` -> new `` the K34 term grammar, the merged word table, `trait FrontEnd` ``. Row of 4_10:17 is already right (`debt coefficient`).

