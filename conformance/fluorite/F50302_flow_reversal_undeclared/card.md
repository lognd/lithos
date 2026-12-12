# F50302 flow_reversal_undeclared (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F50302 flow_reversal_undeclared (fluorite)`.

Rule: A flow enclosure outside an element's direction word is refused (here zero flow against `.forward`).

## Rationale card

**FL-C30 -- the hidden regularisation at zero flow.** *([A] https://github.com/modelica/ModelicaStandardLibrary/issues/2770 (2018-11-09: wrong mass flow rate calculation in a generic resistance model).)*

Naive: a solver smooths the flow law near zero and returns a small wrong flow through a stopped branch.
Fluorite, refused: a flow enclosure outside the element's direction word -- `F50302 flow_reversal_undeclared`.
Fluorite, correct: `direction: .zero_flow_ok`, or a `holds_for` state.
Why: no regularisation exists; zero and reverse flow are declared or refused.
Case: `conformance/fluorite/F50302_flow_reversal_undeclared/`.
