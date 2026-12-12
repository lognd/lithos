Status: current

Rule: 1x PWM mode is refused in v0 (the commutation table lives in the part); the mode is the writer's `RegisterSet@1` value, the span the part's declaration.

Refused, `C53712 pwm_mode_unsupported`: `regset_drv = { writer = "quartzite:t.current", pwm_mode = [".pwm6x", ".pwm1x"] }` (carries/carries.toml)

Fix: `regset_drv = { writer = "quartzite:t.current", pwm_mode = [".pwm6x"] }` (carries/carries.toml)
