# 29.5 Toolchain contracts: `LIR@1`, `Obj@1`, the image annotation
Status: current

Up: [05 Build policy and semantics](../README.md). Decision N14-Q221 (owner direction 2026-12-13: "our own tool chain from start to finish, including linking"), amended by N14-Q223 to N14-Q229 (ticket VTBBTGT, r4 audit; row numbers proposed). Design note: `docs/notes/toolchain_design.md`. Open owner questions: `docs/notes/open_questions.md` T1 to T7. No rule below takes a side on T1 to T6; T7 (the host `sim` engine) is answered provisionally in 29.5.6 and marked so there.

Status of this section. The rules are normative and the rule ids (`LV`, `LI`, `OB`, `LK`, `AN`, `MC`) are stable: an id is never reused or renumbered, a new rule takes the next number, and a change to a rule is a decision row. The spellings of the text form and of the record fields are proposed (tickets PK3D574, VTBBTGT) so that corpus cases can be written before backend code; the owning task freezes them in IC-LIR and IC-OBJ (lithos 14.4). Nothing here was run or measured. A row marked UNVERIFIED rests on memory of an external document.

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
data @<sym> <space> <place class> [vectors] align <n> = <init> { , <init> }
fn @<sym>(<v>: <ty>, ..) -> <ty> | void [noreturn] {
slot s<k> <n> align <a>                       // zero or more, before b0
b0(<v>: <ty>, ..):
    <v> = <op> <operands>
    <terminator>
}
bound @<fn> b<k> <n> | unbounded              // side tables, after the functions
range @<fn> <v> <lo>..=<hi>
window @<fn> <id> sequence | const_time b<k>[.<i>] ..= b<m>[.<j>]
span @<fn> b<k>.<i> <path>:<line>:<col> | generated(<service>)

<init> := <hex bytes> | zero <n> | addr @<sym> [+ <n>]
```

**Types.** `i1 i8 i16 i32 i64` (class integer), `f32 f64` (class float). An address is an integer of its space's `bits`; `bits` is 16 or 32 in this edition, so a part one of whose spaces needs a wider address (the larger AVR parts) is not admitted (`Q00001 tier_profile_feature_not_in_tier`). No other type: ownership, intervals, units and kinds are gone (29.2).

**Data.** A `data` item is a run of bytes at one address in one space; its initialiser is a sequence of byte strings, zero runs and address words. `addr @<sym> [+ <n>]` in an initialiser is one little-endian word of the space's `bits` holding the symbol's address value plus `n` (a data relocation of `Obj@1`). The address value of a `data` symbol is its first byte's address. The address value of a function is the architecture profile's `fn_addr` rule (Thumb: the byte address with bit 0 set; AVR: the word address); the same value is what the `addr` operation gives, what `call_set` compares, and what a vector slot holds, so the interpreter and the image agree on every observable address. The word `vectors` marks the vector table (the startup unit only; `Obj@1` section kind `vectors`). A dispatch table and a constant that holds another item's address are ordinary `data` items with `addr` words.

**Memory.** All v0 architectures are little-endian and so is `LIR@1`: a `load` or `store` of width w reads or writes w/8 bytes, least significant first. Memory is bytes with no type: a value stored at one type and loaded at another of any width is defined by those bytes. The memory of a run is the `data` items of the build plus the live slots (below); nothing else exists (LI6).

**Slots.** `slot s<k> <n> align <a>` reserves `n` bytes of the function's frame for one activation; `slot_addr s<k>` gives its address in the space marked `stack`. A slot is how an addressable local exists (an out-parameter `&mut T` or a `#[layout(c)]` record lent to a call, 41.10a; an array local too large for values): it costs frame bytes, counted in `frames` and the stack bound (24.3), and no static RAM. A slot byte is not readable before this activation wrote it (premise `slot_init`, below), and a slot address does not outlive the activation (LV12).

**Operations.** Every operation has one defined result or one defined trap for every operand value: there is no undefined behaviour and no poison value. What an operation cannot make total by itself is stated as a premise row (Side tables), which the interpreter checks on every run (LI3) and which stages 2 to 4 proved.

| Group | Operations | Meaning |
| --- | --- | --- |
| constants | `iconst <ty> <n>`, `fconst <ty> <hex>`, `addr @<sym> [+ <n>]`, `slot_addr s<k>` | `fconst` gives the IEEE 754 bit pattern; `addr` gives the address value (Data) in the integer type of the symbol's space |
| integer | `add sub mul` each with one mode suffix `.wrap`, `.sat_s`, `.sat_u`, `.trap_s`, `.trap_u` | modular, saturating, or trap on overflow; the mode is always written |
| division | `udiv urem sdiv srem`, suffix `.trap` | a zero divisor traps; `sdiv` of the least value by -1 traps and `srem` of it is 0; `sdiv` truncates toward zero and `srem` takes the dividend's sign |
| bits | `and or xor not`, `shl lshr ashr` | a shift count at or above the width gives 0 (`shl`, `lshr`) or the sign fill (`ashr`); the count is read unsigned |
| compare | `icmp.eq ne ult ule slt sle`, `fcmp.oeq one olt ole uno` | result `i1`; an ordered compare with a NaN operand is 0 |
| convert | `zext sext trunc`, `fcvt`, `itof.s itof.u`, `ftoi.sat_s ftoi.sat_u ftoi.trap_s ftoi.trap_u`, `bitcast` | `ftoi` rounds toward zero, then saturates or traps when the result is outside the type; NaN to integer is 0 under `sat`, a trap under `trap`. `itof` and `fcvt` round to nearest even (`fcvt` to `f32` overflows to infinity as IEEE 754 does). `bitcast` is between `i32` and `f32` or `i64` and `f64` and keeps every bit |
| float | `fadd fsub fmul fdiv fsqrt fneg fabs` | IEEE 754 binary, round to nearest even, no contraction, no reassociation, no flush to zero. NaN rule below |
| choice | `select <c>, <a>, <b>` | |
| memory | `load <ty> <space> <class> <addr>`, `store <ty> <space> <class> <addr>, <v>` | class `plain`, `volatile` or `mmio1` (below) |
| call | `call @<fn>(<args>)`; `call_set [@<a>, @<b>, ..] <v>(<args>) miss <site>` | direct, or over a closed target set: `<v>` equal to a listed address value calls that function; any other value traps at `<site>` |
| intrinsic | `mask_raise <level>` (returns the previous state), `mask_restore <v>`, `wait`, `sp_set <v>`, `barrier` | the masked region of 21.1, the idle wait, the startup stack pointer, a full memory barrier |
| terminator | `jump b<k>(<args>)`, `br <c>, b<k>(<args>), b<m>(<args>)`, `ret [<v>]`, `trap <site>` | `<site>` is a panic-site id (23.5). There is no multiway terminator |

NaN rule. One quiet NaN per type is canonical: `f32` `7fc00000`, `f64` `7ff8000000000000`. Every `fadd fsub fmul fdiv fsqrt fcvt` whose result is a NaN gives the canonical one, whatever the operands' payloads. `fneg` and `fabs` change the sign bit only and nothing else, on every operand, a NaN included. An `fconst` NaN is canonical or its negation (LV3). So every float bit pattern a run can produce is defined, and a NaN that reaches a `store`, a `bitcast` or the trace has the same bits in the interpreter, in soft float and on hardware. On a hardware-float part this needs the default-NaN mode of the FPU, which startup sets and the architecture profile states as a fact (`fp_default_nan`; on FPv4-SP the `DN` bit of `FPSCR`: UNVERIFIED against the Arm manual); a profile without that fact gets soft float for the affected operations or is refused (`Q00001 tier_profile_feature_not_in_tier`).

Access classes. A `volatile` or `mmio1` access is an observable event: a backend never removes, merges, duplicates or reorders it against another observable event. `mmio1` is in addition exactly one store instruction of the access width at that address (the `single_store` rows of 29.1). A `plain` access may be removed or merged where the result is unchanged.

`call_set` miss. The backend emits the check (a compare per listed address, or a bounds-checked index); its cost is part of the call's cycle row. Stage 4 proves the miss unreachable (24.2 typed closed-world targets), so the trap site is counted like an `unreachable` site (C8, 23.5).

**Side tables** are part of the contract, not comments. `span`, `window` and `context` (in the unit header) describe; `bound`, `range` and the implicit `slot_init` are premises.

| Table | Meaning | Kind |
| --- | --- | --- |
| `bound @<fn> b<k> <n>` | `b<k>` heads a loop; between one entry of that loop from outside it and the exit, its back edges are taken at most `n` times (the header runs at most `n + 1` times, the body at most `n`). The count restarts at each entry, so an inner loop's bound is per entry from its outer loop (C6, 21.3) | premise |
| `bound @<fn> b<k> unbounded` | the loop has no bound; admitted only in a `noreturn` function (LV11): the idle loop and the unbounded reactive loop of a `background` task (21.3) | description |
| `range @<fn> <v> <lo>..=<hi>` | a proved closed range of a value | premise |
| `slot_init` (no row) | no `plain` load reads a slot byte this activation has not written | premise |
| `window` | a sequence window or constant-time region (18, 26) | description |
| `span` | the `.qz` position of an instruction, or `generated(<service>)` for a step a service added (29.2) | description |

Premises. A backend may rely on a premise row (narrow a width, drop a check). A run that breaks one has no meaning below `LIR@1`; the interpreter stops it (LI3). A premise is a fact stages 2 to 4 proved (its `Proof@1` is in the claim ledger) or, for an authored `bound n`, one the generated code enforces by a counter (21.3). That stage 6 wrote the rows it was given, and that the backend carried them unchanged, is not checked on untested inputs: it is part of A3a (39), and the guarantee line's A3 covers it. No premise is taken from the user's source unproved.

**Verifier.** A unit that breaks a rule is refused before any backend runs; the refusal names the rule id. A refusal is a defect of stage 6, never a user diagnostic. LV1 to LV3 and LV5 to LV13 are decided per unit; the clauses of LV4 and LV11 that read other units (callee exists, acyclic graph, callers of a `noreturn` function) are decided once, over all units, before the first backend runs.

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
| LV13 | each `addr @<sym>` (operation or initialiser) names a `data` item or function of the build, or a 41.10a symbol; an initialiser's bytes, zero runs and address words fill a whole number of bytes with each address word at an offset that is a multiple of its width; `vectors` appears on at most one item of the build, in the startup unit |

**Reference interpreter.** The interpreter is the meaning of `LIR@1`; every backend is tested against it. It is also the v0 host `sim` engine (29.5.6).

| Rule | Requirement |
| --- | --- |
| LI1 | a run takes: a function and its arguments; the units of the build; an address map (symbol to address value, and the extent of the `stack` space); the initial bytes of each `data` item; a script of the values that scripted loads return, in order; for each call to a 41.10a symbol, in order, its result and the bytes it writes (address, bytes); a step limit |
| LI2 | the result is the trace: every `volatile` and `mmio1` access in order (space, address, width, value), every intrinsic in order, every call to a 41.10a symbol with its arguments, then one end: the return value, the trap site, `fact_violated(<row>)`, or `step_limit` |
| LI3 | a run that leaves a `range` row, exceeds a `bound` row, reads an unwritten slot byte (`slot_init`) or makes an access LI6 gives no meaning stops with `fact_violated(<row>)`: a failed case against stage 6, not against a backend |
| LI4 | float results are compared by bit pattern, a NaN included (NaN rule). Against the `cc` oracle only, every NaN compares equal to every NaN, since a host C compiler's NaN bits are not ours to state |
| LI5 | a backend conforms on a case when its code, run on an emulator with the same script and the linked image's address map, gives the same trace |
| LI6 | memory model. A `plain` access must lie wholly inside one `data` item or one live slot, else `fact_violated(access_outside_item)`. A `volatile` access wholly inside a `data` item reads or writes that item's bytes and is a trace event. Every other `volatile` access and every `mmio1` access is scripted: a load takes the next script value, a store changes no memory. A scripted foreign write (LI1) must lie inside a `data` item or a slot lent to that call, else the case is malformed |
| LI7 | the interpreter computes floats with the first-party soft-float routines (the helper unit's laws), never the host FPU, so a trace is the same on every host; it reports an invalid operation (a NaN made from non-NaN operands) as an event a test may arm as a trap (28.1 non-finite monitors) |

A run through a preempting context is not modelled by one interpreter run: each context entry is a run, and the scheduler above it (29.5.6) orders them.

The emulator of LI5 is a test-only tool (lithos 11.13). Which emulator, its licence class and how its own fidelity is argued are not chosen in this edition; MC3 is the check that does not share the `mc` table.

#### 29.5.2 `Obj@1`

One record per unit, written by the backend, or made by importing a foreign ELF object (below).

| Field | Content |
| --- | --- |
| `arch` | the architecture profile id (16.1) |
| `provenance` | `first_party`, or `foreign(<41.10a block>, sha256)` |
| `sections[]` | `name`, `kind` (`code rodata data bss noinit vectors`), `place` (the placement class or region of 24.1a), `align`, `bytes` or `size` |
| `symbols[]` | `name`, `section`, `offset`, `size`, `kind` (`fn object`), `binding` (`local global weak`; `weak` only from a foreign import), `root` (true for a vector, a handler, the entry) |
| `relocs[]` | `section`, `offset`, `kind`, `symbol`, `addend`; `kind` is a row of the architecture's `mc` table. An `addr` word of a `data` initialiser is a data relocation of the table's absolute kind |
| `frames[]` | `fn`, `bytes`: the stack frame the backend laid out, slots included (24.3) |
| `block_map[]` | `fn`, `kind` (`block pool pad`), `block` (the `LIR@1` block id; absent for `pool` and `pad`), `offset`, `size`, `end` (`fall branch ret trap`; `block` rows only), and the block's `bound` where it heads a loop |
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
| LK4 | order inside a region: unit order, then declaration order; never the spelling of a name (CANON K80 clause 9) |
| LK5 | an Arm branch or call whose target is out of range gets a first-party veneer, counted in the runtime ledger (27.4a). The linker writes the veneer's `blocks` row (kind `veneer`, `end: branch`, one target); the `calls` row of a call through a veneer keeps its final targets. A veneer adds no frame |
| LK6 | outputs: the ELF image, Intel HEX, raw binary, the `.map`, the annotation record (29.5.3). UF2 is v0.5 |
| LK7 | one host platform, equal inputs: equal bytes (29.3). Between host platforms equal bytes are not claimed: OB6 and this rule name no input that differs by host, and no measurement exists (open_questions T6) |

#### 29.5.3 Image annotation

The annotation record is written by the linker beside the image and read by stage 9 (29.1). It is build-time data and adds no byte to the image.

| Field | Content |
| --- | --- |
| `v` | `1` |
| `image` | sha256 of the ELF image bytes |
| `functions[]` | `symbol`, `addr`, `size`, `frame_bytes`, `context`, `provenance` |
| `blocks[]` | `fn`, `kind` (`block pool pad veneer`), `addr`, `size`, `end`, `bound` where the block heads a loop |
| `calls[]` | `addr`, `targets[]` |
| `ranges[]` | the `range` rows stage 9 reads, by `fn` and value location |
| `windows[]` | `id`, `kind`, `addr_lo`, `addr_hi` |
| `contracts[]` | `addr`, `row` |
| `lines[]` | `addr`, `span` |

| Rule | Requirement |
| --- | --- |
| AN1 | the record names no backend: no field tells `native` from `cc` |
| AN2 | every executable byte of the image lies in one `blocks` row (any kind) or inside a `foreign` function's extent; any other byte is `Q94421 image_object_unprovenanced` (27.4) |
| AN3 | stage 9 decodes each `block` and `veneer` row with the `mc` table and decodes no `pool` or `pad` row. It fails the build as a compiler defect on: an undecodable word; a branch that leaves a row other than at its end; a direct branch target that is no `block` start, no `veneer` start and no `calls` target; a row whose last instruction does not match its `end`; an indirect branch OB4 does not admit; a PC-relative load whose address is outside a `pool` row of the same function; any branch into a `pool` or `pad` row |
| AN4 | stage 9 computes each function's frame from every instruction that changes the stack pointer, over the decoded control-flow graph of AN6 (the deepest point on any path; the depth at a join must agree on all edges); it must equal `frame_bytes` (24.3). The prologue alone is not the measure |
| AN5 | trusted and checked parts. Trusted, under A3a (39): the value of each `bound` and `range` row, the `targets[]` of a `call_set`, the row boundaries. Checked from the image, independent of those rows: AN2 to AN4, AN6, the window, contract and hardening checks of 29.1. A static time or stack figure that reads a trusted row says so in its grade line (21.3, 24.3) |
| AN6 | stage 9 rebuilds the control-flow graph of each first-party function from the decoded branches and finds its natural loops without reading `bound`; a loop whose header has no `bound` row, an irreducible graph, and a `bound` on a block that heads no loop each fail the build as a compiler defect. A wrong bound value on a real loop is not detectable here (AN5) |

Limits of the cross-check, stated once: encoder and decoder share the `mc` table (MC3 is the outside check on encodings, not on cycle rows); the bound values, ranges and target sets are the backend's copy of stage 6's rows (OB7 keeps that copy trivial). So a stage-9 bound is `proved` under A3a with the annotation as named trusted input, never `proved` free of the backend.

#### 29.5.4 Instruction tables (`mc`)

One table per instruction set (Thumb for ARMv6-M and ARMv7E-M with FPv4-SP; AVR) drives the encoder, the stage-9 decoder and the cycle rows of 21.3. A cycle row has a `source` or the bound that reads it is not `proved` (21.3, decision N14-Q215).

| Rule | Requirement |
| --- | --- |
| MC1 | for every table row and every operand value in its ranges, `decode(encode(i)) == i` |
| MC2 | every 16-bit word either decodes to exactly one row (with its second word where the row has one) or is `undefined`; the test is exhaustive over all 65536 first words. For a two-word row the second word is covered by MC1 over the row's operand ranges and, offline in the test-only workspace, exhaustively per first-word class against the MC3 tool; a second word outside every row's ranges is `undefined` |
| MC3 | encoder and decoder are compared against an independent disassembler in a test-only workspace (lithos 11.13); that tool is never an engine a user's build needs |
| MC4 | a profile `lower <arch> asm` bundle (18) is an instruction list in the table's own mnemonics; no other assembler's syntax is read |

#### 29.5.5 Startup, helpers, debug information

- Startup and the vector table are generated as `LIR@1`: the vector table is the one `data` item marked `vectors`, whose initialiser is the initial stack pointer word and one `addr @<handler>` word per vector (29.5.1 Data); the stack pointer and the mask go through the intrinsics (24.2). The entry function and the idle loop are `noreturn`; the idle loop's header carries `bound .. unbounded`.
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

---
