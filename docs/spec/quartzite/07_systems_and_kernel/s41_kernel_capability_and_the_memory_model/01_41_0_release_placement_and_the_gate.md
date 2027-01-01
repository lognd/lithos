# 41.0 Tier placement and the gate

Status: current

| Tier | Content |
| --- | --- |
| v0 | **Reservations only** (41.12): the schema skeletons, effect slots, ordering tags and barrier nodes in LIR, address-space and pointer-kind slots, the grammar positions (parsed and typed, refused), the registry entries and report section names. Zero kernel acceptance. |
| v0.5 | (**Foreign C in a firmware program**, 41.10a, is v0 by decision N14-Q217.) **The MCU memory-model subset** (41.5), live in every single-core profile (and in a multi-core one that states its lowering): `lockfree`, marked access, acquire and release, the barrier set, RMW ordering variants, lowering to a compiler barrier on single-core AVR and Cortex-M4 (stated by the profile as `ordering_lowering: compiler_barrier`); on a profile with more than one core it is refused (`Q29105 ordering_no_hw_lowering`) unless the profile states a hardware ordering lowering fact (41.5). With its normative text and litmus slice. |
| v1 | In this order: (1) the systems profile (37), with the kernel gate still closed; (2) **target A**, a Quartzite module inside the C Linux kernel (41.2 to 41.11 with x86-64 and arm64 as foreign-kernel targets), with the SMP fence tables of 41.5; (3) **target B**, a Quartzite-native kernel (page tables, entry code, the scheduler with best-effort threads, the module loader as domains, a QEMU virt board). |

`#![profile(kernel)]` is a module kind above `systems`: it includes 37.2 (a) to (j) and opens 41.2 to 41.11, chosen per module like `systems` (37.2). In a module without the profile every construct of 41.2 to 41.11 parses and is refused by the stage's gate, `Q10001 tier_construct_not_in_tier: <construct> (41.x) needs #![profile(kernel)]` (the same code as `spawn` in firmware, 39), and before its tier by `<construct> (41.x) is not in tier v0.5; added in v1`. The v0.5 subset needs no profile. Firmware without `lockfree` emits only `plain`, `locked` and `device` tags in LIR (41.12) and is lowered exactly as before.
