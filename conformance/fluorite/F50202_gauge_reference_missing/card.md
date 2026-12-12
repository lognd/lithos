# F50202 gauge_reference_missing (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F50202 gauge_reference_missing (fluorite)`.

Rule: A gauge flownet needs `boundary.p_ref`.

## Rationale card

**FL-C1 -- the sea level nobody declared.** *([B] Modelica Standard Library, `Modelica.Fluid.System`: `p_ambient` defaults to 101325 Pa.)*

Naive: a gauge loop model with no reference pressure; the tool silently assumes sea level and every absolute pressure (NPSH, vapour margin, downsurge) is off by the site's altitude.
Fluorite, refused: a gauge flownet with no `boundary.p_ref` -- `F50202 gauge_reference_missing`.
Fluorite, correct: `p_ref: 101.3kPa source "site survey 2026-05"` (or `boundary from std.sites.<row>@<hash>`).
Why: environment lives in one sourced record and is never defaulted.
Case: `conformance/fluorite/F50202_gauge_reference_missing/`.
