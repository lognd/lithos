# 7.19 Complete examples

Status: current

Up: [cuprite](README.md) | Prev: [7.18 Diagnostics](7_18_diagnostics.md) | Next: [7.20 Interchange](7_20_interchange.md)

Five boards. The first, `blink rev a`, is the smallest board that checks. `ldo_led rev a` adds a regulator and `tiny_mcu rev a` a small MCU with its facet, a button and a programming header; the three are complete and v0 only. The fourth, `sensor_board rev b`, is a battery-fed IMU board: a buck-boost chain from a 3.0V..4.2V cell to 3.3V, a strap-set address, a quartzite-proved exclusivity claim, a `part_temp` row fluorite proves, and the `mech { }` block hematite reads. The fifth, `esc_a rev r1`, is a BLDC three-phase inverter: a gate driver, two bridges (the three-phase bridge and a brake chopper), sense chains, the drive obligation rows of [7.3](7_3_board_model.md) and [7.5](7_5_erc_obligations.md), and the drive plant. Part numbers are illustrative; the library facets are authoritative for every number.

## First board

The smallest board that checks: a resistor and an LED across a 5 V header. It uses cuprite only, v0 only, and the two fixture facets `led_green_0603` and `hdr_2p` printed complete in [7.3b](7_3b_facet_files.md).

Run it with `lithos check` after the setup of [chapter 1, 1.7](../lithos/01_overview/1_7_starting_a_new_design.md) (`lithos init`, a manifest, and the two fixture facets of [7.3b](7_3b_facet_files.md) in `pkgs/lib.generic`); the table below is that command's output.

```cuprite
use lib.generic.led_green_0603 as led_green;
use lib.generic.hdr_2p;

board blink rev a {
    boundary { temp_amb: 0degC..=40degC source "desk use" }       // required: the temperature band every rating is read over
    derating: none;                                       // required: none, or a policy package; `none` is a decision, not a gap, and blocks no release; the release record states `derating: none` (decision N14-L625)
    layout: none source "breadboard build";               // required: where the layout is, or that there is none (7.14, 7.20); `none` blocks no release (what does: the `generic.*` parts, below)
    power_mode on { }                                     // required: at least one mode; no part here has power states

    port j1: Power.dc.in on hdr_2p.plug(2) {              // a connector that brings power in is a port
        v_oc: 4.75Vdc..=5.25Vdc source "supply label",
        i: 0mA..=100mA source "authored allowance",
        z_src: 0.1ohm..=1ohm source "supply and lead, authored",
        transient: none(because: "bench supply on a lead shorter than 1 m"),
        pins { vin: 1, gnd: 2 },
    }
    part r1: generic.resistor { r: 330ohm +/- 5%, size: 0603 }   // a spec, not yet a bought part: grade sketch
    part d1: led_green;

    rail v5 from j1.vin { r1.p1 }                         // a rail: a power net with one source
    net led_a: analog { r1.p2, d1.a }                     // only passive pins: the net type is analog
    ref gnd: ground { j1.gnd, d1.k }                           // no implicit ground

    testpoint tp_v5: Probe { net: v5, class: .pad, side: .top }     // E15: every rail and ground has a probe
    testpoint tp_gnd: Probe { net: gnd, class: .pad, side: .top }

    require led_current: d1.i <= 15mA;
}
```

| Check | Result |
|---|---|
| E1 to E4 | pass: every pin is on a net; `v5` has one source, the port role `j1.vin` |
| E6 `C50601 current_rating` | proved: the LED current is the intersection of the resistor load line with the facet's PWL forward row, `7.3mA..=10.6mA` (upper end: 5.25 V, 313.5 ohm, `v_f.lo` 1.94 V; lower end: 4.75 V, 346.5 ohm, `v_f.hi` 2.23 V; `v_f` is read from the PWL row at the solved current, interpolated between its points, so at 10.6 mA the low end is 1.9 V + (2.0 V - 1.9 V) x (10.6 - 5) / (20 - 5) = 1.94 V, and at 22.8 mA in the edit below it is 2.0 V), inside `d1.ratings.i_f.operating` (`0mA..=20mA`) and inside the header's 3 A contact rating; on `r1` E6 reads `unproved: missing_fact <r1.ratings.p>` (a generic spec bounds no power rating) until a facet is picked |
| `require led_current` | proved: 10.6 mA is at most 15 mA; grade `sketch`, because `r1` is a generic spec |
| E15 | pass: `tp_v5`, `tp_gnd` |
| `lithos check --release` | refused with `R26308 sketch_at_release` on `r1` until it names a facet or carries an adopted `part_pick` ([7.12](7_12_netlist_demand_select.md)), To clear it, replace `r1` by a picked part (`lithos derive` writes a `part_pick` carry; adopt it, or write `part r1: <a resistor facet>;`). The `layout: none source "..";` line is right for a board built with no copper of its own (a breadboard build, [7.14](7_14_pcb_intent_layout.md)): no layout row is due and the release record prints `layout: none`; once a layout exists, write `layout: kicad_pcb("blink.kicad_pcb", origin: [0mm, 0mm]);` and the comparison of [7.20](7_20_interchange.md) runs (`C53602 layout_unchecked` if it has not) |

| Edit | Result |
|---|---|
| delete the `boundary` line (or `derating`, `layout`, `power_mode`) | `C53110 board_declaration_missing` |
| write `connector j1: hdr_2p.plug(2) { side: .top }` and `rail v5 from j1.1 { .. }` | `C50401 supply_back_fed`: a connector position is not a source; make it a `port` |
| write `net led_a: push_pull { .. }` | `C50303 net_type_mismatch`: no member can drive it |
| change `r1` to `150ohm` | `C50601 current_rating` refuted: up to 22.8 mA through `d1` (5.25 V, 142.5 ohm, `v_f.lo` 2.0 V), above the 20 mA operating rating |
| delete `tp_gnd` | `C51501 rail_unprobed` |

## LDO and LED

A 5 V header, the 3.3 V regulator of [7.3b](7_3b_facet_files.md#a-linear-regulator) and an LED: the smallest board with a derived rail, a budget and a part that has power states. Complete; v0 only.

```cuprite
use lib.generic.led_green_0603 as led_green;
use lib.generic.hdr_2p;
use lib.example.ldo_3v3_150ma as ldo;

board ldo_led rev a {
    boundary { temp_amb: 0degC..=40degC source "desk use" }
    derating: none;
    layout: none source "breadboard build";
    power_mode on { u1: on }                              // the regulator has two power states (on, off): the mode says which

    port j1: Power.dc.in on hdr_2p.plug(2) {
        v_oc: 4.75Vdc..=5.25Vdc source "supply label", i: 0mA..=100mA source "authored allowance",
        z_src: 0.1ohm..=1ohm source "supply and lead, authored",
        transient: none(because: "bench supply on a lead shorter than 1 m"),
        pins { vin: 1, gnd: 2 },
    }
    part u1: ldo;
    part c_in:  generic.capacitor { c: 1uF +/- 10%, dielectric: .x7r, v: 0V..=10V, size: 0603 }
    part c_out: generic.capacitor { c: 2.2uF +/- 10%, dielectric: .x7r, esr: <= 50mohm, v: 0V..=10V, size: 0603 }
    part r1: generic.resistor { r: 330ohm +/- 5%, size: 0603 }
    part d1: led_green;

    rail v5 from j1.vin { u1.in, u1.en, c_in.p1 }         // en on the input rail: on whenever 5 V is
    rail v3v3 from u1.out { c_out.p1, r1.p1 }
    net led_a: analog { r1.p2, d1.a }
    ref gnd: ground { j1.gnd, u1.gnd, c_in.p2, c_out.p2, d1.k }
    unused { u1.nc }: nc;

    testpoint tp_v5: Probe { net: v5, class: .pad, side: .top }
    testpoint tp_3v3: Probe { net: v3v3, class: .pad, side: .top }
    testpoint tp_gnd: Probe { net: gnd, class: .pad, side: .top }

    require led_current: d1.i <= 10mA;
    require budget: v3v3.i_load <= u1.out.i_max over power_mode;
}
```

| Check | Result |
|---|---|
| E4 | pass: `v5` has the source `j1.vin`; `v3v3` the `power_out` pin `u1.out` |
| `C53116 regulator_out_of_range` | `v_in` 4.75 V..5.25 V inside `operating` 2.7 V..5.5 V; `dropout`: 4.75 V - 3.366 V = 1.38 V, above 0.25 V; `c_out`: the ESR bound closes that half, the capacitance half is `unproved: missing_fact c_out.bias_curve` until a part is picked (7.6) |
| `require led_current` | proved: at most (3.366 V - 1.94 V) / 313.5 ohm = 4.5 mA; grade `sketch` (generic parts) |
| `require budget` | proved: the LED's 4.5 mA is inside `i_max` 150 mA; `j1.i_draw` is that plus `i_q` 60 uA, inside the port's 100 mA (7.11) |
| delete `u1: on` from the mode | `unproved: missing_fact u1.state(on)` (7.3a) |
| delete `unused { u1.nc }: nc;` | `C50101 unconnected_pin` on `u1.nc`: a pin left open is written down |

## A small MCU board

An 8-pin MCU on the regulator above, with an LED, a button and a one-wire programming header: what a first firmware (quartzite G.0) needs from cuprite. The MCU is an ATtiny412 (SOIC-8), a part that can be bought; its facet is written here in full by the board's author, so it is `origin: .assumed` and every row grades `assumed` (7.3b). The pin numbers are the data sheet's; the electrical numbers are illustrative values at a 3.3 V supply and are to be replaced, row by row, from the current data sheet before any use.

```cuprite
// tiny412.cupp
facet attiny412_ssn {
    mpn: "ATTINY412-SSN", maker: "Microchip", class: mcu, package: "SOIC-8",
    footprint: "Package_SO:SOIC-8_3.9x4.9mm_P1.27mm",
    origin: .assumed, author: "board author",
    pins: { vdd: { pads: [1], kind: power_in }, gnd: { pads: [8], kind: ground },
            pa6: { pads: [2] }, pa7: { pads: [3] }, pa1: { pads: [4] }, pa2: { pads: [5] }, pa3: { pads: [7] },
            pa0: { pads: [6], kind: signal, reset: pull_up } },                    // UPDI / reset pin
    groups: { io: { pins: [pa1, pa2, pa3, pa6, pa7], kind: signal, drive: push_pull, supply: vdd, reset: high_z,
                    voh_min: 2.7V, vol_max: 0.6V, ioh: 5mA, iol: 5mA, vih_min: 2.31V, vil_max: 0.99V,
                    pull_up: 20kohm..=50kohm, abs_max: { lo: -0.5V, hi: 0.5V, hi_from: vdd } } },
    af: { pa1: [twi0.sda], pa2: [twi0.scl], pa3: [tca0.wo3], pa6: [usart0.txd], pa7: [usart0.rxd] },
    ratings: { vdd: { abs_max: -0.5V..=6V, operating: 1.8V..=5.5V }, pa0: { abs_max: { lo: -0.5V, hi: 0.5V, hi_from: vdd } } },
    power_states: { run: { vdd: 0mA..=5mA }, standby: { vdd: 0uA..=10uA } },
    boot:  { sources: [flash] },
    debug: { updi: [pa0] },
} source "authored from the ATtiny212/412 data sheet; electrical rows illustrative, unreviewed"
```

```cuprite
use lib.generic.led_green_0603 as led_green;
use lib.generic.hdr_2p;
use lib.example.ldo_3v3_150ma as ldo;
use lib.example.hdr_3p;                                   // illustrative: the 3-position form of hdr_2p
use parts.tiny412.attiny412_ssn as tiny;                  // the workspace package that holds tiny412.cupp

board tiny_mcu rev a {
    boundary { temp_amb: 0degC..=40degC source "desk use" }
    derating: none;
    layout: none source "breadboard build";
    power_mode run { u1: on, u2: run }

    port j1: Power.dc.in on hdr_2p.plug(2) {
        v_oc: 4.75Vdc..=5.25Vdc source "supply label", i: 0mA..=100mA source "authored allowance",
        z_src: 0.1ohm..=1ohm source "supply and lead, authored",
        transient: none(because: "bench supply on a lead shorter than 1 m"),
        pins { vin: 1, gnd: 2 },
    }
    connector j_prog: hdr_3p.plug(3) { side: .top }       // 1 UPDI, 2 3V3, 3 GND: a programming header is a connector, not a port
    part u1: ldo;
    part u2: tiny;
    part c_in:  generic.capacitor { c: 1uF +/- 10%, dielectric: .x7r, v: 0V..=10V, size: 0603 }
    part c_out: generic.capacitor { c: 2.2uF +/- 10%, dielectric: .x7r, esr: <= 50mohm, v: 0V..=10V, size: 0603 }
    part c_d:   generic.capacitor { c: 100nF +/- 10%, dielectric: .x7r, v: 0V..=10V, size: 0402 }
    part r1: generic.resistor { r: 1kohm +/- 5%, size: 0603 }
    part r2: generic.resistor { r: 10kohm +/- 5%, size: 0603 }             // button pull-up
    part d1: led_green;
    part sw1: generic.switch { r_on: <= 100mohm, i: >= 10mA, v: >= 5V }    // a push button: its `pos` state is a case axis (7.4)

    rail v5 from j1.vin { u1.in, u1.en, c_in.p1 }
    rail v3v3 from u1.out { c_out.p1, c_d.p1, u2.vdd, r2.p1, j_prog.2 }
    ref gnd: ground { j1.gnd, u1.gnd, c_in.p2, c_out.p2, c_d.p2, u2.gnd, d1.k, sw1.p2, j_prog.3 }
    net led: push_pull { u2.pa3 as gpio.out, r1.p1 }
    net led_a: analog { r1.p2, d1.a }
    net btn: open_drain { u2.pa6 as gpio.in, sw1.p1, r2.p2 }   // the closed contact pulls low; r2 pulls high
    net updi: push_pull { u2.pa0, j_prog.1 }              // no `as`: the pin keeps its reset function
    unused { u1.nc }: nc;
    unused u2: analog;                                    // pa1, pa2, pa7: left as they reset

    boot u2 { mode: fixed -> .flash, debug: updi, reset: none }

    testpoint tp_v5: Probe { net: v5, class: .pad, side: .top }
    testpoint tp_3v3: Probe { net: v3v3, class: .pad, side: .top }
    testpoint tp_gnd: Probe { net: gnd, class: .pad, side: .top }

    require led_current: d1.i <= 5mA;
    require budget: v3v3.i_load <= u1.out.i_max over power_mode;
}
```

| Check | Result |
|---|---|
| E2, E3 on `btn` | one pull path (`r2`) at every case point; the two positions of `sw1` are the case axis `sw1.pos`: `open`, the net is at `v3v3` through 10 kohm, above `vih_min`; `closed`, the contact holds it at ground through at most 100 mohm, below `vil_max` |
| E8 on `led` | `voh_min` 2.7 V at 5 mA; the LED draws at most (3.366 V - 1.8 V) / 950 ohm = 1.6 mA |
| `boot`, E18 | `debug: updi` is a row of the facet's `debug` section, so `pa0` is the programming pin; the bench planner reaches it at `j_prog.1`; E18 is v0.5 |
| grade | every claim that reads `u2` grades `assumed`, cause `facet_undocumented u2`; the generic parts grade `sketch` |
| delete the `boot` line | the board still checks (7.3); quartzite gets no debug kind from it and the bench cannot flash |
| write `debug: swd` | `C53117 boot_incomplete`: `swd` is no row of the `attiny412_ssn` facet's `debug` section |
| write `net btn: push_pull { .. }` | `C50303 net_type_mismatch`: the only driver is a contact to ground |

## Sensor board

The listing below is v0 only and checks as printed. What v0.5 adds to this board is shown after it, in one fence, so no line of the first listing is refused by a v0 compiler (`C10001 construct_outside_tier`, [7.21](7_21_v0_cut_and_tiers.md); decision N14-M233).

As written the board has seventeen `generic.*` resistors, capacitors and an inductor (counted from the text), so it checks but releases only after each names a facet or carries an adopted `part_pick` ([7.12](7_12_netlist_demand_select.md)); until then `lithos check --release` refuses each with `R26308 sketch_at_release`. At v0.5 the board also needs a `stackup` record and a `layout_check` carry before release ([7.14](7_14_pcb_intent_layout.md)). Every facet it reads is in the fixture tree `conformance/cuprite/_fixtures/pkgs/` ([7.3b, What ships](7_3b_facet_files.md#what-ships)): `u1` in `lib.ti`, `u2` in `lib.st` (with the firmware facet `stm32g474.qzf` quartzite reads), `u3` in `lib.bosch`, `j1` and `j3` in `lib.jst`, `j2` in `lib.tag_connect`, `mh1` and `d1` in `lib.generic`. Those facets carry fixture values under the part names, not vendor data (decision N14-C152): the results below are the results of this listing against those files, and a real build of this board needs facets authored from the datasheets. The layout file `layout/sensor_board.kicad_pcb` is not in the tree, so the layout comparison of [7.20](7_20_interchange.md#the-layout-comparison) is the one check of this listing that cannot be run from the tree. A generic part's `size` is an EIA imperial code (decision Q326), so the 2.0mm x 1.6mm inductor body is `0806`.

The board is about 120 lines of cuprite (the `use` lines and the `board` block; the test after it excluded) for 22 parts, two connectors and the battery port, facets excluded, counted from the text; the KiCad schematic for the same board would be about 25 symbols on one sheet (an estimate), roughly one symbol per part, connector and port. Lines and symbols do not compare as sizes: the cuprite lines also hold rows a schematic does not carry, among them seven `require`, seven `testpoint` and one `part_temp` line and the ten-line `mech { }` block (counted from the text).

```cuprite
use lib.ti.tps63001drcr as bbreg;                      // 3.3 V fixed buck-boost, runs from 1.8 V in: a cell down to 3.0 V needs no headroom
use lib.st.stm32g474ceu6 as mcu;
use lib.bosch.bno055 as imu;
use lib.jst.ph as jst_ph;
use lib.tag_connect.tc2030;

board sensor_board rev b {
    boundary { temp_amb: -20degC..=60degC source "product spec 4.2" }   // an authored band, not a carry (CANON K61); read as board.boundary.temp_amb
    derating: std.policy.derating;                 // must be written; none is legal
    layout: kicad_pcb("layout/sensor_board.kicad_pcb", origin: [100mm, 100mm]);   // 7.20

    part u1: bbreg;
    part u2: mcu;
    part u3: imu;
    part mh1: lib.generic.mounting_hole_m3;
    part r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
    part r_scl: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
    part r_rst: generic.resistor { r: 10kohm +/- 5% ~ norm(3sigma), size: 0402 }
    part r_addr: generic.resistor { r: 10kohm +/- 5% ~ norm(3sigma), size: 0402 }     // pull-down holding the IMU address strap
    part r_bl: generic.resistor { r: 10kohm +/- 5% ~ norm(3sigma), size: 0402 }       // pull-up holding the IMU BOOT_LOAD pin high (normal run)
    part l1: generic.inductor { l: 2.2uH +/- 20%, i_sat: >= 1.5A, size: 0806 }        // placed between pins u1.l1 and u1.l2; its value and i_sat are not checked against u1 in v0 (7.21)
    part c_cap: generic.capacitor { c: 100nF.tol(-20%, +10%) ~ uniform, dielectric: .x7r, size: 0402 }  // IMU CAP pin reservoir
    part d1: lib.generic.led_green_0603;                  // status LED the blink step observes
    part r_led: generic.resistor { r: 1kohm +/- 5% ~ norm(3sigma), size: 0402 }       // about 1.3 mA from the 3.3 V pin at a 2.0 V forward drop
    part r_ledpd: generic.resistor { r: 100kohm +/- 5% ~ norm(3sigma), size: 0402 }   // 0.033 mA with the LED on (nominal; 0.04 mA at 3.366 V and 95 kohm, 7.11)
    part r_rx: generic.resistor { r: 100kohm +/- 5% ~ norm(3sigma), size: 0402 }      // pull-up so the UART rx line idles high with no cable fitted
    part r_bt: generic.resistor { r: 1Mohm +/- 1% ~ norm(3sigma), size: 0402 }        // battery divider, top: 2.1 uA at 4.2 V
    part r_bb: generic.resistor { r: 1Mohm +/- 1% ~ norm(3sigma), size: 0402 }        // battery divider, bottom: 2.1 V at 4.2 V, inside the 3.3 V ADC range
    part c_bat: generic.capacitor { c: 100nF.tol(-20%, +10%) ~ uniform, dielectric: .x7r, size: 0402 }   // ADC sample reservoir for the 500 kohm divider source
    part c_in: generic.capacitor { c: 4.7uF.tol(-20%, +10%) ~ uniform, dielectric: .x7r, size: 0603 }
    part c_out: generic.capacitor { c: 22uF.tol(-20%, +10%) ~ uniform, dielectric: .x7r, size: 0805 }   // 22uF so the DC-bias-derated value (about half at 3.3V for a class-II part; the picked facet's curve is authoritative, 7.3) stays in the 7.10 c_out window of u1
    part c_d2: generic.capacitor { c: 100nF.tol(-20%, +10%) ~ uniform, dielectric: .x7r, size: 0402 }  // local decoupling at u2.vdd
    part c_d3: generic.capacitor { c: 100nF.tol(-20%, +10%) ~ uniform, dielectric: .x7r, size: 0402 }  // local decoupling at u3.vdd
    connector j2: tc2030 { side: .top }                   // SWD, SWO and reset access (chapter 11, 11.6); the tc2030 facet is a pad pattern for a plug-in cable with no fitted component, so it exports with no MPN (7.20)
    connector j3: jst_ph.receptacle(3) { side: .bottom }  // UART access: 1 tx, 2 rx, 3 gnd (the bring-up plan's report channel); on the mount face, inside height_max.mount_face
    correlated { r_sda.r, r_scl.r }                       // one reel

    port j1: Power.dc.in on jst_ph.receptacle(2) { v_oc: 3.0Vdc..=4.2Vdc, i: 0mA..=500mA, capacity: 1900mAh..=2000mAh source "cell facet, 25degC",
                                                   surge: { level: 6Vdc, duration: 1ms, z_src: 100mohm } source "cell lead hot-plug, pack ICD r1",
                                                   esd: none(because: "internal cell lead; the enclosure carries the ESD posture"), pins { vin: 1, gnd: 2 } }

    ref gnd: ground { j1.gnd, u1.gnd, u2.vss, u2.ep, u3.gnd, c_in.p2, c_out.p2, c_d2.p2, c_d3.p2, c_cap.p2, r_addr.p2, j2.gnd, u1.pgnd, u1.ep, u1.ps, u3.ps0, u3.ps1, j3.3, d1.k, r_bb.p2, c_bat.p2, r_ledpd.p2 }
    ref chassis: chassis;
    bond gnd -> chassis at mh1;
    rail vbat from j1.vin { u1.in, u1.vina, u1.en, c_in.p1, r_bt.p1 }
    rail v3v3 from u1.out { u2.vdd, u2.vdda, u2.vref_p, u3.vdd, u3.vddio, r_sda.p1, r_scl.p1, r_rst.p1, c_out.p1, c_d2.p1, c_d3.p1, r_rx.p1, u1.fb, u2.vbat, j2.vref, r_bl.p1 }
        leak_allowed: 0uA..=50uA source "u1 facet `i_inj_max`: output clamp current tolerated with the regulator off";   // the E5 injection branch reads it (batt_div below)

    net sda1: open_drain { u2.pb9 as i2c1.sda, u3.sda, r_sda.p2 }
    net scl1: open_drain { u2.pb8 as i2c1.scl, u3.scl, r_scl.p2 }
    net imu_nrst: push_pull { u2.pb7 as gpio.out active_low, u3.nreset, r_rst.p2 }
    net imu_addr: strap { u3.com3, r_addr.p1 }            // address derived, never restated; r_addr.p2 is on gnd
        assumed(net_unreachable, because: "strap under the IMU package; identity readback covers it", expires: "2027-03-01")
    net sw1: analog { u1.l1, l1.p1 }                      // buck-boost switch node A
    net sw2: analog { u1.l2, l1.p2 }                      // buck-boost switch node B
    net imu_cap: analog { u3.cap, c_cap.p1 }
    net imu_bl: strap { u3.boot_load, r_bl.p2 }           // pulled to v3v3 through r_bl
        assumed(net_unreachable, because: "BOOT_LOAD strap under the IMU package; a part stuck in bootloader mode fails imu_id", expires: "2027-03-01")
    net swdio: push_pull { u2.pa13, j2.swdio }
    net swclk: push_pull { u2.pa14, j2.swclk }
    net nrst: open_drain { u2.nrst, j2.nrst }             // pulled up inside u2 (facet reset-state row): the pull path E3 asks for; reachable through connector j2 (E16)
    net swo: push_pull { u2.pb3, j2.swo }                 // trace output
    net led: push_pull { u2.pa5 as gpio.out, r_led.p1, r_ledpd.p1 } safe(off: low);   // board.led, active high; r_ledpd holds it low before firmware runs
    net led_a: analog { r_led.p2, d1.a }
    net uart_tx: push_pull { u2.pa9 as usart1.tx, j3.1 }
    net uart_rx: push_pull { u2.pa10 as usart1.rx, j3.2, r_rx.p2 }   // j3.2 is the external driver (E2); unmated, r_rx holds the line high; mated, E5 and E8 read the far-end port bands of the system that mates j3 (decision Q559)
    net batt_div: analog { u2.pa0 as adc1.in1, r_bt.p2, r_bb.p1, c_bat.p1 }   // board.batt_div.ratio = r_bb / (r_bt + r_bb); with v3v3 off pa0 sees <= 2.1V from a 500kohm Thevenin source, above abs_max at VDD = 0V, so E5 takes its injection branch (7.3): <= 4.2uA is injected, inside the u2 facet's i_inj_max, and the back-powered v3v3 clamp current is inside leak_allowed above
    // assumed layout bound, not a measured population: a uniform draw over 15..40 pF, source named for the yield claim below
    parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }   // trace only: a facet gives a pin capacitance as a maximum (about 10pF each, from the u2 and u3 facets), never a guaranteed minimum, so the bus total is 15pF..=60pF; in v0 the `source` is an authored assumption (`pcb_intent` and its `length_group` rows are v0.5, 7.14, and no layout is checked against them), so `i2c_rise` rests on it
    parasitic scl1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }   // E10 checks the rise time of every net of the bus, scl1 included (7.5)
    unused { u3.res_1, u3.res_2, u3.int, u3.xin32, u3.xout32 }: nc;   // INT unused (the driver polls); no 32 kHz crystal fitted
    unused u2: analog;
    boot u2 { mode: register(nSWBOOT0, nBOOT0, reset: 0b01) -> .flash, debug: swd, reset: u2.nrst }   // PB8 carries i2c1.scl and is also the BOOT0 pad, so boot source is the option byte, never the BOOT0 pad; option bits and pad sharing are rows of the stm32g474ceu6 facet, sourced from ST RM0440 and the device pinout

    power_mode run { u2: run(sysclk: 170MHz), u3: normal }   // the board names no crystal or oscillator: sysclk derives from the u2 facet's internal-oscillator row; a clock-source facet section is v0.5 (decision Q726)
    power_mode sleep { u2: stop1, u3: suspend }

    require exclusive_imu: never_both(u3.normal, u2.stop1) proved_by quartzite:sensor_fw;
    require budget: v3v3.i_load <= u1.out.i_max over power_mode;
    require i2c_rise: sda1.rise_time.wc <= 300ns over power_mode;
    require run_draw: j1.i_draw <= 110mA over power_mode.run;  // cell-side: 103.1mA is the derived run maximum at V_rail 3.366V (7.11)
    require i2c_rise_yield: yield(sda1.rise_time <= 300ns) >= 99.9% over power_mode at rss(3sigma);
    require hot_plug: u2.pins.v.wc within u2.abs_max over mating;            // `staged` is enumerated only for families that declare make-first pins; JST PH has none
    // u1.ps is tied to gnd, so power-save is enabled in every mode and the regulator enters PFM (pulse-frequency modulation, a burst mode) at light load whatever firmware is doing;
    // the run ripple claim is v0.5 (below)
    // not checked for this regulator in v0 (7.21): inductor value and saturation current (v1; interim: a hand `require` over facet fields), hot-loop area (v0.5),
    // switching losses (v1 loss producer), passive power rating (v0.5, E7), bulk-capacitor ripple current (v0.5)


    testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom, pitch: 2.54mm }
    testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom, pitch: 2.54mm }
    testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom, pitch: 2.54mm }
    testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 100MHz }
    testpoint tp_scl: Probe { net: scl1, class: .pad, side: .top, bandwidth: 100MHz }
    testpoint tp_nrst: Probe { net: imu_nrst, class: .pad, side: .top }
    testpoint inj_sda: Probe { net: sda1, class: .pad, side: .top, inject: [stuck_low] }   // an injector: a clip holds sda1 low on command (chapter 11, 11.6; E20)

    carry board_netlist: BoardNetlist role value = board.elaborate();
    carry pin_map: PinMap role value = board.pins(mcu: u2);
    carry test_access: TestAccess role value = board.test_access();
    carry power_modes: PowerModes role value = board.power_modes();
    require part_temp u1: <= 85degC ref .pad source "u1 pad limit, authored";   // CU-B4: row cuprite:sensor_board.part_temp.u1, bounds.heat over run and sleep, bounds.ambient -20degC..=60degC, proved_by fluorite

    mech {                                                // CU-M1: exported as cuprite:sensor_board@b.board_mech; hematite's sensor_mount reads it as pcb
        outline: rect(40mm, 30mm) in frame.board source "layout rev b (authored)",
        mount_face: .bottom,
        thickness: 1.6mm +/- 0.16mm ~ norm(3sigma) source "fab class 2, IPC-6012",
        alpha_z: 50[ppm/K]..=70[ppm/K] source "FR4 ds", alpha_xy: 14[ppm/K]..=17[ppm/K] source "FR4 ds",
        bow_twist: 0mm..=0.38mm source "IPC-6012 0.75% of the 50mm diagonal",
        mounting_holes: { mh1: { pos: [4mm, 4mm], d: 3.2mm +/- 0.1mm source "drill table rev b", plated: true } },
        thermal_pads: { u1: { area: 400[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array under u1, calc rev b", pose: [12mm, 15mm] } },
        height_max: { mount_face: 6.5mm source "jst_ph receptacle facet height plus 0.5mm seating", far_face: 0.1mm source "tc2030 and testpoint pads only on far face" },
        mass: 6g..=8g source "BOM roll-up rev b",
    }

}

test contention_trips expects driver_contention {
    board t rev a {
        part a: generic.gpio_out;                         // the std fixture generic: one push-pull output pin `o` (decision Q250)
        part b: generic.gpio_out;
        net n: push_pull { a.o, b.o }                     // two push-pull outputs on one net, no arbitrated_by
    }
}
```

What v0.5 adds, inside the same `board` block (with `use hematite:sensor_mount.mech_intent as mech_env;` at the top of the file: hematite's intent, read as `Obligation@1` rows this board proves, outline against keep-ins and heights against `height_zones` from `mech.height_max`, with no `require` line; decision Q208):

```cuprite
    // v0.5. The run ripple claim is simulated by the SPICE pack's `trace` (7.13; a transient result is `simulated` or `model_derived`, never `proved`, chapter 11, 11.7) with the facet's PS-low model,
    // burst ripple included, over the run rail band, not down to 0mA; a sleep ripple claim would be a separate `require` over `power_mode.sleep` (decision Q657)
    carry ripple_trace: Trace role value = derived sim.transient(stimulus: load_step(u2.vdd, 31mA..=78mA, slew: 100[mA/us]));
    require ripple: v3v3.ripple(band: 10Hz..=10MHz) <= 20mV over power_mode.run
        evidence ripple_trace;
    pcb_intent {
        clearance_standard: tables.ipc2221b.b2;           // `tables`: a user-supplied workspace package; IPC numbers never ship in std (decision Q6)
        length_group i2c1 { nets: [sda1, scl1], max: 100mm }
    }                                                     // net_class power, return_path: derived rows
```

A refusal fixture passes when the slug it names is among the refusals its body raises; the other refusals of the body (here the missing `boundary`, `derating`, `layout` and `power_mode` lines) are listed in the test report and do not fail it (decision Q250).

The `mech { }` block authors the board's `BoardMech@1` ([7.3, Mechanical block](7_3_board_model.md#mechanical-block-mech)); hematite's `sensor_mount` assembly reads it as `pcb` and uses `pcb.thickness`, `pcb.mount_face`, `pcb.far_face` and the datum `pcb.u1.thermal_pad` ([hematite](../hematite/README.md)). The `part_temp u1` row is v0: it goes to fluorite as an `Obligation@1` row whose `bounds.ambient` is rev b's `-20degC..=60degC`. The water loop that cools the tour's board (fluorite's `chiller_loop` system, [fluorite](../fluorite/README.md)) has a `boundary.temp_amb` that a water medium cannot extend to `-20degC`, so its proof does not cover rev b (fluorite's `F51103 ambient_uncovered`), and with no other fluorite system proving the row the join reports `C53905 thermal_intent_unproved` and refuses release. The exits are an air-side fluorite system whose `boundary.temp_amb` covers `-20degC..=60degC`, or a revision whose `ambient` lies inside the loop's `temp_amb`. The tour's `sensor_board rev c` ([lithos 14.5.8](../lithos/14_implementation_plan/14_5_first_vertical_slice.md)) is such a board, written for the tour workspace (a battery test board whose electronic load `chiller_loop` cools), not an edit of rev b (decision N14-L24).

What the compile does with this file:

| Edit | Result |
|---|---|
| delete `parasitic sda1` | v0: `i2c_rise` and `i2c_rise_yield` read `unproved: missing_fact <sda1.c>` and E10 reads the same for the sda1 rise time; from v0.5 E9 reports it as `C50901 missing_parasitic: unproved: missing_fact <sda1.c>; the i2c1 rise-time check needs sda1 capacitance; declare parasitic sda1 { c: lo..=hi } or derive from pcb_extract` |
| delete `parasitic scl1` | E10 checks every net of the bus whether or not a `require` names it (7.5), so the scl1 rise time reads `unproved: missing_fact <scl1.c>` (from v0.5 `C50901 missing_parasitic`), although no `require` names `scl1` |
| delete `tp_3v3` | E15 still passes: `j2.vref`, a position of the declared connector `j2`, counts as a `.pad` probe (decision N14-C71); with `j2.vref` also moved off `v3v3`, `C51501 rail_unprobed: rail v3v3 has no testpoint` |
| delete `r_rst` and its pin references | E2 `C50201 undriven_input` refuted in `firmware_absent`: `imu_nrst` floats while `u3` requires a defined level; witness `u2.pb7` in both `firmware_absent` rows (reset state and bootloader; high-Z in each, 7.3) |
| swap `u1` for a 50 mA regulator | E6 `C50601 current_rating` refuted in `power_mode run`, summed loads as witness |
| delete `r_addr` and its pin references | `C50101 unconnected_pin: net imu_addr has the single member u3.com3` (E1), and E10 reports `unproved: missing_fact u3.com3` because the pin is held by no rail, ground or strap net |
| add `net boot0: strap { u2.boot0, .. }` and write `boot u2 { mode: strap(boot0) -> .flash, .. }` (the board has no boot0 strap as written; `scl1` is on `u2.pb8`) | `C52202 pin_function_taken: pad pb8 is also the boot0 pad (one pad, two roles in the stm32g474ceu6 pin table)` (the `register(..)` boot above avoids this) |
| delete `c_out` and its pin references | `C53116 regulator_out_of_range` (note `c_out`): the [7.10](7_10_inline_versus_producer.md) envelope of `u1` is refuted with a witness, not unproved: rail capacitance is `c_d2 + c_d3` = 160nF..=220nF, below the facet's `c_out` window (`22uF` class); witness `c_d2`, `c_d3` |
| write `r_sda: r: "2.2k"` | `C51401 tolerance_missing: r_sda.r has no unit or tolerance` (E14) |
| use `u3`'s `typ` current in a hand budget | `unproved: missing_fact <u3.i_q.max>`; `typ` never enters a proof |
| delete `net imu_addr` | `C53102 address_pin_open: u3 (I2c.target) address pins com3 sit on no strap net` |
| write `u2.pb9 as spi1.mosi` | `C52201 pin_function_missing: pb9 has no spi1.mosi row in the stm32g474ceu6 af table` |
| delete `pins { vin: 1, gnd: 2 }` and the facet has no `Power.dc.in` row | `unproved: missing_fact <j1.pins>`: roles vin, gnd have no family position |
| replace `u1` with `part s3v3: Supply { .. }` | every claim reading `v3v3` grades `sketch`; `lithos check --release` refuses with `R26308 sketch_at_release` |
| delete `proved_by quartzite:sensor_fw` from `exclusive_imu` | `never_both` reads firmware modes cuprite cannot evaluate, so the row has no prover; `lithos check --release` refuses: `exclusive_imu` is open (`R26301 export_unproved`) |
| fluorite's proof of `cuprite:sensor_board.part_temp.u1` (rev c, under `chiller_loop`) finds the `u1` pad at 97degC in `run` | `C53904 thermal_intent_refuted` (emitter fluorite), witness state `run` and its box; the cuprite-side fix-its (on the fluorite side, a better net, fluorite 3.4): raise `part_temp u1` to cover 97degC (the losses, E7 from v0.5 and `bounds.heat` re-derive; the row republishes with a new `expr_hash`, staling the proof, CANON K32), lower `u1`'s loss in `run` by mapping it to a lower facet power state (re-derived into `bounds.heat`), or pick a part whose rating covers the raised `part_temp`; fluorite's proof then re-runs against the republished row |
| delete the `mech { }` block | the board exports no `board_mech`, and hematite's `use cuprite:sensor_board@b.board_mech as pcb` is `R26003 subject_unresolved` |
| write `thickness: 1.6mm +/- 0.16mm` with no `source` in the `mech { }` block | refused by the regolith provenance rule (every band carries `source`); a malformed block is `R10201 syntax_unexpected` |
| change `rev b` to `rev c` | nothing goes stale: each reader (quartzite bindings, galena `pin_map` and constraints, hematite `board_mech`, fluorite `part_temp`, the simulator model) names `@b` in its `use` line and keeps reading rev b until it names `@c`; `lithos impact` (v0.5) prints a report-only row naming each `use` still bound to an older revision (decision Q195); an edit inside rev b stales the producer carries computed from it, refused in one batched `R26005 carry_stale` (lithos 1.3) |

The system that carries this board mates `j1` with a battery lead harness written as in [7.2](7_2_system_scope.md); `over mating` then includes the lead `absent` and `mated` (and `staged` only where the family facet declares make-first pins), and `hot_plug` is checked in each. A system that mates `j3` with a cable supplies the far-end port bands E5 and E8 read for `uart_rx` in the `mated` case; with no such system the board's own check covers the `absent` case, where `r_rx` sets the level, and the `mated` case of `j3` is no case point of the rows on its nets (`j3` holds no `port`; 7.4, 7.5 E2): the board proves and refuses nothing about the cable, and every `lithos check` of it prints the note `unmated: j3 (uart_rx): far-end levels not checked`, and the like note for `j2` (the SWD cable's levels are the programmer's fact); in a system that mates `j3`, a far-end port that states no band reads `unproved: missing_fact <j3.2.v_oc>` for E5 and E8 on `uart_rx` only (decision Q559).

The board declares no `stackup`, so the impedance and copper rows of [7.14](7_14_pcb_intent_layout.md) (v0.5) read `unproved: missing_fact <board.stackup>` on it. A record-level `source` after the closing brace covers every field of a `stackup`; a field may carry its own `source`, which overrides it (decision Q791). A four-layer board adds:

```cuprite
stackup { layers: [sig, gnd, pwr, sig], copper: [1oz, 0.5oz, 0.5oz, 1oz], dielectric: [fr4 at 0.2mm, fr4 at 1.065mm, fr4 at 0.2mm],
          dk: [4.2 +/- 0.2, 4.4 +/- 0.2, 4.2 +/- 0.2], tg: 150degC, finish: .enig } source "fab stackup sheet <id>"
```

one dielectric entry and one `dk` band per gap, top to bottom (prepreg, core, prepreg). A two-layer board writes two copper entries and one gap:

```cuprite
stackup { layers: [sig, sig], copper: [1oz, 1oz], dielectric: [fr4 at 1.5mm], dk: [4.4 +/- 0.2], tg: 150degC, finish: .enig } source "fab stackup sheet <id>"
```

Layer names are labels: in v0 and v0.5 they bind no ref or rail; binding a layer to a ref or rail, and the regions of a split plane, is v1 (decision Q728).

## BLDC three-phase inverter

`esc_a rev r1` drives one BLDC motor from a 24V bus through a three-phase bridge (`bridge_a`, six FETs behind the SPI gate driver `drv`) and dissipates regeneration in a brake chopper (`brake_a`, one half-bridge behind its own gate driver `drv_b`). Its PWM is an MCU timer, so quartzite is the K6a commit owner of both bridges (CANON K6a, K37) and proves every row the board routes to firmware. The listing is an excerpt, not a complete board: it gives every declaration the drive rules read and the nets of the power stage. It omits the gate driver's charge-pump, regulator and decoupling parts, the MCU supply pins, decoupling and debug connector, and the logic rail, so typed as printed it refuses with `C50101 unconnected_pin` on each unlisted pin of `mcu` and `drv` and on `j_enc.3`, `C50402 supply_pin_unfed` on their supply pins and `C51501 rail_unprobed` on the logic rail it lacks; no other refusal is expected from the printed text. The complete board is the conformance fixture `conformance/cuprite/_fixtures/esc_a/` (this listing with the omitted parts, nets and members added in place as board entries, with the fixture facets of [7.3b](7_3b_facet_files.md#what-ships)); its acceptance test is the Expected-results table below, and the vertical slice builds from it ([chapter 14, 14.5](../lithos/14_implementation_plan/README.md)). Pin names are the facets'. In v0 every net is written as a member set, as here; the v0.5 `series`, `bus` and indexed forms of [7.21](7_21_v0_cut_and_tiers.md) write the same nets in about a third of the lines. The drive rules are specified in [7.3](7_3_board_model.md) (drive power modes, gate-driver and CSA facts, bridges and the dead-time row, board obligation rows, `part_temp`, `mech { }`), [7.4](7_4_case_space.md) (`supply_event`), [7.5](7_5_erc_obligations.md) (sense chains, H1, H9, H14, E26) and [7.13](7_13_spice_as_producer.md) (the plant).

```cuprite
use lib.st.stm32g474ceu6 as stm32g474;
use lib.ti.drv8323rs;                    // SPI variant: the identity resolves one variant (not drv8323rh, not drv8353); its facet gives `enable_in` and each `pwm_hi_in` and `pwm_lo_in` pin an internal pull-down, which the 7.3 safe-load rule reads
use lib.example.fet_40v_2m5;           // 40 V, 2.5 mohm FET facet; no switching bands, so the gate-charge bound of 7.3 applies (CU-F4)
use lib.example.gate_driver_hb_60v;   // half-bridge gate driver facet: fixed dead time, one drive strength (CU-F3); its facet gives `in_h` and `in_l` an internal pull-down
use lib.example.shunt_1m_2512 as shunt_1m;            // four-terminal (force p1, p2; Kelvin sense s1 of p1, s2 of p2: pin roles force[0..1], kelvin[0..1]), 1 mohm +/- 1%: at G = 20 the chain reads +-70 A, above the 30 A phase limit plus ripple; 0.9 W at 30 A
use lib.example.cap_470u_35v;         // bus bank, 470 uF -20%..+20%, 35 V, ESR band
use lib.example.bldc_24v;                 // motor facet section: l_phase 30uH, r_phase 90mohm, ke, omega_max (7.3)
use lib.example.vin_hdr;                   // 24 V input header facet
use lib.example.enc_hdr;                   // 4-position motor encoder header facet: 1 A, 2 B, 3 5V, 4 GND

board esc_a rev r1 {
    boundary { temp_amb: -20degC..=50degC source "product spec 4.2" }   // bounds.ambient of every part_temp row (CU-B4); not a carry (CANON K61)
    derating: std.policy.derating;
    layout: kicad_pcb("layout/esc_a.kicad_pcb", origin: [100mm, 100mm]);

    part mcu: stm32g474;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: shunt_1m;
    part motor_a: bldc_24v;
    part c_bus: cap_470u_35v;
    part q_rev: lib.example.reverse_block_40v;            // ideal-diode reverse block on the input: the `reverse` supply event passes
    part r_vt: generic.resistor { r: 100kohm +/- 0.1% ~ norm(3sigma), size: 0603 }   // bus divider top
    part r_vb: generic.resistor { r: 10kohm +/- 0.1% ~ norm(3sigma), size: 0603 }    // bus divider bottom: 30 V reads 2.73 V
    part drv_b: gate_driver_hb_60v;                       // chopper gate driver
    part r_brake: lib.example.res_2r2_50w;                 // brake resistor, 2.2 ohm +/- 5%: sinks 13.0 A at the lowest true trip voltage 30.06 V (31.2 V trip), above i_regen 10 A
    part q_br[2]: fet_40v_2m5;                            // the chopper's FETs: q_br[0] high (bypass, across r_brake), q_br[1] low (the sink)
    inst brake_a = std.chopper(r: r_brake, high: q_br[0], low: q_br[1], driver: drv_b);   // bridge brake_a (one half-bridge): row cuprite:esc_a.brake_a.dead_time
    inst bridge_a = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]], recovery: .spi_clear)
        source "drv8323rs facet: a latched fault clears by the CLR_FLT register write";   // row cuprite:esc_a.bridge_a.dead_time; the recovery of every latched fault class (C53717)
    connector j_vin: vin_hdr { side: .bottom }
    connector j_enc: enc_hdr { side: .bottom }               // quadrature encoder of motor_a, read by quartzite G.1 `board.tim3.count(per_rev: ..)`
    part r_id[2]: generic.resistor { r: 10kohm +/- 1% ~ norm(3sigma), size: 0402 }   // revision straps: r1 reads low, low
    part mh1: lib.generic.mounting_hole_m3;               // the four mech { } holes are parts (H1 .. H4 in KiCad, 7.20)
    part mh2: lib.generic.mounting_hole_m3;
    part mh3: lib.generic.mounting_hole_m3;
    part mh4: lib.generic.mounting_hole_m3;
    part r_boot: lib.example.r_10k_0402_1pct;            // holds BOOT0 (PB8) low through `net boot0`
    // power stage nets (member sets, v0). The chopper's FETs are netted by their own pins.
    rail vin_raw from vin.vin { q_rev.in }
    rail vbus from q_rev.out { c_bus.p1, drv.vm, drv.vdrain, q[0].d, q[2].d, q[4].d, r_vt.p1, r_brake.p1, q_br[0].d, drv_b.vcc }
    ref gnd: ground { vin.gnd, q_rev.gnd, c_bus.p2, rs[0].p2, rs[1].p2, rs[2].p2, drv.pgnd, drv.agnd, r_vb.p2, q_br[1].s, drv_b.gnd, mcu.vss, j_enc.4, r_id[0].p2, r_id[1].p2, r_boot.p2 }
    net ph_a: analog { q[0].s, q[1].d, drv.sha, motor_a.a }
    net ph_b: analog { q[2].s, q[3].d, drv.shb, motor_a.b }
    net ph_c: analog { q[4].s, q[5].d, drv.shc, motor_a.c }
    net ls_a: analog { q[1].s, rs[0].p1 }
    net ls_b: analog { q[3].s, rs[1].p1 }
    net ls_c: analog { q[5].s, rs[2].p1 }
    net sp_a: analog { rs[0].s1, drv.spa }                // Kelvin sense pairs (7.5): each CSA pin sees only a shunt sense terminal
    net sn_a: analog { rs[0].s2, drv.sna }
    net sp_b: analog { rs[1].s1, drv.spb }
    net sn_b: analog { rs[1].s2, drv.snb }
    net sp_c: analog { rs[2].s1, drv.spc }
    net sn_c: analog { rs[2].s2, drv.snc }
    net g_ah: push_pull { drv.gha, q[0].g }
    net g_al: push_pull { drv.gla, q[1].g }
    net g_bh: push_pull { drv.ghb, q[2].g }
    net g_bl: push_pull { drv.glb, q[3].g }
    net g_ch: push_pull { drv.ghc, q[4].g }
    net g_cl: push_pull { drv.glc, q[5].g }
    net pwm_ah: push_pull { mcu.pa8 as tim1.ch1, drv.inha }
    net pwm_al: push_pull { mcu.pb13 as tim1.ch1n, drv.inla }
    net pwm_bh: push_pull { mcu.pa9 as tim1.ch2, drv.inhb }
    net pwm_bl: push_pull { mcu.pb14 as tim1.ch2n, drv.inlb }
    net pwm_ch: push_pull { mcu.pa10 as tim1.ch3, drv.inhc }
    net pwm_cl: push_pull { mcu.pb15 as tim1.ch3n, drv.inlc }
    net so_a: analog { drv.soa, mcu.pa0 as adc1.in1 }
    net so_b: analog { drv.sob, mcu.pa1 as adc1.in2 }
    net vbus_div: analog { r_vt.p2, r_vb.p1, mcu.pa6 as adc2.in3 }
    net brake_mid: analog { q_br[0].s, q_br[1].d, r_brake.p2 }
    net g_brh: push_pull { drv_b.out_h, q_br[0].g }
    net g_brl: push_pull { drv_b.out_l, q_br[1].g }
    net pwm_brl: push_pull { mcu.pa11 as tim1.ch4, drv_b.in_l }      // tim1.ch4, the brake channel's main output, drives the low (sinking) switch: duty is its on-fraction (7.3 chopper row, decision N14-C28)
    net pwm_brh: push_pull { mcu.pc5 as tim1.ch4n, drv_b.in_h }      // the complement drives the high (bypass) switch across r_brake
    net enc_a: push_pull { j_enc.1, mcu.pb4 as tim3.ch1 }     // tim3 in encoder mode: quartzite's `enc` (I-8)
    net enc_b: push_pull { j_enc.2, mcu.pb5 as tim3.ch2 }
    net id0: strap { mcu.pc13, r_id[0].p1 }
    net id1: strap { mcu.pc14, r_id[1].p1 }
    net boot0: strap { mcu.pb8, r_boot.p1 }                // so `firmware_absent` is the facet reset row only (7.3): the system
    boot mcu { mode: strap(boot0) -> .flash, debug: swd, reset: mcu.nrst }   // bootloader row would drive PA9 and PA10, `pwm_bh` and `pwm_ch`
    identity: strap(mcu.pc13, mcu.pc14, levels: [low, low]);   // exported in board_netlist; quartzite `startup.identity: check` (7.3 Board identity)
    testpoint tp_vbus: Probe { net: vbus, class: .pad, side: .top }
    testpoint tp_vin: Probe { net: vin_raw, class: .pad, side: .top }
    testpoint tp_gnd: Probe { net: gnd, class: .pad, side: .top }
    testpoint tp_id0: Probe { net: id0, class: .pad, side: .top }
    testpoint tp_id1: Probe { net: id1, class: .pad, side: .top }
    // not in this excerpt (added in place in the fixture): drv enable, nFAULT and SPI nets, drv charge pump, regulator and
    // reference pins, the logic rail and its decoupling (with `j_enc.3`, the encoder's 5V), the remaining mcu pins (`unused mcu: analog;`) and SWD

    port vin: Power.dc.in on j_vin {
        v_oc: 18Vdc..=30Vdc source "product spec 4.1", i: 0A..=35A source "product spec 4.1",
        z_src: 20mohm..=200mohm source "supply and lead, product spec 4.1",
        surge: { level: 33Vdc, duration: 1ms, z_src: 100mohm } source "hot plug onto a charged supply, bench capture r1",
        esd: none(because: "internal header; the enclosure carries the ESD posture"),
        pins { vin: 1, gnd: 2 },
        supply_event from std.tables.dc24@snoaa13 [reverse, crank],      // a bench or battery supply: no alternator, so no load dump (edit table below)
    }

    power_mode drive(f_pwm: 20kHz, align: .center, modulation: .svm) brake coast fault_safe { mcu: run(sysclk: 170MHz), drv: active }
    // four modes, one map (7.3a): mcu and drv have several power states and hold these in every drive mode; `active` and `sleep` are the drv8323rs fixture states.
    // coast: gates low, driver enabled: no duty write reaches it on .pwm6x (quartzite s05 rule 6)
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; plant drive_a; }
    sense_chain i_b: Current { stage shunt = rs[1]; stage amp = drv.csa(ch: b, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(2); in_modes [drive, brake]; plant drive_a; }
    sense_chain v_bus: Voltage { stage div = divider(top: r_vt, bottom: r_vb); stage adc = mcu.adc2.ch(3); in_modes [drive, brake, coast]; plant drive_a; }

    require duty_max i_a: <= board.i_a.duty_max_allowed proved_by quartzite:esc.current at assumed;
    require duty_max i_b: <= board.i_b.duty_max_allowed proved_by quartzite:esc.current at assumed;
    require hard_fault: off(bridge_a, brake_a) within 8ms source "q[0..5] SOA with one phase stuck on at 24V" proved_by quartzite:esc.current;   // CU-B2 row 1; gates are MCU pins, so no heartbeat row (CANON K37)
    require phase_limit: i_phase(bridge_a) <= 30A source "FET and shunt sizing r1" proved_by quartzite:esc.current at assumed;   // CU-B6: ties the firmware current limit to E6, H2, H3, H11 and the FET loss box
    require progress vbus_clamp: on v_bus within 125us when v_bus > 31.2V proved_by quartzite:esc.regen at assumed;   // H14 row, id cuprite:esc_a.progress.vbus_clamp (CANON K4)
    require drive_limit motor_a.port: 0W..=160W at assumed source "motor_a rated shaft power";   // CU-B3: cuprite:esc_a.drive_limit.motor_a.port, proved by fluorite 8.1 (`chiller_loop.p1` binds this port and its `power:` row reads 150 W at `full`) (CANON K61)
    require dead_time: margin >= 20ns at assumed source "gate-loop ringing allowance";             // CU-B5: the K6b rows are derived; this line sets their `margin` (CANON K6b, K8)
    require part_temp q: <= 100degC ref .pad at assumed source "FET tab limit, authored";     // CU-B4: rows cuprite:esc_a.part_temp.q[0] .. q[5]
    require part_temp drv: <= 105degC ref .pad at assumed source "driver pad limit, authored";
    require part_temp mcu: <= 85degC ref .pad at assumed source "MCU rating, authored";

    mech {                                                // CU-M1: exported as cuprite:esc_a@r1.board_mech; hematite's esc_box reads it
        outline: rect(80mm, 50mm) in frame.board source "layout r1 (authored)",
        mount_face: .bottom,
        thickness: 1.6mm +/- 0.16mm ~ norm(3sigma) source "fab class 2, IPC-6012",
        alpha_z: 50[ppm/K]..=70[ppm/K] source "FR4 ds", alpha_xy: 14[ppm/K]..=17[ppm/K] source "FR4 ds",
        bow_twist: 0mm..=0.71mm source "IPC-6012 0.75% of the 94.3mm diagonal",
        mounting_holes: { mh1: { pos: [5mm, 5mm] +/- 0.1mm source "drill registration, fab class 2", d: 3.2mm +/- 0.1mm, plated: false }, mh2: { pos: [75mm, 5mm] +/- 0.1mm source "drill registration, fab class 2", d: 3.2mm +/- 0.1mm, plated: false },
                          mh3: { pos: [5mm, 45mm] +/- 0.1mm source "drill registration, fab class 2", d: 3.2mm +/- 0.1mm, plated: false }, mh4: { pos: [75mm, 45mm] +/- 0.1mm source "drill registration, fab class 2", d: 3.2mm +/- 0.1mm, plated: false } }
                          source "drill table r1",
        connectors: { j_vin: { pose: [80mm, 25mm, 0mm] facing +x, access_box: box(12mm, 10mm, 8mm) } },
        thermal_pads: { q[0]: { area: 30[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array 16 x 0.3mm calc r2", pose: [20mm, 15mm] },
                        q[1]: { area: 30[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array 16 x 0.3mm calc r2", pose: [30mm, 15mm] },
                        q[2]: { area: 30[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array 16 x 0.3mm calc r2", pose: [40mm, 15mm] },
                        q[3]: { area: 30[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array 16 x 0.3mm calc r2", pose: [20mm, 35mm] },
                        q[4]: { area: 30[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array 16 x 0.3mm calc r2", pose: [30mm, 35mm] },
                        q[5]: { area: 30[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array 16 x 0.3mm calc r2", pose: [40mm, 35mm] } },
        height_max: { mount_face: 12.5mm source "c_bus ds (12.0mm) + seating 0.5mm", far_face: 0mm source "test pads only on far face (no height)" },
        mass: 42g..=48g source "BOM roll-up r1",
    }

    plant drive_a: Plant<s> side plant {
        interface O = [i_abc, v_abc, i_dq, v_bus, omega_m, theta_m, fault: class fault];
        input u: duty_abc from quartzite:esc.current.pwm;        // a port binding, not a carry (CANON K4)
        input b: chopper_gate from quartzite:esc.current.brake;  // brake_a's gate pair; a port binding, not a carry
        input e: supply_event at board.vin;
        compose rotor = hematite:arm.rotor.dynamics#fit=2;
        compose load = fluorite:chiller_loop.p1.dynamics#fit=0;   // the chiller pump the motor drives (fluorite 8.1)
        electrical {
            winding = motor_a.motor;
            bridge = bridge_a(averaged);
            driver = drv;
            bus = c_bus + vin.z_src;
            chopper = brake_a;
            sense = [i_a, i_b, v_bus];
            encoder = j_enc;
        }
        unmodelled drive_a_eps {
            dead_time_distortion: add_out on v_abc = band(expr(t_dead_eff.hi * v_bus.hi * f_pwm * 2)) source("cuprite H9 t_dead_eff") retire: bench(dyno_article),
            switching_ripple:     add_out on i_abc = band(h2_ripple) source("cuprite H2") retire: proof,
            r_winding_temp:       param on motor_a.r_phase = band(+-30%) source("copper tempco over temp_amb, authored") retire: identify(thermal_run),
            supply_sink:          param on v_bus = band(vin.supply_event.z_src) source("vin.supply_event") retire: bench(dyno_article),
        }
        valid: { omega_m: 0[rad/s]..=600[rad/s], v_bus: 9V..=35V, temp_amb: board.boundary.temp_amb }
    }
}
```

The phase nets reach `motor_a` through the fixture's `connector j_mot`, a member of each phase net; an `.off_board` part on a net with no on-board connector member is listed by the layout comparison as `off-board net <net>`.

The `mounting_holes` record carries one record-level `source` covering its four `d` bands (the record-level rule stated for `stackup` above).

### Expected check results for `esc_a`

Numbers are derived from the facet values stated in the listing comments and the assumptions named in each row; each row grades by [7.3b](7_3b_facet_files.md#what-a-facet-row-is-worth): a row read from `datasheet(page: ..)` sources of a reviewed, hashed fixture facet is `sourced`, and the `fet_40v_2m5` `dissipation` row (a loss sheet with a string source) is `authored`, so the FET CU-B4 rows print `proved grade=assumed [authored]`, as fluorite 8.2 does; facet values not shown (the CSA slew, the motor's `i_regen` at `omega_max`) are illustrative.

| Check | Result |
|---|---|
| `C53704 part_name_ambiguous` | passes: `drv8323rs` resolves one variant; the `idrive` and `vds_ocp` tables are keyed by identity |
| E26 `C52601 bridge_netlist_mismatch` | passes: each `q[i]` gate sits on the matching `drv` gate output (channel `i` pairs high and low), every `drv` gate output drives a gate of `bridge_a`, and `brake_a`'s FETs sit on `drv_b` |
| dead-time FET terms (decision N14-C8) | `fet_40v_2m5` has `qg` and no switching bands, so each FET term uses the gate-charge bound of 7.3: `t_d_off_max = qg.hi / idrive_n.lo` over the `idrive_n` values `regset.drv` (written by `esc.current`) declares reachable, reset value included, with `r_gate` zero (the gates sit on the `drv` pins); `t_f_max = t_d_on_min = 0ns`. At an `idrive_n` of 2 A the term is 62 nC / 2 A = 31 ns; a register set that can reach 20 mA makes it 3.1 us, which `t_dead_ctl` must then cover. `C53726 switching_facts_missing` does not apply (it needs a FET with neither a band nor `qg`) |
| `C53813 bridge_off_time_missing`, `C53812 mixed_commit_owner_unsupported` | pass: row 1 is authored and unqualified; both bridges are driven by the MCU timer, so quartzite is the one K6a commit owner |
| dead-time rows (H9, CANON K6b) | two rows, `cuprite:esc_a.bridge_a.dead_time` and `cuprite:esc_a.brake_a.dead_time` (two bridges, so both ids are bridge-qualified), each with `margin` 20ns and `source` the `margin` line's, `named_carries: [board.drv.driver_config]` and `[board.drv_b.driver_config]`, `proved_by quartzite:esc.current` (copied from row 1); quartzite returns `Proof@1 dead_time` per row, a refutation is `C53703 dead_time_short`, no proof is `C53722 dead_time_unproved` at the join |
| H2 ripple (`C53705 csa_linear_range`) | ripple term `30V / (4 * 30uH * 20kHz) * 1mohm * 20` = 0.25 V (`v_oc.hi`; 12.5 A peak to peak), peak term `phase_limit.hi` 30 A x 1 mohm x 20 = 0.60 V, sum 0.85 V, inside the bidirectional range `vref/2 - 0.25V` = 1.4 V at G = 20: proved. With the 5 mohm shunt of an earlier draft the sum is 4.25 V and the row is refuted; the transient term is `unmodelled add_out` with `retire: bench(dyno_article)` |
| H3 range (`C53707 current_range_short`) | `i_max_incl_overshoot` = 30 A + 12.5 A / 2 = 36.3 A, inside `range.hi` = 1.4 V / (20 x 1 mohm) = 70 A: proved |
| Kelvin sense (7.5, decision N14-C22) | passes: `drv.spa`, `drv.sna` (facet `pin_roles` `csa_in_p[0]`, `csa_in_n[0]`; and the b pair; the c pair is wired the same way and read by no chain) sit on `sp_a`, `sn_a` with only the shunt sense terminals `rs[0].s1`, `rs[0].s2` (pin roles `kelvin[0]`, `kelvin[1]`); `s1` senses `p1`, the bridge-side force terminal on `ls_a`, and reaches `csa_in_p[0]`, so the polarity rule holds (with `s1` and `s2` swapped the chain is `unproved: missing_fact <i_a.kelvin>`, note `polarity`); with `drv.sna` back in `gnd`, `i_a` is `unproved: missing_fact <i_a.kelvin>` and H1, H2, H3 inherit it |
| E6 on `rs[i]` (`C50601 current_rating`) | 30 A through 1 mohm is 0.9 W, inside the shunt facet's rating at its `part_temp`-free default (the shunt carries no `part_temp` row, so its power derating is not checked in v0, [7.21](7_21_v0_cut_and_tiers.md)) |
| chopper sink (`C53728 chopper_sink_short`) | passes: `v_trip_lo` = 31.2 V - 2 x (1.5% x 31.2 V + 0.1 V) = 30.06 V, and 30.06 V / 2.31 ohm (`r.hi`, 2.2 ohm +5%) = 13.0 A, above `i_regen.hi` 10 A |
| chopper duty convention (7.3, decision N14-C28) | `board_netlist` exports `roles: { brake_a.brake_sink: g_brl, brake_a.brake_bypass: g_brh }`; `tim1.ch4`, the brake channel's main output, reaches `g_brl` through `drv_b` (`pwm_brl`, `in_l` to `out_l`), so the firmware's `out: board.g_brl` is the sinking switch: `duty(100%)` sinks 31.2 V / 2.31 ohm = 13.5 A or more and `duty(0%)` sinks nothing. With the two PWM nets exchanged, `duty(0%)` would hold the low switch on (276 W in the 50 W `r_brake` at 24 V) and `duty(100%)` would bypass the resistor (no sink, the bus passing 35 V about 143 us after 31.2 V); quartzite refuses that binding as `C53702 regen_latency` (note `sink_polarity`) |
| trip versus supply (`C53729 regen_trip_in_supply_band`, decision N14-C21) | passes: `v_trip_lo` 30.06 V lies above `vin.v_oc.hi` 30 V. With the trip at 31 V it is refuted: `v_trip_lo` = 29.87 V, inside the supply band: at a 30 V supply a reading can show `v.hi` up to 31.12 V, so the guard `v.hi > 31V` holds the chopper on at 30 V / 2.09 ohm (`r.lo`) = 14.4 A, 431 W into a 50 W resistor |
| chopper release (7.5 H14 guard rule, decision N14-C25) | `esc.regen` sets the chopper on `v.hi > 31.2V` and releases it on `v.lo < 30.5V`, above `vin.v_oc.hi` 30 V and below the trip, so a 30 V supply always releases it within one 20 us period (`duty(0%)` is chopper off: the main output is on the low switch); a clamp with no release would hold 24 V / 2.09 ohm = 11.5 A, 276 W in the 50 W `r_brake` at the nominal bus after the first event (`C53702 regen_latency`, note `no_release`) |
| H1 window (CANON K2; `C53701 current_sampled_early`) | at G = 20: `tau_g` = 600ns / ln(100) = 130ns; with `step_max` = 1.4 V (the bidirectional range `(vref/2 - 0.25V)` at vref 3.3 V), target one LSB of a 12-bit 3.3 V ADC (0.81 mV) and a CSA slew of 9 V/us, `t_valid_model` = 0.16us + 130ns x ln(1740) = 1.13 us; with `csa_settle` r = 1.0, `t_valid.wc` = 2.26 us; with `t_sample` 0.5 us, `t_dead_ctl` 0.1 us, the hold instant `board.t_after_valley` 0.5 us that G.1's valley-triggered claim exports (offset 0 plus `min_sample_time`, quartzite 5 item 8) and center alignment (`k_align` 2): `duty_max_allowed` = 1 - (max(1.13 + 0.5 - 0.5, 0.5) + 0.1)us x 2 x 20kHz = 0.951 (model) and 1 - (max(2.26 + 0.5 - 0.5, 0.5) + 0.1)us x 2 x 20kHz = 0.906 (`.wc`, before identify; an RTL sampler with `lead: 0s` exports `t_after_valley` 0 and reads 0.931 and 0.886, 7.5 worked numbers); the row grades `estimated` until `identify(csa_step)`; checked at each gain the register can reach |
| `C53725 settle_window_no_trigger` | passes: `i_a` and `i_b` sample on the `bridge_a` timer trigger and their primary plant `drive_a` has a `bridge` element; `v_bus` has no `duty_max` row and is sampled free-running |
| H14 regeneration (`C53702 regen_latency`) | assume `i_regen.hi` = 10 A (motor facet at `omega_max`), `C_bus.lo` = 376 uF (470 uF -20%), `v_bus` chain `gain_err.hi` 1.5% and `offset.hi` 0.1 V, `v_bus_limit` 35 V (`c_bus`, the lowest on the rail; the FETs are 40 V): with the row's `d_det` 125 us and `chopper_edge` 0.1 us, `v_bus.max` = 31.2V + 10A x 125.1us / 376uF = 34.53 V, inside 35 V (the guard `v.hi > 31.2V` acts by the time the true bus crosses 31.2 V, so the chain error is not added again; the bank's ESR rise, 10 A x `esr`, is outside this first-order bound): the cuprite side holds, and quartzite's `esc.regen` proves the `progress` claim (`Proof@1 regen_latency`). The bus-bound row (`C53730 regen_bus_overvoltage` when it fails) grades `estimated` (first-order formula, 7.5); it reads `abs_max`, so it is a hard-limit row (`hard_limit: true`), closed inline at worst case and admitted at `[policy] min_grade` (lithos 2.4.3); it stays `unproved: bound(cuprite:esc_a.progress.vbus_clamp)` until the `progress` row is proved (7.5). While regeneration lasts `r_brake` takes about 10 A x 31.2 V = 312 W (345 W at 34.53 V), which no v0 row checks against its 50 W rating (7.21) |
| `supply_event` `reverse` (`C53804 reverse_polarity`) | proved: `q_rev` blocks at -24 V, so no body diode on `vbus` conducts and `c_bus` sees no reverse bias; witness path `vin_raw` only |
| `supply_event` `crank` | `C53805 uvlo_window` evaluates `v_supply_min(crank) > uvlo.fall.hi` of `drv` for every functional mode, and the level after the pulse above `uvlo.rise.hi` (7.4, decision N14-C93), and `C53815 brownout_drive_not_off` checks that every bridge drive net is at its off level while `v <= uvlo.fall.lo`; the outcome follows the pack row and the `drv` facet |
| fidelity | a sim run with the averaged `drive_a#fit=0` derives `omits [dead_time_distortion, ..]` (CANON K34); a release requirement `at fidelity covers [dead_time_distortion]` refuses it with `T50405 fidelity_requirement_unmet` until the switched rung `drive_a_sw` (v0.5) or an article bench closes the term |
| ladder | `lithos check --ladder` lists the bench residuals (article scopes): `dead_time_distortion`, `chopper_edge`, noise, `supply_sink`; `hil_debt` is printed `about` |
| CU-B4 rows | `cuprite:esc_a.part_temp.q[0]` .. `q[5]`, `.drv`, `.mcu`, each with `bounds.heat` over `drive`, `brake`, `coast`, `fault_safe` (read from the `fet_40v_2m5` `dissipation` row whose box covers `phase_limit` 30 A, the 18 V to 30 V bus, 20 kHz, the 100 degC pad limit (`t_pad`) and `modulation: .svm`; conduction floor 0.5 x (30A)^2 x 2.4mohm = 1.08 W, below the row's 2.5 W, so the row is admitted. The row's upper end is the loss sheet's locked-rotor corner, checked here by hand, not by cuprite: with `motor_a.r` 90 mohm +30% (the `r_winding_temp` band) a locked rotor at 30 A needs 3.5 V on the stalled phase, so with center-aligned SVM its high-side FET conducts for at most 0.646 of each period at the 18 V bus edge: 0.646 x (30A)^2 x 3.6mohm = 2.09 W conduction plus 0.5 x 18V x 30A x 40ns x 20kHz = 0.22 W switching (t_r + t_f = 40 ns assumed), 2.31 W; at the 30 V edge 1.91 W + 0.36 W = 2.27 W; both inside 2.5 W, the per-FET heat fluorite 8.2 checks (the fan-less listing 8.2 refutes it: the tab reaches 116.5 degC on the enclosure's real areas, decision N14-F58; the shipped file 8.2b, with a fan, proves the rows at a tab of 97.4 degC). A 100 degC `rds_on` of 4.0 mohm would put that corner at 2.54 W, above the row, and no cuprite check would catch it (the loss is the facet author's, 7.21); illustrative: each FET 0W..=2.5W in `drive`, 0W..=2.5W in `brake` (regeneration at `phase_limit` dissipates what driving does; the floor applies in `brake`, a mode of `i_a`, `i_b` `in_modes`), 0W..=0.05W in `coast`, 0W in `fault_safe`), `bounds.ambient` -20degC..=50degC and `ref .pad`; fluorite's `esc_cooling` system checks them with `cool` rows and returns `thermal_intent` per row: `q[0]` .. `q[5]` refuted (tab 116.5 degC > 100 degC at `drive`, through the six `q<k>_to_sink` paths of `hematite:esc_sink`), `mcu` refuted (91.5 degC > 85 degC), `drv` proved (fluorite 8.2, decision N14-F58); the join prints `C53904 thermal_intent_refuted` on the seven refuted rows. Fluorite's edit table shows the enclosure proving every row at 1.5 W per FET |
| CU-B3 row | `cuprite:esc_a.drive_limit.motor_a.port` (limit 160 W) is proved by fluorite 8.1: `chiller_loop.p1` binds `shaft: cuprite:esc_a@r1.motor_a.port` and its `power: dl.motor_a.port at p1;` row reads 150 W at `full` (`Proof@1 thermal_intent`); with the limit lowered to 120 W it is `C53904 thermal_intent_refuted` (fluorite 8.1, edits), and with no pump binding the port it is `C53905 thermal_intent_unproved` at the join |
| `identity`, net roles | `board_netlist` exports `identity: strap(mcu.pc13, mcu.pc14, levels: [low, low])`; both strap nets decode at every corner (10 kohm to `gnd`, E25) and have testpoints (E16); the only derived roles are the chopper's `brake_a.brake_sink` and `brake_a.brake_bypass` (the `board_netlist` row above); there is no `fabric_done` net (no FPGA), so quartzite's 17.2a wait is not due; `tim3.ch1`, `tim3.ch2` are bound, which quartzite's `sensor enc: count board.tim3` reads |
| CU-M1 | `board_mech` is exported as `cuprite:esc_a@r1.board_mech`; hematite's `esc_box` assembly reads its outline, holes, connector, thermal pads and heights; no cuprite rule reads `mech_intent` in v0 |
| `C53717 fault_recovery_missing` | passes: the `recovery: .spi_clear` argument of `bridge_a` names the recovery of every latched fault class |
| CU-B6 `phase_limit` | proved by `quartzite:esc.current` through its claim `require i_bound: norm(i_dq) <= 30A .. evidence i_bound_sweep proves cuprite:esc_a.bridge_a.phase_limit;` (quartzite G.1); the claim closes on a test result, so the row grades `estimated` or lower and is admitted by its `at assumed`; with no result of the sweep in the tree it is `R26301 export_unproved` (`unproved: missing_evidence`), a report in plain `check` (lithos 4.6) |

| Edit to `esc_a` | Result |
|---|---|
| delete the `require hard_fault` line | `C53813 bridge_off_time_missing`: the board declares `bridge_a` and `brake_a`, and the derived `dead_time` rows have no `proved_by` |
| delete the `require phase_limit` line | `C53906 thermal_row_inputs_missing` on `part_temp q` (no box to read the loss row in); H2, H3, H11 and E6 on the bridge read `unproved: missing_fact <board.phase_limit>` |
| raise `phase_limit` to 45 A | `R25901 temperature_not_covered` on `q[0..5].dissipation` (`i_phase` 45 A escapes the 30 A box) until the facet gains a row sourced for 45 A; the firmware proof no longer matches the row (`R26309 proof_proposition_mismatch`) until `i_bound` follows |
| raise `part_temp q` to 115degC (the fix-it of a refuted thermal row) | `R25901 temperature_not_covered` on `q[0..5].dissipation`, note `temp` (115 degC escapes `t_pad` up to 100 degC) until the facet gains a hotter row; the loss is never re-used at a temperature it was not computed for |
| change `modulation: .svm` to `.six_step` | `R25901 temperature_not_covered`, note `modulation` (the row lists `svm` only); a row with no `modulation` list must clear the full-duty floor 30 A x 30 A x 2.4 mohm = 2.16 W |
| change the `v_bus` trip to 31 V (board row and firmware guard) | `C53729 regen_trip_in_supply_band` (`v_trip_lo` 29.87 V is inside `vin.v_oc`) |
| fit a 330 uF `c_bus` (330 uF -20%: `C_bus.lo` 264 uF) | `C53730 regen_bus_overvoltage`: `v_bus.max` = 31.2V + 10A x 125.1us / 264uF = 35.94 V exceeds the 35 V `abs_max` of `c_bus`; no waiver admits it |
| delete `q_rev` and join `vin.vin` to `vbus` | `C53804 reverse_polarity` refuted: at -24 V the body diodes of each FET pair conduct and `c_bus` is reverse-biased |
| add `load_dump_5b` to the `supply_event` list | E5 `C50501 pin_voltage` refuted at `c_bus` and the `q` drains at the pack row's level; a TVS brings the event under `C53803 clamp_sizing`, and the 35 V and 40 V parts must rise with it |
| delete `r_brake` and write `std.chopper(r: 3ohm, ..)` | `C53108 module_param_missing`: `r` is a `Part` parameter and names a placed part |
| move `q[3]` 5 mm in KiCad and leave `mech { }` unchanged | `C53604 mech_layout_mismatch` on `thermal_pads.q[3]` |
| swap two gate nets in KiCad only | `C53603 layout_netlist_mismatch` naming both nets and their pads |
| write `require hard_fault brake_a: ..`, or drop `brake_a` from `off(..)` | `C53812 mixed_commit_owner_unsupported`: a bridge-qualified CU-B2 row is v0.5, and in v0 row 1 names every bridge |
| rename sense chain `v_bus` to `progress` | `C53107 reserved_name` |
| change `drive(.., align: .center)` to `align: .edge` while quartzite's timer claim counts `.center` | the K2 rows are refuted as `C53701 current_sampled_early` with note `carrier_mismatch` (emitter quartzite) |
| write `part drv: lib.ti.drv8323` (a family, not a variant) | `C53704 part_name_ambiguous` |
| add `require duty_max v_bus: <= board.v_bus.duty_max_allowed proved_by quartzite:esc.current` | `C53725 settle_window_no_trigger`: the `v_bus` ADC is not triggered by the bridge timer |
| write `require part_temp drv: <= 105degC ref .junction ..` while the `drv8323rs` facet has no `thermal.theta_jp` | `C53906 thermal_row_inputs_missing`; the row is not published |
| delete the `recovery:` argument of `bridge_a` | `C53717 fault_recovery_missing` for every fault class the chosen configuration latches (the register reset values of the `drv8323rs` facet decide which) |
| a quartzite context released in a mode with `case pm.coast` reads `board.i_a` in `coast` | `C53709 sense_chain_mode_invalid` (emitter quartzite): `i_a`'s `in_modes` are `drive` and `brake` |
| delete `qg` from the `fet_40v_2m5` facet | `C53726 switching_facts_missing`, and no `dead_time` row is derived for `bridge_a` or `brake_a` |

### Variant `esc_f`

`esc_f` is the board galena's complete program builds ([galena 6.11](../galena/6_11_complete_program.md)): the same parts plus `part fpga: lattice.ecp5;`, `part sup: lib.example.clk_mon;` (a clock-loss supervisor whose `input` is the fabric clock net and whose open-drain `output` pulls the `drv` enable net low (net kind `open_drain`: its other driver is an `mcu` pin that quartzite drives open-drain as the block owning ENABLE (`C53720 driver_bringup_sequence`, 7.3), with a pull-up on the logic rail, a wired AND, so in `firmware_absent` the net is not at its off level and passes the safe-load derivation by the wired-AND exception of 7.3 CU-B2 (note `enable_pulled_active`: every `drv` input is proved at its off level there, the `fpga` pins being at their facet reset state; this rests on two facet facts: the `lattice.ecp5` fixture facet's pre-configuration pin state is high-Z with no pull, and the `drv8323rs` facet gives each `pwm_hi_in` and `pwm_lo_in` pin its internal pull-down; with an FPGA facet that records a pull-up before configuration the exception fails, and no pull part restores it (7.3)); galena's `interface` carry has no enable field, and galena 6.10 has no open-drain output), `t_detect` up to 2 us; with the driver's `t_en_off` it lies inside the 8 ms row-1 bound, so it discharges galena's `clock_present` premise, 7.3 CU-B2, decision N14-C23), `part adc0: ads7254;` (two channels; nets `adc_sck`, `adc_cs_n`, `adc_mosi`, `adc_miso` from `fpga` pins) and the encoder header `connector j_enc`. The SPI ADC sits on FPGA pins and is mastered by galena's `foc_current`; the `i_a` and `i_b` chains read `stage adc = adc0.ch(0);` and `stage adc = adc0.ch(1);` instead of `mcu.adc1`, so galena is their ADC owner and writes `board.i_a.t_sample` and `board.i_b.t_sample` (CANON K2). The `v_bus` chain keeps `mcu.adc2`, so quartzite stays its ADC owner and the H14 detector observes `v_bus`; no `duty_max` row names `v_bus`, so it has no K2 window row and is sampled free-running (CANON K2). The six PWM nets of `bridge_a` and the two of the chopper are on FPGA pins, the six bits of galena's `gates` field in one `fpga` IO bank and the two bits of `brake` in one bank (each a placement group, E11, `C51101 bank_rule` note `placement_group`, v0.5; in v0 a split group reaches galena as `G90108 gate_outputs_split_banks`, galena 6.10), so galena is the K6a commit owner of both bridges and both `dead_time` rows copy row 1's `proved_by` (CU-B5). The chopper's two gate inputs are bound so that `br_b.hi`, the duty output of galena's `std.half_bridge`, reaches the gate of `q_br[1]`, the chopper's `low` FET (role `brake_sink`, 7.3): `brake_duty` is the on-fraction of the sinking switch, its reset value 0 is chopper off, and the set value 0.99 sinks 0.99 x 13.0 A = 12.9 A at `v_trip_lo`, above `i_regen.hi` 10 A; in v0 this binding is stated, not checked (7.21). `mcu` reaches galena's `regs` over an SPI register link (galena 6.11, the workspace package `esc_f_bus.link`): nets `bus_sck`, `bus_cs_n`, `bus_mosi` from `mcu` SPI pins to `fpga` pins and `bus_miso` back; the interrupt net `irq` runs from an `fpga` pin to an `mcu` EXTI pin; the motor encoder header `j_enc` (A, B, 5V, GND) feeds nets `enc_a`, `enc_b` to `fpga` pins (on `esc_a` the same header feeds `tim3`). The FPGA's DONE pin (`fpga` facet pin role `config_done`) runs to an `mcu` pin as net `fpga_done` (open drain, pull-up on the logic rail), which `board_netlist` exports with the derived role `fabric_done`, the net quartzite waits on before it uses `regs` (quartzite 17.2a; [7.3](7_3_board_model.md#board-identity-and-net-roles)). `esc_f` writes `identity: strap([mcu.pc13, mcu.pc14], levels: [high, low]);` (`r_id[0]` to the logic rail), so an `esc_a` image refuses to start on it. Its quartzite program `esc_f` holds the `watchdog` line (`quartzite:esc_f.watchdog`), the H14 detector (`quartzite:esc_f.regen`, which writes the committed `brake_duty` field over the link) and the bus writer (`quartzite:esc_f.bus`, which writes `id_ref`, `iq_ref`, `kp`, `ki`, `theta_off` and `enable`; the program owns the `v_bus` chain's ADC and no timer). The `mcu` facet states `iwdg.start: software`, and net `hb` (with a pull-down) runs from an `mcu` pin to an `fpga` pin, the binding that makes row 2 due (CANON K37).

Its rows differ from `esc_a` in six lines (and `drive_a`'s two port bindings read `from galena:foc_current.gates` and `from galena:foc_current.brake`; bindings, not carries):

```cuprite
require duty_max i_a: <= board.i_a.duty_max_allowed proved_by galena:foc_current at assumed;
require duty_max i_b: <= board.i_b.duty_max_allowed proved_by galena:foc_current at assumed;
require hard_fault: off(bridge_a, brake_a) within 8ms source "q[0..5] SOA with one phase stuck on at 24V" proved_by galena:foc_current at estimated;   // galena's panic_path rests on wd.t_trip, a std invariant checked to a bounded depth in v0 (galena 6.9): the row grades estimated
require phase_limit: i_phase(bridge_a) <= 30A source "FET and shunt sizing r1" proved_by galena:foc_current;   // no v0 prover: galena returns unproved: missing_evidence (galena 6.10), so R26301 export_unproved is a report in plain check and an error under --release (7.21)
require heartbeat: beats(board.hb, interval: <= 2.1ms, hold_off: >= 20ms) source "CANON K37: two d_hb plus jitter; below startup 1.5s" proved_by quartzite:esc_f.watchdog;
require progress vbus_clamp: on v_bus within 125us when v_bus > 31.2V proved_by quartzite:esc_f.regen at assumed;
```

Its quartzite line is `watchdog board.iwdg every 250ms heartbeat board.hb every 1ms startup 1.5s window 50% { watch bus; watch regen; }` ([quartzite](../quartzite/README.md)). Deleting the `heartbeat` line of `esc_f` is `C53810 heartbeat_row_missing`; writing it on a net that is not an MCU-pin-to-heartbeat-port net is `C53811 heartbeat_net_unbound`; driving `brake_a` from the MCU timer while `bridge_a` stays on FPGA pins is `C53812 mixed_commit_owner_unsupported`. `esc_a` keeps MCU-timer PWM and no heartbeat row; a workspace holds one configuration per board. Grades on `esc_f` in v0: every row galena proves rests on a std invariant checked to a bounded depth (galena 6.9), so it grades `estimated` at best and its row writes `at estimated` or `at assumed`; the two derived `dead_time` rows take their minimum from the `dead_time margin` line (`at assumed`). `phase_limit` has no v0 prover on this board: galena's claim for a phase-current bound closes on a run against the rig plant, which is v0.5 (galena 6.10, 6.15), so `cuprite:esc_f.bridge_a.phase_limit` is `R26301 export_unproved`: galena returns `unproved: missing_evidence` for it (galena 6.10), so plain `check` prints it as a report (lithos 4.6, absence row) and `lithos check --release` refuses it in every record of a workspace that holds `esc_f` (cuprite has no release variants, lithos 10.1 Selectors), whatever the other rows hold. In v0 `esc_f` is a board that is checked and built, not released (7.21, decision N14-C29).

**Name (decision N14-C95).** The first board of this section is `sensor_board` rev b, the subject `cuprite:sensor_board@b` that lithos 2.4, 11.2, 11.5 and 11.6 cite. The tour (lithos 1.3) and the slice (lithos 14.5) show a rev c of the same name with other parts; nothing in this section depends on it.
