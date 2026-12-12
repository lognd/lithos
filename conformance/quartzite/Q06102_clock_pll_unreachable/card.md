### Q06102 clock_pll_unreachable
Status: current

Rule: PLL configuration unreachable (quartzite 16). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): the system clock of esc_a is fixed by the board power modes (`run(sysclk: 170MHz)`); a program `clock` declaration over it and the crystal behind it are not printed (16.1; D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
