# F50605 trace_discretisation_unconverged (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F50605 trace_discretisation_unconverged (fluorite)`.

Rule: A `trace` rerun with `2n` nodes must agree within the request's `grid_tol`.

## Rationale card

**FL-C26 -- the discretisation that changed the answer.** *([A] https://github.com/modelica/ModelicaStandardLibrary/issues/3953 (2022-02-22: wrong enthalpies calculated by DynamicPipe).)*

Naive: a transient pipe model with two nodes taken as the answer.
Fluorite, refused: a `trace` whose `2n` rerun moves an observable beyond the request's `grid_tol` -- `F50605 trace_discretisation_unconverged`.
Fluorite, correct: enough nodes that the rerun agrees (400 in 8.4).
Why: a simulation is evidence only when it is converged in its own discretisation.
Case: `conformance/fluorite/F50605_trace_discretisation_unconverged/`.
