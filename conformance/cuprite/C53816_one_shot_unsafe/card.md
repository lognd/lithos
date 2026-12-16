# case: conformance/cuprite/C53816_one_shot_unsafe/
Status: current

Rule: CU-B7 (7.3, decision N14-C139): Two elements: nothing closes both `fire` and `arm`; the nets that close them trace (7.3 Conduction paths, rule 1) to different driver pins.

Refused, `C53816 one_shot_unsafe`: a single driver pin, `d_fire.o`, on the gate net of both `q_fire` and `q_arm` (src/board.cup)

Fix: two drivers, one per gate net (src/board.cup)
