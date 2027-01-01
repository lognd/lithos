Up: [2. Boundaries](README.md) | Prev: [2.4 Interface catalogue](2_4_interface_catalogue.md) | Next: [2.6 Cross-product flows](2_6_cross_product_flows.md)

# 2.5 Deciding where a new feature goes

Status: current

Run these six questions in order; each takes seconds.

1. **Does it cross a product line?** No -> it stays a local binding; go to 2. Yes -> it is a carry; pick the role: a statement another product must prove, or an assumption that cuts a physical feedback loop -> `intent` (an `Obligation@1` row, owned by the product whose user writes it); an authored fact others read as data -> `value` with `computed_from: []`; proves someone else's obligation -> `proof` via `proves`; otherwise `value`. Then go on.
2. **If two products each implemented it, could they disagree, and would a proof see it?** Yes -> regolith (spec plus pinned routine; numeric profile member if numeric). No -> go on.
3. **Whose source would a human edit to change it?** That product owns it and is the exporter. If the answer is two products, split the concept until each part has one owner; the shared part becomes a regolith schema with product-owned rows.
4. **What is its kind?** A spine type registered as a `Kind@n` with owner, role, `computed_from` rule and card (CANON K8; an unregistered kind is `R00803 kind_unregistered`); prefer a new field of a kind already routed between the two products (a schema bump); a new name needs a new row in 2.4.7 and CANON K4 (a decision row); producer results reach their requester by row 48. A new keyworded obligation needs a new keyword in its owner's partition of the closed `Obligation@1` set (CANON K1), so prefer a named export.
5. **Is the computation U and T?** Both -> a const in the owner's compiler. Either fails -> a producer (a feldspar pack or the owner's out-of-process tool), a checker if one exists, and a `value` carry with `computed_from`. Needs cross-product bit stability -> add it to the numeric profile.
6. **Does a default appear?** If the default would silently choose a behaviour that is not a strict superset of the alternatives, it becomes a required declaration and its absence is an error.

## Example 1: a debugger pin shared with firmware

Cuprite wants quartzite to know that SWDIO is also a GPIO.
1. It crosses, and it is a demand owed by the firmware: an export closed by a `proof`.
2. No: two implementations cannot disagree over it, so it is not regolith.
3. The demand is owned by cuprite (the board states it); quartzite is the prover, because the firmware decides when it drives.
4. No new kind and no new keyword: the board source states `net swdio: push_pull arbitrated_by quartzite:sensor_fw { .. }`, a named export (`<board subject>.swdio.arbitrated_by`, 2.4.5); quartzite already reads `board_netlist` and emits a `Proof@1`. The grant is usable only by a variant whose debug policy is `.open` and which requires no `bench` test level (a locked debug port in the image is `Q52003 lock_in_image`).
5. "Never two drivers active in any power mode" is total over the program's finite mode set: a const check.
6. A shared net with no `arbitrated_by` is a contention error in cuprite (`C50301 driver_contention`).

Result: no new carry, no new route.

## Example 2: a coupled electro-thermal operating point

A 200 W board's losses depend on temperature and its temperature on losses.
1. Two crossings. The loss crosses as an intent: cuprite's `part_temp` row per part, which carries the dissipation per `power_mode` computed at the row's `limit.hi` in `bounds.heat` (CANON K61). The temperature comes back only as a proof: fluorite's `thermal_intent` on that row.
2. No new kernel routine: the interval linear solve and node merge are already regolith (CANON K70).
3. Owners: cuprite owns the assumed temperature and the loss law; fluorite owns the temperature field and the thermal net.
4. No new kind and no new route: `part_temp` (`Obligation@1`, cuprite -> fluorite) and `Proof@1 thermal_intent` (fluorite -> cuprite) exist. The loop is cut by the intent: cuprite never reads a temperature, and fluorite never iterates against cuprite.
5. In v0 the fixed point is never solved: cuprite assumes the temperature, fluorite proves it is not exceeded in every state and `life` corner, and a refutation (`C53904 thermal_intent_refuted`) puts the fix on the cuprite side (raise the row's `limit` and accept the larger loss, or lower the part's power state). A coupled Newton solve fails U; when it ships it is a feldspar producer carry under the fluorite system subject, checked by the Krawczyk check of 4.9 over the coupled residual, that cuprite never reads (`electrothermal_op`, v0.5, CANON K67).
6. No default coupling: a part with no derivable heat in some `power_mode`, or `ref .junction` without the facet's `theta_jp`, is `C53906 thermal_row_inputs_missing` and the row is not published.

Result: no new carry, no new route; the coupled solve is a later producer that adds a kind, not a route.
