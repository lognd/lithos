# A3. `G22303 spi_rate_exceeds_facet`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A3. `G22303 spi_rate_exceeds_facet``.

- Bug class: Clocking an off-chip SPI ADC faster than its datasheet allows.
- Evidence: [A] WangXuan95/FPGA-FOC@84188c6 (an AD7928 reader shifted MISO on the wrong SCK level: SPI timing belongs to the part facet, not to hand-written logic).
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
use cuprite:esc_f@r1.power_modes as modes;
module adc_rd(sck: out bool, cs_n: out bool, mosi: out bool, miso: bool at async(miso)) on sys side controller {
    inst pwm = std.carrier#(mode: modes.drive)();
    inst adc = std.spi_adc#(facet: board.adc0, f_sck: 50MHz)(sck: sck, cs_n: cs_n, mosi: mosi, miso: miso, start: pwm.valley);
}
```
- Fixtures: the fabric fixture; `refuse/carries/cuprite_esc_f_r1_board_netlist.json`: part `adc0` with an `adc` facet `spi.f_sck_max = 20MHz..=20MHz`, `channels = 2`, `t_acq`, `t_conv`; `power_modes` with `drive(f_pwm: 20kHz, align: .center)`.
- Expected: `G22303 spi_rate_exceeds_facet`, layer galena stage 2 (std.spi_adc parameters against the cuprite facet), emitter `galena`, at `src/main.gln:5:48`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
use cuprite:esc_f@r1.power_modes as modes;
module adc_rd(sck: out bool, cs_n: out bool, mosi: out bool, miso: bool at async(miso)) on sys side controller {
    inst pwm = std.carrier#(mode: modes.drive)();
    inst adc = std.spi_adc#(facet: board.adc0, f_sck: 20MHz)(sck: sck, cs_n: cs_n, mosi: mosi, miso: miso, start: pwm.valley);
}
```
- Why better: The datasheet limit is read from the same facet the board was built with, so a part swap re-checks the SPI rate instead of failing on the bench.
