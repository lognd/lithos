Up: [2. Boundaries](README.md) | Prev: [2.5 Deciding where a new feature goes](2_5_deciding_where_a_feature_goes.md) | Next: [2.7 Forbidden patterns](2_7_forbidden_patterns.md)

# 2.6 Cross-product flows

Status: current

Each flow is a step table: who produces, who consumes, which carry or obligation crosses (name and schema), the CANON row that governs it, and the hash rule by legend (2.4.7: **hv** value kind, **hb** base value kind, **hi** intent row, **hp** proof). "--" in the consumer column marks a step inside one product. CANON is binding for every cell that cites it.

## Flow 1: board -> FPGA top interface -> firmware

| step | producer | consumer | carry or obligation | CANON | hash |
|---|---|---|---|---|---|
| 1 | galena author | cuprite, quartzite | `interface` (`Interface@1`): ports, roles, IO-standard and drive demands, no pins; `computed_from: []` | K8 | hv |
| 2 | cuprite | -- | each `interface` port binds to a net; pin-function legality and FPGA bank rules (IO standard vs VCCIO) against the part-identity header; a port type that disagrees with the net type is a kind or domain refusal (`R25301 kind_mismatch` family, 2.4.6 check 7) at the `use` site | -- | -- |
| 3 | galena | cuprite | `clock_demands`, `io_timing` (intent; enter cuprite as placeholder parts `generic.crystal` / `generic.ic` and `length_group` rows, cuprite 7.6, 7.17) | K4 | hi |
| 4 | cuprite | galena, quartzite | `board_netlist`, `pin_map` for `cuprite:dev_board@b` (`computed_from` names the `interface` it read) | base | hb |
| 5 | galena | -- / quartzite | `constraints` from `pin_map`, then `rtl_netlist`; the open flow writes `synth_netlist`, `impl_result`; `regmap` per soft block, `memmap` | K4 (`regmap`); base | hv; hb |
| 6 | quartzite | -- | imports the board and the register map (below); names nets, never pins; a board MCU pin listed `nc` requires an unused-pin policy | -- | -- |
| 7 | quartzite, galena | cuprite (ledger) | proofs of `never_both`, `arbitrated_by` | base | hp |
| 8 | lithos CLI | -- | facet consistency over part headers, ledger join, cycle check (CANON K36) | K36 | -- |

```galena
carry interface: Interface role value {
    led0: out bool { io_standard: .lvcmos33, drive: 8mA },
    btn0: in bool { io_standard: .lvcmos33 },
    tx: out bool { io_standard: .lvcmos33 },
    rx: in bool { io_standard: .lvcmos33 },
} source "fpga ICD r1";
```

```quartzite
use cuprite:dev_board@b.board_netlist as board;
use galena:top.uart0.regmap as soc over uart_link;   // uart_link: the bridge's 12.3 bus driver, the MCU UART wired to it (galena 6.8, quartzite 17.2a; decision N14-M214)
```

The MCU is a separate chip, so it reaches the FPGA's map through a bridge in the attached form, not as MMIO ([galena 6.8](../../galena/6_8_register_map.md)). No cycle: `interface -> board_netlist -> pin_map -> constraints` is a chain in the CANON K36 graph, because `interface` has `computed_from: []` and so no in-edge. On a board not designed in cuprite, step 4 is an adopted or hand-written `board_netlist` (posture `authored`, sealed) in the same format.

## Flow 2: thermal obligation round trip (cuprite, hematite, fluorite)

| step | producer | consumer | carry or obligation | CANON | hash |
|---|---|---|---|---|---|
| 1 | cuprite | fluorite | `part_temp.<part>` rows (`Obligation@1`, text `temp(<part>) <= <limit>`; `bounds`: `limit`, `heat` per `power_mode` computed by cuprite at `limit.hi`, `ambient` inlined, `board_heat` per `power_mode`, `ref`, `theta_jp` when `ref: .junction`; `named_carries: []`) | K1, K8, K61 | hi |
| 2 | cuprite | fluorite | `drive_limit.<port>` rows (`Obligation@1`, `shaft_power(<port>) <= <limit>`) when a motor port drives a pump | K61 | hi |
| 3 | hematite | fluorite | `conductances` (`Conductances@1`: per `heat_path` `g`, `bound`, `nodes`, `from`, `to`, `hypotheses`, `origin`, `contact_origins`); `computed_from` = `[cuprite:<board>@<rev>.board_mech]` when a `conduct(pcb, ..)` reads `k_z` | K44, K62 | hv |
| 4 | hematite | fluorite | `mass_props` (`MassProps@1`, `c` for capacitance); `computed_from = [<body>]` | K41, K62 | hv |
| 5 | hematite | fluorite | `part_temp.<part>` rows (`Obligation@1`, `temp(<part>) within <lo>..=<hi>`, `bounds: {limit}`) | K45 | hi |
| 6 | fluorite | -- | a `demand` with `cool:` rows over the imported `part_temp` set and `hold:` rows over the `part_temp` nodes, refined by a `thermal` net; the slots type-check `W` and `W/K` at the `use` site; `boundary.temp_amb` must cover every `bounds.ambient` (`F51103 ambient_uncovered`); a single-cycle flownet solves inline, a parallel one requests `network_op` | K67, K70, K71 | -- |
| 7 | fluorite | cuprite | `Proof@1 thermal_intent` per row, id `fluorite:<system>.proof.thermal_intent.part_temp.<part>`; refuted `C53904 thermal_intent_refuted`, absent `C53905 thermal_intent_unproved` | K1, K3, K60, K61 | hp |
| 8 | fluorite | hematite | `Proof@1 thermal_intent` per `part_temp` row; refuted `H52401 part_temp_refuted`, absent `H52402 part_temp_unproved` | K45, K62 | hp |
| 9 | fluorite | hematite | `thermal_result` (`ThermalResult@1`, views only; a hematite proof position or `evidence` clause reading it is `H51101 fea_in_proof`) | K62, K63 | hv |
| 10 | lithos CLI | -- | joins each proof with its row; a changed `heat`, `limit` or `ambient` republishes the row with a new `expr_hash`, and the same `check` re-derives its proof (K33) | K32, K61 | -- |

```cuprite
require part_temp q: <= 100degC source "FET pad limit, authored";     // one row per q[0..5]
require part_temp drv: <= 105degC source "driver pad limit, authored";
```

```hematite
require part_temp base: -40degC..=85degC source "enclosure ICD r1" proved_by fluorite:esc_cooling at assumed;
carry conductances: Conductances role value { q0_to_base: q0_to_base.conductance(), }   // .. one field per heat_path
```

```fluorite
use cuprite:esc_a@r1.part_temp as ta;
use hematite:esc_box.conductances as k_mech;
use hematite:esc_box.part_temp as pt;

system esc_cooling {
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;                          // proves cuprite:esc_a.part_temp.q[0] .. q[5]
        hold: pt.base at [k_mech.q0_to_base.nodes];  // proves hematite:esc_box.part_temp.base
        sink: boundary.temp_amb;
    }
}
```

Cuprite never reads `thermal_result` or a proof; the CANON K36 graph has no edge from fluorite into any cuprite value, so the loop is cut by the `part_temp` intent. When the net cannot hold the load at the cuprite assumption the refusal is `C53904 thermal_intent_refuted` with its fix on the cuprite side (raise `limit` and accept the larger loss, or lower the part's power state). A `bound: .upper` conductance in the path leaves the row `unproved: conductance_upper(<edge>)` (`F51406 conductance_not_lower`, report). No product iterates electro-thermally inline.

## Flow 3: control gains from a plant model

| step | producer | consumer | carry or obligation | CANON | hash |
|---|---|---|---|---|---|
| 1 | hematite | cuprite | `dynamics` (`Dynamics@1`, `hematite:arm.rotor.dynamics#fit=2`) | K4, K44 | hv |
| 2 | cuprite | quartzite, lithos-sim (both); galena (the plant only) | `plant.arm` (`Plant@1`, `cuprite:arm_drive.arm#fit=2`, composing the rotor by name, pinned) and `dynamics.arm` (`Dynamics@1`, `cuprite:arm_drive.arm.dynamics#fit=2`, `computed_from` = the rotor `dynamics` and the plant) | K1, K4, K8 | hi; hv |
| 3 | quartzite | -- | requests gains with a producer call bound by `derived` (below); the compiler builds the request from evaluated, unit-normalized arguments and looks for `derived/quartzite/app/attitude/k.gains.lqr.lart`; missing -> `Q00807 carry_missing`, stale -> `R26005 carry_stale` (4.8) | -- | -- |
| 4 | feldspar control pack (v0.5) | quartzite | `gains.lqr` (`mat<[N*m/rad], 1, 2>`, subject `quartzite:app.attitude.k`) written by `lithos derive` in DAG order | base | hb |
| 5 | quartzite | -- | re-runs the checkers (Riccati residual, closed-loop stability certificate) and type-checks `k`; verified claims are usable as proofs, unverified ones carry their posture grade | -- | -- |
| 6 | lithos identify | cuprite | `fit` (`Fit@1`, `cuprite:arm_drive.arm.fit`) from bench traces; a new generation `#fit=3` that every read site must pin to see | K1, K5, K17 | hv |

```quartzite
use cuprite:arm_drive.arm.dynamics#fit=2 as arm;
const k = derived std.control.lqr(arm.plant, Q: diag([10, 1]), R: 1);
```

`derived` is required on every producer call (on a total function the report says `inline-able`). In v0 the control pack is not shipped: the gain is a hand file sealed with `lithos seal` (posture `authored`), checked by the same checkers. Hematite dynamics never reach quartzite directly (`R26001 no_edge`); cuprite composes and republishes them.

## Flow 4: one proto, three layers

| step | producer | consumer | carry or obligation | CANON | hash |
|---|---|---|---|---|---|
| 1 | cuprite, galena, quartzite | -- | one proto file holds the bus: cuprite writes its `electrical` layer (levels, pull-ups, rise times), galena its `cycle` layer (faces, rules, `transactions` as cycle sequences, one `wave` literal per transaction), quartzite its `driver` layer (`speaks`, `recovery`, errata `over silicon_rev`); a product writing another product's layer is `R10319 proto_layer_foreign` | -- | -- |
| 2 | cuprite | quartzite, galena, lithos-sim | edge ports typed by the proto (`port j1: Power.dc.in { .. }`, `port spi0: Spi { .. }` from `std.ports`) inside `board_netlist` | base | hb |
| 3 | galena | quartzite, lithos-sim | the cycle layer as `bus_proto`, the block's model actions as `device_model` | base | hb |
| 4 | quartzite | -- | `speaks` the proto: driver traces must be included in the proto's `transactions` (the registered `speaks` refinement relation), checked by BMC, posture `simulated(bmc, depth: k)`, grade `estimated`, unless a kernel-rechecked certificate makes it `proved`; a call sequence that violates a model action's guard is a quartzite error citing the galena model | -- | -- |
| 5 | lithos-sim | -- | builds `twin(model)` peripherals from `device_model` and `sim_model`, and runs galena `sim` on the IR evaluator (`twin(impl)` from v0.5; decision GA-55); nobody hand-writes a twin | base | -- |

## Flow 5: battery life through the ledger

| step | producer | consumer | carry or obligation | CANON | hash |
|---|---|---|---|---|---|
| 1 | cuprite | quartzite | named export `require battery_life: battery_life(<port>) >= <dur> proved_by ..;` with `power_modes` carrying per-mode rail states and per-part current bands, each with source, and the cell `capacity` on the port, which travels in the `board_netlist` edge ports | base; K8 (`PowerModes@1`) | hi; hv |
| 2 | quartzite | -- | `energy.draw.over` charges the cell-port current bands (`j1.i_draw`) over the mission profile quartzite authors (quartzite 27.1), bounded by `budget.energy` (`budget { mission: .., energy: board.<port>.capacity }`), with `budget.mission >= <dur>` and "`budget.energy` is the `capacity` of the export's port" as side conditions | -- | -- |
| 3 | quartzite | cuprite (ledger) | `Proof@1` that proves `battery_life`; it records `mission` and `energy_source` as the resolved path of the export's port, not the program's alias | K8, K32 | hp |
| 4 | lithos CLI | -- | checks the side conditions at the join (`R26309 proof_proposition_mismatch` if one fails) and records `mission_ok` and `energy_port_ok` in the ledger row, never in the carry | -- | -- |

Cuprite reads nothing from quartzite; the ledger joins the two, so the graph stays a DAG.

## Flow 6: carry lifecycle

One lifecycle for every carry; the role decides which steps apply. The lock file is CANON K21; staleness of proofs is CANON K32; re-derivation in every `check` is CANON K33.

| step | value | intent | proof |
|---|---|---|---|
| produce | `lithos derive` (producer), the exporter's build (`= expr`), `lithos identify` (`Fit@1`) or `lithos bench run` (measured); the CLI writes the file; a failed run is written with `status: failed` and typed diagnostics | the author edits the source; the compiler returns the record and the CLI writes the file | the proving stage returns it every build |
| consume | integrity, freshness, verification, type, every build | integrity, type, every build | integrity, grade, staleness; ledger only |
| stale | when the value-level request changes (renames and comments do not) | never itself; an edit changes the row's `expr_hash` and K8 `hash`, so the same `check` re-derives every proof on it (K32 (a)) and every value that lists it | when its stored `request_hash` differs from the one recomputed from what it `proves` and its current inputs (`R26310 proof_stale`, K32) |
| lock | a `[locked]` line of `lithos.lock` pins a value carry at its K8 hash; plain `derive` never selects it (`R26005 carry_stale` when stale); only `derive --relock` (`<subject>` or `--stale`) regenerates one and prints the semantic diff; `lithos lock` and `unlock` create and drop `[locked]` lines, `derive --relock` and `rebind` (of a locked subject) move one; `lithos test --accept` moves the line of a golden; the `[computed]` section is advisory for plain `check` and checked under `--release` (K21); a measured carry is never locked, it is sealed and signed | not applicable | not applicable; a prover's lock on a carry listed in the row's `named_carries` is ignored at release (K32 (b), K33) |
| rebind | `lithos rebind <subject>`, only `claim_mode: satisfies`: keep values, recompute the request, re-run checkers, set `origin: rebound` with `rebound_from:` or refuse | not applicable | not applicable |
| hand files | `lithos seal <file>` vouches for a hand-written or measured file; `lithos adopt <subject>` makes a machine carry authored (`origin: adopted`, `adopted_from:`) | not applicable (intent is source, not a hand file) | forbidden (`R26204 proof_hand_written`) |
| merge conflict | keep either side; stale by construction; re-derive | resolve the source, rebuild | rebuild |
| version bump | exact producer and profile versions are in `request_hash`; bumping stales dependents; an engine change is CANON K20 | none | re-derived (K33) |
| release | read at its current or locked generation | read at its current generation | re-derived by every `check`, in every mode; a `Proof@1` file in the tree outside `.lithos/` is `R26204 proof_hand_written` (K33) |

The compiler never runs a producer and behaves identically for locked and unlocked carries. Use locks for released board revisions, certified builds, expensive runs and non-bit-stable producers. A released cuprite revision is always locked; changing it means a new revision or an explicit relock. Never hand-merge a body.

## Flow 7: panic path and heartbeat (CANON K37)

Ownership: cuprite owns both rows and their bounds (`t_bridge_off_max`, `t_hb_max`, `t_hb_hold_off`, authored board intents with `source`); the prover of row 1 is the bridge's K6a commit owner; the prover of row 2 is quartzite's `watchdog` line; the heartbeat net is a cuprite net, not a carry; galena's `interface` marks the beat input `role: heartbeat`. In v0 every bridge of a board has the same commit owner (`C53812 mixed_commit_owner_unsupported`).

| step | producer | consumer | carry or obligation | CANON | hash |
|---|---|---|---|---|---|
| 1 | cuprite | the K6a commit owner | `hard_fault` row (CU-B2 row 1, `Obligation@1`, `require hard_fault: bridge_off within t_bridge_off_max`, `bounds: {t_bridge_off_max}`) | K1, K8, K37 | hi |
| 2 | cuprite | quartzite; galena (bounds only) | `heartbeat` row (CU-B2 row 2, `beats(board.<net>) { interval <= t_hb_max, hold_off >= t_hb_hold_off }`) when row 2 is due: PWM is RTL and the board binds an MCU pin to the bridge's heartbeat net (a due row that is absent is `C53810 heartbeat_row_missing`; a row on another net `C53811 heartbeat_net_unbound`) | K37 | hi |
| 3 | quartzite (MCU-timer PWM) | cuprite (ledger) | `Proof@1 panic_path` on row 1: panic prologue break, lockup route, or IWDG fallback, each bound against `t_bridge_off_max` | K4, K37 | hp |
| 4 | galena (RTL PWM) | cuprite (ledger) | `Proof@1 panic_path` on row 1 from the `std.heartbeat_watchdog` trip band; `Proof@1.inputs` names row 2, whose bounds it reads; it reads no proof and no quartzite value (`G70301 safe_off_unproved` on a missing safe-off proof) | K4, K37 | hp |
| 5 | quartzite (RTL PWM) | cuprite (ledger) | `Proof@1 heartbeat_ceases` on row 2 (`2 * d_hb + hb_jitter <= t_hb_max`; `startup >= t_hb_hold_off`; no beat after panic or lockup) | K4, K37 | hp |
| 6 | lithos CLI | -- | refuted `C53807 panic_path_slow` or `C53809 heartbeat_contract_unmet` (emitter the prover); absent `C53808 panic_path_unproved` (emitter kernel ledger join; an `unproved:<what>` proof prints `<what>`, e.g. `no_watchdog_line`) | K3, K37 | -- |

## Flow 8: ADC sample window and dead time (CANON K2, K6)

| step | producer | consumer | carry or obligation | CANON | hash |
|---|---|---|---|---|---|
| 1 | the K6a commit owner (quartzite for an MCU timer, galena for RTL PWM) | cuprite | `board.<bridge>.t_dead_ctl`, `board.t_after_valley` (`Register@1`) | K1, K2, K6, K8 | hv |
| 2 | the ADC owner (quartzite for an MCU ADC, galena for an RTL ADC) | cuprite; the prover when it is not the ADC owner | `board.<chain>.t_sample` (`Register@1`), only for a chain with a window row | K2, K4 | hv |
| 3 | cuprite | quartzite, galena | `board.<chain>.duty_max_allowed` (`DutyMaxAllowed@1`; `computed_from` = the three registers, the `SenseChain@1`, the `PowerModes@1`, the current `Fit@1`) | K2, K8 | hv |
| 4 | cuprite | the K6a commit owner | `require duty_max <= board.<chain>.duty_max_allowed` (`Obligation@1`, `named_carries: [board.<chain>.duty_max_allowed]`) and the derived `dead_time` row per bridge (`named_carries: [board.<part>.driver_config]`, the FET corners and `margin` in `bounds`) | K2, K6, K8 | hi |
| 5 | the K6a commit owner | cuprite (ledger) | `Proof@1 settle_window` (refuted `C53701 current_sampled_early`, absent `C53724 settle_window_unproved`); `Proof@1 dead_time` (refuted `C53703 dead_time_short`, absent `C53722 dead_time_unproved`) | K2, K3, K6 | hp |

A writer that derives a register from `duty_max_allowed` closes a value cycle (`R26205 carry_cycle`, CANON K36). A reader that authors a `SenseChain@1` or `DutyMaxAllowed@1` value is `C53706 sense_fact_restated`; a `DriverConfig@1` field, `C53710 driver_setting_restated` (CANON K3).

## Flow 9: pumps across cuprite, fluorite and quartzite (CANON K61, K64, K65)

| step | producer | consumer | carry or obligation | CANON | hash |
|---|---|---|---|---|---|
| 1 | cuprite | fluorite | `drive_limit.<port>` (`Obligation@1`, the shaft power band cuprite designs the motor port to) | K61 | hi |
| 2 | fluorite | cuprite (ledger) | `Proof@1 thermal_intent` on the row, from the `power: <alias>.<port> at <pump>` demand row of the pump whose `shaft:` names the port (`F50502 shaft_port_unbound` otherwise); refuted `C53904 thermal_intent_refuted` | K61 | hp |
| 3 | fluorite | cuprite | pump `dynamics` (`Dynamics@1`, `fluorite:<system>.<pump>.dynamics#fit=<n>`: `load_torque(omega)`, inertia); cuprite composes it by name (`compose load = fluorite:<system>.<pump>.dynamics#fit=<n>`) | K64 | hv |
| 4 | fluorite | quartzite, lithos CLI | `instruments` (`Instruments@1`), bound to quartzite probes by name and to the commissioning sheet | K65 | hv |
| 5 | fluorite | quartzite | `speed_sync` (`Obligation@1`, one per parallel list, `<p_1>.speed == <p_2>.speed [== ..] in_modes [<modes>]`) | K65 | hi |
| 6 | quartzite | fluorite (ledger) | `Proof@1 speed_sync` (refuted `F50607 speed_sync_refuted`, absent `F50608 speed_sync_unproved`) | K3, K65 | hp |

Shed load is a cuprite `power_mode`; pump events and states are fluorite case axes.
