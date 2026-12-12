### Q06103 clock_bus_limit_exceeded
Status: current

Rule: bus clock above its limit (quartzite 16). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a program clock declaration that sets a bus above its limit; the bus prescaler syntax is not printed and the esc_a clock tree is fixed by the board power modes (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
