Up: [2. Boundaries](README.md) | Prev: [2. Boundaries](README.md) | Next: [2.2 Ownership table](2_2_ownership_table.md)

# 2.1 The model in one page

Status: current

**Three homes.** Every concept, routine or value has exactly one owner (the kernel or one product); a carry is not an owner but the form an owned fact takes when it crosses, so a fact can be both a product's and a carry. Ask the tests in this order.

| home | test | what lives there |
|---|---|---|
| kernel (regolith) | If two products each implemented this, could they disagree on a value that enters a proof? | meaning: number model, literal grammar, units and kinds, the type spine, bands, the carry format and its four hash names (CANON K8), the kind registry, the obligation spine and ledger join, checkers, pinned numeric routines, record schemas, the term grammar (CANON K34). Never data rows, never a front end (the part of a product's compiler that reads its own source language). |
| product | Which product's source would a human edit to change this fact? | that product's facts: the pin map (cuprite), the register map (galena), the task graph (quartzite), the tolerancing standard (hematite), the medium formulation (fluorite). |
| carry | Does this fact cross a product boundary, or is it not computable inline by its owner? | one file per carry id `(subject, name)` in the one regolith format: `board_netlist`, `conductances`, `power_modes`, `cuprite:esc_a.part_temp.q[0]`, `fluorite:esc_cooling.proof.thermal_intent.part_temp.q[0]`. |

**Shared forms have one owner.** A construct several products write has one home and one meaning: `proto` (with its `electrical`, `cycle` and `driver` layers), `wave`, `refines`, `encloses`, `select .. where ..`, `given`, `life`, `drift`, `any_of`, datums, typed mates and `.view` are chapter 3 syntax with regolith meaning ([3. Syntax](../03_syntax/README.md), [4. Regolith](../04_regolith/README.md)); the grade chain is chapter 4, 4.6; the relation and term grammar is CANON K34. Each product may author only its own layer of a shared form and reads the other layers as facts (writing a foreign proto layer is `R10319 proto_layer_foreign`). No product restates a shared form under a private name.

Data packages (material tables, part facets, pump and meter rows, policy packs) are product-owned data in a kernel schema: the schema lives in regolith, the rows live in magnetite packages pinned by hash and are named inside every carry that read them as `(package@hash, row_id)` (CANON K39, K66). No compiler and no kernel ships a number.

**One carry, three roles.** Every cross-product transfer is the same item: a carry of a registered kind (`Kind@n`, CANON K8; an unregistered kind is `R00803 kind_unregistered`), the same `.lart` file, the same hashes, the same `use`, the same type check, the same edge rule, the same posture vocabulary. The role adds exactly one restriction each:

| role | carries | written by | the one role-specific rule |
|---|---|---|---|
| `value` | a datum some product, producer, bench or instrument computed, or a hand file standing in for one | the exporting compiler, a feldspar producer, `lithos identify` or the bench runner (as records; the CLI writes the file) | the only role that has a request and a `computed_from` list (CANON K36), so the only role that can be stale, locked, rebound or adopted; its exporter never reads it back (`R26203 exporter_reads_own_value`) |
| `intent` | an authored statement others rely on: an obligation row (`Obligation@1`, CANON K8), an authored plant (`Plant@1`); its bounds may include values the owner computes inline from its own sources (CANON K61); an exported `require` is intent; it takes `source` when it states an authored limit (cuprite 7.3a requires one on a keyworded row) | the owner's user, by hand, with `source`, or the owner's compiler from its own sources (the K6b `dead_time` row) | has no `computed_from` and reads no `use`d carry (`R26201 intent_reads_use`), so it is a node with no in-edges in the CANON K36 graph; this is what cuts every physical feedback loop into a DAG (directed acyclic graph) |
| `proof` | the outcome of proving an obligation another product exported (`Proof@1`, CANON K8) | the proving compiler stage, from `require .. proves ..` or from a row the stage proves; never by hand (`R26204 proof_hand_written`) | read only by the ledger join in `lithos check`; no product compiler imports it (`R26202 product_reads_proof`); stale by CANON K32, re-derived by every `check` by CANON K33 |

Compilers, producers and the bench runner return records; every file under `derived/` and `.lithos/run/` is written through the one writer crate `lithos-io` (by the `lithos` CLI, and by a product's `build` verb for its image and `build_report`) ([10. Tools](../10_tools/README.md)).

**One-way edges.** A carry moves only along a route listed in the edge table (2.4.7, which presents CANON K4 plus the base routes); a `use` over any other route is `R26001 no_edge`. Two products may exchange carries in both directions (cuprite and quartzite, cuprite and galena, cuprite and hematite, cuprite and fluorite, hematite and fluorite, quartzite and fluorite); what must not exist is a cycle among carry ids. The one cycle graph is CANON K36: nodes are carry ids, edges come only from each value carry's `computed_from` list, and a cycle is `R26205 carry_cycle`. Every physical feedback loop is broken by exactly one `intent` carry (the electro-thermal loop by `part_temp`, the shaft-power loop by `drive_limit`) or by an authored value with `computed_from: []` (galena's `interface`).

**The join belongs to no product.** Anything that needs two products' outputs side by side (the obligation ledger, the cycle check, staleness of proofs, facet consistency, re-derivation in every `check`) runs in `lithos check`, implemented once as regolith `obligation` library calls (CANON K3 absence rule, K32, K33, K36). A compiler sees only its own sources, the carries it `use`s (or reads by a pinned read form, below), its part facets and regolith. Two pinned read forms are a `use` in every respect (the twelve checks of 2.4.6 run on them): quartzite `plant <n> = <subject>#fit=<k>;` and cuprite `compose <n> = <subject>#fit=<k>;`; a `Plant@1` may compose pinned `Dynamics@1` carries by name (CANON K4), and the composed result is the value carry `dynamics`, which lists them in `computed_from`. A plant input port binding (`input u: duty_abc from quartzite:esc.current.pwm`) is a binding, not a carry (CANON K4 footnote) (decision N14-L209).

**Inline if and only if U and T.** A routine runs inside a compiler only if its spec fixes one exact output (U, uniqueness) and its step count is bounded before evaluation (T, termination). Otherwise it is a producer: an out-of-process tool whose result is a `value` carry and, where possible, re-proved by a kernel checker. Numeric routines whose exact bits must match in every product (expm, interval linear solve, PWL range bounding, root isolation, interval DFT, bounded table interpolation, the Philox RNG, the fluorite constants of CANON K72) are pinned bit for bit in the versioned **regolith numeric profile**; a profile bump stales every dependent `value` carry, and the build profile enters a result's `fidelity` through the `LoweringManifest@1` digest (CANON K1). Posture grades what no checker can prove; it never changes compiler behaviour.

**Who talks to whom.** Every product links regolith (a library, not a carry). The product-pair summary below lists the routes; the full table with schema versions, conditions, CANON rows and hash rules is 2.4.7.

| from -> to | value carries | intent carries | proofs that return |
|---|---|---|---|
| cuprite -> quartzite | `board_netlist`, `pin_map`, `power_modes`, `supply_event`, `sense_chain`, `duty_max_allowed`, `DriverConfig@1`, `dynamics` | `plant`, `duty_max`, `dead_time`, `hard_fault`, `heartbeat`, `progress` rows; named exports (`never_both`, `arbitrated_by`, `battery_life`) | quartzite -> cuprite: `settle_window`, `dead_time`, `panic_path`, `heartbeat_ceases`, `regen_latency`, named-export proofs |
| cuprite -> galena | `board_netlist`, `pin_map`, `power_modes`, `sense_chain`, `duty_max_allowed`, `DriverConfig@1` | `plant` (through `discrete_plant`), `duty_max`, `dead_time`, `hard_fault` rows, the bounds of `heartbeat`; named exports | galena -> cuprite: `settle_window`, `dead_time`, `panic_path`, named-export proofs |
| galena -> cuprite | `interface`, register values (`t_dead_ctl`, `t_after_valley`, `t_sample`), `regset.<part>` | `clock_demands`, `io_timing` | -- |
| quartzite -> cuprite | register values (`t_dead_ctl`, `t_after_valley`, `t_sample`), `regset.<part>` | -- | (see the first row) |
| galena -> quartzite | `regmap`, `memmap`, `fsm_table`, `irq_lines`, `bus_proto`, `device_model`, `t_sample`, `interface` | -- | -- |
| cuprite -> hematite | `board_mech`, `cable_mech`, `system_mech` | -- | -- |
| hematite -> cuprite | `dynamics`, `mech_intent` | -- | -- |
| cuprite -> fluorite | -- | `part_temp`, `drive_limit` rows | fluorite -> cuprite: `thermal_intent` per row |
| fluorite -> cuprite | `dynamics` (pump load) | -- | (see the row above) |
| hematite -> fluorite | `conductances`, `mass_props` | `part_temp` rows | fluorite -> hematite: `thermal_intent` per row |
| fluorite -> hematite | `surge_cases`, `pressure_envelope`, `thermal_result` (views only) | -- | (see the row above) |
| fluorite -> quartzite | `instruments` | `speed_sync` row | quartzite -> fluorite: `speed_sync` |
| quartzite, galena, cuprite, hematite, fluorite -> lithos-sim | `sim_image`, `sim_model`, `sim_obligations`, `board_netlist`, `test_access`, `bringup_plan`, `device_model`, `dynamics`, `supply_event` | `plant` | -- |
| feldspar, `lithos identify`, bench runner, external evidence adapters -> requester | producer results, `Fit@1`, bench `TestResult@2`, adapter reports | -- | -- |
| every compiler -> lithos CLI | `build_report`, every record | -- | every proof (the ledger is the only reader) |
| lithos CLI -> every compiler | the release record `ledger@release=<selector>` (a gate, never a build input, CANON K33) | -- | -- |

Nothing reads a quartzite value carry except cuprite (register values and `regset`, CANON K2, K4) and the simulator; everything else quartzite sends across a boundary is a `proof`. A fluorite event, state or speed is a fluorite case axis, never a quartzite mode (CANON K71).
