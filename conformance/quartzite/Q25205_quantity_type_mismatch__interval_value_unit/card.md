### Q25205 quantity_type_mismatch
Status: current

Rule: Q25205 quantity_type_mismatch. Construct under test: take values written `x +/- r` and `a..=b`. Slice 3 wave W1.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: `at: 20kHz +/- 0.5%` and `dead_time: 95ns..=105ns` are read. Refuse: one interval carries the wrong unit.
