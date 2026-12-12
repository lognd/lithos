# F51408 coupling_undeclared (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F51408 coupling_undeclared (fluorite)`.

Rule: The nodes that carry heat of one board are joined by direct edges, or the net waives the coupling.

The waiver form also clears the code: `assumed(thermally_isolated, nodes: [tab, pcb], because: "fixture", expires: "2099-01-01");` in place of the edge, one counted waiver and the note `thermally_isolated(tab, pcb)`. It is shown here and not run as a separate case (the case format has one `accept/`).
