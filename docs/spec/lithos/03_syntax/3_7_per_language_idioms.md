Up: [3. One syntax](README.md) | Prev: [3.6 Shared forms](3_6_shared_forms.md) | Next: [3.8 Decisions applied](3_8_decisions_applied.md)

## 3.7 Per-language idioms

Each language keeps the idioms below and nothing else; every row names its reason. The programs are excerpts in final syntax; the complete, checked programs with their expected reports are in each product specification (quartzite s01, galena 6.11, cuprite 7.19, hematite 15.1, fluorite 8.1). Numbers are illustrative inputs unless a product example derives them.

### quartzite (firmware)

```quartzite
use cuprite:sensor_board@c.board_netlist as board;
use cuprite:sensor_board@c.power_modes as pm;
policy { ..std.policy, task.budget: explicit, task.deadline: period, startup.identity: check, waivers: 1 }

runtime {
    tick: board.tim6 at 1kHz periodic,
    cache: [art_i, art_d],
    dispatch: [board.pendsv],
    idle: wfi,
    fpu: save_in_isr(false),
    budget_timer: board.tim7,
    stack: board.sram1[0x7000..0x8000],
    vectors: board.image.app,
    panic: reset_system,
    timing: measured,                                  // no static WCET in v0: WCET is the A5 term of the release relation, not a waiver (quartzite 0.1)
}
unused pins: analog;
budget { flash: 60KiB, ram: 12KiB, stack: 2KiB, softfloat: 0 }

sensor batt: adc board.adc1.ch(1) ref board.vrefint rails 3 noise 2count
             bandwidth dc assumed(because: "a battery moves over minutes; sampled at 1 Hz", expires: "2027-06-30") {   // a counted waiver (quartzite 12.2)
    divider = board.batt_div.ratio;                    // Band<1> from the batt_div net's r_bt, r_bb (+/- 1% ~ norm(3sigma))
    map = |counts| (counts * ref / divider).div(4096, .round, to: mV<u16>);   // ratio = V_pin / V_batt
}
shared batt_mv: mV<u16> +/- auto = 0mV;               // the reading's bound travels with it
let cause = board.reset_cause;                        // bound at top level: meets startup.reset_cause: must_read of std.policy (quartzite 16.2)

task monitor(batt: Sensor<mV<u16> +/- auto>, mv: shared mV<u16> +/- auto, buzzer: Output) {
    state low: bool hyst(on_below: 3100mV, off_above: 3500mV, trip_within: 300mV) = false;
    state failed_reads: u16 = 0;                       // failed reads, counted
    let r = batt.read() within 2ms orelse { failed_reads +|= 1; return; };   // (mV<u16> +/- e)!(Timeout | Clipped)
    mv.write(r);                                       // lock and store; the bound is in the type
    low = r;                                           // the hyst store mode compares the band; a band is never assigned to a bool directly
    if low { buzzer.pulse(100ms); }
}

run monitor(batt, batt_mv, board.buzzer) every 1s budget 3ms frame 128B;   // policy task.deadline: period, so the deadline is 1s
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% {
    leaf monitor within 2s;                            // the kick is derived from every leaf, never written
}
require batt_band: batt.err.wc.width <= 240mV;                     // proof, worst case; batt.err is the sensor's static error band (quartzite 12.1)
require batt_likely: batt.err.stat(3sigma) <= 100mV at rss(3sigma);  // grade estimated, posture statistical(3sigma)
```

| Idiom | WHY |
|---|---|
| `?T`, `T!E`, `?T!E`, `try`, `orelse`, `\|>`, `!>`, `$` | firmware has fallible runtime values; one flat outcome type replaces return codes |
| `run t(..) every d deadline d budget c frame b;` and `<source> -> handler(..) budget c;` over `shared` storage, `queue<T, n>` and typed ports (quartzite 20, 21) | tasks are scheduled; period, deadline and CPU bound are written where the task is started; priorities are derived, never written |
| `mode <name> [entry] [safe] power pm.<mode> { on .ev -> next; }`, `dormant [..]`, `ignore [..]` | quartzite owns `mode`; the `power` clause names a cuprite `power_mode` read from the cuprite `power_modes` carry |
| `supervise name: Watchdog(..) every d { leaf .. within d; }`, `on_fault restart(..)` on a run line, `alive;` in a task body | the watchdog kick is the derived conclusion of every supervised leaf, never a hand-placed call; `alive;` reports a leaf live only after it validated its inputs (`Q33107 alive_before_validation`) |
| `driver d speaks P.txn { recovery, errata over silicon_rev }` | the driver layer of a 3.6 proto; checked by BMC against the proto transactions |
| store modes on `state` (`hyst` for hysteresis, `debounce`, `ema` for an exponential moving average, `filter`, `sat` for saturation) | a Schmitt trigger or a filter is a storage rule, not a hand-written state machine |
| `within d` wall clock, `budget d` CPU bound, `lock x { }`, `atomic { }` | two bounds and two exclusion scopes need two words |
| `sensor`, `runtime`, `interrupt fn`, `exit to(..)` | the hardware the generated code may consume is declared, never taken |
| `runtime { timing: measured }` | in v0 no core has a static WCET; timing is the A5 release premise of `variant release within(..)`, never a waiver (quartzite 0.1) |
| `assert expr;` runtime check | the only language that executes; counted as a panic site (galena's `assert` is a checked property, see galena idioms) |
| `variant release within(rel_eps);`, `requires: tests [..]`, `requires: ladder [..] envelope { .. }` | the release relation is the only quartzite rung in v0 (CANON K18); release premises are written beside the variant (3.6, Relations and terms) |

### galena (HDL)

```galena
use cuprite:dev_board@b.board_netlist as board;
use cuprite:dev_board@b.pin_map as pins;                 // read by the generated constraints; the program names no pin
policy { ..std.policy, transfer.on_full: explicit, waivers: 0, dep_waivers: 0 }

fabric {
    clocks: { sys: board.osc at 100MHz via pll buffer global,      // osc is 100MHz +/- 50ppm ~ norm(3sigma) from board_netlist
              io: board.osc at 25MHz via pll buffer regional(near: board.osc) },
    reset: { sys_rst: board.btn_rst release_sync sys stretch 16cycles,
             io_rst: board.btn_rst release_sync io stretch 16cycles },
    target: lattice.ecp5@0,
}
budget { lut: 2000, ff: 2000, bram: 1, dsp: 0, fmax: 100MHz }
reset_group sys_resets { sys_rst, io_rst }
shared dropped: u16 sat = 0;

module blink(btn: bool, led: out bool) on sys {
    state pressed: bool debounce(20ms) = false;
    state lit: bool = false;
    state phase: u27 wrap = 0;
    phase +%= 1;
    pressed = btn;
    if pressed.rose() { lit = not lit; }
    state led_r: bool = false;
    led_r = lit and phase.as_bits()[26:26].bool();   // bit 26 of the counter: a u27 is sliced as bits (galena 6.2)
    led = led_r;                                     // a pin-bound output is driven by a register (galena 6.10)
}

let btn_sys = ff_sync#(stages: 2, dst: sys)(board.btn0, init: false, reset: none);   // written, never inserted
inst b = blink(btn: btn_sys, led: board.led0) on sys;                          // two fabric domains: a file-level inst states its domain (galena 6.3)
inst uart = std.uart#(baud: 115_200)(tx: board.tx, rx: board.rx) on sys;        // std.uart synchronizes rx itself (galena 6.11)
uart.link.recv -> echo_q: fifo#(depth: 64) on_full drop(count: dropped) -> uart.link.send;
require baud_err: uart.baud_error.wc <= 2%;                 // crystal tolerance in the proof; every point of the band (3.4, Comparing a band)
require fmax_met: timing.slack(sys) >= 0.5ns evidence derived vendor.pnr(top);   // the kit timing_margin at 100 MHz; read from the locked impl_result (galena 6.9)
```

| Idiom | WHY |
|---|---|
| `name#(elab args)(ports)` at a declaration and an instantiation | RTL readers know `#()` from Verilog; `<..>` is type-level only, so module and arrow parameters (`std.fifo#(T: u8, depth: 64)`, `fifo#(depth: 64)`) always use `#( )` (a module with no elaboration parameter writes no `#( )`; `#()` is `R10209 elab_list_empty`) and the parser never resolves names: an elaboration argument is tried as a type first, then as an expression, and a `<` tight after a word opens type arguments |
| `T at d` domain in a type, `module m(..) on d`, `reset_group`, `async(src)` | the clock domain is part of the type; crossings are typed and written, not inferred |
| `a -> b: fifo#(depth: N) on_full p -> c`, or a crossing node `-> q: async_fifo#(..)(reset: ..) on_full p ->`, wiring with buffer insertion, over any proto with a transfer (`proto Stream<T>` in `std.ports`) | valid/ready, skid and flags come from the arrow kind, not hand plumbing |
| `module m { model { state, action a when g { }, invariant } impl refines model map { .. } { } }` | the model's actions are the device contract quartzite drives; the impl is checked against it (3.6, Refinement) |
| `state` reads the committed value, last assignment wins | a release is a clock cycle; this one rule replaces blocking vs nonblocking |
| `bits<w>`, `u<w>`, `i<w>`, `gray<w>`, `onehot<n>`, `ecc<T>`, `clock<d>` | width and encoding are types; result width depends only on operand types |
| `fabric { }`, `budget { lut: .. }`, `inst` | hardware does not run; PLLs, buffers and reset trees exist only if declared |
| `io_standard <standard>`, `drive I`, `role ..` on `Interface` port fields | galena states electrical demands; cuprite owns pins and banks |
| `?T` valid-qualified data, `T!E` ECC/parity/framing | same outcome types as quartzite; `fifo.push(x) orelse drop(..)` replaces an ignored full flag |
| `p: out P` takes a proto's faces as written, `p: P` takes them flipped; `transfer(x: T) when g` names the transaction | one proto declaration serves both ends; direction is a port fact (galena 6.3) |
| `impl todo;` | an unwritten body compiles to a stub; consumers see the declared ports at grade `contract`, and release refuses it (`G70105 todo_at_release`) |
| `mem m: mem<T, n> kind .. read_latency .. ports .. read_during_write .old \| .new \| .refused;` | read-during-write has no default; the target kit maps the memory (galena 6.3) |
| `pipe` modules: `latency n ii m depth <= <n>levels`, stage index `x @ k` | stages are written; a register sits at each stage boundary and retiming is an opt-in `#[galena.retime]` directive |
| `buffer global \| regional(near: <signal>)` on a fabric clock | clock buffers are declared hardware like PLLs; `near` names a board signal and cuprite resolves the bank, so galena never writes a bank number |
| `paddr<-a` inside a `wave` literal | the data lane takes its value from the transaction argument `a`; it is wave-string syntax, not an expression operator, and unrelated to `->` and `<->` (3.6, Waves) |
| `assert`, `cover` in an impl body (immediate); `assume` only in property blocks (`G20402 assume_in_impl`) | galena checks immediate properties by simulation and BMC; an assumption belongs to the environment, never the implementation |
| a proto port passed whole, `inst bridge = std.uart_regbridge#(map: soc)(link: uart.link)` | the byte-stream port of a std IP block is a proto port, passed as one value rather than as its wires |
| `relax 2cycles when g for path a -> b;` | a multicycle path is a claim the compiler proves before it emits the constraint |
| `commit at <event> [group g]` on a regmap field | the only coherence word; the holding register is derived, never authored (CANON K25) |

### cuprite (electrical)

```cuprite
use lib.ti.tps63001drcr as bbreg;                    // 3.3 V fixed buck-boost
use lib.st.stm32g474ceu6 as mcu;
use lib.bosch.bno055 as imu;
use lib.jst.ph as jst_ph;

// An excerpt of the cuprite 7.19 board: the buck-boost chain, the I2C bus and the claims. The straps, reset pull-up,
// decoupling, IMU support pins, debug, UART, LED and battery-divider nets are in 7.19 and are omitted here; E1 would
// refuse this excerpt as a whole board. The board's ambient band (cuprite 7.3) is omitted; it reaches fluorite inlined
// in every temp_assumed row as bounds.ambient (CANON K61).
board sensor_board rev b {
    derating: lib.policy.org_derating_v2;                 // must be written; none is legal

    part u1: bbreg;
    part u2: mcu;
    part u3: imu;
    part r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
    part r_scl: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
    part l1: generic.inductor { l: 2.2uH +/- 20%, i_sat: >= 1.5A, size: 0806 }
    part c_in: generic.capacitor { c: 4.7uF.tol(-20%, +10%) ~ uniform, dielectric: .x7r, size: 0603 }
    part c_out: generic.capacitor { c: 22uF.tol(-20%, +10%) ~ uniform, dielectric: .x7r, size: 0805 }
    correlated { r_sda.r, r_scl.r }                       // one reel

    port j1: Power.dc.in on jst_ph.receptacle(2) { v_oc: 3.0Vdc..=4.2Vdc, i: 0mA..=500mA,
        surge: { level: 6Vdc, duration: 1ms, z_src: 100mohm } source "cell lead hot-plug, pack ICD r1",
        esd: none(because: "internal cell lead; the enclosure carries the ESD posture"), pins { vin: 1, gnd: 2 } }
    ground gnd { j1.gnd, u1.gnd, u1.pgnd, u1.ep, u1.ps, u2.vss, u2.ep, u3.gnd, c_in.p2, c_out.p2 }
    rail vbat from j1.vin { u1.in, u1.vina, u1.en, c_in.p1 }
    rail v3v3 from u1.out { u2.vdd, u2.vdda, u3.vdd, r_sda.p1, r_scl.p1, c_out.p1, u1.fb, u2.vbat }

    net sda1: open_drain { u2.pb9 as i2c1.sda, u3.sda, r_sda.p2 }
    net scl1: open_drain { u2.pb8 as i2c1.scl, u3.scl, r_scl.p2 }
    net imu_nrst: push_pull { u2.pb7 as gpio.out active_low, u3.nreset }
    net sw1: analog { u1.l1, l1.p1 }
    net sw2: analog { u1.l2, l1.p2 }
    parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }   // an assumed distribution; the yield claim reads it
    boot { mode: option_bytes(nSWBOOT0: 0, nBOOT0: 1) -> .flash, debug: .swd on { u2.pa13, u2.pa14 }, reset: u2.nrst }
    no_connect { u3.res_1, u3.res_2 }

    power_mode run { u2: run(sysclk: 170MHz), u3: normal }
    power_mode sleep { u2: stop1, u3: suspend }
    require exclusive_imu: never_both(u3.normal, u2.stop1) proved_by quartzite:sensor_fw;
    require budget: v3v3.i_load <= u1.out.i_max over power_mode;
    require i2c_rise: sda1.rise_time.wc <= 300ns over power_mode;
    require i2c_rise_yield: yield(sda1.rise_time <= 300ns) >= 99.9% over power_mode at rss(3sigma);
    temp_assumed u1: 85degC ref .pad source "u1 pad limit, authored";          // Obligation@1 cuprite:sensor_board.temp_assumed.u1, proved by fluorite

    carry board_netlist: BoardNetlist role value = board.elaborate();
    carry power_modes: PowerModes role value = board.power_modes();
}
```

| Idiom | WHY |
|---|---|
| `board name rev b { }` | the revision is part of the subject (`cuprite:sensor_board@b`, CANON K1) and belongs in the header |
| `net`, `rail x from src`, `ground`, `no_connect` set blocks; `pin as function` | a netlist is membership; nets join only by reference, never by name spelling |
| `series v3v3 -> r_led -> led_a -> d1(a, k) -> gnd;` (v0.5, cuprite 7.21) | a two-terminal part between two declared nets is a placement, not two memberships; it expands to the named nets of v0 before the carry is built, and its exclusive territory (`R10321 sugar_core_spelling_refused`, fix-it from the compiler) keeps one spelling |
| `bus i2c_main: I2c { controller: mcu.i2c1(..), target: u5.i2c(..) };` (v0.5, cuprite 7.21) | one proto group is one statement; it derives one net per proto signal (`i2c_main.sda`), so a pairing error is named by role (`C53113 bus_role_unpaired`) |
| `net g_h[i]: push_pull for i in 0..=2 { drv.gate_hi_out[i], q[2*i].g }` (v0.5, cuprite 7.21) | an indexed family is written once; the carry holds `g_h[0]` .. `g_h[2]`, so every hash and message sees the expanded names |
| `part ref: facet { value fields }` | the part is the typed noun; electrical facts come from the facet, values from the body |
| `power_mode name { part: state }`, `never_both(..)` | the case space is enumerated, never inferred from topology |
| `parasitic net { c: lo..=hi }` | a missing parasitic is a missing fact, not a default |
| `net x: strap { }` net type | a pin sampled once at reset (boot mode, address select) is held by a resistor and never driven afterwards; ERC checks it as a strap, not a floating input |
| `pcb_intent { }` with `net_class`, `length_group` members | layout constraints live beside the netlist they constrain (cuprite 7.14) |
| `board`, `harness`, `system` siblings; `port` at edges, nets inside; `mate a.j1 <-> b.p3;` (or labelled `mate m1: a.j1 <-> b.p3;`, naming `system_mech.mates.m1`) in `system` only | the connector edge is declared once; hematite binds its mechanical projection through `system_mech` |
| reference layer: `ref`, `bond a -> b at x`, `terminate s at p -> r`, `barrier` | grounding, shielding and isolation are declared edges, not net-name conventions (cuprite 7.7) |
| `over mating`, `over silicon_rev` beside `over power_mode` | connector states and silicon revisions are case axes; `silicon_rev` comes from the part facet |
| `slot`, `cable`, `route c1.red: ..`, `terminate`, `spare c1.pair2;` | a connector bundle, a cable facet and its conductors are declared edges; a spare conductor is stated (cuprite 7.2) |
| `assume(reference_loop, because: "..", expires: "..");` | a ground loop is a declared, waived fact, never silent (cuprite 7.7) |
| `testpoint`, `net x .. assumed(net_unreachable, because: "..", expires: "..")`, `connector j2: tc2030 { }` | design for test is part of the netlist; a net no test can reach is stated with a reason and an expiry (cuprite 7.15) |
| `bringup`, `step`, `boot { }`, `unused u2: analog;` | bring-up order and pin disposition are declared, not left to a note (cuprite 7.15) |
| `part n: Supply { }`, `select`, `any_of(set)` | a power source not yet chosen is a `Supply`, a part not yet chosen is `generic.<class>` or a `select` query; the instance grades `sketch` until picked (cuprite 7.12) |
| `arbitrated_by`, `assumed(floating_ok, because: "..", expires: "..")`, `capacity`, `inrush: .. over ..`, `surge: { level, duration, z_src } source ..`, `pins { role: n }` | port and net facts the ERC reads: who may drive, which float is intended (a counted E2 waiver on the input, not a fact), cell capacity, inrush and surge envelopes, role-to-position map (cuprite 7.5, 7.6, 7.9) |
| board obligation rows: `require hard_fault: ..`, `require heartbeat: ..`, `require duty_max <= ..`, `require progress <name>: ..`, `drive_limit <port>: ..`, `temp_assumed <part>: <limit> [ref .pad \| ref .junction] source ".."`, `dead_time margin ..` | each is one `Obligation@1` row other products prove; the keyword set is closed (CANON K1, K8) |
| `mech { }` | the board's mechanical facts hematite reads as `board_mech` (cuprite 7.3) |
| `proves [..] over {..}`, `rule`/`per`/`why` | a model row states what it proves and over which case set; a rule row carries its source and reason (cuprite 7.8, 7.9, 7.11) |
| `pin as af active_low` | the alternate function and polarity are written on the membership line, not in a comment |

### hematite (mechanical)

```hematite
use shop.example.materials as mat;              // rows at origin .assumed (2 read: 2 waivers)
use shop.example.process as acme;
use std.tol.iso;                                 // ISO 286 / ISO 2768 rows, origin .handbook
use std.fasteners as fast;
use cuprite:sensor_board@b.board_mech as pcb;   // the board's mech { } block

assembly sensor_mount {
    boundary {
        temp_op: -40degC..=85degC source "ECSS-Q-ST-70-04 cycle B",
        temp_ref: 20degC source "drawing dimensions hold at 20degC (ISO 1)",
    }
    policy { waivers: 2 }
    frame base;

    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        cte: 22.5[ppm/K]..=24.0[ppm/K] basis .min_spec source "shop row al-6061-t6 r2 (assumed)",
        conductivity: 150[W/(m*K)]..=167[W/(m*K)] basis .min_spec source "shop row al-6061-t6 r2 (assumed)" }
    material st: Alloy from mat.steel_4140_qt_bar { condition: .qt, product_form: .bar, thickness: 0mm..=50mm,
        valid: { temp: -60degC..=200degC },
        cte: 11.0[ppm/K]..=12.5[ppm/K] basis .min_spec source "shop row 4140-qt r1 (assumed)" }

    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum slot_l: Plane { perpendicular: a, pos_window: x = 3mm..=5mm }
        datum slot_r: Plane { parallel: slot_l, dist(slot_l): +16.2mm +/- 0.1mm ~ norm(3sigma) }
        datum end: Plane { perpendicular: a, pos_window: y = 0mm..=2mm }
        datum boss: Plane { parallel: slot_l, dist(slot_l): +13.9mm +/- 0.1mm ~ norm(3sigma) }
        datum hole_a: Axis { perpendicular: a, d: 10mm +/- H7 ~ norm(3sigma), dist(slot_l): +8.1mm basic, dist(end): +12.5mm basic,
                             position: 0.1mm mmc in lug.drf, made_by: .ream }
        body: feldspar.cad.step("cad/lug.step", units: .mm, shape_tol: 0.01mm) on skeleton;   // geometry is evidence, bound to the datums
    }
    part pin: Solid {
        material: st, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 10mm +/- f7 ~ norm(3sigma) }   // shaft class: lower case
        body: cylinder(axis: shank, l: 30mm) on skeleton;
    }
    part cold_plate: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum face: Plane in frame.base;
        body: block(on: face, size: [60mm, 40mm, 10mm]) on skeleton;
    }
    // spacer and standoff parts, the sp_lug, so_sp and pcb_so mates and the slot_gap, head_gap stacks: hematite 15.1
    frame lug.drf from datums(lug.a, lug.slot_l, lug.end);

    fit pin_in_lug: Clearance over boundary.temp_op { hole: lug.hole_a, shaft: pin.shank }
    mate pin_lug: Pinned { a: pin.shank, b: lug.hole_a, fit: pin_in_lug, paths: [load] }
    mate die_pad: Fixed { a: pcb.u1.thermal_pad, b: lug.boss, paths: [heat],
        contact: { area: 400[mm^2], roughness: Ra(0.8um), pressure: 0.1MPa..=0.3MPa source "gap pad datasheet r2, deflection curve",
                   interface: .filler(k: 5.0[W/(m*K)]..=6.0[W/(m*K)], t: pad_gap.wc, r_contact: 0.1e-4[m^2*K/W]..=0.2e-4[m^2*K/W]) } source "gap pad datasheet r2" }
    mate lug_plate: Fixed { a: lug.a, b: cold_plate.face, paths: [heat],
        contact: { area: 400[mm^2], roughness: Ra(0.8um), pressure: 0.1MPa..=0.3MPa source "gap pad datasheet r1, deflection curve",
                   interface: .filler(k: 3.0[W/(m*K)]..=3.5[W/(m*K)], t: 0.25mm..=0.30mm, r_contact: 0.1e-4[m^2*K/W]..=0.2e-4[m^2*K/W]) } source "gap pad datasheet r1" }

    heat_path die_to_plate = [die_pad, conduct(lug, len: 10mm, area: 400[mm^2], source_area: 400[mm^2]), lug_plate];   // ordered mates and bulk terms; exports a Band<W/K> (bound: .lower) and the nodes between the mates
    stack pad_gap = gap(lug.boss, pcb.u1.thermal_pad) along x in frame.base through [sp_lug, so_sp, pcb_so] over boundary.temp_op;

    check pin_fit: fit(pin_in_lug) {
        require runs_free: c_min >= 0.005mm over boundary.temp_op;
        require not_sloppy: c_max <= 0.060mm over boundary.temp_op;
    }
    check pad: stack(pad_gap) { require pad_fits: pad_gap.wc within 0.15mm..=0.65mm; }   // proof: the installed range of the gap pad

    part_temp lug: -40degC..=85degC proved_by fluorite:chiller_loop at assumed source "thermal ICD r1";   // Obligation@1 hematite:sensor_mount.part_temp.lug (CANON K45)
    carry conductances: Conductances role value { die_to_plate: die_to_plate.conductance() }
}
```

| Idiom | WHY |
|---|---|
| `boundary { }` record, one per assembly | the only home of environmental truth; nothing environmental has a default |
| `datum name: Plane \| Axis \| Point { relations }` on a part skeleton; `body: .. on skeleton` | identity is authored (datums), geometry is evidence (bodies, CANON K40); a late kernel edit renumbers faces and nothing breaks |
| `mate name: Kind { a, b, fasteners \| bearing, paths: [..], contact: { } }`; `mate m = sys.mates.<m> as Connector { paths: [..] }` | a mate is a typed edge between datums of two parts; `paths:` lists which analyses (stack, load, heat) cross it; connector mates come from the cuprite system |
| `d +/- H7` with an ISO 286 class as the tolerance | the class is a named bound; same `+/-`, no second fit syntax |
| `stack name = gap(a, b) along axis in frame through [m1, m2];` | a stack is a query over the mate graph; the `Band` gives both bounds for free |
| `edge`, `keepout`, `keepin`, `route`, `heat_path [.., conduct(..), ..]`, `view section(..)` | edge claims, keep-out and keep-in volumes, cable paths and heat chains are declared against datums and checked on import |
| `process: any_of(..)` over capability rows | manufacturing bounds the design, it does not author it; the intersection of what every listed process holds |
| `basis .b_basis \| .a_basis \| .s_basis \| .min_spec`, `rfs \| mmc \| lmc`, `tolerancing:`, `general_tolerance:` as required record keys | a strength without a basis or a dimension without a class is an error (`H50301 allowable_without_basis`, `H50201 tolerancing_missing`) |
| `check name: kind(args) { method keys, require ...; }` | method words (mean-stress, load factor) are inputs of the check, not std numbers |
| `part_temp <part>: <band> proved_by fluorite:<system> source ".."` | a part temperature someone else must prove is one `Obligation@1` row (CANON K45) |
| `carry mech_intent: MechIntent role value { .. }` | what the mechanics asks of the board, authored with `computed_from: []` (CANON K44) |
| `+/- auto` on a hematite dimension (v0.5) | a tolerance allocation graded `allocated`; accepted as literal tolerances before release |

### fluorite (fluids and thermal)

```fluorite
use std.media.water;
use cuprite:sensor_board@c.temp_assumed as ta;   // row ta.u1: limit 85degC at assumed, ref .pad, heat { run: 0W..=45W, sleep: 0W..=3W }, ambient 15degC..=35degC
use hematite:bracket.conductances as k_mech;     // path die_to_plate: g 1.07[W/K]..=2.01[W/K], bound: .lower, nodes [lug]
use hematite:bracket.part_temp as pt;            // rows pt.lug, pt.cold_plate: limit -40degC..=85degC at assumed, proved_by fluorite:chiller_loop
use hematite:bracket.mass_props as m_mech;       // lug: c 450[J/K]

system chiller_loop {
    boundary {
        p_ref: 101.3kPa source "site survey 2026-05",
        temp_amb: 15degC..=35degC source "enclosure spec r1 (floor); ASHRAE 2021 2A cooling design day (ceiling)",
        states: [idle, full, shut: { throttle.pos: 0, ta: run, holds_for: 8s source "valve restart procedure r2" }],
        events: { slam: full -> shut { throttle.pos: 0.8 -> 0 within 6s source "actuator datasheet r3" } },
        life: 0h..=80_000h source "service plan r2",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=40degC, p: 20kPa..=600kPa }, }

    demand cool_board: Demand over boundary.states {
        cool: ta cases { run: full, sleep: idle } at die;            // proves cuprite:sensor_board.temp_assumed.u1; shut maps by its ta: run key
        sink: boundary.temp_amb;
        dp: <= 360kdPa;
        power: <= 1.2kW;
        surge: <= 10dbar over boundary.events;
        hold: pt at [k_mech.die_to_plate.nodes, plate.wall];         // proves hematite:bracket.part_temp.lug and .cold_plate
        medium: cw;
    }

    flownet primary: Hydraulic(medium: cw, p_kind: .gauge) refines cool_board {
        res: Tank { level: 1.5m..=1.8m source "tank drawing r1", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "motor nameplate",
                      passage: { length: 0.3m, area: 8.0e-4[m^2] } source "pump datasheet" }
        -> pg1: Meter { kind: .pressure_gauge, measures: .pressure, accuracy: 1% source "gauge datasheet", dp: 0kdPa..=0.1kdPa source "gauge datasheet",
                        passage: { length: 0.1m, area: 5.5e-4[m^2] } source "gauge datasheet" }
        -> fm: Meter { kind: .magnetic, measures: .flow, accuracy: 0.5% source "meter datasheet", dp: 0kdPa..=2kdPa source "meter datasheet",
                       passage: { length: 0.3m, area: 5.5e-4[m^2] } source "meter datasheet" }
        -> supply: Pipe { length: 12m +/- 0.1m ~ uniform source "layout r2", d_inner: 26.6mm +/- 0.1mm ~ norm(3sigma) source "ASME B36.10 DN25 sch40",
                          roughness: 0.0015mm..=0.007mm source "new commercial steel, Moody chart range", fittings: [elbow90 * 4, air_vent],
                          rise: 2m source "layout r2", direction: .forward, rating: 16barg source "pipe spec r1",
                          wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water, Wylie-Streeter table" }
        -> throttle: Valve { cv: 5.0Cv source "valve datasheet", characteristic: .linear, positions: { idle: 0.3, full: 0.8 } source "commissioning plan r1",
                             fl: 0.90 source "valve datasheet", xt: 0.70 source "valve datasheet" }
        -> plate: Exchanger { dp: { rated: 4kdPa..=6kdPa, at: 0.5[L/s] } source "cold plate datasheet", ua: { rated: 200[W/K] +/- 10% ~ norm(2sigma), valid: { flow: 0.2[L/s]..=1.0[L/s] } } source "cold plate datasheet",
                              area: 0.05[m^2] source "cold plate datasheet", heat: wall -> out,
                              passage: { length: 0.4m, area: 3.0e-4[m^2], wave_speed: 1000[m/s]..=1400[m/s] } source "cold plate datasheet",
                              fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "TEMA closed-loop treated water" }
        -> ret: Pipe { length: 12m +/- 0.1m ~ uniform source "layout r2", d_inner: 26.6mm +/- 0.1mm ~ norm(3sigma) source "ASME B36.10 DN25 sch40",
                       roughness: 0.0015mm..=0.007mm source "new commercial steel, Moody chart range", rise: -2m source "layout r2",
                       rating: 16barg source "pipe spec r1", wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water, Wylie-Streeter table" }
        -> dry_cooler: Exchanger { dp: { rated: 8kdPa..=12kdPa, at: 0.5[L/s] } source "dry cooler datasheet",
                                   ua: { rated: 120[W/K] +/- 10% ~ norm(2sigma), valid: { flow: 0.2[L/s]..=1.0[L/s] } } source "dry cooler datasheet, water-to-air at rated fan speed", sink_capacity: 300[W/K]..=400[W/K] source "dry cooler datasheet, air side at rated fan speed",
                                   area: 2.0[m^2] source "dry cooler datasheet", heat: out -> wall,
                                   passage: { length: 1.5m, area: 4.0e-4[m^2] } source "dry cooler datasheet",
                                   fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "TEMA closed-loop treated water" }
        -> pg2: Meter { kind: .pressure_gauge, measures: .pressure, accuracy: 1% source "gauge datasheet", dp: 0kdPa..=0.1kdPa source "gauge datasheet",
                        passage: { length: 0.1m, area: 5.5e-4[m^2] } source "gauge datasheet" }
        -> res;
        rule npsh: npsh_a(res -> p1.in) - p1.npsh_r >= 1.0m;   // wc only (fluorite 3.1)
        rule fast: velocity(supply) <= 2.5[m/s];
        rule sub: subcooling(plate.out) >= 5ddegC;
        rule cv_margin: throttle.cv_required <= 0.8 * throttle.cv;
        rule not_choked: throttle.choked == false;
    }
    thermal plate_path { node die; ta -> die -> k_mech.die_to_plate -> plate.wall -> plate.ua -> primary@plate.out; }
    thermal reject { primary@dry_cooler.out -> dry_cooler.ua -> boundary.temp_amb; }

    carry instruments: Instruments role value = primary.meters();
}
```

| Idiom | WHY |
|---|---|
| `flownet name: Hydraulic(kind keys) refines <demand> { a: K { .. } -> b: K { .. } -> ..; rules }` element chain | a network is nodes and edges; the kind key picks the regolith `network<kind>` instance; the chain is the family arrow, so no element carries its own endpoints |
| `demand name: Demand over boundary.states { cool, hold, sink, flow, dp, power, surge, medium }` rows ended by `;`; `flownet .. refines <demand>` | the demand is the intent the net must meet, written before any element; `refines` puts the pair on the obligation ledger (3.6, Refinement) |
| `cool: <obligation set> [cases { .. }] at <node>` | a cuprite `temp_assumed` row is proved by the demand that cools the part, not by a hand-written check (CANON K61) |
| `hold: <obligation set> at [<nodes>]` | a proved temperature at every node of a node set proves an obligation row (hematite `part_temp`), not a hand-written check (CANON K45; `F52005 hold_nodes_incomplete`) |
| `sink: boundary.temp_amb` with a `thermal` chain ending at it and `heat: out -> wall` on an `Exchanger` | a loop's heat must leave it: the rejecting element is declared, and the energy balance is checked against it (`F52004 heat_unrejected`); `sink` is a temperature, never a heatsink part |
| `rule name: expr;` inside a `flownet` | a rule is a `require` scoped to the net's nodes; it reads no state outside the net |
| `fittings: [elbow90 * 4]` on a `Pipe` | fittings are a list of loss entries on the pipe that owns them, not elements of their own |
| `events: { name: from -> to { .. } }` in `boundary`, `over boundary.events` | discrete operating states and transients are a case dimension like `power_mode` |
| `p_kind: .gauge` plus `Pag` units and `p_ref` in `boundary` | gauge and absolute are different kinds; the reference is declared, never defaulted |
| `medium x: Medium from y { formulation, implementation, valid: { temp, p } }` | a narrowed record (3.3); properties exist only as `property_envelope` carries over the validity box |
| `passage: { length, area [, wave_speed] }` on an element | the wetted length and flow area the surge laws read are declared per element |
| `dp(a -> b)` path expression | the arrow names a path through the net; the same arrow as everywhere else |
| `thermal name { a -> b -> .. }` | a heat net reuses hematite `heat_path` conductances; the chain is the family arrow |
| `fouling: drift(a ..= b over boundary.life)` on an element | ageing is a case axis over `life` (3.6, Life and drift), not a margin hidden in a coefficient |
| `Mixer` element; one medium per subnet | media never mix implicitly; a mixer is the only element that joins two medium subnets |
| `Tank`, `Pump`, `Pipe`, `Valve`, `CheckValve`, `Exchanger`, `Exchanger2`, `Meter` typed element kinds | each element's correlation is a declared input with a validity range, not an implementation detail |

### Sugar registry

The one list of sugar forms (lithos 3.1 principle 11 (6); `R10321 sugar_core_spelling_refused` refuses the core spelling inside the territory; `lithos fmt --expand` prints the expansion; decision N14-L55). A form not listed here is not sugar: a std form with one spelling and a stated lowering (galena's `rose`/`fell`, `debounce`, the FIFO arrow; quartzite's `run .. every`, `Latest<T>`, `ema`) is a library form, and rules (2), (3) and (6) of principle 11 do not apply to it (decision N14-L72).

| Sugar | Territory | Reason | Expansion | Tier |
|---|---|---|---|---|
| `series a -> r -> b;` | a cuprite board body: a chain of two-pin parts between two nets | a path through parts in one place | `net a { .., r.<first pin> }` and `net b { r.<second pin>, .. }`, the pins in the order of the part's pinned facet (cuprite 7.21) | v0.5 |
| `bus <name>: <Proto> { .. }` | a cuprite board body: the signals of one protocol between its role-paired parts | a role-paired link in one place | one `net <name>.<signal>` per signal of the proto, members by role (cuprite 7.21) | v0.5 |
| `net x[i]: .. for i in a..=b { .. }` | a cuprite board body: nets that differ only by an index | a family over an index | the nets `x[a]` .. `x[b]`, each with its members at that index (cuprite 7.21) | v0.5 |

Up: [3. One syntax](README.md) | Prev: [3.6 Shared forms](3_6_shared_forms.md) | Next: [3.8 Decisions applied](3_8_decisions_applied.md)
