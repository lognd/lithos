# A112. `G60202 on_full_policy_missing`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A112. `G60202 on_full_policy_missing``.

- Rule: under `transfer.on_full: explicit` every bounded buffer names its policy (6.3). Refuse: line 1 `policy { ..std.policy, transfer.on_full: explicit }`, line 2 `a.send -> q: fifo#(depth: 64) -> b.recv;`. Accept: line 2 `a.send -> q: fifo#(depth: 64) on_full block -> b.recv;`.
