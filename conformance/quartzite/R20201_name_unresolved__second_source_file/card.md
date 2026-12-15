### R20201 name_unresolved
Status: current

Rule: R20201 name_unresolved. Construct under test: two source files of one program share one scope (slice 3). Slice 3 wave W1.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the program uses in esc.qz a name declared in prelude.qz. Refuse: the use is misspelled.
