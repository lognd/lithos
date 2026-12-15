### R26003 subject_unresolved
Status: current

Rule: R26003 subject_unresolved. Construct under test: `plant drive = cuprite:<board>.<port>#fit=0`. Slice 3 wave W8.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the subject exists; the item is listed unchecked. Refuse: the port name does not exist.
