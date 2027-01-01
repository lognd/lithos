Up: [chapter 10 index](README.md) | Prev: [10.4 Worst-case and RSS engine](10_4_worst_case_and_rss_engine.md) | Next: [10.6 calcite](10_6_calcite.md)

# 10.5 feldspar

Status: current

feldspar is the math: application-level solvers the language kernels call as producers. Its intent: **all math that fails the total-and-terminating test lives in feldspar packs; each language keeps only a view over the math; regolith supplies quantities.** A chain reads quantities, drives an LTI solver, which drives a transient electrical analysis or a vibration solver, with error (intervals, bands) first-class at every step. feldspar owns no semantics: each pack is a separate MIT binary implementing the regolith `Producer` signature `Producer{request, checker, max_posture, repro_tol, predicts}` ([lithos 4](../04_regolith/README.md)) out of process through the producer protocol (below); it receives requests only, lists `predicts` claims on every result, and its output is trusted only through a checker. It is never linked by a language or by the CLI, writes no host, time or path into a body, and claims no compatibility range.

**Placement test.** If two languages need it with identical semantics, or it decides a `require`, it is regolith; if it fails the total-and-terminating test (iterative, heuristic, expensive), its implementation is feldspar and only its signature and checker are regolith.

## Packs

| Pack | Covers | Typical outputs | `max_posture` | Tier [toolchain] |
|---|---|---|---|---|
| `feldspar-stats` | `norm`, `lognorm`, `uniform`, `trunc` distributions, fitting (behind `lithos identify`), Monte Carlo, Sobol indices, FORM, quantiles of mixed sources | `Fit@1` and value carries, lockable with `lithos lock` | `statistical` or `model_derived` (fits), never `proved` | v0 [0.1] |
| `feldspar-net` | kind-typed lumped networks: electrical, thermal, hydraulic operating points; SPICE-class DC and AC | `dc_op`, `ac_result`, `network_op`, `electrothermal_op` (v0.5), `trace` (v0.5) | `dc_op` and `network_op` are `model_derived`, note `local_op` (4.9); the rest `simulated` or `model_derived` | v0 [0.1]; per output, 14.1 (IP-2) |
| `feldspar-lti` | design and analysis of linear systems: LQR, LQE, filters, discretization, frequency response, eigenvalue and Riccati solves, P solves of stability certificates | `gains.*`, `lyapunov`, `roots`, `filter_coeffs` | `proved` for a stability or margin claim the kernel rechecks by interval enclosure, else `model_derived` | v0.5 [0.3] |
| `feldspar-linalg` | svd, qr, Schur, condition numbers and bounded pseudo-inverses over regolith quantities (quartzite s09) | condition certificates (`cond(A) <= k`), pseudo-inverse bounds | `proved` where the kernel rechecks an outward-rounded residual certificate, else `model_derived` | v0.5 [0.3] |
| `feldspar-sym` | heuristic symbolic search: root isolation, solving, simplification search, closed-form derivation by search, code generation (10.4) | `roots`, `generated_source`, rewritten expressions with checkers | `proved` where the kernel rechecks by canonical comparison or interval refutation, else `model_derived` | later |
| `feldspar-cad` | STEP read of a file that holds exactly one closed solid (the declared envelope of `feldspar.cad.step`: an assembly structure, several solids or an open shell is `P00101 producer_input_unsupported`, hematite 3.4), face table with probe points, surface ids (no geometry kernel in this edition: OCCT, LGPL-2.1, may not be linked or shipped, lithos 14.7.1, owner decision N14-L383) | `Body@1` | `model_derived`, never `proved` | v0 [0.2] |
| `feldspar-mech` | mass properties and equations of motion of an assembly (geometry kernel open: OCCT and Manifold are both excluded, lithos 14.7.1) | `MassProps@1`, `Dynamics@1` | `model_derived`, never `proved` | v0 [0.2] |
| `feldspar-fea` | linear static finite elements (CalculiX or Code_Aster as a separate process); `fea_lite` at v0.5 | `FeaResult@1` | `model_derived`, never `proved` (hematite 11) | v0 [0.2] |
| `feldspar-tol`, `feldspar-alloc` | tolerance Monte Carlo; tolerance and part allocation | `TolResult@1`, `Allocation@1` | `simulated` (tol), `model_derived` (alloc) | v0.5 [0.3] |
| `feldspar-media`, `feldspar-trace` | fluid property envelopes (CoolProp); hydraulic (method of characteristics) and thermal (RC) transients | `PropertyEnvelope@1`, `Trace@1` | `model_derived` (media), `simulated` (trace), never `proved` | v0 [0.2] |
| `feldspar-cfd` | CFD wrapper (solver as a process) | `cfd_result` | `simulated`, never `proved` | later |

Each producer id is answered by exactly one pack; the id-to-pack table is lithos 14.1 (IP-2). The pack name `feldspar-fe` of older text is retired (its jobs are `feldspar-cad`, `feldspar-mech` and `feldspar-fea`).

The `max_posture` column is the highest posture a claim over the pack's carry may carry. The checkers and `max_posture` of the test-level engines (emulation, FEA, CFD, BMC) are [lithos 11](../11_testing/README.md). A feldspar pack is installed separately from the toolchain and pinned in the `[engines]` section of `lithos.lock` like any engine (10.2, Engines). Non-math producers in the same position (part picker, PCB layout extractor) are also external packs; they emit `part_pick`, `pcb_extract` and similar and are likewise checked, and until one has an id in the closed set of 10.2 (Engines) it runs only as an `[adapters.<id>]` entry (pinned `binary` and `parser`, posture at most `attested(..)`); an external pack run any other way is `P00205 adapter_undeclared` (fails closed; decision N14-L228).

**Admission rule (decision N14-L363).** A new piece of mathematics enters the family in exactly one of three forms, chosen in this order, and meets every clause of its column before it ships. (1) It runs on the device or on fabric: a law in a `std` package (lithos 4.12). (2) Its specification fixes one exact output in a bounded step count: an inline kernel routine, and a pinned profile member if it must round (4.7; a profile bump). (3) Otherwise: a producer in a pack, with a certificate checker where a cheap exact or interval check of its answer exists (`proved`), a consistency check where only a necessary condition exists (`model_derived`), or an adapter for a closed external tool (`attested`). A float core that both the simulator and a pack need lives in `regolith-solve`, because the simulator may not link a pack (14.2.3 rule R-e).

| Clause | Law (device) | Inline routine or profile member | Producer |
|---|---|---|---|
| interface | a const-language signature with units, shapes and ranges; state explicit | a Rust function over the scalar traits, in an `IC-*` contract | a producer record (request, checker, `max_posture`, reproduction tolerance); canonical request |
| totality | static loop bounds; no heap | step count bounded before evaluation; fuel where input-sized | a time limit; failure is a carry with `status: failed` |
| determinism | operation order is the text; no fused multiply-add; rounding words written | byte-identical on both gated hosts | double run identical, or within the declared tolerance |
| error bound | every rounding is a source; domain obligations on partial functions | exact, or an outward enclosure marked `conservative` | stated by its checker class; never self-declared |
| check | containment of the device result in the kernel evaluation; host against target | golden vectors on two hosts; a parity oracle | certificate, consistency or attestation |
| failure | typed | a refusal with a registered code | `P00101 producer_input_unsupported` outside its envelope |
| licence | MIT-0 (14.7.1, N14-L394); no dependency | MIT; dependencies from the 14.7.3 list only | MIT binary; anything else only as a test-only oracle or an external process the user installs |
| versioning | package version in the manifest digest | profile version in every `request_hash` | exact version and `engine_hash` in the carry |

Linear, quadratic and semidefinite programs get their own pack, `feldspar-opt`, v0.5 (decision N14-L396): a first-party simplex over `regolith-solve`, whose answers are used only through the exact certificate checker; semidefinite programs come later; no third-party solver is linked (14.7.1). Its producer ids, request fields and certificate kinds are not written in this edition.

## Producer protocol

Every pack above and every registered producer answers one protocol (U-D23, `lithos-protocol`). The CLI runs a producer only when a verb names it (`lithos derive`, `lithos identify`, `lithos test`), writes its results as carries through `lithos-io`, and grades every claim over them no higher than its `max_posture`.

**Invocation.**

```text
<producer> --request <file.json> --out <dir>
```

Nothing else is passed. stdin is closed; the environment is cleared except `PATH`, a scratch `HOME` and, for an adapter, the names listed in its `[adapters.<id>] env` (names, never values, recorded in `---notes`); the working directory is a scratch directory; the producer reads no file outside the request inputs and never the user's lithos config directory; it gets no network (an adapter only under `--licensed`, 10.1) (decision Q244, U-D24).

**Request** (canonical JSON, RFC 8785):

| Field | Type | Meaning |
|---|---|---|
| `v` | integer | protocol version, `1` |
| `producer` | string | the producer id (`feldspar-stats`) |
| `version` | string | the producer's exact version; must equal its `[engines]` line |
| `profile` | string | the short form of the numeric profile version (`v1` for `regolith-profile 1`, 4.7; decision N14-L220) |
| `numeric_env` | object | the numeric environment fields of the profile ([lithos 4](../04_regolith/README.md)) |
| `request` | object | the canonical, value-level request: every number an exact decimal or rational string |
| `inputs` | array of `{name, carry, digest}` | each input carry by K1 id and K8 hash; its body is supplied as a file under `inputs/` in the scratch directory, named by digest |

The carry's `request_hash` is computed from the canonical request bytes, the producer id and exact version, the numeric profile version and the numeric environment ([lithos 4](../04_regolith/README.md)).

**Response.** One or more carry bodies as records on stdout (the `carry` record of 10.1, The records protocol), each with a `---claims` section naming its checkers, its `predicts` lines and `repro_tol`, and `status: ok | failed`; on failure, typed diagnostics. Large outputs are written as files under `--out` and named in the body by blob ref; the CLI moves them into the store. Exit 0 means the records are complete; any other exit writes the carry `status: failed` with the producer's diagnostics.

**Determinism.** Every producer runs twice in its own CI and must be body-identical (or, when it declares itself not bit-stable, agree within its `repro_tol`); a producer that reads outside the request fails that double-run test by construction. Every result carry records `engine_hash` (CANON K20).

**Example request** (`lithos identify cuprite:esc_a.drive_a --from ..`):

```text
{"inputs":[{"carry":"cuprite:esc_a.drive_a.test.csa_settle.bench.article.41","digest":"sha256:61b0..","name":"r1"},{"carry":"cuprite:esc_a.drive_a.test.csa_settle.bench.article.42","digest":"sha256:a90e..","name":"r2"},{"carry":"cuprite:esc_a.drive_a.test.csa_settle.bench.article.43","digest":"sha256:0c3f..","name":"r3"}],"numeric_env":{"contract":"off","ftz":"off","rounding":"nearest_even"},"producer":"feldspar-stats","profile":"v1","request":{"fit":"csa_settle","model":"cuprite:esc_a.drive_a","params":["t_settle"],"valid_box":{"t_settle":"0.2us..=1.5us"}},"v":1,"version":"0.1.0"}
```

The response is one `Fit@1` carry at `cuprite:esc_a.drive_a.fit` with `serials: 3` and `computed_from` naming the three inputs (CANON K17, K36); with two serials the fit is written with `R26331 fit_serials_short` and narrows nothing.

## Producer packages

**Refusal of unsupported input.** A producer declares the envelope of requests it supports. A request outside it is refused with `P00101 producer_input_unsupported`, naming the request field and the envelope, and the carry is written `status: failed`; the producer never returns a degraded or narrower answer. A product may register a sharper `P` code for a common refusal beside `P00101 producer_input_unsupported`; it never folds a refusal into a pass.

| Producer | Refuses | Specified in |
|---|---|---|
| a single-phase property or network producer | a two-phase request (two-phase support is a committed later item, decision Q18) | [fluorite](../../fluorite/README.md) |
| a single-clock BMC or k-induction engine | a multiclock design | [galena](../../galena/README.md) |
| a load-flow or short-circuit producer | an unbalanced IT network it cannot model | [cuprite 7.9](../../cuprite/7_9_facility_power.md) |
| place and route, PLL search | a device, package or constraint its flow does not support | [galena 6.9](../../galena/6_9_build_report_and_ledger.md) |
| a geometry backend (none named in this edition, lithos 14.7.1) | a body or operation outside its kernel's exact support | [hematite](../../hematite/README.md) |

**Optional packages.** None ships in the core install, and no language depends on one; a claim that needs a missing package stays unproved (`missing_evidence`, or the fluorite 3.8 reason for an event), with the missing producer named in the ledger note.

- **Formal.** k-induction, equivalence (`emit_equiv` via eqy) and bounded model checking through SymbiYosys and the SAT and SMT engines behind it, each a separate process (decision Q10); `sby` and `eqy` are the pinned engine ids, and a solver they start has no `[engines]` line (10.2, Engines). k-induction and equivalence results have posture `model_derived` and grade `estimated`; BMC results have posture `simulated(bmc, depth: k)`; `proved` appears only as a row marker when the kernel rechecks a certificate. The k-induction producer for coherence ships at v0.5 (CANON K25).
- **Transient.** `feldspar-trace` (`feldspar.hydraulic.trace`, `feldspar.thermal.trace`; v0, fluorite 4.1) emits `simulated(..)` traces of fluid and thermal events no conservative law bounds (water hammer, start-up surges).
- **Exact geometry.** A CGAL Nef exact reference would link GPL code and is not shipped (decision Q4); the producer interface admits a non-GPL exact kernel, and hematite uses the OCCT and Manifold backends.
- **FPGA implementation flows.** The open flow (Yosys, nextpnr, ECP5 with `ecppack`) is first-party and run by `gln build` (10.1), returning `impl_result` carries (posture `model_derived`); vendor flows (Vivado, Quartus) are user-registered adapters (posture `attested(tool, version)`); none ships (decision Q8).
- **Supplier and layout data.** Supplier rows are community-producer carries pinned by date (10.2, decision Q7); `pcb_extract` and `layout_check` read an external layout tool's output ([cuprite 7.14](../../cuprite/7_14_pcb_intent_layout.md)); neither is first-party.
- **HLS.** Not a producer: galena is RTL only and models are never synthesized (decision Q11).
- **External evidence adapters.** Any other third-party tool (a vendor timing or DRC report, a static analyser, an EMC or lab report, a certifier attestation, an instrument's exported file) enters only as a user-registered adapter (`[adapters.<id>]`, 10.2) under the same signature: pinned tool, parser and `data` hashes, a request mapper over hashed input contents, the producer environment above with no workspace write, a parser whose output is accepted as untrusted canonical carry text, a closed field map with the carry kind's validity records, and `max_posture` `attested(tool, version)`, or `model_derived` with a kernel-registered checker that recomputes from the request inputs. A parse failure, unmapped field or escape is refused (`P00201 adapter_hash_mismatch` to `P00207 adapter_escape`, 10.1), never dropped; release admits `attested` only from tools in `policy { admit_attested: [..] }` (`P00206 adapter_tool_unlisted`). The adapter runner ships with the evidence tier (v0.5).

## Compiler caches

This chapter defines no on-disk compiler cache (U-D13, decision Q24). The compilers keep their caches in process memory, keyed on the eight compiler inputs ([lithos 13](../13_compiler/README.md)); a compiler cache is never written under `derived/`, never recorded in `lithos.lock` and never stored in `.lithos/store/`, which hold carry data and the blobs carries cite. A later on-disk cache must be output-invisible: deleting it changes no output byte, and its key covers all eight inputs.

## Graphite

graphite (viewers, block diagrams, an interactive surface) is not part of this specification (U-D2). The v0 viewing surface is the `.view` sidecar and the compilers' view records (10.1, Views and the gutter); any later viewer is a consumer of those and of carries, never load-bearing, and adds no carry kind.
