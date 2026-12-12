### Q06109 adc_alias_margin
Status: current

Rule: anti-alias margin not met (quartzite 12.1). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): the anti-alias margin needs the input RC from the netlist and the sampling rate; esc_a vbus_div has no capacitor in the excerpt and the fixture adds unprinted nets (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
