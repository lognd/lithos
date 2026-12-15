### Q34101 shared_access_outside_lock
Status: current

Rule: Q34101 shared_access_outside_lock. Construct under test: `shared refs: DqRef = DqRef(id: 0A, iq: 0A)`. Slice 3 wave W1.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. Reading the construct landed with wave W1; the pair is still to be written. Accept: the object is read through its `Latest<T>` face. Refuse: it is written from a second context with no lock.
