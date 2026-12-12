### Q03301 route_none
Status: current

Rule: no route exists (quartzite 22.2). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs two peripherals with no hardware route between them (the DMA and event-router tables of the part), which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
