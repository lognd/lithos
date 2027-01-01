Up: [2. Boundaries](README.md) | Prev: [2.6 Cross-product flows](2_6_cross_product_flows.md) | Next: [2.8 Decisions applied](2_8_decisions_applied.md)

# 2.7 Forbidden patterns

Status: current

Each line is refused; where a code exists it is named. CANON rows are binding where cited.

Kernel and tools
- The kernel holds a data row, a default number, a front end, or runs a producer.
- A compiler's `check` runs a producer, or a compiler behaves differently for a locked vs unlocked carry (a `build` verb runs the engines its `[engines]` lines pin: `gln build` runs the kit flow, galena 6.9).
- A compiler embeds or parses another product's source or compiler; a product crate depends on another product crate.
- A routine that fails U or T runs inline.
- A producer or compiler writes host, time or path into a hashed section or an image, or claims a compatibility range.
- A producer result is trusted beyond its posture grade without a checker.
- A heuristic producer result reaches a const, carry or claim without a checker (`R26601 unchecked_in_const`).
- The lithos CLI or magnetite makes a semantic decision, duplicates `obligation` logic, or runs a producer without an explicit command.
- Freshness or verification state is stored in a file.

Carries
- A second transfer mechanism: any cross-product read that is not a `use` (or a pinned read form, 2.1) of a registered carry kind (`R00803 kind_unregistered`, `R26002 registry_mismatch`).
- A second file format, a per-language lockfile or manifest table beside `lithos.lock`, a `lock` header field, a second name for one kind, or a second hash name for one identity (CANON K8 names four).
- A file under `derived/` or `.lithos/run/` written by anything but `lithos-io`.
- A subject override, a name outside the registry, or a `#` key other than `#fit=` on a subject (CANON K1).
- A read of a `#fit` subject without a literal pin (`R26332 fit_unpinned`); a semantic edit of a model body at an existing `#fit` (`R26333 plant_edit_same_fit`).
- A value carry without `computed_from` (`R26337 computed_from_missing`); a cycle among carry ids (`R26205 carry_cycle`, CANON K36).
- A galena compiler stage that computes `synth_netlist` or `impl_result`: `gln build` writes them through `lithos-io` from the pinned kit flow (the producer id), or a registered adapter returns them at `attested`.
- An untyped carry, or a raw number crossing a boundary without unit, kind, domain and frame.
- A unit, kind, domain or frame conversion performed implicitly at a `use` site.
- An `intent` carry that reads a `use`d carry (`R26201 intent_reads_use`).
- A `proof` carry written by hand (`R26204 proof_hand_written`), read by any product (`R26202 product_reads_proof`), or read by another proof.
- An exporter that reads its own `value` carry back (`R26203 exporter_reads_own_value`).
- A posture upgraded across a boundary (simulated or statistical evidence reported as `proved`; a test run making a term `exact`, CANON K9).
- A route not in the edge table (`R26001 no_edge`); the release record read as a build input (CANON K33).

Ownership and per product
- Two owners for one fact, or an owner restating another owner's fact: `C53706 sense_fact_restated`, `C53710 driver_setting_restated` (CANON K3), `C53901 plant_restates_foreign` (CANON K64), `F51102 limit_restated`; a term re-banded by a reader instead of cited by name (CANON K3).
- A product authoring another product's layer of a shared form (a proto layer, `R10319 proto_layer_foreign`; a model action), or a private restatement of a shared form (a per-language query, grade or refinement syntax).
- A vendor part as a plant owner; a plant authored outside the product that owns the system it models (cuprite for drives).
- A hand-written supply intent carry where an edge port of a proto kind belongs.
- A dissipation, ambient or shaft-power value carry across a boundary (each is inlined into an `Obligation@1` row, CANON K61, or proved, CANON K4).
- A hematite proof position that reads `thermal_result` or `fea_result`, or an `evidence` clause that names `thermal_result` (`H51101 fea_in_proof`), or a hematite recomputation of a fluorite surge bound.
- A fluorite field that restates a field of `Conductances@1` (CANON K62), or a fluorite supply that reads `.lo` from a `bound: .upper` record (CANON K44).
- A quartzite `mode` imported by galena, cuprite or fluorite; a fluorite event or state used as a firmware mode (CANON K71).
- A register value derived from the bound it is checked against (`duty_max_allowed`, CANON K2, K36).
- An `Obligation@1` keyword outside its owner's partition, or a bridge or container named with a cuprite keyword (`C53107 reserved_name`, CANON K1).
- Any "must never" line of a product sheet (2.3).

Defaults and literals
- A default that is not a strict superset of its alternatives (bare `Hz`, implicit angle wrapping, decimal literal into float or fixed, implicit operating mode at init, an unset `shape_tol`, a defaulted barometric pressure); each is an error with a fix-it.
- A bare unit prefix or RKM value (`4.7k`) outside an importer; `[a, b]` (`R10317 bracket_as_interval`) or an open end used for a quantity interval.
- `typ` values in any check; a strength value without basis and source (`H50301 allowable_without_basis`); a typ-only datasheet row closing a `proved` outcome (CANON K31).
