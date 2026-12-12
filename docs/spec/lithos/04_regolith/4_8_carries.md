Up: [4. regolith](README.md) | Prev: [4.7 The numeric profile](4_7_numeric_profile.md) | Next: [4.9 Kernel libraries](4_9_kernel_libraries.md)

## 4.8 Carries: file, hashes, lifecycle

Chapter 2 owns the carry model, its roles and its edges ([2.4](../02_boundaries/2_4_interface_catalogue.md)); chapter 3 owns its spelling. The kernel owns the file, the hashes, the kind registry, the acceptance check and the store (crates `regolith-hash`, `regolith-carry`, `regolith-store`; IC-HASH, IC-CARRY, IC-STORE, 4.10). The one statement of the file and hash names is CANON K8 ("Carry file and hash names" and the hash rule); this section says how the kernel implements it.

### The file

A carry is one `.lart` text file, `derived/<product>/<path>.<name>.lart`, written only by the `lithos-io` crate ([10. Tools](../10_tools/README.md)):

- first line `lart 1` (the carry format version; `R00801 format_version_unsupported` for any other);
- a fixed header order (`R00802 header_order_invalid` for a missing, repeated or out-of-order field): kind (`Kind@n`), subject, role, origin, posture, status, claim mode, producer id and exact version, semantic numeric environment, platform scope, `request_hash`, `hash`, `self_hash`, and for a value carry the envelope field `computed_from` (CANON K36), for a `Proof@1` the envelope field `inputs`, for a `Trace@1` the envelope field `captured_by` (CANON K8);
- for a carry a product compiler derives inline (every product-published value carry; not a producer, measured, authored, adopted or rebound carry, which have a leaf class of their own), the `---values` field `leaf_grades`: one entry per value field whose own leaves grade below `proved`, written `<field path>: <grade> [<class> <path>, ..]`, keyed at the leaf field (never at a containing record; the path spelling and the cover rule are CANON K8, `Proof@1.inputs`) (the grade function of [2.4.3](../02_boundaries/2_4_interface_catalogue.md) over that field's leaves, computed by the writing compiler, inside `canonical_body`); a field with no entry has no leaf below `proved`, or is a `scope` or `spec` value. A reader counts each field it reads as one leaf of that grade and cause (decision N14-L19), so a guessed parasitic on one net never lowers a row that reads another; a proof names the fields it read beside the carry in `Proof@1.inputs` (CANON K8), and the join counts exactly those entries (decision N14-L59). A changed leaf origin changes the carry's `hash`, so the same `check` re-runs every reader and re-derives its proofs (CANON K32);
- sections in this order: `---request`, `---values`, `---claims`, `---waivers`, `---custody`, `---notes`; a section a role does not use is absent ([2.4.2](../02_boundaries/2_4_interface_catalogue.md));
- line-oriented records in canonical sorted order (`R00804 record_order_invalid`); numbers are exact decimals or rationals, never binary floats (`R00805 number_not_exact`); enclosures are `enclosure lo..=hi` rounded outward (`R00806 enclosure_malformed`); sources are `affine` records (identity, bound, distribution); blob references are `{sha256, bytes, uri}` (CANON K21); an inline body is at most 64 KiB, a larger one is a blob in the store.

`print(parse(x))` is the canonical form of `x`, and printing a parsed canonical file reproduces it byte for byte (a property test of `regolith-carry`).

| Header field | Values |
|---|---|
| role | `value`, `intent`, `proof` ([2.4](../02_boundaries/2_4_interface_catalogue.md)); `gate` on `Ledger@1` only, whose header is `kind`, `subject` (`ledger@release=<selector>`), `role: gate`, `request_hash`, `self_hash`, then the fields of lithos 10.1 in table order, with no origin, posture, status, claim mode, producer or `hash` |
| origin | `derived` (a producer or compiler), `authored` (a hand file with `source`), `measured` (bench, with `---custody` and `signed_by`), `adopted` (`lithos adopt`, `adopted_from:`: a machine carry made authored and frozen, no longer regenerated; not a review or an approval), `rebound` (`lithos rebind`, `rebound_from:`: the values kept, the request recomputed; decision Q605); a missing required origin field is `R00809 origin_fields_missing` |
| posture | the lattice of [2.4.3](../02_boundaries/2_4_interface_catalogue.md) |
| status | `ok`; `failed` (the run failed; typed diagnostics stored, `R26007 carry_failed` on read); `model_invalid` (its predicted band was refuted by two measured serials, [11. Testing](../11_testing/README.md)); `superseded` (a newer serial, seed, or the completion of a submitted partial run replaced it; readable, never evidence); any other value, or one inconsistent with the stored records, is `R00811 status_invalid` |
| claim mode | `solves` (the values are the answer, re-checked by a kernel checker, 4.9); `satisfies` (the values are a choice that must meet properties, re-checked by a certificate such as the closed-loop one, 4.9); `describes` (a record: the producer's values with no uniqueness or certificate claim); any other value, or one the producer's envelope does not allow, is `R00812 claim_mode_invalid` |
| producer | id and exact version; an id with no exact version is `R00808 producer_version_unpinned`; there is no compatibility range |
| platform scope | `any` (the producer declares itself bit-stable, or the carry is checked, measured or authored) or one gated host triple (a non-bit-stable producer's result). A scoped carry is read on every host; only `lithos derive` on another host refuses to compare or replace it by `hash` (`R00813 platform_scope_mismatch`, fix-it: re-derive on `<host>`, or, for a locked carry, accept within `repro_tol` with `--relock`), and `lithos reproduce` leaves it out only when its `engine_hash` names another install (lithos 10.1, Readonly compare, which reads no scope: a carry whose `engine_hash` the host's own line also holds is reproduced and compared within `repro_tol`); a result carry of scope `any` (a checked, measured or authored carry that is not a result records no `engine_hash`; a bench result records `{ bench: <build hash> }`, lithos 11.6) still records the `engine_hash` of the install that wrote it, so its `hash` is equal only between runs on one platform (lithos 13.10) |

### The four hash names

Each name has one meaning (CANON K8; decision U-D11):

| Name | Meaning | Computed over | Kernel function |
|---|---|---|---|
| `hash` | ledger identity and generation key | `sha256(len_prefixed(type@schema, canonical_body, sorted(computed_from hashes)))` (CANON K8) | `regolith_carry::hash` |
| `request_hash` | freshness | the canonical request bytes, the producer id and exact version, the numeric profile version and the numeric environment; for `Proof@1` the CANON K32 input hash, with `unit_source_hash`, `facet_set_hash` and `lock_hash` as named request fields | `regolith_carry::request_hash` |
| `self_hash` | integrity; what waivers and signatures bind to | the whole file minus `---notes`, the field itself replaced by `@@LITHOS_SELF@@` (and, for a signed carry, the signature field replaced by its fixed token) | `regolith_carry::self_hash` |
| `body_hash`, `term_hash`, `expr_hash` | the CANON K7 semantic hashes | `body_hash` on `Plant@1`, `Fit@1` and `TestResult@2.models[]`; `term_hash` of an unmodelled term (CANON K34); `expr_hash` of an `Obligation@1` row (CANON K8) | `regolith_syntax::semantic_hash` (the one normaliser, CANON K7) |

There is no section-level body hash: `body_hash` has only the K7 sense.

`H_rel` (quartzite, the bench) and the release record field `H_img` are the same value: the sha256 of the image file's bytes; `H_ovl`, `H_bit` are defined in quartzite s28 and galena 6.9.

**`canonical_body`** is RFC 8785 (JCS) canonical JSON of the parsed carry with every number rendered as the exact decimal or rational string the file holds (JCS number rules would force IEEE doubles, which the kernel never uses), keys in JCS order, the carry's own hash fields (`hash`, `self_hash`, and on `Plant@1` and `Fit@1` the K7 `body_hash`) removed, and the envelope fields (`computed_from`, `inputs`, `captured_by`) removed (CANON K8, K36). A `Proof@1`'s `request_hash`, its `proves` and its `outcome`, and an `Obligation@1`'s `expr_hash` and `bounds`, are inside `canonical_body` (CANON K8). [B] RFC 8785, JSON Canonicalization Scheme, sections 3.2.2 (number serialisation, replaced here by the exact string) and 3.2.3 (property sorting).

**`len_prefixed(a, b, c)`** is `u64_le(len(a)) a u64_le(len(b)) b u64_le(len(c)) c`, with `c` the concatenation of the sorted `computed_from` hashes as raw 32-byte values. The conformance corpus ships the published test vector `conformance/lithos/hash/vector_01.json` (inputs, intermediate byte strings, expected `hash`); `regolith-hash` passes it before any other crate builds on it.

### Computed every build

| Property | Values | Code when it fails at a read |
|---|---|---|
| integrity | `intact`, `hand_edited`, `malformed` | `R26004 carry_hand_edited` |
| freshness | `fresh`, `stale(reasons)`, `orphaned`; a value carry at a read, a proof at the ledger join (CANON K32) | `R26005 carry_stale` (value), `R26310 proof_stale` (proof), `R26003 subject_unresolved` (orphaned) |
| verification per claim | `verified`, `unverified`, `refuted` (the carry's checker re-run) | `R26006 claim_refuted` |

A stale import is a compile error listing every stale carry and its derive command (one batched `R26005 carry_stale` message, computed before any other stage-2 work); a stale, hand-edited or failed carry whose request the compiler forms is a compile error where it forms it (`R26005 carry_stale`, `R26004 carry_hand_edited`, `R26007 carry_failed`): a `derived` binding (3.6) once its arguments are evaluated (absent before its first `derive`: quartzite `Q00807 carry_missing`; in another product a row that reads it is `unproved: missing_fact <binding>`, an `evidence` clause naming it changes nothing, and a carry that reads its value is refused, `R26003 subject_unresolved` naming it and `lithos derive`, after the member returns its `request` record); a compiler-requested carry (cuprite `dc_op`, fluorite `network_op`) at stage 5, from its component's or flownet's case space, and a producer call a source field states (a hematite `body:`, a fluorite `medium`'s `property_envelope`) where its declaration is typed (absent, its rows read `unproved: missing_fact`, 4.6; fluorite 2.9: `missing_fact <medium>.property_envelope`); the compiler never runs a producer. Re-derivation with an identical `hash` rewrites only the header (touch).

### The kind registry

Every carry kind is registered as `Kind@n` (CANON K8): name, schema version, owner product, role, `computed_from` rule and card. The registry is one TOML file, `crates/regolith-carry/registry/kinds.toml`, one row per kind; a carry of an unregistered kind is `R00803 kind_unregistered`; a stored type or schema version that differs from the registry is `R26002 registry_mismatch`. A schema bump is a new row; the previous row stays readable for one edition, and for carries with a `---custody` section (measured, adopted, sealed) for the whole 0.x line. The registry is closed per kernel build: the rows are the CANON K8 kinds plus the base kinds of [2.4.4](../02_boundaries/2_4_interface_catalogue.md) Table B.

### Lock and store

- **Lock.** `lithos.lock` at the workspace root is the CANON K21 line format (first line `lithos-lock 1`; sections `[locked]`, `[packages]`, `[engines]`, `[store]`, `[refdes]` authoritative (`[refdes]`: one line `cuprite:<board>@<rev> <instance path> <reference> <uuid>` per exported component (a placed part, each FET of a `chopper`, a `testpoint`), written by `lithos lock` on a cuprite `board_netlist` subject, kept by `unlock`, merged as a union; cuprite 7.20); `[computed]` advisory for plain `check` and checked under `--release`). A `[locked]` line pins a `derived` value carry at its K8 `hash`; a change to a locked carry stales its dependents; only the CLI writes `[locked]` lines (`lithos lock`, `unlock`, `derive --relock`, `rebind` of a locked subject, and `test --accept` for the golden of a `sim` or `twin` result). The lock says nothing about the producer. `[computed]` holds the ledger index, store references and the carry graph, refreshed by `lithos sync`; a stale `[computed]` line is a `lithos check` note, never `M00101 lock_mismatch`, except a divergent ledger index (`T50304 bench_ledger_diverged`) and conflict markers (`M00108 lock_conflict_markers`); under `check --release` the ledger index is checked (`T50303 bench_ledger_stale_index`, `T50302 bench_ledger_unresolved`, `T50304 bench_ledger_diverged`, `M00110 ledger_store_unusable`). `measured` carries are never locked (their signature and hash are their identity); there is no `lock` header field and no manifest table. The verbs and the write protocol are [10. Tools](../10_tools/README.md).
- **Store.** Blobs live content-addressed at `.lithos/store/<sha256>`, with an optional `[store] remote = <uri>` in the lock (CANON K21). A blob whose bytes hash to other than the citing hash is refused (`M00118 store_hash_mismatch`); a missing blob for a ledger-entering trace is `M00106 store_ref_missing` (error); `lithos gc` refuses blobs referenced by any `spent` set or `retire` row. A `uri` is a hint, never an identity.

### Signing

Only `origin: measured` carries and the `---custody` record that `adopt` and `seal` write are signed (derived carries are not signed: hashes are integrity, not authentication).

- **Keys.** `signed_by` is an operator key named in the workspace manifest class `operators` for a bench run, or a key under the class `labs` for an imported lab or certifier report, verified over the raw report bytes named by `report_hash` (4.7, Signed reports; an operator key never makes an imported report `measured`); the `adopt` and `seal` custody record is signed by the `--by` operator key.
- **What a signature proves.** Possession of the key, not that an instrument ran. A bench-run signature covers the same bytes as `self_hash`; custody may record the signer's `signed_at`, which for an operator key is displayed and never decides anything.
- **Validity.** A key entry carries `window = "<from>..=<to>"` (UTC dates, inclusive at both ends, `..=<to>` meaning through the end of that day) and `signs = [<kinds>]`. A signature whose ledger entry's `appended_at` lies outside the window, or one for an unlisted kind, is `R00810 signature_invalid`, except that an imported report signed by a `labs` key is judged at its covered `signed_at` (an absent one is `R00810 signature_invalid`), so a report signed while the key was valid still verifies after the key retires. `R00810 signature_invalid` covers every signed section, the custody record of an adopted or sealed carry included (decision Q420).
- **Retiring and leaked keys.** A key is retired by setting the end of its `valid` range, never by deleting its row, so old signatures still verify; a leaked key is retired by setting its `valid` end to the last trusted signature date (decision Q80). A `labs` key has no `rules` field (decision Q80: no trust field ships without a defined pattern form). The ledger store has one supported topology: a single writer or a local mount (decision Q35).
- **Time.** A remote store with an atomic compare-and-swap stamps `appended_at` itself; a local or in-repo store is forgeable by its writer as any entry is; v0 and v0.5 have no independent time anchor and no revocation list (decision Q88, Q177).
- An unsigned measured carry is `measured` outside release and refused at release.

### Writer

Compilers, producers and the bench runner return records; the `lithos-io` crate writes every file under `derived/<product of the subject>/`, linked by the `lithos` CLI and by every product's `build` verb (decision U-D3). A `proof` carry written by hand is `R26204 proof_hand_written`.
