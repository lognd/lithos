### Q23501 pin_drive_mode_unsupported
Status: current

Rule: drive mode unsupported by the pin's output type (quartzite 5.1). Layer: quartzite stage 2 (THIR, typed).

Stub (`status = "stub"` in expect.toml): needs a push-pull GPIO output the program drives (every esc_a output net is a timer function), which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
