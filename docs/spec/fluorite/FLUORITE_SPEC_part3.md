# FLUORITE SPECIFICATION (v22) -- part 3 of 3: cut, parity, implementation, decision register, risks, appendices

Status: current

(Part 1: `FLUORITE_SPEC.md`, sections 0-4. Part 2: `FLUORITE_SPEC_part2.md`, sections 5-8.)

## 9. Scope cut: v0, v0.5, later
Criterion: a feature ships only when a realistic example closes every claim at the grade its leaves earn (2.10) with every counted waiver listed; examples 8.0 (authored limit), 8.0b (the smallest liquid loop; two counted waivers), 8.1 (liquid; six counted waivers, one per `.assumed` fixture row read, 2.10) and 8.2b (air-side, thermal only, a fan-speed axis; one counted waiver, `thermally_isolated`) do in v0 with every row proved. 8.2 is the same file without the fan and is kept as the negative case: on the areas the hematite body has it refutes the six FET rows and `mcu` and proves `drv` and `pt.pad` (decision N14-F58). Their proved rows print `proved grade=assumed [authored]` (8.2 and 8.2b: `proved grade=assumed [authored, waiver]`; the 8.1 rows of 2.9's list `proved(bound) [..]`): the film bands, exchanger records and valve coefficients are author-typed facts. The counts are per system against the file's `policy { waivers: }` where written and the workspace ceiling `[policy] waivers` (2.9, lithos 10.2); a `Meter` `kind` word counts nothing (2.10).
| v0 | v0.5 | later |
|---|---|---|
| single-phase incompressible liquid flownets; one medium per subnet; derived nodes; parallel lists and junctions; `Tank` datum | gas media under the low-Mach hypothesis (`F50304 mach_exceeds_incompressible`): `Fan` (band in Pa against flow), `Duct`, `Grille`, `Filter`, a finned `Exchanger` against air, open systems between two `Tank` boundaries, air density from altitude | two-phase laws and refrigerant cycles (the phase lattice is complete in v0) |
| `demand` and `refines` (box inclusion), every row of 3.1 | psychrometrics and moist air (`F50901 moist_air_pressure_missing`) | CFD as a claim source: never |
| phase kinds as refusals | the `airflow` hypothesis on `convect`, `g` and `r` (v0: a sourced `boundary` axis, 2.4, 8.2b) verified by the gas flownet | an inline solver for monotone parallel networks |
| property envelopes with pinned formulation and implementation; `Result` propagation | `electrothermal_op` producer (coupled electro-thermal operating point at `fluorite:<system>.electrothermal_op`, the board named in its request, CANON K67; cuprite never reads it) | equations-first authoring: never |
| pipes (Colebrook, fittings, `regime: .worst_case`), valves (Cv/Kv, sizing, choked), `CheckValve`, pumps (bands, `sizing`, NPSH, speed axis with affinity), `Exchanger`, `Exchanger2`, `Mixer`, `Meter` | `lithos view inspect` as a release gate (`F52101 demand_uninspectable`); in v0 a note | automatic vents and automatic balancing: never |
| single-cycle operating point inline; parallel lists by `network_op` (`estimated`) | a spreading-resistance edge (a hematite record fluorite reads as `bound: .lower`); the Krawczyk certificate of `network_op` | a time-averaged `cool` over a mission profile (needs quartzite residency carries) |
| thermal nets with junctions (interval solve, merge hull, box widening), `g`, `r`, `convect` (authored `h`, or `natural(..)` from a correlation row with its validity domain, 2.4, N14-F77), `radiate` edges, internal `node`s, `theta_jp` edges | a single-capacitance transient bound on a junction net (decision N14-F79; named, not specified in this revision), then `holds_for` bounds on junction nets inline (needs a verified matrix-exponential enclosure); until then `trace` | -- |
| states with `holds_for` (series chains), speed axis, events with the valve-closure conservative law (the pump-trip law proves no event), `trace` otherwise | hardened transient producers: column-separation detection in the MOC producer | -- |
| carries of 6.1; `Dynamics@1` for pumps; `Fit@1` via `lithos identify`; `speed_sync` | `bench_procedure` with gauge calibration rows (with hematite's `inspection_plan`) | -- |
| named liquid sink temperatures (`boundary.sinks`) with `heat_gain` (on the elements of a cold loop and in a `node` record of a cold thermal net, 3.3) and `sink_capacity`; `view` and `absorbed_flux` on radiation; `table(..)` media with slope bounds; `bounds(..)` property sets for water and ethylene-glycol/water (2.6, N14-F78); the coupling rule and `lumped(<node>)`; the authored `hold` row | rated element package rows (`std.pipes`, `std.valves`) whose `rating` carries the `hard_limit` flag, and `bounds` sets for further media (CUT-FL-5, amended by N14-F78); a liquid pressure or flow boundary (a mains supply, once-through flow); `exits_by quartzite:<program>` on a `holds_for` state: a `state_exit` obligation whose proof bounds the dwell; a fit of a geometry-only edge on one serial; an importer for one incumbent loop-model format | thermal mass credited against a repeating duty cycle (with the time-averaged `cool`) |
Stated limits of v0: no gradient inside a part; no vent or balance automation; radiation credited only at its linearised lower value for upper bounds; `holds_for` bounds only for series chains; a conservative surge law for valve closure only (a pump trip needs a trip trace, 3.8), and a hematite strength row over a traced (`marker: simulated`) `surge_cases` entry does not release (3.8, 8.4); no air-flow computation.

## 10. Parity-testing plan
Test-only artifacts; any GPL tool runs as a separate process in a separate test artifact and never links into the MIT crates.
| Oracle | What is compared | Pass rule |
|---|---|---|
| CoolProp 6.6.0 (licence printed as MIT; UNVERIFIED in r3, lithos 14.7) [B] https://coolprop.org | `PropertyEnvelope@1` inclusion: at every grid corner and 10^4 Philox-seeded points of the `valid` box, the `PropsSI` value lies inside the envelope band; the HEOS (IAPWS-95) and IF97 backends differ within the envelope's formulation uncertainty | 100 percent inclusion |
| IAPWS release tables, NIST Chemistry WebBook [B] | water density, cp, viscosity and vapour pressure at tabulated points inside the envelope | inclusion |
| the same tables; hand calculation | every `bounds(..)` row of the water and ethylene-glycol/water sets contains the tabulated points of its sub-box (N14-F78); a `natural(..)` band against a hand evaluation of its row at both box ends (N14-F77) | inclusion; equal |
| `fluids` by Caleb Bell (MIT) [A] https://github.com/CalebBell/fluids | Colebrook friction factor over a Re x roughness grid inside the interval result; K factors of `std.fittings` rows against its tables where the row's source is the same handbook | inclusion; a disagreement names the row |
| pandapipes (BSD) [A] https://github.com/e2nIEE/pandapipes | steady loop dp and flow of 8.1 with point parameters: the point solution lies inside fluorite's operating-point enclosure | inclusion at `wc`, 20 random parameter points |
| OpenModelica with the Modelica Standard Library Fluid package (separate GPL/OSMC-PL test artifact) [A] https://github.com/OpenModelica/OpenModelica | the 8.1 loop as a Modelica model: steady dp, flow and temperatures inside the enclosures; a pump-trip transient against the `trace` producer within the request's `grid_tol`; a 2-node against 20-node pipe run as the `F50605 trace_discretisation_unconverged` regression | inclusion; `F50605 trace_discretisation_unconverged` fires on the 2-node run |
| hand calculations (section 8) | every printed number and every edit-row result of 8.0 to 8.5 (8.0b and 8.2b included); every `convect` and `radiate` `area` that has an `of:` against the `MassProps@1.surface` entry it names, and each `F51409 area_exceeds_surface` edit row (decision N14-F62) | the kernel enclosure contains the hand value and is no wider than the printed outward rounding plus one ulp of the profile; the area check refuses exactly the listed rows |
| Joukowsky and Michaud textbook forms [C] (Wylie and Streeter, Fluid Transients; vetted against the window-law steps of 3.8) | the window law at fast closure equals `rho * a * dv`; a slow closure reproduces `2 * rho * L * dv / t` | equality within rounding |
| IEC 60534-2-1 [B] (paywalled; the parity uses the worked examples published in vendor sizing notes as [C]) | valve sizing, the choked flag and `Re_v` (3.2) for `std.valves` rows; the `N1`, `N2`, `N4` constants against Table 1 in the column of each coefficient kind | the flag flips at the standard's `x_T` and `F_L` condition; `Re_v` matches the vendor worked examples within rounding |
| epsilon-NTU closed forms [C] (Incropera, Fundamentals of Heat and Mass Transfer, table of effectiveness relations) | `Exchanger`, `Exchanger2` effectiveness for every `arrangement` at 1000 (NTU, C_r) points | equality within rounding |
| interval linear solve | the 8.2 net: the hull of a dense vertex enumeration of every edge band (merge for `bound: .lower`) lies inside the kernel enclosure | inclusion; the kernel enclosure within 0.5 K of the hull on this 5-node net |
| bench (loop article) | `conforms` on dp, flow, `temp(plate.out)`, `temp(hs)` against demand rows at `full`; `identify(pump_curve)` with 3 serials narrows `curve_grade` inside `covered_box` | `measured`; `R26331 fit_serials_short` with fewer serials |

## 11. Implementation notes

### 11.1 Crates (Rust, MIT) and build order
1. `fluorite-kinds`: registers the `Thermal` and `Hydraulic` network kinds and the quantities `hydraulic_resistance`, `compliance`, `inertance`, `thermal_resistance`, `thermal_capacitance`, `Cv`, `Kv`, gauge pressure `Pag` with `regolith::units`; the phase-kind lattice. Depends on regolith only.
2. `fluorite-syntax`: the parser for 5.1 over the family lexer; `F10001 construct_outside_tier` tiering; AST with spans.
3. `fluorite-model`: elaboration: `system` to boundary record, media, demands, flownet graph (chain to nodes, splits, joins, elevation), thermal net graph (sources expanded from obligation sets, hematite `nodes`, edges, standing nodes), case space (states x life corners x axis corners x `temp_amb` corners), kind checks (`F502xx`, `F508xx`, structural `F514xx`), declaration checks (`F52501 required_field_missing`, `F52502 field_unsourced`).
4. `fluorite-media`: `PropertyEnvelope@1` reader (sub-box hull queries), `Result` propagation (`F51002 property_error`), phase-kind derivation, `valid` checks (`R25901 temperature_not_covered` through regolith), two-pass narrowing.
5. `fluorite-thermal`: net assembly over regolith `network<Thermal>`; interval linear solve with the merge hull; `g`, `convect`, `radiate` edge laws with the widening fixed point; passive and interior nodes; upper-record sensitivity; energy rule; `holds_for` chain RC bounds; `.sens`; `ThermalResult@1`. The thermal-only tier ships first (8.2 runs with crates 1-5 and 8-9).
6. `fluorite-hydraulic`: Colebrook bisection, fittings, valve sizing and choked flag, hydrostatics and `npsh`, single-cycle operating-point bisection, `NetworkOp@1` reader, direction words, `rating`, `high_point`.
7. `fluorite-surge`: the window law, the pump-trip law (fall check only), the `Trace@1` reader with the `2n` rerun check, `SurgeCases@1`, `PressureEnvelope@1`.
8. `fluorite-demand`: refinement (box inclusion per case), obligation sets (`cool`, `hold`, `power`), mode mapping, `Proof@1 thermal_intent` emission, `F520xx`, `C53904 thermal_intent_refuted`, `H52401 part_temp_refuted` emission (CANON K3).
9. `fluorite-carries`: `use` resolution with the lock, CANON K8 hashing of every export, `computed_from` attestation, `Dynamics@1`, `Instruments@1`, the `speed_sync` row, `Fit@1` landing and narrowing checks.
10. `fluorite-views`: `loop | curve | heat | graph | walk | inspect`, the `.view` gutter, `lithos why`, the `bench_procedure` writer.
11. `fluorite-std` (magnetite packages, data only): `std.media` (water, glycol mixtures with composition tolerance; `bounds` sets for water and ethylene-glycol/water), `std.films` (natural-convection correlation rows with `valid` and `scatter`, 2.4), `std.pumps` (band rows with ISO 9906 grade tolerances and sources, each stating the hypothesis that the grade band applies over the whole curve), `std.fittings` (K bands with Re ranges, and the table `correlations` of registered friction correlation rows, Colebrook with its `scatter`), `std.meters` (vocabulary: what each kind measures and the accuracy classes it admits), `std.valves` (`constants` with `rho_ref`, `N1`, `N2`, `N4` per coefficient standard; `fl`, `xt`, `characteristic_tol` per row), `std.jedec` (`theta_ja` rows, 3.3), `std.faults.fluorite`, `std.sites`. No compiler ships a number.
12. Producers (out of process, feldspar packs; a GPL dependency only in a separate artifact): `feldspar.media.envelope` (CoolProp-backed, kept only if the licence passes lithos 14.7, 2.6; linked by the producer, never by a compiler), `feldspar.network.op_point`, `feldspar.hydraulic.trace` (MOC), `feldspar.thermal.trace` (RC), later `feldspar.cfd.wrap`.
Order: 1, 2, 3, 4, 5, 8, 9 (thermal-only release: 8.2), then 6, 7 (liquid release: 8.1, 8.4), then 10; 11 in parallel from 3; 12 in parallel.

### 11.2 Kernel interfaces fluorite depends on
Interval linear solve with linear-functional outputs (edge differences, edge heat) and `.sens` partials; node merge as a solver operation; the Krawczyk checker API shared with cuprite `dc_op` (v0.5); `Obligation@1` rows with map-valued `bounds` (CANON K8 map rule, K61); the `Proof@1` emission API; `Fit@1` landing on fluorite subjects; `Dynamics@1` authoring fields for a non-cuprite owner (CANON K64); `lithos derive` for the four producers; the ledger absence codes `C53905 thermal_intent_unproved`, `H52402 part_temp_unproved`, `F50608 speed_sync_unproved`.

### 11.3 Implementation risks
| Risk | Mitigation |
|---|---|
| interval blow-up in nets with many `bound: .lower` records (2^k) | `lower_edge_combos_max` 8 (`F51407 lower_records_exceeded` beyond); the author splits the net; hematite publishes two-sided bands where a column is proven |
| widening pessimism: merge corners drive differences on neighbouring boxed edges to zero, widening edges a point solve would keep | sound by construction; `lithos why` names each `below_box` edge; a two-sided hematite record removes the merge corner |
| CoolProp drift across platforms | `repro_tol` declared in the producer response (lithos 10.5, N14-L81), the pack pinned by its `[engines]` line; the envelope widened by it; parity suite (10) per release |
| no surge law proves a pump trip (8.4) | the ladder: a `trace` with the `2n` check; admission by `[policy] min_grade` (lithos 4.6); the trace closes only the fluorite `surge` row and `rating` rules over the event and releases no hematite strength row over a `simulated` entry (3.8, 8.4) |
| chain-only `holds_for` bounds reject common junction nets | `trace`; v0.5 matrix-exponential enclosure |
| hematite publishes `bound: .upper` for most real paths (spreading) | `F51406 conductance_not_lower` makes it visible; the sensitivity rule keeps unaffected rows proved; `identify(contact)` narrows |
| two-pass narrowing hides a non-contraction | each pass is independently sound; the second only shrinks the read box; never more than two passes |

## 12. Decision register
One line of rationale per decision. Re-opening one needs a concrete S0 or S1 reason.
| # | Decision | Rationale |
|---|---|---|
| F-D1 | fluorite owns lumped thermal networks family-wide; hematite exports geometry-derived conductances and masses; cuprite exports dissipation only inside `temp_assumed` rows | one owner per physical model; the network solve needs every conductance and source in one place |
| F-D2 | the cuprite exchange is `Obligation@1` rows in and `Proof@1 thermal_intent` out; `thermal_load` stays cuprite-internal | assume-guarantee without a value carry keeps the carry graph acyclic (CANON K4, K36) |
| F-D3 | part dissipation reaches fluorite as `bounds.heat`, a `power_mode`-keyed map of `Band<W>` on the `temp_assumed` row, with `bounds.ambient`, `bounds.ref` and optional `bounds.theta_jp` | without the heat the row is unprovable; the CANON K8 map rule puts the map into `expr_hash`, so a changed heat republishes the row and the same `check` re-derives the proof |
| F-D4 | `drive_limit` is proved by a `power: <alias>.<port> at <pump>` row; the pump binds `shaft: cuprite:<board>@<rev>.<port>` | the row needs a pump; a binding is a declared fact, not an inference |
| F-D5 | the thermal-only air path ships in v0 (`g`, `convect`, `radiate`, internal `node`s); gas flownet, `Fan`, `Duct` are v0.5 | the commonest electronics case is a lumped net with sourced coefficients; computing airflow is the gas side |
| F-D6 | `convect`/`g` bands carry a validity box on `d_temp` or on a `boundary` airflow axis; below the box the band widens to `0..=hi` with a note; above it `F50401 correlation_out_of_range` | a film coefficient is non-negative, so zero is always a lower bound; above the box no bound is known |
| F-D7 | `radiate` is inline, credited for upper bounds only at its value linearised at the sink corner | every node is at or above the sink, so that value is a lower bound of the true conductance |
| F-D8 | thermal nets with junctions are v0 | the kernel interval linear solve exists; series-only nets would refuse the realistic enclosure |
| F-D9 | `bound: .lower` records in a junction net use the merge hull (2^k combinations, k <= 8) | a node temperature is linear-fractional in one conductance, so its extremes over `[lo, inf)` are at `lo` or at the merge |
| F-D10 | `holds_for` RC bounds inline for series chains only; junction nets in a no-flow state need a `trace` (`F50602 no_steady_state`, `net_not_chain`) | the two-node argument is proved for chains; no verified matrix-exponential enclosure exists in v0 |
| F-D11 | transients beyond the conservative laws are `trace` producer results, `estimated`; the v0 producers are `feldspar.hydraulic.trace` (MOC) and `feldspar.thermal.trace` (RC), with the `2n` check | an inline enclosure of a general transient does not exist; the ladder makes them evidence, not proof |
| F-D12 | single-cycle flownets solve their operating point inline by interval bisection (`proved(bound)`); parallel lists use `network_op` (`estimated`, 3.2) | the residual is monotone, so the common loop needs no external solver |
| F-D13 | property reads narrow in two passes (`narrowing_passes = 2`) | each pass is sound given the previous one; a fixed count keeps the check total |
| F-D14 | Re meeting the transition band is `F50301 regime_undecided` unless the pipe writes `regime: .worst_case` | an explicit word, not a silent worst case; the author sees where the regime is unknown |
| F-D15 | surge rows are proved inline only from the registry `conservative` laws; the pump-trip law proves no event (a pump trip needs a trip trace); events ship in v0 | the valve law has proved hypotheses and printed bounds; everything else is `unproved: trace`, or `unproved: bound(<row>)` where the fall bound reaches vapour pressure (`F50604 event_from_two_phase`, 3.8) |
| F-D16 | the pump-trip law is `dv_w <= 2 * g0 * H_trip / a.lo` per side | a bound on the trip wave alone, read by the fall check only (`F50604 event_from_two_phase`); the trace supplies the entries |
| F-D17 | a `cool` proof is `proved` only when every `bounds.heat` key is run by some state; otherwise `unproved: mode_unmapped(<mode>)` | a `Proof@1` has one outcome; a partial proof with a hidden mode set would read as proved at the ledger |
| F-D18 | mode sources per state: the row's `cases`, the `cool` row's `cases` for the same alias, the state's `<alias>: <mode>` key; disagreement is `R26101 case_space_unmapped` | several boards may be imported, so the alias key is needed beside `cases` |
| F-D19 | the specification noun is `demand` (type `Demand`); the heat row is `cool:` | `duty` is PWM duty in lithos; `remove` reads as delete |
| F-D20 | a pump with no part yet is written `sizing:` | the noun `demand` is the specification; `sizing` reads as "not yet sized by a part" |
| F-D21 | exchangers are `Exchanger` and `Exchanger2` | `Hx` cannot be guessed from the word; one canonical spelling, no alias |
| F-D22 | the surge length and area record is `passage:` | `column` reads as a table column |
| F-D23 | the direction word admitting zero flow is `.zero_flow_ok` | it says what it admits |
| F-D24 | `sink:` is kept, glossed apart from a heatsink | "drains to" is guessable; `reject` reads as refuse; `ambient` is wrong for a secondary loop |
| F-D25 | `temp_amb`, `temp_assumed`; the `t_` prefix means time only | one prefix, one meaning across the family |
| F-D26 | `ua`, `cv`, `kv`, `npsh_a`, `npsh_r`, `.iso9906_2b`, `rangeability`, `subcooling` stay domain words with glossary lines | renaming trade quantities would lose the practising engineer; the newcomer reads the gloss once |
| F-D27 | `g(..)` is the sourced conductance edge | short; the unit `[W/K]` at the call disambiguates; `conductance(..)` is noise in every chain |
| F-D28 | a fluorite `system` is not revisioned; cuprite boards are imported by revision | a loop is rebuilt; a board is manufactured |
| F-D29 | one proof name, `thermal_intent`, for every fluorite-proved row (cuprite and hematite) | the row id disambiguates; fewer kernel cases |
| F-D30 | hematite `part_temp` rows are `Obligation@1` with a two-sided `bounds.limit`; codes `H52401 part_temp_refuted`, `H52402 part_temp_unproved` | parity with the cuprite exchange; a bracket can also be too cold for its material |
| F-D31 | `speed_sync` is a fluorite-owned `Obligation@1` proved by quartzite; codes `F50607 speed_sync_refuted` (emitter quartzite), `F50608 speed_sync_unproved` (kernel) | the share fact is fluorite's; CANON K3 code-owner rule |
| F-D32 | `thermal_result`, `surge_cases`, `pressure_envelope`, `dynamics`, `instruments` are v carries with `computed_from`; `thermal_result` is views-only for hematite | CANON K36 applies to every v carry; hematite never proves from a fluorite temperature |
| F-D33 | fluorite exports `Dynamics@1` per pump at `fluorite:<system>.<pump>.dynamics#fit=<n>` | the CANON K4 row `hematite, fluorite -> cuprite: dynamics` needs a defined producer side; cuprite composes by name |
| F-D34 | `F51101 thermal_assumption_exceeded` is retired in favour of `C53904 thermal_intent_refuted`; the slug of `F51102 limit_restated` replaces `heat_budget_collision`; `F520xx` slugs say `demand` | one code per finding; slugs follow the renames |
| F-D35 | new codes `F10001 construct_outside_tier`, `F50502 shaft_port_unbound`, `F50607 speed_sync_refuted`, `F50608 speed_sync_unproved`, `F51405 sink_path_unguaranteed`, `F51406 conductance_not_lower`, `F52007 demand_axis_mismatch`, `F52008 obligation_unnamed`, `F52301 dynamics_inputs_missing`, `H52401 part_temp_refuted`, `H52402 part_temp_unproved` | each names a check this specification adds; numbers are family maximum plus one |
| F-D36 | `F51406 conductance_not_lower` and `F52008 obligation_unnamed` are reports | the kernel absence code is the refusal; one finding, one code |
| F-D37 | ISO 9906 grade bands are package rows with sources; applying a grade over the whole curve is a stated hypothesis of the `std.pumps.band` row | a grade is defined at guarantee points; the hypothesis is visible and sourced |
| F-D38 | CoolProp is pinned by version in the medium and by the `feldspar-media` `[engines]` line in the lock (repro_tol from the producer response); the envelope is widened by `repro_tol` | cross-platform drift is unknown, so it is a declared tolerance |
| F-D39 | property envelopes are `model_derived` | formulation and implementation are trusted inputs, not verified |
| F-D40 | CFD is `twin` evidence (`cfd_result`, summary only, mass and energy residual check), never a claim source | a residual check is solver consistency, not validation |
| F-D41 | `electrothermal_op` is v0.5 | no v0 example needs it; `temp_assumed` breaks the loop by intent |
| F-D42 | a time-averaged `cool` over a mission profile is later | it needs quartzite residency carries; `holds_for` bursts cover v0 |
| F-D43 | `lithos view inspect` is a note in v0 and a release gate in v0.5 (`F52101 demand_uninspectable`) | gauge calibration rows arrive with hematite's inspection plan |
| F-D44 | `holds_for_unenforced(<state>)` is a ledger note | leaving the state in time is firmware or procedure; no v0 obligation binds it; visible, not refused |
| F-D45 | 8.0 is the smallest system (authored limit, no imports); 8.2 the smallest import-driven thermal system; 8.5 the smallest loop | a newcomer starts without fluid or imports; each next example adds one layer |
| F-D46 | a hematite assembly built on one board revision with `temp_assumed` read at another is legal and unchecked | revisions are the board's; a mechanical rebuild is hematite's decision |
| F-D47 | the hydraulic through-variable is volumetric flow under a stated incompressible hypothesis; a gas medium is refused in v0 | the hypothesis holds for liquids; v0.5 carries mass flow for gases |
| F-D48 | fluorite crates are MIT; GPL test oracles run as separate artifacts across a process boundary; CoolProp may be linked by the producer, never by a compiler | the family licence rule |
| F-D49 | `bounds.heat` is required on every `temp_assumed` row from cuprite v0 | a row without heat is unprovable; cuprite places the rows in v0 (`C53906 thermal_row_inputs_missing` on its side) |
| F-D50 | the phase-kind lattice is complete in v0; two-phase laws are later | refusals need the lattice now; laws need a producer that does not exist |
| F-D51 | every literal quantity carries a `source`; enum words, references, `assumed(..)`, requirement bounds, state overrides and `valid` boxes are exempt; codes `F52501 required_field_missing`, `F52502 field_unsourced` | "nothing defaulted, every number sourced" needs a check with a code; the exemptions are the things that are not measured facts |
| F-D52 | a `rule` refuted at a witness is `F52009 rule_counterexample`; a non-proof row left `unproved` prints `F52010 row_unproved` (report at `check`, error at release) | one error mode, one code (CANON K30); the release must refuse an unproved row under a fluorite code |
| F-D53 | a thermal net beyond `lower_edge_combos_max` lower records is `F51407 lower_records_exceeded` | a distinct error mode from a missing sink path |
| F-D54 | box widening is a fixed-point iteration over the full merge-hull solve, with the above-box check on the final pass | widening one edge changes the differences on others; only the fixed point is sound; it ends because each edge widens once |
| F-D55 | `radiate` has a two-sided band: lower value at the sink corner, upper value from the first pass's node upper bound | without an upper value a merge-like infinite radiation corner would widen every neighbouring box edge |
| F-D56 | a sourceless node whose edges all have zero lower conductance is enclosed by the hull of its neighbours, not refused | a passive node sits between its neighbours at every positive conductance; refusing it would reject every widened internal air node |
| F-D57 | interior nodes of a hematite path take the hull of the path's end nodes; a node stands for a part by being an interior node listing it or an end node whose `from`/`to` datum is on it | no source lies inside a path; the datum ownership is published (CANON K44), so no extra syntax is needed |
| F-D58 | a `bound: .upper` record makes unproved only the rows whose nodes have a non-zero sensitivity to it | rows whose temperature cannot depend on the edge are proved soundly; the `.sens` partials already exist |
| F-D59 | `F52004 heat_unrejected` means only "no rejecting element reaching the sink"; a weak rejector shows as refuted or unproved limits or `R25901 temperature_not_covered` | one error mode per code; the limit that fails is the useful finding |
| F-D60 | v0 refutes no `hold` lower limit: a `limit.lo` above the node's lower enclosure reads `unproved: bound` (N14-L156) | an unproved row still refuses release |
| F-D61 | `boundary.life` is optional; required only by `drift(..) over boundary.life` | a thermal-only system with constant coefficients has one life corner |
| F-D62 | default direction words: `.zero_flow_ok` for `Pump`, `Mixer`, `CheckValve`; `.either` for the rest; `.forward` admits `q > 0` only | a stopped pump passes zero flow and must not pass reverse flow; narrowing is the author's statement |
| F-D63 | the grammar admits a bound after a `cool`/`hold` row only to refuse it with `F51102 limit_restated` | a fix-it that names the cuprite row beats a parse error |
| F-D64 | a source attached through `<part>.theta_jp` attaches at `<node>.<part>.junction`; any other edge-first attachment at `<edge>.in` | the junction node must exist for `bounds.ref: .junction` rows; the name is derivable |
| F-D65 | `controlled_by quartzite:<program> in_modes [..]` lists quartzite mode names copied verbatim into the `speed_sync` row | the row text needs modes; fluorite never resolves a quartzite mode, quartzite does |
| F-D66 | a thermal net without `refines` serves the demands of the flownets it shares a node with | a plate path and a reject path belong to the loop's demand without repeating it |
| F-D67 | `thermal_result`, `pressure_envelope` and `surge_cases` are exported by every system without a declaration | hematite reads them as load cases; requiring a declaration would let a system silently omit them |
| F-D68 | a `choked` rule needs explicit `fl`, `xt` on the valve; a valve opening per state comes from `positions` or a state override | the IEC inputs are facts with sources; a state with no opening has no operating point |
| F-D69 | an authored edge's subject segment is `<from>__<to>` (`__2` for a second parallel edge) | fits need a stable edge subject without new syntax |
| F-D70 | a `Dynamics@1` export is declared `carry <pump>.dynamics: Dynamics role value = pump_dynamics(<flownet>.<pump>);` | the carry name equals the CANON K60 subject segment |
| F-D71 | the parallel-list operating point is requested by the compiler with no source syntax, under the subject `fluorite:<system>.<flownet>.network_op` | the request is fully determined by the flownet; a source line would only restate it |
| F-D72 | a `Tank` may state the `medium` it holds; a fit is pinned by an element field or edge argument `fit_gen: <n>`; a JEDEC `theta_ja` edge is a `std.jedec.theta_ja(..)` row read | each check needs a spelling the compiler can see; these are the smallest ones |
| F-D73 | `F52006 hold_reference_mismatch` fires when a `cool` row names the pad node `<node>.<part>` of a junction-referenced row | `hold` rows are hematite rows with no reference kind; the pad-for-junction mistake lives on `cool` |
| F-D74 | a row's grade is the lithos grade function over its leaves; 2.10 classes every fluorite field; an inline authored fact makes its readers `assumed` (N14-F1; supersedes the "Grades" sentence of 3.3 and the "zero waivers" criterion of 9) | a `source` string must not turn a typed number into `proved`; a fit must grade above the literal it replaces |
| F-D75 | an authored `hold: <bound> at <nodes>` row is legal where no imported part is attached at a named node and no named node stands (3.5) for a part with an imported `part_temp` row (N14-F2; narrows F-D63) | the smallest system needs a limit; `F51102 limit_restated` still keeps every imported limit in one place |
| F-D76 | the nodes carrying sources of one board are joined by direct edges or a net statement `assumed(thermally_isolated, nodes: [..], ..)` waives the listed pairs (each statement counted once); the board is the `cuprite:<board>@<rev>` subject, whatever alias imports it; `F51408 coupling_undeclared` (N14-F5, N14-F22) | the one omitted edge that is not conservative is refused; decidable from the subject; a waiver says which pairs it covers |
| F-D77 | more than one part attached at one node is the authored hypothesis `lumped(<node>)`; `cool` may omit `at` and read each part where it is attached (N14-F5) | isothermal parts are an assumption; the exact form needs no new syntax |
| F-D78 | `holds_for` and an event's `within` are authored facts; the quartzite-proved `state_exit` obligation is v0.5 (N14-F8; narrows F-D44) | the unowned hypothesis no longer prints `proved`; the owner arrives with quartzite dwell proofs |
| F-D79 | `boundary.sinks` gives named liquid sink temperatures in v0; a loop that can run below ambient declares `heat_gain` per pipe; pressure and flow boundaries are v0.5 (N14-F9) | facility-water and chiller-fed loops are the common industrial case; sub-ambient gain must be counted |
| F-D80 | `radiate` takes `view:` and needs `boundary.absorbed_flux`; no second radiant sink (N14-F6; amends F-D7) | sun and hot neighbours are a heat source at the wall; a zero is written with its source |
| F-D81 | a rejecting `Exchanger` whose `ua` edge ends at a sink declares `sink_capacity`; `G_rej = (1 - exp(-UA * s)) / s`, `s = 1/C + 1/sink_capacity` (N14-F7) | the parallel-flow form is the least effectiveness, sound for every arrangement |
| F-D82 | `ua` is a record `{ rated, valid: { flow } }`; the exchanger `dp` lower hull is `rated.lo * min(q/at, (q/at)^2)` (N14-F7) | a UA figure holds over a flow range; the old lower hull was unsound above the rated flow |
| F-D83 | `table("<file>", slope: { .. } source "..")` media are admitted, graded as authored facts (N14-F10) | vendor coolants need an accept path; the slope bound makes the hull sound |
| F-D84 | the inline operating point checks that the pump band falls; a pump not in `std.pumps` is a workspace package row; `#fit=1` of `dynamics` is the pre-fit export (N14-F11) | a drooping curve has two roots; a package row declares its origin; a board composes its load before a bench exists |
| F-D85 | registered correlations carry `scatter`; without it their readers grade `estimated` (N14-F12) | the error of the law is priced or the grade says it is not |
| F-D86 | valve pressure drop carries `rho / rho_ref`; the closure law reads `cv.hi`, `within.lo` and `sqrt(rho_ref / rho.lo)` (N14-F13) | coefficients are defined on reference water; the bound lives near the seat |
| F-D87 | `F50604 event_from_two_phase` is a report: a downsurge bound at vapour pressure leaves `surge` `unproved: bound` (N14-F14; narrows the F-D16 consequence) | a loose bound is a failed proof, not a build refusal; an event cannot start two-phase past `F50303 phase_kind_mismatch` |
| F-D88 | implicit rule `vent_positive(<pipe>)`: a vent is at or above `p_ref` in every state (N14-F15) | a vent under suction draws air |
| F-D89 | trace discretisation is judged against the request's `grid_tol`, not `repro_tol` (N14-F16) | platform drift and grid error are different numbers |
| F-D90 | a fit outside its box is the kernel code `R26326 fit_escapes_envelope` (the fluorite code is retired; CODES.md keeps the row); `measures` takes `.flow`, `.pressure`, `.temp`; nodes are declared (`R20201 name_unresolved`); the medium box keys `temp` (N14-F3, N14-F17) | one code per error mode; the grammar accepts its own examples |
| F-D91 | fluorite registers no `hard_limit` field in v0; rating, NPSH, subcooling, surge and temperature rows are `wc`-only by grammar and admitted by the admit rule; rated element rows and guaranteed `std.media` bounds are v0.5 (N14-F18, CUT-FL-5) | an inline `rating` is a claim bound, not a record field, and every v0 liquid row reads the `estimated` envelope |
| F-D92 | a boxed edge that is a cut edge is bounded by `max(box.lo, Q.hi / band.lo)` and not widened (N14-F19) | all the heat of the cut-off set crosses it; parallel films below their boxes stay `F51405 sink_path_unguaranteed` |
| F-D93 | no fluorite-specific admit key: a traced surge row grades by the grade function and is admitted by `[policy] min_grade` (N14-F20) | one admit rule (lithos 4.6) |
| F-D94 | one `speed_sync` row per parallel list, id `fluorite:<system>.speed_sync.<flownet>.<pump>` (first pump); quartzite proves equality in the listed modes and no drive from any other mode (N14-F21; narrows F-D65) | one id per row (CANON K1); fluorite takes the speeds equal in every state |
| F-D95 | `assumed(thermally_isolated, nodes: [..], ..)` waives exactly the pairs of its listed nodes (a waived pair joins the coupling graph as an edge, N14-F30); the coupling rule is keyed by the `cuprite:<board>@<rev>` subject (N14-F22; amends F-D76) | a waiver says what it covers; two aliases of one board are one board |
| F-D96 | `heat_gain` is a key of every element kind, required on every element of a loop that can run below `temp_amb` (N14-F23) | tanks, pumps, meters, valves and casings gain heat as pipes do |
| F-D97 | a valve declaring `fd`, `fl`, `size` gets the IEC 60534-2-1 Reynolds check; one without them grades its readers `assumed` (cause `turbulent(<valve>)`) (N14-F24) | the turbulent-flow hypothesis is checked where the data exists and visible where it does not |
| F-D98 | a demand with a `cool` or `hold` row, or refined by a flownet, needs a `sink:` row (`F52501 required_field_missing`) (N14-F25) | the outcome of a missing sink is defined |
| F-D99 | inline rows are named `<demand>.<keyword>[__n]`, rule rows `<flownet>.<name>` (N14-F26) | rows a keyword repeats need distinct names in `lithos why` and the release report |
| F-D100 | an escape bounded only by a hull or an RC bound is `unproved: bound(<row>)`, never refuted (N14-F27) | a refutation needs a witness (3.1) |
| F-D101 | `table(..)` slope widening uses `max(abs(slope.lo), abs(slope.hi))`; `use` without `as` binds the last segment; `radiate` ends at `boundary.temp_amb` (N14-F28) | soundness for signed slopes; the examples' import form; one radiation sink |
| F-D102 | box widening reads the differences of the `heat.hi` pass (monotone edges); a witness uses only ends of written bands; a cut edge's difference is at least 0 (N14-F29) | a zero-start heat band would widen every edge; a widened zero is not attained |
| F-D103 | a waived pair counts as an edge for the coupling connectivity test; a `thermally_isolated` waiver without `nodes:` waives nothing (N14-F30) | one test for one rule; a waiver with no node list has one meaning |
| F-D104 | `Re_v` uses the IEC 60534-2-1 Table 1 column of the coefficient's kind (`n2_cv` 2.14e-3); `Q` in m^3/h (N14-F31) | the Kv N2 beside Cv constants overstates `Re_v` |
| F-D105 | `cv_required` is `Cv(x_state).hi` over the flowing states (N14-F32) | the coefficient that passes the solved flow at the solved drop; no dependency blow-up |
| F-D106 | the RC bound's `q.hi` includes the loop's `heat_gain.hi`; an exchanger's gain enters at its wall; a sub-ambient loop prints `condensation_unchecked(<flownet>)` (N14-F33) | kept whole and conservative; the dew point is visible though unchecked |
| F-D107 | `surge_cases` and `pressure_envelope` entries carry their grade across the product boundary (N14-F34), as the `leaf_grades` every inline-derived carry records, with no `grade` field of their own (amended by N14-F40, F-D112) | the grade survives the product boundary through the one mechanism the kernel reader counts |
| F-D108 | a conformance fixture `temp_assumed_*` row without `board_heat` loads the sum of the case's rows (N14-F35) | 35 fixtures stay loadable without a carry default |
| F-D109 | sink edges are taken at their lower value only in a net whose sinks share one band; a net of two sink bands takes them over the whole band; a `radiate` edge at a node below `temp_amb` is `F50401 correlation_out_of_range` (N14-F37) | a sink warmer than a node heats it; the end choice assumed one sink temperature |
| F-D110 | a cold net (it ends at a sink that can lie below the air and holds a node of its own) declares `heat_gain` in a `node` record, the sum kept whole at the node a row reads; an interior path node adds `gain.hi / (4 * g.lo)` (N14-F37) | the air heats a cold node; one sourced bound is sound wherever the heat enters, as for the elements of a cold loop |
| F-D111 | example 8.1 places the board's remainder by `ta.rest -> plate.wall;` (N14-F38, N14-L49) | 8.1 obeys the board-heat rule of 3.4 and the tour is a subset of it |
| F-D112 | waivers count per distinct `.assumed` row that supplies a leaf, per system, against the workspace `[policy] waivers`; a `Meter` `kind` word is `scope`; the Colebrook row is a `std.fittings` `correlations` row; pressure exports carry `leaf_grades` and no `grade` field, and an unproved bound exports the entry `{ marker: unbounded }` with no pressure and no `leaf_grades` (N14-F39, N14-F40 as amended by N14-F44) | a waiver belongs to a leaf; one grade mechanism |
| F-D113 | `proved(bound)` is printed by an inline row that compares a value read from a single-cycle operating-point enclosure, a surge law or an RC bound; a `Proof@1` outcome is `proved` (N14-F41) | the word is derivable from the closing step; agrees with 3.2, CANON K67 and lithos 1.3 |
| F-D114 | the affinity laws are the authored hypothesis `affinity(<pump>)`: a row over a speed axis grades `assumed` (N14-F42) | a cube law nobody measured cannot print bare `proved` |
| F-D115 | the RC wall-side and running-pump bounds take the entered element's and the pump's `heat_gain.hi`; note words are a closed list; `F50607 speed_sync_refuted` has one template per reason (N14-F43) | kept whole; one reading each |
| F-D116 | a `trace` sets `marker: simulated` only on a `surge_cases` element and event whose law bound is not proved; no hematite strength row over a `simulated` entry releases; a law bound is proved per event, so a fall bound that reaches vapour pressure at one element leaves every element of both columns of that event unproved (N14-L94, N14-L98, N14-L103) | a trace replaces no entry the law proved; a column in separation sends its rejoin wave through the event's element, so the law bounds neither column; a traced load is not a proof of a wall |
| F-D117 | 5.1 is a delta over the shared grammar with one restriction table; the local copies of `use`, `source`, `carry` and the value forms are deleted (N14-F63) | the copies had drifted from lithos 3 by staleness; a restriction is now a table row with its rule |
| F-D118 | the flownet limit row is the family `require <name>: <claim>;`; the head `rule` is retired; `F52009 rule_counterexample` keeps number and slug (N14-F64; amends F-D52) | one claim head in the family; position in the `flownet` carries what the keyword said |
| F-D119 | the net waiver is the statement `assume(thermally_isolated, nodes: [..], ..);`; `assumed(..)` is a suffix only (N14-F65; amends F-D76, F-D95, F-D103 in spelling) | lithos 3.6: `assume` is the statement, `assumed` the suffix |
| F-D120 | a `source` after the `}` of a record or element covers the fields that have none; an element body may open with `..<element>` of the same kind (N14-F66) | 8.1 wrote one datasheet string three times per element and two elements twice; 47 `source` clauses become 26 |
| F-D121 | a state binds its board mode with `case: <alias>.<mode>`; the `cases` clause and the `<alias>: <mode>` key are retired (N14-F67; replaces F-D18) | one binding word in the family; one place per state, so two sources can no longer disagree; every map `cases` could write is one key per state (2.7 checked) |
| F-D122 | a file may open with `policy { waivers, min_grade, affinity_ratio }`; it tightens and never loosens the workspace `[policy]` (N14-F68) | the count is visible beside the system it bounds; a speed-axis file is self-contained |
| F-D123 | `Meter` `measures:` is written only where the `kind` row admits more than one quantity; `accuracy:` is the family key (N14-F69) | the kind word already fixes what a pressure gauge reads; one uncertainty key in hematite and fluorite |
| F-D124 | `r(<band [K/W]> ..)` is the `g` edge written as a resistance, inverted by the kernel with outward rounding; a unit swap is `R25301 kind_mismatch` with the fix-it (N14-F70) | datasheets print K/W; the hand reciprocal with its two rounding directions was the first error a newcomer met |
| F-D125 | cuprite's part-temperature row is `part_temp`, as hematite's; proof ids use the keyword `part_temp` and the owner prefix on a collision (N14-F72; amends F-D25) | one keyword for one fact in two owners (r3 plan R2); `assumed` leaves the keyword |
| F-D126 | a `g` or `r` edge may take `valid: { airflow: boundary.<axis> }` (N14-F73) | a heatsink datasheet gives resistance against air speed; section 9 already named the hypothesis on `g` |
| F-D127 | 8.2 stays as the refuted negative case and 8.2b, the same system with a fan-speed axis, is the example that closes every row; 8.0b is the standalone liquid loop with its workspace files (N14-F74, N14-M236) | the ship criterion needs a closing example; a refuted one teaches the area check |
| F-D128 | no `delta(..)` and no glued difference unit: a difference literal is plain and takes its kind from the slot or the other operand (owner correction to N14-F71; lithos 3.4) | one spelling of a quantity; the poll misread the marker |

## 13. Residual risk register
| # | Risk | Severity if realised | Owner | Watch |
|---|---|---|---|---|
| R1 | interval linear solve enclosures too wide on nets with 20+ nodes and many two-sided bands | S2 (refusals a point solve would pass) | regolith / fluorite-thermal | the parity tightness bound (10); mitigation: author splits, hematite two-sided records |
| R2 | a parallel-list operating point is the producer's local point, its uniqueness unproved in v0 (3.2) | S2 | feldspar / fluorite-hydraulic | the v0.5 Krawczyk certificate |
| R3 | CoolProp drift larger than the declared `repro_tol` | S1 (stale envelopes admitted) | producer | parity suite per CoolProp release |
| R4 | the valve-closure surge law is too loose for most real closures, pushing them to `trace` (grade `estimated`) | S2 | fluorite-surge | ratio of `proved(bound)` to `unproved: bound` on the corpus; v0.5 second-window refinement |
| R5 | the chain-only `holds_for` rule rejects common junction nets | S2 | fluorite-thermal | v0.5 matrix-exponential enclosure |
| R6 | hematite publishes `bound: .upper` for most paths (spreading), so few `cool` rows are provable without `identify` | S1 for adoption | hematite / fluorite | hematite spreading term; `F51406 conductance_not_lower` counts |
| R7 | the widening fixed point is pessimistic around merge corners (8.2 `coast` loses the heatsink edge's lower bound) | S2 | fluorite-thermal | `below_box` counts per corpus net; two-sided hematite records remove merge corners |
| R8 | `below_box` widening surprises users (silent margin loss) | S3 | fluorite-views | the note prints on every run and `lithos why` names it |
| R9 | the affinity-law hypothesis over a speed axis at low speed ratios | S2 | `std.pumps` rows | `policy.fluorite.affinity_ratio` with source |
| R10 | placeholder source strings ("tbd") pass `F52502 field_unsourced` | S2 (process) | lithos CLI | a lint on placeholder words in `source` strings; review of package rows (`R25903 row_without_source`) |
| R11 | migration from incumbent loop and thermal tools is manual (no importer, no FMU export) | S1 for adoption | lithos CLI | an importer for one incumbent format (v0.5 cut row) |
| R12 | nearly every v0 row grades `assumed` because film, exchanger and valve numbers are typed inline; teams may stop reading the grade | S2 | `std` packages / fluorite | share of rows above `assumed` on the corpus; growth of `.vendor` rows with guaranteed limits and of fits |
| R13 | the coupling rule is met by a waiver more often than by an edge (hematite publishes no lateral board path) | S2 | hematite / fluorite | `thermally_isolated` count per corpus net; a hematite board-spreading record |
| R14 | every row that reads a medium property is capped at `estimated` by the envelope, and pressure-boundary rows are admitted at `[policy] min_grade` (no `hard_limit` field in v0); the pressures fluorite exports to hematite carry their leaf grades (6.1, lithos 4.8), which a hematite load case that reads them counts as leaves of the carry (hematite 2.4); a hematite strength row over a `simulated` entry does not release (lithos 2.4.3, decision N14-L94) | S2 | regolith / feldspar / `std.media` | CUT-FL-5 (rated element rows, guaranteed `bounds` rows); share of liquid rows above `estimated` on the corpus |
| R15 | the `heat_gain` of a cold net or loop is an authored bound nobody measures in v0, and the latent heat of condensation is outside it unless its source says so | S2 (a sub-ambient hold signed on an optimistic insulation figure) | fluorite-thermal / author | `condensation_unchecked` counts per corpus net; v0.5 psychrometrics; a `bench(loop_article)` fit of the gain |
| R16 | the fan of 8.2b is a sourced `airflow` axis that nothing in v0 computes or monitors; with the fan stopped the design is the refuted 8.2 | S2 | fluorite / quartzite | the v0.5 gas flownet; a tach or stall obligation on the axis for quartzite to prove |

---

## Appendix A. Rejected alternatives (one line each)
- `duty` as the specification noun: collides with PWM duty.
- `remove:` as the heat row: reads as delete.
- `column:` for surge length and area: reads as a table column.
- `Hx`, `Hx2`: cannot be guessed from the word.
- `t_amb`, `t_assumed`: the `t_` prefix means time.
- pump `demand:` for an unsized pump: collides with the specification noun.
- `.stagnant_ok`: does not say what it admits.
- `conductance(..)` as the edge call: noise in every chain.
- `reject:` or `ambient:` instead of `sink:`: reads as refuse; wrong for a secondary loop.
- series-only thermal nets in v0: refuse the realistic enclosure.
- a producer for every operating point: the single cycle has a monotone residual and needs none.
- an inline nonlinear solver for parallel networks: no total, sound algorithm.
- a defaulted sea-level `p_ref`: the silent-default bug class.
- CFD as a claim source: residual checks are consistency, not validation.
- inline `holds_for` on junction nets in v0: no verified matrix-exponential enclosure.
- a time-averaged `cool` in v0: needs quartzite residency carries.
- a separate code (the retired `F51101 thermal_assumption_exceeded`) beside `C53904 thermal_intent_refuted`: two codes for one finding.
- a `thermal_load` value carry from cuprite: forms an electro-thermal carry cycle.
- a `shaft_power` export to cuprite: the limit is cuprite's intent, proved by fluorite.
- equations-first authoring: no total proof procedure.
- automatic vents and balancing: hide design decisions.
- `temp(<part>) in <band>` as the `part_temp` text: `within` has one family meaning (CANON K45).
- a fluorite-owned `Conductances@1` schema: the producer owns the schema (CANON K44).
- separate proof names per row kind: the row id already disambiguates.
- revisioned fluorite systems: a loop is rebuilt, not manufactured.
- a one-pass box widening: unsound when widening one edge moves another's difference.
- refusing sourceless nodes with no guaranteed path: rejects every widened internal air node.
- `F52004 heat_unrejected` for a weak rejector: two error modes under one code.
- free-form edge names (`@name` inside an edge call): needs syntax for one use; `<from>__<to>` is derivable.

## Appendix B. Glossary
- `demand`: what the system must do; a `flownet` or `thermal` net `refines` it.
- `cool`: keep these parts at or under the limit of their cuprite `part_temp` rows, the temperature cuprite computed their dissipation at.
- `hold`: keep these nodes inside a temperature bound: an authored `<= <limit>` or band (no import, 8.0), or the band of an imported hematite `part_temp` row.
- `sink`: the temperature the heat ends up at (outside air, a secondary loop); not a heatsink part.
- `flownet`: a closed hydraulic chain from a `Tank` back to itself.
- `Tank`: the datum element: elevation zero and the pressure reference.
- `Exchanger`: a heat exchanger with one fluid side and a wall; `Exchanger2`: one with two fluid sides (hot and cold).
- `passage`: the wetted length and flow area of an element, used by the surge laws.
- `sizing`: a pump with no part yet, stated by the head and flow it must deliver.
- `rise`: the elevation change across an element, inlet to outlet.
- `ua` (UA): how many watts an exchanger passes per kelvin between its two sides: the overall heat-transfer coefficient U times the area A, in `[W/K]`, taken from the datasheet with the flow range it holds over; fouling lowers it. A radiator rated "100 W at 10 K water-to-air" has a `ua` near 10 W/K.
- `fouling`: the thermal resistance deposits add to a heat-transfer surface, in `[m^2*K/W]`; it grows over service life.
- `cv`, `kv`: valve flow coefficients (US gallons per minute at 1 psi; cubic metres per hour at 1 bar); different kinds, converted only by `.to(Kv)`.
- `fl`, `xt`: valve pressure-recovery and pressure-differential-ratio factors (IEC 60534) used for the choked-flow flag.
- `bound(<row>)`: the reason word of a row whose enclosure passes its limit only as a bound (a hull, an RC bound, a widened edge at 0, a merge corner, a `network_op` value or a crossing only with a `heat_gain` counted), never at a witness (3.1), or below a lower limit, which v0 never refutes (3.5).
- `fd`, `size`: the IEC 60534-2-1 valve style modifier and the nominal valve size (mm); with `fl` they give the valve Reynolds number `Re_v` (3.2); a valve without them prints the note `valve_re_unchecked(<valve>)` (`re`: Reynolds number).
- `characteristic`: how a valve's flow coefficient varies with opening (`.linear`, `.equal_percentage`).
- `rangeability`: the ratio of a valve's largest to smallest controllable flow coefficient.
- `choked`: flow that no longer rises when the downstream pressure falls (cavitating or flashing liquid).
- `npsh_a`, `npsh_r` (NPSH): net positive suction head, the pressure at the pump inlet above the liquid's boiling pressure, written as a height of liquid. `npsh_a` is what the loop provides (tank level and air pressure, less suction losses and vapour pressure); `npsh_r` is what the pump row asks for; a positive margin keeps the pump from cavitating (8.0b: 9.62 m against 0.8 m).
- `subcooling`: how far a node's temperature sits below boiling at its pressure.
- `.iso9906_2b`: a pump acceptance grade (ISO 9906) whose tolerances the `std.pumps` row turns into a band.
- affinity laws: pump flow in proportion to speed, head to its square, power to its cube.
- Colebrook: the turbulent friction-factor equation for pipes; solved here by interval bisection.
- epsilon-NTU: the exchanger effectiveness method (effectiveness from the number of transfer units).
- IAPWS-95, IF97: the reference and industrial formulations of water properties.
- `g(..)`, `r(..)`: one sourced thermal edge, written as a conductance in `[W/K]` or as a resistance in `[K/W]` (the datasheet form); `r(2[K/W])` is `g(0.5[W/K])`.
- `require` (in a `flownet`): a named limit of the implementation (`require fast: velocity(supply) <= 2.5[m/s];`); the family `require`, scoped to the net.
- `case:` (state key): the mode of an imported board this state runs, `case: ta.run`.
- `policy { .. }`: the file's ceilings: counted waivers, minimum grade, the affinity band.
- `convect`, `radiate`: a film edge (h times area) and a radiation edge (linearised, conservative).
- `theta_jp`: a part's junction-to-pad thermal conductance.
- `holds_for`: how long a no-flow state is tolerated; the bound holds that long and no longer.
- `below_box`: the note printed when a coefficient band is widened to zero, or a cut edge is bounded by `max(box.lo, Q.hi / band.lo)` instead (3.3), because the temperature difference fell below its validity box.
- `proved(bound)`: proved as an enclosure, not the true extremum.
- `trace`: a simulated transient from an external producer; evidence, never a proof.
- Joukowsky: the pressure step `rho * a * dv` of a sudden flow change; Michaud: `2 * rho * L * dv / t` for a slower one; the window law bounds both.
- surge: a pressure transient after a fast change of flow (water hammer).
- `dp`: pressure difference.
- `sinks`: further sink temperatures in `boundary` (facility water, a chiller outlet); `temp_amb` stays the air around the system.
- `sink_capacity`: the capacity rate (mass flow times specific heat, `[W/K]`) of the stream a rejecting exchanger gives its heat to; a small one limits the rejection whatever the `ua`.
- `heat_gain`: heat any element (pipe, tank, pump, valve, meter, exchanger) takes from warmer surroundings, in W; required on every element of a loop that can run below ambient (3.7), and, for all its nodes together, in a `node` record of a cold thermal net (3.3).
- cold net: a thermal net that ends at a sink that can be colder than the air around the system and has a node of its own; the air heats its nodes, so it declares `heat_gain` (3.3).
- `condensation_unchecked`: the note on a loop or cold net that can run colder than the air around it; water may condense on its cold surfaces and v0 does not check it (3.7).
- `state_exit_unmodelled`, `pump_wear_unmodelled`, `valve_re_unchecked`, `holds_for_unenforced`, `well_mixed_unverified`: notes naming something the model leaves out (an event leaving a `holds_for` state, 2.7; pump wear over life, 4.2; the valve Reynolds check, 3.2; that the system really leaves a state in time, 3.6); a note never changes an outcome.
- `cv_required`: the largest coefficient a valve uses at its stated openings over the flowing states (3.2); an opening-margin check, not a sizing calculation: an undersized valve shows on the `flow` row.
- `affinity(<pump>)`: the hypothesis that a pump band rated at one speed scales over a speed axis by the affinity laws; rows that read it grade `assumed` (2.7, 2.10).
- `view`: the fraction of a surface's radiation that reaches surroundings at `temp_amb` (the view factor), 0 to 1.
- `absorbed_flux`: radiation a surface absorbs from sun or a hotter neighbour, per unit area; a heat source at the radiating node.
- `lumped(<node>)`: the hypothesis that several parts attached at one node share one temperature; rows reading the node grade `assumed`.
- `rest_at(<node>)`: the hypothesis that a board's unlisted heat (`<alias>.rest`) enters the net at a node none of its parts is attached at; rows of the alias grade `assumed` (2.4).
- `thermally_isolated`: the waiver slug of the net statement `assume(thermally_isolated, nodes: [..], ..);`, stating that no heat passes between the listed source nodes of one board (2.4).
- cut edge: an edge whose removal leaves nodes that carry heat with no path to a sink; all their heat crosses it (3.3).
- `slope`: the largest change of a tabulated property per kelvin, of either sign; what makes a `table(..)` medium usable.
- `grade=assumed [authored]` after `proved` (lithos 4.6, Print form): the claim holds for the numbers written, and some of those numbers were typed by the author rather than guaranteed, fitted or measured (2.10).
- `head`: pressure written as the height of liquid column it supports, in metres; shutoff head is a pump's head at zero flow.
- datum: the point heights and gauge pressures are measured from; the `Tank` outlet.
- lumped: one temperature per node; no gradient inside a part.
- film coefficient (`h`): heat passed between a surface and the fluid touching it, per area and per degree, `[W/(m^2*K)]`.
- conductance: heat flow per degree of temperature difference, `[W/K]`; the reciprocal of a datasheet thermal resistance in K/W.
- corner: one end of every input band at once; box: a set of bands taken together; hull: the smallest band covering several bands.
- `bound: .lower`: the true conductance is at least the band's low end and may be larger; merge hull: the check that covers 'larger' by also trying the two nodes joined.
- operating point: the flow and head at which the pump curve meets the loop's resistance.
- RC bound: the temperature a lump can reach in a given time if no heat leaves it.
- junction (of a part): the silicon inside a package; pad: the package's solder face. A net junction is a node where chains meet.
- `.sens`: the partial derivative of each node temperature with respect to each edge conductance, exported in `thermal_result`; `hil_debt`: how much of a row's margin is owed to bands not yet measured (4.3).
- `wc`: worst case, every band at its ends.
- `regime`: laminar or turbulent pipe flow; `.worst_case` takes the larger friction of the two.
- gauge, absolute: a gauge pressure is measured from the surrounding air (what a dial gauge shows; units `Pag`, `kPag`, `barg`), an absolute pressure from vacuum (what boiling depends on); absolute = gauge + `p_ref`. A flownet is written in one of them (`p_kind`), and mixing them is `R25302 gauge_absolute_mixed`.
