# hematite -- language specification (v22, normative)

hematite is the lithos language for mechanical design as proof obligations. This document is the whole hematite specification; it is standalone. It is split in three files: this file (sections 0-12), `HEMATITE_SPEC_part2.md` (sections 13-15) and `HEMATITE_SPEC_part3.md` (sections 16-19 and appendices A-C). Conformance cases are in `CARDS.md`.

## 0. Conventions

### 0.1 Normative words
MUST, MUST NOT, SHOULD and MAY have their usual normative meaning. A rule stated as a plain present-tense sentence ("X is refused as ...") is normative. Every decision is recorded once in the decision register (section 19, `H-Dn`); body text cites the id.

### 0.2 Shared rules
Shared rows of the lithos rule registry are cited `CANON Kn` and never restated beyond what an implementer of hematite needs; where a summary is given it is marked "(summary)" and the CANON row governs. hematite's own rows are CANON K38-K48 (K49-K59 reserved for hematite). The regolith kernel (units, bands, the affine engine, ledger, carries, the `boundary` record, `drift`, `any_of`, `select`, the `CheckKind` registry, the claim grammar) is the lithos umbrella's; hematite cites it as "regolith" and uses it unchanged.

### 0.3 Spelling
- Intervals are `a..=b` (CANON K15). `+/- t` is a symmetric tolerance when `t` is a quantity; `+/- <class>` (`+/- H7`) reads the class limits from the part's `tables` and is usually one-sided (`10mm +/- H7` is `10.000mm..=10.015mm`); `+-` appears only inside the kernel `band(+-q)` term form (CANON K34).
- Units are regolith units with kinds (CANON K22): `mm`, `um`, `N`, `kN`, `MPa`, `degC` (a reading), `ddegC` (a temperature change), `[W/(m*K)]` (compound units in square brackets), `cycles`, `h`, `rpm`.
- Diagnostic codes are always written `<code> <slug>`; a code is never shown bare. hematite codes are `H5ffnn` (stage 5, family `ff`, sequence `nn`) and the one stage-1 code `H10001 construct_outside_tier`; cross-product obligation codes owned by hematite are family 524.
- Identifiers are snake_case. Kind names (`Solid`, `Plane`, `Fixed`) are capitalised. Enum words start with a dot (`.asme_y14_5_2018`, `.b_basis`).
- Source files end in `.hem` (the compiler is `hem`). Package rows (materials, tables, fasteners, capability) live in magnetite packages, never in a `.hem` file.
- Printed numbers round toward the refuting side: a lower bound down, an upper bound up, a margin down.

### 0.4 Tiers
hematite has three tiers: **v0** (this release; every rule not marked otherwise), **v0.5** (specified here, implemented in the next release; constructs and codes marked "(v0.5)" are parsed and refused in v0 with `H10001 construct_outside_tier`, and their conformance cases are held in the suite and enabled when the tier ships) and **later** (named, not specified; the one later construct a section names as parsed, `spectrum: <carry>` (7.5), is refused by every tier with `H10001 construct_outside_tier`; the mark `v1` names the later items already promised: drawings, PMI export and the `bom` view). Section 16 is the cut.

### 0.5 Glossary (the words a newcomer cannot guess)
| word | meaning |
|---|---|
| datum | a named reference geometry on a part (a plane, an axis or a point) from which dimensions are measured; the identity of a feature |
| grounded part | the first declared part of an assembly whose root frame is the assembly's fixed frame; it is placed by its own relations, and every other part is placed by mates or by declaration (section 3.2) |
| basic | a dimension written as exact (no tolerance of its own); the tolerance is carried by a position zone instead (ASME Y14.5 term) |
| DRF | datum reference frame: the coordinate frame built from one to three datums in precedence order, against which a position zone is measured |
| MMC / LMC / RFS | maximum material condition (the most material: smallest hole, largest shaft), least material condition, regardless of feature size; MMC and LMC on a position zone grant a bonus tolerance as the feature departs from that condition |
| IT grade, class letter | ISO 286 tolerance grade (the width of a size tolerance, IT6, IT7 ..) and fundamental deviation letter (the position of the band); upper case is a hole class (`H7`), lower case a shaft class (`f7`) |
| wc / rss | worst case (every source at its adverse limit; proves) / root sum square (sources combined in quadrature; the row's outcome is stated over the statistical band and its grade is at most `estimated`) |
| cpk | process capability index: how many three-sigma spreads fit between the process mean and the nearer limit |
| B-rep | boundary representation: the face/edge/vertex solid model a CAD kernel computes |
| STEP | ISO 10303 exchange file for B-rep solids (AP203, AP214, AP242) |
| FAI | first-article inspection: measuring the first parts of a lot against the drawing |
| fit pin / hole-shaft fit | "fit pin" is the kernel's `#fit=n` (a fitted model generation, CANON K1); "hole-shaft fit" is hematite's `fit` noun (an ISO 286 fit) |
| basis | the pedigree of a strength number: `.a_basis` (99% of the population exceeds it, at 95% confidence), `.b_basis` (90% at 95%), `.s_basis` (a specification minimum), `.min_spec` (the minimum of the purchase specification); `typ` (typical, a mean) is not a basis and never enters a proof |
| allowable | the stress a material row permits, read by a check at its lower limit |
| CTE (`cte`, `alpha`) | coefficient of thermal expansion: how much a material grows per degree |
| skeleton | the datums of one part and the relations between them |
| feature of size | a hole or a shaft; its `d:` is its diameter |
| boss | a short raised cylinder, usually holding a screw hole |
| lug | a flat tab with a hole near its end, loaded by a pin through the hole; also the primitive `lug(..)` |
| bracket (`bounding`) | an exact outer solid written after `bounding` beside a STEP body (section 8.3); not a mounting bracket and not a square bracket; reports and reason words call it a bracket (`no_bracket`, `bracket_sampled`, `bracket_violated`) |
| leaf class (`scope`, `spec`, `fact`, `authored`, `sourced`, `measured`, `rechecked`, `model`, `waiver`) | where a value a row reads comes from; the weakest sets the grade printed in brackets after the outcome (`proved [assumed: authored]`; section 2.4, lithos 2.4.3) |
| mate | two datums of two parts made coincident at nominal: planes coplanar, axes collinear, an axis normal to a plane through it (section 5.1) |
| side | the direction a plane datum faces out of its material: its `normal:`, else its bound face's, else a board face's outward side, else the facing rule (section 5.1) |
| text layer | the text a drawing citation is searched in: the Unicode-mapped strings a PDF shows, or a text file itself (section 10.4) |
| rule T | the kernel terminator rule: a declaration ends at its `}` or with `;`, a record entry with `,` (lithos 3.1) |
| closure | a mate between two datums that are both already placed; it locates nothing and a stack reads the distance across it |
| contributor, source | one independent tolerance or size a stack sums. "source" also names the keyword `source ".."` (where a number comes from); the tolerance prose of sections 3 and 4 uses it in the first sense |
| engagement | the length of screw thread inside the tapped hole |
| float | the radial play of a screw in its clearance hole |
| characteristic | one toleranced relation, size, zone, edge or finish of a part, as a row of the list a drawing cites (section 10.4) |
| band, grade, posture, ledger row, carry, producer, waiver, hard limit | kernel words: [GLOSSARY](../GLOSSARY.md) |

### 0.6 Evidence tags
External facts are tagged: [A] mined from a repository (`owner/repo#issue` or `owner/repo@commit`), [B] primary document with a locator, [C] vetted secondary. A sentence with no tag is a decision of this specification.

---

## 1. Thesis and non-goals

Hematite reads CANON K80 as clauses 1, 10 and 15: a proof never changes the toleranced body or the characteristic list; an `edge` item (3.6, called an edge claim there) is a design declaration that the compiler verifies against the body, not a `require` row: its characteristic row stays whatever checks are deleted.

### 1.1 What hematite is
A hematite file declares materials (narrowed records with basis and validity), parts (an authored datum skeleton plus one body), frames and datum reference frames, toleranced relations (size, position with material modifiers, flatness, perpendicularity, ISO 286 classes), mates between parts, and checks: fits at temperature, stacks as queries over the mate graph, floating and fixed fastener, thread engagement, static strength on sections and lugs, buckling, fatigue, bearing life, cutouts, routes, clearances and mass. Every number is a regolith quantity with a unit and a band; every environmental input lives in one `boundary { }` record with a `source` on each entry; every check lowers to `require` rows the kernel's affine engine proves or refutes, or a producer carry grades. A check that cannot be discharged is an error that names the missing fact.

hematite is a mechanical-obligation language, not a CAD (H-D1). It authors identity (datums), tolerance, loads, mates and checks; it consumes geometry from a producer and never operates on B-rep in the compiler (the v0.5 STEP export of an exact-fragment body is a feldspar producer run, never compiler code). What a CAD does well (fillets, booleans, surfacing) is not decidable with a unique, traceable result; what a CAD does badly (tolerances, stacks, load paths, re-analysis after a change) is what hematite proves.

A newcomer reads section 0.5, then the first file (part 2, section 15.0), then section 2.

### 1.2 Position against existing tools
| Tool | What it owns | What hematite does instead | Relation |
|---|---|---|---|
| SolidWorks, NX, Creo | feature trees, surfacing, drawings, PMI, constraint-solved assemblies | none of these; reads their STEP output as a `Body@1` | upstream geometry source; hematite is the analysis notebook made executable; it emits the characteristic list (section 10.4) that the drawing or MBD file must cite, and does not replace the drawing in v0 |
| CadQuery, build123d | scripted B-rep modelling over OCCT, selectors, joints | no modelling; selectors are replaced by datums bound by coincidence; joints by typed mates with `paths:` | a build123d script may be the producer that writes the STEP; hematite never calls OCCT in the compiler |
| OpenSCAD | declarative CSG, deterministic | the exact fragment is CSG over primitives in exact arithmetic, with tolerance | hematite primitives are typed and toleranced and publish datums |
| FreeCAD | open feature tree, sketcher constraints | no constraint solver (relations state positions, never solve for them); no feature tree | FreeCAD can author the STEP; its toponaming failure class ([A] FreeCAD/FreeCAD#17041, #27266, #29154) is what H-D3 removes |
| CETOL, 3DCS | 3D stack-up, Monte Carlo, GD&T-driven | 1D and linearised 3D stacks inline (`.wc` proved, `.stat` graded); Monte Carlo as a v0.5 producer | parity targets (section 17) |
| FEA (CalculiX, Code_Aster, commercial) | field solutions | never inline; `FeaResult@1` graded `model_derived`, consistency-checked (reaction balance, convergence evidence), never `proved` | producer packs behind feldspar |

### 1.3 Geometry kernel stance (H-D2, H-D12)
- The B-rep kernel runs only inside the producer `feldspar.cad` (OCCT, LGPL, dynamically linked; Manifold, Apache-2.0, for mesh booleans). No hematite compiler crate links either (shipped software is MIT; GPL only in test-only artifacts that never link into MIT code).
- The geometry artifact is `Body@1` (section 3.4, CANON K40). The producer never reads the skeleton; it does not know what a datum is. The compiler binds datums by coincidence itself, in exact arithmetic over the datum's resolved position, widened by the declared `shape_tol`. The binding report is compiler output, reproducible without OCCT, and the producer cannot bias it.
- `shape_tol` is a declared input with no default.
- Kernel face indices appear in reports only (`brk.top -> face 9 (was face 6)`), never in source and never as a binding key.
- The compiler's own geometry is one exact fragment (section 8.1): half-spaces and convex polyhedra, cylinders and cones on skeleton axes, CSG over them, in one frame family with rational translations and declared rotations. Volume, mass, inertia, distance and containment are closed forms there (rationals times powers of pi). Everything else is a producer result at posture `model_derived`.

### 1.4 Non-goals
Never: inline B-rep operations, constraint solving, fuzzy face rebinding, face-index identity, process-first authoring modes. Later (not specified): feature-tree authoring, skeleton export to CAD, kinematic sweeps and collision, gears, welds, adhesives, composites, nonlinear FEA, CAM, PMI export and drawings (v1), BOM roll-up, mass budgets across assemblies. v0.5: bolted-joint preload and clamp load, sheet bends, instruments and inspection plans, Monte Carlo and allocation producers, measured-geometry `twin`, AP242 PMI read-only compare (section 10.4), STEP export of exact-fragment bodies through a feldspar producer. hematite never owns a thermal network (fluorite's) and models no air-side heat transfer.

### 1.5 No mechanical default (H-D5)
Nothing mechanical has a default. The following MUST be written, and the refusal for each names the words that fill the slot: the tolerancing standard (`tolerancing:`), a general tolerance or a tolerance on every relation (`general_tolerance:`), the process (`process:`), every load factor with its `source` (`factor:`), material `condition`, `product_form`, `thickness` (or `orientation`), `valid.temp` and every allowable's `basis`, every fatigue modifier, the temperature set of every fit and CTE-sensitive stack (`over`) with `boundary.temp_ref`, `engagement_min` on every engagement, `shape_tol` on every producer body, and the `contact:` record on every heat-carrying mate.

---

## 2. Object model

### 2.1 Nouns
| Noun | Form | MUST declare | Notes |
|---|---|---|---|
| `assembly` | `assembly <name> { boundary { .. } <items> }` | exactly one `boundary { }`, first | the unit; subject `hematite:<assembly>` (CANON K38) |
| `boundary` | `boundary { temp_op: <band> source "..", temp_ref: <degC> source "..", life: <band> source "..", <case>: load_case { .. } source "..", .. }` | `source` on every entry; `temp_ref` whenever a fit or CTE-sensitive stack exists | the regolith boundary record; one per assembly |
| `material` | `material <name>: Alloy \| Polymer \| Elastomer from <row> { condition: .., product_form: .., thickness: a..=b, valid: { temp: a..=b }, <property overrides> }` | `condition`, `product_form`, `thickness` (or `orientation` for additive parts), `valid.temp` | `Material@1` (section 12.1, CANON K39) |
| `part` | `part <name>: Solid { material: .., [item: ".." rev "..",] [drawing: ".." rev ".." cites "..",] tolerancing: <std> [tables <pkg>], [general_tolerance: <class> or +/- <t>,] process: any_of(..), [pull: <datum>,] <datums> <edges> body: ..; }`; an instance `part <i> = <definition> [in frame.<f>];` | `material`, `tolerancing`, `process`, one `body`; `tables` when a class literal or general class is used | `Instrument` is the other part kind (v0.5). A `part` (and a `material`) written at file scope, outside every assembly, is a definition; `part b1 = brk in frame.f1;` inside an assembly is an instance: its datums are `b1.<datum>`, its subject is `hematite:<assembly>.b1`, its tolerances are its own sources, and every claim records the definition among its inputs. A file-scope definition roots its datums in the reserved frame `frame.self` (its root datums write `in frame.self` or no `in`; any other frame named inside a file-scope definition is `R25308 frame_mismatch`, and so is `frame self;` declared in an assembly); an instance `in frame.<f>` binds `frame.self` to `<f>`, and an instance with no `in` has a floating root frame that its mates place (section 3.4). `item: "<number>" rev "<rev>"` is the part's identity outside lithos: it is recorded in the `inputs` of every row that reads the part and printed in the binding report; absent, a release prints the note `item_unidentified`. `drawing:` is section 10.4; `pull:` is section 6 |
| `datum` | `datum <name>: Plane \| Axis \| Point [in frame.<f>] { <relations and fields> }`, or with no fields `datum <name>: Plane \| Axis \| Point [in frame.<f>];` (rule T, section 13.1) | relations naming other datums of the skeleton (a DAG) | section 3.2 |
| `body` | `body: feldspar.cad.step(..) [bounding <csg>] on skeleton;` or `body: <csg of primitives> on skeleton;` | one per part; `units` and `shape_tol` on a producer body | section 3.4, 3.5 |
| `edge` | `edge <name>: Blend \| Chamfer \| Break { between: [d1, d2], r \| size \| max: <toleranced> }` | a toleranced size | verified against the body (section 3.6) |
| `frame` | `frame <f>;` / `frame <f> from <g> by pose(t: [..], r: ..);` / `frame <part>.drf from datums(a, b, c);` | a pose chain between any two frames an operator mixes | section 3.1 |
| assembly datum | `datum <name>: Plane \| Axis \| Point in frame.<f> { .. }` at assembly scope | as a part datum | bodiless skeleton (a rack mounting plane, a vehicle datum), named `assembly.<name>` (H-D13) |
| `mate` | `mate <m>: <Kind> { a: <datum>, b: <datum>, paths: [..], <kind fields> }` or `mate <m> = <system mate> as Connector { paths: [..] }` | `paths:` (may be `[]`); kind fields (section 5.1) | section 5 |
| `fit` | `fit <f>: Clearance \| Transition \| Interference over <temp set> { hole: <datum>, shaft: <datum> }` | `over` | the hole-shaft fit (H-D16) |
| `stack` | `stack <s> = gap(a, b) along <axis> in frame.<f> [through [m1, ..]] [chain [..]] [over <temp set>];` | the axis with its frame; `through` when two paths exist; `over` when CTE-sensitive | section 4.4 |
| `load_path` | `load_path <p> = path(<datum> -> <datum>);` | every crossed mate lists `load` | a case usable by `static` (section 5.6) |
| `heat_path` | `heat_path <h> = [from <datum>] [<entries>] [to <datum>];` | every crossed mate lists `heat`; `from`/`to` when an end entry is a `conduct` | section 5.7 |
| `keepout`, `keepin` | `keepout <v>: Box { on: <datum>, size: [sx, sy, sz] [, from: [X, Y]] [, offset: [ox, oy]] }` | `on:` | a box placed as a `block` (section 3.3), extending out of the material; exact fragment only in v0; `Cylinder` and `Extrude` volumes are later (section 16.1) |
| `route` | `route <r>: <cable_mech ref> { through: [..], waypoints: [..] }` | `through:`, `waypoints:` with `bend_r` on every interior waypoint | H-D17 |
| `load_case` | `<case>: load_case { f: [..] in frame.<f>, m: [..] in frame.<f>, at: <datum>, pressure: <band> on <datum>, factor: <n> source ".." } source ".."` inside `boundary` | frame on every vector, `at:`, `factor` with `source` | section 7.2 |
| `check` | `check <c>: <kind>(<args>) [within(<eps>)] { <key>: <v>, .. require <n>: <expr> [over <set>] [at wc \| at rss(k sigma)] [evidence <carry>]; }` | the kind's required keys (section 7) | each `require` is one ledger row (CANON K38) |
| `unmodelled` | `unmodelled <eps> { <term>, .. }` | CANON K34 grammar verbatim | section 9.2 |
| `dynamics` | `dynamics <name> side plant { interface O = [..]; <params> [unmodelled ..] valid { .. }; }` | `side plant`, `valid`, every parameter a band with `source` or a field of a `MassProps` carry of the assembly | `Dynamics@1` (section 11.6) |
| `part_temp` | `part_temp <part>: <lo>..=<hi> proved_by fluorite:<system> [at <grade>] source "..";` | `proved_by`, `source` | `Obligation@1` row (section 11.5, CANON K45); `at assumed` admits a proof graded `assumed` (lithos 4.6); absent, the proof must be `proved` |
| `carry` | `carry <name>: <Schema> role value { .. }` or `carry <name>: <Schema> role value = derived <producer>(..);` | -- | exports and producer requests (section 11) |
| `view` | `view section(..); view limits(..); view characteristics(..); view diff(..);` (v0); `heat`, `explode`, `flat`, `inspect` (v0.5) | -- | a view reads; it never feeds a proof (section 10) |
| `policy` | `policy { waivers: <n> }` | -- | kernel waiver budget (CANON K10) |
| assembly `drawing` | `drawing: "<path>" rev "<rev>" cites "<hash>",` at assembly scope (the part-head entry verbatim: a record entry, so it ends with `,`, lithos 3.1 rule T2) | -- | the assembly drawing or work instruction that cites the assembly's characteristic list (section 10.4) |
| `part <g>: Instrument` (v0.5) | `part <g>: Instrument { measures: <quantity path>, u: <quantity>, origin: .shop_measured(..), source "..", expires: ".." }` | calibration row with `source` and `expires:` | section 10.3 |

### 2.2 Scope and name resolution
- Assembly-scope items are resolved in any order: a check may name a stack declared after it, a datum `position:` may name a DRF frame declared later in the assembly. Source order decides three things only: which part is the grounded part, the order in which mates place parts (section 3.2), and the fixed frame (the first `frame <f>;`, sections 3.1, 3.4).
- Datum relations form a DAG over the skeleton of one part plus the assembly datums (section 3.2).
- One namespace per assembly: parts and part instances, materials, mates, fits, stacks, load paths, heat paths, keepouts, keepins, routes, checks, dynamics, carries and unmodelled sets share it (their ids share the prefix `hematite:<assembly>.<name>`, CANON K38); a repeated name is the kernel's duplicate-name refusal. `body` and `part_temp` are reserved and name no item. Frames are a separate namespace (always written `frame.<f>`), so `frame base` beside `part base` is legal. A file-scope definition is visible in every assembly of its file; an assembly item of the same name is the same refusal.
- Qualified names: `<part>.<datum>`, `<alias>.<field>` for imported carries (`pcb.thickness`, `pcb.u1.thermal_pad`), `boundary.<entry>`, `<stack>.wc`. A `use` alias shadows nothing; a collision of an alias with an assembly item name is the kernel's duplicate-name refusal.
- hematite item heads are registered with the kernel; a quartzite, galena, cuprite or fluorite item head in a hematite file is `R10204 keyword_foreign`.

### 2.3 Claims
Every `require` inside a `check` is one ledger row `hematite:<assembly>.<check>.<require>` (CANON K38) with outcome `proved | refuted(<witness>) | unproved:<what>`, grade from the regolith grade set (`proved`, `estimated`, `sketch`, `allocated`, `assumed`), posture `wc` (default), `statistical(k sigma)`, or `simulated(..)`. One rule sets `simulated(..)`: hematite writes it on a row exactly when the row's closing step read an input its owner marks `simulated`. Three inputs can be, and nothing else is (no v0 closing step reads a `Trace@1`: a trace `spectrum:` is a later-tier construct, 7.5): (1) a `surge_cases` entry whose `marker` is `simulated`, read by a load case (note `surge_traced <element>.<event>`, 11.2); (2) a ladder term closed by a result of posture `simulated(..)`: a `sim` result, or a `twin` result (v0.5), whose loads are model loads (9.1); (3) v0.5: a `TolResult@1` closing a `stack` outside the bounded case (4.10). The posture written is `simulated(<carry id>.<element>.<event>)`, naming the entry read, in case 1 (the entry records no posture of its own), and the result's, copied unchanged, in cases 2 and 3; with several such inputs it is that of the first in the row's sorted `inputs`. An `evidence` carry is not read by a closing step (2.4) and never sets the posture. The row is computed and printed with its posture (14.3). A `static`, `buckling` or `fatigue` row so written does not release (`R26302 export_refuted_or_undergraded`, lithos 2.4.3; next step in 14.4); any other row so written grades `estimated` at most (lithos 2.4.3) and is judged by its minimum. A row records its `inputs`: the datums, relations, mates, package rows `(package@hash, row_id)` and carries `<id>@<hash>` its query crossed; it is stale when any input changes (section 5.8). A row is not a carry and emits no `Proof@1`.

Implicit claims: a `Fastened` mate that opens an engagement claim (section 5.4) creates the row `hematite:<assembly>.<mate>.engagement`, as if `check <mate>: engagement(<mate>) { require engagement: .. }` were written (H-D63). A `fit` creates the row `hematite:<assembly>.<fit>.kind` (section 7.7). A body creates its binding report row `hematite:<assembly>.body.<part>` (an evidence row, not a claim).

A refuted row is reported by the kernel with its witness; check kinds whose catalogue row names a refutation code (section 7, column "Refutation") print that code; the others print `refuted` and the witness.

### 2.4 Leaf classes of hematite fields (lithos 2.4.3, decision N14-L1)
The grade of a row is computed from its leaves (lithos 2.4.3): each authored field is `scope` (the conditions a claim is stated over), `spec` (a value the design realises and a shop is held to) or `fact` (a statement about the world). A `scope` or `spec` leaf is not evidence and never lowers a grade. An inline `fact` is leaf class `authored` (grade `assumed`); a package row takes the class of its `origin`.

| Field | Class |
|---|---|
| `boundary` entries (`temp_op`, `temp_ref`, `life`, each `load_case` with its `factor`; a `pressure:` a load case reads from another product's carry is a leaf of that carry, below); the limit of a `require`; `engagement_min`; `damage_limit`; the band of a `part_temp` row; `policy`; material `condition`, `product_form`, `thickness`, `orientation`, `valid`; `over` sets and per-part maps | `scope` |
| datum relations, sizes, zones, classes and `general_tolerance` (of a made part; those of a purchased part are facts, below); `tapped`, `drill_depth`, `tap_chamfer`, `countersink`; edge sizes; primitive and bracket sizes; `pose`; finish `t` and `growth`; mate fields `fasteners`, `axis`, `hole`, `fit`, `paths`, `align`; contact `area`; keepout sizes; route waypoints; `made_by`, `process`, `pull`, `item`, `drawing`; `shape_tol`, `units`, `placed`; `tolerancing`, `tables`; `basic` and zone modifiers; keepin sizes; route `bend_r`; finish `process`, `conductive` | `spec` |
| a `material` override in the file; `conduct` `len`, `area`, `source_area` (v0 does not check them against the body, section 5.7); the datum relations and sizes of a purchased part (the author's transcription of the vendor drawing, section 6); contact `pressure`, `roughness`, `h_contact`, `k`, `r_contact`, `impedance`, `overlap`; check keys `stress_concentration`, `surface`, `size`, `reliability`, `mean_stress` (and `gamma`), `transverse_efficiency`, `crippling_coefficient`, `end_fixity`, `bearing_diameter`, `c_dyn`, `a_iso`, `load_factors`; `dynamics` parameters; finish `emissivity`; every `unmodelled` band; `wear` drift bands; Instrument `u` | `fact` (`authored`) |
| a material, tables, fastener or capability row read from a pinned package | by `origin`: `.handbook` or `.vendor` with a guaranteed limit is `sourced`; `.shop_measured(..)` inside `expires:` is `measured`; `.assumed` is `authored`; a tables package with no `verified_against` lock entry is a `waiver` (12.2) |
| a field of a carry another product owns (`board_mech`, `cable_mech`, `system_mech`; a load-case `pressure:` read from fluorite `surge_cases` or `pressure_envelope`) | the leaves of that carry, as its owner classes them (for a carry its owner derives inline, the field's `leaf_grades` entry, lithos 4.8: a fluorite surge bound computed from authored wave speeds is `assumed`, a traced one has a `model` leaf and makes a strength row over it `simulated(..)`, 2.3) |
| a `Body@1` value the binding test accepted (a face location or radius within `2 * shape_tol`; a face `area`, `bbox` or `volume` is `model`) | `rechecked`; containment and volume follow 8.3 (`rechecked` for an all-plane bracketed body, `model` otherwise); a value of a `freeform` face read as a plane (section 3.4) is `model` |
| `MassProps@1`, `FeaResult@1` and every other producer carry; an `at rss` evaluation | `model` |
| `assume(board_flat, ..)`, an `.assumed` row's counted waiver, any `assumed(..)` clause | `waiver` |

A `source` string never changes a class. An example row that reads an `.assumed` material row therefore prints `proved [assumed: authored]`; it prints bare `proved` once every leaf under it is `spec`, `scope`, `sourced` or `rechecked`.

Method grades (lithos 2.4.3, decision N14-L41). Every proof hematite returns (each ledger row of 2.3, explicit or implicit; each `Proof@1` carrying the grade of this table as `method`, with its `leaves` and the field paths read per `inputs` entry, CANON K8, decision N14-L59; every value carry hematite derives inline, `mass_props`, `conductances`, `joint`, `dynamics`, `mech_intent`, records `leaf_grades` per field below `proved`, lithos 4.8), with the method grade of its closing step; a proof or closing step not listed here is `estimated`. The row grade is the minimum of this column and the leaf grades above; the shape grades (`sketch` 4.11, `allocated` 4.11) apply first.

| proof | closing step | method grade |
|---|---|---|
| `fit` check and the implicit `hematite:<assembly>.<fit>.kind` row (7.7) | inline band arithmetic at `wc` over the `over` set and every `life` corner, outward rounding | `proved` |
| `stack` check, 1D (4.4), and `cutout` (7.11) | inline signed sum of the path's relations and sources at `wc`, outward rounding | `proved` |
| `stack` check with angles or out-of-axis positions (4.10) | inline interval-Jacobian mean-value enclosure over the whole source box (`proved(linearised)`) | `proved` |
| any `fit` or `stack` row written `at rss(k sigma)` or `yield(..)` (4.2, 4.3) | first-order RSS statistical evaluation | `estimated` |
| `stack` outside the bounded case (4.10, v0.5) | `feldspar.tol.monte_carlo` producer carry | `estimated` |
| `clearance` (7.8) | inline worst-case envelope gap at the declared placement | `proved` |
| `clearance` whose datums are joined through a `Pinned`, `Sliding` or `Rolling` mate (7.8) | the same, at the declared placement only (no sweep) | `estimated` |
| `floating_fastener`, `fixed_fastener` (7.9) | inline MMC inequality over bands | `proved` |
| `engagement` check and the implicit `hematite:<assembly>.<mate>.engagement` row (5.4) | inline engagement stack at `temp_ref`, `wc`, outward rounding | `proved` |
| `static`, `buckling` (7.4) | inline closed form over bands, each input at the limit that raises the stress, outward rounding | `proved` |
| `fatigue` (7.5) | inline Basquin, mean-stress and Miner evaluation over bands, outward rounding; Miner's rule and the mean-stress rule are empirical laws with no scatter row, so the closing step is not a proof | `estimated` |
| `bearing_life` (7.6) | inline L10 closed form over bands, outward rounding; the rated life is an empirical life formula with no scatter row (by definition one bearing in ten does not reach L10), so the closing step is not a proof | `estimated` |
| `mass` over an exact-fragment body (7.10, 8.1) | exact rational-plus-pi volume times the `density` band, enclosed outward | `proved` |
| `mass` over a producer body with a holding bracket (7.10, 8.3) | upper limit from the bracket volume; lower limit from the producer | `proved` for a claim on `mass.wc.hi` only, when every face of the body is of type `plane` (8.3); `estimated` otherwise |
| `mass` over a producer body with no holding bracket (7.10) | `MassProps@1` producer carry | `estimated` |
| `mass(<assembly>)` (7.10) | the sum of the part rows | the least method grade of the part rows |
| `access`, `disjoint` against exact-fragment solids, or the holding bracket of a producer body whose every face is of type `plane` (7.11, 8.3) | exact containment and intersection | `proved` |
| `access`, `disjoint` against the holding bracket of a producer body with a face of any other type (7.11, 8.3) | probe-point sample (note `bracket_sampled`) | `estimated` |
| `route` (7.11) | inline `bend_r.wc.lo` against `min_bend_r`; `through:` membership query | `proved` |
| `edge` (7.12) | inline comparison of the bound face's radius or size | `proved` |

`evidence <carry>` on a `require` (8.2) is review evidence, never a closing step: no row of this table names it, and it changes neither the outcome nor the grade of any row. A row closed inline keeps the outcome and grade of that step with or without it; a row with no closing step of this table stays `unproved: <what>` (14.4). This holds for every carry kind and posture `evidence` admits (8.2), a signed `lab_report` result included (lithos 2.4.3, decision N14-L94). The kernel's one definition of `evidence` (lithos 4.6, Evidence row) lets a product rule it out as a closing step; hematite does, for every row (decision N14-L98). A `static`, `buckling` or `fatigue` row is therefore released by one thing only: its inline closed form on exact primitives, at `wc`, over inputs no owner marks `simulated` (2.3: a traced surge entry, a `sim`- or `twin`-closed term).

The `part_temp` rows (11.5) are proved by fluorite (`thermal_intent`, fluorite 2.10), not by hematite. The body binding row `hematite:<assembly>.body.<part>` is an evidence row, not a proof. `inspectable` (v0.5) has no closing step in v0 and is therefore `estimated` by the rule above.

---

## 3. Identity: frames, skeleton, bodies

### 3.1 Frames and poses
- `frame base;` declares an assembly frame; the first one an assembly declares is its fixed frame (section 3.4). `frame lug_l from base by pose(t: [0mm, 0mm, 40mm], r: rot_y(90deg));` declares a child frame. Frames form a forest.
- A pose is toleranced: `pose(t: [0mm, 0mm, 40mm +/- 0.1mm], r: ..)` makes the translation a source in every stack that crosses it. Rotations are `rot_x(..)`, `rot_y(..)`, `rot_z(..)` and products of them, each angle a quantity; an angle that is a multiple of `90deg` keeps the exact fragment rational.
- Every vector, moment, pose, load and root datum has a frame: `[0N, 0N, 10kN] in frame.base`, `datum a: Plane in frame.lug_l;`. A vector without one, or a load case with no `at:` datum, is `H51501 vector_without_frame`.
- Operators require one frame. A load in `frame.base` applied to a part rooted in `frame.lug_l` is resolved through the declared pose chain; a pair of frames with no chain is `R25308 frame_mismatch`, the fix-it naming the missing `from .. by pose(..)`.
- One root frame per part (H-D14): every `in frame.<x>` inside one part names the same frame, else `H51503 part_root_frames_mixed`. STEP model space is that frame unless `placed:` is written.
- DRF (H-D20): `frame <part>.drf from datums(a, b, c);` with 1 to 3 datums in precedence order (primary, secondary, tertiary). A DRF containing a datum that the toleranced feature itself places (for example a datum published by a primitive placed on that feature) would measure the feature against itself; it is `H51801 datum_cycle`, printed with the loop.
- Kinds keep mechanical meanings apart (regolith units): `torque<N*m>` vs `J`, `stress<MPa>` vs pressure `Pa` on a face, `stiffness<N/mm>` vs `compliance<mm/N>`, `degC` vs `ddegC`, `rpm` vs `rad/s`; mixing them is `R25301 kind_mismatch`, `R25303 absolute_in_delta_position` or `R25304 angle_exponent_lost`.

### 3.2 The datum skeleton (H-D18, H-D19, H-D21, H-D62)
Each part declares its datums before its body. Datum kinds: `Plane`, `Axis`, `Point`.

Relations and fields (all inside the datum's braces, comma-separated):
| field | meaning |
|---|---|
| `perpendicular: d`, `parallel: d`, `coaxial: d` | orientation relation to datum `d` |
| `dist(d): <signed toleranced quantity> [basic]` | signed offset from `d` along the axis of `d` |
| `angle(d): <toleranced angle>` | angle to `d` |
| `pos: <axis> = <toleranced quantity> [basic]` | absolute coordinate along a frame axis; an untoleranced `pos` takes the general tolerance, except `pos: <axis> = 0mm`, which places the datum at the frame origin and is exact (H-D86) |
| `pos_window: <axis> = a..=b` | a selector: the datum is located by the one body face inside the window (section 3.4) |
| `normal: <axis>` | the direction of the material-free side (the outward normal) of a plane datum |
| `d: <toleranced size>` | the size of a feature of size (an axis's diameter) |
| `position: <dia> rfs\|mmc\|lmc in <part>.drf` | a position zone (section 4.6) |
| `flatness: <z>`, `perpendicularity: <z>` | form and orientation zones |
| `wear: drift(a..=b over boundary.life)` | a life-dependent size change (section 4.9) |
| `tapped: <thread>, drill_depth: <q>, tap_chamfer: <q> [, countersink: <q>]` | a tapped axis (section 5.4); each depth takes `+/-`, `.tol(..)` or an interval, and one written bare is a limit, not a nominal: a minimum for `drill_depth`, a maximum for `tap_chamfer` and `countersink` |
| `finish: { process: .., t: a..=b, growth: a..=b, conductive: <bool> [, emissivity: a..=b] } source ".."` | a coating record on a face datum (section 3.8) |
| `made_by: .<operation>` | the operation that makes the datum (section 6) |

Rules:
- The skeleton is a DAG. A relation names any datum of the same part or an assembly datum; the compiler evaluates datums in topological order; a cycle is `H51801 datum_cycle`, printed with the cycle. There is no constraint solver: a relation states a position and never asks the compiler to find one.
- A datum whose relations fix more degrees of freedom than it has (a plane both `parallel: a` and `angle(a): 10deg`) is `H51802 datum_overconstrained`.
- Signed `dist`: `dist(d): v` is signed along the axis of `d`, positive toward increasing coordinate. The axis of `d` is the one its own `pos_window`, `pos` or `normal` names; a datum with none of these inherits it through its `parallel`/`dist` relations from the first datum on that chain that names one. A datum whose chain reaches no axis is a pure offset; the sign of its contribution comes from the stack.
- Position source: a datum's position comes from a relation that states it or, when the relations leave it under-located, from a body face picked by its selector (`pos_window`) or by the single coinciding face (section 3.4); never both.
- Placement by mates (order: breadth-first from the parts placed by their own relations; within one depth, source order): a root datum with no `pos` is placed by the first mate in that order that joins it to a placed datum; placement is symmetric (`a` and `b` are reading order). A mate whose two ends are both already placed is a closure: it locates nothing, and the distance across it is read by a stack. `paths:` never decides placement. A `Fastened` mate that writes `hole:` (section 5.1) also places the `a` part in the plane of `b`: the named hole is nominally coaxial with the fastener axis. The first such mate between two parts fixes the in-plane translation, the second fixes the rotation about the fastener axis, further ones are closures. At the second and every further `Fastened` mate with `hole:` between the two parts, the hole axis and the fastener axis MUST coincide at nominal once the part is placed (an offset of at most 0.001mm, from unit conversion or rounding, is coincident) (the hole pattern and the tapped pattern have one nominal geometry); a nominal offset is `H52017 fastened_hole_off_axis`. Whether the pattern assembles at its limits is the `floating_fastener` or `fixed_fastener` check (section 7.9). hematite opens that check only where it is written (section 16.2): the float and rotation terms of a stack (section 4.4) bound the offset of every configuration that assembles and say nothing about whether every lot assembles; 15.5 (Edits) shows the two rows trading against each other. A plane-to-plane mate with no `hole:` places only the normal direction and the two tilts; a claim that then reads an in-plane position is `H51803 datum_underlocated`.
- A datum that its relations, its body binding and the assembly's mates together leave under-located in some direction is refused, for any claim that reads an absolute position in that direction, as `H51803 datum_underlocated`. Relative claims (a `gap`, a `dist`) never need the absolute direction.
- A part other than the grounded part (the first declared part whose root frame is the assembly's fixed frame, section 3.4; it is placed by its own relations) that no mate places in some in-plane direction, and whose datums state `pos` in an assembly frame in that direction, is placed by declaration (a part set into a window, a glued pad, a loose standoff): every row that reads its position in that direction prints the note `placed_by_declaration` and carries the leaf `authored` (section 2.4).

### 3.3 Exact primitives (H-D25, H-D66)
A body may be a CSG expression over exact primitives placed on datums: `p1 + p2 - p3`. Primitive sizes are toleranced quantities: a size written without a tolerance takes the part's `general_tolerance` (`H50101 tolerance_missing` when the part has none); a size that spans two authored datums of the part (a block's thickness between `a` and `b`) MUST equal the nominal of the relation between them and takes that relation's tolerance (a different nominal is `H50801 datum_unbound` on the later datum). Sizes inside a `bounding` solid (section 8.3) are exact literals and take no tolerance. `offset` components and `span` limits are exact literals in v0 (no tolerance); those of a body primitive are `placement` rows of the characteristic list (section 10.4).

| primitive | form | published datums (single-primitive body only) |
|---|---|---|
| `block` | `block(on: P, size: [sx, sy, sz] [, from: [X, Y]] [, offset: [ox, oy]])`: a box whose `z_lo` face lies on plane `P` and extends `sz` from `P` into `P`'s material side, `sx` and `sy` along the two in-plane frame axes in cyclic order after the plane's normal axis (normal x: `sx` along y, `sy` along z; normal y: z then x; normal z: x then y), each toward increasing coordinate (with `from:`, into the material side of `X` and `Y`), from the corner where planes `X` and `Y` meet `P` (frame origin projected on `P` when `from` is absent), shifted by `offset`; `block(between: [P1, P2], size: [sx, sy] [, from: [X, Y]] [, offset: [ox, oy]])`: the same box between two parallel planes | `x_lo`, `x_hi`, `y_lo`, `y_hi`, `z_lo`, `z_hi` |
| `plate` | `plate(on: P, size: [sx, sy], t: <q> [, from: [X, Y]] [, offset: [ox, oy]])`: a block with thickness `t`; `t` is its wall for `H52102 below_min_wall` | `face_lo`, `face_hi`, `x_lo`, `x_hi`, `y_lo`, `y_hi` |
| `cylinder` | `cylinder(axis: A, l: L [, d: D])` from A's origin (its foot on the first plane A is `perpendicular` to, else the frame origin projected on A) for length `L` along A; `cylinder(axis: A, between: [P1, P2] [, d: D])` between two planes perpendicular to A; `cylinder(axis: A, from: P, span: s..=e [, d: D])` over the axial span measured from plane `P`; `cylinder(between: [P1, P2], d: D)` a cylinder between two parallel planes whose axis is in-plane under-located; `d` defaults to A's `d:` field | `end_a`, `end_b`, `side` |
| `tube` | `tube(axis: A, between: [P1, P2], d_out: <q>, d_in: <q>)`; wall `(d_out - d_in) / 2` | `end_a`, `end_b`, `outer`, `inner` |
| `lug` | `lug(face: P, hole: A, toward: <+-axis>, w: <q>, t: <q>, e: <q>)`: a straight lug of width `w`, thickness `t` (normal to `P`) and edge distance `e` from the hole axis `A` to the tip, extending toward the named axis | `tip`, `side_l`, `side_r`, `face_lo`, `face_hi` |

- An exact primitive binds by construction: an authored datum coincides with a primitive face when it lies exactly on it (exact arithmetic, no `shape_tol`); the same "exactly one candidate" rule as producer binding applies (section 3.4).
- Every primitive extends from its reference plane into the material side of that plane (against the plane datum's outward `normal`); `from: [X, Y]` extents run into the material side of `X` and `Y`. A plane datum with no `normal` states no side: binding accepts a face of either side and the datum takes the bound face's side; a primitive's reference plane and a `from:` plane MUST have a side, stated by `normal:` or, on a part placed by a mate, taken as the opposite of the mated datum's (facing planes); a reference or `from:` plane with no side is `H51803 datum_underlocated`, naming the plane (fix-it: `normal:`). `keepout` and `keepin` boxes extend from their `on:` plane along its outward normal (out of the material).
- A single-primitive body publishes its datums under the part (`lug.tip`); an authored datum of the same name is that datum and MUST coincide with it. A CSG body publishes no names; authored datums bind to its faces by construction.
- Exact primitives and CSG over them are in the exact fragment (section 8.1).

### 3.4 Producer bodies and binding by coincidence (H-D2, H-D3, H-D22, H-D23, H-D24, H-D59)
`body: feldspar.cad.step("cad/lug.step", units: .mm, shape_tol: 0.01mm [, placed: pose(..)]) on skeleton;`

- The producer request is `BodyRequest = { step: blob, units, shape_tol, placed }`; it is hashed into the carry's `canonical_body`. The producer returns `Body@1` (CANON K40): `{request, header: {schema, units}, faces: [{face_id: (surface_id, side, patch), type: plane | cylinder | cone | sphere | torus | freeform, params, area, bbox, probe_points}], bbox, volume, centroid, producer_tol, engine_hash}` (`engine_hash` the one-key map `{ feldspar-cad: sha256:<hash> }`, CANON K20). `probe_points` are the patch's boundary vertices plus at least eight interior samples, each within `shape_tol` of the true surface. Patches of one periodic surface split at a seam are reported under one `surface_id` and read as one face (H-D59).
- STEP header units MUST equal `units:` (`H50901 step_units_mismatch`). STEP model space is the part's root frame unless `placed: pose(..)` gives the exact pose of model space in that frame (no tolerance).
- The STEP file MUST hold exactly one closed solid: that is the declared envelope of `feldspar.cad.step` (lithos 10.5). For a file with an assembly structure, more than one solid, or a shell that is not closed the producer returns no `Body@1` and refuses the request with `P00101 producer_input_unsupported`, listing the solids by product name and volume (fix-it: export the part alone). Solids are never united and none is picked.
- Binding test (compiler, exact arithmetic over the datum's resolved nominal position): a `Plane` datum coincides with a planar face when every probe point lies within `2 * shape_tol` of the datum plane and the face's material side matches the datum's when the datum states one (`normal:`); an `Axis` datum coincides with a cylindrical or conical face when every probe point's distance to the axis equals the face radius at that height within `2 * shape_tol`; a `Point` datum coincides with a spherical face's centre or a vertex within `2 * shape_tol`.
- The nominal of a relation or size is the written value before `+/-`, `.tol(..)` or a class literal (`8mm.tol(-0.1mm, +0.0mm)` binds at 8mm; a body modelled at mid-limit is `H50801 datum_unbound`, and the message prints the offset). A face the producer types `freeform` binds a `Plane` datum when every probe point passes the plane test; the binding report marks it `bound (freeform face read as plane)` and every claim that reads a value of that face grades `estimated`.
- `producer_tol` is a length: the largest distance between the exported geometry and the faces as tabulated. It is a property of the producer run, never of the part.
- Candidates are geometric (H-D85): the coinciding faces that lie on one geometric plane (a `Plane` datum), on one axis with one radius (an `Axis` datum) or at one point (a `Point` datum) form one candidate, so coplanar patches (four boss tops, a face interrupted by a pocket) bind together to one datum. After the datum's own relations (including its `d:`, which filters radius) and its `pos_window` filter the candidates, exactly one candidate MUST remain: none is `H50801 datum_unbound`, more than one (for example two parallel faces inside the window, or two radii on one axis) is `H51902 body_face_ambiguous`. There is no nearest-match rebinding and no importer role map; the message names the nearest face's offset as a note and never binds to it.
- A skeleton-located datum is checked against the body (disagreement is `H50801 datum_unbound`). An under-located datum with exactly one candidate face is located by it, and every stack through the located direction reads `shape_tol` as a source.
- A face no datum names is fine (a fillet, a pocket floor, a cosmetic face).
- A stack that crosses a part between two of its datums uses the relation chain between them when one exists; it reads root-frame locations (and the `shape_tol` source of a face-located datum) only when no relation chain joins the two datums (H-D86).
- The first `frame <f>;` of an assembly is its fixed frame. A part whose root frame is any later frame with no declared pose (`frame lid_f;`) floats: its datums bind in that frame (`pos_window` coordinates are in it), and its mates place the frame in the assembly (H-D86).
- A claim narrower than the tolerance of a body face it reads is `H51904 kernel_tolerance_coarser_than_claim`: a claim reads a face value (an edge radius, a face area, a datum located by a face) and the band the claim compares is narrower than `2 * shape_tol`. The fix-it is to state the claim over datums, whose values are exact sources.
- The binding report is the body's evidence row: `body lug @c: datums bound 7/7, unbound body faces: 2 (unnamed, fine)`; a re-export that changes face indices prints `brk.top -> face 9 (was face 6)`.

### 3.5 Bodies as carries (H-D45)
A `Body@1` is a `value` carry under the part subject `hematite:<assembly>.<part>`, lockable like any value (CANON K32). It is stale when its request changes (STEP blob hash, `units`, `shape_tol`, `placed`) and regenerated as any producer carry (lithos 10.1); its `engine_hash` is compared as every carry's, once at ingestion (CANON K20), so a new `feldspar-cad` build of one version stales no body (lithos 10.2): only `lithos derive <subject>` (locked: `lithos derive --relock <subject>`) rewrites it. From toolchain 0.2, release step 0 refuses such a body until it is re-derived (lithos 10.1). The STEP blob lives in the content store `.lithos/store/<sha256>` (CANON K21), never inline. `computed_from: []`.

### 3.6 Edge claims
`edge rim: Blend { between: [pad, side_x], r: 1mm +/- 0.2mm }` states that the face between datums `pad` and `side_x` is a blend of that radius. The compiler verifies it against the bound body: the face between the two bound faces is found in the face table and its radius (cylinder or torus `params`) must lie in the band. `Chamfer { between, size }` and `Break { between, max }` work the same way (chamfer leg length; maximum edge break). An edge claim with no face between its datums, or a face outside its band, is `H51901 blend_absent`. Making the blend is the CAD's job; hematite builds no blend. On an exact-primitive body an edge claim is `H51901 blend_absent` unless a primitive provides the face.

### 3.7 As-made geometry (H-D26)
A datum with `made_by:` reads the capability row of that operation (section 6), including `hole_comp(d)`, a band added to the nominal size of a hole made by that operation. When the as-made band refutes a claim the nominal band proves, the refusal is `H51903 as_made_differs`, printed with both bands. Example: a 10mm hole `made_by: .am_fdm` reads `hole_comp(10mm) = -0.25mm..=-0.10mm`, so the as-made hole is `9.75mm..=9.90mm`; against a pin of `9.87mm..=9.946mm` the clearance is `c_min = -0.196mm`; the fix-it resizes the nominal to `10.2mm` (as-made `9.95mm..=10.10mm`, `c_min = 0.004mm`).

### 3.8 Finish records
A face datum may carry `finish: { process: .anodize_type2, t: 10um..=20um, growth: 5um..=10um, conductive: false, emissivity: 0.80..=0.90 } source "coating spec r1"`. A finish MUST also state `growth: a..=b`, the dimensional growth per surface (plating and paint: equal to `t`; anodize: the sourced fraction of `t` that builds outward; passivation: `0um..=0um`). `growth` is the source in every stack and fit that reads the datum: once per plane face read, twice on the `d` of an `Axis` datum (a hole shrinks, a shaft grows); a read of an axis location takes no growth term. `t` is the coating thickness; no stack reads it. `conductive` is exported in `MechIntent@1.mounts` for cuprite. `emissivity` is a record in v0: no carry exports it, and fluorite authors its own `radiate(.., emissivity: ..)` band as an inline fact (leaf class `authored`); an exported surface record is v0.5. A finish has no process row and no effect on a `contact:` conductance: a `.dry` contact between coated faces takes its `h_contact` from a source measured on those finishes.

---

## 4. Tolerancing as first-class uncertainty

### 4.1 Sources
| Written | Source it creates | Notes |
|---|---|---|
| `16.2mm +/- 0.1mm` | bound only | legal for `.wc`; any `.stat` over it is `R25409 stat_without_distribution` |
| `16.2mm +/- 0.1mm ~ norm(3sigma)` | bound plus a centered normal distribution, clipped at the bound | `sigma = t / 3`; when the datum's `made_by` row is `.shop_measured(cpk: .., at: <IT grade>)`, `sigma = IT(at, size) / (6 * cpk)` (the process spread the study measured), independent of the written `t`; a written `t` under `3 * sigma` keeps the row's sigma and the distribution is clipped at `t`; a `.handbook`, `.vendor` or `.assumed` row has no `cpk` and the written `3sigma` stands |
| `10mm +/- H7 ~ norm(3sigma)` | ISO 286 class limits resolved through the part's `tables` package (`10.000mm..=10.015mm`) | distribution centered at mid-limit; letter case is significant (section 4.7) |
| `8mm.tol(-0.1mm, +0.0mm) ~ uniform` | asymmetric limits | uniform over the limits |
| `position: 0.1mm mmc in lug.drf` | a disc zone of diameter `0.1mm` in the DRF plus the MMC bonus | a two-variable source (section 4.6) |
| `flatness: 0.05mm` | a one-sided zone `0..=z` | 1D stacks only in v0 |
| `perpendicularity: 0.05mm` | a symmetric source `+/- z` per stack axis it projects on | H-D28 |
| `general_tolerance: .iso2768_m` on the part | the class limit for every relation and primitive size the part does not annotate; `general_tolerance: +/- 0.25mm` is one literal for all of them (a title-block tolerance) | resolved per size range through `tables` |
| `dist(a): 8mm..=12mm` | a sketch interval | grade `sketch`; refused at release (`R26308 sketch_at_release`) |
| `dist(a): 12mm +/- auto` (v0.5) | an allocation request | grade `allocated`; refused at release (`R26307 allocated_at_release`) |

Correlation: sources from one datum relation, one board field or one material row are one source by construction (they cancel where the arithmetic makes them cancel). Source identity is the declaring site read through one instance: two instances of one part definition are two source sets; two parts that name one `material` declaration read one CTE source, and two `material` declarations from one package row are two sources. Two datums cut in one setup are independent. `correlated { a, b }` at assembly scope states that `a` and `b` are one physical variable (lithos 4.4: fully correlated); it is not a model of one-setup machining, whose holes keep independent errors (partial correlation is not in v0). It is a statistical statement only: it never changes `.wc` (the two stay independent there, lithos 4.4), and under `at rss` the two sources add linearly instead of in quadrature. A distribution word other than `norm(k sigma)` or `uniform` is `R10318 retired_distribution_word`.

### 4.2 Postures (H-D4)
| Posture | Spelling | Ledger grade | Can prove |
|---|---|---|---|
| worst case | `require x: e;` (default `at wc`) | `proved` or refuted with a witness | every claim, including hard limits |
| statistical | `require x: e at rss(3sigma);` or `require y: yield(e) >= p at rss(3sigma);` | `estimated`, posture `statistical(3sigma)` | assembly-yield claims on `fit` and `stack` checks; never a check kind whose `CheckKind` row is `hard_limit` (`R25407 rss_on_hard_limit`, section 7.1) |

### 4.3 Statistical model (H-D31)
First-order RSS over centered distributions, clipped at the bound: the band is the kernel's `.stat(k sigma)` (lithos 4.4; summary: `k * sqrt(sum ((dy/dx_j) * sigma_j)^2)`, with `sigma_j = t_j / k_j` for a `norm(k_j sigma)` source and `t_j / sqrt(3)` for `uniform`). There is no mean shift and no inflation factor in v0 (`at rss(k sigma, shift: ..)` is v0.5); widening `t` is not a substitute, because it changes `.wc`. "Clipped at the bound" is a hypothesis about inspection: parts outside the written tolerance are screened out, so `.wc` is over the bound and `.stat` over the distribution inside it. Rules:
- `at rss` over a bound-only source is `R25409 stat_without_distribution` (the message names the source's owner: a `board_mech` field without `~` is the board owner's fact).
- A chain crossing a kink (`min`, `max`, a contact that opens) needs `assumed(rss_kink, because: "..", expires: "..")` before `at rss` is accepted; otherwise `R25408 rss_kink`.
- `k sigma` on a source whose distribution is not symmetric about its mean (lithos 4.4) is `R25411 ksigma_on_asymmetric`; `norm` and `uniform` over any limits, asymmetric limits such as `8mm.tol(-0.1mm, +0.0mm)` included, are symmetric about the mid-limit and admitted, with `sigma` from the half-width (lithos 4.4); an `at rss` with no confidence word is `R25412 rss_confidence_missing`.
- A material-row interval (`alpha`) is not a tolerance source: under `at rss` it enters as an interval shift of the statistical band, never as a distribution, and never raises `R25409 stat_without_distribution`.
- `yield(e) >= p at rss(k sigma)` prints the one-sided normal tail, rounded toward the refuting side.
- Float at a `Fastened` mate (section 4.4), with its rotation term, is taken at worst case before any RSS. v0 references every datum regardless of material boundary: no datum shift exists.

### 4.4 Stacks are queries
`stack s = gap(a, b) along x in frame.base;` asks the mate graph (section 5) for the path of datum relations and mates from `a` to `b` and sums the signed relations it finds along `x`, plus every source the path crosses (pose translations, position zones, form zones, finish growth, `shape_tol` of face-located directions, imported board fields (thickness, hole `d`, the tolerance of a `pos` or `pose` where the board states one, and `bow_twist`, below), float of a clearance hole at a `Fastened` mate for in-plane axes).
- `through [m1, m2]` pins the path where more than one exists; two paths with no `through` is `H52002 stack_path_ambiguous` (both printed); no path is `H52003 stack_path_absent`.
- `chain [c1, c2, ..]` is an optional assertion listing the contributors; a chain naming a different set than the query finds is `H52004 chain_disagrees_with_graph`, printed with both lists.
- Every mate the path crosses MUST list `stack` in `paths:` (`H52001 mate_paths_missing`).
- Float at a `Fastened` mate (H-D69): along an axis perpendicular to the fastener axis, the mate contributes `+/- (d_hole.hi - d_major.lo) / 2`, where `d_hole` is the clearance hole the mate names with `hole:` (absent on any `Fastened` mate between the two parts: `H52016 fastened_hole_missing`, naming that mate) and `d_major` is the fastener row's major-diameter band. Write `f` for this half-float. `f` bounds the offset at a fastener axis only. The `Fastened` mates with `hole:` between one pair of parts are a pattern; for a claim read at a point `P` the pattern contributes `+/- (f + 2 * (f + p) * r / s)`, with `f` the largest half-float of the pattern, `p` the largest, over the pattern's fasteners, of the half-width of the clearance hole's position zone or board `pos` tolerance (`+/- t` on a board `pos` is a disc of radius `t`, a diametral zone `2 * t`, cuprite 7.3) plus the half-width of the tapped axis's position zone times the projection factor `(1 + 2 * P / D)` of section 7.9 (`P` the grip `.hi`, `D` the tapped datum's `tap_depth.lo`: the screw meets the clearance hole above the tapped hole; the tapped zone read across the mate as a translation source is scaled by the same factor), `s` the largest nominal spacing between two fastener axes of the pattern, and `r` the least, over those axes, of the nominal in-plane distance from the axis to `P` measured perpendicular to the stack axis. (Each hole moves at most `f + p`, so the part turns at most `2 * (f + p) / s`; a turn `w` moves `P` along the stack axis by `w` times that lever.) A pattern of one mate read at `r > 0` is `unproved: rotation_unconstrained` unless another mate between the two parts fixes the rotation. A v0.5 pattern solver may narrow the term.
- Board flatness: when a `BoardMech@1` states a nonzero `bow_twist`, every stack that ends on a datum of that board (a face, a thermal pad, a connector datum, `height_max`) along the board normal adds `+/- bow_twist.hi`. The grip stack of an engagement claim (board face to the seat it is `Fastened` to) is exempt. An assembly that flattens the board says so once: `assume(board_flat, board: <alias>, because: "..", expires: "..");` (a kernel statement waiver, lithos 3.6: counted (lithos 4.6), dated); the term is then dropped and every row that would have read it has the leaf `waiver` (section 2.4).
- A board `pos` or `pose` with no tolerance is exact to hematite (the tolerance is the board owner's to state, section 11.8); a row that reads one prints the note `board_pose_exact`.
- Accessors: `s` (the band), `s.wc`, `s.wc.lo`, `s.wc.hi`, `s.stat(k sigma)`, `s.sens` (contributors ordered by `|s_k|`), `yield(s >= v)`. Inside `check c: stack(s)` the word `gap` names the same band.

### 4.5 Temperature (H-D32, H-D48, H-D64, H-D75)
- A stack is **CTE-sensitive** iff it sums contributors from two or more CTE sources (one per `material` declaration, section 4.1; a board's `alpha_z`/`alpha_xy` counts as one) or crosses a `fit`. Touching a datum of another part adds no thermal term.
- Every fit and every CTE-sensitive stack MUST carry `over <temp set>`, and the assembly MUST declare `boundary.temp_ref` (the temperature the drawing dimensions hold at): else `H50701 fit_without_temperature`. There is no reference-temperature default.
- Each material contributes `alpha * L * dT` along the axis, with `dT = T - temp_ref` over the temp set. `over boundary.temp_op` gives every part on the path the one band, so `dT` is one shared source across the whole path; parts of one material cancel in proportion to their net length, and the CTE of one `material` declaration is one shared source across every part that names it (two declarations from one package row are two sources, section 4.1).
- Isothermal rule: a path that crosses a mate listed by some `heat_path` is under a gradient by the author's own declaration, so its `over` MUST be a per-part map `over { lug: part_temp.lug, pcb: part_temp.pcb, .. }` or `over { lug: -40degC..=95degC, .. }`; one band over such a path is `H50702 isothermal_over_heat_path`. Shared-source cancellation holds only between parts that read one band.
- A stack that is not CTE-sensitive MAY omit `over`; it is then evaluated over `boundary.temp_op` when the assembly declares both `temp_op` and `temp_ref` (one material: the term `alpha * net_length * dT`), and with no thermal term otherwise.
- `boundary.temp_op` MAY name a `part_temp` row's band (`temp_op: part_temp.lug`), making one band both a design input and a fluorite obligation (CANON K45).

### 4.6 GD&T subset v0 (H-D27, H-D28, H-D42)
- Size: ISO 286 class literals (`+/- H7`) resolved through the part's `tables` package; explicit `+/- t`, `.tol(-a, +b)`; sketch intervals `a..=b`.
- Location: `position: <dia> rfs|mmc|lmc in <part>.drf` on `Axis` and `Point` datums whose location from the DRF datums is `basic`. A `position` with no `in <drf>`, or on a datum with no basic location, is `H51502 position_without_drf`. In a stack the zone is a two-variable disc source; projected on one stack axis it contributes `+/- dia / 2`, plus half the diametral bonus at MMC (`(d - d_mmc) / 2` for a hole, `(d_mmc - d) / 2` for a shaft, as a symmetric source `+/-` that amount: the bonus enlarges the zone in every direction) or at LMC (`(d_lmc - d) / 2` for a hole, `(d - d_lmc) / 2` for a shaft, alike). The bonus is a function of the feature's size source, never a source of its own: under `at rss` it enters with that size source as one correlated term (the two add before the root-sum-square); under `at wc` a claim that reads the axis alone takes its largest value, and a claim that also reads the feature's own size (a `clearance`, a `fit`, a stack to the feature's surface) evaluates size and bonus as the one source they are (section 4.1): each size in the band is taken with the bonus that size gives, so at the MMC size an `mmc` zone has no bonus. A diametral zone compared on one axis enters at half its diameter.
- Form and orientation: `flatness: z` is a one-sided `0..=z` source on the face; `perpendicularity: z` is a symmetric `+/- z` source (orientation error has no preferred side). Both hold for a stack that reads the datum inside the extent of its own face (the bound face's `bbox`, or the primitive face). A stack that crosses a mate seated on the datum and reads a point at distance `r` outside a seat of extent `s` (both nominal, measured along the direction from the seat to the point) scales the source by `(1 + 2 * r / s)`: a zone `z` over a seat `s` allows a tilt `z / s`. A datum with no face extent (an assembly datum) read that way is `unproved: lever_arm`.
- Coverage: v0 has size, position, flatness and perpendicularity. Straightness, circularity, cylindricity, parallelism and angularity zones (`parallel:` is exact), profile of a line and of a surface, circular and total runout, composite and pattern position, projected tolerance zones, datum targets and datum material-boundary modifiers do not exist in v0; their keys are `R10201 syntax_unexpected`, and section 16.2 lists what the author supplies instead.

### 4.7 Standards words and tables (H-D11, H-D29, H-D30)
- `tolerancing: .asme_y14_5_2018 | .iso_gps(.independency) | .iso_gps(.envelope)` is required per part (`H50201 tolerancing_missing`). hematite models its zones and modifiers after the named standard and claims no conformance; the standard's text is the user's.
- Envelope vs independency (the one semantic difference in v0): under `.asme_y14_5_2018` and `.iso_gps(.envelope)` a size datum's form is bounded by its size limits (the body at MMC is a perfect form and enters a `clearance` check as such). Under `.iso_gps(.independency)` form is bounded only by a written form zone, so a `clearance` check on a size datum with no `flatness`/`perpendicularity` reads an unbounded form and is `H50202 form_unbounded_independency`.
- `tables <package>` names the package class literals and general classes resolve through (`std.tol.iso`). A class literal or a general class (`general_tolerance: .iso2768_m`) on a part whose `tolerancing:` names no `tables` is `H50402 tol_table_missing`; a literal `general_tolerance: +/- <t>` needs no table. No table is embedded in any compiler.
- Class literal case: upper case is a hole class, lower case a shaft class; a class whose case disagrees with the datum's material side (from its fit role, `hole:` or `shaft:`, or from the bound body face's side) is `H50401 tolerance_class_case`.
- A class literal is read only after `+/-`, and the grammar passes any word there. When that word is both a class of the part's `tables` and a name in scope (a `use` alias, an assembly item, a datum of the part), it is `H50403 tolerance_class_shadowed`.
- A relation or primitive size with no tolerance on a part with no `general_tolerance:` is `H50101 tolerance_missing`.
- A table size range is "over `lo` up to and including `hi`": `10mm` reads the 6..10 row.
- The envelope or independency reading is always the one named by `tolerancing:`; a general class or a `general_tolerance: +/- <t>` literal supplies limits only, and a general class implies no general geometrical tolerance.

### 4.8 Allowables over temperature (H-D33)
A `Material@1` strength is a list of rows, each a band over a temperature sub-range of `valid.temp`. A check reads the hull of every row overlapping its temperature set (the `over` set of the `require` row). A check with no `over` that reads a property with more than one row is `H50302 allowable_temperature_unset`; a single-row property needs no `over` (its validity is still checked against `boundary.temp_op`). There is no interpolation. A read outside `valid.temp` is `R25901 outside_validity_domain`, printing the temperature outside. A heat path (section 5.7) and a `MassProps@1` export (section 11.3) have no `over`: their temperature set is `boundary.temp_op`, every `conductivity` and `specific_heat` they read is the hull of the rows overlapping it, and the band is exported as their `valid.temp` (fluorite checks its node enclosures against it); an assembly with no `temp_op` whose heat path or `MassProps@1` reads a property with more than one row is `H50302 allowable_temperature_unset`.

### 4.9 Life and drift
Wear is the regolith `drift` form over the `boundary.life` case axis; hematite defines no drift syntax. `datum shank: Axis { d: 10mm +/- f7 ~ norm(3sigma), wear: drift(0mm..=0.012mm over boundary.life) }` with `life: 0cycles..=2_000_000cycles source ".."`. Every claim reading `shank` is evaluated at every `life` corner.

### 4.10 Linearised 3D stacks
A stack whose contributors include angles or out-of-axis positions is evaluated inline only when the compiler can bound the sensitivity: an interval Jacobian over the whole source box gives a mean-value enclosure, and the row is `proved` with the marker `proved(linearised)`. The report prints the first-order band and the Jacobian spread term separately. Where the interval Jacobian does not bound (a contact that opens, a derivative that changes sign) the stack is refused inline with `unproved: nonlinear` and goes to the Monte Carlo producer (v0.5, posture `simulated(host(feldspar.tol.monte_carlo), runs)`, grade `estimated`, never a hard limit). v0 implements the 1D case and the linearised case in which every contributor is axis-aligned or a declared rotation of one frame family.

### 4.11 Sketch and allocated grades
A relation may be an interval early in a design: `datum top: Plane { parallel: a, dist(a): 8mm..=12mm }`. Every claim over it is evaluated across the whole interval, and the report prints the sub-interval on which each claim holds (`lid_gap sketch holds over 9.4mm..=12mm`). The row grade is `sketch`; release refuses it (`R26308 sketch_at_release`). `+/- auto` (v0.5) asks `feldspar.alloc` for tolerances; the compiler re-runs every listed claim inline at the proposed values, graded `allocated`; release refuses every `allocated` row (`R26307 allocated_at_release`) until the numbers are written as literals. An allocation carry stale after a load or geometry change is `H51201 allocation_stale` (v0.5). Only an interval written as a datum relation is a sketch; an interval in any other position is an ordinary band. The fix-it of `R26308 sketch_at_release` on a `dist()` interval prints the `+/-` form of the same limits.

---

## 5. Mate graph and projections

### 5.1 Mate kinds
A mate is a typed edge between one datum of each of two parts (or a part and an assembly datum). It makes the two datums coincide at nominal: two planes coplanar, two axes collinear, a point on the other datum. Plane normals may oppose (the faces touch) or agree (the faces are flush). Both ends are datums; a mate never names a face. The coincidence above is what a placing mate does; an axis mated with a plane is normal to it and passes through it (a rod through a hole, a nut on the plane). A closure (section 3.2) places nothing: its nominal distance is whatever the placed datums give (15.1 `die_pad` joins two planes 0.40mm apart, the gap its filler fills). A closure between opposed planes whose nominal distance is negative (the two parts overlap at nominal) prints the note `closure_interferes <d>` on every row that crosses it; it is not refused, because a compliant part is written that way (15.5a: the 0.6mm pad sheet in the 0.40mm `sink_gap`, modelled by the `sink_gap` stack and `conduct(pad, len: sink_gap.wc, ..)`).
| Kind | Relative motion | Required fields | Opens |
|---|---|---|---|
| `Fixed` | none | `paths:` | stack, load, heat projections |
| `Fastened` | none, by a fastener part | `fasteners:` (one row, or a list: fastener first, then washers), `paths:`; `engagement_min:` when the `b` part holds a tapped datum perpendicular to `b`; `axis: <datum>` naming the fastener axis when the `b` part holds more than one such tapped datum (else the engagement query has several candidates: `H52002 stack_path_ambiguous`); `hole: <datum>` naming the clearance hole of the `a` part the fastener passes through, required for any in-plane read across the mate (`H52016 fastened_hole_missing`); `hole:` MUST name an `Axis` datum with `d:` of the `a` part (else `H52016 fastened_hole_missing`, note `<datum> is not a clearance hole of <part>`); a joint with no tapped datum (nut and washer) names the fastener axis with `axis: <hole datum of the b part>` | engagement (section 5.4); float in stacks |
| `Pinned` | rotation about the shared axis | `fit:` | fit at temperature, `bearing_stress` on a lug |
| `Sliding` | translation along the shared axis | `fit:` | fit at temperature, `clearance` |
| `Pressed` | none, by interference | `fit:` naming an `Interference` fit | fit at temperature |
| `Rolling` (v0.5) | rotation through a bearing part | `bearing:` | fit classes read from the bearing facet; `bearing_life` |
| `Connector` | none, a connector pair | bound from a cuprite system mate (section 5.5) | stack projections through facet values |

A `Fixed` mate between two `Plane` datums whose sides (below) agree states an alignment, not a contact (a lid edge set flush with a base edge). It MUST carry `align: 0<unit> +/- <t> source ".."` (nominal zero: the planes coincide; a step between them is a `dist(..)` relation), the tolerance of that alignment, a source in every stack that crosses the mate; absent, `H52001 mate_paths_missing` names `align:`. `t` bounds every point of the aligned face (a zone, so it also bounds tilt over the face extent `s`); a stack that reads a point at distance `r` outside that face scales `t` by `(1 + 2 * r / s)` (section 4.6). A plane-to-plane mate that lists `heat` or `load`, and every plane-to-plane `Fastened` mate, requires opposed sides. A plane's side is the one its `normal:` states, else the side of the body face it binds to (sections 3.3, 3.4), else, for a board datum, the outward side of that board face (section 11.8), else, only when none of these gives it a side and this mate places its part, the side opposite the other datum's (the facing rule of section 3.3). Two planes whose sides agree, or a plane with no side by any of these, is `H52003 stack_path_absent` for that projection.

### 5.2 `paths:` (H-D34)
`paths: [stack, load, heat]` names the projections a mate takes part in. A mate with no `paths:`, or a query (stack, load path, heat path) crossing a mate that does not list its projection, is `H52001 mate_paths_missing`. `paths: []` is legal for a placement-only mate.

### 5.3 Contact record (H-D35, H-D72)
Every mate that lists `heat` carries `contact: { area: <band>, roughness: Ra(<q>), pressure: <band> source "..", interface: <interface> } source ".."` with interface one of:
- `.dry(h_contact: <band [W/(m^2*K)]>)`: a contact coefficient whose source names the finishes and the pressure it was measured at; term `h_contact * area`.
- `.filler(k: <band>, t: <band | stack.wc>, r_contact: <band [m^2*K/W]>)`: a filler (thermal interface material) with bulk conductivity, thickness and per-interface contact resistance (two interfaces); term `1 / (t / (k * area) + 2 * r_contact / area)`.
- `.filler(impedance: <band [m^2*K/W]> @ <pressure band>)`: a datasheet impedance at a stated pressure, which already includes both interfaces; term `area / impedance`.

A heat mate whose `contact:` lacks `pressure` (with source), a `.dry` with no `roughness` or `h_contact`, or a `.filler` with neither (`k`, `t`, `r_contact`) nor `impedance`, is `H52005 contact_incomplete`; bulk `k` alone is never accepted. There is no inline law from roughness and pressure to `h_contact` and no clamp-load model in v0 (v0.5). Contact `area` MUST NOT exceed the area of either end's face: the face of a `board_mech` thermal pad (its `area`), of an exact-primitive face (less the cross-section `pi / 4 * d.hi^2` of every hole or tapped axis datum of the part that pierces it; a tapped axis with no `d:` uses its thread row's `d`), or of a bound body face (its face-table `area`); the comparison is `area.hi <= face_area.lo`, else `H52015 contact_area_exceeds_face`. That comparison does not show that the two faces overlap by `area`. When both faces are exact-fragment faces the compiler computes their intersection over the placement tolerances, as its minimum over the offset box (the set of in-plane offsets of one face against the other that the placement tolerances allow, with the pattern rotation of section 4.4 where a fastened pattern places either part; at the corners of the box only when both faces are convex; a face pierced by a hole is not), and requires `area.hi` at most that minimum. That shows the faces overlap by `area`, not where a heat path's column lies: the first mate of a heat path whose overlap is computed or stated locates the column (it may lie anywhere in that region), and a later mate whose overlap is computed counts as shown (section 5.7) only when (a) the face through which the column leaves the part it has just crossed (the upstream part at that mate, in path order) lies wholly inside the other face over the placement tolerances, or (b) the locating region was computed and the two regions, projected along the path onto one plane, share at least the column `area.hi` over the placement tolerances (two mates whose planes are not parallel never pass (b)), or (c) its contact states `overlap:`, which on such a mate bounds the part of the intersection the located column crosses (below); else the path exports `bound: .upper` with the note `column_not_shown <mate>`. A board thermal pad whose `BoardMech@1` row carries `outline`, against an exact-fragment face: the compiler grows the outline by the largest in-plane offset, over the placement tolerances, of any vertex of the outline relative to that face (the in-plane stack evaluated at each vertex, so the pattern rotation of section 4.4 enters at each vertex's lever); when the grown outline lies inside the face at its least material size, the overlap is the pad `area`; otherwise nothing is computed and the next sentence applies. For any other pair (a board pad with no `outline` or not shown inside, a board face, a bound body face) the contact record MAY state `overlap: <band> source ".."`, the author's sourced lower bound, over the placement tolerances, of the intersection of the two faces and, on a mate after the one that locates a heat path's column (above), of the part of that intersection the located column crosses (its source says where the column lies, or that the whole face the column leaves through lies inside the other face), with `area.hi <= overlap.lo` (else `H52015 contact_area_exceeds_face`, naming `overlap`; on an exact-fragment pair a written `overlap:` is checked against the computed intersection); a heat path through such a mate with no `overlap:` exports `bound: .upper` (section 5.7). When a pinned `joint` subject exists for the mate (section 9.4), the contact reads its conductance band from that `Joint@1` instead of the authored record.

### 5.4 Standard parts and engagement (H-D15, H-D36)
Fasteners, washers and inserts are rows of a magnetite package (`std.fasteners`: `fast.iso4762.m3x6`, `fast.iso7089.m3`), each with `d` (nominal), `d_major` (band), `l` (band), `head_h` (band), `t` (washers), `property_class`, and optionally `tip` (incomplete tip threads). A `Fastened` mate opens the engagement claim when the part holding its `b` datum has a tapped datum perpendicular to `b`.
- `engagement = screw.l - sum(washer.t) - grip`, where `grip` is the thickness of clamped material between the washer and the tapped face, read as a stack between the mate's `a` datum and the head-side face of the `a` part along the fastener axis. The engagement claim is evaluated at `temp_ref` (no thermal term: fastener rows carry no CTE, and screw and tapped part grow together to first order); a stack that reads the grip for any other claim follows section 4.5.
- The tapped datum publishes the band `tap_depth = drill_depth - tap_chamfer`, with `tap_depth.lo = drill_depth.lo - tap_chamfer.hi`. `drill_depth`, `tap_chamfer` and `countersink` take `+/-`, `.tol(..)` or an interval. One written bare is a limit the shop is held to, not a nominal: `drill_depth: 7.0mm` is the minimum full-diameter depth (`MIN` on the drawing; no upper limit is stated or read; where the hole must stay blind write the interval, `drill_depth: 7.0mm..=7.5mm`, which prints both limits on the characteristic row; v0 has no rule that compares `drill_depth.hi` with the material under the hole, section 16.2), and `tap_chamfer: 0.4mm` or a bare `countersink` is a maximum. The general tolerance never applies to the three, and the characteristic row (section 10.4) prints `min` or `max`. Every rule reads `tap_depth.lo`, which for a bare pair is the written difference. `drill_depth` is measured from the tapped face to the end of the full drill diameter (the drill point is not counted). `tap_chamfer` is the length at the bottom of the hole that carries no full thread (the tap's lead, which the shop's choice of tap sets; it is not the chamfer at the mouth). Take it from the tap the shop names (its chamfer length in thread pitches times the pitch: about 1.5 to 2 pitches for a bottoming tap, 3 to 5 for a plug tap), never from the drawing's mouth-chamfer note, which is `countersink`; the `0.4mm` of the section 15 examples (0.8 pitch on M3) assumes a thread-milled hole. `countersink` is the axial depth of the countersink or mouth chamfer below the tapped face (not its diameter).
- `tapped: <t>` names a thread row of the fastener package the mate's first fastener comes from (`m3` is that package's `thread.m3`, with `d` and `pitch`); the first fastener row's `d` MUST equal the thread's `d`, else `H52007 engagement_short` in its thread-mismatch form (section 14.1).
- The mate MUST declare `engagement_min: <expr> source ".."` (an expression over quantities and the fastener row's fields, `1.5 * 3mm` or `1.5 * fast.iso4762.m3x6.d`); missing is `H52013 engagement_min_missing`. No library minimum exists.
- Bounds, both `at wc` only (the `engagement` kind refuses `at rss`, section 7.1; neither row reads a `hard_limit` field): `engagement.wc.lo >= engagement_min` else `H52007 engagement_short`; `engagement.wc.hi <= tap_depth.lo` else `H52010 engagement_bottoms`. Each prints the stack that produced it and a `select` fix-it over the fastener package.
- Optional subtractions: a fastener row field `tip` and a tapped datum field `countersink`; when both are present they are subtracted in the `engagement_min` row only (`H52010 engagement_bottoms` always compares the geometric engagement) and the report prints "full-thread engagement"; otherwise "geometric engagement".
- A washer listed after the fastener enters the engagement and never the stack contributors of the clamped parts.
- A nut-and-washer joint ends in no tapped datum and opens no engagement claim; its capacity is a `static` check in the `bearing_stress` mode.

### 5.5 Connector mates (H-D37)
A connector pair is one physical mate with two projections: electrical in cuprite, mechanical in hematite. It is declared once in the cuprite system (`mate mezz1: main.s1 <-> mezz_board.j1;`); cuprite exports `system_mech.mates.<m>` carrying the two part identities and the hashes of the facet rows it used (no numbers). hematite binds it: `mate mezz = sys.mates.mezz1 as Connector { paths: [stack] }`. Each end binds to the datum its facet row names (`facet.mate_datum`); a part with no such datum is `H52009 connector_datum_missing`. A `Connector` naming a mate the system does not export is `H52006 mate_not_in_system`. Values are read through the hashed facet row (`sys.mates.mezz1.facet.mated_height`), never through cuprite. A system mate hematite never binds grades `unproved: mechanical` in cuprite's ledger.

### 5.6 Load paths (H-D67)
`load_path p4 = path(box4.web_hole -> roof.anchor_a);` asks the mate graph which mates and parts a load crosses on its way to the end datum, through mates that list `load`. The result is a case usable wherever `static` takes one: its demand is the sum of the boundary load cases whose route from their `at:` datum to the end datum passes the start datum, resolved through the frames; `p4.ultimate` scales each case by its own factor. Load routing in v0 is statically determinate: from each load's `at:` datum there MUST be at most one route to the end datum through `load` mates; a case with no route adds nothing to the demand (the sum above); two routes are `H52002 stack_path_ambiguous` (both printed; fix-it: remove `load` from the `paths:` of the mate that does not carry the load, which is the author's stated assumption).

### 5.7 Heat paths (H-D39, H-D40, H-D41, H-D65)

Temperature set (decisions N14-H48, N14-H50). A heat path reads its rows over `boundary.temp_op`; a path written `.. over <band>;` reads them over that band instead and exports it as `valid.temp`, so a hot path in a cool assembly does not widen `temp_op`.
`heat_path h = [from <datum>] [<entry>, ..] [to <datum>] [over <band>];` where an entry is a mate name or `conduct(<part>, len: <band>, area: <band>, source_area: <band>)`.
- A `conduct` entry is conduction through a node part's bulk, `k * area / len`, with `k` the part's material `conductivity` band read as the hull over `boundary.temp_op` (section 4.8); for `conduct(pcb, ..)` (a board, which has no material record) `k` is the named thermal pad's `k_z` from `board_mech`. For `bound: .lower` to hold, `len` MUST be an upper bound of the conduction length and `area` a lower bound of the cross-section; v0 does not check `len` and `area` against the body (section 16.2).
- `source_area` is the footprint through which heat enters the part; a `source_area` larger than the contact `area` of the mate before it is `H52011 conduct_footprint_exceeds_contact`.
- Ends: the path runs from the free datum of its first mate (or the datum named by `from` when the first entry is a `conduct`) to the free datum of its last mate (or the datum named by `to` when the last entry is a `conduct`); a `conduct` at either end with no named datum is `H52014 heat_path_end_unnamed`.
- Board as a node: a path whose first mate stands on a `board_mech` thermal pad's `.opposite` datum (the pad's projection on the other board face) crosses the board and MUST include `conduct(pcb, len: pcb.thickness, area: <pad area>, source_area: <pad area>)` before that mate, else `H52012 heat_path_skips_board`. A path whose first mate stands on `<instance path>.thermal_pad` itself crosses no board.
- Every crossed mate MUST list `heat` (`H52001 mate_paths_missing`) and carry a complete contact record (`H52005 contact_incomplete`).
- Bound direction (the one-column rule): `bound: .lower` iff every node part has a `conduct` entry whose `area == source_area ==` the contact `area` of each adjoining mate, and every crossed mate's contact area is shown to overlap and to hold the path's column (section 5.3: the first computed or stated overlap locates the column; a later computed overlap needs case (a), (b) or (c), and a later stated one bounds the part the column crosses); else `bound: .upper` (with the note `column_not_shown <mate>` when only the column condition fails). A node part between two mates with no `conduct` entry leaves a series term out and exports `bound: .upper`. A parallel route that is not listed only adds conductance, so leaving it out keeps a lower bound conservative.
- Export: one `Conductances@1` entry per `heat_path` (section 11.4): `g` (the series sum of the terms, as a band), `bound`, the entry's grade, recorded as the `leaf_grades` entry `paths.<name>.g: <grade> [<class> <path>, ..]` that every inline-derived carry records (lithos 4.8, CANON K8; no `grade` field in the entry: the join and fluorite read `leaf_grades`, decision N14-F40 applied to this direction), `nodes` (the node parts in order), `from`, `to`, `valid: { temp: <band> }` (the temperature set every row of the path was read over, section 4.8; an authored contact band, `h_contact`, filler `k`, `r_contact` or `impedance`, is an author fact taken to hold over it, so its `source` must cover that band), `hypotheses` (the `len`/`area` declarations, the gap range a filler `t` was read over, the contact pressures), `origin` (`.computed`), `contact_origins`.
- One `heat_path` per series chain; several paths from one source are separate entries; combining them is fluorite's (hematite adds no network).

### 5.8 The stale set (H-D38)
Every stack, load path, heat path and check records the datums, relations, mates, rows and carries its query crossed (its `inputs`). An edit stales exactly the claims whose recorded inputs contain the edited element, and nothing else; a new mate on a path or a changed mate end stales every claim whose query result changes; `lithos why <row>` prints the path. A body re-export that moves no datum stales nothing. A changed `board_mech` field (a revision the `use` line names, or an edit inside the revision it pins; a product-published carry, never `R26005 carry_stale`, lithos 10.1) stales every claim that read it; a hand-edited carry is `R26004 carry_hand_edited`.

---

## 6. Process bound and `made_by`

`process: any_of(acme.cnc_3axis, acme.sheet_laser_brake)` names capability rows (regolith capability rows in a magnetite package). The part is checked against what every listed process holds: the bound is the intersection, so the shop may pick any listed process; removing a member can only widen the guarantee. A process is never an authoring mode.

A capability row: `{operation: .ream | .drill | .mill | .turn | .tap | .am_fdm | .brake | .die_cast | .tig_weld | .purchased .., it_grade: a..=b, size_range, hole_comp(d): <band>, min_wall, min_hole, position_min, form_min, bend_r_min(t), draft_min, heat_input: <bool>, stock: [<product forms>], cost_per_it_step, origin: .shop_measured(cpk:, at:, n:, date:) | .handbook | .vendor | .assumed, source, expires}`.

`made_by: .<operation>` on a datum names the operation that makes it; without it the datum is checked against every operation of the listed processes that can make that datum kind.

| Refusal | Code | Example | Fix-it |
|---|---|---|---|
| a tolerance the named operation cannot hold | `H52101 process_cannot_hold` | `10mm +/- H7 made_by .drill`, drill row IT10..=IT12 | `made_by: .ream`, or relax to `+/- H10` |
| a wall under `min_wall` (a `plate` or `tube` wall, or two parallel opposite-facing planes of one part) | `H52102 below_min_wall` | a 1.2mm wall under `am_fdm.min_wall` 1.6mm | thicken, or drop the process |
| a hole under `min_hole` | `H52103 below_min_hole` | a 0.8mm hole under `min_hole` 1.0mm | enlarge, or another process |
| a position or form zone under the operation's `position_min` or `form_min` (checked only when the row states the field; section 16.2 otherwise) | `H52101 process_cannot_hold` | `position: 0.02mm` `made_by: .drill`, row `position_min` 0.1mm | another operation, or a wider zone |
| `made_by:` naming an operation no listed process has | `H52101 process_cannot_hold` | `made_by: .ream` on a part whose processes list no `ream` row | add a process with that operation, or change `made_by` |
| a bend under `bend_r_min(t)` (v0.5) | `H52104 bend_below_min` | a 0.5mm bend on 1.5mm sheet, `bend_r_min(1.5mm)` 1.5mm | `r: 1.5mm` or thinner sheet |
| a cast or moulded wall with no draft | `H52105 draft_missing` | a `Plane` datum parallel to the part's `pull:` axis on a `.die_cast` part, unless the datum's `made_by` names a non-cast operation; a part with a `draft_min` process row and no `pull:` (the message names `pull:`) | `angle(pull): 1deg..=2deg` |
| material condition not covering process heat input (v0.5) | `H50501 condition_vs_heat_input` | a `.t6` row on a `.tig_weld` part | a post-weld condition row |
| material product form not in the process row's `stock` | `H50601 product_form_mismatch` | a `.casting` row on a part whose process stock is `[.plate, .bar]` | a row whose `product_form` matches |
| as-made band refuting a nominal proof | `H51903 as_made_differs` | section 3.7 | resize the nominal |
| a row past `expires:` | `R25902 capability_expired` | -- | renew the row |
| a row without `source` | `R25903 row_without_source` | -- | add the source |

A purchased part (a catalogue part bought to the vendor's own drawing) writes `process: any_of(<vendor row>)`, naming a capability row with `operation: .purchased` and `origin: .vendor`; `min_wall`, `min_hole`, `position_min`, `form_min` and draft rules are not evaluated against a `.purchased` row, and a part needs no `drawing:` when every operation row of every process it lists is `.purchased` (section 10.4). The vendor's drawing governs such a part, so it MUST carry `item:` (the vendor's part number and revision): without it a release is `H52501 characteristics_uncited` with the note `purchased part unidentified`. Its datum relations and sizes are the author's transcription of the vendor drawing, facts and not limits a shop is held to (section 2.4): every row that reads one prints the note `vendor_limits_retyped` and carries the leaf `authored`. A part made to this part's print by an outside shop is not purchased: its row names the shop's operation (`.mill`, `.turn`, ..) with `origin: .vendor` when the shop's capability sheet guarantees the limits, and the part is held to its own drawing.

A sealed release is checked against row expiry at its seal date: `R25902 capability_expired` fires for an unsealed build, and for a sealed one only when the row had expired when the seal was made.

Capability rows are evidence and appear in reports with their origin:
```
capability acme  (shop.example.process @ 3f1a..)
  ream  IT7   3mm..=30mm   .shop_measured(cpk: 1.41, at: IT7, n: 212, date: "2026-07-14")  expires "2027-01-14"  source "FAI lot 4471 CMM"
  mill  IT10  any          .handbook   source "shop handbook r2 (illustrative)"
  bore  IT6   10mm..=80mm  .assumed    counted waiver
```
`cost_per_it_step` ranks fix-it options and never enters a proof row. `lithos identify --capability <shop> <operation>` (v0.5) refits a `.shop_measured` row from inspection data and emits a `capability_proposal` carry; it never writes into the pinned package (rows are never fit subjects, H-D7).

---

## 7. Check catalogue (v0)

### 7.1 Registry
Every check kind is a regolith `CheckKind{required_keys, method, max_posture, hard_limit}` row registered by hematite (CANON K47). `R25407 rss_on_hard_limit` reads the `hard_limit` flag, and nothing else does: a row is a hard-limit row for the admit rule only when it reads a flagged field (in hematite the strength fields of `Material@1`, section 12.1; lithos 2.4.3, decisions N14-L77, N14-L85, N14-L94), so a `static`, `buckling` or `fatigue` row is one (a read in a range guard or a refutation test counts: `.euler` reads `yield_strength` in its transition slenderness, every `fatigue` row reads `ultimate_strength`) and is admitted at its minimum only when closed inline (2.4); `evidence`, a waiver on its `unproved` outcome and a `simulated(..)` closing admit nothing (14.4). A kind not in this table does not exist in v0.

| kind | args | required keys | max_posture | hard_limit (kind: `at rss` refused) | accessors | Refutation |
|---|---|---|---|---|---|---|
| `fit` | `(<fit>)` | `over` (on the fit) | `statistical` | no | `c`, `c_min`, `c_max` | refuted row; `H50701 fit_without_temperature`, `H50702 isothermal_over_heat_path` |
| `stack` | `(<stack>)` | axis with frame; `over` when CTE-sensitive | `statistical` | no | `gap` (= the stack), `.wc`, `.stat`, `.sens`, `yield(..)` | refuted row; `H52002 stack_path_ambiguous`, `H52003 stack_path_absent`, `H52004 chain_disagrees_with_graph` |
| `clearance` | `(<datum a>, <datum b>)` | `over` | `proved` | yes | `gap` | refuted row; `H50202 form_unbounded_independency` |
| `floating_fastener` | `(holes: [<hole datums>], fastener: <row>)` | modifiers on every hole (a board hole needs none, section 7.9) | `proved` | yes | `slack` | refuted row |
| `fixed_fastener` | `(hole: <datum>, tapped: <datum>, fastener: <row>)` | modifiers on both (a board hole needs none, section 7.9) | `proved` | yes | `slack` | refuted row |
| `engagement` | `(<mate>)` | `engagement_min` on the mate | `proved` | yes | `engagement` | `H52007 engagement_short`, `H52010 engagement_bottoms`, `H52013 engagement_min_missing` |
| `static` | `(part: <part>, case: <case \| load path>)` | `method` | `proved` | yes | `margin`, `margin.<mode>` | refuted row; `H50301 allowable_without_basis`, `H50302 allowable_temperature_unset`, `H51701 out_of_plane_unmodelled`, `H51301 factor_without_source` |
| `buckling` | `(part: <part>, case: <case>)` | `method`, `end_fixity` | `proved` | yes | `margin` | refuted row |
| `fatigue` | `(part: <part>, case: <case>, spectrum: constant(<cycles>, ratio: <r>))` | `method` (one mode), `mean_stress`, `stress_concentration`, `surface`, `size`, `reliability`, `damage_limit` | `proved` | yes | `damage`, `margin` | refuted row; `H51401 fatigue_modifier_missing` |
| `bearing_life` | `(case: <case>, speed: <band>)` | `c_dyn`, `kind`, `load_factors`, `a_iso`, `reliability` | `proved` | yes | `l10h` | refuted row |
| `mass` | `(<part> \| <assembly>)` | -- | `proved` (exact fragment or bracketed) / `model_derived` | no | `mass` | refuted row |
| `cutout` | `(<cutout datum>, <alias>.connector(<instance path>))` | -- | `proved` | yes | `offset_x`, `offset_y`, `offset_z` | `H52201 cutout_misaligned` |
| `route` | `(<route>)` | waypoints with `bend_r` | `proved` | yes | `bend_margin` | `H52203 route_bend_below_min`, `H52204 route_through_keepout_missing` |
| `access` | `(<alias>.connector(<instance path>))` | -- | `proved` / `model_derived` | yes | `clear` | `H52202 access_blocked` |
| `disjoint` | `(<part \| route>, <keepout \| keepin>)` | -- | `proved` / `model_derived` | yes | `clear` | refuted row |
| `edge` | `(<edge>)` | -- | `proved` | yes | `r`, `size` | `H51901 blend_absent` |
| `inspectable` (v0.5) | `(<claim>)` | -- | -- | -- | -- | `H52301 uninspectable` |

Check keys are written `key: value source ".."` before the `require` rows. Margins are `allowable / applied - 1` and print rounded down. `within(<eps>)` after the kind (with parentheses) names an `unmodelled` set whose terms enter the margin per section 9; `x within a..=b` inside a `require` is the kernel interval test. Inside `unmodelled` the kernel term grammar writes `source("..")` (CANON K34); everywhere else hematite writes `source ".."`.

### 7.2 Load cases
A case has a limit form (the bare case) and an ultimate form (`<case>.ultimate`, every load `f`, `m` and `pressure` scaled by `factor`). A case with no `factor`, or a factor with no `source`, is `H51301 factor_without_source`. A `load_path` is a case (section 5.6).

### 7.3 Allowables by mode and form
Each mode named in `method:` reads its allowable from the material record by mode and by form; a check never restates an allowable. A record without the entry, or an entry without `basis` (or with `typ`), is `H50301 allowable_without_basis`. A strength written as one quantity with a basis is that allowable value; a band is read at its lower limit.

| mode | limit form reads | ultimate form reads |
|---|---|---|
| `net_section_tension`, `transverse`, `axial`, `bending`, criterion-combined, `web_crippling`, `thin_wall_pressure` | `yield_strength` | `ultimate_strength` |
| `bearing_stress` | `bearing_yield` | `bearing_ultimate` |
| `shear_out`, `torsion` | `shear_yield` | `shear_ultimate` |

### 7.4 Closed forms (`static`, `buckling`) (H-D68)
All forms are evaluated over bands; every input is taken at the limit that raises the stress (lower width, thickness, edge distance and section; upper hole diameter where it reduces area). The forms are modelled after the cited methods; hematite claims no conformance.

| mode | stress or capacity | inputs |
|---|---|---|
| `net_section_tension` | `F / ((w - d) * t)` | lug `w.lo`, hole `d.hi`, `t.lo` |
| `bearing_stress` | `F / (d * t)` | `d.lo` of the shaft datum of the `Pinned` mate at the hole (no such mate: the check key `bearing_diameter: <band> source ".."` is required), `t.lo` of the primitive the hole axis passes through |
| `shear_out` | `F / (2 * (e - d / 2) * t)` | `e.lo`, `d.hi`, `t.lo` |
| `transverse` | interaction `R_a^1.6 + R_tr^1.6`, margin `1 / (R_a^1.6 + R_tr^1.6)^(1/1.6) - 1`, with `R_a = F_axial / P_axial` (the governing in-plane mode capacity) and `R_tr = F_tr / (k_tru * d * t * F_allow)` | check key `transverse_efficiency: <band> source ".."` (`k_tru`, from the user's licensed lug method); a lug case with an out-of-plane component and no `transverse` mode is `H51701 out_of_plane_unmodelled` |
| `web_crippling` | capacity `c_w * t^2 * sqrt(modulus * F_allow)` | check key `crippling_coefficient: <band> source ".."` (`c_w`) |
| `axial` | `F / A` | primitive section area `A.lo` |
| `bending` | `M * c / I` | `M = std.mech.moment(arm, force)` about the section at the primitive's root face; `c`, `I` from the primitive section |
| `torsion` | `T * r / J` | round sections only in v0 |
| combined | criterion `von_mises` (`sqrt(s^2 + 3 * tau^2)`), `tresca` (`sqrt(s^2 + 4 * tau^2)`) or `max_principal` (`s / 2 + sqrt((s / 2)^2 + tau^2)`) | written as a mode in `method:` beside the components it combines |
| `thin_wall_pressure` | hoop `p * (d_in / 2) / t` | `tube` primitive, `p.hi` from the case `pressure: .. on <datum>`, `d_in.hi`, wall `t.lo`; refused as `unproved: wall_not_thin` when `d_in.lo / (2 * t.hi) < 10` |
| buckling `.euler` | `P_cr = pi^2 * E * I / (K * L)^2` | `E` = `modulus.lo`, `I.lo`, `K` = `end_fixity.hi`, `L.hi`; refused as `unproved: euler_out_of_range` unless the least slenderness `end_fixity.lo * L.lo / rho.hi` is at or above the largest transition slenderness `pi * sqrt(2 * modulus.hi / F_cy.lo)` |
| buckling `.johnson` | `P_cr = A * F_cy * (1 - F_cy * (K * L / rho)^2 / (4 * pi^2 * E))` | `F_cy` = `yield_strength`; `rho = sqrt(I / A)`; refused as `unproved: johnson_out_of_range` unless the largest slenderness `end_fixity.hi * L.hi / rho.lo` is at or below the least transition slenderness `pi * sqrt(2 * modulus.lo / F_cy.hi)` |

`margin` is the minimum over the listed modes. A `static`, `buckling` or `fatigue` mode reads its section from an exact primitive of the part's body and never from a face table: on a part whose body is a producer body the row is `unproved: no_section` (section 16.2 names the supply). A `Polymer` or `Elastomer` part is `unproved: no_polymer_method` (section 12.1). A sourced factor written as a check key `stress_concentration: <band> source ".."` multiplies every stress the check computes and is a proof input (H-D49).

### 7.5 Fatigue (H-D70)

Cycle range (decision N14-H51). A `fatigue_curve` row has `valid: { cycles: a..=b }`; a read outside it is `R25901 outside_validity_domain` (CANON K39).
- Curve: the material's `fatigue_curve` rows are Basquin bands `{temp, sf: <band MPa>, b: <band>, basis, source}` with `S_a = sf * (2 * N)^b`; no interpolation.
- Modifiers (required keys, each `<band> source ".."`): `stress_concentration` (the fatigue notch factor `k_f`, which multiplies the section stress `S`, taken at `.hi`; `1.0 source ".."` MUST be written to claim an unnotched section; there is no default), `surface`, `size`, `reliability` (the surface, size and reliability factors `k_a`, `k_b`, `k_r`; a load-type factor is folded into `size` by the author's source); the effective coefficient is `sf.lo * k_a.lo * k_b.lo * k_r.lo`. `mean_stress: .goodman | .gerber | .swt | .walker(gamma: <band>) source ".."`: `S_ar = S_a / (1 - S_m / S_u)` (goodman), `S_a / (1 - (S_m / S_u)^2)` (gerber), `sqrt(S_max * S_a)` (swt), `S_max^(1 - gamma) * S_a^gamma` (walker), with `S_u` = `ultimate_strength`. `S_m` is taken as `max(S_m, 0)` in goodman and gerber (no credit for a compressive mean stress); a row whose `S_max` reaches `S_u` is refuted (static failure) before any life is computed. `damage_limit: <number> source ".."`.
- Stress: the check's `method:` names the one section mode (section 7.4) that turns the case's limit form into the cycle's maximum stress `S`.
- Spectrum: `constant(n, ratio: r)` is `n` cycles between `r * S` and `S` (the case's limit-form stress); it is the only v0 form. `spectrum: <carry>` (a load history counted by rainflow) is a later-tier construct (16.1: named, not specified) and is refused with `H10001 construct_outside_tier` (`<tier>` printed `later`; write `constant(..)`).
- Damage: `D = n / N` (Miner's rule over the row's one block) with `N = 0.5 * (S_ar / sf_eff)^(1 / b)` taken at the bound that maximises `D`; `margin = damage_limit / D - 1`. The damage of two `fatigue` rows is never added, also on one section (16.2), meaning one cross-section that both rows load.
- A missing modifier is `H51401 fatigue_modifier_missing`.

### 7.6 Bearing life (H-D77)
`bearing_life(case: C, speed: <band rpm>)` with keys `c_dyn: <band N> source`, `kind: .ball | .roller`, `load_factors: [X, Y] source`, `a_iso: <band> source`, `reliability: <band> source` (the `a1` factor). `P = X * F_r + Y * F_a` from the case in the bearing's axis frame; `L10 = (c_dyn.lo / P.hi)^p` million revolutions (`p = 3` ball, `10/3` roller); `l10h = a1.lo * a_iso.lo * L10 * 1e6 / (60 * speed.hi)` hours. v0.5 reads `c_dyn` and the fit classes from `std.bearings` facet rows.

### 7.7 Fits
`c = (D_hole - D_shaft) + d_nom * (alpha_hole * dT_hole - alpha_shaft * dT_shaft)` with `dT_hole` and `dT_shaft` one shared source when the fit's `over` is one band, and each part's own band under a per-part map (section 4.5: cancellation holds only between parts that read one band), the CTE of one `material` declaration one shared source, and `wear` drift added at every `life` corner. `c_min = c.wc.lo`, `c_max = c.wc.hi`.

The kind word is a claim. Each `fit` opens the implicit row `hematite:<assembly>.<fit>.kind` (`at wc` only: no posture can be written on it; it reads no `hard_limit` field, so its `claim_row.hard_limit` is `false`, lithos 2.4.3; over the fit's `over` set and every `life` corner): `Clearance` requires `c_min >= 0mm`; `Interference` requires `c_max <= 0mm`; `Transition` requires `c_min < 0mm` and `c_max > 0mm`. A refuted kind row prints `c.wc`, the temperature corner and a `select` fix-it over the part's `tables` package. `Pressed` names a fit whose kind is `Interference`; the kind row is what makes that true.

### 7.8 Clearance (H-D74)
`clearance(a, b)` is the worst-case gap between the two features' envelopes: for two planes, the stack `gap(a, b)` along their common normal minus each face's form allowance (`flatness`, or under the envelope reading the size limits); for a shaft in a hole, `(D_hole.mmc - D_shaft.mmc) / 2` minus half of each position zone at the MMC sizes (an `rfs` zone and an `mmc` zone at the stated diameter, since at MMC an `mmc` zone has no bonus; an `lmc` zone at the stated diameter plus its full bonus `|d_lmc - d_mmc|`) and the orientation sources of the stack between the axes. `over` is the temperature set; motion ranges (kinematic sweeps) are not in v0, so a clearance is checked at the declared placement. A `clearance` whose two datums are joined through a `Pinned`, `Sliding` or `Rolling` mate prints `proved (at the declared placement only)` and grades `estimated`.

### 7.9 Fastener patterns
`floating_fastener(holes: [h1, h2, ..], fastener: <row>)`: every hole `h_i` satisfies `t_i <= H_i - F` (position zone diameter at MMC against the hole MMC size minus the fastener MMC diameter); `slack = min_i (H_i - F - t_i)`. `fixed_fastener(hole: h, tapped: p, fastener: <row>)`: `t_h + t_p * (1 + 2 * P / D) <= H - F`, with `P` the clearance part's thickness along the fastener axis (the grip stack, `.hi`) and `D` the tapped datum's `tap_depth.lo`; `slack` is the difference. v0 has no projected tolerance zone, so the tapped-hole zone is always scaled by the projection factor. `floating_fastener` is exact. `F` is the fastener row's `d_major.hi`. A board mounting hole (section 11.8) carries no modifier and needs none: its position zone (`t_i`, `t_h`) is twice the `t` of the board's `pos +/- t` (a disc of radius `t`, cuprite 7.3), read `rfs` (`0mm`, with the note `board_pose_exact`, when the board states no tolerance), and `H` is its `d.lo`.

### 7.10 Mass (H-D44, H-D66)
`mass(part)` over an exact-fragment body is exact over its primitives' tolerances (volume a rational plus a rational times pi at each corner, times the `density` band): `proved`. Such a part still exports `MassProps@1` (fluorite reads its `c`), computed inline as an inline-derived carry (`computed_from: []`, its `leaf_grades` the leaves of the `density` and `specific_heat` rows read, lithos 4.8). Over a producer body it is `proved` only when the part's `bounding` solid holds (section 8.3), every face of the body is of type `plane`, and the producer volume lies within the bracket's volume band; then the upper limit `bracket volume * density.hi` is `proved` and the lower limit is the producer's (`model_derived`); the row prints `mass.lo model_derived`, so a `mass.wc.hi <= ..` claim proves and a `mass.wc.lo >= ..` claim grades `estimated`. Otherwise it reads `MassProps@1` and is `model_derived`. `mass(assembly)` sums its parts.

### 7.11 Cutout, access, route, disjoint (H-D17, H-D42, H-D71, H-D76)
- `cutout(c, pcb.connector(j))`: `offset_<axis>` for each frame axis lying in the cutout face's plane, each the stack between the cutout datum and the connector datum along that axis, taken along the placement path (the chain of mates that placed each part, section 3.2), so no `through` is needed (H-D87); CTE-sensitive stacks read the require row's `over`. A diametral position zone enters each axis at half its diameter. A require bound failing is `H52201 cutout_misaligned`, printed with `offset_<axis>` and sensitivities.
- `access(pcb.connector(j))`: the connector's `access_box` from `board_mech`, placed at the connector pose (it starts at the pose origin along the facing direction and is centred on the pose in the other two axes) and widened by the offset bands of the stacks that place it, MUST intersect no other solid of the assembly (the board that owns the connector excluded). Against exact-fragment solids the test is exact (`proved`); against a bracketed producer body it is `proved` when every face of the body is of type `plane` and grades `estimated` with the note `bracket_sampled` otherwise (section 8.3); against a producer body with no `bounding` solid the row is `unproved: no_bracket`. Intersection is `H52202 access_blocked`.
- `route(r)`: a route is a polyline of `waypoints`; each interior waypoint's `bend_r.wc.lo` MUST be at least the cable's `min_bend_r` from `cable_mech` (`H52203 route_bend_below_min`, fix-it naming the waypoint); every `through:` entry MUST name a declared `keepin` or `keepout` (`H52204 route_through_keepout_missing`).
- `disjoint(a, v)`: `a` outside a `keepout` (or inside a `keepin`); exact inside the exact fragment; against a bracketed body as for `access`; otherwise `unproved: no_bracket`. Requires every position it reads to be located (`H51803 datum_underlocated`).

### 7.12 Edge
`edge(e)` reads the radius or size of the bound face between the edge's two datums (section 3.6); its band narrower than `2 * shape_tol` is `H51904 kernel_tolerance_coarser_than_claim`.

---

## 8. Inline vs producer

### 8.1 The exact fragment (H-D12)
The inline evaluator handles exactly: half-spaces and the convex polyhedra they bound, cylinders and cones whose axes are skeleton axis datums, and CSG over them, all placed in one frame family (frames joined by declared poses with rational translations and right-angle or declared rotations). Volume, mass and inertia over the fragment are exact (rationals plus rationals times powers of pi; pi is kept symbolic until a comparison, then enclosed outward); distance and containment are exact. Exact primitives (section 3.3) are in the fragment.

### 8.2 The rule (H-D2, H-D12)
A computation is inline iff it is in the exact fragment or is a closed form over bands with a unique result. Everything else is `derived <producer>(..)` returning a carry with posture `model_derived` (grade `estimated`), `simulated(host(<producer>), runs)` for sampled results, or `allocated` for allocation proposals. A producer result in a proof position (a value a `require` compares, a `const`, a condition, a `+/-`) is `H51101 fea_in_proof` (one code for every producer carry, and every views-only import such as fluorite's `thermal_result`, in a proof position, except where the 2.4 table names it as its row's closing step); a producer carry MAY be attached as `evidence <carry>` on a `require` as review evidence: it is checked (8.4), recorded in the row's `inputs`, printed with the row, and changes neither the outcome nor the grade of the row (2.4); an `evidence` clause naming a views-only import is `H51101 fea_in_proof`.

| item | where | carry | checker | max posture |
|---|---|---|---|---|
| tolerance arithmetic, fits, 1D stacks, position zones | inline | -- | -- | `proved` / `statistical` |
| 3D stacks with a bounded interval Jacobian | inline | -- | -- | `proved(linearised)` / `statistical` |
| closed-form static, buckling, fatigue, L10, engagement | inline | -- | -- | `proved` |
| mass and containment inside the exact fragment | inline | -- | -- | `proved` |
| body from CAD | `feldspar.cad.step(..)` | `Body@1` | units, binding (section 3.4) | datums exact; face-read facts `model_derived` |
| mass properties of a producer body | `derived feldspar.mech.mass_props(<part>.body, material: <m>)` | `MassProps@1` | bracket (section 8.3) | `proved` when bracketed and every face is of type `plane`, `estimated` (`bracket_sampled`) when bracketed otherwise, else `model_derived` |
| linear static, modal, thermal-stress FEA | `derived feldspar.fea.linear_static(<part>, case: .., mesh: [..], converge_within: ..)` | `FeaResult@1` | reaction balance within `repro_tol` (`H51001 fea_unbalanced`); convergence rows (`H51002 fea_convergence_missing`) | `model_derived`, never `proved` |
| 3D stacks outside the bounded case (v0.5) | `derived feldspar.tol.monte_carlo(<stack>, n: ..)` | `TolResult@1` | seed and runs recorded; re-run within `repro_tol` | `simulated`, `estimated` |
| tolerance or value allocation (v0.5) | `derived feldspar.alloc.tolerances(..)`, `feldspar.alloc.choose(..)` | `Allocation@1` | every listed claim re-run inline | `allocated` |
| derived equations of motion | `derived feldspar.mech.eom(<assembly>, about: frame.<f>)` | `Dynamics@1` | units, frame, symmetric positive mass matrix | `model_derived` |

A `derived` result is stale when its request (body hash, load case, material row, capability row) changes (`R26005 carry_stale`, whose message names the command, lithos 4.11).

### 8.3 Brackets (H-D44, H-D73)
A producer body MAY carry an authored exact enclosure: `body: feldspar.cad.step(..) bounding <csg> on skeleton;`. The bracket is a CSG expression over exact primitives with exact literal sizes that MUST contain the real body (an outer bound). The compiler checks every probe point of the `Body@1` face table and the producer's volume against it; when any probe point lies outside the bracket, the bracket is ignored and the report notes `bracket_violated` (claims that needed it fall back to `model_derived` or `unproved: no_bracket`). A bracket holds when no probe point lies outside it. Probe points are every vertex plus samples, so the test is a containment proof only for a body whose every face is of type `plane` (a planar face lies in the hull of its vertices); for any other body it is a sample. A holding bracket therefore makes `access` and `disjoint` rows against that body `proved` when every face is a plane, and grade `estimated` with the note `bracket_sampled` otherwise (a solid inside the bracket cannot reach what the bracket does not reach). It makes the upper limit of `mass` (`bracket volume * density.hi`) `proved` when every face is a plane, and `estimated` with the note `bracket_sampled` otherwise; the lower limit stays the producer's and prints `mass.lo model_derived`.

### 8.4 FEA acceptance (H-D52)
`FeaResult@1` is accepted only when its reactions balance the applied loads within `repro_tol` (`H51001 fea_unbalanced`: fix the boundary conditions in the request; `lithos derive <subject>` (`lithos derive --relock <subject>` if it is locked)) and its `convergence` rows hold at least two meshes with `delta <= converge_within` of the request on every quantity of its `summary` other than `reactions` (a carry with `max_vm` needs the `max_vm` delta; a displacement delta does not cover it); the check runs when the carry is derived or read, whether or not a row names it as `evidence` (`H51002 fea_convergence_missing`). Reaction balance is a consistency check, not an accuracy bound; FEA stays `model_derived` until a producer ships guaranteed error bounds (later).

### 8.5 Tests
hematite binds the family `test` form: `drive feature: impulse(..) in frame.<f>`, observables `modal.f(n)`, `strain(<datum>)`, `deflection(<datum>)` and `stack.<name>`, and `conforms` against the `predicts` bands of an `fea_result`. A modal bench test validates the FEA modal result; a fitted damping ratio enters by `lithos identify` as a `model_derived` carry and is never evidence for the claim it was fitted against (`R26304 fit_as_own_evidence`).

---

## 9. Multi-fidelity ladder

### 9.1 Mapping (H-D6, H-D53, H-D54; CANON K12, K46)
| level / retire | hematite meaning | backend spelling | closes | result posture |
|---|---|---|---|---|
| `proof` | an inline closed form over bands proves the claim; for a term, the CANON K9 exact rule | -- | `retire: proof` terms (rare in v0) | `proved` |
| `sim` on `host(<producer>)` | a feldspar producer run on the host: `feldspar.fea_lite` (v0.5) or `feldspar-fea` (CalculiX or Code_Aster run as its child process) at the hash of its `[engines]` line (`engine_hash`, lithos 10.1; a pinned engine id of lithos 10.2, not the install backend `host`; with no such line: `M00120 engine_missing`) for linear static, modal, thermal stress; `feldspar.tol.monte_carlo` (v0.5) | `sim/host(feldspar-fea@<engine_hash>)` | `retire: sim` terms (stiffness, modal bands) to `estimated` (CANON K20); a `kt` term for design work only (9.2: a strength row over a `sim`-closed term is `simulated(..)` and does not release) | `simulated(host(<producer>)[, runs])` |
| `twin` on `measured(<instrument set>)` (v0.5) | the real article's measured geometry (FAI through calibrated instruments) substituted for the nominal datums and run through the inline checks with model loads | `twin/measured(cmm_a)` | `retire: twin` as-made terms (`hole_comp`, form) for that lot | geometry `measured`, loads `simulated` (model loads); result the lowest, `simulated(..)`, so a strength row over a `twin`-closed term is `simulated(..)` and does not release (2.3) |
| `bench(<scope>)` | a physical test with real loads: `article` scope (the real article) or `rig(<fixture>)` | `bench/article`, `bench/rig(shaker_1)` | `retire: bench(static_test \| fatigue_test \| modal \| thermal_test \| assembly_trial)` | `measured` |
| `identify(<run>)` | `lithos identify` fits a `joint` or `dynamics` subject from bench traces (`Fit@1`, `serials >= min_serials`, CANON K17) | -- | `retire: identify(spin_down \| contact \| slip_test)` | narrows the pinned `#fit` band (CANON K5 E1) |

The four classical rungs map as: hand calculation = `proof`; reduced-order model = `sim(host(feldspar.fea_lite))`; full FEA = `sim(host(feldspar-fea))`; test = `bench`. The level set stays exactly `sim | twin | bench` (CANON K12).

Bench scopes are declared per workspace (`bench_scopes { static_test: article, fatigue_test: article, thermal_test: article, assembly_trial: article, shaker_1: rig, .. }`); a `joint` or `dynamics` term with `retire: bench(<rig scope>)` is `R26327 widening_unretirable` ("rig closes nothing on a joint or dynamics model", CANON K10).

### 9.2 Terms (CANON K34)
An assembly declares `unmodelled <ident> { <term>, .. }` with the K34 grammar verbatim; a check names a set with `within(<ident>)`. Term kinds: `gain` (a multiplicative factor on a stress or a conductance), `add_out` (an additive error on a gap or a length), `param` (a band on a model parameter: `h_contact`, `mu`, `alpha`), `dyn` (an effect no closed form represents: vibration response, creep), `delay` (legal, unused in v0). Default bands and retire levels (CANON K46):

| term | kind | default band source | default retire |
|---|---|---|---|
| `kt` stress concentration beyond the named method | `gain` on stress | handbook band with source | `bench(static_test)`; `sim` narrows the band for design work only: a `static`, `buckling` or `fatigue` row closed `simulated(..)` is refused at release (`R26302 export_refuted_or_undergraded`, lithos 2.4.3) |
| `fit_up` assembly shift of a gap | `add_out` on gap | authored with source | `bench(assembly_trial)` |
| `h_contact` dry-joint conductance | `param` on conductance | the contact record band | `identify(contact)` or `bench(thermal_test)` |
| `filler_compression` | `param` on conductance | datasheet band over the gap range | `bench(thermal_test)` |
| `mu` joint friction | `param` on slip load | authored with source | `identify(slip_test)` |
| `form_dev` as-made form beyond the zone | `add_out` on a datum | capability row `hole_comp`, form rows | `twin` (v0.5), else `premise(unobservable)` when no instrument row observes it |
| `creep`, `relaxation` | `dyn` on a preloaded gap | authored with source | `bench(thermal_test)` |
| `vib_response` | `dyn` on stress | `fea_result` modal band | `bench(rig(<shaker>))` |

A sourced factor written as a check key is a proof input (it narrows or refutes the margin); the same uncertainty written as a term is an exposure the ladder retires (it sits outside the margin and counts as debt). Both are legal; the report prints which (H-D49).

### 9.3 hil_debt (CANON K35)
`hil_debt(claim) = sum_k |dMargin/ds_k| * width(s_k) / margin(claim)` over open `bench`/`identify`/`premise` terms (at 0 in the margin); open `sim`/`twin`/`proof` terms sit at `.wc` in the margin; `margin = allowable / applied - 1` for strength kinds and the gap margin for stacks. Worked: the lug of section 15.2 has ultimate margin 0.155 (shear-out governs) with `method_scatter: gain on stress = band(1.0..=1.10) .. retire: bench(static_test)` open; `dMargin/dgain = -(1 + margin) = -1.155` at gain 1, width 0.10, so `hil_debt = 1.155 * 0.10 / 0.155`, about 0.75. A release `envelope { max_hil_debt: 0.5 }` refuses the claim until the static test closes the term or the author buys margin (`e = 13.5mm +/- 0.1mm` gives a shear-out margin of 0.31 and a debt of about 0.42). The same factor written as the check key `stress_concentration: 1.0..=1.25 source ".."` gives margin `1.155 / 1.25 - 1 = -0.076`: refuted, no debt.

### 9.4 Fit@1 and Proof@1 in hematite (H-D7, H-D8, H-D55)
- `#fit` subjects are exactly `hematite:<assembly>.<name>.dynamics#fit=<n>` and `hematite:<assembly>.<mate>.joint#fit=<n>` (CANON K38, K42). The `Fit@1` carry is `<subject id without its #fit key>.fit` (CANON K1); read sites pin `#fit=` literally (`R26332 fit_unpinned`); a body edit at an existing fit is `R26333 plant_edit_same_fit`; narrowing under CANON K5 E1 with `covered_box` and `serials >= min_serials` (`R26331 fit_serials_short` otherwise). `Joint@1` fields: `h_contact | impedance`, `mu`, `k_joint`, `valid: {pressure, temp}`.
- Material rows and capability rows are never fit subjects; narrowing them is a new package row pinned by hash.
- hematite emits no `Proof@1` in v0 (no product names `proved_by hematite` in v0). hematite consumes fluorite's `thermal_intent` proof on each `part_temp` row (section 11.5). Inline claims are ledger rows, not `Proof@1` carries.

---

## 10. Views and inspection

### 10.1 Views
A view is a text projection with a hash, written to a `.view` sidecar and opened with `lithos view`. A view reads; it never feeds a proof.
| view | spelling | shows | tier |
|---|---|---|---|
| section | `view section(<assembly>, plane: frame.base.xz at 20mm, show: [datums, keepouts, routes]);` | the cut, datum names on every bound face, keepout outlines | v0 |
| limits | `view limits(<part>);` | the LMC and MMC bodies of every toleranced datum, side by side | v0 |
| characteristics | `view characteristics(<part or assembly>);` | the characteristic list of section 10.4, its hash, and whether the named document contains the token `<rev>:<hash>` | v0 |
| diff | `view diff(<assembly>, <vcs revision>);` | datums moved, mates changed, claims staled against that revision of the source (the same view as `lithos diff [a] [b]`; an assembly has no `@rev`) | v0 |
| heat | `view heat(<stack \| heat_path>);` | contributors coloured by `.sens`; per-mate conductance; fluorite's `thermal_result` may be overlaid here and only here | v0.5 |
| explode | `view explode(<assembly>, along: mates);` | parts separated along mate axes, mates labelled with kinds and `paths:` | v0.5 |
| flat | `view flat(<part>);` | flat pattern of a sheet part from its bend relations | v0.5 |
| inspect | `view inspect(<part>);` | the inspection plan | v0.5 |
| bom | `view bom(<assembly>);` | one row per part and per fastener row of every `Fastened` mate: `item`, quantity, material row or table row, alternates | v1 (row shape shared with cuprite 7.20a) |

### 10.2 Inspection plan (v0.5)
Derived, not written: for every claim a release proves with bench evidence, the compiler lists the quantities it reads, the datums they hang on and the instrument that observes each, exported as `InspectionPlan@1`. A claim reading a quantity no declared instrument observes is `H52301 uninspectable`.

### 10.3 Instruments (v0.5; H-D43)
`part bore_g: Instrument { measures: lug.hole_a.d, u: 0.002mm, origin: .shop_measured(..), source "cal cert 2291", expires: "2027-05-02" }`. An instrument with no or an expired calibration row is `H52302 instrument_uncalibrated`. Its uncertainty `u` widens every measured band read through it. An instrument's own calibration row MAY be `.assumed` and then counts as a waiver. Evidence conflict: when two instruments observe one quantity and their measured bands do not overlap, the ledger records `R26305 evidence_conflict` and neither measurement proves anything; the conflict is resolved only by withdrawing one instrument with a dated, counted waiver (`assume(evidence_withdrawn, instrument: bore_g, because: "..", expires: "..")`), never by choosing the reading that passes.

### 10.4 Characteristic list and the cited drawing (v0; decision N14-H1)
The characteristic list of a part is derived, never written. It has one row per datum relation that states a quantity (`dist`, `angle`, `pos`; a `basic` one and the exact `pos: <axis> = 0mm` are rows too, their `limits` reading `basic` and `exact`), size (`d`, and each primitive size), zone (`position`, `flatness`, `perpendicularity`), thread (`tapped` with `drill_depth`, `tap_chamfer` and, when written, `countersink`, each with its limits, or `min` and `max` when written bare, section 5.4), edge claim and finish. Row fields: `id`, `kind`, `nominal`, `limits` (resolved at `temp_ref` through the part's `tables`; a general-tolerance row is marked `general`), `drf` (zones: the datums of the DRF in precedence order, not the frame's name) and `modifier` (zones), `made_by`, `standard` (the part's `tolerancing` word). The `id` is unique within the part and stable under a body re-export, and under reordering of the source except for the `.<k>` suffix below: `<datum>.<field>` with the relation argument or the axis when the field takes one (`bore.pos.x`, `bore.pos.y`, `hole_a.dist(slot_l)`, `top.dist(bottom)`, `top.angle(a)`), plain `<datum>.<field>` otherwise (`bore.d`, `hole_a.position`); `<edge>` for an edge claim; `body.<datum>.<size>` for a primitive size, `<datum>` the primitive's reference datum (`on:`, `axis:`, `face:`, else the first of `between:`) and `<size>` its size word (`sx`, `sy`, `sz`, `t`, `l`, `d`, `w`, `e`, `d_out`, `d_in`), with `.<k>` (`k` = 1, 2, .. in source order) appended on every primitive of the group when two or more primitives share the datum and the size word (each such row says so). A primitive size that takes a relation's tolerance or a datum's `d:` (section 3.3) is not a row of its own; that relation or `d:` row is the characteristic. Each `offset` component and each `span` limit of a body primitive (not of a `bounding` solid) is a row too: `body.<datum>.ox`, `body.<datum>.oy`, `body.<datum>.span_lo`, `body.<datum>.span_hi`, with the `.<k>` rule, kind `placement`, `limits` reading `exact` (section 3.3). Rows are sorted by `id`; the hash is the sha256 of the kernel canonical form of the rows without their `made_by` field, together with the part's `item`, `tolerancing`, `general_tolerance` and the material row's id with the part's material callout (the `material` declaration's `condition`, `product_form`, `thickness`, `orientation`), never the row's property bands or the package hash (a property correction or an unrelated row added to the package reissues no drawing; a process change that keeps the limits reissues none either). The hash is printed and cited as `sha256:` followed by 64 lower-case hex digits.

`view characteristics(<part>);` writes the list as text (`.view` sidecar) and the same rows as JSON beside it. Both are plain files, readable without lithos; they are what a drawing's tolerance table, a ballooned drawing or a first-article form is checked against, and a purchase order may name the list as governing. `view characteristics` also writes each list it prints to the content store under its hash (`.lithos/store/<sha256>`, CANON K21), so a later `H52502 characteristics_stale` can name the rows that changed.

`drawing: "<path>" rev "<rev>" cites "<hash>"` in the part head names the released drawing or MBD file by its workspace path (a PDF, an AP242 STEP, a QIF or a CSV file committed beside the source), its revision, and the list hash that document prints in its notes as the token `<rev>:<hash>` (`A:sha256:..`). Under `lithos check --release`, for every `Solid` part with at least one characteristic, unless every operation row of every process its `process:` lists is `operation: .purchased` (a catalogue part bought to the vendor's own drawing, section 6; a part made to this part's print by an outside shop is not purchased, whatever the `origin` of its capability row):
- no `drawing:`, or a `<path>` that names no file in the workspace, is `H52501 characteristics_uncited` (note `document file absent` for the second); a purchased part with no `item:` is the same code (note `purchased part unidentified`, section 6);
- a `cites` hash that differs from the current list hash, or a document whose text does not contain the token `<rev>:<cites>` (the `rev` string, a colon and the `cites` hash), is `H52502 characteristics_stale`. `<path>` is relative to the workspace root. A file whose first bytes are `%PDF-` is read as PDF: its text is every string shown by a text operator in the page content streams and in the form XObjects they draw, mapped to Unicode through the font's `/ToUnicode` CMap, else through its single-byte encoding (ISO 32000-1 section 9.10); a code with neither maps to nothing (no OCR; annotations are not read); the strings of one text operator are joined, a line feed separates the strings of two operators, and an encrypted PDF is `H52502 characteristics_stale` (note `unreadable document <path>`). Any other file is read as UTF-8 text (AP242 STEP, QIF, CSV); a file that is neither is `H52502 characteristics_stale` (note `unreadable document <path>`). The token is searched for in the text as follows. The `rev` string and the colon after it are matched as written (case-sensitively, no whitespace inside), and the character before them is the start of the text, whitespace, or any character that is neither a letter nor a digit: rev `A` is not found inside `AA:sha256:..`, nor in a revision-table row that holds `A` beside the token of another revision. After that colon, whitespace in the text is skipped (a hash wrapped over two lines is found), and `sha256:` and the 64 hex digits are matched without regard to case (drawing notes are lettered in capitals). A `cites` is spelled exactly as `view characteristics` prints it, `sha256:` followed by 64 lower-case hex digits; any other spelling, upper case included, is `H52502 characteristics_stale` (note `malformed cites`, fix-it: the lower-case spelling). A scanned PDF has no text layer and fails the test (note `cites not found in <path> (no text layer)`; otherwise `cites not found in <path>`). The message prints the ids of the rows that differ when the cited list is in the content store, else the two hashes only.

Plain `check` evaluates neither code; `view characteristics(<part>)` prints the current hash and whether the named document contains the token `<rev>:<hash>`. The release record carries one `items` entry per part and per assembly that has a list and per purchased part (section 6): its `kind` (`made`, `purchased` or `assembly`), `item` and `item_rev` (a part's), the `drawing` path and `rev`, the sha256 of the document file as read at release (`file=`) and the list hash (field `items`, lithos 10.1, release record); a purchased part's entry carries its `item` and `item_rev` with `file=none characteristics=none`, so a reissue shows as a new file hash beside a new list hash. Editing `cites` alone never passes: the old document does not contain the new token; reverting the source to an older list while keeping a later `rev` fails too (the document holds no `<later rev>:<old hash>` token). A document that keeps the tokens of its earlier revisions (a history table) still passes a source reverted to that earlier `rev` and list: v0 does not check that the cited `rev` is the document's latest (the release record names the `rev` and the file released). v0 does not check that a document reissued in place under an unchanged `rev` is unchanged (the release record's file hash shows it after the fact, lithos 10.1), nor that the token is visible on the printed sheet. v0 does not check that the numbers printed on the document are the list's (a document reissued with the new hash and stale dimensions passes); the purchase order names the list as governing, and the v0.5 compare `hem check --compare step_pmi:<path>` reads AP242 semantic PMI and reports every characteristic whose limits differ from the list (a PMI tolerance matches a characteristic when every face it annotates binds a datum the characteristic names, by the test of section 3.4, and its datum letters name the faces bound by the datums of the characteristic's `in <part>.drf`; `general` rows are compared with the document's general-tolerance note, not with annotations; a PMI projected zone matches the tapped datum's `position` and is reported with the note `projected_zone_in_pmi` (hematite projects every tapped zone at a fastened mate, section 7.9); a part with no producer body is out of scope of the compare and the message says so; an unmatched PMI tolerance and an unmatched characteristic are each reported). hematite reads no drawing geometry (section 16.2).

An assembly has a characteristic list too: one row per `fasteners` list of a `Fastened` mate (id `<mate>.fasteners`), per `align` (`<mate>.align`), per toleranced frame pose (`<frame>.pose`), per `pos` that places a part by declaration in an assembly frame (section 3.2; id `<part>.<datum>.pos.<axis>`), per contact `pressure` (`<mate>.pressure`) and per `.filler` interface (`<mate>.filler`: its `k`, `r_contact` and a literal `t`, or its `impedance`, with the contact record's `source` as the callout; a `t` read from a stack is not part of the row), hashed as above over the rows alone (an assembly has no `tolerancing`, `general_tolerance` or material row). A `pos` that places a part by declaration stays a row of that part's own list too in v0, so moving the part reissues both documents. An assembly with at least one such row carries the entry `drawing: "<path>" rev "<rev>" cites "<hash>",` (its assembly drawing or work instruction; the part-head entry verbatim, a record entry ended by `,`, lithos 3.1 rule T2) under the same two codes at release (the message names the assembly); `view characteristics(<assembly>);` prints its list.

Both forms in one file (the hashes stand for the ones `view characteristics` prints):
```hematite
use shop.example.materials as mat;
use shop.example.process as acme;
use std.tol.iso;

assembly stand {
    boundary { temp_ref: 20degC source "ISO 1" }
    frame base;
    frame top_f from base by pose(t: [0mm, 0mm, 12mm +/- 0.1mm]);      // a toleranced pose: the assembly's one characteristic, top_f.pose
    drawing: "dwg/STD-000.pdf" rev "A" cites "sha256:ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb",
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm, valid: { temp: -50degC..=100degC } }
    part foot: Solid {
        material: al, item: "STD-001" rev "A",
        drawing: "dwg/STD-001.pdf" rev "A" cites "sha256:3e23e8160039594a33894f6564e1b1348bbd7a0088d42c4acb73eeaed59c009d",
        tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum seat: Plane in frame.base { pos: z = 0mm, normal: -z }
        body: block(on: seat, size: [40mm, 30mm, 6mm]) on skeleton;
    }
}
```

---

## 11. Carries and kernel integration

### 11.1 CANON rows hematite uses
| row | hematite use |
|---|---|
| K1 | subject and id forms: `hematite:<assembly>`, `.part_temp.<part>` obligation ids, `#fit` subjects, the `.fit` carry form |
| K3 | code-owner rule (`H52401 part_temp_refuted` owned by hematite, emitted by fluorite; `H52402 part_temp_unproved` emitted by the kernel ledger join); restatement rule (hematite restates no foreign fact: `board_mech` fields are read, never retyped) |
| K4, K43 | the edge rows of section 11.2 |
| K5 | `Fit@1` narrowing (E1) on `joint` and `dynamics` |
| K7, K8 | carry hashing, `Obligation@1` row shape for `part_temp`, registry rows of section 11.3 |
| K9, K34, K35 | term grammar, exact rule, hil_debt |
| K10, K12 | bench scopes, retire closure map (hematite `twin` backend `measured(..)`, `sim` backend `host(..)`) |
| K13, K30 | code prefixes and numbering (family 524 opened for hematite cross-product obligations) |
| K15, K22 | interval spelling; unit table (`torque`, `stress`, `stiffness`, `compliance`, `thermal_resistance`, `thermal_conductance` kinds) |
| K17 | `min_serials` for fits |
| K20, K21 | engine hash for `feldspar.cad`, `feldspar.mech`, `feldspar.fea`; content store for STEP blobs and FEA blobs |
| K32, K33 | proof staleness as a tool-defect check and re-derivation in every `check` (a `part_temp` edit republishes the row and the same `check` re-derives the fluorite `thermal_intent` proof) |
| K36 | `computed_from` on every hematite value carry |
| K38-K48 | hematite's own rows (this specification is their full statement) |
| K62, K70 | the fluorite side of `Conductances@1`, `MassProps@1`, `part_temp` |

### 11.2 Edge rows (CANON K4, K43)
| edge | carry | role | note |
|---|---|---|---|
| cuprite -> hematite | `board_mech` (`BoardMech@1`, id `cuprite:<board>@<rev>.board_mech`) | v | authored `mech { }` block in the cuprite board (v0); layout-derived (v0.5) |
| cuprite -> hematite | `cable_mech` (`CableMech@1`) | v | harness facets |
| cuprite -> hematite | `system_mech` (`SystemMech@1`) | v | system `mate` lines; hematite binds `Connector` mates |
| hematite -> cuprite | `dynamics` (`Dynamics@1`, `hematite:<assembly>.<name>.dynamics#fit=<n>`) | v | cuprite composes by name, pinned |
| hematite -> cuprite | `mech_intent` (`MechIntent@1`) | v | a record in v0; cuprite reads it from v0.5 |
| hematite -> fluorite | `conductances` (`Conductances@1`) | v | one entry per `heat_path` |
| hematite -> fluorite | `mass_props` (`MassProps@1`) | v | producer carry under the hematite subject |
| hematite -> fluorite | `part_temp.<part>` (`Obligation@1`) | i | `proved_by fluorite:<system>` |
| fluorite -> hematite | proof `thermal_intent` on each `part_temp` row | p | refuted `H52401 part_temp_refuted`, absent `H52402 part_temp_unproved` |
| fluorite -> hematite | `surge_cases` (`SurgeCases@1`), `pressure_envelope` (`PressureEnvelope@1`) | v | read as load cases (`pressure: <alias>.<element>.p on <datum>` from `pressure_envelope`; `pressure: <alias>.<element>.<event>.p_hi on <datum>`, or `.p_lo`, from `surge_cases`; an element and event fluorite could not bound has an entry with `marker: unbounded` and no pressure; a load case that reads it leaves each row over that case `unproved: missing_evidence` (note `surge_unbounded <element>.<event>`: the carried value is absent, not a test result, so the fix is in fluorite: a design whose law bound is proved (a valve event only: no v0 law proves a pump trip, fluorite 3.8); a `trace` that supplies the entry (fluorite 3.8) clears this note but releases no strength row); an entry with `marker: simulated` (a traced event) carries the traced pressure, and a `static`, `buckling` or `fatigue` row over it is computed, written with posture `simulated(..)` (2.3), printed with the note `surge_traced <element>.<event>` and refused at release (`R26302 export_refuted_or_undergraded`, lithos 2.4.3; next step in 14.4), while a row over a `proved(bound)` entry releases like any other; and a path that names no entry of the carry is `R20201 name_unresolved`, fluorite 6.1); hematite never recomputes them |
| fluorite -> hematite | `thermal_result` (`ThermalResult@1`) | v | views only; in a proof position or an `evidence` clause `H51101 fea_in_proof` |
| bench -> hematite | `TestResult@2`, `Trace@1` | v | as the kernel defines them |
| lithos identify -> hematite | `fit` (`Fit@1`) on `dynamics` and `joint` | v | owner hematite |

There is no `cuprite -> hematite` dissipation carry (H-D50: hematite owns no thermal network; a conductance needs no power) and no direct `hematite -> quartzite` edge (cuprite composes and republishes `dynamics`).

### 11.3 Registry rows (CANON K8; hash rule `sha256(len_prefixed(type@schema, canonical_body, sorted(computed_from hashes)))`)
| row | schema | owner / producer | role | `computed_from` | `canonical_body` inputs that are not carries |
|---|---|---|---|---|---|
| `body` | `Body@1` (section 3.4) | hematite part subject / `feldspar.cad` | v | `[]` | STEP blob hash, request, producer `engine_hash` |
| `mass_props` | `MassProps@1 {mass, centroid, inertia (3x3 about the origin of the part's root frame, in its axes; elements `inertia_xx` .. `inertia_zz`), material_row: (package@hash, row), c: Band<J/K>, valid: { temp: <band> }, enclosure: bool}`; `c` = mass times the hull of the row's `specific_heat` rows over `valid.temp` = `boundary.temp_op` (section 4.8); exported for every part with a material, an exact-fragment part included (section 7.10) | hematite / `feldspar.mech` (inline for an exact-fragment part) | v | `[<body>]`; `[]` for an exact-fragment part | material row reference |
| `fea_result` | `FeaResult@1 {request: {body, case, mesh, material_row, bcs, converge_within}, summary: {reactions, max_vm, displacements, modal_f[]}, convergence: {meshes[], delta: {<summary quantity>: <relative change>}}, blob_ref, repro_tol}` | hematite / `feldspar.fea` or a solver pack | v | `[<body>]` | load case, material row |
| `tol_result` (v0.5) | `TolResult@1 {stack, n, seed, quantiles, blob_ref}` | hematite / `feldspar.tol` | v | `[<board_mech>]` when a board field is a contributor, else `[]` | stack definition |
| `allocation` (v0.5) | `Allocation@1 {stack, keep[], minimize, proposals[], binding}` | hematite / `feldspar.alloc` | v (grade `allocated`) | `[]` | -- |
| `dynamics` | `Dynamics@1` with hematite author fields `{side: plant, interface_O[], inertia, friction, stiffness, damping, modes[], valid, unmodelled[], body_hash}` | hematite | v | `[<mass_props carry>]` when a parameter reads one, else `[]` | authored bands |
| `joint` | `Joint@1 {mate, h_contact \| impedance, mu, k_joint, valid: {pressure, temp}, unmodelled[], body_hash}` | hematite | v | `[]` | authored bands |
| `conductances` | `Conductances@1` (section 11.4) | hematite | v | `[cuprite:<board>@<rev>.board_mech]` when a `conduct(pcb, ..)` reads `k_z`, else `[]` | datum relations, material rows, contact records |
| `mech_intent` | `MechIntent@1` (section 11.7) | hematite | v | `[]` | authored, every band with `source` |
| `part_temp` rows | `Obligation@1` (section 11.5) | hematite | i | none | -- |
| `board_mech`, `cable_mech`, `system_mech` | section 11.8 | cuprite | v | `[]` (v0, the `mech { }` block; layout-derived `[pcb_extract]` v0.5) | -- |
| `inspection_plan` (v0.5) | `InspectionPlan@1 {claims: [{claim, quantities[], datums[], instruments[]}]}` | hematite | v | `[]` | -- |
| `capability_proposal` (v0.5) | `CapabilityProposal@1` | `lithos identify --capability` | v | `[<TestResult@2>..]` | -- |

Material, table, fastener and capability rows are not carries: a carry that read one names it as `(package@hash, row_id)` inside its `canonical_body`, so a package bump changes every dependent hash.

### 11.4 `Conductances@1` (owner and producer hematite; CANON K44, K62)
`{paths: {<name>: {g: Band<W/K>, bound: .lower | .upper, nodes: [<part>..], from: <datum>, to: <datum>, valid: { temp: <band> }, hypotheses: [..], origin: .computed | .authored, contact_origins: [..]}}}`. `valid.temp` is the temperature set the path's rows were read over (section 4.8); fluorite applies its box rule to it (fluorite 3.3). `g` is the path conductance band (its grade travels as the carry's `leaf_grades` entry `paths.<name>.g`, section 5.7, lithos 4.8; the entry has no `grade` field); `nodes` the node parts in path order (fluorite expands a path to these nodes); `from`/`to` the end datums; `hypotheses` the validity conditions the band rests on; `origin` `.computed` when `g` is derived from material rows, contact records and `board_mech`, `.authored` when the path is one sourced conductance literal; `contact_origins` the `origin` of every contact row read; `bound` per the one-column rule (section 5.7). A fluorite `cool`/`hold` supply reads `.lo` only from `bound: .lower`. Exported by `carry conductances: Conductances role value { <path>: <path>.conductance(), .. }`; the carry id is `hematite:<assembly>.conductances`.

### 11.5 `part_temp` obligation rows (H-D8, H-D57; CANON K45)
- Row: `part_temp <part>: <lo>..=<hi> proved_by fluorite:<system> [at <grade>] source "..";` at assembly scope (the `at` clause is the least grade the proof must reach, lithos 4.6; absent, `proved`; outside `expr_hash` like `proved_by`), one `Obligation@1` per part named; id `hematite:<assembly>.part_temp.<part>`; text `temp(<part>) within <lo>..=<hi>` with the literals inlined; `bounds: {limit: <lo>..=<hi>}` (two-sided); `named_carries: []`; `proved_by` and `source` outside `expr_hash`.
- Prover: fluorite, by a `hold` row covering the part (fluorite 3.1) whose node set includes every node standing for the part. The row's minimum grade is its `at` clause (`part_temp lug: -40degC..=85degC proved_by fluorite:<system> at assumed source ".."`), `proved` when absent (lithos 4.6). Proof `fluorite:<system>.proof.thermal_intent.part_temp.<part>` with `proves` = the row's `expr_hash`; `outcome: proved` when every node standing for the part (an interior node of a `Conductances@1` path the thermal net uses that lists the part, and a path end node whose `from` / `to` datum lies on the part; CANON K45) has its enclosure inside `limit` in every state of fluorite's `boundary.states` and every `life` corner and `temp_amb` corner; `refuted(<state>, <box>)` when the upper enclosure at a witness corner exceeds `limit.hi` (fluorite 3.1; v0 refutes no lower limit, fluorite 3.5); otherwise `unproved: no_node | conductance_upper(<edge>) | net_not_chain(<state>) | bound(<row>)`.
- Codes: `H52401 part_temp_refuted` (owner hematite, emitter fluorite as prover); `H52402 part_temp_unproved` (owner hematite, emitter kernel ledger join, for a row with no proof whose outcome is `proved` or `refuted(..)`; an `unproved:<what>` proof does not cover the row and the message prints `<what>`). A stale proof is `R26310 proof_stale` only.
- An assembly with no fluorite system writes an authored `boundary.temp_op` with `source` and no `part_temp` row. A conduction-only fluorite `thermal` net with a declared film coefficient to `boundary.temp_amb` (fluorite's v0 air-cooled form) is a legal prover; the choice is the author's.
- `part_temp` is one of the nine `Obligation@1` keywords (seven cuprite, hematite `part_temp`, fluorite `speed_sync`); hematite reserves `part_temp` in assembly scope.

### 11.6 `Dynamics@1` and `Joint@1` (H-D7)

Base schema (decision N14-M229). The `Dynamics@1` base is CANON K44: ports, a causality per port, `inertia` of the subject's own parts, and the composer clause `coupling`; the fields of this section are extensions of it. `<mass_props>.inertia_about(<axis datum>)` applies the parallel-axis rule; a bare `inertia_zz` read whose axis datum is off the root-frame `z` axis is `R25901 outside_validity_domain`.
`dynamics rotor side plant { interface O = [theta, omega, torque]; inertia: ..; friction: ..; stiffness: ..; damping: ..; unmodelled <eps> { .. } valid { .. }; }` publishes `hematite:<assembly>.rotor.dynamics#fit=0`. A parameter is a band with `source` or a field `<carry>.<field>` of a `MassProps@1` carry the assembly binds (then `computed_from` names that carry; an inertia element is about the part's root-frame origin (11.3), so a parameter that reads one needs the part's root-frame axis that the element names (`z` for `inertia_zz`) to lie on the rotation axis, and to be a diagonal element: author obligations no v0 check reads). `friction` is `viscous(b: <band>) source ".."` and/or `coulomb(tc: <band>) source ".."`, joined by `+`. Every `#fit` read site pins its generation. hematite restates no electrical number; cuprite composes (`compose rotor = hematite:arm.rotor.dynamics#fit=2`). A `joint` subject exists for every mate that lists `heat` or carries a `mu` term; it is published only when a `Fit@1` lands on it.

### 11.7 `MechIntent@1` (H-D51; owner hematite, role v in v0)
`{outline: box in frame, keepouts[], keepins[], height_zones[{region in frame, max, from: .mount_face | .far_face}], holes[{datum, d, position}], connector_faces[], cutouts[], cable_exits[], pd, ip, altitude, mounts: {<datum>: {conductive source, board_loads source, spacing_to_chassis: {mount_face | far_face: Band<mm>}}}, source}`. Every box names a frame. It is a value carry in v0; from v0.5 cuprite reads it (barrier creepage at `pd` against `spacing_to_chassis`, outline against `keepin`, heights against `height_zones`), when it becomes `Obligation@1` rows `proved_by cuprite:<board>`. `ip` is the author's statement, never a checked claim in v0.

### 11.8 Carries hematite reads from cuprite (CANON K44; cuprite CU-M1)
- `BoardMech@1` (owner cuprite): `{outline: polygon in frame.board, thickness: Band<mm> [~ dist], alpha_z, alpha_xy, bow_twist, mount_face, far_face, mounting_holes: {<name>: {pos, d: Band<mm>, plated: bool}}, connectors: {<instance path>: {pose, access_box, facet@hash}}, thermal_pads: {<instance path>: {area, outline?, side: .mount_face | .far_face, k_z: Band<W/(m*K)>, pose}}, keepouts[], height_max: {mount_face, far_face}, heights: {<instance path>}, mass, mass_points: {<instance path>: {mass, pose}}}`. Every band has `source`; a `pos` or `pose` MAY carry `+/- t` with `source` (drill registration, placement); each is then a source in every stack that reads the datum, and an untoleranced one is exact to hematite (note `board_pose_exact`, section 4.4). `bow_twist` is read by section 4.4. hematite never restates a board tolerance. Authored in the board's `mech { }` block (posture `authored`, `computed_from: []`); layout-derived from `pcb_extract` in v0.5.
- Datums a `BoardMech@1` publishes to hematite (H-D40, H-D71): `<alias>.mount_face` (the face components are mounted on, the cuprite primary side) and `<alias>.far_face` (`= mount_face + thickness` along the board normal) as `Plane` datums; `<alias>.<hole>` for each mounting hole as an `Axis` datum with `d`; `<alias>.connector(<instance path>)` as the connector's pose datum with its `access_box`; `<alias>.<instance path>.thermal_pad` (a `Plane` datum in the plane of the face named by `side`, with face area `area` at `pose`) and `<alias>.<instance path>.thermal_pad.opposite` (the same footprint on the other face). Either board face MAY stand on a mechanical support.
- A board with no `mech` block exports no `board_mech`; a hematite `use` of it is `R26003 subject_unresolved`.
- `CableMech@1 {od, min_bend_r, mass_per_m, length, ends: [{overmold_box}]}`; `SystemMech@1 {mates: {<m>: {a, b, facet_a@hash, facet_b@hash}}}`.
- A board-mounted heatsink is a hematite part; `mass_points` never lists it (H-D46).

### 11.9 Lock, ledger and seal (H-D45)
- Bodies: section 3.5 (lock); seal and release: lithos 10.1.
- Rows: material, fit-table, fastener and capability rows live in magnetite packages pinned by hash in the lock (`use std.materials@<hash> as mat;`). One record per part across products (`H51601 material_row_split`, kernel ledger join) is v0.5: no fluorite v0 carry records a material row. Rows are never hand-edited in place: a new row is a new package version (`lithos update`); a `.shop_measured` row names its inspection report in `source`.
- Expiry and validity: `R25902 capability_expired` for a row read after `expires:`; `R25903 row_without_source`; `R25901 outside_validity_domain` for a read outside `valid`; `R25904 waiver_expired` for an expired waiver.
- `board_mech` is read at the revision in the `use cuprite:<board>@<rev>.board_mech` line.

### 11.10 `std.mech` (H-D47; CANON K48)
hematite's library `std.mech` defines `moment(arm, force) == arm * force / 1rad` and the mechanics closed forms of section 7; the kinds `torque<N*m>`, `stress<MPa>`, `strain`, `stiffness<N/mm>`, `compliance<mm/N>`, `thermal_resistance<K/W>`, `thermal_conductance<W/K>` live in the regolith unit table. quartzite imports `std.mech.moment`.

---

## 12. Material and standards data (H-D11, H-D56)

### 12.1 `Material@1` (regolith-owned schema; CANON K39)
Header `{grade, condition, product_form, thickness: a..=b | orientation, valid: {temp: a..=b}, origin, source, expires}`. Properties, each a list of rows `{temp: a..=b, band, basis, source}`: `yield_strength`, `ultimate_strength`, `bearing_yield`, `bearing_ultimate`, `shear_yield`, `shear_ultimate`, `modulus`, `poisson`, `density`, `cte`, `conductivity`, `specific_heat`, `fatigue_curve` (Basquin bands, section 7.5), `hardness` (informational). Strength fields are `hard_limit`. `basis` is `.a_basis | .b_basis | .s_basis | .min_spec`; a strength with no basis or a `typ` is `H50301 allowable_without_basis`. A `derived("0.577 * yield_strength, von Mises")` source is legal only on `shear_yield` and prints as derived. A `material` declaration MAY override a row field in the file; every override carries `basis` and `source`. The kind word (`Alloy`, `Polymer`, `Elastomer`) states what the record is; a `Polymer` or `Elastomer` record is read by `stack`, `fit`, `mass` and heat paths only, and a `static`, `buckling` or `fatigue` check on such a part is `unproved: no_polymer_method` in v0 (creep, moisture growth and mould shrink have no field; section 16.2).

### 12.2 Where rows live
- `std.materials` ships the schema and example rows at `origin: .assumed` with `expires:` (each row read is one counted waiver, however many parts of one assembly read it, lithos 4.6); no compiler and no std package ships a licensed allowable.
- `shop.<name>.materials` holds a shop's rows transcribed from its licensed sources (MMPDS, EN 1999, vendor certificates) with `origin: .handbook | .vendor` and `source` naming the clause.
- Tables packages: `std.tol.iso` (`fit_class` rows modelled after ISO 286 (IT grades and fundamental deviations per size range) and `general_class` rows modelled after ISO 2768-1 (linear sizes only; no general geometrical tolerance is implied)), `std.fasteners` (ISO 4762 and ISO 7089 dimension rows, ISO 965 major-diameter bands, `tip`, `property_class` with basis `.min_spec`), `std.bearings` (v0.5). Each row carries `origin: .handbook` and its `source`; `expires:` is not required for `.handbook`. A tables package is read as verified only when the workspace lock records the line `verified_against <package> <version> sha256:<hash> "<licensed edition, who, date>"` (lithos 10.1, Lock) for its hash; otherwise each tables package read is one counted waiver, printed `tables unverified`, and rows over it carry the leaf `waiver`. The worked examples assume a verified lock entry for `std.tol.iso` and `std.fasteners`, written by `lithos update <package> --verified-against "<licensed edition, who, date>"` (lithos 10.1).
- User-supplied, never shipped: MMPDS allowables, ASME Y14.5 and ISO GPS text, VDI 2230 (v0.5), FKM factors, shop capability rows.
- Examples in this specification use `shop.example.*` rows at `origin: .assumed` and declare `policy { waivers: n }` with one waiver per `.assumed` row read.

(Continued in `HEMATITE_SPEC_part2.md`: 13 grammar and keywords, 14 diagnostics, 15 worked examples; and `HEMATITE_SPEC_part3.md`: 16 cut, 17 parity plan, 18 implementation notes, 19 decision register, appendices A-C.)
