Status: current; red until T2 (E15) (supersedes the accept side of `__connector_position`, which T2 reworks)

Rule: E15 (decision N14-L599): a connector position is no probe on a net that also holds a power source role of a port; the connector is the mated entry.

Refused, `C51501 rail_unprobed`: `rail v3v3` has a member `j3.2` and the source role `j1.vin`, and no testpoint (src/board.cup)

Fix: `testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }` (src/board.cup)
