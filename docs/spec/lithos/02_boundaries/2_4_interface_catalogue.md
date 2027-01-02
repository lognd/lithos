Up: [2. Boundaries](README.md) | Prev: [2.3 Product sheets](2_3_product_sheets.md) | Next: [2.5 Deciding where a new feature goes](2_5_deciding_where_a_feature_goes.md)

# 2.4 Interface catalogue

Status: current

## 2.4.1 Naming

Id grammars are CANON K1 (shared), K38 (hematite) and K60 (fluorite); this table shows their shapes and examples only.

| thing | form | example | CANON |
|---|---|---|---|
| subject | `<product>:<qualified.path>`; a `use` line writes a cuprite board's revision `@<rev>`; a carry, row or proof id carries it only when the workspace holds two or more revisions of that board, and always in `lithos.lock` (CANON K1, decision N14-L27); the only other `@` form is a galena target kit version | `cuprite:sensor_board@b`, `quartzite:app.attitude.k`, `galena:top.uart0`, `hematite:esc_box`, `fluorite:esc_cooling` | K1, K38, K60 |
| model subject with a fit pin | `<subject>#fit=<n>`; `#fit` is the only `#` key on any subject | `cuprite:esc_a.drive_a#fit=2`, `hematite:arm.rotor.dynamics#fit=2`, `fluorite:loop.pump_a.dynamics#fit=1` | K1, K38, K60 |
| carry id | `(subject, name)`, written `<subject>.<name>` | `cuprite:esc_a@r1.board_mech` (a two-revision workspace), `hematite:esc_box.conductances` | K1, K36 |
| file | `<root>/<product>/<subject path>.<name>.lart`: the subject's segments after `<product>:` joined by `/` (a board's `@<rev>` kept in its segment, the `#fit=<n>` key dropped: the generation is the carry's ledger generation), then `.` and the carry name; a carry whose id is its subject (`Plant@1`) takes its last subject segment as the name. `<root>` is `derived/` at the workspace root for committed carries (producer, measured, authored, adopted, rebound and locked carries and test results) and `.lithos/run/<member>/` for product-published carries and proofs, never committed ([lithos 10.1](../10_tools/10_1_lithos_cli.md), Publish); the release record lives at `derived/ledger/<selector>.lart` (decision N14-L205) | `derived/quartzite/app/attitude/k.gains.lqr.lart`, `derived/hematite/arm/rotor.dynamics.lart` (`hematite:arm.rotor.dynamics#fit=0`), `esc_a/drive_a.lart` (`cuprite:esc_a.drive_a#fit=2`) | K8 |
| import | `use <subject>.<name> as x;`, with `#fit=<n>` written literally on a model subject | `use cuprite:sensor_board@b.board_netlist as board;`, `use cuprite:esc_a.drive_a.dynamics#fit=2 as plant;` | K1, K7 |
| obligation row id (`Obligation@1`) | `<owner subject>[.<bridge>].<keyword>[.<arg>]`, nine keywords, owner-partitioned | `cuprite:esc_a.hard_fault`, `cuprite:esc_a.part_temp.q[0]`, `cuprite:esc_a.bridge_a.dead_time`, `hematite:esc_box.part_temp.base`, `fluorite:twin_pump.speed_sync.loop.p2` | K1, K45, K65 |
| named export address | `<exporter subject>.<require name>` | `cuprite:sensor_board@b.exclusive_imu` | K1 |
| proof id (`Proof@1`) | `<prover>:<unit>.proof.<name>`; on a keyword row `<proof name>[.<bridge>].<keyword>[.<arg>]` (the bridge as in the row id; an owner segment is added only on a collision, CANON K1) | `fluorite:esc_cooling.proof.thermal_intent.part_temp.q[0]`, `galena:foc_current.proof.panic_path.hard_fault`, `quartzite:sensor_fw.proof.imu_off_in_stop` | K1, K60 |
| fit id (`Fit@1`) | `<model subject without its #fit key>.fit`; a `computed_from` entry spells a generation `<id>@<hash>` | `cuprite:esc_a.drive_a.fit` | K1 |
| test result and trace ids | `<requesting subject>.test.<test>.<level>.<backend>.<n>`, `<requesting subject>.trace.<test>.<level>.<backend>.<cap>` | `quartzite:esc.current.test.step_response.twin.target.4` | K1 |
| register ids (`Register@1`) | `board.<chain>.t_sample`, `board.<bridge>.t_dead_ctl`, `board.t_after_valley` | `board.i_a.t_sample` | K1, K8 |
| release record | `ledger@release=<selector>` | `ledger@release=main` | K8, K33 |
| part identity | `vendor.mpn@datasheet_rev` | `st.stm32g431kb@rev7` | |

Rules that follow from the forms:
- The subject of a requested value is the qualified name of the reading const; there is no override. Two consts that want one result reference one const.
- A `use` of a `#fit` subject without a literal pin is `R26332 fit_unpinned`; a semantic edit of a model body at an existing `#fit` is `R26333 plant_edit_same_fit` (CANON K7). A program reads exactly one revision of a board (`R26335 rev_incoherent`, CANON K23 D2).
- A subject of any product other than a cuprite board or a galena target kit is unrevisioned and is read at its current ledger generation (the K8 `hash` of the carry it names); a reader pins one only by a `[locked]` line; CANON K60 states this for fluorite.
- In a route or kind name (2.4.4, 2.4.7, CANON K4), `plant.<name>` and `dynamics.<name>` label the kind and the instance; the ids are CANON K1 (`cuprite:<container>.<plant>#fit=<n>`, `<owner>:<container>.<name>.dynamics#fit=<n>`).
- `board.<x>` in an id (`board.i_a.t_sample`, `board.<chain>.duty_max_allowed`) abbreviates `cuprite:<board>[@<rev>].<x>`: the subject of every such carry is the board, whoever writes it, and the writer is recorded in `producer` (decision N14-L206).
- Case-space coordinates (`serial`, `lot`, `rig`, `seed`, `silicon_rev`, `life`, `fw`, `variant`, `board`) are never subject keys. A coordinate that changes a value is a field of that carry's `---request`, so it enters `request_hash`; `silicon_rev` and `life` are case axes read `over` (`R26101 case_space_unmapped` on a mismatch); `lot` names a production lot, recorded in custody, attached and never sampled over (decision Q34); `rig` names a declared test rig. A carry that must exist once per coordinate value takes the value as a final path segment of its name: `bench_procedure.<rig>` (2.4.4).
- `fidelity=<digest>` is a derived key of a result (`TestResult@2.fidelity`), unordered, computed from the model subjects, `#fit` pins and `LoweringManifest@1` digest a run read, transitively; it is never authored and never a subject key (CANON K1).
- An unregistered subject or one that no longer exists in source is `R26003 subject_unresolved` (reason `orphaned`). A `capability_proposal` subject resolves against the row id in its dependency package, and a `slack_estimator_fit` subject against the target kit, not against source. A subject of an adopted, sealed or measured carry whose product has no member in the workspace resolves against the carry file itself (decision N14-L207).

## 2.4.2 The carry file

A carry is one `.lart` text file (first header line `lart 1`; fixed header order; sections `---request`, `---values`, `---claims`, `---waivers`, `---custody`, `---notes`); its format, its JCS projection `canonical_body`, the envelope fields (`computed_from`, `inputs`, `captured_by`) and the four hash names (`hash`, `request_hash`, `self_hash`, the K7 semantic hashes `body_hash`, `term_hash`, `expr_hash`) are the one statement in CANON K8 ("Carry file and hash names") and chapter 4 ([4. Regolith](../04_regolith/README.md)). This section states only which fields a role uses. Fields a role does not use are absent, never empty.

| field | value | intent | proof |
|---|---|---|---|
| `kind` (`Kind@n`), `subject`, `role`, `origin`, `posture`, `status`, `self_hash` | yes | yes | yes |
| `hash` (K8 ledger identity) | yes | yes | yes |
| `request_hash` | inputs, producer id and exact version, numeric profile, numeric environment (K8) | absent | the K32 input hash (`Proof@1`) |
| `computed_from` (envelope, CANON K36) | required (`[]` for an authored literal; missing is `R26337 computed_from_missing`) | absent | absent |
| `inputs` (envelope) | absent | absent | the carries the proving stage read (`Proof@1`, K8) |
| `producer`, `claim_mode` | yes | absent | absent |
| numeric environment, platform scope | yes | absent | absent |
| `source` per field | hand files only | required on every authored literal (a row the owner derives from its own sources, as the K6b `dead_time` row, cites them instead) | absent |
| `proves`, `outcome` | absent | absent | the `expr_hash` of the row or export, or the `term_hash` of a term; `proved`, `refuted(<witness>)` or `unproved:<what>` (K8, K32) |
| `expr_hash`, `bounds`, `named_carries`, `proved_by` | absent | an `Obligation@1` row (K8) | absent |
| `---custody`, `signed_by` | a bench-level `TestResult@2` (`origin: measured`), and the custody record `adopt` or `seal` writes, signed by the `--by` operator key; a bad signature on any signed section is `R00810 signature_invalid` (decision Q420) | absent | absent |

`origin` and `status` are the lifecycle words of chapter 4 (`origin: derived | authored | measured | adopted | rebound`; `status: ok | failed | model_invalid | superseded`). Stored: origin, posture, status, waivers; whether a carry is locked is an entry in `lithos.lock` (CANON K21), never a header field. Computed every build, never stored: integrity (`self_hash`), freshness (recomputed `request_hash` for a value at a read; CANON K32 for a proof at the ledger join), verification (checkers re-run). `---notes` (host, wall time, logs) is excluded from every hash and never read by a compiler. `claim_mode` is `solves` (the values are the answer), `satisfies` (the values are a choice that must meet properties) or `describes` (a record). Values are stored in the type's unit as exact decimals or rationals in the canonical form CN (CANON K8); sources as `affine` with bound and distribution; enclosures as `lo..=hi`; a `Stat` is never stored.

## 2.4.3 One posture lattice, one resolution set

A posture is the kind of evidence behind a value (not a security or safety posture). Every carry, claim row and test result uses one posture set (a lattice: a partial order, in which some pairs rank and some do not); the role limits which words may appear. The set is ordered only along provenance (which source is stronger for the same question), not across questions: an adapter's verdict over an artifact is a fact about that artifact and never stands in for a test verdict or a proof of a different claim, whatever its posture. Such a fact has no door of its own: it is named as `evidence` on a `require`, never a test, and enters the authored layer only through `lithos adopt --from adapter.<id>` (decision Q81). This table is the only definition of posture; the other chapters and product specifications cite it. Posture says where a carry's content came from. The **grade** of a ledger row (how much the row is worth at release) is the one lattice of chapter 4, 4.6; the last column is the grade a row takes when this posture is its weakest evidence.

| posture | parameters | meaning | value | intent | proof | grade (4.6) |
|---|---|---|---|---|---|---|
| `proved` | none, or the `bound` or `linearised` marker | a kernel checker, a kernel-rechecked certificate, an inline `at wc` claim or another closing step of method grade `proved` (the grade function, below) established it; `proved(bound)` marks a conservative enclosure (a fluorite single-cycle operating point, a surge bound); `proved(linearised)` marks an enclosure of a linearisation the kernel bounds (hematite 3D stack) | yes (only a kernel-rechecked enclosure or certificate) | | yes | `proved` |
| `statistical(..)` | `k sigma` or `q(p)` | `at rss(k sigma)` or `at q(p)` claim over declared distributions | | | yes | `estimated` |
| `simulated(..)` | `backend[, runs]` (`host`, `renode`, `verilator`, `target(<mcu>)`, `host(<producer>)`, a feldspar pack), a hematite surge entry `<carry id>.<element>.<event>` (hematite 2.3), or `bmc, depth: k` | simulator verdict over a bounded run set, a producer simulation, or bounded model checking to depth `k` | yes | | yes | `estimated` |
| `model_derived` | | a producer, or a compiler step whose method grade is `estimated` (the grade function, below), computed it; checkers re-run where they exist; includes every `identify` fit, every FEA result and every producer formal verdict without a rechecked certificate | yes | | yes | `estimated` |
| `measured(..)` | none, or `field, n` | a bench record with chain of custody | yes | | yes | `measured` |
| `attested(..)` | `tool, version` | an external evidence adapter's report that no kernel checker rechecks; below `model_derived` and `measured`, above `authored`, so release admits it only from a tool listed in `policy { admit_attested: [..] }` (empty by default, `P00206 adapter_tool_unlisted`); the `--pack` print of the release lists every `attested` row and the release record counts rows per grade (decision Q230); never `proved`, never on a `hard_limit` field | yes | | yes | `estimated` |
| `authored` | | a human wrote it with `source` | yes (hand file) | yes | | by the grade function below: `assumed` for an inline `fact`, none for a `scope` or `spec` value |
| `assumed` | | a counted waiver, a `given`, a regmap fact word written as a waiver, or a posture assumption or posture waiver (uncounted, chapter 4, 4.6) | | | yes | `assumed` |

The order is not a chain: `attested(..)` is below `model_derived` and below `measured` separately, and no rule ranks `model_derived` and `measured` against each other (a model and a bench record are different provenance for one question). A row resting on both still has one grade, because the grade column is a chain (4.6) and the weaker grade wins; the transfer of a grade along a relation is CANON K5 G1.

Four grades have no posture because they come from the shape of the source, not from evidence: `sketch` (a hematite interval relation, a `Supply` with no part, a `generic.<class>` part, a pump `sizing:`, an `auto` budget, a `placeholder` value), `allocated` (a share from a hematite `+/- auto` or an `Allocation@1`, both v0.5), `contract` (a claim over the declared ports of a `todo`-bodied galena module or a cuprite stub board; quartzite has no `todo` body) and `unspecified` (a spec-bearing unit with no refining impl). A release refuses `sketch`, `allocated` and `unspecified` rows (`R26308 sketch_at_release`, `R26307 allocated_at_release`, `R26306 unspecified_at_release`).

**The grade function (the one definition; lithos-wide).** The grade of a ledger row is computed, never chosen. The *leaves* of a row are every value its closing step read, followed transitively through `Proof@1.inputs`, through `computed_from`, and through every carry a product compiler derived inline (an inline-derived carry is transparent: its own leaves are counted in its place, through the per-field `leaf_grades` its writer records (lithos 4.8), so a reader never re-parses another product's sources). What the join is handed for a row a proof closes (decision N14-L59): the proof's `method` (the method grade of its closing step, below), its `leaves` (every leaf below `proved` the closing step read that is not reached through a carry: premise terms by term id, facet and package rows, inline facts, waivers) and, per entry of `Proof@1.inputs`, the field paths the step read (CANON K8). For each listed field of an inline-derived carry the join counts that carry's current `leaf_grades` entry; an entry with no field list counts every `leaf_grades` entry of the carry; any other carry in `inputs` is one leaf of its own class (a signed bench carry `measured`; a producer carry with a kernel-rechecked certificate `rechecked`; a producer carry without one, a fit or a simulation result `model`; a hand value file, an adopted or a rebound carry `authored`; an `Obligation@1` or intent carry is `scope` and no leaf). The join then calls the one function `grade(leaves, method)` (IC-LEDGER, 4.10); an inline claim's row arrives with `method` and `causes` already computed by the same function in its compiler (the `claim_row` record, lithos 10.1). Worked row: `cuprite:esc_a.hard_fault` is closed by `quartzite:esc.current.proof.panic_path.hard_fault` with `method: proved`, `leaves: [assumed premise <term id>, ..]` (one entry per A-term of the release relation the derivation rests on, quartzite s39) and `inputs: [cuprite:esc_a.hard_fault@<expr_hash>, cuprite:esc_a.board_netlist@<hash> [<the fields the stage read>]]`; no listed `board_netlist` field has a `leaf_grades` entry, so the grade is `assumed`, the only cause class is `premise`, the row prints `proved grade=assumed [premise]` and the premise clause of 4.6 admits it; a guessed parasitic on a net the proof did not read is not in the field list and lowers nothing. Each leaf has one class, fixed by where it is written and by the `origin` its row declares, never by the wording of a `source` string:

| Leaf class | What it is | Leaf grade |
|---|---|---|
| `scope` | the conditions a claim is stated over: a `boundary { }` or `ambient` record, a case-space axis, a `valid` box, the authored limit of an obligation row or of an exported `require` (a limit that is a carry field, such as `duty_max_allowed`, is not `scope`: it is one leaf with its `leaf_grades` entry, lithos 4.8) | none (not evidence) |
| `spec` | a value the design itself realises and a build or a shop is held to: a program constant, a register setting, a nominal element value, a toleranced dimension, a declared budget | none (not evidence) |
| `rechecked` | an inline `at wc` evaluation; a producer carry whose certificate the kernel rechecked | `proved` |
| `sourced` | a `fact` row of a facet or package pinned in `[packages]`, with `source`, origin `.vendor` or `.handbook`, whose band is a guaranteed limit (min, max or both); a product may add conditions (a document hash, a review record) and a row that fails them is `authored` | `proved` |
| `sourced`, typ-only | the same row with no guaranteed limit (CANON K31) | `estimated` |
| `measured` | a signed bench carry; a package row of origin `.shop_measured(..)` inside its `expires:` | `measured` |
| `model` | a producer carry with no kernel checker, a fit, a simulation, a statistical evaluation, an `attested` report | `estimated` |
| `authored` | a `fact` typed inline in a design unit with `source` (a film coefficient, a conductance, an emissivity, a `ua`, a parasitic, a hand plant term); a package row of origin `.assumed`; a hand value file; an adopted or rebound carry; an `extern` contract | `assumed` |
| `waiver` | a counted waiver the proof rests on | `assumed` |
| `premise` | an `unmodelled` term of the prover language's release relation (CANON K9, K18) | `assumed`, cause `premise` |
| `placeholder` | a value written `assumed(placeholder, ..)` (chapter 4, 4.6) | `sketch` |

A `fact` is an authored quantity that describes the world, not the design. Every product specification marks each authored field of its grammar `scope`, `spec` or `fact`; an unmarked field is a `fact`. The grade is the minimum, in the chain of 4.6, over the method grade of the closing step (the last column of the posture table) and the leaf grade of every leaf; the shape grades (`sketch`, `allocated`, `contract`, `unspecified`) apply first. The *method grade* of a closing step is `proved` exactly when the step is exhaustive and sound over the row's leaves: a kernel function of 4.9 that is inline under U+T (4.7) and evaluated with outward rounding (an inline `at wc` inequality, a `regolith-sched` response-time fixed point, a `regolith-query` predicate over a registered set, an interval or affine enclosure), a kernel-rechecked certificate, or a product analysis that the product's method-grade table lists as `proved`, which a product may do only for an analysis that is total over the compiled design (every path, state or instance; no sampling, no depth or time bound, no uncertified external engine) and that has a conformance case. Every other closing step has method grade `estimated` (a simulation, a bounded model check, a statistical evaluation, a fit, a producer carry with no kernel checker, an attested report). Each product publishes one method-grade table, `| proof | closing step | method grade |`, naming every proof it returns (quartzite s39, galena 6.9, cuprite 7.5, hematite 2.4, fluorite 2.10); a proof absent from its product's table has method grade `estimated` (decision N14-L41); the proving stage writes the table's grade into `Proof@1.method` (CANON K8, decision N14-L59), and the conformance case that every `proved` method has pins it. An empirical law (a correlation, a damage rule, a life formula, an application-note estimator) is never part of a `proved` method: either it is a registered package row whose `scatter` band enters the enclosure as a leaf of its own class, or the closing step is `estimated`; a closing step that needs a test result is `estimated` (decision N14-L65). The row records its *cause*: the class and path of each leaf that set the minimum, and the class of the method and of every other leaf whose grade is below `proved` (`assumed: premise; estimated: model`, the print form of 4.6); the ledger line prints the class (`assumed: authored`, `assumed: premise`, `estimated: model`) and `lithos why <row>` the paths. Two implementations given one tree compute one grade and one cause for every row; the slice pins both (lithos 14.5.6).

Posture never upgrades: a proof whose evidence is `simulated` is at most `simulated`; a proof computed over an `authored` plant term is at most `assumed` through that term's own leaf (an `unmodelled` term is a `premise`, a hand number a `fact`; the `Plant@1` carry itself is `scope`, no leaf); a parameter fitted from measurements is `model_derived`, never `measured`; a test run of any level never makes a term `exact` (CANON K9); a formal engine's verdict is `model_derived` unless the kernel rechecks its certificate; an adapter's report is `attested(tool, version)` unless a kernel-registered regolith checker recomputes it from the request inputs (`model_derived`) or, for a `lab_report` adapter, a key under the manifest class `labs` signs the raw report bytes named by `report_hash` beside a full custody record (`measured`); a proof computed over an `attested` input is at most `attested`. A claim that reads a record or facet field flagged `hard_limit` ([4.4](../04_regolith/4_4_affine_engine_and_two_bounds.md)) is a hard-limit row: its compiler sets `hard_limit: true` on the row (`claim_row`, lithos 10.1; `Obligation@1`, CANON K8) when the claim's expression reads at least one flagged field (4.4 lists the flagged fields of v0), and the join reads the stored flag, never the expression. A hard-limit row is evaluated worst-case only (`at rss` and `at q(p)` on it are `R25407 rss_on_hard_limit` at `check`), and at release it is refused with `R26302 export_refuted_or_undergraded` when its posture is `simulated(..)` or `attested(..)`, or when its outcome is `unproved` (the waiver of 4.6 never admits it). For this rule a hard-limit row computed over an input its owner marks `simulated` (a traced fluorite `surge_cases` entry, a ladder term closed by a `sim` or `twin` result) is itself `simulated(..)`, a posture the row's own compiler writes on it (hematite 2.3), and a producer or adapter result attached as `evidence` is review evidence only, whatever its kind or posture (an `FeaResult@1`, any `model_derived` producer carry, an adapter report, a signed `lab_report` result): it changes neither the outcome nor the grade of a hard-limit row, so a row its product closes inline keeps the outcome and grade of that step, and a row with no inline closing step and no carry its check kind reads by its own rule (cuprite 7.5 `dc_op`) stays `unproved: <what>` (11.7, decisions Q462, N14-L94). Otherwise it is judged against its minimum like any other row (its `at`, or `[policy] min_grade` for an inline claim): a hard-limit row closed inline by a step its product's method-grade table lists as `estimated` (cuprite's H14 bus bound against `abs_max`), or resting on `authored`, `sourced`, `measured` or `premise` leaves (a hematite `static` row over a material strength), is admitted where its minimum allows and prints its grade and causes (decision N14-L85). A check kind's `hard_limit` flag (hematite 7.1, CANON K47) decides only the `at rss` refusal `R25407 rss_on_hard_limit`; a row of such a kind is `hard_limit` for the admit rule only when it also reads a flagged field (decision N14-L77). `est`, `meas` and `op` on a view column are provenance tags, not postures.

**Resolution.** Independently of posture, every obligation resolves to exactly one of three outcomes (the `Proof@1.outcome` of CANON K8); silence is never an outcome:

| outcome | meaning |
|---|---|
| `proved` | holds; the row's grade comes from the posture of its evidence. A proof resting on named assumptions (quartzite A1a to A7; A5, the WCET term, is a release premise and never a waiver: every v0 target declares `runtime { timing: measured }`, quartzite 0.1) is `proved`, graded `assumed` with cause `premise` (admitted by the premise clause of the admit rule, chapter 4, 4.6); each premise is an `unmodelled` term of the release relation with a band and a `retire:` level, listed in the report with its debt (CANON K35) and outside the `waivers:` ceiling (chapter 4, 4.6) |
| `refuted(witness)` | fails; the witness (the counterexample) is the source vertex, time, path, corner, sample, or `(<state>, <box>)` that violates |
| `unproved: <what>` | undecided, naming what is missing. The reasons are a closed list: a fact (`missing_fact <name>`), a measurement or result the row needs (`missing_evidence`), a binding in another product (`mechanical`), fuel (`bounded(n)`, search exhausted at `n`), time (`timeout`), a transient trace or a bound the conservative law cannot supply (`trace`, `bound(<row>)`), a layout tool's refusal (`layout_tool(<reason>)`), a liveness property that needs a fairness assumption v0 cannot state (`missing_fairness`), an unbounded claim checked only to a bounded depth or with no depth to check (`bound_k`), an implication whose antecedent is never true within the depth (`vacuous`), a bounded check the selected backend cannot run (`bmc_unavailable`), a memory read at an address no write or `init` has reached (`uninitialized_read`), a prover that is not in the workspace and returned no proof (`no_prover(<product>[:<unit>])`, the unit omitted for a keyworded row whose prover the owner names by product only, 4.6), board heat the thermal net does not place (`heat_unplaced(<mode>)`, CANON K61), an unmodelled term whose band cannot be derived (`envelope(<term>)`), a containment query with no bracket (`no_bracket`), a stack outside the linearised cases (`nonlinear`), a column outside the Johnson range (`johnson_out_of_range`), a column below the Johnson transition slenderness (`euler_out_of_range`), a hematite check on a producer body with no exact section (`no_section`), a strength check on a `Polymer` or `Elastomer` part (`no_polymer_method`), a thin-wall check on a thick wall (`wall_not_thin`), an in-plane read at a lever from a part held by one fastened hole (`rotation_unconstrained`), a form or orientation zone read outside a seat with no face extent (`lever_arm`; the nine hematite reasons and their fix-its are hematite 14.4), a select level only a program fixes (`program_select(<net or axis>)`, cuprite 7.5 E3), a monitor the PWM mode lacks (`vds_monitor_unavailable`), a Legendre transform with a singular Hessian (`singular_hessian`), an unmet protocol rule of a `given` assumption (`<rule>`, the rule's name), and the cross-product reasons of CANON K37, K45 and K61: `no_watchdog_line`, `no_node`, `mode_unmapped(<mode>)`, `conductance_upper(<edge>)`, `net_not_chain(<state>)`. An `unproved` row is an error at release unless the waiver of the 4.6 admit rule admits it (a row whose minimum is `assumed`, never a `hard_limit` field; decision N14-L60): the waiver slug is the reason word without its argument (`assume(missing_evidence, because: "..", expires: "..")` sited on the claim) |

Freshness (`fresh`, `stale`, `orphaned`) is a property of a carry, not a resolution. Test verdicts are the separate enum of chapter 11 ([11. Testing](../11_testing/README.md)). A coverage entry's status (`covered`, `waived`, `open`) is likewise not an outcome: an `open` entry resolves its obligation row `unproved: missing_evidence`.

## 2.4.4 Carry kind registry

The kind registry is closed per kernel edition: a carry of a kind not listed here is `R00803 kind_unregistered`, and a stored type or schema version that differs from its row is `R26002 registry_mismatch`. Table A is the CANON K8 registry, presented; CANON K8 is the binding text for every schema, owner, role and `computed_from` rule in it. Table B lists the base kinds, which no CANON row touches; their schemas are in the owning product's specification. Every value kind of either table carries `computed_from` (CANON K36) and is hashed by the CANON K8 hash rule.

Role: v value, i intent, p proof. Posture: A authored, D model_derived, M measured, S simulated, P proved, X attested (2.4.3).

**Table A: CANON-registered kinds (CANON K8, with the row that defines each)**

| name | schema | role | owner / producer | readers | id form | posture | CANON |
|---|---|---|---|---|---|---|---|
| `fit` | `Fit@1` | v | owner = product owning the parameter; producer `feldspar-stats` via `lithos identify`; the kernel writes the generation | every reader of the model at that `#fit` | `<model subject without #fit>.fit` | D | K1, K5, K8, K17 |
| `lowering_manifest` | `LoweringManifest@1` (incl. `profile`, `fp_env`, `engine_hash`) | v | emitting compiler (quartzite; galena supplies fabric fields) | runners (through `fidelity`) | `<product>:<program or design>` | D | K1, K8, K19 |
| `Refines` | `Refines@2` | -- | kernel | ledger | per relation | -- | K8 |
| `transferred` | `Transferred@1` | -- | kernel | ledger | per relation | -- | K5, K8 |
| `proof` | `Proof@1` | p | the proving stage | lithos CLI only | `<prover>:<unit>.proof.<name>` | 2.4.3 | K1, K8, K32, K33 |
| `TestResult` | `TestResult@2` (a level `bench` result is also called `bench_result`, the word `operators.signs` and the bench verbs use) | -- (ledger; no `computed_from`, CANON K8) | lithos-sim (`sim`, `twin`), the bench runner (`bench`, signed custody) | ledger, `identify`, people | `<subject>.test.<test>.<level>.<backend>.<n>` | per level, chapter 11 | K1, K8, K12 |
| `trace` | `Trace@1` | v | runner, SPICE pack, bench, feldspar transient packs; the requester is the subject | quartzite, cuprite, hematite, fluorite, `identify` | `<subject>.trace.<test>.<level>.<backend>.<cap>` | D, S or M | K1, K8, K67 |
| `sense_chain` | `SenseChain@1` | v | cuprite | quartzite, galena | `board.<chain>` | D | K2, K3, K8 |
| `plant` | `Plant@1` (+ `body_hash`) | i | cuprite (plant owner for drives) | quartzite, galena (`discrete_plant`), lithos-sim | `cuprite:<container>.<plant>#fit=<n>` | A | K1, K4, K7, K8 |
| `driver_config` | `DriverConfig@1` | v | cuprite | quartzite, galena | `board.<part>.driver_config` | D | K3, K6, K8 |
| `duty_max_allowed` | `DutyMaxAllowed@1` | v | cuprite | quartzite, galena | `board.<chain>.duty_max_allowed` | D | K2, K8 |
| `t_sample`, `t_dead_ctl`, `t_after_valley` | `Register@1` | v | the K2 / K6a writer per configuration (quartzite or galena) | cuprite; `t_sample` also the prover | 2.4.1 | A or D | K1, K2, K6, K8 |
| `regset.<part>` | `RegisterSet@1` | v | the SPI-master block (quartzite or galena) | cuprite | `regset.<part>` | A | K4, K8 |
| `power_modes`, `supply_event` | `PowerModes@1`, `SupplyEvent@1` | v | cuprite | quartzite, galena (`power_modes`), lithos-sim (`supply_event`) | `cuprite:<board>@<rev>` | D | K2, K4, K8 |
| keyworded obligation rows (`duty_max`, `dead_time`, `hard_fault`, `heartbeat`, `progress`, `drive_limit`, `part_temp`; `part_temp`; `speed_sync`) | `Obligation@1` | i | cuprite (seven); hematite (`part_temp`); fluorite (`speed_sync`) | the prover `proved_by` names; ledger | K1 obligation id | A | K1, K2, K6, K8, K37, K45, K61, K65 |
| `dynamics` | `Dynamics@1` (hematite author fields per K44) | v | hematite, fluorite (pump), cuprite (composed) | cuprite (hematite and fluorite dynamics), quartzite and lithos-sim (cuprite's) | `<owner>:<container>.<name>.dynamics#fit=<n>` | D or M | K1, K4, K8, K44, K64 |
| `regmap` (field `commit_owner`) | `regmap` | v | galena | quartzite | `galena:<top>.<block>` | A | K4, K6, K8 |
| `interface` | `Interface@1` | v | galena | cuprite, quartzite | `galena:<design>` | A | K8, K37 |
| `body` | `Body@1` | v | hematite part subject / `feldspar.cad` | hematite | `hematite:<assembly>.<part>` | A or D | K8, K40 |
| `mass_props`, `fea_result`, `tol_result`, `allocation` | `MassProps@1`, `FeaResult@1`, `TolResult@1`, `Allocation@1` | v | hematite / feldspar producers | hematite; fluorite (`mass_props`, capacitance) | `hematite:<assembly>[.<part>]` | D (`allocation` grade `allocated`, `tol_result` S) | K8, K41, K62 |
| `joint` | `Joint@1` | v | hematite | hematite, cuprite (composition) | `hematite:<assembly>.<mate>.joint#fit=<n>` | A or D | K8, K42 |
| `conductances` | `Conductances@1` | v | hematite (owner and producer) | fluorite | `hematite:<assembly>` | D or A | K8, K44, K62 |
| `mech_intent` | `MechIntent@1` | v | hematite | cuprite (from v0.5) | `hematite:<assembly>` | A | K4, K8, K44 |
| `board_mech`, `cable_mech`, `system_mech` | `BoardMech@1`, `CableMech@1`, `SystemMech@1` | v | cuprite | hematite | `cuprite:<board>@<rev>`, `cuprite:<harness>`, `cuprite:<system>` | A (D from `pcb_extract`, v0.5) | K4, K8, K44 |
| `inspection_plan`, `capability_proposal` | `InspectionPlan@1`, `CapabilityProposal@1` | v | hematite; `lithos identify --capability` | lithos CLI (bench planner), people | `hematite:<part or assembly>`, `hematite:<shop>.<process>` | D | K8 |
| `property_envelope`, `network_op` | `PropertyEnvelope@1`, `NetworkOp@1` | v | owner fluorite; producers `feldspar.media.envelope`, `feldspar.network.op_point` | fluorite | `fluorite:<medium>`, `fluorite:<system>` | D | K8, K66, K67 |
| `cfd_result` | `CfdResult@1` (summary plus mass and energy residual) | v | owner fluorite; producer feldspar `cfd(<pack>)`, request-hashed | fluorite (`twin` reference, never a claim source) | `fluorite:<system>[.<element>]` | S | K8, K67, K68 |
| `thermal_result`, `surge_cases`, `pressure_envelope`, `instruments` | `ThermalResult@1`, `SurgeCases@1`, `PressureEnvelope@1`, `Instruments@1` | v | fluorite | hematite (the first three; `thermal_result` views only), quartzite and the bench planner (`instruments`) | `fluorite:<system>` | D; `surge_cases` P (`proved(bound)`) or S | K8, K62, K63, K65 |
| `ledger` (release record) | `Ledger@1` | gate | lithos CLI (`check --release`) | release builds (gate only) | `ledger@release=<selector>` | -- | K8, K33 |

`plant_terms` is a facet section of a part template (cuprite), hashed by its facet, not a carry (K8).

**Table B: base kinds (no CANON row touches them; schema in the owning specification)**

Each is a value kind, except `clock_demands` and `io_timing`, which are intent (no `computed_from`, `source` required); `computed_from` = the carries the producing build or producer read, `[]` for an authored literal (CANON K36). Rows of either table whose role is `--` are read only by the ledger and carry no `computed_from` (CANON K8).

| name | type | owner / producer | readers | id form | posture |
|---|---|---|---|---|---|
| `board_netlist` | `BoardNetlist` | cuprite elaboration; an adopted or hand file for a board not designed in cuprite | quartzite, galena, lithos-sim | `cuprite:<board>@<rev>` | D (A by hand) |
| `pin_map` | `PinMap` | cuprite | quartzite (from `board.pins(mcu:)`), galena (from `board.pins(fpga:)`) | `cuprite:<board>@<rev>` | D |
| `refdes` | `Refdes` | cuprite | people, layout | `cuprite:<board>@<rev>` | D |
| `test_access`, `bringup_plan` | `TestAccess`, `BringupPlan` | cuprite | lithos-sim, lithos CLI (bench planner) | `cuprite:<board>@<rev>` | D |
| `pcb_intent` (v0.5) | `PcbIntent` | cuprite | layout producer | `cuprite:<board>@<rev>` | D |
| `pcb_extract`, `layout_check` (v0.5) | `PcbExtract`, `LayoutCheck` | an open layout tool's extractor (producer); a closed tool through an adapter at `attested` | cuprite, hematite (`pcb_extract`, checks only) | `cuprite:<board>@<rev>` | D or X |
| `dc_op`, `ac_result` | `DcOp`, `AcResult` | feldspar SPICE pack (`feldspar-net`) | cuprite | `cuprite:<board>@<rev>.<path>` | D |
| `part_pick` | `PartPick` | picker pack | cuprite | `cuprite:<board>@<rev>.<instance>` | D |
| `build_report` | `BuildReport` | every compiler | people, `lithos check` | `<product>:<program, design, board, assembly or system>` | D |
| `rtl_netlist`, `sv`, `constraints` | per name | galena | vendor tools, lithos-sim | `galena:<top>` | D |
| `memmap`, `fsm_table`, `irq_lines` | per name | galena | quartzite | `galena:<design>` (the manifest name, not the module name `top`) | D |
| `clock_demands` | `ClockDemands` | galena | cuprite (placeholder clock parts, `generic.crystal` and `generic.ic`, cuprite 7.6) | `galena:<design>` | A |
| `io_timing` | `IoTiming` | galena | cuprite (`pcb_intent` `length_group` rows, cuprite 7.17) | `galena:<design>` | A |
| `storage_history` | `StorageHistory` | quartzite (`qz build --release`) | quartzite (`Q22203 storage_layout_changed_same_version`, `Q22204 storage_version_regressed`, `Q22205 storage_history_unlocked`, `Q48519 image_version_not_increased`), `lithos lock` | `quartzite:<program>.storage_history` | D |
| `bus_proto` | `BusProto` (a proto's `cycle` layer) | galena | quartzite (`speaks`) | `galena:<top>.<proto>` | D |
| `device_model` | `DeviceModel` (model actions, guards, reset values and invariants: the device contract) | galena | quartzite, lithos-sim (`twin(model)` peripherals) | `galena:<top>.<block>` | D |
| `synth_netlist`, `impl_result` | per name | Yosys/nextpnr (producer) or a registered adapter (`attested`); galena is the subject owner, not the exporter | galena | `galena:<design>` (seed in the request) | D or X |
| `slack_estimator_fit` | `SlackEstimatorFit` | `lithos identify` (`feldspar-stats` fit) | galena (replaces the target kit's stock depth-to-slack estimator) | `galena:kit.<family>@<version>` | D |
| `gains.*`, `lyapunov` | `mat<Q, m, n>` | feldspar control pack (`feldspar-lti`, v0.5); a hand file sealed with `lithos seal` | quartzite | `<product>:<reading const>` | D (A by hand) |
| `roots` | `Roots` | `feldspar-lti` (v0.5) or `feldspar-sym` (v1) | quartzite | `<product>:<reading const>` | D |
| `filter_coeffs` | `tf<z, ts>` | feldspar | quartzite | `<product>:<reading const>` | D |
| `generated_source` (v1) | `Source` | `feldspar-sym` | quartzite (re-checked) | `<target product>:<path>` | P |
| `electrothermal_op` (v0.5) | `ElectrothermalOp` | feldspar pack | fluorite; never cuprite | CANON K67 | D |
| `sim_image`, `sim_model`, `sim_obligations` | per name | quartzite, galena, cuprite (all three); hematite, fluorite (`sim_obligations` only) | lithos-sim | `<product>:<program or design>` | D (A by hand) |
| `counterexample`, `coverage` | per name | lithos-sim | ledger, people | as the `TestResult@2` they belong to | per level |
| `bench_procedure` | `BenchProcedure` | lithos CLI | bench runner, rig backend | `quartzite:<program>` (board revision from the program's `use` line), `cuprite:<board>@<rev>` (board-only procedure), `fluorite:<system>` (commissioning sheet) or `hematite:<assembly>` (inspection sheet); name `bench_procedure`, or `bench_procedure.<rig>` when a rig is declared | D |

A finite search that is U and T (objective plus total tie-break, bounded space) is a const recorded in the build report, not a carry; otherwise it becomes a producer `value` carry under the reading const.

Not carries (each a rule of its owner, stated here so no reader looks for one): a plant input port binding (`input u: .. from quartzite:<unit>.<handle>`, CANON K4 footnote), cuprite's per-part dissipation (`thermal_load`, inlined as `bounds.heat`, CANON K61), the board ambient band (inlined as `bounds.ambient`, CANON K61), a shaft power (cuprite's `drive_limit` row and fluorite's proof carry it, CANON K4), a net (`heartbeat`, `adc_trigger`, a fault line; CANON K4 footnote), a facet field or K9 term (`t_d_off`, `pd_skew`; inlined into the K6b row), the bitstream (a store blob, `H_bit`), the firmware image (a store blob, `H_img`), `fidelity` (a derived key), and the release record as a build input (a gate, CANON K33).

## 2.4.5 Obligations across a boundary

Two forms of cross-product obligation exist, and both close the same way: a `Proof@1` carry from the prover, joined in the ledger.

- **Keyworded rows** (`Obligation@1`, CANON K8). The keyword set is closed and owner-partitioned, nine in all: cuprite's `duty_max`, `dead_time`, `hard_fault`, `heartbeat`, `progress`, `drive_limit`, `part_temp`; hematite's `part_temp`; fluorite's `speed_sync` (CANON K1). The owner writes the row with its literals inlined, its `bounds` and its `named_carries`; the row's `expr_hash` is computed by the owner at publish (CANON K8). Absence and refutation codes are the owner's (CANON K3): absent `C53722 dead_time_unproved`, `C53808 panic_path_unproved`, `C53905 thermal_intent_unproved`, `C53723 regen_latency_unproved`, `C53724 settle_window_unproved`, `H52402 part_temp_unproved`, `F50608 speed_sync_unproved` (emitter kernel ledger join); refuted `C53701 current_sampled_early`, `C53702 regen_latency`, `C53703 dead_time_short`, `C53807 panic_path_slow`, `C53809 heartbeat_contract_unmet`, `C53904 thermal_intent_refuted`, `H52401 part_temp_refuted`, `F50607 speed_sync_refuted` (emitter the prover). A keyworded row never prints `R26301 export_unproved`.
- **Named exports**. Any other claim a product needs another product to prove is a `require <name>: <claim> proved_by <product>:<unit> [at <grade>];` in the exporter, addressed `<exporter subject>.<name>` (cuprite's `never_both`, `arbitrated_by`, `battery_life`; galena's `exclusive` and `min_gap`). It is published as an `Obligation@1` carry (role intent) whose id is that address, with `expr_hash`, `proved_by` and `at` and no `bounds` or `named_carries`; the nine-keyword closure applies to keyworded rows only. The prover reads it as an `i` carry at its `expr_hash` (13.3), writes that hash in `proves`, and an edit of the `require` changes only this carry. An `arbitrated_by` on a net is the named export `<board subject>.<net>.arbitrated_by` (decision N14-L208). Its codes are the kernel's: `R26301 export_unproved`, `R26302 export_refuted_or_undergraded`, `R26303 proof_without_export`, `R26309 proof_proposition_mismatch`.

Steps, for both forms:
1. The exporter states the obligation with `proved_by <product>:<unit>` (a keyworded row whose prover product its keyword fixes may write no clause; it then resolves `no_prover(<product>)`). The minimum grade defaults to `proved` (a proof whose only cause below `proved` is `premise` is admitted against it by the premise clause of the admit rule, chapter 4, 4.6); the exporter may lower it (`at estimated`); on a hard-limit row a lowered minimum still admits no `simulated(..)`, `attested(..)` or `unproved` result (2.4.3). A `proved_by` reference is not a `use`: a product or unit it names that is absent from the workspace is never `R26003 subject_unresolved`; the row is published and, with no proof returned for it, resolves `unproved: no_prover(<product>:<unit>)` (chapter 4, 4.6, absence).
2. The prover already `use`s the exporter's carries (the edge exists, 2.4.7) and writes `require <name>: <expr> proves <address>;` (a named export) or proves a keyworded row with the construct its specification names (a fluorite `cool:` or `hold:` row, a galena std module, a quartzite `watchdog` line). Its compiler returns a `Proof@1` under its own subject (id per CANON K1) with `proves` = the `expr_hash` of the row or export, `inputs` = the carries the stage read, and an `outcome`; a proof whose expression is not the export's proposition or its stated lowering is `R26309 proof_proposition_mismatch`, and a `proves` that matches no export is `R26303 proof_without_export`.
3. `lithos check` joins exports with proofs at the ledger: it refuses any refuted or under-graded export and any unproved one, except that in plain `check` an export or row that is `unproved: no_prover(..)` or `unproved: missing_evidence` is a `report` (CANON K3; an error under `--release`), a stale proof (`R26310 proof_stale`, CANON K32), and a `Proof@1` file in the working tree outside `.lithos/` (`R26204 proof_hand_written`, CANON K33; every `check` admits only the proofs its own proving stages returned).
4. No exporter and no product reads a `proof` carry (`R26202 product_reads_proof`); no proof reads another proof.

The two blocks below are a named export and its proof. The words are cuprite's: `push_pull` is a net type (how the net is driven), the alternative to `open_drain`; `arbitrated_by <product>` says which program keeps two of those drivers from fighting; `never_both(a, b)` is a claim that two parts' power modes are never active together, which lets the board budget the smaller load ([cuprite 7.11](../../cuprite/7_11_power_budget_by_mode.md)); `proved_by` names the product that must prove the export, and `proves <address>` is that product's proof of it.

```cuprite
board sensor_board rev b {
    net swdio: push_pull arbitrated_by quartzite:sensor_fw { u2.pa13 as swd.dio, j2.swdio }
    require exclusive_imu: never_both(u3.normal, u2.stop1) proved_by quartzite:sensor_fw;
}
```

```quartzite
use cuprite:sensor_board@b.board_netlist as board;
require imu_off_in_stop: never_both(board.u3.normal, board.u2.stop1) proves cuprite:sensor_board@b.exclusive_imu;
```

The proof is `quartzite:sensor_fw.proof.imu_off_in_stop`, `proves` = the `expr_hash` of `cuprite:sensor_board@b.exclusive_imu`.

## 2.4.6 What is checked at a boundary

A `use` is checked by the same compiler, in the same pass, with the same registered codes as a local binding; the message adds the carry's subject. Checks 4 and 5 read only carry hashes (stage 0 information) but keep their stage 2 numbers, because the `use` binding is typed at stage 2 (chapter 4, 4.11). The spine of chapter 3 applies unchanged: a carry's type is a spine type, and a cross-product mismatch is the same refusal as an in-file one.

| # | check | when | code |
|---|---|---|---|
| 1 | edge: (exporter product, reader product, name) is a route of 2.4.7 | `use` | `R26001 no_edge` (example: quartzite `use hematite:arm.rotor.dynamics#fit=2`; hematite dynamics reach quartzite only through cuprite's composed `dynamics`, CANON K4) |
| 2 | registry: kind registered (`R00803 kind_unregistered`), stored type equals the registry type and schema version | `use` | `R26002 registry_mismatch` |
| 3 | resolution: subject, `@rev` and fit pin exist; not orphaned; the fit pin is literal; one board revision per program | `use` | `R26003 subject_unresolved`, `R26332 fit_unpinned`, `R26335 rev_incoherent` |
| 4 | integrity: `self_hash` matches (catches accidental hand edits and malformed files; `self_hash` is unkeyed, so an edit that recomputes it passes: it is not authentication, chapter 10) | `use` | `R26004 carry_hand_edited`, fix-it `lithos adopt` or `lithos derive` |
| 5 | freshness: value read (recomputed `request_hash` equals stored); proof at the ledger join (CANON K32) | a read (4.8); `lithos check` | `R26005 carry_stale` (imports: one batched message, [lithos 4.11](../04_regolith/4_11_diagnostic_registry.md)); `R26310 proof_stale` |
| 6 | verification: checkers re-run; `status: failed` reports stored diagnostics | a read (4.8) | `R26006 claim_refuted` (claim, checker, witness), `R26007 carry_failed` |
| 7 | dimension, kind, domain, frame at every position the bound name reaches | each read | `R25201 dimensionless_literal` for a bare literal, `R25301 kind_mismatch` to `R25312 impedance_band_mismatch` for kind, domain and frame; a dimension mismatch is the type spine's ordinary mismatch, with no separate code (decision Q286) |
| 8 | band: `at rss` over a carry source without a distribution; a `Stat` where a bound is required; `rss` on a `hard_limit` | each claim | `R25409 stat_without_distribution`, `R25408 rss_kink`, `R25407 rss_on_hard_limit` |
| 9 | case space: a carry `over S` read where the reader is quantified over a different set, and some element of the reader's set gets no writer case or gets two that disagree (by `cases`, or in fluorite by a state's mapping) | each read | `R26101 case_space_unmapped` |
| 10 | role: an intent carry reads a `use`d name; a product reads a proof; an exporter reads its own value; a proof written by hand | declaration | `R26201 intent_reads_use`, `R26202 product_reads_proof`, `R26203 exporter_reads_own_value`; `R26204 proof_hand_written` is raised by `lithos check` alone, by a tree scan (CANON K33) |
| 11 | cycle among carry ids over `computed_from` (CANON K36); a value carry with no `computed_from` | `lithos check` | `R26205 carry_cycle`, `R26337 computed_from_missing` |
| 12 | ledger: export unproved, refuted, or graded below its `at` posture and not admitted by the `assumed` row of the chapter 4, 4.6 grade table (a hard-limit row also refuses `simulated(..)`, `attested(..)` and `unproved`, 2.4.3); under `--release`, an inline claim row the admit rule refuses; a `proves` with no matching export; a proof whose expression is not the export's proposition or stated lowering | `lithos check` | keyworded rows: the owner's codes (2.4.5, CANON K3); named exports: `R26301 export_unproved`, `R26302 export_refuted_or_undergraded`, `R26303 proof_without_export`, `R26309 proof_proposition_mismatch` |

A reader that authors a field of a fact it reads is refused by the owner's restatement code, emitted by the reader: `C53706 sense_fact_restated`, `C53710 driver_setting_restated` (CANON K3), `C53901 plant_restates_foreign` (CANON K64), `F51102 limit_restated`; a hematite proof position reading `thermal_result` or `fea_result` is `H51101 fea_in_proof` (CANON K62).

```fluorite
use cuprite:esc_a@r1.part_temp as ta;               // Obligation@1 rows with bounds.heat per power_mode
use hematite:esc_box.conductances as k_mech;           // Conductances@1

system esc_cooling {
    let g: Band<K/W> = k_mech.q0_to_base.g;
    // refused at use of hematite:esc_box.conductances: dimension W/K where K/W is required (the type spine's
    // dimension mismatch, decision Q286); write 1 / k_mech.q0_to_base.g
}
```

```quartzite
use cuprite:arm_drive.arm.dynamics#fit=1 as plant;    // Dynamics@1, composed by cuprite
let y = filter(plant.tf)(imu_rate);
// R25305 tf_domain_mismatch at use of cuprite:arm_drive.arm.dynamics#fit=1: tf<s> applied to
// sampled<ts: 1ms, [rad/s]>; write plant.tf.to(z, ts: 1ms, .zoh)
```

## 2.4.7 Edge table

This table presents CANON K4 (rows marked K4; K43 points to its hematite and fluorite rows) together with the base routes no CANON row touches (rows marked base). CANON K4 is binding for every K4 row, its conditions and its footnotes; a row marked base follows the same rules. A route not in this table does not exist (`R26001 no_edge`); a new need prefers a new field of a kind already routed between the two products (a schema bump); a new name needs a new row here and in CANON K4 (a decision row); producer results reach their requester by row 48 and need no new row. Edge rows are product routes, not edges of the cycle graph (CANON K36). Where a row has a configuration condition, exactly one writer of each carry is live per configuration (CANON K4, K2).

Hash and staleness legend (cited, never restated):
- **hv**: K8 hash rule; `computed_from` per the K8 row of the kind (K36); stale when the recomputed `request_hash` differs (check 5).
- **hb**: base kind: K8 hash rule; `computed_from` = the carries the producing build read (K36).
- **hi**: `Obligation@1` (or `Plant@1`): K8 hash; `expr_hash` and `bounds` per K8; a change republishes the row, and the same `check` re-derives every proof on it (K32 (a)).
- **hp**: `Proof@1`: K8 hash; `request_hash` per K32; stale per K32; re-derived by every `check` (K33).

Intra-product and tool-only kinds have no cross-product edge and no row here; their producer and readers are in their 2.4.4 row: `capability_proposal`, `rtl_netlist`, `constraints`, `synth_netlist`, `impl_result`, `lyapunov`, `generated_source`, `electrothermal_op`, `counterexample`, `coverage`.

| # | producer -> consumer | carry or obligation (schema) | role | condition / tier | CANON | hash |
|---|---|---|---|---|---|---|
| 1 | regolith -> every product | kernel library (not a carry) | -- | -- | K5 | -- |
| 2 | cuprite -> quartzite, galena | `board_netlist`, `pin_map` (base); the `silicon_rev` case axis | v | -- | base | hb |
| 3 | cuprite -> quartzite, galena | `power_modes` (`PowerModes@1`) | v | -- | K4 | hv |
| 4 | cuprite -> quartzite, lithos-sim | `supply_event` (`SupplyEvent@1`) | v | galena has no reader | K4 | hv |
| 5 | cuprite -> quartzite, galena | `sense_chain.<name>` (`SenseChain@1`), `board.<chain>.duty_max_allowed` (`DutyMaxAllowed@1`), `board.<part>.driver_config` (`DriverConfig@1`) | v | -- | K2, K3, K4 | hv |
| 6 | cuprite -> quartzite | `require duty_max <= ..` (`Obligation@1`) | i | PWM is an MCU timer | K2, K4 | hi |
| 7 | cuprite -> galena | `require duty_max <= ..` (`Obligation@1`) | i | PWM is RTL | K2, K4 | hi |
| 8 | cuprite -> quartzite, galena | `dead_time` row per bridge (`Obligation@1`, derived) | i | proved by the K6a commit owner | K4, K6 | hi |
| 9 | cuprite -> quartzite / galena | `hard_fault` row (CU-B2 row 1, `Obligation@1`) | i | to the bridge's K6a commit owner | K4, K37 | hi |
| 10 | cuprite -> quartzite, galena | `heartbeat` row (CU-B2 row 2, `Obligation@1`) | i | when row 2 is due; galena reads its two bounds | K4, K37 | hi |
| 11 | cuprite -> quartzite | `progress <name>` row (H14, `Obligation@1`) | i | -- | K4 | hi |
| 12 | cuprite -> quartzite, lithos-sim | `plant.<name>` (`Plant@1`) | i | -- | K4 | hi |
| 13 | cuprite -> galena | `plant.<name>` (`Plant@1`), read through the regolith `discrete_plant` view | i | read-only | K4 | hi |
| 14 | cuprite -> quartzite, lithos-sim | `dynamics.<name>` (`Dynamics@1`) | v | -- | K4 | hv |
| 15 | hematite, fluorite -> cuprite | `dynamics` (`Dynamics@1`), composed by name, pinned | v | -- | K4, K44, K64 | hv |
| 16 | quartzite -> cuprite | `t_dead_ctl`, `t_after_valley` (`Register@1`) | v | PWM is an MCU timer | K2, K4, K6 | hv |
| 17 | galena -> cuprite | `t_dead_ctl`, `t_after_valley` (`Register@1`) | v | PWM is RTL | K2, K4, K6 | hv |
| 18 | quartzite -> cuprite | `t_sample` (`Register@1`) | v | chain with a window row, MCU ADC | K2, K4 | hv |
| 19 | galena -> cuprite, quartzite | `t_sample` (`Register@1`) | v | chain with a window row, RTL ADC (to quartzite when PWM is an MCU timer) | K2, K4 | hv |
| 20 | quartzite / galena -> cuprite | `regset.<part>` (`RegisterSet@1`) | v | the SPI master's owner | K4 | hv |
| 21 | quartzite -> cuprite | proofs `settle_window`, `dead_time`, `panic_path` | p | PWM is an MCU timer | K2, K4, K6, K37 | hp |
| 22 | galena -> cuprite | proofs `settle_window`, `dead_time`, `panic_path` | p | PWM is RTL | K2, K4, K6, K37 | hp |
| 23 | quartzite -> cuprite | proof `heartbeat_ceases` | p | when row 2 is due | K4, K37 | hp |
| 24 | quartzite -> cuprite | proof `regen_latency` on the H14 `progress` row | p | -- | K4 | hp |
| 25 | quartzite, galena -> cuprite | proofs of named exports (`never_both`, `arbitrated_by`, `battery_life`, `exclusive`) | p | -- | base | hp |
| 26 | galena -> quartzite | `regmap` (field `commit_owner`) | v | -- | K4, K6 | hv |
| 27 | galena -> quartzite | `memmap`, `fsm_table`, `irq_lines`, `bus_proto`, `device_model`, finite-search results | v | -- | base | hb |
| 28 | galena -> cuprite, quartzite | `interface` (`Interface@1`; never pins; quartzite reads it read-only) | v | -- | K4, K8 (cuprite); base (quartzite) | hv |
| 29 | galena -> cuprite | `clock_demands`, `io_timing` | i | intent carries with no `expr_hash`: hashed by the K8 rule over `canonical_body`, no `computed_from`, no K36 in-edge | K4 | hi (no `expr_hash`) |
| 30 | lithos identify -> cuprite, hematite, fluorite | `fit` (`Fit@1`) on plants; on `dynamics` and `joint`; on element, edge and pump `dynamics` | v | -- | K4, K8 | hv |
| 31 | lithos identify -> galena | `slack_estimator_fit` | v | -- | base | hb |
| 32 | cuprite -> hematite | `board_mech` (`BoardMech@1`, id `cuprite:<board>@<rev>.board_mech`) | v | authored `mech { }` block in v0; layout-derived in v0.5 | K4, K44 | hv |
| 33 | cuprite -> hematite | `cable_mech` (`CableMech@1`), `system_mech` (`SystemMech@1`) | v | -- | K4, K44 | hv |
| 34 | cuprite, producer -> hematite | `pcb_extract` | v | v0.5; checks only | base | hb |
| 35 | hematite -> cuprite | `mech_intent` (`MechIntent@1`) | v | a record in v0; cuprite reads it from v0.5 | K4, K44 | hv |
| 36 | hematite -> fluorite | `conductances` (`Conductances@1`) | v | -- | K4, K44, K62 | hv |
| 37 | hematite -> fluorite | `mass_props` (`MassProps@1`) | v | -- | K4, K41, K62 | hv |
| 38 | hematite -> fluorite | `part_temp.<part>` (`Obligation@1`) | i | `proved_by fluorite:<system>` | K4, K45 | hi |
| 39 | fluorite -> hematite | proof `thermal_intent` on each `part_temp` row | p | -- | K4, K45, K62 | hp |
| 40 | fluorite -> hematite | `surge_cases` (`SurgeCases@1`), `pressure_envelope` (`PressureEnvelope@1`) | v | load cases, never recomputed | K4, K62, K63 | hv |
| 41 | fluorite -> hematite | `thermal_result` (`ThermalResult@1`) | v | views only | K4, K62, K63 | hv |
| 42 | cuprite -> fluorite | `drive_limit.<port>`, `part_temp.<part>` (`Obligation@1`, `bounds` per K61) | i | proved by fluorite (`proved_by fluorite:<system>`, or no clause) | K4, K61 | hi |
| 43 | fluorite -> cuprite | proof `thermal_intent`, one per `drive_limit` / `part_temp` row | p | the only fluorite -> cuprite proof route | K4, K61 | hp |
| 44 | fluorite -> quartzite | `instruments` (`Instruments@1`) | v | -- | K4, K65 | hv |
| 45 | fluorite -> quartzite | `speed_sync` (`Obligation@1`) | i | `proved_by quartzite:<program>` | K4, K65 | hi |
| 46 | quartzite -> fluorite | proof `speed_sync` | p | -- | K4, K65 | hp |
| 47 | feldspar -> fluorite | `property_envelope` (`PropertyEnvelope@1`), `network_op` (`NetworkOp@1`), `trace` (`Trace@1`), `cfd_result` (`CfdResult@1`) | v | -- | K4, K66, K67, K68 | hv; hb (`cfd_result`) |
| 48 | feldspar -> its requester | producer results (`dc_op`, `ac_result`, `part_pick`, `gains.*`, `roots`, `filter_coeffs`, `body`, `mass_props`, `fea_result`, `tol_result`, `allocation`, ..) | v | per pack tier | K40, K41; base | hv / hb |
| 49 | quartzite, galena, cuprite -> lithos-sim | `sim_image`, `sim_model`, `sim_obligations`; cuprite also `board_netlist`, `test_access`, `bringup_plan` | v | -- | base | hb |
| 50 | hematite, fluorite -> lithos-sim | `sim_obligations` | v | -- | base | hb |
| 51 | galena -> lithos-sim | `device_model` (`twin(model)` peripherals); the emitted SV and, from v0.5, the galena IR (per run form, galena 6.9) | v | galena IR backend (`sim`) v0.5 | base | hb |
| 52 | cuprite -> lithos CLI | `test_access`, `bringup_plan` (the bench planner reads them) | v | -- | base | hb |
| 53 | hematite -> lithos CLI | `inspection_plan` (`InspectionPlan@1`) | v | -- | K8 | hv |
| 54 | fluorite -> lithos CLI | `instruments`, demand rows (the commissioning sheet) | v | -- | K65; base | hv |
| 55 | cuprite -> layout producer -> cuprite | `pcb_intent` out; `layout_check` back | v | v0.5 | base | hb |
| 56 | lithos CLI -> bench runner | `bench_procedure` (cuprite, fluorite and hematite forms) | v | -- | base | hb |
| 57 | bench runner -> lithos CLI, `identify`, every product whose test `conforms` against it | bench `TestResult@2`, `Trace@1` (measured, signed) | v | -- | K8, K12 | hv |
| 58 | every compiler -> lithos CLI | `build_report` (v), every proof (p) | v, p | -- | base; K8 | hb; hp |
| 59 | lithos CLI -> every compiler (release builds) | `ledger@release=<selector>` (`Ledger@1`) | gate | the only gate edge; excluded from the K36 graph and from every `request_hash` | K8, K33 | -- |

Routes that do not exist (CANON K4 "Deleted" list and the product specifications): no shaft-power value from fluorite to cuprite (the `drive_limit` row and its proof replace it); no dissipation carry from cuprite to fluorite or hematite (`bounds.heat` of `part_temp`); no `hematite -> quartzite` or `fluorite -> quartzite` `dynamics` (cuprite composes and republishes); no `galena -> quartzite` `commit_owner` carry (a `regmap` field); no `bitstream_ref` (the bitstream is a blob, `H_bit`); no route that reads a quartzite mode.

Direction rules that follow: quartzite owns the word `mode` and the joint reachability check over firmware mode x hardware phase; galena never imports a mode; cuprite defines which power modes exist and never imports a quartzite mode (a quartzite mode's `power` clause names a cuprite `power_mode`); fluorite events, states and speed are fluorite case axes and fluorite never reads a quartzite mode (CANON K71). Physical nets are not routes: `adc_trigger`, `heartbeat` and fault lines are cuprite nets, and each pin owner binds its pin to the same net name (CANON K4 footnote). The paired routes (cuprite and fluorite, hematite and fluorite, cuprite and hematite) stay acyclic in the CANON K36 graph: cuprite -> fluorite carries intents only, and fluorite's only value to cuprite (pump `dynamics`) names no cuprite carry in its `computed_from` (CANON K64).
