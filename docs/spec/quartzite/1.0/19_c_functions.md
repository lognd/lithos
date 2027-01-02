# 19. Calling a C function

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A program can call a function that was written in C: a filter from a library, a decoder that has worked for years. Such a function computes and does nothing else. The tools do not read C, so a person says how long the function runs and how much stack it needs, and answers for that. This page says how it is declared and called, what the tools check all the same, and what rests on that person.

## 19.1 What you write and what you read

The C source, compiled to `filter/fir.o`, begins with

```c
int16_t fir_q15(const int16_t *x, uint32_t n)
```

In the program stands:

```quartzite
extern "C" lib "filter/fir.o" {
    fn fir_q15(x: &[]i16) -> i16 budget 20us stack 64B
        assumed("64 samples took 9us on the bench", expires: 2027-12);
}

fn level_of(samples: &[]i16) -> i16 {
    return fir_q15(samples);
}
```

The commonest mistake is a contract that leaves something out:

```text
Q29203 extern_contract_incomplete: `fir_q15` does not say how much stack it needs
  --> adc.qz:2:8
2 |     fn fir_q15(x: &[]i16) -> i16 budget 20us
  |        ^^^^^^^
  = help: with `-fstack-usage` the C compiler prints it for each function; add those that it calls, then write `stack 64B`
```

## 19.2 The contract

- `lib` names object files and archives, `.o` and `.a`, with their paths from the directory of the program; several stand behind each other, `lib "filter/fir.o", "filter/libgcc.a"`. The report has the hash of each file. Only what the called functions reach gets into the image and is looked at. Compile with `-ffunction-sections -fdata-sections`: without them all functions of a file are one piece.
- The name behind `fn` is the one of the C source. A function in C++ has it if it is `extern "C"` there.
- `budget` is the longest time of a call and `stack` the deepest use of the stack, with the functions that it calls, for everything that this program passes to it. `assumed(..)` says where the numbers come from. It stands behind each function and counts as a waiver (18.6).

Who writes it answers for four sentences:

1. The C source has these types in this order. An object file does not say them, so nobody compares.
2. No call needs more than `budget` and `stack`.
3. A call reads and writes its own data, its own stack and what its arguments point to, and nothing else.
4. It keeps no address for a later call.

## 19.3 What goes in and what comes back

| In the block | In C |
|---|---|
| `u8` to `u64`, `i8` to `i64` | `uint8_t` to `uint64_t`, `int8_t` to `int64_t` |
| `mV<u16>`, `fixed<i16, frac: 15>`, `pct<u8>` | the integer: C sees the count of steps (3.2), here millivolts, parts of 32768, percent |
| `bool` | `bool` |
| `f32`, where the chip has a unit for it | `float` |
| `&[]T`, `&mut []T` | two parameters, `const T *x, uint32_t n` and `T *x, uint32_t n`; `n` counts elements, not bytes, and can be 0 |
| `&[8]T`, `&mut [8]T`, `&T`, `&mut T` | one parameter, `const T *x` and `T *x` |

- `T` is a number. Nothing else goes through: an enum, a layout, a text, a handle, a `shared` object or an outcome is `Q29205 type_not_for_c`. For a C function that wants a `struct`, write a few lines of C around it.
- On an ARM chip `int` and `long` are an `i32` and `char` is a `u8`. An `enum` has another size with each compiler.
- **A type here has every count of an integer with 8, 16, 32 or 64 bits.** One with fewer, `u12` or `int<0..=4095>`, is `Q29205`: C could give back 5000, and nobody would see it. With `u16` the function is accepted; a value with a smaller range goes in all the same (3.4), and `clamp` gives the result its range.
- **What comes back is a value of its type, whatever the C function has left there.** A small integer is cut to its width. A `bool` is true when its byte is not 0. An `f32` that is infinite or no number, also behind a `&mut`, is a panic at the call: no `f32` has such a value (3.9).

## 19.4 The call

- It looks like any other call, and the rules of 6.2 hold for its arguments: a place behind `&mut` has no second name in it.
- It may stand in a task, a function, a handler and a `lock`. Its `budget` counts there as time (12.6) and its `stack` as depth (15.5). A context of a higher level interrupts it like any code. It may use the floating point unit, also when a handler calls it.
- **A C function that remembers something has one caller.** Where it, or a function that it calls, uses a variable that keeps its value, such as a `static` in C, one context calls all functions that use this variable. A second context is `Q29206 c_function_has_two_callers`: it could come in the middle of a change. `fir_q15` has nothing but constants, and every context may call it.

## 19.5 What the tools check

**In the files:**

| Found | |
|---|---|
| a name that no file of the block has, such as `__aeabi_idiv` | `Q84421 extern_object_escapes` |
| a name that belongs to an interrupt or to the runtime, or is there twice; objects of C++ that have to be built before the program starts | `Q84421` |
| an instruction that switches interrupts off or on, waits, starts a handler, stops for a probe, or changes how the unit rounds: `cpsid`, `cpsie`, `msr`, `wfi`, `wfe`, `svc`, `bkpt`, `vmsr` | `Q84421`, with its place |
| a file for another processor, or one that passes a `float` in other registers | `Q84423 extern_object_unfit`, with the option for the C compiler |

A missing name is the one that you will meet. A Cortex-M0+ has no instruction for a division, so the C compiler calls a function of its own library. The message names the archive that usually has it: `libgcc.a` for arithmetic, the C library for `memcpy` and `memset`, which a compiler also calls for a plain loop.

**In every test** (chapter 17) the C function itself runs, and the simulated board watches each call. One that takes longer than `budget`, without the interrupts in it, goes deeper than `stack` or uses an address that the third sentence of 19.2 does not allow has failed the test, whatever the test expects:

```text
filter_step: failed
  `fir_q15` read 2 bytes behind the end of `x`, in its first call
  --> filter/fir.o, `fir_q15` + 0x4a, called from adc.qz:7:12
```

**On the board** the step `times` of the bring-up (17.6) looks at the longest run of each task, and the C function is in it.

**In the report** the contract stands with what was seen:

```text
ASSUMED
  `fir_q15` in filter/fir.o needs at most 20 us and 64 B of stack, and touches only what it may.
    "64 samples took 9us on the bench", to the end of 2027-12.
    Seen in 2 tests: 312 calls, at most 8.4 us and 36 B.
```

If no test has called the function, the last line says that.

Every row that reads these numbers is assumed and names the function. A good way to find them is to write large ones, to run the tests, and to put what they have seen, and some room, in their place.

If the function breaks its contract in the field, a call that takes too long makes a release late (14.4), and one that needs too much stack is a panic on these chips (15.5). A write to a wrong address is noticed by nobody.

## 19.6 Refused in 1.0

| Written | |
|---|---|
| `extern "C"` in a program for an ATmega | `Q84423`: 1.0 links C for ARM processors only |
| `unsafe { fir_q15(x) }` | `R10214 other_language_word`: the contract says it once, a call needs no mark |
| a C function that calls back into the program, uses a block of the chip, or waits | no form. A register belongs into a file of the block, with its rules (chapter 16) |

## 19.7 What this rests on

- `ref/c_call.py` says for the types of a header where each argument and the result lie on a Cortex-M4F and a Cortex-M0+: in which register, how far up the stack, and who fills the rest of a word. `ref/c_call.txt` has 330 headers.
- `ref/c_call_attack.py` asks somebody who does not know this rule: it gives random functions to a C compiler and reads from its output where the arguments lie. On 120,000 functions there was no difference, and it sees each of 36 wrong versions.
- `ref/c_code.py` finds the refused instructions in the machine code of a function; `ref/c_code.txt` has 320 pieces of code. `ref/c_code_attack.py` asks a disassembler that has no such list. The two agree on every instruction of 2 bytes, on the 6,291,456 of 4 bytes whose first half is that of a refused one or near it, and on 120,000 random pieces of code and data; each of 20 wrong versions was seen. Each other name that the disassembler knows computes, loads, stores, jumps or is a fault.
- To check: the rules for arguments in the procedure call standard of ARM (AAPCS32, IHI 0042); what the instructions of 19.5 do in the manuals of the two processors (DDI 0403, DDI 0419).

Not claimed: that the numbers of a contract are right, that the types are those of the C source, that a C function which computes something else is noticed without a test that asks for it.
