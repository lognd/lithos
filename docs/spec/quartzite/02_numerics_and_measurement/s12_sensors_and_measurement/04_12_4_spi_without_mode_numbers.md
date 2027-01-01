# 12.4 SPI without mode numbers

Status: current

A part declares its clocking in the datasheet's words, using the `level` and edge types the language already has:

```qzp
bus spi { sck: .idle_lo, sample: .rising, max: 10MHz, cs: .active_low, wires: 4, io_voltage: 2.7V..=3.6V }
```

`sample: .rising` or `shift: .falling` are accepted (complementary; the compiler normalizes). The master's profile maps `(idle, sample)` to its `CPOL/CPHA` encoding. The user never writes a mode number or a mode name: `let flash = board.spi1.part(w25q128, cs: board.pa4, sck: 8MHz)` (the clock is written, at most the part's `max`, 19.1) configures the master per transaction from the part's declaration, and two parts on one bus with different clocking are reconfigured between transactions by the generated driver (a cost line in the report). A part whose datasheet gives a mode number only is authored as the `(idle, sample)` pair the number means; the profile tooling has the table so the author does not. A `(idle, sample)` pair the master cannot produce is `Q03511 elec_spi_mode_unproducible`. Setup and hold at the slave are checked from the netlist's transient model (section 16.4).

