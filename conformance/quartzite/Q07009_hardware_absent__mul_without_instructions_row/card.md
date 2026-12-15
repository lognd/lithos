### Q07009 hardware_absent
Status: current

Rule: Q07009 hardware_absent. Construct under test: Thumb multiply and divide selected by the `instructions` rows (N14-Q287). Slice 3 wave W4.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the architecture file has the `muls`, `sdiv` and `udiv` rows. Refuse: the unit multiplies and the row is absent.
