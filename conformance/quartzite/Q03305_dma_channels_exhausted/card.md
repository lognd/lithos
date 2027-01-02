### Q03305 dma_channels_exhausted
Status: current

Rule: DMA streams exhausted (quartzite 22.2). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs more streams than the part has DMA streams, which the esc_a fixture board (cuprite 7.19 excerpt) does not have; the CARDS.md board variants (esc_a, esc_f, chiller_a, esc_a with tim2) add none (D3); the stream count is a part fact (D2). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
