### Q07101 fact_pin_polarity_missing
Status: current

Rule: pin <pin> has no polarity; bind it `as gpio.<dir>` on its net member in the board netlist (cuprite), adding `active_low` where it is asserted low (quartzite 5.1). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs an MCU pin used by the program with no polarity (a net member not bound `as gpio.<dir>`), which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
