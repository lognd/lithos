# G70311 `duty_cone_leaf_unchecked`

Status: stub

Code of decision GA-67 (owner ruling O2, 2026-12-17: an unresolved item blocks a release, fail closed; amends GA-65). A `std.half_bridge` duty cone that contains an `inst` of a leaf module wrapped without a `model` cannot be walked, so its safe-off behaviour is unchecked. A check build prints the item at `report` as `duty_cone_unchecked: <inst> (no_model)` (6.9, Refinement section). A release build refuses it: error, not waivable. Fix: give the wrapped module a `model` (6.4), so the cone walk enters it. Primary span: the `inst`.

Refusing source (`refuse/src/main.gln`), release build: a bridge whose `duty` is driven through `inst blk = vendor_cell(..)` with no `model`. Accepted source (`accept/src/main.gln`): the same design with a `model` on the wrapped module, or a check build (the line stays at `report`).

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The wave that implements the 6.9 cone walk writes the pair; `at` is the line and column of the `inst`. Nothing was run: no galena compiler exists yet.
