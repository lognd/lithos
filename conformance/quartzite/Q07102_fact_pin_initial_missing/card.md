### Q07102 fact_pin_initial_missing
Status: current

Rule: `Output` <pin> has no `initial`; take it with `.output(initial: ..)`, or write `safe(off: low | high)` on its net in the board netlist with a pull that holds that level before firmware runs (cuprite 7.3) (quartzite 5.1). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a GPIO output (`as gpio.out`) on a net with no `safe` clause, which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
