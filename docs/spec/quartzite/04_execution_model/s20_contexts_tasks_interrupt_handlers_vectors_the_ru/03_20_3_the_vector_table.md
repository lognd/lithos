# 20.3 The vector table

Status: current

Since 1.0: [23b. The three cores](../../1.0/23b_the_three_cores.md) goes before this text.

- Generated from arrows, driver-owned vectors and the dispatcher vectors named in `runtime { dispatch: }`. Geometry (entry count, reserved slots, alignment: Cortex-M `VTOR` offset aligned to the table size rounded up to a power of two, minimum 128 bytes (32 words); whether relocation exists) is architecture and part fact.
- **Relocation.** `runtime { vectors: board.image.app }` places the table (the image names its address space; `flash @ ..` is `Q10307 spelling_at_not_address`, since `@` is an address only); startup writes `VTOR` (or installs the RAM copy) before interrupts are unmasked, or *verifies* it when the bootloader profile says `sets vector_table`. Misplacement is `Q82102 vector_table_misaligned: vector table at 0x08004100 is not 512B-aligned` (stage 8). This closes rust-embedded/cortex-m-rt#55.
- AVR and fixed-jump-table architectures: `jmp` table at image start; `IVSEL` relocation is a protected sequence owned by startup. Reserved slots come from the profile; omitting one is unwritable.
- The vector table, startup and every handler are linker roots by construction: the first-party linker takes its roots from the same declarations and drops only what no root reaches (29.5.2 LK2). [I-83]

