Status: current

Rule: H3: the chain's range must cover the current including overshoot.

Refused, `C53707 current_range_short`: `part rs[3]: generic.resistor { r: 20mohm +/- 1%, size: 2512 }` (src/board.cup)

Fix: `part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }` (src/board.cup)
