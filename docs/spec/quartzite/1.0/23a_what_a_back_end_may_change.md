# 23a. What a back end may change

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A lowering writes the loads and stores of a program one after the other. A back end wants to make fewer of them, or make them in another order. This page says what it may change, what a program has to keep so that nobody notices, and what then holds. It is for those who write a back end, and for those who write a lowering and decide which lines are plain. The lines themselves are in page 23.

## 23a.1 Borders

A *border* is each volatile access, each `mask_raise`, `mask_restore`, `mask_open`, `wait`, `wait_open`, `barrier`, `sp_set` and `core` line, each call, the start of a function, each `ret` and each `trap`. A back end makes every border that the lines make: once, in their order, with the same operands.

What a run does between two borders is a *stretch*. It can lead through jumps and loops.

## 23a.2 What may change

Arithmetic is free: it may be done anywhere, twice, or not at all. In a stretch a back end may leave out, join, split, repeat and move plain loads and stores, on two conditions:

1. Whatever the memory holds when the stretch begins: if nobody else is at work, the lines behind it get the same values, and the memory holds the same bytes at its end.
2. It touches no byte that the stretch does not touch, and writes none that the stretch does not write. What it keeps for itself, on the stack or in the code, does not count.

In the example of 23.1, between `mask_raise` and `mask_restore`:

| Change | |
|---|---|
| load the second word first, or both with one instruction | allowed |
| load one of them twice | allowed |
| load one of them above the `mask_raise`, or take a value that was loaded there | not allowed: a load behind a border is made behind it |
| store what was loaded back into its word | not allowed: the stretch does not write this word |

- Two addresses are different only where the back end knows it: from their difference, or because they are made from two items or slots (23.5). An area of the linker is made of items, so it is no other one than these.
- **A slot** is reached by its own context alone. If its address goes into no call, it may live in registers. From the first call on that gets the address, or one made from it, every call is a border for its bytes, for a function may have kept the address. A call that gets the address counts as one also when its function stands in its place. No other line is one for them.
- **A `const` load** reads what nobody changes. Where the back end knows that the address lies in `rodata`, by its number or by a check above, the load may go over borders, be made twice, or not at all. Everywhere else it is like a plain load. In `if i < 4 { table[i] }` a load above the check has an `i` of any size: it can hit a register, and some registers lose a byte when they are read.
- **A call** of a function of the program can go, with the lines of this function in its place. The call, the start and the `ret` are then borders no more.
- A stretch without an end stays without an end.

## 23a.3 A race

While a context stands in a stretch, another context can come and run, or a *transfer* can go on: loads and stores that the hardware makes by itself. If one of these touches a byte that a plain line of the stretch touches, and one of the two writes, that is a *race*. It is one whether the other comes before the plain line or after it. What a C function touches counts as plain, between its call and its return.

So bytes that two contexts use need one of three things:

- volatile lines in the context that can be interrupted. One line moves one word, so this is enough for a flag, not for a pair of values;
- a mask around the plain lines that holds the other context back;
- for a transfer: plain lines only above the border that starts it and below the one that sees its end.

What no mask holds back:

- A transfer.
- A fault. What the panic path reads of the program is therefore written by volatile lines.
- A reset. The next run reads the `retained` items, so a plain store into one is a race, always. With volatile stores the old copy of a value is still whole while the new one is written (15.6).

A context that sleeps stands at a border. The interrupt that ends the sleep comes in the stretch behind the `wait`, and can race with a plain line there.

The transfer of a ring has no end. Plain lines read the part that their release has got (7b.2). Runs in which the hardware comes back to this part too early are left out below: there the release is late, which is a panic.

## 23a.4 What holds

**If no run of the lines of a program has a race, every run of its code is a run of its lines:** the same borders in the same order, but for those of a call that has gone (23a.2), with the same addresses and values; between the same two borders of a context the same other contexts, and the same accesses of transfers, which read the same values; and the same end, or the same moment at which a reset comes.

The registers answer both runs alike. Nothing is said about time.

Why every event is a border, also one that has nothing to do with a transfer: a back end cannot know which store starts one. Without this rule it would keep a buffer in registers, read it once, and never see what the transfer has written. The price is that some loads are made again.

## 23a.5 What this rests on

- **The proof** is in `ref/low_level_proof.md`. It needs one core on which a context ends before the one that it has interrupted goes on, accesses that reach the memory in the order of the instructions, volatile accesses that are whole, and masks and transfers that change at borders only.
- **The search**, `ref/low_level_orders.c`, takes every program of up to five lines on two bytes: plain and volatile loads and stores, copies, events and masks. One interrupt with up to two accesses comes at any moment, or one transfer runs between its two events. Of 749 million such pairs 391 million have no race. Each code of up to five accesses that 23a.2 allows shows in them what the lines show.
- **Every part of the rule is needed.** With any of 11 weaker rules the same search finds a program that shows what no order of the lines can give: a mask line, a volatile store that another context waits for, or one of the two events of a transfer is no border; a value from before a border is used behind it; a byte that the stretch does not touch is stored back; a race where the line only reads, where the other only reads, where both write, or with a transfer does not count; a mask holds a transfer back.
- **Larger programs**, `ref/low_level_nest.c`: three contexts one above the other and a transfer, on four bytes, with branches. Of 2,000,000 random ones 1,203,337 had no race, and none showed a difference. In 286,605 of them something came in the middle of a stretch whose code was not that of the lines.
- **What these two do not have** is searched by `python3 -I ref/low_level_reach.py`: slots whose address a function keeps, loads from a table above and below the check of their index, a reset between any two stores, functions in the place of their calls, rings. It goes through all short programs, and through 1.7 million codes of those with a slot. No counterexample, and each weaker rule has one.
- `ref/low_level_run.py` finds a race when it runs a program. It agrees with the machine of the search on 100,000 runs.

Not claimed: that a program has no race, which the levels and ceilings of chapters 10 and 11 give to a lowering; anything on two cores; that the three cores keep the order of accesses as the proof needs it, to check in Arm DDI 0403 and DDI 0419 (memory ordering) and in DS40002198.
