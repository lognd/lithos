Up: [13. Compiler architecture](README.md) | Prev: [13.9 Worked example: a BLDC inverter through six facets](13_9_worked_example_bldc_six_facets.md) | Next: [13.11 Diagnostics: format and where codes come from](13_11_diagnostics.md)

# 13.10 Determinism, incremental work and caching

Status: current

## The eight inputs

**Normative.** A compiler's output is a pure function of its declared inputs, and no others:

1. the source bytes of the product;
2. the accepted carries it reads, identified by hash;
3. the resolved package hashes of `lithos.lock` (`std.materials`, shop capability rows and other packages);
4. the manifest and policy: levels, waiver ceilings, `docs.public`, per-product policy rows and carry signing keys;
5. the build selection: the variant, and `--release`, which selects which checks refuse and is not an input of the image bytes;
6. the numeric profile version and the numeric environment;
7. the kernel and compiler versions, and, where the build reads one, the `[toolchain]` `cc` pin's name, version and flags ([lithos 10.2](../10_tools/10_2_magnetite.md));
8. the evaluation date: the host UTC date read once when the verb starts (or `--as-of <date>` under `--readonly`, [lithos 10.1](../10_tools/10_1_lithos_cli.md)), where an `expires:` is read (waivers, `assumed(..)`, `R25902 capability_expired`).

The image bytes are a function of inputs 1 to 7 only, less `--release`; the evaluation date decides verdicts and records, never an image byte. A whole-run cache keyed on less than all eight is non-conforming. Deleting every cache never changes an output byte.

## Bit reproducibility

Bit reproducibility is claimed per host platform, for one toolchain version and one target (and one `cc` pin where a build reads one): on one gated host the same sources, lock and compiler versions give the same record streams, the same carry bytes and the same image bytes. Across the gated hosts the claim is narrower: one tree gives the same verdicts and diagnostics (the corpus goldens are one set of files, lithos 11.14), except a tree that commits a firmware result (below), which gives them only on hosts that link the same image bytes and is checked under `--readonly`, tested and released on the `release` platform (CANON K20; lithos 11.15, gate 4), the numeric profile gives the same bytes (lithos 4.7), and nothing else is claimed or compared: carry bytes are not promised equal across hosts, because a carry may record the `engine_hash` or the toolchain build hash of the platform that wrote it (CANON K20; decision N14-L99), and image bytes are not promised equal either, and no gate compares them (decision N14-L101). That the per-platform `cc` executables emit identical bytes is not claimed (quartzite assumption A3, [quartzite s39](../../quartzite/07_systems_and_kernel/s39_guarantees_and_assumptions/00_39_guarantees_and_assumptions.md), covers one host platform), and a firmware result committed from one host, any quartzite `TestResult@2` (a `sim` result on `host` included), whose request holds `H_rel` (quartzite s28), is `M00115 carry_would_change` under `--readonly` on a host that links other bytes (lithos 10.1, Readonly compare); where it fails the release build refuses with `R26311 release_image_mismatch` (fails closed); the compared hashes are both linked on the `release` platform (CANON K20; decision N14-L730). A project that builds on more than one host platform runs its release job on the `release` platform (CANON K20; lithos 10.1, Release recipe). Across compiler versions only the claims are compared, never the bytes. On x86_64-windows (a v0 host for build, flash and `sim`, decision N14-L397) no byte is promised equal to another host's: the claim is that one tree gives the verdicts and diagnostics it gives on a gated host, no gate tests it in 0.x, and the release recipe runs on a gated host.

Conformance test (decision U-D29 golden policy, U-D30 gates): on each gated host (x86_64-linux; aarch64-macos is supported, not a gate, decision N14-M237) every example and shared workspace is checked twice from a clean clone, and the two runs of one host must give identical record streams and carry bytes, except the dated fields a record sets aside (`as_of`, `vcs_revision` and the release record's `lock_hash`: recorded, never compared; a Proof's `lock_hash` request field is compared like every request field, decision N14-L730); that is gate 6 of lithos 11.15. Nothing is compared between the hosts there: they agree through the conformance suite (one set of goldens, run on both hosts) and the numeric profile corpus (gate 5). The kernel's own contribution to this is the numeric profile: dyadic outward rounding and pure-Rust arbitrary precision, no libm, no host float in a kernel result ([lithos 4.7](../04_regolith/4_7_numeric_profile.md)).

## Cache keys

Every key in the table below is implicitly prefixed by the global inputs 3 to 8, so a compiler upgrade, a policy change, a package update or a new day invalidates what it affects. The row key names only what varies within one such tuple.

| Point | Key | Invalidated by | Consistent with |
|---|---|---|---|
| Carry acceptance | the carry's `self_hash` | any byte change in the carry outside `---notes` | CANON K8 |
| Carry freshness | the recomputed `request_hash` | an input, producer version, profile version or numeric environment change | [lithos 10.1](../10_tools/10_1_lithos_cli.md), `lithos check` step 1 |
| CST | the file's bytes | an edit; guidance: re-lex only the edited region and re-parse the enclosing item | 13.4 |
| AST and TIR per item | the item's CST hash, plus the hashes of the items and carries it resolves to | a change to the item or anything its names resolve to | 13.5 |
| Domain query (hematite stack, load path, heat path; quartzite schedulability, data age, ceilings; fluorite thermal chain) | the recorded `dependency_set`: the nodes, relations and edges the query crossed | an edit to a member of the set, a new edge on the path, or a changed edge end | the hematite stale set ([hematite 5.8](../../hematite/HEMATITE_SPEC.md)) |
| Claim outcome | the claim's `expr_hash`, its posture and its `dependency_set` | a change to any of them | 13.7 |
| Proof | the proof's `request_hash` (the `proves` hash, the `inputs` hashes, `unit_source_hash`, `facet_set_hash`, `lock_hash`) | any of them; the proving stage re-runs in the same `check` (CANON K33) | CANON K32 |
| View records | the records they render | regeneration by `lithos view`; a hand edit to a `.view` is `M00103 view_hand_edited` | [lithos 10](../10_tools/README.md) |

The hematite stale set is the sharpest instance of the rule, and the model every product follows: an edit stales exactly the claims whose recorded path contains it. A re-export of a body that moves no datum stales nothing. In 13.9.6, a new board thickness stales `tall.parts_clear`, `vin.aligned_z` and `vin_access.reachable`, and leaves `pad.pad_fits`, `vin.aligned_y` and `base_mass.light` alone. quartzite's query graph with early cutoff ([quartzite s29](../../quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/00_29_compiler_pipeline_stages_what_each_ir_feels_l.md), 29.3) is the same rule at a finer grain, up to its tables: a body edit that leaves a function's summary unchanged changes no other memoized result. From C emission on quartzite memoizes nothing in v0 and runs emission, compile, link and verify whole on every build.

## Where caches live, by tier

- **v0.** Caches live in process memory only, for one run, or across a language-server session once the server ships (v0.5, 13.11). A cache is never written under `derived/`, never recorded in `lithos.lock` and never content-addressed into `.lithos/store/`, which hold only carry data and the blobs carries cite (CANON K21) (decision Q24, U-D13). The run cache `.lithos/run/` is not a cache in this sense: it is the published output of the last `check` (lithos 10.1, Scheduling), a function of the tree, and a verb that finds it absent or old refuses with `M00126 run_cache_absent_or_old`.
- **Later.** An on-disk cache (per-part profile slices reused across projects; a content-addressed proof cache shared between developers and CI) is admitted only if it is output-invisible (deleting it changes no output byte) and keyed on all eight inputs.

Guidance:

- **Work across products.** Because products meet only through carries, a change in one product reaches another only through a changed carry hash. Each compiler recomputes the carry graph from the `use` headers (stage 1) when deciding what to re-run. The `[computed]` section of `lithos.lock` is advisory for plain `check` (CANON K21) and `lithos sync` refreshes it without running a producer; a re-run decision never depends on it.
- **Batching.** Freshness for every `use` is computed before any other stage 2 work, so one run names every stale import in one `R26005 carry_stale` message.
