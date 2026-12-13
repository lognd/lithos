Status: current

Rule: H14 (7.5): the lowest true trip voltage `v_ov_trip - 2 * (gain_err.hi * v_ov_trip + offset.hi)` (the lowest true bus at which the guard `v.hi > v_ov_trip` can fire) lies above `v_oc.hi` of every power-input port that feeds the bus.

Refused, `C53729 regen_trip_in_supply_band`: `when v_bus > 31V` in `progress vbus_clamp` (src/esc_a.cup)

Fix: `when v_bus > 31.2V` (src/esc_a.cup)
