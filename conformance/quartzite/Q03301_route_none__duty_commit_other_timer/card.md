### Q03301 route_none
Status: current

Rule: Q03301 route_none. Construct under test: `commit at tim3.update` on a `tim1` channel (5.1a rule 11 (a), N14-Q293; D15). Refuse: the commit event is not the update event of the handle's own timer take. Accept: `commit at tim1.update`.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair.
