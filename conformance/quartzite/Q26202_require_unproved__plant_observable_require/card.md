### Q26202 require_unproved
Status: current

Rule: Q26202 require_unproved. Construct under test: `require <name>: <pred> observe [..] evidence .. proves ..` on plant observables. Slice 3 wave W8.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the item is read and listed unchecked. Refuse: a release build refuses the unproved require.
