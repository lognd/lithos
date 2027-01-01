Up: [chapter 10 index](README.md) | Prev: [10.6 calcite](10_6_calcite.md) | Next: [chapter 11 Testing](../11_testing/README.md)

# 10.7 Decisions applied

Status: current

The decision-register ids this chapter applies, one line each. The register with sources and reversal conditions is `DECISIONS.md` at the top of the handoff; the rule text is in the section named.

| Id | Decision | Rationale | Section |
|---|---|---|---|
| U-D2 | calcite reserved only; graphite, symbolic engine product, package registry transport out; provisioning tool and rig backend v0.5 | each is a tier statement, not a hole | 10.3, 10.4, 10.5, 10.6 |
| U-D3 | `lithos-io` is the single file writer, linked by `lithos` and every product binary; a product `build` writes its image and `build_report` through it | one-writer rule without a daemon | 10.1 |
| U-D5 | MIT for every crate; GPL only in the test-only simavr workspace; CC BY 4.0 for text | licence decision | 10.3 |
| U-D12 | compiler-to-CLI protocol: subprocess, `--format records`, NDJSON `"v": 1` | process boundary = parallelism boundary | 10.1 |
| U-D13 | in-memory compiler cache only | nothing output-visible to invalidate | 10.5 |
| U-D14 | diagnostic text and JSON formats; severity `off \| report \| error` | one printer | 10.1 |
| U-D17 | verb tiers core / evidence / analysis; `test --level sim` and `identify` pulled into core; no `lithos build` in v0 | the first slice needs a sim result and a fit | 10.1 |
| U-D18 | the join lives in `lithos check` as `regolith_obligation::join`; magnetite decides nothing | one implementation | 10.1, 10.2 |
| U-D19 | `lithos.toml` grammar final for edition 0.1; `[toolchain].build` covers the whole install tree | one pin per platform closes which-binary questions | 10.2 |
| U-D20 | `lithos.lock` line format with `[locked]`, `[packages]`, `[engines]`, `[store]`, `[computed]` | CANON K21 made concrete | 10.1 |
| U-D21 | release record fields and request; gitignored; archive-only | CANON K8 `Ledger@1` | 10.1 |
| U-D22 | exit classes 0-5, order 5 > 4 > 3 > 2 > 1 > 0 | an integrity signal is never hidden | 10.1 |
| U-D23 | producer protocol: request JSON only, cleared environment, records out, double-run gate | reproducible producers | 10.5 |
| U-D24 | no network in any v0 verb; path packages; `file://` stores | offline reproducibility | 10.1, 10.2 |
| U-D25 | CI recipe fixed | -- | 10.1 |
| U-D28 | GPL isolation mechanics; cosim wire protocol | licence | 10.3 |
| U-D29 | goldens are locked `Trace@1` carries; bench goldens re-sealed, never locked | goldens are references, not closures | 10.1 |
| U-D34 | files read one version back; keys added never removed within an edition | compatibility | 10.1, 10.2 |
| U-D49 | `sim` default backend `host`; release CI runs every listed backend; disagreement is `fail(tool_defect)` | cross-backend check | 10.3 |
| U-D50 | `--level bench` without a rig is `T50202 level_not_satisfied` with fix-it | -- | 10.1 |
| U-D51 | gated hosts x86_64-linux and aarch64-macos (amended: aarch64-macos is supported, not a gate, decision N14-M237); `init` writes `eol=lf` | CRLF breaks carry hashes | 10.1 |
| U-D52 | `init` outside a git clone is `M00121 not_a_clone` | -- | 10.1 |
| U-D53 | `fmt --check` exits class 1 (`M00124 fmt_noncanonical`) | a layout mismatch is a workspace defect | 10.1 |
| U-D54 | one `--level` per `test` run | one stream per level | 10.1 |
| U-D55 | the release recipe generalises per product build; `check --release` resolves a selector per member product; galena bitstream recorded as `H_bit` | board-only and galena workspaces release | 10.1 |
| U-D57 | `coverage` is a committed carry | readonly compare covers it | 10.1, 10.3 |
| U-D61 | `.view` line format; `M00103 view_hand_edited` | -- | 10.1 |
| U-D62 | cards installed with the toolchain; `explain` prints them | -- | 10.1 |
| U-D65 | `host` backend engine hash = toolchain build hash | -- | 10.2, 10.3 |
| U-D66 | no `watch` in v0 | editors re-run `check` | 10.1 |
| U-D67 | `fmt` drops a trailing `;` after a `}` body | -- | 10.1 |
| U-D72 | bare `twin` = `twin(model)` | -- | 10.3 |
| Q15 | bench ledger in a separate store referenced by image hash; the repo holds the reference | CANON K21 | 10.1 |
| Q23 | lithos locks no unit in v0; the provisioning tool (debug lock, record-guarded flash) is a quartzite v0.5 feature; `serials: unverified` | no provisioning record exists | 10.1 |
| Q80 | retire a key by ending `valid`; `rules` dropped; `show --keys` lists keys and their entries | no half-defined trust field | 10.1, 10.2 |
| Q92 | one archive per platform; extract and put `bin/` on `PATH`; no installer, no download, no scaffolding verb | offline, pinned install | 10.2 |
| Q97 | no approvals field; sign-off outside the tool | -- | 10.1 |
| Q107 | a release build refuses a record whose `expires_first` has passed | a lapsed assumption does not ship | 10.1 |
| Q108 | a selector two programs resolve to is `M00123 selector_ambiguous` | a record binds one image | 10.1 |
| Q113 | a `dirty` mark refuses nothing and binds no revision | evidence for the image hash only | 10.1 |
| Q115 | one tier per compiler per toolchain release | no second version axis | 10.2 |
| Q126, Q267 | one class order; class 5 never retried | -- | 10.1 |
| Q127 | the `R26341 ledger_not_released` JSON object carries `reason` | machine-readable cause | 10.1 |
| Q128 | `--as-of` leaves the `ledger` carry out of the readonly compare | a judgement at another date is not drift | 10.1 |
| Q141 | the record carries `build_report` and `cc` hashes (recorded) | binds the build report to the verdict | 10.1 |
| Q144 | `--release --readonly` overwrites the record at its path; archives live outside `derived/ledger/` | the record is the check's output | 10.1 |
| Q146 | a waiver's committer is the author of the last commit changing its source line | deterministic `git blame` rule | 10.1 |
| Q157 | `sources` = in-toto `dirHash1` over the rule-defined source set; the release build refuses `source_set_changed` | closes the check-to-build edit window | 10.1 |
| Q158 | `dirty` excludes `derived/` and `.lithos/`, read once at verb start, `git rev-parse HEAD` | lithos's own writes do not dirty the tree | 10.1 |
| Q160 | one JSON object per line, logs on stderr, a clean run prints one summary object, `"v": 1` | a job can tell a clean run from no run | 10.1 |
| Q166 | the record's request per CANON K8; `H_img` recorded, not in the request | a changed image is `R26311 release_image_mismatch` with both hashes | 10.1 |
| Q168 | bench verbs use `--by`, else the single matching private key, else refuse | no silent key choice | 10.1 |
| Q174 | `R26301 export_unproved` is not waivable; lower evidence is written `at assumed` | release refuses unproved rows | 10.1 |
| Q175 | `qz flash` reads no release record in v0; a guarded flash is the provisioning tool | -- | 10.1 |
| Q177 | a custody signature is judged against the key window at its record's `date` | same rule as bench entries | 10.1, 10.2 |
| Q184 | the pack prints custody records, signing keys, window checks and adapter pins | an auditor sees every signature | 10.1 |
| Q188 | `[toolchain].build` covers the whole install; a package hash covers every file of the package | nothing shipped is unbound | 10.2 |
| Q197 | `sync` stales every release record in its tree | the index line is in every record's request | 10.1 |
| Q212 | a relock with a byte-identical body asks nothing | -- | 10.1 |
| Q217 | private keys unencrypted, mode 0600; no agent or token in v0 | -- | 10.2 |
| Q237 | engines pinned in `[engines]`; absent engine `M00122 engine_absent` (class 2); release without a line `M00120 engine_missing` | CANON K20 | 10.1, 10.2 |
| Q238, Q244 | engines and producers run with a cleared environment and scratch directory | no hidden inputs | 10.3, 10.5 |
| Q241, Q242, Q243 | `rebind` writes no custody; rebound carries are found by `origin: rebound`; a rebound carry regenerates when its inputs move again and is lockable | one-time judgement, visible in git | 10.1 |
| Q247, Q269 | depfile behind `--depfile`, gitignored; no date in a hashed output; concurrent writers serialize on `lithos.lock.lck` | a release build is a clean build | 10.1 |
| Q253 | `test --accept` writes and locks a first golden | -- | 10.1 |
| Q258 | a seal read after its `expires:` is `R25904 waiver_expired` and counts in `expires_first` | a seal date means something | 10.1 |
| Q265 | bench verbs without `ledger_store` refuse with `M00110 ledger_store_unusable` | -- | 10.1, 10.2 |
| Q266 | release records travel only in the CI archive; `init` gitignores them and the image | -- | 10.1 |
| Q297 | blobs travel by git LFS or project sync; `check` lists each missing hash | -- | 10.1 |
| Q320, Q362 | a store moves by a reviewed `stores` edit; a lost store is replaced by a new named store and a new chain | the ledger-index line names its store | 10.2 |
| Q335 | a `.view` is not a carry | -- | 10.1 |
| Q340 | `derive --stale --dry-run` previews unlocked regeneration | -- | 10.1 |
| Q341 | hosting-service merges of `derived/` or `lithos.lock` fail the PR job; such merges are made in a clone with the driver | -- | 10.1 |
| Q342, Q345 | the PR job compares the trust sections with the base before passing `--licensed`; review-sensitive paths listed | the manifest is the trust boundary | 10.1 |
| Q343 | adapter executables re-hashed at every check, the whole tree under `--release` | -- | 10.1 |
| Q358, Q722 | fixes on head; maintenance fixes on a branch from the release tag; same recipe | -- | 10.1 |
| Q388 | the pack prints the record's `self_hash` and reads the store only to `store_head` | the pack describes what the record judged | 10.1 |
| Q396, Q414 | `geometry` and `system` bind the sorted K8 hashes of the subject's carries; multi-board `board` names the cuprite `system` subject | -- | 10.1 |
| Q397 | superseded by N14-L399 (`cc` is optional); was: a quartzite workspace with no `cc` table is `M00113 toolchain_mismatch` | -- | 10.2 |
| Q412 | First errors ordered by when a copied Blinky meets them | -- | 10.1 |
| Q550, Q667 | `diff` argument forms; `diff --with <rev>` reads that revision's committed `ledger` carry | -- | 10.1 |
| Q623 | a failing `TestResult@2` may be committed; the job exits by its verdict | keeps the baseline | 10.1 |
| Q627 | `fail(tool_defect(bound_exceeded))` is class 3 | -- | 10.1, 10.3 |
| Q628 | `check --ladder` and `impact` list tests that verify nothing | -- | 10.1 |
| Q635 | a retired spelling is accepted for one edition with a fix-it; every shipped numeric profile stays evaluable | -- | 10.2 |
| Q660 | the readonly compare leaves out obligations reopened by missing store evidence | -- | 10.1 |
| Q666 | `thermal: unchecked` only where no `temp_assumed` row exists | -- | 10.1 |
| Q668 | a toolchain bump prints tiers before and after and the rules added | -- | 10.2 |
| Q679, Q680, Q681 | archive list with `LIR@1` text, annotation record, `.map` (in place of stage-7 C and a link script, N14-L399) and every stream by verb; per-level jobs may run in parallel | -- | 10.1 |
| Q682 | a licence-seat shortage reaches CI as the adapter's own failure | no code without a cause lithos sees | 10.1 |
| Q795 | `lock_hash` = sha256 of the authoritative lock lines | a reader can check it by hand | 10.1 |
| L5-D1 | the release-build refusal is `R26341 ledger_not_released` (reasons `no_record`, `refused`, `stale`, `index_behind`, `source_set_changed`, `expired`, `no_image`); `R26310 proof_stale` means staleness only | CANON K32 owns `R26310 proof_stale`; one meaning per number (CANON K30 rule 8) | 10.1 |
| L5-D2 | new CLI codes `M00122 engine_absent`, `M00123 selector_ambiguous`, `M00124 fmt_noncanonical`; slug rename `M00105 rebind_not_satisfies` | every refusal has a code | 10.1 |
| L5-D3 | every M, P and T503 code has a fixed exit class (10.1 code table) | U-D22 named only some | 10.1 |
| L5-D4 | `lithos check` publishes product carries; there is no `publish` verb | U-D12 record kind `carry` | 10.1 |
| L5-D5 | the ledger-index line names its store; changing `ledger_store` starts a new chain | makes store replacement expressible | 10.1, 10.2 |
| L5-D6 | `lithos update engine:<id>` writes `[engines]` lines for a fixed set of supported engine ids | K20 needs a writer without a new manifest table | 10.1, 10.2 |
| L5-D7 | in toolchain 0.1 a sealed `bench_result` is admitted only as an `identify` input; `requires: tests [bench(..)]` is `T50202 level_not_satisfied` until bench verbs ship | the slice fits from stubs without a ledger store | 10.1 |
| L5-D8 | `rebind` of a locked subject re-pins it after one confirmation | lock and rebind compose | 10.1 |
