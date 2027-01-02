# 17. Registers and register groups

Status: current

## 17.1 Single registers

Since 1.0: [16. Fact files](../../1.0/16_fact_files.md) goes before this text.

A register is a packed layout with access annotations. A register row and a field row have one order in every product, the shared register row of lithos chapter 3 (decisions N14-L351, N14-Q196, GA-49): `[register] NAME [@ off]: Type access [= reset] <facts>;`, so a field is `TOV0: bool w1c` or `CLKSEL: ClkSel rw = .rc8m`, in the vendor's case (2.1), in the order of the vendor's register table (name, type, access, reset). The absent `= reset` means what the declaring product's file says: in a galena `regmap` the register is declared by the map and absent is the type's zero; in a quartzite fact file (`.qzp`, `.qzf`) absent states no reset value (16.1, N14-L524, N14-L570) and `..reset` on that register is `Q51012 reg_reset_unknown`. A galena `regmap` field is the same row (17.2a, [galena 6.8](../../../galena/6_8_register_map.md)), so the map quartzite drives reads as the map galena declares. The facts after the reset value are not grammar words: the fact slot of a register, field, `region`, `addrspace`, `part` or `bus` row resolves each word in `std.facts@1` (name, argument types, admitting declaration kinds; 2.4, N14-Q186), and an unknown fact is `Q20318 fact_unknown` at name resolution, with the near-miss list of `R10212 word_misspelt`. The retired order `: T reset v ro` is a lithos 3.A row (fix-it):

```qzp
register TIFR0 @ 0x35: Tifr0 { TOV0: bool w1c, OCF0A: bool w1c, OCF0B: bool w1c, _: u5 } owner(tim0)
```

- Per-field: `access(k)`, `owner(r)`, `protected(by: s)`, `change_enable`, `= v` (the reset value, written after the access kind), `clear_by(R.F)` (cleared by a write) and `clear_by(read R)` (cleared as a side effect of reading register `R`), `triggers(on_read: R)`, `sticky clear_on(start | stop)`, `takes_effect(.on_update via(R.F) | .immediate)` (13.1), `encode(..)`, `requires(cond)`, `reserved: keep | zero`, and `cleared_by_supply` on a readiness flag that only supplying work clears (a transmit-empty or transfer-complete flag, 20.2) and `keeps_data` on an overrun flag whose data register still holds a valid byte (20.2). Field arrays, aliases. Per-register: `access { 8: 1 frame, 16: 2 frames, 32: 4 frames }`, `effect after(read_back | dsb | isb | n cycles)`, `gated_by(clock)`, `exclusive` (on a flags register: at most one member set). `effect around(sequence)` for a hazard a trailing barrier cannot fix (below); `order [..]` on a flags register (6.1); and on an interrupt-enable field `enables or_of(F1, F2, ..)`, the set of status flags that enable bit lets raise the interrupt (on the STM32F4 USART, `RXNEIE enables or_of(RXNE, ORE)` *(checked: STM32F4 Standard Peripheral Library, USART_IT_ORE_RX "OverRun Error interrupt if the RXNEIE bit is set")*). Flag discipline (20.2) clears the members of the enabled set that the dispatch observed. A member the enable bit raises only under another condition carries `requires(cond)`, the clause of 0.3: on the F4 USART `EIE enables or_of(FE requires(CR3.DMAR), NE requires(CR3.DMAR), ORE requires(CR3.DMAR))` ([R] RM0090 CR3.EIE; the example illustrates the clause and no rule rests on it). The enabled set is then computed from the configuration the program writes, and the bring-up plan's `enables` step (28) provokes the flags under that configuration, not under a bare enable bit the program never uses alone.
- **Kinds** and the neutral write inside `modify`: `rw` read value / preserved; `ro` ignored / writes 0; `w1c w1s w1t` writes 0 / forced 0; `w0c w0s w0t` writes 1 / forced 1; `strobe` 0 / forced 0; `wo`, `hw_clears` must be named in every write; `rc rs wclr wset` (read-to-clear and friends): `modify` is refused, use `take`, and `take` is **linear within an expression**: a second `take` of the same `rc` register in one expression or one basic block without an intervening write is `Q51005 reg_rc_second_read: second read of read-to-clear UDR0; bind the first with let` (this is the B20.5 bug). A register whose read and write sides are different hardware (a data register's receive and transmit sides, a port's pin and latch where no separate latch register exists) is declared as two registers at one address, one `ro` and one `wo`; `modify` then has no spelling on it, and a write names every field.
- Trust state per field: `declared | imported | unknown`. Writing an `unknown` field is `Q51009 reg_write_unknown_field` unless `assume(access: k, because:)`.
- Owners: a handle reaches only the fields it owns (`Q51102 reg_field_not_owned_by_handle`). A register with several owners is an implicit `shared` object; RMW lowers in order of preference to a set/clear alias register (`BSRR`), a bit-band alias only when every other field of the register is `rw` with the preserved neutral value and none is hardware-written (a bit-band write rewrites the whole word), a single bit instruction, or a critical section at the computed ceiling; a register that holds an `enables` field a generated mask can hold is written, by any of these outside a transition's steps, only inside its register lock (21.1).
- Operations: `.read()`, `.modify(|r| ..)`, `.modify(f: v)`, `.write(f: v, ..reset)`, `.clear(.f)`, `.set(.f)`, `.take(.f)`, `.write_protected(..)`. `..reset` fills unnamed fields with reset for `rw` and the neutral value for flag kinds. A register whose reset value is unknown (fact file, no `=`) has no `..reset`: `Q51012 reg_reset_unknown`; state the value or write every field. A reserved pattern reads as `T!Reserved`. Raw escape `unsafe mmio(addr).write32(v)`, counted. MMIO is reachable only through register types; there is no `volatile` and no plain pointer to a register, so the miscompiled-`volatile` class (Eide and Regehr) does not arise in user code. [I-43]
- Parts on buses expose the same operations plus `waits` and a bus error type; parts with `channel`s have no register-level API.
- **Write-to-effect latency (classes N1 and N13).** A store takes effect when the hardware says, not at the store instruction. Where a later step depends on the effect (a `settle` or `requires(settle ..)` timer, a `lock` entry that masks a vector, clearing a flag before a handler returns, the first access after a clock enable), the lowering emits the register's `effect after` action: a read-back of the same register on a posted bus, `dsb; isb` after an NVIC mask write, or the reference manual's read-back after an `RCC` enable. An IP block on a bus the architecture marks `posted` whose registers declare no `effect after` is `Q07105 fact_effect_latency_missing: missing fact: effect latency of USART1 writes (apb1 is posted)`. A register `gated_by(c)` is reachable only through a handle whose clock typestate includes `c` (`Q33103 reg_gated_clock_not_held`), which covers a gate owned by another block (B17.6). Some latency hazards need a wrap, not a trailing barrier: the architecture profile may declare `effect around(sequence)` on a register (for Cortex-M7 erratum 440977, formerly 837070, present in r0p1 and fixed in r0p2, the published workaround brackets the `BASEPRI` write with `cpsid i` / `cpsie i`: [B] Arm SDEN-1068427 v11.0 (2024-05-28); the workaround in use: [A] FreeRTOS@2dfdfc4b), and the `lock` lowering of 21.1 is routed through the architecture profile's errata for the part's core revision, so the ceiling raise is effective before the first instruction of the body.
- **Access widths (class N12).** A register declares the widths it accepts. A fixed-width register (`access { 32 }`) makes any other width `Q51302 reg_access_width_undeclared`. A data register whose widths differ in meaning (the STM32H7 SPI `TXDR`: 8, 16 and 32-bit accesses move 1, 2 or 4 frames) declares each, and stream lowering picks the widest the element type and alignment allow, printed in the report. A single width per register would refuse the packed access (B17.7).

## 17.2 Groups

A **group** is a logical object whose fields are drawn from several registers of one peripheral, declared in the IP-block profile:

```qzp
peripheral tca0: TCA_SINGLE @ 0x0A00 {
    register CTRLA: Ctrla { ENABLE: bool rw, CLKSEL: ClkSel rw, RUNSTDBY: bool rw, _: u3 }
    register CTRLB: Ctrlb { WGMODE: WgMode rw, ALUPD: bool rw, CMP0EN, CMP1EN, CMP2EN: bool rw, _: u1 }
    register CTRLC: Ctrlc { CMP0OV, CMP1OV, CMP2OV: bool rw, _: u5 }
    register PER: u16 rw via(TEMP);
    group config: [CTRLA, CTRLB, CTRLC] {
        enable: CTRLA.ENABLE, clksel: CTRLA.CLKSEL,
        wgmode: CTRLB.WGMODE requires(enable == false),
        cmp_en: [CTRLB.CMP0EN, CTRLB.CMP1EN, CTRLB.CMP2EN],
        write_order [CTRLB, CTRLC, CTRLA];        // enable goes last
    }
}
```

- `g.read()` is a snapshot; `g.write(..)` and `g.modify` lower to one access per member in `write_order`, each a masked RMW or whole write by the single-register rules. Unnamed fields keep their value (`modify`) or take `..reset` (`write`).
- `requires(cond)` on a field: a write changing it while `cond` is not established is `Q51010 reg_field_requires_unmet: WGMODE requires ENABLE == false; disable first, or write both in one group write (ENABLE is ordered last)`. A group write naming both satisfies it by order.
- `via(TEMP)`: a register wider than the bus is a `sequence` (section 18) with `needs_interrupts_masked` *per peripheral*; the compiler knows every owner of any `via(TEMP)` register of the block (rule 11) and lowers the access as a critical section at their ceiling, or as two bare stores with one owner. The user writes `tca0.per := 999`.
- `incoherent` snapshot groups (status registers hardware changes between member reads) refuse refinement across members (`Q41201 snapshot_incoherent_refinement`); `latched` groups read as one value.
- Groups own their fields: a direct write to a member register is `Q51101 reg_field_owned_by_group: CTRLA fields are owned by group tca0.config`.
- Handles expose group fields as configuration methods, so most users never see the group.

## 17.2a Registers from a galena `regmap` carry

A soft peripheral, one implemented in an FPGA beside the MCU, has as its IP-block layer the `regmap` carry of the galena module that implements it (CANON K4 row `galena -> quartzite: regmap`, role v; CANON K8). The program imports it by name and names how it reaches it, `use galena:<design>[.<block>].regmap as <name> over <driver>;`, `<driver>` a bus driver of 12.3 on the link the board wires to the map. The carry's body is the IP-block schema of 17.1 and 17.2: its fields have access kinds and owners (`Q51102 reg_field_not_owned_by_handle`) and every operation of 17.1 applies, each as one transaction of `<driver>`: it returns `T!E`, takes a `within d` bound, and costs the driver's transaction bound in the RTA row of the context that writes it. A grouped write is one transaction. The driver never retries (galena 6.8). An import with no `over` states that the map sits on the program's own bus; no v0 profile has such a bus, so it is `Q07009 hardware_absent` naming the map (a soft core on the fabric bus is v0.5). In toolchain 0.1 the clause is checked and the transaction lowering is not shipped: `qz build` of a program with a `regmap` import is toolchain 0.2. The program never restates a fact of the carry: a program literal for a field's reset value, access kind, commit event or reset event is `Q07003 fact_duplicated_across_layers`.

Galena authors each field in its own grammar ([galena](../../../galena/), regmap commit holds); shown here so a reader can map it, it is not quartzite source:

```
reg_field  := [ "register" ] ident [ "@" offset ] ":" type access [ "=" reset_lit ] [ "commit" "at" event_ref [ "group" ident ] ] [ "reset_on" reset_ref ] ";"   // the shared row; `commit`, `group`, `reset_on` are std.facts rows
reset_ref  := event_ref | "[" event_ref ( "," event_ref )* "]"
```

| Field part (galena) | Meaning to the program |
| --- | --- |
| `access` | the access kind of 17.1, with its neutral write inside `modify` |
| `= reset_lit` (galena; absent: the type's zero, because the map declares the register) | the field's reset value: what the field holds after every reset of the module's domain, and what `..reset` fills |
| `commit at e` | the field has a holding register and an active register (CANON K25): a write lands in the holding register and becomes active at event `e`; reads return the active value. The field's declaration meets `T20202 commit_point_missing` for every quartzite writer, and the program names no event of its own; the event is galena's, recorded in the carry as `commit_owner` (CANON K6a) |
| `group g` | the fields of commit group `g` are a register group of 17.2 named `g`, and `<name>.g.write(f1: a, f2: b)` is one grouped write that commits on one event edge; a write that names some but not all fields of `g`, a single-field store included, is `Q33601 commit_group_split` |
| `reset_on e` | at event `e` the hardware returns the field, holding and active register, to its reset value, and a write landing in the same cycle is dropped; the program may not assume a written value survives `e`: a claim reading the field after `e` reads the reset value, and a write before `e` that is not repeated after it is lost |
| `@ offset` | layout only |

A firmware claim that reads a `regmap` carry does not list posture assumption A1a for that map: it inherits the carry's grade from galena's evidence, and `qz profile conform` (16.1) reads only the part's own IP-block maps.

A peripheral whose map is a galena `regmap` carry is claimed through a handle that is `Ready` only after the board net with role `fabric_done` is asserted (the self-configured case of the `Configured` typestate of 19.3; a part the MCU loads reaches it by `load`), waited for in the generated startup with the bound of the cuprite facet's configuration time; a board carry with no such net is `Q07009 hardware_absent` on the claim.

**The bridge `enable` field (CANON K37).** A bridge whose PWM is in fabric has, in the `regmap` of the module that drives it, the field `enable: Enable rw = .disabled commit at <carrier event> reset_on <wd>.trip;` (`std.Enable` is `enum Enable: u1 { disabled = 0, enabled }`; `<wd>` the module's `std.heartbeat_watchdog`). Galena refuses a bridge module without it as `G70306 enable_field_missing`, or whose `enable` is not reset by its watchdog's trip as `G70307 enable_not_reset_on_trip`, and a duty-path field or state not reset by the trip as `G70302 trip_reset_missing`. The program reads the reset value `.disabled` and the `reset_on` event from the carry it `use`s (CANON K8), never from a firmware constant. Every reset and every watchdog trip return `enable` to `.disabled`, so the bridge starts off after any reset and returns to off after a missed heartbeat; the program re-arms it by an explicit store `regs.enable := .enabled` (15.4) once its supervision is live (21.4). A store before the first beat is harmless, since the trip clears only on an `.enabled` write while the fabric counter is below `t_wd`, so the outputs stay off; a program that never re-arms leaves the bridge off, the safe direction, and quartzite emits no code for re-arm order in v0. The store `regs.enable := .disabled` is the firmware's bridge-off action; it also gates the brake chopper (galena 6.11: the brake leg takes `enable`), so it is never the regen clamp: on a board whose gates are fabric pins the clamp writes the brake setpoint `regs.brake_duty` (Appendix G, G.1b). The heartbeat that keeps the watchdog from tripping is not a register: it is a cuprite net that the `watchdog` line toggles, `watchdog board.iwdg every 250ms heartbeat board.hb every 1ms startup 1.5s window 50% { .. }` (21), and a heartbeat written anywhere other than on the `watchdog` line is `Q33106 heartbeat_outside_watchdog`.

```quartzite
use galena:foc_current.regmap as regs over fpga_link;   // fpga_link: the 12.3 driver on spi1 (nets bus_sck, bus_cs_n, bus_mosi, bus_miso); toolchain 0.2 lowers it              // field reset values, commit events and groups are galena's
task bus(cmd: Latest<DriveCmd>) {
    let c = cmd.get() orelse return;
    regs.refs.write(id_ref: c.id_ref, iq_ref: c.iq_ref);   // galena commit group `refs`: one grouped write
    if c.arm { regs.enable := .enabled; }           // re-arm: every reset and every trip return enable to .disabled
}
```

Naive: `regs.id_ref := c.id_ref;` alone is `Q33601 commit_group_split` (`id_ref` is in group `refs` with `iq_ref`); a store `regs.enable := .disabled` at startup to "make sure" is legal and redundant, since the carry already states the reset value.

Pages in this section:

- [17.3 Cards](01_17_3_cards.md)
