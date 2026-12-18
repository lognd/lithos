# conformance/
Status: current

The conformance suite tests the toolchain, not a design. Every registered diagnostic code has at
least one case directory: a minimal workspace an implementation must refuse with exactly that
diagnostic, beside the same workspace with the one fix applied, which it must accept (U-D26).
About half of the case directories are still stubs (`status = "stub"`: a stanza and a card, no
workspace); a stub is counted, never passed. This file restates
[lithos 11.11](../docs/spec/lithos/11_testing/11_11_conformance_suite.md) and
[lithos 14.1.7](../docs/spec/lithos/14_implementation_plan/14_1_repo_and_crates.md) for
contributors; where the two differ, the spec wins. Open questions found while transcribing the
kernel cases and the vertical slice are in [lithos/DEFECTS.md](lithos/DEFECTS.md).

## Layout

```
conformance/
  README.md                       this file
  quartzite/ galena/ cuprite/ hematite/ fluorite/ lithos/    <dir>: one per emitter (rules below)
  shared/ profile/ parity/        non-diagnostic suites
  <dir>/_fixtures/<name>/         shared fixtures of one product; never a case (any dir starting `_`)
  <dir>/<code>_<slug>/            one diagnostic case
    refuse/                       minimal workspace the verb must refuse
      lithos.toml  src/<file>.<ext>  carries/  store/ (T503xx)  lithos.lock (lock cases)
    accept/                       the same workspace with the one fix
    expect.toml                   the stanza (schema 1, below)
    card.md                       bug-class card, else the three-line card
  <dir>/<code>_<slug>__<qualifier>/   a second case of the same code in the same <dir>
  <dir>/reports/<name>/           report case: workspace + expect_report.txt (+ optional expect.toml)
  lithos/hash/vector_01.json      CANON K8 len_prefixed test vector (byte copy of docs/spec/lithos/04_regolith/vectors/)
  lithos/hash/vector_02_canonical.json  lithos/hash/vector_k7_01.json   CANON K8 CN and K7 semantic-hash vectors (copies)
  lithos/compare/vector_01.json  lithos/debt/vector_01.json      4.4 comparison and CANON K35 debt vectors (copies)
  lithos/hash/composite_vector_01.json   CANON K8 composite hash part lists (copy; N14-L193)
  lithos/numeric/elementary_vector_01.json  affine_vector_01.json  rng_vector_01.json   4.7 elementary and affine, 4.9 RNG vectors (copies; N14-L191, N14-L192)
  lithos/slice_bldc/_fixtures/helpers_vector_01.json   14.5.4 svm, clarke_park, inv_park references (copy of slice_helpers_vector_01.json; N14-L190)
  lithos/_fixtures/slice_prep/prep.py   the `build` script of every slice case (14.5.6)
  lithos/slice_bldc/out_<n>[a|b]/ one run of a vertical-slice output: edits.patch over examples/bldc_esc + expect.toml (kind "slice", build = "python3 -I prep.py <steps>")
  lithos/differential/<name>/     differential case: a/, b/, expect.toml (kind "differential")
  quartzite/_toolchain/            toolchain corpus of quartzite 29.5.7 (LIR@1, Obj@1, link, mc, e2e): crate-test inputs, never runner cases; see quartzite/_toolchain/README.md
  shared/<name>/                  multi-product workspace case (ws/, fixtures/, expect_<verb>.json, expect.toml)
  profile/                        numeric profile corpus (gate 5)
  parity/                         parity suites (11.12)
```

Source extensions:

| Extension | Holds |
|---|---|
| `.qz` | quartzite source |
| `.qzp` | quartzite fact file: architecture, IP-block and bootloader facts (registers, profiles; under `pkgs/`) |
| `.qzf` | quartzite firmware facet of one part (for example `stm32g474.qzf`; lithos 10.1) |
| `.gln` | galena source |
| `.cup` | cuprite source |
| `.cupp` | cuprite facet file (part facets; under `pkgs/`) |
| `.hem` | hematite source |
| `.flu` | fluorite source |

Ownership in this repository: `lithos/` (R, T, M, P codes, hash vector, slice, differential) and
this README belong to the kernel corpus ticket; each product directory belongs to its product
corpus ticket.

## Directory rules (L6-D6)

1. `<dir>` of a diagnostic case is its emitter: a product-emitted code (role codes included) lives
   under that product; a role code has one case per product that can fill the role (CANON K3).
2. A code emitted by the kernel, the runner or the CLI lives under the owner of its letter:
   `lithos/` for R, T, M, P; the product for C, Q, G, H, F (absence codes live with the row owner).
3. The case name is `<code>_<slug>`; a second case in the same `<dir>` takes `__<qualifier>`
   (lower_snake: the product whose subject or prover distinguishes it, else the cause). One
   directory holds exactly one stanza.
4. `at` paths name files under the case workspace and may name any product's file.
5. A role code's `CODES.md` row lists one path per emitter joined by `;`; a qualified case is never
   listed in `CODES.md` (its card names it).

## `expect.toml`, schema 1

TOML; top-level keys first, then tables. Comment lines (`# case: ..`) are informative.

| Key | Required | Meaning |
|---|---|---|
| `schema` | yes | `1` |
| `code`, `slug` | diagnostic, defect | primary code and its registered slug |
| `emitter` | diagnostic, defect | `quartzite`, `galena`, `cuprite`, `hematite`, `fluorite`, `kernel(<step>)` (`syntax`, `names`, `carry_io`, `type_spine`, `relation_check`, `ledger_join`, `registry`, `conformance`), `producer`, `runner` (default of every `T` code) or `cli` (default of every `M` code) |
| `stage` | diagnostic, defect | the code's first digit (CANON K30) |
| `emitter_stage` | no | the emitting product's own stage, when emitted outside its stage |
| `verb` | no | `check` (default), `check --release`, `check --ladder`, `test`, `bench import`, `bench plan`, `derive`, `lock`, `identify` |
| `args` | no | further arguments (`["--level", "sim", "--seed", "0x1d2c"]`, `["--readonly", "--as-of", "2027-03-02"]`) |
| `also_allow` | no | codes the refuse run may also print |
| `kind` | no | `diagnostic` (default), `report`, `slice`, `differential`, `defect` |
| `inject` | defect, unless stub | the fault name (closed list per code, 11.11) |
| `build` | differential with a non-executing member | command line run with no shell in the scratch copy; in a slice case `python3 -I prep.py <steps>` |
| `[run]` | slice, differential | `verb` and `args` |
| `[[refuse]]` | diagnostic, unless stub | entry 1 = primary (no `code`/`slug`); `at` = `<path>:<line>:<col>` 1-based relative to `refuse/`; `message_contains` = substrings of the rendered message; `witness` = inline table (`{}` for none); later entries carry `code` and `slug` |
| `[accept]` | diagnostic, unless stub | `allow` = codes tolerated in the accept run (`[]` for none) |
| `status` | no | `full` (default) or `stub` |
| `edit`, `flags` | differential | `a`, `a_aliases`, `b`, `c`, `e`; `flags` for edit `e` |
| `tier`, `section`, `message_contains` (top level) | stub only | written by `tools/case_stub.py`; `message_contains = []` |
| `exit`, `[[ledger]]`, `[[diagnostic]]` | slice | exit code; ledger rows (`row`, `outcome`, `grade`, `cause`, `by`); diagnostics (`code`, `slug`, `subject`, `count`, `level`, `message_contains`, `witness`) |

Any other key fails the stanza lint.

## What runs today

`cargo run -p lithos-conformance -- lint conformance/` parses and lints every stanza (exit 0 when
all are valid); CI runs it. Lint counts a stub as valid, so a green lint says nothing about coverage: it does not run a case, and about half of the case directories are stubs. `python3 -I tools/conformance_lint.py docs/spec conformance --allow-missing` prints the `full` and `stub` counts.

The lithos-driven runner, `lithos-conformance run --lithos <path>`, is pending: it needs a real
`lithos` binary, and the `lithos` of this tree is a stub that exits 3, so every case it runs fails.
Nothing below has been run end to end against a toolchain yet. The rest of this section is the
design the runner follows.

## How a case passes

A case workspace with no `lithos.toml` runs with a manifest the runner writes (10.2 Smallest manifest, `members = ["."]`, the install under test, `[<product>] version = "0"`, one path dependency per `_fixtures/pkgs/` package); a printed `lithos.toml` replaces only the keys it writes. The runner copies the case to scratch, runs `lithos <verb> --format json <args>` in `refuse/` and
`accept/` with every environment variable cleared except `PATH` (install `bin/` first) and
`LITHOS`, and compares record streams:

- refuse: for each `[[refuse]]` entry exactly one diagnostic with that code, span start at `at`,
  message containing every `message_contains` entry, witness fields equal; no other `error` or
  `report` code unless in `also_allow` or `accept.allow`; exit by the code's exit class (11.8);
- accept: no diagnostic of any `[[refuse]]` code; every other `error`/`report` code is in `accept.allow`.

Report case: human output with dated fields masked equals `expect_report.txt`. Slice case (run in a git repository the runner makes, after `build`): exit and
each `[[ledger]]`/`[[diagnostic]]` entry match the stream, no unmatched `error` or `report` is printed, dated fields (`as_of`, `vcs_revision`,
`lock_hash`) masked. Defect case: the fault-injected test build emits the code; a toolchain with no
injection hook reports `uncased`, never pass. A `stub` is always `uncased`, never a pass.

## How to add a code

1. Register the code (registry TOML of its letter, `CODES.md` row with tier, defining section,
   case path). A new kernel code takes the next sequence number of its family (CANON K30 rule 2).
2. Not available yet: `tools/case_stub.py` does not exist (see `lithos/DEFECTS.md`, D-CASE-11). Write the stub by hand until it lands. The tool is specified to run as `python3 -I tools/case_stub.py <registry dir> conformance/` (deterministic, idempotent,
   never touches a directory holding `refuse/`) and to write `<dir>/<code>_<slug>/expect.toml`
   (`status = "stub"`) and the three-line `card.md` (code and slug; trigger; fix-it).
3. The task implementing the check converts the stub to `full`: write the smallest `refuse/`
   workspace (a refusing source over 40 lines needs a card that says why), the one-fix `accept/`,
   `[[refuse]]` and `[accept]`, and drop `status`, `tier`, `section` and top-level
   `message_contains`. A code a card stanza names is copied from the card without editing.
4. State beyond source uses fixtures, never scripts: a ledger store (`refuse/store/`), a held lock
   file, a lock fixture (`lithos.lock`), a date (`--as-of`). Carries are a `.lart`, a `.json`
   canonical body, or one `carries.toml`.
5. `python3 -I tools/conformance_lint.py` (Python 3 is needed for the tools; `cargo run -p lithos-conformance -- lint` below needs only Rust) prints `full`, `stub` and missing per letter and fails on
   missing, on a stub a card stanza names, and on a wrong `stage`; `tools/cards.py check` fails on
   a card with no case or a case with no card.

A toolchain release may ship stubs only for codes no slice output, example or card stanza raises.
