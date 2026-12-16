Status: current

Rule: The layout comparison (7.20): a `thermal_pads.<name>.pose` agrees within 0.05 mm with the area-weighted centroid of the copper pads (paste-only apertures excluded) of the part's pin of kind `exposed_pad`, read through `origin: [x, y]` of the `layout:` line (`frame.board` x with KiCad x, y against KiCad y).

Refused, `C53604 mech_layout_mismatch`: `refuse/layout/blink.kicad_pcb` places `u1` 0.2 mm right of where the authored `pose: [9.6mm, 2mm]` says (origin [100mm, 100mm], footprint at KiCad 110.2 98; its copper pads of pad `9` are a 2 x 2 mm at -1 and a 1 x 1 mm at +2, centroid -0.4 mm from the origin, and a paste-only aperture that is not counted). The accept side is the same board with the footprint at KiCad 110 98.
