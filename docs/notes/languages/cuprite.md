# cuprite -- a plain account for its owner

Status: current

Source of truth: the normative spec under [docs/spec/cuprite](../../spec/cuprite/README.md) (sections cited as 7.x) and the
shared lithos chapters it leans on. Nothing here is normative; where this note and the spec differ, the spec wins.
Conformance files and Rust code were not used as authority. Anything I had to infer is marked **[guess]**.

## 1. What it is for

cuprite is the lithos language for electronics: circuit boards, the cables between them, and the system they form
(7.2). It replaces the schematic drawing with text that states *claims* about a board, and a compiler that tries to
*prove* each claim from datasheet facts (7.1).

Words used below:
- **facet** -- one part's datasheet facts, typed, in a `.cupp` file; every number is a range with a page locator (7.3b).
- **band** -- a range of values `lo..=hi` with a unit; the compiler checks the whole range, never a typical value.
- **net** -- a set of pins joined by copper; **rail** -- a power net with exactly one source; **ground** -- a reference net.
- **port** -- a board edge (a connector that brings power or a bus in) of a standard kind called a *proto* (7.6).
- **obligation** -- a claim the board must prove; outcomes are *proved*, *refuted* (error with a witness) or
  *unproved: <missing fact>* (7.18).
- **case space** -- every combination of power mode, rail state (off, ramping, on), temperature/tolerance corner,
  connector mated or not, silicon revision and supply event; every obligation is checked at every point (7.4).
- **carry** -- a typed, hashed output file another lithos product reads (firmware, FPGA, mechanics, thermal).
- **grade** -- how strong a proof is: `proved` > `estimated` > `assumed` > `sketch`; release refuses `sketch` (7.12).
- **ERC** -- electrical rules check; in cuprite a fixed list of obligations E1..E26, not a severity table (7.5).

What it buys you: no "it was only a warning" (there is no warning tier), no typical values in a proof, no label that
silently joins two nets, no hand-mirrored harness pinout, back-powering through clamp diodes caught as a refuted
pin-voltage check, and one netlist that firmware and FPGA read instead of restating pins and addresses (7.1).
What you give up: the schematic is a derived picture, not the source; no layout, placement or routing ever (7.21).

## 2. A small complete example

A 5 V header, a 3.3 V linear regulator, an LED. It combines the first board of 7.19 with the USB-C sink of 7.6 and
uses only fixture facets printed in 7.3b (`hdr_2p`, `ldo_3v3_150ma`, `led_green_0603`).

```cuprite
use lib.generic.hdr_2p;                                   // 7.19 first board
use lib.generic.led_green_0603 as led_green;              // 7.19 first board
use lib.example.ldo_3v3_150ma as ldo;                     // [guess] path: 7.3b "What ships" puts it in lib.example

board led3v3 rev a {                                      // 7.3a board_decl
    ambient { temp: 0degC..=40degC source "desk use" }    // required (C53110)
    derating: none;                                       // required; none is legal
    power_mode on { u1: on }                              // u1 has states on/off, so it must be mapped (7.3a)

    port j1: Power.dc.in on hdr_2p.plug(2) {              // 7.19
        v_oc: 4.75Vdc..=5.25Vdc source "supply label",
        i: 0mA..=100mA source "authored allowance",
        z_src: 0.1ohm..=1ohm source "supply and lead, authored",
        transient: none(because: "bench supply on a short lead"),
        pins { vin: 1, gnd: 2 },
    }
    part u1: ldo;
    part c_in: generic.capacitor { c: 1uF.tol(-20%, +10%) ~ uniform, dielectric: .x7r, size: 0603 }
    part c_out: generic.capacitor { c: 4.7uF +/- 10%, dielectric: .x7r, esr: <= 50mohm, v: 0V..=10V, size: 0805 } source "spec"  // 7.6 form
    part r1: generic.resistor { r: 150ohm +/- 5%, size: 0603 }
    part d1: led_green;

    rail v5 from j1.vin { u1.in, u1.en, c_in.p1 }         // en on the input rail, as in 7.6
    rail v3v3 from u1.out { c_out.p1, r1.p1 }             // a regulator's power_out pin is a rail source (7.3)
    net led_a: analog { r1.p2, d1.a }                     // passive pins only: analog
    ground gnd { j1.gnd, u1.gnd, c_in.p2, c_out.p2, d1.k }
    no_connect { u1.nc }                                  // 7.6 does the same

    testpoint tp_v5: Probe { net: v5, class: .pad, side: .top }      // E15: every rail and ground probed
    testpoint tp_3v3: Probe { net: v3v3, class: .pad, side: .top }
    testpoint tp_gnd: Probe { net: gnd, class: .pad, side: .top }

    require led_current: d1.i <= 15mA;                    // 7.3 readable quantities: <part>.i
    require budget: v3v3.i_load <= u1.out.i_max over power_mode;     // 7.19 sensor board
}
```

What `lithos check` should say [guess: my arithmetic from the facet bands, not a spec figure]: `led_current` proved
at about 10 mA worst case (3.366 V max out, 142.5 ohm min, LED forward drop from the PWL row), grade `sketch` because
`r1` is a generic spec; the regulator's output-capacitor window `unproved: missing_fact c_out.bias_curve` until a real
capacitor is picked (7.6, 7.10); E6 on `r1` `unproved: missing_fact r1.ratings.p` (7.19). `lithos check --release`
refuses with `R26308 sketch_at_release` (generic parts) and `C53602 layout_unchecked` (no `layout:` line) (7.19).

## 3. Main constructs

| Construct | Is | Spec |
|---|---|---|
| `board name rev r { }` | the top container; needs `ambient`, `derating`, at least one `power_mode` | 7.3, 7.3a |
| `module m(p: Type) { }`, `inst x = m(..);` | a reusable sub-circuit (a schematic sheet); every parameter supplied; `proves [..] over {..}` makes it a reference design | 7.3 |
| `harness`, `system`, `mate a.j1 <-> b.p3;` | cables and the multi-board system; pin correspondence comes from the connector family's mate table, never typed | 7.2 |
| `part ref: facet { values }` | a placed part; `generic.<class> { .. }` is a spec without a bought part; `Supply { v, i }` is a source with no part yet; `select .. where .. from vendor@date` and `any_of(..)` pick from pinned supplier data | 7.3, 7.12 |
| `net n: push_pull \| open_drain \| analog \| strap { .. }` | pins joined by copper; the net type is checked against the drivers on it | 7.3 |
| `rail n from src { .. }`, `ground g { .. }` | power net with one source (diode-OR is the one v0 exception); grounds join only by `bond` or a `net_tie` part | 7.3, 7.7 |
| `u2.pb9 as i2c1.sda` | pin function from the facet's mux table (`af`); firmware reads it, never restates it | 7.3 |
| `safe(off: low)` trailer | net must be at its off level before any firmware runs (`firmware_absent`) | 7.3 |
| `boot { mode, debug, reset }`, `identity: ..` | how the MCU starts; how firmware tells revisions apart | 7.3 |
| `testpoint`, `connector`, `bringup { }` | test access; the bring-up plan is derived | 7.15 |
| `require name: <claim> [over <axis>] [proved_by <subject>];` | an authored claim; may be proved by another product (firmware proves `never_both(..)`) | 7.3, 7.11 |
| `assume(slug, because:, expires:)` / `assumed(..)` | the only escape: a counted, expiring, per-site waiver; never on an `abs_max` refutation | 7.1, 7.18 |
| motor-drive rows: `bridge`, `chopper`, `sense_chain`, `hard_fault`, `heartbeat`, `duty_max`, `progress`, `dead_time`, `drive_limit`, `temp_assumed` | a large sub-language for motor controllers; rows that firmware or thermal tools must prove | 7.3, 7.5 |
| `plant p: Plant<s> side plant { .. }` | the board's electrical/electromechanical model, composing mechanics and fluid models by name | 7.13 |
| `mech { }`, `layout: kicad_pcb(..)` | mechanical facts for hematite; where the KiCad layout lives | 7.3, 7.20 |

## 4. Type system

- **Quantities** come from the shared core: every value has a unit and a tolerance or is a bound (`>= 1.5A`); a value
  without them is `C51401 untyped_value` (E14). Tolerances are *affine forms*: a range that remembers which named
  source it came from, so `r1/(r1+r2)` cancels the shared term instead of doubling it. `~ norm(3sigma)` adds a
  distribution so statistical claims (`at rss(3sigma)`, `yield(..)`) are allowed (7.3).
- **Voltage kinds**: `Vdc`, `Vrms`, `Vpk`, line-to-neutral, line-to-line; mixing needs `.to(kind, method)`; plain `V`
  is the kind-free form facet rows use (lithos 4.3). Impedances are bands over a frequency range.
- **Comparisons are worst-case**: `a <= b` holds only if it holds for every value in both bands (7.3).
- **Net types** (`push_pull`, `open_drain`, `analog`, `strap`) and **pin kinds** in facets (`power_in`, `power_out`,
  `ground`, `signal`, `analog`, `passive`, `nc`, `dnc`, `exposed_pad`) are what E1..E4 reason over (7.3).
- **Rail state** `off | ramping | on` per rail, plus `firmware_absent`; a pin's limits are read against its own rail's
  state, which is how back-powering is caught (7.3 "Rails, states and the lattice").
- **Grades as types**: a facet row is `sourced` only with a hashed datasheet, a page locator, a guaranteed (not
  typical) limit and a second reviewer; otherwise it is `authored` and every claim reading it grades `assumed` (7.3b).
- **Readable quantities** a `require` may name are a fixed table (`<net>.v`, `<rail>.i_load`, `<part>.i`,
  `<port>.i_draw`, `battery_life(..)`, ...); anything else is `unproved: missing_fact` (7.3).

## 5. Simulation

Three layers, from cheapest to most expensive (7.10, 7.13):
1. **Inline solve, in the compiler.** Linear DC circuit analysis in exact rational arithmetic over tolerance bands,
   with piecewise-linear (PWL) diode and pin models, every PWL region enumerated. This gives each net's voltage range
   and each part's current range per case point. Regulators are "envelope parts": output band, current limit,
   dropout, stable capacitor window -- not simulated internally. No search, no convergence aids.
2. **SPICE as a producer** (an external tool whose result is a carry, never part of the compiler). Netlist export,
   DC operating point (`dc_op`) and AC sweep (`ac_result`) are v0 via `feldspar-net`; transient `trace` is v0.5.
   Every option and convergence aid is explicit and recorded; results grade `estimated`, never `proved`.
3. **Plant model** for motor drives: `plant .. side plant` composes a winding, an averaged bridge, the bus, the sense
   chains, and other products' dynamics (`compose rotor = hematite:..#fit=2`). Each model generation is pinned by
   `#fit=n`; terms the model leaves out are declared in `unmodelled { }` with bands; a `valid { }` box bounds where it
   applies. The simulator (`lithos-sim`) runs it against firmware. Averaged rung is v0; switched and SPICE rungs v0.5.

## 6. What the compiler checks and what it produces

Checks, at every case point (7.5, 7.18): E1 every pin connected; E2 no floating inputs; E3 no driver contention and
pull-ups present; E4 one source per rail; E5 pin voltages inside `operating` and `abs_max`; E6 currents inside
ratings; E8 logic levels; E10 I2C address clashes and rise time; E12 one ground per net; E13 facet consistency; E14
typed values; E15/E16 probe access; E19/E20 bring-up observability; E25 strap levels unambiguous; E26 bridge wiring;
plus facet rules (pin-mux legality, rail groups, errata), port and mate rules, the reference layer (ground loops),
power budget and battery life per mode, supply-event rules (clamp sizing, reverse polarity, undervoltage lockout),
and the motor-drive latency rows H1..H14. Severity is fixed per code: `error`, `error, waivable` (per-site counted
waiver only) or `report` (never proves anything). A missing fact blocks release; it is never a silent pass.

Produces (7.17, 7.16, 7.20):
- carries: `board_netlist` (the canonical flat netlist, hashed and locked per revision), `pin_map`, `power_modes`,
  `supply_event`, `sense_chain.*`, `driver_config`, `plant.*`/`dynamics.*`, `board_mech`, `cable_mech`,
  `system_mech`, `test_access`, `bringup_plan`, `build_report`, and `Obligation@1` rows other products must prove;
- views: power tree, derived schematic (SVG), pinout, wiring list, signal path, references, power-up sequence;
- KiCad: `cup export kicad` writes a `.net` netlist with footprints and derived reference designators; the
  `.kicad_pcb` layout is read back and compared (connectivity, footprint ids, connector positions);
- SPICE netlist export. No Gerber, drill, pick-and-place or BOM in any tier before v1 (BOM) or ever (fab outputs).

## 7. Toolchain 0.1 versus later

Toolchain 0.1 ships `cup` at cuprite tier v0 with interchange (lithos 14.6.2 row 0.1); 0.2 adds galena, hematite,
fluorite; 0.3 picks up the most-wanted v0.5 rows; v1 rows come later (14.6.2).

| In 0.1 (cuprite v0, 7.21) | Later |
|---|---|
| boards, modules, harnesses, systems, mates, ports of the shipped protos, project `proto` | v0.5: `series`, `bus` and indexed-net authoring sugar (N14-C15) |
| facets: pins, ratings, power states, PWL models, errata, `af`, CSA/ADC/gate-driver/FET sections | v0.5: multi-source rails (charger plus battery, ORing FETs), `i_reverse` |
| ERC E1-E6, E8, E10, E12-E16, E19, E20, E25, E26; diode-OR rail | v0.5: E7 dissipation, E9, E11 FPGA banks, E17, E18, I2C pull-up lower bound |
| generic parts, `Supply`, `select`, `any_of`, `sketch` grade, `part_pick` | v0.5: copper rows, `pcb_intent`, `pcb_extract`, KiCad DRC read, `layout_check` |
| power budget and battery life; supply events (auto 12 V, 24 V packs quoted from TI SNOAA13) | v0.5: SPICE `trace`, op-amp macros, switched drive rung, facility power pack |
| sense chains, motor-drive rows, dead-time controller half, averaged plant | v0.5: driver half of dead time; v0.5 importers `cup import kicad`, `cup facet new` |
| KiCad netlist export, `.kicad_pcb` comparison, SPICE export, `dc_op`, `ac_result`, views | v1: averaged switching-converter models, IBIS signal integrity, Monte Carlo yield producer, KiCad schematic sync, BOM view, refdes scheme |
| | never: layout, placement, routing, Gerber/ODB++/drill/pick-and-place, IC design |

7.21 also lists about 40 named failures v0 does **not** check (decoupling capacitors, crystal load capacitors,
switching-regulator duty and inductor limits, passive power ratings, fuse coordination, I2C speed mode, ESD level
against the clamp, hot-plug overshoot, CMOS inputs left floating under `unused .. : analog`), each with the interim the
author must supply by hand.

## 8. What is still undefined, contradictory or hard to use

Undefined or missing:
1. **v0 features whose prover ships in a later toolchain.** `temp_assumed` and `drive_limit` rows are v0 but only
   fluorite proves them; fluorite ships in toolchain 0.2 (14.6.2). In 0.1 every such row is `C53905
   thermal_intent_unproved` and release is refused; the only way out is deleting the rows (`thermal: unchecked`)
   (7.21, 7.18). Same for `compose` of hematite/fluorite dynamics and for the `mech { }` block, whose only reader
   (hematite) is 0.2. Slice 1 itself shows 9 such open rows (14.5.6).
2. **BLDC fixture facets are not written.** `drv8323rs`, `fet_40v_2m5` (full), `stm32g4` and three more are "not
   printed yet ... open spec work that blocks the BLDC cases" (7.3b "What ships"), yet `examples/bldc_esc` is a 0.1
   deliverable (14.6.2 T43).
3. **Kind-free `V` against `Vdc`.** Facets write `3.3V`; ports write `4.75Vdc`; lithos 4.3 says only that plain `V`
   is the form a facet may carry. How the two meet in one inline solve or comparison is not stated (`R25311 voltage_kind_mismatch` would
   refuse a kind mismatch) **[could not find the rule]**.
4. **No bound on check time.** The case space is a product of every axis; 7.4 says "This specification states no
   bound on check time" and no verb prints the case count.
5. **Lifted `off` rails, power-on-reset glitches, hot-plug overshoot, current sharing, decoupling** are all marked
   "proposed (~PHFFRPS), not decided" with no tier (7.21).
6. **Dead time** proves only the controller half; `Cdv/dt` turn-on and body-diode recovery have "no tier planned"
   (7.21), so a passing dead-time row is not a shoot-through proof.

Contradictory:
7. **Two normative grammars.** 7.3a says every production is normative; the shared PEG says it "derives every form
   for every product" (lithos 3 grammar). They disagree: 7.3a writes `correlated ";"` in `board_entry`, while 7.19
   writes `correlated { r_sda.r, r_scl.r }` with no `;` and the shared rule ends a `{ }` body at `}`.
8. **Misplaced grammar alternative.** In 7.3a the `"supply_event" "from" ..` alternative sits under `pos` (a
   connector position name), not under `port_field`, which 7.4 says is where it belongs.
9. **`C53905 thermal_intent_unproved` level.** 7.18 lists it as `error`, not waivable; slice 1 prints it "at level `report`" (14.5.6).
   Probably plain `check` vs `check --release`, but 7.18 does not say so **[guess]**.
10. **`C53602 layout_unchecked` means two things**: a board with no `layout:` line (v0) and, from v0.5, one unchecked
    `pcb_intent` row waivable per row (7.21).
11. **`drive` vs `drive_pwl`.** N14-C102 renamed the PWL output model to `drive_pwl`; 7.3, 7.5 and 7.10 still say
    "drive model", which 7.3b says must be read as `drive_pwl`.
12. 7.21's "Not checked in v0" table repeats two rows (arc-flash/SCCR; copper ampacity) with slightly different
    wording.

Hard to use:
13. **No part library and no importer in v0** (7.3, 7.3b): every part's facet is hand-typed, and a facet only reaches
    `proved` with a hashed PDF, page locators per row and a second reviewer. Until then every claim grades `assumed`.
14. **Spec density.** Single table cells in 7.3 run to several hundred words with inline decision ids; the motor-drive
    sub-language (bridges, sense chains, CU-B2 rows, plant) is most of the chapter and is hard to learn apart from
    the beginner path.
15. **Generic capacitors cannot close a regulator check**: the `c_out` window needs a bias curve no generic spec can
    state, so any regulator board stays `unproved` until a real capacitor facet exists (7.6, 7.10).
16. **Release needs a layout or an explicit `layout: none`** even for a first board (7.19), and copper is not
    checked at all in v0 (7.21).
