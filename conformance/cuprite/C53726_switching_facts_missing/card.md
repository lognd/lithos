Status: current

Rule: Bridges and the dead-time row (7.3, decision N14-C8): a reachable drive strength with no FET switching band uses the gate-charge bound `qg.hi / i_sink.lo`; a FET facet with neither a band nor `qg` is refused, and no `dead_time` row is derived. The fixture facet `fet_40v_onepoint` (`lib.example`) carries one switching band and no `qg`.

Refused, `C53726 switching_facts_missing`: `part q[6]: fet_40v_onepoint;` (src/board.cup)

Fix: `part q[6]: fet_40v_2m5;` (src/board.cup)
