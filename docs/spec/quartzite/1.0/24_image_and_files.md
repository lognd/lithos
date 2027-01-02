# 24. What an image says of itself

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

`lithos build` writes the *image*, the bytes that go into the chip, and a *map*, a text that says for each byte whose it is and for each function what it needs of stack and time. The report takes its numbers from the map. This page says what the files are, how stack and time are counted, and what is checked before any file appears.

## 24.1 What you write and what you read

You write the size of the stack, `runtime { ..board.runtime, stack: 4KiB }`, and read the map. This one is of a program that blinks, cut short:

```text
map 1 thumbv7em 3f9ac1d2
memory flash 0x08000000 524288 line 8 waits 0
memory sram1 0x20000000 81920
context blink level 1 ctx.blink.step
..
0x08000a68 96 code rt.run_1 runtime frame 16
..
  0x08000a90 28 b1 bound 1 12..17 starts blink at 16 -> b1 b2
..
0x08000ac8 32 code ctx.blink.step blink.qz:3 frame 16
  0x08000ac8 22 b0 13..19 reads 1 calls drv.pin.set at 16 -> b1
  0x08000ade 6 b1 5..8 ret
  0x08000ae4 4 pool
0x08000ae8 24 code drv.pin.set st.gpio frame 8
..
0x20000000 4096 stack
0x20001000 1 static blink.on blink.qz:4
```

The 32 bytes from `0x08000ac8` on are the code of `blink`, line 3 of the source. Its first block takes 13 to 19 cycles and calls `drv.pin.set` with 16 bytes on the stack. `ref/image_sums.py` explains every word.

The commonest mistake is a stack that is too small:

```text
Q98001 stack_bound_exceeded: the stack can need 312 bytes and has 256; the deepest path is start > start.clock > start.wait 136, ctx.blink.step > drv.pin.set 72, rt.tick > rt.release 104
  --> blink.qz:1:35
1 | runtime { ..board.runtime, stack: 256B }
  |                                   ^^^^
  = fix: stack: 312B
```

## 24.2 The files

They lie in `derived/build/` and have the name of the program:

| File | For |
|---|---|
| `blink.elf` | a debugger: bytes, names, the line of each instruction, the type of each object in RAM; no `var` |
| `blink.bin`, `blink.hex` | other tools that write a chip: the flash from its first address to the last one in use |
| `blink.uf2` | the drive of an RP2040; only for this chip |
| `blink.map` | you, the report and `lithos explain` |
| `blink.lir` | authors of a back end (chapter 23) |
| `report.txt`, `report.json` | chapter 18 |

- `.elf`, `.bin`, `.hex` and `.uf2` hold the same bytes at the same addresses.
- No file has a date or a path outside the project in it (22.6).
- **The hash of an image is the SHA-256 of its `.bin` with four bytes at 0.** These four then get its first eight digits as a number, `0x3f9ac1d2`, for the record of a panic (14.7). The same digits stand in the map, the report and the record of a bring-up (17.6).

## 24.3 Each byte has one owner

- A row has an address, a number of bytes, a kind, a name and an owner: a line of the source, a driver, `runtime`, `start` or a C file. `stack`, `free` and `gap`, which alignment leaves, have no owner.
- **The rows of a memory follow each other from its first byte to its last.** The blocks of a function, and the constants between them, fill its row in the same way.
- What is not `free` is in use. An object or a sum that does not fit into the part is `Q88003 region_capacity_exceeded` (15.5), a sum above the `budget` is `Q88101 size_budget_exceeded` (18.9). Both name the largest rows.
- The pages of the store and a boot loader are memories of their own, so `flash` is what a program can have.
- Two memories of a part file that overlap are `Q88002 placement_region_overlap`; a file without one for code or data is `Q88001 placement_no_region`.

## 24.4 The stack

All contexts share one stack. Those of one level never interrupt each other (10.4), so the most that it can need is a sum with one number for each level:

1. **The deepest path of the level.** A function needs its `frame`, or, while it calls another one, the bytes that stand there and what the other one needs. What lies under a context where the runtime starts it, `starts blink at 16`, counts for its level.
2. **What the core adds** when something interrupts this path:

| Core | Adds |
|---|---|
| Cortex-M4F, Cortex-M0+ | what is missing to a multiple of 8, then 32 bytes, or 104 if a function of this level uses `f32` |
| ATmega | 2 bytes, at the highest level nothing. Each call takes 2 as well |

Above, 16 bytes of the runtime, 16 of `ctx.blink.step` at its call and 8 of `drv.pin.set` make 40, and 72 with those of the core.

- A fault interrupts the highest level of a Cortex-M too. The panic path then takes a stack of its own (14.6), counted in the same way.
- One function with `f32`, or `float` in C, counts for its whole level, for the contexts of a level can follow each other without a new entry.
- A sum above `stack:` is `Q98001 stack_bound_exceeded`.

## 24.5 The time

- **The time of a function is that of its longest way from the entry to a return.** Each time that a loop is entered it goes back as often as its bound allows. A call has the time of the called function in it, a start has not. A way that ends in a panic does not count.
- It has two ends. The lower one takes the least cycles of each instruction and no wait. The upper one takes the most, and waits for each line of the flash, here 8 bytes, in which a block lies, and for each load from the flash, on every pass, as without a cache.
- The report prints both, and a budget is held against the upper one: `Q64501 budget_estimate_exceeded`.
- A wait (11.7) ends one run of a body, and a later run goes on behind it. So the way goes on there and has the entry in it once more.
- A section under a mask is counted from its raise to its own restore, with all that lies between them. Chapter 12 takes this time.

## 24.6 What is checked before a file appears

The check knows the bytes, the map and the part file, nothing else. It shares one table with the back ends, that of the instructions, which is compared with the assembler of another compiler.

| It looks at | It finds, for example |
|---|---|
| the files | a byte that differs between two of them |
| the rows | a byte with two owners, or with none |
| each block | an instruction that the core does not have; a jump into the middle of a block |
| jumps and calls | a call that goes elsewhere than the map says; a computed jump that is no return |
| the stack pointer, on every way | a `frame` that is 4 bytes off; two ways that meet at different depths |
| cycles and loads | a division counted as an addition |
| loops and masks | a loop without a bound, or with two ways in; a way from a raise to a return without its restore |
| the table of interrupts | an entry that leads to the wrong handler |
| the start (15.2) | a load from RAM that nothing has filled yet |
| the addresses of registers | a store into a block that nobody has claimed |
| steps that a chip wants close together | a slow load between them: `Q92001 protected_window_missed` |

- A test for each line puts such a fault into a good image.
- When one fails, no file appears. All but the last are a `defect of the tool` (22.5).
- Taken as true, since no byte shows it: the bound of a loop, which the compiler has proved (chapter 6), the cycles and waits in the part file, the contract of a C function.

## 24.7 What this rests on

- `ref/image_sums.py` reads a map as a build writes it and gives sizes, stack and times, or the first byte with a wrong owner. `ref/image_sums.txt` has 340 maps with their answers; what 135 of them show, the one above among them, was counted by hand.
- `ref/image_sums_attack.c` knows no sum and no rule for loops. It marks every byte, lets interrupts come at every point of every context, and goes every way through the blocks. It agrees on 112,500 random maps and finds each of 46 wrong versions. `ref/image_sums_proof.md` says why the sums hold.
- To check: what a Cortex-M pushes, and the multiple of 8 (DDI 0403, DDI 0419: exception entry, CCR, FPCCR); the 2 bytes of an ATmega (DS40002198: `CALL`; DS40002061: interrupts).

Not claimed: that no release takes longer than the upper end, for a transfer can hold the bus and the core reads ahead of a jump, so times stay ASSUMED (18.4); that the deepest path is ever taken; room for a second fault while the first one is being entered.
