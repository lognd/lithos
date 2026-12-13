# A110. `G70303 state_runs_while_off`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A110. `G70303 state_runs_while_off``.

- Rule: every `state` of a duty cone holds its reset value while the bridge is off (6.11.1.5). Refuse: the release half of the [6.11.2](../../../docs/spec/galena/6_11_complete_program.md#6112-the-program-bldc-current-loop-in-fabric) listing (line 1 through line 177) with `acc_d = 0.0; ` deleted from the second line of its hold branch (line 95). Accept: the release half as printed.
