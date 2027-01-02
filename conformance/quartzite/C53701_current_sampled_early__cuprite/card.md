Status: current

Rule: The K2 window row is refuted when the commit owner's carrier does not match the board's `drive(f_pwm, align)` (note `carrier_mismatch`) or the duty clamp exceeds `duty_max_allowed`.

Refused, `C53701 current_sampled_early`: `let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .edge, repeat: 1, break: .outputs_disabled);` (src/t.qz)

Fix: `let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);` (src/t.qz)
