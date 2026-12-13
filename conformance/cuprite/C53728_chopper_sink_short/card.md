Status: current

Rule: H14 (7.5): once on, the chopper sinks more than the regeneration current at the lowest true trip voltage, `v_trip_lo / r.hi > i_regen.hi`.

Refused, `C53728 chopper_sink_short`: `part r_brake: lib.example.res_4r7_50w;` (src/esc_a.cup)

Fix: `part r_brake: lib.example.res_2r2_50w;` (src/esc_a.cup)
