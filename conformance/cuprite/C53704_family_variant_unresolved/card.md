Status: current

**CU-C4 -- the gate-drive table of the wrong variant.** *([A] mjbots/moteus@73a4739 (2026-05-27: fix multiple gate drive strength mapping issues and re-tune the n1).)*

Naive: one IDRIVE table for a driver family; the board carries a sibling variant whose codes map to different currents, and the FETs switch at the wrong edge rate.
Cuprite, refused: `part drv: drv8323` -- `C53704 family_variant_unresolved`.
Cuprite, correct: `part drv: drv8323rs` (the identity pins the variant and its tables).
Why: tables are keyed by identity, so a family name cannot pick a table.
Case: `conformance/cuprite/C53704_family_variant_unresolved/`.
