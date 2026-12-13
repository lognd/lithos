### Q34002 effect_spins_in_interrupt
Status: current

Rule: spins in an interrupt context (15.1, 20.2). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: the refusing loop (a spin in a handler, which has a budget) is also `Q34203 loop_unbounded_in_budgeted`; no precedence between the two is stated (D5). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
