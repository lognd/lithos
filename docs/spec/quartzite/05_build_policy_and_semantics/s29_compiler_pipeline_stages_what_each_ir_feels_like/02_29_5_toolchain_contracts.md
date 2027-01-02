# 29.5 Toolchain contracts: `LIR@1`, `Obj@1`, the image annotation
Status: current

Up: [05 Build policy and semantics](../README.md). Decision N14-Q221 (owner direction 2026-12-13: "our own tool chain from start to finish, including linking"), amended by N14-Q223 to N14-Q229 (ticket VTBBTGT, r4 audit) and N14-Q230 to N14-Q234 (ticket MMMJC63, r4 design review: text and record forms, linker-defined symbols, integer-first order, the LI5 emulator) and N14-Q235 to N14-Q239 (ticket ST200V7: the gaps the writers of the slice 1 tests found; trap sites, one name space, record offsets, operand values, stage-9 defect forms, new AN7) and N14-Q240 (ticket ST200V7, integration review: the linker's defect code, trusted indirect calls, `symbols` order, the emulator's access class) and N14-Q241 to N14-Q243 (ticket W8M4QBE, slice 2 planning: the early startup phase, the idle end LI8, entry runs on one memory LI9, the from-source `e2e` case). The design note and the open owner questions T1 to T8 are working notes, not part of this repository. No rule below takes a side on T1 to T6; T7 (the host `sim` engine) is confirmed and T8 (the process home) is answered as option (a), provisionally, by decision N14-L520 (a delegated ruling, Logan may overrule), and 29.5.6 says so.

Status of this section. The rules are normative and the rule ids (`LV`, `LI`, `OB`, `LK`, `AN`, `MC`) are stable: an id is never reused or renumbered, a new rule takes the next number, and a change to a rule is a decision row. The spellings of the text form and of the record fields are proposed (tickets PK3D574, VTBBTGT, MMMJC63, ST200V7) so that corpus cases can be written before backend code; 29.5.7 gives the canonical text, the record encodings and the corpus case forms, and the owning task freezes them in IC-LIR and IC-OBJ (lithos 14.4). Nothing here was run or measured. A row marked UNVERIFIED rests on memory of an external document.

A firmware build runs no external compiler, assembler or linker: code generator, instruction encoder, linker, startup, helpers and image writers are the toolchain's own (27.1, 27.4 Image provenance; lithos 14.7.1 item 4a). Three contracts are fixed; everything below them is replaceable.

1. `LIR@1`: what stage 6 hands to a backend.
2. `Obj@1`: what a backend hands to the linker. A backend is one interface, `LIR@1 -> Obj@1`: `native(<arch>)` or `cc(<pin>)`.
3. The image and its annotation record: what stage 9 reads. Stage 9 never learns which backend ran.

Not a compiler framework: one producer (stage 6), no stability promise to a third party, no plug-in pass, no hosted target. The world is closed (39 A4): no recursion, a static call graph, bounded loops (one exception, the `noreturn` root loop below), no heap, no unwinding, no position-independent code.

## 29.5.1 `LIR@1`

Since 1.0: [23. The low-level form](../../1.0/23_low_level_form.md) and [23a. What a back end may change](../../1.0/23a_what_a_back_end_may_change.md) go before this text.

**Unit.** One unit per context, one startup unit, one unit per 41.10a block (its wrappers), one helper unit (27.1). A unit is a header, data items and functions. Unit names are distinct in a build. The startup unit is the unit named `startup` (decision N14-Q235): the name is reserved, `startup_unit` (29.5.5) writes it, and every rule that says "the startup unit" (LV13, LV14, LI6) reads the unit's name and nothing else.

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

**Names (decision N14-Q235).** The `@` names of a build are one name space: the `data` items and functions of every unit, the 41.10a symbols and the linker-defined symbols. A name is defined once in the build (LV13); a `call`, `call_set` or `addr` in any unit resolves to that one definition, whichever unit holds it. No name is local to a unit.

**Linker-defined symbols (decision N14-Q231).** The names `@__lk.<region>.<kind>.lo`, `.hi` and `.load`, and `@__lk.stack.lo` and `@__lk.stack.hi`, are defined by the linker and by no unit (LK8). `lo` and `hi` are the half-open extent of the sections of that kind placed in that region; `load` (kind `data` only) is the address of the extent's load image; `stack` is the extent of the `runtime { stack: }` reservation. `addr @__lk..` is admitted in the startup unit only (LV14): the vector table's first word is `addr @__lk.stack.hi`, and the `init:` loops of startup run between these addresses (29.5.5). Their values reach the interpreter through the address map of LI1, so the interpreter and the image agree on them as on every other address. No other name may start with `__lk.`.

**Memory.** All v0 architectures are little-endian and so is `LIR@1`: a `load` or `store` of width w reads or writes w/8 bytes, least significant first. Memory is bytes with no type: a value stored at one type and loaded at another of any width is defined by those bytes. The memory of a run is the `data` items of the build plus the live slots (below); nothing else exists (LI6).

**Slots.** `slot s<k> <n> align <a>` reserves `n` bytes of the function's frame for one activation; `slot_addr s<k>` gives its address in the space marked `stack`. A slot is how an addressable local exists (an out-parameter `&mut T` or a `#[layout(c)]` record lent to a call, 41.10a; an array local too large for values): it costs frame bytes, counted in `frames` and the stack bound (24.3), and no static RAM. A slot byte is not readable before this activation wrote it (premise `slot_init`, below), and a slot address does not outlive the activation (LV12).

**Operations.** Every operation has one defined result or one defined trap for every operand value: there is no undefined behaviour and no poison value. What an operation cannot make total by itself is stated as a premise row (Side tables), which the interpreter checks on every run (LI3) and which stages 2 to 4 proved.

| Group | Operations | Meaning |
| --- | --- | --- |
| constants | `iconst <n>`, `fconst <hex>`, `addr @<sym> [+ <n>]`, `slot_addr s<k>` | the result type is the one written on the definition (`<v>: <ty> =`); `iconst` takes a decimal integer inside that type (signed or unsigned reading); `fconst` gives the IEEE 754 bit pattern; `addr` gives the address value (Data), and its type is the integer of the symbol's space `bits` (LV13) |
| integer | `add sub mul` each with one mode suffix `.wrap`, `.sat_s`, `.sat_u`, `.trap_s`, `.trap_u`; a trap mode ends `site <site>` | modular, saturating, or trap on overflow; the mode is always written |
| division | `udiv urem sdiv srem`, suffix `.trap`, ending `site <site>` | a zero divisor traps; `sdiv` of the least value by -1 traps and `srem` of it is 0; `sdiv` truncates toward zero and `srem` takes the dividend's sign |
| bits | `and or xor not`, `shl lshr ashr` | a shift count at or above the width gives 0 (`shl`, `lshr`) or the sign fill (`ashr`); the count is read unsigned |
| compare | `icmp.eq ne ult ule slt sle`, `fcmp.oeq one olt ole uno` | result `i1`; an ordered compare with a NaN operand is 0 |
| convert | `zext sext trunc`, `fcvt`, `itof.s itof.u`, `ftoi.sat_s ftoi.sat_u ftoi.trap_s ftoi.trap_u`, `bitcast` | `ftoi.trap_s` and `ftoi.trap_u` end `site <site>`. `ftoi` rounds toward zero, then saturates or traps when the result is outside the type; NaN to integer is 0 under `sat`, a trap under `trap`. `itof` and `fcvt` round to nearest even (`fcvt` to `f32` overflows to infinity as IEEE 754 does). `bitcast` is between `i32` and `f32` or `i64` and `f64` and keeps every bit |
| float | `fadd fsub fmul fdiv fsqrt fneg fabs` | IEEE 754 binary, round to nearest even, no contraction, no reassociation, no flush to zero. NaN rule below |
| choice | `select <c>, <a>, <b>` | |
| memory | `load <space> <class> <addr>`, `store <space> <class> <addr>, <v>` | class `plain`, `volatile` or `mmio1` (below); the access width is the type of the `load` result or of the stored value |
| call | `call @<fn>(<args>)`; `call_set [@<a>, @<b>, ..] <v>(<args>) miss <site>` | direct, or over a closed target set: `<v>` equal to a listed address value calls that function; any other value traps at `<site>` |
| intrinsic | `mask_raise <level>` (returns the previous state), `mask_restore <v>`, `wait`, `sp_set <v>`, `barrier` | the masked region of 21.1, the idle wait, the startup stack pointer, a full memory barrier. The mask state is an `i32` whose value has no meaning in `LIR@1`: its only use is `mask_restore` (LV15) |
| terminator | `jump b<k>(<args>)`, `br <c>, b<k>(<args>), b<m>(<args>)`, `ret [<v>]`, `trap <site>` | `<site>` is a panic-site id (23.5), written `#<n>`. There is no multiway terminator |

Trap sites (decision N14-Q235). Every operation that can trap names its panic site: `<op> <operands> site #<n>` for `add sub mul` under `.trap_s` or `.trap_u`, for the division group and for `ftoi.trap_s` and `ftoi.trap_u`; `miss #<n>` on a `call_set`. An operation that traps ends the run exactly as the terminator `trap #<n>` of that site does (trace `end trap #<n>`), so the interpreter and the image agree on which site fired. No other operation carries a site.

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

**Verifier.** A unit that breaks a rule is refused before any backend runs; the refusal names the rule id. A refusal is a defect of stage 6, never a user diagnostic. LV1 to LV3, LV5 to LV10, LV12, LV14 and LV15 are decided per unit, as are the clauses of LV4, LV11 and LV13 that read one unit. The clauses that read other units (LV4: callee exists with the stated signature, acyclic graph; LV11: callers of a `noreturn` function; LV13: the symbol exists and its space has the stated `bits`, no name is defined in two units) are decided once, over all units, before the first backend runs (`verify_build`, IC-LIR).

Which unit a whole-build refusal names (decision N14-Q235): the unit that holds the offending line. LV4: the unit of the `call` or `call_set`; a call-graph cycle is refused once, in the unit that defines the first function of the cycle in unit order, then declaration order. LV11: the unit of the calling function. LV13: the unit of the `addr` (operation or initialiser); for a name defined twice, the unit of the later definition in unit order, then declaration order. `vectors` on two items is a per-unit refusal, since both lie in the startup unit; a `vectors` item in another unit is refused in that unit.

| Rule | Requirement |
| --- | --- |
| LV1 | SSA: each value is defined once and its definition dominates every use |
| LV2 | each `jump` and `br` passes the count and types of the target block's parameters |
| LV3 | operand classes and widths match the operation; `add sub mul` carry a mode suffix; division carries `.trap`; an `fconst` NaN is the canonical one or its negation |
| LV4 | each `call` names a function defined in the build or a 41.10a symbol, with matching arity and types; each `call_set` list is non-empty, its members have one signature, and it carries a `miss` site; the call graph over all units is acyclic |
| LV5 | the control-flow graph of each function is reducible and each loop header has one `bound` row |
| LV6 | each `load` and `store` names a declared `space` and one access class; the address width equals the space's `bits` |
| LV7 | each instruction and each terminator has one `span` row, and each `span` row names an instruction or terminator of the unit. LV7 is judged by `verify_unit` on the parsed unit: a text whose rows are in canonical order with one missing parses (LV10 is not broken) and is refused here |
| LV8 | each `window` is single-entry and single-exit; a `sequence` window holds no back edge and no call |
| LV9 | each `range` row has `lo <= hi` inside the value's type |
| LV10 | the text is canonical: printing the parsed unit gives the same bytes |
| LV11 | a `noreturn` function holds no `ret` and is called only as the last call of a `noreturn` function or entered as a root (20.3); `bound .. unbounded` appears only in a `noreturn` function |
| LV12 | a value computed from a `slot_addr` (through `add`, `sub`, `select` or a block parameter) is used only as an address operand, as an operand of those four, or as a call argument; it is never the stored value of a `store` nor a `ret` operand. A unit with a slot declares exactly one `stack` space |
| LV13 | each `@` name is defined once in the build (Names); each `addr @<sym>` (operation or initialiser) names a `data` item or function of the build, a 41.10a symbol or a linker-defined symbol (LV14), and the type of an `addr` operation is the integer of that symbol's space `bits`; an initialiser's bytes, zero runs and address words fill a whole number of bytes with each address word at an offset that is a multiple of its width; a `bss` or `noinit` item's initialiser is one `zero <n>`; `vectors` appears on at most one item, in the startup unit (a per-unit clause: the startup unit is known by its name) |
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
| LI6 | memory model. A `plain` access must lie wholly inside one `data` item or one live slot, else `fact_violated(access_outside_item)`. A `volatile` access wholly inside a `data` item reads or writes that item's bytes and is a trace event. Every other `volatile` access and every `mmio1` access is scripted: a load takes the next script value, a store changes no memory. A scripted foreign write (LI1) must lie inside a `data` item or a slot lent to that call, else the case is malformed. Startup (decision N14-Q231): in the startup unit a `plain` access may also lie wholly inside one linker-defined extent, whose padding bytes are memory. In a `reset` run the bytes of every `data` and `bss` extent and of the stack start unwritten and a `plain` load of an unwritten byte of them is `fact_violated(ram_init)`; a read of a `noinit` byte is a scripted load (the script supplies the value, in the interpreter and in the emulator), because `noinit` survives a reset (23.3); the load image of each `data` extent holds its items' initial bytes in layout order, padding zero, and is read-only A `noinit` load whose script is empty ends the run `script_end` in both engines (interpreter and emulator), never a default value (decision N14-L632). |
| LI7 | the interpreter computes floats with the first-party soft-float routines (the helper unit's laws), never the host FPU, so a trace is the same on every host; it reports an invalid operation (a NaN made from non-NaN operands) as an event a test may arm as a trap (28.1 non-finite monitors). Until the helper unit's soft-float laws exist (stage S3 of 29.1 Stage 7 by tier, decision N14-Q233) the interpreter refuses a unit that holds a float operation (`unsupported(float)`: not a trace end, the case does not run), the corpus of S1 and S2 is integer only, and no backend lowers a float operation: the slice program runs fixed point with the FPU off |
| LI8 | the idle end (decision N14-Q242). A run's input may state `waits = n`, `n >= 1`: the n-th `wait` of the run is a trace event like every other and then ends the run with `end idle`. A run that states no `waits` never ends at a `wait`. It is how a run that reaches a `Wait` idle loop ends at a known event; at `sim` the host scheduler ends the thread run at the `wait` where no context entry is due (29.5.6) |
| LI9 | entry runs (decision N14-Q243). The memory of a build outlives a run: a run may start on the memory an earlier run of the same build and address map left (IC-LIR `LirMemory`, `interpret_in`), and its writes stay. A context entry after startup is such a run of a function `() -> void`: the reset run first (RAM mode `reset`), then each entry in the order the case or the scheduler gives. Nothing but memory is carried from one run to the next: no value, no mask state, no pending state and no slot (every run starts with the stack empty at the top of the `stack` extent) |

A run through a preempting context is not modelled by one interpreter run: each context entry is a run, and the scheduler above it (29.5.6) orders them.

The emulator of LI5 (decision N14-Q234) is first-party and test-only: the crate `quartzite-emu`, a dev-dependency of the backend and driver tests and of no shipped crate. It executes the instructions the `mc` decoder returns, over the image's bytes, with scripted loads and stores at every address outside the image's RAM and flash extents, and prints the trace form of 29.5.7. It models the instruction rows the corpus uses and no peripheral, exception entry or timing; an instruction row it has no semantics for fails the case as `unsupported`, never as a pass. What it prints in slice 1 (decision N14-Q239): an access line for each load or store outside the image's extents, with the space of the region table; `intrinsic wait` at `wfi`; `end trap #<n>` at `udf`, `n` being the value of `r0` (the slice 1 `trap` shape, 29.5.2 Row kinds); `end script_end` at the exhausted read. `mask_raise`, `mask_restore`, `barrier` and `sp_set` have no instruction shape yet, so a case whose trace holds one of those lines is an interpreter-only case until a decision row gives the shape; so is a case with a `volatile` access inside a `data` item, which the image cannot tell from a `plain` one. The image carries no access class either (decision N14-Q240): the emulator prints a load outside the extents as `volatile` and a store as `mmio1`, so a case whose trace holds a `volatile` store or an `mmio1` load is interpreter-only; LI5 compares the whole line, so such an example is `not executed` (exit non-zero), and the count of interpreter-only examples is printed. A 41.10a symbol's address space is 32 bits wide in this edition (foreign import is Arm only, 29.5.2), which is the `space_bits` of `ForeignSym` (IC-LIR). It shares the `mc` table with the encoder, so it does not check encodings: the outside checks are the sourced vectors of MC1 (each vector cites the architecture manual) and MC3. Idle end and entry runs (decisions N14-Q242, N14-Q243): the emulator counts each `wfi` as a `wait` of LI8, so a run with `waits = n` ends `end idle` at the n-th. An entry run of LI9 starts at the function's `fn_addr` value on the RAM the earlier runs left, with the stack pointer at the top of the `stack` extent and the link register holding the architecture profile's `entry_return` value (Thumb: `0xfffffff9`, a value no function address has: UNVERIFIED against the Arm manual); the run ends `end ret` when control is transferred to that value. This is no model of exception entry: no register is stacked, no priority is compared, no pending bit is read, so what an entry-run case shows is the code of each context and the memory they share, never that the hardware enters them in that order. A third-party emulator may be added later as a second oracle in the test-only workspace (lithos 11.13); none is needed by a gate. The emulator stays test-only (decision N14-L521): it is no `twin` backend, no `qz build --self-check` verb exists, and its result is evidence only (28.1). The differential of LI5 runs on every member of `examples/` and every from-source `e2e` case by record and rerun (decision N14-L525): the reset run on the interpreter, under the register-file world of `quartzite-world` (decision N14-L527), records every value a load returned; that list is the `ScriptWorld` script the emulator reruns; the two traces are compared line by line, then `verify_image` runs. The result line names the end of the reset run (`idle`, `trap #n`, `script_end`, `step_limit`) and the address of the last instruction reached. A run that ends in `trap` or `step_limit` before the `entry` call of AN9 is `prefix_only`, never a pass: it is printed and counted, and the test exits non-zero (decision N14-L573). A test harness, not a facet, may script `ready_after(<register>.<field>, n_reads)` for the world of the differential only; the result line then prints `harness_ready: <register>.<field> after <n> reads`. An example may be on a checked-in `prefix_only_allowed.txt` list only with a reason and the missing behaviour named; the list length is printed in CI. A read of a `noinit` byte is a scripted load in both runs. The word is `rerun`, not `replay` (28.5 reserves replay). The claim of a pass is "on the paths run, the image does what the `LIR@1` does" (with the scripted readiness printed, where a harness scripted one), with the caveat of the shared `mc` table (MC3 is owed). Differential and emulator rules (decision N14-L632). The final-state compare covers every `data` and `bss` byte, and the `noinit` bytes only if the run wrote them; the stack and padding are not compared. `prefix_only_allowed.txt` rows carry `example`, `missing_behaviour` and `expires: <date>`; expiry is checked against the committer date of the commit under test, a release check also compares the UTC date, the file has a maximum line count that may only be lowered, and `harness_ready` rows count against the same ratchet. `ready_after` is defined: `n_reads >= 1`; an unknown register or field is a harness refusal (exit class 3); the register must have a facet row. `unmodelled_access` is never scripted unless `ready_after` names it, and is never 0. No result of the emulator, the interpreter or the differential is a build output, a carry, a guarantee or a grade.

## 29.5.2 `Obj@1`

One record per unit, written by the backend, or made by importing a foreign ELF object (below).

| Field | Content |
| --- | --- |
| `v` | `1` |
| `unit` | the `LIR@1` unit name; for a foreign import the 41.10a block name |
| `arch` | the architecture profile id (16.1), as the region table spells it (`thumbv7em`). `native_thumb()` lowers ARMv7E-M integer code in slice 1: it writes `thumbv7em` and its backend id is `native(thumbv7em)`; every object of a link has the `arch` of its region table (`build_units` checks this before the link; a mismatch is a `BackendDefect`) |
| `context` | the unit's context id (the unit header); absent for a foreign import. The linker copies it to `functions[].context` of the annotation |
| `provenance` | `first_party`, or `foreign(<41.10a block>, sha256)` |
| `sections[]` | `name`, `kind` (`code rodata data bss noinit vectors`), `place` (the placement class or region of 24.1a), `align`, `bytes` or `size` |
| `symbols[]` | `name`, `section`, `offset`, `size`, `kind` (`fn object`), `binding` (`local global weak`; `weak` only from a foreign import), `root` (true for a vector, a handler, the entry) |
| `relocs[]` | `section`, `offset`, `kind`, `symbol`, `addend`; `kind` is a row of the architecture's `mc` table. An `addr` word of a `data` initialiser is a data relocation of the table's absolute kind |
| `frames[]` | `fn`, `bytes`: the stack frame the backend laid out, slots included (24.3): the deepest stack-pointer excursion below its value at entry, pushed registers included, which is what AN4 reads back |
| `block_map[]` | `fn`, `kind` (`block pool pad`), `block` (the `LIR@1` block id; absent for `pool` and `pad`), `offset`, `size`, `end` (`fall branch ret trap`; `block` rows only), and the block's `bound` where it heads a loop: a number, `unbounded`, or `extent(<region>.<kind>, <step>)`, as the unit wrote it |
| `calls[]` | `fn`, `offset`, `targets[]`: each call instruction with its closed target set |
| `windows[]` | `id`, `kind`, `fn`, `offset_lo`, `offset_hi` |
| `contracts[]` | `fn`, `offset`, `row`: each lowering-contract site (29.1) |
| `lines[]` | `fn`, `offset`, `span` |

Row kinds of a code section. `block`: instructions of one `LIR@1` block (one block may have several rows; where the block heads a loop, its first row, the one at the lowest offset, is the target of every back edge and the only one that carries the `bound`). `pool`: a literal pool, constants and address words that instructions of the same function load PC-relative (ARMv6-M has no wide immediate move: UNVERIFIED against the Arm manual; whether a backend uses pools elsewhere is its choice); never decoded, never a branch target. `pad`: alignment bytes whose value the `mc` table states (Thumb: the `nop` word, bytes `00 bf`, repeated from the row's first byte; a Thumb `pad` row is a whole number of halfwords); never executed. `end`: how control leaves a `block` row: `fall` (the last instruction is no branch, return or trap; control runs into the next row, which is a `block` row of the same function), `branch` (the last instruction is a direct branch to a block start of the same function: on Thumb `b` or `b_cond`; after a `b_cond` control may also run into the next row, which is then a `block` row of the same function, so a two-way `br` is a row ending in `b_cond` followed by a row or by a `b` in a row of its own), `ret` (the table's return shapes: on Thumb `bx lr` and a `pop` that loads `pc`, which are also the exception return of a root handler; on AVR `ret` and `reti`), `trap` (the panic prologue; no successor; in slice 1 the row loads the site number into `r0` and its last instruction is `udf imm8=0`, a shape the panic prologue of 23.5 replaces by a decision row). A direct branch, a return or a `udf` is the last instruction of its row; a call (`bl`, `blx_r`) may stand anywhere in a row.

Offsets (decision N14-Q236). Every `offset` of `symbols`, `block_map`, `calls`, `windows`, `contracts` and `lines` counts bytes from the start of one section: for `symbols` the section the row names, for the other five the section that holds the `symbols[]` row of the row's `fn`. A function lies wholly in one section. `block` is the decimal block number of `b<k>`. A relocated field (an `abs32` word, a `bl`) is written as zero in `bytes`; the constant is the `addend`.

| Rule | Requirement |
| --- | --- |
| OB1 | every byte of a first-party code section lies in exactly one `block_map` row (`block`, `pool` or `pad`) |
| OB2 | every `LIR@1` block reached from a root has a `block_map` row, and every `bound` and `window` row of the unit is carried |
| OB3 | every observable event of the unit (29.5.1) appears once per execution path, in `LIR@1` order. This is a tested property (LI5 cases), not a validation of the record: `Obj@1` holds no event table. What validation can check of it is `contracts[]` for `mmio1` (29.1) |
| OB4 | every call instruction has a `calls` row. An indirect branch is one of: a call with a `calls` row; the return of a row whose `end` is `ret`. No other indirect branch exists: no backend emits a table branch (TBB, TBH, a computed `pc` load, AVR `ijmp` as a jump) in this edition |
| OB5 | a relocation kind outside the architecture's table fails validation (Thumb in slice 1: `abs32` and `bl`, 29.5.4) |
| OB6 | the record is a pure function of the `LIR@1` unit, the backend id and the toolchain build: no time, no host path, no map-iteration order |
| OB7 | loop shape is kept: a `LIR@1` loop header maps to exactly one `block` row that heads the same loop with the same `bound` (the first row of that block; a later row of the block and a row of a block that heads no loop carry none), and a call in `LIR@1` is a call instruction in the object. A pass that unrolls, rotates, peels or duplicates a loop, or inlines a call across a `bound`, `window` or frame row, is not admitted until a bound-transfer rule for it and a corpus case exist (a decision row each). Straight-line rewrites inside a block are free |

**Foreign import.** A 41.10a object is an ELF32 little-endian relocatable file or an `ar` archive of them, for an Arm target; no AVR object and no AVR relocation is accepted in this edition (41.10a). Import checks the build attributes (41.10a), then maps sections, symbols and relocations into `Obj@1` with empty `block_map`, `frames` and `lines` (its depth and time are authored, 41.10a). Relocations accepted (names as in the Arm ELF ABI; list UNVERIFIED against that document, and to be verified before a corpus case of `Q84423 extern_object_unfit` is written): `R_ARM_NONE`, `R_ARM_ABS32`, `R_ARM_REL32`, `R_ARM_TARGET1` (as `ABS32`), `R_ARM_PREL31`, `R_ARM_THM_CALL`, `R_ARM_THM_JUMP24`, `R_ARM_THM_JUMP19`, `R_ARM_THM_JUMP11`, `R_ARM_THM_JUMP8`, `R_ARM_THM_MOVW_ABS_NC`, `R_ARM_THM_MOVT_ABS`, `R_ARM_V4BX` (ignored). Any other relocation, a section group, thread-local storage and any relocation relative to a global offset or procedure linkage table are refused: `Q84423 extern_object_unfit`, naming object, section and relocation.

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
| LK7 | one host platform, equal inputs: equal bytes (29.3). Between host platforms equal bytes are not claimed: OB6 and this rule name no input that differs by host, and no measurement exists (open_questions T6). No output holds an absolute path or a timestamp: the image, its DWARF line table, the `.map` and the annotation carry workspace-relative paths only (decision N14-L528) The compared file set is the image, the `.hex` and `.bin`, the `.map`, the annotation and the DWARF line table; the axes that must not change a byte are the build directory, `--jobs`, TZ, locale, HOME and file mtime order (decision N14-L632). |
| LK8 | linker-defined symbols (29.5.1; decision N14-Q231). For each region and each kind of `data bss noinit` with a placed section there, the linker defines `__lk.<region>.<kind>.lo` and `.hi` (half-open; both padded to the architecture profile's `extent_align`, 4 on Thumb and 1 on AVR, the pad bytes inside the extent), and for `data` also `.load`; it defines `__lk.stack.lo` and `.hi` from `runtime { stack: }`. A reference to one is a relocation of the table's absolute kind. A symbol of an extent that holds no section is defined with `lo == hi`, at the address the extent would start at in the order of LK4; the address map lists such an extent only where a unit names it. The linker resolves each `extent(..)` bound to its number in the annotation. These symbols are in the `.map` and in the address map the link returns, and occupy no byte |
| LK9 | a defect of a first-party input object (an undefined or doubly defined symbol, a relocation kind the table does not name, a relocation outside its section, a branch that needs a veneer the linker does not write) is the compiler defect `Q84424 link_input_defect`, naming the object, the symbol and the cause; `Q84421 extern_object_escapes` is the code of a foreign object only (41.10a) (decision N14-Q240) |

## 29.5.3 Image annotation

Since 1.0: [24. What an image says of itself](../../1.0/24_image_and_files.md) goes before this text.

The annotation record is written by the linker beside the image and read by stage 9 (29.1). It is build-time data and adds no byte to the image.

| Field | Content |
| --- | --- |
| `v` | `1` |
| `image` | sha256 of the ELF image bytes |
| `functions[]` | `symbol`, `addr`, `size`, `frame_bytes`, `context`, `provenance`, `root` (bool: true for a vector, a handler, the entry; trusted, AN5). `addr` is the address of the first byte (on Thumb bit 0 is clear), as every `addr` of the annotation is; the `fn_addr` value is in the address map, not here |
| `blocks[]` | `fn`, `kind` (`block pool pad veneer`), `addr`, `size`, `end`, `bound` where the block heads a loop (a number or `unbounded`) |
| `calls[]` | `addr`, `targets[]` |
| `windows[]` | `id`, `kind`, `addr_lo`, `addr_hi` |
| `contracts[]` | `addr`, `row` |
| `lines[]` | `addr`, `span` |
| `regions[]` | `name`, `lo`, `hi`, `kind` (`code ram other`). Trusted (AN5), written by the linker from the region table it read (29.5.2) and the address map (LK8); AN7 compares it with the region table the driver reads from the facts |
| `extents[]` | `kind` (`data bss noinit stack`), `region`, `lo`, `hi`, `load` (`data` only). Trusted (AN5), written by the linker from the address map (LK8) |
| `extent_align` | the architecture profile's `extent_align` (LK8). Trusted (AN5) |
| `startup` | `reset_fn`, `early_fn` (or null), `entry_fn`, `vectors[]` (slot to function name), `init[]` of (`kind`, `extent`). Trusted (AN5): the generated startup unit's own statement, written by the linker |

The rows marked trusted are the linker's statement, not `Obj@1` data: the linker read the `Obj@1` symbols (29.5.2) and wrote `functions[].root` itself, so AN1 stands and stage 9 reads no `Obj@1` (decision N14-L575).

| Rule | Requirement |
| --- | --- |
| AN1 | the record names no backend: no field tells `native` from `cc` |
| AN2 | every executable byte of the image (a byte of a segment with the execute flag, 29.5.7 Image form) lies in one `blocks` row (any kind) or inside a `foreign` function's extent; any other byte is `Q94421 image_object_unprovenanced` (27.4). One defect per maximal run of such bytes, naming the run's first byte |
| AN3 | stage 9 decodes each `block` and `veneer` row with the `mc` table and decodes no `pool` or `pad` row. It fails the build as a compiler defect on: an undecodable word; a branch that leaves a row other than at its end; a direct branch target that is no `block` start, no `veneer` start and no `calls` target; a row whose last instruction does not match its `end`; an indirect branch OB4 does not admit; a PC-relative load whose address is outside a `pool` row of the same function; any branch into a `pool` or `pad` row. One defect per instruction, at the address of that instruction (the undecodable word, the branch, the load; for an `end` mismatch the row's last instruction). A branch target inside a `pool` or `pad` row is that cause and not "no start"; a `bl` with no `calls` row, or to an address that is no target of its row, is "no start"; a `blx_r` with no `calls` row is the indirect-branch cause |
| AN4 | stage 9 computes each function's frame from every instruction that changes the stack pointer, over the decoded control-flow graph of AN6 (the deepest point on any path; the depth at a join must agree on all edges); it must equal `frame_bytes` (24.3). The prologue alone is not the measure. One defect per function, holding the depth read and the depth stated; where the depths at a join disagree the function has no depth and the depth read is reported as the greatest `u32` |
| AN5 | trusted and checked parts. Trusted, under A3a (39): the value of each `bound` row, the `targets[]` of a `call_set`, the row boundaries. Checked from the image, independent of those rows: AN2 to AN4, AN6, the window, contract and hardening checks of 29.1. `functions[].root`, `regions[]`, `extents[]`, `extent_align` and `startup` are trusted rows (A3a): AN8 to AN11 check the image against them, not them against the source (decision N14-L575). A static time or stack figure that reads a trusted row says so in its grade line (21.3, 24.3). `verify_image` returns the trusted rows by name, in this order and each list in ascending address: `rows @<fn>` for each first-party function, `bound @<fn> 0x<addr>` for each row with a `bound`, `calls 0x<addr>` for each `calls` row with more than one target or at an indirect call (`blx_r`: the image names no target, so even one target is trusted; decision N14-Q240); an address is 8 lower-case hex digits |
| AN6 | stage 9 rebuilds the control-flow graph of each first-party function from the decoded branches and finds its natural loops without reading `bound`; a loop whose header has no `bound` row, an irreducible graph, and a `bound` on a block that heads no loop each fail the build as a compiler defect. A wrong bound value on a real loop is not detectable here (AN5). One defect per function and cause |
| AN7 | before any other rule, stage 9 checks that the image is the one the annotation names: the sha256 of the image bytes equals `image`, and the bytes are an image of the form 29.5.7 gives, and the annotation's `regions[]` equal the region table the driver read from the facts (a second source, decision N14-L575; one defect per differing row). A failure is the one defect of the run (hash mismatch first, then not an ELF image); nothing else is evaluated (decision N14-Q238) |
| AN8 | the vector table (decisions N14-L522, N14-L523, N14-L571). On Thumb, stage 9 reads the `vectors` segment of the image (Image form below), `regions[]` of the annotation and the linker-defined symbols (LK8). Word 0 equals the value of `__lk.stack.hi` and that address lies in, or at the end of, a RAM region. Word 1 has bit 0 set and, with bit 0 cleared, is the `addr` of the first `block` row (lowest offset) of the reset function of the `startup` unit. Words 2 and 3 (NMI, HardFault) are never zero: each has bit 0 set and, with bit 0 cleared, is exactly the `addr` of the vector-stub row of `@rt.panic.enter` (a first-party generated stub, a root `functions[]` row); equality, not membership in the root set (decision N14-L629). A word 2 or 3 bound to any other row is `Q82108 fault_slot_bound` at stage 8 (a user diagnostic naming the slot and the row); a build whose panic stub is absent is a tool defect (`image self-check failed`). The root set is the rows with `functions[].root` true and no other (decision N14-L630); `image_vector_targets:thumb` (the check that every non-zero word names a root row) is an unchecked name until C5 lands it. On AVR the vector table is not read at stage 9: the name `image_vectors:avr` is unchecked (decision N14-L630). Every other non-zero word has bit 0 set and, with bit 0 cleared, is the `addr` of a `functions[]` row whose function is a root (`functions[].root`, 29.5.3). Any other zero word is admitted only while `unbound_vector_trap` is a name in `Built.unchecked` (29.5.5), and the pass line then ends `unchecked: unbound_vector_trap`. The word of slot k is the `addr` of the function `startup.vectors` names for slot k, and the table length equals the number of vector slots the startup names plus one word (checked against the trusted `startup` row only, AN5). The table's first byte equals the boot fetch address of the architecture facts (`vector_boot`, the flash origin of the region the image slot names), or the build names a loader that reads it (27), else it is one defect for the table address; until that architecture fact exists the pass line ends `unchecked: vector_boot`. The table starts at an address that meets the alignment of `Q82102 vector_table_misaligned` (20.3) and agrees with `Q82101 vector_table_misplaced`: stage 8 refuses a user program that cannot meet them, so a misaligned or misplaced table seen here is a defect of the build. On AVR AN8 is not defined in this edition: the AVR table is the `Built.unchecked` name `image_vectors` and stage 9 prints it. One defect per word, naming the word index, and one for the table address |
| AN9 | the reset path (decisions N14-L522, N14-L523). From the reset address of AN8, over the control-flow graph of AN6, the reset function reaches, in this order: the `early` call where `startup.early_fn` is not null, the init loops of the `runtime` block (each between the linker-defined symbols of LK8, with a `bound .. extent` row), one `calls` row whose target is the function `startup.entry_fn` names, and the idle loop (29.5.5: `wait` and a jump, or the jump alone, in a loop whose header carries `bound .. unbounded`). Each step is a node that dominates the next in the order listed, and the idle loop is post-dominated by nothing (it never exits). A step whose extent is empty (`lo == hi`, LK8) is absent and not required. No instruction reached before the first init loop loads from an address inside a `data`, `bss` or `noinit` extent (an access to the `stack` extent is allowed): this is the static counterpart of LI6, which only the interpreter judges, and it covers the reset function and every function reachable from it before the first init loop (`calls` rows), the `early` callee and its helpers included. Addresses are decided by one forward pass over that control-flow graph, tracking registers that hold a pool constant, a linker symbol, or a constant plus an offset; a load whose address is not decided is the defect `address_unknown` (fail closed), never a pass. An init loop's pool constants must equal `lo`, `hi` (and `load` for a copy) of the extent its `bound` row names; one defect per loop and cause. One defect per cause, at the address of the instruction or of the missing step. AN9 is static and does not depend on the differential of LI5: a `prefix_only` example (29.5.1) still gets AN8 to AN11 The cause is one of `reset_entry`, `reset_order`, `early_load`, `idle_missing`, `idle_exits`, `init_unbounded` (decision N14-L630). The name `reset_loop_exit:<isa>` (that no init loop of the reset path exits other than through its bound) is unchecked until its check lands. |
| AN10 | segments (decisions N14-L522, N14-L523). A segment is its `p_paddr` and `p_filesz`; `p_vaddr == p_paddr` and `p_memsz == p_filesz` in every segment of this image form (Image form below). Every `PT_LOAD` segment of the image lies inside one region of `regions[]`, and that region's kind is `code`, never `ram`; no two segments overlap; the load image of each `data` extent lies in the region the `runtime` block names in `copy(.data, from:)`; a segment has the execute flag only inside a region of kind `code`. This is an independent re-read of what the linker already refuses (`Q88002 placement_region_overlap`, `Q88003 region_capacity_exceeded`), as stage 9 re-reads every other linker fact. One defect per segment and cause, naming the segment's first address Overlap is tested on the byte range `[p_paddr, p_paddr + max(p_filesz, p_memsz))` of each segment; the mutation case that makes the check fire changes `p_paddr` (decision N14-L630). The cause is one of `segment_region`, `segment_kind`, `segment_overlap`, `segment_data_load`, `segment_exec`. |
| AN11 | RAM extents (decisions N14-L522, N14-L523, N14-L576). The `data`, `bss`, `noinit` and `stack` extents of `extents[]` (LK8) are pairwise disjoint, each lies inside one RAM region, and each `lo` and `hi` is a multiple of `extent_align`; `__lk.stack.lo` and `.hi` are also multiples of 8 on Thumb (`stack_align`, architecture fact). Empty extents are exempt from disjointness and region membership. An extent lies in a region when `lo >= region.lo` and `hi <= region.hi`. An overlap is one defect naming the extent of the lower `lo`. AN11 makes no comparison of the stack figure: the stack figure against the stack extent is `Q98001 stack_bound_exceeded` (24.3), which is the only check of it. One defect per extent and cause The cause is one of `extent_overlap`, `extent_region`, `extent_align`, `stack_align` (decision N14-L630). |

AN8 to AN11 add no code and no user diagnostic: a defect of them is a defect of the tool chain, reported by the line of decision N14-L522 (`image self-check failed: <rule> <what>`, exit class 3). The linker writes the outputs of LK6 to the build directory only after stage 9 passes (or under a staging name renamed after it); on any stage-9 defect the build removes the outputs of this target that it wrote earlier, so no file named as an output of the build exists after a failure, and a test asserts that the directory holds no `.elf`, `.hex` or `.bin` after a failing mutation case. A check of AN8 to AN11 lands only when it passes every member of `examples/` and every `e2e` case and a mutation test of the corpus makes it fire (the mutation is an image byte or a region table row, never a hand-made file). A pass prints `image self-check: <n> checks`, followed by `trusted: <rows>` (the trusted rows of AN5 it read) and, when `Built.unchecked` is non-empty, `unchecked: <names>`. It claims "the vector table, segments and extents of this image are well formed in the respects AN8 to AN11 check; slot-to-handler binding is checked against `startup` of the annotation only (trusted, AN5)" and nothing more: no grade word, no `guarantees:` change. Landing rule (decision N14-L630): a check lands with, for each of its causes, a mutation case that fires it and a benign variant that does not. The pass line is `image self-check: <n> checks, trusted: <rows>, unchecked: <names>`; `n = 0` is a tool defect (`image self-check failed: no_checks_ran`, exit class 3), never a pass. The region table is cross-read on a second path where the architecture has one: `region_table_cross:<isa>` is the name of that check, and where the region table has a single source the line prints `region_table: single_source` and the name stays in `unchecked`.

What one run reports (decisions N14-Q238, N14-L523). `verify_image` returns every defect it finds, in the order AN2 by address, AN3 by address, AN4 by function address, AN6 by function address then cause, then AN8, AN9, AN10 and AN11 in that order, each by address. AN9 is evaluated only when no AN2 run intersects the reset function's rows and the reset function has no AN3 or AN6 defect (without a control-flow graph it has no path to read); AN8, AN10 and AN11 read the image and the trusted rows of the annotation (`regions[]`, `extents[]`, `startup`) only. A run that ends at AN7 evaluates none of them. AN4 and AN6 are evaluated only for a function none of whose rows has an AN2 or AN3 defect: a function whose decode failed has no control-flow graph to measure, and its decode defect is the report. So a mutation of a checked fact alone (a `frame_bytes`, a `bound`) gives exactly one defect, and a mutation of image bytes or row boundaries gives its AN2 or AN3 defect, possibly with others.

No `ranges[]` in v0 (decision N14-Q232). A `range` row is a premise the backend may use (29.5.1); no check of AN2 to AN6 reads one, `Obj@1` carries none, and a value has no stated location in the image, so the annotation holds no range table. A stage-9 analysis that needs value ranges (the v0.5 worst-path analysis) adds the field with a value-location form, by a decision row.

Limits of the cross-check, stated once: encoder and decoder share the `mc` table (MC3 is the outside check on encodings, not on cycle rows); the bound values and target sets are the backend's copy of stage 6's rows (OB7 keeps that copy trivial). So a stage-9 bound is `proved` under A3a with the annotation as named trusted input, never `proved` free of the backend.

## 29.5.4 Instruction tables (`mc`)

One table per instruction set (Thumb for ARMv6-M and ARMv7E-M with FPv4-SP; AVR) drives the encoder, the stage-9 decoder and the cycle rows of 21.3. A cycle row has a `source` or the bound that reads it is not `proved` (21.3, decision N14-Q215). A table also states its relocation kinds, the absolute kind among them, its pad bytes and its veneer row (decision N14-Q237; the Thumb values are in 29.5.7).

| Rule | Requirement |
| --- | --- |
| MC1 | for every table row and every operand value in its ranges, `decode(encode(i)) == i`. The test is exhaustive over a row whose operand space (the product of its operand ranges) is at most 2^24; a larger row is tested at every combination of each operand's least, greatest, zero, one and sign-boundary values, plus 2^20 operand tuples drawn from the stream `regolith_rng::stream(1, 0, "mc1.<table>.<row>")`. Besides, each row has at least one sourced vector (29.5.7): words, row, operands and the section of the architecture manual they were read from; the vectors are the encodings' check against the manual until MC3 runs |
| MC2 | every 16-bit word either decodes to exactly one row (with its second word where the row has one) or is `undefined`; the test is exhaustive over all 65536 first words. For a two-word row the second word is covered by MC1 over the row's operand ranges and, offline in the test-only workspace, exhaustively per first-word class against the MC3 tool; a second word outside every row's ranges is `undefined` |
| MC3 | encoder and decoder are compared against an independent disassembler in a test-only workspace (lithos 11.13); that tool is never an engine a user's build needs |
| MC4 | a profile `lower <arch> asm` bundle (18) is an instruction list in the table's own mnemonics; no other assembler's syntax is read |

## 29.5.5 Startup, helpers, debug information

- Startup and the vector table are generated as `LIR@1`: the vector table is the one `data` item marked `vectors`, whose initialiser is the initial stack pointer word and one `addr @<handler>` word per vector (29.5.1 Data); the initial stack pointer word is `addr @__lk.stack.hi`; the stack pointer and the mask go through the intrinsics (24.2). The entry function and the idle loop are `noreturn`; the idle loop's header carries `bound .. unbounded`. The `init:` steps of the `runtime` block (`zero(.bss)`, `copy(.data, from: ..)`) are loops written in the startup unit itself, one per region that holds such an extent, between the linker-defined symbols of LK8, each with a `bound .. extent` row: startup calls no helper, so the T1 image needs no block copy or fill helper (decision N14-Q231). The startup generator's input is a value (`StartupSpec`, IC-OBJ): the vector list, the init steps by region, the entry and the idle choice. How the value is read (decision N14-Q239): the unit is named `startup`, its context is `boot`, it declares the one space `space <space> bits <n> stack` and every span is `generated(startup)`. `vectors` is the table after the stack pointer word, in slot order; its first slot is the architecture's reset slot (Thumb: word 1 of the table) and names the one function the generator defines, the reset function; every other `Some` slot names a handler another unit defines; a `None` slot is one zero word (`00000000` on a 32-bit space). The reset function runs the `init` steps in the order given (each a word loop over its extent, step `extent_align`), calls `entry` once (a function `() -> void` of another unit, `noreturn` or not), then enters the idle loop: `wait` and a jump for `Wait`, the jump alone for `Spin`. On Thumb the hardware loads the stack pointer from word 0, so the reset function holds no `sp_set`. The early phase (decision N14-Q241): `StartupSpec.early`, when it is `Some`, names a function `() -> void` of another unit that the reset function calls once before the first `init` step: the entry phase of 24.2 (reset cause, watchdog re-arm, identity), which runs before crt0. In a `reset` run it reads no `data`, `bss` or `noinit` byte it did not write itself (LI6 `ram_init`), so a case of the startup corpus shows that the phase needs no initialised RAM. `entry` then holds the clock phase and the generated startup of 24.2 and returns; the vectors stay masked as 24.2 says until it does. With `early: None` the reset function is the one of decision N14-Q239, byte for byte.
- Generated units of a build from source (decisions N14-Q248 to N14-Q250, N14-Q252). Stage 6 writes, in this unit order: `startup` (what `startup_unit` writes and nothing else: the vector table, the reset function, the crt0 loops, the idle loop); `rt.boot`; `rt.shared` when the program has a `shared` item; one unit per generated context, most urgent level first (`rt.expiry`, `rt.tick`, `rt.dispatch.<k>` with `k` the index of the pool member, from 0); one unit `ctx.<name>` per program context in the source order of its `run` line or arrow, `<name>` the arrow's `as` name, else the task or handler name, with `.2`, `.3` for a second and third instance of one body; `rt.panic`. A unit's context id is its name, except that `startup` and `rt.boot` have the context `boot` (decision N14-Q239). No program name holds a `.`, so no program item collides with a generated one.

  | Unit | Functions | Holds |
  | --- | --- | --- |
  | `rt.boot` | `@rt.boot.early`, `@rt.boot.entry`, each `() -> void` | S1; the rest of S2, S3 and S4 (below). `StartupSpec.early` and `.entry` name them |
  | `rt.shared` | none | one item `@rt.shared.<name>` per `shared` item, in source order, in the space of `runtime { frames: }`, size and alignment as 21.1 (a power of two at most `atomic_width`), `bss` when the initial image is all zero, else `data` of its little-endian mantissas (decision N14-L451) |
  | `rt.expiry` | `@rt.expiry.isr` | the monitor's vector: calls `@rt.panic.enter` (a task whose fault the system survives is not in the first slices) |
  | `rt.tick` | `@rt.tick.isr` | `clear_update`; the count; the kick step (21.4); each release whose period ends: its count and the `pend` sequence of its level's vector |
  | `rt.dispatch.<k>` | `@rt.dispatch.<k>.isr` | for each context of the level, in unit order, while its served count differs from its released count: `arm`, call its entry, `disarm`, the alive stamp, the served count |
  | `ctx.<name>` | `@ctx.<name>.entry` (`() -> void`, generated), `@ctx.<name>.body` (the program-written function) | the entry calls the body; a `static` is the item `@ctx.<name>.state.<field>` |
  | `rt.panic` | `@rt.panic.enter` (`noreturn`) | every pin with a `safe` level driven to it (S7), then the `panic:` policy |

  Runtime data: an item is named `@<unit>.<field>` and lies in the unit of its one writer. A `shared` item is the exception: it has no single owning context yet (its accesses are not lowered, decision N14-L451), so it lies in `rt.shared`. Every runtime word has one writer and is read and written by one access of `atomic_width` or less: the tick writes `@rt.tick.released.<name>`, the dispatch level writes `@rt.dispatch.<k>.served.<name>` and `@rt.dispatch.<k>.alive.<name>`, so a from-source build of the first slices holds no masked region. A bound vector's slot of `StartupSpec.vectors` names the `isr` function of its unit; a slot nothing binds is `None`.
- Order of the generated startup (decision N14-Q250). 24.2 fixes the phases; inside a phase the steps run in the order written here, and inside a step the items run in the order stated, which is a source order, a carry order or a table order and never the spelling of a name (CANON K80 clause 9). `@rt.boot.early` (S1): the `reset_cause.read` load; the `clear` write; the re-arm of a watchdog that can be running at S1 (none under `start: software`); the identity read under `startup.identity: check`. `@rt.boot.entry`: (1) S2, after the crt0 loops of `startup`: the `vector_base` write where `runtime { vectors: }` is entered; the caches of `runtime { cache: }` in the order of that list, each by the sequence its fact names; (2) S3: the `apply` list of the solved clock, in list order; in S2 and S3 each sequence is preceded, at the first startup sequence of its peripheral (S2 counted), by that peripheral's `gate` (decisions N14-Q253, N14-Q257), and each `settle` a counted loop after its sequence's last step (16.1b); (3) S4, in this order: the `gate` of every claimed peripheral whose row has one and that S2 or S3 did not set, in ledger order (the `runtime` entries in the key order of the 20.4 listing, then the program's claims in source order, then the watchdog); the pins of each board `unused` line whose mode differs from `gpio_reset_mode`, in carry order, ascending bit; each named pin in the source order of its first naming, the `safe` or `initial` level first and the mode second; the level field of every bound vector in ascending `word`; the tick's `start_periodic`; the watchdog's `start`; the `enable` field of every bound vector in ascending `word`. A sequence's steps run in the order its fact writes them. An `await c within d` of a startup sequence is a load of `c` in a loop with the `bound` row `ceil(d * f)`, `f` the upper end of the core clock in force at that step (each turn takes at least one cycle, so the loop gives up no earlier than `d`), and a trap at a generated panic site when the bound is reached. With this order the trace of a from-source case is derivable from its facts; it is still accepted by review (29.5.7), and the review checks it against this paragraph.
- Intrinsic shapes (decision N14-Q248, amended by N14-L468). `mask_raise` and `mask_restore` have a Thumb shape under `masking: threshold` (decision N14-L468): the raise is `mrs r0, BASEPRI` (SYSm 17), the level into `r1`, `msr BASEPRI_MAX, r1` (SYSm 18), and the previous value stored; the restore loads the previous value and writes `msr BASEPRI, r0`. The two rows `mrs (rd, sysm)` and `msr (sysm, rn)` are two-word rows whose vectors are assembled by the reference assembler; the manual section is not cited, not verified against the TRM text, and no `isb` is emitted after the write. `barrier` and `sp_set` have no Thumb instruction shape in this edition: the rows a barrier needs (`dsb`, `isb`) are not in the `mc` table, and `cpsid_i` and `cpsie_i` are the `masking: global` shape, which this architecture does not state. Until a decision row gives the shapes and their table rows, stage 6 emits none of the four on a Thumb target: a construct that needs one (a `lock`, `atomic` or `hold` body, a `shared` object wider than `atomic_width` or with two writers, a register with `effect after(dsb | isb)`, a sequence with `needs_interrupts_masked`) is `MidDefect::Unsupported` naming the construct (IC-QZ), a tool defect and never a user diagnostic; `native_thumb` keeps refusing a unit that holds one (`BackendDefect::Unsupported`).
- What the first from-source slice leaves out (decision N14-Q252). A check or generated step that this specification places at a stage the build runs, and that the build does not run, is a name in `Built.unchecked` (IC-QZ); an image built with a non-empty list is not a release input, and the package that implements a check deletes its name. The list of slice 2, in this order: `lock_pins` (27.6: no `lithos.lock` is read), `errata` (16.1a P5), `electrical` (16.3), `clock_solve` and `clock_tolerance` (16.1, 13.1: the `clock_solved` entry is taken as stated), `effect_latency` (17.1 N1), `rta` (21.3), `alive_bounds` (21.4: the bound of a watched task is taken as `max(d, T + D)`), `kick_window` (21.4: the reload is the least whose lowest `T_hw` is at least `2 * d`, least prescaler first, with lowest `T_hw = reload * by[prescaler] / f_hi`, `by` the block's `divide` entry (16.1b, decision N14-Q254) and `f_hi` the upper end of the watchdog's kernel clock band, and no window or tolerance proof is made), `monitor_cover` (20.4: a budget is armed as its bare count, rounded up, with no cover, `c_bt` or `q`), `monitor_nesting` (20.4: no handler entry saves and restores the count, and the arm and disarm are not one masked step), `stack_guard` (24.3), `stack_bound` (24.3, stage 9), `image_vectors` (AN8), `image_reset_path` (AN9), `image_segments` (AN10) and `image_extents` (AN11) (each: 29.5.3, decision N14-L576: the check is specified and not built; the name leaves the list with the check), `fpu_setup` (20.4: the coprocessor access is left at its reset value, and no unit holds a float, 29.5.1 LI7), `unbound_vector_trap` and `blackbox` (20.0 floor items, 23.3: `reset_after(blackbox)` resets without writing the record), `startup_time` (24.2, 20.0 I3; 21.4: the `startup d` window of the `watchdog` line is not read, so S1 kicks a watchdog that can run at S1 and neither re-arms it to `d` nor bounds `t_boot` by it), `budget_estimate` and `build_report` (27.4, 27.4a: only the `runtime:` line and the taken list are produced), `ledger_escape` (20.0, `Q84420 runtime_ledger_escape`), `runtime_entry_unused` (20.4: `tick:`, `dispatch:`, `budget_timer:` and `frames:` written in a program with no `run` line are not reported as `Q34402 runtime_entry_unused`; nothing is generated for them), `waiver_expiry` (27.4: an `expires:` is not read as a date and `R25904 waiver_expired` is not run; decision N14-Q262). The open decisions of a first program are not on the list: `Q07216 startup_identity_undecided`, `R26344 too_many_waivers`, `Q37202 watchdog_missing`, `Q37203 reset_cause_unread`, `Q37210 task_not_watched` and the policy rows of 27.5 are raised (N14-Q262). A run-line period or a kick period that is not a whole number of tick periods is refused as `MidDefect::Unsupported` until `time.tick_tolerance` is read (13.1). The stage-9 names are qualified (decision N14-L634): `image_vectors:thumb`, `image_vectors:avr`, `reset_loop_exit:<isa>`, `region_table_cross:<isa>`, `image_vector_targets:thumb` and `board_pin_roles`; a family with no such check prints all four qualified names of AN8 to AN11 in `unchecked`.
- Names a board carry adds to the list (decision N14-Q286). A `SenseChain@1` the program binds carries `unchecked: [h1, ..]`, the rows of cuprite 7.5 `cup` did not run; each is the name `sense_chain.<row>` in `Built.unchecked`. While `Plant@1` is not published, a program that asks for an observable adds `plant`, `require`, `progress` and `unmodelled` (35). What needs an unrun row is not printed as proved: the `duty_max` proof, `proves` of a cuprite row and a `progress` claim are `unproved: missing_fact`, listed. The program still writes its own registers (`board.<bridge>.t_dead_ctl`, `board.t_after_valley`, `board.<chain>.t_sample`) with the solved values, and `max:` is lowered as the clamp the program wrote.
- Helpers (integer division, wide multiply and shift, block copy and fill, soft float) are first-party `std` laws lowered like any other code, so their proofs and frames come from the same machinery; they are `LIR@1` functions with one result. A cycle interval of a helper is authored in the architecture profile in v0 and feeds the estimate only (27.1, 27.4); a derived interval (the stage-9 worst-path analysis of the helper's own code) is v0.5, and until it exists no bound that crosses a helper call is `proved` (21.3).
- ABI entry points. The names a 41.10a object may reference (27.1) whose convention one `LIR@1` result cannot carry (two results in registers, a result in the flags, a register rule of its own; on Arm the `__aeabi_*divmod`, `__aeabi_c*cmp*` and `__aeabi_mem*` families: UNVERIFIED against the Arm run-time ABI) are shims written in `mc` mnemonics (MC4) around the `LIR@1` helper. A shim has no law proof of its own and an authored frame and interval; first-party code never calls one, so they enter only claims that already rest on A10. The shim list is a table of the architecture profile and is not written in this edition.
- Debug information (v0): a DWARF line table from `lines`, and one symbol per `static`, `shared` and task-frame field. Locals are a later-tier item.

## 29.5.6 Host `sim` engine (T7 confirmed, T8 option (a) provisional)

This subsection is the answer the text leaves (no host C compiler is required, no `native(<host>)` backend exists), written so that slice 1 and `test --level sim` have an engine. T7 is confirmed and T8 is answered as option (a) by decision N14-L520, a delegated ruling that Logan may overrule; a different answer replaces this subsection and nothing else in 29.5. A host-OS binary is shelved (owner, 2026-12-17) and nothing here reopens it.

- At `sim` on `host` (28.1) the `sim` variant is lowered to `LIR@1` as every build is, and the reference interpreter (LI1 to LI7) runs it. No object, link or image exists on this path; stages 7 to 9 do not run.
- A host scheduler above the interpreter orders context entries by the context graph and the test's clock, one interpreter run per entry. Fakes and the world model (28.3) are the script of LI1: a scripted load asks the fake, a scripted store tells it, a 41.10a call asks its `fake.foreign` (41.10a Host builds).
- What a `sim` run closes is unchanged (28.1): `logic` and `liveness`, and the non-finite monitor obligations of 9 (LI7 reports an invalid operation in the interpreter); no `num` term (the interpreter's integers and floats are the meaning of `LIR@1`, but the target's lowering is not on this path) and no `time` term. Logical-tick time model (decision N14-L631): the host scheduler counts logical ticks, one per scheduler step of a context entry, and the test's clock advances by the declared period of the entry, never by a measured or modelled cycle count; no wall time and no `mc` cycle figure enters a `sim` result, and no row of the `mc` tables has a verified cycle count (D9). The 28.3 fake time is this clock.
- The host scheduler runs each context entry to completion, in an order it chooses from the context graph and the test's clock; no entry preempts another and no mask or pending state exists (LI9). A `sim` result therefore closes `logic` and `liveness` only for the sequential schedules it ran, prints them (`schedule: sequential, <k> entry orders`), and never closes a term about preemption, masking, `shared` access, a lock or priority; those stay at L0 (rta, lock proofs) or `twin`. An obligation whose reads are not all classified is not closable at `sim` (fail closed; decision N14-L574). Order set (decision N14-L629): the entry orders run are the linear extensions of the context graph's precedence, at most `policy { sim.orders: n }` of them (default bound 24, in lexicographic order of entry names); when more exist the verdict is `incomplete(orders_capped(n))`. An obligation is `classified` when every one of its reads is a read of a context-local state, a constant or a scripted fake value; any other read makes it unclassified and unclosable at `sim`.
- Verdict reasons of a `sim` run (decision N14-L629), none of them a code: an end kind maps to a verdict as `script_end` to `incomplete(script_end)`; the step limit to `incomplete(step_limit)`; a violated fact row to `fail(fact_violated(<row>))`; `trap #<n>` to `fail(trap(<n>))`; an end kind with no mapping to `fail(tool_defect(end_kind_unmapped))` (exit class 3); the order cap to `incomplete(orders_capped(n))`; a peer refusal to `incomplete(peer_error(<reason>))`. Every verdict but the tool defect is exit class 1 (lithos 11.8).
- Speed is not promised (decision N14-L631). Two figures are measured from the first build with the other figures of 29.3 and printed by `lithos test`: LIR operations per second per host, a diagnostic only, and simulated seconds per wall second on a named closed-loop example, which is the flip trigger of the T8 bullet. No number is stated here.
- A host `cc` as an optional accelerator (the `cc` backend compiled for the host) is not specified in this edition; it is the second half of T7 and no code or text of it exists.
- Which process runs the interpreter (owner question T8; decision N14-L520, option (a), provisional). `lithos-sim` links no compiler (lithos 10.3, 14.2.3 R-e), and the interpreter is a quartzite crate (`quartzite-lir`, lithos 14.1.2), so the engine is not a library of `lithos-sim`: `qz` hosts the interpreter and the host scheduler as a backend process, and `lithos-sim` drives it over the cosim wire (IC-COSIM) with the fakes of off-chip parts and the plant on its side. The peripheral models of the part facets live on the `qz` side, in the crate `quartzite-world` (decision N14-L527). The answer flips to a kernel-crate home (option (b)) only by a new decision row, after the simulated-seconds-per-wall-second figure of the speed bullet is measured on the named closed-loop example and is the reason that example cannot run (decision N14-L631). Nothing of it is built before the first `sim` test shape; the `sim` output of 14.5.6 is not in the first slice of the first-slice test plan.
- Observation inside a `sim` test (decision N14-L526): a transmit model records the bytes a program stores to a data register as events of a `probe` capture; they appear only as `mmio1 store <addr> <width> <value>` lines of a trace and as `probe` samples. A console is a rendering of the byte sequence as text in time order without the access lines; no output of a verb is one, and a test of a `sim` USART case asserts that the standard output holds no run of the transmitted ASCII. A test that asserts on bytes a model stored states `claim_scope: stored_bytes`: the claim is about the bytes the program stored, not about a line level, a baud or a wire (decision N14-L632).
- Board monitors (decisions N14-L530, N14-L634). A board monitor is a check the `sim` run applies to a tracked example or corpus case: facts of a part or board that must hold in every step. A monitor firing is a verdict reason, not a code: `fail(fact_violated(<row>))`. The catalogue is the list of monitors the world crate runs; the run prints `board monitors: <n> run, <m> not run`, the names not run listed beside it. A monitor firing on a tracked example or corpus case is a defect of the toolchain's own output, exit class 3 (lithos 10.1). A monitor firing on a user board is a user diagnostic; it states the consistency of the facts with each other, not evidence of the hardware (A1a).

## 29.5.7 Text, record and corpus forms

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
         | ( "add" | "sub" | "mul" ) "." ( "wrap" | "sat_s" | "sat_u" ) " " value ", " value
         | ( "add" | "sub" | "mul" ) "." ( "trap_s" | "trap_u" ) " " value ", " value site
         | ( "udiv" | "urem" | "sdiv" | "srem" ) ".trap " value ", " value site
         | ( "and" | "or" | "xor" | "shl" | "lshr" | "ashr" ) " " value ", " value
         | "icmp." ( "eq" | "ne" | "ult" | "ule" | "slt" | "sle" ) " " value ", " value
         | "fcmp." ( "oeq" | "one" | "olt" | "ole" | "uno" ) " " value ", " value
         | ( "fadd" | "fsub" | "fmul" | "fdiv" ) " " value ", " value
         | ( "not" | "fneg" | "fabs" | "fsqrt" | "zext" | "sext" | "trunc" | "fcvt" | "bitcast"
           | "itof.s" | "itof.u" | "ftoi.sat_s" | "ftoi.sat_u" ) " " value
         | ( "ftoi.trap_s" | "ftoi.trap_u" ) " " value site
         | "select " value ", " value ", " value
         | "load " name " " class " " value
         | "store " name " " class " " value ", " value
         | "call @" name "(" [ value { ", " value } ] ")"
         | "call_set [@" name { ", @" name } "] " value "(" [ value { ", " value } ] ") miss #" int
         | "mask_raise " int | "mask_restore " value | "wait" | "sp_set " value | "barrier"
site    := " site #" int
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
3. `bound` rows are ordered by the function's position in the unit, then block number; `range` rows by function, then value number; `window` rows by function, then window number; `span` rows by function, then block, then line; each order is strict, so a row written twice is not canonical. That every instruction and terminator has its `span` row is LV7, not LV10: a text with a row missing is canonical when the rows it has are in order;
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

**Trace text (LI2).** One event per line, then one `end` line, each closed by a line feed. An address is `0x` and `bits / 4` digits of its space (the event carries that width, lithos 14.4 IC-LIR, decision N14-L410; the emulator's space is the 32 bits of an ELF32 image); a value is `0x` and `width / 4` digits (an `i1` prints as `0x0` or `0x1`).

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
end idle
run @<fn>
```

`<row>` is `range @<fn> v<n>`, `bound @<fn> b<k>`, `slot_init`, `ram_init` or `access_outside_item`. The mask state is not printed (LV15: it has no meaning a trace could compare). `invalid_op` lines appear only where the case arms them (LI7). `end idle` is the end of LI8. `run @<fn>` is not an event of a run: in the trace file of a case with `[[then]]` rows (below) it heads each entry run after the first run, so the file is the runs in order, each closed by its own `end` line.

**Record encoding.** `Obj@1` and the annotation are written as canonical JSON (`regolith_hash::canonical_json`, lithos 4.10: objects, arrays and strings only). The keys are the field names of the tables in 29.5.2 and 29.5.3, with `"v": "1"` and `"record": "Obj"` or `"record": "Annotation"`. An integer is its decimal string; a byte string is lower-case hex; a boolean is `"true"` or `"false"`; an absent field (`block` on a `pool` row, `bound` on a block that heads no loop, `context` on a foreign import) is an absent key, never an empty string; `bound` is the decimal string, `"unbounded"` or `"extent(<region>.<kind>, <step>)"`; `provenance` is `"first_party"` or `"foreign(<block>, <sha256 hex>)"`. Array order is part of the record (OB6): `sections` by kind in the order of LK4 then declaration order; `symbols` in the order of their sections, then offset (decision N14-Q240: one symbol per first-party section, so this is the `sections` order); `relocs` by section then offset; `frames` in function order; `block_map`, `calls`, `contracts` and `lines` by function then offset; `windows` by function then id. In the annotation every array is in ascending `addr` (`functions` by `addr`, `windows` by `addr_lo`). File names: `<unit>.obj.json`, `<image>.ann.json`. The double-run gate compares these bytes.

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

A build from source fixes the stack where `runtime { stack: <region>[lo..hi] }` puts it (decision N14-Q260): its region table offers the stack's region whole and carries `RegionTable.stack_top`, the address of `hi`, which `regions.toml` does not spell (a link case's stack is at its region's top). The stack is then `[stack_top - size, stack_top)`; the `data`, `bss` and `noinit` extents of that region go below the stack, or, when they do not fit there, all of them above it; when they fit on neither side, or the stack leaves its region, the link is `Q88003 region_capacity_exceeded`.

**Corpus home and case forms (decision N14-L407).** `conformance/quartzite/_toolchain/`. The directory name starts with `_`, so the conformance runner of lithos 11.11 does not read it as a case: these are inputs of crate tests (lithos 14.4.2 item 4 counts a corpus file as a case).

| Directory | Files | A test asserts |
| --- | --- | --- |
| `lir/accept/<name>.lir` | one canonical unit that needs no other unit | `print_unit(parse_unit(t)) == t`; `verify_all` of the one unit is clean |
| `lir/build/<name>/` | `units/*.lir`, `build.toml` (`unit_order = [..]`, `foreign = [{ sym, params, result }]`; a `ForeignSym` made from a row has `space_bits` 32, 29.5.1) | every unit round-trips; `verify_all` over the build is clean |
| `lir/refuse/<LVn>_<slug>/` | `units/*.lir`, `build.toml`, `expect.toml` (`rule = "LV12"`, `unit = "<name>"`) | the refusals name exactly that one rule, in that unit. A case that breaks two rules is malformed. For LV10 the one unit is a non-canonical text and `parse_unit` is the function under test. At least one case per rule LV1 to LV15, and one per whole-build clause of LV4, LV11 and LV13; a whole-build case is named `<LVn>_build_<slug>`, has two or more units, and each of its units alone passes `verify_unit` |
| `interp/<name>/` | `units/*.lir`, `build.toml`, `case.toml`, `trace.txt` | the printed trace of `interpret` equals `trace.txt` byte for byte |
| `e2e/<name>/` | an `interp` case plus `regions.toml`; or, built from source (decision N14-Q243), `source.toml`, `case.toml`, `trace.txt` and no `units/`, `build.toml` or `regions.toml` (below) | the interpreter gives `trace.txt`; `build_units` (verify, backend, link, stage 9) succeeds; the emulator on the image gives `trace.txt` (LI5); the RAM addresses of the link's address map equal `[map]`; two runs give equal `Obj@1`, annotation and image bytes |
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

Two optional parts of `case.toml` (decisions N14-Q242, N14-Q243). `waits = <n>` after `step_limit` is the `waits` of LI8 for the first run. `[[then]]` rows after `[map]` and `[[foreign]]` are the entry runs of LI9, in order, on the memory the runs before them left:

```toml
waits = 1                            # LI8: the first run ends `end idle` at its first `wait`

[[then]]                             # LI9: one entry run, or `times` of them in a row
entry = "tick"                       # a function `() -> void` of the build; or, in its place,
# vector = 70                        # the function the `addr` word at that word index of the `vectors` item names
times = 500                          # default 1
script = []                          # the scripted loads of each of the `times` runs
waits = 0                            # default 0: the run states no `waits`
```

A row has `entry` or `vector`, never both. `vector` counts the words of the `vectors` item from 0 (word 0 is the stack pointer word and word 1 the reset slot on Thumb), so a from-source case names a handler by its slot, which the part's fact file states, and never by a name stage 6 chose; a zero word there is a malformed case. Each `[[then]]` run has `args = []`, the `step_limit` of the case and no `[[foreign]]` rows of its own. The trace file holds the first run's lines and `end` line, then for each entry run, in order and once per repetition, the line `run @<entry>`, its lines and its `end` line. `interp` and `e2e` cases may hold both parts; an `interp` case with `[[then]]` rows is how a sequence of context entries is checked before a backend exists.

From-source `e2e` case (decision N14-Q243). `source.toml` names what `qz::build_program` is given (the seam from source, lithos 14.4 IC-QZ, decision N14-L412); every path is relative to the repository root and the files are read by the dev-only `quartzite-corpus`, never by `qz`:

```toml
program = "blinky"                   # the member name (decision Q380)
sources = ["examples/blinky/blinky/blinky.qz"]
carries = ["conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart"]
facts = ["conformance/quartzite/_fixtures/g4/cortex_m4.qzp", "conformance/quartzite/_fixtures/g4/stm32g474.qzf", "conformance/quartzite/_fixtures/g4/tim_basic.qzp"]   # and one file per block the facet names (16.1b)
```

Such a case has no `units/`, `build.toml` or `regions.toml`: the units, the unit order, the foreign list and the region table are outputs of stages 0 to 6 and are compared only between two runs of the build (equal `LIR@1` text, `Obj@1`, annotation and image bytes). Its `case.toml` has `entry = "reset"`, `ram = "reset"` and a `[map]` that holds only the rows a test compares: `stack`, and under `symbols` and `extents` the RAM rows the case author can state from the source (none is required); the interpreter runs on the link's own address map, so no code address is written by hand. A test asserts: the build succeeds and passes stage 9; the interpreter on the build's units gives `trace.txt`; the emulator on the image gives `trace.txt` (LI5); the rows of `[map]` equal the link's; two builds are byte equal. `trace.txt` of a from-source case is accepted by review after the property tests of the case pass (which stores it names, in which order, at which addresses; slice 2 plan, section 7), since the order of the generated startup's accesses is stage 6's choice wherever 24.2 does not fix it.

In an `e2e` case the code addresses of `[map]` are used by the interpreter run only and are not compared with the link (a backend chooses its code sizes); a trace of an `e2e` case therefore holds no code address. An `e2e` run on the emulator starts as the architecture resets (Thumb: the stack pointer and the program counter from the first two words of the `vectors` section), which must reach the same function as `entry`.

Stage-9 refusals (AN2, AN3, AN4, AN6, AN7 to AN11) have no files of their own: a test builds an `e2e` case in process, changes one thing it names (an image byte, a `blocks` row, a `frame_bytes`, a `bound`, a row of the region table), and asserts the defect `verify_image` returns: the only defect where the change touches a checked fact alone, a defect that is present where it touches image bytes or row boundaries (29.5.3, What one run reports). After an image byte changes the test sets `image` to the new sha256, or the run ends at AN7.

**Image form (decision N14-Q238).** What stage 9, the emulator and a test may rely on in the ELF image; everything else in the file is the linker's choice. The image is ELF32, little-endian, an executable file for the architecture of the region table. Every placed byte with file contents (`vectors`, `code`, veneers, `rodata`, the load image of each `data` extent) lies in exactly one loadable segment (`PT_LOAD`), at its address; a `bss` or `noinit` extent has no file bytes. One segment holds one maximal run of contiguous placed bytes with the same flags, so the gap an alignment leaves between two sections is in no segment and is no byte of the image. A segment has the execute flag exactly when it holds `code` sections or veneers: those bytes are the executable bytes of AN2; `vectors`, `rodata` and load images are read-only segments without it. The segment of the `vectors` section is the first program header where the build has one (the emulator of LI5 reads the stack pointer and the program counter from its first two words); the other segments follow in ascending address. In every segment `p_vaddr == p_paddr` and `p_memsz == p_filesz` (the load image of a `data` extent is its own segment at its load address, in a region of kind `code`). Section headers are optional and say nothing the segments do not.

**Thumb rows of the first slice.** The row names below are the table's own mnemonics (MC4) for the integer subset the skeleton, Blinky and the slice program need first; the table grows by rows, never by renaming one. Operand fields in parentheses. Encodings are not printed here: each row's vector cites the manual.

`mov_r (rd, rm)`, `movs_i8 (rd, imm8)`, `adds_i8 (rdn, imm8)`, `subs_i8 (rdn, imm8)`, `adds_r (rd, rn, rm)`, `subs_r (rd, rn, rm)`, `cmp_i8 (rn, imm8)`, `cmp_r (rn, rm)`, `ands (rdn, rm)`, `orrs (rdn, rm)`, `eors (rdn, rm)`, `mvns (rd, rm)`, `lsls_i5 (rd, rm, imm5)`, `lsrs_i5 (rd, rm, imm5)`, `asrs_i5 (rd, rm, imm5)`, `ldr_pc (rt, imm8)`, `ldr_i5 (rt, rn, imm5)`, `str_i5 (rt, rn, imm5)`, `ldrb_i5 (rt, rn, imm5)`, `strb_i5 (rt, rn, imm5)`, `ldr_sp (rt, imm8)`, `str_sp (rt, imm8)`, `add_sp_i7 (imm7)`, `sub_sp_i7 (imm7)`, `push (regs, lr)`, `pop (regs, pc)`, `b (imm11)`, `b_cond (cond, imm8)`, `bl (imm24)`, `bx (rm)`, `blx_r (rm)`, `wfi`, `cpsid_i`, `cpsie_i`, `udf (imm8)`, `nop`, `mrs (rd, sysm)`, `msr (sysm, rn)`, `muls (rdn, rm)`, `sdiv (rd, rn, rm)`, `udiv (rd, rn, rm)`, `adcs (rdn, rm)`, `sbcs (rdn, rm)`, `smull (rdlo, rdhi, rn, rm)`, `smlal (rdlo, rdhi, rn, rm)`. `bl`, `sdiv`, `udiv`, `smull` and `smlal` are the two-word rows of the set. No row of this table has a cycle count verified against the Arm manual (`cycles` is none for every row, D9); the four rows added for the two-word accumulate (decision N14-L450) are in that state.

Multiply and divide (decision N14-Q287). `muls`, `sdiv` and `udiv` are emitted only where the architecture file's `instructions` record has the row (16.1b); no `isa` name is tested and no helper is called. A value whose interval needs more than 32 bits is an `i64` (decision N14-Q297). The backend lowers it only in the accumulate form: `sext` and `mul` of 32-bit operands, `add` and `sub` of such products and of sign-extended 32-bit terms, then one rounding shift (`.round` is `(x + 2^(k-1) - (1 if x < 0 else 0)) >> k`), an optional clamp, and `trunc`. It uses the rows `smull` and `smlal` of the `instructions` record (a unit that needs one on a core without it is `Q07009 hardware_absent` naming the row) and the flag-carrying add and subtract pair (`adds_r` with `adcs`, `subs_r` with `sbcs`; no `instructions` row, they are in every Thumb core), in straight-line code with no helper. Another use of an `i64` value is refused by name. The semantics are those of `LIR@1` as the interpreter runs them (LI5): where an instruction differs, at a zero divisor or at the most negative value divided by minus one, the backend emits the test and the trap site, and leaves them out only where a stage-6 `range` row excludes the case. No core trap-enable bit is relied on.

Operand values (decision N14-Q237). An instruction is a row name and one integer per field; the value of a field is the value of its encoding field, unscaled, and its range is every value that field can hold, with the one exception below.

- A register field (`rd rdn rn rm rt`) is the register number (`r0` = 0, `sp` = 13, `lr` = 14, `pc` = 15): 0 to 7 where the encoding has three bits, 0 to 15 in `mov_r`, `bx` and `blx_r`. A value the architecture calls unpredictable (`bx` of `pc`) is in the range; not emitting it is the backend's rule.
- An immediate field (`imm5 imm7 imm8`) is unsigned and unscaled: `ldr_i5 imm5=31` is byte offset 124, `ldr_pc`, `ldr_sp`, `str_sp`, `add_sp_i7` and `sub_sp_i7` count words, `ldrb_i5` and `strb_i5` count bytes, and `lsrs_i5` or `asrs_i5` with `imm5=0` shifts by 32. `udf imm8` is the low byte of the permanently undefined word.
- A branch field (`b imm11`, `b_cond imm8`, `bl imm24`) is the signed offset in halfwords from the branch's own address plus 4: -1024 to 1023, -128 to 127, -8388608 to 8388607. The target is the address plus 4 plus twice the field. For `bl` the field is the manual's `S:I1:I2:imm10:imm11`, not the raw `J1`, `J2` bits.
- `b_cond cond` is the condition number, 0 (`eq`) to 13 (`le`); 14 and 15 are not this row.
- `push regs` and `pop regs` are the 8-bit register list (bit n is `r<n>`), 0 to 255; `lr` and `pc` are the one extra bit, 0 or 1.

So `decode` is a function of the bits alone: a word decodes to the row whose pattern it matches with the fields read as above, and to `undefined` otherwise (MC2).

Relocation kinds, pad and veneer of the Thumb table (decision N14-Q237). `abs32`, the absolute kind: a 32-bit little-endian word that receives the symbol's address value plus the addend (for a function the `fn_addr` value, bit 0 set). `bl`: the `imm24` field of a `bl` row at offset `P` receives `(S + A - (P + 4)) / 2`, `S` the byte address of the target function; an odd or out-of-range result is a veneer case (LK5), not a wrong encoding. The pad is the `nop` word, bytes `00 bf`. The veneer row is not written in slice 1 (stage S3, LK5).

---
