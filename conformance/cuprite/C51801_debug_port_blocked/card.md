Status: current

Rule: E18 (v0.5): the debug port is reachable from one side with the enclosure fitted, read from hematite's `mech_intent` (`connector_faces`, `cutouts`, `keepouts`; `MechIntent@1`, CANON K44); here a top keepout covers `j2` and no cutout opens it.

Refused, `C51801 debug_port_blocked`: `mech_intent = { writer = "hematite:mount", keepouts = [ { side = "top", box = "0mm 0mm 0mm .. 40mm 30mm 25mm" } ], cutouts = [], connector_faces = [] }` (carries/carries.toml)

Fix: `mech_intent = { writer = "hematite:mount", keepouts = [ { side = "top", box = "0mm 0mm 0mm .. 40mm 30mm 25mm" } ], cutouts = [ { side = "top", box = "4mm 5mm 0mm .. 16mm 15mm 25mm" } ], connector_faces = [] }` (carries/carries.toml)
