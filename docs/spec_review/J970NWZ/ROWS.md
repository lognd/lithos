# Ticket ~J970NWZ: r2 vet + newbie audit of galena, hematite, fluorite -- rows and out-of-scope edits

Status: current

Sources: audits `vet_products_rest.md` (S1-1..S1-3, S2-1..S2-12, S3-1..S3-7) and `newbie_products_rest.md`
(N1..N12), scratchpad `audits/r2/`, not in the repo. Applied text is in `docs/spec/{galena,hematite,fluorite}/`
on branch `ticket/J970NWZ`. DECISIONS.md, CODES.md, `lithos/`, `cuprite/`, `quartzite/` and `conformance/` are
not edited: their changes are below. Every finding was re-read against the text before it was applied; no
compiler exists, no case was run. Gates after the edits equal the baseline (codes_lint, codes_index, link_check,
ascii_check, keywords_check pass; conformance_lint `differential_required_missing: 7`, as on main). Back:
[spec review index](../lithos/REVIEW.md).

## 1. Disposition

| Finding | Verified | Disposition | Where |
|---|---|---|---|
| S1-1 thermal carries have no temperature validity | yes: 5.7 names no temperature set for `conductivity`, contact or filler rows; 11.3 names no `specific_heat` row; K70 box rule covers only `g`/`convect` | applied (N14-H48, N14-F55); CANON part in section 3; default temperature set: needs Logan (section 4, P1) | hematite 4.8, 5.7, 7.10, 11.3, 11.4, 15.1 report; fluorite 2.4 edge table, 3.3, 3.6, 6.1 table, 7 (F50401), 8.1 |
| S1-2 `Dynamics@1` has no base schema | yes (CANON row names owners only; hematite and fluorite field sets disjoint) | proposed, needs Logan (section 4, P2): the base schema lives in CANON | -- |
| S1-3 `ff_sync` hold exempts any faster destination | partly. The audit's case (ratio 1.5 loses a value) is wrong: a one-cycle window of `1.5 T_dst` always holds an edge clear of both apertures. The defect is real at `T_dst.hi < T_src.lo < T_dst.hi + 2 * aperture`, where both edges in the window can sit in an aperture | applied, narrower than the audit (N14-M216): exempt only when `T_src.lo >= 2 * T_dst.hi`; otherwise the existing `k_hold` formula (2 in the slightly-faster band). The audit's `ceil(2 T_dst.hi / T_src.lo)` is stricter than needed on slow destinations and was not taken | galena 6.7 rule 2, CARDS G30204 rule line |
| S2-1 `Register@1` provenance | yes | applied (N14-M217) | galena 6.10, 6.11.1.2, 6.11.1.3, 6.11.1.6, 6.11.3 |
| S2-2 tolerance distance and one-step | yes | applied for `turn`/`dturn` and the one-step statement (N14-M218); a norm for `vec`/`mat` proposed (P3) | galena 6.4 R1 |
| S2-3 one action per step, first-enabled twin | yes | proposed, needs Logan (P4) | -- |
| S2-4 FSM unused encodings | yes | proposed, needs Logan (P5) | -- |
| S2-5 SPI-slave return bound | yes: the latency table's sampling cycle, `t_in` and `t_rt` (both already defined in 6.11.1.6) were missing | applied (N14-M219); the 6.11.2 `f_sck_max: 10MHz` is not re-derived (no facet numbers are printed): follow-up F1 | galena 6.7, 6.11.3, 6.15, CARDS fixture line |
| S2-6 "graded `exact`" | yes (3.6 grade chain has no `exact`) | applied (N14-M220) | galena 6.4, 6.7, 6.9 |
| S2-7 `Interface@1` reserves no v1 fields | yes | proposed, needs Logan (P6): the field list is a CANON row | -- |
| S2-8 `bus_proto` time base | yes | proposed, needs Logan (P7) | -- |
| S2-9 `speed_sync` physical equality, quartzite mode names | yes | proposed, needs Logan (P8) | -- |
| S2-10 fatigue rows have no cycle range | yes | proposed (P9): `Material@1` is regolith-owned (CANON K39) | -- |
| S2-11 off-axis inertia unchecked | yes (stated as an author obligation in 11.6) | proposed with P2 | -- |
| S2-12 `MassProps@1` for exact-fragment parts, `c` row | yes | applied (N14-H48) | hematite 7.10, 11.3 |
| S3-1 no `.floor` | yes | proposed (P10): the rounding words are shared with quartzite 8.1 | -- |
| S3-2 zero-trip `for` | yes | applied (N14-M221) | galena 6.3 |
| S3-3 path check period end | yes | applied (N14-M221) | galena 6.9 |
| S3-4 same-domain FIFO depth | yes | applied (N14-M221) | galena 6.3 |
| S3-5 regmap saturation and lanes | yes | lane masking applied (N14-M221); multi-word fields proposed (P11) | galena 6.8 |
| S3-6 `theta_jp` always `.lower` | yes, eased: a typ-only facet already grades `estimated` (CANON K31) | proposed (P12): needs a cuprite field | -- |
| S3-7 exchanger `ua` has no `valid.temp` | yes | proposed with P1 (same pattern, authored, grade `assumed`) | -- |
| N1 galena first design not completable | yes: galena authors no oscillator (Q726), so every design needs a board carry | README now says so; a printed starter board is proposed (P13) | galena README |
| N2 `uart.baud_error` undefined | yes | applied: signature and published constant (N14-M221) | galena 6.11.1.8 |
| N3 hematite 15.0 imports unobtainable | yes | proposed (P13) | -- |
| N4 no minimal galena example | yes; "no cuprite" is impossible (N1) | proposed with P13 | -- |
| N5 no small hydraulic fluorite example | yes | proposed (P13) | -- |
| N6, N9 3.7 blocks | yes | lithos 3.7 edits, section 5 | -- |
| N7 fluorite 8.0 has no run line | yes | applied (N14-F56) | fluorite 8.0 |
| N8 hematite README reading order | yes | applied (N14-H49) | hematite README |
| N10 hematite 15.0 rounding, `.wc.hi` | yes | applied (N14-H49) | hematite 15.0 |
| N11 `kdPa` unexplained | yes | applied: gloss at first use (N14-F56) | fluorite 8.1 |
| N12 fluorite README 8.2 | yes | applied (N14-F56) | fluorite README |

## 2. Decision rows (append to the N14 table)

Ids assume main still ends at N14-M215, N14-H47, N14-F54 (true at branch time).

| id | decision | rationale | lives in |
|---|---|---|---|
| <a id="n14-m216"></a>N14-M216 | `ff_sync` hold rule: no hold is asked only when `T_src.lo >= 2 * T_dst.hi`; otherwise `k_hold = ceil(T_dst.hi / T_src.lo) + 1` (2 for a destination less than twice as fast). | under "strictly faster" a one-cycle window only slightly longer than `T_dst.hi` can put both destination edges in a setup-and-hold aperture, and the `metastable` fault model resolves the first to the old value, so a value is lost with no `G30204 sync_hold_short` (r2 vet S1-3). Amended: the audit's ratio-1.5 scenario does not lose a value; its stricter `ceil(2 T_dst.hi / T_src.lo)` was not taken | [galena 6.7](../../spec/galena/6_7_clocks_resets_crossings.md) |
| <a id="n14-m217"></a>N14-M217 | `Register@1` `t_dead_ctl`, `t_after_valley` and `t_sample` written by galena have `computed_from: [cuprite:<board>@<rev>.board_netlist]`. | their period band (and the `t_acq` facet's part) come from `board_netlist`, so `[]` hid a real cross-product edge under K36; no cycle, `board_netlist` reads only `interface` (r2 vet S2-1) | [galena 6.10](../../spec/galena/6_10_imports_and_exports.md), [galena 6.11](../../spec/galena/6_11_complete_program.md) |
| <a id="n14-m218"></a>N14-M218 | `within(eps)` on a `turn<n>` or `dturn<n>` observable measures the wrapped (shorter) difference; the comparison is one step (model action on the previous mapped impl state), so `eps` bounds a per-step error. | a raw `abs` difference is wrong across the wrap; R1 left free-run vs one-step open while the Relation row is one-step (r2 vet S2-2 a, b) | [galena 6.4](../../spec/galena/6_4_model_and_impl.md) |
| <a id="n14-m219"></a>N14-M219 | SPI-slave return bound: `(s_sync + 2) * T_sys.hi + t_in.hi + fpga.io.t_co.hi + t_rt.hi + master.spi.t_su.hi <= T_pin.lo / 2`, `pre_layout` until place and route and layout; about `f_sys / 10` at `s_sync = 2`. | the old bound left out the sampling cycle the 6.7 latency table counts, the input path and the board round trip, both defined in 6.11.1.6 for the master; "4 times faster" read as sufficient (r2 vet S2-5) | [galena 6.7](../../spec/galena/6_7_clocks_resets_crossings.md), [galena 6.11](../../spec/galena/6_11_complete_program.md), [galena 6.15](../../spec/galena/6_15_v0_cut_and_tiers.md) |
| <a id="n14-m220"></a>N14-M220 | Galena text says "grade `proved`" where it said "grade `exact`"; `exact` names a closed term (CANON K9), never a grade. | the lithos grade chain has no `exact` (3.6, 4.6) (r2 vet S2-6) | [galena 6.4](../../spec/galena/6_4_model_and_impl.md), [galena 6.7](../../spec/galena/6_7_clocks_resets_crossings.md), [galena 6.9](../../spec/galena/6_9_build_report_and_ledger.md) |
| <a id="n14-m221"></a>N14-M221 | Galena local fixes: a zero-trip `for` elaborates no body and types no `i`; the default path row reads `T_dst.lo`; a same-domain `fifo` takes any depth (modulo pointers and an occupancy count), only `async_fifo` needs a power of 2; a regmap `in a..=b` range applies after byte-lane merge; `std.uart` signature and its published `baud_error`; the galena README says the first design needs a cuprite board carry. | r2 vet S3-2, S3-3, S3-4, S3-5 (one-word part); newbie N2, N1 (wording only) | [galena 6.3](../../spec/galena/6_3_module_inst_state_protocols.md), [galena 6.8](../../spec/galena/6_8_register_map.md), [galena 6.9](../../spec/galena/6_9_build_report_and_ledger.md), [galena 6.11](../../spec/galena/6_11_complete_program.md), [galena README](../../spec/galena/README.md) |
| <a id="n14-h48"></a>N14-H48 | A heat path and a `MassProps@1` export read `conductivity` and `specific_heat` as the hull of the rows overlapping `boundary.temp_op` (4.8) and export it as `valid: { temp }` (new field in `Conductances@1` paths and in `MassProps@1`); an authored contact or filler band is taken to hold over it; no `temp_op` with a multi-row property is `H50302 allowable_temperature_unset`. Every part with a material exports `MassProps@1`, an exact-fragment part inline with `computed_from: []`. | no temperature set was named, so fluorite could solve a node at 120 degC over a path band read at 25 degC and grade the row `proved` (r2 vet S1-1, S1 soundness); a primitive-only part had no `c`, so every RC bound over it was `F50602 no_steady_state` (S2-12). Schema change joint with CANON K41, K44, K62 (section 3) | [hematite 4.8, 5.7, 7.10, 11.3, 11.4](../../spec/hematite/HEMATITE_SPEC.md), [hematite 15.1](../../spec/hematite/HEMATITE_SPEC_part2.md) |
| <a id="n14-h49"></a>N14-H49 | Hematite README reading route (0.5, 15.0, 2) and 15.0 in its list; 15.0 says the report rounds the mass outward to 0.01 g and glosses `.wc.hi`. | newbie N8, N10 | [hematite README](../../spec/hematite/README.md), [hematite 15.0](../../spec/hematite/HEMATITE_SPEC_part2.md) |
| <a id="n14-f55"></a>N14-F55 | Path box rule: a `<k>.<path>` edge holds over its record's `valid.temp`; after the last widening pass a node the path expands to (interior and end nodes) whose enclosure leaves it is `F50401 correlation_out_of_range`; a path is never widened. A `MassProps@1.c` is read only while the node enclosure is inside that carry's `valid.temp`. | the fluorite half of N14-H48: K70 checked only `g`/`convect` boxes (r2 vet S1-1). No widening: a path band has no known lower value outside its box. 8.1 re-checked: `die`, `lug`, `plate.wall` stay in -40..=85 | [fluorite 2.4, 3.3, 3.6](../../spec/fluorite/FLUORITE_SPEC.md), [fluorite 6.1, 7, 8.1](../../spec/fluorite/FLUORITE_SPEC_part2.md) |
| <a id="n14-f56"></a>N14-F56 | 8.0 gets its run line (`lithos init --member cool --product fluorite`, `cool/chip_check.flu`, `lithos check`); `kdPa` glossed at first use in 8.1; README: 8.0 is the one standalone example, 8.2 also reads a hematite assembly. | newbie N7, N11, N12 | [fluorite 8](../../spec/fluorite/FLUORITE_SPEC_part2.md), [fluorite README](../../spec/fluorite/README.md) |

Ranges left free: N14-M222..M229, N14-H50..H59, N14-F57..F69.

## 3. Out-of-scope edits (exact old / new)

### CODES.md

1. `F50401 correlation_out_of_range` (N14-F55)
   - old: `` the proved `<Re \| Pr \| d_temp \| airflow \| speed ratio>` is ``
   - new: `` the proved `<Re \| Pr \| d_temp \| airflow \| speed ratio \| temp>` is ``
2. `H50302 allowable_temperature_unset` (N14-H48), CODES.md and hematite 14 (`HEMATITE_SPEC_part2.md` l.229, same text; not edited here so the two stay equal, apply both together)
   - old: `` `<check>` names no temperature set. Write `over boundary.temp_op` on the row. ``
   - new: `` `<check>` names no temperature set. Write `over boundary.temp_op` on the row (for a heat path or `mass_props`: declare `boundary.temp_op`). ``

### lithos/registry/CANON.md (land with N14-H48 / N14-F55; until then hematite 11.4 and K44 differ by the `valid` field)

1. K44 `Conductances@1`
   - old: `` nodes: [<part>..], from: <datum>, to: <datum>, hypotheses: [..], origin: .computed | .authored, contact_origins: [..]}}}`: ``
   - new: `` nodes: [<part>..], from: <datum>, to: <datum>, valid: { temp: <band> }, hypotheses: [..], origin: .computed | .authored, contact_origins: [..]}}}` (`valid.temp` the temperature set the path's rows were read over, hematite 4.8; fluorite's path box rule, K70, reads it): ``
2. K41 `MassProps@1`
   - old: `` `MassProps@1 {mass, centroid, inertia, material_row, c: Band<J/K>, enclosure}` (`c` = mass times the material row's `specific_heat`, read by fluorite): `computed_from = [<body>]`; ``
   - new: `` `MassProps@1 {mass, centroid, inertia, material_row, c: Band<J/K>, valid: { temp }, enclosure}` (`c` = mass times the hull of the material row's `specific_heat` rows over `valid.temp` = `boundary.temp_op`, read by fluorite): `computed_from = [<body>]`, `[]` for an exact-fragment part, which hematite computes inline; ``
3. K62, first bullet
   - old: `` fluorite reads `g`, `bound`, `nodes` and `hypotheses` and restates no field. ``
   - new: `` fluorite reads `g`, `bound`, `nodes`, `valid` and `hypotheses` and restates no field. ``
4. K62, second bullet
   - old: `` per part `{ mass, c: Band<J/K> }`; producer feldspar `mass_props`; `computed_from = [<body>]` ``
   - new: `` per part `{ mass, c: Band<J/K>, valid: { temp } }`; producer feldspar `mass_props` (inline for an exact-fragment part); `computed_from = [<body>]` (`[]` inline) ``
5. K70, after "and a forced-convection band whose `airflow` axis band leaves its box is `F50401 correlation_out_of_range`."
   - insert: ` A `<k>.<path>` edge holds over its record's `valid.temp` (K44): after the last pass a node the path expands to (interior and end nodes) whose enclosure leaves it is `F50401 correlation_out_of_range`; a path record is never widened.`

### conformance/ (owner of the galena corpus)

1. `conformance/galena/G30204_sync_hold_short/card.md` l.7: "a domain that does not sample strictly faster" -> "a domain that does not sample at least twice as fast" (the case itself, 200 MHz to 100 MHz, `k_hold = 4`, is unchanged).
2. The `esc_f_bus` fixture's `require miso_return` (CARDS fixture line): restate as N14-M219.
3. Add a G30204 refuse case at a destination less than twice as fast (for example `cap` 200 MHz to a 300 MHz domain, a one-cycle `state` pulse, `k_hold = 2`).

## 4. Proposals, not applied (needs Logan)

- P1 (S1-1 default, S3-7). needs Logan. Applied default: the heat-path and `MassProps@1` temperature set is `boundary.temp_op`. Alternative: an optional `over <band>` on `heat_path` (a hot path in a cool assembly then need not widen `temp_op`, which also moves every CTE stack). Same pattern for an exchanger `ua`: add optional `valid.temp`, checked like `valid.flow` (fluorite 2.2 Exchanger row, `ua_range`).
- P2 (S1-2, S2-11). needs Logan. One CANON row for the `Dynamics@1` base: `ports: {<name>: {kind: .shaft, omega: rad/s, torque: N*m, sign: .driving | .reaction, axis: <datum>}}`, causality per port (`torque_in` / `omega_out`), `inertia` counting the subject's own parts only (the pump row's `rotor_inertia` is its impeller and shaft; a close-coupled motor rotor belongs to the motor subject), and a composer clause `coupling: .rigid | .compliant(k: <band>, c: <band>)`; hematite and fluorite fields become extensions. K64: `load_torque(omega)` defined over a `valid.omega` that includes `0rad/s` (affinity form `T_r * (omega / omega_r)^2` plus a sourced breakaway band), else a composer reading below `valid.omega.lo` (start-up) is `R25901 outside_validity_domain`. S2-11: `<mass_props>.inertia_about(<axis datum>)` by the parallel-axis rule, and a bare `inertia_zz` read refused when the axis datum is off the root-frame `z` axis. Touches CANON K44, K64, the K8 `dynamics` rows, hematite 11.6, fluorite 6.1.
- P3 (S2-2 c). needs Logan. `within(eps)` on `vec`/`mat` observables: per component (eps per component) or a named norm.
- P4 (S2-3). needs Logan. For a module that exports `device_model`: refuse overlapping guards (a `G40101 match_overlap`-style disjointness check), or let `twin(model)` choose by seed over `x_seeds`; reserve `DeviceModel.composition: .single | .product` now.
- P5 (S2-4). needs Logan. Unused binary FSM codes: lower to the reset state (`others => reset`, printed in the FSM table), or a `match` on a stored enum that does not fill its width yields `?Enum` as regmap fields do (6.8).
- P6 (S2-7). needs Logan. Reserve optional `pull`, `slew`, `term`, `open_drain`, `inout`, `diff: { partner, polarity }` in `Interface@1` (CANON K8 `interface` row, galena 6.10); a value outside the tier stays `G10001 construct_outside_tier`.
- P7 (S2-8). needs Logan. Mark an exported `bus_proto` `.pin_level` (async, transaction order and guards only) or `.on_chip` (cycle rules); `speaks` checks cycle rules only on `.on_chip`. Touches lithos 2.6 flow 4.
- P8 (S2-9). needs Logan. `speed_sync`: add `speed_mismatch: <band> source ".."` (a cuprite drive fact) to the fluorite case space and solve `network_op` over it; write the row over fluorite states, with quartzite mapping its modes in its proof (CANON K65, lithos 2.4.7).
- P9 (S2-10). `fatigue_curve` rows gain `valid: { cycles: a..=b }`; a read outside is `R25901 outside_validity_domain` (CANON K39 `Material@1`, hematite 7.5, 12.1).
- P10 (S3-1). Add round mode `.floor` (free on two's complement) beside `.trunc` (toward zero), in galena 6.2 and quartzite 8.1 together; print the cost of `.trunc` on signed values.
- P11 (S3-5). A regmap `in a..=b` on a field wider than one bus word: refuse it (new code) or saturate at the commit of the last word.
- P12 (S3-6). cuprite `theta_jp` gains `basis: .guaranteed | .typ`; fluorite takes `.typ` as a two-sided band (`estimated`), not a `bound: .lower` record (CANON K61, fluorite 2.4).
- P13 (N1, N3, N4, N5). needs Logan (scope of shipped fixtures). Print or ship: the `cuprite:dev_board@b` source the lithos 3.7 galena block imports, with a literal `carry interface` for `osc`, `btn_rst`, `btn0`, `led0`, `tx`, `rx`, the `.gln` file, the commands and the expected report; a smallest galena design (counter LED, one `test`, one `require`, no std) on that board; the `shop.example.materials` / `shop.example.process` packages hematite 15.0 imports and what an unverified `std.tol.iso` prints; a fluorite 8.0b (`Tank`, `Pump` with `sizing:`, `Pipe`, one `flow:` row, no imports).

## 5. lithos/ edits (lithos 3.7 owner)

- N6: above the hematite and fluorite blocks of 3.7, one line each: "Not standalone: start at hematite 15.0" / "Not standalone (imports five carries): start at fluorite 8.0"; above the galena block: "Needs the cuprite board `dev_board@b` (galena README)".
- N9: in the galena block, a trailing comment on the lines using `ff_sync` (galena 6.7), `fifo` (6.3), `std.policy` (lithos 3.6), `shared .. sat` (6.3), `reset_group` (6.7) and `vendor.pnr(top)` (6.9: without the vendor flow `fmax_met` is `unproved: missing_evidence`).

## 6. Follow-ups

- F1: re-derive `esc_f_bus.link` `f_sck_max: 10MHz` (6.11.2) under N14-M219 once the `esc_f` fixture facets print `fpga.io.t_co`, `mcu.spi.t_su` and the `pre_layout` `t_in`, `t_rt`: 10 MHz leaves about 10 ns for the four delays; if they exceed it the value falls to 8 MHz (program, card fixture, conformance fixture).
