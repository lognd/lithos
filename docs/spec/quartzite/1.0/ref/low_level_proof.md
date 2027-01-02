# Why 23a.4 holds

Status: current | it belongs to the pages that name it

**Claim.** If no run of the lines of a program has a race (23a.3), every run of its code is a run of its lines: the same borders in the same order with the same addresses and values, the same other contexts and transfers between the same two borders of each context, the same end.

**What is assumed.**

1. There is one core. A context that interrupts another one ends before the other goes on, or never ends.
2. The accesses of one context reach the memory in the order in which the core makes them. A volatile access and each access of a transfer happen as one whole.
3. What can come at one moment of a stretch can come at every moment of it, and no plain access brings it or holds it back: masks change, and transfers start and stop, at borders only, and at none that is a call, a start or a `ret`.
4. The code makes each border of the lines, in their order; if the values are the same, with the same operands. In a stretch it keeps the two conditions of 23a.2, and it ends if and only if the stretch ends.
5. No run of the lines breaks one of the other promises of 23.9.
6. A reset ends a run. The next one finds in RAM the `retained` items, and nothing else counts, for the start fills it.

**Words.** The *reach* of a stretch is what its lines touch and what they write if they run alone from the values and the memory that it finds when it begins. An access *meets* a stretch if another context or a transfer makes it while the context of the stretch stands in it, it touches a byte of the reach, and one of the two writes this byte. What a transfer does while a context sleeps meets no stretch of this context.

The next three parts are about items. Slots, `const` loads, resets and rings follow.

**The run beside it.** Take a run of the code and build a run of the lines beside it. While a context is somewhere inside a stretch in the code, it stands at the beginning of this stretch in the lines. What comes in the code comes in the lines too; by 3 it may come there. When the code gets to the next border, the lines run the whole stretch and then make this border.

The two runs *agree* if each context has the same values from before its unfinished stretch, and each byte of the memory is the same, but for bytes that an unfinished stretch writes. They agree at the beginning. As long as no access of the lines meets an unfinished stretch, they agree after every step:

- *A step of the code inside a stretch* changes only bytes that the stretch writes, by condition 2.
- *A context comes, or a transfer makes an access.* The access meets no unfinished stretch. So its byte is the same in both memories, or it writes a byte that no unfinished stretch touches.
- *The code of a stretch `S` gets to a border.* The lines of `S` meet no unfinished stretch of a context below, so the bytes that `S` touches were the same in both memories when it began. What has come since has written none of them: not in the lines, for it does not meet `S`, and not in the code, for by condition 2 the code writes no more than the lines. So the code has gone as it goes alone. Condition 1, taken for the memory as the others have left it, says that the lines, which run now, get the same values and leave the same bytes. The border has the same operands by 4. If it is a volatile access, it meets no unfinished stretch either, so it reads the same.

So both runs show the same borders and have the same end. A stretch without an end shows nothing, in the code as in the lines.

**If something meets a stretch.** Let `f` be the first access of the lines that meets an unfinished stretch `S`, of a context `C`. Up to `f` the two runs agree, and the one beside is a run of the lines. Change it in one point: let `C` go on in `S` to the first plain line that touches a byte of `f` so that one of the two writes, and let all that has come since the beginning of `S` come there. By 3 it may. `C` gets there as it does alone, since nothing has come yet. What comes then does what it did before, up to `f`, since nothing before `f` meets `S`. Then `f` is made while `C` stands in `S` behind that line. This is a race in a run of the lines, against what was given.

**Slots.** By 5 only plain lines of its own context reach a slot, and only through an address made from its own. The function of the slot can hand this address to nobody but a call (23.5). So before the first call that gets it no other function has it, and later any can. For the bytes of the slot the calls from that one on are the borders, and what lies between two of them is one long stretch, whatever else stands in it. Nothing meets such a stretch: no other context and no transfer reaches the slot, and no function called in it has the address. So the argument above holds with these fewer borders. A function in the place of its call can keep the address as well, so a call that gets it counts in both forms. Without such a call there is none, and nobody can tell whether the slot lies in the memory at all.

**`const` loads.** What lies in `rodata` never changes, and nobody notices a load from there. So a load whose address is known to lie there gives the same everywhere. Any other one counts as a line of its stretch, and condition 2 forbids it to a code whose stretch does not make it. That is what keeps it behind a check: where the check fails, the stretch goes another way.

**A call** with the lines of the function in its place loses three borders, and a stretch gets longer. No race hides in that. If something meets a plain line of the long stretch, it can by 3 come at any moment of it, so there is a run in which it comes in the short stretch of this line. That was a race before.

**A reset** can come between any two steps. The bytes of a `retained` item are written by volatile lines only, for a plain one would be a race. These are borders, so at every moment both runs have made the same of them, and the next run finds the same.

**A ring** has runs in which its hardware comes back to a part while the release that reads it is still open. A release begins and ends at borders, so if the run of the code is such a run, the one beside it is one too, and so is the changed one of the last step. Page 23a leaves them out on both sides: they end in a panic (14.4).

**Why condition 2 speaks of loads too.** A code could load a byte twice that its stretch never touches, and do something else if the two values differ. Alone it never does, so condition 1 is kept. An interrupt that writes this byte makes no race with the lines, and the code would show what no line does.

**Where it stops.** If a promise of 23.9 is broken, nothing is claimed.
