# H51901 blend_absent (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H51901 blend_absent (hematite)`.

Rule: An edge claim is verified against the bound body; hematite builds no blend.

## Rationale card

**HE-C5 -- the fillet that ate a referenced face.** *([A] FreeCAD/FreeCAD#27266 (a fillet removes a face that a later feature references).)*

Naive: reference the fillet face from a later feature.
hematite, refused: `edge rim: Blend { .. }` is a claim verified against the body; a missing face -- `H51901 blend_absent`.
hematite, correct: declare the edge; let the CAD make it.
Why: hematite builds no blend, so a blend the kernel could not build shows up as a failed claim, never as a hematite operation.
Case: `conformance/hematite/H51901_blend_absent/`.
