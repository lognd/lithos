### Q07009 hardware_absent
Status: current

Rule: no divider of the block's `divide` table gives a clock at or below the requested `sck:`: the slowest the block gives (170 MHz / 256 = 664062.5 Hz) is still faster (quartzite 12.4, 19.1; N14-L494). The claim never clamps to the slowest divider. Construct under test: `board.spi1.claim(sck: 600kHz, max: 10MHz)`.

Refusing source (`refuse/src/main.qz`):
```quartzite
let bus = board.spi1.claim(sck: 600kHz, max: 10MHz);
```
Fix (`accept/`): `sck: 8MHz`, a clock a divider reaches. Chip rows are fixtures, not verified against RM0440.
