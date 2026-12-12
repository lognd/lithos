Status: current

Rule: E5: every pin voltage enclosure lies inside `operating` and `abs_max` at every case point, the `supply_event` axis included; a 58 V event on a rail whose only element is the 35 V `c_bus` has no clamp.

Refused, `C50501 pin_voltage`: `part c_bus: cap_470u_35v;` (src/board.cup)

Fix: `part c_bus: cap_470u_63v;` (src/board.cup)
