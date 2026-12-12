# A74. `G70103 model_required`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A74. `G70103 model_required``.

- Bug class: A module whose register map is published to firmware with no model of what the registers do.
- Evidence: (no mined commit; rule from 6.4, When a model is required)
- Naive galena (`refuse/src/main.gln`):
```galena
module ctrl(bus: esc_f_bus.Axil, led: out bool) on sys {
    regmap regs on bus { on_off: rw bool; }
    led = regs.on_off;
}
inst bus_link = esc_f_bus.link#(f_sck_max: 10MHz)(sck: board.bus_sck, cs_n: board.bus_cs_n, mosi: board.bus_mosi, miso: board.bus_miso) on sys;   // the 6.11.2 register-link slave
inst c = ctrl(bus: bus_link.bus) on sys;      // `led` left out, read as `c.led` (6.3)
carry regmap = c.regs.schema();               // published: firmware reads this map
```
- Fixtures: the fabric fixture.
- Expected: `G70103 model_required`, layer galena stage 7 (intent), emitter `galena`, at `src/main.gln:1:8`.
- Correct galena (`accept/src/main.gln`):
```galena
module ctrl(bus: esc_f_bus.Axil, led: out bool) on sys {
    regmap regs on bus { on_off: rw bool; }
    model { state on: bool = false; action set when regs.on_off.wr { on = regs.on_off.wr.data; } }
    impl refines model map { on = regs.on_off.value } { led = regs.on_off; }
}
inst bus_link = esc_f_bus.link#(f_sck_max: 10MHz)(sck: board.bus_sck, cs_n: board.bus_cs_n, mosi: board.bus_mosi, miso: board.bus_miso) on sys;   // the 6.11.2 register-link slave
inst c = ctrl(bus: bus_link.bus) on sys;      // `led` left out, read as `c.led` (6.3)
carry regmap = c.regs.schema();
```
- Why better: What firmware relies on is the `device_model` the model exports; a published map without one would leave quartzite checking register sequences against nothing.
