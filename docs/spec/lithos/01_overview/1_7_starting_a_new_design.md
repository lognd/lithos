# 1.7 Starting a new design

Status: current

Up: [chapter 1 index](README.md) | Prev: [1.6 Bringing a project in](1_6_bringing_a_project_in.md) | Next: [chapter 2](../02_boundaries/README.md)

For a team with a napkin sketch and no parts. Nothing on this page is refused by plain `lithos check`, except an obligation whose proving unit exists and returns no proof for it ([lithos 10.1](../10_tools/10_1_lithos_cli.md), Workspace check, step 3: prove it, or name the unit that will); every "not final" form is refused by `lithos check --release`, so the list of what is still open on any date is the refusal list of `lithos check --release --readonly`.

## What exists today

Read this before typing a command (decision N14-M230).

- **No toolchain has been released.** There is no archive to download and no install step. The repository holds the specification, the conformance corpus and a Rust workspace of the toolchain 0.1 crates. Built from that tree, `qz check` and `qz build` run on `examples/blinky` for a subset of quartzite; the `lithos` and `cup` binaries are scaffolds, and no `gln`, `hem` or `flu` crate exists. Every command and every "expected output" on this page is what the specification requires of toolchain 0.1 (cuprite, quartzite) or 0.2 (galena, hematite, fluorite); none was produced by a run.
- **Hosts.** The planned hosts are x86_64-linux (gated), aarch64-macos (supported, not a gate, decision N14-M237), and x86_64-windows for build, flash and `sim` with no bit-identity promise (1.6). WSL2 is not a host.
- **FPGA.** Galena v0 targets the Lattice ECP5 open flow only, on the Lattice kit boards its specification names; Yosys, nextpnr and `ecppack` are tools the user installs. No other vendor, and no soft CPU (firmware running on a processor built in the fabric), is in any tier before v1.
- **Parts.** No general part library ships. v0 is to ship first-party facets and part profiles, authored from datasheets at grade `authored`, for three MCUs (the STM32G4 part of the `stm32g4` fixture, `stm32g474ceu6` in the 14.5 slice; one STM32G0 part; ATmega328P) and the two kit boards `cuprite:kit.lattice.ecp5_evn@1` and `ice40up_brk@1`; RP2040 is first on the v0.5 list (decision N14-L398; orderable part numbers and stock are not checked here). For any other part a generator starts the facet or the register skeleton from a vendor file the user supplies (1.6). An example reads fixture facets, which a user copies or types into a package of the workspace (below).

## The first five minutes

Since 1.0: [22. The command `lithos`](../../quartzite/1.0/22_the_command.md) goes before this text.

Not runnable today: the `lithos` binary is a stub that exits 3, so no command in this block can be typed yet. It shows the sequence toolchain 0.1 is specified to accept.

```text
git init esc && cd esc
lithos init                 # writes .gitattributes, .gitignore and, because there is none, the smallest lithos.toml ([toolchain] filled in)
lithos init --member board --product cuprite   # board/ and "board" in members; no member lithos.toml and no [cuprite] table (10.2, Members)
mkdir -p pkgs/lib.generic   # the two facets First board reads are fixtures (cuprite 7.3b); step A, below
$EDITOR pkgs/lib.generic/lithos.toml pkgs/lib.generic/facets.cupp   # step A, below
$EDITOR lithos.toml         # add the table [dependencies] with "lib.generic" = { version = "0.1", path = "pkgs/lib.generic" }
lithos update lib.generic   # pins the package directory in lithos.lock (10.1)
$EDITOR board/esc.cup       # start from cuprite 7.19 First board (boundary, derating, layout, power_mode, a port, parts, nets), then grow it with the forms below
lithos check                # exit 0: rows print with grade sketch; open obligations print as reports
```

Step A, the package `lib.generic`, in order:

1. Copy `conformance/cuprite/_fixtures/pkgs/lib.generic/facets.cupp` into `pkgs/lib.generic/`, or type the facets `led_green_0603` and `hdr_2p` from their cuprite 7.3b listings.
2. The fixture directory has no `lithos.toml`, so write one: `[package]` with `name = "lib.generic"`, `version = "0.1"`, `products = ["cuprite"]` (10.2).
3. No `docs/` file is needed. A `document` whose file is absent, or whose sha256 does not match (a listing abbreviates it), leaves the facet without a document, so its rows grade as authored rows do (cuprite 7.3b, Header) and the board still checks.

The first errors and the change that clears each are [lithos 10.1](../10_tools/10_1_lithos_cli.md), First errors.

## First three projects (decision N14-M231)

Each is one workspace: a git clone with a root `lithos.toml`, one member directory per product, and a `pkgs/` directory for facet packages. The source text of each project is printed complete in the product section named; this page gives what surrounds it. Nothing here has been run (What exists today).

The root manifest all three start from is the smallest manifest of [lithos 10.2](../10_tools/10_2_magnetite.md), which `lithos init` writes; `lithos init --member <dir> --product <product>` adds the member. A member directory writes no `lithos.toml`: its name is the directory name and its products follow from its source extensions (10.2, Members; decisions N14-L432, N14-L439). A package under `pkgs/` keeps its own.

**Project 1: an LED on a header (cuprite, toolchain 0.1).** Source: [cuprite 7.19, First board](../../cuprite/7_19_complete_example.md#first-board).

```text
led/
  lithos.toml                  edition, [workspace] members = ["board"], [toolchain], [dependencies], [policy]
  board/blink.cup              the First board listing
  pkgs/lib.generic/lithos.toml [package] name = "lib.generic", version = "0.1", products = ["cuprite"]
  pkgs/lib.generic/facets.cupp    the facets led_green_0603 and hdr_2p, from the fixture file or their cuprite 7.3b listings
```

Root manifest addition: `[dependencies]` with `"lib.generic" = { version = "0.1", path = "pkgs/lib.generic" }`, then `lithos update lib.generic`. Cuprite 7.3b names `conformance/cuprite/_fixtures/pkgs/lib.generic` as the fixture package; it holds one file, `facets.cupp`, with the two facets and no `lithos.toml`. Expected from `lithos check` (the result table of 7.19): exit 0; `require led_current` proved at grade `sketch` (LED current `7.3mA..=10.6mA`, at most 15 mA), `C50601 current_rating` proved for `d1` and `unproved: missing_fact <r1.ratings.p>` on `r1` (a generic spec bounds no power rating), E1 to E4 and E15 pass. Expected from `lithos check --release`: refused with `R26308 sketch_at_release` on `r1`; the listing writes `layout: none source ".."`, so no layout row is due and `C53602 layout_unchecked` does not fire.

**Project 2: a blinking LED (quartzite on a cuprite board, toolchain 0.1).** Source: the program G.0c of [quartzite appendix G.0](../../quartzite/08_appendices/app_g_worked_examples.md#g0-the-smallest-programs-v0) and its board `cuprite:blinky@r1`.

```text
blink/
  lithos.toml                  as project 1, members = ["board", "fw"]
  board/blinky.cup             the board blinky rev r1
  fw/blink.qz                  the G.0c listing
  pkgs/..                      the package holding the MCU facet the board reads
```

A firmware program always reads a board: its first line is `use cuprite:<board>@<rev>.board_netlist as board;`, so project 2 is two members. The board source is not printed as a listing in this edition: G.0 defines `cuprite:blinky@r1` in one paragraph and names the fixture `conformance/quartzite/_fixtures/blinky_r1/`, which is not in the repository today (the report cases `conformance/quartzite/reports/g0a`, `g0b`, `g0c` are). Until the quartzite appendix prints the board, project 2 cannot be typed from this specification alone as G.0c; the blink that can be is program 1 of [quartzite First programs](../../quartzite/00_front/01_first_programs.md), which runs on `sensor_board` rev b, a board whose full source is printed ([cuprite 7.19](../../cuprite/7_19_complete_example.md#sensor-board)): the same layout with `board/sensor_board.cup` and that listing as `fw/blink.qz`. Expected from the build report, as G.0c states it: `runtime: tick, 1 level, monitor, supervision`; byte figures there are illustrative.

**Project 3: one chip on one heatsink (fluorite, toolchain 0.2).** Source: [fluorite 8.0](../../fluorite/FLUORITE_SPEC_part2.md). It imports nothing, so it needs no `pkgs/` and no `[dependencies]`.

```text
cool/
  lithos.toml                  the smallest manifest, members = ["cool"]
  cool/chip_check.flu          the 8.0 listing
```

Expected from `lithos check`, as 8.0 derives it by hand: exit 0 and one row, `keep.hold  proved grade=assumed [authored]  chip 52.1degC <= 85degC (on, temp_amb 40degC)` (the sink conductance is `5/12` W/K, from 2.4 K/W; 40 + 5 / (5/12) = 52 exactly, and the kernel rounds the conductance down, so the enclosure ends a rounding step above 52 and prints as 52.1degC, because every printed number rounds toward the refuting side: [lithos 00_README](../00_README.md), Conventions), no diagnostic. The print form is lithos 4.6, Print form.

The first files of the other two products: [hematite 15.0](../../hematite/HEMATITE_SPEC_part2.md) (a block with a hole, a pin, one fit, one mass check; it reads fixture packages named there) and galena 6.0 (a blink on the kit board; that section is being added to the [galena specification](../../galena/README.md) and is cited here by number only).

## The forms for "not known yet"

| What is unknown | Write | Grade until fixed | Owning section |
|---|---|---|---|
| the board's environment | `boundary { temp_amb: .. source ".." }` (spelled `ambient { temp: .. }` before decision N14-C117), `derating: none;`, `layout: none source "..";` and one `power_mode` (all four required, `C53110 board_declaration_missing`) | -- | cuprite 7.3, 7.19 |
| a power source | `part s24: Supply { v: 24Vdc +/- 10%, i: auto }` | `sketch` | cuprite 7.12 |
| a part of any other class | `part q[6]: generic.fet { vds: >= 40V, rds_on: <= 5mohm }` | `sketch` | cuprite 7.3 |
| one of several known parts, one package | `part u1: any_of(a, b);` | by the intersection | cuprite 7.12 |
| a mechanical dimension | `dist(floor): 25mm..=35mm` | `sketch`; the report prints where each claim holds | hematite 4.11 |
| a pump | `sizing: { head: >= 20kPa, flow: >= 0.1[L/s] }` | `sketch` | fluorite 3.2 |
| a cooling design | a `demand` with no `refines` | `unspecified`; the `part_temp` rows it would prove (cuprite's were spelled `temp_assumed` before decision N14-C115) stay open obligations (reason `no_prover`, a report) until a net `refines` it (decision N14-L227) | fluorite 3, lithos 4.6 |
| an FPGA block body | `impl todo;` | `contract` | galena 6.4 |
| a board another team owns | a board with ports and `todo;` | `contract` | cuprite 7.2 |
| a firmware task | leave the task and its `run` line out (quartzite has no `todo` body), and write each row it will prove with `proved_by quartzite:<program>.<task>`: the task unit is absent, so the row is `unproved: no_prover(..)` and reports | open obligation (report) | quartzite s20.1, lithos 4.6 |
| a firmware budget | `budget auto` | `sketch` | quartzite s27.1 |
| firmware setup decisions (the `runtime` record, sensor and claim arguments) | under `#![profile(bringup)]` leave them out: the board profile's values are used; or `runtime { ..board.runtime }` | `sketch`; `--release` wants them written, and `lithos fix --decide` writes them (decision N14-L361, lithos 10.1) | quartzite s20.4, s27.5 |
| any guessed number | `8[W/(m^2*K)] assumed(placeholder, because: "napkin", expires: "2027-03-01")` | `sketch` | lithos 4.6 |
| a prover not written yet | write the row with `proved_by` naming the unit that will prove it; it prints as an open obligation while that unit is not in the workspace, or while the test result it needs has not run | report in `check`, refused at release; an error once the unit exists and returns no proof | lithos 4.6, 10.1 |

`Supply` is the cuprite kind of a power source with no part behind it (`Demand` before decision N14-S7); it is not fluorite's `demand`, which is what a system must do before a `flownet` refines it. A part that is not a power source is never a `Supply`: it is `generic.<class>`.

Five words that are not the same: `sketch` (not finished; refused at release), `placeholder` (a guessed value; makes its readers `sketch`), `assumed` (a waiver, an inline authored fact or a premise; printed with its cause), `estimated` (a model or producer result nobody rechecked), and the view tag `est` (where a printed number came from; not a grade). None of them is an outcome: a row ends `proved`, `refuted(..)` or `unproved: ..`, and these words say how much a `proved` is worth (lithos 4.6, Print form). The sixth word of earlier editions, the row keyword `temp_assumed`, is retired for `require part_temp` (decision N14-C115), which takes `assumed` out of a keyword.

## Order of work

1. System. One cuprite `system` (cuprite 7.2) with a stub board per board (`todo;`), the galena `interface` if there is an FPGA, a hematite assembly of primitives with interval relations, a fluorite `demand`. Check: mates and port bands.
2. A stand-in board `rev p0`: the MCU facet (the one part that must be picked first, because firmware binds its pins), `generic.<class>` for everything else, the sense chains, the bridge and the `plant`. Firmware binds `@p0` and runs `lithos test --level sim` against the plant from the first week; it moves to `@r1` by editing one `use` line.
3. Obligation rows early. Write the `part_temp`, `hard_fault` and `duty_max` rows and the bridge's `phase_limit` export as soon as the limit is known. They print as open obligations while their proving unit is absent or its test has not run (name the unit, `proved_by quartzite:<program>.<task>`, before you write it); once the unit exists and returns no proof the row is an error (lithos 10.1); an open row is never a reason to delay writing it, and never a reason to delete it.
4. Alternatives. Same package: `any_of`. Different package or topology: two `board` blocks over one `module`, or two branches compared with `lithos diff <rev_a> <rev_b>`. lithos keeps no trade-study record; delete the loser before the freeze.
5. Refinement. Replace each row of the table above in place: a facet name for `generic.<class>`, `+/-` for an interval, a sourced value for a placeholder, a body for `todo`. No structure changes; `lithos impact` (toolchain 0.2) lists what each replacement stales.
6. Freeze. `lithos check --release` is clean; `lithos lock cuprite:<board>@<rev>` (its `board_netlist`) and the exported carries of the other products ([lithos 10.1a](../10_tools/10_1_lithos_cli.md)), committed; the release record binds the lock by `lock_hash`, and `lithos.lock` at `vcs_revision` names what was frozen.

## What crosses disciplines by itself, and what does not (v0)

| Change | Propagates by staleness to | Does not reach |
|---|---|---|
| heatsink or pad (hematite) | `conductances` -> thermal proofs -> the board's `part_temp` rows | part ratings (E7 is v0.5) |
| board thickness, outline, heights (cuprite `mech { }`) | stacks, clearances, heat paths, thermal proofs | the layout (compared in v0 by the `layout: kicad_pcb(..)` comparison, cuprite 7.20) |
| part loss or ambient (cuprite) | the `part_temp` row -> thermal proofs | -- |
| firmware current limit, motor | the `phase_limit` export -> the `dissipation` validity box -> the `part_temp` rows | the loss number itself: re-source the band by hand |
| timer, dead time, ADC timing (firmware or fabric) | `Register@1` -> `duty_max_allowed` -> the K2 and K6 rows (the CLI re-runs readers until no carry changes, lithos 10.1 Scheduling) | -- |
| enclosure envelope (hematite `mech_intent`) | nothing in v0; write the stack claim on the hematite side | the board (v0.5) |

## What lithos does not hold

Requirements documents (a claim cites its origin in `source`; `#[trace]` ids are v0.5; the document is not pinned or checked for completeness), trade-study records, review sign-off (the commit is the record, decision Q104), system-level budget splits (ordinary `require` rows with authored limits), schedules, cost. On a parked branch whose dated items lapsed, read design findings with `lithos check --readonly --as-of <date>` and renew in one reviewed edit.

Up: [chapter 1 index](README.md) | Prev: [1.6 Bringing a project in](1_6_bringing_a_project_in.md) | Next: [chapter 2](../02_boundaries/README.md)
