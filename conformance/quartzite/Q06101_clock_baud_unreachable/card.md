### Q06101 clock_baud_unreachable
Status: current

Rule: baud rate unreachable within tolerance (quartzite 19.1, 11.1). Layer: quartzite stage 0 (fact DB).

Refusing source (`refuse/src/main.qz`):
```quartzite
let console = board.usart1.claim(baud: 10_900_000, frame: .8n1, tx_queue: 64, tx: board.pa9, rx: board.pa10);
```
The baud 10_900_000 needs a divisor of 15.6; the block takes 16 at least, which is 10_625_000 baud, 2.5% off, over the 2% profile limit. Expected: `Q06101 clock_baud_unreachable` at `src/main.qz:1:40`.

Fix (`accept/`): ask a baud the 170 MHz kernel clock reaches within 2%, as 115_200.

The board is the `esc_a` fixture of the Q43015 case, with the serial fixtures of
`conformance/quartzite/_fixtures/serial/` laid over its part facet (a `usart1` row with its gate and kernel
clock, the alternate functions of `pa9` and `pa10`): the netlist carries no USART net, so the pins are named as
MCU pins. Those chip rows are not verified against a datasheet. The run is `qz/tests/pwm_cases.rs`
(`the_serial_take_cases_refuse_and_accept`).

Test:
```toml
schema = 1
code = "Q06101"
slug = "clock_baud_unreachable"
emitter = "quartzite"
stage = 0
[[refuse]]
at = "src/main.qz:1:40"
message_contains = ["unreachable", "10625000", "limit 2%"]
witness = {}
[accept]
allow = []
```
