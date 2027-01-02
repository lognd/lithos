Status: current

Rule: Regulator envelope (7.10, decision N14-C73): a linear regulator needs `v_in.lo - v_out.hi >= dropout.hi` at the rail's load; a 3.0 V cell under a 3.3 V LDO with 250 mV dropout is refused (note `dropout`).

Refused, `C53116 regulator_out_of_range`: `part u1: fx_ldo_env;` (src/board.cup)

Fix: `port j1: Power.dc.in { v_oc: 3.7Vdc..=4.2Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }` (src/board.cup)
