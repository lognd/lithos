### Q34307 wdt_unstoppable_undeclared
Status: current

Rule: `<wdt>` can be running at reset (`<option bytes | entry state>`) and cannot be stopped; name it in `supervise root: Watchdog(<wdt>) ..` (21.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: the case needs board or part facts the CARDS fixture list does not give (esc_a lists chains, bridges, adc1, adc2, tim1 and iwdg only): an option-byte or entry-state watchdog that is running at reset. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
