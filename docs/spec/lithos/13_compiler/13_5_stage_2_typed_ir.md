Up: [13. Compiler architecture](README.md) | Prev: [13.4 Stage 1: lossless CST and AST](13_4_stage_1_cst_and_ast.md) | Next: [13.6 Domain IRs](13_6_domain_irs.md)

# 13.5 Stage 2: the typed IR and the type spine

Status: current

The TIR is the AST after name resolution and type checking against the regolith type spine ([lithos 4.5](../04_regolith/4_5_type_spine.md)). It is the last form all products share, and the form every domain IR hangs off. `regolith-tir` builds it (`resolve_and_type(ast, facts, units, spine)`); a product adds its own axes and rules on top (quartzite's THIR adds intervals per store, float classes, polarity, store modes and more, [quartzite s29](../../quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/00_29_compiler_pipeline_stages_what_each_ir_feels_l.md)).

| Spine axis | Carried on every TIR value | Refusal |
|---|---|---|
| Representation | the storage form: exact, fixed, float, restricted range | `R25001 narrowing_without_mode`, `R25006 restricted_unchecked`, `R25008 sat_on_checked_port`, `R25506 float_equality` |
| Dimension | an exact exponent vector (seven SI bases, angle and count, rational exponents) | `R25201 dimensionless_literal` (a bare literal where a unit is required); `R25314 angle_exponent_mismatch` (CANON K22); two different dimensions combined are `R25301 kind_mismatch` (decision Q286: every kind fixes its dimension, so a dimension mismatch is a missing kind-table row and has no code of its own) |
| Kind | a lattice tag set by unit symbol or kind word | `R25301 kind_mismatch` to `R25304 angle_exponent_lost`, `R25309 db_ratio_mixed` to `R25312 impedance_band_mismatch`, `R20102 kind_ambiguous_type` |
| Domain | the transform domain of [lithos 3.5](../03_syntax/3_5_type_spine.md) (`time`, `s`, `z<ts>`, `freq`, `phasor<f0>`, `log`), a phantom parameter of the carriers `signal`, `sampled<ts>`, `tf`, `spectrum` | `R25305 tf_domain_mismatch`, `R25306 signal_domain_mismatch`, `R25307 sample_period_mismatch` |
| Frame | a frame tag on vectors, poses, loads and geometry | `R25308 frame_mismatch` |
| Band class | point `Q`, `Interval<Q>`, `Band<Q>`, `Stat` | `R25403 interval_as_number`, `R25407 rss_on_hard_limit`, `R25410 stat_mixed_with_wc` |
| Shape | matrix and vector shapes | `R25705 shape_mismatch` |

Shape is a TIR attribute checked alongside the spine; it is not a seventh spine level ([lithos 4.5](../04_regolith/4_5_type_spine.md)). A name that resolves to no item in scope is `R20201 name_unresolved` in every language (13.11).

## Resolving a `use`

A `use` is checked by the same compiler, in the same pass and with the same codes as a local binding ([lithos 2.4.6](../02_boundaries/2_4_interface_catalogue.md)). In the TIR, a `use` resolves to a typed binding whose value is the accepted carry's records (`resolve_use(header, facts)`). Checks 1 to 10 of [lithos 2.4.6](../02_boundaries/2_4_interface_catalogue.md) run here:

| Check | Information needed | Code |
|---|---|---|
| 1 edge, 2 registry, 3 resolution | the edge table (CANON K4), the carry registry (CANON K8), the subject index (CANON K1) | `R26001 no_edge`, `R26002 registry_mismatch`, `R26003 subject_unresolved` |
| 4 integrity, 5 freshness | the stage 0 hashes (a compiler-formed request: 4.8) | `R26004 carry_hand_edited`, `R26005 carry_stale` |
| 6 verification | the checker re-run named in the carry | `R26006 claim_refuted`, `R26007 carry_failed`; a failed recheck certificate is `R26334 proof_recheck_failed` |
| 7 dimension, kind, domain, frame | the spine on the binding | `R25201 dimensionless_literal` for a bare literal; `R25301 kind_mismatch` to `R25312 impedance_band_mismatch` for dimension, kind, domain and frame |
| 8 band | the band class and distribution of the binding's sources | `R25409 stat_without_distribution`, `R25407 rss_on_hard_limit`, `R25408 rss_kink` |
| 9 case space | the carry's `over` set against the slot's | `R26101 case_space_unmapped` |
| 10 role | the carry's role and the reader's position | `R26201 intent_reads_use`, `R26202 product_reads_proof`, `R26203 exporter_reads_own_value` (`R26204 proof_hand_written` is a tree scan of `lithos check`, CANON K33) |

Read sites that name a `#fit` subject must pin `#fit=<n>` literally (`R26332 fit_unpinned`, CANON K7); a board read names one revision per workspace (`R26335 rev_incoherent`, CANON K23).

Checks 11 (cycles, `R26205 carry_cycle`, `R26337 computed_from_missing`) and 12 (ledger closure, `R26301 export_unproved`, `R26302 export_refuted_or_undergraded`, `R26303 proof_without_export`, `R26305 evidence_conflict`, `R26309 proof_proposition_mismatch`, and the product absence codes of CANON K3) need more than one product's carries, so no compiler raises them; nor does a compiler raise proof staleness (`R26310 proof_stale`, CANON K32) or re-derivation (`R26204 proof_hand_written`, CANON K33). The release refusals `R26306 unspecified_at_release`, `R26307 allocated_at_release` and `R26308 sketch_at_release` belong to `lithos check --release` alone. They are stage 2 codes because their information is the typed carry graph, but only `lithos check` holds that graph (the edges are CANON K4 and K36; the checks [lithos 2.4.6](../02_boundaries/2_4_interface_catalogue.md); 13.8, Same functions).

The one ledger-family code a compiler raises is from its release build: a release build reads the release record `ledger@release=<selector>` only to decide whether to emit (CANON K33 gate edge), and refuses a missing, stale, refused or older record as `R26341 ledger_not_released` ([lithos 10.1](../10_tools/10_1_lithos_cli.md)); a linked image whose hash differs from the record's `H_img` is `R26311 release_image_mismatch`. The record never enters the build's `request_hash` or any carry the build exports.

**Guarantee.** After stage 2, every expression has a full spine type, every authored number has a `source`, and every `use` is a typed, accepted, fresh binding (or the run has failed). The TIR is also where each value's uncertainty sources are named: every toleranced literal (`+/- 0.1mm ~ norm(3sigma)`) and every source carried in by a `use` becomes one named noise symbol of the affine engine ([lithos 4.4](../04_regolith/4_4_affine_engine_and_two_bounds.md)); the symbol's identity is the pair (instance path, declaring site) of chapter 4, 4.4 (`SourceId`), so a reader's combination stays correlated with the writer's. Later forms combine those symbols and never invent new ones. A producer result that needs a fresh symbol enters through stage 0 as a carry.
