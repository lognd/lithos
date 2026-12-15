### R20201 name_unresolved
Status: current

Rule: R20201 name_unresolved. Construct under test: two source files of one program share one scope (slice 3). Slice 3 wave W1.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. Reading the construct landed with wave W1; the pair is still to be written. Accept: the program uses in esc.qz a name declared in prelude.qz. Refuse: the use is misspelled.
