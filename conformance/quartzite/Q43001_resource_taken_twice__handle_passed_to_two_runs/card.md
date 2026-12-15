### Q43001 resource_taken_twice
Status: current

Rule: Q43001 resource_taken_twice. Construct under test: `run regen(vbus, brake) every 20us` with handle arguments. Slice 3 wave W5.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: each handle goes to one run. Refuse: the same handle goes to two runs.
