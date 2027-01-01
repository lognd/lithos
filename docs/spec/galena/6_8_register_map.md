Up: [galena index](README.md) | Prev: [6.7 Clocks, resets and crossings](6_7_clocks_resets_crossings.md) | Next: [6.9 Build report and ledger](6_9_build_report_and_ledger.md)

# 6.8 Register map and memory map: one source

Status: current

A `regmap` block is the single source of a soft block's registers. Fields are `layout` types (LSB first, reserved `_` fields explicit), with access, reset value, commit point, polarity and encoding on the field. A field row is the shared register row of lithos chapter 3 (decisions GA-49, N14-L351), the row quartzite writes in a part profile (quartzite s17), so the map quartzite drives reads the same in both languages. A regmap carries offsets only, never an address: fields take declaration order at the bus word stride, or a written per-field offset `@ 0x10` after the name (in an elaboration-integer position (offset, base, depth, count) a `0x` literal reads as the integer of that value, lithos chapter 3, 3.2; never a pattern). Reserved `_` fields are never named in a constructor and are always zero. Addresses belong to a `memmap`, which places address-free regmaps on a bus proto, so one block reused at two bases needs no second declaration.

```galena
enum Mode { .off, .tx_only, .rx_only, .loop }
layout Ctrl: u32 { enable: bool, mode: Mode, _: u29 }
layout Status: u32 { tx_busy: bool, rx_full: bool, _: u30 }
layout Irq: u32 { rx_ready: bool w1c, tx_empty: bool w1c, _: u30 }

regmap Uart {
    ctrl: Ctrl rw;                 // offset 0x0, reset value: the type's zero
    status: Status ro;             // 0x4
    irq: Irq rw;                   // 0x8
    data @ 0x10: u8 wo;            // written offset
}
memmap soc on Apb3 {
    uart0: Uart base 0x400;        // a memmap entry is a declaration with a clause and ends with `;`, as a regmap field does (lithos 3.1, principle 6)
    uart1: Uart base 0x500;
}
carry regmap = Uart.schema();   // one carry per instance whose regs port takes Uart: galena:top.<instance path>.regmap
carry memmap = soc.schema();    // subject galena:top.memmap
```

## Field grammar

```
reg_field  := [ "register" ] ident ( "," ident )* [ "@" offset ] ":" type access [ "=" reset_lit ] fact* ";"
fact       := "in" const_range | "commit" "at" event_ref [ "group" ident ] | "reset_on" reset_ref
reset_ref  := reset_src | "[" reset_src ( "," reset_src )* "]"      // reset_src: an event_ref, or a `bool` of the field's domain, which acts in the cycle it rises; the same spelling as `model` `state .. reset_on [..]` (6.4)
```

- The order is `name [@ offset]: type access [= reset]`, then the facts; every field ends with `;`. The order before GA-49 (`name: access type [in ..] [= reset] .. [@ offset];`) is retired (lithos 3.A). The leading word `register` is optional, and `lithos fmt` drops it inside a `regmap`.
- The fact words (`in`, `commit` with `group`, `reset_on`) are not grammar words: the fact slot of a tabular row resolves its words in `std.facts@n` (lithos chapter 3, decisions N14-L350, N14-L354), whose rows for a regmap field are these three; `at` is the kernel clause word, and the access word is the first fact and required. A word with no row, or one in a row kind that does not admit it, is refused at stage 1 with the near-miss test (lithos 3.6). Each fact is written at most once, and `lithos fmt` orders them as listed.
- Several idents before one `:` declare consecutive fields with identical type, access and facts (`kp, ki: fixed<i16, frac: 12> rw ..;`); `a, b @ 0x10` places `a` at 0x10 and `b` at the next field slot after `a`; fields are never aliased. Example: `ctrl, status @ 0x10` puts `ctrl` at 0x10 and `status` at 0x14 on a 32-bit word stride (decision N14-L685). Offsets obey three rules (decision N14-L684): two fields at one offset are `G70104 memmap_overlap`; an offset that is not aligned to the bus word, or not a multiple of the stride, is refused at stage 7 as an invalid field offset; and a memmap block whose base or size is not aligned to the bus word is refused at stage 7 as a misaligned memmap.
- `= reset_lit` is the field's reset value, a constant of the field's type (a literal, an enum value or a layout constructor); absent, the reset value is the type's zero (as 6.9 undriven test inputs). The value appears in the schema, the C header and `device_model`.
- `commit at <event> [group <g>]` makes the field a committed field (Commit holds, below).
- `reset_on <event>` returns the field to its reset value at that event (Commit holds, below); `reset_on [a, b]` lists several events.
- `reset_on <bool>` names a level of the field's domain (a sticky flag such as `wd.trip`): the reset acts in the one cycle in which the level rises, never while it stays high, so a write that arrives later, while the level is still high, is honoured (the re-arm write of Power-stage enable, below). A level already high when reset is released counts as a rise in the first cycle after release, so the reset acts once there (a level stuck high would otherwise never act; decision N14-L687).
- `in a..=b` is the field's authored range, both ends constants of the field type: a software write outside it is stored as the nearer bound (it saturates; the range is applied to the field value after byte-lane masking has merged the write with the stored bits), the reset value must lie inside it, and the range is part of the exported carry (the `duty_lim` clamp of 6.11.2 is one). A saturating write is reported in the build report, never silent; `in a..=b` on a signed, enum or `w1c` field is `G70107 regfield_access_misuse` (decision N14-L686).

A regmap is declared in one of two places. At file level, `regmap Uart { .. }` declares a register-map type that a module takes as a port (`regs: Uart`) and a `memmap` places. Inside a module body, `regmap <name> on <port> { .. }` declares the module's own regmap and binds it to the module's bus port `<port>` (a proto port whose slave face decodes the offsets), and `<name>` is the field-handle group in that module (`regs.duty_a`); the block is still address-free, and its base is placed by the bus master's map (a galena `memmap` when the master is in the design, the quartzite program's placement of its external bus when the master is an MCU).

## Field handles and access

- The hardware side sees `regs: Uart` as a port, a port group whose per-field direction is derived from access: software-writable fields are inputs to logic, `ro` fields are written by logic. A field access word overrides the register access (`irq: Irq rw` with `w1c` fields). The access kinds are quartzite's (quartzite s17, where each is defined): `rw`, `ro`, `wo`, `w1c`, `w1s`, `w1t`, `w0c`, `rc`, `rs`, `strobe`, `hw_clears`. A `w1c` field lowers to a logic-driven `.hw_set(cond)` input plus a read value, and a software write of 1 clears it (the write mask is part of the port group); an `rc` field lowers to a read-strobe output that clears it on read. `w1s`, `w1t`, `w0c`, `rs` and `hw_clears` have no galena lowering in v0: a soft block's regmap field that uses one is `G70108 regfield_access_reserved` (quartzite still reads them from silicon part facets, quartzite s17).
- Each field handle exposes `.value` (the stored bits; for a committed field, the active register), `.wr` (a one-cycle write strobe; `.wr.data` is the value that write carries), `.rd` (a one-cycle read strobe) and `.hw_set(cond)`. A bare field reference reads `.value` (`regs.ctrl.enable` in 6.12), and assigning a bare logic-written field (`regs.status = ..`) drives its stored bits; a test under `for <inst>` that drives a bare field (`drive regs.ctrl.enable: seq(true)`) writes the field as software would (the one register of an uncommitted field; the holding register of a committed field, whose active register follows at its commit event) and pulses the field's `.wr` strobe, with `.wr.data` the driven value, in each cycle in which the driven value changes (the first applied element counts as a change); no bus transfer runs, since the bridge is not part of the run (6.11). Byte lanes follow the bus: on `Apb3` a write is applied per `PSTRB` lane, and a field written by a partial lane keeps its other bits. A `wo` data field that pushes a TX FIFO needs the `.wr` strobe (the push happens on that cycle, not on the stored value); an `rc` read-to-pop needs the `.rd` strobe; a `w1c` field needs the write mask. A field used against its access (reading `.value` of a `wo` field, driving `.hw_set` on an `rw` field, using `.wr` on an `ro` field) is `G70107 regfield_access_misuse`, and so is a write to a reserved `_` field and a `commit at` combined with `w1c`, `rc` or `strobe` (a deferred side effect has no defined timing; decision N14-L683). The port group, with each field's direction and strobes, is listed in the build report. In a design with a bridge, `bridge.regs.<memmap entry>` names the port of one placed block (`bridge.regs.uart0`).
- A field may be enum-typed. The schema lists the enum's encodings, so the C header and quartzite get named values; when the enum does not fill its field width, logic reads the field as `?Mode`, so a code no value names is a `match` arm, not a silent default.
- `memmap .. on P` takes the word stride from the data face of proto `P`. Two blocks whose ranges intersect are `G70104 memmap_overlap`, naming both blocks and the shared range; a block whose base plus size does not fit the address width of the bus (12 bits for `Apb3`) is `G70106 memmap_out_of_range`.
- An interrupt is a port attribute, not a register convention: `irq_rx: out bool { irq: .level, clear: regs.irq.rx_ready }` (6.3, the port attribute record; the clearing field is `w1c`) declares level or pulse and the action that clears it; the `irq_lines` carry exports both.

## Commit holds

A value that crosses from a slower or software domain into a block that consumes it periodically (timer, PWM, solver parameter) is held until a named event (6.7, Domain frequency and events). `commit at <event> [group <g>]` is the only coherence word; the holding register is derived, never authored, and there is no `shadow` keyword (CANON K25).

```galena
regmap ctrl_regs on bus {
    duty_a: fixed<u16, frac: 16> rw commit at pwm.valley;
    dead:   u8 rw commit at pwm.valley group g0;   // a dead-time count
    kp, ki: fixed<i16, frac: 12> rw  commit at loop.sample group g1;      // atomic multi-word; never loop.step_done, which is impl-only (G70109 model_reads_impl, 6.11.1.2)
}
```

| Rule | Statement |
|---|---|
| holding | a field with `commit at` has a holding register in the write domain and an active register in the event's domain (derived, never authored; CANON K25); the generated crossing is a `handshake` (6.7) whose payload is the group, never two independent synchronizers; an active register is loaded at the event only when its holding register was written since the previous event, so a stale hold is never re-committed; for a group, a write to any of its holding registers since the previous event loads the whole group at that event (the unwritten fields re-load their current values), so the group rule holds |
| reset value, `reset_on` | `= <lit>` is the field's reset value (absent: the type's zero); `reset_on <event>` returns both the holding and the active register to it at that event and clears the "written since the previous commit event" flag, so no later commit event re-loads a stale value; a write that arrives in the same cycle as the event is dropped (the event wins; the build report notes the dropped write, decision N14-L683); a write after the event is honoured at the next commit; `reset_on` on a field without `commit at` resets its one register. The watchdog trip of CANON K37 is the main use (Power-stage enable, below) |
| group | all fields of a group commit on the same event edge or none; the fields of one group must name one commit event and be written from one domain, else `G30303 commit_group_split_domains` |
| required | an input port that reads a field periodically declares the attribute `{ consumes: .periodic }` (6.3; `std.half_bridge`, a generated plant solver; 6.11); a field read by such an input without `commit at` is `T20202 commit_point_missing`, with a fix-it proposing the consumer's natural event |
| owner | the commit event is owned by the block that implements the timer: galena when the PWM lives in the FPGA logic, quartzite's timer when it lives on the MCU (CANON K6a). The exported `regmap` records it in its field `commit_owner` (`CommitOwner { event, block }`, CANON K8); moving the PWM changes one owner |
| model | `std.half_bridge` states its commit semantics as `model { invariant active_changes_only_at(carrier.valley) }` |
| grade | coherence is proved by BMC to depth `k` in v0 and prints `estimated`; `retire: proof` for coherence needs the k-induction producer (v0.5; CANON K25) |
| ladder | a run whose fidelity (6.9) is coarser than the commit event (an averaged plant, a step longer than the carrier period) leaves the coherence obligation unclosed, printed `open(fidelity)` (a status, not a retire level, CANON K34), never covered |

Evidence for priority: 6 of 15 mined control-IP bugs are update coherence, across four public PWM cores (small sample, not a rate): [A] lowRISC/opentitan@b2a422bb (a new duty could land mid-pulse), [A] lowRISC/opentitan@37602148 (phase-counter parameters re-applied on any write), [A] enjoy-digital/litex@8383543 (width and period cross as independent per-bit synchronizers, documented as not atomic), [A] lowRISC/opentitan@86db2898 (writes to shared enable registers cleared running channels).

**Multi-word fields** (decision Q87). A committed group is the atomic multi-word write: every field of the group reaches its active register on one event edge. An uncommitted multi-word field has no atomicity across its words: there is no read latch and no write shadow, so firmware reading a 64-bit counter over a 32-bit bus can see a torn value; firmware reads high, low, high and retries when the two high reads differ. A read latch is v1.

**Power-stage enable.** A module whose PWM is RTL and that drives a pin-bound power-stage output has, in its regmap, the field

```galena
enable: Enable rw = .disabled commit at pwm.valley reset_on wd.trip;
```

with `enum Enable { .disabled, .enabled }` from std (`std.Enable`), `pwm` the module's `std.carrier` (any event of the carrier may stand for `pwm.valley`) and `wd` the module's `std.heartbeat_watchdog` (6.11). The field's `.wr` strobe with `.wr.data == .enabled` drives `wd.clear`, and `enable == .enabled` drives every `std.half_bridge` `enable:` input of the module. A module without such a field is `G70306 enable_field_missing`, and one whose `enable` is not `reset_on` its watchdog's trip is `G70307 enable_not_reset_on_trip` (6.10, Pin-bound outputs; duty 0 is not an off state). Every committed field and every `model` state in the dataflow cone of a `std.half_bridge` `duty:` input (setpoints, gains and limits included) names that trip in its `reset_on` list, else `G70302 trip_reset_missing` (6.10), and every `state` in that cone is held at its reset value while the trip is high or `enable` is not `.enabled` (`G70303 state_runs_while_off`); the cone and what neither code checks are 6.11.1.5's; after a trip the firmware rewrites the committed fields before it writes `enable := .enabled`.

## Carries and the firmware view

- `Uart.schema()` is the quartzite IP-block schema (quartzite s16, s17); the carry's posture is `model_derived`. The regmap subject is `galena:<design>.<block>.regmap` (decision Q155; `<design>` the design name, 6.9, `top` when the manifest names none): the block segment is the instance path of the module that takes the map (6.3, file-level items), one `regmap` carry per instance, because two instances have distinct base addresses; a file-level `carry <name> = <inst>.<map>.schema();` names that instance's carry `galena:<design>.<name>` and replaces the instance-path subject for it (one carry, never two; 6.11 publishes `galena:foc_current.regmap` this way, the subject CANON K6a reads `commit_owner` from); a file-level `carry regmap = Uart.schema();` exports one carry for every instance whose port takes `Uart` (for a memmap entry `pwm` that places an instance `p` of a design `top`, the subject is `galena:top.p.regmap`); a module-local `regmap .. on <port>` takes the instance path of its module, and the top module's own regmap has no block segment (`galena:<top>.regmap`, the subject CANON K6a reads `commit_owner` from). The memmap entry name is the placement name firmware uses inside the map (`soc.uart0`). Quartzite imports one block as `use galena:top.uart0.regmap as uart0_regs over <driver>;` (quartzite 17.2a). Register ranges in the carry (a `duty_lim` range) are authored literals, `computed_from: []` (CANON K36).
- How the program reaches the map (its link and driver) is quartzite 17.2a's; galena states none of it. The bridge never retries (decision Q233): a request whose reply does not arrive within `d` returns the timeout error to the firmware, and any retry is the firmware's own written operation, so over a read-to-pop `rc` field a lost reply never pops a second entry behind the firmware's back. A sequence-numbered bridge frame that deduplicates retried reads is v1. The C header, SVD and documentation are views generated from the same carries.
- The access words are not a total map onto SVD. SVD's axes (`access` x `modifiedWriteValues` x `readAction`) also hold `writeOnce`, `zeroToSet`, `zeroToToggle` and `modifyExternal`, which have no access word; `rc` is SVD `readAction=clear` and, on a field logic also writes, `modifyExternal`. SVD is an export only: each word maps where SVD has the pair, and a word with no SVD pair (`strobe`) is exported as write-only with `modifiedWriteValues` left out and a `<description>` note naming the galena word. galena has no SVD importer (decision Q76): a soft block's registers are authored in a `regmap` only.
- The module's model actions leave as the `device_model` carry: the actions, their guards and effects over register fields, the reset values, and the invariants. That is the device contract; quartzite reads it for its twin and for checking firmware register sequences, and never restates it. Actions are hardware-only: the firmware API is the regmap alone (register reads and writes), no typed driver call is generated (decision Q232), and a firmware register sequence that breaks an action guard is a quartzite error citing the galena model.
- An edited field in RTL reaches the firmware build at the next `lithos check`, which re-exports the `regmap` and `memmap` carries (the product check writes them through the single writer, lithos chapter 10, 10.1). A hand-written firmware copy of the map is refused, because quartzite has no syntax for authoring a soft block's registers.

**Range on a multi-word field (decision N14-M228).** An `in a..=b` range on a field wider than one bus word is `G70111 regfield_range_multiword`.
