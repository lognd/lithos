# 7.22 Decision index

Up: [cuprite](README.md) | Prev: [7.21 v0 cut and tiers](7_21_v0_cut_and_tiers.md) | Next: [cards](cards/CARDS.md)

Every design question this chapter once left open is decided below, or cut to a named tier ([7.21](7_21_v0_cut_and_tiers.md)). Q numbers are decision-register ids ([DECISIONS](../DECISIONS.md)); the rule each decision produces is written in the section named in the last column, which is normative. This index covers 7.19 to 7.21 and the chapter-level items; decisions made in 7.1 to 7.18 are stated where they apply.

## Chapter-level items

| Item | Decision | Tier | Rationale | Rule in |
|---|---|---|---|---|
| KiCad keeping `lithos.*` fields through schematic, netlist, PCB and back-annotation | cuprite never reads a `lithos.*` field back as a design fact; the verify-only comparison reads them only as values to compare; schematic sync (v1) requires the field round trip to pass in the parity corpus first | v0 rule; sync v1 | no check depends on a property of a tool lithos does not control | [7.20](7_20_interchange.md) |
| KiCad netlist format and versions | netlist `(version "E")` export; the `.kicad_pcb` reader accepts the file versions of the 7.20 table (8.0, 9.0, 10.0 at this edition: at least the current stable series and the one before it), grown by toolchain point releases as the parity corpus passes; any other version is `C53605 layout_format_unsupported`, never read on a guess (decision N14-C16) | v0 | the version integer is an exact key; KiCad saves only its own current format | [7.20](7_20_interchange.md#kicad-file-versions) |
| Q105 KiCad field map for the verify-only import | fixed map in v0: KiCad fields named `lithos.<field>` map to the cuprite field of the same name, no other field is compared, an unparsable value is `C51401 untyped_value`; an authored `field_map(kicad) { .. }` block is v1 | v0 / v1 | the export writes those names, so the round trip needs no authored map; a mapping language waits for schematic sync | [7.20](7_20_interchange.md) |
| Q106 reference-designator scheme | derived `<prefix><n>` from the facet `class`, frozen per revision in the `[refdes]` section of `lithos.lock` and kept across revisions; footprints linked by a UUID of the instance path (decisions N14-C1, N14-C17); a declared `refdes` scheme is v1 | v0 / v1 | KiCad annotation, silkscreen and pick-and-place need references; a renumber must never move a pad net | [7.20](7_20_interchange.md), [7.17](7_17_carries.md) |
| nov14 decisions N14-C1 to N14-C30 | each is a row of [DECISIONS](../DECISIONS.md) (`n14-c1` .. `n14-c30`); the rule each produces is written in the section named in that row | v0 unless the row says otherwise | one register, no second copy | [DECISIONS](../DECISIONS.md) |
| Q61 multi-source rails | `rail .. from [a, b] arbitrated_by <element>` with a per-source conduction set and `i_reverse` on `Power.dc` ports; v0 refuses at E4 | v0.5 | the form is fixed by CU-N1; regeneration on a drive bus is covered in v0 as a plant term | [7.21](7_21_v0_cut_and_tiers.md), [7.3](7_3_board_model.md) |
| Q63 capacitor ripple current and board-fuse `I2t` | an E-row reading a producer AC current band against the facet rating at temperature; `I2t` coordination for board fuses | v0.5 | needs a producer AC band, which v0 has no producer for | [7.21](7_21_v0_cut_and_tiers.md) |
| Q62 dead time against switch turn-off | the derived `dead_time` row per bridge (CU-B5, CANON K6b), proved by the bridge's K6a commit owner; controller half v0, driver half and handshake allowance v0.5 | v0 / v0.5 | the cross-language obligation now exists with an owner per side | [7.3](7_3_board_model.md), [7.5](7_5_erc_obligations.md) |
| a `bom` carry shared with hematite | the derived cuprite `bom` view (v1) shares hematite's BOM view row shape (part identity, quantity, reference, alternates) | v1 | one row shape for one assembly's parts | [7.20a](7_20a_manufacturing_handoff.md) |
| value of `pwl_regions_max` | `policy.cuprite.pwl_regions_max` bounds the PWL region combinations enumerated per DC-coupled component; std default 4096 (twelve two-region devices); above it the check needs a `dc_op` carry ([7.10](7_10_inline_versus_producer.md)) | v0 | exhaustive enumeration stays bounded and deterministic; the producer path covers larger components; the conformance profile corpus measures it | [7.10](7_10_inline_versus_producer.md), [7.5](7_5_erc_obligations.md) |
| datasheet-derived facet numbers in public packages; IPC tables | facets cite the datasheet (document, revision, page) and ship numbers only; IPC and other standards' tables are referenced by clause, never copied; their numbers come from user-supplied packs | v0 | numbers with a citation, no copied tables | [7.3](7_3_board_model.md), [7.14](7_14_pcb_intent_layout.md) |
| Q5 facility power | behind the `std.facility` pack, v0 grammar unchanged | v0.5 pack | keeps the v0 core to boards, harnesses and systems | [7.9](7_9_facility_power.md) |
| Q6 `std.tables` rows | std ships the schema plus public-domain and self-measured rows with `source`, and the SNOAA13-quoted `supply_event` rows labelled as quotations; every other NEC, IEC and IPC number comes from a user-supplied pack | v0 | no copied standard numbers beyond the labelled quotations the supply-event axis needs | [7.4](7_4_case_space.md), [7.14](7_14_pcb_intent_layout.md) |
| Q7 first-party supplier producers | none; supplier rows enter as pinned community-producer carries | v0 | vendor API terms are not reviewed | [7.12](7_12_netlist_demand_select.md) |

## 7.19 complete examples

| Item | Decision | Tier | Rationale | Rule in |
|---|---|---|---|---|
| Q153 a construct outside the compiler's tier | `C10001 construct_outside_tier` (emitter cuprite, parse), fix-it "remove it, or move to a toolchain whose cuprite tier admits it" | v0 | never a silent miscompile; same meaning as quartzite's `Q10001 tier_construct_not_in_tier` and fluorite's `F10001 construct_outside_tier` | [7.19](7_19_complete_example.md), [7.21](7_21_v0_cut_and_tiers.md) |
| Q326 the code system of a generic part's `size` | EIA imperial codes (`0402` is 1.0mm x 0.5mm); the example's metric `2016` inductor is respelled `0806` | v0 | every other size in the examples is imperial; one reading, no default guess | [7.19](7_19_complete_example.md) |
| Q559 bands of a connector pin that drives a net | E5 and E8 read the far-end port bands of the system that mates the connector (`mated` case); at board scope the `absent` case is checked from the net's pull and the connector's `mated` case is no case point on that net (a `port` keeps its own, 7.4): a board that no system mates proves and refuses nothing about the cable and prints the note `unmated: <connector> (<nets>)` on every check (cuprite 7.5 E2, round 9); in a system that mates the connector, a far-end port that states no band reads `unproved: missing_fact <pin>.v_oc` | v0 | the far end is the mating system's fact; the board does not restate it | [7.19](7_19_complete_example.md) |
| Q657 the sensor board's ripple claim | marked `// v0.5`: its evidence needs the SPICE `trace` | v0.5 | no v0 producer can supply transient evidence | [7.19](7_19_complete_example.md) |
| Q726 a clock-source facet | a clock-source facet section (crystal, oscillator: frequency, tolerance, load capacitance, drive level); in v0 an oscillator part's `freq` row (frequency band and tolerance) is read into `board_netlist` (decision N14-L38), and an MCU with no oscillator part derives `sysclk` from its internal-oscillator row | v0.5 (the `freq` row v0) | quartzite baud and galena clock reads need a declared source before crystal boards release | [7.19](7_19_complete_example.md), [7.21](7_21_v0_cut_and_tiers.md) |
| Q208 height-zone lookup without a placement | with an authored `mech { }` block the tightest `height_zones` entry of the matching face applies to `height_max`; with a `pcb_extract`-derived block the zone containing the part applies | v0.5 | conservative until placement is known | [7.19](7_19_complete_example.md) |
| Q250 a refusal fixture whose body raises other refusals | it passes when the named slug is among the refusals; the others are listed in the test report; `generic.gpio_out` (one push-pull output `o`) is a std fixture generic | v0 | a fixture tests one rule; incidental refusals are visible, not failures | [7.19](7_19_complete_example.md) |
| Q195 readers bound to an older revision | `lithos impact` prints a report-only row per `use` still bound to an older revision | v0.5 (the verb's tier) | a revision move stales nothing, so the list is information, not a refusal | [7.19](7_19_complete_example.md) |
| Q791 `stackup` record provenance and a two-layer example | one record-level `source` after the closing brace covers every field; a field's own `source` overrides it; the two-layer form is shown | v0 | a fab stackup sheet is one document | [7.19](7_19_complete_example.md) |
| Q728 binding a stackup layer to a ref or rail | layer names are labels in v0 and v0.5; binding, and split-plane regions, v1 | v1 | `return_path` stays derived from refs until a plane source exists | [7.19](7_19_complete_example.md) |
| the sensor board's `board_mech` | the board authors a `mech { }` block (CU-M1), exported as `cuprite:sensor_board@b.board_mech`, which hematite's examples read | v0 | the authoring form exists; hematite's examples read it | [7.19](7_19_complete_example.md) |
| the sensor board's thermal export | replaced by `temp_assumed u1` (CU-B4), a v0 row; rev b is unproved by the water loop (ambient), rev c is proved | v0 | the board-wide assumed temperature and `thermal_load` export no longer exist | [7.19](7_19_complete_example.md) |
| the second complete example | `esc_a rev r1` (BLDC inverter) in final syntax with its expected results; `esc_f` as its RTL-PWM variant | v0 | the drive rules need one worked board | [7.19](7_19_complete_example.md) |
| spelling of a sense-chain divider stage | `stage div = divider(top: <r>, bottom: <r>);`, the form of `rc(r:, c:)` | v0 | the example named an undeclared part | [7.19](7_19_complete_example.md) |

## 7.20 interchange

| Item | Decision | Tier | Rationale | Rule in |
|---|---|---|---|---|
| Q766 a walk-through for a new board | a six-step sequence at the head of 7.20, built from the rules of 7.20 and 7.20a | v0 | a reader with no schematic needs the order | [7.20](7_20_interchange.md) |
| Q116 matching a legacy netlist's parts; footprints | a legacy netlist's parts match by `lithos.path`, then by reference through the reference map (`[refdes]` of `lithos.lock`), then by reference equal to the instance path; layout footprints match by the linking UUID, then by `lithos.path`, then by reference through the map (decision N14-C27); the facet `footprint` id is exported to KiCad and compared with the layout file (decision N14-C1 supersedes "compared with nothing") | v0 | the `footprint` header string of 7.3b; derived references under Q106 as narrowed | [7.20](7_20_interchange.md) |
| Q215 matching an imported node to a facet pin | by pad number against the facet's `pads`; unmatched pads are connectivity differences; a multi-pad pin compares as one net | v0 | the pad number is the one key both sides hold | [7.20](7_20_interchange.md) |
| Q65 MPN of a part resolved by `part_pick` | the export writes the MPN of the facet the adopted pick names | v0 | the export reads the resolved facet | [7.20](7_20_interchange.md) |
| Q384 testpoints in the layout hand-off | each testpoint exports as a KiCad component `TP<n>` with the footprint `std.tables.testpoint` lists for its class, so the layout places it and the comparison checks it | v0 | a testpoint that never reaches copper is caught before fab | [7.20](7_20_interchange.md), [7.20a](7_20a_manufacturing_handoff.md) |
| Q294 every differing net | the comparison lists every differing net with its pins on both sides | v0 | the diff is computed anyway; one run per swap wastes the user's time | [7.20](7_20_interchange.md) |
| Q133, Q385 who writes the export, and the comparison command | `cup export kicad <board>` writes `derived/cuprite/<board>@<rev>/kicad.net` through `lithos-io`; `cup check <board> --compare kicad:<path>` runs the comparison | v0 | product verbs are `cup check` and `cup export`; one writer crate | [7.20](7_20_interchange.md) |
| Q686 stackup to the layout tool and the fab | transcribed by hand in v0 and v0.5; an as-built stackup read-back check is v1 | v1 | v0 has no manufacturing output | [7.20](7_20_interchange.md) |
| Q327 Altium | no Altium path in v0 or v0.5; an IPC-D-356 connectivity-only comparison is v1 | v1 | a neutral format covers every layout tool with one importer | [7.20](7_20_interchange.md) |

## 7.20a manufacturing hand-off

| Item | Decision | Tier | Rationale | Rule in |
|---|---|---|---|---|
| Q94, Q42 per-unit record, end-of-line and lot verdicts | per serial and per test until the per-unit record (serial, revision, fitted alternates, image hash, provisioning result) | v1 | verdict aggregation needs a unit identity first | [7.20a](7_20a_manufacturing_handoff.md) |
| Q329 not-fitted parts, assembly variants | a variant is a second `board` block over the same `module` or a new revision; a not-fitted case axis is v1 | v1 | a not-fitted part changes which parts each claim covers | [7.20a](7_20a_manufacturing_handoff.md) |
| Q352 fabrication outputs | never lithos outputs; they come from the layout tool | never | lithos owns no copper or placement | [7.20a](7_20a_manufacturing_handoff.md), [7.21](7_21_v0_cut_and_tiers.md) |
| Q169 board marking | the designer places `<board>@<rev>` on the silkscreen; the CM checks by hand | v0 | the layout is the layout tool's | [7.20a](7_20a_manufacturing_handoff.md) |
| Q141 build report and load address | the record binds the build report by sha256; the CM reads the load address from that report | v0 | binds the address to the released build without a new record field | [7.20a](7_20a_manufacturing_handoff.md) |
| Q53, Q29, Q386 FPGA bitstream | the blob galena's `impl_result` names; its sha256 recorded as `H_bit`; no lithos configure verb before v1; the CM compares the file with `H_bit` | v0 / v1 | recorded evidence without a second flash path | [7.20a](7_20a_manufacturing_handoff.md) |
| Q23, Q72, Q175, Q599 provisioning, per-unit writes, record-guarded flash, debug-port field | vendor programmer in v0; the provisioning tool (v0.5, quartzite) writes and reads back the bits, guards the flash by the record and records the option-bytes hash; the record carries no debug-port field before it | v0.5 | one tool owns every unit write | [7.20a](7_20a_manufacturing_handoff.md) |
| Q120 production evidence | end-of-line entries share the design ledger and its keys; no key roles | v0 rule (verbs v0.5) | one custody model | [7.20a](7_20a_manufacturing_handoff.md) |
| Q34, Q429 lot key | `--lot <string>` on `bench run` and `bench import`; never sampled over (`T50206 sample_insufficient`); reporting by lot v1 | v0.5 / v1 | traceability without a population estimator | [7.20a](7_20a_manufacturing_handoff.md) |
| Q346 returned unit | an as-found read-only bench sheet is v1; until then read with vendor tools before any lithos step | v1 | the generated procedure erases flash first | [7.20a](7_20a_manufacturing_handoff.md) |
| Q97, Q98, Q88 approvals, image signing, supply-chain authentication | none in v0 (sign-off outside the tool); image signing and record signing v1 with the provisioning key design | v1 | a half-designed key scheme invents assurance | [7.20a](7_20a_manufacturing_handoff.md) |
| Q396 the record's `geometry` field | the hematite assembly carry's `self_hash`; the STEP blob hashes are sealed in `lithos.lock` at release, so a shop compares a file's sha256 with the sealed entry | v0 | names one hash and gives a by-hand file check | [7.20a](7_20a_manufacturing_handoff.md) |
| Q502 board-mounted heatsink | a hematite part, never a `mass_points` entry | v0 | one owner per solid | [7.20a](7_20a_manufacturing_handoff.md), [7.17](7_17_carries.md) |
| Q41 rig fixture term, chamber limits | stated by hand on the rig; a chamber limit is a declared range | v0 | no fixture library ships | [7.20a](7_20a_manufacturing_handoff.md) |
| Q266 where release records travel | the CI archive; `derived/ledger/<selector>.lart` is gitignored | v0 | a committed record would let a stale clone build | [7.20a](7_20a_manufacturing_handoff.md) |
| Q107 a run spanning `expires_first` | do not flash after `expires_first`; the customer hands over a record whose `expires_first` is after the run's last day | v0 | the release build refuses an expired record | [7.20a](7_20a_manufacturing_handoff.md) |
| Q113 a dirty tree at release | the record marks `vcs_revision` `dirty` and binds no revision; the CM asks for a clean-tree record | v0 | the record says what it binds | [7.20a](7_20a_manufacturing_handoff.md) |
| Q145 bytes `H_img` covers | the image file's bytes; a slot read-back comparison is the provisioning tool's (v0.5) | v0 | the CM holds the file, not a slot | [7.20a](7_20a_manufacturing_handoff.md) |
| Q600 flashing against `store_head: none` | allowed: no store means no bench requirement passed without evidence | v0 | the `passed` verdict already accounts for the absent store | [7.20a](7_20a_manufacturing_handoff.md) |
| Q117 release-record notes | `thermal: unchecked` and `serials: unverified` refuse nothing; `unproved: <what>` refuses release | v0 | each note is glossed where it appears | [7.20a](7_20a_manufacturing_handoff.md) |
| Q103, Q297, Q729, Q167, Q80 store backend, blobs, paper import, nonconformance, key retirement | `file://` only; blobs through LFS or project sync; one serial per `bench import`; nonconformance by flag, sheet column or a later signed `about:` entry; a key is retired by ending its `valid` range | v0 / v0.5 | the smallest models with precedent | [7.20a](7_20a_manufacturing_handoff.md) |

## 7.21 cut

| Item | Decision | Tier | Rationale | Rule in |
|---|---|---|---|---|
| Q115 more than one tier per compiler in a toolchain | one tier per compiler per release; the version key only refuses a mismatch | v0 | no second version axis | [7.21](7_21_v0_cut_and_tiers.md) |
| Q44 thermal outcome of a board no fluorite system proves | its `temp_assumed` rows are `C53905 thermal_intent_unproved` and refuse release; a board with no row releases with `thermal: unchecked` | v0 | the obligation is visible; air-cooled boards have a fluorite v0 path | [7.21](7_21_v0_cut_and_tiers.md) |
| Q152 per-part assumed temperature | one `temp_assumed` row per part; no board-wide value | v0 | one spelling, already required by the fluorite rows | [7.3](7_3_board_model.md), [7.21](7_21_v0_cut_and_tiers.md) |
| Q339 passive power rating | within E7 | v0.5 | E7 computes per-element dissipation from v0.5 | [7.21](7_21_v0_cut_and_tiers.md) |
| Q584 hot loop | the `hot_loop` row of `pcb_intent`, proved by `layout_check` | v0.5 | the bridge commutation loop is its second instance | [7.21](7_21_v0_cut_and_tiers.md), [7.14](7_14_pcb_intent_layout.md) |
| Q585 I2C pull-up lower bound | within E10 | v0.5 | one bus rule, both bounds | [7.21](7_21_v0_cut_and_tiers.md) |
| Q727 part-to-part separation | a `require` over `pcb_extract` from v0.5; a `pcb_intent` row v1 | v1 | the require form already exists | [7.21](7_21_v0_cut_and_tiers.md), [7.14](7_14_pcb_intent_layout.md) |
| Q331 copper | trace width, via current, plane ampacity via `layout_check`; Kelvin routing via `sense_pair` | v0.5 | a power board fails on copper first | [7.21](7_21_v0_cut_and_tiers.md), [7.14](7_14_pcb_intent_layout.md) |
| Q231, Q768 boards with no layout, and layout tools with no adapter | `layout: none`; an unchecked `layout_check` row is waivable per row | v0 (`layout: none` and the board-level `C53602 layout_unchecked`, decision N14-C39); v0.5 (the per-row waiver) | visible, never silent | [7.21](7_21_v0_cut_and_tiers.md), [7.14](7_14_pcb_intent_layout.md) |
| Q118 binding a galena `interface` port to an FPGA pin | the `fpga_if.<port>` net member, v0; E11 bank legality v0.5 | v0 / v0.5 | `esc_f` and the CU-B2 row-2 predicate need the binding in v0 | [7.21](7_21_v0_cut_and_tiers.md) |
| Q240 derating packs and `C53904 thermal_intent_refuted` | changing the pack changes which ratings E7 accepts and never answers a refuted thermal row | v0.5 | the pack is a rating policy, not a temperature | [7.21](7_21_v0_cut_and_tiers.md) |

## Board-study gaps (N14-C60..C76)

| Item | Decision | Tier | Rationale | Rule in |
|---|---|---|---|---|
| N14-C60 port pin maps | a role binds one position or a list; unbound positions keep `<connector>.<position>`; several ports per connector; `C53115 port_pin_map` | v0 | USB-C doubled contacts, shared headers | [7.2](7_2_system_scope.md), [7.3a](7_3a_grammar.md) |
| N14-C61 shipped protos | `Spi`, `Uart`, `Can.node`, `Usb.device`/`.host` electrical-only; role table; project `proto` record (amends N14-C41) | v0 | E16 and 7.6 named protos that did not ship | [7.6](7_6_interface_protos.md#shipped-protos), [7.3a](7_3a_grammar.md) |
| N14-C62 net typing | strongest driver along a series path; `open_drain` both polarities; bus lines `analog`; a connector is no E3 driver | v0 | CAN, USB, RS-485 lines and nets behind series parts had no legal type | [7.3](7_3_board_model.md#objects), [7.5](7_5_erc_obligations.md) |
| N14-C63 switches | two-terminal `switch` parts and the `switch` case axis; multi-throw v0.5; not-fitted stays Q329 | v0 | buttons and option jumpers had no conduction | [7.4](7_4_case_space.md), [7.3b](7_3b_facet_files.md) |
| N14-C64 rails through series parts | switch, FET channel, converter inductor; E4 counts undeclared feeds | v0 | load switches and external-inductor bucks; diode-OR refusal had no trigger | [7.3](7_3_board_model.md#objects), [7.5](7_5_erc_obligations.md) |
| N14-C65 diode-OR | `rail .. from [d1.k, d2.k]` in v0; other multi-source rails v0.5 (amends Q61) | v0 / v0.5 | USB-or-external diode pairs are common | [7.3](7_3_board_model.md#objects), [7.11](7_11_power_budget_by_mode.md) |
| N14-C66 boot | `boot_decl` production; `fixed`, `.isp`, `.updi`, `.jtag`, `reset: none`, `debug: none(..)`; `C53117 boot_incomplete` | v0 | AVR and nRF52 boards had no legal line | [7.3](7_3_board_model.md#power-modes-and-boot), [7.3a](7_3a_grammar.md) |
| N14-C67 straps and settings | a strap pin on a rail or ground is strapped; fixed I2C address; internal `Rd`; settings are facet forms; one identity per configuration | v0 | tied address pins read as unstrapped | [7.3](7_3_board_model.md), [7.6](7_6_interface_protos.md) |
| N14-C68 generic classes | class pin and field table; `source` after a generic record; `size` optional; `dielectric` enum | v0 | polar pins and provenance had no spelling | [7.3](7_3_board_model.md#quantities-and-tolerance) |
| N14-C69 off-board loads | a `.out` port loads its rail; connector positions print `unbudgeted` | v0 | budgets proved with the off-board load left out | [7.11](7_11_power_budget_by_mode.md), [7.2](7_2_system_scope.md) |
| N14-C70 program-chosen pins | `gpio.in_pu`, `gpio.in_pd`, `gpio.any`, facet `any:`; `unused` pin list | v0 | internal pulls and breakout pins had no binding | [7.3](7_3_board_model.md#typed-part-facts), [7.3a](7_3a_grammar.md) |
| N14-C71 probes | E15 counts a `connector` position, not a port role; E1 accepts a one-pin net with a testpoint | v0 | header-probed rails and pad-only nets | [7.5](7_5_erc_obligations.md) |
| N14-C72 FPGA pins | an unbound ball is at reset; an output on a rail or ground is contention | v0 | tied balls could be bound as outputs | [7.6](7_6_interface_protos.md), [7.5](7_5_erc_obligations.md) |
| N14-C73 regulator envelope | `C53116 regulator_envelope`; linear `i_in = i_load + i_q` | v0 | the envelope check had no code | [7.10](7_10_inline_versus_producer.md) |
| N14-C74 soundness | gate-charge bound sums paralleled FETs, undefined with a gate capacitor; a driver with no reset state is not off | v0 | the bound was not an upper bound | [7.3](7_3_board_model.md#bridges-and-the-dead-time-row) |
| N14-C75 module ports | instance roles are parent members `<inst>.<port>.<role>`; no `inst` binding list | v0 | instance binding was unstated | [7.3](7_3_board_model.md) |
| N14-C76 waiting | the remaining board-study groups (v0.5 / v1 / no change) | v0.5 / v1 | none blocks an ordinary MCU board | [7.21](7_21_v0_cut_and_tiers.md) |

## Board-study re-check (N14-C77..C85)

Rows of ticket ~5E5KJS4 (`docs/spec_review/5E5KJS4/ROWS.md`), registered in [DECISIONS.md](../DECISIONS.md#n14-c77) under these ids.

| Item | Decision | Tier | Rationale | Rule in |
|---|---|---|---|---|
| N14-C77 catch diode | a switch node may hold the cathode of a diode whose anode is on a ground; E6 reads its `i_f` against `i_max`; note `from_not_source` | v0 | asynchronous bucks had no rail form | [7.3](7_3_board_model.md#objects), [7.5](7_5_erc_obligations.md) |
| N14-C78 multi-element parts | facet `elements` pairs; each element is a two-terminal part (series path, rails, 7.10, E6); `generic.resistor { elements: n }` | v0 | resistor arrays split nets | [7.3b](7_3b_facet_files.md#multi-element-parts), [7.3](7_3_board_model.md) |
| N14-C79 common-cathode OR | a common cathode feeds once per element whose anode is on a rail; `from [d1.k]` | v0 | a dual diode has one cathode pin | [7.3](7_3_board_model.md#objects), [7.5](7_5_erc_obligations.md) |
| N14-C80 level-shifting FET | a series-path FET with its gate on a rail or ground passes the low level only (`open_drain`); E8 reads the far pull | v0 | E8 read the near driver's high level | [7.3](7_3_board_model.md#objects), [7.5](7_5_erc_obligations.md) |
| N14-C81 peripheral pull | `as <row> pull(up \| down)` on any input row; `gpio.in_pu` is `gpio.in pull(up)` | v0 | a UART RX with a program pull had no form | [7.3](7_3_board_model.md#typed-part-facts), [7.3a](7_3a_grammar.md) |
| N14-C82 unconnected roles | a required port role may be `no_connect`; else E1 | v0 | a device that never senses VBUS | [7.6](7_6_interface_protos.md), [7.5](7_5_erc_obligations.md) |
| N14-C83 project power roles | `from` on a `power` role: load on that face, source on the other; none prints `unbudgeted` | v0 | a Type-C source port loaded nothing | [7.6](7_6_interface_protos.md), [7.11](7_11_power_budget_by_mode.md) |
| N14-C84 crossed roles | `from: peer` and `cross: { a: b }` in one-face kinds; a crossed role meeting itself is `C53207 mate_role_mismatch` | v0 | full-duplex links could not mate | [7.6](7_6_interface_protos.md), [7.2](7_2_system_scope.md) |
| N14-C85 Signal role | `Signal<T>` has the role `sig` (driven by `.out`) and optional `gnd` | v0 | a module's signal edge had no role name | [7.6](7_6_interface_protos.md) |

## r2 audit (N14-C86..C93)

Rows of ticket ~PHFFRPS (`docs/spec_review/PHFFRPS/ROWS.md`), registered in [DECISIONS.md](../DECISIONS.md#n14-c86) under these ids; N14-C87 (pin-pair spelling) and N14-C90 (tier) await Logan's confirmation.

| Item | Decision | Tier | Rationale | Rule in |
|---|---|---|---|---|
| N14-C86 FET gate drive | `rds_on` rows carry the `vgs` they hold at; a channel short of the lowest row's drive is `unproved: missing_fact <fet>.dc_op` | v0 | a logic-driven FET past `v_th` was read as fully on | [7.10](7_10_inline_versus_producer.md), [7.3](7_3_board_model.md#typed-part-facts) |
| N14-C87 rating reference and pair rows | pin rows read against `v_ref` (the ground pin), supply-tracking ends `hi_from`; pin `supply`; pair rows `pins: (a, b)` | v0 | "relative to its rail" was undefined and no `Vgs` limit existed | [7.3](7_3_board_model.md#typed-part-facts), [7.5](7_5_erc_obligations.md) |
| N14-C88 two-terminal ratings | E5 reads `v` and `v_r` across every two-terminal part; TVS stand-off; `v_clamp` without a PWL row | v0 | capacitor, diode and TVS voltage ratings were read by no rule | [7.5](7_5_erc_obligations.md), [7.4](7_4_case_space.md#rules) |
| N14-C89 internal nodes | facet `internal_nodes`, `exposed_pad` `joins`; E1 code `C50103 internal_node_split` (N14-C98) | v0 | a split SO-8 drain shorted two nets unseen | [7.3](7_3_board_model.md#typed-part-facts), [7.5](7_5_erc_obligations.md) |
| N14-C90 regulator input load | a regulator's input pin carries the input current of the rail it sources (cascades in derived order) | v0 (amends N14-C76) | a downstream regulator's load was missing from the upstream budget | [7.11](7_11_power_budget_by_mode.md) |
| N14-C91 ramping rail | one affine ramp source per rail, shared by members and tracking limits | v0 | independent bands refused every same-rail connection | [7.10](7_10_inline_versus_producer.md), [7.3](7_3_board_model.md#rails-states-and-the-lattice) |
| N14-C92 analog contention | E3 counts members with a `drive` model on an `analog` net | v0 | tied op-amp outputs passed | [7.3](7_3_board_model.md#objects), [7.5](7_5_erc_obligations.md) |
| N14-C93 soundness bundle | E8 at load (`ioh`/`iol`), v0 parasitic readers, E17 both edges, E25 internal pull and leakage, UVLO fall while running, H4 `k_settle`, H2 sides | v0 / v0.5 (E17) | rules accepted bad boards or refused good ones | [7.5](7_5_erc_obligations.md), [7.4](7_4_case_space.md#rules) |
