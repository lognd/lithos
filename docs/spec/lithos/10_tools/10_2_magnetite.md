Up: [chapter 10 index](README.md) | Prev: [10.1 The lithos CLI](10_1_lithos_cli.md) | Next: [10.3 lithos-sim](10_3_lithos_sim.md)

# 10.2 magnetite

Status: current

magnetite is the package and workspace-manifest layer: the crate `magnetite`, linked by the `lithos` CLI, with no binary of its own (U-D3). It is not a second CLI and makes no decision: the CLI reads it, and the join in `lithos check` decides (U-D18). It owns four things.

| Concern | Rule | Tier |
|---|---|---|
| Package format | a package is a directory with a `lithos.toml` holding a `[package]` table and content; one package may carry sources of several languages, part facets and data | core [0.1] |
| Package resolution | in v0 a `[dependencies]` entry resolves to a directory: a std package inside the toolchain install (one directory per version) or any other package at the `path` the entry names; nothing is fetched (U-D24). A registry of named, versioned, immutable releases addressed by content hash, with a transport and signatures, is later (U-D2) | core [0.1]; registry later |
| Workspace manifest | the root `lithos.toml` (Manifest schema, below) | core [0.1] |
| Hash pinning | `lithos.lock` records the hash of every resolved package, engine and locked carry in its authoritative sections; the format and its writers are [10.1, Lock and lifecycle](10_1_lithos_cli.md) | core [0.1] |

magnetite must never decide anything a compiler could, duplicate regolith `obligation` logic, or run a producer.

## Manifest schema: `lithos.toml`

Since 1.0: [22. The command `lithos`](../../quartzite/1.0/22_the_command.md) goes before this text.

The root `lithos.toml` is the workspace manifest and the trust boundary (decision Q342). Its grammar is final for edition 0.1 (U-D19): every key below is the whole set, an unknown key is `M00104 word_unknown` naming the nearest keys, a product table may add only the keys its product specification names, and keys are added and never removed within an edition (U-D34). TOML 1.0; ASCII.

**Top level.**

| Key | Type | Required | Meaning |
|---|---|---|---|
| `edition` | string | yes | the specification edition this workspace is written against (`"0.1"`); a retired spelling is accepted for one edition with a fix-it, then refused with a code (decision Q635) |

**`[workspace]`.**

| Key | Type | Required | Meaning |
|---|---|---|---|
| `members` | array of relative paths | yes | the member directories, one entry per directory, each naming an existing directory under the root; a glob is refused and `"."` (the root itself) is accepted only as the sole entry (Members, below); "first member" anywhere in this chapter means first in this order |
| `version` | string | no (default `"0.0.0"`) | the package version of a member that writes no `[package]` table |
| `stores` | table `name = "<uri>"` | no | named stores; in v0 every uri is `file://<absolute path>` |
| `ledger_store` | string (a `stores` name) | no | the store holding the bench ledger; absent: no bench evidence (No ledger store, below) |
| `operators` | table `name = <key entry>` | no | operator keys that sign bench runs and custody records |
| `labs` | table `name = <key entry>` | no | lab keys that sign imported lab or certifier reports over their raw bytes; never interchangeable with operator keys |

A key entry is either the bare string `"ed25519:<base64 public key>"` (unscoped; what `lithos key new` writes) or a table:

| Key | Type | Required | Meaning |
|---|---|---|---|
| `key` | string `"ed25519:<base64>"` | yes | the public key: base64 (RFC 4648, padded) of its DER SubjectPublicKeyInfo (RFC 8410), so every key starts `MCowBQYDK2VwAyEA` |
| `valid` | string `"<from>..=<to>"` (dates) | no | the window in which the key may sign; a signature outside it is `R00810 signature_invalid`; retiring a key sets the end of `valid`, never deletes the row (decision Q80) |
| `signs` | array of carry kinds | no | the kinds this key may sign (`["bench_result"]`); absent: every signable kind |

**`[toolchain]`.**

| Key | Type | Required | Meaning |
|---|---|---|---|
| `lithos` | string (semver) | yes | the toolchain version (`"0.1.0"`) |
| `build` | table `"<platform>" = "sha256:<hash>"` | yes | per host platform the workspace is built on (the gated `x86_64-linux` and `aarch64-macos`; `x86_64-windows`, not gated, decision N14-L397), the `dirHash1` of the whole extracted install tree: `lithos`, `qz`, `gln`, `cup`, `hem`, `flu`, `lithos-sim`, the std package directories and the installed cards (decision Q188, U-D19) |
| `cc` | table | no (decision N14-L399) | a C compiler read only by the quartzite 41.10a header check; a firmware build runs no external compiler: `name` (string), `version` (string), `flags` (array of strings), `sha256` (table `"<platform>" = "sha256:<driver executable hash>"`) |

**`[dependencies]`.** One entry per package: `"<name>" = "<version>"` for a std package carried by the toolchain install, or `"<name>" = { version = "<version>", path = "<relative path>" }` for any other package. A version neither carries is `M00117 package_unknown`; a `path` package's own `[package] version` is not compared with the entry (decision Q109).

**Product tables** `[quartzite]`, `[galena]`, `[cuprite]`, `[hematite]`, `[fluorite]`:

| Key | Type | Required | Meaning |
|---|---|---|---|
| `version` | string `"0" \| "0.5" \| "1"` | no (absent: the tier the pinned toolchain carries) | the product tier; a toolchain release carries one tier per compiler, so a written key only refuses a mismatch (`M00113 newer_release_needed`, decisions Q115, N14-L434) |
| product keys | per the product specification | no | e.g. cuprite and galena keys named in their specifications |
| `design` (`[galena]`) | string | no | the module galena elaborates as the design top; default the member's file-level top (galena 6.11) |

**`[sim]`.**

| Key | Type | Required | Meaning |
|---|---|---|---|
| `backends` | array of backend names | no (default `["host"]`) | the backends, beside its own, a release CI runs every `sim` test of a subject that is not galena on (10.3, Default backend, which gives the verdict of a disagreement; U-D49); `target(<mcu>)` is never listed here: it runs only where a probe and the part are attached, and its results are committed (lithos 10.3) |

**`[bench_scopes]`** (decision N14-L504; CANON K10). The bench scopes of the workspace, one key per scope name: `<name> = "article"` (a bench run on the real article) or `<name> = "rig"` (a fixture). Absent: no scope is declared. Any other value is `M00125 project_invalid` at the value, never read as an article. Quartzite, cuprite and galena read it for a plant term (decision N14-L708): a `dyn` term (quartzite, galena `unmodelled`) with `retire: bench(<scope>)` is accepted only when `<scope>` is declared `article`; a scope that is not declared is `R26327 widening_unretirable` (note "bench scope not declared"), and a scope declared `rig` is `R26327 widening_unretirable` (note "rig closes nothing on the plant"). The `article` label is the author's attestation: the toolchain cannot check that a bench declared `article` ran on the real article. hematite declares its scopes in its own source spelling (`bench_scopes { .. }`, hematite 9.1); this table is the quartzite, cuprite and galena home.

**`[policy]`** (the workspace ceilings). **Policy homes and precedence (decision N14-L356).** There are two homes and one order. `[policy]` in the root `lithos.toml` sets the workspace ceiling of every key below. A file-level `policy { ..std.policy, .. }` block may be written in a source file of any of the five products ([lithos 3](../03_syntax/README.md)); it applies to the items of its file, may tighten any key, and may loosen a key only up to the `[policy]` value: a count key at most the `[policy]` number, `min_grade` no lower than the `[policy]` grade, `min_serials` no lower than the `[policy]` number, a list key a subset of the `[policy]` list, `retire_age_report` no longer than the `[policy]` duration. A count or duration key the block does not write takes the `[policy]` value (decision N14-L438). A source value past the ceiling is `M00128 policy_exceeds_workspace`, naming the key, both values and the `[policy]` line to edit; raising a ceiling is therefore always one reviewed edit of the root manifest. A product with no source block reads `[policy]` as written. `min_serials` is a policy key only: no `envelope { }` or other block sets it. No third home exists (no per-member manifest table, no `policy` inside an `assembly`).

| Key | Type | Default | Meaning |
|---|---|---|---|
| `waivers` | integer | 0 | ceiling on ordinary exceptions (CANON K10) |
| `dep_waivers` | integer | 0 | ceiling on waivers inherited from dependencies |
| `retire_waivers` | integer | 0 | ceiling on `retire` rows (CANON K10) |
| `min_serials` | integer | 3 | default effective `min_serials` for fits (CANON K17) |
| `retire_age_report` | duration (`"90d"`) | `"90d"` | age after which `show --expiring` reports a `retire` row (CANON K10) |
| `admit_attested` | array of tool names | `[]` | tools whose `attested` carries a release admits (`P00206 adapter_tool_unlisted` otherwise) |
| `min_grade` | grade word | `"assumed"` | the minimum grade a release admits for an inline claim row (the admit rule, lithos 4.6); exports and keyworded rows carry their own `at` |
| `admit_contract` | array of board names | `[]` | cuprite stub boards whose `contract` rows a release admits (lithos 4.6) |
| `eol_fail_serials` | integer | 3 | distinct failing serials of one lot on one end-of-line step above which `T50215 eol_step_fallout` refuses (lithos 11.6) |
| `returns_fail_serials` | integer | 3 | distinct `returned(..)` serials failing one step above which `T50217 returns_step_fallout` reports (error at `--release`; lithos 11.6) |
| `reworked_closes` | bool | `false` | whether reworked serials alone may close a `bench(..)` requirement (lithos 11.6) |

**`[adapters.<id>]`** (one table per external evidence adapter, [lithos 4](../04_regolith/README.md); the adapter runner ships with the evidence tier, v0.5; in v0 the table is parsed and validated and `derived adapter.<id>(..)` is not run (a `derived adapter.<id>(..)` call is `R10213 form_of_later_version` in v0; decision N14-L718)):

| Key | Type | Required | Meaning |
|---|---|---|---|
| `tool` | string | yes | the tool name used in `attested(<tool>, <version>)` |
| `version` | string | yes | the exact tool version |
| `kind` | `"tool" \| "lab_report" \| "verdict"` | yes | fact adapter, signed lab report, or verdict adapter |
| `binary` | `"sha256:<hash>"` | yes | the tool executable, or the `adapter pin` manifest of its tree |
| `parser` | `"sha256:<hash>"` | yes | the parser that turns tool output into canonical carry text |
| `data` | array of `"sha256:<hash>"` | no | further pinned files or tree manifests |
| `request` | table `field = "<flag>"` | yes | the request mapper over hashed input contents |
| `carry` | carry kind | yes | the kind the adapter yields |
| `step` | string | for `bench_result` | the bench step the result records |
| `fields` | table `"<tool field>" = "<carry field>"` | yes | the closed field map |
| `ignore` | array of tool field names | no | fields deliberately dropped |
| `completion` | expression string | yes | the success predicate (`"exit_code == 0"`) |
| `kinds` | table | for `verdict` | the verdict map |
| `fingerprint` | string | for `verdict` | the verdict fingerprint |
| `checker` | regolith checker name | for `model_derived` | the kernel checker that recomputes from the request inputs |
| `max_posture` | posture string | yes | at most `attested(<tool>, <version>)`, or `model_derived` with a `checker` (`P00204 adapter_posture_exceeded` otherwise) |
| `network` | array of endpoints | no (default `[]`) | the endpoints the workspace grants under `--licensed`; nothing the tool ships can set it |
| `env` | array of variable names | no (default `[]`) | environment variables passed through to the tool; their names, never values, are written in `---notes` (decision Q244) |

A custody field filled from report text (`"Engineer" = "custody.operator"`) is the lab's statement, not an identity lithos verified; what is checked is a `labs` key's signature over the raw report bytes named by `report_hash`. Only a `kind = "lab_report"` adapter whose raw report is signed by a `labs` key enters `measured`; third-party attestations otherwise grade `estimated` (decision Q638).

**Smallest manifest.** What `lithos init` writes in a directory with no `lithos.toml` (10.1), and the smallest manifest `lithos check` accepts:

```toml
edition = "0.1"

[workspace]
members = []

[toolchain]
lithos = "0.1.0"
build  = { "x86_64-linux" = "sha256:<install manifest hash>" }

[policy]
waivers = 0
dep_waivers = 0
retire_waivers = 0
```

`lithos init --member board --product cuprite` then creates `board/` and adds `"board"` to `members`; it writes no member `lithos.toml` and no product table, both being inferred (Members, below; decision N14-L432). A required key that is missing is `M00125 project_invalid`, naming the key and the line to add.

**Members (decisions N14-L432, N14-L433).** A project has one `lithos.toml`, at its root; a package it vendors or publishes has one more. A member directory needs none. A member without one is read as `name` = the directory name, `products` = the products whose source extensions occur in its source set (`.qz` quartzite, `.gln` galena, `.cup` cuprite, `.hem` hematite, `.flu` fluorite; possibly none), and `version` = `[workspace] version`. A member that writes a `[package]` table is read as written, with all three required keys. A directory name that is not a package name (Package manifest, below) needs a written table.

`members` is an explicit list, so that a directory joins the workspace only through a reviewed line: an entry holding `*`, `?`, `[` or `{` is a glob and is refused, and an entry that names no directory is refused; each is `M00125 project_invalid` at the entry.

`members = ["."]` makes a one-directory project: the root is its own member. It is accepted only as the sole entry (`.` takes every source under the root, so it would overlap any other member). Its source set passes over every `[dependencies]` `path` directory and every directory whose name starts with `.`, besides `derived/`. It writes no `[package]` table (the root `lithos.toml` is the workspace manifest), and its `name` is the root directory's name lowercased, with every character outside `a-z`, `0-9`, `_` and `.` replaced by `_` and `p_` put before a segment that does not start with a letter.

**Member source set (decisions N14-L329, N14-L433).** A member's sources are every file with its product's extension under the member directory, recursively, outside `derived/` and `.lithos/` (for the member `.`, also outside the directories Members names). One file holds any number of items, and a member may hold several programs or boards; `lithos check` compiles all of them. A file under a member's `tests/` directory is a source like any other (decision N14-L420): a product's `check` compiles its items, and its `build` reads the file too, so a syntax error there refuses a build. The items of lithos 11 (`test`, `world`, `bind`, `suite`, `cosim`) add no byte to an image a `build` writes, and a `probe` adds bytes only where `budget { probes: }` keeps it (quartzite 27.1); they are inputs of `lithos test` and of its `sim` build (11.3).

**Worked example.**

```toml
edition = "0.1"

[workspace]
members      = ["firmware", "board", "enclosure"]
stores       = { lab = "file:///srv/lithos-bench" }
ledger_store = "lab"
operators    = { alice = { key = "ed25519:MCowBQYDK2VwAyEA..", valid = "2026-01-01..=2027-12-31", signs = ["bench_result"] } }
labs         = { emc_house = { key = "ed25519:MCowBQYDK2VwAyEA..", valid = "2026-01-01..=2027-12-31", signs = ["bench_result"] } }

[toolchain]
lithos = "0.1.0"
build  = { "x86_64-linux" = "sha256:c41d..", "aarch64-macos" = "sha256:2b77.." }
cc     = { name = "arm-none-eabi-gcc", version = "13.2.1", flags = [], sha256 = { "x86_64-linux" = "sha256:1f08..", "aarch64-macos" = "sha256:90ce.." } }   # optional (N14-L399): read only by the 41.10a header check; no build compiles with it; delete the line if no foreign block needs the check

[dependencies]
"std.materials"     = "2.1"
"std.media"         = "1.4"
"shop.acme.process" = { version = "2026.07", path = "../pkgs/shop.acme.process" }
"lib.ti"            = { version = "0.9", path = "../pkgs/lib.ti" }

[quartzite]
version = "0"
[cuprite]
version = "0"
[hematite]
version = "0"

[sim]
backends = ["host"]

[policy]
waivers       = 0
min_serials   = 3
admit_attested = []

[adapters.emc_lab]
tool        = "emc-lab-report"
version     = "3"
kind        = "lab_report"
binary      = "sha256:5d0a.."
parser      = "sha256:e11b.."
request     = { report = "--in" }
carry       = "bench_result"
step        = "emc.radiated"
completion  = "exit_code == 0"
fields      = { "RE_margin_dB" = "value", "Engineer" = "custody.operator" }
max_posture = "attested(emc-lab-report, 3)"
network     = []
env         = []
```

Which carries are locked is not in the manifest: the `[locked]` lines of `lithos.lock` are (10.1). A version bump in `[dependencies]` is applied with `lithos update <package>`; until then `lithos check` reports `M00101 lock_mismatch` for that package.

## Package manifest: `[package]`

Since 1.0: [22. The command `lithos`](../../quartzite/1.0/22_the_command.md) goes before this text.

A package directory holds a `lithos.toml` with one `[package]` table. A member directory may hold one, to override an inferred value (Members, above), with nothing else in it (per-product `policy { }` blocks live in source).

| Key | Type | Required | Meaning |
|---|---|---|---|
| `name` | string (dotted, lower snake segments: `lib.ti`, `std.materials`, `firmware`) | yes | the package name |
| `version` | string | yes | the package version |
| `products` | array of product names | yes | the products whose sources or facets the package holds |
| `files` | array of glob patterns | no (default: every file) | the files that are package content |
| `requires` | table `"<name>" = "<version>"` | no (default: none) | the packages whose rows this package's files `use` (decision N14-L381). v0 resolves nothing through it: the workspace `[dependencies]` must itself list every required package at that version, and a `requires` entry the workspace lacks, or lists at another version, is `M00117 package_unknown` naming the requiring package and the line to add. A package that reads another package's rows without a `requires` entry is the same code |

```toml
[package]
name     = "lib.ti"
version  = "0.9"
products = ["cuprite", "quartzite"]
files    = ["parts/**", "facets/**", "README.md"]
```

**Package hash.** The `[packages]` hash of a package is the in-toto `dirHash1` over every file of the package directory (relative paths sorted by bytes, symlinks hashed as their targets' bytes), not only its facet and proto rows, so a `.sv` body, a `.mem` image or a script in the package is bound too (decision Q188). Every package read checks the rows it loads against this hash; a mismatch is `M00101 lock_mismatch`, never a re-fetch.

## Keys

`lithos key new <name>` writes the public half into `operators` and the private half to the user's config directory (10.1), never into the workspace; a private key file anywhere under the workspace root is `M00112 key_in_workspace`, class 5. The private key file is PEM PKCS#8 (RFC 8410; first line `-----BEGIN PRIVATE KEY-----`), and `M00112 key_in_workspace` fires on any regular file of at most 4 KiB under the workspace root that holds a line `-----BEGIN PRIVATE KEY-----` or `-----BEGIN OPENSSH PRIVATE KEY-----`, by content and never by name or mode (decision N14-L335). The private key file is unencrypted ed25519 with file mode 0600; there is no passphrase, agent or hardware token in v0, so a shared bench PC means a shared signer (decision Q217). `key new` writes an unscoped entry; scoping it with `valid` and `signs`, and retiring it, are reviewed edits of `lithos.toml`. `adopt` and `seal` require `--by`; `bench run` and `bench import` take `--by` or the single matching key (10.1). `lithos show --keys` lists every key with its window and the entries it signed. Image signing, key rotation and revocation lists are later (decisions Q47, Q98).

**A leaked key.** v0 has no revocation list. A leaked operator key can sign bench entries (which also need write access to the ledger store, whose mount permissions are its only write control) and custody records (which reach the tree only through a reviewed commit). When a private key leaks or is lost:

1. In a reviewed edit, give it a `valid` window: start at or before its earliest signed entry (`lithos show --keys`), end at the last date you can vouch for it. A start after an entry turns that entry `R00810 signature_invalid`.
2. In a one-key workspace, first run `lithos key new` for a new key and commit the manifest.
3. Append the next real bench entry under another key: a retired key is blocked only after a later entry by another key, because key validity is judged at `appended_at`. Until that entry lands, the leaked key can still append inside its window.
4. Review every custody record signed by the key; a custody signature is judged against the window at its record's `date` (decision Q177).

A leaked `labs` key is retired the same way, by setting its `valid` end to the last trusted signature date; every report it signed later fails `R00810 signature_invalid` at re-check and loses `measured` (decision Q80).

## Toolchain

`[toolchain]` pins the version and a per-platform `build` hash of the whole install tree; every verb of every shipped binary run by an install whose version or tree hash differs refuses with `M00113 newer_release_needed` (class 5), the message naming the tool and printing both values.

- **Distribution** (decision Q92). What exists today: no toolchain release has been made, so there is no archive to download and no install step to follow yet (lithos 1.7, What exists today). The rest of this item is the plan for a release. Each toolchain release ships one archive per gated platform, `lithos-<version>-<platform>.tar.zst`; its extracted tree is the install whose `dirHash1` the `build` entry pins. Installation is extract and put its `bin/` on `PATH`; lithos downloads nothing and has no installer verb. A workspace starts from a hand-written `lithos.toml` and `lithos init`; there is no scaffolding verb.
- **What `build` covers.** The whole install tree: every shipped binary, the std package directories and the cards (decision Q188). A product binary run directly (`qz build`) checks itself against the same pin. A std data package is therefore bound by the toolchain pin and by its own `[packages]` line.
- **C compiler pin (optional; decision N14-L399, replaces Q397).** `qz` compiles, assembles and links firmware itself (quartzite 29.5): a build installs no C compiler, and a workspace with a quartzite member needs no `cc` table. Where `cc` is written, `qz` runs that compiler only for the header check of a foreign block (quartzite 41.10a) and links nothing it produces; `cc.sha256` is enforced by `M00113 newer_release_needed` and recorded in the `build_report`, and `cc.flags` reaches that check only. The compiler proper behind the driver is assumption A3b, trusted as installed. With no `cc` the check does not run and the report says so. lithos downloads no compiler (Distribution, above).
- **Version bumps.** The pinned version, not the build hash, is what a request reads (the release record's `verifier` version, and the `producer` line of a carry whose producer ships inside the install), so a rebuild of one version stales nothing and a version bump stales those carries (`R26005 carry_stale`). Bump the pin in one commit, install the new build locally and in CI, run `lithos derive --relock --stale` and commit the relock separately; the two commits travel in one pull request, since the bump commit alone fails `check --readonly` by construction. The bump prints each product's tier before and after and the rules added, codes retired and grades moved (decisions Q667, Q668).
- **Editions a toolchain accepts (decision N14-L382).** A toolchain accepts the specification edition it was released against and the one edition before it, in which retired spellings still carry their fix-it (`R10214 other_language_word`); `lithos --version` prints the accepted editions. A manifest whose `edition` the running toolchain does not accept is `M00113 newer_release_needed`, the message printing the manifest's edition and the accepted set. Toolchain 0.1.x accepts edition `"0.1"` only, there being no earlier one.
- **Tier `"1"` is not version 1.0.** A product table's `version = "1"` names the v1 column of that product's cut table. Toolchain versions are all 0.x (lithos 14.6.1); no toolchain 1.0 is planned in this edition, and a 0.x toolchain may carry a product at tier `"1"`.
- **Tiers.** One tier per compiler per toolchain release (decision Q115): a product table's `version` must equal the tier the toolchain carries. A bump that moves a tier can stop a shipped product releasing (a rule not yet in its old tier now refuses); the bump report names each such rule.
- **Numeric profiles.** A toolchain keeps every numeric profile version it has shipped and evaluates an older one when a carry's request names it (decision Q635).
- **Tool bill of materials.** The release record's `verifier`, `cc` and `engines` fields plus the `build_report` list every pinned tool the release check and the release build ran, and every `[engines]` line a ledger result names under a key of its `engine_hash`. Not listed: the A3 components (named by assumption only), a process a pinned engine starts (Engines, below), and the install that wrote a committed `host`, `target(..)` or bench result where it is not the checking install (its build hash is in that result's `engine_hash`).

## Engines

External engines (Verilator, Yosys, nextpnr, Project Trellis `ecppack`, Renode, SymbiYosys, eqy) and the `feldspar-*` producer packs are processes, never linked and never vendored, pinned in the `[engines]` section of `lithos.lock` (CANON K20). The ids a result can name as its engine are one closed set per toolchain release, in two classes with one lock rule each (decision N14-L99). (1) Pinned engine ids: `verilator`, `yosys`, `nextpnr-ecp5`, `ecppack`, `renode`, `sby`, `eqy`, each `feldspar-<pack>`, and `simavr` (the harness binary of lithos 11.13). Each is an executable on `PATH` with a known version query; its entry is its `[engines]` line for the platform, written only by `lithos update engine:<id>` on that platform (10.1; for `simavr` the `ci-avr` job runs that call in each scratch workspace, with `--release`, after it builds the harness, so no committed lock holds a `simavr` line); at most one line of the id is marked `release`, on the workspace's one `release` platform (CANON K20); a missing line is `M00120 engine_missing` and a missing executable `M00122 program_missing`. A process a pinned engine starts (the SAT or SMT solver behind `sby` and `eqy`; CalculiX or Code_Aster under `feldspar-fea`) has no id and no line in v0: the lock does not pin it, no hash covers it, and a result names the pinned engine only. The parity oracles of lithos 11.12 (ngspice, Icarus Verilog, OpenModelica and the others) are pinned in `conformance/parity/engines.toml` and never in a lock. (2) Install backends: `host`, `target(<mcu>[, lockstep])` and, from v0.5, `galena` and `rig(<name>)` (10.3), the backends that run inside `lithos-sim`. They are part of the toolchain install, as is the bench runner (`lithos bench run`, lithos 11.6), so they have no `[engines]` line and no `update` call: the `engine_hash` of their results is the `[toolchain] build` hash of the install that ran them (Toolchain, above), recorded and compared with no lock line, so such a result is from a `release` platform whatever platform or build of the pinned version wrote it, a rebuild of that version lapses and stales nothing (Version bumps, above, which alone says what a version bump stales), and neither `M00120 engine_missing` nor `M00122 program_missing` is ever raised for them (a wrong install is `M00113 newer_release_needed`). In every `[engines]`, `M00120 engine_missing` and `M00122 program_missing` rule of this specification "engine" means a pinned engine id. Every result carry records `engine_hash`; the comparison with the lock is made once, at ingestion: a mismatch is `report` for a result that enters no ledger and `error` (nothing written) for one that closes a residual, backs a `retire` row or becomes a golden; a later change of the lock line is never an error (a `retire` row expires, a closure lapses, CANON K10, K20). The engine hash of an install backend is the toolchain build hash (U-D65). An engine whose executable is absent on the host is `M00122 program_missing`, class 2; a lock that lacks the line (for the host platform of a verb that must run the engine, or at release for an engine a ledger result names) is `M00120 engine_missing`, class 1.

## Store backends

- **`file://` only** (U-D24, decision Q103). The only store kind in v0 is a `file://` directory, for both the blob store's `[store] remote` and the ledger store. Its path must be on a local or POSIX-atomic filesystem for writers: on an NFS or SMB share exclusive create is not reliably atomic, two appends can both succeed, and the symptom is a divergence that `lithos check` reports as `T50304 bench_ledger_diverged`. A read-only reader may mount a share (10.1, Continuous integration). Remote stores with compare-and-swap or conditional put are later.
- **Moving a store** (decision Q320). A store's path is changed by a reviewed edit of its `stores` uri; the chain is identified by its entry hashes, not its path, so a move changes no entry. There is no per-host path override in v0.
- **Restore.** After a loss, the committed ledger-index line in version-control history is the check on a restored store: a chain whose entry at the committed sequence number is the committed head is accepted. A snapshot taken mid-append can leave a `HEAD.lck`, reported by `T50305 bench_ledger_append_conflict` once older than 60 s and removed by the operator. Retention and backup are the project's.
- **Total loss** (decision Q362). With no copy, the committed index names a head no store holds (`T50302 bench_ledger_unresolved`). The project names a new store in `stores` and `ledger_store` in a reviewed edit; `lithos sync` then starts a new chain (the ledger-index line names its store, 10.1, rule (a)), and every bench entry the releases need is re-run and signed.

**No ledger store.** `ledger_store` is optional; without one `check --release` reads no bench evidence, every `requires: tests [bench(..)]` entry is `T50202 level_not_satisfied`, `meas` cells are `est`, `M00110 ledger_store_unusable` never fires from `check`, and `bench run` and `bench import` refuse with `M00110 ledger_store_unusable` (decision Q265). A local `file://` directory is an admissible ledger store.

## Data packages

Rows that many products read are data, not code, and live in pinned packages. Regolith owns every schema (the record schemas and the capability-row schema, [lithos 4](../04_regolith/README.md)); magnetite packages own only rows. A product may extend a row but never fork a schema.

| Package | Contents | Schema owner | Tier |
|---|---|---|---|
| `std.materials` | material rows (density, modulus, yield, thermal) | regolith record schema | v0 |
| `std.media` | fluid and gas property rows | regolith record schema | v0 |
| `std.process` | the public capability-row schema for manufacturing processes, with no shop rows | regolith capability-row schema | v0 |
| `shop.<name>.process` | one shop's process rows (`ream IT7 3mm..=30mm .shop_measured(..)`), owned by the user | regolith capability-row schema | user |
| `std.tables` | the public tables the toolchain ships: supply-event tables (`std.tables.dc24`, `std.tables.auto12v`), `std.tables.eia_size` (EIA inch size codes with body dimensions and a default footprint id per passive class) , `std.tables.testpoint` (a default footprint id per probe class) and `std.tables.kicad_formats` (KiCad series, `.kicad_pcb` file version and netlist format; cuprite 7.20, grown by toolchain point releases). Licensed standards tables (IPC, IEC clearance, ampacity and trip tables) never ship: a user transcribes them into a package named `tables.<name>`, cited by clause | regolith capability-row schema | v0 |
| `std.pumps` | pump curve bands by model and acceptance grade | regolith record schema | v0 |
| `std.tol.iso`, `std.fasteners` | ISO 286 and ISO 2768 rows (transcribed, `origin: .handbook`) and fastener rows, read through `tables <package>` (CANON K47 tables packages) | regolith capability-row schema | v0 |
| `std.meters` | fluorite `Meter` kinds by what they measure, with the accuracy classes each admits | regolith record schema | v0 |
| `std.fittings` | fluorite fitting loss rows (K bands with Re ranges) and the table `correlations` of registered friction correlation rows (Colebrook with its `scatter`) | regolith capability-row schema | v0 |
| `std.valves` | valve coefficient constants per standard (`rho_ref`, `N1`, `N2`, `N4`) and, per row, `fl`, `xt` and `characteristic_tol` | regolith capability-row schema | v0 |
| `std.jedec` | JEDEC `theta_ja` rows by package (a standard test board, never this assembly; fluorite 3.3) | regolith capability-row schema | v0 |
| `std.sites` | site boundary rows a fluorite `boundary from std.sites.<row>@<hash>;` reads (fluorite 2.5) | regolith record schema | v0 |
| `std.instruments` | instrument class defaults for bench entry resolution | regolith record schema | v0 |
| `std.policy.*` | opinionated policy packs (`std.policy.derating`), applied only when a policy names them | the product reading the policy | v0 |
| `std.control` | the regolith-checked spec of the control primitives (`PidCfg`, `PidState`, `clamp`, `back_calc`, `rate_limit`, `limiter`, `SatFace`); `qz` ships the implementation (CANON K28) | regolith | v0 |
| part libraries (`lib.<vendor>`) | part-identity header and facets per `vendor.mpn@datasheet_rev` | header: regolith; each facet: its product | user |
| supplier carries (`vendor.<supplier>@<date>`) | stock, price and lifecycle rows, pinned by date, with an expiry | regolith record schema | community producer |
| fact layers (`.qzp`, `.qzf`) | the architecture, IP-block, part and bootloader facts a quartzite program reads | regolith record schema | v0 |

In the std 0.1 release (toolchain 0.2) the fluorite rows `std.media` `water`, `std.pumps` `grundfos.cm3-4`, `std.fittings` `elbow90`, `air_vent` and `correlations.colebrook`, and `std.valves` `constants` are of origin `.assumed` (illustrative bands; the tour counts them, [lithos 14.5.8](../14_implementation_plan/14_5_first_vertical_slice.md); decision N14-L82).

Every capability row carries a value `Band`, an `origin` (`.handbook`, `.vendor`, `.shop_measured(cpk, n, date)`, `.assumed`), a `source` and an `expires:` date. A row with no source cannot enter a proof (`R25903 row_without_source`); a read after expiry is `R25902 capability_expired` on every claim that read it, waivable by `assumed(capability_expired, because: "..", expires: "..")` on the claim and counted; the message names the package, the row id and the expiry date. A consumer names a row by package and id and the lock pins the package hash, so a datasheet update is a visible diff in `lithos.lock` and stales exactly the carries that read the changed rows.

**Loading.** `std.update` and the other `std.*` modules a program's `use` names are compiler libraries of their owning product and move only with the toolchain. The std data packages above are rows, chosen in `[dependencies]` among the versions a toolchain release carries (`M00117 package_unknown` otherwise); a std data package moves with a toolchain upgrade, or by naming a newer version that the installed toolchain carries and running `lithos update` (decision Q634). A std data package needs a `[dependencies]` entry exactly when a source names it: a `use` line (`use std.tol.iso;`, `use std.media.water;`), a `tables <package>` clause, or a `derived std.<package>.<table>` read; rows a product reads through one of its own words without naming the package (`std.tables.eia_size` for a `size:` code, `std.policy.derating` for a `derating:` line, `std.tables.testpoint`, the fluorite fitting, valve and meter words and the default friction row) load from the std version the pinned toolchain carries, and the `[toolchain]` pin covers them (decision N14-L63); a `[dependencies]` entry naming such a package is allowed and then pins the version read (one the toolchain carries, `M00117 package_unknown` otherwise), as the tour and slice 2 do for `std.fittings`, `std.valves` and `std.meters`. The release record's `policy` field hashes a policy pack, which is such a data package.

**What ships.**

- **Standards tables** (decision Q6). `std.tables` ships the schema plus public-domain and self-measured rows, each with `source`. NEC, IEC and IPC numbers come from user packs; std cites a standard by clause and never reproduces its table.
- **Process rows** (decision Q3). The schema is public in `std.process`; the rows live in per-shop packages the user owns.
- **Supplier data** (decision Q7). No supplier is a first-party producer. Supplier rows enter as pinned community-producer carries (`from vendor.lcsc@2026-10-01`); an unpinned source is illegal in a proof, live supplier queries are not a form in any language, and an expired supplier carry is `R25902 capability_expired` like any row.
- **Facility power** (decision Q5). Grounding schemes, protective devices and trip curves arrive as a pack, not in std ([cuprite 7.9](../../cuprite/7_9_facility_power.md)).
