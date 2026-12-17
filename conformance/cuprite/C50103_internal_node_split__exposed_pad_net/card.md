Status: current

Rule: E1 exposed pad (7.3 pin kind `exposed_pad`, 7.5 E1, decision N14-C89): an `exposed_pad` with `joins: <pin>` must be on the net of that pin; fixture `fx_ep` pad `ep` joins `gnd`, so the pad on `v3v3` is refused with note `exposed_pad_net`.

Refused, `C50103 internal_node_split`: `rail v3v3 from j1.vin { u1.vdd, u1.ep }` (src/board.cup)

Fix: `ref gnd: ground { j1.gnd, u1.gnd, u1.ep }` and `rail v3v3 from j1.vin { u1.vdd }` (src/board.cup)
