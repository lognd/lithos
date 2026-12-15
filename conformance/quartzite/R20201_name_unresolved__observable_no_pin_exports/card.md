### R20201 name_unresolved
Status: current

Rule: R20201 name_unresolved. Construct under test: observable names resolved against the plant pins (N14-Q285). Slice 3 wave W8.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: with no plant carry the name is listed unchecked; with it a pin exports the name. Refuse: the carry is present and no pin exports the name.
