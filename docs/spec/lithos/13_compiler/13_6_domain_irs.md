Up: [13. Compiler architecture](README.md) | Prev: [13.5 Stage 2: the typed IR and the type spine](13_5_stage_2_typed_ir.md) | Next: [13.7 The claim IR and the obligation graph](13_7_claim_ir.md)

# 13.6 Domain IRs

Status: current

A domain IR is a product's own structure, built from the TIR and annotated with TIR types. It is where a product's stage 3 to 9 codes live. regolith defines none of them and never grows a feature for one product (a regolith function must name two callers, [lithos 4.1](../04_regolith/4_1_role_and_limits.md)). What every domain IR shares is the interface below.

| Product | Domain IRs (code stage) | Normative? | Specification |
|---|---|---|---|
| quartzite | context graph (3), QMIR ownership CFG with error and cancel edges (4), HAIR hardware-access script (5), LIR in SSA with block parameters (6; the contract `LIR@1`), select and encode `LIR@1 -> Obj@1` (7), first-party link (8), binary verifier (9) | the stage table and its codes; the IR shapes are guidance | [quartzite s29](../../quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/00_29_compiler_pipeline_stages_what_each_ir_feels_l.md) |
| galena | the galena IR: names, kinds, types and parameters (2); domains, resets, crossings, events, commit groups (3); state machines (4); structural timing and I/O (5); requirements, tests, memories, ranges, solver lowering (6); refinement, intent, register maps, profiles, safe off, prover roles (7); implementation result (8); target kit and constraints (9); SystemVerilog emitted as a derived view with a source map | the IR semantic is normative from v0: the cycle behaviour of a design is what the IR says, and every engine answers to it | [galena 6.9](../../galena/6_9_build_report_and_ledger.md), [galena 6.13](../../galena/6_13_diagnostics.md) |
| cuprite | the canonical flat netlist, elaborated with no search and no choice; ERC rows and board publish checks over it; the plant composer; all rules at stage 5 | the netlist is the `board_netlist` carry | [cuprite 7.3](../../cuprite/7_3_board_model.md), [cuprite 7.18](../../cuprite/7_18_diagnostics.md) |
| hematite | the skeleton DAG of datums, frames and poses (built in one pass in exact arithmetic, no constraint solver), and the mate graph whose queries are stacks, load paths and heat paths; all rules at stage 5 | the graphs are guidance; the stale set rule is normative ([hematite 5.8](../../hematite/HEMATITE_SPEC.md)) | [hematite 3, 4.4, 5](../../hematite/HEMATITE_SPEC.md) |
| fluorite | the boundary record and case space; the flownet graph (chain to nodes, splits, joins, elevation) and the thermal net graph (sources expanded from obligation sets, hematite path nodes, edges); demand refinement; all rules at stage 5 | guidance; the thermal-net soundness rules are CANON K70 | [fluorite 2, 3](../../fluorite/FLUORITE_SPEC.md), [fluorite 11.1](../../fluorite/FLUORITE_SPEC_part3.md) |

| Interface rule | Statement |
|---|---|
| Typed nodes | every domain IR value keeps its TIR spine type; a domain IR never retypes a value (13.2, forward-only) |
| Spans | every domain IR node keeps the span of the source item it came from, so a domain code points at source |
| Claims out | a domain IR exposes each check's quantity as an affine form over named TIR sources, which is what the claim IR evaluates (13.7) |
| Paths out | a quantity computed by a graph query (a hematite stack, load path or heat path; a quartzite schedulability or data-age table; a galena timing path; a fluorite thermal chain) records the nodes and edges the query crossed; that record is the claim's `dependency_set` record (13.8) and its cache key (13.10) |
| No producers | a domain IR evaluates inline only what passes the exactness rule of [lithos 4.7](../04_regolith/4_7_numeric_profile.md) (total functions under the numeric profile, including `regolith-sym` derivation and linearisation, decision U-D9); anything else is a stage 0 carry from a producer |
| Exported carries | a domain IR computes the body of every carry its product exports and its `computed_from` list (CANON K36); it does not write the carry (13.8) |
| Proofs out | a stage that proves an `Obligation@1` row or a term returns one `Proof@1` per row or term (id CANON K1), with `proves` = the row's `expr_hash` or the term's `term_hash`, `outcome`, `request_hash` and `inputs` (CANON K8), and the three named request fields `unit_source_hash`, `facet_set_hash`, `lock_hash` (CANON K32, decision U-D47) |

No product publishes a domain IR excerpt as a carry kind (decision Q26): a domain IR stays inside its compiler, and view records cover display.
