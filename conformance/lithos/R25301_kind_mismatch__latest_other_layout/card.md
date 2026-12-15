### R25301 kind_mismatch
Status: current

Rule: R25301 kind_mismatch. Construct under test: `Latest<DqRef>` bound at the run line to a `shared` of another layout (12.5, N14-Q291; D12). Refuse: the object is of another type than `T` or `?T`. Accept: `shared refs: DqRef = DqRef(id: 0A, iq: 0A);`.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair.
