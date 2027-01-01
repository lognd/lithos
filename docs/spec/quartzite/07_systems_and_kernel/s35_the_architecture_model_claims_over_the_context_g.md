# 35. The architecture model: claims over the context graph

Status: current

Up: [07_systems_and_kernel](README.md). Prev: [34](s34_lti_systems_s_domain_z_domain_realization_certif/00_intro.md). Next: [36](s36_the_engineering_kernel_regolith/00_36_the_engineering_kernel_regolith.md).

## 35.1 Derived, not declared

The context graph (29.2) is a complete architecture model of the program: contexts (nodes), their resources and shared objects (owned things), arrows and lock edges (flows), levels and budgets (timing). It is **derived** from `run` lines, arrows and parameter lists, so it cannot drift from the code. A declared model (such as the `.grmb` design model of grimble, github.com/lognd/frob) is what a codebase needs when its graph cannot be derived; quartzite needs none and depends on no such tool. Statements about the graph are ordinary claims:

- **Query sets.** Quartzite registers the sets `contexts registers pins ports arrows modes shared protos` with the one query form of the family (`select`, [syntax 3.6, Queries](../../lithos/03_syntax/README.md); evaluated by the regolith query engine). Port predicates: `readers(p)`, `writer(p)`, `age(p)` (the data age of 21.5) and `p.live_in(m)`. Context predicates: `may_overlap(c)`, `preempts(c)`, `utilization` (inside a `select`, the candidate's; written outside one, the program total over every context, the sum G8 bounds), `c.live_in(m)` and `c.reaches(d)`: true when a path runs from context `c` to context `d` through arrows, through a write by one context to a `shared` object the next reads, or through a `hold`. Resource predicate: `owner(r)`, the context that owns resource `r` (the owner column of `qz show hw`).
- **Claims** are named `require`s over these sets (the architectural statements a reviewer wants to see written down), checked at stage 3 and listed in the report with outcome `proved`, `refuted(<witness path>)` or `unproved: <what>`; a refuted one is `Q26201 require_refuted` naming the path:

```quartzite
require console_isolated: not console.reaches(motor);                 // no path of arrows, shared writes or holds from console to motor
require imu_feeds_attitude: imu.reaches(attitude);
require batt_fresh: age(shutdown.batt_mv) <= 2s;                      // 21.5
require cpu_headroom: utilization <= 70%;
require tim1_owned: owner(board.tim1) == attitude;
require no_direct_arrow: (select a in arrows where a.from == console and a.to == motor).empty();
```

  The intrinsics `graph.noflow`, `graph.reach`, `graph.age`, `graph.bound`, `graph.owner` and `const assert` over them are retired spellings: `Q10349 graph_query_retired`, with a fix-it that writes the equivalent `require`.
- **Named arrows** (`as name`, 22.2) exist so claims, `explain` output and the report can refer to a flow by name.
- **Contracts with versions.** Persistent layouts and IPC messages (systems profile) carry `version n compat backward|forward|full|none` and a `migrate` (25); the `build_report` carry records each contract's digest (27.6).
- **Waivers.** An architectural claim is relaxed only by `assume(slug, because: "..", expires: "..")` or the clause form `assumed(..)` (27.4).
- **Labels.** The two-point labels `secret` and `Untrusted` are the label system in v0 and v0.5: the two cases cover the incident corpus. A data-label lattice with per-node clearance is a later-tier typing rule, admitted only with a card that pays for it.

Trust levels and capability grants (`may fs.read at ..`) have no counterpart because rule 11 is capability-by-construction: a context's parameter list *is* its grant set, inferred rather than declared; a claim that a context does not reach a resource is `not c.reaches(owner(r))`.

## 35.2 What UML and its descendants contribute

UML's boxes survive where they bind to code and die where they are pictures (Fowler's sketch-vs-blueprint distinction). The parts that bind:

- **Harel statecharts** (hierarchy, entry/exit actions, orthogonal regions, history) are the right model for reactive firmware (Samek's QP, the active-object pattern). Quartzite's `task` with `await` is a sequential state machine for free; the reactive case is `enum State` plus an exhaustive `match (state, event)`, which is a flat statechart with the "every state handles every event or says it ignores it" check already a typing rule. Hierarchy and entry/exit actions are not provided in v0; the flat form is the only one (a keyword is paid for only by a check).
- **Composite structure diagrams** (parts, ports, connectors with provided and required interfaces): a task's parameter list is its required-interface ports, the `run` line is the connector, the profile's handle types are the provided interfaces. The vocabulary ("port", "connector") is worth using in the documentation because it is what systems engineers already have.
- **Timing diagrams** (UML 2) and **sequence diagrams**: the former is exactly the `event`/`within d after e`/mask vocabulary; the latter is the bring-up plan and protocol typestates.
- **Deployment diagrams**: the `runtime` block and `#[place]`.
- **OCL constraints**: `requires(cond)` and `require` claims.
- **MARTE** (UML profile for real-time embedded) is the closest ancestor of the `run` line: its `SaStep` carries period, deadline, WCET and priority; its `SaEndToEndFlow` is 21.5's data age; its `HwResource` model is the profile; its value language (VSL) writes quantities with units and tolerances, which the kernel does. MARTE's failure was being a UML profile; its vocabulary is sound.
- **SysML v2** is text-first (`part def`, `port def`, `flow`, `requirement`, `constraint`): the precedent that a textual systems model is what engineers will actually keep in version control.

## 35.3 Card

**B35.1 -- the architecture that existed only in a slide.** *(no mined commit; rule from 35.1; every project with a block diagram that the code stopped matching.)*

C: a block diagram says the UART logger cannot reach the motor; a shared `debug_level` global added for a field fix is written by the logger task and read by the motor task's fault handler.
Quartzite: `require logger_isolated: not logger.reaches(motor);` -- `Q26201 require_refuted`: "refuted: logger -> shared debug_level -> motor_fault (added in motor.qz:41)".
Why: the diagram is derived from the code, the claim is a line of code, and the refutation names the path.

## 35.4 Relations: the release rung (v0) and the controller model (v0.5)

The fidelity ladder (levels `sim | twin | bench`, backends, posture, `fidelity=`, b2b, capture and replay, `hil_debt`) is section 28; this section fixes the relation words quartzite authors. Shared rules: CANON K1 (subjects and `#fit=`), K5 (transfer grade), K7, K9-K12 (bands, retire), K18 (quartzite rungs v0), K34 (term grammar).

**v0 surface** (CANON K18). Quartzite v0 has no declared controller model: the program is the spec-bearing unit. Authored in v0:
- plant pins: `plant drive = cuprite:esc_a.drive_a#fit=2;` (K1). An unpinned read is `R26332 fit_unpinned`; an edit to a pinned plant that keeps its `#fit` while its semantic hash changes is `R26333 plant_edit_same_fit` (K7).
- `unmodelled <ident> { .. }` term sets (K34). A set declared inside a `task` body is owned by that task and its terms are cited `quartzite:<program>.<task>.terms.<ident>` (cuprite cites `quartzite:esc.regen.terms.detect`); a file-level set is cited `quartzite:<program>.<set>.<ident>`.
- `require <name>: <pred> observe [..]` (the observables a claim reads, for transfer).
- Observable names resolve against the program's plant pins, as the head of appendix G.1 and lithos 14.5.4 state (decision N14-Q285): only where a claim, an `unmodelled` term or a test expectation asks for an observable (`observe [..]`, `on <obs>`, the operands of the predicate); a program name is looked up first in a predicate, and a name both scopes hold is written `<pin>.<observable>`. The names are the `interface` and `inputs` fields of `Plant@1` (cuprite 7.17). Where no `Plant@1` carry is present the names are not resolved and no `R20201 name_unresolved` is raised (29.5.5); with the carry present an unknown observable is `R20201 name_unresolved`.
- `progress <name>: on <obs> within <d> [when <cond>]`, a claim kind (K34). It does not transfer across rungs in v0 (`R26325 claim_not_transferable`, note "v0.5"); `R26322 progress_missing` is not emitted for quartzite in v0.
- `variant release within(<eps ident>)`: the only quartzite rung; it reads "the release image refines the host build within eps". The terms of `rel_eps` are exactly the assumptions A1a-A7 of section 39, each a named `unmodelled` term with a band and a `retire:` level (39; CANON K9). An eps with no `unmodelled` term behind it is `R26324 eps_unaccounted`; a release run outside the eps is `Q44302 release_eps_breach`.
- Quartzite v0 subjects carry no `side` clause. Plants are authored by their product owner (cuprite drives, fluorite flow, hematite mechanisms) and only read here through `plant` pins; quartzite has no plant declaration form.

The ladder is derived, never authored: `lithos check --ladder` groups results by `fidelity` and prints transfers (K5 G1), residuals and `hil_debt` (K35).

**v0.5 surface** (modes only). Added words: `model`, `impl <program> refines <model>`, `interface O`, `loop:`, `invariant`, and quartzite `progress` relations. Grammar:

```
model_decl     := "model" ident "side" "controller" "{" model_item* "}"   // quartzite admits side controller only
model_item     := "interface" "O" "=" "[" observable ("," observable)* "]" ";"
                | "modes" "{" mode_edge* "}"
                | "loop" ident ":" tf_type "=" expr ";"           // tf<z, ts: d> per 34.1
                | "invariant" expr ";"
                | unmodelled_decl                                // CANON K34
                | "valid" box ";"
// term, term_kind, band_expr, retire_level, eps_ref, relation_decl: CANON K34
```

Semantics:
- `impl <program> refines <model>`: every universal safety claim of the model on observables in `O` transfers to the program. The checker's outcome is a `Refines@2` row with `obligations` and `residuals`; a counterexample is `Q44301 refines_counterexample`; a mode of the model no program path reaches is `Q44303 model_mode_unreachable`. Both codes are reserved in v0 and emitted from v0.5.
- Direction: a `side controller` model may only be refined by a program; a `side plant` model is authored by its product owner and only read here (`R26320 relation_direction`).
- `eventually` and `until` claims transfer in v0.5 only when every controller relation carries `progress` (`R26322 progress_missing`). Statistical and resource claims never transfer (`R26325 claim_not_transferable`).
- Structure inside a `#fit` chain is fixed; a new structure is a new subject plus an `encloses` row (`R26329 structure_change_in_fit_chain`).

Every `R` code above is emitted by the kernel at relation check (CANON K3, K30); its conformance case is a kernel case.
