### Q03309 level_irq_unacked
Status: current

Rule: level-triggered line whose clearing action the handler never performs (quartzite 22.3). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a level-triggered interrupt source (a part with a level output and a clearing access), which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
