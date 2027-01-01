Up: [11. Testing](README.md) | Prev: [11.10 The derived ladder and its print](11_10_ladder_print.md) | Next: [11.12 Parity suites](11_12_parity_suites.md)

# 11.11 The conformance suite

Status: current

The conformance suite tests the toolchain, not a design: every registered diagnostic code has at least one case, a minimal workspace that an implementation must refuse with exactly that diagnostic, beside the same workspace with the one fix applied, which it must accept (decision U-D26). The suite is the executable form of the cards: each product's `cards/CARDS.md` ([quartzite](../../quartzite/cards/CARDS.md), [galena](../../galena/cards/CARDS.md), [cuprite](../../cuprite/cards/CARDS.md), [hematite](../../hematite/cards/CARDS.md), [fluorite](../../fluorite/cards/CARDS.md)) holds one `expect.toml` stanza per case, verbatim, with the refusing and accepting sources beside it. The suite lives in the lithos repository under `conformance/` (the repository layout is in the implementation plan, [lithos 14](../14_implementation_plan/README.md)); its cases are authored from the specifications before code exists and gate every merge (11.15, gate 4).

## Case kinds

| Kind | What it pins | Where |
|---|---|---|
| diagnostic case | one registered code: the refusal, its span, message substrings and witness fields, and the accepted fix | `conformance/<dir>/<code>_<slug>[__<qualifier>]/` |
| report case | the exact ledger rows `lithos check` (or another verb) prints for a workspace whose finding is a refuted or proved row, not a code | `conformance/<dir>/reports/<name>/` |
| slice case | the ledger rows (outcome, grade, cause) and diagnostics of one output of the first vertical slice ([lithos 14.5.6](../14_implementation_plan/14_5_first_vertical_slice.md)) | `conformance/lithos/slice_bldc/out_<n>/` |
| shared workspace case | the record streams, ledger rows and exits of a multi-product workspace (the tour, `examples/tour`; `kind = "slice"`, with `[run]`, `exit`, `[[ledger]]`) | `conformance/shared/<name>/` |
| fixed vectors | the hash test vector and the numeric profile corpus | `conformance/lithos/hash/`, `conformance/profile/` |
| differential case | the differential builds of CANON K80 Conformance, edits (a), (b), (c) and (e) ([lithos 1.2](../01_overview/1_2_design_values.md), proof is free in the product): two workspaces `a/` and `b/` the corpus provides, `b` = `a` with the case's edit: (a) every unit alias, kind and typestate renamed, or (b) every `require` row, obligation row and proof carry that is not a listed exception, and is not a row whose absence its owner refuses at publish (cuprite `require hard_fault`, `C53813 hard_fault_row_missing`; `heartbeat`, `C53810 heartbeat_row_missing`), removed together with every reference to them (`requires:` entries, `proves` and `proved_by` edges, expectations naming them), every waiver's `because:` text rewritten and every `expires:` date moved to a later date (a product build does not judge expiry, lithos 4.6), or one of the edits (c), (e) of CANON K80 Conformance (the `edit` key; edit (d) is v1); the runner runs `lithos check` and then the product build of the case's release variant in both (`qz build <variant>`, `gln build`, and for a non-executing product the command its specification names for writing its artifacts, written as the case's `build` key; `lithos build <variant>` from tier 0.3), with no gate on the check's verdict (only its exit 0: it publishes the carries the builds read), and compares the loadable bytes of each image (the bytes a programmer writes to the part; debug information is a separate build-time file) and the canonical body (CANON K7) of every other product artifact (netlist, BOM, fabrication set, characteristic list, flow specification; under edit (a) only in a case whose `b` renames unit aliases alone: a case that renames kinds or typestates compares images only, CANON K80 Conformance); a difference fails the case and is printed as `R26345 erasure_violated` | `conformance/lithos/differential/<name>/` |
| defect case | a code whose trigger is a defect of the tool (`R26345 erasure_violated`, `Q84420 runtime_ledger_escape`, `Q98002 lowering_shape_missed`, `R26310 proof_stale`): the case runs a test build of the tool with the named fault injected (`--inject-defect <name>`, accepted by test builds only; the release tool has no such flag) and expects the code. The fault names are a closed list: `R26345 erasure_violated`: `alias_in_rodata`, `claim_guided_emit`; `Q84420 runtime_ledger_escape`: `unledgered_register_write`, `unledgered_ram_cell`; `Q98002 lowering_shape_missed`: `split_contract_store`; `R26310 proof_stale`: `unrecorded_read` (the prover omits one carry it read from its read set and from `Proof@1.inputs`; the refuse run is `lithos check --release --readonly`, whose confirming round returns a changed record). An implementation that ships no injection hook reports its defect cases as `uncased`, never as a pass (decision N14-L52) | `conformance/<dir>/<code>_<slug>/`; a code with several faults has one case per fault, `conformance/<dir>/<code>_<slug>__<fault>/` |

The differential cases of v0 (decision N14-L73): `qz_g1_rename` (the quartzite G.1 workspace, edit (a); it replaces `qz_g0c_rename`, whose program declares nothing to rename, decision N14-L339), `qz_g1_noclaims` (the quartzite G.1 workspace, edit (b)), `gln_foc_noclaims` (galena 6.11, edit (b)), `cup_esc_a_noclaims` (cuprite 7.19, edit (b)), `hem_enclosure_noclaims` (hematite 15.5, edit (b)), `flu_loop_noclaims` (fluorite 8.1, edit (b)) and `tour_rename` (lithos 14.5.8, edit (a), unit aliases alone). `tools/conformance_lint.py` fails when any of them is absent or a stub; the directory `conformance/lithos/R26345_erasure_violated__<fault>/` holds only the defect cases of that code.

K80 clause cases (decision N14-L75; `status = "stub"` until written, so the runner reports them `uncased`). Differential, by the edits of CANON K80 Conformance: `qz_g1_unused` (edit (c), clause 1), `qz_g1_flags` (edit (e), clause 15). Diagnostic and report cases under the cited code's directory (a code that already has a full case keeps it; a second case takes `__k80`):
- clause 2: the smallest legal quartzite program (one background, no bound vector, declared stack); report cases: its `floor` row and generated RAM (`expect_report.txt`); and the same program plus one bound handler, once with `budget_timer: none assumed(..)` (baseline) and once with `budget_timer:` (service 4 printed as a row).
- clause 3 and 16: a library driver that awaits a timer with no `tick:` -> `Q34401 runtime_entry_missing` naming the library construct, its fix-it holding the service, what it takes on the case's part, and every listed alternative legal there (CANON K80 clause 16).
- clause 4: a budgeted task with `budget_timer: none assumed(..)` -> the timer absent from the ledger and one counted waiver printed with the protection lost; without the waiver the timer is a row; the same pair for `stack_guard: none assumed(..)` (quartzite 24.3).
- clause 5: a handler calling `f` calling `g` with a busy wait -> `Q34002 effect_spins_in_interrupt` naming the chain; through a function pointer whose type lacks the effect -> `Q34029 fnptr_effect_exceeds_type`.
- clause 6: `budget { flash: 1 KiB }` exceeded -> `Q88101 size_budget_exceeded`; without the budget, the report prints flash by cause and no record has severity warning.
- clause 7 and 8: defect cases `Q84420 runtime_ledger_escape` (`unledgered_register_write`, `unledgered_ram_cell`); report case: the size tree of G.0c, every row a source item or a ledger service.
- clause 8: `Q25502 implicit_int_float_conversion`, `Q38002 dynamic_stack_in_firmware`, `Q88103 helper_call_unbudgeted`, `Q03529 elec_output_on_undeclared_pin`.
- clause 11: `Q25505 fixed_scales_mixed`, `Q25504 int_to_float_rounding_missing`, galena `G22301 fixed_point_rounding_missing` (its card case, full).
- clause 12: galena `G22105 width_for_param` at definition with no instantiation (card A41, full).
- clause 14: one unproved index check built in every variant the manifest names -> the `checks` section equal in each.
- clause 15: `Q10207 waiver_because_missing`, `Q10211 waiver_expires_missing`, `R25904 waiver_expired`; report case: a policy entry cited by two guarantees printed with both.

## Directory layout

```
conformance/
  README.md                         how to add a code; this section, restated for contributors
  quartzite/ galena/ cuprite/ hematite/ fluorite/ lithos/      <dir>: one per emitter (rules below)
  shared/ profile/ parity/                                     non-diagnostic suites (case kinds above; listed below)
  lithos/differential/<name>/       one differential case: a/, b/ and expect.toml (kind = "differential")
  <dir>/                            one emitter directory:
    _fixtures/<name>/               shared fixtures several cases of one product name (`conformance/cuprite/_fixtures/kicad/..`); never a case
    <code>_<slug>/                  one diagnostic case
      refuse/                       a minimal workspace that the verb must refuse
        lithos.toml
        src/<file>.<ext>            .qz quartzite, .gln galena, .cup cuprite, .hem hematite, .flu fluorite
        carries/                    the carries the sources `use`: <id>.lart, <id>.json or one carries.toml
        store/                      optional: a file:// ledger store fixture (T503xx cases)
        lithos.lock                 optional: a lock fixture (lock, engine and ledger-index cases)
        profile/                    optional, quartzite: .qzp/.qzf files replacing the shipped fact file of that name, .qzpatch files over one (N14-Q167)
      accept/                       the same workspace with the one fix applied
      expect.toml                   the stanza (schema below)
      card.md                       the card: the bug-class card for a bug-class code, else the three-line card
    <code>_<slug>__<qualifier>/     a second case of the same code in the same <dir>
    reports/<name>/                 one report case
      lithos.toml  src/  carries/
      expect_report.txt             the exact rows the verb prints, dated fields masked
      expect.toml                   optional: schema = 1, kind = "report", verb, args
  shared/
    <name>/ws/                      a multi-product workspace (members as in lithos.toml)
    <name>/expect_<verb>.json       the NDJSON record stream of `lithos <verb> --format json`, dated fields masked
    <name>/expect.toml              the case stanza (kind = "slice"): [run], exit, [[ledger]], [[diagnostic]], build
    <name>/fixtures/                fixture data copied into ws/ before the runs (the tour: pkgs/, cad/, the layout, lithos.lock, build_tour.py)
    <name>/edit_<n>/                one edit row: edits.patch and expect.toml (kind = "slice")
  lithos/hash/vector_01.json        the CANON K8 len_prefixed test vector
  lithos/hash/vector_02_canonical.json  CANON K8 canonical number and projection vectors
  lithos/hash/vector_k7_01.json     the CANON K7 semantic-hash vectors (T09)
  lithos/compare/vector_01.json     4.4 comparison verdicts
  lithos/debt/vector_01.json        CANON K35 debt values
                                    (every vector file is a byte copy of lithos/04_regolith/vectors/)
  lithos/slice_bldc/out_<n>[a|b]/   one slice case (one run of an output, 14.5.6): edits.patch over examples/bldc_esc at the commit under test and expect.toml (kind = "slice")
  profile/                          the numeric profile corpus of gate 5 (11.15)
  parity/                           the parity suites (11.12): engines.toml and one directory per suite
```

Directory rules (decision L6-D6):

1. `<dir>` of a diagnostic case is its emitter: a code emitted by a product (`emitter` one of `quartzite`, `galena`, `cuprite`, `hematite`, `fluorite`) lives under that product, role codes included (a CANON K3 role code such as `C53701 settle_window` emitted by quartzite lives under `quartzite/`, and its galena case under `galena/`: one case per product that can fill the role).
2. A code emitted by the kernel or the CLI (`emitter` `kernel(<step>)`, `runner` or `cli`) lives under the owner of its code letter: `lithos/` for `R`, `T`, `M` and `P` codes, the product for a `C`, `Q`, `G`, `H` or `F` code (an absence code such as `C53808 panic_path_unproved` is owned by the row owner, CANON K3, so it lives under `cuprite/` whoever proves the row).
3. The case name is `<code>_<slug>`. A second case of one code in one `<dir>` takes the suffix `__<qualifier>`, a lower_snake word naming the product whose subject or prover distinguishes it, or else the cause that distinguishes it (`cuprite/C53602_layout_unchecked__no_layout_line/`) (`cuprite/C53808_panic_path_unproved__galena/`, `lithos/R26205_carry_cycle__galena/`). One directory holds exactly one stanza; a cards file that needs another product's case cites its path instead of restating it.
4. `<ext>` is the product's source extension; `at` paths name files of the case workspace and may name any product's file (a kernel or role code may report its span in the file of the row it judges).
5. A role code's `CODES.md` row lists one case path per emitter, joined by `;`. No other row lists more than one path; a qualified case (`__<qualifier>`, rule 3) is never listed in `CODES.md` (its card names it and `tools/conformance_lint.py` lists it under the code). Every path obeys rules 1 and 2: the absence codes `C53722 dead_time_unproved`, `C53723 regen_latency_unproved`, `C53724 settle_window_unproved`, `C53808 panic_path_unproved`, `C53905 thermal_intent_unproved`, `H52402 part_temp_unproved`, `F50608 speed_sync_unproved` and `H51601 material_row_split` live under their owner's directory (`cuprite/`, `hematite/`, `fluorite/`), never under `lithos/`.

## `expect.toml`, schema 1

Two fields added by decision N14-L14, both optional in schema 1. `status = "full" | "stub"` (default `"full"`): a `stub` case has `expect.toml` and `card.md` only, no `refuse/` and no `accept/`; the runner reports it as `uncased` and never as a pass. `kind = "diagnostic" | "report" | "slice" | "differential" | "defect"` (decision N14-L33: a `differential` case has `a/` and `b/` workspaces and `[run]`, and passes by the Runner rule below; a `defect` case has `refuse/`, `inject = "<fault name>"` and the code it expects): a `slice` case has `[run]` (`verb`, `args`), `exit`, `[[ledger]]` (`row`, `outcome`, `grade`, `cause`, `by`) and `[[diagnostic]]` (`code`, `slug`, `subject`, `count`, `level`, `message_contains`, `witness`), and is compared against the record stream with the dated fields masked.

The stanza is TOML. Top-level keys come first, then the tables. Comment lines (`# case: ..`, `# prelude: ..`, `# board: ..`) are informative; the workspace files are authoritative (decision L6-D6: `expect.toml` is the one case file format; JSON is used only for record streams).

| Key | Type | Required | Meaning and check |
|---|---|---|---|
| `schema` | integer | yes | `1`; a runner refuses any other value |
| `code` | string | yes (diagnostic, defect); no otherwise | the primary code, `<letter><5 digits>`, registered in the edition under test |
| `slug` | string | yes (diagnostic, defect); no otherwise | the code's registered slug; a mismatch with the registry fails the case |
| `emitter` | string | yes (diagnostic, defect); no otherwise | `quartzite`, `galena`, `cuprite`, `hematite`, `fluorite`, `kernel(<step>)` (`<step>` one of `syntax` (R10xxx), `names` (R20xxx), `carry_io` (R008xx), `type_spine` (R25xxx), `relation_check` (`R26320 relation_direction` to `R26329 structure_change_in_fit_chain`, `R26336 premise_reason_unchecked`, `R26338 dynamics_hand_unlinked` to `R26340 sym_fuel_exceeded`), `ledger_join` (every other R26xxx), `registry`, `conformance`; a code row that states its own emitter keeps it, and a row that states none takes this family default), `producer` (a producer or evidence adapter, P codes), `runner` (`lithos test`, the bench runner; the family default of every `T` code) or `cli` (`lithos` verbs; the family default of every `M` code); the emitted record's `emitter` field must equal it |
| `stage` | integer | yes (diagnostic, defect); no otherwise | the code's stage digit (the first digit of the code, CANON K30); a value that is not the digit fails the stanza lint |
| `emitter_stage` | integer | no | the emitting product's own pipeline stage, when the code is emitted outside its stage (a role code emitted by galena stage 7) |
| `verb` | string | no | `check` (default) or any verb of the 10.1 verb table with its flags (`check --release`, `fmt --check`, `init`, `adopt`, `seal`, ..), or `<prod> <verb>` for a product binary; a verb that needs hardware (`<prod> flash`, `bench run`) only in a stub with `reason = "needs_hardware"` (decision N14-L331); `build` or `build <variant>` (differential cases only, written in `[run]` only; `build` alone for a program that declares no variant, decision N14-L339) |
| `args` | array of strings | no | further arguments; a `test` case names its level and seed (`["--level", "sim", "--seed", "0x1d2c"]`), a clock-dependent case its date (`["--readonly", "--as-of", "2027-03-02"]`) |
| `also_allow` | array of strings | no | codes the refuse run may also print (default none) |
| `kind` | string | no | `diagnostic` (default), `report`, `slice`, `differential` or `defect` (decision N14-L33) |
| `inject` | string | yes (defect, unless `status = "stub"`) | the fault name, one of the closed list of the code (Case kinds, defect case) |
| `build` | string, or in a differential case a table of member -> command line (`[build] board = "cup export kicad esc_a"`) | yes (differential case with a non-executing member); else no | a command line, split on spaces and run with no shell, in the scratch copy of the case, in the case environment: every variable cleared except `PATH`, which is the `bin/` directory of the install under test (`lithos`, `qz`, `gln`, `cup`, `hem`, `flu`, `lithos-sim`; lithos 10.2, Toolchain) followed by the runner's own `PATH` (where `python3` and the engines the case's `lithos.lock` pins resolve), and `LITHOS`, the path of that install's `lithos`. In a differential case it is the product build run in `a/` and `b/` in place of `qz build <variant>` or `gln build`. In any other case it runs once in the case root before the refuse and accept runs (a shared or slice case: before its `[run]` verb, in `ws/`) and writes the fixtures that depend on implementation output (a hash the tool prints, a document that cites it; hematite `H52501 characteristics_uncited`, `H52502 characteristics_stale`); it may call the tool and rewrite files of the scratch copy, never the corpus. A nonzero exit fails the case; a case with `build` is never `stub` |
| `[run]` | table | yes (slice, differential) | `verb` and `args` of the run, as the `verb` and `args` keys |
| `[[refuse]]` | array of tables | yes (diagnostic, unless `status = "stub"`) | entry 1 is the primary diagnostic: it takes its code and slug from the top level and never repeats them; each further entry is another diagnostic the refuse run must emit and carries its own `code` and `slug` |
| `refuse.at` | string | yes | `<path>:<line>:<col>` of the primary span start, 1-based, the path relative to `refuse/` |
| `refuse.message_contains` | array of strings | yes | each string must be a substring of the rendered message (template plus fix-it) |
| `refuse.witness` | inline table | yes | the code's structured witness fields the case checks, values as the printer renders them (`{ bound = "8ms", got = "9.1ms" }`); `{}` when it checks none |
| `refuse.code`, `refuse.slug` | string | entries 2 and later | the code and slug of a further expected diagnostic |
| `[accept]` | table | yes (diagnostic, unless `status = "stub"`) | |
| `accept.allow` | array of strings | yes | codes tolerated in the accept run (`[]` for none) |
| `status` | string | no | `full` (default) or `stub`; a stub may carry the `[[refuse]]` and `[accept]` it will have when full, and the runner never runs them |
| `edit` | string | yes (differential) | `a`, `a_aliases`, `b`, `c` or `e` (CANON K80 Conformance; `d` is v1); selects the comparison: `a` images only; `a_aliases`, `b` images and canonical bodies; `c` images; `e` images of `a/` built once per entry of `flags` |
| `flags` | array of arrays of strings | yes (edit e) | the argument sets, each appended to the product build |
| `tier`, `section` | string | `section` stub only; `tier` any case | the registry row's tier (`v0`, `v0.5`, `v1`) and defining section. In a stub `tools/case_stub.py` writes both. In a full case `tier` (default `v0`) is the product tier the runner builds at: it writes `[<product>] version = "0" \| "0.5" \| "1"` in the case manifest it generates, or checks that a written `lithos.toml` states it, so a v0.5 or v1 row has a full case that does not stop at the tier code (`Q10001 tier_construct_not_in_tier`, `C10001 construct_outside_tier`; decision N14-Q169) |
| `message_contains` (top level) | array | stub only | always `[]` |
| `exit`, `[[ledger]]`, `[[diagnostic]]` | integer, arrays of tables | yes (slice) | as the schema paragraph above states; their entry keys (`row`, `outcome`, `grade`, `cause`, `by`; `code`, `slug`, `subject`, `count`, `level`, `message_contains`, `witness`) are rows of this table |

A key that is not a row of this table fails the stanza lint (`tools/conformance_lint.py`, `tools/cards.py check`).

Case manifest. A case workspace (`refuse/`, `accept/`, `a/`, `b/`) that holds no `lithos.toml` is run with one the runner writes in its scratch copy: the Smallest manifest of lithos 10.2 with `[workspace] members = ["."]`, `[toolchain]` naming the install under test, `[<product>] version = "0"` for the product of the case directory, and one path `[dependencies]` entry per fixture package of that product (`conformance/<product>/_fixtures/pkgs/`); a `lithos.toml` a case prints replaces only the keys it writes. The slice and tour workspaces carry their own manifests.

Runner rule. The runner copies the case to a scratch directory outside the corpus, runs `lithos <verb> --format json <args>` in `refuse/` and in `accept/` in the case environment (the `build` row, above) with the store fixture (if any) as a `file://` store, and compares the record streams (decision Q160 objects, `"v": 1`, with `severity`). A diagnostic case passes when:

Stanza additions (decisions N14-L331 to N14-L340, N14-C102):

- `at = "none"` in a `[[refuse]]` entry expects `span: null` (10.1, spans of findings outside a source file).
- `[[unproved]]` entries, each `{ row = "<claim row id>", what = "<reason>" }`: the run must hold a claim row of that id with outcome `unproved` and that reason (`missing_fact <part>.<key>`, ..). An `unproved` row has no code; a case may hold `[[unproved]]` entries and no `[[refuse]]` entry.
- `hold_lock = true`: the runner holds the advisory lock on `lithos.lock.lck` for the run (the `M00109 lock_busy` case; it waits the real 30 s).
- `fixture_build = "<command>"`: a committed standard-library Python script, run before the verb, that writes the fixtures whose content holds K8 hashes (`self_hash`, `request_hash`, a `[packages]` hash, a blob's citing hash). It computes them from 4.8 on its own and never calls the toolchain under test. A case with `fixture_build` is full.
- `prep = ["init"]` (differential cases): the runner runs each listed `lithos` verb in `a/` and in `b/` before `check`.
- `tier` is legal in a full case (the runner writes the product version from it).
- A full qualified case `<code>_<slug>__<qualifier>` satisfies the registry for its code; the unqualified directory is then not required.
- The minimal producer fixture is `conformance/lithos/_fixtures/producer_min/`: one `derived feldspar-stats(..)` request and one pinned `[engines]` line per gated host.
- Differential rules. Edit (a) renames exactly the unit aliases, kinds and typestates the workspace's own sources declare, never a std, package or board-supplied name; a rename case whose `a/` declares none is invalid, so the quartzite rename case runs on the G.1 workspace (`qz_g1_rename`). Edit (b) deletes inline claim rows only (`require`, `expect`, galena `property`, and `proves` / `proved_by` clauses with their proof carries); a keyworded row stays, since it exports an `Obligation@1` carry other members read. The artifact of a member with no `[build]` line is the canonical body of every carry `lithos check` publishes for it. A differential case stays a stub until its `a/` workspace passes `lithos check`.


- the refuse run emits, for each `[[refuse]]` entry, exactly one diagnostic with that code whose span starts at `at`, whose message contains every `message_contains` entry and whose witness fields equal `witness`; emits no other diagnostic of severity `error` or `report` except codes listed in `also_allow` or `accept.allow` (notes are ignored); and exits by the code's exit class (10.1, Exit codes);
- the accept run emits no diagnostic with any code of the `[[refuse]]` entries, and every other `error` or `report` code it emits is listed in `accept.allow`.

A report case passes when the records of the verb's `--format json` stream, with the dated fields masked (`as_of`, `vcs_revision`, `lock_hash`, wall times), equal `expect_<verb>.json` (the form a shared workspace case uses); `expect_report.txt` is a first-party golden of the text form, kept for readers and compared by no gate, because the text layout is shown and not defined (decision N14-L328); a report case without `expect.toml` runs `lithos check`. A shared workspace case runs, on a fresh copy of `ws/` with `fixtures/` copied in, the verb of each `expect_<verb>.json` it holds (`derive` first, then `check`, then any other by name), then `build`, then the stanza's `[run]`; it passes when the stanza passes as a slice case and each stream equals its file with the dated fields masked, on each gated host gate 4 runs it on (one file serves both hosts, 11.14; 11.15); each `edit_<n>/` is a slice case run on a fresh copy of `ws/` with its patch applied.

A differential case runs one `lithos` verb in v0: `lithos check` in `a/` and in `b/`, which publishes the carries the builds read (lithos 10.1, Scheduling; its exit must be 0 and its stream is not compared; decision N14-L78). Then, for each member of the case workspace, in manifest order, the runner runs that product's build in `a/` and in `b/` (`qz build <variant>` with the `<variant>` of `[run].verb`, `gln build`, or for a non-executing member its entry of the `[build]` table), and the case passes by the comparison its `edit` selects (CANON K80 Conformance); a difference is printed as `R26345 erasure_violated`. A defect case passes when the refuse run of the fault-injected test build emits the case's code. A slice case passes when its exit equals `exit`, each `[[ledger]]` and `[[diagnostic]]` entry matches the run's record stream with the dated fields masked, and the run emits no `error` or `report` diagnostic no entry matches (lithos 14.5.6). For a slice or shared case the runner makes the scratch workspace a git repository with one commit of its files before `build` (10.1 `lithos init` needs a clone).

## How a card maps to a case

Each product's cards file keeps one stanza per case and the sources beside it; the conformance author copies them into the case directory without editing:

| Product | Stanza | `refuse/` sources | `accept/` sources | Carries and shared fixtures | Case path |
|---|---|---|---|---|---|
| quartzite | the `toml` fence after each card of Parts A, B, C | the fence headed "Naive quartzite" or "Refusing source" -> `refuse/src/main.qz` | the fence headed "Correct quartzite", or "Fix" applied to the refusing source -> `accept/src/main.qz` | the prelude `src/prelude.qz`, generated per workspace by the adaptation rule of the quartzite CARDS Prelude bullet, the fixture boards (`esc_a`, `esc_a_io`, `esc_f`, `chiller_a`) named by the `# board:` comments, and the fact files of `refuse/profile/` and `accept/profile/`, written once per product directory and copied into every workspace; `at` lines count from the first line of `main.qz` | `conformance/quartzite/<code>_<slug>/` |
| galena | the "Test stanza" fence of each card | the fence headed "Naive galena (`refuse/src/main.gln`)" | the fence headed "Correct galena (`accept/src/main.gln`)" | fixture carries under `refuse/carries/` and `accept/carries/`; the fabric fixture, the bus fixture `esc_f_bus` and the math fixture `esc_f_math` of the cards preamble under `conformance/galena/_fixtures/<name>/` | the stanza's heading path |
| cuprite | the `toml` fence of each case, path in its `# case:` comment | the fences headed `refuse/src/<file>` | the fences headed `accept/src/<file>` | the fixture packages under `conformance/cuprite/_fixtures/pkgs/` and the generated `use` head of the cuprite cards preamble (`at` lines count from the first line of the fence, the head not counted); `refuse/carries/carries.toml` and `accept/carries/carries.toml` blocks become `carries.toml` | the `# case:` path |
| hematite | the `toml` fence of each case, path in its `# case:` comment; report cases in section 3 | the fences headed `refuse/src/t.hem` | the fences headed `accept/src/t.hem` | the fixture packages listed at the head of the file, pinned in every case workspace; `refuse/carries:` and `accept/carries:` TOML blocks become `carries.toml` | the `# case:` path; report cases `conformance/hematite/reports/<name>/` |
| fluorite | the `toml` fence of each case, path in its `# case:` comment | the fences headed `refuse/src/<file>` | the fences headed `accept/src/<file>` | the `std@fixture` package at the head of the file; `refuse/carries:` and `accept/carries:` TOML blocks become `carries.toml` | the `# case:` path |

Shared fixtures of one product are written once under `conformance/<product>/_fixtures/<name>/` and copied into every case that names them (a workspace package fixture, `esc_f_bus` or `esc_f_math`: every case whose source `use`s it): the galena fabric fixture, bus fixture `esc_f_bus` and math fixture `esc_f_math` (all defined in the galena cards preamble), the quartzite fixture boards (the quartzite prelude is generated per workspace), the hematite and fluorite fixture packages, the cuprite fixture packages, KiCad files and `esc_a` example workspace, and the quartzite G.0 board fixtures and G.1 workspace. A directory whose name starts with `_` is never a case: `tools/conformance_lint.py`, `tools/cards.py check` and the runner skip it.

A carry fixture is one of three forms, all admitted: a full `.lart` file (authoritative), a `.json` file holding the carry's `canonical_body` projection, or one `carries.toml` with one inline table per carry naming its fields; the runner expands the shorter forms to `.lart` with computed hashes (`computed_from: []` unless the table names it) before the run, and a field the kind's schema does not hold fails the case as a fixture error, never as a pass. A `facet_<name>` key is not a carry fixture either: it is a fixture part facet, read as the product's cards preamble says (cuprite, hematite). A `proofs` key is not a carry fixture: the runner writes no `Proof@1` file for it, and the case's runs use the test build of the tool (defect case, above), which hands each record to the ledger join as the proof a fixture proving stage of that `check` run returns for the prover of the row the record's `proves` names, a prover the workspace does not hold (CANON K33), as a `Proof@1` of that row, with `method: proved`, `premises: []`, `leaves: []` and no `inputs`, which no CANON K32 re-hash reads; a record whose `proves` is `galena:<module>.<inst>.off_check` (the off-proof of the `std.half_bridge` instance `<inst>` of `<module>`, galena 6.10) is read by galena's checker in place of running it, and its `outcome` is `proved`, `refuted` or `unproved:<reason>`, with `<reason>` a reason word of the closed list of lithos 2.4 written without an argument; for every other `proves` the only `outcome` is `proved` and any other value is a fixture error (decision N14-L644); the stage takes its records from the runner only, never from a file of the workspace; in a case workspace with no cuprite source for the board it also stands for cuprite's inline discharge of a CU-B2 row 1 proof's `clock_present` premise (cuprite 7.3, CANON K4, K37); the release tool has no such stage, and an implementation without it reports those cases as `uncased`, never as a pass.

Every bug-class card (the six-part quartzite form or the B-card form of the other products: title, evidence, naive form, refused form with `<code> <slug>`, correct form, why) carries its case; every other code carries a three-line card (rule, refusing line, fixing line) (D_ratify 9.2). `tools/cards.py check` (run as `python3 -I`) fails CI on a card with no case directory or a case with no card.

## Coverage of the registry

The registry build fails if a registered code has no case directory (`tools/conformance_lint.py`, run as `python3 -I`). A case is `full` or a `stub` (schema, above). Stubs are generated, never hand-written (the named K80 clause cases and differential cases are written by hand as `status = "stub"` stanzas with `card.md`; a report case is a stub while it has no `expect_report.txt`; `R26345 erasure_violated` has no unqualified case directory, and the lint counts its `__<fault>` and `differential/` cases): `tools/case_stub.py <registry dir> <conformance dir>` (run as `python3 -I`; deterministic, codes in ascending order, idempotent, never touches a directory that holds a `refuse/`) writes, for every registered code with no case directory, `conformance/<dir>/<code>_<slug>/` (`<dir>` by directory rules 1 and 2; one directory per emitter for a role code) holding `expect.toml` (`schema = 1`, `kind = "diagnostic"` (`"defect"` for a code whose CODES row says its trigger is a defect of the tool), `status = "stub"`, `code`, `slug`, `stage` = the first digit of the code, `emitter`, `tier`, `section` = the defining section of the registry row, `message_contains = []`) and `card.md` (three lines: the code and slug; the registry row's trigger; its fix-it). The task that implements the check a code belongs to converts its stubs to `full` with the compiler in hand (14.3: no task is done while a code it owns that a slice output, an example or a card stanza raises is a stub). A toolchain release may ship stubs only for codes no slice output, example or card stanza raises; it lists them as `uncased` in its change report with their count, and a code may stay `uncased` for at most one toolchain release after its emitter ships. `tools/conformance_lint.py` prints the three counts (`full`, `stub`, missing) and fails on missing, on a stub whose code a card stanza names, and on a stanza whose `stage` is not the code's first digit. `tools/conformance_lint.py` prints the `full`, `stub` and missing counts per code letter and is their only authority (no count is restated here), and the error-code index (`CODES.md` and `lithos explain`) is generated from the registry and the case tree. A code a role emits gets one case per product that can fill the role (CANON K3). The reserved tuning numbers (family 507 of the `T` block, 50701 to 50711) have no case until they are assigned. A case is the smallest workspace that triggers the code; a reviewer rejects a refusing source over 40 lines unless its card says why. Cases of codes that need state beyond source use fixtures, never scripts: a ledger store (`refuse/store/`, the `T503xx` codes), a held lock file (`refuse/store/HEAD.lck`, `T50305 bench_ledger_append_conflict`), a lock fixture (`lithos.lock`, the `M` lock codes), or a date (`--as-of`, `T50208 cal_expired`, `T50307 bench_ledger_clock_behind`). The runner executes nothing from a case directory except the case's `build` command line (schema, above), in the scratch copy.

The `T` block this chapter owns (11.5) has these cases (all under `conformance/lithos/` unless the code is product-emitted):

| Code | Verb and arguments | Refusing fixture | Fix |
|---|---|---|---|
| `T10101 skip_unwaived` | `check` | `test t skip { .. }` | `skip assumed(slug, because: "..", expires: "..")` |
| `T10102 unnamed_expect` | `check` | an unnamed `expect` | name it |
| `T10103 test_unbounded` | `check` | a temporal test with no bound | add `duration` |
| `T10104 suite_flag_widens` | `test --suite nightly --level bench` (the `--suite` verb is v0.5, 11.4; the case ships with it) | a suite `nightly` with `levels: [sim, twin]` | drop the flag, or add `bench` to the suite's `levels` |
| `T20101 fault_not_in_class` to `T20105 fault_unlabelled`, `T20201 port_rate_mismatch` | `check` | the program column of the 11.5 table | the fix-it of the row |
| `T20202 commit_point_missing` | `check` | product cases only (the emitter is the product that owns the timer, 11.5): [quartzite](../../quartzite/cards/CARDS.md), [galena](../../galena/cards/CARDS.md) | `commit at <event>` |
| `T50101 level_cannot_run` to `T50103 case_point_unestablished` | `check` | the program column of the 11.5 table | the fix-it of the row |
| `T50201 level_order` | `test --level bench` | a bench run with no passing twin result in `carries/` | add the passing twin result |
| `T50202 level_not_satisfied`, `T50203 twin_form_unsatisfied` | `check --release` | a required test met at the wrong level or form | add the result at the named level |
| `T50204 bench_image_mismatch`, `T50214 bench_procedure_stale` | `check --release` | a `bench_result` fixture for another image, or a step entry whose `step_key` differs (probe set changed) | the matching fixture |
| `T50205 bench_no_wdt_freeze` | `test --level bench` | a part facet with no `wdt_freeze` and an option-byte watchdog | a software-started watchdog |
| `T50206 sample_insufficient` | `check --release` | a population claim named by a required bench test | drop the claim from the required tests |
| `T50207 twin_disagreement` | `check` | a twin and a bench result that disagree inside `.wc` (level `report`) | matching results |
| `T50208 cal_expired` | `check --release --as-of <date>` | an instrument whose `cal` window ends before the reading | an instrument in calibration |
| `T50209 rev_netlist_changed`, `T50210 site_unresolved` | `check --release` | a netlist edit under a benched `@rev`; a waiver on a vanished site | `rev c`; remap the site |
| `T50211 retest_limit`, `T50212 serial_nonconforming` | `check --release` | three retest dispositions; a nonconforming serial with a `fail` entry; 3 of 10 serials excluded, all passing | two retests; a counted `assume(serial_nonconforming, ..)` per serial |
| `T50213 rig_undeclared` | `bench import --rig bench9` | no `rig bench9` declaration | declare the rig |
| `T50301 custody_missing` | `bench import` | a sheet whose operator is not the key's manifest name | the matching operator |
| `T50302 bench_ledger_unresolved` to `T50307 bench_ledger_clock_behind` | `check --release`, `bench import --submit` | a store fixture missing an entry, behind, diverged, locked, with a bad `supersedes` link, or with a head dated after the clock | the consistent store |
| `T50401 cosim_algebraic_loop`, `T50402 fidelity_too_low` | `check` | the 11.5 examples | the fix-it of the row |
| `T50403 induced_delay_exceeded` | `check` | product cases only (the emitter is the product whose loop it is, 11.5): quartzite (galena emits none, galena 6.9) | as the cards state |
| `T50405 fidelity_requirement_unmet` to `T50407 b2b_mismatch`, `T50805 lowering_field_missing` | `check` | the galena cases where galena emits the code ([galena](../../galena/cards/CARDS.md)) and one runner case each (Runner stanzas, below) | as the stanzas state |
| `T50404 residual_open_at_level` | `test --level twin` | an open `sim` residual on the chain | the closing `sim` result |
| `T50501 sim_obligation_open`, `T50502 compliance_test_unmeasured` | `check --release` | an open `sim_obligations` entry; a compliance rule closed by a document row | the covering result; a bench result |
| `T50601 validation_overlaps_fit` to `T50603 spent_data_leak` | `check` | a fit validated on its own or a spent trace; a dirty-workspace fit | a held-out trace; a committed fit |
| `T50801 replay_closed_loop` to `T50804 engine_unpinned_for_retire` | `check --release` | replay rows breaking each rule of [quartzite s28](../../quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md), Capture and replay | a conforming replay row |

## Runner stanzas

Three of the four `T` codes of the `T50405 fidelity_requirement_unmet` row above have one runner case each under `conformance/lithos/`, written here. Each starts from the slice workspace ([lithos 14.5.2](../14_implementation_plan/14_5_first_vertical_slice.md), state of out_1), so `at` names `firmware/esc.qz` or `firmware/tests/current_step.qz` relative to `refuse/`. `T50406 within_across_resampler` has its galena case only. Result fixtures are sealed `TestResult@2` carries in `carries/` (operator `slice`, `expires: 2099-12-31`, 14.5.5). Every refuse and accept run also prints the three open rows of out_1 (`C53723 regen_latency_unproved`, `C53905 thermal_intent_unproved`, `R26301 export_unproved`, all level `report`), so each stanza allows them.

refuse: `firmware/esc.qz` line 43 reads `.. evidence current_step at fidelity covers [dead_time_distortion] proves cuprite:esc_a.bridge_a.phase_limit;` in place of `evidence i_bound_sweep`, and `carries/` holds the out_5 result of `current_step` (level `sim`, backend `host`, fidelity `avg@50us/fit0`) with `omits: [dead_time_distortion]` (the averaged rung models no dead time). accept: the same line with `evidence current_step` and no fidelity clause.

```toml
# case: conformance/lithos/T50405_fidelity_requirement_unmet/
schema = 1
code = "T50405"
slug = "fidelity_requirement_unmet"
emitter = "runner"
stage = 5
also_allow = ["C53723", "C53905", "R26301"]
[[refuse]]
at = "firmware/esc.qz:43:90"
message_contains = ["current_step", "dead_time_distortion"]
witness = {}
[accept]
allow = ["C53723", "C53905", "R26301"]
```

refuse: the tour workspace plus `firmware/tests/imu_loop.qz` holding the 11.5 `cosim imu_loop` listing (line 4 is `world.rate -> resample(.zoh) -> imu.rate;`) and a `twin` result fixture of `imu_hang_recovers` whose `compares[]` entry is `b2b within(rel_eps)` on `imu.rate` against the `sim` reference (the observable crosses the resampler). accept: the same fixture with the compare on `world.rate` (one rate). The tour prints no open row, so nothing is allowed.

```toml
# case: conformance/lithos/T50406_within_across_resampler/
schema = 1
code = "T50406"
slug = "within_across_resampler"
emitter = "runner"
stage = 5
[[refuse]]
at = "firmware/tests/imu_loop.qz:4:5"
message_contains = ["resampler", "world.rate -> imu.rate"]
witness = {}
[accept]
allow = []
```

refuse: `carries/` holds the out_5 `sim` result of `current_step` and a `twin` result (backend `target(stm32g474)`) whose `compares[]` entry `b2b bitexact` on `i_dq` against that reference records the first difference at step 412 (`i_dq` is fixed point, so the mode is `bitexact`, quartzite s28). accept: the same `twin` result with a zero-mismatch compare.

```toml
# case: conformance/lithos/T50407_b2b_mismatch/
schema = 1
code = "T50407"
slug = "b2b_mismatch"
emitter = "runner"
stage = 5
also_allow = ["C53723", "C53905", "R26301"]
[[refuse]]
at = "firmware/tests/current_step.qz:1:1"
message_contains = ["i_dq", "bitexact", "412"]
witness = {}
[accept]
allow = ["C53723", "C53905", "R26301"]
```

refuse: `carries/` holds a `twin` result of `current_step` (backend `target(stm32g474)`) whose recorded `LoweringManifest@1` for `esc.release` has an `fp_env` with no `libm` member (CANON K19). accept: the same result with the complete manifest. The span is the variant line the manifest belongs to.

```toml
# case: conformance/lithos/T50805_lowering_field_missing/
schema = 1
code = "T50805"
slug = "lowering_field_missing"
emitter = "runner"
stage = 5
also_allow = ["C53723", "C53905", "R26301"]
[[refuse]]
at = "firmware/esc.qz:55:1"
message_contains = ["esc.release", "fp_env.libm"]
witness = {}
[accept]
allow = ["C53723", "C53905", "R26301"]
```

The release-ladder codes this chapter owns (11.10, emitter `kernel(ledger_join)`) and `R25315 unit_alias_collision` (a kernel type-spine code a `unit` line meets, [3. Syntax](../03_syntax/README.md) 3.3) have these cases, under `conformance/lithos/`. The three release cases start from the workspace of the 11.10 example (`gating_debt 0.37`, two open `bench(motor_article)` terms `dead_time_distortion` and `offset_drift`):

| Code | Verb and arguments | Refusing fixture | Fix |
|---|---|---|---|
| `R26342 gating_debt_exceeded` | `check --release` | the 11.10 workspace with both bench terms listed in `residuals_closed_except [..]` under `policy { waivers: 2 }` and `envelope { max_hil_debt: 0.30 }`; the excepted terms keep their debt (CANON K35), so `gating_debt 0.37 > 0.30` | `envelope { max_hil_debt: 0.50 }` |
| `R26343 residual_open_at_release` | `check --release` | the 11.10 workspace as printed: both bench terms open and not listed in `residuals_closed_except` | a passing `bench(motor_article)` result in `carries/` that closes both terms |
| `R26344 waiver_ceiling_exceeded` | `check --release` | the 11.10 workspace with both bench terms listed in `residuals_closed_except [..]` under `policy { waivers: 1 }` | `policy { waivers: 2 }` |
| `R25315 unit_alias_collision` | `check` | a `.qz` module with `unit dps = deg/s;` and a second `unit dps = rad/s;` in the same scope | rename the second alias (`unit dps_rad = rad/s;`) |

## Cards that do not conform

None (decisions N14-L40, N14-S22): every case directory receives exactly one stanza; a cards file that needs another product's case cites its path. The hematite report cases `walkway_splice`, `washer_engagement`, `pin_wear` and `section_15_examples` are admitted as written: a report case without `expect.toml` runs `lithos check`.

