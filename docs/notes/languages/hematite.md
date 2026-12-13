# hematite -- a plain account for its owner

Status: current

Source: the normative spec [docs/spec/hematite/](../../spec/hematite/README.md) (v22), read-only.
Section numbers below are hematite sections unless prefixed (`lithos 14.6`, `CANON Kn`).
Sibling account: [fluorite.md](fluorite.md). Up: [agent brief](../agent_brief.md).

## 1. What it is for

hematite (`.hem`, compiler `hem`) is the lithos language for mechanical design as proof
obligations (1.1). You do not model geometry in it. You declare:

- the identity of each part as a datum skeleton (named planes, axes, points and the relations
  between them),
- tolerances as first-class bands (ISO 286 classes, position with MMC/LMC/RFS, flatness,
  perpendicularity),
- mates between parts, and
- checks: fits at temperature, stacks, fasteners, thread engagement, closed-form strength, mass,
  clearances and routes.

Every check becomes `require` rows in the shared ledger, and the regolith affine engine proves
or refutes each one over bands (2.3). Geometry comes from outside: either a STEP body that a
producer reads (`feldspar.cad.step`), or a small exact fragment of primitives and CSG (`block`,
`plate`, `cylinder`, `tube`, `lug`; 3.3, 8.1). The compiler never runs a B-rep kernel (1.3).
hematite says it is "the analysis notebook made executable" and not a CAD (1.2).

Nothing mechanical has a default (1.5, H-D5). A missing tolerancing standard, process, basis,
temperature set or `shape_tol` is refused, and the refusal names the word that fills the slot.

## 2. Small example

This is spec 15.0 (part 2), abridged: I removed the `brk_mass` check and nothing else. Every
token appears in the spec. I checked it by hand against the EBNF in 13.1; no parser has run on it.

```hematite
use shop.example.materials as mat;   // .assumed rows: each row read is one counted waiver
use shop.example.process as acme;
use std.tol.iso;                     // ISO 286 / ISO 2768 tables

assembly first {
    boundary {
        temp_op: -20degC..=60degC source "product spec 2.1",
        temp_ref: 20degC source "ISO 1",
    }
    policy { waivers: 1 }
    frame base;

    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate,
        thickness: 6.35mm..=25.4mm, valid: { temp: -50degC..=100degC },
        cte: 22.5[ppm/K]..=24.0[ppm/K] basis .min_spec source "shop row r2 (assumed)",
        density: 2.66[g/cm^3]..=2.72[g/cm^3] basis .min_spec source "shop row r2 (assumed)" }

    part brk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m,
        process: any_of(acme.cnc_3axis),
        datum bottom: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum top: Plane { parallel: bottom, dist(bottom): +12mm +/- 0.1mm, normal: z }
        datum bore: Axis { perpendicular: bottom, pos: x = 20mm, pos: y = 15mm,
                           d: 10mm +/- H7, made_by: .ream }
        body: block(on: bottom, size: [40mm, 30mm, 12mm])
              - cylinder(axis: bore, between: [bottom, top]) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m,
        process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 10mm +/- f7 }
        body: cylinder(axis: shank, l: 30mm) on skeleton;
    }

    fit pin_in_bore: Clearance over boundary.temp_op { hole: brk.bore, shaft: pin.shank }
    mate pin_brk: Pinned { a: pin.shank, b: brk.bore, fit: pin_in_bore, paths: [] }

    check pin_fit: fit(pin_in_bore) {
        require runs_free: c_min >= 0.005mm over boundary.temp_op;
        require not_sloppy: c_max <= 0.050mm over boundary.temp_op;
    }
}
```

Expected rows, copied from 15.0: `first.pin_in_bore.kind`, `first.pin_fit.runs_free` and
`first.pin_fit.not_sloppy` each print `proved [assumed: authored]` with `c.wc 0.013mm..=0.043mm`,
followed by `waivers: 1 of 1`. The grade is `assumed` because the material row has origin
`.assumed` (2.4). Changing the pin to `+/- p6` refutes the fit kind. Changing the bore to
`made_by: .drill` gives `H52101 process_cannot_hold`.

## 3. Main constructs (2.1, 13.1)

- `assembly` with exactly one `boundary { }` first. Every entry carries a `source`: `temp_op`,
  `temp_ref`, `life`, and the `load_case` records.
- `material <m>: Alloy | Polymer | Elastomer from <row>`: a narrowed `Material@1` row. Every
  allowable needs a `basis` (`.a_basis`, `.b_basis`, `.s_basis`, `.min_spec`); `typ` never
  enters a proof.
- `part <p>: Solid { head; datums; edges; body }`. File-scope parts are definitions and
  `part i = def in frame.f;` makes an instance.
- `datum`: `Plane | Axis | Point`, with relations (`parallel`, `perpendicular`, `coaxial`,
  `dist(d)`, `angle(d)`, `pos`, `pos_window`, `d`, `position`, `flatness`, `tapped`, `finish`,
  `made_by`). The datums form a DAG with no constraint solver (3.2).
- `body`: `feldspar.cad.step(..)` with `units` and `shape_tol` (optionally `bounding <csg>`), or
  a CSG of exact primitives. Datums bind to STEP faces by coincidence; there is no face-index
  identity (3.4).
- `frame`, `pose(t:, r:)`, and `frame <part>.drf from datums(..)`. Every vector has a frame (3.1).
- `mate`: `Fixed`, `Fastened`, `Pinned`, `Sliding`, `Pressed`, and `Connector` (system mates).
  `paths: [stack, load, heat]` says which queries may cross the mate (5).
- Queries: `fit`, `stack = gap(a, b) along <axis> in frame.f`, `load_path`, `heat_path`
  (exported to fluorite as `Conductances@1`, 5.7), `keepout`/`keepin`, `route`.
- `check <c>: <kind>(..) { keys; require <n>: <expr> [over ..] [at wc | at rss(k sigma)]; }`.
- Cross-product items: `part_temp` rows that fluorite proves (11.5), `dynamics` (`Dynamics@1`
  for cuprite), `carry` exports, `unmodelled` sets (CANON K34), `policy { waivers: n }`, and
  `view section | limits | characteristics | diff`.

## 4. What it checks and produces

The v0 check kinds (7, 16.1) are `fit`, `stack` (1D and linearised 3D), `clearance`,
`floating_fastener`, `fixed_fastener`, `engagement`, `static`, `buckling`, `fatigue`,
`bearing_life`, `mass`, `cutout`, `route`, `access`, `disjoint` and `edge`. The compiler also
checks the structure: datum cycles, over- and under-location, binding (`H50801 datum_unbound`,
`H51902 body_face_ambiguous`), frames, process capability (`H52101 process_cannot_hold`), and
the drawing citation (`H52501 characteristics_uncited`, `H52502 characteristics_stale`). Section
14.1 has about 65 `H` codes plus `H10001 construct_outside_tier`.

Grades (2.4). A `fit`, `stack`, `static`, `buckling`, exact-fragment `mass` or `edge` row can
grade `proved`. `fatigue` and `bearing_life` are `estimated` at best. Anything closed by FEA or
another producer is `estimated` or worse.

Outputs:
- the ledger rows,
- the binding report of each body,
- the characteristic list of each part as text and JSON with a hash (10.4),
- the carries `Conductances@1`, `MassProps@1`, `mech_intent`, `dynamics` and `joint`, and the
  `part_temp` obligation rows (11).

hematite reads `board_mech` from cuprite, and `surge_cases`, `pressure_envelope` and
`thermal_result` from fluorite (16.1).

## 5. Third-party dependencies

- OCCT (LGPL), dynamically linked by the out-of-process producer `feldspar-cad` for STEP
  reading. Manifold (Apache-2.0) for mesh booleans in `feldspar-mech` (1.3, 18).
- CalculiX (GPL binary, run as a separate process) and Code_Aster through `feldspar-fea`.
  Nothing in v0 needs FEA to prove anything (18).
- Standards data the compiler does not ship (Appendix A): ISO 286, ISO 2768, ASME Y14.5 and
  MMPDS-style allowables. The std packages hold rows transcribed by hand, and you lock them with
  `lithos update <pkg> --verified-against "<licensed edition, who, date>"` (15.0, 12.2).
- Test-only parity tools (17): CETOL or 3DCS (tester's licence), FreeCAD, SolidWorks and
  build123d STEP exporters, and the Bruhn and NASA lug memoranda.

## 6. Which release

hematite v0 ships in toolchain **0.2** (task T27, with producers T35: `feldspar-cad`, `-mech`,
`-fea`; lithos 14.6, 14.3). Toolchain 0.1 contains no hematite. Some v0.5 items arrive in 0.3:
`feldspar-tol` (Monte Carlo) and `feldspar-alloc`. The rest of v0.5 is listed in 16.1: bolted
preload, sheet bends, instruments, `twin`, patterns, variants, part packages across files, STEP
export and the AP242 PMI compare. Drawings, PMI export and `bom` are v1.

## 7. What is undefined, contradictory or hard to use

Contradictions and undefined points:

1. **`heat_path .. over <band>` is not in the grammar.** Section 5.7 and decision N14-H50 add
   `heat_path h = [..] [to d] [over <band>];`. The EBNF `heat_path_decl` (13.1) and the noun table
   (2.1) still end at `[to <datum>] ";"`, so a parser built from 13.1 refuses a decided form.
   It needs a decision row and a grammar edit.
2. **STEP reading conflicts with the licence rule.** N14-L345 says no shipped artifact may need
   a less permissive dependency at run time. `feldspar-cad` links OCCT (LGPL), so without it
   no STEP body binds. Owner question O2 in [open_questions](../open_questions.md) is still
   open. If OCCT goes, every producer-body example goes with it (15.1, 15.4, the lid of 15.5,
   15.6).
3. **The cross-product material check is v0.5.** `H51601 material_row_split` moved to v0.5
   because no fluorite v0 carry records a material row (11.9). In v0, nothing checks that
   hematite and fluorite read the same material for a part.

Gaps that make it hard to use (16.2 lists them; each one means "not checked", not "passed"):

4. **No strength proof on a STEP body.** A STEP body gives `unproved: no_section`. A
   `static`, `buckling` or `fatigue` row releases only through its inline closed form on exact
   primitives (2.4). An FEA result or test report attached as `evidence` never closes a row. For
   a real cast or machined part, you must redraw the loaded feature in primitives.
5. **Common failure modes are not checked in v0:** bolted-joint preload, bolt-group load
   sharing, part-to-part interference, stiffness and modes, vibration and shock, press-fit
   stress, profile and runout. Polymer strength is never released
   (`unproved: no_polymer_method`).
6. **The drawing check is a token match.** A release checks that the cited document contains
   `<rev>:<hash>`, not that the drawing prints the same numbers (16.2, HR14).
7. **One part in two files is copied by hand.** Nothing checks that the copies agree (no part
   packages until v0.5).
8. **Out of the box everything grades `assumed`.** Real rows need licensed tables transcribed
   and locked `--verified-against`. Example rows are `.assumed` with counted waivers (Appendix C).
9. **The heat-path bound is often `.upper`.** The one-column rule makes most real paths export
   `bound: .upper`, so fluorite takes no guaranteed supply from them (5.7; fluorite R6). The
   v0.5 spreading term would restore `.lower`.
10. **The learning load is high.** The glossary (0.5) has 30 entries before the first example,
    and grades, postures, leaf classes and method grades all show up in every report line.
