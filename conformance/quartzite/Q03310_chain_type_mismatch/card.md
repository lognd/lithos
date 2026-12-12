### Q03310 chain_type_mismatch
Status: current

Rule: arrow chain whose stages disagree on element type or rate (quartzite 22.1). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): no arrow chain with two stages that disagree on element type or rate can be built on esc_a: its only routed generator is tim1.update -> adc1, and the stream element types of a chain are not printed (22.1; D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
