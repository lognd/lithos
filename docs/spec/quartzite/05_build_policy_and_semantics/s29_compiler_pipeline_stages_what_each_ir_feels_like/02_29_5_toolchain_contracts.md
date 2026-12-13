Status: current

### 29.5 Toolchain contracts: `LIR@1`, `Obj@1`, the image annotation

Up: [05 Build policy and semantics](../README.md). Decision N14-Q221 (owner direction 2026-12-13: "our own tool chain from start to finish, including linking"). Design note: `docs/notes/toolchain_design.md`. Open owner questions: `docs/notes/open_questions.md` T1 to T7; no rule below depends on a yes to any of them.

Status of this section. The rules are normative. The spellings of the text form, the record fields and the rule ids (`LV`, `LI`, `OB`, `LK`, `AN`, `MC`) are proposed by ticket PK3D574 so that corpus cases can be written before backend code; the owning task freezes them in IC-LIR and IC-OBJ (lithos 14.4). Nothing here was run or measured. A row marked UNVERIFIED rests on memory of an external document.

A firmware build runs no external compiler, assembler or linker: code generator, instruction encoder, linker, startup, helpers and image writers are the toolchain's own (27.1, 27.4 Image provenance; lithos 14.7.1 item 4a). Three contracts are fixed; everything below them is replaceable.

1. `LIR@1`: what stage 6 hands to a backend.
2. `Obj@1`: what a backend hands to the linker. A backend is one interface, `LIR@1 -> Obj@1`: `native(<arch>)` or `cc(<pin>)`.
3. The image and its annotation record: what stage 9 reads. Stage 9 never learns which backend ran.

Not a compiler framework: one producer (stage 6), no stability promise to a third party, no plug-in pass, no hosted target. The world is closed (39 A4): no recursion, a static call graph, bounded loops, no heap, no unwinding, no position-independent code.

#### 29.5.1 `LIR@1`

**Unit.** One unit per context, one startup unit, one unit per 41.10a block (its wrappers), one helper unit (27.1). A unit is a header, data items and functions.

```text
lir 1
unit <name> context <id>
space <name> bits <n>                         // one line per address space the unit touches (24.1)
data @<sym> <space> <place class> align <n> = <hex bytes> | zero <n>
fn @<sym>(<v>: <ty>, ..) -> <ty> | void {
b0(<v>: <ty>, ..):
    <v> = <op> <operands>
    <terminator>
}
bound @<fn> b<k> <n>                          // side tables, after the functions
range @<fn> <v> <lo>..=<hi>
window @<fn> <id> sequence | const_time b<k>[.<i>] ..= b<m>[.<j>]
span @<fn> b<k>.<i> <path>:<line>:<col> | generated(<service>)
```

**Types.** `i1 i8 i16 i32 i64` (class integer), `f32 f64` (class float). An address is an integer of its space's `bits`. No other type: ownership, intervals, units and kinds are gone (29.2).

**Operations.** Every operation is total; there is no undefined behaviour and no poison value.

| Group | Operations | Meaning |
| --- | --- | --- |
| constants | `iconst <ty> <n>`, `fconst <ty> <hex>`, `addr @<sym> [+ <n>]` | `fconst` gives the IEEE 754 bit pattern |
| integer | `add sub mul` each with one mode suffix `.wrap`, `.sat_s`, `.sat_u`, `.trap_s`, `.trap_u` | modular, saturating, or trap on overflow; the mode is always written |
| division | `udiv urem sdiv srem`, suffix `.trap` | a zero divisor traps; `sdiv` of the least value by -1 traps |
| bits | `and or xor not`, `shl lshr ashr` | a shift count at or above the width gives 0 (`shl`, `lshr`) or the sign fill (`ashr`) |
| compare | `icmp.eq ne ult ule slt sle`, `fcmp.oeq one olt ole uno` | result `i1` |
| convert | `zext sext trunc`, `fcvt`, `itof.s itof.u`, `ftoi.sat_s ftoi.sat_u ftoi.trap_s ftoi.trap_u` | NaN to integer is 0 under `sat`, a trap under `trap` |
| float | `fadd fsub fmul fdiv fsqrt fneg fabs` | IEEE 754 binary, round to nearest even, no contraction, no reassociation, no flush to zero |
| choice | `select <c>, <a>, <b>` | |
| memory | `load <ty> <space> <class> <addr>`, `store <ty> <space> <class> <addr>, <v>` | class `plain`, `volatile` or `mmio1` (below) |
| call | `call @<fn>(<args>)`; `call_set [@<a>, @<b>, ..] <v>(<args>)` | direct, or over a closed target set; `<v>` is one of the listed addresses |
| intrinsic | `mask_raise <level>` (returns the previous state), `mask_restore <v>`, `wait`, `sp_set <v>`, `barrier` | the masked region of 21.1, the idle wait, the startup stack pointer, a full memory barrier |
| terminator | `jump b<k>(<args>)`, `br <c>, b<k>(<args>), b<m>(<args>)`, `ret [<v>]`, `trap <site>` | `<site>` is a panic-site id (23.5) |

Access classes. A `volatile` or `mmio1` access is an observable event: a backend never removes, merges, duplicates or reorders it against another observable event. `mmio1` is in addition exactly one store instruction of the access width at that address (the `single_store` rows of 29.1). A `plain` access may be removed or merged where the result is unchanged.

**Side tables** are part of the contract, not comments. `bound`: the greatest trip count of the loop headed by a block (C6, 21.3). `range`: a proved closed range of a value. `window`: a sequence window or constant-time region (18, 26). `context`: in the unit header. `span`: the `.qz` position of an instruction, or `generated(<service>)` for a step a service added (29.2).

**Verifier.** A unit that breaks a rule is refused before any backend runs; the refusal names the rule id. A refusal is a defect of stage 6, never a user diagnostic.

| Rule | Requirement |
| --- | --- |
| LV1 | SSA: each value is defined once and its definition dominates every use |
| LV2 | each `jump` and `br` passes the count and types of the target block's parameters |
| LV3 | operand classes and widths match the operation; `add sub mul` carry a mode suffix; division carries `.trap` |
| LV4 | each `call` names a function defined in the build or a 41.10a symbol, with matching arity and types; each `call_set` list is non-empty; the call graph over all units is acyclic |
| LV5 | the control-flow graph of each function is reducible and each loop header has one `bound` row |
| LV6 | each `load` and `store` names a declared `space` and one access class; the address width equals the space's `bits` |
| LV7 | each instruction has one `span` row |
| LV8 | each `window` is single-entry and single-exit; a `sequence` window holds no back edge and no call |
| LV9 | each `range` row has `lo <= hi` inside the value's type |
| LV10 | the text is canonical: printing the parsed unit gives the same bytes |

**Reference interpreter.** The interpreter is the meaning of `LIR@1`; every backend is tested against it.

| Rule | Requirement |
| --- | --- |
| LI1 | a run takes a function, its arguments, the initial bytes of each `data` item and a script of the values that `volatile` and `mmio1` loads return, in order |
| LI2 | the result is the trace: every `volatile` and `mmio1` access in order (space, address, width, value), every intrinsic in order, every call to a 41.10a symbol with its arguments, then the return value or the trap site |
| LI3 | a run that leaves a `range` row or exceeds a `bound` row stops with `fact_violated(<row>)`: a failed case against stage 6, not against a backend |
| LI4 | float results are compared by bit pattern; every NaN compares equal to every NaN |
| LI5 | a backend conforms on a case when its code, run on an emulator with the same script, gives the same trace |

#### 29.5.2 `Obj@1`

One record per unit, written by the backend, or made by importing a foreign ELF object (below).

| Field | Content |
| --- | --- |
| `arch` | the architecture profile id (16.1) |
| `provenance` | `first_party`, or `foreign(<41.10a block>, sha256)` |
| `sections[]` | `name`, `kind` (`code rodata data bss noinit vectors`), `place` (the placement class or region of 24.1a), `align`, `bytes` or `size` |
| `symbols[]` | `name`, `section`, `offset`, `size`, `kind` (`fn object`), `binding` (`local global`), `root` (true for a vector, a handler, the entry) |
| `relocs[]` | `section`, `offset`, `kind`, `symbol`, `addend`; `kind` is a row of the architecture's `mc` table |
| `frames[]` | `fn`, `bytes`: the stack frame the backend laid out (24.3) |
| `block_map[]` | `fn`, `block` (the `LIR@1` block id), `offset`, `size`, and the block's `bound` where it heads a loop |
| `calls[]` | `fn`, `offset`, `targets[]`: each call instruction with its closed target set |
| `windows[]` | `id`, `kind`, `fn`, `offset_lo`, `offset_hi` |
| `contracts[]` | `fn`, `offset`, `row`: each lowering-contract site (29.1) |
| `lines[]` | `fn`, `offset`, `span` |

| Rule | Requirement |
| --- | --- |
| OB1 | every code byte of a first-party section lies in exactly one `block_map` row |
| OB2 | every `LIR@1` block reached from a root has a `block_map` row, and every `bound` and `window` row of the unit is carried |
| OB3 | every observable event of the unit (29.5.1) appears once per execution path, in `LIR@1` order |
| OB4 | every call instruction has a `calls` row; no indirect branch exists outside a `calls` row |
| OB5 | a relocation kind outside the architecture's table fails validation |
| OB6 | the record is a pure function of the `LIR@1` unit, the backend id and the toolchain build: no time, no host path, no map-iteration order |

**Foreign import.** A 41.10a object is an ELF32 little-endian relocatable file or an `ar` archive of them. Import checks the build attributes (41.10a), then maps sections, symbols and relocations into `Obj@1` with empty `block_map`, `frames` and `lines` (its depth and time are authored, 41.10a). Relocations accepted on Arm (names as in the Arm ELF ABI; list UNVERIFIED against that document): `R_ARM_NONE`, `R_ARM_ABS32`, `R_ARM_REL32`, `R_ARM_TARGET1` (as `ABS32`), `R_ARM_PREL31`, `R_ARM_THM_CALL`, `R_ARM_THM_JUMP24`, `R_ARM_THM_JUMP19`, `R_ARM_THM_JUMP11`, `R_ARM_THM_JUMP8`, `R_ARM_THM_MOVW_ABS_NC`, `R_ARM_THM_MOVT_ABS`, `R_ARM_V4BX` (ignored). Any other relocation, a section group, thread-local storage and any relocation relative to a global offset or procedure linkage table are refused: `Q84423 extern_relocation_unsupported`, naming object, section and relocation (number proposed; CODES.md allocates). No AVR relocation is accepted in this edition.

**Linker.**

| Rule | Requirement |
| --- | --- |
| LK1 | static only: no dynamic linking, no thread-local storage, no run-time relocation |
| LK2 | roots are the `root` symbols (20.3); a section no root reaches is not placed (CANON K80 clause 1) |
| LK3 | layout is computed from the region tables of 24.1a and the `runtime` block; no link script is read or written. Overlap and capacity are `Q88002 placement_region_overlap`, `Q88003 region_capacity_exceeded`, `Q88005 region_overlap` (24.2) |
| LK4 | order inside a region: unit order, then declaration order; never the spelling of a name (CANON K80 clause 9) |
| LK5 | an Arm branch whose target is out of range gets a first-party veneer, counted in the runtime ledger (27.4a) |
| LK6 | outputs: the ELF image, Intel HEX, raw binary, the `.map`, the annotation record (29.5.3). UF2 is v0.5 |
| LK7 | one host platform, equal inputs: equal bytes (29.3). Between host platforms equal bytes are not claimed |

#### 29.5.3 Image annotation

The annotation record is written by the linker beside the image and read by stage 9 (29.1). It is build-time data and adds no byte to the image.

| Field | Content |
| --- | --- |
| `v` | `1` |
| `image` | sha256 of the ELF image bytes |
| `functions[]` | `symbol`, `addr`, `size`, `frame_bytes`, `context`, `provenance` |
| `blocks[]` | `fn`, `addr`, `size`, `bound` where the block heads a loop |
| `calls[]` | `addr`, `targets[]` |
| `ranges[]` | the `range` rows stage 9 reads, by `fn` and value location |
| `windows[]` | `id`, `kind`, `addr_lo`, `addr_hi` |
| `contracts[]` | `addr`, `row` |
| `lines[]` | `addr`, `span` |

| Rule | Requirement |
| --- | --- |
| AN1 | the record names no backend: no field tells `native` from `cc` |
| AN2 | every executable byte of the image lies in one `blocks` row or inside a `foreign` function's extent; any other byte is `Q94421 image_object_unprovenanced` (27.4) |
| AN3 | stage 9 decodes each block with the `mc` table; an undecodable word, a branch that leaves the block other than at its end, or a branch target that is no block start and no `calls` target fails the build as a compiler defect |
| AN4 | stage 9 re-reads each function's frame from its prologue; it must equal `frame_bytes` (24.3) |
| AN5 | the loop bounds, call targets and ranges stage 9 uses are the record's; stage 9 cross-checks what the image lets it and rediscovers none (29.1) |

#### 29.5.4 Instruction tables (`mc`)

One table per instruction set (Thumb for ARMv6-M and ARMv7E-M with FPv4-SP; AVR) drives the encoder, the stage-9 decoder and the cycle rows of 21.3. A cycle row has a `source` or the bound that reads it is not `proved` (21.3, decision N14-Q215).

| Rule | Requirement |
| --- | --- |
| MC1 | for every table row and every operand value in its ranges, `decode(encode(i)) == i` |
| MC2 | every 16-bit word either decodes to exactly one row (with its second word where the row has one) or is `undefined`; the test is exhaustive over all 65536 words |
| MC3 | encoder and decoder are compared against an independent disassembler in a test-only workspace (lithos 11.13); that tool is never an engine a user's build needs |
| MC4 | a profile `lower <arch> asm` bundle (18) is an instruction list in the table's own mnemonics; no other assembler's syntax is read |

#### 29.5.5 Startup, helpers, debug information

- Startup and the vector table are generated as `LIR@1` (the vector table as a `data` item of kind `vectors`; the stack pointer and the mask through the intrinsics), 24.2.
- Helpers (integer division, wide multiply and shift, block copy and fill, soft float) are first-party `std` laws lowered like any other code, so their proofs, cycle intervals and frames come from the same machinery; they are also exported under the names a 41.10a object may reference (27.1, 41.10a).
- Debug information (v0): a DWARF line table from `lines`, and one symbol per `state`, `shared` and task-frame field. Locals are a later-tier item.

---
