# H50801 datum_unbound (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H50801 datum_unbound (hematite)`.

Rule: A datum no body face coincides with is refused; nothing is matched by nearest face.

## Rationale card

**HE-C4 -- face ids that changed after a recompute.** *([A] FreeCAD/FreeCAD#17041 (topological naming: references to faces break after a model edit).)*

Naive: a check bound to "face 6" of the CAD body.
hematite, refused: no face index exists in source; a datum the moved geometry no longer satisfies -- `H50801 datum_unbound`.
hematite, correct: datums with `pos` or `pos_window`; the binding report prints the new face index for information.
Why: identity is the authored datum; the body is evidence checked against it.
Case: `conformance/hematite/H50801_datum_unbound/`.
