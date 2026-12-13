# 29.5 Toolchain contracts: `LIR@1`, `Obj@1`, the image annotation
Status: current

Up: [05 Build policy and semantics](../README.md). Decision N14-Q221 (owner direction 2026-12-13: "our own tool chain from start to finish, including linking"), amended by N14-Q223 to N14-Q229 (ticket VTBBTGT, r4 audit) and N14-Q230 to N14-Q234 (ticket MMMJC63, r4 design review: text and record forms, linker-defined symbols, integer-first order, the LI5 emulator). Design note: `docs/notes/toolchain_design.md`. Open owner questions: `docs/notes/open_questions.md` T1 to T8. No rule below takes a side on T1 to T6 or T8; T7 (the host `sim` engine) is answered provisionally in 29.5.6 and marked so there.

Status of this section. The rules are normative and the rule ids (`LV`, `LI`, `OB`, `LK`, `AN`, `MC`) are stable: an id is never reused or renumbered, a new rule takes the next number, and a change to a rule is a decision row. The spellings of the text form and of the record fields are proposed (tickets PK3D574, VTBBTGT, MMMJC63) so that corpus cases can be written before backend code; 29.5.7 gives the canonical text, the record encodings and the corpus case forms, and the owning task freezes them in IC-LIR and IC-OBJ (lithos 14.4). Nothing here was run or measured. A row marked UNVERIFIED rests on memory of an external document.

A firmware build runs no external compiler, assembler or linker: code generator, instruction encoder, linker, startup, helpers and image writers are the toolchain's own (27.1, 27.4 Image provenance; lithos 14.7.1 item 4a). Three contracts are fixed; everything below them is replaceable.

1. `LIR@1`: what stage 6 hands to a backend.
2. `Obj@1`: what a backend hands to the linker. A backend is one interface, `LIR@1 -> Obj@1`: `native(<arch>)` or `cc(<pin>)`.
3. The image and its annotation record: what stage 9 reads. Stage 9 never learns which backend ran.

Not a compiler framework: one producer (stage 6), no stability promise to a third party, no plug-in pass, no hosted target. The world is closed (39 A4): no recursion, a static call graph, bounded loops (one exception, the `noreturn` root loop below), no heap, no unwinding, no position-independent code.

#### 29.5.1 `LIR@1`

**Unit.** One unit per context, one startup unit, one unit per 41.10a block (its wrappers), one helper unit (27.1). A unit is a header, data items and functions.

```text
lir 1
unit <name> context <id>
space <name> bits <n> [stack]                 // one line per address space the unit touches (24.1)
data @<sym> <space> <kind> <place> [vectors] align <n> = <init> { , <init> }
fn @<sym>(<v>: <ty>, ..) -> <ty> | void [noreturn] [place <place>] {
slot s<k> <n> align <a>                       // zero or more, before b0
b0():                                         // the entry block; the function's parameters are its values
    <v>: <ty> = <op> <operands>               // an operation with a result
    <op> <operands>                           // an operation without one
    <terminator>
b1(<v>: <ty>, ..):
    ..
}
bound @<fn> b<k> <n> | unbounded | extent <region>.<kind> <step>   // side tables, after the functions
range @<fn> <v> <lo>..=<hi>
window @<fn> w<n> sequence | const_time b<k>.<i> ..= b<m>.<j>
span @<fn> b<k>.<i> <path>:<line>:<col> | generated(<service>)

<init>  := <hex bytes> | zero <n> | addr @<sym> [+ <n>]
<kind>  := rodata | data | bss | noinit
<place> := default | <placement class> | <region>     // 24.1a
```

The `//` notes above are not part of the text form, which has no comment. The exact grammar and the canonical layout are in 29.5.7.

**Types.** `i1 i8 i16 i32 i64` (class integer), `f32 f64` (class float). An address is an integer of its space's `bits`; `bits` is 16 or 32 in this edition, so a part one of whose spaces needs a wider address (the larger AVR parts) is not admitted (`Q00001 tier_profile_feature_not_in_tier`). No other type: ownership, intervals, units and kinds are gone (29.2).

**Data.** A `data` item is a run of bytes at one address in one space; its initialiser is a sequence of byte strings, zero runs and address words. Its `<kind>` is the `Obj@1` section kind (29.5.2): `rodata` is never written, `data` is copied from its load image by startup, `bss` is zeroed by startup and its initialiser is one `zero <n>`, `noinit` is not touched by startup and its initialiser is one `zero <n>` that states the size only. Its `<place>` is `default` (the region the `runtime` block gives that kind), a placement class or a region (24.1a); a function is placed `default` (kind `code`) unless its header says `place`. `addr @<sym> [+ <n>]` in an initialiser is one little-endian word of the space's `bits` holding the symbol's address value plus `n` (a data relocation of `Obj@1`). The address value of a `data` symbol is its first byte's address. The address value of a function is the architecture profile's `fn_addr` rule (Thumb: the byte address with bit 0 set; AVR: the word address); the same value is what the `addr` operation gives, what `call_set` compares, and what a vector slot holds, so the interpreter and the image agree on every observable address. The word `vectors` marks the vector table (the startup unit only; `Obj@1` section kind `vectors`). A dispatch table and a constant that holds another item's address are ordinary `data` items with `addr` words.

**Linker-defined symbols (decision N14-Q231).** The names `@__lk.<region>.<kind>.lo`, `.hi` and `.load`, and `@__lk.stack.lo` and `@__lk.stack.hi`, are defined by the linker and by no unit (LK8). `lo` and `hi` are the half-open extent of the sections of that kind placed in that region; `load` (kind `data` only) is the address of the extent's load image; `stack` is the extent of the `runtime { stack: }` reservation. `addr @__lk..` is admitted in the startup unit only (LV14): the vector table's first word is `addr @__lk.stack.hi`, and the `init:` loops of startup run between these addresses (29.5.5). Their values reach the interpreter through the address map of LI1, so the interpreter and the image agree on them as on every other address. No other name may start with `__lk.`.

**Memory.** All v0 architectures are little-endian and so is `LIR@1`: a `load` or `store` of width w reads or writes w/8 bytes, least significant first. Memory is bytes with no type: a value stored at one type and loaded at another of any width is defined by those bytes. The memory of a run is the `data` items of the build plus the live slots (below); nothing else exists (LI6).

**Slots.** `slot s<k> <n> align <a>` reserves `n` bytes of the function's frame for one activation; `slot_addr s<k>` gives its address in the space marked `stack`. A slot is how an addressable local exists (an out-parameter `&mut T` or a `#[layout(c)]` record lent to a call, 41.10a; an array local too large for values): it costs frame bytes, counted in `frames` and the stack bound (24.3), and no static RAM. A slot byte is not readable before this activation wrote it (premise `slot_init`, below), and a slot address does not outlive the activation (LV12).

**Operations.** Every operation has one defined result or one defined trap for every operand value: there is no undefined behaviour and no poison value. What an operation cannot make total by itself is stated as a premise row (Side tables), which the interpreter checks on every run (LI3) and which stages 2 to 4 proved.

| Group | Operations | Meaning |
| --- | --- | --- |
| constants | `iconst <n>`, `fconst <hex>`, `addr @<sym> [+ <n>]`, `slot_addr s<k>` | the result type is the one written on the definition (`<v>: <ty> =`); `iconst` takes a decimal integer inside that type (signed or unsigned reading); `fconst` gives the IEEE 754 bit pattern; `addr` gives the address value (Data), and its type is the integer of the symbol's space `bits` (LV13) |
| integer | `add sub mul` each with one mode suffix `.wrap`, `.sat_s`, `.sat_u`, `.trap_s`, `.trap_u` | modular, saturating, or trap on overflow; the mode is always written |
| division | `udiv urem sdiv srem`, suffix `.trap` | a zero divisor traps; `sdiv` of the least value by -1 traps and `srem` of it is 0; `sdiv` truncates toward zero and `srem` takes the dividend's sign |
| bits | `and or xor not`, `shl lshr ashr` | a shift count at or above the width gives 0 (`shl`, `lshr`) or the sign fill (`ashr`); the count is read unsigned |
| compare | `icmp.eq ne ult ule slt sle`, `fcmp.oeq one olt ole uno` | result `i1`; an ordered compare with a NaN operand is 0 |
| convert | `zext sext trunc`, `fcvt`, `itof.s itof.u`, `ftoi.sat_s ftoi.sat_u ftoi.trap_s ftoi.trap_u`, `bitcast` | `ftoi` rounds toward zero, then saturates or traps when the result is outside the type; NaN to integer is 0 under `sat`, a trap under `trap`. `itof` and `fcvt` round to nearest even (`fcvt` to `f32` overflows to infinity as IEEE 754 does). `bitcast` is between `i32` and `f32` or `i64` and `f64` and keeps every bit |
| float | `fadd fsub fmul fdiv fsqrt fneg fabs` | IEEE 754 binary, round to nearest even, no contraction, no reassociation, no flush to zero. NaN rule below |
| choice | `select <c>, <a>, <b>` | |
| memory | `load <space> <class> <addr>`, `store <space> <class> <addr>, <v>` | class `plain`, `volatile` or `mmio1` (below); the access width is the type of the `load` result or of the stored value |
| call | `call @<fn>(<args>)`; `call_set [@<a>, @<b>, ..] <v>(<args>) miss <site>` | direct, or over a closed target set: `<v>` equal to a listed address value calls that function; any other value traps at `<site>` |
| intrinsic | `mask_raise <level>` (returns the previous state), `mask_restore <v>`, `wait`, `sp_set <v>`, `barrier` | the masked region of 21.1, the idle wait, the startup stack pointer, a full memory barrier. The mask state is an `i32` whose value has no meaning in `LIR@1`: its only use is `mask_restore` (LV15) |
| terminator | `jump b<k>(<args>)`, `br <c>, b<k>(<args>), b<m>(<args>)`, `ret [<v>]`, `trap <site>` | `<site>` is a panic-site id (23.5), written `#<n>`. There is no multiway terminator |

Every operand is a value name; a constant is first defined by `iconst` or `fconst`. Every definition states its type, so a unit is typed without reading another unit; the whole-build clauses (LV4, LV13) then compare those types with the callee's and the symbol's.

NaN rule. One quiet NaN per type is canonical: `f32` `7fc00000`, `f64` `7ff8000000000000`. Every `fadd fsub fmul fdiv fsqrt fcvt` whose result is a NaN gives the canonical one, whatever the operands' payloads. `fneg` and `fabs` change the sign bit only and nothing else, on every operand, a NaN included. An `fconst` NaN is canonical or its negation (LV3). So every float bit pattern a run can produce is defined, and a NaN that reaches a `store`, a `bitcast` or the trace has the same bits in the interpreter, in soft float and on hardware. On a hardware-float part this needs the default-NaN mode of the FPU, which startup sets and the architecture profile states as a fact (`fp_default_nan`; on FPv4-SP the `DN` bit of `FPSCR`: UNVERIFIED against the Arm manual); a profile without that fact gets soft float for the affected operations or is refused (`Q00001 tier_profile_feature_not_in_tier`).

Access classes. A `volatile` or `mmio1` access is an observable event: a backend never removes, merges, duplicates or reorders it against another observable event. `mmio1` is in addition exactly one store instruction of the access width at that address (the `single_store` rows of 29.1). A `plain` access may be removed or merged where the result is unchanged.

`call_set` miss. The backend emits the check (a compare per listed address, or a bounds-checked index); its cost is part of the call's cycle row. Stage 4 proves the miss unreachable (24.2 typed closed-world targets), so the trap site is counted like an `unreachable` site (C8, 23.5).

**Side tables** are part of the contract, not comments. `span`, `window` and `context` (in the unit header) describe; `bound`, `range` and the implicit `slot_init` are premises.

| Table | Meaning | Kind |
| --- | --- | --- |
| `bound @<fn> b<k> <n>` | `b<k>` heads a loop; between one entry of that loop from outside it and the exit, its back edges are taken at most `n` times (the header runs at most `n + 1` times, the body at most `n`). The count restarts at each entry, so an inner loop's bound is per entry from its outer loop (C6, 21.3) | premise |
| `bound @<fn> b<k> unbounded` | the loop has no bound; admitted only in a `noreturn` function (LV11): the idle loop and the unbounded reactive loop of a `background` task (21.3) | description |
| `bound @<fn> b<k> extent <region>.<kind> <step>` | the bound is `(hi - lo) / step` of that linker-defined extent (LK8 pads an extent to the architecture's `extent_align`, which every `step` divides); admitted only in the startup unit (LV14). The linker writes the number into the annotation; the interpreter reads it from the address map | premise |
| `range @<fn> <v> <lo>..=<hi>` | a proved closed range of a value | premise |
| `slot_init` (no row) | no `plain` load reads a slot byte this activation has not written | premise |
| `window` | a sequence window or constant-time region (18, 26) | description |
| `span` | the `.qz` position of an instruction, or `generated(<service>)` for a step a service added (29.2) | description |

Premises. A backend may rely on a premise row (narrow a width, drop a check). A run that breaks one has no meaning below `LIR@1`; the interpreter stops it (LI3). A premise is a fact stages 2 to 4 proved (its `Proof@1` is in the claim ledger) or, for an authored `bound n`, one the generated code enforces by a counter (21.3). That stage 6 wrote the rows it was given, and that the backend carried them unchanged, is not checked on untested inputs: it is part of A3a (39), and the guarantee line's A3 covers it. No premise is taken from the user's source unproved.

**Verifier.** A unit that breaks a rule is refused before any backend runs; the refusal names the rule id. A refusal is a defect of stage 6, never a user diagnostic. LV1 to LV3, LV5 to LV10, LV12, LV14 and LV15 are decided per unit, as are the clauses of LV4, LV11 and LV13 that read one unit. The clauses that read other units (LV4: callee exists with the stated signature, acyclic graph; LV11: callers of a `noreturn` function; LV13: the symbol exists and its space has the stated `bits`, one `vectors` item in the build) are decided once, over all units, before the first backend runs (`verify_build`, IC-LIR).

| Rule | Requirement |
| --- | --- |
| LV1 | SSA: each value is defined once and its definition dominates every use |
| LV2 | each `jump` and `br` passes the count and types of the target block's parameters |
| LV3 | operand classes and widths match the operation; `add sub mul` carry a mode suffix; division carries `.trap`; an `fconst` NaN is the canonical one or its negation |
| LV4 | each `call` names a function defined in the build or a 41.10a symbol, with matching arity and types; each `call_set` list is non-empty, its members have one signature, and it carries a `miss` site; the call graph over all units is acyclic |
| LV5 | the control-flow graph of each function is reducible and each loop header has one `bound` row |
| LV6 | each `load` and `store` names a declared `space` and one access class; the address width equals the space's `bits` |
| LV7 | each instruction has one `span` row |
| LV8 | each `window` is single-entry and single-exit; a `sequence` window holds no back edge and no call |
| LV9 | each `range` row has `lo <= hi` inside the value's type |
| LV10 | the text is canonical: printing the parsed unit gives the same bytes |
| LV11 | a `noreturn` function holds no `ret` and is called only as the last call of a `noreturn` function or entered as a root (20.3); `bound .. unbounded` appears only in a `noreturn` function |
| LV12 | a value computed from a `slot_addr` (through `add`, `sub`, `select` or a block parameter) is used only as an address operand, as an operand of those four, or as a call argument; it is never the stored value of a `store` nor a `ret` operand. A unit with a slot declares exactly one `stack` space |
| LV13 | each `addr @<sym>` (operation or initialiser) names a `data` item or function of the build, a 41.10a symbol or a linker-defined symbol (LV14), and the type of an `addr` operation is the integer of that symbol's space `bits`; an initialiser's bytes, zero runs and address words fill a whole number of bytes with each address word at an offset that is a multiple of its width; a `bss` or `noinit` item's initialiser is one `zero <n>`; `vectors` appears on at most one item of the build, in the startup unit |
| LV14 | a linker-defined symbol (`@__lk..`) and a `bound .. extent` row appear only in the startup unit; no unit defines a name that starts with `__lk.`; the `<step>` of an `extent` row is 1, 2 or 4 |
| LV15 | the result of `mask_raise` is used only as the operand of `mask_restore` or as a block argument whose parameter is used only so |

**Reference interpreter.** The interpreter is the meaning of `LIR@1`; every backend is tested against it. It is also the v0 host `sim` engine (29.5.6).

| Rule | Requirement |
| --- | --- |
| LI1 | a run takes: a function and its arguments; the units of the build; an address map (symbol to address value, the extent of the `stack` space, and the linker-defined extents of LK8); the initial bytes of each `data` item; the RAM mode, `initialised` (each item holds its initial bytes: every run but a startup run) or `reset` (below, LI6); a script of the values that scripted loads return, in order; for each call to a 41.10a symbol, in order, its result and the bytes it writes (address, bytes); a step limit (one step is one operation or terminator) |
| LI2 | the result is the trace: every `volatile` and `mmio1` access in order (space, address, width, value), every intrinsic in order, every call to a 41.10a symbol with its arguments, then one end: the return value, the trap site, `fact_violated(<row>)`, `script_end` (a scripted load or a 41.10a call found its script empty: how a case stops an `unbounded` loop at a known event), or `step_limit` |
| LI3 | a run that leaves a `range` row, exceeds a `bound` row, reads an unwritten slot byte (`slot_init`) or makes an access LI6 gives no meaning stops with `fact_violated(<row>)`: a failed case against stage 6, not against a backend |
| LI4 | float results are compared by bit pattern, a NaN included (NaN rule). Against the `cc` oracle only, every NaN compares equal to every NaN, since a host C compiler's NaN bits are not ours to state |
| LI5 | a backend conforms on a case when its code, run on an emulator with the same script and the linked image's address map, gives the same trace. Where the interpreter's end is `script_end`, the emulator's run ends at the same exhausted read; where it is `step_limit`, the case is malformed for LI5 (steps are not instructions) and is an interpreter-only case |
| LI6 | memory model. A `plain` access must lie wholly inside one `data` item or one live slot, else `fact_violated(access_outside_item)`. A `volatile` access wholly inside a `data` item reads or writes that item's bytes and is a trace event. Every other `volatile` access and every `mmio1` access is scripted: a load takes the next script value, a store changes no memory. A scripted foreign write (LI1) must lie inside a `data` item or a slot lent to that call, else the case is malformed. Startup (decision N14-Q231): in the startup unit a `plain` access may also lie wholly inside one linker-defined extent, whose padding bytes are memory. In a `reset` run the bytes of every `data`, `bss` and `noinit` extent start unwritten and a `plain` load of an unwritten byte is `fact_violated(ram_init)`; the load image of each `data` extent holds its items' initial bytes in layout order, padding zero, and is read-only |
| LI7 | the interpreter computes floats with the first-party soft-float routines (the helper unit's laws), never the host FPU, so a trace is the same on every host; it reports an invalid operation (a NaN made from non-NaN operands) as an event a test may arm as a trap (28.1 non-finite monitors). Until the helper unit's soft-float laws exist (stage S3 of 29.1 Stage 7 by tier, decision N14-Q233) the interpreter refuses a unit that holds a float operation (`unsupported(float)`: not a trace end, the case does not run), the corpus of S1 and S2 is integer only, and no backend lowers a float operation: the slice program runs fixed point with the FPU off |

A run through a preempting context is not modelled by one interpreter run: each context entry is a run, and the scheduler above it (29.5.6) orders them.

The emulator of LI5 (decision N14-Q234) is first-party and test-only: the crate `quartzite-emu`, a dev-dependency of the backend and driver tests and of no shipped crate. It executes the instructions the `mc` decoder returns, over the image's bytes, with scripted loads and stores at every address outside the image's RAM and flash extents, and prints the trace form of 29.5.7. It models the instruction rows the corpus uses and no peripheral, exception entry or timing; an instruction row it has no semantics for fails the case as `unsupported`, never as a pass. It shares the `mc` table with the encoder, so it does not check encodings: the outside checks are the sourced vectors of MC1 (each vector cites the architecture manual) and MC3. A third-party emulator may be added later as a second oracle in the test-only workspace (lithos 11.13); none is needed by a gate.

#### 29.5.2 `Obj@1`

One record per unit, written by the backend, or made by importing a foreign ELF object (below).

| Field | Content |
| --- | --- |
| `v` | `1` |
| `unit` | the `LIR@1` unit name; for a foreign import the 41.10a block name |
| `arch` | the architecture profile id (16.1) |
| `context` | the unit's context id (the unit header); absent for a foreign import. The linker copies it to `functions[].context` of the annotation |
| `provenance` | `first_party`, or `foreign(<41.10a block>, sha256)` |
| `sections[]` | `name`, `kind` (`code rodata data bss noinit vectors`), `place` (the placement class or region of 24.1a), `align`, `bytes` or `size` |
| `symbols[]` | `name`, `section`, `offset`, `size`, `kind` (`fn object`), `binding` (`local global weak`; `weak` only from a foreign import), `root` (true for a vector, a handler, the entry) |
| `relocs[]` | `section`, `offset`, `kind`, `symbol`, `addend`; `kind` is a row of the architecture's `mc` table. An `addr` word of a `data` initialiser is a data relocation of the table's absolute kind |
| `frames[]` | `fn`, `bytes`: the stack frame the backend laid out, slots included (24.3) |
| `block_map[]` | `fn`, `kind` (`block pool pad`), `block` (the `LIR@1` block id; absent for `pool` and `pad`), `offset`, `size`, `end` (`fall branch ret trap`; `block` rows only), and the block's `bound` where it heads a loop: a number, `unbounded`, or `extent(<region>.<kind>, <step>)`, as the unit wrote it |
| `calls[]` | `fn`, `offset`, `targets[]`: each call instruction with its closed target set |
| `windows[]` | `id`, `kind`, `fn`, `offset_lo`, `offset_hi` |
| `contracts[]` | `fn`, `offset`, `row`: each lowering-contract site (29.1) |
| `lines[]` | `fn`, `offset`, `span` |

Row kinds of a code section. `block`: instructions of one `LIR@1` block (one block may have several rows). `pool`: a literal pool, constants and address words that instructions of the same function load PC-relative (ARMv6-M has no wide immediate move: UNVERIFIED against the Arm manual; whether a backend uses pools elsewhere is its choice); never decoded, never a branch target. `pad`: alignment bytes whose value the `mc` table states; never executed. `end`: how control leaves a `block` row: `fall` (into the next row, which is a `block` row), `branch` (direct, to block starts of the same function), `ret` (the table's return shapes: on Thumb `bx lr` and a `pop` that loads `pc`, which are also the exception return of a root handler; on AVR `ret` and `reti`), `trap` (the panic prologue; no successor).

| Rule | Requirement |
| --- | --- |
| OB1 | every byte of a first-party code section lies in exactly one `block_map` row (`block`, `pool` or `pad`) |
| OB2 | every `LIR@1` block reached from a root has a `block_map` row, and every `bound` and `window` row of the unit is carried |
| OB3 | every observable event of the unit (29.5.1) appears once per execution path, in `LIR@1` order. This is a tested property (LI5 cases), not a validation of the record: `Obj@1` holds no event table. What validation can check of it is `contracts[]` for `mmio1` (29.1) |
| OB4 | every call instruction has a `calls` row. An indirect branch is one of: a call with a `calls` row; the return of a row whose `end` is `ret`. No other indirect branch exists: no backend emits a table branch (TBB, TBH, a computed `pc` load, AVR `ijmp` as a jump) in this edition |
| OB5 | a relocation kind outside the architecture's table fails validation |
| OB6 | the record is a pure function of the `LIR@1` unit, the backend id and the toolchain build: no time, no host path, no map-iteration order |
| OB7 | loop shape is kept: a `LIR@1` loop header maps to exactly one `block` row that heads the same loop with the same `bound`, and a call in `LIR@1` is a call instruction in the object. A pass that unrolls, rotates, peels or duplicates a loop, or inlines a call across a `bound`, `window` or frame row, is not admitted until a bound-transfer rule for it and a corpus case exist (a decision row each). Straight-line rewrites inside a block are free |

**Foreign import.** A 41.10a object is an ELF32 little-endian relocatable file or an `ar` archive of them, for an Arm target; no AVR object and no AVR relocation is accepted in this edition (41.10a). Import checks the build attributes (41.10a), then maps sections, symbols and relocations into `Obj@1` with empty `block_map`, `frames` and `lines` (its depth and time are authored, 41.10a). Relocations accepted (names as in the Arm ELF ABI; list UNVERIFIED against that document, and to be verified before a corpus case of `Q84423 extern_relocation_unsupported` is written): `R_ARM_NONE`, `R_ARM_ABS32`, `R_ARM_REL32`, `R_ARM_TARGET1` (as `ABS32`), `R_ARM_PREL31`, `R_ARM_THM_CALL`, `R_ARM_THM_JUMP24`, `R_ARM_THM_JUMP19`, `R_ARM_THM_JUMP11`, `R_ARM_THM_JUMP8`, `R_ARM_THM_MOVW_ABS_NC`, `R_ARM_THM_MOVT_ABS`, `R_ARM_V4BX` (ignored). Any other relocation, a section group, thread-local storage and any relocation relative to a global offset or procedure linkage table are refused: `Q84423 extern_relocation_unsupported`, naming object, section and relocation.

Symbols and sections of a foreign object:
- A `weak` definition is kept as `weak`: it resolves a reference only where no `global` definition exists, and two `weak` definitions of one name resolve to the first in the block's `lib` order (LK4). An undefined `weak` reference that nothing defines, and a common symbol, are refused: `Q84421 extern_object_escapes`, naming the symbol.
- A mergeable section (`SHF_MERGE`) is placed whole; nothing is merged or deduplicated.
- Not placed and not counted: debug sections, `.comment`, the attributes section, and the unwind tables (`.ARM.exidx`, `.ARM.extab`) with their relocations; nothing in the image unwinds. A foreign object's debug information is not read in this edition.

**Linker.**

| Rule | Requirement |
| --- | --- |
| LK1 | static only: no dynamic linking, no thread-local storage, no run-time relocation |
| LK2 | roots are the `root` symbols (20.3); a section no root reaches is not placed (CANON K80 clause 1) |
| LK3 | layout is computed from the region tables of 24.1a and the `runtime` block; no link script is read or written. Overlap and capacity are `Q88002 placement_region_overlap`, `Q88003 region_capacity_exceeded`, `Q88005 region_overlap` (24.2) |
| LK4 | order inside a region: section kind in the order `vectors code rodata data bss noinit` (the load image of a `data` extent follows `rodata` in the region the `runtime` block names in `copy(.data, from:)`), then unit order, then declaration order; never the spelling of a name (CANON K80 clause 9). Unit order is an input of the link: the startup unit, the context units in context-graph order, the 41.10a blocks in declaration order, the helper unit |
| LK5 | an Arm branch or call whose target is out of range gets a first-party veneer, counted in the runtime ledger (27.4a). The linker writes the veneer's `blocks` row (kind `veneer`, `end: branch`, one target); the `calls` row of a call through a veneer keeps its final targets. A veneer adds no frame |
| LK6 | outputs: the ELF image, Intel HEX, raw binary, the `.map`, the annotation record (29.5.3). UF2 is v0.5 |
| LK7 | one host platform, equal inputs: equal bytes (29.3). Between host platforms equal bytes are not claimed: OB6 and this rule name no input that differs by host, and no measurement exists (open_questions T6) |
| LK8 | linker-defined symbols (29.5.1; decision N14-Q231). For each region and each kind of `data bss noinit` with a placed section there, the linker defines `__lk.<region>.<kind>.lo` and `.hi` (half-open; both padded to the architecture profile's `extent_align`, 4 on Thumb and 1 on AVR, the pad bytes inside the extent), and for `data` also `.load`; it defines `__lk.stack.lo` and `.hi` from `runtime { stack: }`. A reference to one is a relocation of the table's absolute kind. A symbol of an extent that holds no section is defined with `lo == hi`. The linker resolves each `extent(..)` bound to its number in the annotation. These symbols are in the `.map` and in the address map the link returns, and occupy no byte |

#### 29.5.3 Image annotation

The annotation record is written by the linker beside the image and read by stage 9 (29.1). It is build-time data and adds no byte to the image.

| Field | Content |
| --- | --- |
| `v` | `1` |
| `image` | sha256 of the ELF image bytes |
| `functions[]` | `symbol`, `addr`, `size`, `frame_bytes`, `context`, `provenance` |
| `blocks[]` | `fn`, `kind` (`block pool pad veneer`), `addr`, `size`, `end`, `bound` where the block heads a loop (a number or `unbounded`) |
| `calls[]` | `addr`, `targets[]` |
| `windows[]` | `id`, `kind`, `addr_lo`, `addr_hi` |
| `contracts[]` | `addr`, `row` |
| `lines[]` | `addr`, `span` |

| Rule | Requirement |
| --- | --- |
| AN1 | the record names no backend: no field tells `native` from `cc` |
| AN2 | every executable byte of the image lies in one `blocks` row (any kind) or inside a `foreign` function's extent; any other byte is `Q94421 image_object_unprovenanced` (27.4) |
| AN3 | stage 9 decodes each `block` and `veneer` row with the `mc` table and decodes no `pool` or `pad` row. It fails the build as a compiler defect on: an undecodable word; a branch that leaves a row other than at its end; a direct branch target that is no `block` start, no `veneer` start and no `calls` target; a row whose last instruction does not match its `end`; an indirect branch OB4 does not admit; a PC-relative load whose address is outside a `pool` row of the same function; any branch into a `pool` or `pad` row |
| AN4 | stage 9 computes each function's frame from every instruction that changes the stack pointer, over the decoded control-flow graph of AN6 (the deepest point on any path; the depth at a join must agree on all edges); it must equal `frame_bytes` (24.3). The prologue alone is not the measure |
| AN5 | trusted and checked parts. Trusted, under A3a (39): the value of each `bound` row, the `targets[]` of a `call_set`, the row boundaries. Checked from the image, independent of those rows: AN2 to AN4, AN6, the window, contract and hardening checks of 29.1. A static time or stack figure that reads a trusted row says so in its grade line (21.3, 24.3) |
| AN6 | stage 9 rebuilds the control-flow graph of each first-party function from the decoded branches and finds its natural loops without reading `bound`; a loop whose header has no `bound` row, an irreducible graph, and a `bound` on a block that heads no loop each fail the build as a compiler defect. A wrong bound value on a real loop is not detectable here (AN5) |

No `ranges[]` in v0 (decision N14-Q232). A `range` row is a premise the backend may use (29.5.1); no check of AN2 to AN6 reads one, `Obj@1` carries none, and a value has no stated location in the image, so the annotation holds no range table. A stage-9 analysis that needs value ranges (the v0.5 worst-path analysis) adds the field with a value-location form, by a decision row.

Limits of the cross-check, stated once: encoder and decoder share the `mc` table (MC3 is the outside check on encodings, not on cycle rows); the bound values and target sets are the backend's copy of stage 6's rows (OB7 keeps that copy trivial). So a stage-9 bound is `proved` under A3a with the annotation as named trusted input, never `proved` free of the backend.

#### 29.5.4 Instruction tables (`mc`)

One table per instruction set (Thumb for ARMv6-M and ARMv7E-M with FPv4-SP; AVR) drives the encoder, the stage-9 decoder and the cycle rows of 21.3. A cycle row has a `source` or the bound that reads it is not `proved` (21.3, decision N14-Q215).

| Rule | Requirement |
| --- | --- |
| MC1 | for every table row and every operand value in its ranges, `decode(encode(i)) == i`. The test is exhaustive over a row whose operand space (the product of its operand ranges) is at most 2^24; a larger row is tested at every combination of each operand's least, greatest, zero, one and sign-boundary values, plus 2^20 operand tuples drawn from the stream `regolith_rng::stream(1, 0, "mc1.<table>.<row>")`. Besides, each row has at least one sourced vector (29.5.7): words, row, operands and the section of the architecture manual they were read from; the vectors are the encodings' check against the manual until MC3 runs |
| MC2 | every 16-bit word either decodes to exactly one row (with its second word where the row has one) or is `undefined`; the test is exhaustive over all 65536 first words. For a two-word row the second word is covered by MC1 over the row's operand ranges and, offline in the test-only workspace, exhaustively per first-word class against the MC3 tool; a second word outside every row's ranges is `undefined` |
| MC3 | encoder and decoder are compared against an independent disassembler in a test-only workspace (lithos 11.13); that tool is never an engine a user's build needs |
| MC4 | a profile `lower <arch> asm` bundle (18) is an instruction list in the table's own mnemonics; no other assembler's syntax is read |

#### 29.5.5 Startup, helpers, debug information

- Startup and the vector table are generated as `LIR@1`: the vector table is the one `data` item marked `vectors`, whose initialiser is the initial stack pointer word and one `addr @<handler>` word per vector (29.5.1 Data); the initial stack pointer word is `addr @__lk.stack.hi`; the stack pointer and the mask go through the intrinsics (24.2). The entry function and the idle loop are `noreturn`; the idle loop's header carries `bound .. unbounded`. The `init:` steps of the `runtime` block (`zero(.bss)`, `copy(.data, from: ..)`) are loops written in the startup unit itself, one per region that holds such an extent, between the linker-defined symbols of LK8, each with a `bound .. extent` row: startup calls no helper, so the T1 image needs no block copy or fill helper (decision N14-Q231). The startup generator's input is a value (`StartupSpec`, IC-OBJ): the vector list, the init steps by region, the entry and the idle choice.
- Helpers (integer division, wide multiply and shift, block copy and fill, soft float) are first-party `std` laws lowered like any other code, so their proofs and frames come from the same machinery; they are `LIR@1` functions with one result. A cycle interval of a helper is authored in the architecture profile in v0 and feeds the estimate only (27.1, 27.4); a derived interval (the stage-9 worst-path analysis of the helper's own code) is v0.5, and until it exists no bound that crosses a helper call is `proved` (21.3).
- ABI entry points. The names a 41.10a object may reference (27.1) whose convention one `LIR@1` result cannot carry (two results in registers, a result in the flags, a register rule of its own; on Arm the `__aeabi_*divmod`, `__aeabi_c*cmp*` and `__aeabi_mem*` families: UNVERIFIED against the Arm run-time ABI) are shims written in `mc` mnemonics (MC4) around the `LIR@1` helper. A shim has no law proof of its own and an authored frame and interval; first-party code never calls one, so they enter only claims that already rest on A10. The shim list is a table of the architecture profile and is not written in this edition.
- Debug information (v0): a DWARF line table from `lines`, and one symbol per `state`, `shared` and task-frame field. Locals are a later-tier item.

#### 29.5.6 Host `sim` engine (provisional, open_questions T7)

Provisional: this subsection is the answer the text leaves (no host C compiler is required, no `native(<host>)` backend exists), written so that slice 1 and `test --level sim` have an engine. The owner has not answered T7; a different answer replaces this subsection and nothing else in 29.5.

- At `sim` on `host` (28.1) the `sim` variant is lowered to `LIR@1` as every build is, and the reference interpreter (LI1 to LI7) runs it. No object, link or image exists on this path; stages 7 to 9 do not run.
- A host scheduler above the interpreter orders context entries by the context graph and the test's clock, one interpreter run per entry. Fakes and the world model (28.3) are the script of LI1: a scripted load asks the fake, a scripted store tells it, a 41.10a call asks its `fake.foreign` (41.10a Host builds).
- What a `sim` run closes is unchanged (28.1): `logic` and `liveness`; no `num` term (the interpreter's integers and floats are the meaning of `LIR@1`, but the target's lowering is not on this path) and no `time` term.
- Speed is not promised. The interpreter's rate (LIR operations per second, per host) is measured from the first build with the other figures of 29.3, and printed by `lithos test`; no number is stated here.
- A host `cc` as an optional accelerator (the `cc` backend compiled for the host) is not specified in this edition; it is the second half of T7.
- Which process runs the interpreter is open (open_questions T8). `lithos-sim` links no compiler (lithos 10.3, 14.2.3 R-e), and the interpreter is a quartzite crate (`quartzite-lir`, lithos 14.1.2), so the engine cannot be a library of `lithos-sim` as the layers stand. The recommended answer, not applied: `qz` hosts the interpreter and the host scheduler as a backend process, and `lithos-sim` drives it over the cosim wire (IC-COSIM) with the fakes and the plant on its side. Slice 1 does not wait for it: the `sim` output of 14.5.6 is not in the first slice of `docs/notes/test_plan_v0.md`.

#### 29.5.7 Text, record and corpus forms

Decisions N14-Q230 (text), N14-Q232 (records), N14-L407 (corpus home). This subsection is what a test is written against before the code exists: the exact `LIR@1` text, the encodings of `Obj@1` and of the annotation, the trace text, and the file form of each kind of toolchain case. The Rust names are in IC-LIR and IC-OBJ (lithos 14.4). Nothing here was run: no parser has read these fences.

**Grammar of the `LIR@1` text.** `NL` is one line feed. A quoted string is literal, spaces included. `int` is a decimal integer with no sign and no leading zero (`0` itself excepted); `sint` is `int` or `-` and a non-zero `int`; `hex` is lower-case hexadecimal digits; `hexbytes` is an even number of them; `name` is `[A-Za-z_][A-Za-z0-9_.]*`; `value` is `v` and an `int`; `path` is a workspace-relative path with `/` separators and no space.

```text
file    := "lir 1" NL "unit " name " context " name NL
           { space } { data } { fn } { bound } { range } { window } { span }
space   := "space " name " bits " ( "16" | "32" ) [ " stack" ] NL
data    := "data @" name " " name " " kind " " place [ " vectors" ] " align " int " = " init { ", " init } NL
kind    := "rodata" | "data" | "bss" | "noinit"
place   := "default" | name
init    := hexbytes | "zero " int | "addr @" name [ " + " int ]
fn      := "fn @" name "(" [ param { ", " param } ] ") -> " ( ty | "void" ) [ " noreturn" ] [ " place " place ] " {" NL
           { slot } block { block } "}" NL
param   := value ": " ty
ty      := "i1" | "i8" | "i16" | "i32" | "i64" | "f32" | "f64"
slot    := "slot s" int " " int " align " int NL
block   := "b" int "(" [ param { ", " param } ] "):" NL { "    " instr NL } "    " term NL
instr   := [ value ": " ty " = " ] op
term    := "jump " target | "br " value ", " target ", " target | "ret" [ " " value ] | "trap #" int
target  := "b" int "(" [ value { ", " value } ] ")"
op      := "iconst " sint | "fconst " hex | "addr @" name [ " + " int ] | "slot_addr s" int
         | ( "add" | "sub" | "mul" ) "." ( "wrap" | "sat_s" | "sat_u" | "trap_s" | "trap_u" ) " " value ", " value
         | ( "udiv" | "urem" | "sdiv" | "srem" ) ".trap " value ", " value
         | ( "and" | "or" | "xor" | "shl" | "lshr" | "ashr" ) " " value ", " value
         | "icmp." ( "eq" | "ne" | "ult" | "ule" | "slt" | "sle" ) " " value ", " value
         | "fcmp." ( "oeq" | "one" | "olt" | "ole" | "uno" ) " " value ", " value
         | ( "fadd" | "fsub" | "fmul" | "fdiv" ) " " value ", " value
         | ( "not" | "fneg" | "fabs" | "fsqrt" | "zext" | "sext" | "trunc" | "fcvt" | "bitcast"
           | "itof.s" | "itof.u" | "ftoi.sat_s" | "ftoi.sat_u" | "ftoi.trap_s" | "ftoi.trap_u" ) " " value
         | "select " value ", " value ", " value
         | "load " name " " class " " value
         | "store " name " " class " " value ", " value
         | "call @" name "(" [ value { ", " value } ] ")"
         | "call_set [@" name { ", @" name } "] " value "(" [ value { ", " value } ] ") miss #" int
         | "mask_raise " int | "mask_restore " value | "wait" | "sp_set " value | "barrier"
class   := "plain" | "volatile" | "mmio1"
bound   := "bound @" name " b" int " " ( int | "unbounded" | "extent " name "." kind " " int ) NL
range   := "range @" name " " value " " sint "..=" sint NL
window  := "window @" name " w" int " " ( "sequence" | "const_time" ) " b" int "." int " ..= b" int "." int NL
span    := "span @" name " b" int "." int " " ( path ":" int ":" int | "generated(" name ")" ) NL
```

An instruction has the `value ": " ty " = "` prefix exactly when its operation has a result: every operation but `store`, `mask_restore`, `wait`, `sp_set`, `barrier` and a `call` or `call_set` of a `void` function. In `store <space> <class> <addr>, <v>` the address is the first value. In `b<k>.<i>`, `i` counts the lines of block `b<k>` from 0, the terminator included. A `range` row reads its value unsigned when `lo >= 0` and as two's complement when `lo < 0`.

**Canonical text (LV10).** A text is canonical when it matches the grammar byte for byte (ASCII, one line feed per line, one at the end of the file, no blank line, no comment, no tab, no space the grammar does not write) and:

1. blocks of a function are numbered `b0`, `b1`, .. in the order written, slots `s0`, `s1`, .. likewise, windows `w0`, `w1`, .. per function in the order written;
2. values of a function are numbered `v0`, `v1`, .. in the order they are defined in the text: the function's parameters, then for each block its parameters, then its instruction results;
3. `bound` rows are ordered by the function's position in the unit, then block number; `range` rows by function, then value number; `window` rows by function, then window number; `span` rows by function, then block, then line; there is one `span` row per instruction and terminator (LV7);
4. `space`, `data` and `fn` lines keep the order the producer wrote: that order is the declaration order LK4 reads, and no rule sorts it.

`parse_unit` refuses any other text with LV10; `print_unit(parse_unit(t)) == t` on every canonical `t`.

**The skeleton build** is the first case of the corpus (`e2e/skeleton`, below) and the smallest build that crosses every contract: two units, one cross-unit call, one relocation in a `vectors` item, one linker-defined symbol, one `unbounded` loop, one scripted load and one `mmio1` store. The addresses are the input and output data registers of port B of the slice's part (UNVERIFIED against the part's reference manual; the case needs only that they lie outside RAM and flash).

```text
lir 1
unit startup context boot
space mem bits 32 stack
data @vectors mem rodata default vectors align 4 = addr @__lk.stack.hi, addr @reset
fn @reset() -> void noreturn {
b0():
    jump b1()
b1():
    call @tick()
    jump b1()
}
bound @reset b1 unbounded
span @reset b0.0 generated(startup)
span @reset b1.0 generated(startup)
span @reset b1.1 generated(startup)
```

```text
lir 1
unit app context main
space mem bits 32
fn @tick() -> void {
b0():
    v0: i32 = iconst 1207960592
    v1: i32 = load mem volatile v0
    v2: i32 = iconst 1
    v3: i32 = xor v1, v2
    v4: i32 = iconst 1207960596
    store mem mmio1 v4, v3
    ret
}
span @tick b0.0 app.qz:3:5
span @tick b0.1 app.qz:3:5
span @tick b0.2 app.qz:4:5
span @tick b0.3 app.qz:4:5
span @tick b0.4 app.qz:5:5
span @tick b0.5 app.qz:5:5
span @tick b0.6 app.qz:6:1
```

With the script `0x00000000`, `0x00000001` the trace is:

```text
access volatile load mem 0x48000410 32 0x00000000
access mmio1 store mem 0x48000414 32 0x00000001
access volatile load mem 0x48000410 32 0x00000001
access mmio1 store mem 0x48000414 32 0x00000000
end script_end
```

**Trace text (LI2).** One event per line, then one `end` line, each closed by a line feed. An address is `0x` and `bits / 4` digits of its space; a value is `0x` and `width / 4` digits (an `i1` prints as `0x0` or `0x1`).

```text
access ( volatile | mmio1 ) ( load | store ) <space> <addr> <width> <value>
intrinsic mask_raise <level>
intrinsic mask_restore
intrinsic wait
intrinsic barrier
intrinsic sp_set <addr>
foreign @<sym>( <value>, .. )
invalid_op @<fn> b<k>.<i>
end ret [ <value> ]
end trap #<n>
end fact_violated(<row>)
end script_end
end step_limit
```

`<row>` is `range @<fn> v<n>`, `bound @<fn> b<k>`, `slot_init`, `ram_init` or `access_outside_item`. The mask state is not printed (LV15: it has no meaning a trace could compare). `invalid_op` lines appear only where the case arms them (LI7).

**Record encoding.** `Obj@1` and the annotation are written as canonical JSON (`regolith_hash::canonical_json`, lithos 4.10: objects, arrays and strings only). The keys are the field names of the tables in 29.5.2 and 29.5.3, with `"v": "1"` and `"record": "Obj"` or `"record": "Annotation"`. An integer is its decimal string; a byte string is lower-case hex; a boolean is `"true"` or `"false"`; an absent field (`block` on a `pool` row, `bound` on a block that heads no loop, `context` on a foreign import) is an absent key, never an empty string; `bound` is the decimal string, `"unbounded"` or `"extent(<region>.<kind>, <step>)"`; `provenance` is `"first_party"` or `"foreign(<block>, <sha256 hex>)"`. Array order is part of the record (OB6): `sections` by kind in the order of LK4 then declaration order; `symbols` in declaration order; `relocs` by section then offset; `frames` in function order; `block_map`, `calls`, `contracts` and `lines` by function then offset; `windows` by function then id. In the annotation every array is in ascending `addr` (`functions` by `addr`, `windows` by `addr_lo`). File names: `<unit>.obj.json`, `<image>.ann.json`. The double-run gate compares these bytes.

**Region table of a link.** The linker's input is the region table with each placement already resolved to a region (stage 8 resolves the 24.1a demands; its refusals `Q88001 placement_no_region` and the capability codes of 24.1a are cases over `.qz` source, not link cases). As a file (`regions.toml`):

```toml
arch = "thumbv7em"
unit_order = ["startup", "app"]

[[region]]
name = "flash"
space = "mem"
lo = "0x08000000"
hi = "0x08080000"
caps = ["rx"]

[[region]]
name = "sram"
space = "mem"
lo = "0x20000000"
hi = "0x20020000"
caps = ["rw"]

[place]                # what `default` means for each section kind, and each class word the objects use
vectors = "flash"
code = "flash"
rodata = "flash"
data = "sram"
data_load = "flash"
bss = "sram"
noinit = "sram"

[stack]
region = "sram"
size = "0x400"         # at the top of the region: __lk.stack.hi is the region's `hi`
```

**Corpus home and case forms (decision N14-L407).** `conformance/quartzite/_toolchain/`. The directory name starts with `_`, so the conformance runner of lithos 11.11 does not read it as a case: these are inputs of crate tests (lithos 14.4.2 item 4 counts a corpus file as a case).

| Directory | Files | A test asserts |
| --- | --- | --- |
| `lir/accept/<name>.lir` | one canonical unit that needs no other unit | `print_unit(parse_unit(t)) == t`; `verify_all` of the one unit is clean |
| `lir/build/<name>/` | `units/*.lir`, `build.toml` (`unit_order = [..]`, `foreign = [{ sym, params, result }]`) | every unit round-trips; `verify_all` over the build is clean |
| `lir/refuse/<LVn>_<slug>/` | `units/*.lir`, `build.toml`, `expect.toml` (`rule = "LV12"`, `unit = "<name>"`) | the refusals name exactly that one rule, in that unit. A case that breaks two rules is malformed. For LV10 the one unit is a non-canonical text and `parse_unit` is the function under test. At least one case per rule LV1 to LV15, and one per whole-build clause of LV4, LV11 and LV13 |
| `interp/<name>/` | `units/*.lir`, `build.toml`, `case.toml`, `trace.txt` | the printed trace of `interpret` equals `trace.txt` byte for byte |
| `e2e/<name>/` | an `interp` case plus `regions.toml` | the interpreter gives `trace.txt`; `build_units` (verify, backend, link, stage 9) succeeds; the emulator on the image gives `trace.txt` (LI5); the RAM addresses of the link's address map equal `[map]`; two runs give equal `Obj@1`, annotation and image bytes |
| `link/<name>/` | `objs/*.obj.json`, `regions.toml`, `expect.toml` | `[symbols]` (name to address) and `[extents]` of the result equal the file's; `not_placed = [..]` sections are absent; or `code = "Q88003"`, `slug = "region_capacity_exceeded"` is the one diagnostic |
| `mc/<table>/vectors.tsv` | lines `words`, `row`, `operands`, `source` separated by tabs: hex 16-bit words separated by spaces, the table row name, `name=value` pairs separated by commas, the manual section | `encode(row, operands) == words` and `decode(words) == (row, operands)` |

`case.toml` (every address and value a hex string as in the trace text):

```toml
entry = "reset"                      # the function the run starts in
args = []
ram = "initialised"                  # or "reset" (LI1)
step_limit = 10000
script = ["0x00000000", "0x00000001"]

[map]                                # symbol to address value; a function's is its fn_addr value
stack = ["0x2001fc00", "0x20020000"]
symbols = { vectors = "0x08000000", reset = "0x08000101", tick = "0x08000201" }
extents = { }                        # "<region>.<kind>" = { lo, hi, load }

[[foreign]]                          # one per call to a 41.10a symbol, in order; absent here
sym = "ext_read"
result = "0x00000000"
writes = [{ addr = "0x20000010", bytes = "00ff" }]
```

In an `e2e` case the code addresses of `[map]` are used by the interpreter run only and are not compared with the link (a backend chooses its code sizes); a trace of an `e2e` case therefore holds no code address. An `e2e` run on the emulator starts as the architecture resets (Thumb: the stack pointer and the program counter from the first two words of the `vectors` section), which must reach the same function as `entry`.

Stage-9 refusals (AN2, AN3, AN4, AN6) have no files of their own: a test builds an `e2e` case in process, changes one thing it names (an image byte, a `blocks` row, a `frame_bytes`, a `bound`), and asserts the one defect `verify_image` returns.

**Thumb rows of the first slice.** The row names below are the table's own mnemonics (MC4) for the integer subset the skeleton, Blinky and the slice program need first; the table grows by rows, never by renaming one. Operand fields in parentheses. Encodings are not printed here: each row's vector cites the manual.

`mov_r (rd, rm)`, `movs_i8 (rd, imm8)`, `adds_i8 (rdn, imm8)`, `subs_i8 (rdn, imm8)`, `adds_r (rd, rn, rm)`, `subs_r (rd, rn, rm)`, `cmp_i8 (rn, imm8)`, `cmp_r (rn, rm)`, `ands (rdn, rm)`, `orrs (rdn, rm)`, `eors (rdn, rm)`, `mvns (rd, rm)`, `lsls_i5 (rd, rm, imm5)`, `lsrs_i5 (rd, rm, imm5)`, `asrs_i5 (rd, rm, imm5)`, `ldr_pc (rt, imm8)`, `ldr_i5 (rt, rn, imm5)`, `str_i5 (rt, rn, imm5)`, `ldrb_i5 (rt, rn, imm5)`, `strb_i5 (rt, rn, imm5)`, `ldr_sp (rt, imm8)`, `str_sp (rt, imm8)`, `add_sp_i7 (imm7)`, `sub_sp_i7 (imm7)`, `push (regs, lr)`, `pop (regs, pc)`, `b (imm11)`, `b_cond (cond, imm8)`, `bl (imm24)`, `bx (rm)`, `blx_r (rm)`, `wfi`, `cpsid_i`, `cpsie_i`, `udf (imm8)`, `nop`. `bl` is the one two-word row of the set.

---
