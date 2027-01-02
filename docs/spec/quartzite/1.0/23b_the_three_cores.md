# 23b. The three cores

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

The low-level form is the same for all cores, but some lines exist on one of them only, and each has its own table of interrupts, its own start and its own way into the panic path. This page is for those who write a back end, the start or the panic path. All other rules are in page 23.

## 23b.1 What you write and what you read

The unit `startup` of a Cortex-M0+, cut down to what this page is about: the table, a start that gives up at once, and the handler of a fault, which writes down where the core was and then waits for the watchdog.

```text
lir 1 thumbv6m
unit startup context start
data @start.table rodata default vectors align 128 = addr @__lk.stack.hi, addr @start.begin, addr @panic.fault, addr @panic.fault
data @panic.place retained default align 4 = zero 4
fn @start.begin() -> void noreturn { ; generated(start)
b0():
    trap #1
}
fn @panic.fault() -> void noreturn handler { ; generated(panic)
b0():
    v0: i32 = entry_sp
    v1: i32 = iconst 24
    v2: i32 = add v0, v1
    v3: i32 = load volatile v2
    v4: i32 = addr @panic.place
    store volatile v4, v3
    v5: i32 = addr @__lk.stack.hi
    sp_set v5
    jump b1()
b1() unbounded:
    jump b1()
}
```

A value does not live on when the stack is moved. With the `sp_set` above the store:

```text
refused stack: @panic.fault b0: line 18: v4 is from above a `sp_set`
```

## 23b.2 What each core has

| | `thumbv7em` | `thumbv6m` | `avr` |
|---|---|---|---|
| address | `i32` | `i32` | `i16` |
| alignment of a slot | 1, 2, 4, 8 | 1, 2, 4, 8 | 1 |
| `f32` | if the part has the unit (`Q34404`) | no | no |
| C functions | yes | yes | no |
| `volatile` | `i8` `i16` `i32` | `i8` `i16` `i32` | `i8` |
| `rodata` is read by | every load | every load | `const` |
| `mask_raise n` | with `priority_bits 4`: 16, 32 and so on to 240 | no | no |
| `wait` under `all` | yes | yes | no |
| `entry_sp` | yes | yes | no |
| `core wdr`, `within` | no | no | yes |
| `barrier` | `dsb` `isb` | `dsb` `isb` | no instruction |
| `wait` | `dsb` `wfi` | `dsb` `wfi` | `sleep` |
| `wait_open` | `dsb` `wfi` `cpsie i` `isb` | `dsb` `wfi` `cpsie i` `isb` | `sei` `sleep` |
| `trap #n` | `n` into `r0`, then `udf #0` | `n` into `r0`, then `udf #0` | enters the `trap` function (23b.5) |

- **Levels.** The numbers of the interrupts and of `mask_raise` are those that the core has in its registers. `priority_bits 4`, which the part file says, means that only the upper 4 bits of such a number exist. So the levels are the multiples of 16, and any other number is refused: with 8 the mask would hold nothing back. `priority_bits` is 3 to 7; a `thumbv6m` always has 2. Only `all` holds back an interrupt with the number 0. On an AVR the number is the place in the table.
- **Opening.** An AVR runs one more instruction before it lets an interrupt in, an Arm is sure to have let it in only behind an `isb`. So a `mask_raise` directly below a `mask_open` may let none in.
- **A store on its way.** On an Arm the next lines can run before a volatile store has reached its register. A handler that clears the flag of its interrupt has a `barrier` above its `ret`; without it the same interrupt can come once more.
- **`store volatile v0, v1 within 4`** is done at most 4 cycles after the volatile store on the line above, under `mask_raise all`. An AVR wants this for its watchdog and its EEPROM.
- A register that the instructions of a back end count on, such as one that is always 0, is set by the back end itself: first in the start, and in each handler.

## 23b.3 The table of interrupts

- An item marked `vectors` is the table. It is `rodata` of the unit `startup`, a program has one, and only in it `addr @f` names a function.
- **On an Arm** it holds `addr @__lk.stack.hi`, the start, and then for each place, in the order of the core, a handler or `zero 4`; `zero 28` leaves seven places empty. The first five of these places are for faults: their handlers are `noreturn`. The second of them is never empty. Every `trap` arrives there, for the start leaves the handlers of the next three off, as a reset does. In the word of a function the lowest bit is 1, which the linker sets. The alignment is at least 128 and at least the size of the table.
- **On an AVR** it holds jumps of 4 bytes: the start, then a handler in each place. The program has a function with the mark `trap` (23b.5).
- The start is a `noreturn` function without parameters, and no handler.

Another table is refused as `item`, and so is a unit `startup` without one.

## 23b.4 The start

- **Areas.** `__lk.sram1.bss.lo` and `.hi` are the first byte and the end of all `bss` items in the area `sram1`; for `data` `.load` is the place of its bytes in flash. The area `default` is called `flash` here for `rodata`, else `ram`. `__lk.stack.lo` and `.hi` are the ends of the stack. These addresses are multiples of 4, on an AVR of 2, so a loop over words fills an area and nothing else. Those of the stack are multiples of 8 on an Arm.
- Only the unit `startup` uses these names, and an address made from one reaches the whole area. An address made from an item reaches this item only, here too. Elsewhere, or given by a unit, they are refused as `name`.
- `bound sram1.bss / 4` counts the whole steps of 4 bytes in the area.
- **The start of an AVR** begins with interrupts off, so its list of masks holds the `all` of the core (23.6). One `mask_open` or `wait_open` lets them in; a `wait` before it is refused, for it would never end.
- **`sp_set v0`**: the stack ends at this address, on an Arm a multiple of 8, so what is pushed next lies below it. All slots are gone. It stands in a `noreturn` function without slots, and no value from above it is used below. An interrupt finds the old stack or the new one, never half of each. An Arm begins with the stack of its table, the start of an AVR sets it.
- The start of a Cortex-M4 leaves the trap for a division by 0 off, so that its instructions do what `udiv` and `sdiv` say. Before the first `f32` it sets the unit so that every NaN that it makes is `7fc00000`, in handlers too.

## 23b.5 The panic path

- **On an Arm** a `trap` is a fault like any other, also under a mask. `v0: i32 = entry_sp`, which can only be the first line of a handler, is the address at which the stack stood when the handler began. There lie the words that the core has pushed: first `r0`, 20 bytes behind it the address to which the interrupted function returns, 24 behind it the place where it was. If the 16 bits at this place are `0xde00`, a `udf #0`, it was a `trap`, and the first word is `n`. A trap in C is another `udf`, `0xdefe` with clang.
- When the stack was full these words are not there, and after a jump to a wrong address the place is no place. Each such load would be a second fault. So the handler loads the words only if all 32 bytes lie between the ends of the stack, and what stands at the place only if the place lies in the flash. If it does not, the record has the cause `.processor_fault` and the place as the core has pushed it.
- **Above its `sp_set` the handler of a fault uses no stack**, for it may be full: no slot, no call, and at most four values are needed at once, an `i64` counts as two. This holds for each handler that the table names for a fault, to its end if it has no `sp_set`, and for every other handler with one. Else it is refused as `stack`. A back end emits such a handler without the lines that save registers at the beginning. It uses `r0` to `r3`, `r12` and `lr`, which the core has saved.
- **On an AVR** `trap #n` enters the function with the mark `trap`, `fn @panic(v0: i16) -> void noreturn trap`. Its argument is `n`. Nothing calls it, and a second one is refused as `core`.
- What the path needs below its `sp_set` it keeps in a static.
- **In the panic path stands no `trap`**, in the handlers of faults, the `trap` function and all that they call: on an Arm a second fault stops the core until the watchdog resets the chip, on an AVR the path would enter itself for ever. It is refused as `call`. Only the `trap` directly below the call of a `noreturn` function may stand there, for nothing reaches it.

## 23b.6 What this rests on

- `ref/low_level.py` refuses what this page refuses, `ref/low_level_run.py` runs a start, masks, faults and `entry_sp`. The vectors of page 23 have both.
- `ref/low_level_attack.py` has a list of what may stand in each place of a table and lays the areas down byte by byte: 19,700 tables and 20,000 loops over areas, no difference.
- The part `start` of it goes every way through a start, a handler of a fault and what they call. No difference.
- The rows with instructions are judged by no program here. The interpreter ends at a `trap`: nothing here tests what then stands in `r0` and 20 and 24 bytes behind the stack.
- To check, for it is written from memory: in Arm DDI 0403 and DDI 0419 the words pushed at an exception and the place that a `udf` or a jump to a wrong address leaves there, that a push on a full stack in the handler of a fault stops the core, that the handlers of the three other faults are off after a reset, the lowest bit of a handler's word, the stack at a multiple of 8, that `cpsie` counts from an `isb` on, `wfi` under PRIMASK, the alignment of the table; in DDI 0403 the bits of BASEPRI, which bits of a priority decide who interrupts whom after a reset, SDIV, UDIV, CCR, FPSCR and FPDSCR; in DS40002061 that interrupts are off after a reset; in DS40002198 `sei`, `sleep` and `jmp`.

Not claimed: anything about another core; that a handler takes no longer than its budget.
