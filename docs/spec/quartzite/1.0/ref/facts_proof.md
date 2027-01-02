# Why the ranges of chapter 3a are right

Status: current | it belongs to the pages that name it

**Words.** A *place* is a point between two statements. A *run* is one way through a body, with inputs, values left by calls and values written by others. For each name `x` the rules give at each place a range `R(x)`, and perhaps the mark *not zero*; or they say that nothing gets to the place.

**Claim 1. When a run is at a place, every name has a value from its range there, a marked name is not 0, and a place that nothing gets to is reached by no run.**

*Proof*, by the number of steps that the run has done. At the start a parameter has a value of its type, and its range is the whole type. Now one step from a place where the claim holds.

- *A store or a `let`.* By chapter 3 the range of an expression goes from the least to the greatest value that it can have when each name lies in its range. A place takes no value outside its type, so the range of the type is right as well.
- *A test holds.* `f * x + c < e` with a constant `f > 0`: `e` is at most the end `E` of its range, so `x < (E - c) / f`, and the greatest whole count below this is an end for `x`. The other comparisons and a negative `f` go the same way. `x != 0` is the mark; `x != c` at an end moves the end by one count. If the new range is empty, no value of `x` passes the test, so no run does. *It does not hold:* its opposite holds. `a and b`, `a or b`, `not a` are the rules of 3a.3.6 put together from these.
- *Ways come together.* The run came on one of them, and the new range covers that of each way that goes on. The mark stays only if every way has it, or a range without 0.
- *The head of a loop.* A run comes from in front of the loop or from the end of a round. Names that the loop neither assigns nor lends have the values from in front of it. The others get the range of their type, which holds at any time. So no round has to be looked at twice.
- *A call, a wait, a lock.* A call changes only what stands behind `&mut` in it (chapters 6 and 7), and this name gets the range of its type. Nobody else writes a name of a body (chapter 11), so a wait changes none. The shared object is a name only between the braces of its lock.
- *A part that runs later.* A `defer` runs on each way out of its block, the `catch` of a `within` after a stop at any wait inside. Every name that is assigned on a way there has the range of its type. The others have the value that they had where the block began or the `defer` stood.

**Claim 2. A test never makes a line refused.** Let `R` and `S` be two sets of ranges for the same place, each range of `S` inside that of `R`. If a line is taken with `R`, it is taken with `S`.

*Proof.* The range of an operator over smaller operands lies inside the range over the greater ones, since its ends are values of the operator at points of the operands. Each condition of chapter 3 that uses a range has the form *this range lies inside that fixed set*: the place, 64 bits, the elements of an array, the numbers without 0. What lies inside a set stays inside when it gets smaller. The two conditions of the other form, *a comparison is always true* (`Q29901`) and *this `.check` never fits*, use the ranges of the types, and no test changes these (3.6). A place that nothing gets to refuses no number. Joining ways keeps the order as well, so the claim goes from place to place.

**What is lost.** A range forgets how two names hang together, and the head of a loop forgets a sum. So a refused line can be right. `ref/facts_attack.py` counts these cases: about one range in nine was wider than the values that came.
