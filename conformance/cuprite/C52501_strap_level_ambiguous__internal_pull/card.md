Status: current

Rule: E25 strap divider (7.5 E25, decision N14-C93 (4)): the divider band includes the strap pin's own facet pull and its input leakage `i_leak`, read with the strap supply `on`. Fixture `drv8323rh` (`lib.ti`, fixture values): pin `gain` has `pull_up: 90kohm..=110kohm` to `dvdd` (3.2V..=3.4V) and `i_leak: -1uA..=1uA`; decode window of gain 10 is `0.85V..=1.225V`. 49 kohm +/- 1% to `gnd` gives at most 3.4V x 49.49k / 139.49k = 1.206 V without the leakage (inside the window) and 1.238 V with it (above it); 47 kohm +/- 1% gives at most 1.205 V with the leakage. `C50101` is allowed: the case leaves the unused driver pins unwired.

Refused, `C52501 strap_level_ambiguous`: `part r_gain: generic.resistor { r: 49kohm +/- 1%, size: 0402 }` (src/board.cup)

Fix: `part r_gain: generic.resistor { r: 47kohm +/- 1%, size: 0402 }` (src/board.cup)
