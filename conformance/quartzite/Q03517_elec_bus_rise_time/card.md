### Q03517 elec_bus_rise_time
Status: current

Rule: the board's bus rise time is above what the I2C timing row was computed for, or above the mode limit (quartzite 16.4, 19.1; N14-L471). Layer: quartzite stage 0 (fact DB).

Refusing source (`refuse/src/main.qz`):
```quartzite
let bus = board.i2c1.claim(speed: 400kHz);
```
The board states `i2c_bus: { i2c1: { fall: 80ns, rise: 400ns } }`. The 400 kHz row of the part's `timingr` table was computed for a rise of 300ns, so a 400ns edge is refused. Expected: `Q03517 elec_bus_rise_time` at `src/main.qz:1:11`.

Fix (`accept/`): claim at `speed: 100kHz`; its row allows a rise of 1000ns. The run is `qz/tests/pwm_cases.rs` (`the_i2c_cases_refuse_and_accept`). The chip rows are fixtures, not verified against RM0440 (`_fixtures/i2c/i2c_v2.qzp`).
