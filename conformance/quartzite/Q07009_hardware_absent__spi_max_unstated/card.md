### Q07009 hardware_absent
Status: current

Rule: an SPI claim that states `sck:` and no `max:` (quartzite 12.4, 19.1; N14-L494): the part's limit is never assumed. Construct under test: `board.spi1.claim(sck: 8MHz)`.

Refusing source (`refuse/src/main.qz`):
```quartzite
let bus = board.spi1.claim(sck: 8MHz);
```
Fix (`accept/`): `max: 10MHz`, the part's limit from its `bus spi { max: .. }` line.
