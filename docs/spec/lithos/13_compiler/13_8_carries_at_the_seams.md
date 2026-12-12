Up: [13. Compiler architecture](README.md) | Prev: [13.7 The claim IR and the obligation graph](13_7_claim_ir.md) | Next: [13.9 Worked example: a BLDC inverter through six facets](13_9_worked_example_bldc_six_facets.md)

## 13.8 Carries at the seams and the record protocol

Carries are the only thing that crosses between products, and between a compiler and a tool. Every seam has one direction and one owner.

| Seam | Crosses as | Checked by | Written by |
|---|---|---|---|
| producer to compiler | a value carry (`role value`, origin `derived`), read from `derived/<product>/<path>.<name>.lart`; the producer saw only its request JSON (decision U-D23) | stage 0 acceptance, stage 2 `use` checks | `lithos-io`, driven by `lithos derive` |
| product to product | a value or intent carry named by `use product:subject[@rev].name` (CANON K1), on a CANON K4 edge | the reader's compiler, stages 0 and 2 | `lithos-io`, from the exporter's returned records |
| compiler to CLI | records: carries, claim rows, proofs, view records, the build report, diagnostics, dependency sets | the CLI's hash and canonical-text rules (CANON K8) | `lithos-io`, under `derived/<product of the subject>/` and every `.view` |
| proof to ledger | a `proof` carry (`Proof@1`); it terminates in the ledger and is never a K36 graph edge (R1) | `lithos check` at the join: staleness (CANON K32), absence (CANON K3), re-derivation in every `check` (CANON K33) | `lithos-io` |
| measurement to compiler | a `measured` carry, signed | stage 0 (`R00810 signature_invalid`), then `use` checks | `lithos-io` (bench verbs, [lithos 11](../11_testing/README.md)) |
| release record to release build | `Ledger@1`, read only to decide whether to emit; the one gate edge, excluded from the K36 graph (CANON K33) | the compiler's release build (`R26341 ledger_not_released`, `R26311 release_image_mismatch`) | `lithos-io`, driven by `lithos check --release` |

| Rule | Statement |
|---|---|
| One writer | no product code writes a file except through `lithos-io`, the one writer crate linked by `lithos` and by every product binary (decision U-D3): plain `check` returns records and the CLI writes them; a product `build` (`qz build`, `gln build`) writes its image and `build_report` through `lithos-io`; every file under `derived/`, every `.view`, and `lithos.lock` go through it ([lithos 10](../10_tools/README.md)) |
| No producers | a compiler never runs a producer; a stale input is reported, never refreshed |
| Same functions | `lithos check` evaluates cycles, closure, staleness and release with the same regolith functions the compilers link (`regolith_obligation::join`, `cycle_check`, `proof_stale`, `rederive`); there is no second implementation of a join (decision U-D18) |
| Serialized at the seam | a value crossing a seam is in the carry text form (exact decimals or rationals, outward-rounded enclosures, an affine source list), so every reader gets the same bits and the same `hash` (CANON K8) |
| Sources survive | a carry's affine records name its noise symbols by `SourceId`, so a reader's rss or wc combination stays correlated with the writer's ([lithos 4.8](../04_regolith/4_8_carries.md)) |
| Provenance attested | every value carry carries `computed_from` (CANON K36), written and attested by the producing compiler; a v carry without the field is `R26337 computed_from_missing` |

### The record protocol

A product binary is invoked by `lithos` as a subprocess (decision U-D12):

```text
<prod> check --format records --workspace <root> --member <path> --carries <dir> [--release <selector>] [--as-of <date>]
```

It writes newline-delimited JSON records to stdout, logs to stderr, and exits by the exit classes of [lithos 10.1](../10_tools/10_1_lithos_cli.md) (six classes, ordered `5 > 4 > 3 > 2 > 1 > 0`, decision U-D22). Every object carries `"v": 1`; the schema is `lithos-protocol/records.schema.json`.

| Record kind | Holds | Consumed by |
|---|---|---|
| `carry` | a full carry body with its kind, subject, role, `computed_from` (v) or `inputs` (proof), `request` | `lithos-io`, which serialises it to `.lart` and computes `hash` and `self_hash` (CANON K8) |
| `request` | a compiler-formed request (lithos 4.8), returned by a refusing run too | `lithos derive`, `lithos rebind`, `lithos lock` |
| `claim_row` | one claim: id, outcome, marker, grade, posture, witness or `unproved: <what>`, sensitivity list | the ledger |
| `proof` | one `Proof@1` body (equivalently a `carry` record of kind `Proof@1`) | the ledger |
| `view` | the view records `lithos view` renders | `lithos view` |
| `build_report` | the build report of a `build` | `lithos-io` |
| `diagnostic` | one diagnostic object (13.11) | the printer, the exit class |
| `dependency_set` | per claim, the nodes and edges its query crossed (13.6) | incremental re-runs (13.10), `lithos why` |
| `summary` | one per run, with counts; a clean run prints it with zeros (decision Q160) | the CLI |

A product's own `check` without `--format records` prints the same stream rendered as text by the same printer; there is no second text format. The process boundary is the parallelism boundary: no product links another, and each is tested by diffing its record stream against a golden stream.
