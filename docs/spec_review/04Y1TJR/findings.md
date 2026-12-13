# WP-R findings: blind First errors walk, and adversarial review of WP-Q3 (~DAKZGAD)

Status: current

Ticket ~04Y1TJR, package WP-R of `docs/notes/slice3_plan.md` section 8. Findings only; each is meant
to become a ticket. Binary: `qz` from `main` at f2154fcc (`RUSTUP_TOOLCHAIN=1.98.0-x86_64-pc-windows-gnu`,
`cargo build -j 2 -p qz`, debug; C2 also on `--release`). Every case ran on a scratch copy of
`examples/blinky` outside the repo: `qz check` (and `qz build` where named), text then `--format json`.
Severity: S1 wrong output or crash, S2 user error misclassed or message does not lead to the fix,
S3 message quality.

## Part 1: blind walk (lithos 10.1 First errors and plan 3.3 only)

Read before the walk: lithos 10.1 "First errors" and plan section 3.3. Nothing else.

| # | Edit | Got | Exit | Led to the fix? |
|---|---|---|---|---|
| E1 | delete `edition` | `M00125 manifest_incomplete` at `lithos.toml:1:1`, fix `add edition = "0.1"` | 1 | yes; fix line truncated (W3) |
| E2 | delete `blinky/lithos.toml` | `M00125`: "`blinky/lithos.toml`: missing `[package]`" at `lithos.toml:6:21` | 1 | partly (W1): four runs, last step a guess |
| E3 | `members` -> `member` | `M00104 argument_unresolved`, fix "nearest: `members`" | 1 | yes; message is the raw template (W2) |
| E4 | dependency path to no directory | `M00117`: "`lib.st` `0.1.0` is not in this toolchain an."; note names the path | 1 | yes, by the note; message garbled (W3) |
| E5 | `qz build fast` | `M00104`, no span; note names `fast`; fix line is the unfilled "prints the nearest names (`key new`: ...)" | 1 | yes, by the note (W2) |
| E6 | lone CR in `blinky.qz` | `R10101` at 20:50, note "byte outside the lexical table" | 1 | partly (W4): place right, byte not named |
| E7 | drop `;` after `led.set(on)` | `R10201` at 20:75, note "expected `;` after `)`" | 1 | yes |
| E8 | `tick: board.tim6 at 1kHz periodic` | `R10214 spelling_retired` at 5:5, no fix line, no new spelling | 1 | **no** (W5) |
| E9 | `board.lde` | `R20201` at 21:11..20; message truncated "([3. Syn."; neither `lde` nor `led` named | 1 | partly: the span covers `board.lde` |
| E10 | delete `idle:` | `qz check` no diagnostic, exit 0; `qz build` "tool defect: `runtime { idle: }` missing after stage 3" | 0 / 3 | **no** (R3) |
| E11 | `board.led.set(on)` in the body | `Q34018`: "Context blink touches led, which is not in its parameter list; add a parameter and pass led on the run line or arrow." | 1 | **misleads** (W6) |
| E12 | delete `leaf blink;` | `Q37210` at 21:1, note "add `leaf blink;` to the root" | 1 | yes |
| E13 | change one byte of the carry | `R26004` at the carry's `self_hash:` line; message truncated "n."; fix-it in the text names `lithos adopt` / `lithos derive` | 1 | **no** (W7) |
| E14 | remove the carry | `R26003 subject_unresolved` twice (the `use` of `blinky.qz` and of `tests/blink_toggles.qz`) | 1 | no regenerating verb (W7); two diagnostics for one cause (D2) |
| E15 | `if on { .. }` | "tool defect: blinky/blinky.qz:20:64: `if` is not built by this toolchain" | 3 | as intended (F5 closed) |

D3 (the change clears it, exit 0) held for E1, E3, E4, E5, E7, E9, E11, E12, and for E2 once the guess was right.

### Walk findings

- **W1 (S2) E2, a missing member manifest reads as a missing table.** The message says the file lacks
  `[package]`; the file is absent. Following it literally (`[package]` alone) gives three `M00125`
  (`name`, `version`, `products`), then `products = ["<product>"]` with no list of product names.
  The guess `products = ["qz"]` is accepted by the reader and the run ends "tool defect: `a workspace
  with no quartzite member`", exit 3 (R5). Only `"quartzite"` clears it. The message should name the
  missing file and print the whole member skeleton.
- **W5 (S2) E8, `R10214 spelling_retired` gives no new spelling.** No fix line, no note; the text says
  "fix-it is the row's new spelling, applied by `lithos fmt`", and neither is present. A reader with
  10.1 alone cannot find `periodic(board.tim6, at: 1kHz)`. Breaks D1 (registry row has a fix-it).
- **W6 (S2) E11, `Q34018` names the resource by its leaf name.** The task already has a parameter
  `led`; the message says "touches led, which is not in its parameter list; add a parameter and pass
  led". The reader adds a parameter and the error stays. Name `board.led` and say to use the
  parameter instead of the board path.
- **W7 (S2) E13/E14, the carry fixes name verbs no binary has.** `lithos adopt`, `lithos derive` and
  10.1's `lithos check` are not in this toolchain; `qz` has no `derive`. The only fix is restoring the
  file from version control, which no message says. E13 points at line 14 (`self_hash:`), not the
  edited line (D1); a hash cannot know it, so the message should say so.
- **W4 (S3) E6.** 10.1 promises "the message names the character and the cause"; the note says only
  "byte outside the lexical table". A lone CR is invisible in an editor: name `U+000D` and "a CR not
  followed by LF".
- **W2 (S3) messages are the registry template, not filled.** E3, E5, `--help`, every `M00104`: the
  message is the whole disjunctive template ("`why`, `explain`, ... no verb"); E5's fix line is the
  template fix-it unfilled. The note carries the real cause. Same for R10101, R10201, R10214, R26003,
  R26004, Q37210.
- **W3 (S3) truncated or garbled text.** E1, E2 fix lines end "writes a member's"; E4 "is not in this
  toolchain an."; E9 "([3. Syn."; E13 "decided from the stage 0 hash, n."; `qz build --release`:
  "`qz` is `0.1.0` s."; a duplicate TOML key: "missing `valid TOML 1.0 here (duplicate key)`" with fix
  "add `the line in TOML 1.0 form`". Looks like a fixed-length cut of registry rows, and a TOML parse
  error forced into `M00125`'s `missing` slot.

## Part 2: adversarial review of WP-Q3 (`qz/src/main.rs`, `lib.rs`, `source.rs`)

### Writes output when it should refuse

- **R1 (S1) deleting `init:` builds an image that zeroes no `.bss` and copies no `.data`, exit 0.**
  `qz check` 0, `qz build` 0, writes `@default.elf`. The `.lir` holds `@rt.tick.phase.blink`,
  `@rt.dispatch.0.alive.blink` and others as `data bss ... = zero 4`, and the startup unit has no zero
  or copy loop (diff against the base build: the `__lk.sram1.bss` and `.data` loops are gone). On a
  board those start at power-on RAM. Not in the not-run list. Expected `Q34401 runtime_entry_missing`
  (entry `init`) whenever the image has `bss` or `data`. Deleting `fpu:`, `panic:` or `timing:` also
  builds, to an ELF byte-identical to the base (defaulted silently); confirm that is specified.
- **R2 (S2) a member outside the workspace root is read and built.** `members = ["board",
  "../outside/blinky"]` builds exit 0 from sources outside the root. Refuse with a manifest code.
- **R4 (S2) a package name with `/` writes a nested tree.** `name = "a/b"` writes
  `derived/quartzite/a/b/@default.*`, exit 0. `name = "../../../evil"` is stopped only by `lithos-io`
  and reported as a tool defect (exit 3). The manifest reader should refuse a non-identifier name as
  the user's error.
- **R6 (S2) a member source under any `tests/` directory is set aside unchecked.** `is_test_source`
  (`source.rs:351`) matches `tests` at any depth. `blinky/src/tests/more.qz` holding `task blonk(..) {
  nosuch.set(true); }` and `run blonk(board.nosuch) every 1ms budget 1us;` builds exit 0; the task is
  dropped and only `test_items` is listed as not checked. Match the member's own `tests/` only.
- **R7 (S2) a failed write leaves a partial artifact set.** With `@default.annotation.json`
  unwritable, `@default.elf` and `@default.lir` are rewritten and the run exits 2 (`lib.rs:287-301`,
  write then `break`): a new ELF beside a stale or missing annotation. Write to temporaries and
  rename, or name in the io line the files already replaced.
- **R8 (S3) `[toolchain] lithos = "7.0.0"` builds exit 0.** Disclosed (`toolchain_pin` not run), so
  only noted; 10.1 lists `M00113 toolchain_mismatch` first, for any verb. `edition = "9.9"` is also
  accepted.

### Crashes

- **C1 (S1) an argument that is not Unicode panics outside the guard.** `main.rs:11` uses
  `std::env::args()`, which panics on an unpaired UTF-16 surrogate: `qz check "x<U+D800>"` prints
  "thread 'main' panicked at ...env.rs:878:51: called `Result::unwrap()` on an `Err` value", exit 101.
  N14-L426 (no panic text, exit 3) is not met. Use `args_os` and refuse with `M00104`.
- **C2 (S2) an inverted region in the facts: debug and release differ.**
  `region sram1: data[0x2001_4000..0x2000_0000]` in `stm32g474.qzf`: debug "tool defect: internal
  failure: attempt to subtract with overflow", exit 3 (`source.rs:176` `stack_region.hi -
  stack_region.lo`, or earlier); release wraps and ends `Q88002 placement_region_overlap`, exit 1, by
  luck of the link. The facts reader should refuse `hi < lo`; `region_table` should use `checked_sub`.

### User errors classed as tool defects (exit 3), or found only by `build`

- **R3 (S2) `qz check` passes what `qz build` refuses.** Deleting `idle:`, `stack:` or `frames:`:
  check exit 0, build "tool defect: `runtime { <key>: }` missing after stage 3", exit 3. Deleting
  `vectors:`: check exit 0, build `Q34401` exit 1 with unfilled `<n>` `<name>` `<what it takes>`.
  These are the user's missing entries (`Q34401`), and `runtime` is read in stages 0 to 3, which
  `check` covers; `region_table`'s entry checks belong in `check` too.
- **R5 (S2) more user errors reported as tool defects:** a non-UTF-8 byte in the program source
  ("`source that is not UTF-8` is not built"; the same byte in a `tests/` source is `R10101`); an
  empty `blinky.qz`, and a UTF-8 BOM at the start of `blinky.qz` (both "`use` is not built");
  `members` naming `blinky` twice ("two quartzite members"); `products = ["qz"]` ("no quartzite member").
- **R9 (S3) `program_failed` drops the refusal's plain words.** `lib.rs:194` keeps `r.form` and
  `r.span` and discards `r.what`, so `use_alias`'s "a program of 0 `use` lines; this toolchain reads
  one, `use cuprite:<board>@<rev>.board_netlist as <alias>;`" prints as "`use` is not built".

### Output and arguments

- **O1 (S3) a defect is absent from the JSON stream.** With `--format json` a tool defect or io line
  goes to stderr only; stdout has the summary with `exit: 3` and no record of why (D4).
- **O2 (S3) `--format json --format text` is accepted, last wins;** `--format=json` on a failed parse
  renders text (`format_word` matches only the two-word form).
- **O3 (S3) `--workspace /nonexistent`** says "`lithos.toml`: missing `[workspace]`" with no span; the
  directory does not exist.
- **O4 (S3) `Q88001`, `Q88003` print with no span and no filled argument** ("No region for a
  placement.", "Region capacity exceeded (fit).") for `stack: board.sram1[0x7000..0x7000]` and a
  256-byte `image.app` slot; the reader cannot tell which line.
- **O5 (S3) a 4-byte stack (`sram1[0x7000..0x7004]`) builds exit 0.** Disclosed (`stack_bound` not
  run); noted only.

## Not verified

- That R1's missing zeroing changes behaviour on a board (no hardware run).
- Whether `fpu:`, `panic:`, `timing:` defaulting is specified (no spec read beyond 10.1).
- The handoff's gate scripts were not run.
