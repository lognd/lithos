### Q07103 fact_pin_safe_missing
Status: current

Rule: actuator pin <pin> (an `Output` or PWM channel handle's, 23.3) has no safe state: its net has no `safe` clause, written or derived; add `safe(off: low | high)` after its net's `}` in the board netlist, with a pull that holds that level before firmware runs (cuprite 7.3) (quartzite 23.3). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs an actuator net with no `safe` clause written or derived; on esc_a the PWM inputs are held by the drv8323rs facet pull-downs, from which 7.3 derives `safe` (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
