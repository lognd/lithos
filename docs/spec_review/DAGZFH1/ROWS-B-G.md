# ROWS-B-G -- package B-G (ticket DAGZFH1, r3 plan Wave B, galena)
Status: current

Files edited: docs/spec/galena/README.md, 6_1, 6_2, 6_3, 6_4 (two lines), 6_6, 6_7, 6_8, 6_9, 6_10, 6_11, 6_12,
6_13, 6_15, 6_16 (respelling only). New file: 6_0_first_design.md (GA-51). Not edited: 6_5, 6_14, cards/CARDS.md.
No git operation was run. No gate, parser or grammar check was run on the edited text; every fence is unparsed.
Wave C owns DECISIONS.md, CODES.md, CANON, 3_a, keywords.tsv, facts.tsv, cards, conformance, 6.16 new rows.

## 1. Premises checked

| Row | Premise | Verdict | Evidence |
|---|---|---|---|
| GA-40 | five clause-chain forms lower to records | CONFIRMED | 6.7 fabric, 6.10 interface literal, 6.3 `mem`, port `role` / `irq` clauses. A sixth found: port clause `consumes periodic` (6.8, 6.11); folded into the port attribute record |
| GA-41 | "clocks come from the oscillator only"; on-die oscillators refused | CONFIRMED | old 6.7 paragraph of that name; old 6.15 iCE40 "Not in `@0`" |
| GA-41 | galena may read a quartzite-exported band | CONFLICT | 6.10 said "Galena never reads a quartzite carry"; CANON K4 has no quartzite -> galena row. Written as one admitted fact with a no-cycle rule; needs a K4 row (section 5) |
| GA-42 | "one top per design" but no rule per device | CONFIRMED | 6.3 file-level items; lithos 1.3 manifest has one `[galena] design` per member |
| GA-43 | kit facts are already a table | CONFIRMED | 6.7 kit table (9 facts) and 6.15 bullets restating its values |
| GA-44 | an interface field may read a board axis | CONFLICT | the literal is authored before any board exists (`computed_from: []`, `R26205 carry_cycle`). Resolved: the axis path is recorded by name, resolved by cuprite at binding; no read |
| GA-45 | `pipe` is a module flavour | CONFIRMED | 6.6 first sentence; v0.5 |
| GA-46 | two init spellings | CONFIRMED | 6.3 `state x: T noreset init v;` vs `= init` |
| GA-47 | `relax` is a claim that is proved or refused | CONFIRMED | 6.7; `G50201 relax_unproved` is not waivable. The old form also had a path-less use (`relax Ncycles when step_en`); kept as `multicycle(Ncycles)` |
| GA-48 | a wrapping counter never needs order | FALSE | 6.12 `count < regs.duty` on a `wrap` state. Quartzite 4.1 `wrapping uN` is unordered (`R25214 wrap_ordered`). Written: `wrapping T` is unordered; an ordered counter is a plain `T` stepped by `+%=` (already legal on any state) |
| GA-49 | galena order `name: access T [in] [= v] .. [@ off]` | CONFIRMED | old 6.8 `reg_field` |
| GA-50 | ECP5 config settings "derived from cuprite board facts" with no field named | CONFIRMED | 6.15 Release row, 6.16 Q447; "compression" is not a board fact |
| GA-51 | a load verb exists in v0 | FALSE | 6.9, 6.15: a configure verb is v1 (Q29). 6.0 says so and names no loader |
| GA-51 | lithos installs the engines | FALSE | lithos 10.2: engines are executables on `PATH`, never vendored, pinned by `lithos update engine:<id>` |
| hole | `Interface@1` `width` missing in 6.11.1.4 | CONFIRMED | fixed to the 6.10 field list |
| hole | no rule binds a kit package to a user's fields | CONFIRMED | cuprite 7.6: a port binds by net membership `fpga_if.<port>`; the package fixes the names. GA-54 |
| hole | G70110, G70111 lack cards | CONFIRMED | 6.13 Card column holds decision ids; Wave C-3 |
| plan 12 | module with carrier-set VCCO has no readable bank rail | CONFIRMED | GA-38 refuses an unreadable rail; RECON zynq-som |

## 2. Decision rows (6.16 format; ids GA-40..GA-54)

| Id | Decision | Tier | Rationale |
|---|---|---|---|
| GA-40 | Configuration is a record, not a clause chain: `fabric` entries (`{ from:, pll:, buffer: }`, `{ from:, sync:, stretch:, stages: }`), `interface` field attributes (`{ io_standard:, drive:, role: }`), `mem` (`{ kind:, read_latency:, ports:, read_during_write:, be:, init: }`), port attributes (`{ role: .heartbeat }`, `{ consumes: .periodic }`, `{ irq: .level \| .pulse, clear: <field> }`). v1 pin features are keys or values (`pull:`, `slew:`, `term:`, `drive: .open_drain`). `source` follows a field record or the literal's `}` | v0 | records give spread, defaults and fmt order; no new word per pin feature (R5, R8) |
| GA-41 | Clock owner rule (amends Q726, keeps "galena authors no source frequency"): a domain's `from` is a clock-role value whose band arrives by carry: a board oscillator; a board clock set by a program (`board_netlist` carries the set of bands, `d.freq` is the hull, narrowed by the `Register@1` value the owning program exports); a kit on-die oscillator `kit.<source>(..)` from the kit fact `clock_sources`. iCE40 `@0` declares `hfosc`, `lfosc`; ECP5 `@0` declares none | v0 | runtime clock generators, SoC timer clocks and on-die oscillators need no new form (RECON galena 2, gap 19) |
| GA-42 | One design per programmable device: one `fabric`, one `target`, one `interface`, one bitstream, one workspace member. cuprite binds each design's interface to one part; a wire between two devices is a cuprite net with one field of each. No partition form | v0 | FPGA + CPLD boards without a new construct |
| GA-43 | A kit is the published record `KitFacts@1` (`parts`, `flow`, `pin_file`, `powerup_init`, `budget_units`, `constraint_lines`, `path_report`, `hold_reported`, `timing_margin`, `async_clear`, `crossing_shape`, `t_co_skew_max`, `clock_sources`, `config`) plus lowerings and flow. 6.15 prints the two v0 records; kits stay first-party | v0 | a new family is data plus a flow adapter; a CPLD is a kit with `pll: 0`, `bram: 0` |
| GA-44 | An `interface` field may be bound to case points: `<field>: .. over board.<axis>.<point>`. Recorded by name (`cases`), no carry read; same-named entries with disjoint points; fields with disjoint points may share a ball; `board.<axis>` is an elaboration constant; one image per point of the axes the interface names. An `any_of` FPGA part is checked and built per member | v0 | card- and jumper-dependent pin roles, two die on one footprint (RECON galena 4) |
| GA-45 | `pipe` head retired: a pipe is a `module` whose header states `latency n ii m` (and `depth <= <n>levels`) after `on d`; `x @ k` is legal only there | v0.5 | 6.6 already called it a module flavour; -1 head |
| GA-46 | `state x: T = v noreset;` replaces `state x: T noreset init v;` | v0 | one init spelling; -1 word (`init` in that position) |
| GA-47 | `require multicycle(a -> b, n) when g;` replaces `relax n when g for path a -> b;`; path-less `multicycle(n)` covers every path gated by the enable. `G50201 relax_unproved` keeps code and slug | v0 | it is a claim that is proved or refused; -3 words (`relax`, `for`, `path`) |
| GA-48 | Wrapping is the type `wrapping T` (`u<w>`, `i<w>`, `int<a..=b>`): `+ - += -=` wrap, `==` / `!=` only (`R25214 wrap_ordered`), `.to_int()`. The store mode `wrap` is retired; `sat` and `debounce(t)` stay store modes; `+%=` stays legal on any state | v0 | R7; same type as quartzite 4.1 |
| GA-49 | Regmap field row in the shared order `[register] name [@ off]: Type access [= reset] <facts>;` (facts `in a..=b`, `commit at e [group g]`, `reset_on r`, resolved in `std.facts@n`) | v0 | R6; the map quartzite drives reads the same in both languages |
| GA-50 | The ECP5 kit's `config` fact names what it reads through `board_netlist`: `boot <fpga> { mode }`, the configuration data balls that share a net with the configuration flash (SPI width), the `io_banks` `vccio` rail of the bank holding the configuration balls. Compression is a kit constant. A missing field is `unproved: missing_fact <part>.boot` and no setting is written. Amends Q447 | v0 | Q447 named no field; FPGA `boot` is v0 by N14-C112 |
| GA-51 | New 6.0: a complete blink on `kit.lattice.ecp5_evn@1`, what `top` is, `lithos check` then `gln build`, engines on `PATH` pinned by `lithos update engine:<id>`, and the statement that v0 has no load verb | v0 | newbie F1..F6 |
| GA-53 | Bank VCCIO fed through a mating port (module on a carrier): the rail band is the supply range the port declares; the GA-38 check runs unchanged over the whole range; no declared range is refused; two carrier voltages are an `axis` (`set_by: .mate`) with fields `over` its points | v0 | zynq-som; GA-38 would otherwise refuse every SoM |
| GA-54 | On a kit board package an `interface` field binds by name to the package net of that name (cuprite 7.3b table); another name is `G90105 constraint_unsupported` | v0 | the package nets fix their `fpga_if` member names |

GA-52 (Wave A) continued: every remaining `q<m,n>` in 6_4, 6_8, 6_11, 6_16 and the README is `sq<m,n>`.

## 3. Retired spellings (3.A rows; one conformance case each)

| Old | New | Row |
|---|---|---|
| `sys: board.osc at 100MHz via pll buffer global` | `sys: { from: board.osc, pll: 100MHz, buffer: .global }` | GA-40 |
| `sys: board.osc buffer regional(near: s)` | `sys: { from: board.osc, buffer: .regional(near: s) }` | GA-40 |
| `r: board.btn_rst release_sync sys stages 3 stretch 16cycles` | `r: { from: board.btn_rst, sync: sys, stages: 3, stretch: 16cycles }` | GA-40 |
| `led: out bool io_standard lvcmos33 drive 8mA role heartbeat source ".."` | `led: out bool { io_standard: .lvcmos33, drive: 8mA, role: .heartbeat } source ".."` | GA-40 |
| `source "..",` as the last entry of the literal | `} source "..";` | GA-40 (N14-L347) |
| `<f>: out bool io_standard s open_drain` (v1) | `<f>: out bool { io_standard: .s, drive: .open_drain }` | GA-40 |
| `mem m: mem<T, n> kind .block read_latency 1cycles ports [rw] read_during_write .old init: [..];` | `mem m: mem<T, n> { kind: .block, read_latency: 1cycles, ports: [rw], read_during_write: .old, init: [..] };` | GA-40 |
| `ports [rw] be 4` | `ports: [rw], be: 4` | GA-40 |
| `p: bool role heartbeat` | `p: bool { role: .heartbeat }` | GA-40 |
| `p: T consumes periodic` | `p: T { consumes: .periodic }` | GA-40 |
| `q: out bool irq level clear regs.f` | `q: out bool { irq: .level, clear: regs.f }` | GA-40 |
| `pipe m(..) on d latency 2 ii 1 { }` | `module m(..) on d latency 2 ii 1 { }` | GA-45 |
| `state x: T noreset init v;` | `state x: T = v noreset;` | GA-46 |
| `relax 2cycles when en for path a -> b;` | `require multicycle(a -> b, 2cycles) when en;` | GA-47 |
| `relax Ncycles when en;` | `require multicycle(Ncycles) when en;` | GA-47 |
| `state x: u27 wrap = 0;` | `state x: wrapping u27 = 0;` (or plain `u27` with `+%=` when ordered) | GA-48 |
| `ctrl: rw Ctrl;` | `ctrl: Ctrl rw;` | GA-49 |
| `data: wo u8 @ 0x10;` | `data @ 0x10: u8 wo;` | GA-49 |
| `f: rw T in a..=b = v commit at e;` | `f: T rw = v in a..=b commit at e;` | GA-49 |

## 4. Codes and registry

No new code number. New notes and template changes (6.13 is edited; CODES.md and cards are Wave C):

| Code | Change |
|---|---|
| `G90101 target_cannot_honor` | notes `clock_source` (`from: kit.<name>` not in `clock_sources`), `pll_ref_set` (`pll:` on a multi-band board clock or a kit source with `pll_ref: false`) |
| `G90107 freq_band_unknown` | template names the clock source's owner and the set of bands of a `setting` |
| `G90105 constraint_unsupported` | note `bank_vccio` also covers a port-fed rail with no declared range (GA-53); a kit-package field naming no package net (GA-54) uses the existing unbound-field case |
| `G50201 relax_unproved` | slug kept; template reads `require multicycle(..)`. Wave C may rename (`multicycle_unproved`) or fold under plan decision 1 |
| `R20201 name_unresolved` | new uses: an unknown key in a fabric, interface, `mem` or port record; an axis or point the board does not declare; a case-bound field read outside its points |
| `R25214 wrap_ordered` | now also emitted for galena `wrapping T` |
| `unproved: missing_fact <part>.boot` | new reason use (GA-50), for the one `unproved:` table (N14-L357) |
| `R10201 syntax_unexpected` | its 6.7 use (`at` without `via pll`) no longer exists; 6.13 Section column still lists 6.7 |
| G70110, G70111 | cards missing (Card column holds decision ids): C-3 |

keywords.tsv (galena), for C-2: remove `pipe` (head), `relax`, `path`, `via`, `pll` (clause), `buffer` (clause), `global`, `regional` (clause words; now enum values), `release_sync`, `stretch`, `stages` (fabric clause position only), `io_standard`, `drive`, `open_drain` (clause), `kind`, `read_latency`, `ports`, `read_during_write`, `be` (clause position), `irq`, `level`, `pulse`, `clear`, `consumes`, `periodic`, `noreset`-position `init`, store mode `wrap`, qualifiers `rw ro wo w1c` (per ROWS-B-L1). Add: record keys `from`, `pll`, `buffer`, `sync`, `stretch`, `stages`, `io_standard`, `drive`, `role`, `kind`, `read_latency`, `ports`, `read_during_write`, `be`, `init`, `irq`, `clear`, `consumes`; std predicate `multicycle`; `kit` (the alias in `from: kit.<source>`). Kept heads: `crossing module`, `shared` (plan section 2). Not counted by script.

facts.tsv (`std.facts@n`), admits `regmap_entry`: `in` (arg: const range), `commit` (`at` event, optional `group` ident), `reset_on` (event, bool, or list).

CANON asks (C-1): K8 `Interface@1` optional field `cases: [{ axis, point }]`; K4 row `quartzite -> galena` (v) for a programmed clock band read as `board.<part>.<setting>` (`Register@1`), with the K36 note that it may name no galena carry; K8 or galena 6.7 as the home of `KitFacts@1`. lithos 10.1 release record: one `H_bit` per case point and per `any_of` member (GA-44). lithos 10.2: no pinned engine id exists for the iCE40 nextpnr or for `icepack` (pre-existing gap of GA-37; the iCE40 record's `flow` is written in words).

## 5. Open

- Cuprite port field for a carrier-set supply range (GA-53): galena text names it "the supply range the port declares" and no field name. Align when the cuprite row lands.
- Cuprite: which design a kit board package's `use galena:<design>.interface as fpga_if` resolves to (the importing workspace's design is assumed); a `boot` record in both kit packages (else `unproved: missing_fact <part>.boot` on the first blink, GA-50); the net-level contract for a clock `setting` that yields a set of bands (GA-41).
- GA-44 tier (v0, one build per point) and the rule that a case-bound field is visible only under an elaboration `if` are this package's choice; no audit fixed them.
- GA-41 kit oscillators in iCE40 `@0`: bands are not copied from the data sheet; one conformance design per source is added to the kit's suite.
- 6.0 uses the ECP5 evaluation board; lithos 3.7 (B-L1) uses the iCE40 kit board. Both are written from the section 3 contract; neither was parsed against the other. The `io_standard` in 6.0 is a stand-in until the package rails exist.
- `wrapping int<a..=b>` is a galena extension of `wrapping uN` / `wrapping iN` (N14-L352 lists only those two).
- Not done: compaction S2 (`crossing module`), S3 (`shared`) per plan section 2; inout / open-drain semantics (owner item O4); cards/CARDS.md still holds 36 `q<` and every old spelling (C-3).
