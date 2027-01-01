# 1.3 Tour: one sensor board, end to end

Status: current

Up: [chapter 1 index](README.md) | Prev: [1.2 Design values](1_2_design_values.md) | Next: [1.4 Tiers](1_4_tiers.md)

The tour is the acceptance example of toolchain 0.2 ([1.4](1_4_tiers.md)): the workspace `examples/tour/` (Workspace and commands, below) must print the ledger of step 7 and release. Every construct in it is in the v0 tier of its product, and every expected line below follows from the product specifications. Toolchain 0.1 is accepted on the narrower BLDC inverter slice ([1.4](1_4_tiers.md), [implementation plan](../14_implementation_plan/README.md)). Numbers marked "by hand" are derived in the owning product's worked example and repeated here; numbers marked "illustrative" are inputs, not catalogue data.

The project is a battery test board: a cell under test discharges through an electronic load (part `u1`, up to 45 W) while an MCU (a microcontroller, part `u2`, an STM32G474 Cortex-M4F) logs the cell voltage and stops the load below 3.1 V; an FPGA (part `u7`, a Lattice ECP5) echoes a host UART. The board sits in a machined aluminium bracket, and a chilled-water loop carries the load's heat away. Five products touch it. Each step shows the carries it exports and the carries it reads; [chapter 2](../02_boundaries/README.md) has the full edge table (CANON K4). A reader of one discipline may read only that product's step and the table at the end. The code uses syntax that [chapter 3](../03_syntax/README.md) defines (for example `..=` closed intervals and member paths such as `u2.stop1`); read it for shape here and for rules in the owning specification.

**Shapes used below.** A carry is `carry x: T role <value | intent | proof> = e;` (or with a `{ .. }` body): `x` a name, `T` a type, `e` an expression ([lithos 3.6](../03_syntax/3_6_shared_forms.md)). `value` is a datum another product reads; every `value` carry records the carries it was `computed_from` (an authored literal has `computed_from: []`, CANON K36). `intent` is an authored statement others rely on; its bounds may include values the owner computes inline from its own sources (CANON K61); an exported `require` is intent; its `source` clause is optional, except on a keyworded row whose grammar requires one (cuprite 7.3a); it reads no `use`d carry. `proof` is the answer to another product's obligation; it is never written by hand: a `require .. proves ..` line, a `cool` or `hold` row, or a check that proves a registered row produces it, and only the ledger reads it. A claim is `require a: p;`: a name and a predicate (a condition that is true or false, such as `r.wc.hi <= 10.2kohm`, where `.hi` is the upper end of the worst-case band); a comparison written on a band itself, with no `.wc` or `.hi` (`d1.i <= 15mA`), holds only when every point of the band satisfies it. Optional clauses: `at` (how the claim is evaluated: `wc` when absent, or `rss(k sigma)`), `over` (for every member of a case set), `proved_by` (the product or block whose proof settles a claim this product exports) and `proves` (on the prover's side: which exported claim this claim settles).

**Workspace and commands.** The tour is a real workspace, `examples/tour/` (owner T43, with the slice). The listings on this page are excerpts of its files; every source and manifest is listed in full in [lithos 14.5.8](../14_implementation_plan/14_5_first_vertical_slice.md), the source of truth for the tour (decision N14-L24), and the fixture data (`pkgs/`, `cad/lug.step`, `board/sensor_board.kicad_pcb`, `lithos.lock`) ship with the acceptance case, and the acceptance case `conformance/shared/tour/` runs it:

```
examples/tour/
  lithos.toml
  fpga/top.gln                 step 1 and step 3 (design `top`)
  board/sensor_board.cup       step 2 (board `sensor_board rev c`); board/sensor_board.kicad_pcb is its layout
  fw/sensor_fw.qz              step 4 (program `sensor_fw`)
  mech/bracket.hem             step 5 (the listing below; the release step adds the drawing lines stated under it)
  dwg/BRK-100.pdf              written by the acceptance case's build command for the release step (14.5.8)
  cooling/chiller_loop.flu     step 6 (fluorite 8.1 without its esc_a lines)
  cad/lug.step                 the STEP body of the lug (its sha256 is in the Body@1 request)
  pkgs/shop.example.materials  pkgs/shop.example.process  pkgs/lib.st  pkgs/lib.lattice  pkgs/lib.example
  lithos.lock                  committed. The members write no lithos.toml of their own (lithos 10.2, Members)
```

```toml
edition = "0.1"

[workspace]
members = ["fpga", "board", "fw", "mech", "cooling"]

[toolchain]
lithos = "0.2.0"
build  = { "x86_64-linux" = "sha256:<install manifest hash>", "aarch64-macos" = "sha256:<install manifest hash>" }

[dependencies]
"std.tol.iso"            = "0.1"
"std.fasteners"          = "0.1"
"std.media"              = "0.1"
"std.pumps"              = "0.1"
"std.fittings"           = "0.1"
"std.valves"             = "0.1"
"std.meters"             = "0.1"
"shop.example.materials" = { version = "0.1", path = "pkgs/shop.example.materials" }
"shop.example.process"   = { version = "0.1", path = "pkgs/shop.example.process" }
"lib.st"                 = { version = "0.1", path = "pkgs/lib.st" }
"lib.lattice"            = { version = "0.1", path = "pkgs/lib.lattice" }
"lib.example"            = { version = "0.1", path = "pkgs/lib.example" }

[galena]
design = "top"
version = "0"
[cuprite]
version = "0"
[quartzite]
version = "0"
[hematite]
version = "0"
[fluorite]
version = "0"

[sim]
backends = ["host"]

[policy]
waivers = 6
dep_waivers = 0
retire_waivers = 0
min_grade = "assumed"
```

The workspace ceiling `waivers = 6` is the cooling loop's: fluorite has no source `policy` block, and the loop reads six `.assumed` std rows (step 6); galena, quartzite and hematite write their own ceilings in source. The std data packages the sources read (`std.tol.iso`, `std.fasteners`, `std.media`, `std.pumps`, `std.fittings`, `std.valves`, `std.meters`) have `[dependencies]` entries; std modules (`std.uart`, `..std.policy`) are compiler libraries and need none ([lithos 10.2](../10_tools/10_2_magnetite.md), Loading). Commands, in order, with the expected exit:

```text
lithos init                     # once: .gitattributes and .gitignore in examples/tour/
lithos derive                   # runs feldspar.cad.step, feldspar.mech.mass_props and feldspar.media.envelope (steps 5, 6), in passes until one runs nothing (10.1); exit 0
lithos check                    # exit 0; the ledger of step 7
qz build && gln build           # the images the release reads
lithos check --release          # exit 0 once the four parts and the assembly cite dwg/BRK-100.pdf (release step, below); verdict: passed; record grades.waivers: 8 (bandwidth dc in fw, the aluminium row in mech, six assumed_row rows in cooling)
```

**Step 1: galena states its pins.** The FPGA design exports its interface as an authored carry. It reads no `use`d carry (`computed_from: []`), so the pin path below is a chain of distinct carries, not a loop: `top.interface` (galena) -> `board_netlist` and `pin_map` (cuprite) -> `constraints` (galena).

```galena
carry interface: Interface role value {    // an authored literal: Interface@1, computed_from: [] (CANON K8, K36)
    osc: in bool { io_standard: .lvcmos33, role: .clock } source "x1 oscillator, fpga ICD r1",   // role here is the port role; the 50MHz band comes from x1's freq row in board_netlist, never from this string (galena 6.7)
    tx: out bool { io_standard: .lvcmos33 },                // io_standard: the I/O standard the pin demands; galena names no pin number
    rx: in bool { io_standard: .lvcmos33 },
} source "fpga ICD r1";
```

Words introduced ([1.5](1_5_words_met_early.md)): FPGA, HDL; carry; intent, value, proof; `computed_from`; ICD.

**Step 2: cuprite builds the board.** The board binds the FPGA interface fields to FPGA balls by net membership, exports the netlist, the pin map and its mechanical facts, and publishes two kinds of obligation that only other products can prove: an exported claim (`exclusive_imu`, proved by the firmware) and a thermal row (`part_temp`, proved by the cooling loop).

```cuprite
use galena:top.interface as fpga_if;

board sensor_board rev c {
    boundary { temp_amb: 15degC..=35degC source "product spec 4.2" }   // an authored band, not a carry (CANON K61); read as board.boundary.temp_amb
    // .. derating, layout, the parts (u1 the electronic load, u2, u3, u4 to u6 the regulators, u7, u8, x1 the oscillator, bz1, the passives), the rails, the other nets and power_mode run and sleep: the full board is lithos 14.5.8
    net tx: push_pull { fpga_if.tx, u7.c4, j3.1 }         // an fpga_if field binds to the one u7 ball on its net (cuprite 7.6); balls illustrative
    net rx: push_pull { fpga_if.rx, u7.d4, j3.2 }
    // fpga_if.osc binds to net osc, driven by the oscillator x1, the same way; an unbound field is C50101 unconnected_pin (cuprite 7.5, 7.6)
    require exclusive_imu: never_both(u3.normal, u2.stop1) proved_by quartzite:sensor_fw;   // u3.normal (the IMU's normal power state) and u2.stop1 (the MCU's STOP1 low-power state) are never active together; firmware must prove it (cuprite 7.11)
    require i2c_rise_yield: yield(sda1.rise_time <= 300ns) >= 99.9% over power_mode at rss(3sigma);   // yield(..) >= p: the share of built units that meet the limit
    require part_temp u1: <= 85degC ref .pad source "load pad limit, thermal ICD r1" at assumed;   // one Obligation@1 row, cuprite:sensor_board.part_temp.u1, proved by fluorite (cuprite 7.3)
    mech {                                                    // exported as cuprite:sensor_board@c.board_mech (cuprite 7.3, Mechanical block)
        outline: rect(60mm, 40mm) in frame.board source "layout r3 (authored)",
        mount_face: .bottom,
        thickness: 1.6mm +/- 0.16mm ~ norm(3sigma) source "fab class 2, IPC-6012",   // `~ norm(3sigma)`: the tolerance is a normal distribution, its ends at 3 sigma (lithos 3.4)
        alpha_z: 50[ppm/K]..=70[ppm/K] source "FR4 ds", alpha_xy: 14[ppm/K]..=17[ppm/K] source "FR4 ds",
        // .. bow_twist, mounting_holes, height_max, mass: lithos 14.5.8
        thermal_pads: { u1: { area: 400[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array under u1, calc rev c", pose: [30mm, 20mm] } },
    }
    carry board_netlist: BoardNetlist role value = board.elaborate();
    carry pin_map: PinMap role value = board.pins(mcu: u2, fpga: u7);   // derived from the fpga_if net memberships (cuprite 7.6)
}
```

The `part_temp` row is the board's thermal promise: cuprite computes each part's dissipation per `power_mode` at the row's limit (85 degC, the pad temperature) and publishes it inside the row as `bounds.heat` (here `run: 0W..=45W, sleep: 0W..=3W`, from the fixture facet of the electronic load `u1`, 14.5.8), together with the board's `boundary.temp_amb` band, as `bounds.ambient` (CANON K61). There is no separate heat-load carry. A change to any field republishes the row with a new `expr_hash`, which stales its proof (CANON K32).

Words introduced: require, claim; prove; `proved_by`; over; wc, rss; `yield`; elaborate; `part_temp`; obligation; `Obligation@1`; netlist; ambient (Same word, several senses).

**Step 3: galena binds to the board.** The FPGA design reads the pin map and the netlist. Its pin constraints are generated from `pin_map` and checked line by line against the netlist (`G90105 constraint_unsupported` on a field the map does not bind); a hand-written constraint line is `G90103 raw_constraint` (galena 6.10).

```galena
use cuprite:sensor_board@c.board_netlist as board;
use cuprite:sensor_board@c.pin_map as pins;                // read by the generated constraints; the design names no pin
// fabric { clocks: { sys: { from: board.osc, pll: 50MHz, buffer: .global } }, reset: { .. }, target: lattice.ecp5@0 }: the full file is lithos 14.5.8
inst uart0 = std.uart#(baud: 115_200)(tx: board.tx, rx: board.rx) on sys;   // std.uart synchronizes rx itself (galena 6.11)
uart0.link.recv -> echo_q: fifo#(depth: 64) on_full drop(count: dropped) -> uart0.link.send;   // the echo; `dropped` is a shared counter of the full file
require baud_err: uart0.baud_error.wc <= 2%;                // the oscillator tolerance enters the proof
```

Words introduced: bind (Same word, several senses); pin map.

**Step 4: quartzite writes the firmware.** The program reads the netlist. The divider tolerance flows from the board's resistors into the sensor's bound, and the program proves the board's exclusivity claim.

Step 2 does not show every name step 4 reads: `board.adc1`, `board.vrefint`, `board.buzzer`, `board.batt_div` and `board.load_en` (the electronic load's enable) come from the full netlist (the converter, the chip's internal reference voltage, a buzzer pin, and the two-resistor divider that scales the battery voltage down); the `buzzer` and `load_en` nets carry `safe(off: low)`, the clause quartzite needs for every `Output` a program binds (`Q07103 fact_pin_safe_missing`, quartzite 23.3), and a pull-down (lithos 14.5) that holds that level before firmware runs (`C50201 undriven_input`, cuprite 7.3).

```quartzite
use cuprite:sensor_board@c.board_netlist as board;

let batt = board.adc1.ch(1).sense(ref: board.vrefint, rails: 3, noise: 2count,
    bandwidth: .dc assumed(because: "a battery moves over minutes; sampled at 1 Hz", expires: "2099-12-31"),   // a counted waiver: the alias check is switched off (quartzite s12.2); fixture date, as 14.5.5
    divider: board.batt_div.ratio,                    // Band<1> from the batt_div net's two resistors
    map: |counts| (counts * ref / divider).div(4096, .round, to: mV<u16>));   // ratio = V_pin / V_batt, so mv is the battery voltage
shared batt_mv: mV<u16> +/- auto = 0mV;               // the reading's bound travels with it
run monitor(batt, batt_mv, board.buzzer, board.load_en) every 1s budget 3ms frame 128B;   // policy task.deadline: period, so the deadline is 1s
require batt_band: batt.err.wc.width <= 240mV;                         // worst case
require imu_off_in_stop: never_both(board.u3.normal, board.u2.stop1) proves cuprite:sensor_board@c.exclusive_imu;
policy { ..std.policy, task.budget: explicit, task.deadline: period, startup.identity: check, pins.unused: analog, waivers: 1 }   // the bandwidth dc site is the one counted waiver
// runtime { tick: periodic(board.tim6, at: 1kHz), cache: [art_i, art_d], fpu: save_in_isr(false), .. }, let cause = board.reset_cause, the monitor body and watchdog board.iwdg .. { watch monitor within 2s; }: the full file is lithos 14.5.8
```

`rails 3` reserves the three lowest and three highest counts as `error.Clipped` (quartzite s12.2). `batt.err` is the static bound of a reading: the affine sum of the reference tolerance (the facet's `vrefint` band), the divider tolerances, quantization and the declared noise (quartzite s12.1); `batt_band` is `proved` or `refuted` with that band printed. `map = |counts| ..` is the sensor's map, a pure lambda over quantities with one named runtime rounding (quartzite s12.1; general lambdas are v0.5). `monitor` (body in lithos 14.5.8: 3.7 plus the `load` output) publishes `batt_mv` and switches the load off below 3.1 V. This program (`sensor_fw`) settles cuprite's `exclusive_imu` claim with its `imu_off_in_stop` line: the quartzite compiler produces the `proof` carry, the `lithos` command writes it to disk, and only the ledger reads it. The program's waiver count is 1 (the `bandwidth dc` site), and its timing premise A5 is a term of its release relation ([1.2](1_2_design_values.md)).

Words introduced: sensor; task; run; budget (on a `run` line); frame (on a `run` line); band; waiver; ADC, counts, reference (Hardware words); `safe(off: ..)` (the net clause, GLOSSARY `safe`).

**Step 5: hematite holds the board.** The bracket reads the board's mechanical facts. It checks three tolerance stacks, publishes the conductance of the heat path from the hot part to the cold plate, states which part temperatures someone else must prove, and records what it asks of the board. A tolerance stack is `stack s = gap(a, b) along x in f through [m];`: the gap between two datums along an axis in a frame, through the listed mates (hematite 4.4).

```hematite
use shop.example.materials as mat;              // material rows at origin .assumed: 1 read, 1 waiver
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:sensor_board@c.board_mech as pcb;   // the board's mech { } block

policy { waivers: 1 }                           // file level, before the first assembly (hematite 12.2)

assembly bracket {
    boundary { temp_op: part_temp.lug, temp_ref: 20degC source "drawing dimensions hold at 20degC (ISO 1)" }   // temp_op is the part_temp band below (CANON K45)
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        cte: 22.5[ppm/K]..=24.0[ppm/K] basis .min_spec source "shop row al-6061-t6 r2 (assumed)",
        conductivity: 150[W/(m*K)]..=167[W/(m*K)] basis .min_spec source "shop row al-6061-t6 r2 (assumed)" }

    part lug: Solid { material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum slot_l: Plane { perpendicular: a, pos_window: x = 3mm..=5mm }
        datum slot_r: Plane { parallel: slot_l, dist(slot_l): +16.2mm +/- 0.1mm ~ norm(3sigma) }
        datum relief_floor: Plane { parallel: slot_r, dist(slot_r): +4.0mm +/- 0.1mm ~ norm(3sigma) }
        datum boss: Plane { parallel: slot_l, dist(slot_l): +13.9mm +/- 0.1mm ~ norm(3sigma) }   // faces the board's thermal pad
        body: feldspar.cad.step("cad/lug.step", units: .mm, shape_tol: 0.01mm) on skeleton; }       // datums bound to STEP faces by coincidence (hematite 3.4)
    part spacer: Solid { material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum top: Plane in frame.base; datum bottom: Plane { parallel: top, dist(top): 7.0mm +/- 0.05mm ~ norm(3sigma) }
        body: cylinder(between: [top, bottom], d: 12mm) on skeleton; }
    part standoff: Solid { material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum top: Plane in frame.base; datum bottom: Plane { parallel: top, dist(top): 7.3mm +/- 0.08mm ~ norm(3sigma) }
        datum thread: Axis { perpendicular: top, tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        body: cylinder(between: [top, bottom], d: 6mm) on skeleton; }
    part cold_plate: Solid { material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum face: Plane in frame.base; body: block(on: face, size: [60mm, 40mm, 10mm]) on skeleton; }

    mate sp_lug: Fixed { a: spacer.bottom, b: lug.slot_l, paths: [stack, heat],
        contact: { area: 110[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=3MPa source "clamp calc r1",
                   interface: .dry(h_contact: 3000[W/(m^2*K)]..=6000[W/(m^2*K)]) } source "shop contact test r1 (illustrative)" }
    mate so_sp: Fixed { a: standoff.bottom, b: spacer.top, paths: [stack, heat],
        contact: { area: 27[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=3MPa source "clamp calc r1",
                   interface: .dry(h_contact: 3000[W/(m^2*K)]..=6000[W/(m^2*K)]) } source "shop contact test r1 (illustrative)" }
    mate pcb_so: Fastened { a: pcb.mount_face, b: standoff.top, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3], paths: [stack, load, heat],
        engagement_min: 1.0 * 3mm source "shop standard r3: steel screw in 6061, strip calc",
        contact: { area: 20[mm^2], roughness: Ra(1.6um), pressure: 1MPa..=3MPa source "clamp calc r1",
                   interface: .dry(h_contact: 3000[W/(m^2*K)]..=6000[W/(m^2*K)]) } source "shop contact test r1 (illustrative)" }
    mate die_pad: Fixed { a: pcb.u1.thermal_pad, b: lug.boss, paths: [heat],
        contact: { area: 400[mm^2], overlap: 400[mm^2]..=400[mm^2] source "layout rev c and lug drawing r3: the pad lies inside the boss face at every placement limit", roughness: Ra(0.8um), pressure: 0.1MPa..=0.3MPa source "gap pad datasheet r2, deflection curve",
                   interface: .filler(k: 5.0[W/(m*K)]..=6.0[W/(m*K)], t: pad_gap.wc, r_contact: 0.1e-4[m^2*K/W]..=0.2e-4[m^2*K/W]) } source "gap pad datasheet r2" }
    mate lug_plate: Fixed { a: lug.a, b: cold_plate.face, paths: [heat],
        contact: { area: 400[mm^2], overlap: 400[mm^2]..=400[mm^2] source "cold plate ICD r1: the lug foot lies inside the plate face", roughness: Ra(0.8um), pressure: 0.1MPa..=0.3MPa source "gap pad datasheet r1, deflection curve",
                   interface: .filler(k: 3.0[W/(m*K)]..=3.5[W/(m*K)], t: 0.25mm..=0.30mm, r_contact: 0.1e-4[m^2*K/W]..=0.2e-4[m^2*K/W]) } source "gap pad datasheet r1" }

    heat_path die_to_plate = die_pad -> conduct(lug, len: 10mm, area: 400[mm^2], source_area: 400[mm^2]) -> lug_plate;
    stack slot_gap = gap(pcb.far_face, lug.slot_r) along x in frame.base through [sp_lug, so_sp, pcb_so] over boundary.temp_op;
    stack head_gap = gap(pcb.far_face, lug.relief_floor) along x in frame.base through [sp_lug, so_sp, pcb_so] over boundary.temp_op;
    stack pad_gap = gap(lug.boss, pcb.u1.thermal_pad) along x in frame.base through [sp_lug, so_sp, pcb_so] over boundary.temp_op;
    check gap: stack(slot_gap) {   // inside `check c: stack(s)` the word `gap` names the stack's band, whatever the check is called (hematite 4.4)
        require assembles: gap >= 0mm at rss(3sigma);
        require rattle: gap.wc.hi <= 0.75mm;
    }
    check head: stack(head_gap) { require head_clear: head_gap.wc.lo >= fast.iso4762.m3x6.head_h.hi + fast.iso7089.m3.t.hi; }
    check pad: stack(pad_gap) { require pad_fits: pad_gap.wc within 0.15mm..=0.65mm; }

    require part_temp lug: -40degC..=85degC source "thermal ICD r1" proved_by fluorite:chiller_loop at assumed;          // Obligation@1 hematite:bracket.part_temp.lug (CANON K45)
    require part_temp cold_plate: -40degC..=85degC source "thermal ICD r1" proved_by fluorite:chiller_loop at assumed;
    carry conductances: Conductances role value { die_to_plate: die_to_plate.conductance() }
    carry mass_props: MassProps role value = derived feldspar.mech.mass_props(lug.body, material: al);   // read by fluorite for the lug's heat capacity
    carry mech_intent: MechIntent role value {                // what the mechanics asks of the board; cuprite reads it from v0.5 (CANON K44)
        outline: box(0mm..=60mm, 0mm..=40mm, 0mm..=12mm) in frame.base,
        keepouts: [box(0mm..=8mm, 0mm..=40mm, 0mm..=12mm) in frame.base],
        height_zones: [zone { region: box(8mm..=60mm, 0mm..=40mm, 0mm..=12mm) in frame.base, max: 10mm, from: .mount_face }],
        pd: 2, ip: .ip54, altitude: 0m..=2000m,
    } source "ICD r2";
}
```

Expected report (by hand, with the method of hematite 15.1; T43 recomputes the numbers for the fixture and the acceptance case pins them):

```
bracket.gap.assembles      proved grade=assumed [authored; estimated: model]  statistical(3sigma)  wc -0.0946mm..=0.6942mm  stat 0.0845mm..=0.5152mm  yield 99.998%
bracket.gap.rattle         proved grade=assumed [authored]  wc.hi 0.6942mm <= 0.75mm
bracket.head.head_clear    proved grade=assumed [authored]  wc.lo 3.806mm >= 3.55mm
bracket.pad.pad_fits       proved grade=assumed [authored]  wc 0.1694mm..=0.6307mm within 0.15mm..=0.65mm
bracket.pcb_so.engagement  proved grade=assumed [authored]  wc 3.45mm..=4.35mm within 3.0mm..=5.6mm (tap_depth)
bracket.die_to_plate       conductance          1.07[W/K]..=2.01[W/K]  bound: .lower (one column)  nodes [lug]
waivers: 1 of 1 (mat.al_6061_t6_plate .assumed)
```

`bound: .lower` means the conductance band's lower end is a guaranteed lower bound, which fluorite may use (the path has constant area end to end, "one column", and every contact is shown to overlap, hematite 5.3). The two `part_temp` rows are hematite's thermal obligations; fluorite proves them in step 6. `mech_intent` is recorded by cuprite and read by no v0 rule (in v0 the same limit is checked from the hematite side only, by a stack claim over `pcb.height_max`, so write that claim for every `height_zones` entry); from cuprite v0.5 it becomes `Obligation@1` rows (outline against keep-ins, heights against `height_zones`, creepage at `pd`) proved by cuprite.

For the release step each hematite part head also carries `drawing: "dwg/BRK-100.pdf" rev "A" cites "<hash>",` and the assembly the same entry at assembly scope, `drawing: "dwg/BRK-100.pdf" rev "A" cites "<hash>",` (a record entry: it ends with `,`), each `<hash>` what `view characteristics(..)` prints, with the committed `dwg/BRK-100.pdf` printing each `A:<hash>` token (hematite 10.4); without them `lithos check --release` refuses with `H52501 characteristics_uncited`.

Words introduced: datum, body, mate; `paths:`; stack; `heat_path`, `conduct`; `part_temp`; `mech_intent`; check (a named group of claims); `within` (the band lies inside the stated range).

**Step 6: fluorite closes the thermal loop.** The cooling loop states what it must do as a `demand`, reads the board's `part_temp` rows and the bracket's conductances into a thermal net, and proves the board's row through its `cool` row and the bracket's `part_temp` rows through its `hold` row.

```fluorite
use std.media.water;
use cuprite:sensor_board@c.part_temp as ta;        // ta.u1 { limit: 85degC, ref .pad, heat: { run: 0W..=45W, sleep: 0W..=3W }, board_heat: { run: 0W..=46W, sleep: 0W..=4W }, ambient: 15degC..=35degC }
use hematite:bracket.conductances as k_mech;          // k_mech.die_to_plate: 1.07[W/K]..=2.01[W/K], bound: .lower, nodes: [lug]
use hematite:bracket.part_temp as pt;                 // pt.lug, pt.cold_plate { limit: -40degC..=85degC }
use hematite:bracket.mass_props as m_mech;            // lug heat capacity, read by the shut-state bound

system chiller_loop {
    boundary {
        p_ref: 101.3kPa source "site survey 2026-05",
        temp_amb: 15degC..=35degC source "enclosure spec r1 (floor); ASHRAE 2021 2A cooling design day (ceiling)",
        states: [idle: { case: ta.sleep }, full: { case: ta.run }, shut: { throttle.pos: 0, case: ta.run, holds_for: 8s source "valve restart procedure r2" }],   // case: the board power_mode each state runs
        events: { slam: full -> shut { throttle.pos: 0.8 -> 0 within 6s source "actuator datasheet r3" } },
        life: 0h..=80_000h source "service plan r2",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"), valid: { temp: 5degC..=40degC, p: 20kPa..=600kPa }, }

    demand cool_board: Demand over boundary.states {
        cool: ta at die;                                            // proves cuprite:sensor_board.part_temp.u1
        sink: boundary.temp_amb;                                    // sink: the temperature that takes the heat, not a heatsink part
        dp: <= 360kPa;                                              // a difference by its slot: no unit token marks one (lithos 3.4)
        power: <= 1.2kW;
        surge: <= 10bar over boundary.events;
        hold: pt at [k_mech.die_to_plate.nodes, plate.wall];        // proves hematite:bracket.part_temp.lug and .cold_plate
        medium: cw;
    }
    flownet primary: Hydraulic(medium: cw, p_kind: .gauge) refines cool_board { }   // ..: tank, pump, meters, pipes, valve, plate and dry-cooler exchangers: fluorite 8.1 (lithos 14.5.8)
    thermal plate_path { node die; ta -> die -> k_mech.die_to_plate -> plate.wall -> plate.ua -> primary@plate.out;  ta.rest -> plate.wall; }
    thermal reject { primary@dry_cooler.out -> dry_cooler.ua -> boundary.temp_amb; }
    carry instruments: Instruments role value = primary.meters();
}
```

What the check does (by hand, from the fluorite worked example (a)): the operating point per state is solved inline (the flownet is a single cycle, CANON K67); `dp`, `power` (shaft 50 W..=150 W), `surge` for `slam` and the rules `npsh`, `fast`, `sub`, `not_choked` are `proved(bound)` (fluorite 2.9); `cool` holds (die 79.8 degC at `full`, 81.4 degC in `shut`, both at or under 85 degC; the sums are in fluorite 8.1, whose net places the board's other heat by `ta.rest`); `hold` holds (every node inside -40 degC..=85 degC). The board's `boundary.temp_amb` (15 degC..=35 degC, carried as `bounds.ambient`) lies inside the system's `temp_amb`, so `F51103 ambient_uncovered` does not fire. Three proofs are emitted: `fluorite:chiller_loop.proof.thermal_intent.part_temp.u1`, `...thermal_intent.part_temp.lug` and `...thermal_intent.part_temp.cold_plate` (CANON K1, K60). Six counted waivers: the `.assumed` std rows the loop reads (slug `assumed_row`, fluorite 8.1).

Why rev c and not an earlier revision: a board revision whose `boundary.temp_amb` were wider than the system's `temp_amb` (say -20 degC..=60 degC) would be refused by `F51103 ambient_uncovered`; as designed, that refusal is the loop's finding (it could not hold the board across that range), not a modelling artefact.

Words introduced: demand, flownet, `refines`; `cool`; `hold`; sink; medium.

**Step 7: the join.** `lithos check` runs each product's check, reads every carry in the workspace and writes the `ledger` carry. It recomputes freshness and re-derives every proof (a proof computed against an input its prover did not record is a tool defect, `R26310 proof_stale`), refuses any cycle among `value` carries (`R26205 carry_cycle`), and prints every obligation row that has no `proved` or `refuted(..)` proof under the owning product's absence code (CANON K3): a report while its prover is absent or its test result is not in the tree, an error once the prover exists and returns no proof, and an error under `--release` (lithos 10.1, Workspace check step 3).

| Carry | From | To | Role | Step (writer, readers) |
|---|---|---|---|---|
| `interface` (`Interface@1`) | galena | cuprite | value, `computed_from: []` | 1, 2 |
| `board_netlist`, `pin_map` | cuprite | galena, quartzite | value | 2, 3, 4 |
| `board_mech` (`BoardMech@1`) | cuprite | hematite | value, `computed_from: []` | 2, 5 |
| `exclusive_imu` (exported claim) | cuprite | quartzite (prover) | intent | 2, 4 |
| `part_temp.u1` (`Obligation@1`) | cuprite | fluorite (prover) | intent | 2, 6 |
| `conductances` (`Conductances@1`), `mass_props` (`MassProps@1`) | hematite | fluorite | value | 5, 6 |
| `part_temp.lug`, `part_temp.cold_plate` (`Obligation@1`) | hematite | fluorite (prover) | intent | 5, 6 |
| `mech_intent` (`MechIntent@1`) | hematite | cuprite (recorded; read from v0.5) | value | 5 |
| proofs (`Proof@1`) | quartzite, fluorite | ledger only | proof | 4, 6 |

Expected ledger excerpt (outcomes; columns abbreviated; the rows of steps 3 and 4 whose numbers depend on facet bands print their bands when run):

```
cuprite:sensor_board.exclusive_imu         proved grade=assumed [premise]   by quartzite:sensor_fw.proof.imu_off_in_stop
cuprite:sensor_board.part_temp.u1       proved grade=assumed [authored]   by fluorite:chiller_loop.proof.thermal_intent.part_temp.u1  die 81.4degC <= 85degC (shut)
hematite:bracket.part_temp.lug             proved grade=assumed [authored]   by fluorite:chiller_loop.proof.thermal_intent.part_temp.lug
hematite:bracket.part_temp.cold_plate      proved grade=assumed [authored]   by fluorite:chiller_loop.proof.thermal_intent.part_temp.cold_plate
hematite:bracket.gap.rattle                proved grade=assumed [authored]   wc.hi 0.6942mm <= 0.75mm
hematite:bracket.gap.assembles             proved grade=assumed [authored; estimated: model]   statistical(3sigma)  yield 99.998%
```

A `use` or `proves` line names the board revision (`cuprite:sensor_board@c.exclusive_imu`); the ledger row id of an obligation or export drops it (`cuprite:sensor_board.exclusive_imu`, CANON K1), because one release reads one revision. Each row prints its outcome and, in brackets, its grade and the leaf that set it ([lithos 4.6](../04_regolith/4_6_obligation_spine.md), [2.4.3](../02_boundaries/2_4_interface_catalogue.md)); a bare `proved` would mean grade `proved`, and no row of this tour earns it. The firmware row rests on quartzite's release premises (`premise`). The three thermal rows read contact conductances, film values and exchanger data typed inline with a `source` (class `authored`; `lithos why <row>` lists them), which is why each of those rows is written `at assumed`: the owner accepts an assumed proof and says so. The bracket rows read the `.assumed` aluminium row through the counted waiver; `gap.assembles` is in addition an `rss` evaluation. To a teammate: `proved` as an outcome means the claim was shown to hold on the evidence listed; the bracket says how strong that evidence is. `lithos check --release` prints `verdict: passed` for this tree: no row is refuted, `unproved` or below its minimum, and the eight counted waivers sit inside their ceilings.

Edits and what they print:

| Edit | Result |
|---|---|
| delete the `imu_off_in_stop` line in step 4 | `cuprite:sensor_board.exclusive_imu` has no proof: `R26301 export_unproved`, an error in plain `check` (the prover `sensor_fw` exists; 10.1 step 3), exit 1 |
| delete the `hold:` row in step 6 | both `part_temp` rows have no proof: `H52402 part_temp_unproved` (kernel ledger join); an error in plain `check` (the prover exists), exit 1 |
| delete `refines cool_board` in step 6 | `cool_board` grades `unspecified` (`R26306 unspecified_at_release`); the board row gets `C53905 thermal_intent_unproved` and the bracket rows `H52402 part_temp_unproved` at the join |
| raise the facet power of `u1` in power mode `run` so the published `bounds.heat` becomes `0W..=60W` | the row republishes (new `expr_hash`); the proof is re-derived in the same `check`: die 94.1 degC > 85 degC (the rounded chain of fluorite 8.1's edit row: 37.40, 37.99, 94.07): `C53904 thermal_intent_refuted` naming `u1`, state `full`; the node `lug` (enclosed by the hull of `die` and `plate.wall`; `lug` itself does not attain 94.1 degC) is bounded by 94.1 degC > 85 degC at no witness corner (fluorite 3.1): `H52402 part_temp_unproved` on `hematite:bracket.part_temp.lug` at the join |
| make the galena `interface` read `pin_map` | `R26205 carry_cycle` naming the loop `galena:top.interface -> cuprite:sensor_board@c.pin_map -> galena:top.interface` (the dependency is in `computed_from`; an `Interface@1` is authored before any board exists, galena 6.10) |
| hand-write a pin constraint line in galena | `G90103 raw_constraint` |
| remove the `cooling` member from `lithos.toml` | the three thermal rows have no prover in the workspace: `C53905 thermal_intent_unproved` and `H52402 part_temp_unproved` print as reports (`unproved: no_prover(fluorite:chiller_loop)` on the two bracket rows, `no_prover(fluorite)` on the board row, CANON K3), `lithos check` exits 0 with `open_obligations: 3`, and `lithos check --release` refuses them |
| replace the `h_contact` band of `die_pad` by `4000[W/(m^2*K)] assumed(placeholder, because: "guess", expires: "2099-12-31")` | every row that reads it grades `sketch`; `lithos check --release` refuses with `R26308 sketch_at_release` |

**When the board changes.** If the board moves to `rev d`, a reader that pins `@c` is not refused: each reader names `@c` in its `use` line and keeps reading rev c until it names `@d`; `lithos impact` lists, as report-only rows, each `use` still bound to an older revision (decision Q195). A change inside a revision a reader pins is read by the next `lithos check`, which republishes the product-published carries computed from it (hematite `conductances`: never stale, 10.1 Workspace check step 1) and refuses the producer carries computed from it in one batched `R26005 carry_stale` ([lithos 4.11](../04_regolith/4_11_diagnostic_registry.md)); `lithos impact` also lists the tests, bench steps and ledger rows a change touches ([lithos 10.1](../10_tools/10_1_lithos_cli.md)). Pins are per reader, so two readers can pin two revisions of one board; the release record's `board` field names one revision per selector, and `lithos check --release` refuses a release that reads two revisions of one board subject with `R26335 rev_incoherent` (one revision of a subject per release, CANON K23); a plain `check` admits it.

Words introduced: ledger; join; stale; DAG; impact.

Up: [chapter 1 index](README.md) | Prev: [1.2 Design values](1_2_design_values.md) | Next: [1.4 Tiers](1_4_tiers.md)
