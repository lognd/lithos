# H52016 fastened_hole_missing (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H52016 fastened_hole_missing (hematite)`.

Rule: An in-plane read across a `Fastened` mate needs the mate's `hole:`.

refuse: the `H52201 cutout_misaligned` accept workspace with `hole: pcb.mh1, ` deleted from its first `Fastened` mate `pcb_enc`. accept: the same workspace unchanged. Files:
