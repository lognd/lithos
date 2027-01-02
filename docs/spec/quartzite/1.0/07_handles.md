# 7. Handles

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A *handle* is a value that stands for a piece of hardware, such as a pin, a serial port, a channel of the copy hardware or the flash, or for work that the hardware does, such as a running transfer. This page says where a handle can be and in which state, and what a body owes when it is left. In an accepted program every operation finds its handle in a state that it can work with, nothing touches memory into which the hardware writes, and nothing changes memory that the hardware reads.

## 7.1 What you write and what you read

```quartzite
fn clear(f: &mut Flash[Locked], page: u16) -> void!FlashError {
    f.unlock();
    errdefer f.lock();
    try f.erase(page);
    f.lock();
}
```

The header is a promise: the flash comes in `Locked` and goes back `Locked`, on every way out. The commonest mistake is to forget one of the ways. Without the line `errdefer`:

```text
Q43103 typestate_exit_state_mismatch: `clear` leaves `f` Unlocked on Protected and Failed, promised is Locked
  --> store.qz:3:5
3 |     try f.erase(page);
  |     ^^^
  = fix: behind line 2: errdefer f.lock();
```

Such a fix is offered only when the program with it is accepted.

## 7.2 Where a handle is

- A handle comes from a claim (7.7), as a parameter, or out of a call. It is in one place at a time. `let g = f;`, `return f;` and a call that takes it without `&` take it out of its name. The name is *gone* then, and a use of it is `Q43005 linear_value_used_twice`.
- An operation on a handle in a state that it does not admit is `Q43101 handle_op_wrong_typestate`. So is a change through a `&`: what came as `&` is used and passed on, not changed and not given away.
- **Where ways meet, every way counts.** What a condition says is not looked at. `if k > 3 { f.unlock(); } f.lock();` is accepted; with `try f.erase(1);` in the place of `f.lock();` it is refused, for `f` may be `Locked`. The right side of `and` and `or` may not run, a loop may run any number of times.
- **A name stands for one handle in the whole body.** When it is gone a `let` may fill it again, which no other name allows (6.3), but only with that handle, else it is `Q43105 another_handle_in_name`. If it is not gone, it is `Q43007 handle_not_given_back`. A transfer is the same one when its channel and its memory are.
- In a body every handle that a call gives gets a name: `t.cancel();` alone, or `_` for a handle, is `Q43007`.
- In a call an element or a part counts as the whole: `inc(&mut buf[0])` and `sum(&buf[..n])` lend `buf`. `let head = buf[..8];` is a copy (5.5). No result is a reference: `Q20001 type_not_allowed_here`.
- A thing stands twice in one call only if both parameters are `&`: `swap(f, f)` is `Q43006 static_lent_twice`.
- No handle lies in an array, an option, a queue, a layout or a `static`, and no `if` and no `match` gives one: `Q20001`.

```quartzite
fn again(t: &mut Transfer<&mut [64]u8>[Running], rx: &Usart<Rx>) {
    let (c, b, _) = t.cancel();
    let t = c.start(to: b, from: rx.rxd);
}
```

With another buffer in the place of `b` it is `Q43105`: who lent that buffer would have it back and use it while the hardware writes into it.

A finding stands at the first word of the call, the `let` or the `return`; for a name that is read or filled, at the name; `Q43006`, `Q43204` and `Q25205` stand at the argument. Behind it only the ways go on that had none; behind `Q34006`, `Q34030`, `Q34135`, `Q43001` and `Q43021` all of them.

## 7.3 What a header says

| Parameter | Comes in | Goes back |
|---|---|---|
| `f: &Flash[Locked]` | in this state | as it came |
| `f: &mut Flash[Locked]` | in this state | in this state, on every way out |
| `f: &mut Flash[Locked -> Unlocked, on error \| cancelled -> Locked]` | `Locked` | `Unlocked` on the normal return, else `Locked` |
| `f: &mut Flash` | in any state | in the state in which it came |
| `t: &mut Transfer<&mut [64]u8>[Running]` | `Running`, with memory that was lent like this | the same transfer, `Running` |
| `f: Flash[Locked]` of a function | `Locked` | not at all: it is ended or returned |
| `f: Flash[Locked \| Unlocked]` of a task or a handler | in one of them, at each release | in one of them, at the end of each release |
| `s: shared Flash[Locked]` | so at the start of each `lock` | so at its end |

- `A | B` is one of two states, `_` is any. Right of an arrow `same` is the state in which it came, asked for each one by itself. A result says its state too: `-> Flash[Unlocked]`.
- A header with an arrow names every way out: each error, or `error` for those that it does not name; `none`; and `cancelled`, if a limit can stop the function (7.6). Else it is `Q43104 exit_state_unspecified`.
- `&mut Flash[Locked | Unlocked]` without an arrow is `Q20323 borrowed_state_set_undecided`: write `-> same`. An arrow without `&mut` is `Q20325 transition_not_on_mut`. A state or a way out that does not exist is `R20201 name_unresolved`, a way out that is named twice `R20203 duplicate_name`.
- Behind `&` and `&mut` the type is the same, with the memory of a transfer: `Q25205 quantity_type_mismatch`.

## 7.4 Ways out

A body is left at its end, by `return`, by `try`, and where a limit stops a wait; a block also by `break` and `continue`. The blocks that are left are taken from the inside out. The cleanups of a block run (14.5), then two things are asked:

- **What it owns is gone:** each handle that got its name in it, and in a function what came without `&`. Else it is `Q43007` at the brace or the word, `Q43008 linear_value_live_across_try` at the `try`, `Q43009 linear_value_live_across_wait` at the wait.
- **What goes back is there,** in the state that the header says; a result too. Else it is `Q43103`.

A panic is no way out: nothing is asked there.

```quartzite
fn send(ch: &mut DmaChannel, out: &[64]u8, n: int<0..=64>, tx: &Usart<Tx>) -> void!DmaError {
    let t = ch.start(to: tx.txd, from: &out[..n]);
    errdefer { let (ch, out, _) = t.cancel(); }
    try t.wait();
    let (ch, out, _) = t.finish();
}
```

Without the `errdefer` it is `Q43008` at the `try`: the hardware would go on with a buffer that the caller has back. A second `try` behind `finish` would run the cleanup when `t` is gone, `Q43005`. Then the part up to `finish` is a function of its own.

## 7.5 Calls

- A call computes its arguments, asks for all that it gets, and leaves each handle as its header says for the way out. The caller believes the header; on a way out that the header leaves out it counts with any state.
- Behind `try f(h)` the body goes on as after the normal return. A `catch`, an `orelse` and an arm of a `match` begin with the ways that they take.
- An outcome that is kept, `let r = t.wait();`, joins all its ways: `t` may be `Done` or `Running`. With `return f(h);` each way out of `f` is one of the body.

## 7.6 Limits

- A limit stops `await`, `sleep`, `print`, `t.wait()` and a call of a function that can be stopped. It does not stop `erase`, `write`, `cancel` and what waits in a cleanup.
- **A function can be stopped when it has such a wait outside of its cleanups.** This way out is called `cancelled`. It counts when a call of the function is under a limit, itself or through others; for a `pub` function and a header without a body it always counts.
- Such a header says how it waits: `fn get(k: u8) -> u8 waits;`, or `waits to its end;` if no limit stops it.
- A limit that is shorter than the work that it cannot stop is `Q34248 limit_too_short` (11.7).

## 7.7 Claims, contexts and run lines

- `let flash = board.flash.claim();` gives the handle of a block. A claim stands at the top level and holds for the whole program: in a body it is `Q43021 claim_not_at_top_level`. A second one of the same block is `Q43001 claimed_twice`. The store (15.7) lies in the flash: `board.store` and `board.flash` are one block.
- **What a task or a handler has is its own.** Its header has no `&`, else it is `Q20331 parameter_without_lender`: nobody is there who lends, but for a ring (7b.2). At the end of each release its handles are there, in a state of the header (`Q43103`), for the next release begins with them. Events, queues and shared objects are parameters too (11.2).
- A run line and an arrow are calls. `run store(flash) ..` with `task store(f: Flash[Unlocked])` is `Q43101`, for the claim gives a `Flash[Locked]`. A handle goes to one of them, else it is `Q43005`.
- A handler is started by its arrow and by nothing else: `Q34030 context_class_not_admitted`. A function that an arrow starts is a handler when it is marked `inside interrupt`, and also when it has a handle without `&`.

## 7.8 Locks

- In `lock s { .. }` the name `s` is the handle, as a `&mut`: at the start and at the end of the block in a state that `shared` names, else it is `Q43103`.
- A shared handle goes to a parameter with the same states, else it is `Q43101`: a function with `s: shared Flash` might leave it `Unlocked`, and others count on `Locked`.
- In a lock nothing waits (`Q34006`), no other lock stands (`Q34135`), and no object twice (`Q43006`); see chapter 11. `erase` waits. So one task owns the flash, and the others send it their data through a queue.

## 7.9 The flash and the copy hardware

| Written | What its header says |
|---|---|
| `board.flash.claim()`, `board.dma1.ch1.claim()` | a `Flash[Locked]`; a `DmaChannel` |
| `f.unlock()`; `f.lock()` | `f: &mut Flash[Locked -> Unlocked]`; `f: &mut Flash[_ -> Locked]` |
| `f.erase(page)`, `f.write(at, data)` | `f: &mut Flash[Unlocked]`, `-> void!FlashError waits to its end` |
| `let t = ch.start(to: buf, from: rx.rxd);` | takes channel and memory, gives a `Transfer[Running]` |
| `t.wait()` | `t: &mut Transfer<M>[Running -> Done, on error \| cancelled -> Running]`, `-> void!DmaError waits` |
| `let (ch, buf, n) = t.finish();` | takes a `Transfer[Done]`, gives back channel and memory, and the number of elements |
| `let (ch, buf, n) = t.cancel();` | the same from every state; `waits to its end` |

- One end of `start` is the register of a port that is there, `rx.rxd` or `tx.txd`. The other is memory: a `static` array of the body, `&mut buf`, or memory that came as a parameter, `buf`, or a part of either, `&mut buf[..n]`. The whole buffer is lent and comes back; until then its name is gone, like that of the channel. `M` is the memory as it was lent, `&mut [64]u8` or `&[64]u8`. A buffer that came as a parameter counts like a handle on this page, a `static` array while it is lent.
- Any other array, one of a `let`, a `var` or a `retained`, is `Q43204 dma_buffer_in_stack_frame`, also where it goes to a function that hands it on.
- A transfer goes to another function behind `&` or `&mut` only, and no function gives one back: `Q20001`.
- Rings and one-shots are on page 7b.

## 7.10 What this rests on

- `ref/handles.py`, with its reader `ref/handles_read.py`, is the reference: it prints each finding with its place, and refuses a text that it cannot read. `ref/handles.txt` has 775 programs in six groups, in the order in which a compiler learns the rules.
- `ref/handles_paths.py` has a reader of its own and follows every way through every body. Of 52,375 random programs it accepts the same 19,068, and the reference names every place that it names. Behind a first finding the reference can name one too many, for it keeps the states of each handle apart. `ref/handles_run.py` carried out 5,901 accepted ones on a machine with a flash lock, channels that write by themselves, limits and interruptions. None did harm.
- `ref/handles_wrong.py` makes 89 wrong versions of the reference. Each is found by five or more of the 775 programs. 510 times one of them accepts a refused program, and 351 times the machine comes to harm with it.
- The proof is in `ref/handles_proof.md`. It takes for granted that a stopped channel writes nothing more; that functions without a body, those of 7.9 too, do what their headers say; and that a `static` which a change of the mode fills again (10b) is filled between two releases.

Not claimed: that nobody else uses the port of a transfer that runs; that a page which you erase holds nothing of the program; that the port can call the channel (chapter 9); what a transfer writes between a panic and the reset; how long `erase` and `cancel` take (chapter 12).
