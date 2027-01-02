# 7.12 Single-source netlist, Supply and select

Status: current

Up: [cuprite](README.md) | Prev: [7.11 Power budget by mode](7_11_power_budget_by_mode.md) | Next: [7.13 SPICE as a producer](7_13_spice_as_producer.md)

Cuprite source elaborates, with no search beyond pinned `select` queries, to one canonical flat netlist. Elaboration never stops on an incomplete design: an unpicked generic part, a `Supply` source with no part behind it, or an unresolved `select` grades the instance and every claim that reads it `sketch` (chapter 4, 4.6), and a release refuses any `sketch` row (`R26308 sketch_at_release`). Nothing is left nominal: a `sketch` claim is proved over the spec's whole band.

## Sketch first

A `Supply` is a source with no part behind it (its rows grade `sketch`, the grade of chapter 1, 1.5, refused at release; `sketch` is the grade of a design not finished yet; it is not an Arduino program), so a power tree can be checked before a regulator exists:

```cuprite
part s3v3: Supply { v: 3.3Vdc +/- 3%, i: auto }     // i: the summed load bands of the rail
rail v3v3 from s3v3 { u2.vdd, u2.vdda, u3.vdd }
```

A `Supply` has one output (named by the part) and its return is the board's only `ground`; a board with several grounds writes `Supply { v, i, ref: <ground> }`.

`i: auto` is the derived sum of the rail's load bands per power mode; the budget of 7.11 then states what any regulator must deliver. Replacing the `Supply` with a part changes the source, not the structure: the tree is still derived from ports and rails, so there is no second power graph.

Without a picker pack a generic part is resolved by hand: `part r_sda: <facet> { }` names a facet, or `lithos adopt cuprite:<board>@<rev>.r_sda.part_pick --by .. --because .. --expires .. --from <datasheet>` records a hand pick; a `generic.*` part with neither at `--release` is `R26308 sketch_at_release` naming the instance. A hand-adopted `part_pick` names the facet of the MPN it picked by hash, and the claims that read the part take their ratings from that facet; a pick with no facet hash leaves every claim that reads the part `sketch`. An adoption is per instance and expires (`--expires` is required and `lithos show --expiring` lists it); a facet is per MPN and does not, so a board with many identical passives is cheaper as facets named directly.

## Selecting parts from pinned supply data

```cuprite
part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= v3v3.i_load.wc.hi
          rank by cost from vendor.lcsc@2026-10-01 explain;
part u4: any_of(lib.ti.tps63001drcr, lib.ti.tps63031dskr);   // refused: C51301 part_facts_differ, a DRC and a DSK package differ in `package` string and pin set
part u5: any_of(lib.ti.tps63001drcr, lib.ti.tps63000drcr);   // refused (illustrative): same DRC package and pinout, but the adjustable member's facet states no fixed `v_out`, so the v_out intersection is empty (C53124 any_of_guarantee_empty; decisions N14-C36, N14-C182); a legal slot lists members whose guarantees intersect
```

**Alternates.** `any_of` alternates must share the facet `package` string and pin set in v0 (`C51301 part_facts_differ` otherwise; the facet `footprint` id is a layout handle, not a fact the rules compare between members (7.3b, 7.20), so two land patterns under one `package` string are not told apart by the proof; the layout comparison accepts the footprint id of any member (7.20)). A slot whose members pass that test but whose guarantees for any field have an empty intersection is `C53124 any_of_guarantee_empty`, witness naming the field and the disjoint bands; a proof is never made over an empty set. The rules prove over the intersection of the members' facets (above), so the proof holds for whichever member is fitted. Bench evidence covers the member fitted on the sampled serials; `lithos bench run` and `bench import` take `--fitted <instance>=<member>` (repeatable; the import sheet has a `fitted` header row), recorded in custody as `fitted: {q1: lib.x.a, ..}`; `--pack` prints, per `any_of` slot, the members with at least one passing serial, and a slot with an unbenched member that a `measured`-grade claim reads is `C53504 alternate_unbenched` (report; a release policy may raise it). A per-unit build record is v1 (decision Q94).

**Part swap after release.** A part change follows the existing staleness rules:

| Swap | Result |
|---|---|
| the same part, a facet package row revised (any row but the header `package` and `footprint` strings, which are in `H_phys`: a change to either is a new revision, Locking below) | `lithos update <package>`; carries that read a changed row go stale (chapter 10, 10.1), the rest stay fresh; the netlist carry holds each part's facet hash (The netlist carry, below), so on a released revision the locked netlist hash changes, which is re-locked under the same revision as a model generation (`relock_required` until run) (Locking, below); every claim that read the row is re-proved, the rest stay fresh |
| a different part number outside the slot's `any_of`, same `package` string and facet values | the netlist hash changes; with measured evidence on the revision it is `T50209 rev_netlist_changed` (chapter 11, 11.6, The bench ledger): bump the revision; bench records of the old revision do not carry over |
| another listed member of the slot's `any_of` | not a revision: the netlist hash covers the slot (its member list), not the fitted member, so fitting any listed member leaves the netlist hash and the lock unchanged; the proof already holds over the members' intersection (decision Q556) |
| a member added to a slot's `any_of` | not a revision: a model generation (Locking). Claims re-prove over the new intersection; bench steps keep their entries (lithos 11.6, `step_key`), and the new member is `C53504 alternate_unbenched` until a serial fitted with it passes |
| a different `package` string | new revision and layout drift (outside lithos) |

`select` is the chapter 3 query (3.6, Queries) over library and supplier rows. `from` pins the supplier carry by date; an unpinned source is not legal in a proof, and the pinned carry has an expiry, after which every claim that read it is `R25902 capability_expired`. Renewing the `from` date re-runs the query, which may rank a different part first; a renewal that ranks a different part first changes the part identity, hence `H_phys` (Locking, below), so on a locked revision it is `M00101 lock_mismatch` (reason `phys_changed`) and needs a new revision, and the build report prints the old and the new pick; to keep a released part through renewals, name its facet directly (`part u1: <facet> { }`) (decision Q415). Live supplier queries are not a cuprite form. `any_of(set)` places one package-compatible slot (members whose `package` string or pin set differ are `C51301 part_facts_differ`; a slot whose guarantees do not intersect is `C53124 any_of_guarantee_empty`) whose guarantee is the intersection of its members' facets: every claim is proved over the whole set, so any member may be fitted at build time. No supplier is a first-party producer (decision Q7); supplier rows enter as pinned community-producer carries.

Lifecycle is a fact with a date, read from the pinned carry: `active`, `nrnd`, `at_risk(ltb: <date>)` and `obsolete`, plus `sole_source` when one manufacturer makes every admitted member. v0 reports these states, per part, in `build_report` (`C53501 at_risk`, `C53502 sole_source`; both default to level `report`, and a `report` row never proves an obligation, so a release policy that names these states refuses them as `C53503 lifecycle_refused`); it never computes a risk score. The default release policy is `cuprite.release_refuses: [.obsolete, .unknown]`. A release policy may replace it (`policy { ..std.policy, cuprite.release_refuses: [.obsolete, .at_risk, .sole_source] }`; the list replaces the default, it is not added to it, and the release record prints whether the value is the default or authored). `release_refuses` may name `.nrnd`, `.at_risk`, `.sole_source`, `.obsolete` and `.unknown`; each named state present on a part is refused at `check --release` as `C53503 lifecycle_refused`, the witness naming the part and its state. `C53501 at_risk` and `C53502 sole_source` are `report` rows only and never errors. A part read from no supplier carry has lifecycle state `unknown`, so a board of hand-picked parts is refused at release under the default until the author names a list without `.unknown`. The release record always prints the lifecycle counts line, `lifecycle: <n_active> active, <n_nrnd> nrnd, <n_at_risk> at_risk, <n_obsolete> obsolete, <n_sole> sole_source, <n_unknown> unknown (release_refuses: [..], default|authored)` (decisions Q416, N14-C183). Rationale: a part named by facet or hand pick is exactly the part whose lifecycle nobody checks, so it must be visible to a release policy, and one code covers one error mode, a refused lifecycle state.

## The netlist carry

Since 1.0: [3. What a program knows of its board](1.0/03_netlist.md) goes before this text.

| Property | Rule |
|---|---|
| Subject | `cuprite:<board>@<rev>` with kind `BoardNetlist`, posture `model_derived` |
| Content | parts (identity and facet hash; for an `any_of` slot, the member list with each member's identity and facet hash), nets sorted by canonical path, pins by role, element values as exact decimals with units and tolerance sources, pin functions (`u2.pb9 as i2c1.sda`) and the `af` assignment, the `boot` section, the board `identity` (7.3, Board identity and net roles), derived net roles (`fabric_done`), polarities, pulls with tolerances, rails with enables, edge ports with their bands, strap-derived addresses, oscillator frequency with tolerance, power modes, the reference layer, per-element source provenance and grade |
| Canonical | bytewise-sorted, decimals only, double-run identical in CI |
| Naming | instances are hierarchical and stable (`psu.u1`); reference designators are derived (`<prefix><n>` from the facet `class`, [7.20](7_20_interchange.md)) and frozen per revision in the `[refdes]` section of `lithos.lock`, beside, not inside, `H_phys`, so a renumber never perturbs the netlist hash, and a later revision keeps every kept part's reference (decision N14-C17); a declared `refdes` scheme is v0 (decision N14-C149, amends Q106; narrowed by N14-C1) |
| Freshness | cuprite's own build re-elaborates and compares; consumers never re-elaborate and check hash and freshness |
| Authored netlists | a hand-written netlist in the same format, or a KiCad import (`imported_from {tool, version, sha256}`), is verify-only: an imported netlist is compared with a cuprite board (`imported_from` recorded) and may be ERC-checked alone; it never exports `board_netlist`, so no consumer reads it; ERC is total over a netlist plus facets; claims that need design intent keep assumption grade |
| Layout drift | a `pcb_extract` carry must be isomorphic to the netlist under the part matching of 7.20; a connectivity ECO fails the build naming every differing net (v0: the layout comparison of 7.20 over the `.kicad_pcb` file, `C53603 layout_netlist_mismatch`; `pcb_extract` adds track geometry from v0.5, 7.21) |
| Locking | a released rev is a rev whose `board_netlist` is locked in `lithos.lock` (`lithos lock cuprite:<board>@<rev>`; chapter 4, 4.8; chapter 10, 10.1), and that lock is the release step of the manufacturing hand-off (7.20a) (decision Q401); an edit that changes `H_phys` is `M00101 lock_mismatch` (reason `phys_changed`; `--relock` refuses it) (chapter 10, 10.1) and needs a new rev: connectivity, an element nominal value, a fitted part outside its `any_of` slot. `H_phys` is a field of `BoardNetlist`: the sha256 over parts (identity, package and the facet `footprint` string; for an `any_of` slot, the slot, its `package` string and the set of its members' `footprint` strings, not the member list; decision N14-C18: a land-pattern change is new copper and so a new rev), nets, pins by role and element nominal values; it omits facet rows and `source` fields. An edit that changes only facet rows, or adds a member to an `any_of` slot, changes the netlist hash under the same rev and is re-locked by `lithos derive --relock cuprite:<board>@<rev>` with the semantic diff printed; until it is run the locked revision is refused as `M00101 lock_mismatch` (reason `relock_required`) at `check --release`, `export` and `lock`, never accepted silently: a model generation, not a revision. Every claim that read the row is re-proved; stored bench readings are re-judged (lithos 11.6, `step_key`); the lock pins the netlist hash, not the source text, so an edit that leaves the hash unchanged (a comment) matches the lock and is accepted with no code; the facet hash covers every facet row including its `source` field, so a facet `source` edit changes the facet hash and with it the netlist hash (decision Q456: provenance is part of the fact, and a changed citation on a released board must be visible); a refdes renumber touches only the reference map (the `[refdes]` section of `lithos.lock`, Naming above) and its derived `refdes` carry, never the locked netlist |

**The `---values` fields a quartzite program reads (decision N14-Q247).** `BoardNetlist@1` is a `.lart` value carry (lithos 4.8); its `---values` section is one canonical map, and these are the fields and spellings stage 0 of quartzite reads from it. A name is a token (`u2.pa5`, `gpio.out`, `lib.st.stm32g474ceu6`); the other fields of the Content row keep their names from 7.3 and are not listed here until a reader needs them.

```text
---values
boot: { u2: { debug: swd, mode: flash, reset: u2.nrst } }
h_phys: sha256:<64 hex>
identity: none
nets: { led: { members: [{ active: high, as: gpio.out, pin: u2.pa5 }, { pin: r_led.p1 }, { pin: r_ledpd.p1 }], safe: { off: low }, type: push_pull } }
parts: { u2: { class: mcu, facet_hash: sha256:<64 hex>, identity: lib.st.stm32g474ceu6 } }
power_modes: { run: { u2: { state: run, sysclk: 170MHz } } }
unused: { u2: analog }
```

| Field | Rule |
|---|---|
| `parts.<name>` | `identity` (the part identity whose firmware facet stage 0 loads), `class`, `facet_hash`. An unpicked `generic.<class>` part has `identity: generic.<class>`, `facet_hash: none` and `spec: { <field>: "<value as written>", .. }`; its pins are the class role pins of 7.3, and it carries no grade field (N14-Q281). The program's MCU is the one part of class `mcu` the `boot` map names (a board with two is not read by the first slices) |
| `nets.<net>` | `type`; `members` in the order the board writes them, each `pin: <part>.<pin>` and, for a pin with a function, `as: <block>.<signal>` and `active: high \| low` (`active_low` on the member, else `high`); `safe: { off: low \| high }` where the net has the clause, written or derived (7.3). `board.<net>` in a program is the member whose part is the program's MCU |
| `unused.<part>` | `analog`, `pull_down` or `drive_low`: the board's `unused <part>: <mode>;` line. The pins an `unused { .. }: nc;` line lists are `nc: [<part>.<pin>, ..]` |
| `bonds` | `[{ a: <ref>, at: <part>, b: <ref> }, ..]`, one per `bond` entry; present only when the board has one (N14-Q282) |
| `boot.<part>` | the `boot` record: `mode` (the selected boot source as a word), `debug`, `reset` |
| `identity` | `none`, or `{ strap: { levels: [low, ..], pins: [<net or pin>, ..] } }`, one level per operand in order (decision N14-L441) |
| `mode_args.<mode>.<name>` | the arguments of a mode head (`drive(f_pwm: 20kHz, align: .center)`), an enum value without its dot; present only when a head has arguments (N14-L441) |
| `ports.<port>` | `proto`, `connector`, `pins.<role>` (the connector position) and `fields.<key>` = `{ value, source }`, each as written with layout collapsed. Members and `from` entries carry the connector position, never `<port>.<role>` (N14-L441) |
| `roles.<instance>.<role>` | the net on the role, e.g. `roles.brake_a.brake_sink: g_brl` (7.3); present only when the board derives one (N14-L441). A `std.half_bridges` or `std.chopper` instance has, per channel `i` (spelled as N14-L440 spells an index), `gate_hi[i]` and `gate_lo[i]`, the lists of nets of the E26 path from the driver's `gate_hi_out[i]` or `gate_lo_out[i]` pin to the FET gate, driver end first (one net where no series part splits it), and `pwm_hi[i]`, `pwm_lo[i]`, the nets on the driver's `pwm_hi_in[i]`, `pwm_lo_in[i]` pins, absent where the driver is the MCU itself; a chopper keeps `brake_sink` and `brake_bypass`: `roles: { bridge_a: { gate_hi[0]: [g_ah], gate_lo[0]: [g_al], pwm_hi[0]: pwm_ah, pwm_lo[0]: pwm_al } }` (decision N14-C153) |
| `power_modes.<mode>.<part>` | `state` (the facet power state) and each argument of the mode line as a field (`sysclk: 170MHz`). A program's core clock is the `sysclk` of the MCU's rows whose `state` is `run`, whatever the mode is named (quartzite 16.1b) |
| `h_phys` | the hash of Locking, below. An unpicked generic part enters as `{ footprint: none, identity, package: <size or package as written, else none>, value: <nominal> }`; `value` is the quantity that begins the class value field (`r`, `c`, `l`) in the canonical print of its base unit, so `2200ohm` and `2.2kohm` hash equal, and `none` for a bound or a class with no value field; tolerance, distribution and `source` stay out (N14-Q281) |

`rails`, `refs`, `facet_hash` and `h_phys` are spelled out in decision N14-Q280, with the board subset `cup check` forms today.

A sealed fixture carry with these fields stands in for `cup`'s output until `cup` writes one (`conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart`, `origin: authored`, with a `source` note naming 7.19); the first build that has both compares them field by field.

Consequences for consumers: quartzite binds nets by name and takes the IMU address from the strap and the boot mode from `boot`; galena receives `pin_map` and bank legality; hematite receives `board_mech`, `cable_mech` and `system_mech`; fluorite receives the `drive_limit` and `part_temp` rows (CU-B3, CU-B4, 7.3) and returns their `thermal_intent` proofs. A new revision is a new `board <name> rev c { }` block (usually a copy in its own file, the shared part factored into a `module`); the `rev b` block stays in the tree for as long as any `use` names `@b`, and two blocks with one name and different `rev` are distinct subjects. Editing a header from `rev b` to `rev c` in place removes subject `@b`: every `use` of it is `R26003 subject_unresolved`. Adding rev c stales nothing and notifies no one: each consumer keeps reading rev b until its `use` line names `@c`, and `lithos impact` (v0.5) prints a report-only row naming each `use` still bound to a revision older than the newest (decision Q195); an edit inside rev b is read by the next `lithos check` (lithos 1.3). Restating a strap-derived fact in a consumer is a duplicate-fact error. The divider ratio and front-end transfer function a board declares are evaluated by quartzite (ADC scaling), galena (sampling budget) and the simulator (analog channel) from one enclosure.

What-if work uses the family verbs, not cuprite machinery: `lithos vary u1.out.i_max 150mA..=300mA` re-evaluates the dependent rows with one source moved, and `lithos diff --with rev-a` compares claim rows, grades and view cells against another revision (chapter 3, 3.6, Views and the CLI surface).

