### Q25212 adc_counts_arithmetic
Status: current

Rule: arithmetic on ADC counts with a bare integer (quartzite 12.1). Layer: quartzite stage 2 (THIR, typed).

Stub (`status = "stub"` in expect.toml): the raw-counts read of a claimed ADC (`adc.read(n)`) appears only in a card fragment; on esc_a every ADC channel is chain-bound and read through a `sensor`, and the raw read API is not printed (12.2; D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
