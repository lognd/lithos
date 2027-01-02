Up: [chapter 10 index](README.md) | Prev: [chapter 10 index](README.md) | Next: [10.2 magnetite](10_2_magnetite.md)

# 10.1 The `lithos` CLI

Status: current

Since 1.0: [22. The command `lithos`](../../quartzite/1.0/22_the_command.md) and [22a. Flash and console](../../quartzite/1.0/22a_flash_and_console.md) go before this text.

The CLI is the join: the one step that reads every product's carries side by side (a join over files, not a thread or database join). Anything that needs two products' outputs at once (the obligation ledger, the cycle check, facet consistency, staleness, re-derivation in every `check`) belongs to no product, so it runs here, as thin drivers over the regolith `obligation` and `carry` libraries ([lithos 4](../04_regolith/README.md)). The join is implemented once, as `regolith_obligation::join`, and only `lithos check` calls it (U-D18). The CLI makes no semantic decision a compiler could make, and never runs a producer implicitly: a producer runs only when a person or CI names it (`derive`, `identify`, `test`). Each verb has one meaning across products ([lithos 2.3](../02_boundaries/2_3_product_sheets.md)).

**One writer.** Every file lithos writes (every file under `derived/`, every `.view`, `lithos.lock`, release records, store blobs) is written by one crate, `lithos-io`, linked by `lithos` and by every product binary (U-D3). A compiler's `build` (`qz build`, `gln build`) therefore writes its image and `build_report` itself, through `lithos-io`, under `derived/<product>/<program>/`; no `lithos` verb runs a build in v0.

**Publish.** A product publishes a carry when its `check` returns the carry as a record and `lithos check` writes it through `lithos-io` to the run cache `.lithos/run/<member>/..` (ignored by git). Only committed carries live under `derived/`: producer (`derived`), measured, authored, adopted, rebound and locked carries and test results. Product-published carries, `Proof@1` carries and the workspace `ledger` carry are a pure function of the tree, are rewritten by every writing `check`, and are never committed, except a product-published carry that is locked (`lithos lock`, below); wherever this handoff spells the path of one of them `derived/<product>/..`, its root is `.lithos/run/`. Publish is not a verb: it is the write step of `lithos check` for every carry a product exports (`board_netlist`, `Obligation@1` rows, `interface`, `regmap`, ..). CANON rows that say "computed by cuprite at publish" (K8) mean at this step. Producer outputs (`feldspar-*`) are written by `derive`, `identify` and `test`, never by `check`.

New to the command line? Read First errors (below) and the sample under Workspace check. The Continuous integration recipe is for a team.

## Conventions for every command

**Command record.** Every command below is specified by one table with seven rows:

| Row | Meaning |
|---|---|
| Synopsis | the exact argument grammar; `<x>` an argument, `[..]` optional, `a \| b` a choice |
| Tier | the product tier that ships the verb: core (v0), evidence (v0.5), analysis (later) (U-D17); toolchain release in brackets ([lithos 1.4](../01_overview/1_4_tiers.md)) |
| Inputs | every file and store the verb reads; a verb reads nothing else |
| Outputs | every file the verb writes (through `lithos-io`); "nothing" means it writes no file |
| Exit | the exit classes the verb can return (Exit codes and machine output, below), besides class 1 for the two cases the Codes row states for every verb |
| Codes | the registered codes the verb itself raises, always `<code> <slug>`; codes raised by the compilers it runs are theirs; an unknown `lithos.toml` key is `M00104 word_unknown` in every verb that reads the manifest (10.2), and a wildcard as a subject is `M00102 subject_unnamed` in every verb that takes one (Subjects, below), each listed or not and each exit class 1 |
| Determinism | what the output is a function of, and what varies between runs |

**Global flags.** Every verb accepts `--format text | json` (default `text`; `json` prints the stream of Exit codes and machine output, below) and `--workspace <dir>` (default: the nearest ancestor directory holding a `lithos.toml` with a `[workspace]` table). `lithos --version` prints `lithos <version> build=sha256:<hash>` (the per-platform `[toolchain].build` manifest hash of the running install, 10.2) and exits 0; every product binary accepts `--version` with the same form. A binary that is not run from an extracted release tree (a development or test build) has no install to hash and prints `build=none`; it can equal no `[toolchain] build` pin, so it makes no pin comparison, names `toolchain_pin` among the checks it did not run (Exit codes and machine output, Outcomes without a code) and refuses `--release` with `M00113 newer_release_needed` (decision N14-L425). An argument outside the grammar of the verb table (an unknown verb or flag, a flag without its value, no verb) is `M00104 word_unknown` with `span: null`, the message printing the nearest verbs or flags (decision N14-L421). With no `lithos.toml` holding a `[workspace]` table in the working directory or above it, or in the `--workspace` directory, every verb but `init` is `M00125 project_invalid` with `span: null`, file `lithos.toml` and key `[workspace]`; its fix-it says to run inside the workspace or to name it with `--workspace <dir>` (decision N14-L424). Test builds of `lithos` and of every product binary (never a release install) also accept `--inject-defect <name>`, a fault name of the closed list of lithos 11.11 (defect cases); a test build of `lithos check` passes the flag through to every member run. `cup check` and `qz check`/`qz build` also accept the opt-in flag `--deny-unchecked`: with it, an item the run reports unchecked (the `not checked` and `unchecked claims` lines) is `M00129 open_row_denied` (class 1) and nothing is written; without it the exit code is unchanged (decision N14-L502).

**Subjects.** A subject argument is a carry id spelled per CANON K1 (`cuprite:esc_a.board_netlist`, `cuprite:esc_a.drive_a.fit`); no verb accepts a wildcard as a subject (`M00102 subject_unnamed`). `#fit=<n>` appears only on plant and dynamics read sites, never on a subject argument. A board subject in a carry, row or proof id carries `@<rev>` whenever the workspace holds two or more revisions of that board, and always in `lithos.lock`; a printed row of a one-revision board omits it (CANON K1, decision N14-L27).

**Determinism rule.** Unless its Determinism row says otherwise, a verb's output bytes are a pure function of: the source bytes; the accepted carry hashes; the resolved package hashes; the manifest and policy; the build selection; the numeric profile version and environment; the toolchain version and, where a build reads one, the `cc` pin; the store and ledger-store contents up to the head it reads; and the evaluation date, read once at verb start from the host UTC clock, or `--as-of` ([lithos 13](../13_compiler/README.md), the eight compiler inputs). Host name, wall time, worker count and absolute paths never enter an output byte; they go to stderr or to excluded `---notes`. The three recorded fields `as_of`, `vcs_revision` and `lock_hash` are recorded and printed and never compared (decision Q166).

**State changes.** Every verb logs each state change on stderr and exits nonzero on any refusal, with a registered code and fix-it ([lithos 4](../04_regolith/README.md), the diagnostic registry).

## Verb index by tier

| Verb | Tier [toolchain] | Writes | One line |
|---|---|---|---|
| `init` | core [0.1] | `.gitattributes`, `.gitignore`, clone git config, `lithos.toml`, `lithos.lock` (when absent) | one-time per clone: merge driver and ignore lines; the smallest manifest; with `--member`, a member |
| `check` | core [0.1] | product carries, `ledger`, release records | the workspace join |
| `check --ladder` | core [0.1] | as `check` | also prints the ladder: residuals, debts, premises |
| `derive` | core [0.1] | `derived/`, `lithos.lock` | run named producers for unlocked or relocked carries |
| `lock`, `unlock` | core [0.1] | `lithos.lock`; `derived/` (the body of a locked product-published carry) | pin or unpin one derived, rebound or product-published carry |
| `update` | core [0.1] | `lithos.lock` | re-resolve one package or engine |
| `sync` | core [0.1] | `lithos.lock` `[computed]` | producer-free refresh of computed lines |
| `fmt` | core [0.1] | source files | canonical layout |
| `fix --decide` | core [0.1] | source files | write every decision a profile default can supply, as reviewable text |
| `show` | core [0.1] | nothing | print a carry, a release pack, expiring items, keys |
| `explain` | core [0.1] | nothing | print a diagnostic's registry row and card |
| `why` | core [0.1] | nothing | print the derivation behind a row or cell |
| `view` | core [0.1] | `.view` files | regenerate gutter sidecars |
| `diff` | core [0.1] | nothing | request difference, then body difference |
| `key new` | core [0.1] | `lithos.toml` `operators`, user config | create an operator key |
| `seal` | core [0.1] | the file's hash fields and custody record | vouch for a hand-written or measured file as found |
| `adopt` | core [0.1] | `derived/` | turn a machine carry into an authored one |
| `rebind` | core [0.1] | `derived/`; for a locked subject, its `[locked]` line | keep values, recompute the request, re-run checkers |
| `test --level sim` | evidence, pulled into core [0.1] | `TestResult@2`, `counterexample`, `coverage`, store blobs | run `sim` tests |
| `identify` | evidence, pulled into core [0.1] | `Fit@1` and fit carries | fit model coefficients to measured carries |
| `test` (other levels and flags) | evidence [0.2] | as above, goldens in `lithos.lock` | the full test runner |
| `cosim`, `coverage` | evidence [0.2] | carries, store blobs | co-simulation; coverage report |
| `bench plan \| sheet \| run \| import` | evidence [0.2] | `bench_procedure`, ledger store, `lithos.lock` `[computed]` | the bench flow |
| `impact` | evidence [0.2] | nothing | what a change touches |
| `adapter pin` | evidence [0.2] | the manifest file it names | hash a tool tree for an adapter |
| `view inspect` | evidence [0.2] | nothing | which instrument or step observes each row |
| `gc` | evidence [0.2] | `.lithos/store/` | delete unreferenced blobs |
| `reproduce` | evidence [0.2] | nothing | re-run producers and compare |
| `vary` | analysis [0.3] | nothing | move one source over a range |
| `diff --with` | analysis [0.3] | nothing | compare against a revision, case or bench result |
| `build` | analysis [0.3] | as the product build | dispatch to a product `build` |

`test --level sim` and `identify` belong to the evidence tier but ship with the core tier, because the first vertical slice needs a `sim` result and a fit (U-D17). There is no `lithos watch` in v0; editors re-run `check` (U-D66). There is no `lithos publish` verb (Publish, above).

## Command reference

### `lithos init`

| Row | Value |
|---|---|
| Synopsis | `lithos init`; `lithos init --member <dir> --product <product>` |
| Tier | core [0.1] |
| Inputs | the enclosing git clone (`git rev-parse --git-dir`), `.gitattributes`, `.gitignore`, the clone's git config |
| Outputs | `.gitattributes` lines `lithos.lock merge=lithos`, `derived/** merge=lithos`, `derived/** eol=lf`, `*.lart eol=lf`, `lithos.lock eol=lf`; `.gitignore` lines `lithos.lock.lck`, `.lithos/`, `derived/ledger/`, `derived/**/*.bin`, `derived/**/*.bit`, `derived/**/*.elf`, `*.lithos.dep`; git config `merge.lithos.name` and `merge.lithos.driver = lithos merge-driver %O %A %B`; with no `lithos.toml`, the Smallest manifest of 10.2; with `--member <dir> --product <product>`, the directory `<dir>/` and the `members` entry; with no `lithos.lock`, a `lithos.lock` with a `[packages]` line for every `[dependencies]` entry (as `lithos update` writes it; an existing lock is never touched) |
| Exit | 0, 1 |
| Codes | `M00121 not_a_clone` (not inside a git clone) |
| Determinism | idempotent: a second run on the same clone changes nothing and never removes a line it did not write |

Outside a git clone `init` refuses with `M00121 not_a_clone` and prints the lines a user adds by hand under another version-control system (U-D52). The `eol=lf` lines stop a checkout with `core.autocrlf` from rewriting carries with CRLF line endings, which would fail `R26004 carry_hand_edited` (U-D51). The ignore lines keep release records and images out of the repository: records travel only in the CI archive (decision Q266), and the image is a build output (decision Q24); everything else under `derived/` is committed (the run cache `.lithos/run/` holds what `check` recomputes: Publish, above). The lines are written into the `.gitattributes` and `.gitignore` of the workspace root (the directory holding `lithos.toml`, else the current directory), so a workspace nested in a larger clone (`examples/tour/`) gets its own files and its patterns match. In a directory with no `lithos.toml`, `init` also writes the smallest manifest of 10.2 (Smallest manifest: `edition`, an empty `members` list, `[toolchain]` with `lithos` and `build` filled from the running install, `[policy]` with the default ceilings). `lithos init --member <dir> --product <product>` creates `<dir>/` if absent and appends `<dir>` to `members`; it writes no member manifest and no product table, both being inferred (10.2 Members, decision N14-L432); it changes no other existing line and prints the next step (`write <dir>/<file>, run lithos check`; bare `init` prints `lithos init --member <dir> --product <product>`; [lithos 1.7](../01_overview/1_7_starting_a_new_design.md)); it never overwrites a manifest. `.lithos/` holds the local blob store; a project that shares blobs through git LFS replaces that ignore line with an LFS rule for `.lithos/store/**` (decision Q297). Merge drivers are per-clone git configuration, so every clone runs `init` once, a scratch clone included. `lithos merge-driver` is an internal entry point called only by git through that configuration (Lock and lifecycle, Merges).

### `lithos check`

| Row | Value |
|---|---|
| Synopsis | `lithos check [--release [<variant>]] [--readonly [--as-of <date>]] [--ladder]` |
| Tier | core [0.1] |
| Inputs | every member's sources and facets; every committed carry under `derived/`; `lithos.toml`; `lithos.lock`; the package directories; the `.lithos/store/` blobs cited by carries the join reads; the ledger store named by `ledger_store`; under `--release`, the image files under `derived/<product>/<program>/` and the source set of the `sources` field (Release record, below) |
| Outputs | the carries each product's check returns (Publish); the open-obligation `ledger` carry (subject `workspace`); under `--release` (not with `--as-of`), one release record per resolved selector at `derived/ledger/<selector>.lart`; a plain check also deletes orphan release records. With `--readonly`: nothing, except the release record under `--release` |
| Exit | 0, 1, 2, 3, 4, 5 |
| Codes | the kernel join codes (Workspace check, below: `R26005 carry_stale`, `R26004 carry_hand_edited`, `R26310 proof_stale`, `R26205 carry_cycle`, `R26337 computed_from_missing`, `R26301 export_unproved`, `R26302 export_refuted_or_undergraded`, `R26303 proof_without_export`, `R26309 proof_proposition_mismatch`, the K3 absence codes, `R26204 proof_hand_written`, `R26334 proof_recheck_failed`, `R26335 rev_incoherent`, `R26306 unspecified_at_release`, `R26307 allocated_at_release`, `R26308 sketch_at_release`); `M00101 lock_mismatch`, `M00104 word_unknown`, `M00106 store_ref_missing`, `M00108 lock_conflict_markers`, `M00110 ledger_store_unusable`, `M00112 key_in_workspace`, `M00113 newer_release_needed`, `M00115 carry_would_change`, `M00116 host_date_behind`, `M00118 store_hash_mismatch`, `M00119 as_of_without_readonly`, `M00120 engine_missing`, `M00123 selector_ambiguous`, `P00206 adapter_tool_unlisted`, `T50302 bench_ledger_unresolved`, `T50303 bench_ledger_stale_index`, `T50304 bench_ledger_diverged`, `R00810 signature_invalid`, `R25902 capability_expired`, `R25904 waiver_expired` |
| Determinism | a pure function of the Determinism rule inputs; two runs on one tree, one store head and one `as_of` write byte-identical carries on one host and the same verdict on any gated host (x86_64-linux; aarch64-macos is supported, not a gate, decision N14-M237; carry bytes are not compared between hosts, 13.10); `as_of`, `vcs_revision`, `lock_hash` recorded, never compared |

`lithos check` runs each member product's own check as a subprocess (`<prod> check --format records`, The records protocol, below), in scheduling rounds (next paragraph), then runs the five steps of Workspace check (below) over the records of each member's final run. It runs no producer and no compiler build. In every mode it admits only the proofs the proving stages returned in this run (CANON K33); under `--release` it also writes release records (Release record, below).

**Scheduling.** Carries zigzag between products (cuprite's `DutyMaxAllowed@1` is computed from quartzite's `Register@1` carries, which quartzite computes after reading cuprite's netlist, CANON K8), so one run per member is not enough. The CLI runs member checks in rounds. The run cache is rebuilt by every run: the rounds write to a staging directory of their own, `.lithos/run.next.<pid>/`, which starts empty and is removed when the run ends (each run holds an exclusive advisory lock on `.lithos/run.next.<pid>/.lck` while it lives, and the next check removes only a staging directory whose lock it can take; decision N14-L78) (no `check` reads an earlier run's cache, so no verdict depends on one; decision N14-L46), so a member reads only carries published in this run and committed carries from `derived/`. When the rounds end, with or without a refusal, the CLI replaces `.lithos/run/` by the staging directory in one rename under the exclusive advisory lock `.lithos/run.lck`; an interrupted run leaves the previous `.lithos/run/` whole. The published run records the `sources` hash of the tree it ran on (the `dirHash1` of Release record) and the sorted `(path, self_hash)` list of every committed carry under `derived/` when the run started (release records, images and `build_report` left out); it records both a second time with the test-owned outputs left out (every carry the `lithos test` card lists as an output: `TestResult@2`, `Trace@1`, `counterexample` and `coverage`; the `blob` lines of `[computed]` and the `carry` lines of `[locked]` that name one of them). The verbs that follow a check (`<prod> build`, `lithos test`, `why`, `view`, `lock`, `identify`, `vary`, `diff --with`) hold that lock shared and read the published carries and records from `.lithos/run/`; when it is absent, or its `sources` hash or its committed-carry list, recomputed now, differs (a source changed, a carry added, removed or changed), the verb is refused with `M00126 run_cache_absent_or_old` and the fix-it `lithos check` (decision N14-L64). A verb that writes a committed carry or a line of `lithos.lock` (`test`, `test --accept`, `identify`, `lock`, `unlock`, `derive`, `sync`) therefore leaves the published run old for the verbs after it. One exception: `lithos test` and `lithos identify` compare the second pair, the one with the test-owned outputs left out; both read those outputs from the tree and never from the published run, so a test may be run, accepted and run again, and a fit made from bench files, on one published run, while `why`, `view`, `lock`, a build and a `vary` after them need `lithos check` (decision N14-L86). Round 0 runs every member, in `members` order, each seeing the carries the earlier members of the round published. Each member run records its read set: every carry id it looked up and the K8 `hash` it found (`absent` counts as a value). Round n+1 runs, in `members` order, every member whose recorded read set differs from the carries as they stand at the end of round n (a hash changed, a carry appeared, or a carry disappeared); a member re-run in round n+1 sees what the earlier members of that round republished. The run ends at the first round that changes no carry. Under `--release` the CLI then runs one confirming round of every member against the settled carries; a member whose confirming run returns a `proof` or `carry` record different from its last run read an input it did not record, and the record is `R26310 proof_stale` (a tool defect, 11.11; decision N14-L64). Two records of one run with one carry, row or proof id are `R26207 carry_id_duplicate` (CANON K1, decision N14-L27). Only each member's last run counts: its `carry`, `request`, `claim_row`, `proof` and `diagnostic` records are the ones written, joined and printed, so a refusal that an earlier round raised only because a carry was not there yet (`R26003 subject_unresolved` on a fresh clone) is never printed. The value graph is acyclic (CANON K36) and each member's records are a pure function of its sources and the carries it reads, so the result does not depend on what the run cache held before. The number of rounds is bounded by the number of carry ids plus one; reaching the bound is `R26206 schedule_unsettled` naming the carries still changing (a feedback the `computed_from` fields do not declare). The round count is logged on stderr and enters no output byte. Under `--readonly` the rounds write to a scratch directory outside the tree, passed to each member as `--carries <dir>`.

- `--release`: also refuses every grade below `contract` that a release forbids (`R26306 unspecified_at_release`, `R26307 allocated_at_release`, `R26308 sketch_at_release`), a `contract` whose body is still `todo` (`G70105 todo_at_release`) or a stub board no `policy { admit_contract }` names ([lithos 4.6](../04_regolith/4_6_obligation_spine.md)), open coverage (`T50501 sim_obligation_open`), and every ledger-index finding of Workspace check. Bare `--release` resolves one selector per program and per member product (Selectors, below); `--release <variant>` names one release variant, which must be declared by at least one quartzite program and by every quartzite program that has a release ledger, otherwise `M00104 word_unknown` with the nearest variant names.
- `--readonly`: writes no file except, under `--release`, the release record, which is the check's output; a committed carry or pinned lock line that would change, or under `--release --readonly` an absent unlocked result carry, is `M00115 carry_would_change`, exit 4 (Readonly compare). `--release --readonly` therefore needs a writable `derived/ledger/`; it overwrites any record already at the path (an archived record is kept outside `derived/ledger/`, decision Q144).
- `--as-of <date>`: accepted only with `--readonly` (`M00119 as_of_without_readonly` otherwise); judges every `expires:` as of `<date>` instead of the host date. **Tagged trees (decision N14-L359).** A `--readonly` run with no `--as-of`, in a clean checkout whose `HEAD` commit carries an annotated git tag, reads the tagger date of that tag (the newest, when several) as `--as-of` and prints `as_of: <date> (tag <name>)` first; so a rebuild or re-check of an old release tag is judged on the date it was tagged and does not fail on waivers that lapsed since. A dirty tree, an untagged commit, a lightweight tag or a run that writes uses the host date as before; an explicit `--as-of` always wins. `--as-of <date>` writes no release record; prints the verdict this tree earns on `<date>` against the current ledger store. It is a re-judgement beside an archived record, never a reproduction of it. Under `--as-of` the `ledger` carry is left out of the readonly compare (it is a judgement at another date); every other carry is compared (decision Q128).
- `--ladder`: also prints the ladder ([lithos 4](../04_regolith/README.md), CANON K10, K20, K35): per claim named in `requires: ladder`, the sections `bench_residuals:` (with reasons such as `engine_changed`, `retire_expired(engine_hash)`), `latent_exceptions:`, `premises:` (with `premise_debt`), `retired_by_waiver:`, the totals `hil_debt` and `gating_debt` printed `about` (first order) and `inf` on `margin <= 0`, and the tests that verify no requirement (decision Q628). It changes no verdict and no written byte.

### `lithos derive`

| Row | Value |
|---|---|
| Synopsis | `lithos derive [<subject> \| --stale] [--dry-run]`; `lithos derive --relock <subject>`; `lithos derive --relock --stale [--dry-run]` |
| Tier | core [0.1] |
| Inputs | the request of each named producer carry (a compiler-formed one, 4.8: a `request` record of a pass, below; for `--relock` of a product-published carry, its `carry` record there); the carries it names; `lithos.toml` (`[toolchain]`, `[policy]`); `lithos.lock` (`[locked]`, `[engines]`); the producer binaries pinned in `[engines]` |
| Outputs | producer carries under `derived/`; the store-reference and carry-graph lines of `lithos.lock` `[computed]`; with `--relock`, the `[locked]` line of each confirmed subject (a product-published one: also its body under `derived/<product>/..`). With `--dry-run`: nothing |
| Exit | 0, 1, 2, 3, 5 |
| Codes | `R26005 carry_stale` (a carry the last pass leaves stale, a locked one outside `--relock` included), `R26206 schedule_unsettled`, `M00102 subject_unnamed`, `M00107 lock_not_derived`, `M00109 lock_busy`, `M00120 engine_missing`, `M00122 program_missing`, `P00101 producer_input_unsupported`, `R26601 unchecked_in_const`; the member codes of the last pass |
| Determinism | each producer runs under the producer protocol (10.5): request JSON only, cleared environment, so a body is a function of its request; a bit-stable producer gives byte-identical bodies, any other agrees within its `repro_tol` |

`derive` runs producers (the `feldspar-*` packs and registered producers, 10.5) in DAG order for unlocked carries, writes each result atomically, and prints a semantic diff per carry (request difference first, then body difference). It never writes a package entry, never deletes a carry, and never touches product-published carries (those are rewritten by `lithos check`), except that `derive --relock` on a locked product-published carry runs no producer: it re-pins the body its pass publishes (below), printing the request difference and the body difference against the committed locked body, after one confirmation (cuprite 7.12, model generation). `derive --stale` regenerates every unlocked producer carry whose request changed; `--stale --dry-run` prints each diff and writes nothing, so a reviewer previews an unlocked regeneration in place (decision Q340). For a compiler-formed request (4.8), and for `--relock` of a product-published carry, `derive` works in passes. A pass runs the scheduling rounds of `lithos check` (Scheduling, with no confirming round; reaching their bound is `R26206 schedule_unsettled` and ends `derive`) into a scratch directory outside the tree, removed when `derive` ends, nothing compared, and selects the `request` record of its subject, if any, and of each carry absent or whose `request_hash` differs from its record's (with a subject whose `request` record a member returned, only one that subject reads, directly or through `computed_from`), each only if unlocked, and absent or of origin `derived` or `rebound`; under `--relock <subject>` it selects the subject's record alone (a product-published subject: its `carry` record), only if the subject is locked (an unlocked one is `M00107 lock_not_derived`), and under `--relock --stale` the `request` record of each locked carry whose `request_hash` differs from its record's and the `carry` record of each locked product-published carry whose body differs from its committed one, never an unlocked one. It then runs, once, the producer of each selected `request` record, and re-pins each selected `carry` record, that no earlier pass of this `derive` tried (an absent engine and a declined confirmation count as tried) and none of whose inputs, directly or through `computed_from`, is a selected carry. A pass that runs nothing ends `derive`. Outside `--dry-run` that pass prints `R26005 carry_stale` for each carry whose `request_hash` differs from its record's and that it selects or, outside `--relock`, would select but for its lock. Each carry is produced or re-pinned at most once per `derive` (one whose request differs again, or that its producer did not write, is left for the next run), so a `derive` takes at most one pass per carry id plus one, and one `derive` runs a chain of compiler-formed producers to its end; `--dry-run` runs one pass and prints no member diagnostic. Every producer diagnostic of every pass prints (`M00120 engine_missing`, `M00122 program_missing`, `P00101 producer_input_unsupported`, ..), then the member diagnostics of the last pass, and the exit is by the class of all of them.

`--relock <subject>` (re-pin: not a mutex, not a PLL regaining lock) unlocks, regenerates and re-pins a locked carry, prints the diff and asks for one confirmation; a declined confirmation writes nothing and leaves the carry as it was. A subject whose regenerated body is byte-identical is reported `unchanged` and asks nothing (decision Q212); a carry absent from `derived/` is compared by the K8 `hash` its `[locked]` line holds: an equal one is written there, its line kept, and another prints its whole body as the diff. `--relock --stale` regenerates every locked carry whose request changed, or, product-published, whose published body differs from its committed one (a `[toolchain]` version bump included, 10.2): each pass prints the count of its subjects first, then one diff and one confirmation per changed subject; there is no `--yes`, so the verb is not usable in CI by design and CI never relocks; `--dry-run` prints every diff of its one pass and writes nothing.

### `lithos lock` and `lithos unlock`

| Row | Value |
|---|---|
| Synopsis | `lithos lock <subject>`; `lithos unlock <subject>` |
| Tier | core [0.1] |
| Inputs | the carry; its recomputed request (a compiler-formed one: its `request` record in the published run; none there is `R26005 carry_stale`); `lithos.lock`; the published run of the last `check` (`.lithos/run/`, Scheduling) |
| Outputs | one `[locked]` line of `lithos.lock` (added by `lock`, removed by `unlock`); for a product-published carry, its body under `derived/<product>/..` (written by `lock`, deleted by `unlock`); for a cuprite `board_netlist` subject, its `[refdes]` lines (added by `lock`, kept by `unlock`; cuprite 7.20) |
| Exit | 0, 1, 2, 5 |
| Codes | `R26005 carry_stale`, `R26004 carry_hand_edited`, `R26007 carry_failed`, `M00107 lock_not_derived`, `M00102 subject_unnamed`, `M00109 lock_busy`, `M00126 run_cache_absent_or_old`, `M00108 lock_conflict_markers` (class 5, decision N14-L733) |
| Determinism | the line written is `carry <K1 id> sha256:<K8 hash>` of the carry as it stands; deterministic |

`lock` pins a derived, rebound or product-published carry at its current K8 `hash` (the first lock of a carry). Locking a product-published carry also writes its body under `derived/<product>/..` (a committed locked carry, Publish above), and every later `check` compares the body it publishes with it (`M00101 lock_mismatch` on a difference); `cuprite:<board>@<rev>` given to `lock`, `unlock` or `derive --relock` means that revision's `board_netlist` (decision N14-L26). It first runs the freshness and integrity checks and refuses a stale carry, a hand-edited one or a `status: failed` one; an authored, adopted or measured subject is `M00107 lock_not_derived` (only derived, rebound and product-published carries are locked). `unlock` removes the line and prints it, and for a product-published carry deletes its committed body under `derived/` (the run cache copy is the carry again); the carry is then unlocked and `derive --stale` may regenerate it.

### `lithos update`

| Row | Value |
|---|---|
| Synopsis | `lithos update <package> [--verified-against "<licensed edition, who, date>"]` (the flag writes the `verified_against` line of the lock for the package's hash, 4.9); `lithos update engine:<id> [--release]` |
| Tier | core [0.1] |
| Inputs | `lithos.toml` `[dependencies]`; the package directory (a std package inside the toolchain install, or the `path` the entry names); the engine executable on `PATH` |
| Outputs | one `[packages]` line, or the `[engines]` line of the engine id for the host platform (with `--release`, also every other line that gains or loses the word `release`), of `lithos.lock` |
| Exit | 0, 1, 2, 5 |
| Codes | `M00117 package_unknown`, `M00122 program_missing`, `M00102 subject_unnamed`, `M00109 lock_busy`, `M00108 lock_conflict_markers` (class 5, decision N14-L733) |
| Determinism | the package hash is the hash of the package directory (10.2, Package hash); the engine hash is the sha256 of the executable; deterministic |

`lithos update engine:<id>` prints the count of closures and `retire` rows that lapse with the change (CANON K20), so a closure an engine bump reopens is visible without `check --ladder`.

`update <package>` re-resolves (never fetches) one manifest dependency to the version `lithos.toml` now names, prints the row-hash diff (rows added, removed and changed, and the carries that read a changed row, which go stale), then writes the `[packages]` line; a dependency removed from the manifest has its line dropped. `update engine:<id>` resolves the executable of a pinned engine id (10.2, Engines; the `host` and `target(..)` backends have no line to write; an id outside the pinned set, a backend name included, names no subject and is `M00102 subject_unnamed`) on `PATH`, reads its version by that engine's version query, hashes the executable and writes the `[engines]` line of that id for the host platform (its `[toolchain] build` key, 10.2), replacing only a line of the same id and platform; the replacement keeps the word `release` if the replaced line had it. A line written for an id that has no marked line carries `release` only when the host is the platform of the lines already marked (the `release` platform, CANON K20); while no line of the lock is marked only `--release` writes the word; `--release` writes the word on the host's line of every id and removes it from every other line, so it moves the `release` platform of the workspace (an id with no line for the host is left with no marked line, and its results close nothing until that line is written, CANON K20); no other call adds or removes it. An id whose lines carry the word more than once, or marked lines that name two platform keys, is `M00101 lock_mismatch` in `lithos check` (reason `release_mark`; fix-it `lithos update engine:<id> --release` on the host that is to be the release platform). A verb that must run an engine whose id has no line for the host platform is `M00120 engine_missing` (fix-it: Codes, below); an engine whose line is there but whose executable is not installed at that version and hash is `M00122 program_missing` (CANON K20; decisions N14-L90, N14-L95). The first `update` of a package pins whatever the directory holds; lithos records no author or origin for a package and writes no custody record for it (decision Q239): review a new or changed package as source, keep reviewed packages in version control, and review the directory diff beside the printed row-hash diff.

### `lithos sync`

| Row | Value |
|---|---|
| Synopsis | `lithos sync` |
| Tier | core [0.1] |
| Inputs | the workspace's carries and store references; the ledger store |
| Outputs | the `[computed]` section of `lithos.lock` only |
| Exit | 0, 2, 5 |
| Codes | `M00110 ledger_store_unusable`, `T50302 bench_ledger_unresolved`, `T50304 bench_ledger_diverged`, `M00109 lock_busy`, `M00108 lock_conflict_markers` (decision N14-L733) |
| Determinism | a function of the workspace and the store head at run time |

`sync` is one-way (it reads the workspace and the ledger store, writes only `[computed]`, pushes nothing to the store and merges nothing): it recomputes the carry graph and the store references, and moves the ledger-index line by the ledger-index rule (Lock and lifecycle). It runs no producer, writes no `derived/` file and changes no authoritative line. It prints each computed line's old and new hash, and "N newer ledger entries" when the index advanced. With the ledger store unreachable the index line is left unchanged, the other computed lines are refreshed and the exit is class 2 with `M00110 ledger_store_unusable`. Because the ledger-index line is an input of every release record's request, `sync` stales every release record in the tree it runs in (decision Q197).

### `lithos fmt`

| Row | Value |
|---|---|
| Synopsis | `lithos fmt [--check] [--expand] [<path>..]` (`--expand` prints each sugar line with its expansion below it as a comment and writes nothing; lithos 3.1 principle 11) |
| Tier | core [0.1] |
| Inputs | the source files under the paths (default: every member) |
| Outputs | rewritten source files; with `--check`: nothing; with `--expand`: each sugar line and its expansion on stdout, no file written |
| Exit | 0, 1 |
| Codes | `M00124 not_formatted` (`--check`, one per file it would change), `M00106 store_ref_missing` (`--expand`, a pinned facet of a part a sugar line names is not in the store), and the lexical and syntax codes of the file ([lithos 3](../03_syntax/README.md)) |
| Determinism | `fmt` is the single canonical writer: its output is a function of the file bytes only, and `fmt` of its own output changes nothing; `--expand` also reads the pinned facets of the parts a sugar line names (lithos 3.1 principle 11 (2)) and writes nothing |

`fmt` rewrites to the canonical layout of [lithos 3](../03_syntax/README.md): it applies the layout table over the lossless CST, applies exactly the machine-applicable retired-spelling fix-its, and drops a trailing `;` after a `}` body (U-D67). A non-layout difference is refused with the registered code, never rewritten. `--check` writes nothing and exits class 1 with `M00124 not_formatted` naming each file it would change (U-D53). Formatting is `lithos fmt` only: `qz fmt` and `gln fmt` are retired spellings.

### `lithos fix`

| Row | Value |
|---|---|
| Synopsis | `lithos fix --decide [--dry-run] [<path>..]` |
| Tier | core [0.1] |
| Inputs | the source files under the paths (default: every member); the profiles and facets those files import; `std.policy` |
| Outputs | rewritten source files; with `--dry-run`: the edits on stdout, no file written |
| Exit | 0, 1 |
| Codes | `M00104 word_unknown`; the lexical and syntax codes of the file |
| Determinism | a function of the file bytes and the pinned packages; a second run changes nothing |

`fix --decide` (decision N14-L360) answers the cost of the no-defaults rule (quartzite 27.5) without weakening it. For every decision a program must write and has not (a `decision_*_missing` finding, an absent `runtime` record, an absent sensor or claim argument), it writes the value the imported profile, the part facet or `std.policy` ships for that slot, as ordinary source text at the site (`runtime { ..board.runtime }` where the board profile ships the record). It writes only values that already exist as data; a slot no profile fills is left as its finding, and nothing is guessed. The result is an edit like any other: it is reviewed in the commit that carries it, and `--dry-run` prints it first.

**Bringup defaults (decision N14-L361).** Under `#![profile(bringup)]` an absent `runtime` record and an absent sensor or claim argument take the same profile values without being written, and every row that reads such a value grades `sketch` (cause `placeholder`): plain `check` and a non-release build accept it and print each defaulted slot once. `--release` refuses them (`R26308 sketch_at_release`) until they are written, by hand or by `fix --decide`. The first blink therefore needs none of these lines, and no release ships a decision nobody wrote. Which lines a first program may omit is listed per product (quartzite appendix G).

### `lithos show`

| Row | Value |
|---|---|
| Synopsis | `lithos show <subject>`; `lithos show ledger@release=<selector> --pack`; `lithos show --expiring [<date>]`; `lithos show --keys` |
| Tier | core [0.1] |
| Inputs | the carry and its custody records; for `--pack`, the release record, the carries and ledger-store entries it reads, version-control history; for `--expiring`, every dated item of the workspace; for `--keys`, `lithos.toml` `operators` and `labs` and the ledger store |
| Outputs | nothing |
| Exit | 0, 1 (`--expiring` only), 2 |
| Codes | `M00104 word_unknown`, `M00110 ledger_store_unusable` |
| Determinism | a function of the files and the store head read |

- `show <subject>` prints a carry's resolved value, origin, posture and provenance; for an adopted or sealed carry its custody record (a sealed carry is one a named operator vouched for as found, for a stated reason, until a stated date; a seal is not a review or an approval).
- `show ledger@release=<selector> --pack` prints, first, the record's `self_hash`, then everything the record reads: every row with outcome, grade, posture assumptions and evidence hashes; every waiver with site, committer and expiry; every `attested` row with its adapter id and pinned manifest hash; every bench entry read, with its `signed_by` key and whether its `appended_at` falls inside that key's `valid` window; every adopted or sealed carry with its custody record and `signed_by` key; and every package, part identity and facet hash the release reads (decision Q184). The pack reads the ledger store only up to the record's `store_head`, so it describes exactly what the record judged (decision Q388). A waiver's committer is the author of the last commit that changed the waiver's first source line (`git blame` of that line), so `--pack` is run from a full-history checkout (decision Q146).
- `show --expiring [<date>]` lists every waiver, adoption, seal, capability row, supplier row, signing-key `valid` window and instrument `cal` window that ends on or before `<date>` (today when omitted), soonest first, with the site and the release records that read it, and every `retire` row older than `policy { retire_age_report }` (CANON K10). It exits 0 when nothing is listed and 1 when anything is: the one verb whose 1 is a count, not a refusal. A rebound carry has no date and is never listed (decision Q242).
- `show --keys` lists every key of `operators` and `labs` with its `valid` window and `signs` list, and the ledger entries each key signed (decision Q80).

### `lithos explain`

| Row | Value |
|---|---|
| Synopsis | `lithos explain <code \| slug>`; `lithos explain --near <file>:<line>[:<column>]` |
| Tier | core [0.1] |
| Inputs | the diagnostic registry; the cards installed with the toolchain |
| Outputs | nothing |
| Exit | 0, 1 |
| Codes | `M00104 word_unknown` (nearest codes and slugs) |
| Determinism | a function of the toolchain version |

`explain` prints a diagnostic's code and slug, template, fix-it, owning section and its card (cards are installed with the toolchain, U-D62). An old code moved by the edition's code table prints the new code (CANON K30 rule 8). A diagnostic code: use `explain`; a ledger row's cause: use `why`.

**`--near` (decision N14-L360).** For a reader who has a line and no code. It runs stages 0 to 2 of the owning product on the file, writes nothing, and prints at most three codes for the span, most likely first: every finding the stages raise on that line, then, when fewer than three, the registered codes whose trigger names a construct the line's syntax tree holds, in registry order. Each prints as `<code> <slug>` with its one-line meaning and the `lithos explain <code>` command for the card. A span no member file holds is `M00104 word_unknown`. It lists candidates; it does not judge the line.

### `lithos why`

| Row | Value |
|---|---|
| Synopsis | `lithos why <row> [at <point>]` |
| Tier | core [0.1] |
| Inputs | the records the compilers returned in the last `check` (the published run, `.lithos/run/`, Scheduling); the carries the lock pins |
| Outputs | nothing |
| Exit | 0, 1 |
| Codes | `M00104 word_unknown` (nearest row names), `M00126 run_cache_absent_or_old` |
| Determinism | a function of the records and carries read; never re-runs a producer |

`why` prints the evidence chain of one claim row or view cell: the derivation, each source with its `source` locator and pin, the sensitivities (`.sens`) that dominate the bound, the `///` doc comment of each `assume(..)`, `assumed(..)` and `#[allow(..)]` it passes through and each waiver's `because:`. Forms per product: why, vary and diff --with (below). A `why` over a stale carry prints the staleness first.

### `lithos view`

| Row | Value |
|---|---|
| Synopsis | `lithos view`; `lithos view inspect` (evidence tier) |
| Tier | core [0.1]; `inspect` evidence [0.2] |
| Inputs | the compilers' view records from the last `check` (the published run, `.lithos/run/`, Scheduling) |
| Outputs | every `.view` sidecar; `inspect`: nothing |
| Exit | 0, 1 |
| Codes | `M00126 run_cache_absent_or_old`; `M00103 view_hand_edited` is raised by `check`, not by `view` |
| Determinism | a function of the view records |

`view` regenerates every `.view` sidecar (Views and the gutter, below); `inspect` prints which `Meter`, hematite instrument or bench step observes each claim or duty row.

### `lithos diff`

| Row | Value |
|---|---|
| Synopsis | `lithos diff <subject> [<rev>]`; `lithos diff <rev_a> <rev_b>` |
| Tier | core [0.1] |
| Inputs | the carry in the working tree and at the named revision (git), or two revisions |
| Outputs | nothing |
| Exit | 0, 1 |
| Codes | `M00104 word_unknown` |
| Determinism | a function of the two carry versions |

`diff <subject>` compares the working carry with the committed one at `HEAD`; `diff <subject> <rev>` with the one at `<rev>`; `diff <rev_a> <rev_b>` compares every carry that differs between two revisions (decision Q550). Each comparison prints the request difference first (which input changed) and then the semantic body difference, so a reviewer never reads a regenerated body without its cause.

### `lithos key new`

| Row | Value |
|---|---|
| Synopsis | `lithos key new <name>` |
| Tier | core [0.1] |
| Inputs | `lithos.toml` |
| Outputs | `lithos.toml` `[workspace] operators.<name>` (public half); `<config>/lithos/keys/<name>.ed25519` (private half, file mode 0600) |
| Exit | 0, 1 |
| Codes | `M00104 word_unknown` (name already present) |
| Determinism | not deterministic: a fresh ed25519 key pair from the OS random source |

`<config>` is the user's configuration directory (`$XDG_CONFIG_HOME` or `~/.config` on Linux, `~/Library/Application Support` on macOS). The private half is never written under the workspace (`M00112 key_in_workspace` refuses any private key file found there). Keys: 10.2.

### `lithos seal`

| Row | Value |
|---|---|
| Synopsis | `lithos seal <file> --by <operator> --because "<text>" --expires <date>` |
| Tier | core [0.1] |
| Inputs | the file; the operator's private key; `lithos.toml` `operators` |
| Outputs | the file's `request_hash` and `self_hash` fields and its `---custody` section `{operator, date, because, expires, signed_by}` |
| Exit | 0, 1 |
| Codes | `M00111 adopt_custody_incomplete` (missing `--by` or `--expires`, empty `--because`) |
| Determinism | the custody `date` is the host UTC date; the ed25519 signature is deterministic (RFC 8032) over the `self_hash` preimage of the carry (4.8; decision N14-L322) |

A seal is a tamper-evident fingerprint plus a signed note of who vouches, why and until when; not an approval, not encryption. `seal` hashes a hand-written or measured carry and signs its custody record; a measured carry is sealed as found and its content is never edited. A hand edit after sealing is `R26004 carry_hand_edited` until re-sealed. A sealed carry read after its seal's `expires:` date is `R25904 waiver_expired` naming the seal, is listed by `show --expiring` and counts in the release record's `expires_first` (decision Q258). A custody signature is judged against the signing key's `valid` window at the custody record's `date` (decision Q177).

### `lithos adopt`

| Row | Value |
|---|---|
| Synopsis | `lithos adopt <subject> --by <operator> --because "<text>" (--expires <date> \| --expires none) [--from <source>]`. `--expires none` is legal only when every claim that reads the carry is in claim mode `satisfies` and verifies on every build (`M00111 adopt_custody_incomplete` otherwise): such an adoption prints as `adopted (checked)` in `--pack`, adds nothing to `expires_first`, and its leaf grades by its checkers. An evidence adoption (`--from`) always carries a date |
| Tier | core [0.1] |
| Inputs | the machine carry; the operator's private key; `lithos.toml` `operators`; with `--from adapter.<id>`, the adapter output |
| Outputs | the carry under `derived/` with `origin: adopted`, `adopted_from` and a signed `---custody` record `{operator, date, because, expires, from, signed_by}` |
| Exit | 0, 1 |
| Codes | `M00111 adopt_custody_incomplete` |
| Determinism | as `seal` |

`lithos adopt quartzite:esc.k --by l.d. --because "hand-tuned on dyno 2026-11-02" --expires 2027-11-02`: `derive --stale` no longer touches `k`; `cl_stable` re-verifies every build. `adopt` turns a machine carry into an authored one; it is no longer regenerated. It is also how outside evidence enters: an evaluation board's measured rails or a reference design's netlist are adopted carries with their source pinned, read like any other carry and graded by their posture. `--from` names the source (a file hash, a vendor document locator, or `adapter.<id>` for a fact-kind adapter output; a verdict kind is never adopted). An adoption read after its `expires:` is `R25904 waiver_expired`.

### `lithos rebind`

| Row | Value |
|---|---|
| Synopsis | `lithos rebind <subject> [--because "<text>"]` |
| Tier | core [0.1] |
| Inputs | the carry; its recomputed request (a compiler-formed one: its `request` record from the scheduling rounds of `lithos check` (Scheduling), which `rebind` runs into a scratch directory and which run no producer; none there is `R26005 carry_stale`); the checkers named in its `---claims` |
| Outputs | the carry with `origin: rebound`, `rebound_from: <old hash>` and the new request; for a locked subject, its `[locked]` line after one confirmation |
| Exit | 0, 1, 2, 5 |
| Codes | `M00105 rebind_not_satisfies`, `R26004 carry_hand_edited`, `R26005 carry_stale`, `R26206 schedule_unsettled`, `M00109 lock_busy`, `M00102 subject_unnamed`; the codes the rounds raise |
| Determinism | a function of the carry, its new request and the checker results |

`rebind` (values kept, inputs re-bound; decision Q605) is legal only for a carry whose claim mode is `satisfies` (the values need only satisfy a checked property, for example a gain that still stabilizes a slightly changed plant). It keeps the values, recomputes the request, re-runs every checker and writes `origin: rebound` only if every claim still verifies. It is illegal for `solves` and `describes` (`M00105 rebind_not_satisfies`). A locked subject is re-pinned at its new hash after one confirmation, as `--relock` does. A rebind takes no `--by` and writes no custody record: the version-control committer is its only record (decision Q241). A `Fit@1` marked `stale(hardware)` (chapter 4, 4.4, Fits and hardware) is rebindable whatever its claim mode: `--because` is then required, the fit's recorded `H_phys` is replaced by the read site's, the text is written into the carry as `rebound_because`, no checker runs, and readers count it as leaf class `authored` (decision N14-L30); on any other subject `--because` is optional and is written the same way. Lifecycle of a rebound carry: Lock and lifecycle.

### `lithos test`

| Row | Value |
|---|---|
| Synopsis | `lithos test [<subject>] [--level <r>] [--backend <b>] [--seed <s>] [--runs <n>] [--keep-going] [--readonly [--licensed] [--as-of <date>]] [--replay <cex>] [--accept <expect>] [--mutate faults]` |
| Tier | `--level sim` with `--readonly`, `--seed`, `--keep-going` and `--accept` (sim goldens) core [0.1]; every other level and flag evidence [0.2] |
| Inputs | `test` items and `world`, `bind`, `suite`, `cosim` sources; the compilers' `sim_image`, `sim_obligations` and models; `lithos.lock` `[engines]`; `[sim] backends`; the published run of the last `check` (`.lithos/run/`, Scheduling) |
| Outputs | `TestResult@2`, `counterexample`, `coverage`, `Trace@1` carries and their store blobs; the store-reference lines of `lithos.lock` `[computed]`; `--accept`, the `[locked]` line of a `sim` or `twin` golden. With `--readonly`: nothing |
| Exit | 0, 1, 2, 3, 4, 5 |
| Codes | the `T` codes of [lithos 11](../11_testing/README.md); `M00115 carry_would_change`; `M00120 engine_missing`; `M00122 program_missing`; `P00207 adapter_escape`; `M00126 run_cache_absent_or_old` |
| Determinism | seeds are required (no time seed); the kernel RNG is keyed `(seed, run, stream)`; parallelism is across runs only and never changes a verdict; a verdict that changes on identical inputs is `fail(tool_defect)`, class 3 |

The test levels, test form and bench flow are [lithos 11](../11_testing/README.md); this row fixes only the CLI surface. One `--level` per run (U-D54): a job that needs several levels runs one invocation per level. Result levels are `sim | twin | bench` (CANON K12); `proof` is the compiler's own check, never a `TestResult@2` level. With no `--backend`, a test runs on the backend 10.3, Default backend, gives it; `--backend <b>` runs only the tests 10.3 runs on `<b>` and lists the rest as not run (U-D49). `--level bench` on a subject with no rig is `T50202 level_not_satisfied` with the fix-it naming `lithos bench run` and `lithos bench import`; no run starts and `T50201 level_order` is not raised (U-D50, decision N14-L719). A failing `TestResult@2` may be committed, and the job exits by its verdict (decision Q623). `--accept <expect>` prints the semantic diff and relocks a `sim` or `twin` golden; a test with no golden yet gets its first one written and locked; a bench golden is a sealed `measured` carry re-sealed under the accepting operator's key, never locked (U-D29, decision Q253). `--readonly --licensed` lets adapters reach the endpoints their `[adapters.<id>]` entry grants (Continuous integration, Adapters and network).

### `lithos identify`

| Row | Value |
|---|---|
| Synopsis | `lithos identify <subject> --from <bench_result>.. [--params <a>,<b>..]`; `lithos identify --capability <shop> <process> --from <bench_result>..`; `lithos identify --estimator <target kit> --from <impl_result>..` |
| Tier | the model form core [0.1]; `--capability` and `--estimator` evidence [0.2] |
| Inputs | the measured carries named by `--from`; the subject's model and declared valid box; `policy { min_serials }` and the release `envelope`; the published run of the last `check` (`.lithos/run/`, Scheduling) |
| Outputs | `Fit@1` (`<plant>.fit`, CANON K1) and `model_derived` value carries; a `slack_estimator_fit` carry; or a `CapabilityProposal@1` carry |
| Exit | 0, 1, 2 |
| Codes | `R26331 fit_serials_short`, `R26326 fit_escapes_envelope`, `T50601 validation_overlaps_fit`, `T50602 fit_workspace_dirty`, `R26304 fit_as_own_evidence`, `M00120 engine_missing`, `M00122 program_missing`, `M00126 run_cache_absent_or_old` |
| Determinism | the fit is the `feldspar-stats` producer under the producer protocol (10.5); body-identical on a re-run |

Identification (below) is the rule text.

### `lithos cosim` and `lithos coverage`

| Row | Value |
|---|---|
| Synopsis | `lithos cosim <cosim item> [--seed <s>]`; `lithos coverage [<subject>]` |
| Tier | evidence [0.2] |
| Inputs | `cosim` sources and the peers they name; for `coverage`, the `sim_obligations` and `TestResult@2` carries |
| Outputs | `TestResult@2`, `Trace@1` and blobs (`cosim`); the `coverage` carry (`coverage`) |
| Exit | 0, 1, 2, 3 |
| Codes | `T50401 cosim_algebraic_loop`, `T50201 level_order`, `T50501 sim_obligation_open` |
| Determinism | as `test` |

`coverage` is a committed carry (U-D57), compared under `--readonly` like any carry; `T50501 sim_obligation_open` reads the carry, and the printed report is a view of it.

### `lithos bench`

| Row | Value |
|---|---|
| Synopsis | `lithos bench plan <board> [--fw <program>] [--assy <assembly>] [--rig <rig>] [--eol]`; `lithos bench sheet <procedure> [--pdf \| --txt \| --csv]`; `lithos bench run <procedure> --serial <s> [--by <operator>] [--lot <lot>] [--fitted <inst>=<member>].. [--nonconformance "<text>"] [--condition <condition>] [--as <board>@<rev>] [--as-found <file> \| --as-found none --because "<text>"] [--resume] [--submit]`; `lithos bench import <procedure> <sheet.csv> --serial <s> [--by <operator>] [--lot <lot>]`; `lithos bench dispose <entry hash> (--retest <reason> [--instrument <id>] \| --nonconformance "<text>" \| --scrap "<text>")` |
| Tier | evidence [0.2] |
| Inputs | the subject's bench requirements; the rig rows; the instrument rows; the operator's private key; the ledger store |
| Outputs | `bench_procedure` carries and sheets (`plan`, `sheet`); a signed `bench_result` body blob and its index-entry blob in the ledger store, the store's `HEAD`, the ledger-index line of `lithos.lock` `[computed]`, the run-state file in the scratch directory (`run`, `import`) |
| Exit | 0, 1, 2, 5 |
| Codes | `M00110 ledger_store_unusable` (also: no `ledger_store` configured), `M00111 adopt_custody_incomplete` (no usable `--by`), `R00810 signature_invalid` and `T50301 custody_missing` (refused at append), `T50201 level_order`, `T50208 cal_expired`, `T50211 retest_limit`, `T50302 bench_ledger_unresolved`, `T50304 bench_ledger_diverged`, `T50305 bench_ledger_append_conflict`, `T50306 bench_supersedes_invalid`, `T50307 bench_ledger_clock_behind`, `T50308 serial_uid_mismatch` (refused before append), `T50101 level_cannot_run` |
| Determinism | `appended_at` is the host UTC time read once at append; everything else is a function of the measurement and the procedure |

The bench flow and the bench ledger are [lithos 11](../11_testing/README.md); the append protocol is The artifact store and the ledger store (below). `bench run` and `bench import` sign with the key of `--by`; with no `--by` they use the single private key in the user's config directory that matches an `operators` entry, and with zero or several such keys they refuse with `M00111 adopt_custody_incomplete` naming the candidates (decision Q168). In a workspace with no `ledger_store` they refuse with `M00110 ledger_store_unusable` before any write (decision Q265); `check`, `check --release` and `sync` never raise it for a store that is not configured (decision N14-L717). `--lot <lot>` attaches a lot string to the entry; a lot is attached and never sampled over (`T50206 sample_insufficient`, decisions Q28, Q429). The first-article and nonconformance records of a manufacturing hand-off are [cuprite 7.20a](../../cuprite/7_20a_manufacturing_handoff.md).

### `lithos impact`

| Row | Value |
|---|---|
| Synopsis | `lithos impact [--working] [--since <rev>] [--format json] [<subject>]` |
| Tier | evidence [0.2] |
| Inputs | the obligation graph; the carry graph; the working tree against `HEAD` (`--working`) |
| Outputs | nothing |
| Exit | 0 |
| Codes | none |
| Determinism | a function of the graphs and the diff |

`impact` lists the tests, bench steps and ledger rows a change touches (at the bench level, every step entry whose `step_key` the change alters (11.6, Flow back to the design; decision N14-L8)), each `use` still bound to an older revision (report only, decision Q195), and the tests that verify no requirement (decision Q628). The CI archive of a release includes `impact --format json` against the previous release tag when one is given by `--since <rev>`.

### `lithos adapter pin`

| Row | Value |
|---|---|
| Synopsis | `lithos adapter pin <dir> --out <manifest file>` |
| Tier | evidence [0.2] |
| Inputs | every file under `<dir>` |
| Outputs | the manifest file `{<relative path>: sha256}`, sorted by path bytes |
| Exit | 0, 1 |
| Codes | none |
| Determinism | deterministic over the tree's bytes |

The manifest is hashed as one value and pinned in an adapter's `binary` or `data` entry (10.2). At every check the executables the adapter invokes are re-hashed against their manifest entries; under `check --release` the whole tree is re-hashed against the manifest (decision Q343). A mismatch, raised by `check` (v0.5), is `P00201 adapter_hash_mismatch`, class 5 (decision N14-L718).

### `lithos gc`

| Row | Value |
|---|---|
| Synopsis | `lithos gc [--dry-run]` |
| Tier | evidence [0.2] |
| Inputs | every carry and lock line of the workspace; `.lithos/store/` |
| Outputs | deletion of unreferenced blobs in `.lithos/store/`; with `--dry-run`: nothing |
| Exit | 0, 1 |
| Codes | none |
| Determinism | deterministic over the references |

`gc` deletes a blob only when no carry, lock line, `spent` set or `retire` row references it (CANON K21). It never touches the ledger store.

### `lithos reproduce`, `lithos vary`, `lithos diff --with`, `lithos build`

| Row | Value |
|---|---|
| Synopsis | `lithos reproduce [--readonly] [<release selector>]`; `lithos vary <source> <range>`; `lithos diff --with <rev \| case \| bench_result>`; `lithos build [<variant>]` |
| Tier | `reproduce`: evidence [0.2]; `vary`, `diff --with`, `build`: analysis [0.3] (product tier v0.5) |
| Inputs | producer requests and pinned engines (`reproduce`); the records of the last check (`vary`, `diff --with`; the published run, `.lithos/run/`, Scheduling); the product build inputs (`build`) |
| Outputs | nothing; `build` writes what the product build writes |
| Exit | 0, 1, 2, 3 |
| Codes | `M00104 word_unknown`; `M00126 run_cache_absent_or_old` (`vary`, `diff --with`) |
| Determinism | `reproduce` re-runs producers under the producer protocol; the others are functions of the records |

`reproduce` re-runs producers (nightly or at release, never per pull request) and compares: `hash` when the producer declares itself bit-stable and the numeric environment is unchanged, otherwise the new body must pass the same checkers and agree within the producer's `repro_tol`; either compare includes `engine_hash`, so a carry whose `engine_hash` no `[engines]` line of its id holds disagrees by that field (CANON K20; re-derive it: `lithos derive <subject>`, locked `lithos derive --relock <subject>`). A carry whose `engine_hash` names another install is not re-run: it is listed as left out and is no disagreement unless its `request_hash` is one the tree no longer gives (Readonly compare). A disagreement exits 1; a `describes` carry with no checker that disagrees is an error at release. `reproduce` does not rebuild images: image reproducibility is `R26311 release_image_mismatch` at release build time. `vary` and `diff --with`: below. `build` dispatches to the product `build` of each member; until it ships, a product build is run directly (`qz build`, `gln build`).

## Exit codes and machine output

**Exit classes** (U-D22, decisions Q126, Q267). Every verb of `lithos` and of every product binary exits by one class:

| Exit | Class | Contents | Retry |
|---|---|---|---|
| 0 | success | a clean run; also plain `check` whose only findings are `unproved` inline claim rows, open obligations whose prover is not in the workspace (level `report`, counted in `open_obligations`), or notes (`T50302 bench_ledger_unresolved`, `T50303 bench_ledger_stale_index`, `M00110 ledger_store_unusable` in plain `check`) | -- |
| 1 | design refusal | every design code of any product letter (`R`, `Q`, `G`, `C`, `H`, `F`, `T`; of the `T503xx` family only `T50301 custody_missing` and `T50308 serial_uid_mismatch`, the others being listed by name under classes 2 and 5 (decision N14-L315); except the three codes listed under class 3; an absence code or `R26301 export_unproved` only at level `error`, 4.6 absence), `R26311 release_image_mismatch`, `P00206 adapter_tool_unlisted`, `P00101 producer_input_unsupported`, `P00202 adapter_output_unparsed`, `P00203 adapter_field_unmapped`, `P00204 adapter_posture_exceeded`, `P00205 adapter_undeclared` (decision N14-L733), the usage and configuration codes of the M table marked class 1, `fail(..)` verdicts other than `fail(tool_defect(..))`; `show --expiring` when it lists anything | no: fix the workspace |
| 2 | infrastructure, retryable | `M00106 store_ref_missing`, `M00109 lock_busy`, `M00110 ledger_store_unusable` (where it refuses), `M00114 board_not_written`, `M00116 host_date_behind`, `M00122 program_missing`, `T50302 bench_ledger_unresolved` and `T50303 bench_ledger_stale_index` (where they refuse), `T50305 bench_ledger_append_conflict`, `T50307 bench_ledger_clock_behind` | yes, after the environment is repaired |
| 3 | tool defect | a verdict that changed on identical inputs; `fail(tool_defect(<reason>))` (for example `fail(tool_defect(bound_exceeded))`, decision Q627); a backend disagreement as 10.3, Default backend, states; `R26310 proof_stale`, `R26345 erasure_violated`, and `R26334 proof_recheck_failed` when its note is `proof_fields_missing`; a refusal of the toolchain's own output (`image self-check failed`, `backend_disagreement`, a board monitor firing on a tracked example or corpus case; decision N14-L630) | no: report against the toolchain |
| 4 | readonly would write | `M00115 carry_would_change` | no: run the named local command and commit |
| 5 | integrity, never retried | `M00108 lock_conflict_markers`, `M00112 key_in_workspace`, `M00113 newer_release_needed`, `M00118 store_hash_mismatch`, `P00201 adapter_hash_mismatch`, `P00207 adapter_escape`, `R00810 signature_invalid`, `T50304 bench_ledger_diverged`, `T50306 bench_supersedes_invalid` | never |

One order over outcomes and codes: 5, 4, 3, 2, 1, 0. A run that raises codes of several classes exits by the highest class in that order, so a design refusal never hides an integrity finding; `--keep-going` exits by the same order. `R26311 release_image_mismatch` exits 1 like every design refusal; a job that must treat it apart matches the `code` key of its JSON object (decision Q200). A licence-server seat shortage has no lithos code: it reaches CI as the adapter's own failure (`P00202 adapter_output_unparsed`, or the engine's exit) (decision Q682).

**Machine output** (U-D14, decision Q160). `--format json` prints one JSON object per line on stdout; logs go to stderr; every object carries `"v": 1`. A clean run prints exactly one summary object with zero counts, so a job can tell a clean run from a verb that ran nothing. Object kinds:

| Object | Fields |
|---|---|
| diagnostic | `v`, `code` (the letter and five digits, as in `R25201 dimensionless_literal`), `slug`, `severity` (`error \| report \| note`; never `warn`, and never `off`: `off` is a policy level, at which a code emits nothing; decision N14-L313), `span` `{file, line, col, end_line, end_col}` or `null`, `message`, `fixit` `{text, replace}` or `null` (`replace` present = machine-applicable), `emitter` (the 11.11 emitter value), `subject` (CANON K1 id or `null`), `witness` (object, `{}` when none), `notes` [string], and for `R26341 ledger_not_released` a `reason` field (decision Q127) |
| verdict | `v`, `verdict` (`pass \| fail(<reason>) \| incomplete(<reason>)`), `test`, `level` (`sim \| twin \| bench`), `backend`, `subject` (the `TestResult@2` id, CANON K1), `run` (the run index) |
| summary | `v`, `summary: true`, `verb`, `selector` (or `null`), `counts` `{error, report, proved, graded, unproved, open_obligations}`, `exit` |
| release summary | `v`, `release_summary: true`, `selector`, `verdict` (`passed \| refused`), `lowest` (`<code>` or `null`), `expired` [`<code>`], `expires_first` (`<date>` or `none`), `unchecked` [`thermal` \| `layout` \| `geometry` \| `system` \| `derating`] (the record fields whose value is `unchecked` or `none`); one per refused selector of `check --release` that read a lapsed `expires:`, and one per passing selector whose `unchecked` list is not empty (the text form then ends `passed  unchecked: thermal, geometry`); changes no exit code |

```text
{"v":1,"code":"R25201","slug":"dimensionless_literal","severity":"error","span":{"file":"board/src/sensor.cup","line":41,"col":12,"end_line":41,"end_col":16},"message":"`4700` has no unit where a resistance is expected","fixit":{"text":"4700ohm","replace":{"line":41,"col":12,"end_line":41,"end_col":16,"with":"4700ohm"}},"emitter":"kernel(type_spine)","subject":null,"witness":{},"notes":[]}
{"v":1,"verdict":"pass","test":"blink_toggles","level":"sim","backend":"host","subject":"quartzite:blinky.test.blink_toggles.sim.host.1","run":0}
{"v":1,"summary":true,"verb":"check","selector":null,"counts":{"error":1,"report":0,"proved":12,"graded":3,"unproved":1,"open_obligations":0},"exit":1}
```

The diagnostic object's fields: `code`, `slug`, `severity` (`error`, `report` or `note`; the `level` of an 11.11 slice entry), `span`, `message` (template plus fix-it text), `fixit` (`text`, and `replace` with `line`, `col`, `end_line`, `end_col`, `with`), `emitter` (the 11.11 emitter value), `subject` (the CANON K1 id of the row or carry the diagnostic judges, `null` when none), `witness` (the code's structured witness fields, each rendered as the printer renders it, `{}` when none) and `notes`; an 11.11 slice entry's `count` is the number of objects matching it.

Spans of findings outside a source file (decision N14-L332). A finding about `lithos.toml` or `lithos.lock` spans the offending key or entry at its first character; a whole-line finding (a conflict marker) spans the line at column 1. A finding about an argument, the host or a process has `span: null`. A missing key has no character to span: a missing top-level key or table spans line 1, column 1 of the manifest; a key missing from a table that is written spans the table's header line at column 1; the missing `lithos.toml` of a listed member spans that member's string in `members` (decision N14-L419). A `[dependencies]` entry that cannot be resolved prints `M00117 package_unknown` only, never also `M00101 lock_mismatch` reason `unpinned` for the same entry (decision N14-L334). The text form is an example and is compared by no gate: checks are on the records (decision N14-L328).

The text form of a diagnostic is `<code> <slug>: <message>`, then `  --> <file>:<line>:<col>`, then `  = fix: <fix-it>`, then optional `  = note: <note>` lines; a code never prints bare (CANON K13).

**Outcomes without a code (decisions N14-L423, N14-L426, N14-L427, N14-L429).** Three things a binary reports have no registered code, so none is a diagnostic object and none prints a code (CANON K13). (1) A tool defect that no class 3 code names, or, in a toolchain build that does not yet compile the whole of its tier, a form it does not build. An internal failure prints one stderr line `<binary>: tool defect: <text>`, then the line `  = note: a defect or a limit of this toolchain, not an error in the workspace`. A form not built is a plain refusal: one stderr line `<binary>: not built: <text>`, where a refusal that has a place prints it first as `<file>:<line>:<col>: ` (workspace-relative, `/` separators) and its text ends with what the toolchain reads there instead, then the line `  = note: a limit of this toolchain build; the workspace may be valid as written`. Either is exit class 3. The diagnostics raised before it are printed as usual and the run stops there. (2) A file of the workspace that the host will not read, or an output it will not write (permission, a full disk, a directory where a file belongs): one stderr line `<binary>: io: <workspace-relative path>: <the host's error text>`; exit class 2; nothing is written, and an earlier file at the path is left whole (One writer). A file the workspace names that does not exist is never this case: it has its code (`M00125 project_invalid`, `M00117 package_unknown`, `R26003 subject_unresolved`). (3) The not-checked list of a toolchain build that does not yet run every check of its tier: every `build` that writes an image ends its stderr with the line `not a release input: <n> checks not run` and one name per line after it. The list has no machine form: the summary object is closed and gains no field, because a release toolchain has no such list. Under `--format json` none of the three adds an object: stdout holds the diagnostic objects raised, then the one summary object, whose `exit` is the class.

## The records protocol (compiler to CLI)

`lithos` calls each product binary as a subprocess (U-D12):

```text
<prod> check --format records --workspace <root> --member <path> --carries <dir> [--release <selector>] [--as-of <date>]
```

The binary writes newline-delimited JSON records to stdout, logs to stderr, and exits by the classes above. It writes no file during `check` (the CLI writes every carry it returns, through `lithos-io`); it reads other members' published carries from `--carries <dir>` (the run cache, or the scratch directory of a `--readonly` run) and committed carries from `derived/`. Every record carries `"v": 1` and a `kind`:

| `kind` | Fields | CLI action |
|---|---|---|
| `carry` | `id` (CANON K1), `type` (`Kind@n`), `path` (relative to the member's `derived/`), `body` (the canonical carry text of [lithos 4](../04_regolith/README.md)) | writes the `.lart` file; compares it under `--readonly` |
| `request` | `id` (CANON K1, the carry asked for), `producer`, `body` (request JSON, 10.5) | a compiler-formed request (4.8), returned by a refusing run too; written to the run cache by `check`, where `lock` reads it, and to the scratch directory of a `derive` pass or of a `rebind`, where that verb reads it |
| `claim_row` | `id`, `outcome` (`proved \| refuted(<witness>) \| unproved: <what>`), `marker` (on a `proved` row, the row marker of [lithos 4.6](../04_regolith/4_6_obligation_spine.md): `bound`, `linearised` or `affinity`, else `null`), `sens` (the sensitivity list: the sources that dominate the row's bound, each with its `.sens` value, the list `lithos why` prints; `[]` when none), `grade`, `method` (`proved` or `estimated`, the method grade of the closing step), `causes` (`[<grade> <class> <path>, ..]`, the output of the kernel grade function, lithos 2.4.3), `expr_hash`, `posture`, `hard_limit` (`true` when the claim reads a `hard_limit` field, lithos 2.4.3), `span` | enters the ledger join |
| `proof` | `id`, `body` (a `Proof@1` carry text, with `method`, `leaves` and the field lists of `inputs`, CANON K8) | held in memory until the join (K32, K33), which computes the row's grade and cause from it (lithos 2.4.3); written to the run cache after it |
| `view` | `file`, `rows` [`{line, cells: [{column, value, tag, row}]}`] | input of `lithos view` |
| `build_report` | `program`, `variant`, `body` | `build` only; written by the product through `lithos-io` |
| `diagnostic` | the diagnostic object above | printed; counted |
| `dependency_set` | `claim`, `nodes` [node id], `edges` [[node id, node id]] | in-memory incremental bookkeeping (U-D13); written to `.lithos/run/` for `lithos why` |
| `summary` | `counts` | one per run, also on a clean run |

The JSON schema is `lithos-protocol/records.schema.json`; a schema change bumps `"v"` (U-D34). A product's own `check` without `--format records` prints the same stream rendered as text by the same printer: there is no second text format. The compiler-side contract (stages, what each record means) is [lithos 13](../13_compiler/README.md).

## First errors

The codes a reader meets first, in the order a copied Blinky program meets them (decision Q412), each with the usual cause and the change that clears it. Every code has a registry template and a card, which `lithos explain <code>` prints; the last column is the owning section. A code is a product letter and five digits (`Q37210 task_not_watched`); a decision id is `Q` followed by one to three digits (decision Q205) and appears only in the decision register.

| First seen in | You wrote | Code | Change | Section |
|---|---|---|---|---|
| any verb | a lithos binary, or the C compiler of an optional `cc` pin, other than the `[toolchain]` pin | `M00113 newer_release_needed` | put the pinned binary first on `PATH` (the message names which tool differs, `lithos` or `cc`, and prints both versions and hashes; `lithos --version` prints the running build); a deliberate upgrade is a reviewed edit of `[toolchain]` followed by `lithos derive --relock --stale`; in CI install the pinned build, never re-pin to the runner's binary | 10.2 |
| `init` | `lithos init` outside a git clone | `M00121 not_a_clone` | run it in the clone; under another version-control system add the printed lines by hand | 10.1 |
| `check` | a missing manifest key, or a `members` entry that names no member | `M00125 project_invalid` | add the line the message prints | 10.2 |
| `check` | a board without `boundary`, `derating`, `layout` or a `power_mode` | `C53110 board_declaration_missing` | add the line (cuprite 7.19 First board) | cuprite 7.3 |
| `check` | a CR not followed by LF (a lone CR), or another byte outside the lexical table, in a source file | `R10101 lexical_invalid` | delete or replace the byte; the message names the character and the cause (a Windows CR LF or a TAB is accepted and reported once per file at level `report`, 3.2; `lithos fmt` rewrites it) | [lithos 3](../03_syntax/README.md) |
| `check` | a missing `;` after a statement, the last in a block included | `R10201 syntax_unexpected` | add the `;` before the token the message names | [lithos 3](../03_syntax/README.md) |
| `check` | `let in = ..` | `R10102 reserved_word_as_name` | rename it | [lithos 3](../03_syntax/README.md) |
| `check` | a misspelled or unimported name, or a `use` of a package with no `[dependencies]` entry | `R20201 name_unresolved` | fix the spelling, add the `use`, or, for a package path, add its `[dependencies]` entry (10.2) | [lithos 3](../03_syntax/README.md) |
| `check` | `r: 4700` where a resistance is expected | `R25201 dimensionless_literal` | write the unit: `4700ohm` (`4.7kohm` is also valid) | [lithos 4](../04_regolith/README.md) |
| `check` | `rise: 5degC` where a difference is expected | `R25303 point_and_difference_mixed` | write the plain scale unit, `5K` | [lithos 3](../03_syntax/README.md) |
| `check` | a `runtime` block without an entry a construct of the program needs (an `every` task and no `tick:`) | `Q34401 runtime_entry_missing` | add the entry the message names (decision N14-Q264) | [quartzite](../../quartzite/README.md) s20 |
| `check` | a quartzite program bound to a stand-in board whose MCU is still `generic.mcu` | `Q03501 pin_role_unavailable` | pick the MCU and name its facet first: a `generic.mcu` exports no pin functions (cuprite 7.3; lithos 1.7, Order of work, step 2) | [quartzite](../../quartzite/README.md) s16 |
| `check` | a construct the product's tier does not admit | `Q10001 tier_construct_not_in_tier` | remove it, or wait for the tier that admits it (a tier is a release step, v0, v0.5, v1, not a compiler stage) | [quartzite](../../quartzite/README.md) s27 |
| `check` | an `every` or `on e` task that no `watch` names | `Q37210 task_not_watched` | add `watch <ctx>;` (its alive bound is derived and printed, quartzite 21.4); write `within <d>` only where 21.4 asks for it (an event-released task with no stated period) or to tighten the bound, `<d>` at least the context's period plus its start jitter plus its response time (`T + J + R`; shorter is `Q34301 watch_time_too_short`) | [quartzite](../../quartzite/README.md) s21 |
| `check` | `require v_max: v.nominal <= 3.6V` | `R25413 nominal_in_proof` | `require v_max: v.wc.hi <= 3.6V` | [lithos 3](../03_syntax/README.md) |
| `check` | an interval where one number is needed | `R25403 range_as_number` | pick `.lo` or `.hi` of an interval, `.wc.lo` or `.wc.hi` of a band | [lithos 4](../04_regolith/README.md) |
| `check` | `.stat(3sigma)` over a source not symmetric about its mean | `R25411 ksigma_on_asymmetric` | use a quantile, `.q(99.87%)` | [lithos 4](../04_regolith/README.md) |
| `check` | an rss combination over a source with no distribution | `R25409 stat_without_distribution` | write the distribution after the tolerance (`~ norm(3sigma)`), or use `.wc` | [lithos 4](../04_regolith/README.md) |
| `check` | an edit to a file under `derived/` | `R26004 carry_hand_edited` | `lithos check` (product carries) or `lithos derive <subject>` (producer carries), `lithos derive --relock <subject>` for a locked one, or `lithos adopt`; an editor that rewrites line endings, or a textual merge, also counts as an edit | [lithos 2](../02_boundaries/README.md) |
| `check` | a producer carry whose inputs changed since it was derived | `R26005 carry_stale` | `lithos derive --stale` (`--relock --stale` when locked), then commit `derived/` | [lithos 2](../02_boundaries/README.md) |
| `build` | an image larger than `budget { flash: .. }`, or a stack bound over `budget { stack: .. }` | `Q88101 size_budget_exceeded`, `Q98001 stack_bound_exceeded` | shrink the code (the build report's size tree lists the largest items) or raise the ceiling | [quartzite](../../quartzite/README.md) s27 |
| `flash` | `qz flash` with no probe, a refused write or a read-back mismatch | `M00114 board_not_written` | no probe: connect it over USB or name it with `--debug-probe <id>`; write refused at `<address>`: the chip's read-out protection is set, clear it with the chip maker's programming tool (at level 1 that mass-erases the image); read-back mismatch at `<address>`: check the probe connection and flash again | 10.1 |
| `flash` | `qz flash` on a board whose `boot` record names `debug: .isp`, `.updi` or `none(..)` | `M00127 no_way_to_write` | program the image file with the part maker's programmer over that port; `qz flash` drives only `.swd` and `.jtag` in v0 | 10.1 |
| `test` | a `skip` test with no waiver | `T10101 skip_without_waiver` | write `skip assumed(<slug>, because: "..", expires: "..")`, or run the test | [lithos 11](../11_testing/README.md) |
| `check` | a waiver, adoption or seal read after its `expires:` date | `R25904 waiver_expired` | write a later `expires:` in a reviewed edit that re-reads the `because:` and confirms the reason still holds, or remove the reliance; `lithos show --expiring` lists dates ahead of time | [lithos 4](../04_regolith/README.md) |
| `check --release` | a `sketch` row left at release | `R26308 sketch_at_release` | for a `generic.*` part, name a facet or adopt a `part_pick`; for an unresolved `select`, resolve it; for an `auto` budget number, fix it with `qz pin`; otherwise give the sketch a part, then prove the claim (`.wc`) or grade it `at rss(3sigma)`, or remove the claim | [lithos 4](../04_regolith/README.md) |
| `check` | an export or `require` row with `proved_by` that no proof closes | `R26301 export_unproved` (or the row's own absence code, CANON K3) | run the proving product's check, narrow the exported claim, or remove `proved_by`; not waivable: an export accepted at lower evidence is written `at assumed` and judged by `R26302 export_refuted_or_undergraded` (decision Q174) | [lithos 4](../04_regolith/README.md) |

## Per-compiler surface

A compiler binary owns the verbs that read one product's model and nothing else. Views, `why`, `vary`, `diff --with` and `identify` are `lithos` verbs over the records the compilers return. A `select .. explain` trace is part of the owning compiler's view record and is printed by `lithos why <select name>`; it is never stored as a separate carry. Every product binary uses the exit classes and the JSON stream of this section and writes every file through `lithos-io`.

| Binary | Verbs | Returns and writes | Specified in |
|---|---|---|---|
| `qz` | `check`; `build [<variant>] [--release] [--depfile <path>]`; `flash [<variant>] [--serial <s>] [--debug-probe <id>] [--erase-record]`; `test [--ladder]`; `pin <file>:<line>`; `show hw <block>`, `show watchdog`, `show modes`; `explain waits \| errors \| size \| ferr <item>` (quartzite projections; `lithos explain` prints a code's row); `profile import \| conform` (quartzite 16.1); `accept` (store the build report as the accepted one, quartzite 27.6); `bind` (v1, kernel profile, quartzite 41.10) | `sim_image`, `sim_obligations`, proofs, view records; `build` writes `derived/quartzite/<program>/<variant>.bin` (the image; `H_rel` is the sha256 of the file's bytes as written), `.elf`, `.map`, `<variant>.lir` (the canonical `LIR@1` text of every unit, whole, in unit order) and `<variant>.annotation.json` (the annotation record as canonical JSON; quartzite 29.5.7), and the `build_report` carry; `<variant>` is `@default` in each of these names when the build names no variant (lithos 1.5; decision N14-L422) | [quartzite](../../quartzite/README.md) s27, s28, s29 |
| `gln` | `check`; `build [--release]`; `test` | galena IR, emitted SystemVerilog with a source map, `sim_model`, `device_model`, `constraints` and the other exports, proofs, view records; `build` runs the first-party open flow (Yosys, nextpnr, Project Trellis `ecppack`) as processes and writes the `impl_result` carry, whose bitstream is a store blob it names (U-D55) | [galena 6.9](../../galena/6_9_build_report_and_ledger.md), [6.10](../../galena/6_10_imports_and_exports.md) |
| `cup` | `check [<board>] [--compare kicad:<path> \| --compare kicad_pcb:<path>]`; `export kicad <board>` | `board_netlist`, `pin_map`, `test_access`, `bringup_plan`, `Obligation@1` rows, `Band` carries, proofs, view records; `export kicad` writes `derived/cuprite/<board>@<rev>/kicad.net` (netlist format `(version "E")`, cuprite 7.20); `check --compare kicad:<path>` lists every net that differs from a KiCad netlist; `check --compare kicad_pcb:<path>` runs the layout comparison of cuprite 7.20 on that file | [cuprite 7.17](../../cuprite/7_17_carries.md), [7.20](../../cuprite/7_20_interchange.md) |
| `hem` | `check`; `build` | `inspection_plan`, mate carries, `MechIntent@1`, `Conductances@1`, `Dynamics@1`, proofs, view records | [hematite](../../hematite/README.md) |
| `flu` | `check`; `build` | `ThermalResult@1`, `SurgeCases@1`, `PressureEnvelope@1`, `Instruments@1`, `Dynamics@1`, proofs, view records | [fluorite](../../fluorite/README.md) |

- **`qz build`.** `--release` reads the release record for its selector, refuses unless it is passing, fresh and matches (Release record, Release build), recomputes the image and refuses on any difference from the record's `H_img` (`R26311 release_image_mismatch`, both hashes printed; the refused build writes no image and leaves an earlier image at the path untouched). `--depfile <path>` writes a make-style dependency file (`-MD` form, `-MP` phony entries, target the real image path) listing the source set the build opened plus `lithos.lock` and the pinned toolchain files, under a gitignored name; it is a development convenience, and a release build is a clean build (decision Q247). The build writes no date into any hashed output: its `as_of` appears only in its log and in its JSON summary object (decision Q269).
- **A product binary run by hand (decision N14-L418).** `<prod> check` and `<prod> build` given no `--carries` resolve a `use` of another member's carry at the file path of lithos 2.4 (`<root>/<product>/<subject path>.<name>.lart`, a board's `@<rev>` kept: `derived/cuprite/sensor_board@b.board_netlist.lart`), first with `<root>` the `derived/` of the workspace root (a committed carry), then `.lithos/run/<member>/` of each member in `members` order (a published one). A carry in neither is `R26003 subject_unresolved` at the `use` line, the message printing the committed path that was read; it is raised by `check` and by `build` alike. A carry that is found passes the checks of lithos 2.4.6 as it does under `lithos check` (the `R008xx` codes, `R26004 carry_hand_edited`). A toolchain that ships no `lithos check` has no step that publishes: its build reads committed carries only, raises no `M00126 run_cache_absent_or_old` (whose fix-it could not be followed) and names `run_cache_fresh` in its not-checked list (Outcomes without a code, above). Until `cup check` publishes a `board_netlist`, a workspace commits the authored stand-in of cuprite 7.12 at that path, and a build that read a carry of `origin: authored` where a product publishes one names `board_carry_authored` in the same list.
- **`qz flash`** writes the built image through the debug probe given by `--debug-probe <id>` or the user config, over the port `board_netlist.boot` names (`debug: .swd` or `.jtag`; a board whose `boot` record names `.isp`, `.updi` or `none(because: ..)` is refused by name before any probe is opened, `M00127 no_way_to_write`: v0 drives no AVR serial programmer or UPDI adapter, and such an image is written with the part maker's programmer, outside lithos's evidence, as a `fuses { }` value is; decision N14-Q166), verifies by read-back, resets the target and prints the image version beside `H_rel`. It reads the image file and no release record, records no evidence, closes nothing, binds no unit and writes the image only (a `fixed` record taken `from fuses` is part of the image and is written with it; such a record holds only unlocked values, `Q52003 lock_in_image`, quartzite 16.1), never another `fuses { }` value, which the vendor programmer writes; a record-guarded flash, the debug lock and per-unit records are the provisioning tool, a quartzite v0.5 feature (decisions Q23, Q175). On a board with a bootloader it flashes one image per invocation, reads back the on-target boot record and prints it; `--erase-record` erases the boot record and request mailbox before the reset. The probe driver stays a separate, replaceable process chosen by `--debug-probe`; no probe library is linked into `qz` (open_questions T3). Decision N14-L399 adds two first-party ports that are not spelled yet: a serial bootloader already resident on the part (v0, with `native(avr)`) and a UF2 mass-storage copy (v0.5). Until cuprite's `boot` record names them, `M00127 no_way_to_write` stands as printed. A failure is `M00114 board_not_written`.
- **`qz pin`** writes the current derived value of an `auto` budget as a literal with the `est` provenance tag, never as the `estimated` grade.
- **`qz test --bringup`** prints the bring-up plan of one program, step by step (`--ladder` is the fidelity print of 11.10 only); the whole-program hardware test run is a bench test of the evidence tier.
- The `qz show` projections are the same derived records the quartzite gutter is built from, printed for one block; they are not a second view mechanism.
- `qz test`, `gln test`, `cup check`, `hem check` and `flu check` are the per-language entry points; `lithos test` and `lithos check` drive them across the workspace.

## Workspace check, join and ledger

`lithos check` runs each member product's check (The records protocol), in scheduling rounds (Scheduling, under `lithos check`), and then enforces, in order, the five steps below over the records of each member's final run. The join (steps 2, 3 and 5) is `regolith_obligation::join`, the same function the compilers link for their own rows; nothing but `lithos check` calls it (U-D18). The join never runs a producer or a compiler build. A failing step does not stop the later ones: every refusal is printed, in step order, and the exit is by the class order above.

1. **Freshness and integrity.** Each committed carry's `self_hash` is verified (`R26004 carry_hand_edited`, which also covers a textual merge) and each derived carry's `request_hash` is recomputed from its current inputs (a compiler-formed one is judged by its member where it forms it, 4.8, and that `R26005 carry_stale` is printed in this step's batch only). A product-published carry is rewritten in the scheduling rounds of this run, so it is never stale when the join starts, in any mode; it is not committed (unless locked, when a difference from the committed body is `M00101 lock_mismatch`) and is never `M00115 carry_would_change`. A stale producer carry is `R26005 carry_stale`, batched into one message ([lithos 4.11](../04_regolith/4_11_diagnostic_registry.md) template). A proof whose stored `request_hash` differs from the one recomputed from what it proves and its inputs (`unit_source_hash`, `facet_set_hash`, `lock_hash`, `Proof@1.inputs`) is `R26310 proof_stale` (CANON K32); every proof the join sees was returned by this run against the carries as they stand after the last round, so the code marks a prover that read an input it did not record (a tool defect, exit class 3, case kind `defect`, lithos 11.11; decision N14-L46). A foreign input (another language's file) is stored as `{file, text_sha256}` and compared by text hash; any byte stales it, and `derive` turns a false staleness into a touch when the re-elaborated body is unchanged. Two carries are exempt from step 1: release records (a stale one is a note in `check`; it matters only to the release build, R26341 ledger_not_released below) and the `build_report`, which only a compiler's build computes, so `check` neither recomputes nor compares it.
2. **Cycles.** Tarjan SCC over the one graph of CANON K36 (nodes are carry ids `(subject, name)`, edges come only from each node's current `computed_from`, and, for a value carry a member could not evaluate because an input carry is absent, from the inputs its `request` record names); any SCC of size above 1 or a self loop is `R26205 carry_cycle` naming the loop; a value carry with no `computed_from` field is `R26337 computed_from_missing`. Intent and proof carries terminate in the ledger and are never edges; the gate edge from the release record to the release builds is excluded (CANON K33).
3. **Obligation join.** Every `proved_by` on a value or intent carry, every `require .. proves` and every `Obligation@1` row must be closed by a proof carry with `outcome: proved` (or answered by `refuted(..)`). An export with no proof is `R26301 export_unproved`; a cross-product row with no `proved` or `refuted(..)` proof prints its owner's absence code instead (one code per finding, CANON K3: `C53722 dead_time_unproved`, `C53723 regen_latency_unproved`, `C53724 settle_window_unproved`, `C53808 panic_path_unproved`, `C53905 thermal_intent_unproved`, `H52402 part_temp_unproved`, `F50608 speed_sync_unproved`). A refuted or under-graded export, and under `--release` an inline claim row the admit rule refuses (a grade below `[policy] min_grade`, the hard-limit sentence of 2.4.3, or an outcome `unproved: <what>` that no counted waiver admits and that its owner prints under no code of its own, as fluorite `F52010 row_unproved` and quartzite `Q26202 require_reads_running_value` do), is `R26302 export_refuted_or_undergraded`; a `proves` that matches no export is `R26303 proof_without_export`; a proving expression that is not the export's proposition or stated lowering is `R26309 proof_proposition_mismatch`; a release that reads two revisions of one board subject is `R26335 rev_incoherent` (plain `check` admits it). In every mode the join admits only the `proof` records of this run (no proof is compared with an earlier run's), and a `Proof@1` file anywhere in the working tree outside `.lithos/` is `R26204 proof_hand_written` (fix-it: delete the file; only `lithos check` writes proofs, and only to the run cache); a failed kernel certificate recheck is `R26334 proof_recheck_failed`; absence codes are recomputed from the proofs then admitted (CANON K33). An absence code or `R26301 export_unproved` is level `report` in plain `check`, and counts in `open_obligations`, in exactly two cases (CANON K3): (a) no prover: the product or unit `proved_by` names is not in the workspace (reason `no_prover(<product>:<unit>)`), and a fluorite `demand` with no `refines` is no prover for the rows it would prove (N14-L227); (b) evidence not yet produced: the prover returned `unproved: missing_evidence` for a test result not yet produced in this tree (no `TestResult@2` of the level and backend the row's `retire:` term or `evidence` clause names is committed in this tree, whether or not the test is written yet; decisions N14-L21, N14-L44). It is level `error` in every mode when that prover exists and returned no `proved` or `refuted(..)` proof for the row for any other reason; under `--release` both are errors unless the waiver of the [lithos 4.6](../04_regolith/4_6_obligation_spine.md) admit rule (slug = the row's reason word) is sited on a row whose minimum (its own `at`, or `[policy] min_grade` for an inline claim) is `assumed`; a row that waiver admits is not an error in any mode (decision N14-L60). An `unproved` inline claim row never refuses plain `check`.
4. **Facet consistency.** All facets of one part (`.qzf`, `.cupp`, `.hemp`) agree on the part-identity header: same pin set, same package.
5. **Ledger.** The result is itself a carry (`ledger`, subject `workspace`), hashable and stale-checkable. Besides the open obligations it records `index` (the ledger-index line of `lithos.lock` the check read), `store_head` (the `(sequence number, hash)` the ledger store reported, `unreached`, or `none` for a workspace with no `ledger_store`) and `as_of`. A `check --release` also writes release records (Release record, below).

The boundary checks a compiler runs at each `use` (edge, registry, resolution, integrity, freshness, verification, dimension and kind, band, case space, role) are the check table of [lithos 2](../02_boundaries/README.md), with its codes (`R26001 no_edge` to `R26007 carry_failed`, `R26101 case_space_unmapped`, `R26201 intent_reads_use` to `R26203 exporter_reads_own_value`, and the unit and type codes of its checks 7 and 8); `lithos check` runs the same functions over the whole workspace, never a second implementation, and alone runs the cycle check and the join.

**Computed-section notes.** `check` also recomputes the `[computed]` section of `lithos.lock` and compares it with the committed lines. A difference is a note (`note computed: carry graph out of date; run lithos sync`, `note computed: ledger store has 3 newer entries; run lithos sync`) and never `M00101 lock_mismatch`; the exit is unaffected. Two ledger-index findings refuse even plain `check`: conflict markers anywhere in `lithos.lock` (`M00108 lock_conflict_markers`) and a store whose entry at the committed sequence number is not the committed head (`T50304 bench_ledger_diverged`), both class 5. Every other finding is a note in plain `check`: newer entries; a store that lacks an entry the committed index lists (`T50302 bench_ledger_unresolved`: its consequence, cells falling back to `est` and obligations reopening as `unproved: missing_evidence`, shows in the ledger step); a store that cannot be reached or offers no atomic append (`M00110 ledger_store_unusable`). "Committed" means the ledger-index line of the `lithos.lock` in the working tree; `check --release` does not consult git for it, because the line it read is recorded in the ledger carry and the release record. A missing `.lithos/store/` blob is listed with the citing carry (`M00106 store_ref_missing`, decision Q297).

**Under `--release`** the ledger-index line is not advisory (a release reads the ledger at the recorded hash, [lithos 11](../11_testing/README.md)):

- **Newer entries.** If the store's chain extends the committed head, each newer index entry's body is read. When any holds a step entry whose `step_key` equals a step of a procedure this release reads (lithos 11.6, Flow back to the design; a commissioning or inspection step's key covers its system or geometry slice; a `bench_procedure.eol` entry that carries a `lot` counts only when it is failing or inconclusive, of any lot, lithos 11.6, Release), or is a disposition whose `about:` names an entry the release reads (a retest, a nonconformance, a scrap), or is a `kind: note` entry whose `--claim` row the release reads, or its body cannot be read (decision N14-L69), the release is refused with `T50303 bench_ledger_stale_index` (`ledger store lab has 3 newer entries, 2 keyed to this release; run lithos sync, then re-run check --release`). Newer entries keyed only to something else are printed as a note with their count, so a busy shared store never blocks an unrelated release.
- **Committed head.** A committed line that is a strict prefix of the store's chain is the previous case. A committed sequence number above the store head is `T50302 bench_ledger_unresolved`; a store index entry at the committed sequence number that is not the committed head is `T50304 bench_ledger_diverged`.
- **Store unreachable.** A ledger store that cannot be reached, or offers neither compare-and-swap nor conditional put, is `M00110 ledger_store_unusable`: a release never passes against an unverified index.
- The carry-graph and store-reference lines stay notes under `--release`.

**Readonly compare.** Under `--readonly` a verb computes everything in memory and writes no file under `derived/` (except the release record) and no line of `lithos.lock`. An absent result carry is computed and used in memory by a verb that runs its producer or test (`check` runs neither); a committed carry or pinned lock line that would differ (compared by canonical body, not bytes) is `M00115 carry_would_change` naming the local command that rewrites it, exit 4 (`lithos reproduce`, with or without `--readonly`, reports it as a disagreement, exit 1, its card). A committed carry that records an `engine_hash` (CANON K20) is left out of the recomputation when that hash names another install (for a carry that records several, when one of them does): for a pinned engine id, when an `[engines]` line of the id for another platform holds the hash and the host's line does not; for the `host` backend (from v0.5 also `galena`), when the hash is not the host's own `[toolchain] build` hash (reading the hash to tell whose result it is compares it with no entry); a `target(..)` result (from v0.5 also `rig(<name>)`) and a bench runner's result are always left out, since no verb recomputes them (10.3). A pinned-engine hash that no line holds is not such a case, and it decides over the others: a carry that records one is recomputed by a verb that runs its engine (`test`, `reproduce`, `derive <subject>`, locked `derive --relock <subject>`; under `test --readonly`, `M00115 carry_would_change` asks for the re-run an engine bump needs), and `check`, which runs no producer or test, reads it as committed. A carry left out is not recomputed: its `self_hash` and `request_hash` are checked (a `request_hash` the tree no longer gives is `M00115 carry_would_change`, as for any carry) and it is read as committed, a `TestResult@2` by its committed verdict, and the verb lists it, by id, as left out (as it lists the obligations of decision Q660). `lithos reproduce` leaves out the same carries, with or without `--readonly`, and lists them the same way: a carry left out is no disagreement unless its `request_hash` is one the tree no longer gives (then a disagreement, exit 1), and is reproduced only on a host whose own line or build holds its hash. So a result committed from one gated platform, or by one build of the pinned toolchain version, is never `M00115 carry_would_change`, never a class 3 finding and never a `reproduce` disagreement on another because of its `engine_hash`, and a pull-request runner re-runs only the results of its own platform and build (decisions N14-L101, N14-L104); a firmware result is still `M00115 carry_would_change` on a host that links other image bytes, because its request holds `H_rel` (quartzite s28; lithos 13.10). The `ledger` carry, the proofs and the unlocked product-published carries are not committed and are not compared (a locked one is compared by `M00101 lock_mismatch`); a regression is caught by the join itself (a prover that exists and stops proving a row is an error in every mode, step 3). Obligations reopened only because a store entry is missing or the store is unreachable (`T50302 bench_ledger_unresolved`, `M00110 ledger_store_unusable`) are left out of the compare and listed (decision Q660). Under `check --release --readonly` an absent unlocked result carry is `M00115 carry_would_change` with reason `absent` (an absent locked one is `M00101 lock_mismatch`, Lock and lifecycle), so release evidence is always committed. A `[computed]` difference is never `M00115 carry_would_change`. If a differing carry's `request_hash` and every `engine_hash` it records are unchanged, the difference is not drift but a verdict that changed on identical inputs: class 3, reported against the toolchain, never re-derived and committed (decision Q499).

**Summary line.** The text form of `check` ends with one line per member product:

```text
ok  firmware  12 proved  3 graded  1 unproved
ok  board     41 proved  0 graded  0 unproved
```

`proved` counts rows whose outcome is `proved` at grade `proved`; `graded` counts rows whose outcome is `proved` at any lower grade (`measured`, `estimated`, `assumed`: the row passed on weaker evidence than a proof); `unproved` counts `unproved` rows (decision Q678). A green pull-request job means no refusal, not proved: plain `check` exits 0 when the only findings are `unproved` inline rows, so a team that wants open rows to fail a pull request runs `check --release --readonly` there too.

**Sample.** A workspace on rev b of the cuprite sensor board, whose `part_temp` row names fluorite as prover but whose loop refuses rev b's ambient, and with one producer gain carry stale:

```text
$ lithos check
FAIL freshness   R26005 carry_stale: 1 derived carry stale: app.attitude.k (request: plant.A[1,0] 29.41995 -> 29.5)
                   = fix: lithos derive --stale (locked carries: lithos derive --relock --stale), then commit derived/
ok   cycles      none
FAIL join        C53905 thermal_intent_unproved: cuprite:sensor_board.part_temp.u1 proved_by fluorite:chiller_loop has no proved or refuted proof
                   = fix: run `flu check` for fluorite:chiller_loop (F51103 ambient_uncovered refuses rev b's ambient), move to rev c, or narrow the row
ok   facets      3 parts, pin sets agree
ok   ledger      carry written (subject workspace), 1 open obligation
```

The tour's rev c ([lithos 1.3](../01_overview/1_3_tour.md)) closes that row through `fluorite:chiller_loop.proof.thermal_intent.part_temp.u1`.

## Release record

A `lithos check --release` that exits 0 writes one release record per resolved selector with `verdict: passed`; one that exits nonzero for any reason writes one per resolved selector with `verdict: refused(<lowest code>)` and deletes nothing. The record is the carry `ledger@release=<selector>` (kind `Ledger@1`, CANON K8), file `derived/ledger/<selector>.lart` at the workspace root (`derived/ledger/@default.lart` for the selector `<default>`; `@` and `<` are not legal in an identifier, so neither collides with a variant name). It is gitignored by `lithos init` and travels only in the CI archive (decision Q266, U-D21). It is a gate, never a build input (CANON K33): a release build reads it only to decide whether to emit, and it is excluded from the build's `request_hash`, its `build_report` and every carry the build exports.

**Fields.** In-toto verification-summary vocabulary names the fields; `passed` and `refused(..)` map to PASSED and FAILED (decision Q166).

| Field | Type and form | In request | Contents |
|---|---|---|---|
| `release` | variant name or `<default>` | yes (selector) | the selector |
| `verdict` | `passed \| refused(<code>)` | no (output) | the outcome; the lowest code by the Lowest code rule; the full refusal list is in the archived `--format json` stream of the readonly check (decisions Q147, Q680) |
| `index` | ledger-index line | yes | the ledger-index line of `lithos.lock` the check read |
| `store_head` | `<seq> sha256:<hash>` \| `unreached` \| `none` | no | the head the ledger store reported |
| `board` | `cuprite:<board>@<rev>` \| `cuprite:<system>@<rev>` \| `none` | yes | the board of the release; for a multi-board product the cuprite `system` subject, whose member revisions are bound through the hashes of its `use` carries (decision Q414) |
| `geometry` | `hematite:<assembly> sha256:<h>` \| `none` | yes | `h` = sha256 over the sorted K8 hashes of every hematite carry of that assembly the join read (decision Q396) |
| `items` | [`hematite:<part or assembly> kind=made|purchased|assembly item=<str> item_rev=<str> drawing=<str> rev=<str> file=sha256:<hex> characteristics=sha256:<hex>`]; every `<str>` is a JSON string (RFC 8259, quoted, `"` and `\` escaped), `""` when the source has none (an assembly's `item`, a purchased part's `drawing`); `<hex>` is 64 lower-case digits, `file=none characteristics=none` for a purchased part; entries sorted by subject bytes \| `none` | yes | one entry per hematite part of `geometry` that has a characteristic list, and per hematite assembly that has one, and per purchased part whether or not it has one (hematite 10.4): its item number (`item=""` for an assembly, or a part with no `item:`), the workspace path of its `drawing:` document, the revision cited, the sha256 of that document file as read at release, and the hash of its characteristic list; a purchased part (hematite 6) is listed with `kind=purchased`, its `item` and `item_rev` (hematite emits the list and a release checks the drawing cites it: `H52501 characteristics_uncited`, `H52502 characteristics_stale`) |
| `system` | `fluorite:<system> sha256:<h>` \| `none` | yes | the fluorite system, `h` formed as for `geometry`; not a cuprite `system` block |
| `H_img` | `sha256:<hash>` \| `none` | no (recorded) | sha256 of the bytes of `derived/quartzite/<program>/<variant>.bin`; `none` when not yet built or no quartzite program |
| `H_bit` | `sha256:<hash>` \| `none` | no (recorded) | sha256 of the galena bitstream blob named by the selector's `impl_result` (U-D55) |
| `serials` | `unverified` | no | no per-unit provisioning record exists in v0, so the record never implies a built unit instantiates the release (decision Q23) |
| `thermal` | `unchecked` \| `partial(rows: <n>, checked: <c>, necessary_only: <p>, no_row: <m>)` \| `proved` \| `none` | no | `unchecked` when the board declares no `part_temp` row and no bridge; `partial(..)` otherwise, with `<n>` rows (the rows are ledger rows the record binds), `<c>` rows whose limit against the part's rating is checked (`C50703`), `<p>` that check only the necessary half and `<m>` parts with a dissipation or `t_j_max` and no row (named `thermal_row_missing:<part>` on the `not checked` line); `proved` only when every such part has a row and every row is checked; in cuprite v0 the rise term of E7 is v0.5 (decision N14-L621); `none` when `board` is `none` (decision Q666) |
| `derating` | `none` \| `<pack id>@<rev>` | no | the board header's `derating:` line; `none` is a decision and blocks no release, and it names `derating` in the summary `unchecked` list (decision N14-L625) |
| `layout` | `kicad_pcb sha256:<hash>` \| `none` \| `unchecked` | no | the layout state of cuprite 7.20 (Release): the hash of the `.kicad_pcb` file the layout comparison ran clean on in this run (pads, connectivity, positions; routing not checked), `none` for a board line `layout: none`, `unchecked` for a board with no `layout:` line under a counted `C53602 layout_unchecked` waiver |
| `cal_external` | [`<program>.<region>.<field>`] | no | calibration fields written outside lithos (`from external(..)`, quartzite s25.1) |
| `residuals_open` | `{bench: n, identify: n, twin: n, premises: n}` | no | the open `unmodelled` terms, by `retire:` level, of every release relation the selector reads, whether or not a `requires: ladder` line gates them (CANON K35; a gated one is `R26343 release_refused`, lithos 11.10; decision N14-L67) |
| `unreproduced` | [carry id] \| `none` | no | every producer carry the release reads that has no kernel checker (decision N14-L31), in every toolchain: `check --release` does not observe whether `lithos reproduce` ran, so the release job archives the `reproduce` report beside this record (Release recipe step 0; decision N14-L66); `none` only when the release reads no such carry |
| `facet_derived` | [row id] | no | energy-ledger rows whose values are facet-derived and unmeasured (cuprite 7.11) |
| `expires_first` | `<date>` \| `none` | no | the earliest `expires:` date among the waivers, adoptions, seals and capability and supplier rows the release ledger reads; key `valid` windows and instrument `cal` dates are judged at signing and at the run, not here |
| `policy` | `<package>@sha256:<hash>` | yes | the policy pack and package policies read |
| `numeric_profile` | `<version>` | yes | the numeric profile ([lithos 4](../04_regolith/README.md)) |
| `verifier` | `lithos <version> build=sha256:<hash>` | version yes, build no | the toolchain install that ran the check (a build, not a person) |
| `sources` | `dirHash1:<hash>` | no (recorded, checked by the release build) | in-toto `dirHash1` over the source set: every registered-extension file under each member, every facet, every `lithos.toml`, every policy file and `lithos.lock`; `derived/`, `.lithos/` and `.view` excluded; relative paths sorted by bytes; a symlink hashed as its target's bytes; no VCS consulted (decision Q157) |
| `build_report` | `sha256:<hash>` | no (recorded) | the `self_hash` of the selector's `build_report` at check time (decision Q141) |
| `cc` | `sha256:<hash>` | no (recorded) | the `[toolchain].cc` hash for the platform |
| `grades` | `{unspecified: n, sketch: n, allocated: n, contract: n, assumed: n, estimated: n, measured: n, proved: n, hand_entered: n, waivers: n, assumed_exports: n, reworked: n, eol: {pass: n, fail: n, inconclusive: n}}` | no | counts over the release ledger (decisions Q230, Q395) |
| `engines` | [`<id> <version> sha256:<hash> platform=<key>[ release]`] | no | every `[engines]` line whose hash a ledger result records under a key of its `engine_hash` (CANON K20); a `host`, `target(..)` or bench result adds no entry (it has no line; `verifier` names the checking install only, and the build that wrote such a result is its own `engine_hash`) |
| `as_of` | `<date>` | no (recorded, never compared) | the host UTC date read once at verb start |
| `vcs_revision` | `<revision> [dirty]` \| `none` | no (recorded, never compared) | `git rev-parse HEAD`, marked `dirty` when a tracked file outside `derived/` and `.lithos/` differs from `HEAD` or an untracked, unignored file exists inside a member, evaluated once at verb start (decision Q158); `none` outside git |
| `lock_hash` | `sha256:<hash>` | no (recorded, never compared) | sha256 of the bytes of `lithos.lock` from the `[locked]` header line through the last line before `[computed]`, each line LF-terminated (decision Q795) |

The record also carries the carry header fields of [lithos 4](../04_regolith/README.md) (`self_hash`, `request_hash`). **Request** (CANON K8, decision Q166): the ledger-index line, the K8 `hash` of the open-obligation `ledger` carry, the `self_hash` of every proof, value and `TestResult@2` carry the join read, `policy`, `numeric_profile`, the `verifier` id and version, the selector and `board`, `geometry`, `items`, `system`. `H_img` is recorded and not in the request, so a changed image is `R26311 release_image_mismatch` with both hashes.

**Worked example.** The record of the `release` selector of a one-board workspace:

```text
lart 1
kind: Ledger@1
subject: ledger@release=release
role: gate
request_hash: sha256:3c7d..
self_hash: sha256:8e21..
release: release
verdict: passed
index: lab 42 sha256:9f2c..
store_head: 42 sha256:9f2c..
board: cuprite:devkit@a
geometry: none
items: none
system: none
H_img: sha256:5b1e..
H_bit: none
serials: unverified
thermal: unchecked
layout: none
cal_external: []
residuals_open: {bench: 0, identify: 0, twin: 0, premises: 0}
unreproduced: none
facet_derived: []
expires_first: 2027-03-01
policy: std.policy@sha256:0a77..
numeric_profile: v1
verifier: lithos 0.1.0 build=sha256:c41d..
sources: dirHash1:77e0..
build_report: sha256:e3a9..
cc: sha256:1f08..
grades: {allocated: 0, assumed: 1, contract: 0, estimated: 3, hand_entered: 0, measured: 0, proved: 53, sketch: 0, unspecified: 0, waivers: 1, assumed_exports: 0, reworked: 0, eol: {pass: 0, fail: 0, inconclusive: 0}}
engines: []
as_of: 2026-10-24
vcs_revision: 4b8d2e1
lock_hash: sha256:aa10..
```

To check an image by hand, compare the hex after `H_img: sha256:` with the first field `sha256sum derived/quartzite/<program>/<variant>.bin` prints; to check `lock_hash`, hash the lock lines from `[locked]` to the line before `[computed]`.

**Rules.**

| Concern | Rule |
|---|---|
| Passing | steps 1 to 5 raised nothing, no `M00101 lock_mismatch`, no `M00108 lock_conflict_markers`, every release refusal passed (`R26306 unspecified_at_release`, `R26307 allocated_at_release`, `R26308 sketch_at_release`, `todo` bodies, open coverage, `T50302 bench_ledger_unresolved`, `T50303 bench_ledger_stale_index`, `T50304 bench_ledger_diverged`, `M00110 ledger_store_unusable`, `M00120 engine_missing`, `P00206 adapter_tool_unlisted`); then `verdict: passed` |
| Refused | any nonzero exit, a carry cycle and a facet mismatch included; then `verdict: refused(<lowest code>)`; a release build refuses a refused record |
| Lowest code | lowest by the five digits, ties broken by product letter in the order R, Q, G, C, H, F, T, M, P; an infrastructure code (`M001xx`, `P00xxx`, `T503xx`) is the lowest only when no design code fired, so at one `as_of` and one store head the recorded code follows the design; `R25904 waiver_expired` also follows the date |
| Changed build | the release build recomputes the image and refuses any difference from `H_img` (`R26311 release_image_mismatch`); it writes no image and leaves an earlier image untouched |
| No image | a record whose `H_img` is `none` keeps the verdict its checks earned; the release build refuses it with `R26341 ledger_not_released` reason `no_image`, fix-it `qz build <variant>` then `lithos check --release <variant>`; `check` builds nothing and reads only the sha256 of the image file, so an absent image gives `none`, never `M00115 carry_would_change` |
| Same bytes | `--release` changes which checks refuse, never the image bytes: `qz build <variant>` and `qz build --release <variant>` on one tree emit the same bytes |
| Expiry | the release build refuses a record whose `expires_first` is before the build's own `as_of` (`R26341 ledger_not_released` reason `expired`); an `expires:` date is live through the end of its UTC day; a release cannot be rebuilt past its first expiry without renewing each lapsed site (decision Q107) |
| Build clock | the build trusts its host clock, applies no `M00116 host_date_behind` guard and writes its `as_of` into no hashed output |
| Check clock | a host UTC date earlier than the date of the newest ledger-store entry the committed ledger-index line names is `M00116 host_date_behind`, class 2; `--readonly --as-of` is exempt; this catches a wrong clock, not an adversary (decision Q143: no independent time anchor in v0) |
| Selectors | bare `check --release` resolves each quartzite program to `release` if it declares that variant, else `<default>`, and every product without variants (galena, cuprite, hematite, fluorite) to `<default>`, then writes one record per distinct selector; `check --release <variant>` writes the record for `<variant>` only, and the rows of products without variants are judged in every record (U-D55, decision Q408); a selector that two quartzite programs resolve to is refused with `M00123 selector_ambiguous` until each image has its own variant name (decision Q108) |
| Plain check | rewrites only the open-obligation carry and never writes a release record, so a plain `check` between `check --release` and the build does not disarm it; it deletes an orphan record (a selector that is neither `<default>` nor a declared variant) |
| Staleness | the ledger-index line is an input of every record's request, so `lithos sync` or an edit of the line stales them all; a stale record is re-earned by re-running the check that wrote it |
| Release build | a compiler's release build reads no ledger store: it accepts only the record for the selector it builds, when present, `passed`, fresh, its `index` equal to the ledger-index line now in `lithos.lock`, its `sources` equal to a fresh `dirHash1` over the same source set, and its `expires_first` not before the build's `as_of`; it recomputes the record's `self_hash` and `request_hash` itself (`R26004 carry_hand_edited` or `R26005 carry_stale` before any image read); it compares the record's `H_img`, `lock_hash` and `numeric_profile` to its own instead of reading them (CANON K33). Any failure is `R26341 ledger_not_released` with one reason: `no_record` (never checked under `--release` for this selector, or only by a plain check), `refused`, `stale`, `index_behind`, `source_set_changed` (message `source files changed since check: <path>`), `expired` or `no_image`; the fix-it names the exact command (`lithos check --release <variant>` for a named variant, bare `lithos check --release` for `<default>`). Plain `check` therefore never satisfies a release |
| Ledger head | the record and the build report record `store_head`, so a later checkout of the release revision can tell which ledger head the release read |
| Trust | the record is unsigned: it authorizes nothing against an adversary with write access to the workspace, and the build host is trusted; there is no approvals field, sign-off happens outside the tool (decision Q97) |

**What a release record states.** It records that `lithos check --release`, run by the install named in `verifier` on the date `as_of`, reading ledger-index line `index` and the store up to `store_head`, gave `verdict` for this selector over the bound board, geometry, system, image (`H_img`) and bitstream (`H_bit`), with the `policy`, `numeric_profile`, `sources`, `lock_hash` and `vcs_revision` it read. It does not attest who ran or approved it; the lock state of any fielded unit (the debug lock is the v0.5 provisioning tool, outside `H_rel`; there is no debug-port field, decision Q599); that `passed` means proved (the verdict is a design-rule outcome and the rows keep their grades, which `grades` counts and `--pack` lists); that the toolchain is correct (assumption A3: of the C toolchain only the driver is hashed, as `cc`); any built unit (`serials: unverified`); an image signature (none in v0, decision Q98); or that a measured result's custody was verified (custody is declared) or a seal or adoption reviewed. The v0 controls assume an honest but fallible team: they catch accidental drift between check and build (`R26311 release_image_mismatch`, `R26341 ledger_not_released` reason `source_set_changed`), drift of a committed carry in a readonly job (`M00115 carry_would_change`) and a binary other than the pin (`M00113 newer_release_needed`); they do not authenticate anyone. Treat the record as an audit trail under access control the project supplies (Continuous integration, Review-sensitive paths).

**Receiving a release.** A contract manufacturer who gets a release record reads [cuprite 7.20a](../../cuprite/7_20a_manufacturing_handoff.md): what the record lets a manufacturer check, and what to ask the designer for beside it.

### 10.1a What a release hands to each shop

Pointers only; no rule is added here. One row per receiver.

| Shop | From the release | From another tool | lithos never writes |
|---|---|---|---|
| PCB fabrication and assembly | `board` (name and revision), the netlist through `cup export kicad`; [cuprite 7.20a](../../cuprite/7_20a_manufacturing_handoff.md) | Gerber or ODB++, drill, placement, stackup order, the BOM (a v1 view) | copper and placement (decision Q352) |
| firmware load | `H_img`, `build_report` | option bytes and debug lock, stated in writing until the provisioning tool (v0.5) | -- |
| FPGA configuration | `H_bit` and the blob `impl_result` names | the vendor programmer | a configure verb before v1 |
| machine shop, print bureau | `geometry` (a hash over every `Body@1`, so over every STEP blob), the STEP blob hash inside each part's locked `Body@1` carry request (`lithos show <part>.body`), and each part's characteristic list as handed over (its hash in `items`); v0.5: hematite AP242 PMI read-only compare and STEP export of exact-fragment bodies | the STEP file itself (hematite reads it, never writes it), drawings, PMI, CAM, slicer files, torque values | drawings and PMI before v1 (decision Q489); CAM and print files in any tier |
| inspection | the claim rows and their sensitivities (`lithos why`); the inspection plan is hematite v0.5 | the CMM program | -- |
| plumbing, commissioning | `system` (hash), the `instruments` carry | P&ID, pipe isometrics, valve and pump purchase data | any of these |
| end-of-line test | the bench sheet `bench_procedure.eol` ([lithos 11.6](../11_testing/11_6_bench_flow.md)) | fixtures | -- |
| production calibration | the `calibrate` steps of `bench_procedure.eol` ([lithos 11.6](../11_testing/11_6_bench_flow.md)) | -- | -- |
| field service | the as-found guard and `--condition returned(..)` ([lithos 11.6](../11_testing/11_6_bench_flow.md)) | the vendor dump tool | a unit record (v1) |

A release with `geometry: none` or `system: none` binds no mechanical or fluid artefact. A hematite assembly, a fluorite system and a galena design have no `@rev`: each exported carry a receiver reads is pinned by locking it (`lithos lock hematite:<assembly>.conductances`, `.mass_props`, each part's `body`; the release record's `geometry`, `system` and `H_bit` hashes bind everything else, so a later edit shows as a different hash at the next release), and an edit that changes a locked carry is `M00101 lock_mismatch` (a product-published one, `conductances`) or `R26005 carry_stale` (a producer one, `mass_props`, `body`); `lithos derive --relock <subject>` re-pins it with the diff printed.

## Lock and lifecycle

The lock is `lithos.lock` at the workspace root, the only lock home (CANON K21): it pins each locked derived carry, package and engine at its hash, and a change to a locked carry stales its dependents. Everything else is computed. Only `lithos-io` writes the file. In `lithos.lock`, "pin" means exactly one thing: an authoritative line that fails `lithos check` when the resolved value differs. The other senses of "lock" (`lithos.lock.lck`, the debug lock, the `lithos lock` verb, the record field `lock_hash`) name no file a rebuild reads.

**Format** (CANON K21, U-D20). Line-oriented UTF-8 restricted to ASCII, LF line endings, one entry per line, every section's lines sorted by bytes, hashes only (the `[refdes]` record lines hold a reference and a UUID instead). The first line is the format version. Sections appear in the order below; a section with no entries is written as its header alone.

| Line | Grammar | Section | Authority |
|---|---|---|---|
| version | `lithos-lock 1` | first line | -- |
| locked carry | `carry <K1 id> sha256:<K8 hash>` | `[locked]` | authoritative |
| package | `<package> <version> sha256:<package hash>[ path=<relative path>]` | `[packages]` | authoritative |
| tables verification | `verified_against <package> <version> sha256:<package hash> "<licensed edition, who, date>"` | `[packages]` | authoritative; a tables package is read as verified only when this line records its hash (4.9), else each read is one counted waiver `tables unverified` |
| engine | `<engine id> <version> sha256:<executable hash> platform=<build key>[ release]` (one line per engine and host platform, the key spelled as the `[toolchain] build` key of 10.2; for each engine at most one line carries `release`, and every marked line names one key, the `release` platform, CANON K20) | `[engines]` | authoritative |
| store remote | `remote = <uri>` | `[store]` | authoritative |
| reference map | `<K1 board subject> <instance path> <reference> <uuid>` (`cuprite:esc_a@r1 q[0] Q1 <uuid>`) | `[refdes]` | authoritative as a record, never a pin: written by `lithos lock` on a cuprite `board_netlist` subject, kept by `unlock`, merged as a union, and never compared with the workspace (a line whose part or revision is gone is kept and is no mismatch; cuprite 7.20) |
| ledger index | `ledger_index <store name> <seq> sha256:<index entry hash>` | `[computed]` | advisory in plain `check`, checked under `--release` |
| store reference | `blob sha256:<hash> bytes=<n>` | `[computed]` | advisory |
| carry graph | `graph <K1 id> -> <K1 id> sha256:<edge hash>` | `[computed]` | advisory |

A carry id carries no `#` key (CANON K1): a locked golden is the `Trace@1` id `<subject>.trace.<test>.<level>.<backend>.<cap>`, a fit is `<plant>.fit`. The ledger-index line names the store it indexes, so switching `ledger_store` to another store starts a new chain (10.2, Store backends). A format bump is a new first line; the previous form is read for one edition and rewritten on the next write.

```text
lithos-lock 1
[locked]
carry cuprite:esc_a@r1.board_netlist sha256:3c0f..
carry cuprite:esc_a.drive_a.fit sha256:8d21..
carry quartzite:blinky.trace.blink_toggles.sim.host.main sha256:41aa..
[packages]
lib.ti 0.9 sha256:72be.. path=../pkgs/lib.ti
std.materials 2.1 sha256:0b9d..
[engines]
feldspar-stats 0.1.0 sha256:e610.. platform=x86_64-linux release
verilator 5.024 sha256:19c4.. platform=x86_64-linux release
verilator 5.024 sha256:7a02.. platform=aarch64-macos
[store]
remote = file:///srv/lithos-store
[refdes]
cuprite:esc_a@r1 c_bus C1 5f0c2a9e-..
cuprite:esc_a@r1 q[0] Q1 9b1d77e4-..
[computed]
blob sha256:5e7a.. bytes=183004
graph cuprite:esc_a.board_netlist -> quartzite:esc.current.pwm sha256:c2d9..
ledger_index lab 42 sha256:9f2c..
```

| Section | Written by |
|---|---|
| `[locked]` | `lithos lock`, `lithos unlock`, `lithos derive --relock`, `lithos rebind` of a locked subject, and `lithos test --accept` for a `sim` or `twin` golden, only |
| `[packages]` | `lithos update`; `lithos init` when it creates the file |
| `[engines]` | `lithos update engine:<id>` (one line per call; the word `release` as that card states) |
| `[store]` | a reviewed hand edit (the one hand-edited authoritative line), validated by `check` |
| `[refdes]` | `lithos lock` on a cuprite `board_netlist` subject (adds lines); no verb removes one |
| `[computed]` | the ledger index by `bench run`, `bench import` and `sync`; the store references by the verb that wrote the blob (`derive`, `test`, `cosim`, `coverage`, `bench`) and by `sync`; the carry graph by `check`, `derive` and `sync` |

A mismatch on an authoritative line other than a `[refdes]` line (a record, compared with nothing) is `M00101 lock_mismatch` (a `[locked]` line whose carry is absent from `derived/` included), never an update (fix-it: `lithos update <package>`, `lithos update engine:<id> [--release]`, `lithos derive --relock <subject>`, or restore the pinned version (an absent locked carry: from version control)). A `[dependencies]` entry with no `[packages]` line is the same refusal (`M00101 lock_mismatch`, reason `unpinned`, fix-it `lithos update <package>`), in every mode; `lithos init` creates `lithos.lock`, when absent, with a line for every entry the manifest then holds (decision N14-L74). A verb that must run an engine with no `[engines]` line for the host platform, and a release whose lock has no `[engines]` line for an engine a ledger result names, are `M00120 engine_missing` (CANON K20). A computed line is an index of what the workspace held when its writer last ran: a stale or hand-edited computed line is a note, overwritten by the next writer. The ledger index is append-only: a store whose chain extends the committed one is "N newer entries", not a mismatch. One operator's bench run on a shared store therefore never breaks another clone's plain `check`; it stops a release in a clone that has not synced when the new entries are keyed to that release, which is the point.

**Write protocol.** Every writer of `lithos.lock` takes an exclusive advisory lock on `lithos.lock.lck` (gitignored by `init`) for the write only, never for a long run (`bench run` holds it only at its final write), re-reads `lithos.lock` under the lock, rewrites only the lines it owns, and replaces the file by temp file and rename. A writer that cannot take the lock within 30 s exits class 2 with `M00109 lock_busy`. The file is never left half-written, and a writer never rewrites from a copy read before it held the lock. Verbs run concurrently (for example under `make -j`) write disjoint files or serialize on the lock (decision Q269).

**Ledger-index rule.** `sync`, `bench run` and `bench import` move the ledger-index line by one rule, under the `lithos.lock.lck` lock. The writer reads the committed line L and walks the store's chain from `HEAD` through `prev`. Its target T is the store head for `sync`, and for a bench verb the `(seq, hash)` its own append returned (or found already on the chain). Then:

- (a) L names another store than `ledger_store`: `sync` writes the head of the configured store (a new chain); a bench verb refuses with `M00110 ledger_store_unusable`, line unchanged.
- (b) L's sequence number above the store head's: `T50302 bench_ledger_unresolved`, refused, line unchanged.
- (c) The chain's index entry at L's sequence number is not L: `T50304 bench_ledger_diverged`, refused, line unchanged.
- (d) Otherwise write T if it is later than L; never lower the line. If L is already later than T (a bench verb whose own entry was followed by another operator's), print a note and leave L.

A conflicted line (merge markers) has two values; each is checked by (b) and (c), a refusal names the failing side, and if both are on the chain `sync` writes the store head. A bench verb that refuses after its append, or loses the store after it, keeps the entry in the store, leaves the line alone and records the `(seq, hash)` in its run state; the operator repairs the store or the line and runs `sync`. A store unreachable at the start of a bench verb fails it with `M00110 ledger_store_unusable` before any write.

**Origins and states.**

| Origin and state | `derive --stale` | Edit by hand | Typical use |
|---|---|---|---|
| product-published | never (rewritten by `check`) | `R26004 carry_hand_edited` | every product export |
| product-published, locked | never; `derive --relock` re-pins it with the diff printed | `R26004 carry_hand_edited` | a released board netlist, a frozen hematite or fluorite export |
| derived, unlocked, fresh | does nothing | `R26004 carry_hand_edited`; fix-it offers `adopt` or `derive` | working configuration |
| derived, unlocked, stale | regenerates, prints the diff | -- | day to day |
| derived, locked | never selected; `R26005 carry_stale` when stale | refused | release, certified configurations, expensive or non-bit-stable producers |
| derived, locked, `--relock` | regenerates, prints the semantic diff | -- | deliberate re-issue |
| authored, adopted | never touched | through `seal` only | hand-written values, adopted evidence |
| rebound | never touched while its request matches; regenerated when its inputs move again (a rebind is a one-time keep) | `R26004 carry_hand_edited` | values kept by judgement after a small input change; lockable like a derived carry (decision Q243) |
| measured | never touched; never locked | refused; a new serial is a new carry, the old one `superseded`; completing a `--submit`ted partial run appends a new entry with `supersedes` naming the partial one | signed bench records |

- **Merges.** The `lithos init` driver handles `derived/**` and `lithos.lock`. For `derived/**` it keeps either side and marks the file stale by construction; `lithos check` (product carries) or `derive --stale` (producer carries; locked ones `derive --relock --stale`) then regenerates; bodies are never hand-merged; release records are never merged (they are gitignored). For `lithos.lock`, authoritative lines merge line by line and two hashes for one entry are an ordinary conflict the operator resolves (a package line by `update`, a carry line by `derive --relock <subject>`); two `[engines]` lines of one id on two platforms are two entries and both are kept, so a merge of two `--release` calls on two hosts leaves the word `release` on two platform keys, which the next `check` refuses (`M00101 lock_mismatch`, reason `release_mark`; `update`, above); computed lines are never hand-merged, `sync` rewrites them. For the ledger-index line the driver compares both sides with the merge base (`%O`): if exactly one side differs from the base with a strictly higher sequence number, it takes that side without store access; if both differ it takes the higher only when the ledger store confirms the lower side's head is an ancestor on the chain; everything else stays conflicted, which `check` reports as `M00108 lock_conflict_markers` and `sync` resolves by the ledger-index rule. A merge computed by a hosting service (a pull-request merge ref, a merge button, a merge queue) runs no clone's driver, so a textual merge of a carry fails `R26004 carry_hand_edited` in the pull-request job: a project protects its main branch with that job and merges changes that touch `derived/` or `lithos.lock` in a clone with the driver (decision Q341). Outside git, `derived/**` and `lithos.lock` merge textually; `derive --stale` (`--relock --stale` for locked carries) plus `sync` repair them.

**Three forms** cover different things:

| Form | What it covers | Written as | Who |
|---|---|---|---|
| waiver | a written exception | a source edit in a form [lithos 4.6](../04_regolith/4_6_obligation_spine.md) lists | no key; the version-control committer is the only record |
| seal | vouches for a hand-written or measured file as found; not an approval | `lithos seal <file> --by --because --expires` | a signed custody record under `--by` |
| adopt | takes ownership of a machine file, which is no longer regenerated; the claims that read it still pass or fail on their own | `lithos adopt <subject> --by --because --expires` | a signed custody record under `--by` |

A plain lock is accident-proof, not malice-proof: hashes are not authentication. Checkers catch wrong values in checkable kinds regardless of author; the signed records are the measured carries (`signed_by`, an operator key for a bench run, or a `labs` key over the raw bytes of an imported lab report) and the custody records of `adopt` and `seal`; every other authored carry, every rebound carry and every waiver is protected only by version-control review.

**I changed a number: what now.** The verb depends on where the number lives:

| I changed | It lives in | Do | What re-proves or re-runs |
|---|---|---|---|
| a gain or threshold | a quartzite `const` | edit; `qz build` | every claim reading it; bench steps whose `step_key` covers `H_rel` (11.6) |
| a per-unit gain or offset | a `calibration` field (quartzite s25.1) | write it through the calibration protocol or a `calibrate` bench step | nothing, if inside the declared range |
| a producer result I hand-tuned | a `derived` carry | `lithos adopt` | the claims re-verify by their checkers |
| a datasheet number | a facet row | edit; `lithos update`; `lithos derive --relock` (a model generation, cuprite 7.12) | claims reading the row; stored bench readings are re-judged, not re-run |
| a model coefficient, from measurements inside the old band | a plant term | `lithos identify` | read sites re-pin `#fit` |
| a model coefficient the bench refuted | a plant term | a `corrects` row (4.4) | read sites re-pin `#fit`; claims re-prove |
| a tolerance, from measured parts | a capability row | `lithos identify --capability`, publish the package, `lithos update` | claims reading the row |
| a guess | anywhere | `assumed(placeholder, ..)` until known | rows grade `sketch` until replaced |

## Continuous integration

The recipe below is the decided CI shape (U-D25); lithos ships no CI configuration file, and a project writes its own from these steps. CI holds no write credential, no operator key and no signing secret, pushes nothing, and never runs `derive`, `lock`, `unlock`, `update`, `adopt`, `seal`, `rebind`, `sync`, `key new` or a bench verb.

- **Toolchain.** Every job installs the `[toolchain]` build and, where it names one, the `cc` for its platform from a fixed image or an explicit install step (lithos downloads nothing, 10.2, Toolchain), then verifies the installed executables against the `[toolchain]` hashes of the commit under test with the platform's sha256 tool before the first verb (decision Q344). `M00113 newer_release_needed` is raised by a binary about itself: a control against a wrong version, not against a replaced binary, which is what the pre-job hash check is for. A project that builds on more than one host platform runs its release job on the `release` platform (Release recipe), since identical bytes from per-platform `cc` executables are not claimed (assumption A3 covers one host platform, lithos 13.10) and a mismatch refuses with `R26311 release_image_mismatch`.
- **Engines.** A job that runs an external engine (the ECP5 flow, Renode; galena `sim` needs none, decision GA-55) installs it at the version and hash pinned in `[engines]` (CANON K20). An engine absent or different on a pull-request runner is `M00122 program_missing`, class 2, and the job prints which results it could not compute (decision Q237 (b)); a pinned engine with no `[engines]` line for the runner's platform, or at release with no line at all for a ledger result that names it, is `M00120 engine_missing`, class 1 (a lock line to commit, never a retry). The `host` and `target(..)` backends are part of the install: their engine hash is the toolchain build hash (U-D65), compared with no lock line, and they have no line (10.2, Engines). A `--readonly` job does not run an engine for a committed result that another platform's line holds and its own does not (Readonly compare), so neither code is raised for that result.
- **Pull-request job.** On every change (on the `release` platform for a tree that commits a firmware result, 13.10): `lithos fmt --check`, `lithos check --readonly`, `lithos check` (on a committed tree it writes only `.lithos/run/`, which the test step reads; Scheduling, decisions N14-L64, N14-L78), and `lithos test --readonly --level sim` (one job per further level the project gates on; per-level jobs may run in parallel and gate the check job, decision Q681). None of these builds; a compiler's `build` is run directly in the release job. Producer, measured, authored, adopted, rebound and locked carries, test results and `lithos.lock` are committed with the sources; product-published carries and proofs are computed by every `check` and are not committed, so two pull requests never conflict in them and a hosted merge needs no driver for them. A change that breaks a test computes a failing `TestResult@2` where the committed one passed; the author runs the affected tests locally and commits the failing result, and the job exits by its verdict (decision Q623). A test never passes on retry and there is no quarantine ([lithos 11](../11_testing/README.md)); a verdict that changes on identical inputs is class 3.
- **Release recipe** (one job on the `release` platform, the host whose `[toolchain] build` key is the key of the `[engines]` lines marked `release` (CANON K20; any gated host when no line is marked), one checkout directory used by no other job, one tree, per selector; U-D25, U-D55; decision N14-L105): (0) [toolchain 0.2] with the pinned `[engines]` installed, `lithos reproduce --readonly` over every producer carry the release ledger reads that has no kernel checker; a disagreement (`reproduce` above) ends the job (exit 1; a carry whose `engine_hash` no `[engines]` line holds disagrees by that field, `reproduce` above, so after `lithos update engine:<id>` this step ends the job until each such carry it reads is re-derived), because such a carry is otherwise trusted to its committer (decision N14-L31 narrows Q399 for this step); a carry written on another platform is listed as left out (Readonly compare), is not reproduced by this step and stays trusted to its committer, so a project that wants it reproduced derives it on the `release` platform; under toolchain 0.1 the step does not exist and the release record lists every such carry under `unreproduced`; (0b) `lithos check`, which on a committed tree writes only `.lithos/run/` (outside the tree) and publishes the carries the test and build steps read (Scheduling; decision N14-L64); (1) `lithos test --readonly --keep-going --level <r>` once for each level the release variant's `requires: tests [..]` names, `twin(model)` and `twin(impl)` counted apart (`--level twin`, `--level twin(impl)`, 11.8), except `bench`, and once more with `--backend <b>` for each further backend 10.3, Default backend, gives a test (per-level jobs may run in parallel and archive their streams with the record); (2) the plain product build of the selector (`qz build <variant>`; for a board-only or galena workspace `cup check` or `gln build`); (3) `lithos check --release <variant> --readonly`, which runs no producer (a producer carry is read as committed) and writes its release record; (4) the release build (`qz build --release <variant>`, `gln build --release`), which refuses on any difference (`R26311 release_image_mismatch`). Steps 3 and 4 run back to back with no step between them that writes outside `derived/<product>/<program>/`. For the `<default>` selector drop `<variant>`. With several selectors, either run each selector's steps 2 to 4 in turn with the named form, or run every plain build, then one bare `check --release --readonly`, then every release build, archiving each record right after the release build that read it.
- **Failed plain build.** A nonzero plain build ends the job before the check.
- **No retry on `R26311 release_image_mismatch`.** It ends the job and is never retried: the record and the build saw one tree, so either the toolchain did not reproduce its own bytes (assumption A3), a failed or skipped plain build left an earlier image at the path, or the tree was edited between steps. A person reads both hashes from the message or the JSON object and investigates.
- **Archive** (per selector, on a refused run too; decisions Q679, Q680): `derived/ledger/<selector>.lart`; the `build_report` of the release build (on an `R26311 release_image_mismatch` run, the plain build's); the image and, for galena, the bitstream blob; the `LIR@1` text, the annotation record and `.map` (their hashes are listed in the `build_report`, which the record binds by `build_report`); `lithos.lock`; the output of `lithos show ledger@release=<selector> --pack`, run from a full-history checkout (it reads waiver committers from git); and every `--format json` stream of the job, each named by its verb (the readonly check's stream holds the full refusal list behind a refused `verdict`). A project that must re-judge the release later also archives the three items re-judgement needs: the toolchain install named by `verifier`, the `cc` named in `[toolchain]` where one is, and the ledger store up to `store_head` (U-D24). With them a third party can re-judge the verdict (Inheriting a project, step 3); no archive reproduces it.
- **Dates and expiry.** An expired waiver blocks a release only: in plain `check` `R25904 waiver_expired` is a fixed `report` and the waiver still waives (lithos 4.6, decision N14-L359). The release verdict reads the host UTC date once (or the tag date of a tagged tree under `--readonly`, `--as-of` above), so rerunning one tree after a waiver's `expires:` can turn a pass into a refusal while the image bytes stay the same; the record keeps the date in `as_of`, and an old tree is re-judged with `check --release --readonly --as-of <date>`. A refusal that includes a lapsed `expires:` prints a release summary object per refused selector (Machine output). A scheduled job may run `lithos show --expiring <date>` to surface assumptions that lapse before the next release. A runner whose UTC date is earlier than the date of the newest ledger-store entry the committed ledger-index line names refuses with `M00116 host_date_behind` (a workspace with no `ledger_store` has no such check); re-run after the runner's date catches up.
- **Dirty tree.** `vcs_revision` excludes `derived/` and `.lithos/` from the `dirty` determination, and the build writes no date into a hashed output (decision Q269), so the release recipe's own writes leave the record bound to its revision. A `dirty` mark refuses nothing; a record so marked binds no revision and is evidence for its image hash only (decision Q113).
- **Adapters and network.** No verb reaches the network in v0 (U-D24). Under `--readonly` an adapter gets no egress, unless the verb is also given `--licensed`, which grants exactly the endpoints its `[adapters.<id>]` entry lists; an adapter tool that reaches any other endpoint, or writes outside its scratch directory, is `P00207 adapter_escape`, class 5, and the carry is written `status: failed` in memory. Before the first verb the pull-request job compares the trust sections of `lithos.toml` (`[toolchain]`, `[adapters.*]`, `operators`, `labs`, `stores`, `ledger_store`, `[policy]`) with the protected base branch: equal, the job may pass `--licensed`; different, it runs without it and the diff is a review item (decision Q342). The adapter runner ships with the evidence tier (v0.5); it isolates the tool's network by OS mechanism (a Linux network namespace, a macOS sandbox profile).
- **Review-sensitive paths** (decision Q345). A project's review rules guard: the trust sections of `lithos.toml` listed above; the authoritative sections of `lithos.lock` (`[packages]`, `[engines]`, `[store]`, `[refdes]`); every package directory a `path` dependency names; every policy file. The manifest is the trust boundary.
- **Caches and offline runners** (U-D13, U-D24). lithos keeps no on-disk compiler cache, so a job has none to keep; it restores the toolchain install, the engines and, when it reads traces or sheets, the project's `.lithos/store/` blobs (content-addressed, so a cached copy is safe; a missing one is `M00106 store_ref_missing`). `path` packages outside the checkout are provided by the job. A clean clone plus the pinned toolchain install, the package directories and the store reproduces every `check` byte for byte.
- **Ledger store in CI.** The ledger store is never restored from a snapshot for a job that runs `check --release`: an honest prefix of the live chain satisfies every chain predicate and would turn a `T50303 bench_ledger_stale_index` refusal into a pass, so the job reads the live `file://` path over a read-only mount and gets `M00110 ledger_store_unusable` when it cannot. A reader may mount the store from an NFS or SMB share (the local-or-atomic rule binds writers only, 10.2); a reader on a Windows-served share opens `HEAD`, reads it and closes it at once, so it never blocks a writer's rename (decision Q176). A runner that cannot mount the store (a hosted runner) has no release path: the release steps run on a host that can, and the archive is made there. A pull-request job without the store reads no bench evidence and leaves the obligations that evidence closes out of the readonly compare (Workspace check, decision Q660). The runner mounts the store read-only: CI never appends, and a job that could write `HEAD` could make every other clone refuse with `T50304 bench_ledger_diverged`.
- **Repairs are local.** A release job that fails with `T50303 bench_ledger_stale_index` is repaired by a person running `lithos sync` locally and committing the new ledger-index line; `T50302 bench_ledger_unresolved` and `T50304 bench_ledger_diverged` are repaired by restoring the store entry or the store, then `sync`.
- **Bench half.** The `bench` level is run by a person, never by CI, in this order: the `twin` or `sim` runs pass for the same hash (`T50201 level_order`); `lithos bench plan` writes the procedure; `lithos bench run` or `bench import` records the result and advances the ledger-index line, which the person commits; only then does the release job see the evidence. Any edit that changes a step's `step_key` reopens that step's entries; every other stored reading is re-judged against the current band (11.6; `lithos impact` lists both). In toolchain 0.1 (core tier) bench verbs do not ship: a `requires: tests [bench(..)]` entry is `T50202 level_not_satisfied` with the fix-it naming `lithos bench import`, and a sealed hand-written `bench_result` (`lithos seal`) is admitted only as an input of `lithos identify`, never as ledger evidence.

## Inheriting and handing over a project

**Handing over.** The leaving maintainer passes on: the toolchain installs the release revisions' `[toolchain]` pins name; the install named by each archived release record's `verifier`; access to the project's ledger store; and, in a reviewed edit, a `valid` window on their own operator key from at or before its earliest signed entry to the handover date (`lithos show --keys` lists the entries each key signed).

**Inheriting.** Before the first step: the lock that governs a rebuild is `lithos.lock` at the workspace root (10.2); run `lithos init` once in each clone, scratch clones included (the merge driver is clone-local and a clone without it meets `M00108 lock_conflict_markers` at its first `lithos.lock` merge); every step needs the binaries the `[toolchain]` of the tree it runs in pins (`M00113 newer_release_needed` otherwise). When the pinned builds cannot be had, change `[toolchain]` to an available build in a reviewed edit in a scratch clone and read its results as run under another toolchain (the bump prints each product's tier before and after and the rules added, decision Q668). The workspace's members and products are read from `[workspace] members` and the product tables of the root `lithos.toml`.

| Item | What to know | How to find it |
|---|---|---|
| archived release record | the shipped verdict; a re-run beside it is a re-judgement, never a reproduction | the CI archive |
| waiver | an unsigned source edit whose only record is the version-control committer | `lithos show ledger@release=<selector> --pack` |
| rebound carry | no date and no custody | search `derived/` for `origin: rebound` |
| operator key | a key `key new` wrote is unscoped until a reviewed edit gives it a `valid` window | `lithos show --keys` |
| release record after `lithos sync` | stale in the tree the sync ran in; re-earned by re-running `check --release` | step 5 |

Then five steps, in order:

1. `lithos check --readonly` (what the tree claims now), then, in a scratch clone after `lithos sync`, `lithos check --release --readonly --as-of <today>`, whose refusals list every `todo` body and every grade below what release allows; it writes nothing.
2. `lithos show --expiring <today>` (assumptions lapsed or about to), `lithos derive --relock --stale --dry-run` and `lithos derive --stale --dry-run` (every producer carry whose request has moved, written nowhere), and `lithos reproduce` (evidence tier, toolchain 0.2; re-runs producers and compares: the lock proves the bytes did not change, not that the producer still yields them).
3. Re-judge the shipped release in a scratch checkout of the record's `vcs_revision`, with that revision's pinned binaries, the install named by `verifier` and the ledger store: run `lithos sync`, then `lithos check --release <variant> --readonly --as-of <as_of of the record>`. It prints the verdict that tree earns on that date against the current store and writes no record. Entries appended after the record's `store_head` are read too (v0 reads no store as of an earlier head); the re-run's `store_head` beside the record's shows how far they differ, and that difference is the finding. An entry signed by a key the manifest gained after `<rev>` reads `R00810 signature_invalid` in that checkout and is post-release evidence, not a defect of the release (decision Q464).
4. Review custody, renew what lapses and retire departed keys. Add your key (`lithos key new <you>`) and commit it first. Renew each lapsing item as a reviewed edit: a waiver by editing its source; an adoption by `lithos adopt` under your `--by` (the old `--by` stays in history); a seal by `lithos seal` again with a new `--expires`; a capability row in a package the project owns by a new package version and `lithos update <package>`; a row in a package the project does not own by taking the new upstream with `lithos update` and waiving meanwhile, or by vendoring the package into the workspace (decision Q796). Retire a departed operator's key by giving it a `valid` window ending at the retirement date and starting at or before its earliest signed entry (`show --keys`); a retired key stays as a row, so entries it signed inside its window still verify (decision Q80).
5. Only then edit. `lithos impact --working` lists what an edit reopens. A fix is made on head and released by the Release recipe; a fix to a fielded release on its shipped revision is made on a maintenance branch from that release's tag and released by the same recipe (decisions Q358, Q722). Any firmware fix changes `H_rel`, so every bench step whose `step_key` covers `H_rel` is re-run and signed (11.6); steps keyed on `H_phys` stay fresh and are re-judged before `check --release` passes. Keep archived records outside `derived/ledger/` (a plain check deletes an orphan record). The release record names no product version and no predecessor; release lineage is the git tag and the archive (decision Q359). In v0 a fielded unit is reflashed through a debug probe, and no lithos record states which units were reflashed (decision Q94: per-unit records are later).

Rebuilding an old release past its first expiry needs a source edit at every lapsed site (a renewed `expires:`, a re-adoption, a package bump), since the release build refuses a record whose `expires_first` has passed. A renewed date or a re-adoption leaves the image bytes unchanged; a package bump can change them, and then the release build binds a new `H_img`, which is a new release.

## Views and the gutter

A `.view` is the sidecar of [lithos 3](../03_syntax/README.md): one per source file, beside it, a derived gutter (the per-line columns shown beside the source) that `lithos view` regenerates from the owning compiler's view record, never edited. A `.view` is not a carry: it has no request, no roles and no lock line, and nothing reads it as input (decision Q335). `lithos check` compares each `.view` with its regeneration; a difference is `M00103 view_hand_edited`, fix-it `lithos view`. A view reads; it never feeds a proof, and no view is an authoring form.

**Format** (U-D61). ASCII text, LF line endings. The first line is `lithos-view 1 <source path> sha256:<source text hash>`; every following line is one cell, sorted by line, then column order:

| Field | Form | Meaning |
|---|---|---|
| `path` | `<line>:<column name>` | the source line the cell annotates and the gutter column |
| `value` | quantity, band or count with unit | the cell's value |
| `tag` | `est \| meas \| op` | the provenance tag (below) |
| `row` | K1 claim or row id, or `-` | the claim row the cell belongs to |

Fields are separated by ` | `:

```text
lithos-view 1 firmware/src/ctl.qz sha256:7a03..
41:R | 18us..=23us | est | quartzite:esc.current.response.ctl
41:stack | 312B | est | quartzite:esc.current.stack.ctl
52:J | 2us | meas | quartzite:esc.current.jitter.adc
```

| Language | Gutter columns | Other view kinds | Specified in |
|---|---|---|---|
| quartzite | `R J C D stack flash` per context line | `qz show hw`, `show watchdog`, `show modes` | [quartzite](../../quartzite/README.md) s27 |
| galena | `ff lut levels fan slack kind` | -- | [galena 6.9](../../galena/6_9_build_report_and_ledger.md) (the values of `kind`) |
| cuprite | `v i p margin`, with grade and tag; derived `pcb_intent` rows marked | `power_tree`, `pinout`, `wires`, `path`, `refs`, `sequence` | [cuprite 7.16](../../cuprite/7_16_views.md) |
| hematite | -- | `section`, `envelope`, `heat`, `explode`, `diff`, `flat`, `inspect`, declared with `view ..;` in source | [hematite](../../hematite/README.md) |
| fluorite | `dp v re regime phase share` | `loop`, `curve`, `heat`, `graph`, `walk`, `inspect(demand)` | [fluorite](../../fluorite/README.md) |

Every cell carries one provenance tag (tags, not grades):

- **`est`** comes from the compiler's own estimator (the galena target kit's structural estimator, the quartzite cost model, the fluorite correlations).
- **`meas`** cites the hash of the carry that measured it: an `impl_result` for galena, a bench ledger entry in the committed ledger index keyed by release image hash (overlay none) for quartzite, a `bench_result` serial for cuprite and fluorite. When that hash no longer matches the current source or image, the cell falls back to `est` and says so; it is never silently kept.
- **`op`** is a value at a named operating point or state (`at full`), not over the band: a point, neither stronger nor weaker than `est` or `meas`.

A claim resting on an `est` cell records the tag, and a release policy may demand `meas` for a named row (galena `fmax`, [galena 6.9](../../galena/6_9_build_report_and_ledger.md)). `lithos view inspect` and the fluorite `inspect(demand)` view are the inputs of the uninspectable gates (`H52301 uninspectable`, `F52101 demand_uninspectable`); the view prints only what the compiler's check decided.

## why, vary and diff --with

`lithos why <row>` prints the evidence chain of one claim row or view cell. Forms:

| Form | Language | Prints |
|---|---|---|
| `lithos why <row>` | all | derivation, sources, sensitivities; for a budget margin, which loads sum into it |
| `lithos why p.out_a at 14cycles` | galena | the causal slice behind an observed value: each operand's value at that edge, the write that set it, the model action the cycle realised |
| `lithos why slow sys` | galena | the `impl_result` path report joined to the source map, with the stage or register fix |
| `lithos why dp(p1.out -> p1.in)` | fluorite | the pressure drop along one chain, element by element |
| `lithos why plate.die.t.hi at full`, `lithos why t_die` | fluorite | the bound at a state; `why t_die` names the dominant thermal edge (largest `.sens`) and the state that sets it |

`why` reads the records the compilers returned and the carries the lock pins; it never re-runs a producer. Over an unknown row it is `M00104 word_unknown` with the nearest row names.

`lithos vary <source> <range>` (analysis tier) re-evaluates every dependent row with one source moved over the range (`lithos vary u1.out.i_max 150mA..=300mA`), printing each row's margin at the range ends; it writes nothing and does not edit the source. `lithos diff --with <rev | case | bench_result>` (analysis tier) compares claim rows, grades and view cells against another revision (reading that revision's committed `ledger` carry), a named case or a measured `bench_result` serial. The argument resolves by form: a `serial=<s>` key or a `bench_result` subject is a measured carry, a name registered as a case of the subject is a case, anything else is a revision; an argument that resolves to none is `M00104 word_unknown` with the nearest names (decisions Q550, Q667). hematite's `view diff(a, b)` is the same comparison drawn as a view.

## Identification

`lithos identify <subject>` has one meaning in every product: fit coefficients of a model to measured carries, inside the row's declared valid box, and write the fit as a new carry. It narrows an `estimated` or `model_derived` band inside the old band widened by instrument resolution and the serial hull (CANON K5 E1; [lithos 4.4](../04_regolith/4_4_affine_engine_and_two_bounds.md)); it never widens a band, never moves one outside that enclosure, and never narrows a `measured` interval or a `valid` box (a refuted band is corrected by a `corrects` row, 4.4, never by `identify`); the DAG is kept (the measured carries stay inputs, recorded in the fit's `computed_from`, CANON K36; the fit is downstream of them). A fit outside the row's declared box, or one that would move it, is refused (`R26326 fit_escapes_envelope`, the shared refusal cited from every identify site, decision Q21), and a fit is never evidence for its own claim (`R26304 fit_as_own_evidence`). A fit records `serials` (the distinct bench serials it read); with `serials` below the effective `min_serials` the fit is written with `R26331 fit_serials_short` and retires and narrows nothing (CANON K17). The fit itself is the `feldspar-stats` producer (10.5); `identify` is the verb that names it, so it is never implicit, and `derive --stale` never reruns an identification. The ledger join re-counts a fit's `serials` over the `from[]` entries that are still evidence: an entry whose serial carries an unsuperseded nonconformance, a scrap disposition or a live `assume(evidence_withdrawn, ..)`, or that is `T50208 cal_expired`, is not counted and marks the fit `stale(from_excluded)` (`R26005 carry_stale`); readers see the pre-fit band until `lithos identify` is re-run without it. A fit stays fresh across firmware changes: the image that drove a capture is recorded in the fit's `---request` and does not stale it (a plant term is a board fact); a capture whose stimulus the firmware shapes names those firmware facts in its `step_key` (11.6).

| Subject | Measured input | Output | Tier |
|---|---|---|---|
| a model (`lithos identify <subject> --from <bench_result>.. [--params a,b]`) | `bench_result` serials (in v0 sealed hand-written ones, CI Bench half) | `Fit@1` at `<plant>.fit` (CANON K1; each new fit is the next ledger generation, which read sites pin as `#fit=<n>`) and `model_derived` value carries; a validation set that reuses the fit set is `T50601 validation_overlaps_fit`; a fit run in a dirty workspace is `T50602 fit_workspace_dirty`; a fit whose `from[]` holds any sealed hand-written `bench_result` carries the marker `hand_inputs`, narrows nothing and retires nothing (as a short fit), and is counted in `grades` as `hand_entered` | core [0.1] |
| a galena target kit's depth-to-slack estimator (`lithos identify --estimator <target kit> --from <impl_result>..`) | `impl_result` carries | a `slack_estimator_fit` carry (`SlackEstimatorFit`) at `derived/galena/<family>.slack_estimator_fit.lart` in the first member, in `members` order, whose manifest lists the kit's package; galena reads it in place of the package's stock estimator, so `est` cells move toward `meas`; the kit package is never written; an ordinary derived carry for freshness (its request names the kit package hash and the `impl_result` hashes); when stale (`R26005 carry_stale`) the operator re-runs the identification or deletes the file, and galena falls back to the stock estimator | evidence [0.2] |
| a capability row (`lithos identify --capability acme ream --from <bench_result>..`) | `bench_result` serials recorded against an `inspection_plan` | a refitted `.shop_measured(cpk, n, date)` row with a new `expires:`, written as a `CapabilityProposal@1` carry at `derived/hematite/<shop>/<process>.capability_proposal.lart` (subject `hematite:<shop>.<process>`, `refits` naming the package row id and its pinned hash); the package is never written; the operator copies the row into the shop package, publishes its next version and runs `lithos update <package>` (decision Q394); when `update` moves the package hash the proposal is marked `superseded` (a note), not stale | evidence [0.2] |
| a fluorite correlation or pump band | `bench_result` serials from the commissioning `bench_procedure` | `model_derived` value carries | evidence [0.2] |

`lithos check` validates every `model_derived` carry whose `source` names bench serials: it runs the valid-box check (`R26326 fit_escapes_envelope`) and the fit-versus-validation overlap check (`T50601 validation_overlaps_fit`) over the carry, so a hand-sealed fit is bound by the same refusals as a produced one.

## The artifact store and the ledger store

**Blob store** (CANON K21). Large blobs live in the content-addressed `.lithos/store/<sha256>`: traces, path reports, waveforms, bench sheets, bitstreams. A carry names a blob by the ref `{sha256, bytes, uri}`, never by inlining it; a body up to 64 KiB is inline, a larger one is a blob. Every blob read is re-hashed against the hash that cites it; a mismatch is `M00118 store_hash_mismatch` (class 5), the citing carry is refused and the cell grades nothing. A blob absent from every configured store is `M00106 store_ref_missing`: for a view cell the cell grades `est`; for a ledger-entering trace it is `error` and the claim that reads it is refused. Blobs travel between clones through git LFS or the project's own sync; `test --readonly` writes none (decision Q297). `[store] remote` in `lithos.lock` names the project's shared copy; in v0 the only store kind is `file://`.

**Ledger store** (decision Q15). Bench evidence lives in a separate store named by `ledger_store` in `[workspace]` (10.2), indexed by image hash, `H_phys` and the `step_key` of each step entry (lithos 11.6; the key's slice holds the test-overlay hash for a bring-up step, overlay none for a measured cell); the repository holds only the reference, the ledger-index line of `lithos.lock` `[computed]`. A `meas` cell resolves through it. An entry listed in the committed index and absent from the store is `T50302 bench_ledger_unresolved`: the cell falls back to `est` and every obligation the entry closed reopens as `unproved: missing_evidence`, which takes precedence over `M00106 store_ref_missing`.

**Ledger-store layout.**

| Object | Form | Mutability |
|---|---|---|
| body blob | a signed `bench_result` carry, stored under its sha256 | immutable |
| index entry blob | `{seq, prev, appended_at, body}`, canonical JSON (RFC 8785), stored under its sha256 | immutable |
| `HEAD` | one line `<seq> sha256:<index entry hash>` | the one mutable cell |
| `HEAD.lck` | the writer's claim: `{holder, pid, host, since}` | created exclusively, removed after the swap |

| Index-entry field | Type | Meaning |
|---|---|---|
| `seq` | integer >= 1 | position on the chain |
| `prev` | `sha256:<hash>` | the predecessor index entry's hash; the zero hash for `seq` 1 |
| `appended_at` | RFC 3339 UTC timestamp | the time the appending CLI read once at append; never supplied by the signer |
| `body` | `sha256:<hash>` | the body blob's hash |

```text
{"appended_at":"2026-10-20T14:02:11Z","body":"sha256:4c1d..","prev":"sha256:9f2c..","seq":43}
```

**Append protocol.** Several operators and clones write one store, so appends are specified:

- A `bench_result` body is signed once by the operator key and stored under its hash; the index entry is unsigned (the signature covers the body only), so a retry that re-assigns `seq` and `prev` needs no new signature. Key validity is judged at `appended_at`, except for an imported report signed by a `labs` key, judged at its own signature time. The writer stamps `max(now, prev.appended_at + 1 s)` and prints a note naming both times when that is not `now`; a predecessor `appended_at` more than 24 h after `now` refuses the append (`T50307 bench_ledger_clock_behind`).
- An append is a compare-and-swap on `HEAD`: for a `file://` store the writer creates `HEAD.lck` exclusively, reads `HEAD`, assigns `seq = head.seq + 1` and `prev = head.hash`, writes the body blob and the index-entry blob (idempotent: addressed by hash), writes the new `HEAD` to a temp file, re-reads `HEAD` and, if it differs from the value read at lock time, aborts as a conflict and retries, otherwise renames the temp file over `HEAD` and removes `HEAD.lck`. A store that offers neither this nor a conditional put is refused as a ledger store (`M00110 ledger_store_unusable`). The append is idempotent by body hash: under the claim the writer first walks the chain for an index entry naming the same body and, if one exists, returns its `(seq, hash)` and appends nothing.
- On conflict the writer retries with backoff for up to 30 s, then exits class 2 with `T50305 bench_ledger_append_conflict`; nothing was appended and the run state is kept. A `HEAD.lck` older than 60 s is reported by `T50305 bench_ledger_append_conflict` with its recorded holder, and the fix-it names the operator action: confirm the holder process is gone, then delete `HEAD.lck` (decision Q267). Two concurrent runs both succeed with consecutive sequence numbers. The only supported topology is a single writer host or a local mount; the losing writer of a race deletes only the index entries it wrote in that attempt that are unreachable from `HEAD` (decision Q35).
- `bench run` and `bench import` write their ledger-index line only after the append has committed; the run state records the `(seq, hash)`, and that record is cleared after the line is written (the run state itself stays, lithos 11.6, Resumable); a crash between the two is the ordinary "N newer entries" case, repaired by a rerun or `sync`.
- **Chain predicates** are evaluated over the chain walked from `HEAD` through `prev`; unreachable entries are garbage readers ignore. A chain in which two index entries share a sequence number, an entry's `prev` is not its predecessor's hash, an entry's `appended_at` is not later than its predecessor's, or the entry at the committed sequence number is not the committed head is divergent: `T50304 bench_ledger_diverged`, never auto-merged; a committed sequence number above the store head is `T50302 bench_ledger_unresolved`.
- **`supersedes`.** A `bench_result` carries a `run_id` (chosen at `bench run`). `supersedes` may name only an earlier `--submit`ted partial entry on the chain with the same key (serial, procedure name and the `step_key` list of its steps) and `run_id`, not already superseded; otherwise the append is refused with `T50306 bench_supersedes_invalid`, and readers re-check the link and report an invalid one the same way. Two unsuperseded entries for one key are both evidence: a failing entry is never hidden by a later passing one (a retest is a new entry with `retest(reason)`, and a third retest of one (serial, step, `step_key`) is `T50211 retest_limit`).
- Production end-of-line entries share the design ledger and are custody-checked against the design workspace's keys (decision Q120). An independent time anchor and remote store kinds are later (decisions Q88, Q103).

## Formatting and file extensions

`lithos fmt` is the single canonical writer ([lithos 3](../03_syntax/README.md)). One extension per language, plus fixed extensions for non-source files:

| Extension or file | Content | Owner |
|---|---|---|
| `.qz` | quartzite source | `qz` |
| `.gln` | galena source | `gln` |
| `.cup` | cuprite source | `cup` |
| `.hem` | hematite source | `hem` |
| `.flu` | fluorite source | `flu` |
| `.cal` | reserved for calcite (10.6) | none |
| `.qzf` / `.cupp` / `.hemp` | part facet: firmware / electrical / mechanical | parsed only by its owner |
| `.qzp` | quartzite fact file that is not a part facet: architecture, IP block, bootloader (quartzite 16.1); same declaration grammar as `.qzf` | `qz` |
| `.scn` | `world`, `bind`, `suite` and `cosim` files (`test` items live in source files) | `lithos-sim` |
| `.view` | gutter sidecar beside each source file, derived, never edited | written by `lithos view` |
| `.lart` | carry file under `derived/<product>/<path>.<name>.lart` | `lithos-io`, regolith format |
| `lithos.toml` | workspace manifest at the root (`[workspace]`); package manifest in a package directory (`[package]`) | magnetite (10.2) |
| `lithos.lock` | the one lock at the workspace root for every language | `lithos-io` (Lock and lifecycle) |
| `lithos.lock.lck` | the writer's advisory lock file, gitignored | `lithos-io` |
| `*.lithos.dep` | depfile written by `--depfile`, gitignored | the product build |

There is no per-language manifest (`qz.toml`, `cup.toml`) and no `magnetite.toml`. Every generated output lives under one `derived/` tree, except the `.view` sidecars, which sit beside their sources.

## CLI and producer diagnostic codes

The registry assigns `M` to the CLI and magnetite and `P` to producers and adapters. Refusals that belong to a kernel check keep their `R` code (`R26004 carry_hand_edited`, `R26005 carry_stale`, `R26205 carry_cycle`, `R26301 export_unproved` to `R26303 proof_without_export`, `R26309 proof_proposition_mismatch`, `R26310 proof_stale`, `R26311 release_image_mismatch`, `R26341 ledger_not_released`; all in the regolith registry, [lithos 4](../04_regolith/README.md)). The codes below are the ones only the tools raise. None is waivable. Class is the exit class.

| Code | Class | Raised when | Fix-it |
|---|---|---|---|
| `M00101 lock_mismatch` | 1 | an authoritative line of `lithos.lock` differs from the resolved package, engine or locked carry (a locked carry absent from `derived/` included), or was edited by hand, or a `[dependencies]` entry has no `[packages]` line (reason `unpinned`), or the `[engines]` lines of one id carry the word `release` more than once, or the marked lines name two platform keys (reason `release_mark`); never an update | `lithos update <package>`, `lithos update engine:<id> [--release]`, `lithos derive --relock <subject>`, or restore the pinned version (an absent locked carry: from version control) |
| `M00102 subject_unnamed` | 1 | `lock`, `unlock`, `update`, `rebind` or `--relock` with no subject, any verb given a wildcard as a subject, or `update engine:<id>` with an id that is not a pinned engine id (10.2, Engines) | name each subject; for an engine, one of the pinned ids |
| `M00103 view_hand_edited` | 1 | a `.view` that differs from its regeneration | `lithos view` |
| `M00104 word_unknown` | 1 | `why`, `explain`, `diff`, `diff --with`, `show`, `vary` or `reproduce` names nothing that exists; `build` names a variant no program declares; `key new` names an operator already present; `--release` names a variant not declared by every quartzite program with a release ledger, or by none; an unknown `lithos.toml` key; an argument outside a binary's grammar (an unknown verb or flag, a flag without its value, no verb; `span: null`; decision N14-L421) | prints the nearest names (`key new`: choose another name) |
| `M00105 rebind_not_satisfies` | 1 | `rebind` on a `solves` or `describes` carry (other than a `stale(hardware)` `Fit@1`, 4.4) | `lithos derive <subject>`, or `lithos derive --relock <subject>` for a locked one |
| `M00106 store_ref_missing` | 2 | a carry or view cites a blob absent from every configured store | restore the blob (LFS pull or project sync), or re-run the step that wrote it |
| `M00107 lock_not_derived` | 1 | `lock` on an authored, adopted or measured subject, or `derive --relock` on an unlocked one | none: only derived, rebound and product-published carries are locked, and `derive --relock` re-pins only a locked one |
| `M00108 lock_conflict_markers` | 5 | `lithos.lock` contains merge conflict markers | resolve the authoritative lines by hand, re-run `lithos init` if the clone skipped it, then `lithos sync` |
| `M00109 lock_busy` | 2 | a `lithos.lock` writer could not take `lithos.lock.lck` within 30 s | wait for or stop the other `lithos` process, then re-run |
| `M00110 ledger_store_unusable` | 2 where it refuses | the ledger store is unreachable, offers neither compare-and-swap nor conditional put, or is not configured for a bench verb: a note in plain `check`; a refusal under `check --release`, from `sync`, and from `bench run` and `bench import` (before any write, or after the append with the entry kept and the `(seq, hash)` in the run state) | mount or fix the store, or name one in `ledger_store`, then re-run |
| `M00111 adopt_custody_incomplete` | 1 | `adopt` or `seal` with no `--expires`, no `--by` or an empty `--because`; a bench verb with no usable `--by` key | add `--by <operator> --because ".." --expires <date>` |
| `M00112 key_in_workspace` | 5 | a private key file anywhere under the workspace root | a committed private key has leaked: follow 10.2, A leaked key, then delete the file; a key never committed is moved into the config directory |
| `M00113 newer_release_needed` | 5 | a binary whose version or build differs from the `[toolchain]` pin, a C compiler whose version or hash differs from an optional `cc` pin (read only by the quartzite 41.10a header check; decision N14-L399), or a product tier table that differs from the tier the toolchain carries | the message names the tool and prints both versions and hashes; put the pinned binary first on `PATH`, or change `[toolchain]` in a reviewed edit |
| `M00114 board_not_written` | 2 | `qz flash` found no debug probe, had its write refused at `<address>`, or read back a mismatch at `<address>`; nothing is recorded | as First errors |
| `M00115 carry_would_change` | 4 | under `--readonly`, except in `lithos reproduce`, a committed carry or pinned lock line would differ (by body), or an unlocked result carry is absent under `check --release --readonly` (reason `absent`) | the named local command: `lithos test <subject>` for a test result, `qz build <variant>` for an absent `build_report`, `lithos derive <subject>` or `lithos derive --relock <subject>` for a producer carry; then commit |
| `M00116 host_date_behind` | 2 | the host UTC date is earlier than the `appended_at` date of the newest ledger-store entry the committed ledger-index line names (exempt under `--readonly --as-of`) | fix the host clock, or run on a host whose clock is right |
| `M00117 package_unknown` | 1 | a `[dependencies]` version the installed toolchain does not carry and no `path` names | install the toolchain release that carries it, or name the package directory with `path` |
| `M00118 store_hash_mismatch` | 5 | a blob read from `.lithos/store/` or the ledger store hashes to other than the hash that cites it, or is not the length the ref's `bytes` states | restore the blob from a trusted copy; a `uri` is a hint, never an identity |
| `M00119 as_of_without_readonly` | 1 | `--as-of` given to a run that writes | add `--readonly`, or drop `--as-of` |
| `M00120 engine_missing` | 1 | the lock lacks a line of a pinned engine id (10.2, Engines; never the `host` or `target(..)` backend, which has none): a verb must run an engine whose id has no `[engines]` line for the host platform, or a release names a ledger result whose engine id has no `[engines]` line on any platform (CANON K20); the message begins "no `[engines]` line for `<id>`" | `lithos update engine:<id>` on the platform that runs the engine and on a host of the release-job build key (there with `--release` while no line of the lock is marked, CANON K20), commit the lock, re-run |
| `M00121 not_a_clone` | 1 | `lithos init` outside a git clone | run it in the clone, or add the printed lines by hand |
| `M00122 program_missing` | 2 | the host lacks the executable: an engine a verb must run is not installed at the version and hash its `[engines]` line for the host platform pins, or `update engine:<id>` finds no executable for the id on `PATH` | install the pinned engine, then re-run |
| `M00123 selector_ambiguous` | 1 | a release selector that two quartzite programs resolve to | give each program's release variant its own name |
| `M00124 not_formatted` | 1 | `lithos fmt --check` found a file `fmt` would change | run `lithos fmt` and commit |
| `M00125 project_invalid` | 1 | a required key of `lithos.toml` (10.2: `edition`, `[workspace] members`, `[toolchain] lithos` and `build`, a `[package]` key of a written package or member table), or a `members` entry is a glob, names no directory, is `.` beside other entries, or infers a name that is not a package name (10.2 Members); or no `lithos.toml` with a `[workspace]` table is found in or above the working directory, or in the `--workspace` directory (`span: null`; decision N14-L424) | prints the missing key and the line to add; with no workspace found: run inside it, or name it with `--workspace <dir>` |
| `M00126 run_cache_absent_or_old` | 1 | a verb that reads the run cache (`<prod> build`, `lithos test`, `why`, `view`, `lock`, `identify`, `vary`, `diff --with`) finds no `.lithos/run/`, or one whose recorded `sources` hash or committed-carry list differs from the tree (Scheduling; decisions N14-L64, N14-L78); never raised by a toolchain that ships no `lithos check` (Per-compiler surface, decision N14-L418) | run `lithos check`, then the verb again |
| `M00127 no_way_to_write` | 1 | `qz flash` on a board whose `board_netlist.boot` `debug` field is `.isp`, `.updi` or `none(because: ..)`: v0 drives only `.swd` and `.jtag`; nothing is written and no probe is opened | program the image file with the part maker's programmer over the named port |
| `M00128 policy_exceeds_workspace` | 1 | a file-level `policy { }` key loosened past its `[policy]` ceiling in the root `lithos.toml` (10.2, Policy homes and precedence; decision N14-L356) | prints the key, the source value, the ceiling and the `[policy]` line to edit; tighten the source value, or raise the ceiling in one reviewed edit of the root manifest |
| `M00129 open_row_denied` | 1 | `--deny-unchecked` on `cup check`, `qz check` or `qz build` and the run reports an item unchecked (decision N14-L502) | prints the subject and each unchecked item; writes nothing; drop the flag to accept the report, or close the item |
| `P00101 producer_input_unsupported` | 1 | a producer's request lies outside its declared envelope (10.5) | route to a producer that supports it, or narrow the request |
| `P00201 adapter_hash_mismatch` | 5 | an adapter's tool, parser or `data` file does not match its `[adapters.<id>]` pin; nothing runs | review the new binary and re-pin, or restore the pinned one |
| `P00202 adapter_output_unparsed` | 1 | the adapter parser did not yield canonical carry text the carry parser accepts; the carry is written `status: failed`; the raw output is kept as a blob, never read as a carry | fix the parser |
| `P00203 adapter_field_unmapped` | 1 | a tool output field is absent from the adapter's `fields` and `ignore` lists, a mapped record is missing, or a required validity record is missing; refused, never dropped or defaulted | add the field to `fields` or `ignore`, or name the record the tool must emit |
| `P00204 adapter_posture_exceeded` | 1 | an adapter declares `max_posture` above `attested(tool, version)`, `model_derived` with no `checker`, or `carry = "bench_result"` without `kind = "lab_report"` | lower `max_posture`, name a regolith checker, or declare the adapter a lab report |
| `P00205 adapter_undeclared` | 1 | `derived adapter.<id>(..)` names no `[adapters.<id>]` table | declare the adapter (10.2) |
| `P00206 adapter_tool_unlisted` | 1 | `check --release` meets an `attested` carry from a tool not in `policy { admit_attested: [..] }` (empty by default) | list the tool after review, or replace the evidence |
| `P00207 adapter_escape` | 5 | an adapter tool wrote outside its scratch directory or reached an endpoint it may not; the carry is written `status: failed` | a licence server granted in `[adapters.<id>]`: re-run with `--licensed`; an output path outside scratch: fix the `request` mapping; anything else may mean a compromised tool: review the binary against its pin before re-running |
