### Q07216 decision_startup_identity_missing
Status: current

Rule: startup identity undecided, or `check` over a board with `identity: none` or no `identity:` line; write `policy { startup.identity: check }` where the board states a `strap` or `otp` identity, else `startup.identity: unchecked assumed(because: "..", expires: "2099-12-31")` (quartzite 16.2). Layer: quartzite stage 0 (fact DB).

Refusing source (`refuse/src/main.qz`):
```quartzite
policy { ..std.policy, task.deadline: period }
```
Expected: `Q07216 decision_startup_identity_missing` at `src/main.qz:1:1`.

Fix (`accept/`): write `startup.identity: check` (esc_a states a strap identity).

Note: A `policy` block in main.qz replaces the prelude policy line (CARDS.md Case layout), so the decision is missing.
