### Q07009 hardware_absent
Status: current

Rule: an I2C claim over a board that states no `i2c_bus` rise and fall for the bus is refused, since the edge times cannot be checked against the timing row (fail closed; N14-L471).

Refusing source (`refuse/src/main.qz`):
```quartzite
let bus = board.i2c1.claim(speed: 400kHz);
```
The refuse board has no `i2c_bus` field. Fix (`accept/`): the same source over a board that states `i2c_bus: { i2c1: { fall: 80ns, rise: 250ns } }`. The accept side differs in the board, not the source.
