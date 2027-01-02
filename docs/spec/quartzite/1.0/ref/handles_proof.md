# Proof for chapter 7

Status: current | it belongs to the pages that name it

A *way* is one course through the text of a body. A *release* is one run of a context, a task or a handler. Memory counts as a handle here: a buffer that came as a parameter, and a `static` array.

## 1. Taken for granted

- **(a)** Every run follows ways of the text. For the proof all of them are possible: a condition has any value, a call ends in each way that its header or its body has, a limit strikes at each wait that it stops.
- **(b)** The operations of 7.9 and the functions without a body do what their headers say, on every way out. A channel is stopped when `wait` returns well, and after `cancel` it writes nothing more. A limit does not stop what the page says it does not stop.
- **(c)** A piece of hardware changes its state only through its handle, not in a C function either (chapter 19). A running transfer may end by itself; `Running` means that it can still write.
- **(d)** A claim gives the one handle of a piece of hardware, in the state of the table. The store of chapter 15 opens, writes and closes the flash, so the two are one piece.
- **(e)** While a `lock` is open no other context runs that has the object (chapter 11). No function calls itself.
- **(f)** Where a change of the mode gives a `static` its first value again (chapter 10b), that is done at the start of a release, and not while one is open. Else it would write into memory that a transfer of a background task has.

## 2. One handle, one name

**Lemma 1.** *At each moment one name holds a handle, or a transfer does that a name holds. A parameter behind `&` or `&mut` stands for the name in the call, which is not used before the call is back.*
Two claims of one thing are refused, and one in a body, which would run again. A run line or an arrow takes the handle for good; a second one is `Q43005`. A `let`, a `return` and a parameter without `&` empty the name that they take from, and no name is filled that is not empty. `start` empties two names, `finish` and `cancel` give both handles back. In a call a thing stands twice only behind two `&`, and through a `&` nothing changes. In a call an element or a part of a buffer counts as the buffer; a part that gets a name is a copy (5.5), and no function gives a reference back.

**Lemma 2.** *In one call of a body a name holds the same handle whenever it holds one.*
What a `let` gives depends on the names from which it takes: on a move it is their handle, behind `start` the pair of channel and memory, behind `finish` and `cancel` its parts, behind a function the handle that it got (Lemma 3 for its body, where every other handle is due elsewhere). If these names always hold the same handle, then so does what is given at this place, and a name filled at two places is compared (`Q43105`). So every place of a body has to do with one handle, and the code of a function, which is built for each handle that it is called with, has the right address.

**Lemma 3.** *A body that is left gives back what came behind `&mut`.*
It is there (`Q43103`), and it is the same one (Lemma 2). For a transfer that is the same channel and the same memory; its type says how the memory was lent, so a transfer that is started again writes only into memory that was lent for writing.

## 3. Sets are enough

**Theorem A.** *A body is accepted if and only if nothing is refused on any of its ways.*
The reference keeps for each name the set of its states. By induction on the length of a way, the set at a place holds the state that the way brings there: each step takes every state of the set along, sets are joined where ways meet, a loop is read until no set grows, and the cleanups are gone through at each way out with the sets of that way out. So what is refused on a way is found. The other direction: let a body have a finding, and take the first one on its ways, in the order in which the reference reads. Before it nothing was refused, so every way went on. A step changes a handle by its own entry in the header and by the way out, which is one for all handles of the call; it never asks how two of them stand to each other. So each state in a set is the one that some way brings, and on that way the finding is right. `same` speaks of the state at the start, so there is one reading for each such state.

A further finding behind the first can be one that no way has: there the sets do not know which states belong together. The verdict does not change.

## 4. The hardware

**Theorem B.** *In an accepted program every operation finds its handle in a state that it admits, and every release and every `lock` begins in a state that its header names.*
Induction over the steps of the whole program.
*The first release:* the run line is asked for the state that the claim gives, and nobody else has the handle.
*The next one:* the last release left each handle there, the same one (Lemma 3), in a state of the header (`Q43103`). No other context has it (Lemma 1), and by (c) it has not changed since.
*A `lock`:* the shared object began in a state of its type (`Q43101` at the claim). Every parameter that it goes to names the same states (`Q43101` at the call), and every lock leaves it in one of them. By (e) nobody else is in between, for nothing waits in a lock and no second one is open.
*An operation or a call:* by Theorem A it admits the state. Behind it the state is one that the header names for this way out: for an operation by (b), for a function because its body was asked at this way out. If the header does not name it, the caller counts with every state.
*A stopped wait* is a way out of each function between the wait and the limit. The reference finds them from the limit down through the calls. A cleanup is left at its end only, and no limit from outside reaches in.

**Theorem C.** *While a channel writes into memory nothing else touches it, and while a channel reads memory nothing changes it. When a function is back or a release has ended, no channel works on memory that somebody else holds.*
From `start` until it has ended the transfer holds the memory (Lemma 1), so the name of the memory is gone, and no other name stands for a part of it: each use is `Q43005`. A second name can have the same memory only behind two `&` of one call. Then the channel reads, for a `&` does not go behind `to:`, and through the other `&` nothing is written, no element either (`Q43101`). A transfer ends by `wait` and `finish`, or by `cancel`, by (b) with the channel stopped. What a body owns is gone when it is left (`Q43007`, `Q43008`, `Q43009`), so a transfer that it began has ended, or it stands in a parameter `&mut Transfer`. Then it has the memory with which that parameter came (Lemma 3), whose name is gone at the caller. A `static` array is there again at the end of a release: else a transfer or another name of the body would hold it, and that is refused. So nothing works on it when it gets its first value again (f). No array of the stack goes to a channel (`Q43204`), so also after a panic a channel writes only into memory that was given to it; and no `retained` one, whose two copies have check words that a channel does not write.

## 5. The reading ends

Sets only grow, and there are finitely many names and states. Calls form no ring by (e).

Theorem A is what `handles_paths.py` tests, which knows single states and no sets; B and C are what `handles_run.py` tests.
