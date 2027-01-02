# 32. Error codes -- stage 8

Status: current

**Stage 8.** Layer: stage 8, link (image layout, vector table, placement, size, MPU). Columns and card letters: [00_intro_and_rules.md](00_intro_and_rules.md).

| Code | Message | Severity | Layer | Sec | Card |
|---|---|---|---|---|---|
| `Q82101 vector_table_misplaced` | vector table placed outside its region | error | 8 link | 20.3 | row |
| `Q82102 vector_table_misaligned` | vector table misaligned | error | 8 link | 20.3 | row |
| `Q82103 image_layout_digest_mismatch` | shared layout digest mismatch across images | error | 8 link | 24.1 | row |
| `Q82104 boot_exit_expects_unmet` | bootloader expects item not established at exit to | error | 8 link | 16.2 | row |
| `Q82105 boot_record_mismatch` | the two programs of one product differ in the hash of their resolved `record:` or `mailbox:` | error, emitted from v1 | 8 link | 26 | row |
| `Q82106 update_task_wrong_image` | update task run, or a `Slots` part passed, outside the program whose `vectors:` is its app image | error, emitted from v1 | 8 link | 26 | row |
| `Q82107 image_format_unmet` | bootloader `<b>` expects image format `<f>`; the image produces no `fixed .. = from link(<generator>)` record for it | error | 8 link | 16.1 | row |
| `Q82108 fault_slot_bound` | vector slot `<n>` (NMI or HardFault) of the image is bound to `<row>`, not to the vector stub of `@rt.panic.enter` | error | 8 link | 29.5 AN8 | row |
| `Q84420 runtime_ledger_escape` | generated `<unit>` writes `<register block>`; `<resource>` is not in the runtime ledger; or, note `ram`: the image reserves RAM cell `<symbol>` that is no program static, frame or ledger row (compiler defect; report it) | error (compiler defect) | 8 link | 20.0 | row |
| `Q84421 extern_object_escapes` | `<file>` <needs `<name>`, and no file of the block has it \| brings `<name>`, which belongs to <an interrupt, the runtime, another file> \| <switches interrupts off, waits, stops, changes the rounding> at `<function>` + <place>>; <what to do> | error | 8 link | 41.10a | row |
| `Q84422 extern_header_mismatch` | `<fn, data symbol or record>` is declared `<qz signature or layout>`; `<header>` declares `<C prototype or type>`; correct the block | error | 8 link | 41.10a | row |
| `Q84423 extern_object_unfit` | `<object>` is not ELF32 little-endian relocatable or `ar`, or carries relocation `<type>` outside the accepted Arm subset (29.5.2); decision N14-Q222 | error | 8 link | 41.10a | row |
| `Q84424 link_input_defect` | first-party object `<object>`, symbol `<symbol>`: `<reason>` (an undefined or doubly defined symbol, a relocation kind the table does not name, a relocation outside its section, a branch that needs a veneer the linker does not write); decision N14-Q240 (compiler defect; report it) | error (compiler defect) | 8 link | 29.5.2 | row |
| `Q88001 placement_no_region` | no region for a placement | error | 8 link | 24.1 | row |
| `Q88002 placement_region_overlap` | two placement regions of the profile memmap overlap | error | 8 link | 24.1 | row |
| `Q88003 region_capacity_exceeded` | region capacity exceeded (fit) | error | 8 link | 24.1 | row |
| `Q88004 ecc_unsupported` | `ecc` store qualifier on a profile that declares no ECC RAM | error | 8 link | 25 | B |
| `Q88005 region_overlap` | an `extern region` overlaps a profile region or another `extern region` | error | 8 link | 24.1, 25 | B |
| `Q88006 region_unavailable_at_crt0` | `<stack \| vector table \| item>` is placed in `<region>`, which requires `<c>`; crt0 runs before `<c>`; place it in a region with no `requires` | error | 8 link | 24.1a | row |
| `Q88007 placement_not_executable` | `<function>` is placed in `<region>`, which has no execute capability (`rx` or `rwx`); place it in an executable region | error | 8 link | 24.1a | row |
| `Q88008 region_access_width` | `<field>` of `<item>` in `<region>` needs a `<w>`-bit access; the region accepts `<widths>` | error | 8 link | 24.1a | row |
| `Q88101 size_budget_exceeded` | the program needs <n> bytes of <flash or RAM>, and its `budget` allows <m>; the largest are <list> | error | 8 link | 27.1 | row |
| `Q88102 overlay_over_ram` | overlay does not fit the free region of the release link | error | 8 link | 28.4 | row |
| `Q88103 helper_call_unbudgeted` | `<operation>` at `<site>` lowers to `<routine>`, which `budget.helpers` does not list; add it or change the operation | error | 8 link | 27.1 | row |
| `Q88105 frame_exceeds_declared` | `<task>` needs `<n>` B of frame; `frame <m>` B is written; raise it or delete the clause | error | 8 link | 24.3 | row |
| `Q88301 baseline_placement_changed` | an item the program did not place moved, or is new, against the accepted report | error | 8 link | 24.1, 27.6 | row |
| `Q89001 mpu_region_count_exceeded` | `<n>` MPU regions needed (guard, refinements); `<part>` has `<m>`; drop a `runtime { mpu: }` refinement, or decline the guard with `stack_guard: none assumed(..)` | error | 8 link | 24.3 | row |
| `Q89002 mpu_region_misaligned` | `<region>` of `<size>` cannot be covered at granule `<g>`; pad the frame or move it | error | 8 link | 24.3 | row |
