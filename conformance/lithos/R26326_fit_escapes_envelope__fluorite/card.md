**FL-C24 -- the fit that moved the domain.** *(Design-review class; no mined commit.)*

Naive: a coefficient fitted on bench data taken outside the medium's validity box.
Fluorite, refused: a fit whose covered box leaves the medium `valid` box -- `R26326 fit_escapes_envelope` (one kernel code for a fit outside its box in every product, N14-F17).
Fluorite, correct: fit inside the box; refresh the envelope first if the box must grow.
Why: a fit narrows only where it was measured.
Case: `conformance/lithos/R26326_fit_escapes_envelope__fluorite/`.

### R26326 fit_escapes_envelope (kernel; fluorite variant: a fluorite fit whose covered box leaves the medium `valid` box. The kernel suite holds the case as `R26326_fit_escapes_envelope__fluorite/` (lithos 11.11 rule 3), per decision N14-L14 and CANON K3)

Rule: A fit whose covered box leaves the medium `valid` box is refused.
