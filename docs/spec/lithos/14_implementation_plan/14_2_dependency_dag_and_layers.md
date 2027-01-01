# 14.2 Dependency DAG and layers

Status: current

Up: [14 Implementation plan](README.md) | Prev: [14.1 Repository and crates](14_1_repo_and_crates.md) | Next: [14.3 Work breakdown](14_3_work_breakdown.md)

## 14.2.1 Build-order layers

The crate graph of 14.2.2 is the authored text. A layer is derived from it: a node with no workspace dependency is in L0, any other node is one layer above its highest dependency. The `crate-layers` fence below is the output of `tools/layer_lint.py --print`, and the lint fails when it differs (N14-L211). No other section assigns a layer number; a layer number written anywhere else is informative and loses to this fence.

```crate-layers
L0  regolith-num  regolith-diag  lithos-protocol
L1  regolith-units  regolith-hash  regolith-elem  lithos-conformance
L2  regolith-uncertain  regolith-syntax  regolith-store  regolith-rng
L3  regolith-structured  regolith-records  regolith-time  regolith-carry
L4  regolith-profile  regolith-sym  regolith-proto  regolith-sched  regolith-scenario  regolith-query  regolith-tir  regolith-solve  lithos-io  magnetite
L5  regolith-lti  regolith-lsp
L6  regolith-network  regolith-checkers
L7  regolith-obligation  sim  feldspar-stats  feldspar-net  feldspar-cad  feldspar-mech  feldspar-fea  feldspar-tol  feldspar-alloc  feldspar-media  feldspar-trace  feldspar-lti  feldspar-linalg  feldspar-sym  feldspar-cfd
L8  quartzite  galena  cuprite  hematite  fluorite  lithos-cli
```

A layer is a build-order fact, not a rank: `lithos-conformance` sits in L1 because it links only `regolith-diag` and `lithos-protocol` (it runs `lithos` as a process), and `lithos-cli` sits beside the products because it spawns them and links none. `examples/` and `conformance/` are data and have no layer.

A group is a set of crates one `group` record of 14.2.2 names. Crates of one group may depend on each other in any acyclic way; the group as a whole has the dependencies of its record. The groups: one per product (the binary and its `<product>-*` crates, in the order its specification lists: [hematite 18](../../hematite/HEMATITE_SPEC_part3.md), [fluorite 11.1](../../fluorite/FLUORITE_SPEC_part3.md)) and the simulator group (`lithos-sim`, `lithos-sim-*`). A producer pack is one crate (IP-2) and has its own `crate` record, so a pack-to-pack link is an unlisted edge.

## 14.2.2 Direct dependencies (the edges)

The `crate-graph` fence below is exhaustive: a normal or build dependency between workspace crates that it does not list fails gate 1. A listed edge a crate does not use is not an error. A dev-dependency may name any workspace crate that does not itself depend, directly or through the graph, on the crate under test (`regolith-uncertain` tests use `regolith-rng`). Dependencies outside the workspace are not listed; `deny.toml` governs them (14.7.3), and the comments name the expected ones.

**Format (read by `tools/layer_lint.py`, `tools/arch_to_grmb.py` and every other tool that needs the graph).** The fence opens with the line ```` ```crate-graph ```` and closes with ```` ``` ````; exactly one such fence exists in `docs/spec/`. Each line is ASCII; `#` starts a comment to end of line; blank lines are ignored. Every other line is one record:

```text
record  := "crate" SP name SP area SP ":" deps
         | "group" SP name SP area SP "=" members SP ":" deps
deps    := "-" | dep (SP dep)*          ; "-" means no workspace dependency
dep     := name | pattern               ; a crate or group name, or a pattern
members := pattern (SP pattern)*        ; the cargo package names the group holds
pattern := name | prefix "*"            ; "*" matches any suffix, only at the end
name    := [a-z0-9-]+                   ; SP is one or more spaces
```

Reading rules, each a gate 1 failure when broken: (1) names are unique across records; (2) a dependency pattern expands over `crate` records only and never to the record itself, and must match at least one; (3) every workspace package (from `cargo metadata`) is either the name of one `crate` record or matched by the members of exactly one `group` record; (4) the package's manifest directory is `crates/<area>/<package>/` (14.1.2); (5) the expanded graph is acyclic; (6) the 14.2.1 fence equals the derived layers, one line per layer, nodes in the order of their records here. A record may name a crate that does not exist yet; the lint reports it as `planned`, not as an error.

```crate-graph
# L0. Externals: regolith-num (bigint, serde), regolith-diag (serde, toml), lithos-protocol (serde). Also toml: regolith-units, regolith-carry, regolith-elem.
crate regolith-num         regolith : -
crate regolith-diag        regolith : -
crate lithos-protocol      lithos   : -
# Kernel. regolith-elem holds the numeric-profile members a band or a variate needs (14.1.3).
crate regolith-units       regolith : regolith-num regolith-diag
crate regolith-hash        regolith : regolith-num
# External: toml (parse, serde) for data/profile_v1.toml (decision N14-L782); no edge to regolith-structured or regolith-uncertain.
crate regolith-elem        regolith : regolith-num
crate regolith-uncertain   regolith : regolith-num regolith-units regolith-hash regolith-elem regolith-diag
crate regolith-syntax      regolith : regolith-num regolith-units regolith-hash regolith-diag
crate regolith-store       regolith : regolith-hash regolith-diag
crate regolith-rng         regolith : regolith-num regolith-hash regolith-elem
crate regolith-structured  regolith : regolith-num regolith-units regolith-uncertain regolith-diag
crate regolith-records     regolith : regolith-num regolith-units regolith-uncertain regolith-diag
crate regolith-time        regolith : regolith-num regolith-units regolith-uncertain regolith-diag
crate regolith-carry       regolith : regolith-num regolith-hash regolith-store regolith-diag
crate regolith-profile     regolith : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-diag
crate regolith-sym         regolith : regolith-num regolith-units regolith-uncertain regolith-structured regolith-diag
crate regolith-proto       regolith : regolith-units regolith-time regolith-diag
crate regolith-sched       regolith : regolith-num regolith-uncertain regolith-time regolith-diag
crate regolith-scenario    regolith : regolith-uncertain regolith-syntax regolith-rng regolith-time regolith-diag
crate regolith-query       regolith : regolith-num regolith-units regolith-records regolith-carry regolith-diag
crate regolith-tir         regolith : regolith-num regolith-units regolith-hash regolith-uncertain regolith-syntax regolith-structured regolith-records regolith-time regolith-carry regolith-diag
crate regolith-solve       regolith : regolith-num regolith-structured regolith-diag
crate regolith-lti         regolith : regolith-num regolith-units regolith-uncertain regolith-structured regolith-profile regolith-sym regolith-diag
crate regolith-lsp         regolith : regolith-syntax regolith-tir regolith-diag
crate regolith-network     regolith : regolith-num regolith-units regolith-uncertain regolith-structured regolith-profile regolith-lti regolith-diag
crate regolith-checkers    regolith : regolith-num regolith-units regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-lti regolith-diag
crate regolith-obligation  regolith : regolith-num regolith-units regolith-hash regolith-uncertain regolith-syntax regolith-records regolith-carry regolith-tir regolith-checkers regolith-diag lithos-protocol
# Workspace crates. magnetite: IP-11, N14-L213 (regolith-carry for the lock type, no writer).
crate lithos-io            lithos   : regolith-hash regolith-store regolith-carry regolith-diag
crate magnetite            lithos   : regolith-hash regolith-carry regolith-diag
# Simulator and producer packs (14.1.5). A pack also links its engine library (external).
group sim                  sim      = lithos-sim lithos-sim-* : regolith-num regolith-units regolith-hash regolith-uncertain regolith-structured regolith-time regolith-rng regolith-scenario regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-diag lithos-protocol
crate feldspar-stats       feldspar : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-checkers regolith-diag lithos-protocol
crate feldspar-net         feldspar : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-checkers regolith-diag lithos-protocol
crate feldspar-cad         feldspar : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-checkers regolith-diag lithos-protocol
crate feldspar-mech        feldspar : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-checkers regolith-diag lithos-protocol
crate feldspar-fea         feldspar : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-checkers regolith-diag lithos-protocol
crate feldspar-tol         feldspar : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-checkers regolith-diag lithos-protocol
crate feldspar-alloc       feldspar : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-checkers regolith-diag lithos-protocol
crate feldspar-media       feldspar : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-checkers regolith-diag lithos-protocol
crate feldspar-trace       feldspar : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-checkers regolith-diag lithos-protocol
crate feldspar-lti         feldspar : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-checkers regolith-diag lithos-protocol
crate feldspar-linalg      feldspar : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-checkers regolith-diag lithos-protocol
crate feldspar-sym         feldspar : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-checkers regolith-diag lithos-protocol
crate feldspar-cfd         feldspar : regolith-num regolith-units regolith-hash regolith-elem regolith-uncertain regolith-structured regolith-carry regolith-profile regolith-sym regolith-solve regolith-lti regolith-network regolith-checkers regolith-diag lithos-protocol
# Products (IP-1): any regolith crate, the protocol, the writer and the read-only resolver.
group quartzite            quartzite = qz quartzite-*  : regolith-* lithos-protocol lithos-io magnetite
group galena               galena    = gln galena-*    : regolith-* lithos-protocol lithos-io magnetite
group cuprite              cuprite   = cup cuprite-*   : regolith-* lithos-protocol lithos-io magnetite
group hematite             hematite  = hem hematite-*  : regolith-* lithos-protocol lithos-io magnetite
group fluorite             fluorite  = flu fluorite-*  : regolith-* lithos-protocol lithos-io magnetite
# CLI and runner. lithos-cli spawns products, packs and lithos-sim as processes (14.2.4).
crate lithos-cli           lithos   : regolith-num regolith-hash regolith-diag regolith-syntax regolith-store regolith-carry regolith-obligation magnetite lithos-io lithos-protocol
crate lithos-conformance   lithos   : regolith-diag lithos-protocol
```

## 14.2.3 Rules (U-D3), each enforced in CI

| Rule | Enforcement |
|---|---|
| R-a. The workspace dependency graph is a subgraph of the `crate-graph` fence of 14.2.2, and that graph is acyclic. | `tools/layer_lint.py` reads `cargo metadata` and the `crate-graph` fence of this file by the format of 14.2.2; a broken reading rule (unlisted edge, cycle, unowned package, wrong manifest directory, or a `crate-layers` fence that differs from its `--print` output) fails gate 1 (14.6.5) |
| R-b. No product crate depends on another product's crates; products meet only through carries on disk and records over `lithos-protocol`. | same lint; the groups are the `group` records of 14.2.2, and no record names another product's group or members |
| R-c. `lithos-io` is the one implementation of every file write; a product `build` writes its image and `build_report` by linking `lithos-io` (closes decision Q133). | `tools/write_lint.py` (gate 1) fails on `std::fs::write`, `File::create`, `OpenOptions`, `fs::rename`, `fs::remove_file` in `crates/*/src/` of every crate except `lithos-io` and the `feldspar-*` packs (a pack writes only under its `--out` directory, 10.5); test fixtures are written from `crates/*/tests/`, which the lint does not read |
| R-d. Regolith crates never depend on a product crate, on `lithos-io` or on `magnetite`. | layer lint: no record of area `regolith` lists a group, `lithos-io`, `magnetite` or `lithos-cli` |
| R-e. `lithos-sim` and `feldspar-*` never link a compiler or the CLI. | layer lint: the `sim` record and every `feldspar-*` record list no product group and not `lithos-cli` |
| R-f. The GPL workspace never appears in the root workspace: not a member, not a dependency, not in `Cargo.lock`. | `cargo deny` licence allow-list (14.7.3); a grep of the root `Cargo.lock` for the adapter crate name |
| R-g. Regolith grows no feature only one product calls: a PR adding a public regolith function names two callers or moves the code to a product crate. | review rule, checked by `tools/trace_lint.py` (every public kernel item cites two IC consumers or a CANON K-rule) |
| R-h. A product word that collides with a kernel word, or with another product's word without a homonym row (3.2), fails the kernel build (U-D16, N14-L216). | `regolith_syntax::merge_words`, called by the crate's `build.rs` over `data/keywords/<letter>.toml`; the same function has a unit test with a colliding pair |
| R-i. No `F64` reading reaches a proof (lithos 4.2; decision N14-L363): `regolith-solve` is a dependency of no crate on a proof path. | layer lint: no record among `regolith-obligation`, `regolith-checkers`, `regolith-uncertain`, `regolith-elem`, `regolith-profile`, `regolith-lti` and `regolith-network` lists `regolith-solve`; a source lint refuses an `f64` or `f32` type in a function of those crates that returns an enclosure. Both checks are specified here and exist in no tool yet |

## 14.2.4 Run-time process graph

Build-time edges are crate links; run-time edges are processes and files:

```
lithos check   -> spawns cup check, qz check, gln check, hem check, flu check   (each: --format records, NDJSON on stdout)
               -> regolith_obligation::join over the records and committed carries
               -> lithos-io writes derived/ and the ledger carry; under --release, the release record
lithos test    -> spawns <prod> test --level sim (compiler-owned proof and sim checks) and lithos-sim (sim, twin)
               -> TestResult@2 and Trace@1 records -> lithos-io
lithos derive | identify -> spawns feldspar-<pack> --request <file.json> --out <dir> -> value carries -> lithos-io
qz build       -> links regolith and lithos-io, lowers to LIR@1, runs the first-party backend and linker (no external compiler), writes image and build_report through lithos-io
gln build      -> emits SV, runs Yosys, nextpnr and ecppack as processes, writes impl_result through lithos-io
lithos-sim     -> spawns verilator / renode models; ci-avr spawns test-only/lithos-sim-simavr over the cosim wire
```

The join lives in `lithos check` only (U-D18); `magnetite` decides nothing. The compiler-to-CLI record protocol, the determinism inputs and caching are [13 Compiler](../13_compiler/README.md); verbs, exit classes, the lock and the producer protocol are [10 Tools](../10_tools/README.md).

## 14.2.5 Why this shape

- The process boundary between `lithos` and each product is the parallelism boundary: products build, test and release independently, and a product's stream is diffable against a golden file.
- A single writer crate (not a daemon) makes "compilers write nothing" implementable: every product binary links the same writer, so the file formats have one implementation.
- An acyclic table lets the lowest crates start with no dependency and lets every product task start against stub crates once the `regolith-tir` shape freezes (14.4.2).
- The numeric-profile members a band or a variate calls (the elementary enclosures, `affine_slope_bits`, the quantiles, the v1 constants) sit in `regolith-elem` below `regolith-uncertain` and `regolith-rng`; the members that need matrices (`expm`, the interval solve, bisection, table interpolation) stay in `regolith-profile` above `regolith-structured`. One profile, two crates, no cycle: a band needs `sqrt` and `exp`, and `expm` needs a matrix of bands.
- The graph is one fence in one grammar so that the layer lint, the grimble code model and any planning tool read the same edges; a second hand-copied edge list (a Python literal, a model file) is a defect that the lint catches by comparing it with the fence.
