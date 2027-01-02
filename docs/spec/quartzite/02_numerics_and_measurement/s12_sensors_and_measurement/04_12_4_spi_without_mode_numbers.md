# 12.4 SPI without mode numbers

Status: current

Since 1.0: [9b. Ports and buses](../../1.0/09b_ports_and_buses.md), [9d. CAN, the steps of SPI, memories](../../1.0/09d_can_spi_memories.md) and [16a. Parts on a bus, and the file of a new chip](../../1.0/16a_parts_and_new_chips.md) go before this text.

A part declares its clocking in the datasheet's words, using the `level` and edge types the language already has:

```qzp
bus spi { sck: .idle_lo, sample: .rising, max: 10MHz, cs: .active_low, wires: 4, io_voltage: 2.7V..=3.6V }
```

`sample: .rising` or `shift: .falling` are accepted (complementary; the compiler normalizes). The master's profile maps `(idle, sample)` to its `CPOL/CPHA` encoding. The user never writes a mode number or a mode name: `let flash = board.spi1.part(w25q128, cs: board.pa4, sck: 8MHz)` (the clock is written, at most the part's `max`, 19.1) configures the master per transaction from the part's declaration, and two parts on one bus with different clocking are reconfigured between transactions by the generated driver (a cost line in the report). A part whose datasheet gives a mode number only is authored as the `(idle, sample)` pair the number means; the profile tooling has the table so the author does not. A `(idle, sample)` pair the master cannot produce is `Q03511 elec_spi_mode_unproducible`. Setup and hold at the slave are checked from the netlist's transient model (section 16.4).

