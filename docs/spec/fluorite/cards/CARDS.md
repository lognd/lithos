# fluorite cards and conformance cases (v22)

Status: current

Two parts: (1) rationale cards for the bug classes behind fluorite rules, in the card form (title; evidence with a repository issue URL or a document locator; naive design; the fluorite form that is refused with `<code> <slug>`; the correct form; why); (2) one conformance case per fluorite diagnostic code, plus `F10001 construct_outside_tier` and the hematite-owned `H52401 part_temp_refuted` that fluorite emits (CANON K3: the emitter's suite holds the case; the fluorite case of `C53904 thermal_intent_refuted` is held in the cuprite card set at `conformance/fluorite/C53904_thermal_intent_refuted/`). Licence: card text CC BY 4.0, case files MIT.

Case format (fixed fields): each case is the directory `conformance/<product>/<code>_<slug>/` with `refuse/` (a minimal workspace `lithos check` must refuse with exactly the expected diagnostic), `accept/` (the same workspace with the one fix; zero diagnostics of that code; other codes only if listed in `allow`), `expect.toml` and `card.md`. The stanza below each heading is `expect.toml` verbatim; the fenced sources are the case files verbatim (`refuse/<path>` and `accept/<path>`). A `carries` block lists the fixture carries placed under `refuse/carries/` and `accept/carries/` as one `carries.toml` with these keys (a `part_temp_*` row with no `board_heat` key is loaded with `board_heat` per `power_mode` equal to the sum, over every `part_temp_*` row of the case, of the row's `heat` band in that mode, `hi` summed and `lo` 0W: the value a board whose rows list every dissipating part publishes, CANON K61; this default belongs to the fixture loader, never to a carry, and so does a `rows` key, which makes the table one row per id it lists (`"q[0]"`), each with the table's other fields; likewise a case whose source declares a `medium` and that lists no `property_envelope_<medium>` key is loaded with the envelope `lithos derive` writes for that medium over its `valid` box, computed by the runner's pinned `feldspar-media` as for a listed key (none for a medium `F51001 table_without_bound` refuses)); obligation rows of other products (`part_temp_*`, `drive_limit_*`, `part_temp_*`), hematite `conductances_*`, producer results (`network_op_*`, `property_envelope_*`, `trace_*`), fits (`fit_*`) and the quartzite port-binding fixture enter this way (a `proofs` key holds no carry, lithos 11.11), so no case needs another product's source. Package rows named in a source come from the conformance std fixture below. `at` is `file:line:col` of the primary span, relative to `refuse/`. Each `[[refuse]]` table names one code (the case code when it has no `code` key); `lithos check` must print diagnostics of exactly the listed codes, one per table matching its `at`, its `message_contains` and its `witness` (the runner rule of lithos 11.11). A `report` code is printed by `lithos check` without a refusal; its `refuse/` workspace prints it and nothing else. A v0.5 case runs only when the workspace pins fluorite v0.5; the v0 runner checks that the same `refuse/` source gives `F10001 construct_outside_tier` (or, for `F52101 demand_uninspectable`, the v0 note). A machine reader takes every ```toml block whose first line is `# case:` as one case and the following fenced blocks titled `refuse/..` or `accept/..` as its files.

Conformance std fixture (package `std@fixture`, every row with `origin: .assumed` and `source: "conformance fixture, illustrative"`; table keys are `<package>.<row>` with the `std.` prefix dropped, except `correlations.<row>`, a row of the `correlations` table of `std.fittings`):
```toml
[pumps."fixture.droop"]
rated_speed = "2900rpm"
head_hi = "36m + 10m * (Q / 1[L/s]) - 60m * pow(Q / 1[L/s], 2)"
head_lo = "32m - 55m * pow(Q / 1[L/s], 2)"
power = "50W..=150W"
npsh_r = "1.0m..=2.5m"
grade = "iso9906_2b"
hypothesis = "grade band applied over the whole curve"
shutoff = "32m..=36m"
viscosity = "0.3mPa*s..=2.0mPa*s"
[pumps."grundfos.cm3-4"]
rated_speed = "2900rpm"
head_hi = "36m - 50m * pow(Q / 1[L/s], 2)"
head_lo = "32m - 55m * pow(Q / 1[L/s], 2)"
power = "50W..=150W"
npsh_r = "1.0m..=2.5m"
grade = "iso9906_2b"
hypothesis = "grade band applied over the whole curve"
shutoff = "32m..=36m"
viscosity = "0.3mPa*s..=2.0mPa*s"
[correlations.colebrook]
scatter = "0.90..=1.10"
[valves.constants]
rho_ref = "999kg/m^3"
n1_cv = "7.598e-7"   # m^3/s per Cv per Pa^0.5 (Q = n1_cv * Cv * sqrt(dp))
n2_cv = "2.14e-3"    # IEC 60534-2-1 Table 1 N2, Cv column (Kv column: 1.60e-3); size in mm
n4_cv = "7.6e-2"     # IEC 60534-2-1 Table 1 N4, Cv column (Kv column: 7.07e-2); Q in m^3/h, nu in m^2/s
n1_kv = "8.784e-7"   # m^3/s per Kv per Pa^0.5 (1.00e-1 m^3/h per Kv per kPa^0.5)
n2_kv = "1.60e-3"    # IEC 60534-2-1 Table 1 N2, Kv column
n4_kv = "7.07e-2"    # IEC 60534-2-1 Table 1 N4, Kv column
[fittings.air_vent]
k = "0.05..=0.15"
re = "1e4..=1e6"
[fittings.elbow90]
k = "0.3..=0.9"
re = "1e4..=1e6"
[media.water]
formulations = ["iapws95", "if97"]
[media.glycol30]
formulations = ["incomp(meg30)"]
composition = "0.29..=0.31"
[meters.pressure_gauge]   # vocabulary rows: a kind: word reads them as scope (fluorite 2.10), no leaf and no waiver
measures = "pressure"
[meters.magnetic]
measures = "flow"
[media.air]
tier = "v0.5"
[fans."ebm.w2e200"]
tier = "v0.5"
[jedec.theta_ja.to263]
kind = "theta_ja"
value = "40K/W"
```

## 1. Rationale cards

**FL-C1 -- the sea level nobody declared.** *([B] Modelica Standard Library, `Modelica.Fluid.System`: `p_ambient` defaults to 101325 Pa.)*

Naive: a gauge loop model with no reference pressure; the tool silently assumes sea level and every absolute pressure (NPSH, vapour margin, downsurge) is off by the site's altitude.
Fluorite, refused: a gauge flownet with no `boundary.p_ref` -- `F50202 gauge_reference_missing`.
Fluorite, correct: `p_ref: 101.3kPa source "site survey 2026-05"` (or `boundary from std.sites.<row>@<hash>`).
Why: environment lives in one sourced record and is never defaulted.
Case: `conformance/fluorite/F50202_gauge_reference_missing/`.

**FL-C2 -- one state point for a whole loop.** *([C] common practice of a single density and viscosity per loop in spreadsheet hydraulics; vetted against the validity rule of 2.6; no mined commit.)*

Naive: a medium described by one density at one temperature, used at every node and in every state.
Fluorite, refused: a medium whose `valid` box is a point (`valid: { temp: 20degC..=20degC, p: 101kPa..=101kPa }`): every node box leaves it -- `R25901 temperature_not_covered`.
Fluorite, correct: `valid: { temp: 5degC..=40degC, p: 20kPa..=600kPa }` and the `PropertyEnvelope@1` carry.
Why: properties are bands over the box the loop actually spans.
Case: kernel suite (`R25901 temperature_not_covered`).

**FL-C3 -- gauge added to absolute.** *([C] unit-confusion class in pressure work; no mined commit.)*

Naive: `p_ref + 6barg` treated as an absolute pressure of 6.1 bar plus 1 bar.
Fluorite, refused: mixing a gauge and an absolute pressure -- `R25302 gauge_absolute_mixed`.
Fluorite, correct: `x.absolute_from(boundary.p_ref)`.
Why: gauge and absolute pressures are different kinds.
Case: kernel suite (`R25302 gauge_absolute_mixed`).

**FL-C4 -- Cv entered as Kv.** *([B] IEC 60534-1 defines `Kv` (m^3/h at 1 bar) and `Cv` (US gpm at 1 psi), about 15 percent apart.)*

Naive: a vendor `Cv` typed into a `Kv` field.
Fluorite, refused: `kv: 8.0Cv` -- `R25301 kind_mismatch`.
Fluorite, correct: `cv: 8.0Cv`, or `x.to(Kv)`.
Why: the two coefficients are distinct kinds and convert only explicitly.
Case: kernel suite (`R25301 kind_mismatch`).

**FL-C5 -- NPSH at the nominal temperature.** *([C] pump cavitation at the hot end of the operating range; no mined commit.)*

Naive: NPSH available computed at the design-point water temperature; on a hot day the vapour pressure rises and the pump cavitates.
Fluorite, refused: cannot be spelled: `npsh_a` always reads vapour pressure at the node box's upper temperature edge; a node that can flash is `F50303 phase_kind_mismatch`.
Fluorite, correct: as 8.1 (`require npsh: npsh_a(res -> p1.in) - p1.npsh_r >= 1.0m;`).
Why: a `wc`-only limit is checked at its worst corner, never at a nominal point.
Case: `conformance/fluorite/F50303_phase_kind_mismatch/`.

**FL-C6 -- the idle state in the transition band.** *([C] friction-factor uncertainty between Re 2300 and 4000 (Moody chart, transition region); no mined commit.)*

Naive: turbulent friction everywhere; at idle the flow is laminar-to-transitional and the pressure drop is misjudged.
Fluorite, refused: a `Pipe` whose Reynolds band meets the transition band with no `regime` word -- `F50301 regime_undecided`.
Fluorite, correct: `regime: .worst_case`, or a state narrow enough to decide the regime.
Why: an unknown regime is made visible, not silently resolved.
Case: `conformance/fluorite/F50301_regime_undecided/`.

**FL-C7 -- the pump that delivers exactly its curve.** *([B] ISO 9906 acceptance grades: a pump meets its curve only within a grade tolerance.)*

Naive: `curve: 36m - 50m * pow(Q / 1[L/s], 2)`, a nominal curve.
Fluorite, refused: a nominal curve -- `F50501 pump_curve_nominal`.
Fluorite, correct: `curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b)`.
Why: every pump is a band whose width comes from its acceptance grade.
Case: `conformance/fluorite/F50501_pump_curve_nominal/`.

**FL-C8 -- the loop that only stirs its heat.** *(Design-review class: a closed loop with a heat input and no rejecting exchanger; no mined commit.)*

Naive: a cold plate, a pump and pipes, no dry cooler; the loop warms until something trips.
Fluorite, refused: a loop with a heat input and no `Exchanger { heat: out -> wall }` reaching the sink -- `F52004 heat_unrejected`.
Fluorite, correct: 8.1's `dry_cooler` with its `reject` net.
Why: a loop carries heat; it does not dispose of it.
Case: `conformance/fluorite/F52004_heat_unrejected/`.

**FL-C9 -- the air lock at the top of the run.** *([C] plumbing practice: air collects at local high points and blocks flow; no mined commit.)*

Naive: a supply pipe that rises over a beam with no vent.
Fluorite, refused: a local elevation maximum with no `air_vent` -- `F50207 high_point_unvented`.
Fluorite, correct: `fittings: [air_vent]`, or a counted `assumed(high_point_vented, ..)`.
Why: high points are derived from the declared rises, so they cannot be overlooked.
Case: `conformance/fluorite/F50207_high_point_unvented/`.

**FL-C10 -- the check valve that slammed after the pump trip.** *([B] US NRC Generic Letter 96-06 (1996): water hammer and two-phase flow in cooling-water systems after a pump trip.)*

Naive: a pump-trip transient analysed for the upsurge only; the reverse flow that follows slams the discharge check valve.
Fluorite, refused: a pump trip with no trip trace -- `F50603 event_unbounded` (report, hypothesis `no reverse flow`).
Fluorite, correct: 8.4's trip trace, which prices the seat of `cv1` from its `closure` band (3.8).
Why: no v0 law bounds the reverse flow after a trip; the gap is printed until a trace closes it.
Case: `conformance/fluorite/F50603_event_unbounded/`.

**FL-C11 -- the fast valve closure.** *([C] Joukowsky step `rho * a * dv` for a closure inside one wave round trip; Wylie and Streeter, Fluid Transients.)*

Naive: a solenoid valve closing in 10 ms on a long pipe; the downsurge reaches vapour pressure and the column separates.
Fluorite, reported: a closure whose downsurge bound reaches vapour pressure -- `F50604 event_from_two_phase` (report: a bound, not a prediction); the `surge` row reads `unproved: bound` under `F52010 row_unproved` (error under `check --release`).
Fluorite, correct: a slower closure (6 s in 8.1), or a `trace` showing the minimum stays single-phase.
Why: the window law gives a bound; a bound below vapour pressure breaks its own hypothesis.
Case: `conformance/fluorite/F50604_event_from_two_phase/`.

**FL-C12 -- the exchanger that stayed clean forever.** *([B] TEMA Standards: fouling resistances are design inputs of every shell-and-tube rating.)*

Naive: a clean UA used for end-of-life performance.
Fluorite, refused: an `Exchanger` with no `fouling` -- `F51301 fouling_missing`.
Fluorite, correct: `fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life)`, or a counted `fouling_zero` assumption.
Why: fouling is stated over life and the worst corner is proved.
Case: `conformance/fluorite/F51301_fouling_missing/`.

**FL-C13 -- theta_ja as the system path.** *([B] Texas Instruments SPRA953, Semiconductor and IC Package Thermal Metrics: theta_ja describes a JEDEC test board and is not a predictor for a system.)*

Naive: junction temperature = ambient + P * theta_ja from the datasheet.
Fluorite, refused: a `g` edge read from `std.jedec.theta_ja(..)` -- `F51201 theta_ja_unwaived`.
Fluorite, correct: the hematite heat path and a sourced film edge to ambient.
Why: the JEDEC board is not this assembly.
Case: `conformance/fluorite/F51201_theta_ja_unwaived/`.

**FL-C14 -- parallel pumps with nobody owning the split.** *([A] https://github.com/e2nIEE/pandapipes/issues/693 (2025-02-14: parallel water pumps not converging).)*

Naive: two pumps in parallel declared equal by assumption; in operation one runs faster and the other dead-heads.
Fluorite, refused: `share .equal` with neither `coupling` nor `controlled_by` -- `F50606 share_unowned`.
Fluorite, correct: `share .equal controlled_by quartzite:plant_fw in_modes [pumping]` (quartzite proves one port drives both) or `coupling .common_shaft`.
Why: an equal split is a fact only on a common shaft; otherwise someone must prove it.
Case: `conformance/fluorite/F50606_share_unowned/`.

**FL-C15 -- the sleep mode nobody analysed.** *([C] thermal analyses run at the full-power point only; no mined commit.)*

Naive: a board's `sleep` mode never mapped to a loop state; the board wakes into `run` with the pump at idle flow.
Fluorite, refused: states with no `power_mode` -- `R26101 case_space_unmapped`; a mode no state runs leaves the proof `unproved: mode_unmapped(sleep)`.
Fluorite, correct: map every mode (`states: [full: { case: ta.run }, idle: { case: ta.sleep }]`, `cool: ta at die;`).
Why: a proof covers the modes some state runs and says so.
Case: kernel suite (`R26101 case_space_unmapped`).

**FL-C16 -- the outdoor board in an indoor loop.** *(Design-review class: board ambient wider than the loop's environment; no mined commit.)*

Naive: a loop sized for 15..35 degC carrying a board specified for -20..60 degC.
Fluorite, refused: `boundary.temp_amb` narrower than the row's `bounds.ambient` -- `F51103 ambient_uncovered`.
Fluorite, correct: widen `temp_amb` where the medium admits, or own the gap with `assumed(ambient_uncovered, ..)` on `sink`.
Why: the proof must cover the environment the board was designed for.
Case: `conformance/fluorite/F51103_ambient_uncovered/`.

**FL-C17 -- the bound written twice.** *(Design-review class; no mined commit.)*

Naive: a loop pressure limit in the requirement and again as a rule with another number; or a part limit typed into the loop file beside the board's.
Fluorite, refused: a rule restating a demand row -- `F52003 demand_restated`; a part limit beside a `part_temp` row -- `F51102 limit_restated`.
Fluorite, correct: one bound, in one place.
Why: two copies of a bound drift apart.
Case: `conformance/fluorite/F52003_demand_restated/`.

**FL-C18 -- the bracket proved at its cold end.** *(Design-review class; no mined commit.)*

Naive: a bracket's temperature checked at the cold-plate face only; the lug near the die runs hotter.
Fluorite, refused: a `hold` set that omits a node standing for the part -- `F52005 hold_nodes_incomplete`.
Fluorite, correct: `hold: pt at [k_mech.die_to_plate.nodes, plate.wall];`.
Why: every node standing for the part is derived from the published path, so none can be skipped.
Case: `conformance/fluorite/F52005_hold_nodes_incomplete/`.

**FL-C19 -- the heatsink rating at the wrong rise.** *([B] heatsink datasheets state thermal resistance at one temperature rise or airflow; the condition is part of the row; no mined commit.)*

Naive: a resistance measured at 75 K rise used at 15 K rise, where natural convection is weaker.
Fluorite, refused: below its box the band widens to `0..=hi` (note `below_box`, margin lost, 8.2); above it -- `F50401 correlation_out_of_range`.
Fluorite, correct: a band re-sourced with the right `valid` box.
Why: a coefficient is only known inside the condition it was measured at.
Case: `conformance/fluorite/F50401_correlation_out_of_range/`.

**FL-C20 -- natural convection at a tiny difference.** *([C] natural-convection coefficients fall toward zero as the temperature difference falls; Incropera, Fundamentals of Heat and Mass Transfer.)*

Naive: two film coefficients in parallel from a board to the air, both read at small differences.
Fluorite, refused: after widening neither film has a positive lower value and neither alone carries all the board's heat -- `F51405 sink_path_unguaranteed`.
Fluorite, correct: a second, conductive path (standoffs to the wall) or a sourced low-difference band.
Why: zero is always a sound lower bound for a film coefficient; a lone film edge that carries all of a node set's heat is still bounded (the cut-edge rule, 3.3), but parallel films below their boxes are not.
Case: `conformance/fluorite/F51405_sink_path_unguaranteed/`.

**FL-C21 -- junction and pad swapped.** *(Design-review class; no mined commit.)*

Naive: a junction limit compared with a pad temperature.
Fluorite, refused: a junction-referenced row with no `theta_jp` edge -- `F51404 thermal_reference_mismatch`; read at an explicit pad node -- `F52006 hold_reference_mismatch`.
Fluorite, correct: `ta.u1 -> u1.theta_jp -> die` and `cool: .. at die`.
Why: the reference node is derived from the row's `ref`.
Case: `conformance/fluorite/F51404_thermal_reference_mismatch/`.

**FL-C22 -- an optimistic conductance proving a temperature limit.** *(Design-review class: a spreading path computed as a one-column path overstates its conductance; no mined commit.)*

Naive: a pad wider than the tab treated as a full-area column.
Fluorite, refused: a `bound: .upper` record on the path of a proved row -- `F51406 conductance_not_lower` (report), rows `unproved: conductance_upper`.
Fluorite, correct: a one-column path (`bound: .lower`), or `identify(contact)` on the hematite side.
Why: only a guaranteed lower conductance bounds a temperature from above.
Case: `conformance/fluorite/F51406_conductance_not_lower/`.

**FL-C23 -- the property call that failed quietly.** *([A] https://github.com/CoolProp/CoolProp/issues/3342 (2026-08-29: mixture HSU_P flash returns a wrong temperature, half the time silently).)*

Naive: a property library call whose failure returns a plausible number.
Fluorite, refused: a sub-box evaluation error surfaced from the producer's `Result` -- `F51002 property_error`.
Fluorite, correct: a narrower box, another formulation, or a fixed implementation.
Why: properties arrive as `Result`s; an error is never a number.
Case: `conformance/fluorite/F51002_property_error/`.

**FL-C24 -- the fit that moved the domain.** *(Design-review class; no mined commit.)*

Naive: a coefficient fitted on bench data taken outside the medium's validity box.
Fluorite, refused: a fit whose covered box leaves the medium `valid` box -- `R26326 fit_escapes_envelope` (one kernel code for a fit outside its box in every product, N14-F17).
Fluorite, correct: fit inside the box; refresh the envelope first if the box must grow.
Why: a fit narrows only where it was measured.
Case: `conformance/lithos/R26326_fit_escapes_envelope__fluorite/`.

**FL-C25 -- the no-flow hold that lasted too long.** *(Design-review class; no mined commit.)*

Naive: a pump trip analysed as safe for "a while".
Fluorite, refused: `holds_for: 10min` -- `R25901 temperature_not_covered`, `C53904 thermal_intent_refuted`, `H52401 part_temp_refuted` (8.4).
Fluorite, correct: a shorter hold, or a `trace`.
Why: the RC bound holds for the stated time and no longer.
Case: `conformance/fluorite/H52401_part_temp_refuted/`.

**FL-C26 -- the discretisation that changed the answer.** *([A] https://github.com/modelica/ModelicaStandardLibrary/issues/3953 (2022-02-22: wrong enthalpies calculated by DynamicPipe).)*

Naive: a transient pipe model with two nodes taken as the answer.
Fluorite, refused: a `trace` whose `2n` rerun moves an observable beyond the request's `grid_tol` -- `F50605 trace_discretisation_unconverged`.
Fluorite, correct: enough nodes that the rerun agrees (400 in 8.4).
Why: a simulation is evidence only when it is converged in its own discretisation.
Case: `conformance/fluorite/F50605_trace_discretisation_unconverged/`.

**FL-C27 -- withdrawn.** A stale proof is a tool defect (CANON K32), not a design error: the `defect` case of `R26310 proof_stale` lives in the kernel suite with fault `unrecorded_read` (lithos 11.11).

**FL-C28 -- the pump the motor cannot drive.** *(Design-review class; no mined commit.)*

Naive: a pump selected for head and flow; its shutoff power exceeds the motor drive's design limit.
Fluorite, refused: `shaft_power(p1).hi` above the `drive_limit` row -- `C53904 thermal_intent_refuted`.
Fluorite, correct: `power: dl.motor_a.port at p1` with a smaller pump, a speed axis, or a raised cuprite limit.
Why: the limit is cuprite's intent; fluorite proves it.
Case: `conformance/fluorite/C53904_thermal_intent_refuted/` (cuprite card set).

**FL-C29 -- the drive limit nobody proves.** *(Design-review class; no mined commit.)*

Naive: a motor port limit published and never checked against the pump.
Fluorite, refused: an imported `drive_limit` row no pump binds -- `F50502 shaft_port_unbound`.
Fluorite, correct: `shaft: cuprite:esc_a@r1.motor_a.port` on the pump.
Why: the binding is a declared fact.
Case: `conformance/fluorite/F50502_shaft_port_unbound/`.

**FL-C30 -- the hidden regularisation at zero flow.** *([A] https://github.com/modelica/ModelicaStandardLibrary/issues/2770 (2018-11-09: wrong mass flow rate calculation in a generic resistance model).)*

Naive: a solver smooths the flow law near zero and returns a small wrong flow through a stopped branch.
Fluorite, refused: a flow enclosure outside the element's direction word -- `F50302 flow_reversal_undeclared`.
Fluorite, correct: `direction: .zero_flow_ok`, or a `holds_for` state.
Why: no regularisation exists; zero and reverse flow are declared or refused.
Case: `conformance/fluorite/F50302_flow_reversal_undeclared/`.

**FL-C31 -- the tier leak.** *(Process class; no mined commit.)*

Naive: a fan written into a v0 workspace.
Fluorite, refused: `F10001 construct_outside_tier`.
Fluorite, correct: wait for v0.5, or model the airflow as a sourced `boundary` axis.
Why: a workspace pins its tier.
Case: `conformance/fluorite/F10001_construct_outside_tier/`.

**FL-C32 -- the expired package row.** *(Process class; no mined commit.)*

Naive: a pump row past its `expires:` date still read.
Fluorite, refused: `R25902 capability_expired`.
Fluorite, correct: refresh the row, or a counted `assumed(capability_expired, ..)`.
Why: package data carries its validity date.
Case: kernel suite (`R25902 capability_expired`).

**FL-C33 -- the unpinned dynamics read.** *(Process class; no mined commit.)*

Naive: `compose load = fluorite:loop.p1.dynamics` with no fit pin.
Fluorite, refused: `R26332 fit_unpinned` (the reader's site).
Fluorite, correct: `fluorite:loop.p1.dynamics#fit=0`.
Why: every read names the generation it used.
Case: kernel suite (`R26332 fit_unpinned`).

## 2. Conformance cases

### F10001 construct_outside_tier (fluorite)

Rule: A v0.5 construct (`Fan`, `Duct`, `Grille`, `Filter`, a gas medium) in a workspace that pins fluorite v0.

```toml
# case: conformance/fluorite/F10001_construct_outside_tier/
schema = 1
code = "F10001"
slug = "construct_outside_tier"
emitter = "fluorite"
stage = 1
[[refuse]]
at = "src/sys.flu:21:16"
message_contains = ["Fan", "v0.5", "v0"]
witness = { construct = "Fan", tier = "v0.5" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> f1: Fan { curve: derived std.fans.band("ebm.w2e200", grade: .iso5801) }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50201 flow_reference_missing (fluorite)

Rule: A standard volumetric flow needs its reference conditions.

```toml
# case: conformance/fluorite/F50201_flow_reference_missing/
schema = 1
code = "F50201"
slug = "flow_reference_missing"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:15:18"
message_contains = ["3.6[Nm^3/h]", "reference"]
witness = { value = "3.6[Nm^3/h]" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        flow: >= 3.6[Nm^3/h] at up;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        flow: >= 0.3[L/s] at up;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50202 gauge_reference_missing (fluorite)

Rule: A gauge flownet needs `boundary.p_ref`.

```toml
# case: conformance/fluorite/F50202_gauge_reference_missing/
schema = 1
code = "F50202"
slug = "gauge_reference_missing"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:17:13"
message_contains = ["loop", "gauge", "p_ref"]
witness = { flownet = "loop" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50203 datum_element_missing (fluorite)

Rule: A flownet needs a `Tank` datum.

```toml
# case: conformance/fluorite/F50203_datum_element_missing/
schema = 1
code = "F50203"
slug = "datum_element_missing"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:18:13"
message_contains = ["loop", "Tank"]
witness = { flownet = "loop" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> p1;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50204 chain_open (fluorite)

Rule: A chain closes on its `Tank`.

```toml
# case: conformance/fluorite/F50204_chain_open/
schema = 1
code = "F50204"
slug = "chain_open"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:24:12"
message_contains = ["loop", "res"]
witness = { flownet = "loop", tank = "res" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> up;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50205 elevation_not_closed (fluorite)

Rule: The `rise` values around a cycle must admit zero.

```toml
# case: conformance/fluorite/F50205_elevation_not_closed/
schema = 1
code = "F50205"
slug = "elevation_not_closed"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:23:165"
message_contains = ["loop", "0.5m"]
witness = { flownet = "loop", sum = "0.5m" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -0.5m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50206 path_ambiguous (fluorite)

Rule: A pressure difference between two points joined by two paths needs `via`.

```toml
# case: conformance/fluorite/F50206_path_ambiguous/
schema = 1
code = "F50206"
slug = "path_ambiguous"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:29:27"
message_contains = ["spl", "hdr", "2", "via"]
witness = { from = "spl", to = "hdr", paths = "2" }
[accept]
allow = []
```

refuse/carries:
```toml
network_op_loop = { request = "current", q_p2 = "0.54L/s..=0.81L/s", q_p3 = "0.54L/s..=0.81L/s" }
```
accept/carries:
```toml
network_op_loop = { request = "current", q_p2 = "0.54L/s..=0.81L/s", q_p3 = "0.54L/s..=0.81L/s" }
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system pp {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> spl: Split
        -> [p2: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" },
            p3: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }]
           share .equal coupling .common_shaft
        -> hdr: Join
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
        require hdr_drop: dp(spl -> hdr) <= 400kPa;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system pp {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> spl: Split
        -> [p2: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" },
            p3: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }]
           share .equal coupling .common_shaft
        -> hdr: Join
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
        require hdr_drop: dp(spl -> hdr via p2) <= 400kPa;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50207 high_point_unvented (fluorite)

Rule: Every local elevation maximum has an `air_vent` or a counted assumption.

```toml
# case: conformance/fluorite/F50207_high_point_unvented/
schema = 1
code = "F50207"
slug = "high_point_unvented"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:21:12"
message_contains = ["up", "air_vent"]
witness = { pipe = "up" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50301 regime_undecided (fluorite)

Rule: A Reynolds band that meets the transition band needs `regime: .worst_case` or a narrower state.

```toml
# case: conformance/fluorite/F50301_regime_undecided/
schema = 1
code = "F50301"
slug = "regime_undecided"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:22:12"
message_contains = ["up", "run", "worst_case"]
witness = { pipe = "up", state = "run" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> v1: Valve { cv: 0.5Cv source "valve datasheet", characteristic: .linear, positions: { run: 0.3 } source "commissioning plan" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent] }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> v1: Valve { cv: 0.5Cv source "valve datasheet", characteristic: .linear, positions: { run: 0.3 } source "commissioning plan" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50302 flow_reversal_undeclared (fluorite)

Rule: A flow enclosure outside an element's direction word is refused (here zero flow against `.forward`).

```toml
# case: conformance/fluorite/F50302_flow_reversal_undeclared/
schema = 1
code = "F50302"
slug = "flow_reversal_undeclared"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:21:232"
message_contains = ["up", "off", ".forward"]
witness = { element = "up", state = "off" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run, off: { p1.speed: 0rpm }],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case, direction: .forward }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run, off: { p1.speed: 0rpm }],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case, direction: .zero_flow_ok }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50303 phase_kind_mismatch (fluorite)

Rule: A node that can be `.two_phase` meets an element that accepts `.liquid` only.

```toml
# case: conformance/fluorite/F50303_phase_kind_mismatch/
schema = 1
code = "F50303"
slug = "phase_kind_mismatch"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:22:12"
message_contains = ["cooler", "two_phase"]
witness = { element = "cooler", kind = "two_phase" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=110degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=130degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50304 mach_exceeds_incompressible (fluorite)

Rule: v0.5 case (gas media); in a v0 workspace the same source is `F10001 construct_outside_tier`. Gas flow above the low-Mach hypothesis is refused.

```toml
# case: conformance/fluorite/F50304_mach_exceeds_incompressible/
schema = 1
code = "F50304"
slug = "mach_exceeds_incompressible"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:18:12"
message_contains = ["duct1", "Mach"]
witness = { element = "duct1" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.air assumed;

system vent1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
    }
    medium a: Medium from air { formulation: .ideal_gas, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 90kPa..=110kPa }, }
    demand d: Demand over boundary.states {
        flow: >= 10[L/s] at duct1;
        medium: a;
    }
    flownet path: Gas(medium: a, p_kind: .absolute) refines d {
        inlet: Tank { level: 0m..=0m source "open inlet", vented: true }
        -> f1: Fan { curve: derived std.fans.band("ebm.w2e200", grade: .iso5801), speed: 2800rpm source "nameplate" }
        -> duct1: Duct { length: 0.5m..=0.52m source "drawing", d_hydraulic: 8mm..=8.2mm source "drawing", roughness: 0.01mm..=0.05mm source "Moody chart range" }
        -> inlet;
    }
}
```

accept/src/sys.flu:
```fluorite
use std.media.air assumed;

system vent1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
    }
    medium a: Medium from air { formulation: .ideal_gas, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 90kPa..=110kPa }, }
    demand d: Demand over boundary.states {
        flow: >= 10[L/s] at duct1;
        medium: a;
    }
    flownet path: Gas(medium: a, p_kind: .absolute) refines d {
        inlet: Tank { level: 0m..=0m source "open inlet", vented: true }
        -> f1: Fan { curve: derived std.fans.band("ebm.w2e200", grade: .iso5801), speed: 2800rpm source "nameplate" }
        -> duct1: Duct { length: 0.5m..=0.52m source "drawing", d_hydraulic: 80mm..=82mm source "drawing", roughness: 0.01mm..=0.05mm source "Moody chart range" }
        -> inlet;
    }
}
```

### F50401 correlation_out_of_range (fluorite)

Rule: A boxed coefficient band whose proved difference reaches above its box is refused.

```toml
# case: conformance/fluorite/F50401_correlation_out_of_range/
schema = 1
code = "F50401"
slug = "correlation_out_of_range"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:14:25"
message_contains = ["d_temp", "5K", "drive"]
witness = { edge = "tab__temp_amb", state = "drive" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture", valid: { d_temp: 0K..=5K }) -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F50501 pump_curve_nominal (fluorite)

Rule: A nominal pump curve is refused; a band, grade or bounded `sizing` is required.

```toml
# case: conformance/fluorite/F50501_pump_curve_nominal/
schema = 1
code = "F50501"
slug = "pump_curve_nominal"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:20:23"
message_contains = ["p1", "nominal"]
witness = { pump = "p1" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: 36m - 50m * pow(Q / 1[L/s], 2), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50502 shaft_port_unbound (fluorite)

Rule: An imported `drive_limit` row needs a pump whose `shaft:` names its port.

```toml
# case: conformance/fluorite/F50502_shaft_port_unbound/
schema = 1
code = "F50502"
slug = "shaft_port_unbound"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:15:9"
message_contains = ["motor_a.port", "shaft"]
witness = { port = "motor_a.port" }
[accept]
allow = []
```

refuse/carries:
```toml
drive_limit_motor = { rows = ["motor_a.port"], limit = "0W..=200W" }
```
accept/carries:
```toml
drive_limit_motor = { rows = ["motor_a.port"], limit = "0W..=200W" }
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;
use cuprite:esc_a@r1.drive_limit as dl;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: dl.motor_a.port at p1;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;
use cuprite:esc_a@r1.drive_limit as dl;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: dl.motor_a.port at p1;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate", shaft: cuprite:esc_a@r1.motor_a.port }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50601 op_point_not_unique (fluorite)

Rule: A single-cycle flownet needs a pump band that falls strictly over `0 ..= q0`, and no pump at `0rpm` beside a running one (fluorite 3.2).

```toml
# case: conformance/fluorite/F50601_op_point_not_unique/
schema = 1
code = "F50601"
slug = "op_point_not_unique"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:18:13"
message_contains = ["loop", "run", "unique", "head_not_falling"]
witness = { flownet = "loop", state = "run" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system pp {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("fixture.droop", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system pp {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50602 no_steady_state (fluorite)

Rule: A running pump in a no-flow state needs a `passage` for its RC bound.

```toml
# case: conformance/fluorite/F50602_no_steady_state/
schema = 1
code = "F50602"
slug = "no_steady_state"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:7:23"
message_contains = ["shut", "no_passage"]
witness = { state = "shut", reason = "no_passage" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run, shut: { v1.pos: 0, holds_for: 8s source "restart procedure" }],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> v1: Valve { cv: 5.0Cv source "valve datasheet", characteristic: .linear, positions: { run: 1.0 } source "commissioning plan" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run, shut: { v1.pos: 0, holds_for: 8s source "restart procedure" }],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate", passage: { length: 0.3m, area: 8.0e-4[m^2] } source "pump datasheet" }
        -> v1: Valve { cv: 5.0Cv source "valve datasheet", characteristic: .linear, positions: { run: 1.0 } source "commissioning plan" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50603 event_unbounded (fluorite)

Rule: Each failed hypothesis (single-phase aside) of an event no trace supplies is `F50603 event_unbounded` (report, fluorite 3.8); here a column element lacks `passage`.

```toml
# case: conformance/fluorite/F50603_event_unbounded/
schema = 1
code = "F50603"
slug = "event_unbounded"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:8:19"
message_contains = ["slam", "cooler", "passage"]
witness = { event = "slam", element = "cooler" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run, shut: { v1.pos: 0, holds_for: 8s source "restart procedure" }],
        events: { slam: run -> shut { v1.pos: 1.0 -> 0 within 6s source "actuator datasheet" } },
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        surge: <= 10bar over boundary.events;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate", passage: { length: 0.3m, area: 8.0e-4[m^2] } source "pump datasheet" }
        -> v1: Valve { cv: 5.0Cv source "valve datasheet", characteristic: .linear, positions: { run: 1.0 } source "commissioning plan" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run, shut: { v1.pos: 0, holds_for: 8s source "restart procedure" }],
        events: { slam: run -> shut { v1.pos: 1.0 -> 0 within 6s source "actuator datasheet" } },
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        surge: <= 10bar over boundary.events;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate", passage: { length: 0.3m, area: 8.0e-4[m^2] } source "pump datasheet" }
        -> v1: Valve { cv: 5.0Cv source "valve datasheet", characteristic: .linear, positions: { run: 1.0 } source "commissioning plan" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, passage: { length: 1.5m, area: 4.0e-4[m^2] } source "cooler datasheet", fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50604 event_from_two_phase (fluorite)

Rule: A downsurge bound that reaches vapour pressure breaks the single-phase hypothesis; the finding is a report (a bound, not a prediction) and the rows it leaves open print `F52010 row_unproved`.

```toml
# case: conformance/fluorite/F50604_event_from_two_phase/
schema = 1
code = "F50604"
slug = "event_from_two_phase"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:8:19"
message_contains = ["slam", "two_phase"]
witness = { event = "slam" }
[[refuse]]
code = "F52010"
slug = "row_unproved"
at = "src/sys.flu:16:9"
message_contains = ["d.surge", "bound"]
witness = {}
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run, shut: { v1.pos: 0, holds_for: 8s source "restart procedure" }],
        events: { slam: run -> shut { v1.pos: 1.0 -> 0 within 10ms source "actuator datasheet" } },
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        surge: <= 10bar over boundary.events;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate", passage: { length: 0.3m, area: 8.0e-4[m^2] } source "pump datasheet" }
        -> v1: Valve { cv: 5.0Cv source "valve datasheet", characteristic: .linear, positions: { run: 1.0 } source "commissioning plan" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, passage: { length: 1.5m, area: 4.0e-4[m^2] } source "cooler datasheet", fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run, shut: { v1.pos: 0, holds_for: 8s source "restart procedure" }],
        events: { slam: run -> shut { v1.pos: 1.0 -> 0 within 6s source "actuator datasheet" } },
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        surge: <= 10bar over boundary.events;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate", passage: { length: 0.3m, area: 8.0e-4[m^2] } source "pump datasheet" }
        -> v1: Valve { cv: 5.0Cv source "valve datasheet", characteristic: .linear, positions: { run: 1.0 } source "commissioning plan" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, passage: { length: 1.5m, area: 4.0e-4[m^2] } source "cooler datasheet", fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50605 trace_discretisation_unconverged (fluorite)

Rule: A `trace` rerun with `2n` nodes must agree within the request's `grid_tol`.

```toml
# case: conformance/fluorite/F50605_trace_discretisation_unconverged/
schema = 1
code = "F50605"
slug = "trace_discretisation_unconverged"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:30:5"
message_contains = ["slam_trace", "grid_tol"]
witness = { trace = "slam_trace" }
[accept]
allow = []
```

refuse/carries:
```toml
trace_slam = { nodes = 2, min_p = "61kPa", rerun_nodes = 4, rerun_min_p = "35kPa", grid_tol = "1kPa" }
```
accept/carries:
```toml
trace_slam = { nodes = 400, min_p = "61kPa", rerun_nodes = 800, rerun_min_p = "60.6kPa", grid_tol = "1kPa" }
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run, shut: { v1.pos: 0, holds_for: 8s source "restart procedure" }],
        events: { slam: run -> shut { v1.pos: 1.0 -> 0 within 6s source "actuator datasheet" } },
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        surge: <= 10bar over boundary.events;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate", passage: { length: 0.3m, area: 8.0e-4[m^2] } source "pump datasheet" }
        -> v1: Valve { cv: 5.0Cv source "valve datasheet", characteristic: .linear, positions: { run: 1.0 } source "commissioning plan" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, passage: { length: 1.5m, area: 4.0e-4[m^2] } source "cooler datasheet", fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
    carry slam_trace: Trace role value = derived feldspar.hydraulic.trace(loop, event: slam, method: .moc, nodes: 2, grid_tol: 1kPa);
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run, shut: { v1.pos: 0, holds_for: 8s source "restart procedure" }],
        events: { slam: run -> shut { v1.pos: 1.0 -> 0 within 6s source "actuator datasheet" } },
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        surge: <= 10bar over boundary.events;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate", passage: { length: 0.3m, area: 8.0e-4[m^2] } source "pump datasheet" }
        -> v1: Valve { cv: 5.0Cv source "valve datasheet", characteristic: .linear, positions: { run: 1.0 } source "commissioning plan" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, passage: { length: 1.5m, area: 4.0e-4[m^2] } source "cooler datasheet", fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
    carry slam_trace: Trace role value = derived feldspar.hydraulic.trace(loop, event: slam, method: .moc, nodes: 400, grid_tol: 1kPa);
}
```

### F50606 share_unowned (fluorite)

Rule: A `share` on parallel pumps needs `coupling` or `controlled_by`.

```toml
# case: conformance/fluorite/F50606_share_unowned/
schema = 1
code = "F50606"
slug = "share_unowned"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:23:12"
message_contains = ["p2", "p3", "share"]
witness = { set = "p2, p3" }
[accept]
allow = []
```

refuse/carries:
```toml
network_op_loop = { request = "current", q_p2 = "0.54L/s..=0.81L/s", q_p3 = "0.54L/s..=0.81L/s" }
```
accept/carries:
```toml
network_op_loop = { request = "current", q_p2 = "0.54L/s..=0.81L/s", q_p3 = "0.54L/s..=0.81L/s" }
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system pp {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> spl: Split
        -> [p2: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" },
            p3: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }]
           share .equal
        -> hdr: Join
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system pp {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> spl: Split
        -> [p2: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" },
            p3: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }]
           share .equal coupling .common_shaft
        -> hdr: Join
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50607 speed_sync_refuted (quartzite)

Rule: Quartzite refutes the `speed_sync` row when the listed speeds are not driven from one port in a named mode, or a mode outside the list drives one of them.

Case: `conformance/quartzite/F50607_speed_sync_refuted/`, held by the emitter's suite (quartzite cards, `### F50607 speed_sync_refuted`; its board comment names the N14-F21 row `fluorite:twin_pump.speed_sync.loop.p2`, the row fluorite 8.5 emits; lithos 11.11 rule 3).

### F50608 speed_sync_unproved (fluorite)

Rule: The `speed_sync` row with no `proved` or `refuted` proof from its prover is refused at the ledger join.

```toml
# case: conformance/fluorite/F50608_speed_sync_unproved/
schema = 1
code = "F50608"
slug = "speed_sync_unproved"
emitter = "kernel(ledger_join)"
stage = 5
[[refuse]]
at = "src/sys.flu:23:12"
message_contains = ["fluorite:pp.speed_sync.loop.p2", "plant_fw"]
witness = { row = "fluorite:pp.speed_sync.loop.p2" }
[accept]
allow = []
```

refuse/carries:
```toml
network_op_loop = { request = "current", q_p2 = "0.54L/s..=0.81L/s", q_p3 = "0.54L/s..=0.81L/s" }
proofs = []
```
accept/carries:
```toml
network_op_loop = { request = "current", q_p2 = "0.54L/s..=0.81L/s", q_p3 = "0.54L/s..=0.81L/s" }
proofs = [{ id = "quartzite:plant_fw.main.proof.speed_sync.loop.p2", proves = "fluorite:pp.speed_sync.loop.p2", outcome = "proved" }]
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system pp {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> spl: Split
        -> [p2: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" },
            p3: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }]
           share .equal controlled_by quartzite:plant_fw in_modes [pumping]
        -> hdr: Join
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system pp {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> spl: Split
        -> [p2: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" },
            p3: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }]
           share .equal controlled_by quartzite:plant_fw in_modes [pumping]
        -> hdr: Join
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50801 medium_without_mixer (fluorite)

Rule: Two media meet only through a `Mixer`.

```toml
# case: conformance/fluorite/F50801_medium_without_mixer/
schema = 1
code = "F50801"
slug = "medium_without_mixer"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:22:9"
message_contains = ["gly", "cw", "Mixer"]
witness = { node = "res.out" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;
use std.media.glycol30 assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium gly: Medium from glycol30 { formulation: .incomp(meg30), implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, composition: 0.29..=0.31 source "fill record", }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true, medium: gly }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F50901 moist_air_pressure_missing (fluorite)

Rule: v0.5 case (psychrometrics); in a v0 workspace the same source is `F10001 construct_outside_tier`. A moist-air use needs a pressure.

```toml
# case: conformance/fluorite/F50901_moist_air_pressure_missing/
schema = 1
code = "F50901"
slug = "moist_air_pressure_missing"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:12:9"
message_contains = ["humidity", "pressure"]
witness = { use = "humidity" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.air assumed;

system vent1 {
    boundary {
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
    }
    medium a: Medium from air { formulation: .ideal_gas, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 90kPa..=110kPa }, }
    demand d: Demand over boundary.states {
        flow: >= 10[L/s] at duct1;
        humidity: <= 0.6 at duct1;
        medium: a;
    }
    flownet path: Gas(medium: a, p_kind: .absolute) refines d {
        inlet: Tank { level: 0m..=0m source "open inlet", vented: true }
        -> f1: Fan { curve: derived std.fans.band("ebm.w2e200", grade: .iso5801), speed: 2800rpm source "nameplate" }
        -> duct1: Duct { length: 0.5m..=0.52m source "drawing", d_hydraulic: 20mm..=21mm source "drawing", roughness: 0.01mm..=0.05mm source "Moody chart range" }
        -> inlet;
    }
}
```

accept/src/sys.flu:
```fluorite
use std.media.air assumed;

system vent1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
    }
    medium a: Medium from air { formulation: .ideal_gas, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 90kPa..=110kPa }, }
    demand d: Demand over boundary.states {
        flow: >= 10[L/s] at duct1;
        humidity: <= 0.6 at duct1;
        medium: a;
    }
    flownet path: Gas(medium: a, p_kind: .absolute) refines d {
        inlet: Tank { level: 0m..=0m source "open inlet", vented: true }
        -> f1: Fan { curve: derived std.fans.band("ebm.w2e200", grade: .iso5801), speed: 2800rpm source "nameplate" }
        -> duct1: Duct { length: 0.5m..=0.52m source "drawing", d_hydraulic: 20mm..=21mm source "drawing", roughness: 0.01mm..=0.05mm source "Moody chart range" }
        -> inlet;
    }
}
```

### F50902 barometric_pressure_missing (fluorite)

Rule: A vented `Tank` in an absolute flownet needs `boundary.p_ref`.

```toml
# case: conformance/fluorite/F50902_barometric_pressure_missing/
schema = 1
code = "F50902"
slug = "barometric_pressure_missing"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:18:63"
message_contains = ["res", "p_ref"]
witness = { use = "res.vented" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .absolute) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .absolute) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F51001 table_without_bound (fluorite)

Rule: A tabulated property set with no derivative bound is refused; properties come from the envelope carry.

```toml
# case: conformance/fluorite/F51001_table_without_bound/
schema = 1
code = "F51001"
slug = "table_without_bound"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:10:75"
message_contains = ["cw", "table"]
witness = { medium = "cw" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: table("water_props.csv"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F51002 property_error (fluorite)

Rule: A property query that fails on a single-phase sub-box (a producer `Result.err` other than `Flash`, 2.6) is refused with the producer's error.

```toml
# case: conformance/fluorite/F51002_property_error/
schema = 1
code = "F51002"
slug = "property_error"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:10:5"
message_contains = ["cw", "mu", "NotConverged"]
witness = { medium = "cw", error = "NotConverged" }
[accept]
allow = []
```

refuse/carries:
```toml
property_envelope_cw = { formulation = "iapws95", implementation = "coolprop 6.6.0", subbox_errors = [{ property = "mu", p = "150kPa..=160kPa", t = "35degC..=40degC", err = "NotConverged" }] }
```
accept/carries:
```toml
property_envelope_cw = { formulation = "iapws95", implementation = "coolprop 6.6.0", subbox_errors = [] }
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F51102 limit_restated (fluorite)

Rule: A temperature limit for a part with a `part_temp` row lives in cuprite only.

```toml
# case: conformance/fluorite/F51102_limit_restated/
schema = 1
code = "F51102"
slug = "limit_restated"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:9:28"
message_contains = ["q[0]", "part_temp"]
witness = { part = "q[0]" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab <= 95degC;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F51103 ambient_uncovered (fluorite)

Rule: `boundary.temp_amb` must cover every imported `bounds.ambient`.

```toml
# case: conformance/fluorite/F51103_ambient_uncovered/
schema = 1
code = "F51103"
slug = "ambient_uncovered"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:5:9"
message_contains = ["-10degC", "-20degC", "ambient"]
witness = { board = "cuprite:t" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -10degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F51201 theta_ja_unwaived (fluorite)

Rule: A JEDEC `theta_ja` row is not a system path unless waived.

```toml
# case: conformance/fluorite/F51201_theta_ja_unwaived/
schema = 1
code = "F51201"
slug = "theta_ja_unwaived"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:14:25"
message_contains = ["theta_ja", "to263"]
witness = { edge = "tab__temp_amb" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(std.jedec.theta_ja("to263")) -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F51301 fouling_missing (fluorite)

Rule: Every exchanger declares `fouling`.

```toml
# case: conformance/fluorite/F51301_fouling_missing/
schema = 1
code = "F51301"
slug = "fouling_missing"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:22:12"
message_contains = ["cooler", "fouling"]
witness = { element = "cooler" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F51401 thermal_chain_unsunk (fluorite)

Rule: A thermal net needs a sink.

```toml
# case: conformance/fluorite/F51401_thermal_chain_unsunk/
schema = 1
code = "F51401"
slug = "thermal_chain_unsunk"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:12:13"
message_contains = ["net", "sink"]
witness = { net = "net" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;  node hs;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> hs;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F51402 heat_direction (fluorite)

Rule: A chain may not enter an exchanger wall against its `heat:` direction.

```toml
# case: conformance/fluorite/F51402_heat_direction/
schema = 1
code = "F51402"
slug = "heat_direction"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:28:61"
message_contains = ["heater", "cooler", "out -> wall"]
witness = { net = "heater", element = "cooler" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal heater refines d {
        node h { q: 10W..=20W source "heater spec" }
        h -> g(5[W/K]..=6[W/K] source "clamp datasheet") -> cooler.wall;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F51403 thermal_edge_missing (fluorite)

Rule: Consecutive nodes in a chain need an edge between them.

```toml
# case: conformance/fluorite/F51403_thermal_edge_missing/
schema = 1
code = "F51403"
slug = "thermal_edge_missing"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:14:18"
message_contains = ["tab", "hs"]
witness = { a = "tab", b = "hs" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;  node hs;
        ta[q] -> tab -> hs -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F51404 thermal_reference_mismatch (fluorite)

Rule: A junction-referenced part needs its `theta_jp` edge.

```toml
# case: conformance/fluorite/F51404_thermal_reference_mismatch/
schema = 1
code = "F51404"
slug = "thermal_reference_mismatch"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:12:13"
message_contains = ["q[0]", "theta_jp"]
witness = { part = "q[0]" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "125degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "junction", theta_jp = "2[W/K]..=3[W/K]" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "125degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "junction", theta_jp = "2[W/K]..=3[W/K]" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> q.theta_jp -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F51405 sink_path_unguaranteed (fluorite)

Rule: A node carrying heat needs a path of positive lower conductance to a sink after widening (here two film edges in parallel to the sink both fall below their boxes at `coast`, and neither alone is a cut edge, 3.3).

```toml
# case: conformance/fluorite/F51405_sink_path_unguaranteed/
schema = 1
code = "F51405"
slug = "sink_path_unguaranteed"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:13:9"
message_contains = ["tab", "coast", "below_box"]
witness = { node = "tab", state = "coast" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture", valid: { d_temp: 1K..=40K }) -> boundary.temp_amb;
        tab -> convect(area: 0.01[m^2], h: 1.0[W/(m^2*K)]..=5.0[W/(m^2*K)] source "fixture", valid: { d_temp: 1K..=40K }) -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F51406 conductance_not_lower (fluorite)

Rule: A `bound: .upper` record leaves the rows that depend on it unproved (report); the join then prints the absence codes.

```toml
# case: conformance/fluorite/F51406_conductance_not_lower/
schema = 1
code = "F51406"
slug = "conductance_not_lower"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:17:25"
message_contains = ["fets_to_sink", "conductance_upper"]
witness = { edge = "fets_to_sink" }
[[refuse]]
code = "C53905"
slug = "thermal_intent_unproved"
at = "src/sys.flu:17:25"
message_contains = ["cuprite:t.part_temp.q[0]"]
witness = { row = "cuprite:t.part_temp.q[0]" }
[[refuse]]
code = "H52402"
slug = "part_temp_unproved"
at = "src/sys.flu:17:25"
message_contains = ["hematite:box.part_temp.pad"]
witness = { row = "hematite:box.part_temp.pad" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
conductances_k = { paths = { fets_to_sink = { g = "1.5[W/K]..=2.5[W/K]", bound = "upper", nodes = ["pad"], from = "fets.tab_face", to = "heatsink.base", origin = "computed" } } }
part_temp_pad = { limit = "-40degC..=120degC", proved_by = "fluorite:cool_t" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
conductances_k = { paths = { fets_to_sink = { g = "1.5[W/K]..=2.5[W/K]", bound = "lower", nodes = ["pad"], from = "fets.tab_face", to = "heatsink.base", origin = "computed" } } }
part_temp_pad = { limit = "-40degC..=120degC", proved_by = "fluorite:cool_t" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;
use hematite:box.conductances as k;
use hematite:box.part_temp as pt;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        hold: pt.pad at [k.fets_to_sink.nodes];
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;  node hs;
        ta[q] -> tab -> k.fets_to_sink -> hs;
        hs -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;
use hematite:box.conductances as k;
use hematite:box.part_temp as pt;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        hold: pt.pad at [k.fets_to_sink.nodes];
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;  node hs;
        ta[q] -> tab -> k.fets_to_sink -> hs;
        hs -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F51407 lower_records_exceeded (fluorite)

Rule: A net with more `bound: .lower` records than `lower_edge_combos_max` (8) is refused.

```toml
# case: conformance/fluorite/F51407_lower_records_exceeded/
schema = 1
code = "F51407"
slug = "lower_records_exceeded"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:13:13"
message_contains = ["net", "9", "8"]
witness = { net = "net", records = "9" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
conductances_k = { paths = { p1 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p2 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p3 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p4 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p5 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p6 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p7 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p8 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p9 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" } } }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
conductances_k = { paths = { p1 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p2 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p3 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p4 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p5 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p6 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p7 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" }, p8 = { g = "0.2[W/K]..=0.3[W/K]", bound = "lower", nodes = [], from = "fets.tab_face", to = "heatsink.base", origin = "computed" } } }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;
use hematite:box.conductances as k;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;  node hs;
        tab -> k.p1 -> hs;
        tab -> k.p2 -> hs;
        tab -> k.p3 -> hs;
        tab -> k.p4 -> hs;
        tab -> k.p5 -> hs;
        tab -> k.p6 -> hs;
        tab -> k.p7 -> hs;
        tab -> k.p8 -> hs;
        tab -> k.p9 -> hs;
        ta[q] -> tab;
        hs -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;
use hematite:box.conductances as k;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;  node hs;
        tab -> k.p1 -> hs;
        tab -> k.p2 -> hs;
        tab -> k.p3 -> hs;
        tab -> k.p4 -> hs;
        tab -> k.p5 -> hs;
        tab -> k.p6 -> hs;
        tab -> k.p7 -> hs;
        tab -> k.p8 -> hs;
        ta[q] -> tab;
        hs -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F51408 coupling_undeclared (fluorite)

Rule: The nodes that carry heat of one board are joined by direct edges, or the net waives the coupling.

```toml
# case: conformance/fluorite/F51408_coupling_undeclared/
schema = 1
code = "F51408"
slug = "coupling_undeclared"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:13:5"
message_contains = ["tab", "pcb", "cuprite:t"]
witness = { a = "tab", b = "pcb", t = "net", board = "cuprite:t@a" }
[accept]
allow = []
```

refuse/carries and accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "drv"], limit = "100degC", heat = { drive = "0W..=2.5W" }, ambient = "-20degC..=50degC", ref = "pad" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta.q[0] at tab;
        cool: ta.drv at pcb;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;  node pcb;
        ta.q[0] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
        ta.drv -> pcb -> g(1.0[W/K]..=2.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu: the same file with one line added after the `node` line:
```fluorite
        tab -> g(0.05[W/K]..=0.30[W/K] source "fixture, board lateral") -> pcb;
```
The waiver form also clears the code: `assume(thermally_isolated, nodes: [tab, pcb], because: "fixture", expires: "2099-01-01");` in place of the edge, one counted waiver and the note `thermally_isolated(tab, pcb)`. It is shown here and not run as a separate case (the case format has one `accept/`).

### F52001 demand_counterexample (fluorite)

Rule: A demand row refuted at an attained corner prints the witness.

```toml
# case: conformance/fluorite/F52001_demand_counterexample/
schema = 1
code = "F52001"
slug = "demand_counterexample"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:14:9"
message_contains = ["power", "run", "150W"]
witness = { row = "power", state = "run" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 100W;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F52002 demand_row_unbound (fluorite)

Rule: A row must name a node or element some refining net reaches.

```toml
# case: conformance/fluorite/F52002_demand_row_unbound/
schema = 1
code = "F52002"
slug = "demand_row_unbound"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:9:21"
message_contains = ["hs"]
witness = { node = "hs" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at hs;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F52003 demand_restated (fluorite)

Rule: A `rule` that restates a demand row is refused.

```toml
# case: conformance/fluorite/F52003_demand_restated/
schema = 1
code = "F52003"
slug = "demand_restated"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:25:9"
message_contains = ["dp", "one place"]
witness = { rule = "dp", row = "dp" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
        require dp: dp(p1.out -> p1.in) <= 360kPa;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F52004 heat_unrejected (fluorite)

Rule: A loop with a heat input needs a rejecting element reaching the sink.

```toml
# case: conformance/fluorite/F52004_heat_unrejected/
schema = 1
code = "F52004"
slug = "heat_unrejected"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:18:13"
message_contains = ["loop", "150W", "rejecting"]
witness = { flownet = "loop", state = "run" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F52005 hold_nodes_incomplete (fluorite)

Rule: A `hold` set must include every node standing for the part.

```toml
# case: conformance/fluorite/F52005_hold_nodes_incomplete/
schema = 1
code = "F52005"
slug = "hold_nodes_incomplete"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:12:9"
message_contains = ["pad", "fets_to_sink"]
witness = { part = "pad", node = "pad" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
conductances_k = { paths = { fets_to_sink = { g = "1.5[W/K]..=2.5[W/K]", bound = "lower", nodes = ["pad"], from = "fets.tab_face", to = "heatsink.base", origin = "computed" } } }
part_temp_pad = { limit = "-40degC..=120degC", proved_by = "fluorite:cool_t" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
conductances_k = { paths = { fets_to_sink = { g = "1.5[W/K]..=2.5[W/K]", bound = "lower", nodes = ["pad"], from = "fets.tab_face", to = "heatsink.base", origin = "computed" } } }
part_temp_pad = { limit = "-40degC..=120degC", proved_by = "fluorite:cool_t" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;
use hematite:box.conductances as k;
use hematite:box.part_temp as pt;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        hold: pt.pad at hs;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;  node hs;
        ta[q] -> tab -> k.fets_to_sink -> hs;
        hs -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;
use hematite:box.conductances as k;
use hematite:box.part_temp as pt;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        hold: pt.pad at [k.fets_to_sink.nodes];
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;  node hs;
        ta[q] -> tab -> k.fets_to_sink -> hs;
        hs -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F52006 hold_reference_mismatch (fluorite)

Rule: A junction-referenced row is read at the junction node, not at an explicitly written pad node.

```toml
# case: conformance/fluorite/F52006_hold_reference_mismatch/
schema = 1
code = "F52006"
slug = "hold_reference_mismatch"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:9:25"
message_contains = ["drv", "junction"]
witness = { row = "cuprite:t.part_temp.drv" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_drv = { rows = ["drv"], limit = "105degC", heat = { drive = "0W..=0.6W", brake = "0W..=0.5W", coast = "0W..=0.1W", fault_safe = "0W..=0.1W" }, ambient = "-20degC..=50degC", ref = "junction", theta_jp = "1[W/K]..=2[W/K]" }
```
accept/carries:
```toml
part_temp_drv = { rows = ["drv"], limit = "105degC", heat = { drive = "0W..=0.6W", brake = "0W..=0.5W", coast = "0W..=0.1W", fault_safe = "0W..=0.1W" }, ambient = "-20degC..=50degC", ref = "junction", theta_jp = "1[W/K]..=2[W/K]" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta.drv at pcb.drv;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node pcb;
        ta.drv -> drv.theta_jp -> pcb -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta.drv at pcb;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node pcb;
        ta.drv -> drv.theta_jp -> pcb -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F52007 demand_axis_mismatch (fluorite)

Rule: A state's `case: <alias>.<mode>` must name a `heat` key of the alias, and a state binds each alias once (N14-F67).

```toml
# case: conformance/fluorite/F52007_demand_axis_mismatch/
schema = 1
code = "F52007"
slug = "demand_axis_mismatch"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:6:81"
message_contains = ["coast", "case: ta.cruise", "fault_safe"]
witness = { state = "coast", alias = "ta", mode = "cruise" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.cruise }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F52008 obligation_unnamed (fluorite)

Rule: An imported obligation row that no `cool`, `hold` or `power` row names is reported; the join refuses it.

```toml
# case: conformance/fluorite/F52008_obligation_unnamed/
schema = 1
code = "F52008"
slug = "obligation_unnamed"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:9:9"
message_contains = ["cuprite:t.part_temp.drv"]
witness = { row = "cuprite:t.part_temp.drv" }
[[refuse]]
code = "C53905"
slug = "thermal_intent_unproved"
at = "src/sys.flu:9:9"
message_contains = ["cuprite:t.part_temp.drv"]
witness = { row = "cuprite:t.part_temp.drv" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
part_temp_drv = { rows = ["drv"], limit = "105degC", heat = { drive = "0W..=0.6W", brake = "0W..=0.5W", coast = "0W..=0.1W", fault_safe = "0W..=0.1W" }, ambient = "-20degC..=50degC", ref = "pad" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
part_temp_drv = { rows = ["drv"], limit = "105degC", heat = { drive = "0W..=0.6W", brake = "0W..=0.5W", coast = "0W..=0.1W", fault_safe = "0W..=0.1W" }, ambient = "-20degC..=50degC", ref = "pad" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### F52009 rule_counterexample (fluorite)

Rule: A `rule` refuted at an attained corner prints the witness.

```toml
# case: conformance/fluorite/F52009_rule_counterexample/
schema = 1
code = "F52009"
slug = "rule_counterexample"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:25:9"
message_contains = ["fast", "up", "run"]
witness = { rule = "fast", state = "run" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
        require fast: velocity(up) <= 0.5[m/s];
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
        require fast: velocity(up) <= 2.5[m/s];
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F52010 row_unproved (fluorite)

Rule: A non-proof row left `unproved` with no other code naming the reason is reported (an error under `--release`); here a surge bound above its limit with no witness.

```toml
# case: conformance/fluorite/F52010_row_unproved/
schema = 1
code = "F52010"
slug = "row_unproved"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:16:9"
message_contains = ["surge", "bound"]
witness = { row = "surge", what = "bound" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run, shut: { v1.pos: 0, holds_for: 8s source "restart procedure" }],
        events: { slam: run -> shut { v1.pos: 1.0 -> 0 within 6s source "actuator datasheet" } },
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        surge: <= 0.1bar over boundary.events;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate", passage: { length: 0.3m, area: 8.0e-4[m^2] } source "pump datasheet" }
        -> v1: Valve { cv: 5.0Cv source "valve datasheet", characteristic: .linear, positions: { run: 1.0 } source "commissioning plan" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, passage: { length: 1.5m, area: 4.0e-4[m^2] } source "cooler datasheet", fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run, shut: { v1.pos: 0, holds_for: 8s source "restart procedure" }],
        events: { slam: run -> shut { v1.pos: 1.0 -> 0 within 6s source "actuator datasheet" } },
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        surge: <= 10bar over boundary.events;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate", passage: { length: 0.3m, area: 8.0e-4[m^2] } source "pump datasheet" }
        -> v1: Valve { cv: 5.0Cv source "valve datasheet", characteristic: .linear, positions: { run: 1.0 } source "commissioning plan" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, passage: { length: 1.5m, area: 4.0e-4[m^2] } source "cooler datasheet", fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case, wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water" }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F52101 demand_uninspectable (fluorite)

Rule: v0.5 case (release gate under policy `inspect: required`, run with `lithos check --release`); in v0 the finding is a note.

```toml
# case: conformance/fluorite/F52101_demand_uninspectable/
schema = 1
code = "F52101"
slug = "demand_uninspectable"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:13:9"
message_contains = ["dp", "Meter"]
witness = { row = "dp" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> pg1: Meter { kind: .pressure_gauge, measures: .pressure, accuracy: 1% source "gauge datasheet", dp: 0kPa..=0.1kPa source "gauge datasheet" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### R26326 fit_escapes_envelope (kernel; fluorite variant: a fluorite fit whose covered box leaves the medium `valid` box. The kernel suite holds the case as `R26326_fit_escapes_envelope__fluorite/` (lithos 11.11 rule 3), per decision N14-L14 and CANON K3)

Rule: A fit whose covered box leaves the medium `valid` box is refused.

```toml
# case: conformance/lithos/R26326_fit_escapes_envelope__fluorite/
schema = 1
code = "R26326"
slug = "fit_escapes_envelope"
emitter = "kernel(relation_check)"
stage = 2
[[refuse]]
at = "src/sys.flu:22:327"
message_contains = ["cooler", "valid"]
witness = { fit = "fluorite:loop1.cooler#fit=1" }
[accept]
allow = []
```

refuse/carries:
```toml
fit_cooler = { generation = 1, serials = 3, covered_box = { temp = "5degC..=70degC" }, ua = "118[W/K]..=126[W/K]" }
```
accept/carries:
```toml
fit_cooler = { generation = 1, serials = 3, covered_box = { temp = "20degC..=50degC" }, ua = "118[W/K]..=126[W/K]" }
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fit_gen: 1, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fit_gen: 1, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F52301 dynamics_inputs_missing (fluorite)

Rule: A pump that exports `dynamics` needs `inertia`.

```toml
# case: conformance/fluorite/F52301_dynamics_inputs_missing/
schema = 1
code = "F52301"
slug = "dynamics_inputs_missing"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:27:5"
message_contains = ["p1", "inertia"]
witness = { pump = "p1" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
    carry p1.dynamics: Dynamics role value = pump_dynamics(loop.p1);
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate", inertia: 0.0021[kg*m^2]..=0.0026[kg*m^2] source "pump datasheet" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
    carry p1.dynamics: Dynamics role value = pump_dynamics(loop.p1);
}
```

### F52501 required_field_missing (fluorite)

Rule: A kind's required key must be present.

```toml
# case: conformance/fluorite/F52501_required_field_missing/
schema = 1
code = "F52501"
slug = "required_field_missing"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:22:12"
message_contains = ["cooler", "area"]
witness = { element = "cooler", field = "area" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### F52502 field_unsourced (fluorite)

Rule: A literal quantity needs a `source`.

```toml
# case: conformance/fluorite/F52502_field_unsourced/
schema = 1
code = "F52502"
slug = "field_unsourced"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:20:92"
message_contains = ["p1.speed", "source"]
witness = { field = "p1.speed" }
[accept]
allow = []
```

refuse/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

accept/src/sys.flu:
```fluorite
use std.media.water assumed;

system loop1 {
    boundary {
        p_ref: 101.3kPa source "site survey",
        temp_amb: 15degC..=35degC source "enclosure spec",
        states: [run],
        life: 0h..=80_000h source "service plan",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand d: Demand over boundary.states {
        dp: <= 360kPa;
        power: <= 1.2kW;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines d {
        res: Tank { level: 1.5m..=1.8m source "tank drawing", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "nameplate" }
        -> up: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: 1m source "layout", fittings: [air_vent], regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] } source "cooler datasheet", ua: { rated: 108[W/K]..=132[W/K], valid: { flow: 0.01[L/s]..=3[L/s] } } source "cooler datasheet", sink_capacity: 5000[W/K]..=6000[W/K] source "cooler datasheet", area: 2.0[m^2] source "cooler datasheet", heat: out -> wall, fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "fouling table" }
        -> down: Pipe { length: 6m..=6.1m source "layout", d_inner: 26.5mm..=26.7mm source "ASME B36.10", roughness: 0.0015mm..=0.007mm source "Moody chart range", rise: -1m source "layout", regime: .worst_case }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
}
```

### H52401 part_temp_refuted (fluorite)

Rule: fluorite refutes a `part_temp` row when a node standing for the part exceeds its band's upper end at a witness corner (3.1; fluorite, the emitter, holds this case).

```toml
# case: conformance/fluorite/H52401_part_temp_refuted/
schema = 1
code = "H52401"
slug = "part_temp_refuted"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/sys.flu:12:9"
message_contains = ["hematite:box.part_temp.pad", "drive"]
witness = { row = "hematite:box.part_temp.pad", state = "drive" }
[accept]
allow = []
```

refuse/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
conductances_k = { paths = { fets_to_sink = { g = "1.5[W/K]..=2.5[W/K]", bound = "lower", nodes = ["pad"], from = "pad.tab_face", to = "heatsink.base", origin = "computed" } } }
part_temp_pad = { limit = "-40degC..=60degC", proved_by = "fluorite:cool_t" }
```
accept/carries:
```toml
part_temp_q = { rows = ["q[0]", "q[1]", "q[2]", "q[3]", "q[4]", "q[5]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=50degC", ref = "pad" }
conductances_k = { paths = { fets_to_sink = { g = "1.5[W/K]..=2.5[W/K]", bound = "lower", nodes = ["pad"], from = "pad.tab_face", to = "heatsink.base", origin = "computed" } } }
part_temp_pad = { limit = "-40degC..=120degC", proved_by = "fluorite:cool_t" }
```

refuse/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;
use hematite:box.conductances as k;
use hematite:box.part_temp as pt;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        hold: pt.pad at [tab, k.fets_to_sink.nodes];
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;  node hs;
        ta[q] -> tab -> k.fets_to_sink -> hs;
        hs -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/sys.flu:
```fluorite
use cuprite:t@a.part_temp as ta;
use hematite:box.conductances as k;
use hematite:box.part_temp as pt;

system cool_t {
    boundary {
        temp_amb: -20degC..=50degC source "spec",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        hold: pt.pad at [tab, k.fets_to_sink.nodes];
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;  node hs;
        ta[q] -> tab -> k.fets_to_sink -> hs;
        hs -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```
