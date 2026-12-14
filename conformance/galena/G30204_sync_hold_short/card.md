# A104. `G30204 sync_hold_short`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A104. `G30204 sync_hold_short``.

- Rule: a level crossing to a domain that does not sample at least twice as fast is held `k_hold` source cycles (6.7). Refuse (source `cap` 200MHz, destination `sys` 100MHz, `flag` a one-cycle `state` pulse at `cap`): `let f = ff_sync#(stages: 2, dst: sys)(flag, init: false, reset: dst);` (`k_hold = 4`). Accept: `pulse_sync#(stages: 2, dst: sys)(flag, reset: group)`.
