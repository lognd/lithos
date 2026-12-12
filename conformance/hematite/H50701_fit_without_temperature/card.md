# H50701 fit_without_temperature (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H50701 fit_without_temperature (hematite)`.

Rule: Every fit and every CTE-sensitive stack carries `over`, and the assembly declares `temp_ref`.

## Rationale card

**HE-C9 -- the fit checked at 20degC that binds cold.** *([B] ISO 1 (standard reference temperature 20degC for geometrical product specification).)*

Naive: `fit f: Clearance { hole: .., shaft: .. }` with no temperature set; aluminium hole, steel pin.
hematite, refused: `H50701 fit_without_temperature`.
hematite, correct: `over boundary.temp_op` and `temp_ref` written; the fit is proved over the band (`c_min = -0.0028mm` at -40degC with `g6`, `+0.0052mm` with `f7`).
Why: drawing dimensions hold at the reference temperature; the product runs over a band.
Case: `conformance/hematite/H50701_fit_without_temperature/`.
