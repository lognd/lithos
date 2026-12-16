# case: conformance/cuprite/C53816_one_shot_unsafe__under_fire/
Status: current

Rule: CU-B7 (7.3, decision N14-C139): All-fire: with both closed, at the supply low end and the highest loop resistance (`r_bridge.hi` and both `rds_on.hi`), the load current is at least `i_all_fire`.

Refused, `C53816 one_shot_unsafe`: a supply `v_oc` low end of `1.5Vdc`, below `i_all_fire` times the highest loop resistance (`0.8A * 2.2ohm`) (src/board.cup)

Fix: the supply `v_oc: 4.5Vdc..=5.5Vdc` (src/board.cup)
