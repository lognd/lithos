# H50403 tolerance_class_shadowed (hematite)

Status: current

Rule: a word after `+/-` that is both a class of the part's `tables` and a name in scope (a `use` alias, an assembly item, a datum of the part) is refused ([hematite 4.7](../../../docs/spec/hematite/HEMATITE_SPEC.md)).

Refused: the workspace of `H50401_tolerance_class_case/accept/` with the fit renamed `fit f7: Clearance ..` (and `check pin_fit: fit(f7)`), so `+/- f7` on `pin.shank` is both the ISO shaft class `f7` of `std.tol.iso` and the assembly item `f7`; at `src/t.hem:24:55`.

Fix: rename the item back to `f` (the `.tol(<lo>, <hi>)` form is the other fix-it).
