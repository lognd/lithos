Status: current

Rule: Two sides of one wire (7.3): a port that a module puts `on` a connector is at the edge of the board and is no port of its instances. The board takes the supply from a port that the module offers.

Refused, `C53135 reach_into_block`: `rail v3 from k.jin.vin { l1.vdd }` (src/board.cup)

Fix: `rail v3 from k.o.vin { l1.vdd }`. (accept side, src/board.cup)
