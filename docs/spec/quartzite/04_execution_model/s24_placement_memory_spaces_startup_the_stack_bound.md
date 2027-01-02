# 24. Placement, memory spaces, startup, the stack bound

Status: current

Since 1.0: [15. Start and memory](../1.0/15_start_and_memory.md) goes before this text.

## 24.1 Address spaces

Every space is a profile object:

```qzp
addrspace flash { word: 16bit, pointer: u17 (RAMPZ), access: ro, exec: true, latency: 3cycles }
addrspace data { word: 8bit, pointer: u16, access: rw, exec: false, latency: 2 }
addrspace eeprom { word: 8bit, pointer: u10, access: rw(sequence: eecr_write), latency: 3.4ms on .write, wear: 100000 }
addrspace flash { program_stall { erase: 25ms, write: 85us } unless(other_space | other_bank), xip: true, wear: 10000, program: requires(icache.off | .invalidate_after) }   // example values (21.3, 25)
addrspace flash { program_stall { erase: 45ms, write: 1ms, read: fault, stalls: [psram] } unless(other_space), xip: true }   // a cache-XIP part with PSRAM behind the flash cache (ESP32-S3 class), example values
addrspace bitband { alias of data[0x2000_0000..0x2010_0000] at 0x2200_0000; bit_addressable; }
```

- Every slice, borrow and `static` carries its space; `&[]u8 at flash` and `&[]u8 at data` are different types; a function generic over space (`&[]u8 at _`) is monomorphized (what `memcpy_P` vs `memcpy` is by hand). A cross-space store is a `copy`, named, lowered to LPM/ELPM; a cross-space *pointer* assignment is `Q28001 pointer_cross_space_assign`.
- `word` is the size of one address step of the space (what one pointer increment covers), not the CPU's register width: 8 bits for every byte-addressed memory, 16 bits for AVR program memory. A data space's `word` is 8 bits in every tier (31.2.30). DMA reach and retention are region capabilities (24.1a), not space fields. `word: 16bit` on flash is why a `u8` table there is byte-selected on read; the emitter knows. Alignment is a space rule; a layout placed in a stricter space is padded only when written `#[align(k)]`, which aligns the item's start address to `k`. Padding is never implicit: a layout's byte image is its declaration, bits inside a packed byte included, so placing it in a stricter space changes the access instructions, never the layout. A typed load of a field at an offset the space cannot access directly is lowered to the byte or word sequence the space accepts (the emitter's choice, `width(..)` in 24.1a); the program never sees a fault. [I-32]
- `pointer: u17 (RAMPZ)`: a flash or data slice that may span the 64 KiB boundary is typed `[]T at flash.far` (ELPM, the `RAMPZ` sequence with an owner) or `[]T at data.far` (the `RAMPD` / `RAMPX` sequence, xmega external memory); the near form is refused for it. No `__flash1`/`PROGMEM_FAR`.
- `eeprom` writes are a protected sequence with a settle and a wear budget: `budget { eeprom_writes: 10 per hour }` with the compiler counting write sites and their periods; wear has no superset, so a program with a write site in any space that declares `wear` (EEPROM, flash) and no `eeprom_writes` budget is `Q37215 decision_eeprom_writes_budget_missing`: `eeprom written at 2 sites and budget eeprom_writes is unset; write budget { eeprom_writes: n per hour }`.
- `bitband` is a lowering preference for B17.1.
- Latencies feed the timing model (21.3); `program_stall` feeds the RTA's blocking term (21.3).
- In a space's `program: requires(..) from(..)`, `from(..)` names where the programming sequence must execute: a region (the sequence is placed there; a bootloader layer that occupies it must export it as an `expects` entry, 16.1) or a ROM routine (a profile-declared entry with the stack, clobber and duration facts of a sequence; calling it is not foreign code). A programming site on a space whose `from(..)` this image cannot meet (the region is a bootloader's and exports no entry: AVR SPM outside the boot section) is `Q07118 nvm_program_unreachable` (stage 0).
- Address 0 is a valid address on many parts (the vector table); there is no null pointer in the language (`?&T` is the optional reference), so "null check removed by the optimizer" has no spelling. [I-29, I-80]

## 24.1a Regions, placement classes and demands

Three things are kept apart. An **address space** is a pointer representation (24.1); it is in the type of a borrow, `&[]u8 at flash`. A **region** is a named address range of one space with a capability set; it is a part fact, written in the part's firmware facet (16.1). A **placement class** is a demand written on an item, `#[place(k)]`, resolved to a region at stage 8. A value has no location; a place has (a `static`, a `shared`, a task frame, a borrow, a slice, a register, a handle). Location is therefore not a position of the type spine (lithos 3.5).

```
region_decl := [ "extern" ] "region" [ "split" ] ident ":" space [ "[" addr ".." addr "]" ] [ "alias" "of" ident [ "+" addr ] ] [ "owner" "external" "(" string ")" ] "{" ( cap { "," cap } | split_body ) "}"
split_body  := "banks:" expr "," "of:" "[" ident { "," ident } "]"
```

```quartzite
// illustrative regions of several parts, not one part (App E); a region is written only in a part facet (16.1)
region sram1: data[0x2000_0000..0x2001_4000] { rw, cacheable, dma(dma1, dma2) }
region ccm:   data[0x1000_0000..0x1000_8000] { rwx, fast, dma(none) }
region bkp:   data[0x4002_4000..0x4002_5000] { rw, retained(standby, vbat) when(pwr_bre_on), requires(pwr.bkp_access) }
region sdram: data[0xC000_0000..0xC100_0000] { rw, cacheable, mapped(sequence: fmc_sdram_init) }
region split flexram: data { banks: 16 * 32KiB, of: [itcm, dtcm, ocram] }
```

| Capability | Meaning |
| --- | --- |
| `rx`, `rw`, `rwx` | access and execute |
| `fast` | zero-wait, uncached, core-coupled memory that a flash-programming stall does not stop (TCM, CCM); the target of `#[place(fast)]` |
| `cacheable` | behind a cache when `runtime { cache: }` turns that cache on (20.4) |
| `retained(m, ..)`, `retained(m, ..) when(s)` | contents survive the named sleep modes, reset kinds and power states (`vbat`: main supply off, backup supply on; met only when the board carry wires the part's backup-supply pin to a net other than the main rail, else a `vbat` demand is `Q07009 hardware_absent`, layer board); with `when(s)` only after sequence `s` has run (a backup regulator, a retention bit). A demand `retained(m)` on a `when(s)` region makes `s` a step of S4 and a row of the runtime ledger (27.4a) with its current cost in every mode it holds |
| `mapped(sequence: s)` | unreachable until sequence `s` has run (external RAM behind a controller) |
| `requires(c)` | reachable only while `c` (a clock, a rail, a handle state) is established |
| `dma(c1, c2, ..)`, `dma(all)`, `dma(none)` | the DMA controllers that can address the region; peripherals that master the bus themselves (nRF EasyDMA) form one controller class the profile names (`dma(easydma)`) |
| `bus(addr)` | the address a DMA controller uses for the region's first byte, when it differs from the CPU's |
| `width(w, ..)` | the access widths in bits the region accepts; absent means all. Every load and store of an item placed there is lowered to an accepted width (a read-modify-write of the containing word for a narrower field, inside the item's lock where it has one); a field that cannot be so lowered (an `atomic` narrower than every accepted width) is `Q88008 region_access_width` |
| `parity` | single-bit error detection; as `ecc`, a read of a never-written word may fault |
| `ecc` | error-corrected (25) |
| `zeroed_by: hardware` | needs no `zero` (20.4) |
| `cores(..)` | (v1) the cores that reach the region; absent means all. In v0 the word is reserved: writing it is `Q07120 region_capability_unknown` (no nearest suggestion) |

`tcm`, `nvm` and `program_space` are not capability words: core-coupled memory is `fast`; non-volatile and executable storage is a space (`addrspace flash`), not a capability. A `region split` leaves its bank counts to the program, `runtime { split flexram: [itcm: 4, dtcm: 4, ocram: 8] }`, checked against the part's limits; unset is `Q34401 runtime_entry_missing`.
The range `[a..b]` is half-open: the bytes `a` to `b - 1`. A region declared `alias of r` names the same storage as `r`: overlap and capacity checks (`Q88002 placement_region_overlap`, `Q88003 region_capacity_exceeded`) run on the storage, items in either alias count against one capacity, and only the alias's own capabilities (cacheability, execute, width) differ. A word outside the capability table in a region's capability list is `Q07120 region_capability_unknown`, with the nearest word (the refinement words `uncached`, `device` and `xn` below are valid only in `runtime { mpu: }`). On a part whose facet states `mpu_regions: n` (24.3; on any other part `runtime { mpu: }` is `Q34402 runtime_entry_unused`) a program may refine a part region, `runtime { mpu: [ dma_nc: sram1[0..32KiB] { uncached }, ext: sdram { device } ] }`: a refinement only removes capabilities (`uncached` removes `cacheable`; `device` removes `cacheable` and execute and makes every access aligned; `xn` removes execute), is a region of its own for placement and demands, costs one MPU region under `overlap: priority` and up to three under `overlap: fault` (the containing region is split; the count is printed; `Q89001 mpu_region_count_exceeded`), is programmed in S2 before the caches are enabled, and is a row of the runtime ledger.

| Placement class | Demand on the region |
| --- | --- |
| `noinit` | ordinary RAM that `init:` does not touch; the value after a reset is whatever the entry state says the reset kept; in a region with `ecc` or `parity` the generated startup writes the item once (in S1, or in S4 after `c` for a region with `requires(c)`) after a reset kind the region does not retain (power-on, brown-out, a standby exit where not retained), so no read meets an uninitialised check word |
| `retained` | as `noinit`, in a region `retained` over the entry state's reset kinds and every sleep mode the program enters |
| `flash`, `eeprom` | a region of that space |
| `fast` | a `fast` region (for code, also `rx` or `rwx`); code placed there is copied by `init:` like `.data` and counts in `budget { ram: }` |
| `secret` | section 26 |
| `dma` | a region whose `dma(..)` lists every controller that uses the item, and, when a data cache is on, a region that is not `cacheable` or the `coherent:` choice of 19.1 |
| `<region>` | that region by name, or a named `extern region` (25.2) |

Every location check is one rule: **a use adds a demand, and the item's region must have the capability.**

| Use of a place | Demand | Refused as |
| --- | --- | --- |
| memory end of a DMA transfer (`to:` or `from:`) on a channel of controller `m` | `dma(m)` | `Q43202 dma_buffer_region_not_dma` |
| code (a function or a handler) placed in a region | `rx` or `rwx` | `Q88007 placement_not_executable` |
| a DMA memory end, with the data cache on | not `cacheable`, or `coherent: sync` | `Q43203 dma_buffer_cacheable`, `Q47201 decision_dma_coherence_missing` |
| an item placed `coherent: sync` | its extent starts on a cache line and is rounded up to whole lines of the part facet's `cache { line: n }` | derived and printed; a missing fact is `Q07115 fact_cache_line_missing` |
| storage live across `sleep_until(.., mode: m)` or `idle: sleep(m)` | `retained(m)` | `Q33109 sleep_loses_live_storage` |
| any access to a region with `requires(c)` | `c` established on every path to the access | `Q33110 region_requires_unmet` |
| the stack, the vector table, crt0's `.data` and `.bss` | no `requires`, no `mapped` | `Q88006 region_unavailable_at_crt0` |
| code, vectors and data read by a context that must run during a `program_stall` | a region the site does not stall (21.3: not the stalled space or bank, not a region in the profile's `stalls: [..]`) | the RTA's blocking term (21.3), or `Q34428 stall_read_faults` where the profile states `read: fault` |
| memory end of a DMA transfer that can be active during a programming site | a region the site does not stall (21.3) | `Q34430 stall_starves_dma`, unless the stream is not active at the site (21.3) |
| a `Retained<T>` | `retained` over the entry state's reset kinds | the type rule of 19.1 |
| a borrow in another address space | the same space | `Q28001 pointer_cross_space_assign` |
| a stack or task-frame buffer as a DMA end | never | `Q43204 dma_buffer_in_stack_frame` |
| no region satisfies every demand of an item | -- | `Q88001 placement_no_region`, listing the demands |

- The rounding of a `coherent: sync` item is placement, not layout padding: the byte image of the layout is unchanged (24.1), the gap is between items, and the memory layout prints it (`dma (sync): rx 24 B in 32 B`). A clean or invalidate therefore never touches another object.
- The `.data` and `.bss` items placed in a region with `requires(c)` or `mapped(sequence: s)` are copied and zeroed by the generated startup (S4) after `c`'s or `s`'s sequence, not by crt0; `noinit` and `retained` items there are never written by startup, except the ECC scrub of the `noinit` row.
- A `const` has no address and cannot be a memory end of a transfer; the fix-it writes `#[place(flash)] static` where flash serves the controller, else `#[place(dma)] static`.
- A demand follows a borrow to the items it can originate from. The program is closed-world with no heap (24.2), so that set is finite; a function is checked once per origin set, as `at _` is (24.1), and the diagnostic names the origin item, not the parameter.
- `qz explain memory` prints every region with its capabilities and the items placed in it.

## 24.2 Placement and startup

- `#[place(<class>)]` or `#[place(<region>)]` before the item (classes, regions and what each demands: 24.1a; a named `extern region`: 25.2, decision Q299); `#[place(dma)]` takes `coherent: region | sync` where a data cache is on (19.1); raw `#[section("..")]` is counted as `unsafe`.
- Image layout, startup and vector table are generated from the `runtime` block, the entry state, the arrow allocations, the part resets and the bus recoveries. No link script is written: the first-party linker reads the region tables (29.5.2), and startup is `LIR@1` like any other code (29.5.5; decision N14-Q221). Startup has four phases, all with user vectors masked (states S1 to S4 of 20.0): entry (read and clear the reset-cause flags, latching the cause only where a context reads it later, 16.2; re-arm a running watchdog to the startup window, read identity under `startup.identity: check`), crt0 (`runtime { init: }`), clock (the solved clock tree with each oscillator's and PLL's stabilisation wait), then the generated startup (pin init, bus recoveries, rail settles, part reset and init sequences, regions with `requires` or `mapped`). A wait in S1 to S3 (`input_settle`, an oscillator or PLL stabilisation) is a profile `sequence` (18): a flag poll with a cycle-counted bound, or a cycle-counted minimum delay; each is a cell `startup waits` of the ledger's `floor` row with its cycles (27.4a) and needs no `tick:`. A settle in S4 (a rail, a part reset or init) lowers on the tick where one is entered, and otherwise as an S1 to S3 wait. The vectors the generated startup itself depends on (the tick, and the drivers whose `waits` operations it calls, such as the I2C master's event and error vectors) are unmasked when the clock phase returns (the start of S4, 20.0); every user vector is unmasked when the generated startup returns, and every driver source a user context enables is enabled then (its program value on, 21.1), and a source that a `stops` mask of the `entry` mode holds stays held, its program value on (20.6). That is what "after `init`" means in 20.2, B20.6 and 21.4. Startup's time is a response time with the vectors it unmasked above it (21.4). No task is released before the generated startup returns: the tick runs during startup (timekeeping, and the minimum waits of the startup's own settles) but pends no dispatcher level and kicks no watchdog (the generated startup's kicks do, 21.4), and every `every` task's release grid starts at the first tick at or after startup returns. So startup's time carries the tick's interference and no task's, no task runs before its handles' init completes, and the alive bounds of the `watchdog` line start with the first releases. Regions are checked for overlap and fit at stage 8 (`Q88002 placement_region_overlap`, `Q88003 region_capacity_exceeded`), and an `extern region` that overlaps the memory map or a generated section is `Q88005 region_overlap` (25.2); `.data` copy and `.bss` zero are the `init` entries, never hand-written crt0. [I-84]
- No recursion in the firmware profile (`Q38001 recursion_in_firmware`), no dynamic stack, no `alloca`. Indirect calls are typed and closed-world: a function-pointer type's target set is every function whose address is taken at that type. The systems profile relaxes both with declared bounds (section 37).
- **Heap**: the firmware profile has none and no construct allocates at run time; pools are static arrays with capacity, `pool.take() -> ?T`. [I-26] Every byte of RAM that generated code reserves is static, sized at compile time, and a row of the runtime ledger with its demander (27.4a); a generated buffer whose size the program did not write, the profile does not state and the compiler cannot derive exactly from the program (a frame from its body, scratch from its format strings) is `Q38003 hidden_alloc`.
- Shared layouts across images (bootloader and application) are one declaration imported by both, and the build report artifact records its digest (27.6); a mismatch is `Q82103 image_layout_digest_mismatch`. [I-85]

## 24.3 The stack bound (`Q98001 stack_bound_exceeded`, stage 9)

1. The call graph is a DAG, so every context has finitely many root-to-leaf paths.
2. Frame sizes are not estimated: the backend states each function's frame (`Obj@1` `frames`, 29.5.2), stage 9 computes it again from every stack-pointer change on every path of the decoded function in the linked image (every function, including the first-party softfloat and helper routines, 27.1), and the two must agree (29.5.3 AN4). The call edges are the annotation's (trusted under A3a, 29.5.3 AN5). A foreign function (41.10a) is the exception: its depth is its authored `stack n` plus the heaviest `export "C"` it lists in `calls(..)`, which are its only call-graph edges.
3. A context's depth is its heaviest path.
4. Preemption under SRP is LIFO: bound = sum over priority levels of (max context depth at that level + the architecture's exception frame for that preemption) + the thread-mode maximum. Under `task_level: tail` (20.0) the task level runs on top of the releasing handler's frame and a handler may preempt the tail, so each task level's depth is charged on top of the deepest releasing handler's depth at its tail step plus one exception frame, once per task level since the tail nests once per level (20.0), and the handler level is charged again above the highest task level: bound = thread + sum over task levels (max over releasing handlers (depth at tail + frame) + that level's depth) + handler level + frame; the sum has one term under a single task level. The architecture states `exception_frame { basic: n, extended: m }`; `extended` (the frame with FPU registers) is charged at each level below which some context carries the `fpu` effect. The firmware profile uses one stack, the region `runtime { stack: }` names. A context without the `fpu` effect is lowered with no FP register use (the backend's own rule for such a unit; no compiler option exists), and stage 9 checks the linked code of each such context for FP instructions (`Q98001 stack_bound_exceeded` names the context when one is found).
5. Tasks are stackless; `frame` is static storage, bounded by the same path analysis over `await` points, plus store-mode and anytime-solver state.

The bound is checked against `runtime { stack: }` less the guard (below) and against `budget { stack: }`. The bring-up plan paints the stack and checks the high-water mark; a miss is a compiler bug, not a program bug, unless the missed path holds a foreign frame, whose `stack n` is authored (41.10a, A10). The stack guard is a floor item (20.0), printed in every image's `floor` row. It is declined only by one counted waiver in `runtime { }`, `stack_guard: none assumed(because: "..", expires: ..)` (decision N14-Q59): the `floor` row then prints `stack guard via: declined (waiver)` with the protection lost (a write past the stage 9 bound, or past an authored foreign `stack n`, 41.10a, corrupts the memory below the range unseen) and lists each authored foreign frame the guard no longer checks; where mechanism (4) or (5) below applies nothing is taken, and the waiver is `Q34402 runtime_entry_unused`. Otherwise its mechanism is derived, the first of these that applies, and is printed in the `floor` row of the runtime ledger (27.4a) as `stack guard via: <mechanism>`: (1) `mpu region`, on a part with an MPU: one no-access region (read-only and execute-never on ARMv8-M, which encodes none [R]), the lowest granule of the `runtime { stack: }` range, which no other region overrides (numbered above every other region where the higher region wins, and left out of every region split around it where overlaps fault); (2) `locked entry`, on a part whose facet states `guard: locked_entry` (16.1): one static no-access entry over the lowest granule of the range, programmed in S2; (3) `canary (mpu absent)`: the lowest word of the range, checked at each dispatch and at each return to idle (a profile fact, printed), in a program that has such a check point; (4) `bound only (no check point)`: a program with no dispatch and no return to idle (a background that never suspends, or an idle that no bound vector wakes) on a part with neither reserves nothing, since nothing could check a canary; (5) (v1) `depth bound (k of n levels)` on `call_stack: hardware(depth: n)`, where `Q98001 stack_bound_exceeded` counts return levels. Under (4) and (5) the stage 9 bound is the whole guarantee; (1) to (3) catch an overrun that writes into the guard, not a frame that steps over it. A mechanism is never weakened to fit: an MPU part whose regions are all taken is `Q89001 mpu_region_count_exceeded`, not a canary. The architecture states `mpu { granule: pow2(min: 32B) | align(32B), overlap: priority | fault }` and the part facet states `mpu_regions: n` (the unit and its region count are options of the silicon, not of the ISA; a part facet without `mpu_regions` has no MPU). ARMv7-M lets the higher region win; on ARMv8-M an address two enabled regions match faults, so every overlap is split into non-overlapping regions before counting. A restart fence (23.3), an MPU region set that would confine a restartable task's writes while its body runs, is v0.5 (31.1.44); in v0 no task is fenced. Regions beyond `n` are `Q89001 mpu_region_count_exceeded` (the fix-it names a `runtime { mpu: }` refinement to drop), and a region the granule cannot cover is `Q89002 mpu_region_misaligned`; both are in v0. A `runtime { stack: }` range whose low end is not aligned to the guard's granule under mechanism (1) or (2) is `Q89002 mpu_region_misaligned` as well. [I-22, I-23]

## 24.4 Cards

**B24.1 -- the stack that was fine until the softfloat call.** [I-22] Toyota ETCS: stack usage estimated by hand at 41% with recursion present and no guard (Barr's slides).

Build report:
```
stack bound: 1 540 B of 2 048 B (runtime.stack) / 2 560 B (budget)
  level 3 (interrupts): 212 B  usart1_rx -> queue.push
  level 2 (tasks):      384 B  monitor -> batt.read -> adc.convert -> __udivmodsi4
  level 1 (tasks):      160 B  blink
  thread mode:          656 B  console -> print -> fmt_mv -> softfloat::f32_div
  exception frames:    4 x 32 B
```
Error when over: `Q98001 stack_bound_exceeded`: `stack bound 2 712 B exceeds 2 560 B; heaviest path ...`.
Why: `-fstack-usage` leaves the sum to a spreadsheet nobody maintains; recursion is refused so the sum exists.

**B24.2 -- the EEPROM worn out by a log.** *(no mined commit; rule from 24.1.)*

C: `eeprom_write_block(&log, EE_LOG, sizeof log);   // every minute; 100k cycles reached in 70 days`

Quartzite, naive: a `static` in `eeprom` written from `every 1min` with no `eeprom_writes` budget -- `Q37215 decision_eeprom_writes_budget_missing`: `eeprom written at 1 site and budget eeprom_writes is unset; write budget { eeprom_writes: n per hour } (stage 3)`.

Quartzite, correct: `budget { eeprom_writes: 1 per hour }` and a RAM accumulator flushed on a declared event (B25.1's shape).

C, correct: a wear calculation in the design note.

Why: without a budget the wear check has no limit to fail; endurance has no superset, so the number is required wherever a write site exists.

Conformance cases for the codes of this section are in [cards/CARDS.md](../cards/CARDS.md) or, for a code with no card yet, a generated stub case (lithos 11.11).

**Bound against the guard (decision N14-Q172).** The 24.3 stack bound is checked against `stack - guard`; in v0 a stack-guard hit is routed as 23.5 states and no reserve below the guard is assumed.
