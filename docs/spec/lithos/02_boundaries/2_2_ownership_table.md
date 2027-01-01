Up: [2. Boundaries](README.md) | Prev: [2.1 The model in one page](2_1_model_in_one_page.md) | Next: [2.3 Product sheets](2_3_product_sheets.md)

# 2.2 Ownership table

Status: current

One row per concept, grouped by owner. "Others see it as" is how every other product meets it: a carry (`name` and `Schema@n`, role), a kernel library call, a package row, or nothing. The CANON column names the binding row; where it is empty the row is base text no CANON row touches. A row here never overrides its CANON row.

## 2.2.1 regolith (kernel)

| concept / fact / value | owner | others see it as | CANON |
|---|---|---|---|
| number model (exact, outward-rounded interval, affine `Band`) | regolith | kernel library | |
| literal grammar (units on every value, `a..=b` closed and `a..b` half-open intervals, `+/- d ~ norm(k sigma)`) | regolith | kernel lexer, shared by every front end; `[a, b]` as an interval is `R10317 bracket_as_interval` | K15 |
| unit table, prefixes, exact magnitudes, angle exponent, `Sa`, affine temperature, the mechanics kinds `torque`, `stress`, `strain`, `stiffness`, `compliance`, `thermal_resistance`, `thermal_conductance` | `regolith::units` (seeded from cadetta with a provenance line; cadetta is not a dependency) | units module; angle-exponent mismatch `R25314 angle_exponent_mismatch` | K22, K48 |
| type spine (representation, dimension, kind, domain, frame, band) | regolith | kernel type checker, run at every `use` site | |
| numeric profile (pinned bit-exact routines and constants, fluorite's included) | regolith | profile version inside every `request_hash`; build profile inside `LoweringManifest@1` | K1, K72 |
| RNG (Philox4x32-10 keyed by seed, run, stream) | regolith | kernel library | |
| carry format, the four hash names (`hash`, `request_hash`, `self_hash`, the K7 semantic hashes), `computed_from`, the kind registry, the content store | regolith (`carry`, `hash`, `store`) | the format itself | K7, K8, K21, K36 |
| the semantic normaliser (one function for `body_hash`, `term_hash`, `expr_hash`, `bounds.when`) | regolith | kernel library, called by every product | K7 |
| obligation spine: ledger join, product absence codes emitted on the owner's behalf, proof staleness, re-derivation in every `check`, cycle check | regolith `obligation`, run by `lithos check` | kernel library | K3, K32, K33, K36 |
| relation and term grammar (`refines`, `encloses`, `unmodelled` terms, `retire:` levels), narrowing (E1), transfer grade (G1), retire rules, `hil_debt` | regolith | kernel library; each product restricts the grammar per its specification | K5, K9, K10, K11, K12, K34, K35 |
| scenario core grammar (`test`, `world`, `bind`, `suite`, `cosim`, fault registry, verdict enum); result levels `sim`, `twin`, `bench` | regolith | per-language bindings; the catalogue is chapter 11 | K12 |
| `network` layer (kind-typed lumped networks; the interval linear solve and node merge fluorite uses), `lti` (with the read-only `discrete_plant` view galena reads), `sym` | regolith | kernel library | K4, K70 |
| `net.tf(a, b)`, the transfer function of a board net | regolith (total function over `BoardNetlist`) | evaluated in the reader, bit-exact under the profile | |
| record schemas: `Material@1`, medium, part-identity header, `boundary` record, capability row, instrument row, `plant_terms` facet section | regolith | schema; rows are package data or facet data | K39, K71, K8 |
| `std.control` specification (`PidCfg`, `PidState`, `clamp`, `back_calc`, ..) | regolith; quartzite ships the implementation | kernel spec | K28 |

## 2.2.2 lithos CLI and magnetite

| concept / fact / value | owner | others see it as | CANON |
|---|---|---|---|
| package format, registry, workspace manifest `lithos.toml`, hash pins of data packages | magnetite | resolved package sets for the CLI and compilers (not carries) | K21 |
| `lithos.lock` (`[locked]`, `[packages]`, `[engines]`, `[store]`, `[refdes]`, `[computed]`) | lithos CLI (each section by the writers lithos 10.1, Lock and lifecycle, lists for it) | read by every build; a locked carry is one listed in `[locked]` | K20, K21 |
| obligation ledger, staleness sweep, facet consistency (same pin set and package across facets of one part) | lithos CLI over regolith `obligation` | ledger rows and `lithos check` findings | K3, K32, K36 |
| the release record `ledger@release=<selector>` (`Ledger@1`) | lithos CLI (`lithos check --release`) | a gate a release build reads to decide whether to emit; never a build input | K8, K33 |
| `Fit@1` generations (`#fit=n+1`) | the kernel writes the generation; producer `feldspar-stats` via `lithos identify`; owner = the product owning the parameter | a `value` carry at `<subject without #fit>.fit` | K1, K5, K8, K17 |
| the generated bench procedure, commissioning sheet and inspection sheet | lithos CLI (from cuprite `test_access` and `bringup_plan`, fluorite meters and demand rows, or the hematite `inspection_plan`) | `bench_procedure` (value) | |
| derived views (`.view` gutters), `why`, `identify`, `diff --with`, `vary` | lithos CLI over compiler records | one semantic per verb across products ([10. Tools](../10_tools/README.md)) | |
| `fidelity` (the `fidelity=<digest>` key of a result) | derived by the runner from the models, `#fit` pins and `LoweringManifest@1` digest a run read; never authored, unordered, never a subject key | a field of `TestResult@2` | K1, K34 |
| policy entries (each a strict superset of its alternatives), waiver ceilings `policy { waivers: n, dep_waivers: k, retire_waivers: m }`, `min_serials`, `admit_attested` | workspace policy (`lithos.toml [policy]`, overridden by a product `policy { }` block); schema in regolith | declared value; absence is an error; a `budget { }` holds resources only | K10, K17 |

## 2.2.3 quartzite (firmware)

| concept / fact / value | owner | others see it as | CANON |
|---|---|---|---|
| firmware program, runtime, entry state, unused-pin policy, task graph, budgets, IP-block and arch fact layers, the firmware part facet, the `driver` layer of every proto | quartzite | nothing (a firmware fact never crosses as a value) | |
| the word `mode`; joint reachability over firmware mode x hardware phase; per-mode residency and the energy ledger | quartzite | `proof` carries only: `never_both`, `arbitrated_by`, `battery_life`; galena never imports a mode; cuprite never imports a quartzite mode | |
| the timer commit event and the controller dead-time register when PWM is an MCU timer (the K6a commit owner) | quartzite | `Register@1` `board.<bridge>.t_dead_ctl`, `board.t_after_valley` (value, to cuprite) | K2, K6 |
| the ADC sample-time register of an MCU ADC chain with a window row | quartzite (ADC owner) | `Register@1` `board.<chain>.t_sample` (value, to cuprite) | K2 |
| gate-driver register settings when the SPI master is an MCU block | quartzite | `regset.<part>` (`RegisterSet@1`, value, to cuprite) | K4, K8 |
| the `watchdog` line and heartbeat toggling (`watchdog.heartbeat`) | quartzite | `Proof@1 heartbeat_ceases` on CU-B2 row 2 | K37 |
| lowering of a program to its target (op sequence, rounding, `fp_env`, build profile) | quartzite (emitting compiler) | `LoweringManifest@1` (value, `computed_from: []`); its digest enters `fidelity` | K1, K8, K19 |
| control gains, Lyapunov matrices, roots, filter coefficients a firmware const reads | the reading const (quartzite); producer feldspar | `gains.*`, `lyapunov`, `roots`, `filter_coeffs` (value, subject = the reading const) | |

## 2.2.4 galena (HDL / FPGA)

| concept / fact / value | owner | others see it as | CANON |
|---|---|---|---|
| RTL semantics, clock domains, widths, CDC primitives, the target kit, the `cycle` layer of every proto | galena | `rtl_netlist`, `sv` (value) | |
| FPGA top interface (ports, roles `clock`, `reset`, `data`, `heartbeat`, IO-standard and drive demands; never pins) | galena | `interface` (`Interface@1`, value, `computed_from: []`, authored before any board exists); the `role: heartbeat` port is how cuprite finds the K37 beat net | K8, K37 |
| FPGA clock demands and board-level IO timing budgets | galena | `clock_demands`, `io_timing` (intent; enter cuprite as placeholder clock parts (`generic.crystal`, `generic.ic`) and `length_group` rows (cuprite 7.6, 7.17)) | K4 |
| soft-block register map, with the field `commit_owner` | galena | `regmap` (value, one per block placement, subject `galena:<top>.<block>`); `commit_owner` is a field, not a carry; register ranges in it are authored literals | K4, K6, K8 |
| memory map, extracted state machines, interrupt lines (level or pulse, clearing action), bus cycle layer, model actions | galena | `memmap`, `fsm_table`, `irq_lines`, `bus_proto`, `device_model` (value); `device_model` is the device contract quartzite checks register sequences against and may not restate; it generates no driver call (decision Q232) | |
| FPGA constraints | galena (from `pin_map`) | `constraints` (value) | |
| timer commit event, `t_dead_ctl`, `t_after_valley` when PWM is RTL; `t_sample` of an RTL ADC chain; `regset.<part>` when the SPI master is RTL | galena | `Register@1`, `RegisterSet@1` (value, to cuprite; `t_sample` also to quartzite) | K2, K4, K6 |
| fabric fields of the lowering manifest | galena | fields of `LoweringManifest@1` | K8 |
| synthesis and place-and-route results | galena is the subject owner, not the exporter: the first-party open flow (Yosys/nextpnr) is the producer, or a registered adapter at `attested` | `synth_netlist`, `impl_result` (value); the bitstream is a store blob named in `impl_result`, its sha256 recorded in the release record as `H_bit` (decision Q53) | |
| depth-to-slack estimator fit | galena (subject `galena:kit.<family>@<version>`) | `slack_estimator_fit` (value, from `lithos identify`) | |
| finite-search results (PLL, baud divider, bit timing, sync depth) | the reading compiler | inline const in the build report when U and T; else a `value` carry under the reading const | |

## 2.2.5 cuprite (electrical / board)

| concept / fact / value | owner | others see it as | CANON |
|---|---|---|---|
| board netlist (nets, pin functions, pulls, passives, rails, straps, `boot`, alternate-function table, oscillators with tolerance, edge ports of proto kinds), the `electrical` layer of every proto | cuprite | `board_netlist` (value); the single source of pins and banks for quartzite and galena | |
| MCU and FPGA port to package pin, bank, IO standard, VCCIO | cuprite | `pin_map` (value) | |
| reference designators | cuprite | `refdes` (value; no scheme form, decision Q106) | |
| `board`, `harness`, `system` containers; connector-to-connector `mate` | cuprite (declared once, in a `system`) | `system_mech` (`SystemMech@1`, value: part identities and facet row hashes, never copied numbers) | K44 |
| board mechanics: the board's `mech { }` block (outline, thickness band, `alpha_z`, `alpha_xy`, `bow_twist`, mounting holes, connector poses and access boxes, thermal pads with `side` and `k_z`, keep-outs, heights, mass, mass points) | cuprite (authored in the `mech { }` block in v0; layout-derived from `pcb_extract` in v0.5) | `board_mech` (`BoardMech@1`, value, id `cuprite:<board>@<rev>.board_mech`, posture `authored`, `computed_from: []`); hematite reads it and never writes back; a board with no `mech` block exports no `board_mech` | K4, K8, K44 |
| cable facet (od, min bend radius, mass per length, length, overmold box per end) | cuprite | `cable_mech` (`CableMech@1`, value) | K44 |
| power modes (per-mode rail states, per-part current bands with source, `drive(f_pwm, align)`) | cuprite | `power_modes` (`PowerModes@1`, value); a quartzite mode's `power` clause names one | K2, K8 |
| supply events | cuprite | `supply_event` (`SupplyEvent@1`, value, to quartzite and the simulator) | K4, K8 |
| sense chains (gain, offset, noise, latency, `t_valid`, terms) and the ADC sample-window bound | cuprite | `sense_chain` (`SenseChain@1`), `board.<chain>.duty_max_allowed` (`DutyMaxAllowed@1`) (value); a reader that authors a field is `C53706 sense_fact_restated` | K2, K3, K8 |
| gate-driver configuration | cuprite | `board.<part>.driver_config` (`DriverConfig@1`, value); a reader that authors a field is `C53710 driver_setting_restated` | K3, K8 |
| the plant of a drive (motor, inverter, load), its `unmodelled` terms, `valid` box and `#fit` chain | cuprite: the plant owner for drives (a vendor part is never a plant owner; its facet offers `plant_terms` templates) | `plant.<name>` (`Plant@1`, intent, subject `cuprite:<container>.<plant>#fit=<n>`), read by quartzite, galena (through `discrete_plant`) and the simulator | K1, K4, K8 |
| executable dynamics of a plant, composed by name from hematite and fluorite `dynamics` | cuprite (composes; restating a foreign number is `C53901 plant_restates_foreign`) | `dynamics.<name>` (`Dynamics@1`, value, subject `cuprite:<container>.<plant>.dynamics#fit=<n>`), read by quartzite and the simulator | K1, K4, K8, K64 |
| cross-product obligation rows: `duty_max` (K2), `dead_time` (K6b, derived per bridge), `hard_fault` and `heartbeat` (CU-B2, K37), `progress` (H14), `drive_limit`, `part_temp` | cuprite | `Obligation@1` rows (intent), ids per CANON K1, `proved_by` the product the row names | K1, K2, K6, K8, K37, K61 |
| panic-path bounds `t_bridge_off_max`, `t_hb_max`, `t_hb_hold_off` | cuprite (authored board intents with `source`) | inlined into the CU-B2 rows and repeated in their `bounds` | K8, K37 |
| board ambient temperature band | cuprite (authored on the board) | not a carry of its own: inlined as `bounds.ambient` of each `part_temp` row | K61 |
| per-part dissipation per `power_mode` at the assumed temperature (cuprite's internal `thermal_load`) | cuprite | not a carry: inlined as `bounds.heat` of each `part_temp` row | K4, K61 |
| the heartbeat net, the ADC trigger net, fault lines, a net's `off:` level and pull | cuprite | not carries: each pin owner binds its pin to the cuprite net name and reads the level through its binding | K4, K37 |
| named exports a program must prove: `never_both`, `arbitrated_by`, `battery_life` (the cell is cuprite's; quartzite authors `budget.mission` and the residency) | cuprite (export), quartzite or galena (prover) | `require <name>: .. proved_by <product>:<unit>;` closed by a `Proof@1` | K8, K32 |
| silicon revision set of a part | cuprite part facet | the `silicon_rev` case axis read by quartzite and galena | |
| testpoints, probes and injectors; bring-up plan | cuprite | `test_access`, `bringup_plan` (value) | |
| DC operating point, AC sweep | cuprite (subject), feldspar SPICE pack (producer) | `dc_op`, `ac_result` (value) | K67 |
| part selection, PCB intent, layout extraction, layout check | cuprite (subject); a picker pack, an open layout tool's extractor, or a closed tool through an adapter at `attested` (producers) | `part_pick`, `pcb_intent` (v0.5), `pcb_extract` (v0.5), `layout_check` (v0.5) (value) | |

## 2.2.6 hematite (mechanical)

| concept / fact / value | owner | others see it as | CANON |
|---|---|---|---|
| solids, datums, skins, frames, materials usage, tolerancing standard and tables, hole-shaft fits, stacks, loads, mates and routes, the check catalogue | hematite | nothing (checked inline); each `require` in a `check` is a ledger row `hematite:<assembly>.<check>.<require>`, not a carry | K38, K39, K47 |
| part geometry imported from STEP | hematite part subject; producer `feldspar.cad` | `body` (`Body@1`, value, under `hematite:<assembly>.<part>`); datums bind to faces by coincidence in the compiler | K40 |
| mass properties, FEA, Monte Carlo stacks, allocation | hematite (subject); feldspar producers | `mass_props` (`MassProps@1`), `fea_result` (`FeaResult@1`), `tol_result` (`TolResult@1`), `allocation` (`Allocation@1`) (value); FEA is never a proof input | K41 |
| contact joints | hematite | `joint` (`Joint@1`, value, `hematite:<assembly>.<mate>.joint#fit=<n>`) | K42 |
| rigid-body and joint dynamics of an assembly | hematite | `dynamics` (`Dynamics@1` with hematite author fields, value, `hematite:<assembly>.<name>.dynamics#fit=<n>`), composed by cuprite; no direct edge to quartzite | K4, K38, K44 |
| geometry-derived thermal conductances (contact and one-dimensional bulk terms, one entry per `heat_path`) | hematite (owner and producer of the schema; fluorite restates no field) | `conductances` (`Conductances@1`, value, id `hematite:<assembly>.conductances`, fields `g`, `bound`, `nodes`, `from`, `to`, `hypotheses`, `origin`, `contact_origins`) | K44, K62 |
| what the mechanics asks of the board (outline, keep-outs and keep-ins, height zones, holes, connector faces, cutouts, cable exits, pollution degree, IP rating, altitude, mount spacing) | hematite | `mech_intent` (`MechIntent@1`, value in v0); cuprite reads it from v0.5 | K44 |
| the temperature band a part is designed to | hematite (export), fluorite (prover) | `part_temp.<part>` (`Obligation@1`, intent, id `hematite:<assembly>.part_temp.<part>`, `proved_by fluorite:<system>`) | K45 |
| inspection plan | hematite | `inspection_plan` (`InspectionPlan@1`, value) | K8 |
| `std.mech` closed forms (`moment(arm, force)` and the mechanics formulas) | hematite; quartzite imports `std.mech.moment` | std module | K48 |
| bench scopes (`article` or `rig`) and the fidelity mapping of hematite checks | hematite (per workspace) | ladder terms per CANON K34 | K10, K46 |

## 2.2.7 fluorite (fluids and thermal)

| concept / fact / value | owner | others see it as | CANON |
|---|---|---|---|
| media declarations (formulation, implementation, version), loop topology, element laws, correlations with validity ranges | fluorite | nothing | K66 |
| lumped thermal nets, flownets, demand rows (`demand`, `cool:`, `hold:`, `sink:`), heat budgets | fluorite | proofs, and the value carries below | K70 |
| the `boundary` record (`p_ref`, `temp_amb`, `states`, `events`, `life`) | fluorite (the fluorite instance of the regolith schema) | case axes in fluorite, never quartzite modes; `temp_amb` must cover every imported `bounds.ambient` (`F51103 ambient_uncovered`) | K71 |
| proving cuprite's `part_temp` and `drive_limit` rows and hematite's `part_temp` rows | fluorite | `Proof@1 thermal_intent`, one per row (id `fluorite:<system>.proof.thermal_intent.<keyword>.<arg>`); refuted `C53904 thermal_intent_refuted` or `H52401 part_temp_refuted` (emitter fluorite), absent `C53905 thermal_intent_unproved` or `H52402 part_temp_unproved` (kernel ledger join) | K1, K3, K45, K60, K61 |
| fluid properties over a state box | fluorite (owner); producer `feldspar.media.envelope` | `property_envelope` (`PropertyEnvelope@1`, value) | K66 |
| nonlinear operating point of a flownet with a parallel list | fluorite (owner); producer `feldspar.network.op_point` | `network_op` (`NetworkOp@1`, value) | K67 |
| node temperatures, edge flows and sensitivities per state | fluorite | `thermal_result` (`ThermalResult@1`, value; hematite reads it in views only) | K62, K63 |
| surge and event bounds per event and element of its two surge columns (none at the event's own element or a `Tank`, fluorite 6.1); pressure per wetted face | fluorite | `surge_cases` (`SurgeCases@1`), `pressure_envelope` (`PressureEnvelope@1`) (value; hematite load cases, never recomputed) | K62, K63 |
| pump load dynamics (`load_torque(omega)`, inertia) | fluorite | `dynamics` (`Dynamics@1`, value, `fluorite:<system>.<pump>.dynamics#fit=<n>`), composed by cuprite | K64 |
| meters by name | fluorite | `instruments` (`Instruments@1`, value, `computed_from: []`), bound to quartzite probes by name | K65 |
| pump share (parallel pumps driven from one port in named modes) | fluorite (export), quartzite (prover) | `speed_sync` (`Obligation@1`, intent, id `fluorite:<system>.speed_sync.<flownet>.<pump>`, one per parallel list) | K65 |
| shaft power of a pump against a motor port | cuprite authors the limit (`drive_limit.<port>`), fluorite proves it with the `power:` demand row of the pump whose `shaft:` names the port | `Obligation@1` row and `Proof@1 thermal_intent`; no shaft-power value carry exists | K4, K61 |
| transients and coupled electro-thermal points | fluorite (subject); feldspar packs (producers) | `trace` (`Trace@1`, value, `estimated`); `electrothermal_op` is v0.5 and cuprite never reads it | K67 |
| fluorite fits, terms and debt | fluorite | `Fit@1` on element, edge and pump subjects | K60, K68 |

## 2.2.8 Producers, simulator, bench and adapters

| concept / fact / value | owner | others see it as | CANON |
|---|---|---|---|
| out-of-process math (fits, operating points, eig and Riccati, design searches, FEA, heuristic symbolic search) | feldspar packs (implement the kernel producer signature; own nothing) | `value` carries under the requester's subject, request-hashed, `engine_hash` recorded | K8, K20 |
| test verdicts, counterexamples, coverage (an obligation list, each entry covered, waived or open; not a percentage), traces | lithos-sim (sim and twin levels), the bench runner (bench level); `lithos` stores them, it does not author them | `TestResult@2` (ledger record, no `computed_from`), `Trace@1`, `counterexample`, `coverage` (value) | K1, K8, K12 |
| bench evidence | the bench runner (signed custody) | a `TestResult@2` of level `bench` with its `Trace@1` captures | K8, K12 |
| third-party evidence (vendor timing or DRC, static analyser, lab report) | an external evidence adapter registered in the workspace manifest | a carry of an already registered kind, posture `attested(tool, version)` at most | |
| build report (claims, waivers, solved consts, FSM tables) | every compiler | `build_report` (value), one kernel kind | |
