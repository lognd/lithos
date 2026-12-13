# 1.7 Starting a new design

Up: [chapter 1 index](README.md) | Prev: [1.6 Bringing a project in](1_6_bringing_a_project_in.md) | Next: [chapter 2](../02_boundaries/README.md)

For a team with a napkin sketch and no parts. Nothing on this page is refused by plain `lithos check`, except an obligation whose proving unit exists and returns no proof for it ([lithos 10.1](../10_tools/10_1_lithos_cli.md), Workspace check, step 3: prove it, or name the unit that will); every "not final" form is refused by `lithos check --release`, so the list of what is still open on any date is the refusal list of `lithos check --release --readonly`.

## The first five minutes

```text
git init esc && cd esc
lithos init                 # writes .gitattributes, .gitignore and, because there is none, the smallest lithos.toml ([toolchain] filled in)
lithos init --member board --product cuprite   # board/lithos.toml, "board" in members, [cuprite] version
mkdir -p pkgs/lib.generic   # the two facets First board reads ship only as fixtures (cuprite 7.3b): copy them once
$EDITOR pkgs/lib.generic/lithos.toml pkgs/lib.generic/generic.cupp   # [package] name = "lib.generic", version = "0.1", products = ["cuprite"] (10.2); the facets led_green_0603 and hdr_2p, typed from their cuprite 7.3b listings; no docs/ file is needed: a `document` whose file is absent or whose sha256 does not match (the listing abbreviates it) leaves the facet without a document, so its rows grade as authored rows do (cuprite 7.3b, Header) and the board still checks
$EDITOR lithos.toml         # add the table [dependencies] with "lib.generic" = { version = "0.1", path = "pkgs/lib.generic" }
lithos update lib.generic   # pins the package directory in lithos.lock (10.1)
$EDITOR board/esc.cup       # start from cuprite 7.19 First board (ambient, derating, power_mode, a port, parts, nets), then grow it with the forms below
lithos check                # exit 0: rows print with grade sketch; open obligations print as reports
```

The first errors and the change that clears each are [lithos 10.1](../10_tools/10_1_lithos_cli.md), First errors.

## The forms for "not known yet"

| What is unknown | Write | Grade until fixed | Owning section |
|---|---|---|---|
| the board's environment | `ambient { temp: .. source ".." }`, `derating: none;` and one `power_mode` (all three required, `C53110 board_declaration_missing`) | -- | cuprite 7.3, 7.19 |
| a power source | `part s24: Supply { v: 24Vdc +/- 10%, i: auto }` | `sketch` | cuprite 7.12 |
| a part of any other class | `part q[6]: generic.fet { vds: >= 40V, rds_on: <= 5mohm }` | `sketch` | cuprite 7.3 |
| one of several known parts, one package | `part u1: any_of(a, b);` | by the intersection | cuprite 7.12 |
| a mechanical dimension | `dist(floor): 25mm..=35mm` | `sketch`; the report prints where each claim holds | hematite 4.11 |
| a pump | `sizing: { head: >= 20kPa, flow: >= 0.1[L/s] }` | `sketch` | fluorite 3.2 |
| a cooling design | a `demand` with no `refines` | `unspecified`; the `temp_assumed` and `part_temp` rows it would prove stay open obligations (reason `no_prover`, a report) until a net `refines` it (decision N14-L227) | fluorite 3, lithos 4.6 |
| an FPGA block body | `impl todo;` | `contract` | galena 6.4 |
| a board another team owns | a board with ports and `todo;` | `contract` | cuprite 7.2 |
| a firmware task | leave the task and its `run` line out (quartzite has no `todo` body), and write each row it will prove with `proved_by quartzite:<program>.<task>`: the task unit is absent, so the row is `unproved: no_prover(..)` and reports | open obligation (report) | quartzite s20.1, lithos 4.6 |
| a firmware budget | `budget auto` | `sketch` | quartzite s27.1 |
| any guessed number | `8[W/(m^2*K)] assumed(placeholder, because: "napkin", expires: "2027-03-01")` | `sketch` | lithos 4.6 |
| a prover not written yet | write the row with `proved_by` naming the unit that will prove it; it prints as an open obligation while that unit is not in the workspace, or while the test result it needs has not run | report in `check`, refused at release; an error once the unit exists and returns no proof | lithos 4.6, 10.1 |

`Supply` is the cuprite kind of a power source with no part behind it (`Demand` before decision N14-S7); it is not fluorite's `demand`, which is what a system must do before a `flownet` refines it. A part that is not a power source is never a `Supply`: it is `generic.<class>`.

Six words that are not the same: `sketch` (not finished; refused at release), `placeholder` (a guessed value; makes its readers `sketch`), `assumed` (a waiver, an inline authored fact or a premise; printed with its cause), `estimated` (a model or producer result nobody rechecked), the view tag `est` (where a printed number came from; not a grade), and `temp_assumed` (an obligation row: the name says what cuprite assumes while it computes the loss; the row ends `proved` or refused).

## Order of work

1. System. One cuprite `system` (cuprite 7.2) with a stub board per board (`todo;`), the galena `interface` if there is an FPGA, a hematite assembly of primitives with interval relations, a fluorite `demand`. Check: mates and port bands.
2. A stand-in board `rev p0`: the MCU facet (the one part that must be picked first, because firmware binds its pins), `generic.<class>` for everything else, the sense chains, the bridge and the `plant`. Firmware binds `@p0` and runs `lithos test --level sim` against the plant from the first week; it moves to `@r1` by editing one `use` line.
3. Obligation rows early. Write `temp_assumed`, `hard_fault`, `duty_max`, `part_temp` and the bridge's `phase_limit` export as soon as the limit is known. They print as open obligations while their proving unit is absent or its test has not run (name the unit, `proved_by quartzite:<program>.<task>`, before you write it); once the unit exists and returns no proof the row is an error (lithos 10.1); an open row is never a reason to delay writing it, and never a reason to delete it.
4. Alternatives. Same package: `any_of`. Different package or topology: two `board` blocks over one `module`, or two branches compared with `lithos diff <rev_a> <rev_b>`. lithos keeps no trade-study record; delete the loser before the freeze.
5. Refinement. Replace each row of the table above in place: a facet name for `generic.<class>`, `+/-` for an interval, a sourced value for a placeholder, a body for `todo`. No structure changes; `lithos impact` (toolchain 0.2) lists what each replacement stales.
6. Freeze. `lithos check --release` is clean; `lithos lock cuprite:<board>@<rev>` (its `board_netlist`) and the exported carries of the other products ([lithos 10.1a](../10_tools/10_1_lithos_cli.md)), committed; the release record binds the lock by `lock_hash`, and `lithos.lock` at `vcs_revision` names what was frozen.

## What crosses disciplines by itself, and what does not (v0)

| Change | Propagates by staleness to | Does not reach |
|---|---|---|
| heatsink or pad (hematite) | `conductances` -> thermal proofs -> the board's `temp_assumed` rows | part ratings (E7 is v0.5) |
| board thickness, outline, heights (cuprite `mech { }`) | stacks, clearances, heat paths, thermal proofs | the layout (compared in v0 by the `layout: kicad_pcb(..)` comparison, cuprite 7.20) |
| part loss or ambient (cuprite) | the `temp_assumed` row -> thermal proofs | -- |
| firmware current limit, motor | the `phase_limit` export -> the `dissipation` validity box -> `temp_assumed` | the loss number itself: re-source the band by hand |
| timer, dead time, ADC timing (firmware or fabric) | `Register@1` -> `duty_max_allowed` -> the K2 and K6 rows (the CLI re-runs readers until no carry changes, lithos 10.1 Scheduling) | -- |
| enclosure envelope (hematite `mech_intent`) | nothing in v0; write the stack claim on the hematite side | the board (v0.5) |

## What lithos does not hold

Requirements documents (a claim cites its origin in `source`; `#[trace]` ids are v0.5; the document is not pinned or checked for completeness), trade-study records, review sign-off (the commit is the record, decision Q104), system-level budget splits (ordinary `require` rows with authored limits), schedules, cost. On a parked branch whose dated items lapsed, read design findings with `lithos check --readonly --as-of <date>` and renew in one reviewed edit.

Up: [chapter 1 index](README.md) | Prev: [1.6 Bringing a project in](1_6_bringing_a_project_in.md) | Next: [chapter 2](../02_boundaries/README.md)
