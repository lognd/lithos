# Appendix D. Coverage of the incident corpus against the mechanisms

Status: current

Up: [08 Appendices](../README.md). Prev: [Appendix C, semantics and kernel](../app_c_external_references/01_semantics_and_kernel.md). Next: [D.1 Incident rows](01_d_1_incident_rows.md).

Each real bug class mapped to the quartzite mechanism that addresses it and a status. Three tables:

- [D.1 Incident rows](01_d_1_incident_rows.md): the firsthand catalogue (postmortems, advisories, standards rationale), keyed `[I-nn]`; the cards and sections cite these keys.
- [D.2 Mined classes](02_d_2_mined_classes_from_the_evidence_pass.md): classes N1-N19 from verified commits of public firmware repositories.
- [D.3 Bug-class cards](03_d_3_bug_class_cards.md): the bug classes of the conformance suite's Part A cards ([cards/CARDS.md](../../cards/CARDS.md)), each with its mined commits and the mechanism of this specification that refuses it.

Status: **C** covered by a rule that makes the bug unwritable or a compile error; **P** partially covered (a typed outcome or a reported quantity, not a proof); **R** runtime-only by nature (the language forces the check to exist, not to be right); **O** out of scope (process, physics, silicon). A status marked "given the profile fact" holds when the profile states that fact; its absence is a code of its own.
