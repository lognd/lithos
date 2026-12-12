### Q06105 clock_flash_wait_states
Status: current

Rule: flash wait states insufficient (quartzite 16). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): the program cannot choose flash wait states; they come from the clock solve over the board power mode, which esc_a fixes at 170 MHz (16; D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
