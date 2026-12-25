### Q07009 hardware_absent
Status: current

Rule: an I2C claim names a (kernel clock, speed) pair the part's `timingr` table has no row for (quartzite 19.1; N14-L471). No solver derives one. Construct under test: `board.i2c1.claim(speed: 350kHz)`.

Refusing source (`refuse/src/main.qz`):
```quartzite
let bus = board.i2c1.claim(speed: 350kHz);
```
Fix (`accept/`): `speed: 400kHz`, a listed pair. Chip rows are fixtures, not verified against RM0440.
