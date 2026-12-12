# H51101 fea_in_proof (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H51101 fea_in_proof (hematite)`.

Rule: A producer result or a views-only import (fluorite `thermal_result`) never stands in a proof position (except where the hematite 2.4 table names it as its row's closing step, 8.2); a producer result attaches as `evidence` (a views-only import never does, 8.2), which is review evidence and changes no outcome or grade.

## Rationale card

**HE-C19 -- an FEA maximum typed into a proof.** *(no external evidence: definitional.)*

Naive: `require ok: lug_fea.summary.max_vm <= 241MPa;`.
hematite, refused: `H51101 fea_in_proof`; a hand-typed `.nominal` number is the kernel's `R25413 nominal_in_proof`.
hematite, correct: `require positive: margin >= 0.0;`, closed by the inline form on the exact-primitive lug; `evidence lug_fea` MAY be added and is review evidence only (the row keeps its inline outcome and grade).
Why: FEA has no guaranteed error bound in v0.
Case: `conformance/hematite/H51101_fea_in_proof/`.
