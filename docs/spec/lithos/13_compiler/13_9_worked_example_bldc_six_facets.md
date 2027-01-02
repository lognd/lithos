Up: [13. Compiler architecture](README.md) | Prev: [13.8 Carries at the seams and the record protocol](13_8_carries_at_the_seams.md) | Next: [13.10 Determinism, incremental work and caching](13_10_determinism_and_caching.md)

# 13.9 Worked example: a BLDC three-phase inverter through six facets

Status: current

The example is one workspace that holds the BLDC inverter in every facet: the board, the FPGA current loop, the MCU firmware, the enclosure, the thermal path, and the join. It follows every carry and obligation that crosses a seam, then follows one claim, the enclosure's lid clearance, through every stage of its compiler, then prints the ledger. Every number is taken from the owning specification's worked example; this section adds only the seams. IR excerpts are illustrative, not a normative format; `sha256:..` stands for a hash.

## 13.9.1 The workspace

| Facet | Unit (subject) | Binary | Source of the text and numbers |
|---|---|---|---|
| cuprite | board `cuprite:esc_f@r1` | `cup` | [cuprite 7.19](../../cuprite/7_19_complete_example.md), variant `esc_f` of `esc_a rev r1`: gate nets of `bridge_a` and the chopper `brake_a` on FPGA pins, the off-chip SPI ADC `adc0` for `i_a` and `i_b`, `v_bus` on `mcu.adc2`, heartbeat net `hb` (pull-down) from an MCU pin to an FPGA pin |
| galena | design `galena:foc_current` | `gln` | [galena 6.11](../../galena/6_11_complete_program.md): the BLDC current loop in fabric on the v0 ECP5 kit; the K6a commit owner of both bridges and the ADC owner of `i_a`, `i_b` |
| quartzite | program `quartzite:esc_f` (units `esc_f.watchdog`, `esc_f.regen`, `esc_f.bus`) | `qz` | [quartzite s21.4](../../quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/04_21_4_watchdog.md), [s23.5](../../quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/05_23_5_panic_path_to_the_power_stage.md): the `watchdog` line with the heartbeat, the H14 detector, the register-bus writer |
| hematite | assembly `hematite:esc_sink`; assembly `hematite:arm` | `hem` | [hematite 15.5a](../../hematite/HEMATITE_SPEC_part2.md) (the heatsink-wall variant of the 15.5 enclosure), [hematite 15.6](../../hematite/HEMATITE_SPEC_part2.md) (the rotor whose dynamics the board's plant composes) |
| fluorite | system `fluorite:esc_cooling` | `flu` | [fluorite 8.2](../../fluorite/FLUORITE_SPEC_part2.md): the inverter heatsink in a sealed enclosure, thermal only |
| lithos and regolith | the workspace ledger | `lithos` | this chapter, [lithos 10](../10_tools/README.md) |

Three statements fix how the owners' examples combine in one workspace:
- The hematite and fluorite units read `cuprite:esc_f@r1` where their examples read `esc_a@r1`; `esc_f` keeps `esc_a`'s `mech { }` block and `part_temp` rows unchanged (cuprite 7.19 lists the six lines in which `esc_f` differs).
- `esc_sink` is the heatsink-wall variant of the hematite 15.5 enclosure `esc_box` (listing hematite 15.5a): the same board on four bosses, lid and mates, the 15.5 stacks and checks (`sink_gap` in place of `ped_gap`) and `MechIntent@1`, with its FET heat leaving through the board's via arrays and a gap pad to a heatsink set into the floor: it declares the eight heat paths and the `part_temp pad` row that fluorite 8.2 reads (`q0_to_sink` .. `q5_to_sink`, `sink_to_wall`, `pcb_to_wall`; `part_temp pad: -40degC..=120degC proved_by fluorite:esc_cooling`) in place of the six pedestal paths of hematite 15.5. Its `boundary.temp_op` stays authored (`-20degC..=70degC`); CANON K45 admits an authored `temp_op` beside a `part_temp` row.
- The board's plant `drive_a` composes `hematite:arm.rotor.dynamics#fit=2` only. The workspace holds no pump system, so the board's `compose load` line is absent, and its `drive_limit motor_a.port` row (0W..=160W, cuprite 7.19) has no prover here (13.9.5); fluorite 8.1's `chiller_loop` proves the same row for `esc_a` (`shaft_power(p1).hi` 150 W <= 160 W) in a workspace that holds that loop.

## 13.9.2 The seams

Every carry and obligation that crosses a product line in this workspace, in the order in which its information first exists. "Enters `hash`" is what makes the carry's identity (CANON K8: `hash` over `type@schema`, `canonical_body` and the sorted `computed_from` hashes; for `Obligation@1` the `expr_hash` inside the body; for `Proof@1` the `request_hash` inside the body). "Checked at" is the reader's stage.

| # | Writer -> reader | Carry or obligation (id, kind) | Role | CANON | Enters `hash` | Checked at | Refusal at this seam |
|---|---|---|---|---|---|---|---|
| 1 | galena -> cuprite | `galena:foc_current.interface` (`Interface@1`: ports with `dir`, `role: clock | reset | data | heartbeat`, `io_standard`, `drive`) | v, `computed_from: []` | K4, K8 | the port list | cup stage 0 and 2; stage 5 binds FPGA pins and finds the heartbeat net through the `role: heartbeat` port (the "row 2 is due" predicate, K37) | `C53810 heartbeat_row_missing`, `C53811 heartbeat_net_unbound` |
| 2 | cuprite -> galena | `cuprite:esc_f@r1.board_netlist`, `.pin_map` (base kinds), `.power_modes` (`PowerModes@1`: `drive(f_pwm: 20kHz, align: .center) brake coast fault_safe`) | v, `computed_from: []` | K4, K8 | netlist; modes | gln stage 0 and 2; `std.carrier` reads `f_pwm` and `align`; stage 9 generates the LPF constraints from `pin_map` | a timer alignment unlike `align` refutes `C53701 current_sampled_early` (note `carrier_mismatch`) |
| 3 | cuprite -> galena | `board.i_a`, `board.i_b` (`SenseChain@1`); `board.i_a.duty_max_allowed`, `board.i_b.duty_max_allowed` (`DutyMaxAllowed@1`, pre-identify `.wc` 0.885 with this `t_dead_ctl`); `board.drv.driver_config`, `board.drv_b.driver_config` (`DriverConfig@1`) | v | K2, K3, K8 | body; `DutyMaxAllowed@1` lists in `computed_from` `board.<chain>.t_sample`, `board.t_after_valley`, `board.bridge_a.t_dead_ctl`, the chain's `SenseChain@1` and `power_modes` | gln stage 0 and 2 | a reader authoring a field is `C53706 sense_fact_restated` or `C53710 driver_setting_restated` (emitter galena) |
| 4 | cuprite -> galena | rows `cuprite:esc_f.duty_max.i_a`, `.duty_max.i_b` (`named_carries: [board.<chain>.duty_max_allowed]`); `cuprite:esc_f.bridge_a.dead_time`, `.brake_a.dead_time` (`bounds`: `t_d_off_max`, `t_f_max`, `t_d_on_min`, `pd_skew_hi`, `margin` 20ns; `named_carries: [board.drv.driver_config]`, `[board.drv_b.driver_config]`); `cuprite:esc_f.hard_fault` (`bounds.t_bridge_off_max` 8ms) (`Obligation@1`, `proved_by galena:foc_current`) | i | K1, K2, K6b, K8, K37 | `expr_hash` = K7 hash of the inlined text plus the current K8 `hash` of each named carry plus the canonical hash of each non-inlined `bounds` entry | gln stage 7 (prover roles) | none at the read; the outcome comes back as seam 8 |
| 5 | cuprite -> quartzite, galena | row `cuprite:esc_f.heartbeat` (`bounds`: `t_hb_max` 2.1ms, `t_hb_hold_off` 20ms; `proved_by quartzite:esc_f.watchdog`) | i | K37 | `expr_hash` | qz stage 3 (the `watchdog` line); gln reads the two bounds as `panic_path` inputs | none at the read |
| 6 | galena -> cuprite | `board.bridge_a.t_dead_ctl`, `board.brake_a.t_dead_ctl` (11 cycles flop to flop, 109.9945ns..=110.0055ns, widened at both ends by the ECP5 kit constant `t_co_skew_max.hi` = 3ns to 106.9945ns..=113.0055ns, so the band is the gap at the pads; galena 6.7, 6.11.1.3), `board.t_after_valley` (0s: `lead: 0s`), `board.i_a.t_sample`, `board.i_b.t_sample` (the `adc0` facet's `t_acq`) (`Register@1`) | v; `computed_from: []` (derived from program source, facets and kit constants) | K1, K2, K8 | the band | cup stage 0 and 2; read into `DutyMaxAllowed@1` and the dead-time rows | a writer that derives a register from `duty_max_allowed` is `R26205 carry_cycle` at the join (K36) |
| 7 | galena -> quartzite | `galena:foc_current.regmap` (field `commit_owner`; `enable` reset `.disabled` and `reset_on wd.trip`; `duty_lim` range `0.0..=0.88`, an authored literal) | v, `computed_from: []` | K4, K6a, K8 | the schema | qz stage 0 and 2; `esc_f.bus` writes `refs`, `gains`, `enable` through the attached form | none at the read |
| 8 | galena -> cuprite | proofs `galena:foc_current.proof.settle_window.duty_max.i_a` and `..duty_max.i_b`, `..proof.dead_time.bridge_a.dead_time` and `..brake_a.dead_time`, `..proof.panic_path.hard_fault` (`Proof@1`; `inputs` name the rows at `expr_hash`, the carries read, and for `panic_path` row 2) | p | K1, K3, K32, K33, K37 | `request_hash` | the join | refuted `C53701 current_sampled_early`, `C53703 dead_time_short`, `C53807 panic_path_slow` (emitter galena); absent `C53724 settle_window_unproved`, `C53722 dead_time_unproved`, `C53808 panic_path_unproved` (kernel); stale `R26310 proof_stale` |
| 9 | quartzite -> cuprite | proof `quartzite:esc_f.watchdog.proof.heartbeat_ceases.heartbeat` (`Proof@1`) | p | K1, K37 | `request_hash` | the join | refuted `C53809 heartbeat_contract_unmet` (emitter quartzite); absent `C53808 panic_path_unproved` |
| 10 | cuprite -> quartzite | `board.v_bus` (`SenseChain@1`), `vin.supply_event` (`SupplyEvent@1`); row `cuprite:esc_f.progress.vbus_clamp` (`proved_by quartzite:esc_f.regen`) | v; i | K4, K8 | body; `expr_hash` | qz stage 0 and 2; stage 3 | the returned `regen_latency` proof follows the pattern of seam 9 (refuted `C53702 regen_latency`, absent `C53723 regen_latency_unproved`); not followed further here |
| 11 | cuprite -> hematite | `cuprite:esc_f@r1.board_mech` (`BoardMech@1` from the authored `mech { }` block) | v, `computed_from: []` | K4, K44 | body | hem stage 0 and 2 (`use cuprite:esc_f@r1.board_mech as pcb;`); stage 5 binds the published datums (`pcb.far_face`, `pcb.mount_face`, `pcb.q[k].thermal_pad.opposite`, `pcb.mh1`..) | `R26004 carry_hand_edited` |
| 12 | hematite -> cuprite | `hematite:esc_sink.mech_intent` (`MechIntent@1`) | v | K4, K44 | body | exported in v0; cuprite reads it from v0.5 | none in v0 |
| 13 | hematite -> cuprite | `hematite:arm.rotor.dynamics#fit=2` (`Dynamics@1`), composed by `drive_a`; cuprite republishes `cuprite:esc_f.drive_a.dynamics#fit=2` | v | K1, K4, K64 | body and `computed_from` | cup stage 5 (plant composer) | an unpinned read is `R26332 fit_unpinned`; not followed further here |
| 14 | cuprite -> fluorite | rows `cuprite:esc_f.part_temp.q[0]` .. `q[5]` (`limit` 100degC), `.drv` (105degC), `.mcu` (85degC), each with `bounds.heat` over `drive`, `brake`, `coast`, `fault_safe`, `bounds.ambient` -20degC..=50degC, `ref: .pad`, `named_carries: []`; row `cuprite:esc_f.drive_limit.motor_a.port` (`limit` 0W..=160W) (`Obligation@1`, `proved_by fluorite`) | i | K8, K61 | `expr_hash` (the `heat` map and `ambient` enter as canonical hashes) | flu stage 0 and 2 (`use cuprite:esc_f@r1.part_temp as ta;`); stage 5 `cool` rows | `F51103 ambient_uncovered` if `temp_amb` does not cover `bounds.ambient` |
| 15 | hematite -> fluorite | `hematite:esc_sink.conductances` (`Conductances@1`: `q0_to_sink` .. `q5_to_sink` 0.0941W/K..=0.1843W/K each `nodes [pcb, pad]`, `sink_to_wall` 2.0153W/K..=3.9317W/K `nodes [sink]`, `pcb_to_wall` 0.5155W/K..=0.9952W/K `nodes [standoff]`, each `bound: .lower`) | v | K44, K62 | body; `computed_from` = the carries the paths read | flu stage 0 and 2 (`use hematite:esc_sink.conductances as k_mech;`); stage 5 net assembly | a `bound: .upper` record on a `cool` path is `F51406 conductance_not_lower` (report) |
| 16 | hematite -> fluorite | row `hematite:esc_sink.part_temp.pad` (text `temp(pad) within -40degC..=120degC`, `bounds.limit`, `named_carries: []`) | i | K45, K62 | `expr_hash` | flu stage 5 `hold` row | `F52005 hold_nodes_incomplete` if the `hold` misses a node standing for the part |
| 17 | fluorite -> cuprite | proofs `fluorite:esc_cooling.proof.thermal_intent.part_temp.q[0]` .. `q[5]`, `..part_temp.drv`, `..part_temp.mcu` (`Proof@1`) | p | K60, K61 | `request_hash` | the join | refuted `C53904 thermal_intent_refuted` (emitter fluorite); absent `C53905 thermal_intent_unproved` |
| 18 | fluorite -> hematite | proof `fluorite:esc_cooling.proof.thermal_intent.part_temp.pad` (`Proof@1`) | p | K45, K60 | `request_hash` | the join | refuted `H52401 part_temp_refuted` (emitter fluorite); absent `H52402 part_temp_unproved` |
| 19 | fluorite -> hematite | `fluorite:esc_cooling.thermal_result` (`ThermalResult@1`) | v | K62, K63 | body; `computed_from` lists `hematite:esc_sink.conductances` | hem views only | read in a hematite proof position: `H51101 fea_in_proof` |

The K36 graph of this workspace (edges from `computed_from` only, every node at its current generation) has these in-edges and no strongly connected component larger than one node, so the join prints no `R26205 carry_cycle`:

```text
board.i_a.t_sample, board.t_after_valley, board.bridge_a.t_dead_ctl, board.i_a, cuprite:esc_f@r1.power_modes  -> board.i_a.duty_max_allowed
board.i_b.t_sample, board.t_after_valley, board.bridge_a.t_dead_ctl, board.i_b, cuprite:esc_f@r1.power_modes  -> board.i_b.duty_max_allowed
hematite:arm.wheel.body                                                -> hematite:arm.wheel_mass
hematite:arm.wheel_mass                                                -> hematite:arm.rotor.dynamics
hematite:arm.rotor.dynamics, cuprite:esc_f.drive_a (Plant@1, an i node) -> cuprite:esc_f.drive_a.dynamics
cuprite:esc_f@r1.board_mech                                            -> hematite:esc_sink.conductances
hematite:esc_sink.conductances                                         -> fluorite:esc_cooling.thermal_result
```

Galena reads `board.i_a.duty_max_allowed` (seam 3) and writes `board.bridge_a.t_dead_ctl` (seam 6), which that carry is computed from; that is a read, not a `computed_from` edge, so it closes no cycle. The CLI schedules product runs so that every carry exists before a reader needs it, which the acyclic graph makes possible (the scheduling rule is [lithos 10.1](../10_tools/10_1_lithos_cli.md)): `gln` publishes `Interface@1`, the registers and `regmap`; `cup` publishes the board carries and rows; `gln`, `qz` and `hem` prove and publish; `flu` proves; `lithos check` joins.

## 13.9.3 What each compiler does with the stages

| Compiler | Stage 0 accepts | Stage 2 binds | Domain stages | Returns |
|---|---|---|---|---|
| `gln check` | seams 2, 3, 4, 5 | the `use cuprite:esc_f..` lines as typed bindings; the `std.carrier` reads of `f_pwm`, `align` | 2 to 9: fixed-point types (`G22301 fixed_point_rounding_missing`), commit coherence (3, `T20202 commit_point_missing`), safe off and prover roles (7: `settle_window`, `dead_time`, `panic_path`), implementation result (8), ECP5 constraints (9) | `Interface@1`, `Register@1` x5, `regmap`, three proof kinds (5 proofs), `LoweringManifest@1`, claim rows |
| `cup check` | seams 1, 6, 13 | the `use` lines of the facets and of `hematite:arm` | 5: netlist elaboration, ERC rows, dead-time row derivation per bridge (CU-B5), K2 `DutyMaxAllowed@1`, the plant composer, board publish (`C53810 heartbeat_row_missing`, `C53811 heartbeat_net_unbound` pass: row 2 is authored on the heartbeat net) | `board_netlist`, `pin_map`, `PowerModes@1`, `SupplyEvent@1`, `SenseChain@1` x3, `DutyMaxAllowed@1` x2, `DriverConfig@1` x2, `Plant@1`, `Dynamics@1`, the 16 `Obligation@1` rows of seams 4, 5, 10, 14, `BoardMech@1` |
| `qz check` | seams 5, 7, 10 | the board and regmap bindings; `board.hb` and `board.iwdg` as net and part references | 3: the context graph with the derived `watchdog.heartbeat` step at `d_hb` 1ms inside the tick row, with that row's s21 response-time band; 4 to 9 for the image | `Proof@1 heartbeat_ceases`, `Proof@1 regen_latency`, `LoweringManifest@1`, claim rows |
| `hem check` | seams 11, 19 (views), the lid `Body@1`, material and fastener rows by hash | `pcb` as a record of `BoardMech@1` with its datums (13.9.4) | 5: skeleton, mate graph, stacks, heat paths, checks | claim rows (not carries, CANON K38), `Conductances@1`, `MechIntent@1`, the `part_temp pad` row, `Dynamics@1` of `arm` |
| `flu check` | seams 14, 15, 16 | `ta`, `k_mech`, `pt` | 5: boundary record, thermal net with junctions, interval linear solve with the merge hull, `cool` and `hold` refinement | `Proof@1 thermal_intent` x9, `ThermalResult@1` |

## 13.9.4 One claim through every stage: `esc_sink.tall.parts_clear`

The claim is the enclosure's lid clearance over the board's tallest part: `require parts_clear: lid_gap.wc.lo >= pcb.height_max.mount_face;` (hematite 15.5).

**Stage 0: facts.**

```text
accept  cuprite:esc_f@r1.board_mech       kind BoardMech@1  origin derived  computed_from []  fresh  intact
        thickness 1.6mm +/- 0.16mm ~ norm(3sigma)   alpha_z 50[ppm/degC]..=70[ppm/degC]   height_max.mount_face 12.5mm
        datums pcb.mount_face, pcb.far_face, pcb.q[0..5].thermal_pad(.opposite), pcb.mh1..mh4, pcb.connector(j_vin)
accept  shop.example.materials@sha256:..  row al_6061_t6_plate  narrowed to al { condition .t6, valid temp -50degC..=100degC }
accept  hematite:esc_sink.lid.body        kind Body@1  producer feldspar.cad.step("cad/lid.step", units: .mm, shape_tol: 0.01mm)  engine_hash {feldspar-cad: sha256:..}
accept  std.fasteners@sha256:.., std.tol.iso@sha256:..
```

A carry failing acceptance stops here with an `R008nn` code.

**Stage 1: CST and AST.**

```hematite
stack lid_gap = gap(pcb.mount_face, lid.inner) along z in frame.base through [pcb_base_1, lid_base] over boundary.temp_op;
check tall: stack(lid_gap) { require parts_clear: lid_gap.wc.lo >= pcb.height_max.mount_face; }
```

```text
Item stack lid_gap        span <file>:<line>:5..
  Query gap(ends: [pcb.mount_face, lid.inner], along: z, in: frame.base, through: [pcb_base_1, lid_base], over: boundary.temp_op)
Item check tall           kind stack  args [lid_gap]
  Require parts_clear     expr (>= lid_gap.wc.lo pcb.height_max.mount_face)   posture wc
```

Comments and layout survive in the CST, so `lithos fmt` can rewrite this item without touching its AST. A band written `[0.25, 0.55]mm` in an interval position would be reported here as `R10317 bracket_as_interval` with the fix-it `0.25mm..=0.55mm`.

**Stage 2: typed IR.**

| Expression | Spine type | Checks that passed |
|---|---|---|
| `pcb` (the `use` alias) | record of `BoardMech@1`, frame `pcb` placed by the four `pcb_base_<n>` mates | `R26001 no_edge` (K4 row cuprite -> hematite `board_mech`), `R26002 registry_mismatch`, `R26003 subject_unresolved` (`cuprite:esc_f@r1`), `R26004 carry_hand_edited` |
| `lid.inner` `dist(lip): +20.0mm +/- 0.1mm ~ norm(3sigma)` | `Band<length>` in `frame.lid_f`, one source `e[lid.inner]` | `R25201 dimensionless_literal` (unit present) |
| `base.boss_top` `dist(floor): +6.0mm +/- 0.05mm ~ norm(3sigma)` | `Band<length>` in `frame.base`, one source `e[base.boss_top]` | as above |
| `lid_gap` | `Band<length>` in `frame.base`, its form deferred to stage 5 | `R25308 frame_mismatch` (every end in `frame.base` or in a frame with a pose path) |
| `lid_gap.wc.lo >= pcb.height_max.mount_face` | `Claim` over a point `length`, posture `wc` | `R25403 range_as_number` (`.wc.lo` is a point, so the comparison is legal) |

Three noise symbols exist after stage 2: `e[lid.inner]`, `e[base.boss_top]` and `e[pcb.thickness]` (carried in by the `use`, its `SourceId` the writer's). Each is a tolerance source with a distribution. The temperature set `boundary.temp_op` and the material `alpha` intervals are bounds, not distributions: they are not noise symbols, and enter as one interval shift (hematite 4.5).

**Stage 5: skeleton DAG and mate graph.** The skeleton DAG (each part's authored datums and their relations, hematite 3.2) is built in one pass with no constraint solver; the lid's body binds to it by coincidence within `2 * shape_tol` (CANON K40). The mate graph then answers the stack as a path query.

```text
query  gap(pcb.mount_face, lid.inner) along z in frame.base through [pcb_base_1, lid_base]
path   lid.inner -(dist lip)- lid.lip
       =lid_base=    base.floor -(dist floor)- base.boss_top
       =pcb_base_1=  pcb.far_face -(thickness)- pcb.mount_face
crossed datums  lid.inner, lid.lip, base.floor, base.boss_top, pcb.far_face, pcb.mount_face
crossed mates   lid_base, pcb_base_1
form   lid_gap = 12.400mm
             + 0.100mm * e[lid.inner]
             - 0.050mm * e[base.boss_top]
             - 0.160mm * e[pcb.thickness]
             + thermal(temp_op, alpha)     enclosed -0.01024mm..=+0.0128mm (temp_ref 20degC)
```

The nominal is `20.0 - 6.0 - 1.6 = 12.4mm`. The thermal enclosure is the union over `temp_op` of net aluminium `+14.0mm` and the board's `1.6mm` at `alpha_z` (hematite 15.5 derivation). Each stage 5 refusal sits where its information first exists:

| Would-be fault | Code |
|---|---|
| a datum with no coinciding body face at import | `H50801 datum_unbound` |
| a datum coinciding with two faces | `H51902 body_face_ambiguous` |
| datum relations that form a cycle, or a DRF containing a datum the feature places | `H51801 datum_cycle` |
| a mate on the path that does not list `stack` in `paths:` | `H52001 mate_paths_missing` |
| two paths and no `through` | `H52002 stack_path_ambiguous` |
| no path | `H52003 stack_path_absent` |
| a CTE-sensitive stack with no `over` or no `boundary.temp_ref` | `H50701 fit_without_temperature` |

**Claim IR: evaluation.**

| Claim | Posture | Enclosure | Outcome |
|---|---|---|---|
| `parts_clear` | `wc` | `wc.lo = 12.4 - (0.10 + 0.05 + 0.16) - 0.01024 = 12.07976mm`, printed `12.079mm` (rounded toward the refuting side) | `refuted`: witness `lid.inner`, `base.boss_top`, `pcb.thickness` at their adverse limits, at -20degC |

Written `require parts_clear: lid_gap >= pcb.height_max.mount_face at rss(3sigma);` the claim is legal (a stack is not a `hard_limit` kind, so `R25407 rss_on_hard_limit` passes; `3sigma` is written, so `R25412 rss_confidence_missing` passes, both at stage 2), and at stage 5, with the form built, the deferred posture checks run: `R25408 rss_kink` passes (the form is affine), `R25409 stat_without_distribution` passes (each of the three sources has a distribution; the thermal shift is not a source) and `R25411 ksigma_on_asymmetric` passes (each source is symmetric). The statistical enclosure is `stat.lo = 12.4 - sqrt(0.10^2 + 0.05^2 + 0.16^2) - 0.0102 = 12.4 - 0.1952 - 0.0102 = 12.194mm`: still `refuted`, posture `statistical(3sigma)`. The posture is the designer's choice; the ledger records which one was made.

**Records out.** `hem check` returns the claim row with its `inputs` (the crossed datums and mates, the `board_mech` carry at its hash, the material and fastener rows by `(package@hash, row_id)`) as one `dependency_set` record, the sensitivity list (the form's coefficients sorted by magnitude: `pcb.thickness 0.160mm`, `lid.inner 0.100mm`, `base.boss_top 0.050mm`), the fix-it, and the view records. It writes nothing. `lithos why hematite:esc_sink.tall.parts_clear` prints the path from the recorded dependency set and does not recompute it.

## 13.9.5 The join

`lithos check` joins every product's record stream with `regolith_obligation::join`, checks staleness of every proof (CANON K32) and the K36 graph, and prints (rows of one kind collapsed where the owner's example prints them the same):

```text
cuprite:esc_f.duty_max.i_a              proved grade=estimated [model]   galena:foc_current.proof.settle_window.duty_max.i_a     window 2.886us >= 2.76us (duty_lim 0.88)   (until identify(csa_step))
cuprite:esc_f.duty_max.i_b              proved grade=estimated [model]   galena:foc_current.proof.settle_window.duty_max.i_b     window 2.886us >= 2.76us (duty_lim 0.88)   (until identify(csa_step))
cuprite:esc_f.bridge_a.dead_time        proved     galena:foc_current.proof.dead_time.bridge_a.dead_time   t_dead_ctl.lo (106.9945ns = 109.9945ns - t_co_skew_max.hi) + t_dead_drv.lo against the row's bounds
cuprite:esc_f.brake_a.dead_time         proved     galena:foc_current.proof.dead_time.brake_a.dead_time    t_dead_ctl.lo (106.9945ns = 109.9945ns - t_co_skew_max.hi) + t_dead_drv.lo against the row's bounds
cuprite:esc_f.hard_fault                proved     galena:foc_current.proof.panic_path.hard_fault          2.1ms + 4.00023ms + 0.05ms = 6.15023ms <= 8ms; wd.t_trip 3.99979ms..=4.00023ms
cuprite:esc_f.heartbeat                 proved     quartzite:esc_f.watchdog.proof.heartbeat_ceases.heartbeat   2 x 1ms + hb_jitter <= 2.1ms; startup 1.5s >= 20ms (iwdg.start: software)
cuprite:esc_f.part_temp.q[0]         C53904 thermal_intent_refuted   fluorite:esc_cooling.proof.thermal_intent.part_temp.q[0]   tab 116.5degC > 100degC (drive; witness: paths, heatsink film, outer film and radiation edge at their lower values)
  (q[1] .. q[5]: the same)
cuprite:esc_f.part_temp.drv          proved grade=assumed [authored, waiver]   fluorite:esc_cooling.proof.thermal_intent.part_temp.drv    pcb 91.5degC <= 105degC (drive)
cuprite:esc_f.part_temp.mcu          C53904 thermal_intent_refuted   fluorite:esc_cooling.proof.thermal_intent.part_temp.mcu    pcb 91.5degC > 85degC (drive; 90.8degC at a written-band corner)
cuprite:esc_f.drive_limit.motor_a.port  C53905 thermal_intent_unproved   unproved: missing_evidence (no pump system binds shaft cuprite:esc_f@r1.motor_a.port)
hematite:esc_sink.part_temp.pad         proved grade=assumed [authored, waiver]   fluorite:esc_cooling.proof.thermal_intent.part_temp.pad     pad -20degC..=116.5degC within -40degC..=120degC
hematite:esc_sink.pcb_base_1.engagement H52007 engagement_short   wc 3.45mm..=4.35mm < 4.5mm (engagement_min 1.5 * 3mm)
  fix: select screw = fast.iso4762 where d == 3mm and engagement(this).wc.lo >= 4.5mm and engagement(this).wc.hi <= 6.6mm explain;  -> m3x8 (5.40mm..=6.40mm)
  (pcb_base_2 .. pcb_base_4: the same)
hematite:esc_sink.tall.parts_clear      refuted    wc.lo 12.079mm < 12.5mm   witness lid.inner, base.boss_top, pcb.thickness at adverse limits, -20degC
                                                   path pcb_base_1, lid_base   sens pcb.thickness 0.160mm, lid.inner 0.100mm, base.boss_top 0.050mm   thermal -0.0103mm..=+0.0128mm
  fix: lid.inner dist(lip) +20.0mm -> +21.0mm  (wc.lo 13.079mm)
hematite:esc_sink.pad_gap.pad_fits      proved grade=assumed [authored]   wc 0.280mm..=0.513mm within 0.25mm..=0.55mm
hematite:esc_sink.vin.aligned_y         proved grade=assumed [authored]   offset_y.wc -0.60mm..=0.60mm   note board_pose_exact
hematite:esc_sink.vin.aligned_z         proved grade=assumed [authored]   offset_z.wc -0.37mm..=0.37mm   note board_pose_exact
hematite:esc_sink.base_mass.light       proved grade=assumed [authored]   mass.wc 30.00g..=33.73g <= 45g
hematite:esc_sink.vin_access.reachable  proved grade=assumed [authored]   access box 12 x 10 x 8mm (widened by the offset bands) disjoint from base, sink, pad, standoff (exact) and the lid bracket (sampled)   note bracket_sampled, placed_by_declaration, board_pose_exact
hematite:esc_sink.body.lid              bound      datums bound 5/5, unbound body faces: 9 (unnamed, fine); bracket holds
hematite:esc_sink.conductances          exported   q0_to_sink .. q5_to_sink 0.0941W/K..=0.1843W/K each, sink_to_wall 2.0153W/K..=3.9317W/K, pcb_to_wall 0.5155W/K..=0.9952W/K, each bound: .lower
hematite:esc_sink.mech_intent           exported   (read by cuprite from v0.5)
cycles: none        stale proofs: none        waivers: fluorite esc_cooling 1 (thermally_isolated), hematite esc_sink 3 of 3, arm 1 of 1
```

The print leaves out the `cuprite:esc_f.progress.vbus_clamp` row of seam 10, which this example does not follow further (seam 10, above).

The heartbeat row is proved when the s21 response-time band of the tick row that carries the `watchdog.heartbeat` step (the generated 1ms step) is at most 0.1ms wide; a wider band is `C53809 heartbeat_contract_unmet` naming the computed `hb_jitter`. The run exits with class 1 (design refusals at level `error`: `C53904 thermal_intent_refuted` on the six FET rows and `mcu`, `H52007 engagement_short`, and the refuted `parts_clear` row). The `drive_limit` row prints `C53905 thermal_intent_unproved` with the reason word `unproved: missing_evidence`: fluorite is in the workspace and no pump system of it binds the shaft, so the row has no proof and the absence code is at level `report` in plain `check` and `error` under `--release` (13.7, Proofs, staleness and release; lithos 2.4.3; decision N14-L729). The thermal numbers are those of fluorite 8.2 as corrected by decision N14-F58, the fan-less negative listing, which is the `esc_cooling` file this workspace holds (fluorite 8.2b, the file fluorite ships under the same system name, adds a fan and proves every thermal row: `tab` 97.4degC, `pcb` 72.7degC, `pad` at most 97.4degC; with it the seven `C53904 thermal_intent_refuted` rows of this print read `proved grade=assumed [authored, waiver]`): with the areas the hematite body has, the sealed box cannot shed 16 W at 50degC, so the example teaches a refusal; `drv` (91.5degC <= 105degC) and `pad` (at most 116.5degC, inside -40degC..=120degC) are the two thermal rows it proves.

Three edits clear every refusal but the thermal ones: `lid.inner dist(lip): +21.0mm` (`wc.lo` 13.079mm, proved), the `m3x8` screw on the four board mates (engagement 5.40mm..=6.40mm, proved), and deleting the `drive_limit motor_a.port` line (this workspace drives no pump, so the row has no prover; a pump system whose pump binds `shaft: cuprite:esc_f@r1.motor_a.port`, as fluorite 8.1's `chiller_loop` does for `esc_a`, proves it instead, CANON K61). `lithos check` then still exits with class 1 on the seven `C53904 thermal_intent_refuted` rows; they clear only by a change of the cooling design or of the limits (fluorite 8.2, the edit table and the variant that passes), never by an edit at the join. With that change made, `lithos check` exits 0. `lithos check --release` additionally refuses each hematite part and assembly with characteristics as `H52501 characteristics_uncited` until it cites a committed drawing (hematite 10.4), and the two `generic.resistor` parts of the `v_bus` divider as `R26308 sketch_at_release` until each names a facet or carries an adopted `part_pick` (cuprite 7.12), and records the galena bitstream's sha256 as `H_bit` in the release record.

## 13.9.6 Edits at the seams

Each edit is applied alone to the cleared workspace. The "seam" column names the seam of 13.9.2 the effect crosses.

| Edit | Seam | Result |
|---|---|---|
| galena authors `duty_lim` range `0.0..=0.95` | 4, 8 | `gln check` refutes both K2 rows: low-side on time `0.05 x 24.98875us - 0.113us = 1.136us < 2.76us`, `C53701 current_sampled_early` (emitter galena as prover); the proof is returned with `outcome: refuted(..)`, so the join prints the refutation and not `C53724 settle_window_unproved` |
| cuprite changes `t_bridge_off_max` from 8ms to 6ms | 4, 8 | the row republishes with a new `expr_hash`; the `panic_path` proof is re-derived in the same `check` (CANON K33): `6.15023ms > 6ms`, `C53807 panic_path_slow` (emitter galena); every `check` re-derives the proof, in every mode (CANON K33) |
| a galena block computes `t_dead_ctl` from `board.i_a.duty_max_allowed` and lists it in `computed_from` | 3, 6 | `R26205 carry_cycle` at the join naming `board.i_a.duty_max_allowed -> board.bridge_a.t_dead_ctl -> board.i_a.duty_max_allowed` (CANON K36) |
| galena removes `commit at` from `duty_lim` | -- | `T20202 commit_point_missing` with the fix-it `commit at pwm.valley` (galena 6.11) |
| galena authors `board.i_a`'s `lsb` instead of reading it | 3 | `C53706 sense_fact_restated` (emitter galena as reader, CANON K3) |
| the `mcu` facet states `iwdg.start: option_bytes` | 5, 9 | `C53809 heartbeat_contract_unmet` with note `iwdg_option_bytes` (emitter the quartzite `watchdog` line) |
| cuprite deletes the `heartbeat` row | 1, 5 | `C53810 heartbeat_row_missing` (cuprite board publish): row 2 is due, because `interface` marks `hb` `role: heartbeat` and the board binds an MCU pin to it |
| cuprite edits `thickness: 1.6mm +/- 0.20mm` in `mech { }` | 11 | `board_mech` regenerates (new `hash`); `hem check` re-runs exactly the claims whose recorded `inputs` cross `pcb.thickness` (`tall.parts_clear`: `wc.lo = 13.4 - 0.35 - 0.01024 = 13.03976mm`, printed 13.039mm, proved; `vin.aligned_z`; `vin_access.reachable`, whose access box is widened by the offset bands) and the six `q<k>_to_sink` paths (`conduct(pcb, len: pcb.thickness, ..)`: 0.0930W/K..=0.1874W/K each), so `conductances` republishes and the same `check` re-derives fluorite's FET and `pad` proofs (tab 97.6degC <= 100degC, proved); it leaves `pad.pad_fits`, `vin.aligned_y` and `base_mass.light` alone (hematite 5.8) |
| hematite republishes `q0_to_sink` .. `q5_to_sink` with `bound: .upper` | 15, 17, 18 | `F51406 conductance_not_lower` (report); the six FET rows and `pad` read `unproved: conductance_upper(q0_to_sink)`, so the join prints `C53905 thermal_intent_unproved` for `q[0]` .. `q[5]` and `H52402 part_temp_unproved` for `pad`; `drv` stays proved and `mcu` stays refuted, as in the listing (all FET heat crosses the six paths whatever their values) |
| hematite 15.5a keeps the 15.5 pad grade (`gap pad ds r2`, k 3.0..=3.5) | 15, 17 | each `q<k>_to_sink` 0.0775W/K..=0.1529W/K; `conductances` republishes and the same `check` re-derives the FET proofs: `tab` 122.2degC > 100degC at `drive`, `C53904 thermal_intent_refuted` on `q[0]` .. `q[5]` (emitter fluorite; 22 K over instead of 16.5 K); `pad` is now bounded by 122.2degC > 120degC (a hull, not attained), so it reads `unproved: bound(keep_cool.hold)` and the join prints `H52402 part_temp_unproved`; `drv` and `mcu` are unchanged |
| fluorite deletes the `radiate` edge | 17 | `drive`: `tab` 127.5, `hs` 101.0, `pcb` 103.1, `wall` 101.1degC (the outer convect dT reaches 51.1 K, inside its 60 K edge); `q[0]` .. `q[5]` and `mcu` stay `C53904 thermal_intent_refuted`; `drv` reads `unproved: bound(keep_cool.cool__2)` (108.2degC > 105degC in `coast`, a bound) and `pad` `unproved: bound(keep_cool.hold)` (127.5degC > 120degC, a hull): `C53905 thermal_intent_unproved` and `H52402 part_temp_unproved` at the join (fluorite 8.2, edit table) |
| a hematite check reads `fluorite:esc_cooling.thermal_result` in a proof position | 19 | `H51101 fea_in_proof` |
