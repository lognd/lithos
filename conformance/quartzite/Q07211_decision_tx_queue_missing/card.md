### Q07211 decision_tx_queue_missing
Status: current

Rule: USART claim without tx_queue: (quartzite 19.1). Layer: quartzite stage 0 (fact DB).

Refusing source (`refuse/src/main.qz`):
```quartzite
let console = board.usart1.claim(baud: 115_200, frame: .8n1, tx: board.pa9, rx: board.pa10);
```
The claim names no `tx_queue:`. Expected: `Q07211 decision_tx_queue_missing` at `src/main.qz:1:15`.

Fix (`accept/`): write `tx_queue: 64`.

The board is the `esc_a` fixture of the Q43015 case, with the serial fixtures of
`conformance/quartzite/_fixtures/serial/` laid over its part facet (a `usart1` row with its gate and kernel
clock, the alternate functions of `pa9` and `pa10`): the netlist carries no USART net, so the pins are named as
MCU pins. Those chip rows are not verified against a datasheet. The run is `qz/tests/pwm_cases.rs`
(`the_serial_take_cases_refuse_and_accept`).

Test:
```toml
schema = 1
code = "Q07211"
slug = "decision_tx_queue_missing"
emitter = "quartzite"
stage = 0
[[refuse]]
at = "src/main.qz:1:15"
message_contains = ["usart1", "tx_queue"]
witness = {}
[accept]
allow = []
```
