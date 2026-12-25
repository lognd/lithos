Status: current

Rule: Same row, MCU-timer commit owner: a timer claimed without the outputs-disabled break state cannot meet the bound through the generated prologue.

Refused, `C53807 panic_path_slow`: `let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .idle_levels);` (src/t.qz)

Fix: `let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);` (src/t.qz)
