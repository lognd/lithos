# 14.2 Dependency DAG and layers

Up: [14 Implementation plan](README.md) | Prev: [14.1 Repository and crates](14_1_repo_and_crates.md) | Next: [14.3 Work breakdown](14_3_work_breakdown.md)

## 14.2.1 Build-order layers

The dependency table of 14.2.2 is the authored text. A layer is derived from it: a crate with no workspace dependency is in L0, any other crate is one layer above its highest dependency. The fence below is the output of `tools/layer_lint.py --print`, and the lint fails when it differs (N14-L211). No other section assigns a layer number.

```
L0  regolith-num  regolith-diag  lithos-protocol
L1  regolith-units  regolith-hash
L2  regolith-uncertain  regolith-syntax  regolith-store  regolith-rng
L3  regolith-structured  regolith-records  regolith-time  regolith-carry
L4  regolith-profile  regolith-sym  regolith-proto  regolith-sched  regolith-scenario  regolith-query  regolith-tir  lithos-io  magnetite
L5  regolith-lti  regolith-lsp
L6  regolith-network  regolith-checkers
L7  regolith-obligation
L8  product groups (qz, gln, cup, hem, flu)   simulator group   feldspar-* (one group per pack)
L9  lithos-cli  lithos-conformance
    (examples/ and conformance/ are data)
```

A group is a set of crates the table names in one row. Crates of one group may depend on each other in any acyclic way; the group as a whole has the dependencies of its row. The groups: one per product (the binary and its `<product>-*` crates, in the order its specification lists: [hematite 18](../../hematite/HEMATITE_SPEC_part3.md), [fluorite 11.1](../../fluorite/FLUORITE_SPEC_part3.md)); the simulator group (`lithos-sim`, `lithos-sim-*`); one per producer pack.

## 14.2.2 Direct dependencies (the edges)

The table is exhaustive: a normal or build dependency between workspace crates that it does not list fails gate 1. A listed edge a crate does not use is not an error. A dev-dependency may name any workspace crate that does not itself depend on the crate under test (`regolith-uncertain` tests use `regolith-rng`).

| Crate or group | Depends on |
|---|---|
| `regolith-num` | (bigint, serde) |
| `regolith-diag` | (serde, toml) |
| `lithos-protocol` | (serde) |
| `regolith-units` | num, diag |
| `regolith-hash` | num |
| `regolith-uncertain` | num, units, hash, diag |
| `regolith-syntax` | units, hash, diag |
| `regolith-store` | hash, diag |
| `regolith-rng` | num, hash |
| `regolith-structured` | num, units, uncertain, diag |
| `regolith-records` | num, units, uncertain, diag |
| `regolith-time` | num, units, uncertain, diag |
| `regolith-carry` | num, hash, store, diag |
| `regolith-profile` | num, units, hash, uncertain, structured, diag |
| `regolith-sym` | num, units, uncertain, structured, diag |
| `regolith-proto` | units, time, diag |
| `regolith-sched` | num, uncertain, time, diag |
| `regolith-scenario` | uncertain, syntax, rng, time, diag |
| `regolith-query` | num, units, records, carry, diag |
| `regolith-tir` | num, units, hash, uncertain, syntax, structured, records, time, carry, diag |
| `lithos-io` | hash, store, carry, diag |
| `magnetite` | hash, carry, diag (IP-11, N14-L213) |
| `regolith-lti` | num, units, uncertain, structured, profile, sym, diag |
| `regolith-lsp` | syntax, tir, diag |
| `regolith-network` | num, units, uncertain, structured, profile, lti, diag |
| `regolith-checkers` | num, units, uncertain, structured, carry, profile, lti, diag |
| `regolith-obligation` | num, units, hash, uncertain, syntax, records, carry, tir, checkers, diag, `lithos-protocol` |
| a product group | any `regolith-*` crate, `lithos-protocol`, `lithos-io`, `magnetite` |
| the simulator group | num, units, hash, uncertain, time, rng, scenario, carry, lti, network, diag, `lithos-protocol` |
| a `feldspar-*` group | num, units, hash, uncertain, structured, carry, profile, sym, lti, network, checkers, diag, `lithos-protocol` (and its engine library, 14.1.5) |
| `lithos-cli` | num, hash, diag, syntax (`fmt`), store, carry, obligation, magnetite, `lithos-io`, `lithos-protocol` |
| `lithos-conformance` | diag, `lithos-protocol` (it runs `lithos` as a process) |

## 14.2.3 Rules (U-D3), each enforced in CI

| Rule | Enforcement |
|---|---|
| R-a. The workspace dependency graph is a subgraph of the table of 14.2.2, and that table is acyclic. | `tools/layer_lint.py` reads `cargo metadata` and the table of 14.2.2 in this file; an unlisted edge, a cycle, or a 14.2.1 fence that differs from its `--print` output fails gate 1 (14.6.5) |
| R-b. No product crate depends on another product's crates; products meet only through carries on disk and records over `lithos-protocol`. | same lint; the groups are the group rows of 14.2.2 |
| R-c. `lithos-io` is the one implementation of every file write; a product `build` writes its image and `build_report` by linking `lithos-io` (closes decision Q133). | `tools/write_lint.py` (gate 1) fails on `std::fs::write`, `File::create`, `OpenOptions`, `fs::rename`, `fs::remove_file` in `crates/*/src/` of every crate except `lithos-io` and the `feldspar-*` packs (a pack writes only under its `--out` directory, 10.5); test fixtures are written from `crates/*/tests/`, which the lint does not read |
| R-d. Regolith crates never depend on a product crate, on `lithos-io` or on `magnetite`. | layer lint |
| R-e. `lithos-sim` and `feldspar-*` never link a compiler or the CLI. | layer lint |
| R-f. The GPL workspace never appears in the root workspace: not a member, not a dependency, not in `Cargo.lock`. | `cargo deny` licence allow-list (14.7.3); a grep of the root `Cargo.lock` for the adapter crate name |
| R-g. Regolith grows no feature only one product calls: a PR adding a public regolith function names two callers or moves the code to a product crate. | review rule, checked by `tools/trace_lint.py` (every public kernel item cites two IC consumers or a CANON K-rule) |
| R-h. A product word that collides with a kernel word, or with another product's word without a homonym row (3.2), fails the kernel build (U-D16, N14-L216). | `regolith_syntax::merge_words`, called by the crate's `build.rs` over `data/keywords/<letter>.toml`; the same function has a unit test with a colliding pair |

## 14.2.4 Run-time process graph

Build-time edges are crate links; run-time edges are processes and files:

```
lithos check   -> spawns cup check, qz check, gln check, hem check, flu check   (each: --format records, NDJSON on stdout)
               -> regolith_obligation::join over the records and committed carries
               -> lithos-io writes derived/ and the ledger carry; under --release, the release record
lithos test    -> spawns <prod> test --level sim (compiler-owned proof and sim checks) and lithos-sim (sim, twin)
               -> TestResult@2 and Trace@1 records -> lithos-io
lithos derive | identify -> spawns feldspar-<pack> --request <file.json> --out <dir> -> value carries -> lithos-io
qz build       -> links regolith and lithos-io, emits C, runs the pinned cc, writes image and build_report through lithos-io
gln build      -> emits SV, runs Yosys, nextpnr and ecppack as processes, writes impl_result through lithos-io
lithos-sim     -> spawns verilator / renode models; ci-avr spawns test-only/lithos-sim-simavr over the cosim wire
```

The join lives in `lithos check` only (U-D18); `magnetite` decides nothing. The compiler-to-CLI record protocol, the determinism inputs and caching are [13 Compiler](../13_compiler/README.md); verbs, exit classes, the lock and the producer protocol are [10 Tools](../10_tools/README.md).

## 14.2.5 Why this shape

- The process boundary between `lithos` and each product is the parallelism boundary: products build, test and release independently, and a product's stream is diffable against a golden file.
- A single writer crate (not a daemon) makes "compilers write nothing" implementable: every product binary links the same writer, so the file formats have one implementation.
- An acyclic table lets the lowest crates start with no dependency and lets every product task start against stub crates once the `regolith-tir` shape freezes (14.4.2).
