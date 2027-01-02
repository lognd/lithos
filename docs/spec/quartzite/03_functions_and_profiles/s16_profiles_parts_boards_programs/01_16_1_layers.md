# 16.1-16.1b Layers, presence and fact-file forms

Status: current

Since 1.0: [16. Fact files](../../1.0/16_fact_files.md) goes before this text.

## 16.1 Layers

Facts live in layers, and every fact has one owner. The test for which layer a fact belongs in: *would it change if the part number stayed the same but the board changed?* If yes it is a board fact, owned by cuprite; otherwise it is a part fact.

| Layer | Source | Holds | Changes when |
| --- | --- | --- | --- |
| **Architecture** | quartzite package fact files: `cortex_m4.qzp`, `avr8.qzp` | sequences (18), lock/sleep lowerings, `masking: threshold | source_set | global`, the `raise` sequence (21.1), `task_level: pended | tail` (20.0), `compiled_levels: ..=k` (20.2), `mpu { granule: .., overlap: priority | fault }` (24.3; the region count is the part facet's `mpu_regions: n`, and a part facet without it has no MPU; stated only for a unit that checks the firmware's own privilege level with regions reprogrammable at run time: RISC-V PMP, which binds M-mode code only through locked entries that ignore writes until reset, is not one, so such an architecture states no `mpu` (no refinement) and its part facet may state `guard: locked_entry`, one static no-access entry over the lowest granule of the stack range, programmed in S2 (24.3); without it the stack guard is the canary), `cc_support [<symbol>, ..]` (the compiler support routines a foreign object may reference, 41.10a), `atomic_width` and `atomic_rmw` (21.1), `byte_order: little | big`, `cycle_counter: dwt | none` (28.4), `nesting: hardware | software(sequence s)` (20.0), `vector_table: fixed(n) | relocatable | none`, `interrupts: none` (v1: no vector exists and every context is `background`; an arrow to a handler or a task, an `every` or `on e` run line, a `source`, and a `watchdog` line that watches a task or a handler are `Q30001 tier_context_feature_not_in_tier` naming the fact; every peripheral claim is polled, a mode this fact implies with no claim word: its `waits` operations lower to a flag read inside the caller's wait (a loop on the flag with no time base when the call has no `within`: it enters no service and needs no `tick:`; with `within t` it is `poll_until(flag, every: <the tick's resolution>) within t`, 20.4), it has no driver handler row and no driver queue, `Q07211 serial_queue_missing` does not apply, and a written `tx_queue:` is `Q30001 tier_context_feature_not_in_tier`; decision N14-Q60), `call_stack: data | hardware(depth: n)` and `frames: reentrant | static` (24.3, 31.2.31), `spin { resolution, formula }` (the delay bundle a `busy` tick runs, 20.4, v0.5), `object_attributes { cpu_arch: [..], fp_arch: [..], float_abi: [..], enum_size: [..], wchar: [..] }` (per build attribute, the list of values a linked foreign object may carry, 41.10a; an object that lacks a tag is admitted for that key only where the list holds `absent`), `exception_frame { basic, extended }` (24.3), float availability (and, where a `hard` format's square root is correctly rounded, `fpu.sqrt: ieee` with a `source`, 9), constant-time op table, exception frames, cycle model (the per-instruction table, each row with a `source` where a static bound reads it, 21.3; the build estimate reads it per LIR operation class, 27.4), vector table geometry, the `runtime` defaults | the ISA changes |
| **IP block** | fact files `usart_v2.qzp`, `tca_single.qzp` (package content, one file per vendor block revision), or the galena `regmap` carry of a soft peripheral (17.2a) | register layouts, access kinds, owners, encodings, `requires`, groups, generators/users, recovery sequences | the vendor's block revision changes, or the galena design changes |
| **Part, firmware facet** (MCU or external) | `stm32g474.qzf`, `bno055.qzf`, `w25q128.qzf` (a part's firmware facet is a `.qzf` file, lithos 10.1; architecture, IP-block and bootloader fact files are `.qzp`; one declaration grammar) | `part: <identity>` or `part: [<identity>, ..]`, the part identities the facet is for, spelled as a board carry's `parts.<name>.identity`; stage 0 binds a carry's MCU to the facet only when the entry states its identity, and a facet without it is `Q07009 hardware_absent` (decision N14-Q256); regions (24.1a) and address spaces (24.1), the sleep table (21.1), caches `cache <name> { line: n, speculative_fill: true | false, can_disable: true | false, while_disabled: [<region>, ..] }` (19.1, 20.4, 24.1a; a cache fact without `speculative_fill` reads as `true`), the MCU `revision_id { register, field, map { <raw> => <silicon_rev name>, .. } }` or `revision_id: unreadable(source: "..")` (16.2), the GPIO `input_settle: <dur>` a strap read waits (16.2), any other core and how it starts, `cores [core0, core1 { start: option(<key>) | held }]` (31.1.31), the vectors software may pend, `pend: sequence s` (20.0, 20.4), the objects usable as a time base, each `time_source: [counter(width: n), period_irq, compare(k), spin(resolution: r)] [in sleep(m)]` (20.4), `mpu_regions: n` (24.3), `guard: locked_entry` (24.3), `reset_cause: none` where the part has no cause flags (16.2), `security { enable: option(<key>) }` where the security extension is an option bit (31.2.32), interrupts with any fixed levels (20.2), clock tree with tolerances, which IP blocks at which addresses, pin alternate functions, errata (rows keyed by revisions of the `silicon_rev` set, which the cuprite part facet owns, cuprite 7.3), fuses/option bytes; for external parts: bus kinds and clocking, identity, reset options, channels, `persist`, `settle`, `rate` | the part number changes |
| **Part, electrical facet** | the cuprite part facet of the same part identity | electrical limits, `io_voltage`, current limits, pin output models (PWL), package; read through the board carry, never restated in quartzite | the part number changes |
| **Board** | the cuprite `board_netlist` carry, `use cuprite:<board>@<rev>.board_netlist as board;` | nets and net types, pin-function bindings (`u2.pb9 as i2c1.sda`), polarities, pulls and passives with tolerances, declared parasitics, rails and their enables, straps and the addresses they derive, parts mounted, `unused` lines, the `boot <part> { }` records, the board's `axis` lines, the per-port supply contract | the PCB changes |
| **Power** | the cuprite `power_modes` carry | power modes with their rail and clock states | the board's power design changes |
| **Bootloader** | `caterina.qzp` for a vendor ROM loader, else the build report of a quartzite bootloader program, which writes these facts | `leaves`, `destroys`, whether it sets the vector table base, and `expects`: what a hand-off into it requires | the bootloader changes |
| **Program** | `.qz` | policy: entry state, reset path, unused-pin mode, fuses, rates, tasks, budgets, variants | the firmware changes |

**One owner per fact.** A fact stated in two layers is `Q07003 fact_duplicated_across_layers: duplicated fact; parts own limits, boards own connections`. Part fact files are immutable per part number and shared; they are package content, hashed into `lithos.lock`, so two programs on the same part read the same facts or the lock says why not. One layer never overrides another: a board that straps a pin differently states a board fact, never a part fact. Electrical limits are cuprite part-facet facts: quartzite neither authors nor restates them, and the electrical checks over them run in cuprite (16.3). The cuprite part facet and the firmware facet of one part identity agree on the pin set and package, checked by cuprite (ERC row E13, `C51301 part_facts_differ`).

**The board is a cuprite carry.** The board netlist is cuprite source; quartzite has no board file and no net grammar of its own. A program binds exactly one board revision in its `use cuprite:<board>@<rev>.board_netlist as board;` line (one image per board revision, decision Q670), and the carry's hash is pinned in `lithos.lock`. A hand-written or imported netlist is verify-only in cuprite and exports no `board_netlist`, so no program reads it. Pin polarity (a member's `active_low`), an `off:` level (a net's `safe` clause, written or derived, which is also a `gpio.out` member's `initial`, 5.1) and pulls are board facts the program reads through the pin binding (CANON K4 footnote), fixed by the revision in the `use` line. Nets shared with a galena design (`heartbeat`, `adc_trigger`, fault lines) are cuprite nets: quartzite binds its pin and galena its `interface` pin to the same net name (CANON K4). Facts cuprite exports as other carries are read as those carries: sense chains (`SenseChain@1`, 12), driver configuration (`DriverConfig@1`), `power_modes`, `supply_event`; a program literal for one of their fields is `C53706 sense_fact_restated` or `C53710 driver_setting_restated` (CANON K3), emitted by quartzite as reader.

Other rules carried: regions and their capabilities (24.1a); presence (16.1a); the toolchain release names its shipped profile packages (architecture, IP-block and part files, each with its `qz profile conform` result), and tier v0 ships at least those that section 1 and Appendix G touch; `image { }` slots; an `image` may carry `fixed` records, part or bootloader facts the linker emits and the program never writes: `image app { fixed boot2 @ 0x0: [256]u8 = blob("boot2_w25q080") crc32; fixed fcf @ 0x400: Fcf = from fuses; }`; a record the profile computes from the link (a segment table, a length, a checksum or hash over named extents) is `fixed <name> @ <off>: <Layout> = from link(<generator>)`, a named profile generator over the linked sections (a bootloader layer whose `expects` names such a format that the image does not produce is `Q82107 image_format_unmet`, stage 8); a `fixed` record whose value is a program decision takes it from `fuses { }` (such a record holds the unlocked, unprotected value of every debug-access and boot-image-protection field, since the debug lock and boot-image protection are provisioning steps outside the image, cuprite 7.3 Provisioning, and a locking or protecting value there is `Q52003 lock_in_image`; a boot field of it (boot source, reset pin function) holds the value `board.boot` states, below (on a part whose fuses are not an option word, the reset pin function its factory value, cuprite 7.20a), and a field neither `fuses { }` nor `board.boot` gives holds the part's factory value, so `qz flash` and the bench `flash` step write those bits with the image), and a placement that overlaps one is `Q88005 region_overlap`; logical priorities encoded by the architecture; import (`qz profile import --svd --atdf --pinmux`, v0.5, CUT-L-3) gives layout only, access kinds/protection/encodings/owners are authored per IP block, disagreement is `Q07002 profile_source_disagreement` until a `.qzpatch` with `because:`; `qz profile conform PART` builds a reset-value test image for the part's IP-block maps (a galena `regmap` carry is not conformed, 17.2a); lazy instantiation (only touched peripherals are checked and emitted); errata `erratum E { affects .. summary workaround source }` with `handles(E)` (`Q07001 erratum_unhandled`); IP version mismatch at startup `Q07005 ip_version_mismatch` via the bring-up plan; pin alternate functions `pin PD0 { gpio, usart0.rxd, int0 }`, and a pin-function binding the part's table cannot carry, in the board netlist or in a claim, is `Q03501 pin_role_unavailable` (emitted when quartzite reads the board).

**Fuses and option bytes** are declared in the program (a `fixed` record taken `from fuses`, above, is written with the image by `qz flash` and the bench `flash` step; every other `fuses { }` value reaches a unit in v0 only through the vendor programmer, outside lithos's evidence, as cuprite 7.3 Provisioning states for boot bits; no bench step and not `qz flash` writes it, and cuprite 7.20a gives when, lithos 11.6): `fuses { bod: 2.7V, clock: external_crystal }` in the program, checked against the part's fuse table (a part's brown-out reset level is the key `bod`, whatever the vendor's field: AVR BODLEVEL, STM32 BOR_LEV) and, for a reset pin the board binds `as gpio.<dir>`, the part's high-voltage-only mark (`Q07008 fuses_remove_debug_unacked`, B16.5). A fuse setting the clock tree assumes (external crystal) and a `clock` declaration that disagrees is `Q07004 fuse_clock_disagreement`. A fuse or option bit whose value the board's `boot <part> { }` record states (boot source, debug port, reset pin function: a GPIO where the board binds the `boot` record's `reset:` pin `as gpio.<dir>` in a net) is read from `board.boot`, and a program literal for it is `Q07003 fact_duplicated_across_layers` (the acknowledgement `debug: hv_only assumed(..)` in `fuses { }`, B16.5, is no such literal). [I-50]
**Clock tree.** The part facet declares its clock nodes, `clock_decl := "clock" ident "{" clock_node { "," clock_node } "}"` with `clock_node := "osc" ident "(" range "," "settle:" range ")" | "pll" ident "(" "in:" ident "," "vco:" range "," "div:" set ")" | "mux" ident "[" ident { "," ident } "]" [ "glitchless" ] [ "switch" "requires" "(" expr ")" ] | "div" ident "(" "in:" ident "," set ")"`, each node with `feeds [<peripheral>.kernel, ..]`; the solve of S3 (20.0) reads only these nodes, and a peripheral clock that hangs off an undeclared node is `Q07121 fact_clock_node_missing`.

## 16.1a Presence

A hardware thing X (a peripheral, a feature, a region, a part, a net, a fabric primitive, a simulation model) is asked four questions, in order. They are the four presence questions, cited by name.

| # | Question | Decided | By | Surface | Failing it is |
| --- | --- | --- | --- | --- | --- |
| 1 `exists` | is X in the fact base of this build? | compile time, stage 0 | the layer that owns X (architecture, IP block, part, board, kit, world) | a name under `board.`, or a profile word | `Q07009 hardware_absent`, or a printed substitution (P3) |
| 2 `fitted` | is X mounted on this board revision? | compile time (the revision of the `use` line) | cuprite | the `board_netlist` carry | an `exists` failure: the name is not in the carry |
| 3 `answering` | does X identify as what the image was built for? | run time, once, in S1 or S4 (20.0) | the part's `identity` (12.3), the board's `identity`, the MCU revision id | `on .init_error`, `NoDevice | WrongDevice`, `startup.identity` (16.2) | a typed error routed by a written policy; never a default |
| 4 `ready` | is X clocked, powered, configured on this path? | compile time, per path | handle typestate (19.1) | `Spi[Clocked]`, `Rail[On]`, `Part[Ready]`, region `requires(c)` | `Q33101 handle_unclocked_access`, `Q33102 rail_off_access`, `Q33103 reg_gated_clock_not_held`, `Q33110 region_requires_unmet` |

- P1. No conditional compilation. Presence never selects source text. A build has one fact base, and code that names an X failing `exists` is refused.
- P2. There is no `has(X)` predicate. Code shared between boards takes the thing as a parameter: a module function that can work without X takes `?H` (23.1); each board's program root passes the handle or `none`; the dead arm is folded and costs nothing. A module is checked once per program that imports it (closed world, 24.2). A `variant` never changes which hardware exists (27.2); programs for different boards or parts are separate programs that share modules.
- P3. Substitution is printed. Where a guarantee has two mechanisms and the stronger one's hardware is absent (MPU guard or canary, FPU or soft float, hardware CRC or table, a non-cacheable region or `coherent: sync`), the profile names the substitute, the report prints `<guarantee> via: <mechanism> (<X> absent)`, and its cost enters the matching budget. A guarantee with no substitute is an `exists` refusal.
- P4. The refusal says five things: the name used, the layer that lacks it, the source of that fact, where it does exist when the fact base knows, and the spelling that works here: `Q07009 hardware_absent: board.opamp4: part stm32g431 has no opamp4 (source stm32g431.qzf); present on stm32g474; opamps here: opamp1, opamp2, opamp3`. A name under `board.` that the part, the board carry or the kit does not provide is `Q07009 hardware_absent`, never `R20201 name_unresolved`.
- P5. Case axes multiply, they never branch source. A claim is proved for every point of every axis it reads (`silicon_rev` in v0; `board_rev` in v0.5). The `silicon_rev` set is the cuprite part facet's (cuprite 7.3); the firmware facet keys its errata rows by it. A revision of the set that no errata row and no `clean` row names is `Q45910 errata_rev_uncovered`. A handled erratum's workaround is emitted for every revision of the set; an erratum row states `unaffected: harmless | harmful`, and `harmful` with a set that mixes affected and unaffected revisions is `Q07001 erratum_unhandled` (fix-it: exclude a revision in the cuprite board).
- P6. Run-time absence lowers the grade. A claim whose proof reads a context that a written `on .init_error -> degrade` (12.3) can leave unstarted is `proved` graded `assumed`, cause `premise: answering(<part>)`, unless the degrade path itself establishes the claim; such a claim closes no `proves <other product>` export at release without a counted waiver (27.4). The same grade applies to a claim whose proof reads a part whose run-time reads have an error arm that does not establish the claim (12.3): a part that stops answering after startup.
- P7. Waived absence is counted: `watchdog none assumed(..)` (21.4) and `startup.identity: unchecked assumed(..)` (16.2) are clause waivers.
- P8. A world is a layer. At `sim` and `twin` the fact base adds the world's models; a test whose world has no model of a resource the program takes does not run and is not a pass (`T50503 no_model`, 28.1).

| Component | When absent |
| --- | --- |
| independent watchdog | the `watchdog` line names the window watchdog, or `watchdog none assumed(..)` |
| watchdog window or early warning | `window` / `early_warning` on a watchdog whose profile lacks it is `Q07009 hardware_absent` |
| any watchdog | `watchdog none assumed(..)`: the kick predicate is still evaluated and its failure runs the panic response; the report prints `lockup reset: none`; detection-latency rows are graded `assumed` |
| brown-out detector | a `fuses { bod: }` key naming no reset level of this part's fuse or option-byte table is `Q07009 hardware_absent` |
| low-speed crystal, RTC | a `clock` or wake source naming it is `Q07009 hardware_absent` (layer board) |
| DMA | `Q03301 route_none` on the arrow, with the P4 message |
| data cache | no `coherent:` choice exists; writing one is `Q07009 hardware_absent`; `runtime { cache: }` is `Q34402 runtime_entry_unused` |
| MPU | `stack guard via: canary (mpu absent)`, or `bound only (no check point)` where the program has no check point (24.3) |
| FPU | soft float under `budget { softfloat: n }`; the `fpu` effect is never set |
| cycle counter | `runtime { measure_timer: }` in test builds (28.4) |
| priority threshold register | `masking: source_set` lowering (21.1) |
| a spare timer for the monitor | `Q07009 hardware_absent`, fix-it `budget_timer: none assumed(..)` (20.4) |
| debug or trace port | an `instrument:` item naming it is `Q07009 hardware_absent` |
| second core | a context naming it is `Q07009 hardware_absent` |
| a part in an `any_of` slot whose members do not share one firmware facet | `Q07009 hardware_absent` (layer board), listing the members (12.3) |
| fabric not yet configured | a `regmap`-carry peripheral is `Ready` only after the board's `fabric_done` net (17.2a) |

**Modules in v0 (decision N14-Q177).** One file is one module and every item is public. `pub`, `pub use`, nested `mod` and a variant-gated `use` are v0.5; their codes `Q26702 private_item_used`, `Q26705 private_reexported` and `Q26706 variant_gated_name_used` are v0.5 with them. `Q26701 package_cycle`, `Q26703 import_shadowed` and `Q26704 init_order_cycle` apply to files in v0.

## 16.1b Fact-file forms

Decisions N14-Q244 to N14-Q246, N14-Q253 to N14-Q255. A `.qzp` or `.qzf` file is read by the shared grammar with the profile heads (`addrspace`, `region`, `peripheral`, `register`, `group`, `sequence`, `search`, `mode`, `bus`, `channel`, `erratum`); every other fact is a top-level entry `key: value;` or a top-level record `key { .. }`, so a new fact is a schema row and never a head word. Where 16.1 prints a fact as `cache <name> { .. }`, `clock <ident> { .. }` or `pin <name> { .. }`, the file form is one entry of the record `caches`, `clock_solved` (in v0, below) or `pins`: the registry holds no head `cache`, `clock` or `pin`. A fact file opens no other file; the fact base of a build is the set of files the manifest's packages give it, and a name is resolved across them. Three kinds of file, told apart by their first entry:

| First entry | File | Holds |
| --- | --- | --- |
| `arch: <name>;` | architecture, `.qzp` | the architecture facts of 16.1 as entries; the core vectors; the core's own peripherals |
| `block: <NAME>;` | IP block, `.qzp`, one per vendor block revision | `register` rows (17.1), `group`s (17.2), `sequence`s (18), `search` lines, the `divide` record |
| any other | part firmware facet, `.qzf` | the part facts of 16.1 |

**The fact set of a program (decision N14-Q263).** The fact packages of a workspace are the `[dependencies]` packages (lithos 10.2) whose `[package] products` holds `quartzite`. No package name is reserved, and a fact file is found by its content, never by its file name or its directory. A program's fact set is, in this order: (1) the architecture file; (2) the block file of each `peripheral` row of the architecture file, in row order; (3) the facet of the MCU its board carry names, the one `.qzf` whose `part:` entry states that identity (N14-Q256); (4) the block file of each `peripheral` row of that facet, in row order. The block file of a row is the one file whose first entry is `block: <NAME>;` for the block the row names; it enters the set once, at its first naming. A fact file of those packages that no step names is not read. v0 selects no architecture: the fact packages of a workspace hold one architecture file, and a second is `Q07003 fact_duplicated_across_layers`, as two files that state one block or one part identity are; an MCU identity no facet states, or a block no file states, is `Q07009 hardware_absent`. Stated cost: a facet does not name its architecture, so two programs on two architectures do not share a workspace in v0. The order is that of the `facts` list of a from-source case (29.5.7), so a build from a workspace and a case over the same files read one fact base.

**Architecture file.** Fixture values (cuprite 7.3b, Fixture values): no number below is a vendor claim.

```qzp
arch: cortex_m4;                    // the subject, one per file
isa: thumbv7em;                     // the `arch` of Obj@1 and of the region table (29.5.2)
byte_order: little;
masking: threshold;
task_level: pended;
nesting: hardware;
atomic_width: 32;
cycle_counter: dwt;
extent_align: 4;                    // LK8
fn_addr: thumb_bit;                 // 29.5.1 Data
entry_return: 0xFFFF_FFF9;          // 29.5.1 LI9; UNVERIFIED against the Arm manual
vector_table: relocatable;
vector_base: scb.VTOR;              // written in S2 when `runtime { vectors: }` is entered
instructions { muls: { cycles: 1 }, sdiv: { cycles: 2..=12 }, udiv: { cycles: 2..=12 }, smull: { cycles: 1 }, smlal: { cycles: 1 } }   // fixture values, not verified against the Arm manual
level { bits: 8, top: 0 }           // a level register field is 8 bits wide; level 0 is the most urgent
idle { wfi: wait, loop: spin }      // the `idle:` words this architecture admits and the startup idle of each (29.5.5)
exception_frame { basic: 32, extended: 104 }
vectors {
    reset: { word: 1 },
    hard_fault: { word: 3 },
    pendsv: { word: 14, level: scb.SHPR3.PRI_14, pend: scb.pend_pendsv },
}
peripheral scb: SCB @ 0xE000_ED00 { }
```

`instructions { <row>: { cycles: <n> | <lo>..=<hi> } }` (decision N14-Q287) states the multiply and divide rows of the `mc` table (29.5.7) the core has, each with its cycle row (21.3): a divide's count is a band, and the worst-case side takes its upper end. The backend selects these instructions by the row and tests no `isa` name; a unit that multiplies or divides on an architecture without the row is `Q07009 hardware_absent`, naming the row. No soft-divide helper unit is built. `smull` and `smlal` (the signed 32 by 32 to 64 bit multiply and multiply-accumulate) are the rows of a two-word accumulation (29.5; decision N14-Q297); a body that needs one on an architecture without them is `Q07009 hardware_absent`, naming the row.

`vectors` is the interrupt table. An entry is `<source>: { word: n [, level: <field>] [, enable: <field>] [, pend: <peripheral>.<sequence>] }`: `word` is the index of the slot in the `vectors` item of the image (word 0 is the stack pointer word, 29.5.5); `level` is the register field that holds the vector's level and `enable` the field that unmasks it, each written `<peripheral>.<REGISTER>.<FIELD>`; `pend` marks a vector software may pend (16.1 `pend: sequence s`) and names the sequence that pends it. A vector with no `level` has a fixed level and one with no `enable` is never masked by source. `board.spare(n)` is the entry `spare(n)` of the part file. The architecture file and the part file each hold one `vectors` record and a source is stated in one of them (`Q07003 fact_duplicated_across_layers`). The value a level field holds for the derived level `k` (0 the most urgent) is `k` shifted left by `level.bits` minus the part's `priority_bits`; a program with more levels than `2^priority_bits` is `Q34406 priority_levels_exhausted`.

**IP-block file.** The name after `block:` is the type a `peripheral` row names. A register offset is from the peripheral's base. Inside a sequence a parameter that names a peripheral gives its registers (`t.ARR`); the first parameter of a sequence a part file or the runtime calls is the peripheral.

```qzp
block: TIM_BASIC;
register CR1 @ 0x00: Cr1 { CEN: bool rw, _: u31 };
register DIER @ 0x0C: Dier { UIE: bool rw, _: u31 };
register SR @ 0x10: Sr { UIF: bool w0c, _: u31 };
register PSC @ 0x28: u32 rw;
register ARR @ 0x2C: u32 rw;
search period objective [min_error, min(psc), lexicographic];
sequence start_periodic(t, psc, arr) { steps { t.PSC = psc; t.ARR = arr; t.CR1.URS = true; t.EGR.UG = true; t.SR.UIF = false; t.DIER.UIE = true; t.CR1.CEN = true; } }
sequence clear_update(t) { steps { t.SR.UIF = false; } }
```

A register row with a braced layout ends with `;` at file level.

**Register reset value (decision N14-L524).** A register row of an IP-block file may state the vendor reset value of the whole register as the `= <value>` of the shared register row (17.1, decision N14-L351): after the layout, `register CR @ 0x00: Cr { .. } = 0x0000_0500;`, or after the access kind of a register that is one scalar, `register ARR @ 0x2C: u32 rw = 0x0000_FFFF;`. `<value>` is an unsigned integer literal (`_` allowed, no sign); its width is the declared size of the register's layout or scalar type (the `u8`, `u16` or `u32` backing type). A wider one, a sign, or a second `=` on one row is `Q07010 reset_value_invalid` (one per row). The spelling is the `=` of the shared row and not a new head word `reset`, so the registry gains no keyword; the field-level `= v` of 17.1 inside a layout is not read in a fact file in v0. A row with no `=` states no reset value, and no reset value is then known: a model that reads the register before any write ends the run `incomplete(unmodelled_access)` and never reads zero. A bit of the register is known only after a write that covers it, and any read that includes an unknown bit ends `incomplete(unmodelled_access)`. A register with no stated reset value has no `..reset` (17.1): `Q51012 reg_reset_unknown`. A reset value is a fact like any other fact of the file: it carries the verified or not verified marking of its source (the `verified:` key of the fact slot of the row; a trailing comment is not read, and a row with `= v` and no `verified:` key is not verified), and a model built from it is never evidence of it (28.4, posture assumption A1a); the fixture values of the `.qzp` files in `examples/` and the corpus are not a vendor claim. The hardware-set bit (`HSIRDY`, `PLLRDY`: `ro` fields that the hardware sets) has no behaviour in a fact file in v0: a ready or settle behaviour is not specified, so a startup wait on such a flag in the register-file world never sees it set and ends the run in a trap or `incomplete`, never as if the flag came true, which is the intended failure. The parser and the fixture completion are a separate ticket (V1a of the simulation plan); the meaning of an absent `=` follows the declaring file (decision N14-L570).

`divide { <param>: { field: <REGISTER>.<FIELD>, by: [d0, d1, ..] } }` (decision N14-Q254) states a divider a sequence parameter selects: the value `v` a generated service passes as `<param>` is written to that field and divides the peripheral's `kernel:` clock by `by[v]`; `by` has one entry per value of the field, so its length is `2^width`, and a value with no divider of its own repeats the divider the vendor states for it. A service picks only values whose entry it reads here: a watchdog's `start(w, prescaler, reload)` gets the counter clock `f / by[prescaler]`, `f` the kernel clock band, and with it the kick window of 21.4. A block whose sequence takes a divider parameter and holds no `divide` entry for it is `Q07009 hardware_absent` at the `runtime` entry that needs the window. The G474 watchdog:

```qzp
divide { prescaler: { field: PR.PR, by: [4, 8, 16, 32, 64, 128, 256, 256] } }   // ST RM0440 Rev 9 35.4.2
```

A fact sequence may carry `settle(n, clock: sysclk)` after its parameters (18; decision N14-Q253): the caller does not run the next step of its plan until at least `n` cycles of the core clock have passed after the sequence's last step. Generated code writes it as a counted loop of `n` turns (each turn takes at least one cycle). Another `clock:` in a fact file is not in toolchain 0.1's first slices.

The sequences a generated service calls have fixed names and parameter lists per capability; the v0 list:

| Capability | Sequence | Called |
| --- | --- | --- |
| `time_source: [.., period_irq]` | `start_periodic(t, psc, arr)`, `clear_update(t)` | S4; first step of the tick or expiry entry |
| `time_source: [counter(..), ..]` used as `budget_timer` | `arm(t, counts)`, `disarm(t)` | the dispatcher, around a context's entry (20.4) |
| a watchdog | `start(w, prescaler, reload)`, `kick(w)`, and a `divide` entry for `prescaler` | the end of S4; the kick (21.4) |
| a GPIO port | `mode_output(p, bit)`, `mode_analog(p, bit)`, `set(p, bit)`, `clear(p, bit)` | S4 pin init; `Output.set` |
| the clock block | `enable(r, field)` | S3 and S4, before the first access of a gated peripheral |
| a `clock_solved` row | each sequence of its `apply` list, of whatever block names it | S3, in list order |
| a flash-interface cache | the sequence its `caches` entry names | S2 |
| the reset-cause register | none: `reset_cause` names the fields | S1 |
| a vector with `pend` | the sequence the entry names | a release |
| a GPIO port, a pin with an alternate function or a pull | `mode_af(p, bit, af)`, `pull(p, bit, dir)` | S4 pin init |
| an ADC | `bringup(a)`, `calibrate(a)`, `start_triggered(a)`, `start_continuous(a)` | S4, at the claim |
| a timer with a `pwm:` list | `start(t, psc, arr)`, `repeat(t, rcr)`, `center(t)`, `channel<n>(t, cmp)`, `channel<n>_pair(t, cmp)`, `outputs_on(t)`, `duty<n>(t, cmp)`, `break_off(t)`; its GPIO ports `mode_af(p, bit, af)`, `mode_af_high(p, bit, af)` | S4, at the claim, in the order of N14-Q289; every duty write (5.1a rule 11); the panic prologue (5.1a rule 5) |
| a timer used as an encoder counter | `start_count(t, arr)` | S4, at the claim |
| a USART | `start_uart(u, brr, m1, m0, pce, ps, stop)`; its GPIO ports `mode_af(p, bit, af)`, `mode_af_high(p, bit, af)` | S4, at the claim: gate, divisor and frame, then the transmitter and receiver, then the pins; the transmit queue, interrupts and DMA are not built |
| an SPI master | `start_spi(s)` once at the claim, then `spi_cfg(s, div)` | S4, at a `claim(sck:, max:)`: `start_spi` disables the peripheral and sets master mode; `spi_cfg` disables it, writes the baud divider field with the index of the least divider of the block's `divide` list whose clock is at or below `sck:` (exact arithmetic, rounded up, N14-L494), then enables it; the part's `max:` is checked first, no divider at or below `sck:` is refused, never clamped; `spi_cfg` is also the per-transaction reconfigure (its step count is the reported cost) |
| an I2C master | `start_i2c(i, timingr, anfoff, dnf)` | S4, at the claim: the peripheral is disabled, the `timingr` word of the part's `timingr` table row for the kernel clock and `speed:` is written with the row's analog-filter-off and digital-filter settings, then it is enabled; no pins, no interrupts, no DMA (N14-L493) |
| a watchdog with a window | `window(w, counts)` | the end of S4, before the first kick (21.4) |

A `start_periodic` sequence returns with the timer counting at the `psc` and `arr` it was passed from its first period, and with no update interrupt pending (decision N14-Q261): where the block buffers the prescaler (ST RM0440 Rev 9 32.4.7: PSC is "loaded into the active prescaler register at each update event"), the sequence raises an update event (`EGR.UG`) before it enables the counter, first selecting counter overflow as the only update request source (`CR1.URS`, 32.3.5) and then clearing the update flag, so the event raises no tick entry. A watchdog `start` whose block reports an ongoing prescaler or reload update (`SR.PVU`, `SR.RVU`, RM0440 35.4.4) awaits both before its first refresh (35.3.2 step 5), so the first timeout is the one the kick window read.

A `duty<n>` sequence stores the compare value of channel `n` so that it takes effect at the block's next `update` event and not before (the holding register the claim's `channel<n>` or `channel<n>_pair` sequence enabled; CANON K25), and it writes whole registers only: two contexts write channels of one timer without a lock because no store is a read-modify-write, and a `duty<n>` that writes a register field is refused as not built (decision N14-Q293). A grouped write is the `duty<n>` of each member; there is no group sequence. With `center(t)`, the `start`, `center` and `repeat` sequences of a block return with the `update` event at the centre of the window in which each channel's output is inactive, once every `repeat` carrier periods (5.1a rule 10; decision N14-Q294).

A block that lacks a sequence a service needs is `Q07009 hardware_absent` at the `runtime` entry or claim that demands it, naming the block and the sequence.

**Block records of the claims (decision N14-Q288).** A fact of a block is a record of its block file; no head word is added.

- `generators { <event>: { flag: <REGISTER>.<FIELD>, enable: <REGISTER>.<FIELD>, edge: <word> } }`: the events the block raises (`update`, `break`, `eos`), with the flag an entry tests and the field that enables it (`edge: rising | level`).
- `dead_time { field: <REGISTER>.<FIELD>, segments: [{ codes: a..=b, ticks: <first> by <step> }, ..] }`: the dead-time grid; code `a + i` of a segment holds `first + i * step` ticks of the timer's `kernel:` clock. The 5.1a rule 1 solve reads it as `divide` is read.
- `sample { field: <REGISTER>.<FIELD>, cycles: [..] }` (exact decimals, one per field value, in field order) and `convert { cycles: <n> }`: a sample time is `cycles` over the `kernel:` clock band, and `t_conv` is that sample time plus `convert`. `Q43018 sample_time_too_long` reads `sample`. The cuprite `adc.t_sample_options` (CU-F2) stays for row H1 and must agree with it; until `cup` reads firmware facts one fixture case compares the two.
- `results { triggered: [<REGISTER>, ..], continuous: <REGISTER>.<FIELD> }` (decision N14-Q290): where a conversion's counts are read. `triggered` lists the result registers of the group a triggered claim runs, in sequence order: the channel of rank `i` of the claim (the source order of its `.ch(n).sense` lines) is read from entry `i`, and the block's `eos` generator is that group's sequence end. A triggered claim of more channels than the list holds follows the stream rule of 12.2. `continuous` is the register a free-running claim overwrites (5.1a rule 8); a `continuous` claim of more than one channel is refused as not built. A block without the entry a claim needs is `Q07009 hardware_absent` at the claim.

Fixture values: the listing shows the form, names no vendor block and no number in it is a vendor claim.

```qzp
block: TIM_FIXTURE;
generators { update: { flag: SR.UIF, enable: DIER.UIE, edge: rising }, break: { flag: SR.BIF, enable: DIER.BIE, edge: level } }
dead_time { field: BDTR.DTG, segments: [{ codes: 0..=127, ticks: 0 by 1 }, { codes: 128..=191, ticks: 128 by 2 }] }
```

```qzp
block: ADC_FIXTURE;
generators { eos: { flag: ISR.JEOS, enable: IER.JEOSIE, edge: rising } }
sample { field: SMPR1.SMP0, cycles: [2.5, 6.5, 12.5, 24.5] }
convert { cycles: 12.5 }
results { triggered: [JDR1, JDR2, JDR3, JDR4], continuous: DR.RDATA }
```

**Part records of the claims (decision N14-Q288).** Fixture values as above.

```qzp
pins { pa8: { port: gpioa, bit: 8, af: { tim1.ch1: 1 } } }
vectors {
    tim1_up: { word: 41, level: nvic.IPR6.PRI_25, enable: nvic.ISER0.SETENA_25 },
    tim1_brk: { word: 40, level: nvic.IPR6.PRI_24, enable: nvic.ISER0.SETENA_24 },
}
routes { adc1.trigger: { tim1.update: { select: { tim1.CR2.MMS: 2, adc1.JSQR.JEXTSEL: 0 } } } }
peripheral tim1: TIM_FIXTURE @ 0x4000_2000 { time_source: [counter(width: 16), period_irq]; pwm: [channels(4), complementary(3), center, break, repeat(width: 16)]; vector: { update: tim1_up, break: tim1_brk }; gate: rcc.APB2ENR.TIM1EN; kernel: timer; }
```

- `pins { <pin>: { port, bit, af: { <function>: <n> } } }`: the alternate-function number of each function a board may bind, keyed by the carry's `as` token. A bound function with no entry is `Q07009 hardware_absent`, naming the pin and the function.
- `vector:` takes one source or a record `{ <event>: <source> }`, `<event>` a generator of the block. Two `peripheral` rows may name one `vectors` entry (a vector two converters share); the entry then tests each bound sharer's flag. Two bound sharers are not in the first slices and are refused as not built.
- `routes { <user>.<input>: { <generator>.<event>: { select: { <field>: <code>, .. } } } }`: the selector codes that connect a generator's event to a user's input; a field is `<peripheral>.<REGISTER>.<FIELD>` of either side. A claim whose route has no row is `Q03301 route_none`. No `route` head is a v0 fact form.
- `pwm:` is the capability list of a timer row beside `time_source:`: `channels(n)`, `complementary(n)`, `center`, `break`, `repeat(width: n)`. 5.1a rules 3 and 5 read it.

`board.vrefint`, the sleep table, `revision_id` and part profiles of external sensors have no form here; neither example needs one.

**Part file.** Beside the `addrspace`, `region` and `peripheral` rows (24.1, 24.1a, 20.4):

```qzp
priority_bits: 4;
mpu_regions: 8;
gpio_reset_mode: analog;
image { app: flash[0x0800_0000..0x0808_0000] }
caches { art_i: { line: 16, speculative_fill: false, can_disable: true, on: flash_if.art_i_on }, art_d: { line: 16, on: flash_if.art_d_on } }
pins { pa5: { port: gpioa, bit: 5 } }
vectors {
    tim6: { word: 70, level: nvic.IPR13.PRI_54, enable: nvic.ISER1.SETENA_54 },
    tim7: { word: 71, level: nvic.IPR13.PRI_55, enable: nvic.ISER1.SETENA_55 },
    spare(0): { word: 101, level: nvic.IPR21.PRI_85, enable: nvic.ISER2.SETENA_85, pend: nvic.pend_85 },
}
reset_cause { read: rcc.CSR, clear: rcc.CSR.RMVF, map { PORRSTF => PowerOn, IWDGRSTF => Watchdog, SFTRSTF => Software, PINRSTF => External } }
clock_solved { run_170mhz: { sysclk: 170MHz, apply: [rcc.ahb_div2, pwr.boost_on, flash_if.latency_4ws, rcc.sysclk_pll_170, rcc.ahb_div1], timer: 170MHz, lsi: 31kHz..=33kHz } }
runtime_default { tick: periodic(tim6, at: 1kHz), dispatch: [pendsv, spare(0)], budget_timer: tim7, stack: sram1[0x7000..0x8000], frames: sram1.static, init: [zero(.bss), copy(.data, from: flash)], vectors: image.app, cache: [art_i, art_d], idle: wfi, fpu: save_in_isr(false), panic: reset_after(blackbox), timing: measured }
peripheral tim6: TIM_BASIC @ 0x4000_1000 { time_source: [counter(width: 16), period_irq]; vector: tim6; gate: rcc.APB1ENR1.TIM6EN; kernel: timer; }
peripheral iwdg: IWDG_V1 @ 0x4000_3000 { start: software; kernel: lsi; }
```

- `runtime_default` is the record `board.runtime` spreads (20.4, decision N14-Q187). Its values are written as a program writes them with the `board.` prefix left off; the spread reads them as `board.<name>`.
- `reset_cause { read, clear, map }`: `read` is the register S1 reads once, `clear` the field S1 writes to clear the flags (absent where software cannot clear them), `map` one row per flag field to a variant of 16.2; a flag in no row reads `Unknown(bits)`. `reset_cause: none;` is the part without cause flags.
- `image { <slot>: <region>[lo..hi] }` is a slot of 16.1; `runtime { vectors: board.image.<slot> }` places the `vectors` section at `lo` (decision N14-Q255). `<region>` names a `region` row of the part, never an `addrspace`, and `lo` and `hi` are absolute addresses of that region's space, half-open as every range of 24.1a, like the bounds of the `region` row itself: an image slot is the vendor's link address, which the vector base register takes as it is. The slot lies inside its region; one that does not is `Q82101 vector_table_misplaced` at the link of a program whose `vectors:` names it. A range a program writes, `board.<region>[lo..hi]` (`runtime { stack: }`, and the same values in `runtime_default`), is by contrast in offsets from the region's first address: `sram1[0x7000..0x8000]` is `0x2000_7000..0x2000_8000`.
- `pins { <pin>: { port, bit } }` gives the GPIO port peripheral and bit of a pin the board binds `as gpio.<dir>`.
- A `peripheral` body states `vector: <source>` (its row of `vectors`), `gate: <field>` (the clock-enable field S4 sets before the first access, by the clock block's `enable` sequence), `kernel: <clock>` (the row of the solved tree that clocks its counter) and, for a watchdog, `start: software | option`.
- `clock_solved` holds solved clock trees, one entry per core clock the part can run at: `sysclk`, the sequences that apply it in S3 (`apply`), and the frequency band of each named kernel clock. `apply` is a list of `<peripheral>.<sequence>` run in the order written, from the reset clock state; one sequence alone may be written without brackets (decision N14-Q253). The list holds every step the vendor's raise procedure names, in its order, whatever block owns it: on the G474 the AHB divider, the regulator's boost mode, the flash wait states and their read-back, the switch, the 1 us settle and the AHB divider again (ST RM0440 Rev 9 6.1.5, 3.3.4). Before the first sequence of a peripheral in the list, S3 sets that peripheral's `gate` when its row has one, by the clock block's `enable` sequence; a gate is set once per build. It is the v0 stand-in for the tree of 16.1 (`clock_decl`) and its S3 solve: stage 0 picks the entry whose `sysclk` equals the board's power-mode value and solves nothing; a board value with no entry is `Q07121 fact_clock_node_missing`. The board's value is read from the MCU's state, never from a mode name (decision N14-Q284): take every `power_modes.<mode>.<part>` row of the carry whose part is the program's MCU and whose `static` is `run` (cuprite 7.12), and collect their `sysclk` fields. One distinct value is the core clock; no `sysclk` means S3 has no clock step and the part runs at its reset clock; two or more distinct values are refused as not built, naming the modes and the values. A part file may hold the `clock_decl` tree too; the solve over it is not in toolchain 0.1's first slices.
- `priority_bits`, `gpio_reset_mode: analog | input` (the mode a pin has out of reset, which decides whether a board `unused <part>: analog;` line costs a startup step, 16.2) and `mpu_regions` are part facts.

**The G474 fixture set (decision N14-Q246).** The firmware facts of the fixture identity `lib.st.stm32g474ceu6` are the files of `conformance/quartzite/_fixtures/g4/`, all fixture values with a `source` line each: `cortex_m4.qzp` (above, with the `SCB` and `NVIC` blocks' peripherals `scb` and `nvic`), `stm32g474.qzf` (with `part: lib.st.stm32g474ceu6;`, N14-Q256) and one block file per block the facet names. The facet holds what the cuprite fixture `stm32g474.qzf` holds and, added for the from-source builds of 29.5.7: spaces `flash` and `data`; regions `flash` (`rx`) and `sram1`; `image.app`; `priority_bits`, `mpu_regions`, `gpio_reset_mode`; the vectors `tim6`, `tim7`, `spare(0)` to `spare(3)` (with `pendsv`, `reset` and `hard_fault` in the architecture file); the peripherals `tim6`, `tim7` (`TIM_BASIC`), `iwdg` (`IWDG_V1`), `gpioa` (`GPIO_V2`), `rcc` (`RCC_G4`), `flash_if` (`FLASH_G4`), `pwr` (`PWR_G4`, decision N14-Q253); the caches `art_i`, `art_d`; `pins.pa5`; `reset_cause`; one `clock_solved` entry for 170 MHz; `runtime_default`. The cuprite fixture file of the same name is not edited: when `cup` exists the two are one file, and until then a from-source case names the quartzite copy in its `source.toml`.
