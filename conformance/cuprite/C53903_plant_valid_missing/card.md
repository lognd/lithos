Status: current

Rule: Every plant declares its `valid` box.

Refused, `C53903 plant_valid_missing`: `plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv } }` (src/board.cup)

Fix: `plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv } valid { v_bus in 9V..=30V } }` (src/board.cup)
