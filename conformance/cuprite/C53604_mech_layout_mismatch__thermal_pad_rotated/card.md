Status: current

Rule: The layout comparison (7.20): the copper pads of a part are placed by the footprint origin and the footprint angle (`(at x y a)`, counter-clockwise seen from the front), so a thermal pad pose follows a rotated footprint; the layout centroid is stated in `frame.board` (y against KiCad y).

Refused, `C53604 mech_layout_mismatch`: `refuse/layout/blink.kicad_pcb` leaves the footprint of `u1` at angle 0, where the authored `pose: [10mm, 1.6mm]` is the centroid of a footprint turned 90 degrees (it reads [9.6mm, 2mm] unturned). The accept side turns the footprint (`(at 110 98 90)`).
