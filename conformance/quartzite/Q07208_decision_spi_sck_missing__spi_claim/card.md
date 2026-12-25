### Q07208 decision_spi_sck_missing
Status: current

Rule: an SPI claim that states `max:` and no `sck:` (quartzite 12.4, 19.1; N14-L494): the clock is a decision the author writes. Construct under test: `board.spi1.claim(max: 10MHz)`.

Refusing source (`refuse/src/main.qz`):
```quartzite
let bus = board.spi1.claim(max: 10MHz);
```
Fix (`accept/`): `sck: 8MHz`, at most the part's `max:`.
