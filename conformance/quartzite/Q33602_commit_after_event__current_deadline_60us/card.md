### Q33602 commit_after_event
Status: current

Rule: Q33602 commit_after_event. Construct under test: the `current` task with `deadline 60us` writing a duty `commit at <timer>.update` (5.1a rules 7 and 11, 20.1, N14-Q293; D15). Refuse: the writer can end after the next update event. Accept: the shipped deadline.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair.
