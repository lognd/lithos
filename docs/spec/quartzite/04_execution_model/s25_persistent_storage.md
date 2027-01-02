# 25. Persistent storage

Status: current

Since 1.0: [15. Start and memory](../1.0/15_start_and_memory.md) and [15a. How the store keeps its promise](../1.0/15a_the_store.md) go before this text.

- EEPROM, flash settings pages and backup registers are raw storage; a record is a `layout` with a `verify` (checksum or CRC) and a **version tag**: `layout Settings: le version 3 compat backward { .. }`. Loading is `try eeprom.parse(Settings)`: a typed value or `error.Corrupt | error.Version(found)`. Constrained fields (`int<1..=200>`, `nonzero`, enums) are checked by the parse. A `compat backward` layout must provide `migrate(from: 2)`; its absence is `Q22201 storage_layout_migration_missing`. The migration is written in the layout body after the fields, at least the clause `migrate(from: n-1)` for a layout at version `n`, and one per further earlier version it reads; it reads exactly `n` and the `from:` versions, a record of any other version parses as `error.Version(found)`, and each clause maps straight to version `n` (decision N14-L725): `migrate(from: 2) { gain: old.gain, offset: 0mV }`, where `old` names the version-2 record and the braces give every field of the current version (decision N14-Q168). [I-63]
- Writing is whole-record and **transactional**: `settings.store()` writes a new copy carrying a generation counter one above the current record's (`u32`, compared modulo 2^32; the copy read is the valid copy `g` such that no valid copy holds `g + 1` (mod 2^32); the valid generations of one record must be consecutive mod 2^32, and any other set parses as `error.Corrupt` (decision N14-L725)), then verifies it; `parse` returns the valid copy with the newer generation, and the old copy is not written again (two-slot or journal, written on the layout, `layout Settings: le version 3 store two_slot { .. }` or `store journal`: the two differ in wear and RAM, and the `addrspace`'s write granularity and erase size only decide which are legal, so a layout with both legal and neither written is `Q27210 decision_store_strategy_missing`: `settings: two_slot and journal are both legal on eeprom; write store two_slot or store journal`), so a power loss that stops the core while it runs inside its rated range leaves at least one valid record and the choice between two is determined. A record declared with `at <range>` (a `calibration` region, 25.1) keeps every copy inside that range: both slots of `two_slot`, the whole journal, every page `switch page_flip` writes (in the 25.1 example the profile range `flash.cal_page` spans the pages it switches between). A range that cannot hold them is `Q88003 region_capacity_exceeded` (24.1a; the copies are the items), so an overwrite of the whole range leaves no copy (lithos 11.6, One erase, in one place). Every field has a value because the type has no uninitialized state. Writes are counted against `budget { eeprom_writes: }`. [I-61, I-62]
- A supply sag during a write is met by the transactional store above only while the core stays inside its rated range at its clock until it stops (a torn or unverified copy then leaves the previous record); below that range quartzite claims nothing: a misexecuting core can damage either copy or any other record, or write a well-formed wrong record that `parse` returns as valid. Quartzite proves no supply floor for a programming sequence: keeping the core in range is the author's choice of a `fuses { bod: }` level (compared with no voltage, 12.1) or an external supervisor. [I-52]
- Values applied to hardware come from the parsed record only. Sensor calibration (section 12), `calibration` regions (25.1) and part `persist` fields read through this path.
- Every programming site is a flash-stall section in the RTA (21.3). On an `xip` space whose profile says `program requires(icache.off | invalidate after)`, `store()`, `erase()` and `image` writes emit the instruction-cache disable or invalidate around the operation (B25.3); an `unsafe` programming sequence is outside the check and counted as `unsafe`.
- Firmware images follow the same rule: an `image { app_a, app_b }` declaration with a boot-confirm protocol is the only way to write an application slot, and the bootloader profile's `confirm` sequence must be called by the new image within its declared window or the bootloader reverts. Image authentication, anti-rollback storage and settings downgrade across a revert are not specified below tier v1 (31.2.33, 31.1.34): the bootloader profile states what its bootloader checks, as A1b facts, and a `compat backward` layout written by an unconfirmed image is the program's to handle. [I-64, I-78]
- **Layout history.** `qz build --release` writes, per persistent `layout`, `calibration` region and `extern region` layout, a row `{name, version, schema_hash}` into the carry `quartzite:<program>.storage_history` (kind `StorageHistory`, role value, locked with the release by `lithos lock`). A build whose layout has a `schema_hash` different from the locked row at the same `version` is `Q22203 storage_layout_changed_same_version`; a version lower than the highest locked one is `Q22204 storage_version_regressed`; an image header version not above the locked `image_version` is `Q48519 image_version_not_increased`. The first release has no history and locks its own. `lithos check --release` of a program with persistent layouts refuses when `storage_history` exists under `derived/` and is not locked (`Q22205 storage_history_unlocked: storage_history of esc is not locked; run lithos lock quartzite:esc.storage_history and commit before tagging the next release`); the lock is made in the commit after a release and is an input of the next one. The layout-history checks are v0 (decision N14-L712); `Q48519 image_version_not_increased` ships with `image { .. }`, which is v0 (31.1.34).

## 25.1 Calibration regions

A calibration region is a persistent record of tunable parameters that is written while the product is being calibrated and read as ranged values everywhere else.

```quartzite
calibration motor_cal at flash.cal_page version 1 compat backward checksum crc32 switch page_flip on .invalid -> safe_hold {
    kp: f32 in 0.1..=5.0 from external("tuning"),  ki: f32 in 0..=200 from external("tuning"),  offset_a: A in -0.5A..=0.5A from measure(zero_current.i_a, map: |i| -i, neutral: 0A),
}
```

- Every field is ranged. Every claim that reads a calibration field is quantified over the field's declared interval: claims hold for every admissible calibration, not for the shipped set. A claim that holds only for a subset of the interval must narrow the range, or it is `Q27303 claim_cal_dependent`.
- A calibration region is a `layout` with the rules of 25: `version n`, `compat backward` with `migrate(from: m)` (`Q22201 storage_layout_migration_missing`), and a mandatory `on .invalid -> <mode> | defaults assumed(because: "..", expires: "..")` naming what the program does when the page is absent, corrupt, of an unknown version or holds a value outside a range (`Q27213 decision_cal_invalid_missing` when unwritten). `<mode>` is a program mode (20.6). Running on defaults is a counted waiver, because every per-unit claim is then unevidenced.
- A calibration field reads as its type `T` with the static interval of its range. A field may name its source, `offset_a: A in -0.5A..=0.5A from measure(zero_current.i_a, map: |i| -i, neutral: 0A);`, from which the bench planner derives a `calibrate` step (lithos 11.6); `measure(<name>)` names a `measure` step, and `measure(<capture>.<observable>)` one scalar column of a `capture` step's record, reduced to the mean of its samples over the whole record (lithos 11.6; `offset_b: A in -0.5A..=0.5A from measure(zero_current.i_b, map: |i| -i, neutral: 0A);`). A source step may read the field it sources: its band is then taken over the field's declared range. `neutral: <v>` is the value the field holds while its source step runs (lithos 11.6, Stages), so the map computes the field's whole value, never a residual. Every `from measure(..)` source writes it, and it lies inside the field's range; no default is derived from how the image uses the field, and a source without it, or with a value outside the range, is refused at `lithos bench plan` (`T50218 cal_plan_unsatisfiable`, notes `neutral_missing`, `neutral_out_of_range`). The planner orders the sourced fields in stages by what their source steps read and writes one whole record per region and stage (lithos 11.6, Unit state on a sheet; a cycle is `T50218 cal_plan_unsatisfiable`). A record is whole, so a region that mixes `from measure(..)` and `from external(..)` fields can be written by a bench sheet only after its external writer has run; where the external writer runs after the sheet, declare the two kinds of field in two regions (decision N14-L68). A region with a field that no bench step and no `from external("<who>")` clause writes is `Q27214 cal_field_unsourced` (report; error under `--release`); `from external(..)` fields are listed in the release record as `cal_external: [field]`.
- Tier: an `admit <name>: <predicate>;` over the fields and `identified` per-unit plant values are v0.5 (31.1.33); in v0 a claim is quantified over the declared box only.
- Writes go through the [section 18](../03_functions_and_profiles/s18_protected_and_timed_sequences.md) sequences of a declared protocol. The page switch is `commit at` a declared event (CANON K25; the `commit at` rule of [section 20](s20_contexts_tasks_interrupt_handlers_vectors_the_ru/)).
- A calibration *mode* (motor alignment and the like) that relaxes a safety limit is a time-boxed counted waiver, written in the mode block: `relax <claim>: <predicate> assumed(cal_relaxation, because: "..", expires: on mode_exit);` inside `mode <name> .. { .. }`. The relaxed predicate replaces the claim's predicate in that mode only, and the waiver counts against `policy { waivers }` ([section 27](../05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/)). A `relax` whose `expires:` is missing or anything other than `on mode_exit` is `Q17204 cal_relaxation_unexpired`: a dated expiry would let the relaxation outlive the mode. Evidence: [A] ODrive@a6587f8 (overcurrent during motor calibration; the fix ignored the current limit during calibration with no bound on when that ends).
- Tier: the binding of the calibration protocol to XCP/A2L is v1; v0 and v0.5 write calibration through the declared protocol's sequences only.

## 25.2 Mirrored and ECC storage, external regions, retained time

- `static x: T mirrored(complement)` keeps a complement copy of `x`. Every read compares the two copies; a mismatch is a generated panic source (kind 2, 23.2) with cause `.mirror_fault(x)`, routed to the reading context's `on .fault` and counted as a premise site (23.2). The store writes both copies inside one critical section at the ceiling of every context that reads or writes `x`, and every read loads and compares both copies inside the same section, so a preempting context never sees a torn pair (decision N14-L725).
- `ecc` is a store qualifier written after the type, like `mirrored` (`static hist: [64]A ecc = .zero;`), and applies to the placement of that state. It requires the profile to declare ECC RAM, else `Q88004 ecc_unsupported`. Rationale: the mirroring of critical variables examined in the 2011 NASA NESC assessment of the Toyota electronic throttle ([C] public US government report).
- Tier: `ecc` and `mirrored` placements under an MPU and with mixed-criticality partitions are v0.5; v0 places them in the single-partition memory map.
- External regions (decision Q299): data at an address fixed by another tool (a factory calibration page written by the production tester, a bootloader hand-off struct, a mailbox in `noinit` RAM) is placed in a named region declared once in a package `.qzp` file the program imports (never in the cuprite board), `extern region <name>: <space>[<addr>..<end>] owner external("<who>") { <caps> }`, the 24.1a `region_decl` with the prefix `extern` and the owner clause (`<space>` one of the part's spaces; `noinit` is a placement class, not a space), and items are placed in it by `#[place(<name>)]` (24.2). An `extern region` that overlaps the memory map or a generated section is `Q88005 region_overlap` (stage 8, family 80). A layout placed in an `extern region` is an external contract: a change to it is a breaking change.
- An `Instant` read from `Retained<T>` belongs to the epoch of the boot that wrote it ([section 13](../02_numerics_and_measurement/s13_time/); mixing epochs is `R25216 epoch_mismatch`). `.rebase(..)` of such an `Instant` across a reset epoch is `Q44802 age_across_reset`: the tick counter restarted at reset, so no conversion between the two epochs exists. An age test on retained data guards on `s.t.epoch == now().epoch` or on the supervisor log's boot count. Evidence: [A] ArduPilot@bf080274 (2026-09-10: after an in-flight watchdog reset the uptime clock restarts at 0, so an age test passed against a never-received terrain altitude).

## 25.3 Cards

**B25.1 -- the config record with unwritten fields and trusted lengths.** qmk@5c4b53a1 (2023), espressif/arduino-esp32@5d00b6eb (2021), Marlin@390f1f7c (2024), betaflight@edd5bb94, @15ec707a.

C: `eeprom_read_block(&cfg, 0, sizeof cfg); memcpy(dst, eeprom + 1, eeprom[0]); apply(cfg.backlash);`
Quartzite, naive: `let cfg = eeprom.read(Settings);` -- `R25006 check_missing`: `Settings is restricted (field cutoff: int<1..=500>); raw storage must be parsed (stage 2)`.
Quartzite, correct: `let cfg = eeprom.parse(Settings) catch Settings.defaults(); apply(cfg.backlash);`
Why: four separate shipped fixes are one rule; the parse is generated from the layout.

**B25.2 -- the counter that wore out the EEPROM.** [I-62] littlefs design notes on wear; *(mined keywords: EEPROM, wear, write count, endurance.)*

C: `eeprom_write_word(&boot_count, ++n);   // every boot; and every minute for the uptime log`
Quartzite, naive: a `static` in `eeprom` space written from a `run .. every 1min` task -- `Q32201 storage_write_rate_over_budget`: `eeprom_log written every 1min: 525 600 writes/year against wear 100k; budget eeprom_writes: 10 per hour`.
Quartzite, correct: a RAM accumulator flushed on a declared event, or a wear-levelled `journal<T, N>` from std.
Why: the write rate is a product of two facts the program states (the period and the address space's `wear`), so the overrun is arithmetic, not experience.

**B25.3 -- the instruction cache that kept the old code.** zephyr@4867c56a5 (2024-04-03: after loading an extension the CPU executed "stale code from its instruction cache" until it was invalidated), TF-M@a68b811 (2025-06-13: erasing or writing flash with ICACHE enabled sets ERRF; ICACHE must be disabled around flash operations) *(verified)*. Class N11.

C: `flash_write(slot, img, len); jump(slot);   // ICACHE still holds the old lines`

Quartzite: `image.write(slot, img)` (25) on a flash the profile marks `xip` with `program requires(icache.off | invalidate after)` -- the generated write disables the cache or invalidates after; there is no user line to forget.

Why: the same mechanism as B19.5: cache maintenance at an ownership transfer, here a flash region passing from "being programmed" to "executable".

**B25.4 -- the journal nobody chose.** *(no mined commit; rule from 25.)*

C: a settings page written in place, because the library's default was "single slot"; a power loss mid-write bricks the configuration.

Quartzite, naive: `layout Settings: le version 3 { .. }` stored on an `eeprom` where both strategies are legal -- `Q27210 decision_store_strategy_missing`: `settings: two_slot and journal are both legal on eeprom; write store two_slot or store journal (stage 2)`.

Quartzite, correct:
```quartzite
layout Settings: le version 3 store two_slot { }  // ..
```
C, correct: the same choice, in the storage library's configuration.

Why: wear, RAM and write time differ between the two; the geometry decides which are legal, the program which it wants.

**B25.5 -- the gain that held only for the shipped calibration.** *(no mined commit; rule from 25.1.)*

Quartzite, naive: `offset_a: A in -5A..=5A;` in `motor_cal` and `require i_lim: motor_cal.offset_a + i_trip <= 30A;` -- `Q27303 claim_cal_dependent`: `i_lim holds for offset_a in -5A..=2A only; narrow the range or the claim`.

Quartzite, correct: `offset_a: A in -0.5A..=0.5A;` with the same claim; expected diagnostics: none.

Why: a calibration field reads as `T` with the static interval of its range, so the claim is proved for every admissible calibration, not for the value on the bench.

Conformance cases for every code this section emits are in [cards/CARDS.md](../cards/CARDS.md).
