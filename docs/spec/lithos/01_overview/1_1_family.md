# 1.1 The family in one picture

Status: current

Up: [chapter 1 index](README.md) | Prev: [chapter 1 index](README.md) | Next: [1.2 Design values](1_2_design_values.md)

```
                         regolith  (kernel: numbers, units, kinds, type spine, bands,
                             |      carry format and hashing, obligation spine, numeric profile)
                             |
     +-----------+-----------+-----------+-----------+-----------+
     |           |           |           |           |           |
 quartzite    galena      cuprite     hematite    fluorite    calcite
 firmware     HDL/FPGA    boards      mechanics   fluids,     (letter A and
 (qz, .qz)    (gln, .gln) (cup, .cup) (hem, .hem) thermal     extension .cal
                                                  (flu, .flu) reserved; no spec)

     lithos CLI (join, ledger, derive, lock, release record; links magnetite)
     lithos-sim (simulator: sim and twin levels)
     feldspar packs (out-of-process math producers)
     std data packages (materials, media, tables, policy, std.control)
```

Legend: join: read every product's results and write one ledger; ledger: the table `lithos check` writes of every claim with its outcome and grade; producer: a program that computes a carry by search or numerical method, never run by a compiler; carry: one typed, hashed file that moves one design fact from the product that owns it to a reader. Every word has a row in [1.5](1_5_words_met_early.md).

| Product | Binary | Code letter | What it is for | Specification |
|---|---|---|---|---|
| regolith | none (the `regolith-*` crates) | `R` | the shared kernel: the number model, units and kinds, the type spine, bands, the carry format and its hashes, the obligation spine and ledger join, checkers, the pinned numeric profile, the symbolic (`sym`) and linear-systems (`lti`) toolboxes, the diagnostic registry | [lithos chapter 4](../04_regolith/README.md); shared rules in [CANON](../registry/CANON.md) |
| quartzite | `qz` | `Q` | firmware for microcontrollers: tasks with derived priorities, typed sensors and handles, budgets, supervision, persistent storage; builds the image with its own backend and linker, no external compiler | [quartzite](../../quartzite/README.md) |
| galena | `gln` | `G` | FPGA logic: clock domains are types, crossings are explicit primitives, register maps are one source; emits a normative galena IR and a SystemVerilog view; first-party open flow (Yosys, nextpnr, ecppack) for Lattice ECP5 | [galena](../../galena/README.md) |
| cuprite | `cup` | `C` | board design: netlist, typed part facts (facets), rails, power modes, ERC obligations, sense chains, the board's plant for drives | [cuprite](../../cuprite/README.md) |
| hematite | `hem` | `H` | mechanical design: datum skeletons bound to imported STEP bodies, tolerancing, fits, stacks, mates, heat paths, strength checks | [hematite](../../hematite/README.md) |
| fluorite | `flu` | `F` | fluid networks and thermal networks: demands, flownets, media with property envelopes, operating points, thermal nets | [fluorite](../../fluorite/README.md) |
| lithos CLI | `lithos` | `M` (workspace), `T` (tests) | the workspace join (`lithos check`), derive, lock, seal, adopt, rebind, test orchestration, views, release record, keys; magnetite (package format, manifest, hash pinning) is a library inside it | [lithos chapter 10](../10_tools/README.md), [chapter 11](../11_testing/README.md) |
| lithos-sim | `lithos-sim` | `T` | the simulator: `sim` and `twin` test levels, the co-simulation master; backends `host` and `verilator` in v0 | [lithos chapter 11](../11_testing/README.md) |
| feldspar packs | `feldspar-stats`, `feldspar-net` (v0, toolchain 0.1); `feldspar-cad`, `feldspar-mech`, `feldspar-fea`, `feldspar-media`, `feldspar-trace` (v0, toolchain 0.2); `feldspar-lti`, `feldspar-linalg`, `feldspar-tol`, `feldspar-alloc` (v0.5); `feldspar-sym`, `feldspar-cfd` (later); the pack of each producer id is lithos 14.1 (IP-2) | `P` | out-of-process math producers (fits, operating points, eigenvalue and Riccati solves, FEA, heuristic symbolic search), each answering the one producer protocol | [lithos chapter 10](../10_tools/README.md) |
| std data packages | `packages/std.*` | -- | data rows pinned by hash: `std.materials`, `std.media`, `std.tables`, `std.process`, `std.pumps`, `std.meters`, `std.instruments`, `std.policy.*`, `std.control` (the controller library: a regolith-checked specification of its types and update laws, decision U-D58), `std.tol.iso`, `std.fasteners`, `std.fittings` and `std.valves` | [lithos chapter 10](../10_tools/README.md) |

Not in the family, by decision: calcite (reserved only); graphite, a viewer that would render `.view` sidecars and view records (the sidecar format and view records are the whole view surface); a symbolic-engine product or REPL (regolith `sym` and the `feldspar-sym` producer cover the need); a package registry with network transport (packages are directories; registry later). Each is a tier statement in [1.4](1_4_tiers.md), not a hole.

Every product is a front end over the same kernel: one lexical grammar and one declaration grammar ([lithos chapter 3](../03_syntax/README.md)), one carry form, one obligation spine, one diagnostic format (`<code> <slug>`, a code always printed with its slug). No product crate depends on another; products meet only through carries on disk and records over the one wire schema. [Chapter 2](../02_boundaries/README.md) fixes who owns which fact and which carries may cross which edge (CANON K4).

Up: [chapter 1 index](README.md) | Prev: [chapter 1 index](README.md) | Next: [1.2 Design values](1_2_design_values.md)
