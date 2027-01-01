# hematite -- language specification (v22, normative), part 3

Status: current

Continues `HEMATITE_SPEC_part2.md`. This part: 16 cut, 17 parity plan, 18 implementation notes, 19 decision register; appendix A rejected alternatives, appendix B known limits and audit hooks, appendix C reviewer questions.

---

## 16. Cut

### 16.1 v0 / v0.5 / later (H-D61)
| v0 | v0.5 | later |
|---|---|---|
| materials (`Material@1` rows with basis and temperature rows; `std.materials` schema and `.assumed` examples; shop packages); tables packages `std.tol.iso`, `std.fasteners` | `std.bearings` facets, `Rolling` mates, `bearing_life` with facet-read fit classes (`H52008 fit_class_from_facet`) | welds, adhesives, composites, sheet forming as mate kinds and processes |
| datum skeletons, assembly datums, frames (including floating frames), DRFs, edge claims, exact primitives `block`, `plate`, `cylinder` (and its through cut), `tube`, `lug` and CSG over them; datum and mate patterns (`for` over an index, 3.9; decision N14-H76, reverses CUT-HE-1 for patterns); a `feldspar.cad.step` body line parses and is unread (1.3); file-scope `part` and `material` definitions with instances; `item:`; the characteristic list and `drawing: .. cites ..` | sheet bend relations (`Bend` edges, `H52104 bend_below_min`) and the `flat` view; `heat`, `explode`, `inspect` views; instruments and the inspection plan (`H52301 uninspectable`, `H52302 instrument_uncalibrated`); `twin` measured geometry; assembly variants, part packages across files; STEP export of exact-fragment bodies (`hem export step`, a first-party writer) | `Body@1` via `feldspar.cad.step`, binding by coincidence, `bounding` solids and AP242 PMI read-only compare (`hem check --compare step_pmi:<path>`): all wait for an MIT-compatible STEP reader (1.3, N14-H73); feature-tree authoring; skeleton export to CAD |
| sources: explicit, ISO 286 classes, `.tol`, position with `rfs\|mmc\|lmc`, flatness, perpendicularity, sketch intervals; nine further zone keys transcribed and not modelled (`unproved: zone_unsupported(<key>)`, 4.6); `.wc`, `.stat(k sigma)`, `.sens`; CTE-sensitive stacks; life and drift; linearised 3D stacks | `+/- auto` allocation (`Allocation@1`, `H51201 allocation_stale`), Monte Carlo (`TolResult@1`), value allocation `feldspar.alloc.choose`; mean shift `at rss(k sigma, shift: ..)`; an in-plane pattern solver for fastened parts; two-sided lever-aware form zones | semantics for straightness, circularity, cylindricity, parallelism and angularity zones, profile and runout (their keys parse in v0, 4.6); composite and pattern position, projected tolerance zones, datum targets, datum material-boundary modifiers; `Cylinder` and `Extrude` keep volumes |
| mates `Fixed`, `Fastened`, `Pinned`, `Sliding`, `Pressed`, `Connector`; `paths`; stacks as queries; load paths; heat paths (one column with `conduct` nodes and end datums, written `a -> b -> c`); named contact records and the `.face` interface; stale set | bolted-joint preload and clamp load (modelled after VDI 2230), `Gasket` and clip mate kinds, closed-form spreading term for a `conduct` wider than its feed (restores `bound: .lower`), two-sided form zones; material condition against process heat input (`H50501 condition_vs_heat_input`) | kinematic sweeps, collision, mechanisms beyond `dynamics` |
| checks `fit`, `stack`, `clearance`, `floating_fastener`, `fixed_fastener`, `engagement`, `fastener` (strength, 7.9a; N14-H75), `static`, `buckling`, `fatigue`, `bearing_life` (authored inputs), `mass`, `cutout`, `route`, `access`, `disjoint`, `edge` | `inspectable`; inline `deflection` as closed forms over bands on exact primitives (decision N14-H77; not specified in this revision); a sourced power-law fastener interaction; keepout and keepin proofs beyond the exact fragment; `ip` check with gasket compression; part-to-part `disjoint`; rigid bolt-group load sharing; polymer methods (creep, moisture growth, mould shrink) | nonlinear FEA; guaranteed FEA error bounds; a fatigue spectrum read from a carry (rainflow counting); a test report or FEA result closing a strength row (ruled out: an FEA result does not close at `estimated`, 8.4, lithos N14-L94, N14-L98); `bom` view (v1) |
| producers: none needed; `MassProps@1` inline from the exact fragment (7.10), `Dynamics@1` by `feldspar.mech.eom` over it | `FeaResult@1` by first-party `feldspar.fea_lite` (graded; reaction balance, convergence rows; N14-H74), the `Mechanical` network kind (H-D60), `TolResult@1`, `Allocation@1`, `CapabilityProposal@1` | `Body@1` and `MassProps@1` of a STEP body (1.3); CAM; PMI export and drawings (v1; the PMI compare is v0.5, section 16.3) |
| carries in: `board_mech` (product-published), `cable_mech`, `system_mech`, `surge_cases`, `pressure_envelope`, `thermal_result`; out: `conductances`, `mass_props`, `part_temp` rows, `mech_intent` (value), `dynamics` | layout-derived `board_mech`; cuprite reads `mech_intent` (`Obligation@1` rows); `joint#fit` identify runs | air-side thermal (fluorite) |
| ladder: `proof`, `bench(<scope>)`, `identify` on `dynamics` and `joint`; `unmodelled` sets and `within(..)`; `hil_debt` | `sim(host(feldspar.fea_lite))`; `twin` on `measured(<instrument set>)` | -- |
| views `section`, `limits`, `characteristics`, `diff` | `heat`, `explode`, `flat`, `inspect` | `bom` (v1) |

### 16.2 Not checked in v0
Each row names a failure the language does not evaluate in v0, so its absence is never read as a pass; the right column is what the author supplies instead (a producer carry or a test report, kept as review evidence or outside the workspace: it closes no row and releases nothing, 2.4; in v0 no producer writes `fea_result` (8.4), so where a row names it the v0 supply is a report kept outside the workspace; an authored input the column names, such as a sourced `pressure` or a `constant(..)` block, is an ordinary input of its row).
| Not checked | Supply instead |
|---|---|
| bolted-joint preload, torque-to-clamp-load, embedding and relaxation, vibration loosening; the `pressure` on a heat mate is the author's sourced input | a joint calculation as the `pressure` source; a test report |
| spring-clip and clamp mounting | a `Fixed` mate with a sourced `pressure` |
| stiffness and deflection under load, modal frequencies | `fea_result` (linear static or modal); inline deflection closed forms are v0.5 (16.1) |
| random vibration, shock, acoustic | `fea_result` or a test report |
| solder-joint and lead fatigue | a test report |
| damage summed over several load levels on one part (each `fatigue` row holds one `constant(..)` block and is judged alone against its `damage_limit`, 7.5) | one `constant(..)` block that bounds the whole duty, reduced by hand and named in the load case's `source`; a Miner sum by hand over the rows' `damage`, kept outside the workspace |
| the material left under a blind tapped hole (no rule reads `drill_depth.hi`; `H52102 below_min_wall` reads plate and tube walls and opposed planes only) | an interval `drill_depth` on the drawing and a `stack` from the tapped face to the opposite face, compared by the author |
| welds, adhesives, composites, sheet forming | -- (later; sheet bends v0.5) |
| ingress against `mech_intent.ip`, gasket compression, EMC gaskets | a test report |
| in-plane spreading through board copper; air-side heat transfer | no product models it in v0 |
| filler conductance as a function of compression over the gap range (the authored `pressure` is not related to the gap stack) | a conductance sourced at the worst-case compression of the gap range |
| a `conduct` entry's `len` and `area` against the body | the author's declaration (an upper bound of length, a lower bound of area) |
| thermal gradients inside one part (one `part_temp` band per part) | a finer skeleton with more parts, or `fea_result` (thermal stress) |
| clearance over a motion range | -- (later: kinematic sweeps) |
| strength of a part whose body is a producer (STEP) body (`unproved: no_section`) | the part's body, or the loaded feature as a part of its own, drawn in exact primitives (14.4); otherwise the row does not release (an `fea_result` or a test report attached as `evidence` is review evidence only: 2.4, lithos 2.4.3, 11.7) |
| interference between two parts (no part-to-part `disjoint` in v0) | a `keepout` authored around one part and `disjoint` on the other, or the CAD's interference report as a test report |
| lug bending: a load component along the lug's face normal, or a moment at the lug (`H51701 out_of_plane_unmodelled`; `transverse` is in-plane and does not cover it, 7.4) | carry that component on another part; `fea_result` as review evidence |
| that a lug's `transverse_efficiency` matches its proportions, and that the yield or the ultimate coefficient curve was read for the check's form (7.4) | the coefficient's `source`, naming the chart and the `e/D`, `w/D` it was read at |
| bending of a bracket at a corner, thread strip, prying and joint slip at a fastener (`fastener`, 7.9a, checks bolt tension and shear under a sourced `preload` only) on a body of several primitives (15.0b proves bearing at one hole only; the row prints its `method:`) | `fea_result` or a hand calculation as review evidence |
| load sharing in a fastener pattern (bolt-group shear and moment) | one mate keeps `load` (the author's stated single-fastener assumption), or `fea_result` |
| whether a fastened pattern assembles at its limits, unless a `fixed_fastener` or `floating_fastener` check is written for it (the float and rotation terms of a stack bound only the configurations that assemble; sections 3.2, 4.4, 7.9) | the pattern check on a mate of the pattern (15.5, Edits) |
| interference-fit hub and shaft stress, press force, holding capacity (the fit kind row checks the sign of `c` only) | a closed-form memo as a test report, or `fea_result` |
| surfaces controlled by profile; runout of rotating features; straightness, circularity, cylindricity, parallelism and angularity zones (written on a datum they are kept in the characteristic list and make every row that reads the datum's location, orientation or form `unproved: zone_unsupported(<key>)`, 4.6; never read as a pass); datum targets | plane and axis datums with `+/-` (prismatic approximations only); a test report |
| position and form capability of an operation whose row states no `position_min` or `form_min` | the shop's process sheet as a test report |
| the drawing itself (v0 checks that the part cites the current characteristic hash and that the cited document's text holds the token `<rev>:<hash>`, not that the drawing prints the same numbers) | the purchase order names the characteristic list as governing; AP242 PMI compare in v0.5 |
| one part used in assemblies of two files, variants | restated by hand per file; nothing checks that the copies agree (v0.5: part packages, variants; repeated features are `for` patterns, 3.9) |
| part-to-part CTE scatter between two parts of one material | two `material` declarations from the row, one per part (two sources, section 4.1) |
| mean shift of a process in a statistical row | none in v0; the `.wc` row is the proof (`shift:` is v0.5) |
| polymer and elastomer strength, creep, moisture growth, mould shrink, weld lines | nothing releases a strength row on such a part in v0 (`unproved: no_polymer_method`); a test report is kept as review evidence or outside the workspace |
| board bow and twist under the clamp (`assume(board_flat, ..)`) | a flatness measurement of the mounted board at first article |

### 16.3 What goes in and what comes out (interop by tier; decisions N14-H2, lithos N14-L13)
| Direction | v0 | v0.5 | v1 |
|---|---|---|---|
| geometry in | exact primitives authored in the `.hem` file. STEP (AP203, AP214, AP242 through `feldspar.cad.step`, binding by coincidence, 3.4) is `later`: it waits for an MIT-compatible reader (1.3) | measured geometry (`twin`) | -- |
| tolerances in | none: tolerances are authored in the `.hem` file | -- (the AP242 PMI compare, `hem check --compare step_pmi:<path>`, waits for the same reader) | -- |
| contract out | the characteristic list per part, text and JSON, hashed (10.4); the release check that the part's `drawing:` cites the current hash and that the document's text holds it | the inspection plan (`InspectionPlan@1`) | drawings; PMI written into AP242 |
| geometry out | none: no STEP is written, so a primitive-authored part reaches a shop through the CAD model the author keeps beside it | STEP of exact-fragment bodies (`hem export step`) | skeleton export to CAD |
| analysis out | `Conductances@1`, `MassProps@1`, `mech_intent`, `dynamics`, the ledger rows (plain carries, readable without lithos) | `TolResult@1`, `Allocation@1` | PLM export of the ledger; `bom` view |
| inspection in | none | CMM results through `Instrument` parts | -- |

Never, in any tier: a hematite verb that rewrites a CAD or drawing file. Leaving hematite costs nothing the CAD does not already hold: the geometry and the drawing were never in it; what is lost is the checks.

---

## 17. Parity testing plan
| hematite result | reference | method | acceptance |
|---|---|---|---|
| ISO 286 class limits through `std.tol.iso` | independent open implementations of the ISO 286 formulas (IT grade `i` formula, fundamental deviations) and a licensed table owned by the tester | 200 (class, size) pairs | equal to the table at the table's rounding; a mismatch is a package bug |
| ISO 2768 general tolerances | licensed table | every class and size range | equal |
| 1D stack `.wc`, `.stat(3sigma)`, `yield` | hand calculation; CETOL or 3DCS on the same contributors (tester-owned licence); a 1e6-sample Monte Carlo | the 15.1 and 15.5 stacks plus 30 synthetic chains | `.wc` equal; `.stat` within 1e-4 mm; `yield` within the Monte Carlo 95% band |
| position, floating and fixed fastener | Y14.5 worked examples (tester's licensed copy) | 20 cases | equal at the standard's rounding |
| fastened pattern float and rotation (4.4) | a Monte Carlo of hole floats and zone positions | the 15.5 pattern, 1e6 samples | no sample outside the printed band |
| fit at temperature | hand calculation with shared `dT` | 15.1 pin and 10 synthetic | equal |
| lug `static` modes | published lug methods and worked examples (Bruhn section D1; NASA lug analysis memoranda), tester-owned copies | 12 cases across e/D and w/D | margins within the method's rounding; a divergence is logged with the method word and coefficient source |
| `buckling`, thin-wall pressure, sections | textbook closed forms | 20 cases | equal |
| `fatigue` damage | hand calculation over `constant(..)` spectra | 10 cases | damage within 1e-6 |
| `bearing_life` | the bearing vendor's calculator at the same inputs | 10 cases | within 1% |
| `mass` of the exact fragment | OCCT and FreeCAD mass properties on the same solids (test-only oracles, never linked or shipped, 1.3) | 15.5 base, 20 primitives | within the producer's stated tolerance (the exact value is the reference) |
| `Body@1` binding | synthetic STEP set exported from FreeCAD, SolidWorks and build123d; edits that move and do not move a datum | 30 parts x 3 exporters x 4 edits | bound sets identical across exporters; every moved datum `H50801 datum_unbound`; no false bind |
| heat-path conductance | hand calculation; a fluorite thermal net reading the export | 15.1, 15.5 | equal |
| `FeaResult@1` acceptance (v0.5) | CalculiX and Code_Aster runs on the 15.2 lug (test-only oracles, 8.4) | reaction balance and convergence rows | `H51001 fea_unbalanced` fires on a deliberately wrong BC; `H51002 fea_convergence_missing` on a single mesh |
| `fastener` strength (7.9a) | hand calculation | 10 cases across tension, shear and both | equal; the linear interaction is never above a sourced power form |
| `for` patterns (3.9) | the same file written out by hand | 15.5 bosses and fasteners | identical rows, ids and characteristic hash |
| hil_debt | hand calculation (15.2) | 3 claims | equal at 2 digits |

---

## 18. Implementation notes

Crates (Rust, MIT, family convention `<product>-<module>`):
| order | crate | contents | depends on | risk |
|---|---|---|---|---|
| 1 | `hematite-syntax` | lexer and parser for section 13; item heads registered with the kernel (`R10204 keyword_foreign`); `R10201 syntax_unexpected` | `regolith-syntax` | low; a class literal (`H7`) is lexed as a class only after `+/-` |
| 2 | `hematite-skeleton` | datum DAG in topological order, relations in exact arithmetic, frames and poses (including floating frames placed by mates), DRFs, placement by mates; `H518xx`, `H515xx` | `regolith-num`, `regolith-structured` | medium: `dist` sign and axis inheritance need the conformance set early |
| 3 | `hematite-tol` | sources (bands from `+/-`, classes via tables packages, discs, flatness, perpendicularity, drift, float), `.wc`, `.stat`, `.sens` through the affine engine, CTE terms with shared sources, linearised 3D (interval Jacobian) | `regolith-uncertain` (the affine engine; lithos 4.10), `regolith-sym`, `magnetite` | medium: disc and MMC bonus arithmetic; parity against CETOL |
| 4 | `hematite-mates` | mate graph, projections, stack, load and heat path queries, placement paths, closures, the stale set; `H520xx` | 2, 3 | low |
| 5 | `hematite-checks` | the catalogue (section 7) as `CheckKind` rows; allowables by mode and form; margins; terms and `within(..)`; hil_debt via the kernel | 3, 4, `regolith-obligation` | medium: lug and fastener forms need the parity set before the API freezes |
| 6 | `hematite-process` | capability rows, `any_of` intersection, `made_by`, as-made bands; `H521xx` | `magnetite` | low |
| 7 | `hematite-carries` | `Body@1` acceptance and binding (probe-point tests, geometric candidates), brackets, `MassProps@1`, `FeaResult@1` acceptance, `Conductances@1`, `MechIntent@1`, `part_temp` rows, `Dynamics@1` and `Joint@1` publish, `BoardMech@1`, `CableMech@1`, `SystemMech@1` read, hashing, `computed_from` | `regolith-carry`, `regolith-obligation` | medium: schema freezing with cuprite and fluorite must be joint |
| 8 | `hematite-views` | `section`, `limits`, `characteristics` (the list, its hash, the content-store copy, the document text test, `H52501 characteristics_uncited`, `H52502 characteristics_stale`), `diff` text projections with hashes | 2, 4 | low |
| 9 | `feldspar-cad` (NOT BUILT: decision N14-H73 removes OCCT from the product; the row is kept as the scope of a later MIT-compatible reader, 1.3) | STEP read, face table with probe points, seam-split patches grouped under one surface id, bbox, volume, centroid, `engine_hash` | OCCT | high: OCCT build and version pinning; periodic-surface classification |
| 10 | `feldspar-mech` (producer) | `eom` over inline `MassProps@1` of exact-fragment parts; mass properties over a `Body@1` wait for row 9 | no geometry kernel | low |
| 11 | `feldspar-fea-oracle` (test-only, separate workspace, never a product engine id; decision N14-H74) | request writer and result reader for CalculiX and Code_Aster as parity oracles for `feldspar.fea_lite` (v0.5, first-party, its own row when specified) | solver binaries, test hosts only | medium: licence hygiene, reaction extraction per solver |
| 12 | `feldspar-tol`, `feldspar-alloc` (v0.5) | Monte Carlo with the regolith counter-based RNG; allocation by cost rows | 3 | low |
| 13 | packages `std.tol.iso`, `std.fasteners`, `std.materials`, `shop.example.*` | transcribed rows with `source` and the "verify against your licensed copy" note | `magnetite` | medium: transcription errors are package bugs caught by parity |
| 14 | conformance `conformance/hematite/*` | `CARDS.md` cases and the section 15 report rows | `lithos check` | -- |

Build order: 1-6 give a working compiler on exact primitives (examples (b), (c) and the base of (e)) with no producer; 7 follows (inline `MassProps@1`, `Conductances@1`, the cross-product carries). STEP bodies (examples (a), (d), the lid of (e), (f)) wait for a reader (row 9); 11 is test tooling for v0.5.

Implementation rules:
- Exact arithmetic with pi: keep pi symbolic in volumes and areas until a comparison, then enclose outward (regolith numeric profile).
- Interval Jacobian: implement the 1D case and the axis-aligned linearised case first; refuse the rest to `unproved: nonlinear`.
- STEP variety: AP203 and AP242 unit headers differ; the parity set covers three exporters.
- `Body@1` hashing: canonical JSON of decimals at the producer's stated precision; two runs of one reader version MUST be byte-equal (applies when a reader exists, 1.3).
- Placement: evaluate placing mates breadth-first from parts placed by their own relations; record the placing mate of each part (the placement path used by `cutout` and `access`).

---

## 19. Decision register

| id | decision | rationale |
|---|---|---|
| H-D1 | hematite authors identity, tolerance, loads, mates and checks; it consumes geometry | CAD strengths are not decidable with a unique traceable result; CAD weaknesses are what hematite proves |
| H-D2 | `Body@1` producer with a face table and probe points; the compiler binds | the B-rep kernel stays outside the compiler; binding is deterministic and auditable |
| H-D3 | datums are identity; no face index, no fuzzy rebind | toponaming evidence [A] FreeCAD/FreeCAD#17041, #27266, #29154; CadQuery/cadquery#1532 |
| H-D4 | `.wc` proves, `.stat` grades; first-order centered RSS; `cpk` the only correction | one stated hypothesis set; RSS quality-level hypotheses stated by PTC EZ Tolerance documentation [B] |
| H-D5 | no mechanical default; errors name the words | a defaulted tolerance or factor is an unstated assumption |
| H-D6 | ladder `proof` / `sim(host(..))` / `twin` measured geometry / `bench(<scope>)` | the kernel level set; backends distinguish solvers |
| H-D7 | `#fit` subjects `dynamics` and `joint`; rows are never fit subjects | one record per part across products |
| H-D8 | `part_temp` is an `Obligation@1` keyword with `H52401 part_temp_refuted`/`H52402 part_temp_unproved` | the cuprite thermal-row machinery, no second mechanism |
| H-D9 | cuprite `mech { }` authors `board_mech` in v0; layout-derived in v0.5 | without it no example with a board proves its claims |
| H-D10 | keyword renames (`body`, `tolerancing`, `general_tolerance`, `paths`, `through`, `conduct` (was `bulk`), `margin`, `tap_chamfer`, `.filler`, `roughness`, `Connector`, `limits`, `mech_intent`, `Instrument`, `temp_op`, `temp_ref`, `valid { temp: }`, `perpendicular`, `coaxial`, basis words, strength field names) | newbie guessability and five cross-product collisions |
| H-D11 | no standard's table or strength number ships in a compiler | licence and paywall rule; transcribed-but-unverified numbers are a known failure |
| H-D12 | the exact fragment | closed forms exist only there |
| H-D13 | assembly-scope bodiless datums | rack planes and vehicle datums need a home |
| H-D14 | one root frame per part (`H51503 part_root_frames_mixed`) | STEP model space equals one frame |
| H-D15 | `engagement_min` per `Fastened` mate with a tapped end | no library minimum is defensible across materials |
| H-D16 | hematite `fit` keeps its spelling; prose "fit pin" / "hole-shaft fit" | the ISO term; the kernel keeps `#fit=` |
| H-D17 | routes are polylines with `waypoints` and `bend_r` | a checkable form |
| H-D18 | skeleton DAG, no solver | relations state positions, never find them |
| H-D19 | signed `dist` with axis inheritance | one sign rule |
| H-D20 | DRF from 1 to 3 datums; a self-referential DRF is `H51801 datum_cycle` | measuring a feature against itself is zero by construction |
| H-D21 | placement by first mate; closures read by stacks; `paths` never places | placement and projection are separate concerns |
| H-D22 | binding test (`2 * shape_tol`, probe points, side match) | decidable without OCCT |
| H-D23 | an under-located datum with one candidate is located by it | the body is evidence for a free direction |
| H-D24 | STEP units and the `placed:` pose | one exact placement |
| H-D25 | exact primitives publish fixed datum names | lug modes need `tip` and sides |
| H-D26 | as-made via `made_by` and `hole_comp` | the as-made part is not the nominal body |
| H-D27 | GD&T subset v0 | what 1D stacks can consume soundly |
| H-D28 | perpendicularity as symmetric `+/- z` | orientation error has no side; conservative |
| H-D29 | `tolerancing:` required; envelope vs independency changes only form bounding (`H50202 form_unbounded_independency`) | the one semantic difference v0 can act on |
| H-D30 | `general_tolerance:` and a `tables` package (`H50402 tol_table_missing`) | no class resolves without a table |
| H-D31 | the statistical model fixed | one hypothesis set |
| H-D32 | `over` and `temp_ref` for fits and CTE stacks; per-part form | no reference-temperature default |
| H-D33 | allowables as temperature rows; hull; `H50302 allowable_temperature_unset` | envelopes only, no interpolation |
| H-D34 | `paths:` required, `[]` legal | placement-only mates exist |
| H-D35 | contact record fields; `H52005 contact_incomplete`; `H52015 contact_area_exceeds_face` | conductance needs every term sourced |
| H-D36 | engagement formula; optional `tip`/`countersink`; report wording | the printed number says what it is |
| H-D37 | `Connector` mates from `SystemMech@1` | one physical mate, declared once |
| H-D38 | stale set by recorded `inputs`; a stale producer carry is `R26005 carry_stale`, a product-published import is re-read by the same `check` | one mechanism for edits and carries |
| H-D39 | heat-path ends; `Conductances@1` fields; the one-column rule | fluorite needs nodes and the bound direction |
| H-D40 | the board as a node via `conduct(pcb, ..)` and `.opposite` | the via array is a series term |
| H-D41 | one path per series chain; no hematite network | fluorite owns networks |
| H-D42 | `cutout` offsets per axis; a diametral zone at half | a checkable per-axis claim |
| H-D43 | an instrument's calibration row may be `.assumed` (a waiver) | starting without a lab is possible and counted |
| H-D44 | `mass` of a producer body is `proved` only with a holding `bounding` solid | an exact enclosure is the only inline bound |
| H-D45 | lock, ledger and seal for bodies and rows; one-record rule at the join | kernel rules applied to geometry |
| H-D46 | a board-mounted heatsink is a hematite part | one owner per solid |
| H-D47 | `std.mech.moment` defined by hematite; quartzite imports | one definition |
| H-D48 | CTE-sensitive iff two or more material rows or a fit | touching another part adds no thermal term |
| H-D49 | a sourced factor is a check key (proof input); unknown scatter is a term | keys prove, terms retire |
| H-D50 | no cuprite -> hematite dissipation carry | a conductance needs no power |
| H-D51 | `mech_intent` a value carry in v0; obligation rows in v0.5 | an intent nobody can prove would refuse every release |
| H-D52 | `FeaResult@1` needs convergence rows and `converge_within` | acceptance needs a stated criterion |
| H-D53 | `twin` = measured geometry through the model (v0.5) | the kernel definition applied to mechanics |
| H-D54 | bench scopes per workspace | the kernel scope rule |
| H-D55 | hematite emits no `Proof@1` in v0 | no v0 row names `proved_by hematite` |
| H-D56 | examples use `.assumed` rows and state their waivers | honest examples |
| H-D57 | an assembly with no fluorite system writes no `part_temp`; a conduction-only fluorite net is a legal prover | a row needs a prover |
| H-D58 | family 524 opened for hematite cross-product obligation codes | no existing family covers them |
| H-D59 | seam-split periodic faces grouped by surface id in the producer | avoids a spurious `H51902 body_face_ambiguous` on every cylinder |
| H-D60 | the `Mechanical` network kind is v0.5 | no v0 check needs it |
| H-D61 | three tiers v0 / v0.5 / later, with no intermediate tier (Wh) | one cut vocabulary across the specification |
| H-D62 | datum relations may name any datum of the skeleton; topological evaluation; a cycle is `H51801 datum_cycle` (Wh) | declaration order is not identity; one error mode |
| H-D63 | a mate's engagement claim is the row `<assembly>.<mate>.engagement` (Wh) | every claim needs a stable id |
| H-D64 | a non-CTE-sensitive stack without `over` is evaluated over `temp_op` (single material) when `temp_op` and `temp_ref` exist (Wh) | uniform scaling is a real term; dropping it would be unsound |
| H-D65 | `conduct` `len` is an upper bound and `area` a lower bound for `bound: .lower`; unchecked in v0 (Wh) | states the hypothesis the export rests on |
| H-D66 | primitive catalogue; sizes toleranced (general tolerance when bare); a size spanning two datums takes their relation; bracket literals exact; primitives extend into the material side (Wh) | mass and containment must be bands over the real tolerances |
| H-D67 | load routing statically determinate; two routes `H52002 stack_path_ambiguous` (Wh) | v0 has no stiffness model to share a load |
| H-D68 | static closed forms and their keys (`transverse_efficiency`, `crippling_coefficient`) (Wh) | every mode needs a stated form and a sourced coefficient |
| H-D69 | float at a `Fastened` mate `+/- (d_hole.hi - d_major.lo) / 2` (Wh) | worst-case radial clearance of the coaxial hole |
| H-D70 | fatigue as Basquin bands with multiplicative modifiers and named mean-stress forms (Wh) | a closed form without interpolation |
| H-D71 | board datums published to hematite; `mount_face` is the component side; thermal pad datums lie in the `side` face plane (Wh) | the reader needs the datum names and their geometry |
| H-D72 | `H52015 contact_area_exceeds_face` compares `area.hi <= face_area.lo`; a pinned `joint` overrides the contact band (Wh) | worst case on both sides |
| H-D73 | `bounding` (was `bracket:`) is an outer exact enclosure checked against probe points; violation drops it with a note (Wh) | an enclosure claim must be checked, not trusted |
| H-D74 | `clearance` gap definition; `over` is a temperature set; no motion range in v0 (Wh) | the motion range is a later feature |
| H-D75 | `H50702 isothermal_over_heat_path` fires when the path crosses a mate some `heat_path` lists (Wh) | the author's own declaration of a gradient |
| H-D76 | `access`/`disjoint` against a producer body without a bracket is `unproved: no_bracket` (Wh) | no producer API for containment in v0 |
| H-D77 | `bearing_life` keys `c_dyn`, `kind`, `load_factors` authored in v0 (Wh) | `std.bearings` is v0.5 |
| H-D78 | a `load_case` boundary entry carries a trailing `source` (Wh) | every boundary entry has a source |
| H-D79 | `require` rows live only inside checks; a producer carry attaches with `evidence <carry>` (Wh) | one claim form |
| H-D80 | `H51601 material_row_split` is decided from the material rows fluorite carries record per node (Wh) | the join needs a recorded row on both sides |
| H-D81 | `H51904 kernel_tolerance_coarser_than_claim` when a claim compares a band narrower than `2 * shape_tol` over a face value (Wh) | the binding tolerance is the face's resolution |
| H-D82 | a strength written as one quantity with a basis is the allowable; a band is read at its lower limit (Wh) | basis values are lower bounds |
| H-D83 | grammar normalisation: fields optional in syntax where a semantic code names the fix; terminators; `chain`; `evidence`; cylinder forms (Wh) | every refusal names words, not a parse error |
| H-D84 | `Fastened` field `axis:` names the fastener axis; without it, several tapped candidates are `H52002 stack_path_ambiguous` (Wh) | the engagement query needs one path |
| H-D85 | binding candidates are geometric: coplanar or coaxial-same-radius patches form one candidate (Wh) | an infinite plane cannot separate coplanar patches |
| H-D86 | stacks cross a part along relation chains; floating frames placed by mates; `pos: 0mm` exact, other bare `pos` take the general tolerance (Wh) | face-located anchors and frame origins need one rule |
| H-D87 | `cutout` and `access` read the placement path (Wh) | redundant fastened mates would otherwise make every offset ambiguous |
| H-D88 | the characteristic list is the contract artefact: `view characteristics`, `drawing: .. cites ..`, `H52501 characteristics_uncited`, `H52502 characteristics_stale` at release (N14-H1) | a proved tolerance must be the tolerance the shop is held to |
| H-D89 | interop by tier: STEP geometry in (v0); STEP out of exact-fragment bodies and AP242 PMI compare (v0.5); drawing and PMI export (v1) (N14-H2) | read-only first; nothing rewrites a CAD file |
| H-D90 | `fatigue` requires `stress_concentration`; an unnotched section is written `1.0 source ".."` (N14-H3; amends H-D70) | no mechanical default (H-D5) |
| H-D91 | `static`, `buckling`, `fatigue` read exact primitives only; a producer body is `unproved: no_section`; rows print their method words; range guards on `.euler` and `thin_wall_pressure`; `bearing_diameter` (N14-H4) | the proof covers the stated modes on the stated section and nothing else |
| H-D92 | `Fastened` field `hole:` places the part in plane; float gains the pattern rotation term `2 * (f + p) * r / s`; `fixed_fastener` scales the tapped zone by `(1 + 2 * P / D)`; a flush `Fixed` mate carries `align:` (N14-H5; amends H-D69, H-D84; withdraws the appendix A rejection of a per-mate hole keyword) | nothing about an in-plane pose is inferred |
| H-D93 | board `pos`/`pose` tolerances are the board owner's; `bow_twist` is a source on every stack ending on a board datum, dropped only by `assume(board_flat, ..)` (N14-H6) | a foreign fact is read, never restated |
| H-D94 | `correlated { }` is statistical only; source identity is the declaring site through one instance (one `material` declaration is one CTE source); form zones scale with the lever outside their face; `.shop_measured` sigma is `IT(at) / (6 * cpk)`; uniform sigma `t / sqrt(3)`; no datum shift, no mean shift in v0 (N14-H7; amends H-D4, H-D28, H-D31) | worst case never shrinks by declaration |
| H-D95 | `finish` states `growth:`; twice on a diameter (N14-H8) | coating thickness is not dimensional growth |
| H-D96 | a bracket proves containment only for an all-plane body; mass proves its upper limit only (N14-H9; amends H-D44, H-D73) | a sample is not a proof |
| H-D97 | file-scope `part` and `material` definitions, `part <i> = <def>;` instances (N14-H10) | one definition, many uses, one ECO |
| H-D98 | `overlap:` (or a computed exact-pair intersection) is required for `bound: .lower`; pierced primitive faces lose the hole area (N14-H11; amends H-D72) | a scalar area comparison does not show two faces meet |
| H-D99 | unverified tables packages are counted waivers; capability `position_min`, `form_min`, `.vendor` rows (the purchased form is amended by H-D110 and H-D119), `pull:`; `general_tolerance: +/- t`; material kinds `Alloy`, `Polymer`, `Elastomer` (N14-H12) | same epistemic state, same treatment |
| H-D100 | a fit kind is the implicit claim `<fit>.kind`; one item namespace per assembly; source files end in `.hem` (N14-H13, N14-H14) | a mandatory word must mean something; ids must be unique |
| H-D101 | every authored field is `scope`, `spec` or `fact` (section 2.4); rows print `<outcome> [<grade>: <cause>]` (N14-H15; lithos N14-L1, N14-L3) | the grade is computed, never chosen |
| H-D102 | `drawing:` names a committed document file whose text MUST contain the `cites` hash; unique characteristic ids; list hash over the material row's content hash, without `made_by`; lists kept in the content store; an assembly list and assembly `drawing` item (N14-H18; the text test and the hash content are amended by H-D112, H-D117 and H-D118, the entry's terminator by H-D116) | a citation is checked against the artefact the shop receives, not against a typed string |
| H-D103 | plane sides are stated or derived (bound face, board face, facing rule); axis-with-plane mates; closures read the placed distance; `align` is a zone (N14-H19) | one rule for sides, used by 3.3 and 5.1 alike |
| H-D104 | the tapped zone at a fastened mate is projected (7.9 factor); board `pos` tolerances enter `p`; `H52016 fastened_hole_missing` per pair; `H52017 fastened_hole_off_axis`; placement order breadth-first then source order (N14-H20) | one screw, one geometry, one deterministic placement |
| H-D105 | the board block in an example is the board file's verbatim; a pad `outline` shown inside an exact face gives the overlap (N14-H21) | foreign facts are read, never restated |
| H-D106 | a datum body ends at `}` (rule T) (N14-H22) | the grammar matches the formatter |
| H-D107 | MMC bonus symmetric; CTE sources per `material` declaration; engagement at `temp_ref`; Goodman and Gerber clamp `S_m` at 0; no growth on an axis location (N14-H23) | each closed form is sound at its edges |
| H-D108 | `part_temp` rows take `[at <grade>]` before `source` (N14-H24; lithos 4.6) | one admission rule for every keyworded row |
| H-D109 | the first frame is fixed; `frame.self` for definitions; `placed_by_declaration` (N14-H25) | placement by fiat is printed, never implied |
| H-D110 | a part escapes the release drawing check only when every process row is `operation: .purchased`; `origin: .vendor` is provenance only (N14-H26) | an outsourced made-to-print part is held to its own drawing |
| H-D111 | a computed overlap shows the column only when the column's position is known: first locating mate, then cases (a)-(c) of 5.3; overlap minimum over the offset box; outline grown per vertex (N14-H27) | a guaranteed lower conductance needs one prism through every layer |
| H-D112 | the document prints the token `<rev>:<hash>`; the text extractor is defined (ToUnicode, no OCR); the hash covers the material callout, not row properties; the assembly item is spelled `drawing:` (N14-H28) | the citation binds a revision and two compilers read one document alike |
| H-D113 | the first declared part is grounded; plane sides by `normal:`, bound face, board face, then the facing rule; nominal coincidence within 0.001mm (N14-H29) | one deterministic placement with no false refusals |
| H-D114 | a stated `overlap:` on a mate after the locating one bounds the part of the intersection the located column crosses; case (a) names the face the column leaves through; the offset box includes the pattern rotation (N14-H30; completes H-D111) | a guaranteed lower conductance needs the column, not only the faces, inside every contact |
| H-D115 | `drill_depth`, `tap_chamfer`, `countersink` are bands; written bare they are limits (a minimum depth, a maximum tap lead and countersink depth); every rule reads `tap_depth.lo` (N14-H31) | a worst-case-only bound is proved against a limit the shop is held to |
| H-D116 | the assembly `drawing:` entry is the part-head entry verbatim and ends with `,`; the release record `items` entry carries the document path and file sha256, per part and per assembly with a list (N14-H32; amends H-D112) | one spelling under rule T2; the record names the document it read |
| H-D117 | the token search: `<rev>:` as written after a boundary, whitespace skipped after the colon, hex without regard to case; a malformed `cites` and an encrypted PDF are named notes (N14-H33; amends H-D112) | a revision table and capital lettering neither pass nor fail by accident |
| H-D118 | the part list also holds basic and exact relations, primitive `offset` and `span` rows and the DRF datum order; `.<k>` counts from 1 on every primitive of a group; the assembly list also holds by-declaration `pos` rows and `.filler` interfaces (N14-H34; amends H-D102) | an edit that changes what the shop makes changes the hash |
| H-D119 | a purchased part MUST carry `item:`; its relations and sizes are facts (`vendor_limits_retyped`); "every row" means every operation row of every listed process (N14-H35; amends H-D110) | a retyped vendor limit is graded as what it is |
| H-D120 | a board hole in the 7.9 checks needs no modifier (`2 * t`, `rfs`, `H = d.lo`); the MMC bonus is one source with its feature's size; the pattern check is opened only where written, stated in 16.2 and shown in 15.5 (N14-H36; amends H-D104) | the virtual condition is constant; an unchecked pattern is said, not implied |
| H-D121 | `conduct` `len`, `area`, `source_area` are facts; `fatigue` and `bearing_life` close at `estimated`; the bracket rows of the method table key on the producer body's faces (N14-H37) | an unchecked statement and an empirical law never print a bare `proved` |
| H-D122 | one closed solid per STEP file (`P00101 producer_input_unsupported` otherwise); the grounded part is the first declared part rooted in the fixed frame (amends H-D113); a closure that overlaps at nominal prints `closure_interferes <d>`; a primitive plane with no side is `H51803 datum_underlocated` (N14-H38 and the smaller rulings of D4) | one reading for two compilers |
| H-D123 | `evidence <carry>` is review evidence on every row and changes no outcome or grade; a strength row releases only by its inline closed form on exact primitives; posture `simulated(..)` is written by hematite by one rule, on a row whose closing step read a simulated input: a traced surge entry (note `surge_traced`), a `sim`- or `twin`-closed term or a v0.5 `TolResult@1` closing a `stack` (N14-L94, N14-L98, N14-L103, N14-L137) | one release verdict per file; the fix-its name only routes that exist |

---

## Appendix A. Rejected alternatives
- Face-index or name-map identity: breaks on recompute (toponaming).
- Nearest-face rebinding: silently binds the wrong face.
- A constraint solver for datums: positions become solver output, not statements.
- A default mean-shift or inflation factor in RSS: an unstated fudge in every grade.
- A library engagement minimum (`1.0 d`): wrong across material pairs.
- Shipping MMPDS or ISO tables in the compiler: licence; unverifiable transcriptions.
- A hematite thermal network: fluorite owns networks.
- One-sided perpendicularity in v0: needs a contact model that v0 lacks.
- `part_temp` as its own carry type: a second mechanism beside `Obligation@1`.
- `temp(<part>) in <band>` row text: `in` carries other jobs; `within` is the one bound word.
- A cuprite -> hematite dissipation carry: conductances need no power.
- `mech_intent` as obligation rows in v0: no prover exists in v0.
- FEA graded `proved`: no guaranteed error bound.
- Interpolating allowables between temperature rows: envelopes only.
- Material rows as `#fit` subjects: forks one record per workspace.
- A CGAL exact-reference producer: GPL in shipped software.
- An importer role map renaming faces: hidden identity.
- `skin`, `gdt:`, `general_class:`, `carries:`, `via`, `through(..)` and `bulk(..)` for bulk conduction (now `conduct(..)`), `bracket:` for the body enclosure (now `bounding`), `ms`, `lead`, `.tim`, `finish: Ra`, `Mated`, `envelope` view and carry, `Gauge`, `t_op`, `t_ref`, `perp`, `coax`, `.a`/`.b`/`.s`, `sigma_y`: renamed (section 13.2).
- Relations restricted to earlier datums: declaration order would become part of identity.
- Requiring `through` on cutout stacks: the placement path is already deterministic.

## Appendix B. Known limits and audit hooks
| id | limit | consequence if wrong | guard | hook |
|---|---|---|---|---|
| HR1 | two faces within `2 * shape_tol` and inside the window | wrong datum bound | `H51902 body_face_ambiguous` refuses any candidate count other than one; probe points over the whole patch | parity "Body@1 binding" |
| HR2 | ISO 286 / ISO 2768 transcription errors | wrong limits proved | parity against a licensed table; package `source` lines | parity row 1 |
| HR3 | lug coefficients disagree with the referenced methods | margins off | `method:` words model after cited methods; parity before freeze | parity row 6 |
| HR4 | `twin` misread by mechanical users | confusion | glossary; v0.5 | newbie audit |
| HR6 | `part_temp` proof name form | id clash | proof id `fluorite:<system>.proof.thermal_intent.part_temp.<part>` (CANON K1) | carries audit |
| HR7 | a mis-flagged `CheckKind` admits RSS on a hard limit | unsound grade | CANON K47 flag table; one case per kind | `R25407 rss_on_hard_limit` cases |
| HR8 | pi in exact comparisons | rounding error | symbolic pi, outward enclosure | kernel audit |
| HR9 | an authored `board_mech` value typed wrong | wrong input | every band sourced; layout-derived form in v0.5 | cuprite audit |
| HR10 | `conduct` `len`/`area` inconsistent with the body | overstated lower bound | stated in 16.2; `H52015 contact_area_exceeds_face` bounds contact area | veteran audit |
| HR11 | `engagement_min` expression over row fields | resolution error | fields resolve through the pinned fastener row | conformance `H52013 engagement_min_missing` |
| HR12 | bodies modelled at mid-limit | datums unbound on import | the message prints the offset; `placed:` does not help; nominal is the written value (3.4) | parity "Body@1 binding" with a mid-limit set |
| HR13 | pattern rotation term is a bound, not a solve | good assemblies refused | conservative closed form (4.4); v0.5 solver | parity "fastened pattern" against a Monte Carlo of hole floats |
| HR14 | drawing cites the hash but prints other numbers | proof not attached to the shop's document | 16.2 row; AP242 PMI compare v0.5 | conformance `H52502 characteristics_stale` |

## Appendix C. Reviewer questions (veteran and newbie)
- "No modelling means two sources of truth." They already are two documents (model and drawing). hematite does not replace the drawing in v0: it emits the characteristic list, the part records the hash its released drawing cites, and a release refuses a part whose list changed since (`H52502 characteristics_stale`) or that cites nothing (`H52501 characteristics_uncited`); model nominals that disagree are `H50801 datum_unbound`. What v0 does not check is that the drawing prints the list's numbers (16.2; PMI compare in v0.5).
- "Binding breaks on drafts, fillets, seams." A drafted face is a `Plane` with `angle(..)`; a fillet shrinks a patch and it still coincides; seam-split cylinders are grouped by surface id; coplanar patches bind together (H-D85).
- "Centred RSS is optimistic." `.wc` is the only proof; `.stat` grades with its hypotheses printed; a hard-limit kind refuses RSS.
- "Closed-form lugs without Kt are not conservative." A check claims no more than its `method:` words; a handbook Kt is a sourced key; unknown scatter is a term with a printed debt.
- "Nothing works out of the box without MMPDS." `.assumed` rows with counted waivers let a student start; a release needs sourced rows from a licensed copy.
- "Geometric engagement overstates full-thread depth." The report says which one it printed.
- "Why integrate FEA graded `estimated`?" It stales with the geometry, is checked for balance and convergence, and sits as evidence on the row that needs it; it is review evidence on every row and changes no outcome or grade; a strength row is released only by its inline closed form (2.4, lithos 2.4.3).
- "One-column heat paths understate." They export the bound direction; anything wider exports `bound: .upper` and fluorite takes no supply from it.
- "`fit` means two things." ISO owns the word in mechanics; prose says "fit pin" for the kernel generation.
- "Perpendicularity as `+/- z` double-counts." Conservative inside the feature's own extent; outside it the lever rule of 4.6 applies, because a zone bounds tilt, not the offset at a distance.
- "`datum`, `basic`, `mmc`, `drf` mean nothing to me." They are the GD&T words with no synonym a veteran accepts; the glossary opens the specification; everything with a synonym was renamed.
- "Why can't I write `yield: 276MPa`?" A number without a basis says nothing about how many parts are weaker; the error names the four basis words.
