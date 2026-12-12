# H52002 stack_path_ambiguous (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H52002 stack_path_ambiguous (hematite)`.

Rule: Two query paths need `through [..]`.

## Rationale card

**HE-C23 -- two stack paths, the wrong one summed.** *(no external evidence: definitional.)*

Naive: redundant mates and a stack with no pin.
hematite, refused: `H52002 stack_path_ambiguous`, both paths printed.
hematite, correct: `through [..]`.
Why: the author names the path; the compiler never picks one.
Case: `conformance/hematite/H52002_stack_path_ambiguous/`.
