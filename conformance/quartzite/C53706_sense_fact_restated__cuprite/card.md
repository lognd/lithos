Status: current

Rule: A quartzite `sense` claim receives `map`, `rails` and `noise` from the chain; authoring one is a restatement.

Refused, `C53706 sense_fact_restated`: `let ia = board.adc1.ch(1).sense(from: board.i_a, map: 0.0122[A/count]);` (src/t.qz)

Fix: `let ia = board.adc1.ch(1).sense(from: board.i_a);` (src/t.qz)
