Status: current

Rule: H14 (7.5): the bus-bound row, `v_bus.max = v_ov_trip + i_regen.hi * (d_det + d_act) / C_bus.lo` at or below the smallest `abs_max` voltage of any part on the bus rail; a hard-limit inline row, so the refutation takes no waiver and stands whether or not the `progress` row is proved.

Refused, `C53730 regen_bus_overvoltage`: see DEFECTS.md (no refusing source line)

Fix: see DEFECTS.md (no source difference in the card)
