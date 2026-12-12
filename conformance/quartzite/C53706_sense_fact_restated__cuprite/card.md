Status: current

Rule: A quartzite `sensor` receives `map`, `rails` and `noise` from the chain; authoring one is a restatement.

Refused, `C53706 sense_fact_restated`: `sensor ia: adc board.adc1.ch(1) from board.i_a { map: 0.0122[A/count] }` (src/t.qz)

Fix: `sensor ia: adc board.adc1.ch(1) from board.i_a;` (src/t.qz)
