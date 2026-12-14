# 32. Error codes -- stage 1

**Stage 1.** Layer: stage 1, CST/AST (syntax, spelling, parse, policy levels, waivers, ladder and probe grammar, lints). Columns and card letters: [00_intro_and_rules.md](00_intro_and_rules.md).

| Code | Message | Severity | Layer | Sec | Card |
|---|---|---|---|---|---|
| `Q10001 tier_construct_not_in_tier` | construct outside implemented tier (syntax) | error | 1 CST/AST | 0.5 | row |
| `Q10002 bringup_at_release` | `--release` build of a program that carries the `bringup` profile (checked over the whole release closure) | error | 1 CST/AST | 27.3a | row |
| `Q10003 runtime_key_missing` | no trigger remains: a `runtime` entry a program needs and did not write is `Q34401 runtime_entry_missing`, raised at stage 3, where the services entered are known (20.0 rule 2, decision N14-Q264); the row and its case stay until the retirement is applied (RENUMBER) | error | 1 CST/AST | 20.4 | row |
| `Q10206 pipeline_binder_multiple` | parse error: more than one $ binder in a stage | error | 1 CST/AST | 2.0, 15.3 | row |
| `Q10207 waiver_because_missing` | parse error: because: missing or empty on a waiver other than an `unsafe` site (27.4) | error | 1 CST/AST | 2.0, 27 | row |
| `Q10208 type_outcome_union_unparenthesized` | `T!A \| B` unparenthesized in a type (fix-it T!(A \| B)) | error | 1 CST/AST | 2.0, 23.1 | row |
| `Q10209 try_on_right_of_operator` | `try` on the right of a tighter operator (a + try b) | error | 1 CST/AST | 2.0 | row |
| `Q10210 grammar_vec_units_mixed_names` | named and positional entries mixed in one vec units list | error | 1 CST/AST | 14.2, 40.1 | row |
| `Q10211 waiver_expires_missing` | `expires:` missing on a waiver other than a `relax` (`Q17204 cal_relaxation_unexpired`) or an `unsafe` site (27.4); add `expires: "<yyyy-mm-dd>"` | error | 1 CST/AST | 27.4 | row |
| `Q10301 spelling_outcome_none_member` | removed outcome spelling: a none member in a set | error | 1 CST/AST | 2.6, 23.1 | row |
| `Q10302 spelling_chain_mark_question` | ?> chain mark | error | 1 CST/AST | 2.6, 15.3 | row |
| `Q10303 spelling_pipeline_stage_method_arg` | method stage call without $ (parse(Hdr)) | error | 1 CST/AST | 2.6, 15.3 | row |
| `Q10304 spelling_unit_product_dot` | unit product written with . | error | 1 CST/AST | 2.6, 2.3 | row |
| `Q10307 spelling_at_not_address` | @ used for anything but an address | error | 1 CST/AST | 2.6 | row |
| `Q10308 spelling_wrap_store_mode` | store mode u16 wrap | error | 1 CST/AST | 2.6, 3.1 | row |
| `Q10309 spelling_poll_timeout` | poll_until(.., timeout:) | error | 1 CST/AST | 2.6, 21.1 | row |
| `Q10310 spelling_run_on_event` | run t(..) on e | error | 1 CST/AST | 2.6, 22.2 | row |
| `Q10311 spelling_arrow_kind_word` | leading route/stream/vector word on an arrow | error | 1 CST/AST | 2.6, 22.2 | row |
| `Q10312 spelling_panic_sites_policy` | policy release.panic_sites | error | 1 CST/AST | 2.6, 27.5 | row |
| `Q10313 spelling_absent_converges_word` | absent word: converges none or converges never | error | 1 CST/AST | 2.6 | row |
| `Q10314 spelling_await_until` | `await_until(c)` instead of `await c` | error | 1 CST/AST | 2.6, 21.1 | row |
| `Q10315 spelling_body_within_for_budget` | `within d` on lock, atomic or on_panic body instead of `budget d` | error | 1 CST/AST | 2.6, 21.1 | row |
| `Q10316 spelling_match_vs` | `match x vs b` three-way compare | error | 1 CST/AST | 2.6, 10.1 | row |
| `Q10317 spelling_divmod_operator` | `a /% b` instead of a.divmod(b) | error | 1 CST/AST | 2.6, 3.1 | row |
| `Q10318 spelling_inferred_set_lone_bang` | lone trailing `!` instead of `!auto` | error | 1 CST/AST | 2.6, 15.5 | row |
| `Q10319 spelling_waiver_assume_access` | assume_access(k, because:) instead of assume(access: k, because:); `k` is an access word (`.r`, `.w`, `.rw`), and any call named `assume_access` is refused (`assume_access(.rw, because: "..")`) | error | 1 CST/AST | 2.6, 0.1 | row |
| `Q10320 spelling_empty_type_never` | `never` instead of noreturn | error | 1 CST/AST | 2.6, 3.0 | row |
| `Q10321 spelling_deleted_policy_entry` | policy line naming one of the seven deleted entries | error | 1 CST/AST | 2.6, 27.5 | row |
| `Q10322 spelling_panic_policy_reset` | panic policy `reset` instead of reset_system | error | 1 CST/AST | 2.6, 23.3 | row |
| `Q10323 spelling_lint_level_warn` | lint level `warn` instead of report | error | 1 CST/AST | 2.6, 27.5 | row |
| `Q10324 spelling_outcome_bang_question` | removed outcome spelling T!? | error | 1 CST/AST | 2.6, 23.1 | row |
| `Q10325 spelling_pipeline_stage_field_arg` | field stage without $ (field(.f)) | error | 1 CST/AST | 2.6, 15.3 | row |
| `Q10326 spelling_tf_at_sample_rate` | tf<z @ fs> (fix-it tf<z, ts>) | error | 1 CST/AST | 2.6, 34 | row |
| `Q10327 spelling_absent_softfloat_none` | absent word: softfloat: none | error | 1 CST/AST | 2.6 | row |
| `Q10328 spelling_same_bits_operator` | `x ==! y` instead of x.same_bits(y) | error | 1 CST/AST | 2.6, 10.1 | row |
| `Q10329 spelling_inferred_arg_dotdot` | `Sensor<..>` instead of `Sensor<auto>` | error | 1 CST/AST | 2.6, 15.5 | row |
| `Q10330 spelling_waiver_assume_persisted` | assume_persisted(because:) instead of assume(persisted, because:) | error | 1 CST/AST | 2.6, 0.1 | row |
| `Q10331 spelling_waiver_assume_timing` | assume_timing (fix-it: delete it; timing is the A5 release term, 0.1): any call or clause named `assume_timing`, with or without arguments (`assume_timing(because: "..");`, `run t() every 1ms assume_timing;`) | error | 1 CST/AST | 2.6, 0.1 | row |
| `Q10332 spelling_waiver_dc` | dc(because:) instead of bandwidth: .dc assumed(because:) | error | 1 CST/AST | 2.6, 0.1 | row |
| `Q10333 spelling_waiver_remask_never` | remask never(because:) instead of remask off assumed(because:) | error | 1 CST/AST | 2.6, 0.1 | row |
| `Q10334 spelling_waiver_hv_only` | hv_only(because:) instead of debug: hv_only assumed(because:) | error | 1 CST/AST | 2.6, 0.1 | row |
| `Q10335 spelling_waiver_now` | .now(because:) instead of at: .now assumed(because:) | error | 1 CST/AST | 2.6, 0.1 | row |
| `Q10336 spelling_waiver_measured` | measured(because:) or timing: measured assumed(..) instead of timing: measured | error | 1 CST/AST | 2.6, 0.1 | row |
| `Q10338 spelling_optional_noreturn` | `?noreturn` | error | 1 CST/AST | 2.6, 3.0 | row |
| `Q10339 spelling_bang_noreturn` | `!noreturn` as an empty error set: an error set that is the single name `noreturn`, checked on the parsed tree (`u8!noreturn` parses; decision N14-Q182) | error | 1 CST/AST | 2.6, 3.0 | row |
| `Q10340 spelling_noreturn_outcome` | `noreturn!E` | error | 1 CST/AST | 2.6, 3.0 | row |
| `Q10341 spelling_top_level_var` | top-level var | error | 1 CST/AST | 2.6, 19.1 | row |
| `Q10342 spelling_top_level_state` | `state` at top level; move it into the task or handler body, or declare `shared` | error | 1 CST/AST | 2.6, 19.1 | row |
| `Q10343 spelling_modify_with_sugar` | reg.modify with { k: v } | error | 1 CST/AST | 2.6, 15.4 | row |
| `Q10344 spelling_tf_fs_parameter` | `tf<z, fs>` instead of `tf<z, ts>` | error | 1 CST/AST | 2.6, 34.1 | row |
| `Q10347 watchdog_block_retired` | retired `watchdog .. check_in [..]` block (fix-it writes the `supervise` tree): any item headed `watchdog` whose body has a `check_in` entry, `watchdog board.iwdg every 250ms { check_in [blink, ctrl]; }` | error | 1 CST/AST | 21.4, 2.6 | row |
| `Q10349 graph_query_retired` | retired `graph.*` intrinsic (fix-it writes the equivalent `select`) | error | 1 CST/AST | 35.1, 2.6 | row |
| `Q10350 numeric_priority` | integer in a priority position (`priority: 3`, `#[priority(..)]`) | error | 1 CST/AST | 20.1 | row |
| `Q15801 try_and_orelse_same_value` | try and orelse on one value | error | 1 CST/AST | 15.5 | row |
| `Q17201 policy_level_retries_below_min` | input.level_retries below 2 | error | 1 CST/AST | 22.3, 27.5 | row |
| `Q17202 policy_remask_bus_retries_below_min` | input.remask_bus_retries below 2 | error | 1 CST/AST | 22.3, 27.5 | row |
| `Q17203 policy_relaxation_unwaived` | std policy entry set to another value without assumed(because:) | error | 1 CST/AST | 27.5 | row |
| `Q17204 cal_relaxation_unexpired` | `relax <claim>` in a mode block whose `expires:` is missing or not `on mode_exit` | error | 1 CST/AST | 25, 27.4 | A |
| `Q18204 test_strict_fake_not_done` | strict fake dropped without done() | error | 1 CST/AST | 28.3 | row |
| `Q18208 mutant_survived` | mutant `<m>` of suite `<s>` survived: no test or claim kills it | error | 1 CST/AST | 28 | B |
| `Q18209 check_not_run` | required check `<check>` executed 0 times in the build report | error | 1 CST/AST | 27, 28 | B |
| `Q18210 channel_unexposed` | probe or `report` channel the board's `test_access` cannot expose | error | 1 CST/AST | 28.4 | row |
| `Q18211 probe_compiled_out` | release-variant test reads a probe compiled out of release (not listed in `budget { probes: [..] }`) | error | 1 CST/AST | 28.4 | row |
| `Q18212 expect_not_probe` | `expect` reads something other than a declared probe or a test-local value | error | 1 CST/AST | 28.4 | row |
| `Q18213 step_needs_missing` | step `needs` a step that does not exist | error | 1 CST/AST | 28.4 | row |
| `Q18214 step_cycle` | cycle in step `needs` | error | 1 CST/AST | 28.4 | row |
| `Q18215 observe_text_missing` | `observe` with no text | error | 1 CST/AST | 28.4 | row |
| `Q19901 lint_loop_bound_is_for` | loop bound n with a counter where for fits | lint (std: report) | 1 CST/AST | 2.6 | row |
| `Q19902 lint_naming` | naming convention | lint (std: error) | 1 CST/AST | 2.1, 2.6 | row |
