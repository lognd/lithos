# Slice 3 plan: `qz check` and `qz build` on the Blinky workspace, with diagnostics a new user can follow
Status: current

Up: [agent brief](agent_brief.md), [test plan v0](test_plan_v0.md) (this note takes the `qz` half of its step B0 and
the binary half of B2), [slice 2 plan](slice2_plan.md). Ticket ~J57QARQ. Plan only: no code, no corpus file, no
fixture and no spec row was written, and nothing below was run except `grimble check` on this ticket's model edits.

Naming: the test plan's "slice 3" is `sim` (C1), which waits for owner question T8. This note is the third slice
built, not that step; C1 keeps its place in the test plan and is untouched.

## 0. Choice

Chosen: the `qz` command line. Slices 1 and 2 end in library functions that only tests call (`qz/src/main.rs` exits 3
on every invocation), so nothing built so far can be run by a person, and every first error a Blinky author meets
(lithos 10.1, First errors) is unreachable; the binary is also what every later step is observed through.
It needs no hardware and no open owner answer: T1 to T8 of [open_questions.md](open_questions.md) concern the speed
gate, downloads, flash, AVR, emitted C, cross-host bytes and `sim`, and section 6 below holds only holes a spec
package decides under the standing delegation, as O1 to O8 of slice 2 were.

Not chosen, and why:

| Candidate | Why later |
|---|---|
| `mul`, `div`, integer widths, register-allocating backend | the acceptance number of a better backend is owner question T1 (cycle ratio against gcc `-O2`); without it the work has no exit. Widths and `mul`/`div` come with the second program that needs them |
| `stack_guard`, `unbound_vector_trap`, `monitor_cover` | each is observed only through exception entry, which `quartzite-emu` does not model (29.5.1 LI5), so a row could assert the emitted accesses and no behaviour; worth more after the command line prints the unchecked list to the person it concerns (row 114 below) |
| a second program or a BoardRepo board | widens the subset while the first program still cannot be built by hand; its first errors would be unreadable for the same reason |

## 1. What was read

Read in full: the repo instructions, agent_brief.md, slice2_plan.md, test_plan_v0.md, open_questions.md; `qz/src/{main,lib}.rs`;
`regolith-diag/src/render.rs` (the text and JSON forms); `examples/blinky/**`; `e2e/blinky/source.toml`;
`design/toolchain.grmb`, `design/usecases/quartzite.grmb` (to line 180), the `c_t17`, `c_t18`, `c_t19`, `c_t21`,
`r_exit_classes`, `r_source_build` rows of `design/requirements.grmb`.
Read in part: lithos 10.1 (Conventions, Publish, Scheduling, Exit codes and machine output, The records protocol,
First errors, Per-compiler surface), 10.2 (manifest schema, `[package]`, Data packages), 14.4 (IC-IO, IC-MAGNETITE),
14.2 (the `quartzite` group record), `qz/src/source.rs` (to line 80), CODES.md rows of the codes cited.
Not read: 10.2 Toolchain, Keys and lock sections; lithos 13 (the eight compiler inputs); quartzite 27 (build report);
lithos 1.7 (starter files); `lithos-conformance` beyond its `Invoker`; `lithos-protocol` beyond its type names.
Every claim about an unread section is marked "not verified" where it is made.

## 2. Target and exit

A person in a copy of `examples/blinky` runs `qz check`, then `qz build`, and gets
`derived/quartzite/blinky/<stem>.elf` with the bytes row 49 proves, the `LIR@1` text and the annotation beside it,
and on stderr the list of checks this toolchain did not run. When they make one of the mistakes of section 3.3, they
get exactly one diagnostic with a registered code, a `file:line:col` inside their tree and a fix line, and the change
that line names makes the next run exit 0.

Exit: rows 101 to 139 of section 7 and rows 41, 45, 51 of the test plan green; the image `qz build` writes equals the
image of `build_program` on `e2e/blinky`, on two runs; WP-R's reader (section 8) finishes the walk without help.

Outside the exit: `lithos` (any verb), `cup`, the run cache, `lithos.lock`, the toolchain pin, `--release`,
`--depfile`, `--format records`, `flash`, `test`, `pin`, `show`, `explain`, `profile`, `accept`, the `.bin`, `.hex`
and `.map` writers (row 68, slice 4), the `build_report` carry (an entry of the unchecked list), proofs, views, a
second program, a second board. No diagnostic conformance case under `conformance/` goes green here: the runner
drives `lithos`, which does not exist. The image is still not claimed to run on a board (slice 2 plan, section 1).

## 3. Subset

### 3.1 Command line

| Form | Does |
|---|---|
| `qz check [--format text\|json] [--workspace <dir>]` | stages 0 to 3 on the one program; prints diagnostics and the summary; writes no file |
| `qz build [<variant>] [--format text\|json] [--workspace <dir>]` | stages 0 to 9; writes the artifacts of 3.4 only when every stage passed |
| `qz --version` | the form of 10.1 Global flags (hole H10) |

Refused by name, as a tool defect of exit class 3 (`Unsupported(<name>)`, rule 1 of slice 2 section 4): `--release`,
`--depfile`, `--format records`, `--member`, `--carries`, `--as-of`, `--inject-defect`, and the verbs `flash`,
`test`, `pin`, `show`, `explain`, `profile`, `accept`, `bind`. An argument outside the 10.1 grammar is hole H6.

### 3.2 Workspace

| Input | Accepted | Else |
|---|---|---|
| root | the nearest ancestor of the working directory (or `--workspace`) whose `lithos.toml` holds `[workspace]` | hole H9 |
| root `lithos.toml` | `edition`, `[workspace] members`, `[toolchain] lithos` and `build`, `[dependencies]` path entries, `[quartzite] version` | a missing required key: `M00125 manifest_incomplete`; an unknown key: `M00104 argument_unresolved` with the nearest names; a key of the 10.2 grammar this slice does not read (`stores`, `ledger_store`, `operators`, `labs`, `cc`, a std dependency, another product table): `Unsupported(<key>)` |
| member `lithos.toml` | `[package] name`, `version`, `products` | `M00125 manifest_incomplete` |
| program | the one member whose `products` holds `quartzite`; its sources by N14-L329 | two such members, or two source files after hole H5: `Unsupported` |
| variant | none declared, none named | a named variant: `M00104 argument_unresolved` (CODES.md: "`build` names a variant no program declares") |
| board carry | one `use cuprite:<board>@<rev>.board_netlist`; where its file is found is hole H1 | per H1 |
| fact files | the `.qzp` and `.qzf` of the `[dependencies]` path packages; which, and in what order, is hole H2 | `M00117 package_version_unresolved` for an absent path |

Not checked and named as such (3.5): the `[toolchain]` pin, package hashes, the lock, run-cache freshness.

### 3.3 The first errors of this slice

One row per mistake a copied Blinky can hold that stages 0 to 3 and the manifest reader can judge. "Raised today"
is by grep of the crate sources, not by a run.

| # | Edit to the example | Code | Raised today | Change that clears it |
|---|---|---|---|---|
| E1 | delete `edition` from the root manifest | `M00125 manifest_incomplete` | no (`magnetite` is a stub) | add the line the message prints |
| E2 | delete `blinky/lithos.toml` | `M00125 manifest_incomplete` | no | restore it |
| E3 | misspell `members` as `member` | `M00104 argument_unresolved` | no | the nearest name |
| E4 | point a `[dependencies]` path at no directory | `M00117 package_version_unresolved` | no | fix the path |
| E5 | `qz build fast` | `M00104 argument_unresolved` | no | drop the variant |
| E6 | a lone CR in `blinky.qz` | `R10101 lexical_invalid` | yes (`regolith-syntax`) | delete the byte |
| E7 | drop the `;` after `led.set(on)` | `R10201 syntax_unexpected` | yes | add it before the named token |
| E8 | `tick: board.tim6 at 1kHz periodic` | `R10214 spelling_retired` | yes (front) | the fix-it text |
| E9 | `run blink(board.lde)` | `R20201 name_unresolved` | yes (front, row 84) | fix the spelling |
| E10 | delete the `idle:` entry | hole H3 (`Q34401 runtime_entry_missing` today, row 88; First errors prints `Q10003 runtime_key_missing`) | yes | add the key |
| E11 | write `board.led.set(on)` in the task body | `Q34018 context_resource_not_parameter` | yes (mid, row 87) | add a parameter and pass it on the run line |
| E12 | delete `leaf blink;` | `Q37210 unsupervised_context` | no | add `leaf blink;` |
| E13 | change one byte of the board carry | the `R008xx` or `R26004 carry_hand_edited` code `regolith-carry` gives (row 81) | yes | per H1 |
| E14 | remove the board carry | per H1 | no | per H1 |
| E15 | `if on { led.set(on); }` in the task body | none: `Unsupported(stmt_if)`, exit 3 | yes, without a position (finding F5) | none; the message says the form is not built yet and is not the user's error |

Rules for every row, each a test: (D1) the code never prints bare, the span's file is workspace-relative with `/`
separators and lies in the edited file, the line is the edited line, and a fix line is printed when the registry row
has a fix-it; (D2) the run raises that one diagnostic and no second (no cascade); (D3) applying the "change" column
gives exit 0; (D4) text and JSON report the same set; (D5) exit is 1 for E1 to E14 and 3 for E15.

### 3.4 What `build` writes

Under `derived/quartzite/blinky/`, through `lithos_io::Writer::write_artifact` and by no other call: the ELF image,
the `LIR@1` text of every unit in unit order, the annotation record as canonical JSON. File names and the stem of a
program without variants are hole H7. Nothing is written unless every stage passed (10.1: "a failed build writes
nothing"); an earlier image at the path is then left whole. `check` writes nothing.

### 3.5 What is said and not checked

On every `build` that writes an image, stderr ends with one block: `not a release input: <n> checks not run`, then
the names: the twenty of `quartzite_mid::UNCHECKED_SLICE_2` less any a package of this slice implements, plus the
command line's own: `toolchain_pin` (`M00113 toolchain_mismatch`), `package_hash` (`M00101 lock_mismatch`), `lock`, `run_cache_fresh`
(`M00126 run_cache_absent_or_old`),
`build_report`, `image_bin`. The machine form of the list is hole H8; until it is decided the list goes to stderr
only, where 10.1 puts logs, and no JSON object changes.

## 4. Findings on the inputs as they stand

| # | Finding | Evidence | Disposition |
|---|---|---|---|
| F1 | `examples/blinky` is not a workspace: no root `lithos.toml`; both member manifests hold `[package] name` only | `find examples/blinky -name lithos.toml` | WP-X |
| F2 | The example holds no fact package and no board carry; `e2e/blinky/source.toml` names both under `conformance/quartzite/_fixtures/` by repository path | the file | WP-X copies; row 137 pins the copies to the fixtures byte for byte |
| F3 | `blinky/tests/blink_toggles.qz` lies under the member, so by N14-L329 it is a source of the program; `build_program` refuses a second source | DECISIONS.md N14-L329; `qz/src/source.rs` head comment | hole H5 |
| F4 | 10.1 has `qz build` read published carries from `.lithos/run/`, written by `lithos check` from `cup check`; neither exists, and the fix-it of `M00126 run_cache_absent_or_old` ("run `lithos check`") cannot be followed | 10.1 Publish, Scheduling; `crates/cuprite/*` and `lithos-cli` are stubs | hole H1 |
| F5 | `FrontDefect::Unsupported(String)` and `MidDefect::Unsupported(String)` carry no position, so exit 3 cannot say which line holds the form | `quartzite-front/src/types.rs`, `items/mod.rs:151` | IC-QZ bump in WP-S: the two variants gain `at: Option<Span>` |
| F6 | `read_manifest(bytes)` of IC-MAGNETITE takes no path, and N14-L332 wants a span on the offending key; there is no function for a member manifest | lithos 14.4 IC-MAGNETITE | hole H4 |
| F7 | Two codes exist for a missing `runtime` key: `Q10003 runtime_key_missing` (stage 1, First errors) and `Q34401 runtime_entry_missing` (stage 3, raised by `quartzite-mid`) | CODES.md lines 128, 535 | hole H3 |
| F8 | `Q37210 unsupervised_context` is a First errors row and no crate raises it | grep of `crates/quartzite` | WP-G |
| F9 | `magnetite` and `lithos-io` are four-line stubs; `qz` may link both and `lithos-protocol` | sources; 14.2 group record `quartzite : regolith-* lithos-protocol lithos-io magnetite` | WP-MAG, WP-IO |
| F10 | The closed summary object of 10.1 has no field for the unchecked list, and a `note` needs a registered code | 10.1 Machine output | hole H8 |

## 5. Pipeline and interfaces

| Step | Crate, module | Content | State today |
|---|---|---|---|
| arguments | `qz` `cli` | `parse_args`; pure | absent |
| manifests | `magnetite` | `read_manifest`, the member manifest reader; opens no file | stub |
| load | `qz` `workspace` | finds the root, reads the manifests, the member sources, the package files and the carry; the only module of `qz` that reads a file; writes none | absent |
| select | `qz` `select` | the program, its sources, carry and ordered fact list as a `ProgramInput`; pure | absent |
| stages 0 to 3 | `qz` `source` | `check_program_graph`: `build_program` cut after `context_graph` | `build_program` exists |
| stages 0 to 9 | `qz` `source` | `build_program`, unchanged | exists |
| report | `qz` `report` | diagnostics as text or JSON, the summary object, the unchecked block, the exit class; pure | absent |
| write | `lithos-io` | `Writer::write_artifact`: temp and rename, under `derived/` only | stub |
| binary | `qz` `main` | orders the above; a panic is caught and exits 3 | exits 3 always |

Proposal, to be frozen by WP-S as an IC block in lithos 14.4 (an addition to IC-QZ; IC-IO and IC-MAGNETITE keep the
signatures they have except where H4 says). Where the frozen block and this note differ, the block wins.

```rust
// magnetite: IC-MAGNETITE, the two readers only. Opens no file.
pub fn read_manifest(bytes: &[u8]) -> Result<Manifest, Vec<Diagnostic>>;      // as frozen; spans per H4
pub fn read_package(bytes: &[u8]) -> Result<Package, Vec<Diagnostic>>;        // new (H4): a member or package `lithos.toml`
pub struct Manifest { pub edition: String, pub members: Vec<String>, pub toolchain: Toolchain,
                      pub dependencies: Vec<Dependency>, pub products: Vec<ProductTable>,
                      pub unread: Vec<(String, Span)> }                       // 10.2 keys parsed and not modelled yet, in file order
pub struct Dependency { pub name: String, pub version: String, pub path: Option<String>, pub span: Span }
pub struct Package { pub name: String, pub version: String, pub products: Vec<String>, pub files: Vec<String> }

// lithos-io: IC-IO, one method. The only write in the slice.
impl Writer { pub fn new(root: &Path) -> Writer;
              pub fn write_artifact(&self, rel: &Path, bytes: &[u8]) -> Result<BlobRef, IoError>; }

// quartzite-front, quartzite-mid: IC-QZ bump (F5)
pub enum FrontDefect { Unsupported { form: String, at: Option<Span> }, Internal(String) }
pub enum MidDefect   { Unsupported { form: String, at: Option<Span> }, Internal(String) }

// qz (lib)
pub enum Verb { Check, Build { variant: Option<String> }, Version }
pub enum Format { Text, Json }
pub struct Args { pub verb: Verb, pub format: Format, pub workspace: Option<String> }
pub enum ArgFailure { User(Vec<Diagnostic>), Unsupported(String) }
pub fn parse_args(argv: &[String]) -> Result<Args, ArgFailure>;              // cli; pure

pub struct Loaded { /* private: root, manifest, members, every file read, keyed by workspace-relative path with `/` */ }
pub enum LoadFailure { User(Vec<Diagnostic>), Unsupported(String), Io(String) }
pub fn find_root(start: &Path) -> Result<PathBuf, LoadFailure>;              // workspace; reads
pub fn load(root: &Path) -> Result<Loaded, LoadFailure>;                     // workspace; reads, never writes
pub struct Selected<'a> { pub program: Symbol, pub stem: String, pub input: ProgramInput<'a> }   // owns the Vecs the input borrows
pub fn select<'a>(l: &'a Loaded, variant: Option<&str>) -> Result<Selected<'a>, LoadFailure>;    // select; pure

pub struct Graphed { pub ledger_line: String, pub taken: Vec<(Symbol, u64, u64)>, pub unchecked: Vec<&'static str> }
pub fn check_program_graph(input: &ProgramInput<'_>) -> Result<Graphed, ProgramFailure>;         // source; stages 0 to 3

pub enum Defect { Unsupported { form: String, at: Option<Span> }, Internal(String) }             // every class 3 cause, one shape
pub struct Outcome { pub verb: &'static str, pub selector: Option<String>, pub diagnostics: Vec<Diagnostic>,
                     pub defect: Option<Defect>, pub written: Vec<(String, u64, String)>,        // path, bytes, sha256
                     pub ledger_line: Option<String>, pub unchecked: Vec<&'static str> }
pub struct Rendered { pub stdout: Vec<u8>, pub stderr: Vec<u8>, pub exit: ExitClass }
pub fn render(o: &Outcome, f: Format, r: &Registry) -> Rendered;             // report; pure
pub fn artifacts(b: &Built, program: &Symbol, stem: &str) -> Vec<(String, Vec<u8>)>;             // report; rel path, bytes; H7
pub fn run(argv: &[String], cwd: &Path) -> Rendered;                          // everything but the process exit; the binary prints and exits
```

Invariants: `parse_args`, `select`, `check_program_graph`, `build_program`, `render`, `artifacts` are pure in their
arguments; `workspace` reads and never writes; `lithos-io` is the only write and `tools/write_lint.py` keeps no
exception; no output byte on stdout holds an absolute path, a `\`, a host name or a time; `diagnostics` keep the
order the stages raised them; a `User` failure holds registered codes only; `run` never panics outward
(`catch_unwind`, exit 3). New crate edges: `qz` to `magnetite`, `lithos-io`, `lithos-protocol`, `regolith-hash`;
`magnetite` to `regolith-diag`; `lithos-io` to `regolith-hash`. Not verified against `tools/layer_lint.py`: WP-S
runs it before it lands.

Refuse, never skip, and name what was not checked (the two rules of slice 2 section 4) hold in every new module.

## 6. Spec holes

None is an owner question of open_questions.md section 1. Each is decided by WP0 with a numbered row, or reported
back as an owner question if WP0 finds it cannot be decided under delegation; a package that needs an undecided hole
does not start. "Proposed" is this plan's suggestion, not a decision.
Decided by WP0 (ticket ~HTW1NZ4, rows N14-Q263, N14-Q264, N14-L418 to N14-L427): [findings](../spec_review/HTW1NZ4/ROWS.md),
whose section 2 holds each decision and where it differs from "Proposed", and section 3 what each asks of a package.

| # | Hole | Proposed | Blocks |
|---|---|---|---|
| H1 | where `qz build` and `qz check` find the board carry while no `lithos check` and no `cup` exist, and what a missing or stale one raises (F4) | read `derived/cuprite/<board>@<rev>/board_netlist.lart` when the workspace commits it (10.1 Publish admits a locked product carry there), else `.lithos/run/`; with neither, `M00126 run_cache_absent_or_old`; the example commits the sealed fixture carry; the lock line and freshness are names of 3.5 | WP-X, WP-W, E13, E14 |
| H2 | which package holds the architecture and IP-block fact files, how a program's fact list is found from `[dependencies]` and the board's part identity, and its order (`source.toml` states an order by hand: architecture file, its blocks, the part file, one block file per peripheral row) | the order of `source.toml` as the rule; one package for the architecture and blocks, `lib.st` for the part | WP-X, WP-W, row 119 |
| H3 | one code for a missing `runtime` key: `Q10003 runtime_key_missing` at stage 1 or `Q34401 runtime_entry_missing` at stage 3 (F7) | WP0 reads 20.0, 20.4 and both registry rows; row 88 and E10 follow | WP-G, E10 |
| H4 | IC-MAGNETITE: spans of manifest findings without a path, and a reader for a member manifest (F6) | the caller stamps `span.file`; add `read_package` | WP-S, WP-MAG |
| H5 | whether `tests/*.qz` of a member is in the source set `build` compiles (F3) | not verified; lithos 11 may already say it | WP-W |
| H6 | the code and exit class of a command line outside the 10.1 grammar (an unknown verb or flag) | `M00104 argument_unresolved`, class 1, `span: null` | WP-A, row 108 |
| H7 | file names under `derived/quartzite/<program>/`: the stem of a program with no variant, and the names of the `LIR@1` text and the annotation (10.1 prints `<variant>.bin`, `.elf`, `.map` only) | WP0 | WP-A (`artifacts`), row 127 |
| H8 | the machine form of the unchecked list (F10) | stderr only until a row adds a field or a code | row 114 |
| H9 | no `lithos.toml` with `[workspace]` above the working directory: code and span | `M00125 manifest_incomplete`, `span: null` | WP-W, row 116 |
| H10 | `qz --version` from a build that is not an install: the `build=sha256:<hash>` value | `build=none`, and `toolchain_pin` stays a name of 3.5 | row 136 |
| H11 | how a tool defect is printed: it has no code, and a code never prints bare (CANON K13); whether the JSON stream holds an object for it besides the summary with `exit: 3` | text on stderr `qz: tool defect: unsupported <form>` with the `-->` line; JSON: the summary only | WP-A, rows 113, 132 |
| H12 | the exit class of a failed file read or write (permission, full disk); no M row names it | class 2, stderr only | WP-A, row 105 |

## 7. Test rows, red before green

Numbers continue slice 2 (100). State of every row: `new` except 41, 45, 51, which the test plan already holds.
A row's test is written and seen failing before its code. Tests of the binary run `env!("CARGO_BIN_EXE_qz")` on a
scratch copy of `examples/blinky` made by the test; an edit of 3.3 is a string replacement the test applies, so no
file under `conformance/` is written by this slice.

### A. `magnetite`, `lithos-io`

| # | Selector | Asserts |
|---|---|---|
| 41 | `crates/lithos/magnetite/tests/manifest.rs::unknown_key_is_m00104` | E3; nearest names printed |
| 101 | `crates/lithos/magnetite/tests/manifest.rs::a_missing_required_key_is_m00125_naming_the_line_to_add` | E1 |
| 102 | `crates/lithos/magnetite/tests/manifest.rs::the_blinky_manifests_read_to_their_values` | field by field |
| 103 | `crates/lithos/magnetite/tests/manifest.rs::a_member_manifest_without_its_package_keys_is_m00125` | 10.2 `[package]` |
| 51 | `crates/lithos/lithos-io/tests/io.rs::one_writer_atomic_rename` | IC-IO |
| 104 | `crates/lithos/lithos-io/tests/io.rs::write_artifact_refuses_a_path_outside_derived` | IC-IO |
| 105 | `crates/lithos/lithos-io/tests/io.rs::a_failed_write_leaves_the_earlier_file_whole` | 10.1, U-D3 |

### B. Arguments and report (pure)

| # | Selector | Asserts |
|---|---|---|
| 106 | `crates/quartzite/qz/tests/cli_args.rs::the_slice_command_lines_parse` | 3.1 |
| 107 | `crates/quartzite/qz/tests/cli_args.rs::a_verb_or_flag_the_slice_does_not_build_is_unsupported_naming_it` | rule 1; every name of 3.1 |
| 108 | `crates/quartzite/qz/tests/cli_args.rs::an_argument_outside_the_grammar_is_refused_as_h6_decides` | H6 |
| 109 | `crates/quartzite/qz/tests/report.rs::a_diagnostic_prints_code_slug_span_and_fix_and_never_a_bare_code` | D1; CANON K13 |
| 110 | `crates/quartzite/qz/tests/report.rs::the_json_stream_is_one_object_per_diagnostic_then_one_summary` | 10.1 Machine output; each line parses into the `lithos-protocol` types |
| 111 | `crates/quartzite/qz/tests/report.rs::a_clean_run_prints_one_summary_with_zero_counts` | 10.1 |
| 112 | `crates/quartzite/qz/tests/report.rs::the_exit_is_the_highest_class_raised` | order 5, 4, 3, 2, 1, 0 |
| 113 | `crates/quartzite/qz/tests/report.rs::a_tool_defect_names_the_form_and_its_line_and_is_no_user_diagnostic` | F5, H11 |
| 114 | `crates/quartzite/qz/tests/report.rs::a_written_image_always_prints_the_unchecked_list` | 3.5 |

### C. Workspace and selection

| # | Selector | Asserts |
|---|---|---|
| 115 | `crates/quartzite/qz/tests/workspace.rs::the_root_is_the_nearest_ancestor_with_a_workspace_table` | 10.1 Global flags |
| 116 | `crates/quartzite/qz/tests/workspace.rs::no_workspace_above_is_refused_as_h9_decides` | H9 |
| 117 | `crates/quartzite/qz/tests/workspace.rs::a_listed_member_without_a_manifest_is_m00125` | E2 |
| 118 | `crates/quartzite/qz/tests/workspace.rs::an_absent_path_package_is_m00117` | E4 |
| 119 | `crates/quartzite/qz/tests/workspace.rs::the_blinky_selection_is_the_input_of_e2e_blinky` | program, sources, carry, facts: names in the order of `source.toml`, bytes equal |
| 120 | `crates/quartzite/qz/tests/workspace.rs::an_undeclared_variant_is_m00104` | E5 |
| 121 | `crates/quartzite/qz/tests/workspace.rs::a_missing_board_carry_is_refused_as_h1_decides` | E14 |
| 122 | `crates/quartzite/qz/tests/workspace.rs::every_path_is_workspace_relative_with_forward_slashes` | Determinism rule; this host is Windows |
| 123 | `crates/quartzite/qz/tests/workspace.rs::a_manifest_key_the_slice_does_not_read_is_unsupported_naming_it` | rule 1 |
| 137 | `crates/quartzite/qz/tests/workspace.rs::the_example_packages_and_carry_equal_the_conformance_fixtures` | F2 |

### D. Diagnostics of stages 0 to 3

| # | Selector | Asserts |
|---|---|---|
| 124 | `crates/quartzite/quartzite-front/tests/diag.rs::every_user_diagnostic_of_the_front_renders_with_a_span_and_a_filled_template` | one input per code the front raises; `render_text` is `Ok`, holds no `<placeholder>`, span inside the input |
| 125 | `crates/quartzite/quartzite-front/tests/diag.rs::an_unsupported_form_carries_its_position` | F5 |
| 126 | `crates/quartzite/quartzite-mid/tests/graph.rs::a_released_task_no_leaf_names_is_q37210` | E12 |
| 127 | `crates/quartzite/quartzite-mid/tests/graph.rs::every_user_diagnostic_of_the_graph_renders_with_a_span_and_a_filled_template` | as 124 |
| 88 | `crates/quartzite/quartzite-mid/tests/graph.rs::a_missing_runtime_entry_is_q34401` | renamed or moved only if H3 says so (a model edit first) |

### E. The binary, end to end

| # | Selector | Asserts |
|---|---|---|
| 45 | `crates/quartzite/qz/tests/exit_classes.rs::an_internal_failure_is_a_tool_defect_exit_3` | a panic inside `run` gives exit 3 and one stderr line; written first |
| 128 | `crates/quartzite/qz/tests/cli.rs::qz_build_on_the_example_writes_the_image_of_row_49` | exit 0; the ELF, the `LIR@1` text and the annotation equal `build_program` on `e2e/blinky`; first integration, written first |
| 129 | `crates/quartzite/qz/tests/cli.rs::a_second_build_writes_equal_bytes` | LK7 at the command line |
| 130 | `crates/quartzite/qz/tests/cli.rs::qz_check_on_the_example_exits_0_and_writes_no_file` | 10.1 records protocol |
| 131 | `crates/quartzite/qz/tests/cli.rs::each_first_error_is_one_diagnostic_at_the_edited_line` | E1 to E14; D1, D2, D5 |
| 132 | `crates/quartzite/qz/tests/cli.rs::the_stated_change_clears_each_first_error` | E1 to E14; D3 |
| 133 | `crates/quartzite/qz/tests/cli.rs::an_unsupported_form_exits_3_naming_the_form_and_its_line` | E15 |
| 134 | `crates/quartzite/qz/tests/cli.rs::a_refused_build_writes_nothing_and_leaves_the_earlier_image` | 10.1 |
| 135 | `crates/quartzite/qz/tests/cli.rs::text_and_json_report_the_same_diagnostics` | D4 |
| 136 | `crates/quartzite/qz/tests/cli.rs::version_prints_the_form_h10_decides` | H10 |
| 138 | `crates/quartzite/qz/tests/cli.rs::no_stdout_byte_holds_an_absolute_path_a_backslash_or_a_date` | Determinism rule |
| 139 | `crates/quartzite/qz/tests/cli.rs::a_build_from_a_member_directory_and_with_workspace_find_the_same_root` | 10.1 Global flags |

Counts: 39 new rows (101 to 139), 3 rows of the test plan (41, 45, 51), row 88 conditional; 7 new test files.

## 8. Work packages

One frob ticket each; scopes are disjoint inside a wave. A package with a red and a green half is two dispatches on
one ticket, tests first. No package edits `conformance/**` (another agent holds it; this slice needs nothing there)
or `docs/spec/**` except WP0 and the IC block of WP-S.

| WP | Content | Scope | After | Rows |
|---|---|---|---|---|
| WP0 | spec rows for H1 to H12 (design); findings in `docs/spec_review/<id>/`; reads the sections section 1 lists as not read | `docs/spec/**`, `docs/spec_review/**` | -- | -- |
| WP-S | stubs and freeze: the signatures of section 5 as `todo!()`, module files for every later package, `Cargo.toml` edges, the IC block in lithos 14.4 with its row, the IC-QZ bump of F5 with every caller fixed, `layer_lint`, `write_lint` | `crates/lithos/magnetite/**`, `crates/lithos/lithos-io/**`, `crates/quartzite/qz/src/**`, `crates/quartzite/qz/Cargo.toml`, `crates/quartzite/quartzite-front/src/**`, `crates/quartzite/quartzite-mid/src/**`, `Cargo.*`, `docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md`, `docs/spec/DECISIONS.md` | WP0 | compile; `tests/freeze.rs` of the three crates |
| WP-X | the example as a workspace: root manifest, member manifests, the fact packages and the board carry as H1 and H2 decide | `examples/blinky/**` | WP0 | inputs of 102, 119, 128 to 139 |
| WP-MAG | the two manifest readers | `crates/lithos/magnetite/**` | WP-S | 41, 101 to 103 |
| WP-IO | `Writer::new`, `write_artifact` | `crates/lithos/lithos-io/**` | WP-S | 51, 104, 105 |
| WP-A | `parse_args`, `render`, `artifacts` | `crates/quartzite/qz/src/cli.rs`, `crates/quartzite/qz/src/report.rs`, `crates/quartzite/qz/tests/cli_args.rs`, `crates/quartzite/qz/tests/report.rs` | WP-S | 106 to 114 |
| WP-W | `find_root`, `load`, `select` | `crates/quartzite/qz/src/workspace.rs`, `crates/quartzite/qz/src/select.rs`, `crates/quartzite/qz/tests/workspace.rs` | WP-S; green after WP-X, WP-MAG | 115 to 123, 137 |
| WP-FD | front: a position on every unsupported form, a span and filled template on every user diagnostic | `crates/quartzite/quartzite-front/src/{items,check,board,facts}/**`, `crates/quartzite/quartzite-front/tests/diag.rs` | WP-S | 124, 125 |
| WP-G | mid: `Q37210 unsupervised_context`, the outcome of H3, spans and templates of the graph's diagnostics; an unchecked name is deleted in the commit that implements its check | `crates/quartzite/quartzite-mid/src/graph/**`, `crates/quartzite/quartzite-mid/tests/graph.rs` | WP-S | 126, 127, 88 |
| WP-Q3 | `check_program_graph`, `run`, `main`; the binary tests; the integration review | `crates/quartzite/qz/src/main.rs`, `crates/quartzite/qz/src/lib.rs`, `crates/quartzite/qz/src/source.rs`, `crates/quartzite/qz/tests/cli.rs`, `crates/quartzite/qz/tests/exit_classes.rs` | every package above | 45, 128 to 136, 138, 139 |
| WP-R | a reader who has seen none of this: given the binary, a copy of the example and lithos 10.1 First errors only, makes each edit of 3.3 and reports where a message did not lead to the fix; then an independent review of WP-Q3 | `docs/spec_review/<id>/**` (findings only) | WP-Q3 | none; findings become tickets |

WP-S owns `quartzite-front/src/**` and `quartzite-mid/src/**` only for the F5 bump and releases them when it lands;
`lib.rs` and `types.rs` of both stay frozen afterwards. WP-S hands `qz/src/**` to WP-A, WP-W and WP-Q3 by file.

Waves: (0) WP0. (1) WP-S and WP-X together. (2) red halves of WP-MAG, WP-IO, WP-A, WP-W, WP-FD, WP-G together,
then their green halves together (WP-W green last of the six). (3) WP-Q3, red then green. (4) WP-R. Eleven tickets;
at most six in flight.

## 9. Model changes made by this ticket

- `design/toolchain.grmb`: node `cli` (`qz` modules `cli`, `workspace`, `select`, `report`); flow
  `args_cli_to_driver`; `out` says its files go through `lithos-io`; claims `cli_not_fed_by_driver` and
  `cli_not_fed_by_out` (the command line is a pure source). No claim "`cli` hands nothing to `link`": `noflow` is
  transitive and the path through the driver exists. `lithos-io` is not a node of this file (model.grmb holds it).
- `design/usecases/quartzite.grmb`: goal `build_first_program`; steps `runs_qz_build_first` (in `toolchain.cli`),
  `system.loads_workspace` (in `toolchain.driver`), `system.writes_artifacts` (in `toolchain.out`), each a `sorry`
  impl; scenario `build_the_blinky_image`. Selectors are on the vmodel
  rows, not on the scenario (a selector in a file that does not exist is a PLAN005 error on a scenario).
- `design/requirements.grmb`: `r_cli_build` (new; rows 128 to 130, 133, 134), `r_first_errors` (new; rows 109, 131,
  132, 135); `c_t18_magnetite` rows 101 to 103; `c_t17_io` rows 104, 105; `c_t21_qz_front` rows 124, 125;
  `c_t22_qz_mid` rows 126, 127; `c_t21_qz_cli` (new; rows 106 to 108, 110 to 123, 136 to 139).
- Gate: `grimble check --only CLAIM,SYS015 --fail-on error` exits 0, as for slice 2. The full check gains the
  PLAN004 and PLAN005 findings every `sorry` impl and planned selector carries until its code exists.

## 10. Not verified

- No row was run and no signature of section 5 was compiled.
- "Raised today" of 3.3 is by grep; whether each diagnostic already holds a span and renders is what rows 124 and
  127 find out.
- That `examples/blinky` may hold copies of the fixture packages and a committed carry without breaking a check of
  the corpus or of `frob check` (H1, H2 decide the layout first).
- 10.2 Toolchain and lock sections, lithos 13, quartzite 27 and lithos 1.7 were not read; H5 and H7 may already be
  answered there.
- That `CARGO_BIN_EXE_qz` tests run under the x86_64-pc-windows-gnu toolchain of this host as they do elsewhere.
- The handoff gate scripts (`_work/`) were not run.
