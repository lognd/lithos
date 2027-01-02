### Q33108 watchdog_time_unreachable
Status: current

Rule: no hardware timeout `T_hw` in the watchdog band satisfies both the kick period `d` plus kick jitter and the `window p%` bound (21.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: the case needs board or part facts the CARDS fixture list does not give (esc_a lists chains, bridges, adc1, adc2, tim1 and iwdg only): the watchdog hardware timeout band (iwdg prescaler and reload facts). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
