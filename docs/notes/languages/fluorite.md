# fluorite -- a plain account for its owner

Status: current

Source: the normative spec [docs/spec/fluorite/](../../spec/fluorite/README.md) (v22), read-only.
Section numbers below are fluorite sections unless prefixed (`lithos 14.6`, `CANON Kn`).
Sibling account: [hematite.md](hematite.md). Up: [agent brief](../agent_brief.md).

## 1. What it is for

fluorite (`.flu`, compiler `flu`) is the lithos language for heat and flow (1.1). You write two
things:

- **a `demand`**: what a cooling or fluid system must do. Its rows are bounds, never target
  values.
- **an implementation that `refines` the demand**: a `flownet` (a closed chain of elements from
  a `Tank` back to itself) or a `thermal` net (nodes and sourced conductance edges that end at a
  sink).

Every number is a band with a `source`. Nothing environmental is defaulted, including ambient,
barometric pressure, fouling and correlation ranges (2.5).

Its main job in the family is to prove other products' temperature assumptions. Cuprite says a
part runs at or below some temperature (`temp_assumed`), and hematite says a part stays inside a
band (`part_temp`). fluorite proves those rows and returns `Proof@1 thermal_intent` (1.2,
3.4, 3.5). It never iterates against another language: every physical loop is broken by an
authored intent (CANON K36). A system with only a `thermal` net and no `flownet` is the legal
v0 form for air cooling (1.2).

## 2. Small example

This is spec 8.0 (part 2), verbatim: the smallest system, with no imports. I checked it by hand
against the EBNF in 5.1; no parser has run on it.

```fluorite
system chip_check {
    boundary {
        temp_amb: 0degC..=40degC source "room spec r1",
        states: [on],
    }
    demand keep: Demand over boundary.states {
        hold: <= 85degC at chip;
        sink: boundary.temp_amb;
    }
    thermal path refines keep {
        node chip { q: 0W..=5W source "regulator datasheet, worst-case dissipation" };
        chip -> g(0.4166[W/K]..=0.5556[W/K] source "heatsink datasheet: 1.8..2.4 K/W, natural convection") -> boundary.temp_amb;
    }
}
```

The expected row, from 8.0, is
`keep.hold  proved [assumed: authored]  chip 52.1degC <= 85degC (on, temp_amb 40degC)`.
That is 40 + 5 / 0.4166 = 52.002, rounded outward to 52.1.

The spec lists one edit per diagnostic (8.0, Edits):
- writing the datasheet figure in K/W instead of W/K gives `R25301 kind_mismatch`;
- `hold: <= 50degC` gives `F52001 demand_counterexample`, with the witness corner;
- deleting the edge gives `F51401 thermal_chain_unsunk`;
- deleting a `source` gives `F52502 field_unsourced`.

To run it: `lithos init`, then `lithos init --member cool --product fluorite`, then save the
file as `cool/chip_check.flu` and run `lithos check`.

## 3. Main constructs (2.1-2.7, 5.1)

- `system <name> { boundary; medium*; demand+; (flownet | thermal | Exchanger2)+; carry*; test* }`.
  A file holds exactly one system (`file := use_decl* system_decl`).
- `boundary { .. }`: `p_ref`, `temp_amb`, `states: [..]`, `events: { .. }`, `life`,
  `sinks: { .. }`, `absorbed_flux`, and continuous axes such as a pump speed. It can also be
  read whole from a pinned `std.sites` row with `boundary from ..`.
- `medium <m>: Medium from <alias> { formulation, implementation: coolprop("6.6.0") | table(..),
  valid: { temp, p } }`. Properties arrive only as a `PropertyEnvelope@1` carry from a producer,
  and are never interpolated (2.6).
- `demand <d>: Demand over boundary.states { .. }` with rows `cool`, `hold`, `sink`, `flow`, `dp`,
  `power`, `surge` and `medium` (3.1). Restating a limit that another product owns gives
  `F51102 limit_restated`.
- `flownet <n>: Hydraulic(medium: m, p_kind: .gauge | .absolute) refines <d> { chain; rule*; }`.
  The element kinds are `Tank`, `Pipe` (Colebrook, fittings, `rise`), `Valve`, `CheckValve`,
  `Pump` (a package band or `sizing:`), `Exchanger`, `Exchanger2`, `Mixer` and `Meter` (2.2).
  Parallel branches are written `[a, b]`, and junctions as `Join`/`Split`.
- `thermal <t> refines <d> { node ..; chain; }`. Edges are `g(..)`, `convect(..)` and
  `radiate(..)`, plus hematite `Conductances@1` paths (`k.<path>`), exchanger `ua` and
  `<part>.theta_jp`. Sources are imported obligation sets (`ta`, `ta.u1`, `ta.rest`) or an
  authored `q` (2.4).
- Waivers: `assumed(<slug>, because: "..", expires: "..")`. Each one counts against the
  workspace ceiling (2.9).
- Carries: `thermal_result`, `pressure_envelope` and `surge_cases` are exported implicitly;
  `carry p1.dynamics` is declared (5.1, 6.1).

## 4. What it checks and produces

Each demand row is proved by box inclusion over every combination of state, `life` corner,
`temp_amb` corner and speed corner (2.7, 3.1). The rows are checked by:
- hydraulic rules: Colebrook, valve sizing and choking, NPSH, elevation closure, direction words,
  single-cycle operating point;
- thermal rules: interval linear solve with a merge hull, box widening, linearised radiation;
- the energy rule, no-flow `holds_for` RC bounds, and surge for valve closure (3.2-3.8).

Structural refusals include `F50204 chain_open`, `F50303 phase_kind_mismatch`,
`F51405 sink_path_unguaranteed`, `F51408 coupling_undeclared` and
`R25901 outside_validity_domain`. Section 7.1 has about 54 `F` codes. fluorite also emits
`C53904 thermal_intent_refuted` and `H52401 part_temp_refuted` on behalf of cuprite and
hematite.

Outcomes are `proved`, `proved(bound)`, `proved(affinity)`, `refuted(<state>, <box>)` with a
witness corner, or `unproved:<reason>` from a closed list (2.9). Exports:
- `Proof@1 thermal_intent` rows,
- `ThermalResult@1`, `PressureEnvelope@1`, `SurgeCases@1`, `Instruments@1`,
- pump `Dynamics@1` (for cuprite) and the `speed_sync` row (for quartzite),
- views: `loop`, `curve`, `heat`, `graph`, `walk`, `inspect`, plus `lithos why` (2.8).

## 5. Third-party dependencies

- CoolProp 6.6.0 (MIT), linked only by the producer `feldspar-media` (`feldspar.media.envelope`).
  The compiler never links it (11.1 item 12). A missing engine line gives `M00120 engine_missing`.
- Other producers, all out of process: `feldspar.network.op_point` (parallel networks),
  `feldspar.hydraulic.trace` (MOC surge), `feldspar.thermal.trace` (RC), and later
  `feldspar.cfd.wrap`.
- Package data the compiler does not ship (11.1 item 11): `std.media`, `std.pumps` (ISO 9906
  grades), `std.fittings`, `std.valves` (IEC 60534 constants; the standard is paywalled),
  `std.meters`, `std.jedec` and `std.sites`.
- Test-only parity oracles (10): the `fluids` library (MIT), pandapipes (BSD), OpenModelica with
  the MSL Fluid library (GPL/OSMC, separate artifact), IAPWS and NIST tables, and textbook
  Joukowsky and epsilon-NTU forms.

## 6. Which release

fluorite v0 ships in toolchain **0.2** (task T28, with producers T36: `feldspar-media`,
`feldspar-trace`, `feldspar.network.op_point`; lithos 14.6, 14.3). The build order puts a
thermal-only tier first (crates 1-5, 8, 9 run example 8.2), then the liquid tier (8.1, 8.4)
(11.1).

v0 covers single-phase incompressible liquids and thermal nets. v0.5 (9) adds:
- gas media: `Fan`, `Duct`, `Grille`, `Filter`;
- psychrometrics and `electrothermal_op`;
- the Krawczyk certificate for `network_op`;
- `holds_for` bounds on junction nets;
- rated element rows with guaranteed property bounds (CUT-FL-5).

Two-phase flow and refrigerant cycles come later. CFD is never a claim source.

## 7. What is undefined, contradictory or hard to use

1. **Little can grade `proved` in v0.** Every film, exchanger and valve number is an inline fact
   (`assumed`). Every row that reads a medium property is capped at `estimated` by the envelope
   (2.10; risks R12, R14). The spec's own v0 examples all print `[assumed: ..]`. `proved` is
   reachable only by thermal-only nets and the `drive_limit` row, and only if sourced package
   rows replace the inline numbers.
2. **No forced-air cooling in v0.** Fans and ducts are v0.5. A fan-cooled heatsink can be written
   only as `convect(.., valid: { airflow: boundary.<axis> })`. That airflow is a sourced
   hypothesis that nothing verifies (2.4, 9), so the most common electronics case rests on an
   unchecked number.
3. **It depends on hematite exporting `.lower` bounds.** Most real hematite heat paths export
   `bound: .upper` (hematite 5.7, one-column rule), and `cool` rows that read them stay
   `estimated` or unproved until `identify` narrows them (R6, `F51406 conductance_not_lower`).
   hematite publishes no lateral board path, so `F51408 coupling_undeclared` is usually closed by a
   `thermally_isolated` waiver rather than an edge (R13).
4. **Known soundness and precision gaps** (KNOWN_GAPS_r51 section 1):
   - a loop-bound refutation uses the 3.7 parallel-flow model, so a counterflow rejector near
     its limit can be refuted although its real arrangement would pass;
   - on a refuted row, an input that does not move the refuted value leaves the witness box open;
   - 2.7 does not itself name `C53905 thermal_intent_unproved` (only 8.1 and CANON K3 do).
5. **Transients are thin.** No surge law proves a pump trip. That needs a `trace` producer,
   graded `estimated`, and a hematite strength row over a traced surge entry never releases
   (3.8, R4). `holds_for` bounds work only for series chains (R5). A duty cycle cannot be credited
   with thermal mass (1.3).
6. **Grammar oddities:**
   - the `cool`/`hold` productions admit a `[bound]` that is always refused as
     `F51102 limit_restated` (5.1);
   - an authored `hold` lower bound can never be refuted, only `unproved: bound(<row>)` (3.1);
   - one system per file.
7. **Migration is manual.** There is no importer and no FMU export in v0 or v0.5 (1.4, R11), so
   every number from an existing loop or thermal model must be retyped with its source.
   Placeholder sources such as `"tbd"` still pass `F52502 field_unsourced` (R10).
8. **One open registry value.** `transition_re` is a fluorite registry value with a source (2.2,
   N14-L326, open_questions A19).
9. **Material mismatches go unchecked in v0.** `H51601 material_row_split` is v0.5 because no
   fluorite v0 carry records a material row (hematite 11.9), so a material mismatch between the
   two products is not caught.
