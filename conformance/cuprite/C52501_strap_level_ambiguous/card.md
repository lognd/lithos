Status: current

Rule: A strap resistor whose tolerance band crosses a decode window of the strapped setting is refused (ERC row E25).

Refused, `C52501 strap_level_ambiguous`: `part r_gain: generic.resistor { r: 47kohm +/- 5%, size: 0402 }` (src/board.cup)

Fix: `part r_gain: generic.resistor { r: 47kohm +/- 1%, size: 0402 }` (src/board.cup)
