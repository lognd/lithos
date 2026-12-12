# A113. `G22304 adc_sequential_sampling`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A113. `G22304 adc_sequential_sampling``.

- Rule: `std.spi_adc` reads a simultaneous-sampling part only (6.11.1.6). Refuse: the release half of 6.11.2 as printed with `refuse/carries/cuprite_esc_f_r1_board_netlist.json` whose `adc0` facet has `sampling: .sequential`. Accept: the same source with the facet at `sampling: .simultaneous`.
