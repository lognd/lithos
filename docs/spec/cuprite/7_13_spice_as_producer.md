# 7.13 SPICE as a producer

Status: current

Up: [cuprite index](README.md) | Prev: [7.12 Single-source netlist, Supply and select](7_12_netlist_demand_select.md) | Next: [7.14 PCB intent and layout check](7_14_pcb_intent_layout.md)

This section holds the analog models of a board: the SPICE producer, the board plant that cuprite owns and composes (the drive plant of a motor controller, a power stage), and the fidelity ladder that relates the two. Rows of the shared rule registry are cited `CANON Kn` ([registry](../lithos/registry/CANON.md)) and never restated.

## SPICE producer

SPICE is a producer under the kernel `Producer` signature (chapter 4, 4.7), never part of the compiler. The SPICE netlist export and the `dc_op` and `ac_result` of the SPICE pack, `feldspar-net`, are v0 (lithos 10.5); its `trace` is v0.5 ([7.21](7_21_v0_cut_and_tiers.md)). Its request fields:

| Request field | Rule |
|---|---|
| Netlist | injectively escaped, with a name map (map hash in the request); net-name collision is impossible |
| Options | every option a typed value: `reltol`, `abstol`, `gmin`, `method`, max step |
| Convergence aids | explicit and empty by default; no silent gmin or source stepping; an aid applied is recorded |
| Models | blob hashes |
| Stimulus | exact breakpoint list |
| Exact version | in the request hash; no compat ranges |
| Units | exponent form only; `M` and `meg` are never emitted |
| Case points | a `dc_op` request: its points (below) |

| Result carry | Claim mode | `max_posture` |
|---|---|---|
| `dc_op` | `describes`: the producer's local operating point (note `local_op`) | `model_derived`, graded `estimated` (a Krawczyk certificate is v0.5, lithos 4.9) |
| `ac_result` | `describes` | `simulated(..)` (a posture; the claim grades `estimated`, chapter 4, 4.6) |
| `trace` (`Trace@1`, v0.5) | `describes` | `simulated(..)`, graded `estimated`; a claim that is inline-decidable may not cite it |

A failed run is a `status: failed` carry (chapter 4, 4.8) with the convergence log mapped back to source nets. A DC-coupled component (7.10), taken at the case points with no `supply_event` and no `off` node rail (at an event point the components a port rail joins are solved together, each of their carries holding that solve at that point; at a point where an `off` node rail, a `0V` source, splits one, its carry holds the solves of its parts there), has one `dc_op` carry, `cuprite:<board>@<rev>.<net>.dc_op`, `<net>` (the `<component>` of 7.5) the byte-least name among its `net` declarations (never a `rail` or `ground`; with none, the byte-least `<part>.<pin>` its elements touch, one on no `rail` or `ground` first, then one no other component touches). Per board-scope case point of the 7.4 axes of its parts, nets, rails and ports (`power_mode` in full; `corner`, `boundary.life` and a `mated` case only a system holds, 7.4, aside; never the rows that read it) it holds one point at `temp_amb.lo` and one at its parts' highest hot end, every tolerance at nominal, each twice where a case value is a band (a `ramping` rail, an event `level`): every such band at its low end, then at its high end.

A SPICE run of a drive is the transistor-level rung `drive_a_spice` of the analog ladder below: its `trace` results are value carries, and the relation `drive_a_spice encloses drive_a within(<eps>)` (or to the switched rung) is checked over the plant's `valid` box by the regolith checker, a counterexample being `R26323 encloses_counterexample`.

## Plant composer

### Ownership

cuprite authors `Plant<s> side plant` for electrical and electromechanical drives. A plant composes hematite rotor `dynamics` and fluorite load `dynamics` BY NAME (a subject reference pinned with `#fit=n`), owns its `unmodelled` set, its `valid` box and its own `#fit` chain, and restates no other product's number: a plant body that writes a literal for a field a composed `dynamics` carries (an inertia, a friction, a pump curve) is `C53901 plant_restates_foreign` (emitter cuprite, board publish). Battery and power stages are cuprite plants the same way. A vendor part is never a plant owner: its facet's `plant_terms` templates are instantiated by the composing board plant ([7.3, Gate-driver and CSA datasheet facts](7_3_board_model.md#gate-driver-and-csa-datasheet-facts), Plant terms).

### Form

```cuprite
plant drive_a: Plant<s> side plant {
  interface O = [i_abc, v_abc, i_dq, v_bus, omega_m, theta_m, fault: class fault];  // observables claims may reference; `class: fault | protection` tag per CANON K10
  input  u: duty_abc from quartzite:esc.current.pwm;       // controller side; a port binding, not a carry (CANON K4 footnote)
  input  b: chopper_gate from quartzite:esc.current.brake; // brake_a's gate pair (chopper below; H14 chopper_edge); a port binding, not a carry; the `brake` claim handle is addressed under esc.current, the commit owner of tim1, whichever task writes it (quartzite App G)
  input  e: supply_event at board.vin;                      // the 7.4 supply_event set of port vin
  compose rotor = hematite:arm.rotor.dynamics#fit=2;        // CANON K1 dynamics subject, pinned (hematite 15.6)
  compose load  = fluorite:chiller_loop.p1.dynamics#fit=0;  // CANON K64 pump dynamics subject, pinned (fluorite 8.1: the pump the motor drives)
  electrical {
    winding  = motor_a.motor;                    // R, L, k_e from the cuprite part facet
    bridge   = bridge_a(averaged);               // averaged over f_pwm; bridge_a is the board's bridge declaration (CU-B5)
    driver   = drv;                              // instantiates drv plant_terms by reference
    bus      = c_bus + vin.z_src;
    chopper  = brake_a;                          // its `driver` (drv_b) supplies `chopper_edge` t_pd (H14) and brake_a's `pd_skew` (H9)
    sense    = [i_a, i_b, v_bus];                // sense_chain refs; their terms join by reference (CANON K3)
    encoder  = j_enc;                            // the connector the winding part's encoder mates; models the counter timer on its nets
  }
  unmodelled drive_a_eps {
    dead_time_distortion: add_out on v_abc = band(expr(t_dead_eff.hi * v_bus.hi * f_pwm * 2)) source("cuprite H9 t_dead_eff") retire: bench(dyno_article),
    switching_ripple:     add_out on i_abc = band(h2_ripple) source("cuprite H2") retire: proof,
    r_winding_temp:       param   on motor_a.r = band(+-30%) source("copper tempco over temp_amb, authored") retire: identify(thermal_run),
    supply_sink:          param   on v_bus = band(vin.supply_event.z_src) source("vin.supply_event") retire: bench(dyno_article),
  }
  valid: { omega_m: 0[rad/s]..=600[rad/s], v_bus: 9V..=35V, temp_amb: board.boundary.temp_amb }
}
```

Lines:
- `interface O = [..]` lists the observables a claim may reference; an observable tagged `class: fault | protection` is the tag CANON K10 reads for `premise(destructive | one_shot)`; cuprite owns the tag. Two observables are defined by the composer, not authored: `theta_m` is the rotor mechanical angle of the composed rotor (`rot2`, zero where the d axis lies on the phase-a axis); `i_dq` is `i_abc` in the rotor frame: `alpha = i_a`, `beta = (i_a + 2 * i_b) / sqrt(3)` (amplitude invariant, `i_c = -i_a - i_b`), `theta_e = pole_pairs * theta_m`, `d = alpha * cos(theta_e) + beta * sin(theta_e)`, `q = beta * cos(theta_e) - alpha * sin(theta_e)`, `pole_pairs` the winding facet's `motor.pole_pairs` row. The signal of every `input` line (`duty_abc`) is an observable too, read-only, without being listed.
- `input <name>: <signal> from <unit>.<port>` binds a controller output port (quartzite, or galena when the PWM is RTL: `from galena:foc_current.gates`) to the plant; it is a binding of the netlist kind, not a carry (CANON K4 footnote). `input e: supply_event at board.<port>` takes the port's `supply_event` set ([7.4](7_4_case_space.md#supply-events)) as the bus-voltage source with its `z_src`.
- `compose <name> = <subject>#fit=<n>` reads another product's `Dynamics@1` by name; a compose read site with no `#fit=` is `R26332 fit_unpinned` (kernel). `compose` lines are optional: a plant whose rotor or load no product models (a third-party ESC board, an unknown load) omits the line, and that side enters only as `unmodelled` terms with authored bands and `source` (decision N14-C47); with no composed `dynamics` there is no foreign field, so `C53901 plant_restates_foreign` reads none.
- `electrical { .. }`: `winding` from the motor part facet; `bridge = <bridge>(averaged)` names a `std.half_bridges` instance of the board (CU-B5, [7.3, Bridges and the dead-time row](7_3_board_model.md#bridges-and-the-dead-time-row)) and the averaged view over `f_pwm`; `driver` instantiates that part's `plant_terms` templates by reference (an instantiated term's band is the facet band under the typ-only rule, intersected with the board fit; a part-level fit `cuprite:lib.drv8323rs.csa_settle#fit=<n>` is a separate chain the board term reads pinned); `bus` is the bus capacitance plus the supply source impedance; `chopper` names a `std.chopper` instance; `sense` lists `sense_chain` names whose terms join by reference ([7.5, Sense chains as plant terms](7_5_erc_obligations.md#sense-chains-as-plant-terms)), never as a second copy. `encoder = <connector>` names the connector whose nets carry the winding part's quadrature encoder; the plant then models the counter timer on those nets as `count = floor(theta_m * per_rev / (2 * pi)) mod per_rev`, counting up for positive `omega_m`, `per_rev` the winding facet's `motor.encoder.per_rev` row (edges per mechanical turn). Edge timing, index and line faults are not modelled and print `not modelled: ..` in the result.
- `unmodelled <set> { <ident>: <kind> on <observable> = <band> source(..) retire: <level> }`: the term grammar is CANON K34, bands per CANON K9, retire rules per CANON K10.
- `valid: { .. };` (the shared `valid:` key form, one key per quantity) is the box the plant claims to represent; an input that drives an observable outside `valid` ends the run `status: failed(outside_valid)`. A plant with no `valid` box is `C53903 plant_valid_missing` (emitter cuprite, board publish).

The sense chain in a plant is the primary plant of every chain that names it (`plant drive_a` in the chain body, [7.5, Sense chains](7_5_erc_obligations.md#sense-chains)); the chain's bridge for the H1 window row is the `bridge` element of that primary plant.

Subject: `cuprite:<board>.<plant>#fit=<n>` (CANON K1), for the example `cuprite:esc_a.drive_a#fit=2`; its composed dynamics are `cuprite:esc_a.drive_a.dynamics#fit=2`, same `#fit`. Each narrowing is an `identify`-produced generation (producer feldspar-stats via `lithos identify`, CANON K8); a fit from fewer than `min_serials` retires nothing (`R26331 fit_serials_short`, CANON K17). Any semantic edit to the plant body at an existing `#fit` is `R26333 plant_edit_same_fit` (kernel, CANON K7). A structure change inside a `#fit` chain is refused (`R26329 structure_change_in_fit_chain`): a switched bridge is a new subject `drive_a_sw` with `drive_a_sw encloses drive_a within(<eps>)`. Bench scopes `dyno_article`, `gate_timing`, `fault_inject` are article scopes (CANON K10); a rig scope on any term of a plant is refused `R26327 widening_unretirable`.

### fidelity participation

cuprite never authors `fidelity`. The kernel derives `fidelity` from the set of `(model subject, #fit, rate contract)` a run read; cuprite supplies for each plant: subject, `#fit`, and its rate contract `(step, hold, edge_res)`. For the averaged bridge `edge_res = 1/f_pwm`; for a switched bridge the v0 default is `edge_res <= t_dead_ctl.min / 4` `source(inference: four samples per dead time resolve the switching edge inside the dead band)`; a board may author a different `edge_res` with its own source, and it enters `fidelity` as any contract field does. Derived `omits` and `covers` follow CANON K34 by term ident: an averaged-only run omits `dead_time_distortion`, so `requires .. at fidelity covers [dead_time_distortion]` refuses it with `T50405 fidelity_requirement_unmet`.

### Edges

Edges: CANON K4 (the complete table; cited, not restated). Cycle check: a plant reads `dynamics`, never `thermal_load` (cuprite-internal) or a fluorite shaft power (no such edge exists); thermal coupling to the winding resistance goes through the `param` term `r_winding_temp` with `retire: identify(thermal_run)`, not a carry, so no carry loop forms (CANON K36).

## Fidelity of analog models

Coarseness is a relation between models plus `unmodelled` widening, never a label. Port tags `.abstract | .behavioral | .accurate` on co-simulation ports are documentation only.

Analog ladder for one drive (each rung a subject; each arrow an `encloses within(<eps>)` row whose eps is the listed terms):

| Rung subject | Represents | Typical omits | Producer |
|---|---|---|---|
| `drive_a` (averaged dq) | winding, back-EMF, averaged bridge, bus RC, sense terms as bands | `dead_time_distortion`, `switching_ripple`, switching-loss transients | cuprite kernel (inline ODE via regolith dynamics) |
| `drive_a_sw` (switched, v0.5) | per-edge bridge, dead time, CSA settle as delay | parasitic ringing, EMI | cuprite kernel or the SPICE producer (above) |
| `drive_a_spice` (v0.5) | transistor level from vendor models | thermal coupling | SPICE producer `trace` |

Evidence: the moteus simulation models CSA settling, phase-current noise and the bus RC for regeneration ([A] mjbots/moteus@7174925 (2026-05-07: sim: model DRV CSA settling-time and baseline phase-current noise); [A] mjbots/moteus@49eccf6 (2026-04-04: add dynamic bus voltage model for regen over-voltage simulation)), a worked SIL layer between the ideal model and HIL. Datasheet numbers and empirically derated numbers are both kept, each with its source; nothing is padded silently.

`encloses within` from `drive_a_spice` to the averaged rung is checked over the `valid` box by the regolith checker (`R26323 encloses_counterexample` on a counterexample; an eps term the relation does not account for is `R26324 eps_unaccounted`).

Tiers: the plant composer with the averaged rung is v0; the switched rung `drive_a_sw` and the chopper and regeneration bench closure are v0.5 ([7.21](7_21_v0_cut_and_tiers.md)).

Up: [cuprite index](README.md) | Prev: [7.12 Single-source netlist, Supply and select](7_12_netlist_demand_select.md) | Next: [7.14 PCB intent and layout check](7_14_pcb_intent_layout.md)
