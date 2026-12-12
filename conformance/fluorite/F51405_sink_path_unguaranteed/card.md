# F51405 sink_path_unguaranteed (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F51405 sink_path_unguaranteed (fluorite)`.

Rule: A node carrying heat needs a path of positive lower conductance to a sink after widening (here two film edges in parallel to the sink both fall below their boxes at `coast`, and neither alone is a cut edge, 3.3).

## Rationale card

**FL-C20 -- natural convection at a tiny difference.** *([C] natural-convection coefficients fall toward zero as the temperature difference falls; Incropera, Fundamentals of Heat and Mass Transfer.)*

Naive: two film coefficients in parallel from a board to the air, both read at small differences.
Fluorite, refused: after widening neither film has a positive lower value and neither alone carries all the board's heat -- `F51405 sink_path_unguaranteed`.
Fluorite, correct: a second, conductive path (standoffs to the wall) or a sourced low-difference band.
Why: zero is always a sound lower bound for a film coefficient; a lone film edge that carries all of a node set's heat is still bounded (the cut-edge rule, 3.3), but parallel films below their boxes are not.
Case: `conformance/fluorite/F51405_sink_path_unguaranteed/`.
