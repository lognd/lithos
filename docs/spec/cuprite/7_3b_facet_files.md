# 7.3b Facet files

Status: current

Since 1.0: [2. Part files](1.0/02_part_files.md) goes before this text.

Up: [cuprite index](README.md) | Prev: [7.3a Grammar](7_3a_grammar.md) | Next: [7.4 Case space](7_4_case_space.md)

A facet is the typed electrical datasheet of one part identity ([7.3, Typed part facts](7_3_board_model.md#typed-part-facts)). It is written in a `.cupp` file, in a magnetite package ([chapter 10, 10.2](../lithos/10_tools/10_2_magnetite.md)), and a board reads it with `use <package>.<identity> as <alias>;`. This section gives the file form, the header, the rule that decides what a facet row is worth as evidence, three complete facets and the excerpt of a bridge FET.

## Form

A `.cupp` file uses the shared lexer (quantities, bands, strings, comments) and holds one `facet` item per identity. A facet body is a record: `key: value` entries separated by `,`. A value is a literal, a band, an enum value (`.vendor`), a bare word from the fixed vocabulary of its field (`class`, pin `kind`, `reset` (`high_z`, `low`, `high`, or `pull_down` / `pull_up` for an input an internal pull holds in the part's reset, which E2, E3 and the 7.3 safe-load rule read as a pull), `regulator.kind`, connector `pin_one`, `order`, `direction`, `genders`, and the `modulation` list of a `dissipation` box are bare; the header enums `origin` and `placement` are dotted), a package path (`family: fx.hdr2`), a list `[ .. ]`, a record `{ .. }` or a table call (`pwl(a -> k, [ .. ])`). A value source (`strap(..)`, `register(..)`, `otp(..)`, `fixed`; [7.3a](7_3a_grammar.md#value-sources)) is a value of a `settings`, `debug` or `boot` entry. There are no expressions, no names bound to other names and no `use` inside a facet: `when: { sel: low }` and `logic: { y: { fn: xor, of: [a, b] } }` are records.

```
facet_decl    := "facet" ident "{" (facet_field ",")* [facet_field] "}" [source_cl]     // a source after the facet's "}" covers every number of the facet
facet_field   := map_key ":" facet_value [source_cl]
map_key       := ident [pin_range] | digits | size_code | proto_path
pin_range     := "[" digits "..=" digits "]"                        // pa[0..=15] is pa0 .. pa15, in a key or in a pin list; expanded before hashing (decision N14-C123)
facet_value   := quantity | band | string | digits | hex_literal | enum_value | ident [pin_range] | package_path | value_src
               | "[" [list_item ("," list_item)* [","]] "]"
               | "{" (facet_field ",")* [facet_field] "}"
               | "pwl" "(" ident "->" ident "," "[" pwl_point ("," pwl_point)* "]" ")"
               | (digits | ident) "<->" (digits | ident)               // a pin pair: a mate_table pair (position number or name), an `elements` pair (pin names, in role-pin order)
               | ("+" | "-") ("x" | "y" | "z")                         // an axis direction (mate_frame facing)
pwl_point     := "{" "i" ":" quantity "," "v" ":" band "}"
hex_literal   := "0x" hexdigit+                                    // an address: `i2c_target.addr` (decision N14-L909)
list_item     := facet_value [source_cl]                                   // a `dissipation` row carries its own source
// source_cl is the shared `"source" locator` (lithos 3); a facet row is `sourced` only with the locator `datasheet(page: <n>[, table: "<t>"])` (below)
```

A `source` written after a record's closing brace covers every number in that record; a field-level `source` overrides it (the record-level rule of 7.3); a `source` after the facet's own closing brace covers every number of the facet. A quantity or band with no covering `source` (pad and position numbers are names, not numbers) is `R25903 row_without_source` and cannot enter a proof.

## Header

| Field | Required | Meaning |
|---|---|---|
| `mpn`, `maker` | yes | the manufacturer part number and manufacturer; `mpn: none` for a pad pattern with no fitted component |
| `class` | yes | one word of the class list below; it selects the reference-designator prefix ([7.20](7_20_interchange.md)), the derating row ([7.11](7_11_power_budget_by_mode.md)) and the fields a `generic.<class>` spec may bound |
| `package` | yes | the package string; `any_of` members and the facets of one identity must agree on it (E13) |
| `footprint` | no | one opaque layout-library id string (`"Package_SO:SOIC-8_3.9x4.9mm_P1.27mm"`). Cuprite parses nothing in it. It is exported as the component footprint and compared with the footprint placed in the layout ([7.20](7_20_interchange.md)); it is never read back as a design fact. A part with none exports none and is listed in the export report |
| `mech_pads` | no | for a connector or a part with mechanical pads: the pad names that carry no net (`[MP]`); the layout comparison does not compare them ([7.20](7_20_interchange.md)) |
| `mate_frame` | for a connector compared by position | `{ pos: [x, y, z], facing: <+x \| -x \| +y \| -y \| +z \| -z> }` (a record key, so written with `:`; the board's `mech` pose writes the same direction as the clause `facing +x`): the mating face in footprint coordinates, the face the `mechanical.mate_datum` of [7.2](7_2_system_scope.md) names; the layout comparison checks `mech.connectors.<name>.pose` against the footprint origin offset by it ([7.20](7_20_interchange.md)) |
| `placement` | no | `.on_board` (default) or `.off_board`: an off-board part (a motor, a fan on a lead) is in `board_netlist` for claims and the plant, has no pads, and is neither exported to the layout nor compared |
| `origin` | yes | `.vendor`, `.handbook` or `.assumed`: where the numbers come from ([chapter 10, 10.2](../lithos/10_tools/10_2_magnetite.md)) |
| `author` | yes | who typed the facet |
| `document` | for `.vendor`, `.handbook` | `{ name, rev, sha256 }`: the datasheet file, its revision string and its hash; `source datasheet(page:, table:)` locators point into this document. `sha256: generated` is legal only in a conformance fixture package: the fixture build computes the hash of `name` and writes it in place; outside `conformance/` a facet with `generated` has no hash and none of its rows is `sourced`. A `name` that is not a file of the package, or a `sha256` that is not that file's hash, leaves the facet without a document: none of its rows is `sourced`, and each grades as an `authored` row does ([What a facet row is worth](#what-a-facet-row-is-worth)) |
| `reviewed` | no | `{ by, on }`: a second reader who checked the rows against the document, and the date |
| `silicon_rev` | when revisions differ | the list of revisions the facet covers; the case axis quartzite and galena read |

Class list: `resistor`, `capacitor`, `inductor`, `ferrite`, `fuse`, `diode`, `led`, `tvs`, `fet`, `bjt`, `gate_driver`, `mcu`, `fpga`, `opamp`, `regulator`, `adc`, `sensor`, `thermistor`, `ic`, `crystal`, `switch`, `connector`, `cable`, `testpoint`, `mounting_hole`, `net_tie`, `motor`. A facet of a class not in the list writes `class: ic`. A `class:` word outside the list is `R10201 syntax_unexpected` at the word (decision N14-C164: no code of its own is registered for it). An element made of board copper (a sense capacitor or electrode, a trace shunt, a printed inductor or antenna) is a part like any other: a facet with `mpn: none`, the class of what it is electrically, its copper pattern as `footprint`, and its value band with a string `source` (a field solver run, a measurement), so every row over it is `authored` and grades `assumed` until a bench fit narrows it; nothing derives the value from the layout in any tier (decision N14-C140). A solder jumper or 0 ohm option link that is closed in the build is a `resistor`-class part (`mpn: none` for a pad-only jumper, its resistance band with `source`); between two references it is the `at` site of a `bond` ([7.7](7_7_reference_layer.md)). One left open in the build is no cuprite part: its footprint carries `lithos.unfitted_option` or `dnp` ([7.20](7_20_interchange.md#the-layout-comparison)). Its reference prefix is R, not the layout's `SB` or `JP` (decision N14-C44). A link or contact a user operates (a button, a jumper header with its shunt, a solder jumper documented as a user option) is a `switch`-class part instead: its `states` entry is a case axis and every obligation is evaluated at each position ([7.4](7_4_case_space.md#state-axes)); a part with three or more positions (an SPDT, a 3-pin header, a rotary selector) lists them and one `paths` row per position. A part fitted in some builds only is `part .. when <axis>.<point>` over a `.build` axis (7.4, decision N14-C108, amending N14-C63 and Q329); alternative footprints and density variants stay v1.

## What a facet row is worth

The grade function of [chapter 2, 2.4.3](../lithos/02_boundaries/2_4_interface_catalogue.md) classes each value a proof reads. Cuprite adds these conditions to the kernel's `sourced` class (decision N14-C10):

A facet row is `sourced` (it can carry a claim to `proved`) only when all of these hold: the header `origin` is `.vendor` or `.handbook`; the header names a `document` with `sha256`; the row's `source` is `datasheet(page:, ..)`; the row's band is a guaranteed limit (a min, a max or both; a typ-only row is the CANON K31 form and never `sourced`); and the header carries `reviewed` with `by` different from `author`. A row that fails any of them, a row whose `source` is a string or `derived(<ident>)` (a loss sheet or a calculation) included, is `authored`: every claim that reads it grades `assumed`, and the ledger prints the cause as `facet_undocumented <part>` (no document hash or locator), `facet_unreviewed <part>` (no second reader) or `typ_only <row>`. Nothing here checks that the row matches the document: the hash pins which document was read and the review record names who read it. Register reset values and access kinds are the one facet content checked from silicon (`conform`, [quartzite, qz s28](../quartzite/README.md)).

## A two-pin LED

```cuprite
facet led_green_0603 {
    mpn: "FX-LED-G-0603", maker: "fixture", class: led, package: "0603",
    footprint: "LED_SMD:LED_0603_1608Metric",
    origin: .vendor, author: "t43",
    document: { name: "docs/fx_led_g_0603.pdf", rev: "A", sha256: "3b7e..a41c" },     // hash abbreviated in this listing
    reviewed: { by: "slice", on: "2026-11-15" },
    pins: {
        a: { pads: [2], kind: passive },                  // anode
        k: { pads: [1], kind: passive },                  // cathode
    },
    ratings: {
        i_f: { abs_max: 0mA..=30mA, operating: 0mA..=20mA },
        v_r: { abs_max: 0V..=5V },
    } source datasheet(page: 2, table: "absolute maximum ratings"),
    models: {
        forward: pwl(a -> k, [ { i: 1mA, v: 1.8V..=2.1V }, { i: 5mA, v: 1.9V..=2.2V }, { i: 20mA, v: 2.0V..=2.4V }, { i: 30mA, v: 2.0V..=2.6V } ])
                 source datasheet(page: 3, table: "electrical characteristics"),
    },
}
```

`pwl(a -> k)` is the forward characteristic from pin `a` to pin `k`: at each listed current the forward voltage lies in the band; between two points each end of the band is interpolated linearly; below the first point the device is taken as open at the first point's voltage; above the last point the model is not defined, and a case that lands there is `unproved: missing_fact <part>.<key>` (the row's key: `models.forward`, `models.pass`, `pins.<p>.drive_pwl`). A diode or LED with such a row is solved inline (7.10); only a nonlinear part with no PWL row needs a `dc_op` carry. The same form under `models.pass` is a pass path (`pass: pwl(in -> out, [..])`: a reverse block, an e-fuse, a load switch) and under `pins.<p>.drive_pwl` a drive model referenced to pin `q` (`drive: pwl(gha -> sha, [..])`); 7.10 reads each as a DC element.

## A two-position header that can carry a supply

```cuprite
facet hdr_2p {
    mpn: "FX-HDR-1X02", maker: "fixture", class: connector, package: "HDR-1x02-P2.54",
    footprint: "Connector_PinHeader_2.54mm:PinHeader_1x02_P2.54mm_Vertical",
    origin: .vendor, author: "t43",
    document: { name: "docs/fx_hdr_1x02.pdf", rev: "C", sha256: "c09d..77e2" },
    reviewed: { by: "slice", on: "2026-11-15" },
    family: fx.hdr2, genders: [plug, receptacle], keying: [a], pin_one: left,
    positions: {
        1: { pads: [1], current: 0A..=3A, voltage: 0V..=60V, order: normal, direction: bidir },
        2: { pads: [2], current: 0A..=3A, voltage: 0V..=60V, order: normal, direction: bidir },
    } source datasheet(page: 1, table: "ratings"),
    contact_r: 0mohm..=20mohm source datasheet(page: 1, table: "ratings"),
    mate_table: { hdr_2p: [1 <-> 1, 2 <-> 2] },
}
```

A connector facet has no `pins` section: its `positions` are its pins, addressed on a board as `<connector>.<position>` (`j3.1`) or, on a port, by the role the port's `pins { }` map gives the position (`j1.vin`). `hdr_2p.plug(2)` names the plug gender with two positions. A facet that stands for a connector family of several sizes (`lib.jst.ph`) lists the positions of its largest member, and `<facet>.<gender>(n)` is the member with positions `1` .. `n` of that list, each with its own row; an `n` above the list, or a count on a facet whose positions are named and not numbered, is `C51301 part_facts_differ` (decision N14-C152). The proto (`Power.dc.in`) and its bands are written on the board's `port`, not in the facet: the facet says what the contacts can carry, the port says what the board asks of them, and E6 checks one against the other. A connector facet may carry a default role map per proto, `Power.dc.in: { vin: 1, gnd: 2 }` (the only use of a proto key in a facet; a role's value is one position or a list, `Usb.C.sink: { vbus: [a4b9, b4a9], .. }`): a port placed `on` this facet with no `pins { }` map takes it; the bands stay on the port.

## A linear regulator

```cuprite
facet ldo_3v3_150ma {
    mpn: "FX-LDO-33-150", maker: "fixture", class: regulator, package: "SOT-23-5",
    footprint: "Package_TO_SOT_SMD:SOT-23-5",
    origin: .vendor, author: "t43",
    document: { name: "docs/fx_ldo_33_150.pdf", rev: "B", sha256: "51aa..0f3d" },
    reviewed: { by: "slice", on: "2026-11-15" },
    pins: {
        in:  { pads: [1], kind: power_in },
        gnd: { pads: [2], kind: ground },
        en:  { pads: [3], kind: signal, vih_min: 1.2V, vil_max: 0.4V, reset: high_z },
        nc:  { pads: [4], kind: nc },
        out: { pads: [5], kind: power_out },
    } source datasheet(page: 4, table: "pin functions"),
    ratings: {
        in:  { abs_max: -0.3V..=6.5V, operating: 2.7V..=5.5V },
        en:  { abs_max: -0.3V..=6.5V },
        out: { abs_max: -0.3V..=6.5V },
    } source datasheet(page: 5, table: "absolute maximum ratings"),
    regulator: {
        kind: linear,
        v_out: 3.3V +/- 2%,                               // over line, load and temperature
        i_max: 0mA..=150mA,
        dropout: 0mV..=250mV,                             // at i_max
        i_q: 20uA..=60uA,
        c_out: 1uF..=22uF, esr: 5mohm..=500mohm,          // the stable output-capacitor window
    } source datasheet(page: 6, table: "electrical characteristics"),
    power_states: {
        on:  { in: 20uA..=60uA },                         // quiescent; the load current is added by the budget (7.11)
        off: { in: 0uA..=1uA },                           // en low
    } source datasheet(page: 6, table: "electrical characteristics"),
    thermal: {
        t_j_max: 125degC,
        theta_jp: 50[K/W],                                // `basis: .guaranteed` (not read by the grammar yet); as the datasheet prints it, the unit required (`C53122 facet_unit_missing`); stored as the conductance `g_jp` = 0.02 W/K, a lower bound for a `.guaranteed` row (`.typ` or unstated makes E7 `estimated`; 7.3 `thermal`, decision N14-C130, N14-L621)
    } source datasheet(page: 5, table: "thermal information"),
}
```

The `regulator` section holds the envelope a regulator is checked against inline (7.10): the output band, the current limit, the dropout, the quiescent current and the stable `c_out` / `esr` window. A linear regulator's loss is computed inline from it and has no `dissipation` section.

The `pin_roles` section is a record from role to pin name, and an indexed role maps to a list of pin names in channel order: `pin_roles: { gate: g, drain: d, source: s }` (a FET); `pin_roles: { gate_hi_out: [gha, ghb, ghc], gate_lo_out: [gla, glb, glc], pwm_hi_in: [inha, inhb, inhc], pwm_lo_in: [inla, inlb, inlc], csa_in_p: [spa, spb, spc], csa_in_n: [sna, snb, snc], csa_out: [soa, sob, soc], phase_sh: [sha, shb, shc] }` (part of the `drv8323rs` fixture; `phase_sh[i]` is the switch-node sense pin of channel `i`, read by E26 clause 4, decision N14-L623; a driver facet with no `phase_sh` names `bridge_phase_pin:<bridge>` as not checked); `pin_roles: { force: [p1, p2], kelvin: [s1, s2] }` (a four-terminal shunt: `kelvin[k]` senses `force[k]`). A channel that a board names by letter (`csa(ch: a)`) is index 0 for `a`, 1 for `b`, in alphabet order.

## Sections of the first board

Seven spellings the sensor board's facets use, each printed once (decision N14-C154). Fixture values.

| Key | Form | On |
|---|---|---|
| `i2c` | `i2c: { i2c1: { mode: fast, rise_time_max: 300ns } }`: one record per bus controller of the part | an MCU or sensor that drives or joins an I2C bus |
| `i2c_target` | `i2c_target: { addr: 0x28, strap: { com3: 1 } }`: the address and what each pin adds when held high. The 7-bit address is `addr`, an `0x` literal, plus the weight of each `strap` pin held high; a weight is a whole number of at least 1, and a target with no address pin writes no `strap`. An `addr`, or a largest reachable address, above `0x7F` and a weight below 1 are refused at load `C53125 value_out_of_range`; the string form of `addr` and the list form of `strap` are `R10201 syntax_unexpected` (decisions N14-L909, N14-L910). A `strap` pin is read by E16 (decision N14-L919). An SPI target's address pins take the same form in v0.5 | an I2C target |
| `spi` | `spi: { mode: 0, cs: cs_n }` or `spi: { mode: [0, 3], cs: cs_n }`: the SPI mode, 2*CPOL + CPHA, or the list of modes a target accepts, and `cs`, the pin that selects it; a controller states no mode; a mode outside 0..=3 is refused at load `C53125 value_out_of_range` (decisions N14-L797, N14-L921) and a mode that is not an integer is `R10201 syntax_unexpected` | an SPI target |
| `feature` | `feature: mounting_hole`: the mechanical feature the part is | a `mounting_hole` class facet |
| `d` | `d: 3.2mm`: the hole diameter | the same |
| `conductive` | `conductive: true`: a `bond .. at <hole>` may land on it (7.7) | the same |
| `regulator.eta` | `regulator: { kind: buck_boost, .., eta: 0.85..=0.95 }`: the efficiency band a switching regulator's input current is computed with (7.11) | a switching regulator |
| `boot.word` | `boot: { sources: [flash, bootloader], pins: [pb8], word: optr }`: the option word a `register(..)` boot mode names (7.3) | an MCU |

An MCU's boot facts are the `boot` and `debug` sections of 7.3; no other record states them.

## States, paths and logic

Three sections state what a part connects and when ([7.3, Conduction paths](7_3_board_model.md#conduction-paths); [7.4, State axes](7_4_case_space.md#state-axes); decisions N14-C108, N14-C109). The generic classes ship theirs, so a resistor, diode, FET or two-terminal switch facet writes none, and a multi-element resistor or diode writes `elements` instead of `paths` ([Multi-element parts](#multi-element-parts)).

```cuprite
// excerpts: each facet shows only its `states`, `paths`, `elements` or `logic` section; pins, ratings and the rest are not repeated
facet hdr3_jumper { states: { pos: [a, b, off], set_by: .user },                       // a 3-pin header with one shunt
                    paths: [ { a: p1, b: p2, when: { pos: a } }, { a: p3, b: p2, when: { pos: b } } ] }
facet tmux1574    { paths: [ { a: s1a, b: d1, r: 0ohm..=4ohm, when: { sel: low,  en: high } },   // analog mux, one channel shown
                                 { a: s1b, b: d1, r: 0ohm..=4ohm, when: { sel: high, en: high } } ] }
facet avc1t45     { paths: [ { a: a, b: b, dir: a_to_b, when: { dir: high } },          // direction-controlled translator
                                 { a: a, b: b, dir: b_to_a, when: { dir: low } } ] }
facet bat54c      { elements: [a1 <-> k, a2 <-> k] }                                    // dual common-cathode diode: elements only, each with the class's forward path (Multi-element parts)
facet so8_nfet    { paths: [ { a: d1, b: s1, gate: g }, { join: [d1, d2, d3, d4] }, { join: [s1, s2, s3] } ] }
facet pmux_2in    { paths: [ { a: in1, b: out, one_of: src }, { a: in2, b: out, one_of: src } ] }   // a power mux: break-before-make, reverse blocking
facet lvc1g86     { logic: { y: { fn: xor, of: [a, b] } } }
facet lvc1g125    { logic: { y: { fn: buf, of: [a], when: { oe: low } } } }             // high impedance while oe is high
```

| Key | Meaning |
|---|---|
| `states.<name>` | `[<value>, ..]`, with `set_by: .user \| .pin \| .program \| .mate \| .build` beside it and, for `.pin`, `pin: <pin>` with `levels: [..]` in value order; one facet may state several (`states: { pos: [..], set_by: .user }` is the one-state form) |
| `paths[i]` | `a`, `b`: the two pins; `r`: the ohmic band (absent: the class's own row, `r`, `dcr`, `r_on`, `rds_on`); `model`: a key of `models` (`forward`, `pass`, `body`), a PWL element instead of an ohmic one; `dir`: the row passes a driver one way only; `gate`: a FET channel read by 7.10; `when`: a record of pin levels (`low`, `high`) and state values, all of which must hold; `one_of: <group>`: rows of one group never conduct together, a datasheet fact that takes `source` like any number |
| `paths[i].join` | pins joined inside the package (replaces the section `internal_nodes`) |
| `logic.<out pin>` | `fn` (`buf`, `inv`, `and`, `or`, `nand`, `nor`, `xor`, `mux` with `sel`), `of: [<pin>, ..]`, optional `when` (outside it the output is high impedance) |

An unknown key, a `when` key that is neither a pin nor a state of the facet, or a `fn` outside the list is `R10201 syntax_unexpected`. The planned tables `throws` and `hiz_when` are not added; `internal_nodes` is read as `join` rows and rewritten by `lithos fmt`.

## The ground a pin is read against

A pin row may state `v_ref: <ground pin>`, the ground pin of the part that the pin's levels are read against (`a: { pads: [5], kind: signal, v_ref: gnd1 }`); absent, the pin takes the part's `v_ref` (a facet key), else the part's one `ground` pin or one `join` set of them. An isolator states one word per pin. E12 reads the key to find the ground `ref` a member pin sits in ([7.5 E12](7_5_erc_obligations.md), decision N14-L903); a part with two grounds and no `v_ref` leaves its pins `unproved: missing_fact <part>.<pin>.v_ref`.

## Pin ranges and rating groups

Two forms keep a large facet (an MCU, an FPGA) to the size of its datasheet tables; both expand before the facet is hashed, so carries, messages and `H_phys` see only plain pins (decision N14-C123).

```cuprite
pins:   { pa[0..=3]: { pads: [10, 11, 12, 13] }, vdd: { pads: [1, 17], kind: power_in } },    // a ranged key takes one pad list per pin, in order
groups: { io_3v3: { pins: [pa[0..=15], pb[0..=7]], kind: signal, drive: push_pull, supply: vdd,
                    vih_min: 2.3V, vil_max: 1.0V, reset: high_z,
                    abs_max: { lo: -0.3V, hi: 0.3V, hi_from: vdd } } source datasheet(page: 61, table: "I/O static characteristics") },
```

A `groups` entry gives every pin it lists the fields it states (`pins` fields and the pin's `ratings` row alike); a field in the pin's own record overrides the group's; two groups that state one field for one pin are `C51301 part_facts_differ`. A range `x[a..=b]` is the pins `x<a>` .. `x<b>` wherever a pin name or a list of them is legal (`pins`, `ratings`, `af`, `io_banks.<bank>.pins`, a `groups` list). An `io_banks` entry stays its own section: a bank is a supply and a standards table, not a shared rating.

`std.tables.package` is the alias table of package names (`"SOT-23-5"`, `"SOT-25"`, `"SC-74A"` one row): the `package` equality of `any_of` members, of the facets of one identity (E13) and of a generic part's `package:` field compares canonical rows, so two vendors' names for one body match; a name in no row compares as its own string (decision N14-C124).

## Excerpt: an FPGA

```cuprite
facet fpga_ecp5_25_bg256 {
    // header (class: fpga), the remaining pins, ratings and rail_groups omitted in this excerpt
    pins: { cdone: { pads: [P5], kind: signal, reset: pull_down }, creset_b: { pads: [N5], kind: signal, input: true, reset: pull_up } },
    groups: { bank6: { pins: [c1, c2, d1], kind: signal, supply: vccio6, bank: b6, reset: high_z } },
    io_banks: { b6: { pins: [c1, c2, d1], vccio: [vccio6],
                      standards: { LVCMOS33: { out: 3.135V..=3.465V, in: 3.135V..=3.465V } } } },   // form only; the vendor's numbers go here
    io: { t_co: 0ns..=6.5ns, t_su: 0ns..=1.2ns, t_h: 0ns..=0.4ns },
    power_states: {                                                // what the part draws before, while and after it is configured
        unconfigured: { vcc: 0mA..=40mA,  vccio6: 0mA..=2mA },
        configuring:  { vcc: 0mA..=120mA, vccio6: 0mA..=10mA },
        configured:   { vcc: 0mA..=450mA, vccio6: 0mA..=60mA },     // the design's own draw is galena's power report; this row is the family ceiling the board budgets
    },
    boot:  { sources: [spi_master, spi_slave, jtag], pins: [cfg0, cfg1, cfg2], done: cdone },
    debug: { jtag: [tck, tms, tdi, tdo] },
    pin_roles: { config_done: cdone },
} source "FPGA family data sheet; numbers illustrative"
```

`unconfigured` is the part's state in `firmware_absent` (every user IO at its facet reset state, 7.3); `configuring` holds from reset release to `done`; `configured` is the state a `power_mode` line names for a running design (decision N14-C125). A board maps them like any power state (`power_mode run { fpga: configured }`), the budget reads the largest of the three where a mode does not say (7.11), and a `boot <fpga> { .. }` record selects one of `boot.sources` (7.3).

## Multi-element parts

A `resistor`, `capacitor`, `diode`, `led` or `tvs` facet with more than two pins lists its two-terminal elements in the section `elements: [<pin> <-> <pin>, ..]`, the pin-pair value a `mate_table` also uses, each pair in the order of the class's role pins (`p1`, `p2`; `a`, `k`): `elements: [p1 <-> p8, p2 <-> p7, p3 <-> p6, p4 <-> p5]` (an isolated four-resistor array), `elements: [a1 <-> k, a2 <-> k]` (a dual common-cathode diode). There is no tuple value: `(a, b)` in a facet is `R10201 syntax_unexpected` (lithos grammar, `destructure`; decision N14-C151). Such a facet writes no `paths` rows for its elements: each element is the class's own path (the diode's `forward` model, the resistor's `r`), so `elements` is the one way to write a dual diode or an array. Each element is a two-terminal part of the facet's class wherever cuprite reads one: the series path and the rail sources of [7.3](7_3_board_model.md#objects), the diode-OR and E4 ([7.5](7_5_erc_obligations.md)), the DC branches of [7.10](7_10_inline_versus_producer.md) and E6 per element. A value or rating row of the facet (`r`, `p`, `ratings.i_f`, `models.forward` written over the role pins, `pwl(a -> k, ..)`) holds for every element, its role pins read as that element's pins; a row written over a real pin name (`pwl(a2 -> k, ..)`) holds for that element only. Pins shared by elements (the common cathode `k`) join the elements at one node. A part of such a facet is not two-terminal for a `series` line (`C53112 series_part_not_two_terminal`, v0.5). The generic form is `generic.resistor { r: .., elements: <n> }` ([7.3 Quantities](7_3_board_model.md#quantities-and-tolerance)); a multi-element diode has no generic form. Decisions N14-C78, N14-C79, N14-C151.

## Excerpt: a bridge FET with its loss rows

```cuprite
facet fet_40v_2m5 {
    // header, pins (g, d, s), pin_roles (gate, drain, source; the drain tab is the pin of kind exposed_pad) and ratings omitted in this excerpt
    switching: {
        rds_on: { vgs: 10V, at_25degc: 1.9mohm..=2.5mohm, at_100degc: 2.4mohm..=3.6mohm },   // vgs: the gate drive the rows hold at (7.10)
        qg: 0nC..=62nC, v_th: 1.2V..=2.2V, t_sc_withstand: 3us..=10us,
    } source datasheet(page: 3, table: "electrical characteristics"),
    dissipation: [
        { drive: 0W..=2.5W, brake: 0W..=2.5W, coast: 0W..=0.05W, fault_safe: 0W..=0W,
          valid: { i_phase: 0A..=30A, v_bus: 18V..=30V, f_pwm: 10kHz..=25kHz, t_pad: -40degC..=100degC, modulation: [svm] } }
        source "loss sheet fx-40v r2, 100degC tab",
    ],
}
```

A `dissipation` section is a list of rows; each row gives a `Band<W>` per power mode and the `valid` box it was derived for: `i_phase`, `v_bus`, `f_pwm`, a temperature axis named by its reference (`t_pad` or `t_j`, the temperatures the row's losses hold over) and an optional `modulation` list. A row also states `tempco: .nonneg | .any` (default `.any`: the loss may fall with temperature, so the heat is the largest over the whole interval `temp_amb.lo ..= limit.hi`; `.nonneg` reads it at the `limit.hi` point), `basis: .max | .typ` (absent: `.typ`; a `.typ` band enters through the facet's `dissipation_margin_ratio`, `R26328 widening_zero` without it, and grades at most `estimated`) and the facet key `dissipation_margin_ratio` (decisions N14-L621, N14-L622). A board reads the rows whose box covers its operating point, its `part_temp` limit and its `drive` mode's `modulation`, taking per mode the largest `hi` of the covering rows (7.3, Loss box); no covering row is `R25901 temperature_not_covered`, and raising `part_temp` above every row's temperature axis is the same refusal until the facet gains a hotter row (decision N14-C20). The rows are steady losses per mode: in a Hi-Z mode (`coast`, `fault_safe`) body-diode conduction while regeneration charges the bus is a transient bounded by H14, not a steady loss. A second board at another PWM frequency adds a row; it does not edit the first. Adding a row changes no board's `H_phys` ([7.12](7_12_netlist_demand_select.md)). A row sourced by a loss sheet (a string or `derived(..)` source) is `authored` (above).

## A first MCU and a USB-C receptacle

Two facets a first board with an MCU and a USB-C connector needs, written by the board's author from the datasheets with no datasheet file in the package yet. With `origin: .assumed` and no `document`, every row is `authored`: `lithos check` runs every rule, each claim that reads a row grades `assumed`, and the ledger prints `facet_undocumented <part>` ([What a facet row is worth](#what-a-facet-row-is-worth)). The string `source` after each facet still covers its numbers (a number with no `source` is `R25903 row_without_source`). To make the rows `sourced` later, add the datasheet PDF to the package, write `origin: .vendor`, `document: { name, rev, sha256 }` with the file's real hash (`sha256: generated` is a conformance-fixture form only) and a `reviewed` record, and replace each string `source` by a `datasheet(page: ..)` locator.

```cuprite
facet mcu_qfn32_min {
    mpn: "FX-MCU-QFN32", maker: "fixture", class: mcu, package: "QFN-32",
    origin: .assumed, author: "board author",
    pins: {
        vdd:   { pads: [1, 17], kind: power_in },                  // two pads, one pin: joined by the pin itself
        vdda:  { pads: [5], kind: power_in },
        vss:   { pads: [16, 32], kind: ground },
        ep:    { pads: [33], kind: exposed_pad, joins: vss },      // E1: the pad must be on the vss net
        nrst:  { pads: [4], kind: signal, input: true, vih_min: 2.3V, vil_max: 1.0V, reset: pull_up },
        swdio: { pads: [23], kind: signal, reset: pull_up },
        swclk: { pads: [24], kind: signal, reset: pull_down },
        pa5:   { pads: [11], kind: signal, drive: push_pull, voh_min: 2.4V, vol_max: 0.4V, ioh: 8mA, iol: 8mA,
                 vih_min: 2.3V, vil_max: 1.0V, reset: high_z },    // ioh, iol: the current voh_min, vol_max hold at (E8)
        pa11:  { pads: [21], kind: signal, reset: high_z },
        pa12:  { pads: [22], kind: signal, reset: high_z },
    },
    rail_groups: { vdd: [vdd, vdda] },
    af: { pa5: [spi1.sck, tim2.ch1], pa11: [usb.dm], pa12: [usb.dp] },
    ratings: {
        vdd:   { abs_max: -0.3V..=4.0V, operating: 3.0V..=3.6V },  // against vss, the one ground pin
        vdda:  { abs_max: -0.3V..=4.0V, operating: 3.0V..=3.6V },
        nrst:  { abs_max: { lo: -0.3V, hi: 0.3V, hi_from: vdd } }, // -0.3V ..= V(vdd) + 0.3V
        swdio: { abs_max: { lo: -0.3V, hi: 0.3V, hi_from: vdd } },
        swclk: { abs_max: { lo: -0.3V, hi: 0.3V, hi_from: vdd } },
        pa5:   { abs_max: { lo: -0.3V, hi: 0.3V, hi_from: vdd } },
        pa11:  { abs_max: { lo: -0.3V, hi: 0.3V, hi_from: vdd } },
        pa12:  { abs_max: { lo: -0.3V, hi: 0.3V, hi_from: vdd } },
    },
    power_states: {
        run:   { vdd: 1mA..=12mA, vdda: 0mA..=1mA },
        stop1: { vdd: 0uA..=50uA, vdda: 0uA..=5uA },
    },
} source "authored from the vendor datasheet rev 3, tables 5, 6 and 21; no file in the package yet"

facet usbc_16p_receptacle {
    mpn: "FX-USBC-16P", maker: "fixture", class: connector, package: "USB-C-16P",
    origin: .assumed, author: "board author",
    family: fx.usbc, genders: [receptacle], pin_one: left,
    positions: {
        a4b9:  { pads: [A4, B9], current: 0A..=3A, voltage: 0V..=20V, order: normal, direction: bidir },
        b4a9:  { pads: [B4, A9], current: 0A..=3A, voltage: 0V..=20V, order: normal, direction: bidir },
        a1b12: { pads: [A1, B12], current: 0A..=3A, voltage: 0V..=20V, order: first, direction: bidir },
        b1a12: { pads: [B1, A12], current: 0A..=3A, voltage: 0V..=20V, order: first, direction: bidir },
        a5:    { pads: [A5], current: 0A..=0.5A, voltage: 0V..=5.5V, order: normal, direction: bidir },
        b5:    { pads: [B5], current: 0A..=0.5A, voltage: 0V..=5.5V, order: normal, direction: bidir },
        a6:    { pads: [A6], current: 0A..=0.5A, voltage: 0V..=5.5V, order: normal, direction: bidir },
        b6:    { pads: [B6], current: 0A..=0.5A, voltage: 0V..=5.5V, order: normal, direction: bidir },
        a7:    { pads: [A7], current: 0A..=0.5A, voltage: 0V..=5.5V, order: normal, direction: bidir },
        b7:    { pads: [B7], current: 0A..=0.5A, voltage: 0V..=5.5V, order: normal, direction: bidir },
        a8:    { pads: [A8], current: 0A..=0.5A, voltage: 0V..=5.5V, order: normal, direction: bidir },
        b8:    { pads: [B8], current: 0A..=0.5A, voltage: 0V..=5.5V, order: normal, direction: bidir },
        shell: { pads: [S1, S2, S3, S4], current: 0A..=1A, voltage: 0V..=20V, order: first, direction: bidir },
    },
    Usb.C.sink: { vbus: [a4b9, b4a9], gnd: [a1b12, b1a12], cc1: a5, cc2: b5, dp: [a6, b6], dn: [a7, b7],
                  sbu1: a8, sbu2: b8, shield: shell },             // default role map: a port `on` this facet takes it
} source "authored from the receptacle datasheet, ratings table; no file in the package yet"
```

The A6 and B6 contacts are two positions, joined only on the board: the role map binds `dp` to both, so the port's `dp` member is the pair and E6 reads the sum of their ratings (decision N14-C60). A board places them as `part u2: mcu_qfn32_min;` and `port usb: Usb.C.sink on usbc_16p_receptacle { .. }`; the worked sink, with its two `Rd` resistors and ESD part, is in [7.6](7_6_interface_protos.md#a-usb-c-sink). A generic class that exports no pin functions (`generic.mcu`, 7.3) cannot stand in for the MCU facet: an MCU is wired through its own facet's pins and `af` rows.

## What ships

No part library ships. The facets that this specification's examples and the conformance cases cite ship as fixture packages in the conformance tree (`conformance/cuprite/_fixtures/pkgs/<package>/facets.cupp`): `lib.generic` (the LED, header and mounting hole of 7.19 and the 12 AWG cable of 7.2), `lib.example` (the regulator above, the FET, gate driver, four-terminal shunt, bus capacitor, motor, input and encoder headers, brake resistor, reverse block (its `out` a `power_out` pin with no `v`, its pass path a `models.pass` row, 7.10) and clock supervisor of `esc_a` and `esc_f`), and the part identities the examples place (`lib.st`, `lib.ti`, `lib.bosch`, `lib.jst`, `lib.tag_connect`, `lib.amass`, `lib.belden`, `lib.molex`), each row with `source` and each facet with a `document` record and a review record. A workspace uses them by path dependency.

**Fixture values (decision N14-C152).** A fixture facet under a real part name (`lib.st.stm32g474ceu6`, `lib.ti.tps63001drcr`, `lib.bosch.bno055`, `lib.jst.ph`, `lib.tag_connect.tc2030`) carries the identity only: its `mpn` is a fixture string (`"FX-.."`), its `maker` is `"fixture"`, its `document` names a fixture file with `sha256: generated`, its pin set is the pins the examples wire, and every number is a fixture value chosen so that the worked numbers of this specification hold (the file header says which section fixes which number). It is not a transcription of a vendor datasheet, asserts nothing about the real part and is not for a real board; a team that places the real part authors its facet from the datasheet ([From a datasheet to a facet](#what-ships), below). No document file is in the tree, so the hash is the fixture build's.

What is written today, by package: `lib.generic` (`led_green_0603`, `hdr_2p`, `mounting_hole_m3`, `cable_2c_12awg`), `lib.st` (`stm32g474ceu6`, with its quartzite firmware facet `stm32g474.qzf` beside it), `lib.ti` (`drv8323rs`, `drv8323rh`, `tps63001drcr`), `lib.bosch` (`bno055`), `lib.jst` (`ph`), `lib.tag_connect` (`tc2030`), `lib.example` (`bldc_24v`, `osc_8m_50ppm`, `fet_40v_2m5`, `shunt_1m_2512`) and `lib.fx` (the cards' parts, [cards](cards/CARDS.md)). With these every `use` line of the 7.19 `sensor_board` resolves, so that board checks from this specification and the fixture tree. Not written yet: the rest of `lib.example` (`ldo_3v3_150ma` is printed above and may be copied; `hdr_3p` and the other `esc_a` parts are not), `lib.amass`, `lib.belden`, `lib.molex` (the 7.2 listings that use them are illustrative), and the firmware-facet content listed in the header of `stm32g474.qzf`. They are the example set, written to show the form and to run the cases; a team authors the facets of its own bill of materials. The only other facets that ship are those of the kit board packages below. `generic.<class>` specs ([7.3](7_3_board_model.md#quantities-and-tolerance)) stand in for any part not yet chosen. The board importer is v0.5 ([7.21](7_21_v0_cut_and_tiers.md)): `cup import kicad <file>` writes a board skeleton and one facet stub per MPN, and `cup facet new --from kicad_sym:<library>:<symbol>` writes one stub, each with pins and pads filled, every number absent and every row over it graded `sketch`.

**Part generators (v0; decision N14-C146, lithos N14-L398).** `cup facet new --from <format>:<file> [--part <name>]` writes one `.cupp` facet from a vendor data file the user supplies: `cubemx:` (an MCU description XML), `atdf:`, `bsdl:`, `ibis:`, `csv:` (a vendor pinout table). The SVD register generator writes a quartzite `.qzp` skeleton and is quartzite's (qz s16). Rules:
- lithos ships no vendor file and copies none into a package; the generator reads the path given and records the file's name and sha256 in the facet header (`generated_from`). Whether a vendor file's terms let a team publish a facet made from it is the team's question (redistribution terms UNVERIFIED, r3 decision L15).
- A generator is not a source. Every generated field has leaf class `authored`, exactly as if typed, and the row says `source generated(<format>, "<file>")`; it becomes a sourced fact only when a person checks it against the datasheet and replaces the locator with `datasheet(page:, table:)` (What a facet row is worth, above).
- A generator fills what its file states (pins and pads, pin kinds, the `af` table, banks and groups, whatever electrical rows the format carries) and writes nothing it would have to guess: an absent number stays absent and prints as `unproved: missing_fact <part>.<row>` when a claim reads it. The field-by-field mapping per format is not specified in this revision (which fields each format carries was not checked: UNVERIFIED); it lands with the generator's conformance cases.
- Output is deterministic for one file and one toolchain, so a regenerated facet diffs clean; hand edits live in the file and a rerun never overwrites an existing facet without `--force`.

**First-party parts (v0; decision N14-C147, r3 decision S1).** Beside the example fixtures above, v0 carries hand-authored facets, written from the datasheets and graded `authored`, for three MCUs and the two kit boards below: the STM32G4 part the fixtures already use (`lib.st.stm32g474ceu6`, Cortex-M4F, the part [7.19](7_19_complete_example.md) places), one STM32G0 part (ARMv6-M, no FPU; the same generator path) and the ATmega328P (AVR; the `atdf:` path). The STM32G0 part number, the ATmega328P orderable variant and package, the dev boards they are bought on and their availability are not chosen or checked here (UNVERIFIED); no facet value of either is asserted by this specification and neither facet is written yet. RP2040 is first on the v0.5 list (dual core, quartzite CUT-QZ-10). These are fixtures for the first programs and the conformance cases, not the start of a part library.

**From a datasheet to a facet.** The order that works, for the regulator of [A linear regulator](#a-linear-regulator): (1) header from the first page and the ordering table: `mpn`, `maker`, `class`, `package` for the exact orderable part, one facet per variant (7.3 CU-F5); (2) `pins` from the pin-function table: name, pad numbers, `kind` (supply in `power_in`, the regulated output `power_out`, the return `ground`, everything else `signal`, `analog`, `nc`), and for a signal pin its thresholds and `reset`; (3) `ratings` from the absolute-maximum table (`abs_max`) and the recommended-operating table (`operating`), per pin; (4) the class section from the electrical-characteristics table, taking the min and max columns as bands and never the typ column alone (a typ-only row is the CANON K31 form and grades `assumed`): for a regulator `v_out`, `i_max`, `dropout`, `i_q`, the `c_out` / `esr` window; (5) `power_states` from the supply-current rows, one state per operating condition the board will name; (6) `thermal` from the thermal-information table, written as printed (`[K/W]`); (7) one `source datasheet(page:, table:)` per table after the record's `}`. Then run `lithos check`: each row a claim reads and the facet lacks prints as `unproved: missing_fact <part>.<row>`, which is the list of what to type next. The facet is `authored` until the document hash and a second reader are added ([What a facet row is worth](#what-a-facet-row-is-worth)).

**Kit board packages (decision N14-C105).** Each galena kit ships one cuprite board package per conformance board (galena 6.15): `cuprite:kit.lattice.ecp5_evn@1` (the Lattice ECP5 evaluation board) and `cuprite:kit.lattice.ice40up_brk@1` (the Lattice iCE40 UltraPlus breakout board). They are first-party fixtures like the `lib.*` packages: a complete `board` source with its facets, each row with `source` (the board's user guide and schematic, the FPGA data sheet), kept under `conformance/cuprite/_fixtures/pkgs/kit.lattice.<board>/` and published with the kit release, so `use cuprite:kit.lattice.ecp5_evn@1.board_netlist as board;` resolves with no authored board. They are not a part library: a design on any other board authors a board (a stub board, [7.2](7_2_system_scope.md)) and the FPGA facet with it. Neither package is written yet; the names below are the contract its source and galena's examples keep.

| Name | Kind | Both boards | Read by |
|---|---|---|---|
| `fpga` | part | the FPGA, facet class `ic` with `pins`, `rail_groups`, `power_states`, `io_banks` and the pad timing rows `io.t_co`, `io.t_su`, `io.t_h` | galena kit (part family, balls), E5, E11 |
| `osc` | net, clock role | the board oscillator's output, with the oscillator part's `freq` band (12 MHz on `ice40up_brk`) | galena 6.7 (`from board.osc`) |
| `btn_rst` | net | the reset button, active level stated by its pull | galena 6.7 reset source |
| `led0` .. `led<n-1>` | nets | one per user LED, each with its series resistor and LED part | `fpga_if` members |
| `btn0` .. `btn<n-1>` | nets | one per user button or DIP position (`ecp5_evn` only) | `fpga_if` members |
| `uart_tx`, `uart_rx` | nets | the USB bridge's UART pair, named from the FPGA's side (`ecp5_evn` only) | `fpga_if` members |
| `j<n>` | connector | each expansion header, its positions members of nets `j<n>_<position>` | `fpga_if` members |
| `vccio<bank>` | rail | one per IO bank supply as the board's jumpers leave it by default | E11 |

The facet section `io_banks` is what the IO-standard half of E11 reads ([7.5](7_5_erc_obligations.md), v0, decision N14-C104): one entry per IO bank with `pins` (the balls of the bank), `vccio` (its `power_in` supply pins) and `standards` (per IO standard the legal VCCIO band for `out` and for `in`, each with `source`):

```cuprite
io_banks: {
  b6: { pins: [c1, c2, d1], vccio: [vccio6],
        standards: { LVCMOS33: { out: 3.135V..=3.465V, in: 3.135V..=3.465V },
                     LVCMOS18: { out: 1.71V..=1.89V,   in: 1.71V..=1.89V } } source "FPGA family data sheet, sysI/O recommended operating conditions" },
}
```

The bands above show the form and are not copied from a data sheet; the package rows carry the vendor's numbers. A user-authored FPGA facet states the same section, else every bound port with an `io_standard` is `unproved: missing_fact <part>.io_banks`.

**Drive type and drive model (decision N14-C102).** `drive` on a pin is the driver type only (`drive: push_pull`). The closed list of `drive` words is `push_pull`, `open_drain`, `open_source`, `tri_state` and `source`; `open_drain` pulls the net low, so its net rests high, and `open_source` pulls it high, so its net rests low (decision N14-L911). The PWL output model of a pin is the key `drive_pwl` (`pins.<p>.drive_pwl: pwl(..)`); where 7.5 and the decisions N14-C92 and N14-C93 say "a `drive` model" they mean this row. The BLDC fixture facets are not printed here: `drv8323rs`, `drv8323rh`, `fet_40v_2m5` and `stm32g474ceu6` (the cards' `stm32g4`) are written as fixture-value facets in the fixture tree (What ships), `drv8323` and `fet_40v_onepoint` are not written; printing them, with the numbers 7.19 and lithos 14.5.5 constrain, stays open spec work.

Up: [cuprite index](README.md) | Prev: [7.3a Grammar](7_3a_grammar.md) | Next: [7.4 Case space](7_4_case_space.md)
