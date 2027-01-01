Up: [lithos](../00_README.md) | Prev: [3. Syntax](../03_syntax/README.md) | Next: [4.1 Role and limits](4_1_role_and_limits.md)

# 4. regolith: the shared kernel

Status: current

**In one paragraph.** regolith is the one library every lithos front end links ("kernel" here means this shared base, not an operating-system or RTOS kernel: it is not a scheduler; the task scheduler is quartzite's runtime, [quartzite s20](../../quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md)): the number model, the lexer and unit table, the dimension and kind lattice, the affine uncertainty engine with its two bounds, the type spine checks, the obligation spine with the ledger join, the pinned numeric profile, the carry format and its hashes, the symbolic toolbox (equations of motion from a Lagrangian or Hamiltonian, linearisation with a residual bound), the s- and z-domain transforms, the checkers, the record schemas, the scenario core, the RNG, the diagnostic registry and the `std.control` specification. It owns meaning, never data: it ships no numbers, no front end and no `main`, and it never runs a producer. If two products could disagree on a value that enters a proof, the routine that computes it lives here.

**What this chapter is for an implementer.** regolith is a set of Rust crates (`regolith-<module>`, one Cargo workspace, MIT). Sections 4.2 to 4.9 state the kernel's rules; section 4.10 is the module inventory: for every crate its responsibility, its public API shape (the interface contract `IC-<module>`), its invariants, the CANON rows it implements and its tier (v0, v0.5, later). Section 4.11 is the diagnostic registry; 4.12 is the `std.control` specification CANON K28 places here.

**CANON wins.** The binding shared rules are [CANON](../registry/CANON.md) K1-K48, K60-K72 and K80, cited `CANON Kn` and never restated. This chapter says which kernel crate implements each row and what its API looks like; where a sentence here and a CANON row disagree, the CANON row is the rule and the sentence is a defect. Codes are written `<code> <slug>`, never bare.

New to the kernel? Read 4.2 and its table of exact, interval and band values, then 4.4 for the two bounds; 4.6 says how a claim gets its outcome and grade, with the grade function, the method-grade rule, the leaf classes and the posture lattice in [2.4.3](../02_boundaries/2_4_interface_catalogue.md); 4.10 is the interface list. The rest is reference.

**Where to start building.** 4.10 lists interfaces, not an order. The order is the work breakdown ([14.3](../14_implementation_plan/14_3_work_breakdown.md)) over the layers of [14.2](../14_implementation_plan/14_2_dependency_dag_and_layers.md): tasks with no frozen shape to wait for start first (T07 `regolith-diag`, T16a `lithos-protocol` records, T01 `regolith-num`), and every other task starts when the shapes it names are frozen (decision N14-L219).

**Terms used before their definition** (the [GLOSSARY](../../GLOSSARY.md) is the full list):

| Term | Meaning here | Defined in |
|---|---|---|
| posture | where a value's evidence sits (`proved`, `model_derived`, `statistical(..)`, `attested(..)`, `authored`, ..) | [2.4.3](../02_boundaries/2_4_interface_catalogue.md) |
| grade, leaf, leaf class | a row's grade is computed from the grades of its leaves (the inputs a proof read), each leaf carrying a class (`authored`, `measured`, `premise`, ..) | [2.4.3](../02_boundaries/2_4_interface_catalogue.md), 4.6 |
| premise | an unmodelled term that cannot be retired (destructive, one-shot, unsafe to excite, unobservable) | 4.6, CANON K10 |
| case set | the cases (corners, modes, temperatures) a claim must hold at | 4.6 |
| `hard_limit` | a schema flag on a field (an absolute maximum rating, a strength): such rows are checked at `wc` only | 4.4 |
| A1a-A7, A6 term | the unmodelled-term families of CANON K9 (A6: numerics, target float and fixed-point error) | CANON K9 |
| rung, gate edge | a level of a refinement chain (a claim transfers between rungs) and the release-gating edge | CANON K5, K33 |
| `H_phys` | the physical-identity hash of a board revision, which a fit is bound to | cuprite 7.12 |
| `Plant@1`, `Fit@1` | carry kinds (name and schema version) of the kind registry | 4.8, CANON K8 |
| serial | one physical unit under test; fits need `min_serials` of them | CANON K17 |
| N14-Lnnn, U-Dnn, Qnnn | decision rows | [DECISIONS](../../DECISIONS.md) |
| Tnn | a task of the work breakdown | [14.3](../14_implementation_plan/14_3_work_breakdown.md) |

| Section | File | What it holds |
|---|---|---|
| 4.1 | [Role and limits](4_1_role_and_limits.md) | what regolith owns and never does; the three ways a product extends it |
| 4.2 | [Number model](4_2_number_model.md) | exact `p/q * pi^k`, intervals, bands, dyadic rounding, producer floats, target floats |
| 4.3 | [Units, dimensions and the kind lattice](4_3_units_dimensions_and_kinds.md) | the one unit table (`regolith::units`, CANON K22), dimension vectors, kind families, conversion rules |
| 4.4 | [The affine engine and the two bounds](4_4_affine_engine_and_two_bounds.md) | `Band<Q>`, sources, propagation, accessors, distributions, `at wc` / `at rss` / `at q`, narrowing (CANON K5 E1) |
| 4.5 | [The type spine](4_5_type_spine.md) | representation x dimension x kind x domain x frame x band, plus shape |
| 4.6 | [The obligation spine](4_6_obligation_spine.md) | claims, outcomes, the grade lattice, waivers, the ledger join, unmodelled terms, transfer grade, staleness, re-derivation, cycle check, `hil_debt` |
| 4.7 | [The numeric profile](4_7_numeric_profile.md) | the U+T criterion, profile v1 members and constants, the bit-identity gate, producers, external evidence adapters |
| 4.8 | [Carries: file, hashes, lifecycle](4_8_carries.md) | the `.lart` file, the four hash names, `canonical_body`, origin, status, lock, signing, store |
| 4.9 | [Kernel libraries](4_9_kernel_libraries.md) | `network<kind>`, `lti` and the transforms, `sym`, checkers, `time`, `structured`, `sched`, record schemas, capability rows, queries, protocols, scenario core, RNG |
| 4.10 | [Module inventory](4_10_module_inventory.md) | every crate: responsibility, interface contract, invariants, CANON rows, tier; build layers |
| 4.11 | [The diagnostic registry](4_11_diagnostic_registry.md) | code format, entries, levels, slugs, the kernel `R` block and the shared product and tool entries |
| 4.12 | [`std.control` specification](4_12_std_control.md) | `PidCfg`, `PidState`, `clamp`, `back_calc`, `rate_limit`, `limiter`, `SatFace` (CANON K28) |

**Tiers in one table.** Every kernel item is in exactly one tier; 4.10 gives the tier per crate and per function.

| Tier | Kernel contents |
|---|---|
| v0 (toolchain 0.1) | number model; units and kinds; type spine; affine engine with `.wc`, `.stat`, `.sens`, `.q` over the closed distribution set; carry format, the four hashes, the kind registry, the store; obligation spine, ledger join, staleness (CANON K32), re-derivation in every `check` (K33), cycle check (K36), `hil_debt` (K35); numeric profile v1 and its bit-identity gate; checkers except Krawczyk and root isolation; `network<kind>` with exact `net.tf` and capped PWL; `lti` with discretisation, the total certificates and the radix-2 interval DFT; `sym` (canonical form, exact derivatives, guarded rewrites, Euler-Lagrange, Hamilton and Legendre derivation, first-order reduction, linearisation with a residual bound); `time`, `structured`, `sched`, `query`, `proto`, `wave`; record schemas and capability rows; scenario core; RNG; diagnostic registry and printer; the `std.control` specification |
| v0.5 (toolchain 0.2 and 0.3) | the Krawczyk and root-isolation checkers (4.9); real root isolation in the profile (so `root_of(p, i)` evaluates inline and `.poles()`, `.zeros()` are views); Bluestein DFT for any `N`; bilateral Laplace and DTFT objects beyond the table pairs; the `cond(A) <= k` producer that lets quartzite `pinv` prove its domain; the k-induction producer that closes commit coherence at `retire: proof` (CANON K25); external evidence adapters (`[adapters.<id>]`, `derived adapter.<id>(..)`); `regolith-lsp` embedded per product binary |
| later | profile bumps as further routines pass the gate; an output-invisible on-disk compiler cache (decision Q24: in-memory only until then); parameter-dependent Lyapunov and polyhedral invariant-set checkers behind the existing certificate signatures; a front end over `sym` (no REPL is specified) |

Products named in this chapter: quartzite (firmware, [spec](../../quartzite/README.md)), galena (FPGA logic, [spec](../../galena/README.md)), cuprite (boards, [spec](../../cuprite/README.md)), hematite (mechanics, [spec](../../hematite/README.md)), fluorite (fluids and thermal, [spec](../../fluorite/README.md)), the `lithos` CLI and magnetite ([10. Tools](../10_tools/README.md)), lithos-sim and the test levels ([11. Testing](../11_testing/README.md)), the compiler pipeline ([13. Compiler](../13_compiler/README.md)), the repository and work breakdown ([implementation plan](../14_implementation_plan/README.md)).
