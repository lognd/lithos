# 06_diagnostics

Status: current

Section 32, the catalogue of every quartzite code: number, slug, message, severity, layer, owning section and conformance card, one table per compiler stage. The intro states the numbering, severity and card rules, the codes quartzite emits for another owner (cuprite, fluorite, the judge `T` block), the kernel and test-runner codes it cites, and the retired numbers. The stage tables define every quartzite code (CODES.md is the register of record and no count is printed here); 3 are lints, and a row whose Severity names a later tier is emitted from that tier. Each row cites the section that owns its rule, so this group is an index into every other group.

## Sections

| Section | Title | File | What it settles |
|---|---|---|---|
| 32 | Error codes | [s32_error_codes/](s32_error_codes/00_intro_and_rules.md) | the one catalogue of every `Q` code; numbering and stability (CANON K30), severity classes, layers, conformance cases, codes emitted in a role, retired numbers |

## Codes by stage

| Stage | What it checks | File | Codes | Families in use (two digits after the stage) |
|---|---|---|---|---|
| 0 | profile, artifacts, channels, entry, routing and EXTI, pins and electrical, sequences, clock reachability, errata and facts, decisions, release gates | [01_stage_0.md](s32_error_codes/01_stage_0.md) | 98 | 00 08 12 21 33 35 42 61 70 71 72 81 |
| 1 | tiers, literals, precedence and parse, retired spellings, attributes, try/orelse/catch, policy levels, waiver review, ladder results and grammar, probes, mutation, lints | [02_stage_1.md](s32_error_codes/02_stage_1.md) | 79 | 00 01 02 03 04 58 72 81 82 99 |
| 2 | types, units, layout, storage, stores, ints, units, rounding, intervals, floats, filters, bits, pipes, dispatch, LTI, timers, require claims, derived models, filter words, controller state, engine, modules, policy reuse, stored ranges, pointers, untrusted data, systems, ordering, extern | [03_stage_2/](s32_error_codes/03_stage_2/00_stage_2.md) | 180 | 00 01 03 13 22 35 48 50 51 52 53 54 55 56 57 58 59 60 61 62 63 64 65 66 67 70 72 73 80 85 90 91 92 99 |
| 3 | contexts, route ownership, stream layout, storage rate, clocks and rails, sources and the watchdog peripheral, commit groups, effects, locks and ports, loops and await, watchdog, priorities and modes, response time, timing, restart, data age and rates, facts, decisions, supervision, recursion, systems | [04_stage_3/](s32_error_codes/04_stage_3/00_stage_3.md) | 232 | 00 11 13 22 31 33 34 36 40 41 42 43 44 45 46 47 48 71 72 80 90 91 |
| 4 | linearity, snapshots, resources and claims, typestate, DMA buffers, level tasks, shared refinement, release relation, age, noreturn, zero divisor, unconsumed values, dispatch, decisions, unreachable, secrets and fault injection, MMU, RCU, intrusive | [05_stage_4.md](s32_error_codes/05_stage_4.md) | 81 | 00 12 30 31 32 33 41 42 43 48 52 53 58 59 72 81 85 90 91 92 |
| 5 | register access, field ownership, proto conformance, layout writes, protected and write_once fields, image lock | [06_stage_5.md](s32_error_codes/06_stage_5.md) | 25 | 10 11 12 13 20 |
| 6 | lowered width, frame and panic-site budgets | [07_stage_6.md](s32_error_codes/07_stage_6.md) | 3 | 51 80 82 |
| 7 | (C emission; owns no codes) | -- | 0 | -- |
| 8 | vector table and boot handoff, placement and regions, size and overlay, baseline, MPU | [08_stage_8.md](s32_error_codes/08_stage_8.md) | 16 | 21 80 81 83 90 |
| 9 | protected windows in the binary, final response time and WCET, stack bound | [09_stage_9.md](s32_error_codes/09_stage_9.md) | 5 | 20 45 80 |

## Read order

Read the intro first, then the stage you are debugging. To find a code from a concept, search a stage table for the owning section in the Sec column. Stages 2 and 3 are the large ones (more than half of the codes). Kernel-profile codes (`Q29nnn`, `Q34nnn` kernel rows, `Q39nnn`, `Q49nnn`) belong to sections 37, 40 and 41 in [07_systems_and_kernel/](../07_systems_and_kernel/README.md). Conformance cards are in [cards/CARDS.md](../cards/CARDS.md).
