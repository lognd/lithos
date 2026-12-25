### Q25205 quantity_type_mismatch
Status: current

Rule: Q25205 quantity_type_mismatch. Construct under test: claim values written `x +/- r` and `a..=b`. Slice 3 wave W1.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. Reading the construct landed with wave W1; the pair is still to be written. Accept: `at: 20kHz +/- 0.5%` and `dead_time: 95ns..=105ns` are read. Refuse: one interval carries the wrong unit.
