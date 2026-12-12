# 14.2 Dependency DAG and layers

Up: [14 Implementation plan](README.md) | Prev: [14.1 Repository and crates](14_1_repo_and_crates.md) | Next: [14.3 Work breakdown](14_3_work_breakdown.md)

## 14.2.1 Build-order layers

A crate may depend only on crates of a strictly lower layer. Within a layer there is no dependency.

```
L0  regolith-num  regolith-diag  regolith-rng  lithos-protocol
L1  regolith-units  regolith-hash  regolith-time
L2  regolith-uncertain  regolith-syntax  regolith-records  regolith-store  regolith-proto
L3  regolith-profile  regolith-sym  regolith-structured  regolith-carry
L4  regolith-lti  regolith-network  regolith-checkers  regolith-tir  regolith-sched  regolith-query  regolith-scenario
L5  regolith-obligation  regolith-lsp  lithos-io  magnetite
L6  qz + quartzite-*   gln + galena-*   cup + cuprite-*   hem + hematite-*   flu + fluorite-*
    lithos-sim  lithos-sim-renode  lithos-sim-verilator   feldspar-*
L7  lithos-cli  lithos-conformance
    (examples/ and conformance/ are data, built by L7 binaries)
```

Product-internal crates (`hematite-tol`, `fluorite-thermal`, ...) sit in L6 with their binary and may depend on each other inside one product group, in the order their product specification lists ([hematite 18](../../hematite/HEMATITE_SPEC_part3.md), [fluorite 11.1](../../fluorite/FLUORITE_SPEC_part3.md)); the group as a whole obeys every L6 rule below.

## 14.2.2 Direct dependencies (the edges)

| Crate | Depends on |
|---|---|
| `regolith-num` | (bigint, serde) |
| `regolith-diag` | (serde, toml) |
| `regolith-rng` | (none) |
| `lithos-protocol` | (serde only) |
| `regolith-units` | num |
| `regolith-hash` | num (exact decimals in the canonical projection) |
| `regolith-time` | num |
| `regolith-uncertain` | num, units |
| `regolith-syntax` | units (unit tokens in literals), diag |
| `regolith-records` | units, diag |
| `regolith-store` | hash |
| `regolith-proto` | units, time |
| `regolith-profile` | num, uncertain |
| `regolith-sym` | num, units, uncertain |
| `regolith-structured` | num, units, uncertain |
| `regolith-carry` | hash, store, diag |
| `regolith-lti` | sym, profile, structured, uncertain |
| `regolith-network` | profile, uncertain, units |
| `regolith-checkers` | profile, uncertain, carry |
| `regolith-tir` | syntax, units, uncertain, carry, records, structured |
| `regolith-sched` | time, uncertain |
| `regolith-query` | records, units |
| `regolith-scenario` | time, rng, uncertain, syntax |
| `regolith-obligation` | carry, uncertain, diag, syntax (semantic hash), tir, checkers |
| `regolith-lsp` | syntax, tir, diag |
| `lithos-io` | carry, store, hash |
| `magnetite` | hash, diag (IP-11) |
| product crates | the regolith crates they use, `lithos-protocol`, `lithos-io`, `magnetite` (read-only resolver) |
| `lithos-sim`, adapters | scenario, rng, uncertain, time, lti, network, carry, `lithos-protocol` |
| `feldspar-*` | num, units, uncertain, profile, `lithos-protocol` (and their engine library, 14.1.5) |
| `lithos-cli` | obligation, magnetite, `lithos-io`, `lithos-protocol`, diag, carry, store |
| `lithos-conformance` | `lithos-protocol`, diag (it runs `lithos` as a process) |

## 14.2.3 Rules (U-D3), each enforced in CI

| Rule | Enforcement |
|---|---|
| R-a. A crate depends only on strictly lower layers. | `tools/layer_lint.py` reads `cargo metadata` and a layer table in `design/lithos.arch.md`; any upward or same-layer edge fails gate 1 (14.6.5) |
| R-b. No product crate depends on another product's crates; products meet only through carries on disk and records over `lithos-protocol`. | same lint; product groups are named in the layer table |
| R-c. `lithos-io` is the one implementation of every file write; a product `build` writes its image and `build_report` by linking `lithos-io` (closes decision Q133). | a lint greps product and kernel crates for `std::fs::write`, `File::create`, `OpenOptions` outside `lithos-io` and fails |
| R-d. Regolith crates never depend on a product crate, on `lithos-io` or on `magnetite`. | layer lint |
| R-e. `lithos-sim` and `feldspar-*` never link a compiler or the CLI. | layer lint |
| R-f. The GPL workspace never appears in the root workspace: not a member, not a dependency, not in `Cargo.lock`. | `cargo deny` licence allow-list (14.7.3); a grep of the root `Cargo.lock` for the adapter crate name |
| R-g. Regolith grows no feature only one product calls: a PR adding a public regolith function names two callers or moves the code to a product crate. | review rule, checked by `tools/trace_lint.py` (every public kernel item cites two IC consumers or a CANON K-rule) |
| R-h. A product keyword that collides with a kernel word or another product's registered keyword fails the kernel build (U-D16). | the keyword-table merge in `regolith-syntax` |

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
- Layering the kernel lets the first tasks (L0-L2) start on day one with no dependency, and lets every L6 task start against stub crates once the L4 shapes freeze (14.4.2).
