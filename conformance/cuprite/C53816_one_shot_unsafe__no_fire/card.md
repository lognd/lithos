# case: conformance/cuprite/C53816_one_shot_unsafe__no_fire/
Status: current

Rule: CU-B7 (7.3, decision N14-C139): No-fire: at every case point where `fire` or `arm` is open, the load current solved inline lies inside `0A..=i_no_fire`; the open channel leaks at most its `i_dss`.

Refused, `C53816 one_shot_unsafe`: `q_fire` with an off-state leakage `i_dss` of `0A..=300mA`, above `i_no_fire` `200mA` with `q_arm` closed (src/board.cup)

Fix: the leakage-rated `fx_pyro_fet` (`0A..=1uA`) (src/board.cup)
