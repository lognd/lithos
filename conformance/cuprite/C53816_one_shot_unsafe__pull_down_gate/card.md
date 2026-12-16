# case: conformance/cuprite/C53816_one_shot_unsafe__pull_down_gate/
Status: current

Rule: CU-B7 (7.3, decision N14-C139) rule 1, with the series path of Conduction paths rule 1 (decision N14-C162): a series path ends at a rail or ground reference, so a pull-down resistor to the ground reference does not join the other nets that sit on that reference. One driver that can close both `fire` and `arm` is `single_point`.

Refused, `C53816 one_shot_unsafe`: `d_fire.o` closes `q_arm` directly and `q_fire` through the series resistor `r_g`; each gate also has a pull-down to the ground reference (src/board.cup)

Fix: one driver per gate; the pull-downs to `gnd` and the driver `d_x` behind `r_x` on the same reference are no shared driver (src/board.cup)
