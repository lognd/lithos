Status: current

Rule: `pwm_mode` is a design constant in v0; a reachable set of more than one mode (the register's reset value counts, 7.3) is refused; the span is the part's declaration.

Refused, `C53711 pwm_mode_runtime_change`: `regset_drv = { writer = "quartzite:t.current", pwm_mode = [".pwm6x", ".pwm3x"] }` (carries/carries.toml)

Fix: `regset_drv = { writer = "quartzite:t.current", pwm_mode = [".pwm6x"] }` (carries/carries.toml)
