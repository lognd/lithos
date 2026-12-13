Up: [3. One syntax](README.md) | Prev: [3.6 Shared forms](3_6_shared_forms.md) | Next: [3.8 Decisions applied](3_8_decisions_applied.md)

## 3.7 Per-language idioms

Each language keeps the idioms below and nothing else; every row names its reason. Each section opens with the smallest program that is still a whole program in that language: an LED that blinks (quartzite, galena), an LED board (cuprite), a block with a pin (hematite), a chip on a heatsink (fluorite) (decision N14-L355). They are the first programs of the product specifications, which print them with the build commands and the expected report: quartzite G.0, galena 6.0, cuprite 7.19 (first board), hematite 15.0, fluorite 8.0; where a listing here and the product section differ, the product section is the checked one. The larger programs that use every idiom in the tables are quartzite s01, galena 6.11, cuprite 7.19, hematite 15.1 and fluorite 8.1. The tables list forms the first programs do not need; a row is there to say why the form exists, not to be learned first. Numbers are illustrative inputs unless a product example derives them.

### quartzite (firmware)

```quartzite
use cuprite:sensor_board@b.board_netlist as board; // the board: which pin the LED is on, which timers exist (cuprite 7.19, the board of quartzite's first programs)
policy { ..std.policy, task.deadline: period, startup.identity: check, pins.unused: pull_down }
runtime { ..board.runtime }                        // the board's stated defaults (tick, stack, idle, panic); override a key after the spread
let cause = board.reset_cause;                     // std.policy: the reset cause is read at startup (quartzite 16.2)

task blink(led: Output) {
    state on: bool = false;                        // kept between runs
    on = not on;
    led.set(on);
}
run blink(board.led) every 500ms budget 20us;      // period and CPU bound, written where the task starts
supervise root: Watchdog(board.iwdg) every 250ms startup 100ms { leaf blink; }
```

| Idiom | WHY |
|---|---|
| `?T`, `T!E`, `?T!E`, `try`, `orelse`, `\|>`, `!>`, `$` | firmware has fallible runtime values; one flat outcome type replaces return codes |
| `run t(..) every d deadline d budget c frame b;` and `<source> -> handler(..) budget c;` over `shared` storage, `queue<T, n>` and typed ports (quartzite 20, 21) | tasks are scheduled; period, deadline and CPU bound are written where the task is started; priorities are derived, never written |
| `mode <name> [entry] [safe] case <axis>.<point> { on .ev -> next; }`, `dormant [..]`, `ignore [..]` | quartzite owns `mode`; each `case` clause names the point of one board axis the mode stands for (`case pm.drive` for a cuprite `power_mode`, `case trig_mux.ext` for a program-set mux; 3.6, Case axes). `power pm.<mode>` is the retired spelling of the first |
| `supervise name: Watchdog(..) every d { leaf .. within d; }`, `on .fault -> restart(max: 3, within: 10s, then: .reset_system)` on a run line (one reaction form, `on <event> -> <action>`, quartzite 21), `alive;` in a task body | the watchdog kick is the derived conclusion of every supervised leaf, never a hand-placed call; `alive;` reports a leaf live only after it validated its inputs (`Q33107 alive_before_validation`) |
| `driver d speaks P.txn { recovery, errata over silicon_rev }` | the driver layer of a 3.6 proto; checked by BMC against the proto transactions |
| store modes on `state` (`hyst` for hysteresis, `debounce`, `ema` for an exponential moving average, `filter`, `sat` for saturation) | a Schmitt trigger or a filter is a storage rule, not a hand-written state machine |
| `within d` wall clock, `budget d` CPU bound, `lock x { }`, `atomic { }` | two bounds and two exclusion scopes need two words |
| a sensor as a take on a channel (`let vbat = board.adc1.ch(1).sense(ref: .., map: ..);`, quartzite 12.1), `runtime { ..board.runtime, k: v }`, `fn f(..) inside interrupt`, `exit to(..)` | the hardware the generated code may consume is declared, never taken; `runtime` is a record, so a board's defaults are one spread and a program writes only what it changes |
| `register NAME @ off: Type access = reset <facts>;` in a part profile | the shared register row; the fact words are `std.facts` rows, not grammar (3.6, Clauses, records and fact slots) |
| `runtime { timing: measured }` | in v0 no core has a static WCET; timing is the A5 release premise of `variant release within(..)`, never a waiver (quartzite 0.1) |
| `assert expr;` runtime check | the only language that executes; counted as a panic site (galena's `assert` is a checked property, see galena idioms) |
| `variant release within(rel_eps);`, `requires: tests [..]`, `requires: ladder [..] envelope { .. }` | the release relation is the only quartzite rung in v0 (CANON K18); release premises are written beside the variant (3.6, Relations and terms) |

### galena (HDL)

```galena
use cuprite:kit.lattice.ice40up_brk@1.board_netlist as board;   // the kit's board package: no authored board (galena 6.15)

carry interface: Interface role value {             // what the design asks of the board, by net name
    osc:  in  bool { io_standard: .lvcmos33, role: .clock },
    led0: out bool { io_standard: .lvcmos33 },
} source "ice40up_brk user guide";

fabric {
    clocks: { sys: { from: board.osc, buffer: .global } },                  // the 12 MHz oscillator itself; no PLL
    reset:  { sys_rst: { from: power_on, sync: sys, stretch: 16cycles } },
    target: lattice.ice40up@0,
}
budget { lut: 100, ff: 100, bram: 0, dsp: 0, fmax: 12MHz }

module blink(led: out bool) on sys {
    state phase: wrapping u24 = 0;                  // laps every 2^24 / 12 MHz = 1.4 s
    phase +%= 1;
    state led_r: bool = false;
    led_r = phase.as_bits()[23:23].bool();          // the top bit: 0.7 s on, 0.7 s off
    led = led_r;                                    // a pin-bound output is driven by a register (galena 6.10)
}
inst b = blink(led: board.led0);
```

| Idiom | WHY |
|---|---|
| `name#(elab args)(ports)` at a declaration and an instantiation | RTL readers know `#()` from Verilog; `<..>` is type-level only, so module and arrow parameters (`std.fifo#(T: u8, depth: 64)`, `fifo#(depth: 64)`) always use `#( )` (a module with no elaboration parameter writes no `#( )`; `#()` is `R10209 elab_list_empty`) and the parser never resolves names: an elaboration argument is tried as a type first, then as an expression, and a `<` tight after a word opens type arguments |
| `T at d` domain in a type, `module m(..) on d`, `reset_group`, `async(src)` | the clock domain is part of the type; crossings are typed and written, not inferred |
| `a -> b: fifo#(depth: N) on_full p -> c`, or a crossing node `-> q: async_fifo#(..)(reset: ..) on_full p ->`, wiring with buffer insertion, over any proto with a transfer (`proto Stream<T>` in `std.ports`) | valid/ready, skid and flags come from the arrow kind, not hand plumbing |
| `module m { model { state, action a when g { }, invariant } impl refines model map { .. } { } }` | the model's actions are the device contract quartzite drives; the impl is checked against it (3.6, Refinement) |
| `state` reads the committed value, last assignment wins | a release is a clock cycle; this one rule replaces blocking vs nonblocking |
| `bits<w>`, `u<w>`, `i<w>`, `gray<w>`, `onehot<n>`, `ecc<T>`, `clock<d>` | width and encoding are types; result width depends only on operand types |
| `fabric { clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global } }, reset: { .. }, target: .. }`, `budget { lut: .. }`, `inst` | hardware does not run; PLLs, buffers and reset trees exist only if declared; each clock and reset is a record, since it has keys and defaults (3.6, Clauses, records and fact slots) |
| `state phase: wrapping u24 = 0;`, `phase +%= 1;` | a counter that is meant to lap says so in its type; there is no `wrap` store mode (3.5) |
| `{ io_standard: .lvcmos33, drive: 8mA, role: .clock }` on `Interface` port fields, `over board.<axis>.<point>` after it | galena states electrical demands; cuprite owns pins and banks; a field that exists only for one card or build names the case |
| `?T` valid-qualified data, `T!E` ECC/parity/framing | same outcome types as quartzite; `fifo.push(x) orelse drop(..)` replaces an ignored full flag |
| `p: out P` takes a proto's faces as written, `p: P` takes them flipped; `transfer(x: T) when g` names the transaction | one proto declaration serves both ends; direction is a port fact (galena 6.3) |
| `impl todo;` | an unwritten body compiles to a stub; consumers see the declared ports at grade `contract`, and release refuses it (`G70105 todo_at_release`) |
| `mem m: mem<T, n> { kind: .., read_latency: .., ports: [..], read_during_write: .old \| .new \| .refused }` | read-during-write has no default; the target kit maps the memory (galena 6.3) |
| pipelined modules: `module .. latency n ii m depth <= <n>levels`, stage index `x @ k` (the head `pipe` is retired; a pipeline is a module flavour, galena 6.6) | stages are written; a register sits at each stage boundary and retiming is an opt-in `#[galena.retime]` directive |
| `buffer: .global \| .regional(near: <signal>)` on a fabric clock | clock buffers are declared hardware like PLLs; `near` names a board signal and cuprite resolves the bank, so galena never writes a bank number |
| `paddr<-a` inside a `wave` literal | the data lane takes its value from the transaction argument `a`; it is wave-string syntax, not an expression operator, and unrelated to `->` and `<->` (3.6, Waves) |
| `assert`, `cover` in an impl body (immediate); `assume` only in property blocks (`G20402 assume_in_impl`) | galena checks immediate properties by simulation and BMC; an assumption belongs to the environment, never the implementation |
| a proto port passed whole, `inst bridge = std.uart_regbridge#(map: soc)(link: uart.link)` | the byte-stream port of a std IP block is a proto port, passed as one value rather than as its wires |
| `require multicycle(a -> b, 2cycles) when g;` | a multicycle path is a claim the compiler proves before it emits the constraint, so it is a `require` (the head `relax` is retired) |
| `data @ 0x10: u8 wo = 0x00 commit at <event> [group g];` in a `regmap` | the shared register row (3.6), the same order quartzite reads the map in; `commit at` is the only coherence word; the holding register is derived, never authored (CANON K25) |

### cuprite (electrical)

```cuprite
use lib.generic.led_green_0603 as led_green;
use lib.generic.hdr_2p;

board blink rev a {
    boundary { temp_amb: 0degC..=40degC source "desk use" }   // required: the band every rating is read over
    derating: none;                                            // required: none, or a policy package
    layout: none source "breadboard build";                    // required: where the layout is, or that there is none (cuprite 7.14)
    power_mode on { }                                          // required: at least one mode

    port j1: Power.dc.in on hdr_2p.plug(2) {
        v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=100mA, z_src: 0.1ohm..=1ohm,
        transient: none(because: "bench supply on a lead shorter than 1 m"),
        pins { vin: 1, gnd: 2 },
    } source "bench supply label and lead, authored"           // one source after the brace covers every field
    part r1: generic.resistor { r: 330ohm +/- 5%, size: 0603 }   // a spec, not yet a bought part: grade sketch
    part d1: led_green;

    rail v5 from j1.vin { r1.p1 }
    net led_a: analog { r1.p2, d1.a }
    ref gnd: ground { j1.gnd, d1.k }                           // no implicit ground

    testpoint tp_v5: Probe { net: v5, class: .pad, side: .top }
    testpoint tp_gnd: Probe { ..tp_v5, net: gnd }              // a spread: the same probe on another net

    require led_current: d1.i <= 15mA;
}
```

| Idiom | WHY |
|---|---|
| `board name rev b { }` | the revision is part of the subject (`cuprite:sensor_board@b`, CANON K1) and belongs in the header |
| `net`, `rail x from src`, `ref g: ground { }`, `unused { .. }: nc;` set blocks; `pin as function` | a netlist is membership; nets join only by reference, never by name spelling |
| `series v3v3 -> r_led -> led_a -> d1(a, k) -> gnd;` (v0.5, cuprite 7.21) | a two-terminal part between two declared nets is a placement, not two memberships; it expands to the named nets of v0 before the carry is built, and its exclusive territory (`R10321 sugar_core_spelling_refused`, fix-it from the compiler) keeps one spelling |
| `bus i2c_main: I2c { controller: mcu.i2c1(..), target: u5.i2c(..) };` (v0.5, cuprite 7.21) | one proto group is one statement; it derives one net per proto signal (`i2c_main.sda`), so a pairing error is named by role (`C53113 bus_role_unpaired`) |
| `net g_h[i]: push_pull for i in 0..=2 { drv.gate_hi_out[i], q[2*i].g }` (v0.5, cuprite 7.21) | an indexed family is written once; the carry holds `g_h[0]` .. `g_h[2]`, so every hash and message sees the expanded names |
| `part ref: facet { value fields }` | the part is the typed noun; electrical facts come from the facet, values from the body |
| `power_mode name { part: state }`, `never_both(..)` | the case space is enumerated, never inferred from topology |
| `axis cells: [s13, s16] { jp1.pos: [closed, open], jp2.pos: [closed, open] }`, `axis card: [none, ram, av_out] on j_exp;`, facet `states: { pos: [a, b], set_by: .user }` | a design-level choice (a jumper set, the card in a slot, a build variant) is one named axis that gangs the part states behind it; ungoverned part states multiply, capped by `cases.max` (cuprite 7.4; 3.6, Case axes) |
| `parasitic net { c: lo..=hi }` | a missing parasitic is a missing fact, not a default |
| `net x: strap { }` net type | a pin sampled once at reset (boot mode, address select) is held by a resistor and never driven afterwards; ERC checks it as a strap, not a floating input |
| `pcb_intent { }` with `net_class`, `length_group` members | layout constraints live beside the netlist they constrain (cuprite 7.14) |
| `board`, `harness`, `system` siblings; `port` at edges, nets inside; `mate a.j1 <-> b.p3;` (or labelled `mate m1: a.j1 <-> b.p3;`, naming `system_mech.mates.m1`) in `system` only | the connector edge is declared once; hematite binds its mechanical projection through `system_mech` |
| reference layer: `ref`, `bond a -> b at x`, `terminate s at p -> r`, `barrier` | grounding, shielding and isolation are declared edges, not net-name conventions (cuprite 7.7) |
| `over mating`, `over silicon_rev`, `over <axis>` beside `over power_mode` | connector states, silicon revisions and declared axes are case axes read with one quantifier; `silicon_rev` comes from the part facet |
| `slot`, `cable`, `route c1.red: ..`, `terminate`, `spare c1.pair2;` | a connector bundle, a cable facet and its conductors are declared edges; a spare conductor is stated (cuprite 7.2) |
| `assume(reference_loop, because: "..", expires: "..");` | a ground loop is a declared, waived fact, never silent (cuprite 7.7) |
| `testpoint`, `net x .. assumed(net_unreachable, because: "..", expires: "..")`, `connector j2: tc2030 { }` | design for test is part of the netlist; a net no test can reach is stated with a reason and an expiry (cuprite 7.15) |
| `bringup`, `step`, `boot <part> { mode: strap(..) -> .flash, loaded_by: host(..), reset: .., done: .., debug: .. }`, `unused u2: analog;` | bring-up order and pin disposition are declared, not left to a note (cuprite 7.15) |
| `part n: Supply { }`, `select`, `any_of(set)` | a power source not yet chosen is a `Supply`, a part not yet chosen is `generic.<class>` or a `select` query; the instance grades `sketch` until picked (cuprite 7.12) |
| `arbitrated_by`, `assumed(floating_ok, because: "..", expires: "..")`, `capacity`, `inrush: .. over ..`, `surge: { level, duration, z_src } source ..`, `pins { role: n }` | port and net facts the ERC reads: who may drive, which float is intended (a counted E2 waiver on the input, not a fact), cell capacity, inrush and surge envelopes, role-to-position map (cuprite 7.5, 7.6, 7.9) |
| board obligation rows, all `require <row_kind> [<subject>]: <claim> ..;`: `require hard_fault: off(bridge_a) within 8ms ..`, `require heartbeat: beats(..) ..`, `require duty_max: <= ..`, `require progress <name>: on <obs> within <d>`, `require drive_limit <port>: <band> ..`, `require part_temp <part>: <= <limit> [ref .pad \| ref .junction] source ".."`, `require dead_time: ..` | each is one `Obligation@1` row other products prove; the row-kind set is closed and registered, and none is its own head (3.6, Obligations; CANON K1, K8) |
| `mech { }` | the board's mechanical facts hematite reads as `board_mech` (cuprite 7.3) |
| `proves [..] over {..}`, `rule`/`per`/`why` | a model row states what it proves and over which case set; a rule row carries its source and reason (cuprite 7.8, 7.9, 7.11) |
| `pin as af active_low` | the alternate function and polarity are written on the membership line, not in a comment |

### hematite (mechanical)

```hematite
use shop.example.materials as mat assumed;      // rows at origin .assumed: each row read is one counted waiver
use shop.example.process as acme;
use std.tol.iso;                                 // ISO 286 / ISO 2768 rows, origin .handbook

policy { ..std.policy, waivers: 1 }

assembly first {
    boundary {
        temp_op: -20degC..=60degC source "product spec 2.1",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;

    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        cte: 22.5[ppm/K]..=24.0[ppm/K] basis .min_spec,
        density: 2.66[g/cm^3]..=2.72[g/cm^3] basis .min_spec } source "shop row r2 (assumed)"

    part brk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bottom: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum top: Plane { parallel: bottom, dist(bottom): +12mm +/- 0.1mm, normal: z }
        datum bore: Axis { perpendicular: bottom, pos: x = 20mm, pos: y = 15mm, d: 10mm +/- H7, made_by: .ream }
        body: block(on: bottom, size: [40mm, 30mm, 12mm]) - cylinder(axis: bore, between: [bottom, top]) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 10mm +/- f7 }
        body: cylinder(axis: shank, l: 30mm) on skeleton;
    }

    fit pin_in_bore: Clearance over boundary.temp_op { hole: brk.bore, shaft: pin.shank }
    mate pin_brk: Pinned { a: pin.shank, b: brk.bore, fit: pin_in_bore, paths: none }

    check pin_fit: fit(pin_in_bore) {
        require runs_free: c_min >= 0.005mm over boundary.temp_op;
        require not_sloppy: c_max <= 0.050mm over boundary.temp_op;
    }
    check brk_mass: mass(brk) { require light: mass.wc.hi <= 40g; }
}
```

| Idiom | WHY |
|---|---|
| `boundary { }` record, one per assembly | the only home of environmental truth; nothing environmental has a default |
| `datum name: Plane \| Axis \| Point { relations }` on a part skeleton; `body: .. on skeleton` | identity is authored (datums), geometry is evidence (bodies, CANON K40); a late kernel edit renumbers faces and nothing breaks |
| `mate name: Kind { a, b, fasteners \| bearing, paths: [..], contact: { } }`; `mate m = sys.mates.<m> as Connector { paths: [..] }` | a mate is a typed edge between datums of two parts; `paths:` lists which analyses (stack, load, heat) cross it; connector mates come from the cuprite system |
| `d +/- H7` with an ISO 286 class as the tolerance | the class is a named bound; same `+/-`, no second fit syntax |
| `stack name = gap(a, b) along axis in frame through [m1, m2];` | a stack is a query over the mate graph; the `Band` gives both bounds for free |
| `edge`, `keepout`, `keepin`, `route`, `heat_path p = die_pad -> conduct(lug, ..) -> lug_plate;`, `view section(..)` | edge claims, keep-out and keep-in volumes, cable paths and heat chains are declared against datums and checked on import |
| `process: any_of(..)` over capability rows | manufacturing bounds the design, it does not author it; the intersection of what every listed process holds |
| `basis .b_basis \| .a_basis \| .s_basis \| .min_spec`, `rfs \| mmc \| lmc`, `tolerancing:`, `general_tolerance:` as required record keys | a strength without a basis or a dimension without a class is an error (`H50301 allowable_without_basis`, `H50201 tolerancing_missing`) |
| `check name: kind(args) { method keys, require ...; }` | method words (mean-stress, load factor) are inputs of the check, not std numbers |
| `require part_temp <part>: <band> proved_by fluorite:<system> source "..";` | a part temperature someone else must prove is one `Obligation@1` row, the row kind cuprite uses for a board part (CANON K45) |
| `carry mech_intent: MechIntent role value { .. }` | what the mechanics asks of the board, authored with `computed_from: []` (CANON K44) |
| `+/- auto` on a hematite dimension (v0.5) | a tolerance allocation graded `allocated`; accepted as literal tolerances before release |

### fluorite (fluids and thermal)

```fluorite
system chip_check {
    boundary {
        temp_amb: 0degC..=40degC source "room spec r1",
        states: [on],
    }
    demand keep: Demand over boundary.states {
        hold: <= 85degC at chip;                     // what must hold: no source, it is not a fact about the world
        sink: boundary.temp_amb;                     // the temperature that takes the heat, not a heatsink part
    }
    thermal path refines keep {
        node chip { q: 0W..=5W source "regulator datasheet, worst-case dissipation" };
        chip -> r(1.8[K/W]..=2.4[K/W] source "heatsink datasheet, natural convection") -> boundary.temp_amb;
    }
}
```

| Idiom | WHY |
|---|---|
| `flownet name: Hydraulic(kind keys) refines <demand> { a: K { .. } -> b: K { .. } -> ..; require rows }` element chain | a network is nodes and edges; the kind key picks the regolith `network<kind>` instance; the chain is the family arrow, so no element carries its own endpoints |
| `demand name: Demand over boundary.states { cool, hold, sink, flow, dp, power, surge, medium }` rows ended by `;`; `flownet .. refines <demand>` | the demand is the intent the net must meet, written before any element; `refines` puts the pair on the obligation ledger (3.6, Refinement) |
| `cool: <obligation set> at <node>`, with `case: <set>.<mode>` on each `boundary` state | a cuprite `part_temp` row is proved by the demand that cools the part, not by a hand-written check (CANON K61); which power mode a state stands for is said once, on the state (3.6, Case axes) |
| `hold: <obligation set> at [<nodes>]` | a proved temperature at every node of a node set proves an obligation row (hematite `part_temp`), not a hand-written check (CANON K45; `F52005 hold_nodes_incomplete`) |
| `sink: boundary.temp_amb` with a `thermal` chain ending at it and `heat: out -> wall` on an `Exchanger` | a loop's heat must leave it: the rejecting element is declared, and the energy balance is checked against it (`F52004 heat_unrejected`); `sink` is a temperature, never a heatsink part |
| `require name: expr;` inside a `flownet` (`require fast: velocity(supply) <= 2.5[m/s];`) | a net's own limit is a `require` scoped to the net's nodes by where it stands; it reads no state outside the net. The head `rule` is retired: it said nothing position does not |
| `chip -> r(1.8[K/W]..=2.4[K/W]) -> sink` beside `g(..[W/K])` | datasheets print K/W; the compiler inverts with outward rounding, so the hand inversion is not an error source |
| `-> ret: Pipe { ..supply, rise: -2m }`, `-> pg1: Meter { .. } source "gauge datasheet"` | a twin element is a spread of its sibling, and one `source` after the brace covers the fields of one datasheet (3.6, Provenance) |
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
