Up: [13. Compiler architecture](README.md) | Prev: [13.2 The pipeline at a glance](13_2_pipeline_at_a_glance.md) | Next: [13.4 Stage 1: lossless CST and AST](13_4_stage_1_cst_and_ast.md)

# 13.3 Stage 0: the fact base

Status: current

The fact base is everything a program reads that is not its own source: accepted carries, the numeric profile, narrowed library records (`std.materials.*` and other package rows), shop capability rows, and the kind and unit tables of this kernel build. Facts are read and claims are proved: the fact base is what a compiler reads, and the claim IR (13.7) is what it proves.

| Input | Accepted by | Rule | Refusal |
|---|---|---|---|
| a carry named by a `use` | `regolith-carry` | the `.lart` file of CANON K8: fixed header order (`lart 1`), sections `---request`, `---values`, `---claims`, `---waivers`, `---custody`, `---notes`, line-oriented sorted records, exact decimals or rationals, outward-rounded enclosures, blob refs `{sha256, bytes, uri}` (CANON K21); the kind is registered as `Kind@n` | `R00801 format_version_unsupported` to `R00814 carry_schema_invalid`; an unregistered kind is `R00803 kind_unregistered`; a bad signature on any signed section is `R00810 signature_invalid` (decision Q420) |
| the numeric profile | `regolith-profile` | selected by the workspace default (never by a language `#[profile(..)]`, which names a quartzite language profile, [lithos 3.2](../03_syntax/3_2_lexical_grammar.md)); its version enters every `request_hash` | `R00807 profile_version_unsupported` on a carry naming an unknown version |
| a library or capability row | `regolith-records` | pinned by hash in `lithos.lock`; narrowed by `from rec { .. }`; a read outside `valid` refuses | `R25901 outside_validity_domain`, `R25902 capability_expired`, `R25903 row_without_source` (stage 2: the read, not the row, carries the information) |
| a geometry value carry (`body: feldspar.cad.step(..)`, `Body@1`, CANON K40) | the product, through its geometry role | the carry is a producer result the compiler only reads; the compiler never links the geometry backend ([lithos 4.7](../04_regolith/4_7_numeric_profile.md)) | hematite stage 5 binding codes (`H50801 datum_unbound`, `H51902 body_face_ambiguous`, 13.9) |
| a part or board profile (quartzite `.qzp`) | quartzite's profile compiler | compiled once per part into the fact DB the program queries ([quartzite s29](../../quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/00_29_compiler_pipeline_stages_what_each_ir_feels_l.md)) | `Q0ffnn` |

**Integrity and freshness.** For every accepted carry, stage 0 computes its integrity and its freshness ([lithos 4.8](../04_regolith/4_8_carries.md), CANON K8 hash names):

| Value | Computed from | Meaning |
|---|---|---|
| `intact` | `self_hash` recomputed over the file minus `---notes` | the bytes are the writer's |
| `hand_edited` | `self_hash` mismatch | someone edited the file; reported as `R26004 carry_hand_edited` where the carry is read (4.8) |
| `malformed` | the body fails a schema check of its registered kind | the file parses but its body is invalid; reported as `R00814 carry_schema_invalid` where the carry is read (decision N14-L316; an unparseable file is refused at stage 0 and has no integrity value) |
| `fresh` | `request_hash` recomputed from the canonical request, producer id and exact version, numeric profile version and numeric environment equals the stored one | the value still answers its request |
| `stale(reasons)` | `request_hash` mismatch, each moved input named | for an import, reported in one batched `R26005 carry_stale` message ([lithos 4.11](../04_regolith/4_11_diagnostic_registry.md)) |
| `orphaned` | the request names an input that no longer exists | reported as `R26003 subject_unresolved` (reason `orphaned`), as [lithos 4.8](../04_regolith/4_8_carries.md) and [2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 3 |

**Guarantee.** After stage 0, every carry in the fact base is format-valid and its integrity and, for an import, freshness are computed. A carry that breaks the file format (`R00801 format_version_unsupported` to `R00814 carry_schema_invalid`) is refused at stage 0 and never enters the fact base. Whether the program may read an accepted carry is a stage 2 question (13.5). Stage 0 never runs a producer (an external tool that writes a `derived` carry, [lithos 2.4](../02_boundaries/2_4_interface_catalogue.md)): a stale carry stays stale, and the compiler reports it.

**Proofs are not fact-base inputs.** A product never reads a `proof` carry (`R26202 product_reads_proof`, [lithos 2.4.6](../02_boundaries/2_4_interface_catalogue.md)); proofs terminate in the ledger (CANON K36). The one carry a proof cites from inside a product is an `Obligation@1` row, read as an `i` carry at its `expr_hash` (CANON K8, K32).
