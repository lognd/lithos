# Why the sums of page 24 hold

Status: current | it belongs to the pages that name it

**What is assumed.**

1. The map says the truth about the bytes: blocks, jumps, calls, starts, `frame`, the bytes at each call and start, cycles. The check of 24.6 reads this back.
2. A context runs on top of lower ones only. An interrupt brings it, or the runtime starts it: from the code of an interrupt, or from a lower context that has signalled. The one on top ends before the one below goes on (10.4, 10.8). After a fault or a panic none goes on.
3. No loop goes back more often than its bound, no function calls itself, and a C function keeps the numbers of its contract.
4. When something interrupts a context at depth `d`, an Arm comes to depth `up(d) + 32`, `up` the next multiple of 8, or `up(d) + 104` if the floats were used since the last entry. An ATmega comes to `d + 2`, and nothing interrupts its highest level. A call pushes nothing on an Arm and 2 bytes on an ATmega.
5. For the time: no instruction takes longer than its row in the part file and the waits of its lines and reads.

## The stack

A function is never deeper than its `frame`, and at a call not deeper than what stands there. So `deepest` is the most that a function needs with all that it calls; that is an induction over the calls, which form no ring.

At any moment cut the stack into parts, one for each context that has begun and not ended. A part begins behind the push of the interrupt that led to its context. What is left there of a handler or of the runtime when it starts a context belongs to the part of this context. If a lower context has started it, its part begins at the call of its function, and what stands there belongs to the lower one, for the code that starts is called by that one. So the parts have different levels, each higher than the one below (2), and the part of a context is at most `under + deepest`.

On an Arm the first part begins at a multiple of 8, and each push ends at one. So if a part begins at depth `b` and its level needs at most `n`, the next one begins at most at `b + up(n) + 32`, or `+ 104`: at `b` and the share of this level in the sum. Here `up(b + n) = b + up(n)`, and `up` never turns the order of two depths round. On an ATmega the share is `n + 2`, for an interrupt as for the call of a start. A level that is missing takes nothing away from the others. So no depth is above the sum over all levels.

*The sum is reached* by the run in which each level has the most under it and stands at the end of its deepest calls, after another context of its level has used the floats, when the interrupt comes that leads to the next level, and in which a fault comes on the highest level of an Arm. The map does not forbid this run. In a program it can be impossible, because two events never come together. So the number is exact for the map and an upper end for the program.

## The time

A *way* is a row of blocks along the edges of the map in which each loop goes back at most as often as its bound, counted anew each time that it is entered. It is as long as its blocks together. A block with a call has the longest time of the called function in it, and no way leads through a call that never returns. A start adds nothing, for the started context has a time of its own.

*Loops are nested or apart.* Each loop has one way in, its head. If two loops share a block, the head of one lies in the other, and then this one holds the other whole.

*Claim.* `longest` gives for a loop, or for a whole function, the longest way back to its head and the longest way out by each edge. This is an induction over the loops inside. Put one point in the place of each outermost inner loop. A way through that loop makes `k` turns and leaves by an edge `e`. Each turn is a way from the head back to it, `k` is at most the bound, and after a turn everything is possible that was possible before. So the longest way out by `e` is the bound times the longest turn, and the longest last part to `e`; both are known by induction. With these points in place of the loops no ring is left. Then one pass, in which each block comes after all that lead to it, finds the longest way to each.

A way that ends the program is no way to a return and is left out. A wait is an edge that has the entry in it, for the later run begins there.

*Both ends.* The upper end is the longest way when each block takes its most cycles and waits for each line in which it lies and for each read. By 5 no release takes longer. The lower end is the longest way when each block takes its least. It says how long the longest way takes at the least, not that every release takes so long.

*Sections.* A mask is raised at one line, and its restores name this line (23.6). So every block that is reached from the raise without its restore has the raise on each way to it. A loop whose head is such a block lies wholly in the section: if a restore stood in the loop, the way back to its head would have to pass the raise once more, and the raise is not in the loop, for it stands above the head. So the section is cut out like the body of a loop, and the claim holds for it too.
