Status: current

Rule: The layout comparison (7.20): a `mounting_holes.<name>.pos` agrees with the footprint origin of the `mounting_hole` part `<name>` within 0.05 mm, read through `origin: [x, y]` of the `layout:` line (`frame.board` x with KiCad x, y against KiCad y).

Refused, `C53604 mech_layout_mismatch`: `refuse/layout/blink.kicad_pcb` places the footprint of `mh1` 0.2 mm from the authored `pos: [5mm, 5mm]` (origin [100mm, 100mm], footprint at KiCad 105.2 95). The accept side is the same board with the layout footprint where the `mech { }` entry says.
