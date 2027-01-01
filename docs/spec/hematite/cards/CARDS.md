# hematite cards and conformance cases (v22)

Status: current

Two parts: (1) rationale cards for the bug classes behind hematite rules, in the B-card form (title; evidence with an issue or commit locator or a document locator; naive design; the hematite form that is refused with `<code> <slug>`; the correct form; why); (2) one conformance case per hematite diagnostic code (`H5xxxx`, and the stage-1 tier code `H10001 construct_outside_tier`), placed under the product that emits it (CANON K3). A short section 3 lists report cases for cards whose finding is a refuted ledger row rather than a code. Licence: card text CC BY 4.0, case files MIT.

Case format (fixed fields): each case is the directory `conformance/<product>/<code>_<slug>/` with `refuse/` (a minimal workspace `lithos check` must refuse with exactly the expected diagnostic), `accept/` (the same workspace with the one fix; zero diagnostics of that code; other codes only if listed in `allow`), `expect.toml` and `card.md`. The stanza below each heading is `expect.toml` verbatim; the fenced sources are the case files verbatim (`refuse/<path>` and `accept/<path>`). A `carries` block lists the fixture carries placed under `refuse/carries/` and `accept/carries/` as one `carries.toml` with these keys (`body_<part>` is a `Body@1` face table written compactly: `id` is `(surface_id, side, patch)`, `params` the surface parameters; `board_mech_<board>`, `cable_mech_<harness>`, `system_mech_<system>`, `fea_<part>`, `allocation_<name>` and `thermal_result_<system>` are the named carries, and `proofs` holds no carry, lithos 11.11; a `facet_<name>` key is the fixture part facet a mate names as `<name>@<hash>` (that `<hash>` as written, never recomputed), holding only the rows its case reads). `at` is `file:line:col` of the primary span, relative to `refuse/`. A machine reader takes every ```toml block whose first line is `# case:` as one case and the following fenced blocks titled `refuse/..` or `accept/..` as its files. Cases for v0.5 codes say so in their Rule line; they are held in the suite and enabled when the tier ships.

Fixture packages (pinned in every case workspace; values illustrative, `origin` as stated; a `<package>@<hash>` label in a source or in a carry's `material_row` (`use shop.example.materials@a3f0`) is the package's pin as written, never recomputed, and the fixture builder writes the package and its lock entry under each label a case names):
- `shop.example.materials` (`.assumed`, one counted waiver per row read): `al_6061_t6_plate` (product form `.plate`), `steel_4140_qt_bar` (`.bar`), `a36_plate` (`.plate`), `a356_t6_casting` (`.casting`), `gap_pad_r2` (`.sheet`, kind `Elastomer`).
- `shop.example.process`: `cnc_3axis` (operations `mill` IT10, `ream` IT7 `.shop_measured(cpk: 1.41, at: IT7)`, `drill` IT10..=IT12, `tap`; `min_wall` 0.5mm, `min_hole` 1.0mm; stock `[.plate, .bar]`), `cnc_lathe` (`turn` IT7; stock `[.bar, .plate]`), `laser_cut` (`laser` IT11..=IT13, `hole_comp(10mm) = -0.25mm..=-0.10mm`; stock `[.plate]`), `am_fdm` (stock `[.filament]`, `min_wall` 1.6mm), `sheet_brake` (`bend_r_min(1.5mm)` 1.5mm; stock `[.plate]`), `die_cast` (`draft_min` 1deg; stock `[.casting]`), `tig_weld` (`heat_input: true`; stock `[.plate]`), `structural` (stock `[.plate, .bar]`), `die_cut` (`die_cut` IT12; stock `[.sheet]`). Rows `.handbook` unless stated.
- `std.tol.iso` (ISO 286 and ISO 2768 rows, `.handbook`); `std.fasteners` (`iso4762.m3x6` l `5.76mm..=6.24mm`, `m3x8` `7.71mm..=8.29mm`, `m3x10` `9.71mm..=10.29mm`, M3 `head_h` maximum 3.00mm, `d_major` `2.874mm..=2.980mm`; `iso7089.m3` t `0.45mm..=0.55mm`; `nut_washer.m32`; thread rows `thread.m3` (`d` 3mm, `pitch` 0.5mm), `thread.m4`; both packages carry a verified lock entry in every case workspace); `std.bearings` (v0.5: `skf_61800` shaft class `k5`, housing `H7`).

## 1. Rationale cards

**HE-C1 -- the interface that mixed units.** *([B] NASA, Mars Climate Orbiter Mishap Investigation Board Phase I Report, 1999-11-10: thruster impulse delivered in lbf*s where N*s was expected.)*

Naive: `f: [0, 10000, 0]` with bare numbers.
hematite, refused: the type spine refuses before hematite runs -- `R25201 dimensionless_literal` (bare number).
hematite, correct: `f: [0N, 10kN, 0N] in frame.base`.
Why: every quantity carries a unit and a kind, so a mismatch cannot reach a proof.
Case: kernel suite (`conformance/lithos/`), with a hematite source.

**HE-C2 -- the late connection change that doubled a load.** *([B] NBS, NBSIR 82-2465, Investigation of the Kansas City Hyatt Regency Walkways Collapse, 1982: the hanger change "essentially doubled the load" on the box-beam connection.)*

Naive: the connection was checked before the rod was split; nobody re-ran it.
hematite, refused: the edit changes the recorded path of `p4`, so `box4_conn` is stale, re-runs and is refuted (`margin -0.45`) with the path printed; no code, a refuted row.
hematite, correct: specification section 15.3.
Why: a load path is a query over the mate graph, so an edit to the graph re-runs every claim whose path changed.
Case: report case `conformance/hematite/reports/walkway_splice/` (section 3).

**HE-C3 -- the second instrument that was set aside.** *([B] NASA, The Hubble Space Telescope Optical Systems Failure Report (Allen report), 1990.)*

Naive: two measurements disagree; the one that passes is kept.
hematite, refused: (v0.5) non-overlapping measured bands of one quantity -- `R26305 evidence_conflict`; neither measurement discharges anything.
hematite, correct: withdraw one instrument by a dated, counted waiver: `assume(evidence_withdrawn, instrument: bore_g, because: "..", expires: "..")`.
Why: a conflict is evidence that one instrument is wrong; choosing the passing one hides it.
Case: kernel suite (`conformance/lithos/`), with a hematite source.

**HE-C4 -- face ids that changed after a recompute.** *([A] FreeCAD/FreeCAD#17041 (topological naming: references to faces break after a model edit).)*

Naive: a check bound to "face 6" of the CAD body.
hematite, refused: no face index exists in source; a datum the moved geometry no longer satisfies -- `H50801 datum_unbound`.
hematite, correct: datums with `pos` or `pos_window`; the binding report prints the new face index for information.
Why: identity is the authored datum; the body is evidence checked against it.
Case: `conformance/hematite/H50801_datum_unbound/`.

**HE-C5 -- the fillet that ate a referenced face.** *([A] FreeCAD/FreeCAD#27266 (a fillet removes a face that a later feature references).)*

Naive: reference the fillet face from a later feature.
hematite, refused: `edge rim: Blend { .. }` is a claim verified against the body; a missing face -- `H51901 blend_absent`.
hematite, correct: declare the edge; let the CAD make it.
Why: hematite builds no blend, so a blend the kernel could not build shows up as a failed claim, never as a hematite operation.
Case: `conformance/hematite/H51901_blend_absent/`.

**HE-C6 -- the hole that came out undersize.** *(no external evidence cited: the magnitude comes from the shop's own capability row, never from the language.)*

Naive: a nominal 10mm hole made by laser or additive process against a 9.95mm pin.
hematite, refused: the as-made band (`hole_comp`) refutes a fit the nominal proves -- `H51903 as_made_differs`, both bands printed.
hematite, correct: `made_by:` names the operation; resize the nominal (10.2mm).
Why: the part the shop makes is the nominal plus the operation's compensation band.
Case: `conformance/hematite/H51903_as_made_differs/`.

**HE-C7 -- RSS used where a hard limit must hold.** *([B] PTC Creo EZ Tolerance Analysis documentation, statistical (RSS) analysis: stated quality-level hypotheses.)*

Naive: `require clear: gap.wc.lo >= 0mm at rss(3sigma);` on a `clearance` check.
hematite, refused: `R25407 rss_on_hard_limit` (the kernel reads the `hard_limit` flag of the `clearance` kind).
hematite, correct: worst case only; tighten the top `.sens` contributors.
Why: a statistical grade says how many assemblies fail, which a hard limit forbids.
Case: kernel suite (`conformance/lithos/`), with the specification section 15.5 source.

**HE-C8 -- a typical value in a strength check.** *([B] MMPDS basis definitions (A-basis, B-basis, S-basis): an allowable is a statistical lower bound, a typical value is not.)*

Naive: `yield_strength: 276MPa typ` from a vendor sheet.
hematite, refused: `H50301 allowable_without_basis`.
hematite, correct: `241MPa basis .b_basis source "<clause>"`.
Why: a number without a basis says nothing about how many parts are weaker.
Case: `conformance/hematite/H50301_allowable_without_basis/`.

**HE-C9 -- the fit checked at 20degC that binds cold.** *([B] ISO 1 (standard reference temperature 20degC for geometrical product specification).)*

Naive: `fit f: Clearance { hole: .., shaft: .. }` with no temperature set; aluminium hole, steel pin.
hematite, refused: `H50701 fit_without_temperature`.
hematite, correct: `over boundary.temp_op` and `temp_ref` written; the fit is proved over the band (`c_min = -0.0028mm` at -40degC with `g6`, `+0.0052mm` with `f7`).
Why: drawing dimensions hold at the reference temperature; the product runs over a band.
Case: `conformance/hematite/H50701_fit_without_temperature/`.

**HE-C10 -- the board thickness that changed upstream.** *(no external evidence: definitional.)*

Naive: the enclosure was checked against a 1.6mm board; the board owner moves to 2.4mm.
hematite, refused: once the `use` line names the new revision, `H52007 engagement_short` and refuted stacks with fix-its.
hematite, correct: specification section 15.1, third edit.
Why: `board_mech` is a hashed, product-published carry; every claim that read a changed field is re-proved by the first `check` that reads it (never `R26005 carry_stale`, lithos 10.1).
Case: `conformance/hematite/H52007_engagement_short/`.

**HE-C11 -- the screw that bottoms or strips.** *(no external evidence: definitional.)*

Naive: `m3x10` into a 5.6mm tapped depth; or no stated minimum engagement.
hematite, refused: `H52010 engagement_bottoms`; `H52007 engagement_short`; `H52013 engagement_min_missing`.
hematite, correct: a `select` over the fastener package and, where needed, a deeper `drill_depth`.
Why: engagement is a stack with two hard bounds, both stated.
Case: `conformance/hematite/H52010_engagement_bottoms/`.

**HE-C12 -- the forgotten washer.** *(no external evidence: definitional.)*

Naive: `fasteners: fast.iso4762.m3x6` only.
hematite, refused: no error is possible from geometry alone; the report case asserts that adding the washer changes the engagement band by `0.45mm..=0.55mm` and that a washer never enters the clamped-part stack.
hematite, correct: list washers after the fastener.
Why: the language can state the effect exactly even where it cannot know the intent.
Case: report case `conformance/hematite/reports/washer_engagement/` (section 3).

**HE-C13 -- the heat path that skipped the via array.** *(no external evidence: definitional.)*

Naive: a heat path starting at the pad's far side with no board term.
hematite, refused: `H52012 heat_path_skips_board`.
hematite, correct: `conduct(pcb, len: pcb.thickness, area: <pad area>, source_area: <pad area>)` before the mate.
Why: the via array is a series resistance; leaving it out overstates the lower bound fluorite relies on.
Case: `conformance/hematite/H52012_heat_path_skips_board/`.

**HE-C14 -- bulk filler conductivity used alone.** *(no external evidence: definitional; a filler's bulk conductivity excludes its two interfaces.)*

Naive: `.filler(k: 5.0[W/(m*K)])`.
hematite, refused: `H52005 contact_incomplete`.
hematite, correct: `k`, `t`, `r_contact`, or `impedance @ pressure`.
Why: the interfaces are part of the series resistance.
Case: `conformance/hematite/H52005_contact_incomplete/`.

**HE-C15 -- a mate with no projection list.** *(no external evidence: definitional.)*

Naive: `mate m: Fixed { a: .., b: .. }` crossed by a stack.
hematite, refused: `H52001 mate_paths_missing`.
hematite, correct: `paths: [stack]` (or `[]` for a placement-only mate).
Why: which analyses cross a joint is a design statement, not an inference.
Case: `conformance/hematite/H52001_mate_paths_missing/`.

**HE-C16 -- load in one frame, part in another, no pose chain.** *(no external evidence: definitional.)*

Naive: `f .. in frame.base` on a lug rooted in `frame.lug_l` with no `from .. by pose`.
hematite, refused: `R25308 frame_mismatch` (kernel).
hematite, correct: `frame lug_l from base by pose(..)`.
Why: an operator mixes two frames only through a declared pose.
Case: kernel suite (`conformance/lithos/`), with a hematite source.

**HE-C17 -- a DRF built from the toleranced feature itself.** *(no external evidence: definitional.)*

Naive: a DRF from datums a primitive placed on `hole_a` publishes, with `position:` on `hole_a`.
hematite, refused: `H51801 datum_cycle`, printed with the loop.
hematite, correct: a DRF from datums the feature does not place.
Why: measuring a feature against itself is zero by construction.
Case: `conformance/hematite/H51801_datum_cycle/`.

**HE-C18 -- ISO independency with no form control on a clearance.** *(no external evidence: definitional; the independency principle bounds form only by a written zone.)*

Naive: `tolerancing: .iso_gps(.independency)` and a bare size on a clearance.
hematite, refused: `H50202 form_unbounded_independency`.
hematite, correct: `flatness:` on the face, or `.iso_gps(.envelope)`.
Why: without the envelope reading a size says nothing about form.
Case: `conformance/hematite/H50202_form_unbounded_independency/`.

**HE-C19 -- an FEA maximum typed into a proof.** *(no external evidence: definitional.)*

Naive: `require ok: lug_fea.summary.max_vm <= 241MPa;`.
hematite, refused: `H51101 fea_in_proof`; a hand-typed `.nominal` number is the kernel's `R25413 nominal_in_proof`.
hematite, correct: `require positive: margin >= 0.0;`, closed by the inline form on the exact-primitive lug; `evidence lug_fea` MAY be added and is review evidence only (the row keeps its inline outcome and grade).
Why: FEA has no guaranteed error bound in v0.
Case: `conformance/hematite/H51101_fea_in_proof/`.

**HE-C20 -- wear ignored over life.** *(no external evidence: definitional.)*

Naive: a fit proved at delivery.
hematite, refused: with `wear: drift(0mm..=0.012mm over boundary.life)` the `not_sloppy` row is refuted at the corner `life = 2_000_000cycles, temp_op = 85degC`; no code, a refuted row.
hematite, correct: a service limit on `life`, or a harder pin row.
Why: the life axis is a case axis like temperature.
Case: report case `conformance/hematite/reports/pin_wear/` (section 3).

**HE-C21 -- a STEP exported in inches.** *(no external evidence: definitional.)*

Naive: `units: .mm` on an inch file.
hematite, refused: `H50901 step_units_mismatch`.
hematite, correct: the right `units:`.
Why: the header states its units; the request must agree.
Case: `conformance/hematite/H50901_step_units_mismatch/`.

**HE-C22 -- a contact area larger than its pad.** *(no external evidence: definitional.)*

Naive: `area: 400[mm^2]` on a 100mm^2 pad.
hematite, refused: `H52015 contact_area_exceeds_face`.
hematite, correct: at most the face area.
Why: area beyond the face carries no flux and overstates the conductance.
Case: `conformance/hematite/H52015_contact_area_exceeds_face/`.

**HE-C23 -- two stack paths, the wrong one summed.** *(no external evidence: definitional.)*

Naive: redundant mates and a stack with no pin.
hematite, refused: `H52002 stack_path_ambiguous`, both paths printed.
hematite, correct: `through [..]`.
Why: the author names the path; the compiler never picks one.
Case: `conformance/hematite/H52002_stack_path_ambiguous/`.

**HE-C24 -- a safety factor absent.** *(no external evidence: definitional.)*

Naive: a load case with no `factor`.
hematite, refused: `H51301 factor_without_source`.
hematite, correct: `factor: 1.5 source "FAR 25.303"`.
Why: a factor is a requirement with an owner.
Case: `conformance/hematite/H51301_factor_without_source/`.

## 2. Conformance cases

### H10001 construct_outside_tier (hematite)

Rule: A v0.5 or later construct (section 16.1: here `part g: Instrument`, section 10.3) in a workspace that pins hematite v0 is refused at stage 1 (parse, tier gate), never ignored (decision Q153); the accept workspace is the same assembly without it.

Bug class: a tool that silently skips a construct it does not implement reports a green run for a design whose instrument, and every band it would widen, was never read. Evidence: (no mined commit; rule from section 0.4, section 16 and decision Q153).

```toml
# case: conformance/hematite/H10001_construct_outside_tier/
schema = 1
code = "H10001"
slug = "construct_outside_tier"
emitter = "hematite"
stage = 1
[[refuse]]
at = "src/t.hem:22:13"
message_contains = ["Instrument", "v0.5", "v0"]
witness = { construct = "Instrument", tier = "v0.5" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum h: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 6mm +/- H7 ~ norm(3sigma), made_by: .ream }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: h, between: [a, b]) on skeleton;    // 10mm takes dist(a)
    }
    part g: Instrument { measures: blk.h.d, accuracy: 0.002mm, origin: .shop_measured(cpk: 1.33, n: 30, date: "2026-10-01"), expires: "2027-10-01" } source "cal cert 2291"
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum h: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 6mm +/- H7 ~ norm(3sigma), made_by: .ream }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: h, between: [a, b]) on skeleton;    // 10mm takes dist(a)
    }
}
```

### H50101 tolerance_missing (hematite)

Rule: A relation or primitive size with no tolerance on a part with no `general_tolerance` is refused; a size spanning two datums takes their relation's tolerance and is reported once, at the relation.

```toml
# case: conformance/hematite/H50101_tolerance_missing/
schema = 1
code = "H50101"
slug = "tolerance_missing"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:18:39"
message_contains = ["blk.b", "general_tolerance"]
witness = { datum = "blk.b", relation = "dist(a)" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm }
        body: block(on: a, size: [40mm +/- 0.2mm, 30mm +/- 0.2mm, 10mm]) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm +/- 0.2mm, 30mm +/- 0.2mm, 10mm]) on skeleton;
    }
}
```

### H50201 tolerancing_missing (hematite)

Rule: Every part names its tolerancing standard.

```toml
# case: conformance/hematite/H50201_tolerancing_missing/
schema = 1
code = "H50201"
slug = "tolerancing_missing"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:15:5"
message_contains = ["blk", "tolerancing: .asme_y14_5_2018"]
witness = { part = "blk" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm +/- 0.2mm, 30mm +/- 0.2mm, 10mm]) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm +/- 0.2mm, 30mm +/- 0.2mm, 10mm]) on skeleton;
    }
}
```

### H50202 form_unbounded_independency (hematite)

Rule: Under `.iso_gps(.independency)` a `clearance` check on a size datum with no written form zone reads an unbounded form.

```toml
# case: conformance/hematite/H50202_form_unbounded_independency/
schema = 1
code = "H50202"
slug = "form_unbounded_independency"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:29:17"
message_contains = ["free", "blk.bore", ".iso_gps(.independency)"]
witness = { check = "free", datum = "blk.bore" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .iso_gps(.independency) tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 10mm +/- H7, made_by: .ream }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 9.9mm +/- 0.02mm }
        body: cylinder(axis: shank, l: 10mm) on skeleton;
    }
    fit f: Clearance over boundary.temp_op { hole: blk.bore, shaft: pin.shank }
    mate slide: Sliding { a: pin.shank, b: blk.bore, fit: f, paths: [stack] }
    check free: clearance(blk.bore, pin.shank) { require gap_ok: gap.wc.lo >= 0.01mm over boundary.temp_op; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .iso_gps(.envelope) tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 10mm +/- H7, made_by: .ream }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 9.9mm +/- 0.02mm }
        body: cylinder(axis: shank, l: 10mm) on skeleton;
    }
    fit f: Clearance over boundary.temp_op { hole: blk.bore, shaft: pin.shank }
    mate slide: Sliding { a: pin.shank, b: blk.bore, fit: f, paths: [stack] }
    check free: clearance(blk.bore, pin.shank) { require gap_ok: gap.wc.lo >= 0.01mm over boundary.temp_op; }
}
```

### H50301 allowable_without_basis (hematite)

Rule: A strength read by a check carries a basis; `typ` is not a basis.

```toml
# case: conformance/hematite/H50301_allowable_without_basis/
schema = 1
code = "H50301"
slug = "allowable_without_basis"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:16:25"
message_contains = ["y", "yield_strength", ".b_basis"]
witness = { check = "y", field = "yield_strength" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 276MPa typ source "vendor sheet",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require positive: margin >= 0.0;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require positive: margin >= 0.0;
    }
}
```

### H50302 allowable_temperature_unset (hematite)

Rule: A check reading a property with several temperature rows names its temperature set.

```toml
# case: conformance/hematite/H50302_allowable_temperature_unset/
schema = 1
code = "H50302"
slug = "allowable_temperature_unset"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:31:9"
message_contains = ["al.yield_strength", "2", "over boundary.temp_op"]
witness = { check = "y", rows = 2 }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: [ { temp: -50degC..=20degC, 241MPa basis .b_basis source "shop row r2 (assumed)" },
                          { temp: 20degC..=100degC, 228MPa basis .b_basis source "shop row r2 (assumed)" } ],
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require positive: margin >= 0.0;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: [ { temp: -50degC..=20degC, 241MPa basis .b_basis source "shop row r2 (assumed)" },
                          { temp: 20degC..=100degC, 228MPa basis .b_basis source "shop row r2 (assumed)" } ],
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require positive: margin >= 0.0 over boundary.temp_op;
    }
}
```

### H50401 tolerance_class_case (hematite)

Rule: Upper case is a hole class and lower case a shaft class; the datum's fit role decides its side.

```toml
# case: conformance/hematite/H50401_tolerance_class_case/
schema = 1
code = "H50401"
slug = "tolerance_class_case"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:24:55"
message_contains = ["H7", "pin.shank", "shaft"]
witness = { datum = "pin.shank", class = "H7", side = "shaft" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 10mm +/- H7, made_by: .ream }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 10mm +/- H7 }
        body: cylinder(axis: shank, l: 10mm) on skeleton;
    }
    fit f: Clearance over boundary.temp_op { hole: blk.bore, shaft: pin.shank }
    check pin_fit: fit(f) { require runs_free: c_min >= 0.005mm over boundary.temp_op; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 10mm +/- H7, made_by: .ream }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 10mm +/- f7 }
        body: cylinder(axis: shank, l: 10mm) on skeleton;
    }
    fit f: Clearance over boundary.temp_op { hole: blk.bore, shaft: pin.shank }
    check pin_fit: fit(f) { require runs_free: c_min >= 0.005mm over boundary.temp_op; }
}
```

### H50402 tol_table_missing (hematite)

Rule: A class literal or general class resolves through the `tables` package named on `tolerancing:`.

```toml
# case: conformance/hematite/H50402_tol_table_missing/
schema = 1
code = "H50402"
slug = "tol_table_missing"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:16:54"
message_contains = [".iso2768_m", "blk", "tables std.tol.iso"]
witness = { part = "blk", class = ".iso2768_m" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

### H50501 condition_vs_heat_input (hematite)

Rule: (v0.5) A material condition covers the heat input of every listed process; the case is held in the suite and enabled when the tier ships.

```toml
# case: conformance/hematite/H50501_condition_vs_heat_input/
schema = 1
code = "H50501"
slug = "condition_vs_heat_input"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:16:112"
message_contains = ["al", ".t6", "acme.tig_weld"]
witness = { material = "al", condition = ".t6", process = "acme.tig_weld" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.tig_weld),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

### H50601 product_form_mismatch (hematite)

Rule: The material's `product_form` is in the `stock` of every listed process.

```toml
# case: conformance/hematite/H50601_product_form_mismatch/
schema = 1
code = "H50601"
slug = "product_form_mismatch"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:16:112"
message_contains = ["al", ".plate", "acme.am_fdm"]
witness = { material = "al", form = ".plate", process = "acme.am_fdm" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.am_fdm),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

### H50701 fit_without_temperature (hematite)

Rule: Every fit and every CTE-sensitive stack carries `over`, and the assembly declares `temp_ref`.

```toml
# case: conformance/hematite/H50701_fit_without_temperature/
schema = 1
code = "H50701"
slug = "fit_without_temperature"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:27:5"
message_contains = ["f", "over boundary.temp_op"]
witness = { fit = "f" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 10mm +/- H7, made_by: .ream }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 10mm +/- f7 }
        body: cylinder(axis: shank, l: 10mm) on skeleton;
    }
    fit f: Clearance { hole: blk.bore, shaft: pin.shank }
    check pin_fit: fit(f) { require runs_free: c_min >= 0.005mm over boundary.temp_op; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 10mm +/- H7, made_by: .ream }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 10mm +/- f7 }
        body: cylinder(axis: shank, l: 10mm) on skeleton;
    }
    fit f: Clearance over boundary.temp_op { hole: blk.bore, shaft: pin.shank }
    check pin_fit: fit(f) { require runs_free: c_min >= 0.005mm over boundary.temp_op; }
}
```

### H50702 isothermal_over_heat_path (hematite)

Rule: A stack or fit crossing a mate that a `heat_path` lists takes a per-part temperature map.

```toml
# case: conformance/hematite/H50702_isothermal_over_heat_path/
schema = 1
code = "H50702"
slug = "isothermal_over_heat_path"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:31:57"
message_contains = ["s", "cap_blk", "h"]
witness = { query = "s", mate = "cap_blk", heat_path = "h" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [stack, heat],
        contact: { area: 1000[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .dry(h_contact: 2000[W/(m^2*K)]..=4000[W/(m^2*K)]) } source "contact test r1" }
    heat_path h = blk.a -> conduct(blk, len: 10mm, area: 1000[mm^2], source_area: 1000[mm^2]) -> cap_blk;
    stack s = gap(blk.a, cap.top) along z in frame.base over boundary.temp_op;
    check s_chk: stack(s) { require tall: s.wc.hi <= 15.5mm; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [stack, heat],
        contact: { area: 1000[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .dry(h_contact: 2000[W/(m^2*K)]..=4000[W/(m^2*K)]) } source "contact test r1" }
    heat_path h = blk.a -> conduct(blk, len: 10mm, area: 1000[mm^2], source_area: 1000[mm^2]) -> cap_blk;
    stack s = gap(blk.a, cap.top) along z in frame.base over { blk: -20degC..=60degC, cap: -20degC..=90degC };
    check s_chk: stack(s) { require tall: s.wc.hi <= 15.5mm; }
}
```

### H50801 datum_unbound (hematite)

Rule: A datum no body face coincides with is refused; nothing is matched by nearest face.

```toml
# case: conformance/hematite/H50801_datum_unbound/
schema = 1
code = "H50801"
slug = "datum_unbound"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:18:9"
message_contains = ["blk.b", "0.02mm", "+2.000mm"]
witness = { datum = "blk.b", nearest = "s2,+,0", offset = "+2.000mm" }
[accept]
allow = []
```

refuse/carries:
```toml
body_blk = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=12mm normal=+z", area = "1200[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0mm normal=-x", area = "360[mm^2]" }, { id = "s4,+,0", type = "plane", params = "x=40mm normal=+x", area = "360[mm^2]" }, { id = "s5,-,0", type = "plane", params = "y=0mm normal=-y", area = "480[mm^2]" }, { id = "s6,+,0", type = "plane", params = "y=30mm normal=+y", area = "480[mm^2]" } ] }
```
accept/carries:
```toml
body_blk = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=12mm normal=+z", area = "1200[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0mm normal=-x", area = "360[mm^2]" }, { id = "s4,+,0", type = "plane", params = "x=40mm normal=+x", area = "360[mm^2]" }, { id = "s5,-,0", type = "plane", params = "y=0mm normal=-y", area = "480[mm^2]" }, { id = "s6,+,0", type = "plane", params = "y=30mm normal=+y", area = "480[mm^2]" } ] }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        body: feldspar.cad.step("cad/blk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +12mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        body: feldspar.cad.step("cad/blk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
}
```

### H50901 step_units_mismatch (hematite)

Rule: STEP header units equal `units:`.

```toml
# case: conformance/hematite/H50901_step_units_mismatch/
schema = 1
code = "H50901"
slug = "step_units_mismatch"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:20:49"
message_contains = ["cad/blk.step", "inch", ".mm"]
witness = { file = "cad/blk.step", header = "inch", declared = ".mm" }
[accept]
allow = []
```

refuse/carries:
```toml
body_blk = { header_units = "inch", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0in normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=0.472441in normal=+z", area = "1200[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0in normal=-x", area = "360[mm^2]" }, { id = "s4,+,0", type = "plane", params = "x=1.574803in normal=+x", area = "360[mm^2]" }, { id = "s5,-,0", type = "plane", params = "y=0in normal=-y", area = "480[mm^2]" }, { id = "s6,+,0", type = "plane", params = "y=1.181102in normal=+y", area = "480[mm^2]" } ] }
```
accept/carries:
```toml
body_blk = { header_units = "inch", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0in normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=0.472441in normal=+z", area = "1200[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0in normal=-x", area = "360[mm^2]" }, { id = "s4,+,0", type = "plane", params = "x=1.574803in normal=+x", area = "360[mm^2]" }, { id = "s5,-,0", type = "plane", params = "y=0in normal=-y", area = "480[mm^2]" }, { id = "s6,+,0", type = "plane", params = "y=1.181102in normal=+y", area = "480[mm^2]" } ] }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +12mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        body: feldspar.cad.step("cad/blk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +12mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        body: feldspar.cad.step("cad/blk.step", units: .inch, shape_tol: 0.01mm) on skeleton;
    }
}
```

### H51001 fea_unbalanced (hematite)

Rule: An `FeaResult@1` is accepted only when its reactions balance the applied loads within `repro_tol`.

```toml
# case: conformance/hematite/H51001_fea_unbalanced/
schema = 1
code = "H51001"
slug = "fea_unbalanced"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:28:5"
message_contains = ["lug_fea", "-9.2kN", "lithos derive"]
witness = { carry = "lug_fea", reactions = "[0N, -9.2kN, 0N]" }
[accept]
allow = []
```

refuse/carries:
```toml
fea_lug = { applied = "[0N, 10kN, 0N]", reactions = "[0N, -9.2kN, 0N]", repro_tol = "1%", convergence = { meshes = ["2mm", "1mm"], delta = "2%" }, max_vm = "131MPa" }
```
accept/carries:
```toml
fea_lug = { applied = "[0N, 10kN, 0N]", reactions = "[0N, -10.0kN, 0N]", repro_tol = "1%", convergence = { meshes = ["2mm", "1mm"], delta = "2%" }, max_vm = "131MPa" }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    carry lug_fea: FeaResult role value = derived feldspar.fea.linear_static(lug, case: boundary.limit_1, mesh: [2mm, 1mm], converge_within: 5%);
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require positive: margin >= 0.0 evidence lug_fea;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    carry lug_fea: FeaResult role value = derived feldspar.fea.linear_static(lug, case: boundary.limit_1, mesh: [2mm, 1mm], converge_within: 5%);
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require positive: margin >= 0.0 evidence lug_fea;
    }
}
```

### H51002 fea_convergence_missing (hematite)

Rule: An `FeaResult@1` carries convergence rows over at least two meshes with `delta <= converge_within`.

```toml
# case: conformance/hematite/H51002_fea_convergence_missing/
schema = 1
code = "H51002"
slug = "fea_convergence_missing"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:28:5"
message_contains = ["lug_fea", "convergence", "second mesh"]
witness = { carry = "lug_fea", meshes = 1 }
[accept]
allow = []
```

refuse/carries:
```toml
fea_lug = { applied = "[0N, 10kN, 0N]", reactions = "[0N, -10.0kN, 0N]", repro_tol = "1%", convergence = { meshes = ["1mm"] }, max_vm = "131MPa" }
```
accept/carries:
```toml
fea_lug = { applied = "[0N, 10kN, 0N]", reactions = "[0N, -10.0kN, 0N]", repro_tol = "1%", convergence = { meshes = ["2mm", "1mm"], delta = "2%" }, max_vm = "131MPa" }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    carry lug_fea: FeaResult role value = derived feldspar.fea.linear_static(lug, case: boundary.limit_1, mesh: [2mm, 1mm], converge_within: 5%);
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require positive: margin >= 0.0 evidence lug_fea;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    carry lug_fea: FeaResult role value = derived feldspar.fea.linear_static(lug, case: boundary.limit_1, mesh: [2mm, 1mm], converge_within: 5%);
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require positive: margin >= 0.0 evidence lug_fea;
    }
}
```

### H51101 fea_in_proof (hematite)

Rule: A producer result or a views-only import (fluorite `thermal_result`) never stands in a proof position (except where the hematite 2.4 table names it as its row's closing step, 8.2); a producer result attaches as `evidence` (a views-only import never does, 8.2), which is review evidence and changes no outcome or grade.

```toml
# case: conformance/hematite/H51101_fea_in_proof/
schema = 1
code = "H51101"
slug = "fea_in_proof"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:31:21"
message_contains = ["lug_fea", "model_derived", "evidence lug_fea"]
witness = { carry = "lug_fea", position = "require ok" }
[accept]
allow = []
```

refuse/carries:
```toml
fea_lug = { applied = "[0N, 10kN, 0N]", reactions = "[0N, -10.0kN, 0N]", repro_tol = "1%", convergence = { meshes = ["2mm", "1mm"], delta = "2%" }, max_vm = "131MPa" }
```
accept/carries:
```toml
fea_lug = { applied = "[0N, 10kN, 0N]", reactions = "[0N, -10.0kN, 0N]", repro_tol = "1%", convergence = { meshes = ["2mm", "1mm"], delta = "2%" }, max_vm = "131MPa" }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    carry lug_fea: FeaResult role value = derived feldspar.fea.linear_static(lug, case: boundary.limit_1, mesh: [2mm, 1mm], converge_within: 5%);
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require ok: lug_fea.summary.max_vm <= 241MPa;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    carry lug_fea: FeaResult role value = derived feldspar.fea.linear_static(lug, case: boundary.limit_1, mesh: [2mm, 1mm], converge_within: 5%);
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require positive: margin >= 0.0 evidence lug_fea;
    }
}
```

### H51201 allocation_stale (hematite)

Rule: (v0.5) An allocation carry computed against an input that changed is stale; the case is held in the suite and enabled when the tier ships.

```toml
# case: conformance/hematite/H51201_allocation_stale/
schema = 1
code = "H51201"
slug = "allocation_stale"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:21:5"
message_contains = ["tol", "lithos derive --stale"]
witness = { carry = "tol" }
[accept]
allow = []
```

refuse/carries:
```toml
allocation_tol = { request_inputs = { "t.h.tall" = "expr@0b1c" }, current_inputs = { "t.h.tall" = "expr@77e2" } }
```
accept/carries:
```toml
allocation_tol = { request_inputs = { "t.h.tall" = "expr@77e2" }, current_inputs = { "t.h.tall" = "expr@77e2" } }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- auto }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    carry tol: Allocation role value = derived feldspar.alloc.tolerances(blk_h, keep: [h.tall], minimize: cost);
    stack blk_h = gap(blk.a, blk.b) along z in frame.base over boundary.temp_op;
    check h: stack(blk_h) { require tall: blk_h.wc.hi <= 10.2mm; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- auto }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    carry tol: Allocation role value = derived feldspar.alloc.tolerances(blk_h, keep: [h.tall], minimize: cost);
    stack blk_h = gap(blk.a, blk.b) along z in frame.base over boundary.temp_op;
    check h: stack(blk_h) { require tall: blk_h.wc.hi <= 10.2mm; }
}
```

### H51301 factor_without_source (hematite)

Rule: Every load case has a `factor` with a `source`.

```toml
# case: conformance/hematite/H51301_factor_without_source/
schema = 1
code = "H51301"
slug = "factor_without_source"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:9:79"
message_contains = ["limit_1", "factor: <n> source"]
witness = { case = "limit_1" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require positive: margin >= 0.0;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require positive: margin >= 0.0;
    }
}
```

### H51401 fatigue_modifier_missing (hematite)

Rule: A fatigue check names every modifier with its source, the notch factor included. Accept derivation: net stress `2500 / ((24.9 - 10.015) * 6.3) = 26.66MPa`, times `k_f.hi` 3.1 is `S = 82.64MPa`; `R = 0.1` gives `S_a = 37.19MPa`, `S_m = 45.45MPa`, Goodman `S_ar = 44.10MPa`; `sf_eff = 400 * 0.80 * 0.95 * 0.81 = 246.2MPa`; `N = 0.5 * pow(44.10 / 246.2, 1 / b)` is `3.08e6` at `b = -0.110`; `D = 1e4 / 3.08e6 = 0.0033 <= 0.5`. (At the former 10kN the same check is refuted, `D` above `3e4`: the case this card existed to hide.)

```toml
# case: conformance/hematite/H51401_fatigue_modifier_missing/
schema = 1
code = "H51401"
slug = "fatigue_modifier_missing"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:29:5"
message_contains = ["life", "mean_stress"]
witness = { check = "life", key = "mean_stress" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 2.5kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)",
        fatigue_curve: basquin(sf: 400MPa..=420MPa, b: -0.110..=-0.100) basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check life: fatigue(part: lug, case: boundary.limit_1, spectrum: constant(10_000cycles, ratio: 0.1)) {
        method: net_section_tension,
        stress_concentration: 2.6..=3.1 source "net-section fatigue notch factor of a pin-loaded lug at d/w 0.4, shop memo r1 (illustrative)",
        surface: 0.80..=0.85 source "machined surface factor, shop memo r1",
        size: 0.95..=1.0 source "size factor, shop memo r1",
        reliability: 0.81..=0.81 source "99% reliability factor, shop memo r1",
        damage_limit: 0.5 source "shop policy r1",
        require ok: damage <= 0.5;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 2.5kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)",
        fatigue_curve: basquin(sf: 400MPa..=420MPa, b: -0.110..=-0.100) basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check life: fatigue(part: lug, case: boundary.limit_1, spectrum: constant(10_000cycles, ratio: 0.1)) {
        method: net_section_tension,
        mean_stress: .goodman source "shop memo r1",
        stress_concentration: 2.6..=3.1 source "net-section fatigue notch factor of a pin-loaded lug at d/w 0.4, shop memo r1 (illustrative)",
        surface: 0.80..=0.85 source "machined surface factor, shop memo r1",
        size: 0.95..=1.0 source "size factor, shop memo r1",
        reliability: 0.81..=0.81 source "99% reliability factor, shop memo r1",
        damage_limit: 0.5 source "shop policy r1",
        require ok: damage <= 0.5;
    }
}
```

### H51501 vector_without_frame (hematite)

Rule: Every vector names a frame and every load case an `at:` datum.

```toml
# case: conformance/hematite/H51501_vector_without_frame/
schema = 1
code = "H51501"
slug = "vector_without_frame"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:9:33"
message_contains = ["limit_1", "in frame."]
witness = { case = "limit_1", field = "f" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N], at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require positive: margin >= 0.0;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension,
        require positive: margin >= 0.0;
    }
}
```

### H51502 position_without_drf (hematite)

Rule: A position zone needs a DRF and a basic location from its datums.

```toml
# case: conformance/hematite/H51502_position_without_drf/
schema = 1
code = "H51502"
slug = "position_without_drf"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:21:92"
message_contains = ["blk.bore", "basic"]
witness = { datum = "blk.bore" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        datum y_lo: Plane { perpendicular: a, pos: y = 0mm, normal: -y }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 10mm +/- H7, position: 0.1mm mmc in blk.drf, made_by: .ream }
        body: block(on: a, size: [40mm, 30mm, 10mm], from: [x_lo, y_lo]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    frame blk.drf from datums(blk.a, blk.x_lo, blk.y_lo);
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        datum y_lo: Plane { perpendicular: a, pos: y = 0mm, normal: -y }
        datum bore: Axis { perpendicular: a, pos: x = 20mm basic, pos: y = 15mm basic, d: 10mm +/- H7, position: 0.1mm mmc in blk.drf, made_by: .ream }
        body: block(on: a, size: [40mm, 30mm, 10mm], from: [x_lo, y_lo]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    frame blk.drf from datums(blk.a, blk.x_lo, blk.y_lo);
}
```

### H51503 part_root_frames_mixed (hematite)

Rule: All datums of one part root in one frame.

```toml
# case: conformance/hematite/H51503_part_root_frames_mixed/
schema = 1
code = "H51503"
slug = "part_root_frames_mixed"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:20:9"
message_contains = ["blk", "frame.base", "frame.f2"]
witness = { part = "blk", frames = ["base", "f2"] }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    frame f2 from base by pose(t: [0mm, 0mm, 0mm]);
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum c: Plane in frame.f2 { pos: x = 0mm, normal: -x }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    frame f2 from base by pose(t: [0mm, 0mm, 0mm]);
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum c: Plane in frame.base { pos: x = 0mm, normal: -x }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

### H51601 material_row_split (hematite)

Rule: One material record per part across products: the row hematite reads and the row a fluorite carry records for that part's node are the same.

```toml
# case: conformance/hematite/H51601_material_row_split/
schema = 1
code = "H51601"
slug = "material_row_split"
emitter = "kernel(ledger_join)"
stage = 5
status = "stub"
[[refuse]]
at = "src/t.hem:16:9"
message_contains = ["blk", "shop.example.materials@a3f0", "shop.example.materials@b7c1"]
witness = { part = "blk", hematite = "shop.example.materials@a3f0.al_6061_t6_plate", fluorite = "shop.example.materials@b7c1.al_6061_t6_plate" }
[accept]
allow = []
```

refuse/carries:
```toml
thermal_result_cool_t = { nodes = { blk = { material_row = "shop.example.materials@b7c1.al_6061_t6_plate" } } }
```
accept/carries:
```toml
thermal_result_cool_t = { nodes = { blk = { material_row = "shop.example.materials@a3f0.al_6061_t6_plate" } } }
```

refuse/src/t.hem:
```hematite
use shop.example.materials@a3f0 as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials@a3f0 as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

### H51701 out_of_plane_unmodelled (hematite)

Rule: A lug case with a component along the lug's face normal, or a moment at the lug, is refused with or without `transverse`; v0 has no lug bending mode (7.4, N14-H53).

```toml
# case: conformance/hematite/H51701_out_of_plane_unmodelled/
schema = 1
code = "H51701"
slug = "out_of_plane_unmodelled"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:29:9"
message_contains = ["limit_1", "lug", "face normal"]
witness = { case = "limit_1", part = "lug", component = "1kN" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [1kN, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension + bearing_stress + shear_out,
        bearing_diameter: 10.000mm..=10.015mm source "close-fit pin: bearing taken on the hole diameter (illustrative)",
        require positive: margin >= 0.0;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension + bearing_stress + shear_out,
        bearing_diameter: 10.000mm..=10.015mm source "close-fit pin: bearing taken on the hole diameter (illustrative)",
        require positive: margin >= 0.0;
    }
}
```

### H51702 in_plane_transverse_unmodelled (hematite)

Rule: A lug case with an in-plane component across the lug axis (`F_tr != 0`) lists `transverse` in `method:` with its `transverse_efficiency` (7.4, N14-H52, N14-H53).

Lug axes (7.4): `u_n` is the normal of face `a` (base `-x`), `u_a` is `toward` (base `+y`), `u_t = u_n x u_a` is base `-z`. `f: [0N, 10kN, 2kN]` gives `F_axial = 10kN`, `F_tr = 2kN`, `F_oop = 0`. Accept margin (ultimate form, `F_axial = 15kN`, `F_tr = 3kN`, `k_tr.lo = 0.60`): `R_a = 161.04 / 186 = 0.8658`, `R_tr = 3000 / (0.60 * 10.0 * 6.30 * 290) = 0.2737`, `0.8658^1.6 + 0.2737^1.6 = 0.7941 + 0.1258 = 0.9199`, margin `0.9199^-0.625 - 1 = 0.0536` (printed down, 0.05; the limit form gives 0.197).

```toml
# case: conformance/hematite/H51702_in_plane_transverse_unmodelled/
schema = 1
code = "H51702"
slug = "in_plane_transverse_unmodelled"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:29:9"
message_contains = ["limit_1", "lug", "+ transverse"]
witness = { case = "limit_1", part = "lug", component = "2kN" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 2kN] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension + bearing_stress + shear_out,
        bearing_diameter: 10.000mm..=10.015mm source "close-fit pin: bearing taken on the hole diameter (illustrative)",
        require positive: margin >= 0.0;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 2kN] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "case load",
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row r2 (assumed)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }
    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: x = 0mm, normal: -x }
        datum hole_a: Axis { perpendicular: a, pos: y = 0mm, pos: z = 0mm, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }
    check y: static(part: lug, case: boundary.limit_1) {
        method: net_section_tension + bearing_stress + shear_out + transverse,
        bearing_diameter: 10.000mm..=10.015mm source "close-fit pin: bearing taken on the hole diameter (illustrative)",
        transverse_efficiency: 0.60..=0.70 source "lug method chart, shop licensed copy",
        require positive: margin >= 0.0;
    }
}
```
### H51801 datum_cycle (hematite)

Rule: Datum relations form a DAG; a cycle is refused with the loop printed.

```toml
# case: conformance/hematite/H51801_datum_cycle/
schema = 1
code = "H51801"
slug = "datum_cycle"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:19:47"
message_contains = ["blk.x_lo", "blk.x_hi"]
witness = { cycle = ["blk.x_lo", "blk.x_hi", "blk.x_lo"] }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, dist(x_hi): -40mm +/- 0.3mm, normal: -x }
        datum x_hi: Plane { parallel: x_lo, dist(x_lo): +40mm +/- 0.3mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        datum x_hi: Plane { parallel: x_lo, dist(x_lo): +40mm +/- 0.3mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

### H51802 datum_overconstrained (hematite)

Rule: A datum fixes no more degrees of freedom than it has.

```toml
# case: conformance/hematite/H51802_datum_overconstrained/
schema = 1
code = "H51802"
slug = "datum_overconstrained"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:18:39"
message_contains = ["blk.b", "angle(a)"]
witness = { datum = "blk.b", relations = ["parallel", "angle", "dist"] }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, angle(a): 10deg, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
}
```

### H51803 datum_underlocated (hematite)

Rule: A claim reading an absolute position needs the datum located in that direction.

```toml
# case: conformance/hematite/H51803_datum_underlocated/
schema = 1
code = "H51803"
slug = "datum_underlocated"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:24:17"
message_contains = ["keep", "blk.x_lo", "x"]
witness = { claim = "t.keep.apart", datum = "blk.x_lo", axis = "x" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum x_lo: Plane { perpendicular: a, normal: -x }
        datum y_lo: Plane { perpendicular: a, pos: y = 0mm, normal: -y }
        body: block(on: a, size: [40mm, 30mm, 10mm], from: [x_lo, y_lo]) on skeleton;
    }
    datum zone_base: Plane in frame.base { pos: x = 100mm, normal: -x }
    keepout zone: Box { on: assembly.zone_base, size: [20mm, 30mm, 10mm] }
    check keep: disjoint(blk, zone) { require apart: clear; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        datum y_lo: Plane { perpendicular: a, pos: y = 0mm, normal: -y }
        body: block(on: a, size: [40mm, 30mm, 10mm], from: [x_lo, y_lo]) on skeleton;
    }
    datum zone_base: Plane in frame.base { pos: x = 100mm, normal: -x }
    keepout zone: Box { on: assembly.zone_base, size: [20mm, 30mm, 10mm] }
    check keep: disjoint(blk, zone) { require apart: clear; }
}
```

### H51901 blend_absent (hematite)

Rule: An edge claim is verified against the bound body; hematite builds no blend.

```toml
# case: conformance/hematite/H51901_blend_absent/
schema = 1
code = "H51901"
slug = "blend_absent"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:20:9"
message_contains = ["rim", "blk.b", "blk.x_lo"]
witness = { edge = "blk.rim" }
[accept]
allow = []
```

refuse/carries:
```toml
body_blk = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=10mm normal=+z", area = "1160[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0mm normal=-x", area = "270[mm^2]" }, { id = "s4,+,0", type = "plane", params = "x=40mm normal=+x", area = "300[mm^2]" }, { id = "s5,-,0", type = "plane", params = "y=0mm normal=-y", area = "470[mm^2]" }, { id = "s6,+,0", type = "plane", params = "y=30mm normal=+y", area = "470[mm^2]" } ] }
```
accept/carries:
```toml
body_blk = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=10mm normal=+z", area = "1160[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0mm normal=-x", area = "270[mm^2]" }, { id = "s4,+,0", type = "plane", params = "x=40mm normal=+x", area = "300[mm^2]" }, { id = "s5,-,0", type = "plane", params = "y=0mm normal=-y", area = "470[mm^2]" }, { id = "s6,+,0", type = "plane", params = "y=30mm normal=+y", area = "470[mm^2]" }, { id = "s7,+,0", type = "cylinder", params = "axis y, x=1mm z=9mm, r=1.0mm", area = "47[mm^2]" } ] }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        edge rim: Blend { between: [b, x_lo], r: 1mm +/- 0.2mm }
        body: feldspar.cad.step("cad/blk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
    check e1: edge(blk.rim) { require r_ok: r within 0.8mm..=1.2mm; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        edge rim: Blend { between: [b, x_lo], r: 1mm +/- 0.2mm }
        body: feldspar.cad.step("cad/blk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
    check e1: edge(blk.rim) { require r_ok: r within 0.8mm..=1.2mm; }
}
```

### H51902 body_face_ambiguous (hematite)

Rule: Exactly one geometric candidate remains after relations and the window; two parallel faces in the window are ambiguous.

```toml
# case: conformance/hematite/H51902_body_face_ambiguous/
schema = 1
code = "H51902"
slug = "body_face_ambiguous"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:18:39"
message_contains = ["blk.b", "s2,+,0", "s8,+,0"]
witness = { datum = "blk.b", faces = ["s2,+,0", "s8,+,0"] }
[accept]
allow = []
```

refuse/carries:
```toml
body_blk = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=10mm normal=+z", area = "600[mm^2]" }, { id = "s8,+,0", type = "plane", params = "z=12mm normal=+z", area = "600[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0mm normal=-x", area = "330[mm^2]" } ] }
```
accept/carries:
```toml
body_blk = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=10mm normal=+z", area = "600[mm^2]" }, { id = "s8,+,0", type = "plane", params = "z=12mm normal=+z", area = "600[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0mm normal=-x", area = "330[mm^2]" } ] }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, pos_window: z = 9mm..=13mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        body: feldspar.cad.step("cad/blk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, pos_window: z = 11.5mm..=12.5mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        body: feldspar.cad.step("cad/blk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
}
```

### H51903 as_made_differs (hematite)

Rule: When the as-made band (with `hole_comp`) refutes a claim the nominal proves, both bands are printed.

```toml
# case: conformance/hematite/H51903_as_made_differs/
schema = 1
code = "H51903"
slug = "as_made_differs"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:28:37"
message_contains = ["runs_free", "-0.196mm", "hole_comp"]
witness = { claim = "t.pin_fit.runs_free", nominal = "0.054mm", as_made = "-0.196mm" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.laser_cut),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 10mm.tol(-0.0mm, +0.10mm), made_by: .laser }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 9.908mm +/- 0.038mm }
        body: cylinder(axis: shank, l: 10mm) on skeleton;
    }
    fit f: Clearance over boundary.temp_op { hole: blk.bore, shaft: pin.shank }
    check pin_fit: fit(f) { require runs_free: c_min >= 0mm over boundary.temp_op; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.laser_cut),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 10.2mm.tol(-0.0mm, +0.10mm), made_by: .laser }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 9.908mm +/- 0.038mm }
        body: cylinder(axis: shank, l: 10mm) on skeleton;
    }
    fit f: Clearance over boundary.temp_op { hole: blk.bore, shaft: pin.shank }
    check pin_fit: fit(f) { require runs_free: c_min >= 0mm over boundary.temp_op; }
}
```

### H51904 kernel_tolerance_coarser_than_claim (hematite)

Rule: A claim over a body face value compares no band narrower than `2 * shape_tol`.

```toml
# case: conformance/hematite/H51904_kernel_tolerance_coarser_than_claim/
schema = 1
code = "H51904"
slug = "kernel_tolerance_coarser_than_claim"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:23:45"
message_contains = ["e1", "0.01mm", "0.02mm"]
witness = { claim = "t.e1.r_ok", width = "0.01mm", shape_tol = "0.01mm" }
[accept]
allow = []
```

refuse/carries:
```toml
body_blk = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=10mm normal=+z", area = "1160[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0mm normal=-x", area = "270[mm^2]" }, { id = "s4,+,0", type = "plane", params = "x=40mm normal=+x", area = "300[mm^2]" }, { id = "s5,-,0", type = "plane", params = "y=0mm normal=-y", area = "470[mm^2]" }, { id = "s6,+,0", type = "plane", params = "y=30mm normal=+y", area = "470[mm^2]" }, { id = "s7,+,0", type = "cylinder", params = "axis y, x=1mm z=9mm, r=1.0mm", area = "47[mm^2]" } ] }
```
accept/carries:
```toml
body_blk = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=10mm normal=+z", area = "1160[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0mm normal=-x", area = "270[mm^2]" }, { id = "s4,+,0", type = "plane", params = "x=40mm normal=+x", area = "300[mm^2]" }, { id = "s5,-,0", type = "plane", params = "y=0mm normal=-y", area = "470[mm^2]" }, { id = "s6,+,0", type = "plane", params = "y=30mm normal=+y", area = "470[mm^2]" }, { id = "s7,+,0", type = "cylinder", params = "axis y, x=1mm z=9mm, r=1.0mm", area = "47[mm^2]" } ] }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        edge rim: Blend { between: [b, x_lo], r: 1mm +/- 0.005mm }
        body: feldspar.cad.step("cad/blk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
    check e1: edge(blk.rim) { require r_ok: r within 0.995mm..=1.005mm; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        edge rim: Blend { between: [b, x_lo], r: 1mm +/- 0.05mm }
        body: feldspar.cad.step("cad/blk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
    check e1: edge(blk.rim) { require r_ok: r within 0.95mm..=1.05mm; }
}
```

### H52001 mate_paths_missing (hematite)

Rule: A query crosses only mates listing its projection.

```toml
# case: conformance/hematite/H52001_mate_paths_missing/
schema = 1
code = "H52001"
slug = "mate_paths_missing"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:27:5"
message_contains = ["s", "cap_blk", "stack"]
witness = { query = "s", mate = "cap_blk", projection = "stack" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b }
    stack s = gap(blk.a, cap.top) along z in frame.base over boundary.temp_op;
    check s_chk: stack(s) { require tall: s.wc.hi <= 15.5mm; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [stack] }
    stack s = gap(blk.a, cap.top) along z in frame.base over boundary.temp_op;
    check s_chk: stack(s) { require tall: s.wc.hi <= 15.5mm; }
}
```

### H52002 stack_path_ambiguous (hematite)

Rule: Two query paths need `through [..]`.

```toml
# case: conformance/hematite/H52002_stack_path_ambiguous/
schema = 1
code = "H52002"
slug = "stack_path_ambiguous"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:29:5"
message_contains = ["s", "cap_blk", "cap_blk_2", "through"]
witness = { query = "s", paths = [["cap_blk"], ["cap_blk_2"]] }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [stack] }
    mate cap_blk_2: Fixed { a: cap.bot, b: blk.b, paths: [stack] }
    stack s = gap(blk.a, cap.top) along z in frame.base over boundary.temp_op;
    check s_chk: stack(s) { require tall: s.wc.hi <= 15.5mm; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [stack] }
    mate cap_blk_2: Fixed { a: cap.bot, b: blk.b, paths: [stack] }
    stack s = gap(blk.a, cap.top) along z in frame.base through [cap_blk] over boundary.temp_op;
    check s_chk: stack(s) { require tall: s.wc.hi <= 15.5mm; }
}
```

### H52003 stack_path_absent (hematite)

Rule: A stack needs a path through mates listing `stack`.

```toml
# case: conformance/hematite/H52003_stack_path_absent/
schema = 1
code = "H52003"
slug = "stack_path_absent"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:27:5"
message_contains = ["blk.a", "cap.top", "z"]
witness = { query = "s" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    stack s = gap(blk.a, cap.top) along z in frame.base over boundary.temp_op;
    check s_chk: stack(s) { require tall: s.wc.hi <= 15.5mm; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [stack] }
    stack s = gap(blk.a, cap.top) along z in frame.base over boundary.temp_op;
    check s_chk: stack(s) { require tall: s.wc.hi <= 15.5mm; }
}
```

### H52004 chain_disagrees_with_graph (hematite)

Rule: An explicit `chain` lists exactly the contributors the query finds.

```toml
# case: conformance/hematite/H52004_chain_disagrees_with_graph/
schema = 1
code = "H52004"
slug = "chain_disagrees_with_graph"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:28:57"
message_contains = ["s", "cap.top.dist(bot)"]
witness = { query = "s", chain = ["blk.b.dist(a)"], found = ["blk.b.dist(a)", "cap.top.dist(bot)"] }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [stack] }
    stack s = gap(blk.a, cap.top) along z in frame.base chain [blk.b.dist(a)] over boundary.temp_op;
    check s_chk: stack(s) { require tall: s.wc.hi <= 15.5mm; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [stack] }
    stack s = gap(blk.a, cap.top) along z in frame.base chain [blk.b.dist(a), cap.top.dist(bot)] over boundary.temp_op;
    check s_chk: stack(s) { require tall: s.wc.hi <= 15.5mm; }
}
```

### H52005 contact_incomplete (hematite)

Rule: A heat mate's contact record is complete; bulk filler `k` alone is never accepted.

```toml
# case: conformance/hematite/H52005_contact_incomplete/
schema = 1
code = "H52005"
slug = "contact_incomplete"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:29:20"
message_contains = ["cap_blk", "t", "r_contact"]
witness = { mate = "cap_blk", missing = ["t", "r_contact"] }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [heat],
        contact: { area: 1000[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .filler(k: 3.0[W/(m*K)]..=3.5[W/(m*K)]) } source "contact test r1" }
    heat_path h = blk.a -> conduct(blk, len: 10mm, area: 1000[mm^2], source_area: 1000[mm^2]) -> cap_blk;
    carry conductances: Conductances role value { h: h.conductance() }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [heat],
        contact: { area: 1000[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .filler(k: 3.0[W/(m*K)]..=3.5[W/(m*K)], t: 0.25mm..=0.30mm, r_contact: 0.1e-4[m^2*K/W]..=0.2e-4[m^2*K/W]) } source "contact test r1" }
    heat_path h = blk.a -> conduct(blk, len: 10mm, area: 1000[mm^2], source_area: 1000[mm^2]) -> cap_blk;
    carry conductances: Conductances role value { h: h.conductance() }
}
```

### H52006 mate_not_in_system (hematite)

Rule: A `Connector` mate binds a mate the cuprite system exports.

```toml
# case: conformance/hematite/H52006_mate_not_in_system/
schema = 1
code = "H52006"
slug = "mate_not_in_system"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:28:14"
message_contains = ["m", "sys.mates.mezz9"]
witness = { mate = "m", system_mate = "mezz9" }
[accept]
allow = []
```

refuse/carries:
```toml
system_mech_avionics = { mates = { mezz1 = { a = "t.panel", b = "t.plug", facet_a = "hdr_a@11aa", facet_b = "hdr_b@22bb" } } }
facet_hdr_a = { mate_datum = "face_j", mated_height = "8.0mm..=8.4mm" }
facet_hdr_b = { mate_datum = "face_j" }
```
accept/carries:
```toml
system_mech_avionics = { mates = { mezz1 = { a = "t.panel", b = "t.plug", facet_a = "hdr_a@11aa", facet_b = "hdr_b@22bb" } } }
facet_hdr_a = { mate_datum = "face_j", mated_height = "8.0mm..=8.4mm" }
facet_hdr_b = { mate_datum = "face_j" }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:avionics.system_mech as sys;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part panel: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum face_j: Plane in frame.base { pos: z = 0mm, normal: z }
        datum back: Plane { parallel: face_j, dist(face_j): -3mm +/- 0.1mm, normal: -z }
        body: block(on: back, size: [30mm, 20mm, 3mm]) on skeleton;
    }
    part plug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum face_j: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: face_j, dist(face_j): +5mm +/- 0.1mm }
        body: block(on: face_j, size: [10mm, 10mm, 5mm]) on skeleton;
    }
    mate m = sys.mates.mezz9 as Connector { paths: [stack] }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:avionics.system_mech as sys;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part panel: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum face_j: Plane in frame.base { pos: z = 0mm, normal: z }
        datum back: Plane { parallel: face_j, dist(face_j): -3mm +/- 0.1mm, normal: -z }
        body: block(on: back, size: [30mm, 20mm, 3mm]) on skeleton;
    }
    part plug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum face_j: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: face_j, dist(face_j): +5mm +/- 0.1mm }
        body: block(on: face_j, size: [10mm, 10mm, 5mm]) on skeleton;
    }
    mate m = sys.mates.mezz1 as Connector { paths: [stack] }
}
```

### H52007 engagement_short (hematite)

Rule: Engagement `.wc.lo` is at least `engagement_min`.

```toml
# case: conformance/hematite/H52007_engagement_short/
schema = 1
code = "H52007"
slug = "engagement_short"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:29:5"
message_contains = ["cv_so", "3.45mm..=4.35mm", "4.5mm", "select screw"]
witness = { mate = "cv_so", engagement = "3.45mm..=4.35mm", engagement_min = "4.5mm" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part standoff: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum top: Plane in frame.base { pos: z = 0mm, normal: z }
        datum bottom: Plane { parallel: top, dist(top): -10mm +/- 0.1mm }
        datum thread: Axis { perpendicular: top, pos: x = 0mm, pos: y = 0mm, tapped: m3, drill_depth: 7.0mm, tap_chamfer: 0.4mm }
        body: cylinder(axis: thread, between: [top, bottom], d: 6mm) on skeleton;
    }
    part cover: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +1.6mm +/- 0.16mm }
        datum mh: Axis { perpendicular: bot, d: 3.2mm +/- 0.1mm }
        body: plate(on: bot, size: [20mm, 20mm], t: 1.6mm) - cylinder(axis: mh, l: 1.6mm) on skeleton;
    }
    mate cv_so: Fastened { a: cover.bot, b: standoff.top, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3], paths: [stack],
        engagement_min: 1.5 * 3mm source "shop standard r3" }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part standoff: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum top: Plane in frame.base { pos: z = 0mm, normal: z }
        datum bottom: Plane { parallel: top, dist(top): -10mm +/- 0.1mm }
        datum thread: Axis { perpendicular: top, pos: x = 0mm, pos: y = 0mm, tapped: m3, drill_depth: 7.0mm, tap_chamfer: 0.4mm }
        body: cylinder(axis: thread, between: [top, bottom], d: 6mm) on skeleton;
    }
    part cover: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +1.6mm +/- 0.16mm }
        datum mh: Axis { perpendicular: bot, d: 3.2mm +/- 0.1mm }
        body: plate(on: bot, size: [20mm, 20mm], t: 1.6mm) - cylinder(axis: mh, l: 1.6mm) on skeleton;
    }
    mate cv_so: Fastened { a: cover.bot, b: standoff.top, fasteners: [fast.iso4762.m3x8, fast.iso7089.m3], paths: [stack],
        engagement_min: 1.5 * 3mm source "shop standard r3" }
}
```

### H52008 fit_class_from_facet (hematite)

Rule: (v0.5) A class typed on a datum a bearing mate constrains agrees with the bearing facet; the case is held in the suite and enabled when the tier ships.

```toml
# case: conformance/hematite/H52008_fit_class_from_facet/
schema = 1
code = "H52008"
slug = "fit_class_from_facet"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:18:57"
message_contains = ["shaft.journal", "g6", "k5"]
witness = { datum = "shaft.journal", typed = "g6", facet = "k5" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use std.bearings as brg;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part shaft: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum journal: Axis in frame.base { d: 10mm +/- g6 }
        body: cylinder(axis: journal, l: 20mm) on skeleton;
    }
    part housing: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 19mm +/- H7, made_by: .ream }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    mate r: Rolling { a: shaft.journal, b: housing.bore, bearing: brg.skf_61800, paths: [load] }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use std.bearings as brg;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part shaft: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum journal: Axis in frame.base { d: 10mm +/- k5 }
        body: cylinder(axis: journal, l: 20mm) on skeleton;
    }
    part housing: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 19mm +/- H7, made_by: .ream }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    mate r: Rolling { a: shaft.journal, b: housing.bore, bearing: brg.skf_61800, paths: [load] }
}
```

### H52009 connector_datum_missing (hematite)

Rule: Each `Connector` end binds the datum its facet row names.

```toml
# case: conformance/hematite/H52009_connector_datum_missing/
schema = 1
code = "H52009"
slug = "connector_datum_missing"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:28:5"
message_contains = ["plug", "face_j", "hdr_b@22bb"]
witness = { part = "plug", datum = "face_j" }
[accept]
allow = []
```

refuse/carries:
```toml
system_mech_avionics = { mates = { mezz1 = { a = "t.panel", b = "t.plug", facet_a = "hdr_a@11aa", facet_b = "hdr_b@22bb" } } }
facet_hdr_a = { mate_datum = "face_j", mated_height = "8.0mm..=8.4mm" }
facet_hdr_b = { mate_datum = "face_j" }
```
accept/carries:
```toml
system_mech_avionics = { mates = { mezz1 = { a = "t.panel", b = "t.plug", facet_a = "hdr_a@11aa", facet_b = "hdr_b@22bb" } } }
facet_hdr_a = { mate_datum = "face_j", mated_height = "8.0mm..=8.4mm" }
facet_hdr_b = { mate_datum = "face_j" }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:avionics.system_mech as sys;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part panel: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum face_j: Plane in frame.base { pos: z = 0mm, normal: z }
        datum back: Plane { parallel: face_j, dist(face_j): -3mm +/- 0.1mm, normal: -z }
        body: block(on: back, size: [30mm, 20mm, 3mm]) on skeleton;
    }
    part plug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum f2: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: f2, dist(f2): +5mm +/- 0.1mm }
        body: block(on: f2, size: [10mm, 10mm, 5mm]) on skeleton;
    }
    mate m = sys.mates.mezz1 as Connector { paths: [stack] }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:avionics.system_mech as sys;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part panel: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum face_j: Plane in frame.base { pos: z = 0mm, normal: z }
        datum back: Plane { parallel: face_j, dist(face_j): -3mm +/- 0.1mm, normal: -z }
        body: block(on: back, size: [30mm, 20mm, 3mm]) on skeleton;
    }
    part plug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum face_j: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: face_j, dist(face_j): +5mm +/- 0.1mm }
        body: block(on: face_j, size: [10mm, 10mm, 5mm]) on skeleton;
    }
    mate m = sys.mates.mezz1 as Connector { paths: [stack] }
}
```

### H52010 engagement_bottoms (hematite)

Rule: Engagement `.wc.hi` does not pass `tap_depth.lo`.

```toml
# case: conformance/hematite/H52010_engagement_bottoms/
schema = 1
code = "H52010"
slug = "engagement_bottoms"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:29:5"
message_contains = ["cv_so", "7.40mm..=8.40mm", "5.6mm"]
witness = { mate = "cv_so", engagement = "7.40mm..=8.40mm", tap_depth = "5.6mm" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part standoff: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum top: Plane in frame.base { pos: z = 0mm, normal: z }
        datum bottom: Plane { parallel: top, dist(top): -10mm +/- 0.1mm }
        datum thread: Axis { perpendicular: top, pos: x = 0mm, pos: y = 0mm, tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        body: cylinder(axis: thread, between: [top, bottom], d: 6mm) on skeleton;
    }
    part cover: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +1.6mm +/- 0.16mm }
        datum mh: Axis { perpendicular: bot, d: 3.2mm +/- 0.1mm }
        body: plate(on: bot, size: [20mm, 20mm], t: 1.6mm) - cylinder(axis: mh, l: 1.6mm) on skeleton;
    }
    mate cv_so: Fastened { a: cover.bot, b: standoff.top, fasteners: [fast.iso4762.m3x10, fast.iso7089.m3], paths: [stack],
        engagement_min: 1.0 * 3mm source "shop standard r3" }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part standoff: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum top: Plane in frame.base { pos: z = 0mm, normal: z }
        datum bottom: Plane { parallel: top, dist(top): -10mm +/- 0.1mm }
        datum thread: Axis { perpendicular: top, pos: x = 0mm, pos: y = 0mm, tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        body: cylinder(axis: thread, between: [top, bottom], d: 6mm) on skeleton;
    }
    part cover: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +1.6mm +/- 0.16mm }
        datum mh: Axis { perpendicular: bot, d: 3.2mm +/- 0.1mm }
        body: plate(on: bot, size: [20mm, 20mm], t: 1.6mm) - cylinder(axis: mh, l: 1.6mm) on skeleton;
    }
    mate cv_so: Fastened { a: cover.bot, b: standoff.top, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3], paths: [stack],
        engagement_min: 1.0 * 3mm source "shop standard r3" }
}
```

### H52011 conduct_footprint_exceeds_contact (hematite)

Rule: A `conduct` entry's `source_area` does not exceed the contact `area` of the mate before it.

```toml
# case: conformance/hematite/H52011_conduct_footprint_exceeds_contact/
schema = 1
code = "H52011"
slug = "conduct_footprint_exceeds_contact"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:39:30"
message_contains = ["cap", "500[mm^2]", "400[mm^2]", "cap_blk"]
witness = { heat_path = "h", part = "cap", source_area = "500[mm^2]", contact = "400[mm^2]" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    part sink: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum top: Plane in frame.base { normal: z }
        datum bot2: Plane { parallel: top, dist(top): -8mm +/- 0.1mm }
        body: block(on: top, size: [40mm, 30mm, 8mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [heat],
        contact: { area: 400[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .dry(h_contact: 2000[W/(m^2*K)]..=4000[W/(m^2*K)]) } source "contact test r1" }
    mate cap_sink: Fixed { a: cap.top, b: sink.bot2, paths: [heat],
        contact: { area: 400[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .dry(h_contact: 2000[W/(m^2*K)]..=4000[W/(m^2*K)]) } source "contact test r1" }
    heat_path h = cap_blk -> conduct(cap, len: 5mm, area: 400[mm^2], source_area: 500[mm^2]) -> cap_sink;
    carry conductances: Conductances role value { h: h.conductance() }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    part sink: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum top: Plane in frame.base { normal: z }
        datum bot2: Plane { parallel: top, dist(top): -8mm +/- 0.1mm }
        body: block(on: top, size: [40mm, 30mm, 8mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [heat],
        contact: { area: 400[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .dry(h_contact: 2000[W/(m^2*K)]..=4000[W/(m^2*K)]) } source "contact test r1" }
    mate cap_sink: Fixed { a: cap.top, b: sink.bot2, paths: [heat],
        contact: { area: 400[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .dry(h_contact: 2000[W/(m^2*K)]..=4000[W/(m^2*K)]) } source "contact test r1" }
    heat_path h = cap_blk -> conduct(cap, len: 5mm, area: 400[mm^2], source_area: 400[mm^2]) -> cap_sink;
    carry conductances: Conductances role value { h: h.conductance() }
}
```

### H52012 heat_path_skips_board (hematite)

Rule: A heat path whose first mate stands on a pad's `.opposite` includes the board's bulk term.

```toml
# case: conformance/hematite/H52012_heat_path_skips_board/
schema = 1
code = "H52012"
slug = "heat_path_skips_board"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:25:41"
message_contains = ["h", "pad", "pcb.q1.thermal_pad.opposite", "conduct(pcb"]
witness = { heat_path = "h", mate = "pad" }
[accept]
allow = []
```

refuse/carries:
```toml
board_mech_b1 = { thickness = "1.6mm +/- 0.16mm ~ norm(3sigma)", alpha_z = "50[ppm/K]..=70[ppm/K]", alpha_xy = "14[ppm/K]..=17[ppm/K]", mounting_holes = { mh1 = { pos = "[3mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false } }, connectors = { j1 = { pose = "[40mm, 13mm, 0mm] facing +x", access_box = "box(8mm, 8mm, 6mm)", facet = "hdr@9c2e" } }, thermal_pads = { q1 = { area = "30[mm^2]", side = ".mount_face", k_z = "10[W/(m*K)]..=15[W/(m*K)]", pose = "[20mm, 15mm]" } }, height_max = { mount_face = "5mm", far_face = "0mm" } }
```
accept/carries:
```toml
board_mech_b1 = { thickness = "1.6mm +/- 0.16mm ~ norm(3sigma)", alpha_z = "50[ppm/K]..=70[ppm/K]", alpha_xy = "14[ppm/K]..=17[ppm/K]", mounting_holes = { mh1 = { pos = "[3mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false } }, connectors = { j1 = { pose = "[40mm, 13mm, 0mm] facing +x", access_box = "box(8mm, 8mm, 6mm)", facet = "hdr@9c2e" } }, thermal_pads = { q1 = { area = "30[mm^2]", side = ".mount_face", k_z = "10[W/(m*K)]..=15[W/(m*K)]", pose = "[20mm, 15mm]" } }, height_max = { mount_face = "5mm", far_face = "0mm" } }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:b1@r1.board_mech as pcb;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    mate pad: Fixed { a: pcb.q1.thermal_pad.opposite, b: blk.b, paths: [heat],
        contact: { area: 30[mm^2], roughness: Ra(1.6um), pressure: 0.1MPa..=0.3MPa source "gap pad ds r2",
                   interface: .filler(k: 3.0[W/(m*K)]..=3.5[W/(m*K)], t: 0.3mm..=0.5mm, r_contact: 0.1e-4[m^2*K/W]..=0.2e-4[m^2*K/W]) } source "gap pad ds r2" }
    heat_path h = pcb.q1.thermal_pad -> pad -> conduct(blk, len: 10mm, area: 30[mm^2], source_area: 30[mm^2]) -> blk.a;
    carry conductances: Conductances role value { h: h.conductance() }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:b1@r1.board_mech as pcb;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    mate pad: Fixed { a: pcb.q1.thermal_pad.opposite, b: blk.b, paths: [heat],
        contact: { area: 30[mm^2], roughness: Ra(1.6um), pressure: 0.1MPa..=0.3MPa source "gap pad ds r2",
                   interface: .filler(k: 3.0[W/(m*K)]..=3.5[W/(m*K)], t: 0.3mm..=0.5mm, r_contact: 0.1e-4[m^2*K/W]..=0.2e-4[m^2*K/W]) } source "gap pad ds r2" }
    heat_path h = pcb.q1.thermal_pad -> conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2]) -> pad -> conduct(blk, len: 10mm, area: 30[mm^2], source_area: 30[mm^2]) -> blk.a;
    carry conductances: Conductances role value { h: h.conductance() }
}
```

### H52013 engagement_min_missing (hematite)

Rule: A `Fastened` mate ending in a tapped datum declares `engagement_min`; no library minimum exists.

```toml
# case: conformance/hematite/H52013_engagement_min_missing/
schema = 1
code = "H52013"
slug = "engagement_min_missing"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:29:5"
message_contains = ["cv_so", "standoff.thread", "engagement_min"]
witness = { mate = "cv_so", tapped = "standoff.thread" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part standoff: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum top: Plane in frame.base { pos: z = 0mm, normal: z }
        datum bottom: Plane { parallel: top, dist(top): -10mm +/- 0.1mm }
        datum thread: Axis { perpendicular: top, pos: x = 0mm, pos: y = 0mm, tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        body: cylinder(axis: thread, between: [top, bottom], d: 6mm) on skeleton;
    }
    part cover: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +1.6mm +/- 0.16mm }
        datum mh: Axis { perpendicular: bot, d: 3.2mm +/- 0.1mm }
        body: plate(on: bot, size: [20mm, 20mm], t: 1.6mm) - cylinder(axis: mh, l: 1.6mm) on skeleton;
    }
    mate cv_so: Fastened { a: cover.bot, b: standoff.top, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3], paths: [stack] }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part standoff: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum top: Plane in frame.base { pos: z = 0mm, normal: z }
        datum bottom: Plane { parallel: top, dist(top): -10mm +/- 0.1mm }
        datum thread: Axis { perpendicular: top, pos: x = 0mm, pos: y = 0mm, tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        body: cylinder(axis: thread, between: [top, bottom], d: 6mm) on skeleton;
    }
    part cover: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +1.6mm +/- 0.16mm }
        datum mh: Axis { perpendicular: bot, d: 3.2mm +/- 0.1mm }
        body: plate(on: bot, size: [20mm, 20mm], t: 1.6mm) - cylinder(axis: mh, l: 1.6mm) on skeleton;
    }
    mate cv_so: Fastened { a: cover.bot, b: standoff.top, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3], paths: [stack],
        engagement_min: 1.0 * 3mm source "shop standard r3" }
}
```

### H52014 heat_path_end_unnamed (hematite)

Rule: A `conduct` at either end of a heat path names its end datum.

```toml
# case: conformance/hematite/H52014_heat_path_end_unnamed/
schema = 1
code = "H52014"
slug = "heat_path_end_unnamed"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:30:5"
message_contains = ["h", "to <datum>"]
witness = { heat_path = "h", end = "last" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [heat],
        contact: { area: 1000[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .dry(h_contact: 2000[W/(m^2*K)]..=4000[W/(m^2*K)]) } source "contact test r1" }
    heat_path h = cap_blk -> conduct(blk, len: 10mm, area: 1000[mm^2], source_area: 1000[mm^2]);
    carry conductances: Conductances role value { h: h.conductance() }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [heat],
        contact: { area: 1000[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .dry(h_contact: 2000[W/(m^2*K)]..=4000[W/(m^2*K)]) } source "contact test r1" }
    heat_path h = cap_blk -> conduct(blk, len: 10mm, area: 1000[mm^2], source_area: 1000[mm^2]) -> blk.a;
    carry conductances: Conductances role value { h: h.conductance() }
}
```

### H52015 contact_area_exceeds_face (hematite)

Rule: Contact `area` does not exceed either end's face area (`area.hi <= face_area.lo`).

```toml
# case: conformance/hematite/H52015_contact_area_exceeds_face/
schema = 1
code = "H52015"
slug = "contact_area_exceeds_face"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:28:20"
message_contains = ["cap_blk", "1500[mm^2]", "1183.06[mm^2]"]
witness = { mate = "cap_blk", area = "1500[mm^2]", face_area = "1183.06[mm^2]" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [heat],
        contact: { area: 1500[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .dry(h_contact: 2000[W/(m^2*K)]..=4000[W/(m^2*K)]) } source "contact test r1" }
    heat_path h = blk.a -> conduct(blk, len: 10mm, area: 1000[mm^2], source_area: 1000[mm^2]) -> cap_blk;
    carry conductances: Conductances role value { h: h.conductance() }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part cap: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bot: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bot, dist(bot): +5mm +/- 0.05mm }
        body: block(on: bot, size: [40mm, 30mm, 5mm]) on skeleton;
    }
    mate cap_blk: Fixed { a: cap.bot, b: blk.b, paths: [heat],
        contact: { area: 1000[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .dry(h_contact: 2000[W/(m^2*K)]..=4000[W/(m^2*K)]) } source "contact test r1" }
    heat_path h = blk.a -> conduct(blk, len: 10mm, area: 1000[mm^2], source_area: 1000[mm^2]) -> cap_blk;
    carry conductances: Conductances role value { h: h.conductance() }
}
```

### H52016 fastened_hole_missing (hematite)

Rule: An in-plane read across a `Fastened` mate needs the mate's `hole:`.

```toml
# case: conformance/hematite/H52016_fastened_hole_missing/
schema = 1
code = "H52016"
slug = "fastened_hole_missing"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:35:5"
message_contains = ["pcb_enc", "hole:"]
witness = { mate = "pcb_enc", query = "vin.aligned_y" }
[accept]
allow = []
```
refuse: the `H52201 cutout_misaligned` accept workspace with `hole: pcb.mh1, ` deleted from its first `Fastened` mate `pcb_enc`. accept: the same workspace unchanged. Files:

refuse/carries:
```toml
board_mech_b1 = { thickness = "1.6mm +/- 0.16mm ~ norm(3sigma)", alpha_z = "50[ppm/K]..=70[ppm/K]", alpha_xy = "14[ppm/K]..=17[ppm/K]", mounting_holes = { mh1 = { pos = "[3mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false }, mh2 = { pos = "[37mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false } }, connectors = { j1 = { pose = "[40mm, 13mm, 0mm] facing +x", access_box = "box(8mm, 8mm, 6mm)", facet = "hdr@9c2e" } }, thermal_pads = { q1 = { area = "30[mm^2]", side = ".mount_face", k_z = "10[W/(m*K)]..=15[W/(m*K)]", pose = "[20mm, 15mm]" } }, height_max = { mount_face = "5mm", far_face = "0mm" } }
```
accept/carries:
```toml
board_mech_b1 = { thickness = "1.6mm +/- 0.16mm ~ norm(3sigma)", alpha_z = "50[ppm/K]..=70[ppm/K]", alpha_xy = "14[ppm/K]..=17[ppm/K]", mounting_holes = { mh1 = { pos = "[3mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false }, mh2 = { pos = "[37mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false } }, connectors = { j1 = { pose = "[40mm, 13mm, 0mm] facing +x", access_box = "box(8mm, 8mm, 6mm)", facet = "hdr@9c2e" } }, thermal_pads = { q1 = { area = "30[mm^2]", side = ".mount_face", k_z = "10[W/(m*K)]..=15[W/(m*K)]", pose = "[20mm, 15mm]" } }, height_max = { mount_face = "5mm", far_face = "0mm" } }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:b1@r1.board_mech as pcb;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part enc: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum floor: Plane in frame.base { pos: z = 0mm, normal: z }
        datum floor_out: Plane { parallel: floor, dist(floor): -3.0mm +/- 0.1mm, normal: -z }
        datum x_lo: Plane { perpendicular: floor, pos: x = 0mm, normal: -x }
        datum y_lo: Plane { perpendicular: floor, pos: y = 0mm, normal: -y }
        datum x_wall: Plane { parallel: x_lo, dist(x_lo): +42mm +/- 0.1mm, normal: -x }
        datum wall_top: Plane { parallel: floor, dist(floor): +15mm +/- 0.1mm }
        datum boss_top: Plane { parallel: floor, dist(floor): +5.0mm +/- 0.05mm }
        datum boss_ax: Axis { perpendicular: floor, pos: x = 5mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                              tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum boss_ax_2: Axis { perpendicular: floor, pos: x = 39mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                                tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum cut: Axis { perpendicular: x_lo, pos: y = 15.0mm +/- 0.1mm, pos: z = 6.6mm +/- 0.1mm, d: 12mm +/- 0.2mm }
        body: block(on: floor_out, size: [45mm, 30mm, 3.0mm], from: [x_lo, y_lo]) + block(between: [floor, wall_top], size: [3mm, 30mm], from: [x_wall, y_lo])
            + cylinder(axis: boss_ax, between: [floor, boss_top], d: 6mm) + cylinder(axis: boss_ax_2, between: [floor, boss_top], d: 6mm) - cylinder(axis: cut, from: x_lo, span: 41mm..=46mm)
            on skeleton;
    }
    frame enc.drf from datums(enc.floor, enc.x_lo, enc.y_lo);
    mate pcb_enc: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    mate pcb_enc_2: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax_2, hole: pcb.mh2, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    check vin: cutout(enc.cut, pcb.connector(j1)) { require aligned_y: offset_y.wc within -0.5mm..=0.5mm over boundary.temp_op; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:b1@r1.board_mech as pcb;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part enc: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum floor: Plane in frame.base { pos: z = 0mm, normal: z }
        datum floor_out: Plane { parallel: floor, dist(floor): -3.0mm +/- 0.1mm, normal: -z }
        datum x_lo: Plane { perpendicular: floor, pos: x = 0mm, normal: -x }
        datum y_lo: Plane { perpendicular: floor, pos: y = 0mm, normal: -y }
        datum x_wall: Plane { parallel: x_lo, dist(x_lo): +42mm +/- 0.1mm, normal: -x }
        datum wall_top: Plane { parallel: floor, dist(floor): +15mm +/- 0.1mm }
        datum boss_top: Plane { parallel: floor, dist(floor): +5.0mm +/- 0.05mm }
        datum boss_ax: Axis { perpendicular: floor, pos: x = 5mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                              tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum boss_ax_2: Axis { perpendicular: floor, pos: x = 39mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                                tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum cut: Axis { perpendicular: x_lo, pos: y = 15.0mm +/- 0.1mm, pos: z = 6.6mm +/- 0.1mm, d: 12mm +/- 0.2mm }
        body: block(on: floor_out, size: [45mm, 30mm, 3.0mm], from: [x_lo, y_lo]) + block(between: [floor, wall_top], size: [3mm, 30mm], from: [x_wall, y_lo])
            + cylinder(axis: boss_ax, between: [floor, boss_top], d: 6mm) + cylinder(axis: boss_ax_2, between: [floor, boss_top], d: 6mm) - cylinder(axis: cut, from: x_lo, span: 41mm..=46mm)
            on skeleton;
    }
    frame enc.drf from datums(enc.floor, enc.x_lo, enc.y_lo);
    mate pcb_enc: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax, hole: pcb.mh1, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    mate pcb_enc_2: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax_2, hole: pcb.mh2, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    check vin: cutout(enc.cut, pcb.connector(j1)) { require aligned_y: offset_y.wc within -0.5mm..=0.5mm over boundary.temp_op; }
}
```

### H52017 fastened_hole_off_axis (hematite)

Rule: The holes and tapped axes of one fastened pattern coincide at nominal.

```toml
# case: conformance/hematite/H52017_fastened_hole_off_axis/
schema = 1
code = "H52017"
slug = "fastened_hole_off_axis"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:37:5"
message_contains = ["pcb_enc_2", "0.6mm"]
witness = { mate = "pcb_enc_2", offset = "0.6mm" }
[accept]
allow = []
```
refuse: the `H52201 cutout_misaligned` accept workspace with the carry's `mh2` at `pos = "[37.6mm, 3mm]"` (hole spacing 34.6mm against a tapped spacing of 34mm). accept: the same workspace unchanged. Files:

refuse/carries:
```toml
board_mech_b1 = { thickness = "1.6mm +/- 0.16mm ~ norm(3sigma)", alpha_z = "50[ppm/K]..=70[ppm/K]", alpha_xy = "14[ppm/K]..=17[ppm/K]", mounting_holes = { mh1 = { pos = "[3mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false }, mh2 = { pos = "[37.6mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false } }, connectors = { j1 = { pose = "[40mm, 13mm, 0mm] facing +x", access_box = "box(8mm, 8mm, 6mm)", facet = "hdr@9c2e" } }, thermal_pads = { q1 = { area = "30[mm^2]", side = ".mount_face", k_z = "10[W/(m*K)]..=15[W/(m*K)]", pose = "[20mm, 15mm]" } }, height_max = { mount_face = "5mm", far_face = "0mm" } }
```
accept/carries:
```toml
board_mech_b1 = { thickness = "1.6mm +/- 0.16mm ~ norm(3sigma)", alpha_z = "50[ppm/K]..=70[ppm/K]", alpha_xy = "14[ppm/K]..=17[ppm/K]", mounting_holes = { mh1 = { pos = "[3mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false }, mh2 = { pos = "[37mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false } }, connectors = { j1 = { pose = "[40mm, 13mm, 0mm] facing +x", access_box = "box(8mm, 8mm, 6mm)", facet = "hdr@9c2e" } }, thermal_pads = { q1 = { area = "30[mm^2]", side = ".mount_face", k_z = "10[W/(m*K)]..=15[W/(m*K)]", pose = "[20mm, 15mm]" } }, height_max = { mount_face = "5mm", far_face = "0mm" } }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:b1@r1.board_mech as pcb;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part enc: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum floor: Plane in frame.base { pos: z = 0mm, normal: z }
        datum floor_out: Plane { parallel: floor, dist(floor): -3.0mm +/- 0.1mm, normal: -z }
        datum x_lo: Plane { perpendicular: floor, pos: x = 0mm, normal: -x }
        datum y_lo: Plane { perpendicular: floor, pos: y = 0mm, normal: -y }
        datum x_wall: Plane { parallel: x_lo, dist(x_lo): +42mm +/- 0.1mm, normal: -x }
        datum wall_top: Plane { parallel: floor, dist(floor): +15mm +/- 0.1mm }
        datum boss_top: Plane { parallel: floor, dist(floor): +5.0mm +/- 0.05mm }
        datum boss_ax: Axis { perpendicular: floor, pos: x = 5mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                              tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum boss_ax_2: Axis { perpendicular: floor, pos: x = 39mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                                tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum cut: Axis { perpendicular: x_lo, pos: y = 15.0mm +/- 0.1mm, pos: z = 6.6mm +/- 0.1mm, d: 12mm +/- 0.2mm }
        body: block(on: floor_out, size: [45mm, 30mm, 3.0mm], from: [x_lo, y_lo]) + block(between: [floor, wall_top], size: [3mm, 30mm], from: [x_wall, y_lo])
            + cylinder(axis: boss_ax, between: [floor, boss_top], d: 6mm) + cylinder(axis: boss_ax_2, between: [floor, boss_top], d: 6mm) - cylinder(axis: cut, from: x_lo, span: 41mm..=46mm)
            on skeleton;
    }
    frame enc.drf from datums(enc.floor, enc.x_lo, enc.y_lo);
    mate pcb_enc: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax, hole: pcb.mh1, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    mate pcb_enc_2: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax_2, hole: pcb.mh2, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    check vin: cutout(enc.cut, pcb.connector(j1)) { require aligned_y: offset_y.wc within -0.5mm..=0.5mm over boundary.temp_op; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:b1@r1.board_mech as pcb;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part enc: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum floor: Plane in frame.base { pos: z = 0mm, normal: z }
        datum floor_out: Plane { parallel: floor, dist(floor): -3.0mm +/- 0.1mm, normal: -z }
        datum x_lo: Plane { perpendicular: floor, pos: x = 0mm, normal: -x }
        datum y_lo: Plane { perpendicular: floor, pos: y = 0mm, normal: -y }
        datum x_wall: Plane { parallel: x_lo, dist(x_lo): +42mm +/- 0.1mm, normal: -x }
        datum wall_top: Plane { parallel: floor, dist(floor): +15mm +/- 0.1mm }
        datum boss_top: Plane { parallel: floor, dist(floor): +5.0mm +/- 0.05mm }
        datum boss_ax: Axis { perpendicular: floor, pos: x = 5mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                              tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum boss_ax_2: Axis { perpendicular: floor, pos: x = 39mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                                tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum cut: Axis { perpendicular: x_lo, pos: y = 15.0mm +/- 0.1mm, pos: z = 6.6mm +/- 0.1mm, d: 12mm +/- 0.2mm }
        body: block(on: floor_out, size: [45mm, 30mm, 3.0mm], from: [x_lo, y_lo]) + block(between: [floor, wall_top], size: [3mm, 30mm], from: [x_wall, y_lo])
            + cylinder(axis: boss_ax, between: [floor, boss_top], d: 6mm) + cylinder(axis: boss_ax_2, between: [floor, boss_top], d: 6mm) - cylinder(axis: cut, from: x_lo, span: 41mm..=46mm)
            on skeleton;
    }
    frame enc.drf from datums(enc.floor, enc.x_lo, enc.y_lo);
    mate pcb_enc: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax, hole: pcb.mh1, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    mate pcb_enc_2: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax_2, hole: pcb.mh2, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    check vin: cutout(enc.cut, pcb.connector(j1)) { require aligned_y: offset_y.wc within -0.5mm..=0.5mm over boundary.temp_op; }
}
```

### H52101 process_cannot_hold (hematite)

Rule: A tolerance finer than the named operation holds is refused.

```toml
# case: conformance/hematite/H52101_process_cannot_hold/
schema = 1
code = "H52101"
slug = "process_cannot_hold"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:19:92"
message_contains = ["blk.bore", "IT7", "acme.cnc_3axis.drill"]
witness = { datum = "blk.bore", grade = "IT7", holds = "IT10..=IT12" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 10mm +/- H7, made_by: .drill }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 10mm +/- f7 }
        body: cylinder(axis: shank, l: 10mm) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 10mm +/- H7, made_by: .ream }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 10mm +/- f7 }
        body: cylinder(axis: shank, l: 10mm) on skeleton;
    }
}
```

### H52102 below_min_wall (hematite)

Rule: A wall under the process row's `min_wall` is refused.

```toml
# case: conformance/hematite/H52102_below_min_wall/
schema = 1
code = "H52102"
slug = "below_min_wall"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:19:48"
message_contains = ["shell", "0.3mm", "acme.cnc_3axis.min_wall"]
witness = { part = "shell", wall = "0.25mm..=0.35mm", min_wall = "0.5mm" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part shell: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +0.3mm +/- 0.05mm }
        body: plate(on: a, size: [40mm, 30mm], t: 0.3mm) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part shell: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +1.0mm +/- 0.05mm }
        body: plate(on: a, size: [40mm, 30mm], t: 1.0mm) on skeleton;
    }
}
```

### H52103 below_min_hole (hematite)

Rule: A hole under the process row's `min_hole` is refused.

```toml
# case: conformance/hematite/H52103_below_min_hole/
schema = 1
code = "H52103"
slug = "below_min_hole"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:19:76"
message_contains = ["blk.bore", "0.8mm", "min_hole"]
witness = { datum = "blk.bore", d = "0.75mm..=0.85mm", min_hole = "1.0mm" }
[accept]
allow = []
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 0.8mm +/- 0.05mm, made_by: .drill }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 0.7mm +/- 0.02mm }
        body: cylinder(axis: shank, l: 10mm) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum bore: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm, d: 1.2mm +/- 0.05mm, made_by: .drill }
        body: block(on: a, size: [40mm, 30mm, 10mm]) - cylinder(axis: bore, l: 10mm) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 1.1mm +/- 0.02mm }
        body: cylinder(axis: shank, l: 10mm) on skeleton;
    }
}
```

### H52104 bend_below_min (hematite)

Rule: (v0.5) A bend radius under the process row's `bend_r_min(t)` is refused; the case is held in the suite and enabled when the tier ships.

```toml
# case: conformance/hematite/H52104_bend_below_min/
schema = 1
code = "H52104"
slug = "bend_below_min"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:19:9"
message_contains = ["bend_1", "0.5mm", "bend_r_min(1.5mm)"]
witness = { edge = "bracket_s.bend_1", r = "0.4mm..=0.6mm", min = "1.5mm" }
[accept]
allow = []
```

refuse/carries:
```toml
body_bracket_s = { header_units = "mm", shape_tol = "0.01mm", thickness = "1.5mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "800[mm^2]" }, { id = "s2,-,0", type = "plane", params = "x=0mm normal=-x", area = "500[mm^2]" }, { id = "s3,+,0", type = "cylinder", params = "axis y, r=0.5mm", area = "40[mm^2]" } ] }
```
accept/carries:
```toml
body_bracket_s = { header_units = "mm", shape_tol = "0.01mm", thickness = "1.5mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "800[mm^2]" }, { id = "s2,-,0", type = "plane", params = "x=0mm normal=-x", area = "500[mm^2]" }, { id = "s3,+,0", type = "cylinder", params = "axis y, r=1.5mm", area = "40[mm^2]" } ] }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part bracket_s: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.sheet_brake),
        datum web: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum flange: Plane { perpendicular: web, pos: x = 0mm, normal: -x }
        edge bend_1: Bend { between: [web, flange], r: 0.5mm +/- 0.1mm }
        body: feldspar.cad.step("cad/bracket_s.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part bracket_s: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.sheet_brake),
        datum web: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum flange: Plane { perpendicular: web, pos: x = 0mm, normal: -x }
        edge bend_1: Bend { between: [web, flange], r: 1.5mm +/- 0.1mm }
        body: feldspar.cad.step("cad/bracket_s.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
}
```

### H52105 draft_missing (hematite)

Rule: A wall of a part made by a process with `draft_min` has an `angle(pull)` relation.

```toml
# case: conformance/hematite/H52105_draft_missing/
schema = 1
code = "H52105"
slug = "draft_missing"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:19:9"
message_contains = ["housing_c.wall", "angle(pull)"]
witness = { datum = "housing_c.wall" }
[accept]
allow = []
```

refuse/carries:
```toml
body_housing_c = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,-,0", type = "plane", params = "x=0mm normal=-x", area = "300[mm^2]" }, { id = "s3,+,0", type = "cylinder", params = "axis z at x=20mm y=15mm, r=4mm", area = "250[mm^2]" } ] }
```
accept/carries:
```toml
body_housing_c = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,-,0", type = "plane", params = "x=0mm normal=-x tilted 1.5deg about y", area = "300[mm^2]" }, { id = "s3,+,0", type = "cylinder", params = "axis z at x=20mm y=15mm, r=4mm", area = "250[mm^2]" } ] }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.a356_t6_casting { condition: .t6, product_form: .casting, thickness: 2mm..=20mm,
        valid: { temp: -50degC..=100degC } }
    part housing_c: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.die_cast),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum pull: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm }
        datum wall: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        body: feldspar.cad.step("cad/housing_c.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.a356_t6_casting { condition: .t6, product_form: .casting, thickness: 2mm..=20mm,
        valid: { temp: -50degC..=100degC } }
    part housing_c: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.die_cast),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum pull: Axis { perpendicular: a, pos: x = 20mm, pos: y = 15mm }
        datum wall: Plane { angle(pull): 1.5deg +/- 0.5deg, pos: x = 0mm, normal: -x }
        body: feldspar.cad.step("cad/housing_c.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
}
```

### H52201 cutout_misaligned (hematite)

Rule: A cutout offset outside its bound is refused with offsets and sensitivities.

```toml
# case: conformance/hematite/H52201_cutout_misaligned/
schema = 1
code = "H52201"
slug = "cutout_misaligned"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:39:53"
message_contains = ["vin", "offset_y", "enc.cut"]
witness = { check = "vin", offset_y = "0.34mm..=1.26mm" }
[accept]
allow = []
```

refuse/carries:
```toml
board_mech_b1 = { thickness = "1.6mm +/- 0.16mm ~ norm(3sigma)", alpha_z = "50[ppm/K]..=70[ppm/K]", alpha_xy = "14[ppm/K]..=17[ppm/K]", mounting_holes = { mh1 = { pos = "[3mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false }, mh2 = { pos = "[37mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false } }, connectors = { j1 = { pose = "[40mm, 13mm, 0mm] facing +x", access_box = "box(8mm, 8mm, 6mm)", facet = "hdr@9c2e" } }, thermal_pads = { q1 = { area = "30[mm^2]", side = ".mount_face", k_z = "10[W/(m*K)]..=15[W/(m*K)]", pose = "[20mm, 15mm]" } }, height_max = { mount_face = "5mm", far_face = "0mm" } }
```
accept/carries:
```toml
board_mech_b1 = { thickness = "1.6mm +/- 0.16mm ~ norm(3sigma)", alpha_z = "50[ppm/K]..=70[ppm/K]", alpha_xy = "14[ppm/K]..=17[ppm/K]", mounting_holes = { mh1 = { pos = "[3mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false }, mh2 = { pos = "[37mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false } }, connectors = { j1 = { pose = "[40mm, 13mm, 0mm] facing +x", access_box = "box(8mm, 8mm, 6mm)", facet = "hdr@9c2e" } }, thermal_pads = { q1 = { area = "30[mm^2]", side = ".mount_face", k_z = "10[W/(m*K)]..=15[W/(m*K)]", pose = "[20mm, 15mm]" } }, height_max = { mount_face = "5mm", far_face = "0mm" } }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:b1@r1.board_mech as pcb;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part enc: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum floor: Plane in frame.base { pos: z = 0mm, normal: z }
        datum floor_out: Plane { parallel: floor, dist(floor): -3.0mm +/- 0.1mm, normal: -z }
        datum x_lo: Plane { perpendicular: floor, pos: x = 0mm, normal: -x }
        datum y_lo: Plane { perpendicular: floor, pos: y = 0mm, normal: -y }
        datum x_wall: Plane { parallel: x_lo, dist(x_lo): +42mm +/- 0.1mm, normal: -x }
        datum wall_top: Plane { parallel: floor, dist(floor): +15mm +/- 0.1mm }
        datum boss_top: Plane { parallel: floor, dist(floor): +5.0mm +/- 0.05mm }
        datum boss_ax: Axis { perpendicular: floor, pos: x = 5mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                              tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum boss_ax_2: Axis { perpendicular: floor, pos: x = 39mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                                tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum cut: Axis { perpendicular: x_lo, pos: y = 15.8mm +/- 0.1mm, pos: z = 6.6mm +/- 0.1mm, d: 12mm +/- 0.2mm }
        body: block(on: floor_out, size: [45mm, 30mm, 3.0mm], from: [x_lo, y_lo]) + block(between: [floor, wall_top], size: [3mm, 30mm], from: [x_wall, y_lo])
            + cylinder(axis: boss_ax, between: [floor, boss_top], d: 6mm) + cylinder(axis: boss_ax_2, between: [floor, boss_top], d: 6mm) - cylinder(axis: cut, from: x_lo, span: 41mm..=46mm)
            on skeleton;
    }
    frame enc.drf from datums(enc.floor, enc.x_lo, enc.y_lo);
    mate pcb_enc: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax, hole: pcb.mh1, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    mate pcb_enc_2: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax_2, hole: pcb.mh2, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    check vin: cutout(enc.cut, pcb.connector(j1)) { require aligned_y: offset_y.wc within -0.5mm..=0.5mm over boundary.temp_op; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:b1@r1.board_mech as pcb;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part enc: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum floor: Plane in frame.base { pos: z = 0mm, normal: z }
        datum floor_out: Plane { parallel: floor, dist(floor): -3.0mm +/- 0.1mm, normal: -z }
        datum x_lo: Plane { perpendicular: floor, pos: x = 0mm, normal: -x }
        datum y_lo: Plane { perpendicular: floor, pos: y = 0mm, normal: -y }
        datum x_wall: Plane { parallel: x_lo, dist(x_lo): +42mm +/- 0.1mm, normal: -x }
        datum wall_top: Plane { parallel: floor, dist(floor): +15mm +/- 0.1mm }
        datum boss_top: Plane { parallel: floor, dist(floor): +5.0mm +/- 0.05mm }
        datum boss_ax: Axis { perpendicular: floor, pos: x = 5mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                              tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum boss_ax_2: Axis { perpendicular: floor, pos: x = 39mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                                tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum cut: Axis { perpendicular: x_lo, pos: y = 15.0mm +/- 0.1mm, pos: z = 6.6mm +/- 0.1mm, d: 12mm +/- 0.2mm }
        body: block(on: floor_out, size: [45mm, 30mm, 3.0mm], from: [x_lo, y_lo]) + block(between: [floor, wall_top], size: [3mm, 30mm], from: [x_wall, y_lo])
            + cylinder(axis: boss_ax, between: [floor, boss_top], d: 6mm) + cylinder(axis: boss_ax_2, between: [floor, boss_top], d: 6mm) - cylinder(axis: cut, from: x_lo, span: 41mm..=46mm)
            on skeleton;
    }
    frame enc.drf from datums(enc.floor, enc.x_lo, enc.y_lo);
    mate pcb_enc: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax, hole: pcb.mh1, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    mate pcb_enc_2: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax_2, hole: pcb.mh2, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    check vin: cutout(enc.cut, pcb.connector(j1)) { require aligned_y: offset_y.wc within -0.5mm..=0.5mm over boundary.temp_op; }
}
```

### H52202 access_blocked (hematite)

Rule: A connector access box intersects no other solid.

```toml
# case: conformance/hematite/H52202_access_blocked/
schema = 1
code = "H52202"
slug = "access_blocked"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:39:22"
message_contains = ["j1", "enc"]
witness = { connector = "pcb.connector(j1)", part = "enc" }
[accept]
allow = []
```

refuse/carries:
```toml
board_mech_b1 = { thickness = "1.6mm +/- 0.16mm ~ norm(3sigma)", alpha_z = "50[ppm/K]..=70[ppm/K]", alpha_xy = "14[ppm/K]..=17[ppm/K]", mounting_holes = { mh1 = { pos = "[3mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false }, mh2 = { pos = "[37mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false } }, connectors = { j1 = { pose = "[40mm, 13mm, 0mm] facing +x", access_box = "box(8mm, 8mm, 6mm)", facet = "hdr@9c2e" } }, thermal_pads = { q1 = { area = "30[mm^2]", side = ".mount_face", k_z = "10[W/(m*K)]..=15[W/(m*K)]", pose = "[20mm, 15mm]" } }, height_max = { mount_face = "5mm", far_face = "0mm" } }
```
accept/carries:
```toml
board_mech_b1 = { thickness = "1.6mm +/- 0.16mm ~ norm(3sigma)", alpha_z = "50[ppm/K]..=70[ppm/K]", alpha_xy = "14[ppm/K]..=17[ppm/K]", mounting_holes = { mh1 = { pos = "[3mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false }, mh2 = { pos = "[37mm, 3mm]", d = "3.2mm +/- 0.1mm", plated = false } }, connectors = { j1 = { pose = "[40mm, 13mm, 0mm] facing +x", access_box = "box(8mm, 8mm, 6mm)", facet = "hdr@9c2e" } }, thermal_pads = { q1 = { area = "30[mm^2]", side = ".mount_face", k_z = "10[W/(m*K)]..=15[W/(m*K)]", pose = "[20mm, 15mm]" } }, height_max = { mount_face = "5mm", far_face = "0mm" } }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:b1@r1.board_mech as pcb;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part enc: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum floor: Plane in frame.base { pos: z = 0mm, normal: z }
        datum floor_out: Plane { parallel: floor, dist(floor): -3.0mm +/- 0.1mm, normal: -z }
        datum x_lo: Plane { perpendicular: floor, pos: x = 0mm, normal: -x }
        datum y_lo: Plane { perpendicular: floor, pos: y = 0mm, normal: -y }
        datum x_wall: Plane { parallel: x_lo, dist(x_lo): +42mm +/- 0.1mm, normal: -x }
        datum wall_top: Plane { parallel: floor, dist(floor): +15mm +/- 0.1mm }
        datum boss_top: Plane { parallel: floor, dist(floor): +5.0mm +/- 0.05mm }
        datum boss_ax: Axis { perpendicular: floor, pos: x = 5mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                              tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum boss_ax_2: Axis { perpendicular: floor, pos: x = 39mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                                tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum cut: Axis { perpendicular: x_lo, pos: y = 15.0mm +/- 0.1mm, pos: z = 6.6mm +/- 0.1mm, d: 8mm +/- 0.2mm }
        body: block(on: floor_out, size: [45mm, 30mm, 3.0mm], from: [x_lo, y_lo]) + block(between: [floor, wall_top], size: [3mm, 30mm], from: [x_wall, y_lo])
            + cylinder(axis: boss_ax, between: [floor, boss_top], d: 6mm) + cylinder(axis: boss_ax_2, between: [floor, boss_top], d: 6mm) - cylinder(axis: cut, from: x_lo, span: 41mm..=46mm)
            on skeleton;
    }
    frame enc.drf from datums(enc.floor, enc.x_lo, enc.y_lo);
    mate pcb_enc: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax, hole: pcb.mh1, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    mate pcb_enc_2: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax_2, hole: pcb.mh2, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    check j1_access: access(pcb.connector(j1)) { require reachable: clear; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:b1@r1.board_mech as pcb;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part enc: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum floor: Plane in frame.base { pos: z = 0mm, normal: z }
        datum floor_out: Plane { parallel: floor, dist(floor): -3.0mm +/- 0.1mm, normal: -z }
        datum x_lo: Plane { perpendicular: floor, pos: x = 0mm, normal: -x }
        datum y_lo: Plane { perpendicular: floor, pos: y = 0mm, normal: -y }
        datum x_wall: Plane { parallel: x_lo, dist(x_lo): +42mm +/- 0.1mm, normal: -x }
        datum wall_top: Plane { parallel: floor, dist(floor): +15mm +/- 0.1mm }
        datum boss_top: Plane { parallel: floor, dist(floor): +5.0mm +/- 0.05mm }
        datum boss_ax: Axis { perpendicular: floor, pos: x = 5mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                              tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum boss_ax_2: Axis { perpendicular: floor, pos: x = 39mm basic, pos: y = 5mm basic, position: 0.1mm rfs in enc.drf,
                                tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        datum cut: Axis { perpendicular: x_lo, pos: y = 15.0mm +/- 0.1mm, pos: z = 6.6mm +/- 0.1mm, d: 12mm +/- 0.2mm }
        body: block(on: floor_out, size: [45mm, 30mm, 3.0mm], from: [x_lo, y_lo]) + block(between: [floor, wall_top], size: [3mm, 30mm], from: [x_wall, y_lo])
            + cylinder(axis: boss_ax, between: [floor, boss_top], d: 6mm) + cylinder(axis: boss_ax_2, between: [floor, boss_top], d: 6mm) - cylinder(axis: cut, from: x_lo, span: 41mm..=46mm)
            on skeleton;
    }
    frame enc.drf from datums(enc.floor, enc.x_lo, enc.y_lo);
    mate pcb_enc: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax, hole: pcb.mh1, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    mate pcb_enc_2: Fastened { a: pcb.far_face, b: enc.boss_top, axis: enc.boss_ax_2, hole: pcb.mh2, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack], engagement_min: 1.0 * 3mm source "shop standard r3" }
    check j1_access: access(pcb.connector(j1)) { require reachable: clear; }
}
```

### H52203 route_bend_below_min (hematite)

Rule: Every interior waypoint's `bend_r.wc.lo` is at least the cable's `min_bend_r`.

```toml
# case: conformance/hematite/H52203_route_bend_below_min/
schema = 1
code = "H52203"
slug = "route_bend_below_min"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:23:128"
message_contains = ["w1", "p1", "11mm", "25mm"]
witness = { route = "w1", waypoint = "p1", bend_r = "11mm", min_bend_r = "25mm" }
[accept]
allow = []
```

refuse/carries:
```toml
cable_mech_harness_a = { w1 = { od = "6mm", min_bend_r = "25mm", mass_per_m = "40g", length = "1m", ends = [] } }
```
accept/carries:
```toml
cable_mech_harness_a = { w1 = { od = "6mm", min_bend_r = "25mm", mass_per_m = "40g", length = "1m", ends = [] } }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:harness_a.cable_mech as harness;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    keepin bay: Box { on: blk.b, size: [40mm, 30mm, 20mm] }
    route w1: harness.w1 { through: [bay], waypoints: [p0: [0mm, 0mm, 12mm] in frame.base, p1: [20mm, 0mm, 12mm] in frame.base bend_r 11mm..=12mm, p2: [20mm, 20mm, 12mm] in frame.base] }
    check r1: route(w1) { require bends_ok: bend_margin >= 0mm; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:harness_a.cable_mech as harness;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    keepin bay: Box { on: blk.b, size: [40mm, 30mm, 20mm] }
    route w1: harness.w1 { through: [bay], waypoints: [p0: [0mm, 0mm, 12mm] in frame.base, p1: [20mm, 0mm, 12mm] in frame.base bend_r 25mm..=30mm, p2: [20mm, 20mm, 12mm] in frame.base] }
    check r1: route(w1) { require bends_ok: bend_margin >= 0mm; }
}
```

### H52204 route_through_keepout_missing (hematite)

Rule: Every `through:` entry of a route names a declared `keepin` or `keepout`.

```toml
# case: conformance/hematite/H52204_route_through_keepout_missing/
schema = 1
code = "H52204"
slug = "route_through_keepout_missing"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:23:38"
message_contains = ["w1", "blk.b"]
witness = { route = "w1", entry = "blk.b" }
[accept]
allow = []
```

refuse/carries:
```toml
cable_mech_harness_a = { w1 = { od = "6mm", min_bend_r = "25mm", mass_per_m = "40g", length = "1m", ends = [] } }
```
accept/carries:
```toml
cable_mech_harness_a = { w1 = { od = "6mm", min_bend_r = "25mm", mass_per_m = "40g", length = "1m", ends = [] } }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:harness_a.cable_mech as harness;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    keepin bay: Box { on: blk.b, size: [40mm, 30mm, 20mm] }
    route w1: harness.w1 { through: [blk.b], waypoints: [p0: [0mm, 0mm, 12mm] in frame.base, p1: [20mm, 0mm, 12mm] in frame.base bend_r 25mm..=30mm, p2: [20mm, 20mm, 12mm] in frame.base] }
    check r1: route(w1) { require bends_ok: bend_margin >= 0mm; }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:harness_a.cable_mech as harness;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    keepin bay: Box { on: blk.b, size: [40mm, 30mm, 20mm] }
    route w1: harness.w1 { through: [bay], waypoints: [p0: [0mm, 0mm, 12mm] in frame.base, p1: [20mm, 0mm, 12mm] in frame.base bend_r 25mm..=30mm, p2: [20mm, 20mm, 12mm] in frame.base] }
    check r1: route(w1) { require bends_ok: bend_margin >= 0mm; }
}
```

### H52301 uninspectable (hematite)

Rule: (v0.5) A claim released on bench evidence reads only quantities some instrument measures; the case is held in the suite and enabled when the tier ships.

```toml
# case: conformance/hematite/H52301_uninspectable/
schema = 1
code = "H52301"
slug = "uninspectable"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:24:17"
message_contains = ["t.e1.r_ok", "blk.rim.r"]
witness = { claim = "t.e1.r_ok", quantity = "blk.rim.r" }
[accept]
allow = []
```

refuse/carries:
```toml
body_blk = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=10mm normal=+z", area = "1160[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0mm normal=-x", area = "270[mm^2]" }, { id = "s4,+,0", type = "plane", params = "x=40mm normal=+x", area = "300[mm^2]" }, { id = "s5,-,0", type = "plane", params = "y=0mm normal=-y", area = "470[mm^2]" }, { id = "s6,+,0", type = "plane", params = "y=30mm normal=+y", area = "470[mm^2]" }, { id = "s7,+,0", type = "cylinder", params = "axis y, x=1mm z=9mm, r=1.0mm", area = "47[mm^2]" } ] }
```
accept/carries:
```toml
body_blk = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=10mm normal=+z", area = "1160[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0mm normal=-x", area = "270[mm^2]" }, { id = "s4,+,0", type = "plane", params = "x=40mm normal=+x", area = "300[mm^2]" }, { id = "s5,-,0", type = "plane", params = "y=0mm normal=-y", area = "470[mm^2]" }, { id = "s6,+,0", type = "plane", params = "y=30mm normal=+y", area = "470[mm^2]" }, { id = "s7,+,0", type = "cylinder", params = "axis y, x=1mm z=9mm, r=1.0mm", area = "47[mm^2]" } ] }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        edge rim: Blend { between: [b, x_lo], r: 1mm +/- 0.2mm }
        body: feldspar.cad.step("cad/blk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
    check e1: edge(blk.rim) { require r_ok: r within 0.8mm..=1.2mm; }
    check insp: inspectable(e1.r_ok) { }
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        edge rim: Blend { between: [b, x_lo], r: 1mm +/- 0.2mm }
        body: feldspar.cad.step("cad/blk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
    check e1: edge(blk.rim) { require r_ok: r within 0.8mm..=1.2mm; }
    check insp: inspectable(e1.r_ok) { }
    part rad_g: Instrument { measures: blk.rim.r, accuracy: 0.01mm, origin: .shop_measured(cpk: 1.33, n: 30, date: "2026-10-01"), expires: "2027-10-01" } source "cal cert 1102"
}
```

### H52302 instrument_uncalibrated (hematite)

Rule: (v0.5) An instrument has an unexpired calibration row; the case is held in the suite and enabled when the tier ships.

```toml
# case: conformance/hematite/H52302_instrument_uncalibrated/
schema = 1
code = "H52302"
slug = "instrument_uncalibrated"
emitter = "hematite"
stage = 5
[[refuse]]
at = "src/t.hem:25:5"
message_contains = ["rad_g", "2026-01-01"]
witness = { instrument = "rad_g", expired = "2026-01-01" }
[accept]
allow = []
```

refuse/carries:
```toml
body_blk = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=10mm normal=+z", area = "1160[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0mm normal=-x", area = "270[mm^2]" }, { id = "s4,+,0", type = "plane", params = "x=40mm normal=+x", area = "300[mm^2]" }, { id = "s5,-,0", type = "plane", params = "y=0mm normal=-y", area = "470[mm^2]" }, { id = "s6,+,0", type = "plane", params = "y=30mm normal=+y", area = "470[mm^2]" }, { id = "s7,+,0", type = "cylinder", params = "axis y, x=1mm z=9mm, r=1.0mm", area = "47[mm^2]" } ] }
```
accept/carries:
```toml
body_blk = { header_units = "mm", shape_tol = "0.01mm", faces = [ { id = "s1,-,0", type = "plane", params = "z=0mm normal=-z", area = "1200[mm^2]" }, { id = "s2,+,0", type = "plane", params = "z=10mm normal=+z", area = "1160[mm^2]" }, { id = "s3,-,0", type = "plane", params = "x=0mm normal=-x", area = "270[mm^2]" }, { id = "s4,+,0", type = "plane", params = "x=40mm normal=+x", area = "300[mm^2]" }, { id = "s5,-,0", type = "plane", params = "y=0mm normal=-y", area = "470[mm^2]" }, { id = "s6,+,0", type = "plane", params = "y=30mm normal=+y", area = "470[mm^2]" }, { id = "s7,+,0", type = "cylinder", params = "axis y, x=1mm z=9mm, r=1.0mm", area = "47[mm^2]" } ] }
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        edge rim: Blend { between: [b, x_lo], r: 1mm +/- 0.2mm }
        body: feldspar.cad.step("cad/blk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
    check e1: edge(blk.rim) { require r_ok: r within 0.8mm..=1.2mm; }
    check insp: inspectable(e1.r_ok) { }
    part rad_g: Instrument { measures: blk.rim.r, accuracy: 0.01mm, origin: .shop_measured(cpk: 1.33, n: 30, date: "2026-10-01"), expires: "2026-01-01" } source "cal cert 1102"
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        datum x_lo: Plane { perpendicular: a, pos: x = 0mm, normal: -x }
        edge rim: Blend { between: [b, x_lo], r: 1mm +/- 0.2mm }
        body: feldspar.cad.step("cad/blk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
    check e1: edge(blk.rim) { require r_ok: r within 0.8mm..=1.2mm; }
    check insp: inspectable(e1.r_ok) { }
    part rad_g: Instrument { measures: blk.rim.r, accuracy: 0.01mm, origin: .shop_measured(cpk: 1.33, n: 30, date: "2026-10-01"), expires: "2027-10-01" } source "cal cert 1102"
}
```

### H52401 part_temp_refuted (fluorite)

Rule: fluorite refutes a `part_temp` row when a node standing for the part exceeds `limit.hi` at a witness corner of some state (fluorite 3.1; v0 refutes no lower limit).

Case: `conformance/fluorite/H52401_part_temp_refuted/`, held by the emitter's suite (fluorite cards, `### H52401 part_temp_refuted (fluorite)`; CANON K3, lithos 11.11 rule 3).

### H52402 part_temp_unproved (hematite)

Rule: An `Obligation@1` row with no `proved` or `refuted(..)` proof from its prover is refused at the ledger join under the owning product's code (CANON K3).

```toml
# case: conformance/hematite/H52402_part_temp_unproved/
schema = 1
code = "H52402"
slug = "part_temp_unproved"
emitter = "kernel(ledger_join)"
stage = 5
[[refuse]]
at = "src/t.hem:32:5"
message_contains = ["hematite:t.part_temp.blk", "fluorite:cool_t"]
witness = { row = "hematite:t.part_temp.blk" }
[accept]
allow = []
```

refuse/carries:
```toml
proofs = []
```
accept/carries:
```toml
proofs = [{ id = "fluorite:cool_t.proof.thermal_intent.part_temp.blk", proves = "hematite:t.part_temp.blk", outcome = "proved" }]
```

refuse/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part sink: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum top: Plane in frame.base { pos: z = 0mm, normal: z }
        datum bot2: Plane { parallel: top, dist(top): -8mm +/- 0.1mm }
        body: block(on: top, size: [40mm, 30mm, 8mm]) on skeleton;
    }
    mate blk_sink: Fixed { a: blk.a, b: sink.top, paths: [heat],
        contact: { area: 1000[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .dry(h_contact: 2000[W/(m^2*K)]..=4000[W/(m^2*K)]) } source "contact test r1" }
    heat_path to_sink = blk.b -> conduct(blk, len: 10mm, area: 1000[mm^2], source_area: 1000[mm^2]) -> blk_sink;
    carry conductances: Conductances role value { to_sink: to_sink.conductance() }
    require part_temp blk: 0degC..=85degC source "bracket design band r1" proved_by fluorite:cool_t;
}
```

accept/src/t.hem:
```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }
assembly t {
    boundary {
        temp_op: -20degC..=60degC source "case spec",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC } }
    part blk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { normal: -z }
        datum b: Plane { parallel: a, dist(a): +10mm +/- 0.1mm }
        body: block(on: a, size: [40mm, 30mm, 10mm]) on skeleton;
    }
    part sink: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum top: Plane in frame.base { pos: z = 0mm, normal: z }
        datum bot2: Plane { parallel: top, dist(top): -8mm +/- 0.1mm }
        body: block(on: top, size: [40mm, 30mm, 8mm]) on skeleton;
    }
    mate blk_sink: Fixed { a: blk.a, b: sink.top, paths: [heat],
        contact: { area: 1000[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=2MPa source "clamp calc r1",
                   interface: .dry(h_contact: 2000[W/(m^2*K)]..=4000[W/(m^2*K)]) } source "contact test r1" }
    heat_path to_sink = blk.b -> conduct(blk, len: 10mm, area: 1000[mm^2], source_area: 1000[mm^2]) -> blk_sink;
    carry conductances: Conductances role value { to_sink: to_sink.conductance() }
    require part_temp blk: 0degC..=85degC source "bracket design band r1" proved_by fluorite:cool_t;
}
```
### H52501 characteristics_uncited (hematite)

Rule: At release a made part names the drawing that cites its characteristic list.

```toml
# case: conformance/hematite/H52501_characteristics_uncited/
schema = 1
code = "H52501"
slug = "characteristics_uncited"
status = "stub"
emitter = "hematite"
stage = 5
verb = "check --release"
[[refuse]]
at = "src/first.hem:18:5"
message_contains = ["brk", "drawing:"]
witness = { part = "brk" }
[[refuse]]
code = "H52501"
slug = "characteristics_uncited"
at = "src/first.hem:25:5"
message_contains = ["pin", "drawing:"]
witness = { part = "pin" }
[accept]
allow = []
```
refuse: section 15.0 `first.hem` run under `--release` (parts `brk` and `pin` name no `drawing:`), otherwise unchanged (its one counted waiver, the `.assumed` material row, is within its `policy { waivers: 1 }`, and the case lock carries the `verified_against` line for `std.tol.iso`), so no refusal fires but the two `H52501 characteristics_uncited`, one per part (`brk` at 18:5, `pin` at 25:5). accept: a fixture document `dwg/DWG-0001.pdf` whose text layer prints both parts' tokens `A:<hash>` (built by [`fixtures/build_dwg_fixtures.py`](../fixtures/build_dwg_fixtures.py) from the two hashes `view characteristics` prints; standard-library Python, deterministic bytes; [`fixtures/pdf_text.py`](../fixtures/pdf_text.py) is the text-layer test of HEMATITE_SPEC 10.4 for single-byte fonts; it is not the normative extractor), and `drawing: "dwg/DWG-0001.pdf" rev "A" cites "<the hash view characteristics prints>"` on both parts. Also refused (same code, note `document file absent`): the accept workspace with `dwg/DWG-0001.pdf` deleted. Status `stub` (lithos 11.11): the fixture bytes depend on the hashes an implementation computes, so the case is built by this recipe once the reference compiler prints them.

Further cases of this card, stubs under the same recipe: (1) refused: the accept workspace with `pin` given `process: any_of(acme.vendor_lathe)`, a capability row `{operation: .turn, origin: .vendor}`, and its `drawing:` deleted (a part made to print by an outside shop is not purchased; the message names `pin`); (2) refused: `pin` given a process whose every operation row is `.purchased`, with its `drawing:` and its `item:` deleted (note `purchased part unidentified`); (3) accepted: as (2) with `item: "VND-PIN-10" rev "C"` kept and no `drawing:`; (4) refused: specification section 15.5 `esc_box` with `base` and `lid` citing fixture documents and no assembly `drawing:` entry (the message names `esc_box`; its list holds the four `fasteners` rows, the two `align` rows and the contact `pressure` and `.filler` rows); accepted with `drawing: "dwg/DWG-4471-200.pdf" rev "A" cites "<the hash view characteristics(esc_box) prints>",` after `frame lid_f;` and a fixture document printing that token. The span of both release codes is the part's head (`part brk` at `src/first.hem:18:5`; the accept sources add `drawing:` on the existing head line of each part, so the line numbers are those of section 15.0), and the assembly's head for an assembly.

### H52502 characteristics_stale (hematite)

Rule: A part's drawing cites the current characteristic list.

```toml
# case: conformance/hematite/H52502_characteristics_stale/
schema = 1
code = "H52502"
slug = "characteristics_stale"
status = "stub"
emitter = "hematite"
stage = 5
verb = "check --release"
[[refuse]]
at = "src/first.hem:18:5"
message_contains = ["brk", "top.dist(bottom)"]
witness = { part = "brk", rows = ["top.dist(bottom)"] }
[accept]
allow = []
```
refuse: the `H52501 characteristics_uncited` accept workspace, after `view characteristics(brk)` has stored the accept list in the content store, with `dist(bottom): +12mm +/- 0.1mm` edited to `+/- 0.05mm` and `cites` left unchanged. accept: a reissued fixture `dwg/DWG-0001-B.pdf` whose text layer prints the token `B:<new hash>` (built by the same script, which also checks that `dwg/DWG-0001.pdf` does not contain it), and `drawing: "dwg/DWG-0001-B.pdf" rev "B" cites "<new hash>"` on `brk`. Further case of this card, a stub under the same recipe: (1) refused: the same edit with `cites` on `brk` replaced by the new hash and `dwg/DWG-0001.pdf` unchanged (its text holds the old token only; message `cites not found in dwg/DWG-0001.pdf`, witness `{ part = "brk", document = "dwg/DWG-0001.pdf" }`).

## 3. Report cases (cards whose finding is a refuted row)

Each report case is the directory `conformance/hematite/reports/<name>/` with `src/`, `carries/` and `expect_report.txt` (the exact ledger rows `lithos check` prints).

| name | source | expected rows |
|---|---|---|
| `walkway_splice` | specification section 15.3, both versions | first version `walkway.box4_conn.positive proved grade=assumed [authored] method: bearing_stress margin 0.11`; second version the refuted row and path of section 15.3 |
| `washer_engagement` | specification section 15.1 with `fasteners: fast.iso4762.m3x6` (no washer), then with the washer | engagement `4.00mm..=4.80mm` without the washer, `3.45mm..=4.35mm` with it (difference `0.45mm..=0.55mm`); `slot_gap` contributors identical in both |
| `pin_wear` | specification section 15.1 with `wear: drift(0mm..=0.012mm over boundary.life)` on `pin.shank` and `life: 0cycles..=2_000_000cycles source "service plan r1"` | `sensor_mount.pin_fit.not_sloppy refuted c_max 0.0635mm at life=2_000_000cycles, temp_op=85degC` |
| `section_15_examples` | specification sections 15.1-15.6 | the expected reports of section 15 verbatim |
| `lid_bracket` | specification section 15.5 lid | `vin_access.reachable` with the note `bracket_sampled`; with the bracket's outer block shrunk by 1mm, the note `bracket_violated` and `esc_box.vin_access.reachable unproved: no_bracket` |
| `instances` | a file-scope `part brk` (datums in `frame.self`) instanced twice, `part b1 = brk in frame.f1;` and `part b2 = brk in frame.f2;`, with one stack across each | each instance's rows read its own sources (`b1.top.dist(bottom)`, `b2.top.dist(bottom)`); editing the definition's `top` tolerance stales the rows of both instances and changes both `view characteristics` hashes identically |
| `mount_pattern` | specification section 15.5 with `check mount: fixed_fastener(hole: pcb.mh1, tapped: base.boss_ax_1, fastener: fast.iso4762.m3x6) { require fits: slack >= 0mm; }` added; then with the board holes at `d: 3.5mm +/- 0.1mm`; then at `pos: .. +/- 0.05mm`, `d: 3.35mm +/- 0.05mm` | `esc_box.mount.fits refuted slack -0.234mm`; then `mount.fits proved slack 0.066mm` with `H52201 cutout_misaligned` on `vin.aligned_y` (`offset_y.wc -0.77mm..=0.77mm`); then `mount.fits proved slack 0.066mm` with `vin.aligned_y` at `-0.60mm..=0.60mm` (15.5, Edits) |
| `column_not_shown` | specification section 15.5a with `overlap: .. source ".."` deleted from `pad_sink_0` | `esc_sink.q0_to_sink` with `bound: .upper` and the note `column_not_shown pad_sink_0`, band unchanged; `q1_to_sink` .. `q5_to_sink` keep `bound: .lower` (15.5a, Edits) |
