# Ticket ~D5YA5NX: conformance cases affected by the decider rows

Status: current

The delegated decider (rows N14-L308..L342, N14-Q171..Q182, N14-C94..C103, N14-M222..M229, N14-H50,
N14-H51, N14-F57) and the owner rows N14-L318, N14-L343..L345 changed normative text in
[DECISIONS.md](../../spec/DECISIONS.md). `conformance/` was not edited. Each row below is work for the
corpus owner. Questions: [open_questions.md](../../notes/open_questions.md). No case was run; no
compiler exists.

## New codes (need a case directory; `conformance_lint` reports each as missing until then)

| Code | Decision | Case to write |
|---|---|---|
| `R00814 carry_schema_invalid` | N14-L316 | `conformance/lithos/R00814_carry_schema_invalid/`: a carry with a valid `self_hash` and a missing required field (needs `fixture_build`, N14-L336) |
| `R25416 stat_in_bound_position` | N14-L316 | `conformance/lithos/R25416_stat_in_bound_position/`: `x.stat(3 sigma)` as a bound; accept `.wc` |
| `Q34134 shared_rmw_split` | N14-Q174 | `conformance/quartzite/Q34134_shared_rmw_split/` |
| `Q34511 ring_hold_exceeds_half_period` | N14-Q173 | `conformance/quartzite/Q34511_ring_hold_exceeds_half_period/` |
| `Q26416 filter_sections_mismatch` | N14-Q180 | `conformance/quartzite/Q26416_filter_sections_mismatch/` |
| `G70110 device_model_guard_overlap` | N14-M223 | `conformance/galena/G70110_device_model_guard_overlap/` |
| `G70111 regfield_range_multiword` | N14-M228 | `conformance/galena/G70111_regfield_range_multiword/` |
| `C50103 internal_node_split` | N14-C98 | see renames |

## Renames, splits and retirements

| Case | Change | Decision |
|---|---|---|
| `cuprite/C50101_unconnected_pin__internal_node` | becomes `cuprite/C50103_internal_node_split` (code, slug; `message_contains` and `witness` lose `internal_node_split`; the card in cuprite CARDS.md is already changed) | N14-C98 |
| `cuprite/C50101_unconnected_pin__exposed_pad_net` (branch ticket/AE2096H) | becomes `cuprite/C50103_internal_node_split__exposed_pad_net`, note `exposed_pad_net` | N14-C98 |
| `quartzite/Q10401_attribute_unknown` | retired: move its refuse and accept sources to a `[[refuse]]` of `lithos/R10202_directive_unknown__quartzite` | N14-L323 |
| `lithos/R26004_carry_hand_edited` | keep the hash-mismatch refuse only; a schema-invalid carry moves to `R00814` | N14-L316 |
| `lithos/R25407_rss_on_hard_limit` | keep `at rss` on a `hard_limit` row only; a `Stat` in a bound position moves to `R25416` | N14-L316 |
| `quartzite/Q26702_private_item_used`, `Q26705_private_reexported`, `Q26706_variant_gated_name_used` | tier v0.5 (`tier` key or `[quartzite] version = "0.5"`) | N14-Q177 |
| `quartzite/_pending/Q34013_effect_traps_in_no_trap__value_assume` | decided (N14-Q171 confirms N14-Q170 item 1): move out of `_pending/` as written | N14-Q171 |
| `quartzite/_pending/Q34123_error_dropped_on_return` | decided: the refuse source must use `orelse {}` (its `at` 3:37 and `message_contains` need a re-check); `orelse return` goes to the accept side; then it replaces the stub | N14-Q176 |
| `quartzite/Q10339_spelling_bang_noreturn` | raised on the parsed tree, not by a step-6 row; `tools/grammar --corpus` must expect a parse | N14-Q182 |
| `quartzite/Q34009_effect_waits_in_atomic` | `atomic budget 2us { .. }` is one statement by rule; it fails `tools/grammar` until the registry and engines follow | N14-Q182 |
| `quartzite/Q20308_spelling_ohm_r_alias`, `Q20315_spelling_ohm_rkm_code` | the Q code alone is expected; no `R25313` or `R10103` on the token | N14-Q182 |
| `quartzite/Q34116_lock_order_cycle` | write a v0 case (two contexts, two locks, opposite orders); example `s41_102` waits for v1 | N14-Q182 |
| differential `qz_g0c_rename` | replaced by `qz_g1_rename` on the G.1 workspace | N14-L339 |
| `lithos/M00117_package_version_unresolved` | drop `also_allow = ["M00101"]` | N14-L334 |

## Expected output changes

| Case or group | Change | Decision |
|---|---|---|
| `quartzite/Q34123_error_dropped_on_return` | refuse source must use `orelse {}`; `orelse return` is accepted | N14-Q176 |
| `quartzite/Q45901_dispatch_subset_to_wildcard`, `Q45903_dispatch_member_untested`, every `Q459xx` flag dispatch case | the enabled mask holds `TE` always (`HT`, `TC`, `TE` on a ring; `TC`, `TE` one-shot); fix-its and accept sources dispatch `.te` | N14-Q178 |
| every quartzite full case with `witness = {}` | witness fields are the placeholders of the code's registry template | N14-Q179 |
| quartzite cases that write `sections([..])` (Q26403, Q26404, Q26405 cards) and any const `tf` | elements are `tf` sections, `tf<z, ts: d>(num: [..], den: [..])` | N14-Q180 |
| `lithos/R10102_reserved_word_as_name` | `loop` and `derived` are names; add a refuse `let x = while;`; no case may expect `R10102` for `loop` | N14-L312 |
| any case that uses `next`, `always`, `never`, `eventually` or `until` outside a `require`, `expect` or `property` body | they are names there | N14-L312 |
| `lithos/R25303_absolute_in_delta_position` | add accept `p * v / (n * r * t)` with `t` in `K`, refuse the same with `degC` | N14-L319 |
| `lithos/R25314_angle_exponent_mismatch`, `R25304_angle_exponent_lost`, `R25301` cases | add refuse `1rad + 0.5` (`R25301 kind_mismatch`); `2 * pi * 50Hz` is `Hz`, not `rad/s`; torque times `rad/s` is power | N14-L318 |
| `lithos/R10107_line_end_or_tab_noncanonical`, `R25415_interval_half_open_quantity` | level is fixed `report`; add a refuse of a policy line that changes it | N14-L314 |
| `lithos/T50301_custody_missing` | exit class 1 | N14-L315 |
| every case that reads `severity` | values are `error`, `report`, `note` | N14-L313 |
| every report case (`expect_report.txt`) | compared at record level through `expect_<verb>.json`; the text file is not compared | N14-L328 |
| `lithos/M00112_key_in_workspace` | key file is PEM PKCS#8, found by content | N14-L335 |
| `lithos/R26345_erasure_violated__*`, the seven differential cases | edit (b) deletes inline claim rows only; artifacts default to published carry bodies; `prep = ["init"]` | N14-L338, N14-L340 |
| cases with span-less diagnostics (M00107, M00109, M00110, M00113, M00119, M00126, T50304) | `at = "none"`; `M00109` uses `hold_lock = true` | N14-L332, N14-L333 |
| cuprite fixtures `_fixtures/pkgs/lib.fx/facets.cupp` | `i2c: { i2c1: { mode: fast, .. } }` becomes `mode: .fm`; a PWL output model is `drive_pwl`; `theta_jp` rows may state `basis` | N14-C99, N14-C101, N14-C102 |
| cuprite unproved sub-rules of N14-C86, C88, C89, C93 | write `[[unproved]]` entries | N14-C102 |
| `cuprite/C53111`, `C53112`, `C53114`, `C50801_logic_level__series_fet` | spans and notes as 7.18 now states | N14-C102 |
| `cuprite/C53603_layout_netlist_mismatch__not_fitted` | not a v0 case (v1 axis) | N14-C102 |
| `galena/G30204_sync_hold_short` and other galena cases using `.trunc` | none required; `.floor` is new | N14-M227 |
| hematite heat-path cases, fluorite `F50401` cases | optional `over <band>` on `heat_path`; `ua` `valid.temp` | N14-H50 |
| fluorite cases that read `transition_re` | the value is the registry row `regime.transition_re`, grade sourced | N14-L326 |

## Cuprite card and fixture defects (conformance/cuprite/DEFECTS.md D17 to D21; corpus work, not decided)

| Item | Work |
|---|---|
| BLDC card boards wire no rails | wire `vref`, the strap supply and the ADC reference in the cards and cases |
| `C53705`, `C53707` | add the motor, `phase_limit` and the input port so H2 and H3 have `L`, `I_pk`, `V_bus`; with a 5 mohm shunt 7.19 says H2 is refuted at G = 20, so the `C53705` accept side needs another gain or shunt |
| `C53708` | add the `t_sample` carry |
| `C52501` | wire `r_gain.p2` |
| `C53107`, `C53705`, `C53713` and others writing `gain: 20` | a literal for a register-sourced setting is `C53710 driver_setting_restated` (7.3 stands, N14-C103): state the gain through the `regset` carry or the facet reset value |
| `C53814_ocp_deglitch_slow` | the card derives a time from a 1.88 V trip; the rule has no such relation (N14-C103): refuse with a deglitch plus turn-off delay above `t_sc_withstand.lo` |
| `C53719` | needs an `ls_ref` reset of `.sn`: a fixture choice |
| fixture facets | field `csa_cal` is now the spec name (N14-C103); the D19 spellings are accepted as fixture forms; still unwritten: `drv8323`, `fet_40v_onepoint`, `gate_driver_hb_60v`, `cap_470u_35v`, the headers, `reverse_block_40v`, `res_2r2_50w`, `res_4r7_50w` |
| D18 | no case separates the lower side of a bidirectional CSA chain from the upper (fixture margins are symmetric) |

## Tools (outside this ticket's scope)

- `tools/conformance_lint.py`: accept `tier` in a full case; accept `at = "none"`, `[[unproved]]`, `hold_lock`, `fixture_build`, `prep`; count a full qualified case for its code (N14-L331..L340, N14-C102).
- `tools/grammar` (both engines) and the Notation: a context predicate for the temporal layer (N14-L312). Until then the `peg` fence over-accepts.
- `tools/layer_lint.py --model` is the gate for `design/model.grmb`; `tools/arch_to_grmb.py` is no gate (N14-L311). The `DY3-9` cite in `design/model.grmb` and `tools/arch_to_grmb.py` should read N14-L311.
- `deny.toml` and CI: the four checks of N14-L345.
