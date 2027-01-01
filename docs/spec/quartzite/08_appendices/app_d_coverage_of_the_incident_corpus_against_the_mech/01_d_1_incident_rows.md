# D.1 Incident rows

Status: current

Up: [08 Appendices](../README.md). Prev: [Appendix D](00_intro.md). Next: [D.2 Mined classes](02_d_2_mined_classes_from_the_evidence_pass.md).

Rows are the firsthand bug-class catalog (postmortems, advisories, standards rationale; sources in [Appendix C](../app_c_external_references/00_appendix_c_external_references.md); where a source there is graded [R], the row's evidence is the mechanism it names, not the source). Status: **C** covered by a rule that makes the bug unwritable or a compile error; **P** partially covered (a typed outcome or a reported quantity, not a proof); **R** runtime-only by nature (the language forces the check to exist, not to be right); **O** out of scope (process, physics, silicon). Numbers are the `[I-nn]` references used in the cards.

| # | Class | Incident / source | Quartzite | Status |
| --- | --- | --- | --- | --- |
| **Numeric** | | | | |
| 1 | unsigned wrap in size/alloc arithmetic | BadAlloc CVE-2021-22156 | exact arithmetic, store modes, no `as` (3) | C |
| 2 | signed overflow as UB | Dietz et al. | no UB; exact or named mode (3) | C |
| 3 | narrowing float to int | Ariane 5 | `.to(T, rounding, range)` from a finite class only (9, B23.3) | C |
| 4 | fixed-point truncation drift | Patriot | time in ticks; `.err` tracked; `R25009 fixed_precision_lost` (8, B8.4) | C |
| 5 | unit confusion | Mars Climate Orbiter | quantities everywhere (7, B7.1) | C |
| 6 | signed/unsigned mixing, sign extension | Ripple20; INT31-C | intervals, no implicit sign conversion (3, 4) | C |
| 7 | counter wrap defeats a check | Therac-25 Class3 | `+=` traps or needs a mode; `bool` for checks (B3.6) | C |
| 8 | shift/divide UB | INT33-C, INT34-C | shift bounds, `Q45301 divisor_may_be_zero` (3, B3.1, B3.4) | C |
| 9 | float equality / NaN | FLP rules; Marlin | `R25506 float_equality`; finite `f32` class (9, B9.1) | C |
| 10 | platform-dependent `int` width | AVR 16-bit int | fixed-width and interval types only (3) | C |
| 11 | endianness/alignment of wire structs | EXP36-C; Ripple20 | wire ints, `parse`, no struct casts (4, B4.1, B4.4) | C |
| 12 | uninitialized value | EXP33-C | definite assignment; `undefined` only on plain-bit (2.1, 29) | C |
| **Time** | | | | |
| 13 | tick counter rollover | Arduino `millis()` | `Instant` wrapping, `before/after` (13, B13.4) | C |
| 14 | signed uptime overflow | FAA AD 2015-09-07 (787) | 64-bit monotonic clock or wrapping narrow (B13.5) | C |
| 15 | fixed-uptime reboot | EASA AD 2017-0129 (A350) | as 14 | C |
| 16 | clock drift in dead reckoning | Patriot | `.ferr` bounded; physical drift is a declared tolerance | P |
| 17 | leap second / negative duration | Cloudflare 2017 | durations come only from the monotonic `Instant`; `Wall` and `WallDelta` from v0.5, and in v0 an RTC is counted `unsafe mmio` (13.1, decision [33.57](../../05_build_policy_and_semantics/s33_decision_index.md)) | C |
| 18 | calendar logic loop | Zune 2008 | std calendar over `Wall` (v0.5); `Q34203 loop_unbounded_in_budgeted` on the unbounded loop | P |
| 19 | epoch/week rollover | GPS week | `Wall.sync` carries the epoch and its offset as a `+/-` bound (v0.5, decision 33.57) | P |
| 20 | timer compare set in the past | avr-libc pattern | `arm_at`/`arm_in` sequence (13.1) | C |
| 21 | deadline miss | Toyota | RTA `Q34501 rta_deadline_miss` on declared budgets; WCET `Q94502 budget_wcet_exceeded` measured in v0, static on Cortex-M0+, M3 and M4 from v0.5 (21.3) | C |
| **Memory** | | | | |
| 22 | stack overflow | Toyota | stack bound `Q98001 stack_bound_exceeded`, no recursion (24.3) | C |
| 23 | stack/`.bss` collision | Toyota; Tock | generated layout, guard region or canary (24) | C |
| 24 | buffer overflow, unchecked length | Ripple20; FreeRTOS+TCP | bounded slices, `parse`, `Untrusted` (4, 26) | C |
| 25 | use-after-free / double free | Amnesia:33 | linear ownership, no heap (19, 24) | C |
| 26 | heap fragmentation | Power of 10 | no heap; pools `?T` (24.2) | C |
| 27 | dangling pointer to stack in DMA | Linux DMA API | `Q43204 dma_buffer_in_stack_frame` DMA buffers never in a frame (19.1, B19.2) | C |
| 28 | leaked resource on error path | CERT FIO/MEM | linearity `Q43007 handle_not_given_back`, `errdefer` (19) | C |
| 29 | null/zero-address deref | CVE-2009-1897 | no null; `?&T` (24.1) | C |
| 30 | padding leak / aliasing | DCL39-C | layouts, no padding without `#[align]` (4, 24) | C |
| 31 | DMA cache incoherency | Linux DMA API | `#[place(dma)]`, fences at ownership transfer (B19.5) | C |
| 32 | unaligned access | EXP36-C | typed loads lowered to accepted access sequences; `parse` byte loads (24.1) | C |
| **Concurrency** | | | | |
| 33 | data race on shared variable | Toyota; Therac-25 | `shared` + `lock`, rule 11 (20, 21, B20.1) | C |
| 34 | torn multi-byte read | avr-libc ATOMIC_BLOCK | `via(TEMP)` sequences, atomic-width lowering (17, B17.3) | C |
| 35 | non-atomic RMW on I/O | avr-libc FAQ | owner-aware lowering (B17.1) | C |
| 36 | priority inversion | Mars Pathfinder | SRP ceilings (B21.8) | C |
| 37 | deadlock / lock order | Power of 10 | `lock` deadlock-free; `hold` ordered `Q34106 hold_order_violated` (21.2) | C |
| 38 | blocking in ISR | FreeRTOS FromISR rules | `waits` effect refused (B15.1) | C |
| 39 | interrupt priority misconfig | FreeRTOS Cortex-M docs | no numbers; derived; effects (B20.5) | C |
| 40 | forgotten flag clear (storm) | reference manuals; betaflight@b242fc10 | flag discipline over the enabled set (its observed members, B20.10), `enables or_of(..)`, `Q43302 handler_returns_flag_set` (20.2, B20.9) | C (given the profile's `enables` fact; its absence is `Q07106 fact_enables_set_missing`) |
| 41 | lost wake-up before sleep | avr-libc sleep | `sleep_until` atomic (B21.9) | C |
| 42 | unbounded ISR / reentrancy | Barr standard | handler `budget` mandatory; `stateful` effect (20.2, 15.1) | C |
| 43 | `volatile` misuse / miscompiled | Eide and Regehr | no `volatile`; register types (17.1) | C |
| **Hardware configuration** | | | | |
| 44 | wrong register/bit value | RP2040 errata | layouts from profiles, enums, reserved encodings `Q51008 reg_reserved_encoding` (6, 17) | C |
| 45 | peripheral used before clock | typestate book | `Spi[Clocked]` `Q33101 handle_unclocked_access` (19) | C |
| 46 | pin conflict / double ownership | Rust HAL pins | linear pins, `Q43001 claimed_twice`, pin-function table `Q03501 pin_role_unavailable` (5, 16) | C |
| 47 | clock tree misconfig, wait states | ST RM0090 | `Q06105 clock_flash_wait_states` clock solve incl. flash latency (B11.3) | C |
| 48 | unsafe pin state at reset | datasheet-level | `initial` mandatory, glitch-free order (B5.3) | C |
| 49 | missing dead time | motor-drive practice | `ch1_pair(dead_time:)` checked against the gate net (B5.5) | C |
| 50 | fuses misprogrammed | ATmega32U4 | `fuses { }` checked against the part's fuse table (16.1), and `Q07008 fuses_remove_debug_unacked` only for a reset pin bound as a GPIO on a high-voltage-only part (B16.5), so a value that removes every low-voltage programming path is accepted unasked | P |
| 51 | peripheral state-machine misuse | HAL typestate | `requires` on fields `Q51010 reg_field_requires_unmet`, typestates (B17.4) | C |
| **Power and reset** | | | | |
| 52 | brown-out corruption | littlefs notes | transactional store inside the rated range, nothing below it (25); a `fuses { bod: }` level where the board exports `brownout`, printed (12.1, 12.7, 27) | P |
| 53 | retained state trusted after reset | 787/A350 ADs | `Retained<T>` validated; entry state (19.1) | C |
| 54 | peripheral state across sleep | vendor errata | `Q33105 power_transition_live_handle`, `survives(mode)` (decision [33.9](../../05_build_policy_and_semantics/s33_decision_index.md)) | P |
| 55 | battery drain from a wake source | (unsourced) | sleep table checks; leakage reported, not proved (31) | P |
| **Protocols** | | | | |
| 56 | parser trusts length fields | Ripple20; Urgent/11 | `parse` with `where`, `Untrusted` (4, 26) | C |
| 57 | bus hang, no timeout | Linux I2C recovery | every transaction bounded; recovery sequence (12.3) | C |
| 58 | unauthenticated bus messages | Jeep | `Unverified<T>` until `verify`; protocol design is out of scope | P |
| 59 | protocol state machine gaps | Therac-25 | exhaustive `match`, typestates (23, 35.2) | C |
| 60 | TCP/IP memory-safety class | Amnesia:33; Urgent/11 | as 24-25 | C |
| **Persistent storage** | | | | |
| 61 | torn write on power loss | littlefs | transactional `store()` (25; a core that stops inside its rated range, else row 52) | C |
| 62 | wear-out | littlefs | `eeprom_writes` budget, `Q32201 storage_write_rate_over_budget` (B25.2) | C |
| 63 | schema version mismatch | OTA docs | `version n compat ..`, `migrate` (25) | C |
| 64 | failed OTA bricks device | ESP-IDF rollback | image slots, boot confirm (25) | C |
| **Safety and supervision** | | | | |
| 65 | watchdog fed from the wrong place | Toyota; Ganssle | the alive bounds of the `watchdog` line, manual kick refused (21.4, B21.5) | C |
| 66 | thermal runaway | Marlin; Klipper | `rails`, heater `requires` a fault-detecting sensor (B12.2) | C |
| 67 | MINTEMP/MAXTEMP missing | Marlin | `Clipped` outcome must be matched (B12.2) | C |
| 68 | single-sensor trust | Qantas 72; MPL | redundancy is a declaration the board can `requires`; plausibility is runtime | P |
| 69 | unhandled error kills the unit | Ariane 5 | per-task `on .fault`, typed outcomes (23, B23.3) | C |
| 70 | ignored return value | ERR33-C | `Q45801 fallible_unconsumed` unconsumed fallible value (23.1) | C |
| 71 | lost-link failsafe absent | ArduPilot docs | a `Stale`/`Timeout` outcome on every link read must be handled; the failsafe action is the program's | P |
| 72 | reuse without hardware interlock | Therac-25; Ariane 5 | assumptions are named and listed; not preventable | O |
| 73 | SEU / bit flip | soft errors | fault vectors, `Retained<T>` CRC; not preventable | O |
| **Security** | | | | |
| 74 | debug port open / bypass | nRF52 APPROTECT | debug policy declared for `release` (26); the silicon bug is O | P |
| 75 | TOCTOU on shared buffer | CERT | validated values are copies; `UserSlice` re-reads are untrusted (26, B21.2) | C |
| 76 | timing side channel in compare | Hale | `secret`, `ct_eq`, verified on the binary (B26.2) | C |
| 77 | secrets not zeroed | MSC06-C | wipe emitted and verified (26) | C |
| 78 | rollback to vulnerable image | ESP32 anti-rollback | monotonic version in the signing policy (25) | C |
| 79 | hardcoded keys | Jeep | `Q28503 secret_literal_in_source` secret literal (26) | C |
| **Build and toolchain** | | | | |
| 80 | optimizer removes a check as UB | CVE-2009-1897 | no UB (0.1) | C |
| 81 | dead-store elimination on secrets | MSC06-C | as 77 | C |
| 82 | `assert` compiled out | Barr; RIOT | no `NDEBUG`; variants add, never remove (27.2, B15.2) | C |
| 83 | LTO/gc-sections drops an ISR or init | RIOT@60ee8cd5 | generated startup and vector table are roots (20.3) | C |
| 84 | linker layout errors | startup pitfalls | generated script, `init` entries, `Q88001 placement_no_region` and `Q88002 placement_region_overlap` (24.2) | C |
| 85 | ABI mismatch across images | Barr | shared layout digest `Q82103 image_layout_digest_mismatch` (24.2) | C |
| 86 | behavior differs by optimization level | Eide and Regehr | no UB; stage 9 verifies on the binary (29) | C |
| 87 | unsafe compiler flags | MISRA/Barr | no flag surface; `#[fast_math]` per item, counted (27.2) | C |

Tally: 74 C, 11 P, 0 R, 2 O over 87 rows (row 40 counted C, conditional on the profile fact it names). The partials cluster where the bug is physics or policy rather than code: clock drift, calendar and epoch handling, brown-out, sleep state and leakage, bus authentication, sensor plausibility, failsafe choice, debug-port silicon. Each has a typed outcome, a required declaration or a printed quantity, which is the honest ceiling for a language; none detects every instance (a store below the core's rated range can be silently wrong, 25). Row 21 (deadline miss) is C only with 21.3's terms for suspension and flash stalls. Rows 21 and 22 rest on measured budgets in v0 (the A5 residual of the release relation is retired at `twin`, grade `estimated`) and on static worst-case execution time on Cortex-M0+, M3 and M4 from v0.5 (0.5, 39); the stack bound of row 22 is static in every tier (24.3).
