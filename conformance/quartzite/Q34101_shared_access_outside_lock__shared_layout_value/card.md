### Q34101 shared_access_outside_lock
Status: current

Rule: Q34101 shared_access_outside_lock. Construct under test: `shared refs: DqRef = DqRef(id: 0A, iq: 0A)`. Slice 3 wave W1.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the object is read through its `Latest<T>` face. Refuse: it is written from a second context with no lock.
