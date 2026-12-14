# Ticket ~1F6TDBN: lithos corpus, planned M/R/T/P stubs and the v0 differential cases

Status: current

Source of the work list: `tools/verify_links.py --list` (selectors under `conformance/lithos/` marked
`// planned:` in design/usecases and design/requirements.grmb) and `tools/conformance_lint.py`
(`differential_required_missing`). Expected outputs were read from the spec only
([lithos 10.1](../../spec/lithos/10_tools/10_1_lithos_cli.md), [10.2](../../spec/lithos/10_tools/10_2_magnetite.md),
[4.11](../../spec/lithos/04_regolith/4_11_diagnostic_registry.md),
[11.11](../../spec/lithos/11_testing/11_11_conformance_suite.md)). Where the spec does not determine a
case, the case stays a stub and the gap is a row below; nothing was invented. Linked from
[conformance/lithos/DEFECTS.md](../../../conformance/lithos/DEFECTS.md).

## Cases made full

| Case | Verb | Basis |
|---|---|---|
| `M00104_argument_unresolved` | `check` | 10.1 Codes row: an unknown `lithos.toml` key is M00104 in every verb that reads the manifest; nearest name `min_serials` (10.2, 14.5.2) |
| `M00108_lock_conflict_markers` | `check` | 10.1 Computed-section notes: conflict markers anywhere in `lithos.lock` refuse plain `check`, class 5; lock form from 10.1 Format |
| `M00117_package_version_unresolved` | `check` | 4.11 template; 10.1 `update` card. Carries `also_allow = ["M00101"]` (G5) |

The three print a `lithos.toml` with no `[toolchain]`: 11.11 Case manifest says a printed manifest
replaces only the keys it writes, so the runner's `[toolchain]` (the install under test) stays.

## Gaps (cases left as stubs)

| Id | Gap | Blocks | Proposed edit (11.11 unless stated) |
|---|---|---|---|
| G1 | The `verb` key admits only `check`, `check --release`, `check --ladder`, `test`, `bench import`, `bench plan`, `derive`, `lock`, `identify`. The verbs that raise most M codes are not in the list: `init`, `fmt --check`, `adopt`, `seal`, `rebind`, `unlock`, `update`, `sync`, `why`, `explain`, `show`, `diff`, `view`, `key new`, `qz flash` | M00121 (`init`), M00124 (`fmt --check`), M00111 (`adopt`/`seal`), M00105 (`rebind`), M00114 and M00127 (`qz flash`; also needs a probe, which a corpus run has none of), M00104 second forms (`why`, `explain`, `show`) | open the `verb` row to every 10.1 verb (and `<prod> flash`), or name the closed list per code letter |
| G2 | `refuse.at` is required, but 10.1 Machine output lets `span` be `null`; a diagnostic about an argument, the host or a process has no source span. No stanza form says "no span" | M00107 (`lock` on an authored subject: the subject is an argument), M00109, M00113 (the binary differs from the pin), M00119, M00126, M00110, T50304 | allow `at = "none"` (span `null`), or state which file and line each span-less M/T code points at |
| G3 | Span convention for a diagnostic about file content is not stated for M codes (the unknown key, the first conflict marker, the dependency entry). The three full cases use the offending line, column 1 | M00104, M00108, M00117 (written; confirm) | state in 10.1 Machine output: a manifest or lock finding spans the offending key or line |
| G4 | `lithos.lock.lck` is an exclusive advisory (OS) lock (10.1 Write protocol); a corpus fixture cannot hold one, and 11.11 rule "fixtures, never scripts" names only `HEAD.lck` (a claim file) | M00109 `lock_busy` | name a fixture form (a held-lock hook in the runner), or mark M00109 a defect-style case with an injection point |
| G5 | Whether an unresolvable `[dependencies]` entry is also `M00101 lock_mismatch` (reason `unpinned`) when it has no `[packages]` line | M00117 (written with `also_allow`) | say which of the two is printed, or that M00117 suppresses M00101 for the same entry |
| G6 | Private key file form: 10.2 says "unencrypted ed25519, mode 0600" but no encoding (PEM, OpenSSH, raw 32 bytes) and no detection rule (by content, name or mode) | M00112 `key_in_workspace` | state the file encoding `key new` writes and how `check` recognises one |
| G7 | Cases that need tool-computed hashes as inputs: a carry's K8 `self_hash`/`request_hash`, a `[packages]` package hash, a blob's citing hash. 11.11 allows a `build` command only to write fixtures that depend on implementation output; no case shows the form for a carry or lock fixture, and the case must then not be a stub | M00106, M00115, M00118-style, R26004, R26005, R26007, R26311, R26304, R26326, T50304 accept side | give a `build` recipe form for carry and lock fixtures (as hematite `build_dwg_fixtures.py`), or ship pre-computed vectors in `docs/spec/lithos/04_regolith/vectors/` |
| G8 | Engine cases need a producer request in source and a pinned engine line for a host; no fixture producer workspace is specified for `lithos/` | M00120, M00122, P00101 (unqualified) | name a minimal producer fixture (one `derived feldspar-stats(..)` request) under `conformance/lithos/_fixtures/` |
| G9 | Release refusals R26306 and R26308 need a product source (a spec-bearing unit, a `placeholder` value) and a release selector; the galena R26306 case exists as `__galena`, and the unqualified lithos directory has no product to own a source. Rule 3 of the directory rules says a second case takes `__<qualifier>`, so the unqualified directory is redundant beside a full qualified one | R26306, R26308 (selectors in design/ point at the unqualified directory) | either repoint the design selectors to the qualified case, or let the lint count a full `__<product>` case for the code and drop the unqualified stub |
| D1 | Differential `a/` workspaces are product example workspaces (D-DIFF-1). The cuprite one (`_fixtures/esc_a/esc_a.cup`) is the 7.19 listing verbatim and incomplete (cuprite DEFECTS D9); `examples/bldc_esc/` has no `pkgs/` and no `lithos.lock` (14.5.2 lists both); quartzite `_fixtures/blinky_r1/` (G.0) does not exist. `lithos check` must exit 0 in `a/` (11.11), which these cannot | all seven v0 differential cases | finish the fixtures first (cuprite D9, 14.5.5 packages, blinky_r1) |
| D2 | A differential workspace with `[dependencies]` needs `lithos.lock` `[packages]` lines (else `M00101` reason `unpinned`, exit 1), whose hashes are tool output; the differential case has no prep step (its `build` key is the product build, not a fixture writer) | all seven | allow a `prep` command in differential cases (as slice `build`), or let the runner run `lithos init` in `a/` and `b/` |
| D3 | `qz_g0c_rename`, edit (a): G.0c declares no unit alias, kind or typestate of its own; whether the rename covers std and board-supplied names (`Output<PA5>`, `Hz`) is not stated, so `b/` is either identical to `a/` or undetermined | `qz_g0c_rename` | state the rename set (only names the workspace declares, or also imported ones), or pick a program that declares some |
| D4 | Release variant: `[run].verb` is `build <variant>`; G.0c declares no variant and 10.1 names no default variant; G.1 declares `variant release` (14.5.4 `esc.qz`) | `qz_g0c_rename`, `qz_g1_*` | name the variant of each case, or the default variant of a program that declares none |
| D5 | `[build]` lines of non-executing members are not given except the 11.11 example `board = "cup export kicad esc_a"`; hematite (15.5) and fluorite (8.1) artifact-writing commands, and the member names of each workspace, are not stated | `hem_enclosure_noclaims`, `flu_loop_noclaims`, `tour_rename`, `cup_esc_a_noclaims` | list per case: members and the `[build]` table |
| D6 | Edit (b) removes rows "together with every reference to them". In `esc_a` the `progress vbus_clamp` row and `drive_limit`/`temp_assumed` rows are read by other members (quartzite `proves`, fluorite 8.1); in a single-product `a/` (cuprite only) those readers are absent and `lithos check` reports open rows; whether those are rows to remove or design data to keep (`temp_assumed` is a thermal intent, `dead_time margin` an authored design value) is not stated | `cup_esc_a_noclaims`, `flu_loop_noclaims` | list, per product, which source statements edit (b) deletes |

## Not attempted

`R26310 proof_stale` is a defect case (`inject = "unrecorded_read"`): it needs a fault-injection
build, not a fixture; it stays a stub until a toolchain has the hook (11.11 Defect case).


`T50304 bench_ledger_diverged` could be made from a `refuse/store/` fixture with a committed
ledger-index hash that names no entry, but its accept side needs the canonical-JSON hash of an
index entry (G7) and its span is undetermined (G2).
