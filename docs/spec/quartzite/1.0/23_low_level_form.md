# 23. The low-level form

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

Between the language and the instructions of a processor stands one small language, the *low-level form*. A *lowering* writes it, one *unit* for each context; a *back end* turns units into instructions. This page is for the authors of both: what every line does, to the last bit, and what is refused. Page 23a has what a back end may change, page 23b what differs between the cores, the start and the panic path. Users meet the form only in the file `<program>.lir`.

## 23.1 What you write and what you read

A task takes two words of a shared object under a mask and gives a register their difference:

```text
lir 1 thumbv7em priority_bits 4
unit ctx.report context report
data @rt.shared.refs bss default align 4 = zero 8
fn @ctx.report.step() -> void { ; esc.qz:31:1
b0():
    v0: i32 = addr @rt.shared.refs ; esc.qz:32:14
    v1: mask = mask_raise 64
    v2: i32 = load plain v0
    v3: i32 = iconst 4
    v4: i32 = add v0, v3
    v5: i32 = load plain v4
    mask_restore v1
    v6: i32 = sub v2, v5 ; esc.qz:33:18
    v7: i32 = iconst 0x40013834
    store volatile v7, v6 ; esc.qz:34:5
    ret
}
```

`; file:line:column` is the place in the source. *Plain* loads and stores may move, but not over a *border* (23a.1): `mask_raise`, `mask_restore`, the `volatile` store and `ret` are borders here.

A unit that breaks a rule of 23.8 is refused before a back end sees it. That is a `defect of the tool`, never a mistake in a program. Without the `mask_restore`:

```text
refused mask: @ctx.report.step b0: v1 is still up at the `ret`
```

## 23.2 The text

```text
build  := unit { unit }
unit   := "lir 1 " core NL "unit " name " context " name NL { data } { extern } { fn }
core   := "thumbv7em priority_bits " ( "3" | "4" | "5" | "6" | "7" ) | "thumbv6m" | "avr"
data   := "data @" name " " kind " " name [ " vectors" ] " align " int " = " init { ", " init } NL
kind   := "rodata" | "data" | "bss" | "retained"
init   := hexbytes | "zero " count | "addr @" name [ " + " count ]
extern := "extern @" name "(" [ type { ", " type } ] ") -> " ( type | "void" ) NL
fn     := "fn @" name "(" [ params ] ") -> " ( type | "void" ) [ " noreturn" ] [ " handler" | " trap" ] " { ; " place NL { slot } block { block } "}" NL
slot   := "slot s" int " " count " align " int NL
block  := "b" int "(" [ params ] ")" [ " bound " ( int | name " / " count ) | " unbounded" ] ":" NL { "    " line end } "    " last end
end    := [ " ; " place ] NL
params := given { ", " given }
given  := value ": " type
type   := "i1" | "i8" | "i16" | "i32" | "i64" | "f32" | "mask"
place  := path ":" int ":" int | "generated(" name ")"
line   := given " = " give | act | call
last   := "jump " to | "br " value ", " to ", " to | "ret" [ " " value ] | "trap #" int
to     := "b" int "(" [ values ] ")"
values := value { ", " value }
call   := "call @" name "(" [ values ] ")"
act    := "store plain " value ", " value | "store volatile " value ", " value [ " within " count ] | "mask_restore " value | "mask_open"
        | "wait" | "wait_open" | "barrier" | "sp_set " value | "core " name
give   := call | "entry_sp" | "iconst " num | "fconst " hex | "addr @" name [ " + " count ] | "slot_addr s" int | "mask_raise " ( "all" | int )
        | "load " ( "plain" | "const" | "volatile" ) " " value | "select " value ", " value ", " value | two " " value ", " value | one " " value
two    := "add" | "sub" | "mul" | "udiv" | "sdiv" | "urem" | "srem" | "and" | "or" | "xor" | "shl" | "lshr" | "ashr"
        | "icmp." ( "eq" | "ne" | "ult" | "ule" | "slt" | "sle" ) | "fadd" | "fsub" | "fmul" | "fdiv" | "fcmp." ( "oeq" | "olt" | "ole" | "uno" )
one    := "not" | "zext" | "sext" | "trunc" | "fneg" | "fabs" | "fsqrt" | "itof.s" | "itof.u" | "ftoi.s" | "ftoi.u" | "bitcast"
```

`name` is `[A-Za-z_][A-Za-z0-9_.]*`, `value` is `v` and an `int`. `int` is a decimal number without leading zeros, `count` one above 0. `num` is an `int` below 65536 and from there up a hexadecimal number, `0x10000`. `hex` is eight hexadecimal digits, `hexbytes` two or more, an even number; digits above 9 are small letters. A `path` is as the project spells it, all else is ASCII. NL is one line feed.

There is one spelling. In each function blocks, slots and values are counted from 0 in the order in which they stand, parameters before the lines of their function or block. A `place` stands only where it differs from that of the line above.

## 23.3 Values

- `i1` `i8` `i16` `i32` `i64` are patterns of so many bits, without a sign: the operation says how it reads them.
- `f32` is the 32 bits of a number in IEEE 754 single precision.
- `mask` is what a `mask_raise` found (23.6): no parameter, argument, result or operand of `select`.
- An `i1` is 1 for true, 0 for false. In memory a truth value is an `i8`.
- Every value is given once, and every way to a use of it passes that line.

## 23.4 Arithmetic

Every input has a result, which depends on nothing else, and no operation stops the program: a check that the language wants is a comparison and a `br` to a `trap`.

`u(a)` is the pattern `a` read without a sign, `s(a)` read in two's complement, `w` the width of the result in bits. The result is the last column modulo `2^w`. Operands and result have one type unless the table says another.

| Operation | Types | Result |
|---|---|---|
| `iconst n` | `i1` to `i64` | `n`, at most `2^w - 1` |
| `add` `sub` `mul` | `i8` to `i64` | `a + b`, `a - b`, `a * b` |
| `udiv` | `i8` to `i64` | `u(a) / u(b)` rounded down; 0 if `b` is 0 |
| `sdiv` | `i8` to `i64` | `s(a) / s(b)` rounded toward 0; 0 if `b` is 0. So the least number divided by -1 is itself |
| `urem` `srem` | `i8` to `i64` | `a - q * b`, `q` from `udiv` or `sdiv`. So `a` if `b` is 0 |
| `and` `or` `xor` `not` | `i1` to `i64` | bit by bit |
| `shl` | `i8` to `i64` | `a * 2^u(b)`. So 0 from `u(b) = w` on |
| `lshr` `ashr` | `i8` to `i64` | `u(a) / 2^u(b)`, `s(a) / 2^u(b)`, rounded down. So 0, or -1 for `ashr` of a negative number, from `w` on |
| `icmp.eq` `.ne` `.ult` `.ule` `.slt` `.sle` | `i8` to `i64`, gives `i1` | `a = b`, `a != b`, `u(a) < u(b)`, `u(a) <= u(b)`, `s(a) < s(b)`, `s(a) <= s(b)` |
| `zext` `sext` | to a wider integer | `u(a)`, `s(a)`. `sext` of the `i1` 1 is -1 |
| `trunc` | to a narrower integer | `a` |
| `select c, a, b` | `c` an `i1`, `a` and `b` any | `a` if `c` is 1, else `b` |
| `addr @x + n` | gives an address | byte `n` of the item `x`, or its end |
| `slot_addr s0` | gives an address | the first byte of the slot |

For `f32`:

| Operation | Result |
|---|---|
| `fadd` `fsub` `fmul` `fdiv` `fsqrt` | the exact result, rounded to the nearest `f32`, half way to the even one; infinite from the size `2^128 - 2^103` on. Small results keep the step `2^-149`. A product and a sum are two roundings |
| - where they have no result | the one NaN `7fc00000`: an operand is a NaN, inf - inf, 0 * inf, 0 / 0, inf / inf, the root of a number below 0 |
| - where they give 0 or infinity | a sum that is 0 is +0; only `-0 + -0` and `-0 - +0` are -0. A product or quotient is negative if one operand is and the other is not, 0 and infinity too. Any other `x / 0` is infinite. The root of -0 is -0 |
| `fneg` `fabs` | bit 31 turned over, cleared. The other bits stay, in a NaN too |
| `fcmp.oeq` `.olt` `.ole` | gives `i1`: `a = b`, `a < b`, `a <= b`. +0 equals -0. With a NaN 0 |
| `fcmp.uno` | gives `i1`: 1 if an operand is a NaN |
| `itof.s` `itof.u` | from `i32`: `s(a)`, `u(a)`, rounded in the same way |
| `ftoi.s` `ftoi.u` | to `i32`: the fraction is cut off. Outside the range the nearer end of it, for a NaN 0 |
| `fconst` `bitcast` | the bits that stand there; the same bits as `i32` or `f32` |

## 23.5 Memory

A `data` line is an *item*. Behind its kind stands its memory area; `default` is the one that the program has for this kind. A `slot` belongs to one call of its function. The first byte of a number is its lowest.

| Kind | At the start of the program |
|---|---|
| `rodata` | its bytes, for ever |
| `data`, `bss` | its bytes; 0 |
| `retained` | what the last run left; anything after power-on |
| slot | nothing, until its call writes it |

| Class | Types | Use |
|---|---|---|
| `plain` | `i8` to `i64`, `f32` | RAM and slots, on an Arm `rodata` too. A back end may change it as page 23a says |
| `const` | the same, loads only | `rodata`. Nobody changes it, so a back end may do more (23a.2) |
| `volatile` | `i8` `i16` `i32`, on an AVR `i8` | one instruction of this width, once, in the order of the lines |

- The address of an access is a multiple of its width in bytes, and so is the `align` of its item or slot, for the linker may take any address that this allows. On an AVR every address will do.
- An access lies wholly in one item or slot. A volatile one may lie outside them all: that is a *register*, and what a load of it gives comes from the hardware.
- The first operand of a store is the address.
- An address that `add`, `sub`, `select`, a jump or a call has made from that of an item or a slot reaches this one only.
- The address of a slot, and what `add`, `sub`, `select` or a jump makes from it, is an operand of these three, an argument of a jump or a call, or the address of a plain access, nothing else.
- A store into `retained` is volatile: a reset can come at any moment, and the next run finds what stands there (23a.3).
- Page 23b has `vectors`, `within n` and the names `__lk.` of the linker.

## 23.6 Masks, waits, handlers

Each function keeps a list of the masks that it has raised. It is empty when the function begins; in a `handler` and in the start of an AVR it holds the `all` that the core has raised.

| Line | What it does | The list |
|---|---|---|
| `v0: mask = mask_raise all` | from here on no interrupt comes | `v0` is added |
| `v0: mask = mask_raise n` | from here on none comes whose number is `n` or more; a smaller number is more urgent. `n` is a level of the core (23b.2). What was held back before stays so | `v0` is added |
| `mask_restore v0` | as it was before the line of `v0` | `v0` is the last, and goes |
| `mask_open` | every interrupt may come | holds one `all` and nothing else, and it goes |
| `wait` | sleeps until an interrupt wants to come; it may end sooner | is empty, or on an Arm holds one `all` and nothing else |
| `wait_open` | sleeps and opens as one step: an interrupt that wanted to come before ends the sleep too, and runs before the next line | as for `mask_open` |
| `barrier` | what stands above it is done, for all hardware, before anything below it begins | |
| `core wdr` | the instruction that feeds the watchdog of an AVR | |

- On each line the list is the same, whatever way led there.
- At a `ret` it is as at the beginning: no way leads from a `mask_raise` to a `ret` without its `mask_restore` or a `mask_open`. So each way out of a `lock` has one. Only a `trap` may stand under a mask: to open it first would show a change that is half done.
- While it is not empty, no function is called that has a `mask_open`, a `wait` or a `wait_open`, or calls one that has.
- What waited comes when the mask goes, or some lines later; behind a `wait_open` it comes before the next line. Of several the smallest number comes first.
- A `handler` is entered by an interrupt or a fault: no parameters, no result, and nothing calls it.
- An interrupt comes into a handler only if its number is smaller than that of the handler; on an AVR only the mask decides. A fault comes through every mask, and its handler never returns.

## 23.7 Calls, loops, ends

- A call names a function of any unit, or an `extern`: a C function, only on an Arm, which touches its own data, its stack and what its arguments point to (19.2). Its types are `i32`, `i64` and `f32`. C hands over a smaller number as an `i32`: the lowering widens it by `sext` if the C type has a sign, else by `zext`, and cuts a result with `trunc`. No function calls itself, directly or not.
- A `noreturn` function has no `ret`, and a call of it stands directly above a `trap`.
- `br v0, b1(), b2()` goes to `b1` if `v0` is 1, else to `b2`. The parameters of a block change all at once.
- Something leads to every block. No jump leads to `b0`, which has no parameters. A loop is entered only at its first block, which says how often the loop goes back to it after each entry: `bound 8`, at most 8 times; `bound sram1.bss / 4`, once for each 4 bytes of this area, only in the unit `startup`; `unbounded`, only in a `noreturn` function.
- `trap #n` ends the program: the panic path begins and finds `n`, at most 65535, the number of the place (23b.5).

## 23.8 What is refused

The first broken rule of this table is named, and the first function or item in the text that breaks it; for `text` the line.

| Name | Refused |
|---|---|
| `text` | what the grammar does not have, and every second spelling |
| `name` | a name given twice, or used and not given; two units of one name. The same `extern` may stand once in each unit |
| `item` | `bss` or `retained` that is not one `zero`, an alignment that is no power of two, an `addr` past the end, or of a function outside `vectors`, a wrong table of interrupts, a `startup` without one (23b.3) |
| `flow` | a block that nothing leads to, a jump to `b0` or to a block that is not there, a loop with two ways in or without a bound, a bound that 23.7 does not allow |
| `value` | a use that some way reaches without the value |
| `type` | types, or a number, that 23.4 to 23.7 do not have |
| `core` | what the core does not have (23b.2), units whose first lines differ |
| `call` | a ring of calls, a call of a `handler` or a `trap` function, one of a `noreturn` function without its `trap`, a `ret` in such a function, a `trap` in the panic path (23b.5) |
| `slot` | a slot that is not there, its address in a place that 23.5 does not name |
| `mask` | a line that finds another list than 23.6 wants |
| `stack` | `sp_set`, `entry_sp`, a slot, a call or a value where 23b does not allow it |
| `window` | `within` without a volatile store on the line above, or without `all` |

## 23.9 What no verifier can see

Nothing is undefined in silence. Overflow, a shift by the width or more, a division by 0, a NaN: all have their result in 23.4. Five things depend on the run. The lowering promises them, from what the compiler has proved, and an interpreter stops a run that breaks one:

| Promise | Broken by |
|---|---|
| `inside` | an access over the end of an item or slot, or to another one than its address was made from; outside them all, if it is plain; to `rodata`, if it stores, or is plain on an AVR; outside `rodata`, if it is `const`; to a slot, unless it is a plain line of its own context during its call |
| `aligned` | an address, or an `align`, that is no multiple of the width; an `sp_set` on an Arm to no multiple of 8 |
| `written` | a load of a byte that nothing has written: of a slot in this call, or of an item before the start has filled it |
| `bound` | a loop that goes back more often than its head says |
| `race` | a race (23a.3) |

The depth of the stack is no promise: the linker adds it up (`Q98001 stack_bound_exceeded`). A loop without an end is no fault, and no back end takes it away.

## 23.10 What this rests on

- `ref/low_level.py` refuses by 23.8, `ref/low_level_sums.py` computes by 23.4, `ref/low_level_run.py` runs a program. The `.txt` beside each has its vectors: 544 texts, 669 lines of arithmetic and 342 runs with their answers.
- Each part has a second program that finds the answer another way (`ref/low_level_attack.py`); no difference is left. Arithmetic: one full adder, bit by bit, and the floating point unit of a PC; all pairs of `i8`, 2.2 million lines. Refusals: a walk through every state that a function can reach; 100,000 random functions. Text: the grammar of this page; 50,000 changed texts. Masks and interrupts: contexts as calls inside calls; 100,000 programs. Memory: an owner for each byte; 100,000 programs with handlers, C functions and transfers. Slots: calls that know which of theirs are alive; 100,000 programs. 10,000 correct random programs were accepted, 18,730 planted mistakes refused by their names.
- Each of 82 wrong versions was found, and at least five vectors see it.
- What the cores themselves do is to check, with the list in 23b.6.

Not claimed: that a lowering writes the right program; how long a line takes.
