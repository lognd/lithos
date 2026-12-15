### Q07009 hardware_absent
Status: current

Rule: Q07009 hardware_absent. Construct under test: `tim3.count(per_rev: 4096)`. Slice 3 wave W7.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the timer row has the encoder sequences. Refuse: the take names a timer without them.
