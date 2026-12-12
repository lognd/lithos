Status: current

Rule: A plant composes foreign dynamics by name and restates none of their numbers.

Refused, `C53901 plant_restates_foreign`: `plant p: Plant<s> side plant { compose rotor = hematite:arm.rotor.dynamics#fit=2; electrical { j_rotor = 3.1e-5[kg*m^2]; } valid { v_bus in 9V..=30V } }` (src/board.cup)

Fix: `plant p: Plant<s> side plant { compose rotor = hematite:arm.rotor.dynamics#fit=2; valid { v_bus in 9V..=30V } }` (src/board.cup)
