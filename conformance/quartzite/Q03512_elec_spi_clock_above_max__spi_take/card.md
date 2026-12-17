### Q03512 elec_spi_clock_above_max
Status: current

Rule: an SPI take asks for an `sck:` above the part's `max:` (quartzite 12.4, 19.1; N14-L494). The check comes before any rounding: it is an author error, not a divider matter. Construct under test: `board.spi1.take(sck: 12MHz, max: 10MHz)`.

Refusing source (`refuse/src/main.qz`):
```quartzite
let bus = board.spi1.take(sck: 12MHz, max: 10MHz);
```
Fix (`accept/`): `sck: 8MHz`, at most the part's `max:`. The take then rounds the divider up (170 MHz / 32 = 5.3125 MHz). Chip rows are fixtures, not verified against RM0440.
