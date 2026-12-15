### R20201 name_unresolved
Status: current

Rule: R20201 name_unresolved. Construct under test: `out:` naming a gate net with no MCU member (N14-C153). Slice 3 wave W2.

Accept: `out: board.g_ah` resolves through the `gate_hi` and `pwm_hi` roles to the timer pin. Refuse: the net is in no role of the carry and has no timer member.
