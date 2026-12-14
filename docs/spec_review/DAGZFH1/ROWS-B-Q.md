# ROWS-B-Q -- package B-Q (ticket DAGZFH1, r3 plan Wave B, quartzite)
Status: current

Files edited: 92 files under docs/spec/quartzite/ (every group 00..08 and README.md). New file:
00_front/01_first_programs.md (N14-M234). Not edited: cards/CARDS.md, 05_build_policy_and_semantics/s33_decision_index.md
(Wave C), DECISIONS.md, CODES.md, CANON, 3_a, keywords.tsv, conformance/, board_study/.
No git operation and no frob command was run. No gate, parser or grammar check was run: every fence is unparsed
and hand-checked against the quartzite text only. ASCII, CR and fence balance were checked by script (clean).
Method: one-to-one respellings were applied by script over all files but the two above, then every residue was
read and fixed by hand; normative text was written at the home section of each row.

## 1. Premises checked

| Row | Premise | Verdict | Evidence |
|---|---|---|---|
| N14-Q186 | profile, region, runtime and store-mode words are terminals | CONFIRMED | 2.4 clause table (282 words, profile row an open list) |
| N14-Q187 | `runtime` values need a `.` to be a record | FALSE | `policy` is already a record whose values are bare words (2.6 row "Policy values: bare words; `.trunc` is fmt"). Written: `runtime` values are bare words resolved in the key's schema, as policy values are. Only `tick`/`fine_tick` (a clause chain) and `init` (two juxtaposed calls) change text |
| N14-Q187 | no spread exists for `runtime` | FALSE | 20.4 already had `runtime { ..board.runtime_defaults }`. Renamed `..board.runtime` (R12) and given the bringup rule |
| N14-Q188 | five closed sensor kinds; a general part form exists | CONFIRMED | 12.1 table; 19.1 and 12.4 also had a third spelling, `part w25q128 on board.spi1 cs(..) sck 8MHz`, now the same take |
| N14-Q188 | `calibrate { }` can become an argument | FALSE | it declares typed fields; 2.0 rule 1 has no record literal. Kept as a block after the take call |
| N14-Q189 | ten reaction spellings over one action set | CONFIRMED | 20.1 run_line production, 23.3, 10.2 `lifecycle`, 25.1 `on_invalid`, 21.3 `on_storm` |
| N14-Q189 | `on_panic` folds into the form | NOT DONE | it is a body with a budget, not a choice of action; `runtime { panic: }` is the action. Kept |
| N14-Q189 | `alive_on_error` is independent of `on_error` | PARTLY | N14-Q169 made them independent clauses, but the alive question exists only for `ignore` and `count`. Written as the argument `alive:` of those two actions; `Q37208` keeps its slug |
| N14-Q190 | no payload or loader form; `fixed` has three closed sources | CONFIRMED | 16.1 `blob`, `from fuses`, `from link(..)`; 17.2a `fabric_done` only |
| N14-Q191 | `inside <class>` exists | CONFIRMED | 41.3, on function-pointer types only. `effects(not traps)` rejected (plan R11); `no_trap` stays |
| N14-Q192 | `mode .. power p.m` binds one axis | CONFIRMED | 20.6 production |
| N14-Q193 | `domain speed(..)` has arguments | FALSE | no argument list in any section (20.1, 21.3, 13, 31 name it only). Retired; a speed-paced source is `angle(marks: n)` with a `rate` band |
| N14-Q193 | `tdc` is a declared reference | FALSE | a bare word in three examples. The reference is the source: `before crank` |
| N14-Q194 | `benign(..)` and six positional waiver words | CONFIRMED | 2.4 Waivers row, 21.3, 27.4 |
| N14-Q195 | `unused pins:` / `unused parts:` are items | CONFIRMED | 16.2; `startup.identity` is the same kind of decision and already a policy entry |
| N14-Q196 | quartzite order `: T reset v ro` | PARTLY | one row in 12.3 wrote `reset 0xA0 ro`; 17.1 listed `reset v` as a field fact. 17.2a printed galena's old order; B-G changed it, quartzite now prints the shared row |
| N14-Q197 | a peripheral-input pull has no form | FALSE | cuprite 7.3a `member_ref` already has `as usart1.rx pull(up)` (N14-C81). A take argument would be a second home for a board fact. Written: the take configures the board's pull; no `pull:` argument |
| N14-Q200 | ARMv6-M has no stacked PC | FALSE | 23.3 said the ARMv6-M profile "lists none". The exception frame holds PC and LR on every Cortex-M; the profile lists them |
| N14-Q201 | `low = r` stores a quantity into a `bool` | CONFIRMED | 10.2 table: stored type `bool`, sample type a quantity |
| P3 respell | quartzite writes `q<m, n>` | FALSE | quartzite fixed point is `fixed<iN, f>` with aliases `q15`, `q31`; the only `uq<0,16>` is a citation of galena. Nothing to respell |
| P1 respell | quartzite has glued-`d` units | CONFIRMED | `4ddegC`, `1.6ddegC`, `1ddegC`, 2.3 and 2.6 rows. Respelled per N14-L365 (no A-package had it) |
| plan 10 | three answers on certificate tiers | CONFIRMED | 0.5 (v0: 1, 2, 8; v1: 3-7, 9, 10) against 34.0, 34.4, 34.5 (v0: 1-4, 6, 7, 9; v0.5: `P` solves of 5, 8, 10). 34.4 gives the reason (totality); 0.5 was stale |
| plan 10 | 34.5 has no volts-to-duty | PARTLY | 5.1a already had `(v / v_supply).to(pct<u16>, .round, .sat)`; 34.5 did not use it and wrote `Pwm<V>`, `motor.set(u)` and a bare `u: V` |
| plan 10 | B14.3 `\|>` on a fallible stage | CONFIRMED | `to_spd` is `!NotSPD`; also `$` pipelines are v0.5 and s14 is v0. Rewritten with no pipeline |
| plan 10 | 15.6 lambda in v0 | CONFIRMED | 0.5 admitted only a sensor `map` lambda; 15.6 `residual \|y\| ..` and 17.1 `modify(\|r\| ..)` are v0 text |
| N14-M234 | pin-form PWM take names no commit event | CONFIRMED | 5.1a rules 9, 10: `duty()` needs `commit at <timer>.update`, the pin form names no timer |
| N14-M234 | cuprite `tiny_mcu` can host the first programs | FALSE | its `led` net has no `safe(off:)` (`Q07103`), `btn` has no `active_low`, and no quartzite profile ships for the ATtiny412; the v0 AVR subset also lacks `debounce` and section 19. The programs use `sensor_board` rev b (cuprite 7.19), whose MCU profile v0 ships |
| FIRMWARE | each GAP has no form | CONFIRMED except G12 nominal CAN (`Q06106` exists) and G6 `persist` (12.3 had `config persist(eeprom)` and `assume(persisted)`) |

## 2. Decision rows (for DECISIONS.md)

| Id | Decision | Reason | Where |
|---|---|---|---|
| N14-Q186 | Slot rule. The grammar knows positions; std declares the names. Fact slot `fact := ident ["(" args ")"]` (register, field, region, addrspace, part, bus, peripheral), record value `value := expr` (`runtime`, `policy`, `budget`), reaction action `ident ["(" args ")"]`. Names resolve in `std.facts@1` (name, argument types, admitting kinds or keys). Unknown: `Q20318 fact_unknown` at name resolution with the `R10212` near-miss list. Profile fact words, region capabilities, `runtime` keys and values, and `sat trap` stop being clause words. Source text of facts is unchanged | a new part fact needs no parser, registry or 3.A edit | 2.4, 17.1, 2.1 |
| N14-Q187 | `runtime` is a record like `policy`: bare value words resolve in the key's schema. `tick: periodic(board.tim6, at: 1kHz [, sleep: m])`, `armed(..)`, `polled(..)`, `busy(board.cpu)`, `periodic(<arrow>)`; `init: [zero(.bss), copy(.data, from: flash)]`. `runtime { ..board.runtime }` spreads the part profile's `runtime_default { }`. Under `#![profile(bringup)]` an absent block is that spread at grade `sketch`; `--release` wants it written | R12; newbie QUIT "10 setup lines" | 20.4, 27.3a |
| N14-Q188 | A sensor is a take on a channel: `board.adc1.ch(4).sense(..)`, `board.i2c1.part(p, at: a, ..)`, `.capture(..)`, `.pulse(..)`, `.count(..)`, each returning `Sensor<Q>`. The `sensor` declaration and its 21 header clauses are retired; every clause `k v` is the argument `k: v`. Kinds are open (whatever a facet declares). `calibrate { }` stays a block after the call. Under bringup a chain-less `sense` take defaults `rails: 0`, `noise:` (profile) and skips the alias check, at grade `sketch` | one take form; monitor ICs, thermocouple converters, AFE taps need no sixth kind | 12.1, 12.2, 12.3, 19.1 |
| N14-Q189 | One reaction form `on <event_set> -> <action>` on a run line or arrow (`.fault`, `.error`, `.overrun`), a part take (`.init_error`, `.unloaded`), a `source` (`.storm`, `.lost`), a `shared` (`.fault -> init`), a `state` (mode entries, program events, `.nonfinite`), a `calibration` (`.invalid`), a mode (unchanged). Arguments are named: `restart(max: n, within: d, then: ..)`, `count(c, consecutive: n, then: .., alive: true \| false)`. `state x: T = v on [..] -> init \| e \| track(e);` replaces the `lifecycle` block; events are written `.e` everywhere. New: `on .overrun -> skip_release(consecutive: n, then: ..) assumed(..)` on a handler whose actuator writes are one commit group: the next arrival is dropped, the commit lands one period late, a second expiry escalates; counted waiver, RTA printed as holding outside overrun windows. `on_panic { }` stays | R10; vet 12 | 23.3, 20.1, 20.2, 10.2 |
| N14-Q190 | Loaded parts with no loader construct: payload `const x: []u8 at flash = from <carry> \| blob("..")`; facet `sequence load(image)` and `ready(pin.done)`; typestate `Fpga<Unconfigured \| Configured>`, `load(..) within d`, `load:` on the take. Proves cuprite's `loaded` row (`quartzite:<fw>.proof.loaded.<part>`); `fabric_done` is the self-configured case. `on .unloaded -> ..` required where the part has a done signal. IO engines are the same pieces at v0.5 with `Sm<Empty \| Loaded>` | R4; FIRMWARE G1, G2 | 19.3, 17.2a |
| N14-Q191 | Function kinds 11 -> 5: `fn`, `pure fn`, `const fn`, `anytime fn`, `no_trap fn`. Context is the clause `inside <class>` after the signature, checked at the declaration, inferred from bindings where unwritten, required on `pub` driver functions and non-task function-pointer types. Classes `interrupt`; v1 `syscall thread deferred nmi entry`; facets may add classes | R11 | 15.1, 2.4, 20.2, 41.3 |
| N14-Q192 | `mode m { case <axis>.<point> }`, once per axis; `<axis>` a `power_modes` alias or `board.<axis>`. `.program` axis: the mode owns the select nets (consumed, written at S4 and at each transition), every mode names a point, the mode graph proves cuprite's `program_select(<axis>)` rows; a handle on a net the point gives to another master must be released and its holder dormant (`Q34438`). Other axes: claimed on the `entry` mode, checked at S1 where readable, else one counted waiver. `power p.m` retired | R3; FIRMWARE G8 (second bus master) | 20.6 |
| N14-Q193 | `source s: event(e) domain angle(marks: n [, gap: k]) rate <band> on .storm -> .. on .lost -> ..;`. `rate` upper end is the old `max_rate`; a lower end arms a lost-source timeout and requires `on .lost`. Reference = first mark after the gap (every mark with no gap). `at angle a before \| after <source>`. `teeth`, `max_rate`, `tdc`, `domain speed` retired | one cyclic-source form covers crank wheels and mains zero-cross | 20.1, 21.3, 13 |
| N14-Q194 | `bound n assumed(benign, because:, expires:)`; `benign(..)` retired. The leading words of `assume(..)` (`access persisted ordering bound model_fidelity discontinuous`) are registry slugs, not positional keywords; unknown slug `Q20319 waiver_slug_unknown` | one waiver shape | 2.4, 21.3, 27.4 |
| N14-Q195 | `pins.unused: pull_down \| analog` and `parts.unused: hold_reset \| init \| leave assumed(..)` are policy entries; the two `unused ..:` items are retired. Codes `Q07104`, `Q37224` unchanged | one home for decisions | 16.2, 27.5 |
| N14-Q196 | Register and field rows in the shared order `[register] NAME [@ off]: Type access [= reset] <facts>;`; `reset v` as a fact is retired; 17.2a prints the same row for a galena `regmap` | R6 | 17.1, 17.2a, 12.3 |
| N14-Q197 | Refused as planned (premise false). The pull of a peripheral input is the board member's `pull(up \| down)` (N14-C81); the take configures it at S4; no `pull:` argument; `Q27002 pin_pull_cleared` covers it | rule 6: one home | 5.1 |
| N14-Q198 | `Q34501` and `Q34502` print the three largest terms of the last iterate with their source (`program`, `profile <pkg>` with grade, `bus`) and say when the row fits on program numbers alone. Under bringup that case is `report`. Measured values enter only through the locked `TestResult` carry | vet 6 | 21.3, 27.3a, s32 |
| N14-Q199 | Scope sentences: OS-hosted processors are no quartzite target in any tier (31.2.37); quartzite defines no IO-engine language (31.2.36) | RECON qz 4 | 31.2 |
| N14-Q200 | `let bb = board.blackbox;` is `?BlackBox`, validated, copied and marked read at S1. `qz blackbox [--probe p]` reads it from the host and checks the image hash. ARMv6-M profiles list PC and LR (exception-frame words) | vet 14, 18 | 23.3, 16.2 |
| N14-Q201 | `hyst(on: lo > a, off: hi < b)` / `hyst(on: hi < a, off: lo > b)`: each edge names the bound it compares; other shapes `Q25612`. A store mode whose sample type differs from its stored type (`hyst`, `kalman`, `madgwick`, `mahony`) is fed with `x.feed(s)`; the others keep `=`; the wrong one is `Q25613` | poll P7 | 10.2 |
| N14-Q202 | Doc hook only: `Saturating<T>` states a duty; an integrator that feeds it must read `.sat` (`Q26502`) | poll P10 | 34.0 |
| N14-Q203 | Scope sentence: a co-processor that is not a quartzite program is a part on a bus or a link-proto face (31.2.38) | plan 4a | 31.2 |
| N14-Q204 | Kernel table (owner decision N14-L344): the lowering of every `vec`/`mat`/factorization operation is a function of operand types only; no optimiser pass, no value-pattern recognition. Table in 14.5; new closure row `A * S * A.T` -> `sym`; `linalg:` report table; accelerators implement rows, never named in source (v0.5; unbounded approximation `Q25714`); `banded` v0.5 | owner: matrix optimisation lives in the type system | 14.5, 14.1 |
| N14-Q205 | Irreversible actuation: `board.<inst>.one_shot()` -> `OneShot`; `arm(hold:)` -> linear `Armed` token; `fire(for:)` consumes it; mode item `arms [..]`; refusals `Q43019`, `Q43020`, `Q34715`, `Q34716`, `Q34717`. Proves cuprite `one_shot` row (CU-B7). v0 | safety; plan 11 | 19.4, 20.6 |
| N14-Q206 | A profile route may be realized by a DMA constant write (`route a -> b via dma_write(REG, v) handles(e)`); the program writes the plain arrow. v0.5 | FIRMWARE G7 (moteus) | 22.3 |
| N14-Q207 | `ring<T, N, parts: k>`, events `part`, `take_part()`, facet `dma_mode: circular \| swap`; hold bound `(k - 1)` part periods, code `Q34511`. v0.5 for `k > 2` | FIRMWARE G7 (nRF EasyDMA) | 19.1 |
| N14-Q208 | Stored configuration: `config: <const>, nvm: verify \| program(max: n)` on a part take with `persist` fields; `Q27215` without `nvm:`; export `quartzite:<fw>.<part>.settings` for cuprite `settings .. from register(..) \| otp(..)`. `verify` v0, `program` v0.5 | plan 11 (gap 12) | 12.3 |
| N14-Q209 | CAN FD: `data_bitrate:`, `data_sample_point:` on the CAN take; same search; `Q06111 can_fd_loop_delay` from the transceiver facet. v0 where the controller facet ships | FIRMWARE G12 | 12.3 |
| N14-Q210 | LIN is a UART capability `lin(break:, detect:)` plus `std.lin`; no bus kind; hand-timed break refused. v0.5 | FIRMWARE G12 | 12.3 |
| N14-Q211 | Board identity from an analog level, `identity: level(<chain>, bands: [..])`, read in S2. v0.5; cuprite export not yet specified | FIRMWARE G9 | 16.2, 31.1.49 |
| N14-Q212 | 31.3: one row per FIRMWARE.md need with its decision and tier; new 31.1.45..50 and 31.2.36..43; 31.1.36 reworded (axes are v0 by N14-Q192; one image over several points is v0.5). USB (31.2.40) and cycle-exact code (31.2.39) stay out and name the owner | owner instruction: no C, asm, intrinsics or USB in v0 | 31 |
| N14-Q213 | Consistency fixes: 0.5 certificate tiers follow 34.0 (v0: 1-4, 6, 7, 9; v0.5: `P` solves of 5, 8, 10); v0 lambdas are those in a std-typed slot (`map:`, `residual`, `modify`); B14.3 without a pipeline; 34.5 uses the 5.1a duty conversion, `V<f32>`, `x.feed(..)`; `spd<N, T>`, `chol<N, T>` written with their element type | plan section 10 | 0.5, 14, 34.5 |
| N14-M234 | Front copy of G.0: `00_front/01_first_programs.md` (what exists; blink, button, analog read and print, fade on `sensor_board` rev b with the board deltas; bringup omissions and the release form; Arduino table; quick reference). `<channel>.update` names a channel's timer update event. `every >= d` glossed as a rate limit. G.1 gains "what a first spin may omit". Bringup gains a third class (defaults at grade `sketch`): `Q37209`, `Q27201`, `Q07202`, absent `runtime` | newbie audit | 00_front, 5.1a, 27.3a, app G |

## 3. Codes

New (all quartzite; numbers at or after the RENUMBER v23 "next free" list; none is in CODES.md):

| Code | Stage | Section |
|---|---|---|
| `Q06111 can_fd_loop_delay` | 0 | 12.3 |
| `Q20318 fact_unknown` | 2 | 2.4, 17.1 |
| `Q20319 waiver_slug_unknown` | 2 | 2.4 |
| `Q25612 hyst_edge_not_certain` | 2 | 10.2 |
| `Q25613 store_mode_feed_spelling` | 2 | 10.2 |
| `Q25714 kernel_approx_unbounded` | 2 | 14.5 |
| `Q27215 decision_nvm_policy_missing` | 2 | 12.3 |
| `Q34030 context_class_not_admitted` | 3 | 15.1 |
| `Q34436 mode_case_duplicate`, `Q34437 mode_case_missing`, `Q34438 handle_live_in_foreign_case` | 3 | 20.6 |
| `Q34714 overrun_skip_not_commit_group` | 3 | 20.2 |
| `Q34715 one_shot_holder_restartable`, `Q34716 arm_and_fire_one_release`, `Q34717 one_shot_armed_outside_mode` | 3 | 19.4 |
| `Q34818 source_lost_unhandled`, `Q34819 angle_exceeds_mark_pitch` | 3 | 20.1 |
| `Q37225 loaded_part_not_loaded`, `Q37226 decision_unloaded_missing` | 3 | 19.3 |
| `Q43019 one_shot_taken_as_output`, `Q43020 one_shot_paths_not_independent` | 4 | 19.4 |

Rows are added to section 32 (stage files). Changed text, same code: `Q34501` (witness), `Q34426` (`case pm.<p>`),
`Q34511` (`(k - 1)` part periods), `Q37208` (`alive:` argument), `Q07104` and `Q37224` (policy entries), `Q27207`,
`Q27209`, `Q27212` (take arguments), `Q34815` (`rate`), `Q03529` (`unused { }: nc`). Obsolete: `Q20302
spelling_kelvin_as_delta` no longer fires in a difference slot (N14-L365); retire or narrow it in C-2. No retired
spelling gets a `Q103nn` code: plan decision 2 folds them into the kernel retired-spelling code with the 3.A row
as argument.

## 4. Retired spellings (3.A rows, each with a fix-it; one conformance case each)

| Old | New | Row |
|---|---|---|
| `sensor n: adc <ch> ref R rails k .. { divider = e; map = f; }` | `let n = <ch>.sense(ref: R, rails: k, .., divider: e, map: f);` | N14-Q188 |
| `sensor n: adc <ch> from <chain> [oversample n via hw] ..;` | `let n = <ch>.sense(from: <chain>, oversample: n, via: .hw, ..);` | N14-Q188 |
| `sensor n: part p on <bus> @ a reset via(..) mode .m ready via pin;` | `let n = <bus>.part(p, at: a, reset: via(..), mode: .m, ready: .pin);` | N14-Q188 |
| `part p on <bus> cs(pin) sck f`, `.. on rail r` | `<bus>.part(p, cs: pin, sck: f, rail: r)` | N14-Q188 |
| `sensor n: capture t on p edge .e {map}`, `pulse p echo(q) max d`, `count t per_rev n` | `t.capture(on: p, edge: .e, map: f)`, `p.pulse(echo: q, max: d)`, `t.count(per_rev: n)` | N14-Q188 |
| `on_fault a`, `on_error a`, `on_init_error a` | `on .fault -> a`, `on .error -> a`, `on .init_error -> a` | N14-Q189 |
| `restart(max: n within d, ..)`, `count(c, max: n consecutive, ..)` | `restart(max: n, within: d, ..)`, `count(c, consecutive: n, ..)` | N14-Q189 |
| `alive_on_error .yes \| .no` | `alive: true \| false` in the `ignore` or `count` action | N14-Q189 |
| `on_storm .mask_for(d) \| .count \| .escalate` | `on .storm -> mask_for(d) \| count \| escalate` | N14-Q189 |
| `shared x: T = v reinit_on_fault;` | `shared x: T = v on .fault -> init;` | N14-Q189 |
| `state x: T lifecycle { init = v; reset_on [e, ..] to t; on_nonfinite to u; }` | `state x: T = v on [.e, ..] -> t on .nonfinite -> u;` (bare event names gain `.`) | N14-Q189 |
| `calibration .. on_invalid m { }` | `calibration .. on .invalid -> m { }` | N14-Q189 |
| `interrupt fn f(..) { }` (and `syscall thread deferred nmi entry`) | `fn f(..) inside interrupt { }` | N14-Q191 |
| `mode m power pm.x { }` | `mode m case pm.x { }` | N14-Q192 |
| `domain angle(teeth: n - k)`, `max_rate r`, `at angle a before tdc`, `domain speed(..)` | `domain angle(marks: n, gap: k)`, `rate ..=r`, `at angle a before <source>`, `domain angle(marks: n)` | N14-Q193 |
| `bound n benign(because: ..)` | `bound n assumed(benign, because: ..)` | N14-Q194 |
| `unused pins: input pull_down;`, `unused parts: leave assumed(..);` | policy `pins.unused: pull_down`, `parts.unused: leave assumed(..)` | N14-Q195 |
| `register N @ off: T reset v ro ..;`, field fact `reset v` | `register N @ off: T ro = v ..;`, `F: T rw = v` | N14-Q196 |
| `tick: board.t at f periodic [in sleep(m)]`, `tick: board.cpu busy`, `tick: <arrow> periodic` | `tick: periodic(board.t, at: f [, sleep: m])`, `tick: busy(board.cpu)`, `tick: periodic(<arrow>)` | N14-Q187 |
| `init: zero(.bss) copy(.data from flash)` | `init: [zero(.bss), copy(.data, from: flash)]` | N14-Q187 |
| `..board.runtime_defaults` | `..board.runtime` | N14-Q187 |
| `hyst(on_below: a, off_above: b)`, `hyst(on_above: a, off_below: b)` | `hyst(on: hi < a, off: lo > b)`, `hyst(on: lo > a, off: hi < b)` | N14-Q201 |
| `x = sample;` into `hyst`, `kalman`, `madgwick`, `mahony` | `x.feed(sample);` (`Q25613`, not a 3.A row) | N14-Q201 |
| `5ddegC` | `5K` in a difference slot, `delta(5K)` elsewhere | N14-L365 |

## 5. Registry (keywords.tsv, facts.tsv; C-2)

- Remove quartzite fixed-job words `interrupt`, `syscall`, `sensor` (70 -> 67).
- Remove clause words: `on_fault on_error on_init_error alive_on_error max consecutive then`, the action words
  (`degrade restart reset_system reset_after halt safe_state mask_source ignore count mask_for escalate`, now std
  action rows), the 21 sensor header words (`calibrate` stays, as a declaration clause), `sat trap` (std store
  modes), `reinit_on_fault`, `lifecycle reset_on on_nonfinite`, `unused`, `speed max_rate on_storm`, the 33
  `runtime` words, `power`, the 16 region capabilities, the non-head profile words. Add: `on` (run line row),
  `rate` (source), `case` and `arms` (mode). 2.4 prints 125 clause words plus the open profile heads; the count
  was made by hand from the rewritten rows and is to be regenerated.
- `facts.tsv` (`std.facts@1`) seed for quartzite: every former profile fact word of the 2.4 list, the 16 region
  capabilities, the `runtime` keys and their value rows (`periodic armed polled busy zero copy wfi sleep loop
  save_in_isr reset_after halt reset_system measured exact bounded blackbox none icache dcache tail`), the reaction
  actions with their events, the context classes, `dma_mode`, `lin(..)`, `nvm` values, `runtime_default`.
- Waiver registry: slugs `benign access persisted ordering bound model_fidelity discontinuous cal_relaxation`.

## 6. Notes for Wave C and other packages

- cards/CARDS.md and s33 were not touched: every retired spelling above still appears there (C-3, C-1). Section
  32 was respelled; CODES.md repeats its old text (C-2).
- lithos 3.7 (B-L1) wrote `pins.unused: .pull_down`; quartzite policy values are bare words: `pins.unused: pull_down`.
- CANON K4 rows needed: `galena -> quartzite: bitstream` (role image; 19.3 assumes `galena:<design>.bitstream`
  exists as a carry, and B-G found the galena load verb is v1, so the export itself is unconfirmed);
  `quartzite -> cuprite: <part>.settings` (N14-Q208); `quartzite:<fw>.proof.loaded.<part>` and
  `quartzite:<fw>.proof.one_shot.<inst>` as proof ids (K1).
- cuprite: `identity: level(<chain>, bands: [..])` (N14-Q211) has no cuprite production; 7.3 `value_src` has no
  analog source. `tiny_mcu` (7.19): `led` needs `safe(off: low)` and `btn` needs `active_low` before quartzite
  can use it; its text says it serves quartzite G.0, which uses `sensor_board` instead.
- cuprite 7.4 says a quartzite `mode .. case` "returns the proof" for `program_select(<axis>)`; 20.6 states how
  (select nets consumed by the mode block). Not cross-read line by line with B-C's final 7.4 and CU-B7 text.
- `cuprite:blinky@r1` (G.0) is still a fixture defined by prose with no printed source (B-L2 note). Not fixed.
- Conformance: one case per new code and per 3.A row; C53701..C53706 quartzite fixtures use `sensor` and old
  run-line words.

## 7. Refused or not done

- N14-Q197 as planned (second home for a board fact).
- `on_panic { }` not folded into the reaction form; `unreachable(because:)` and `atomic` left alone (plan R-rows).
- No `C`, assembly, intrinsic or USB form added to any tier; 31.2.39 and 31.2.40 say so and name the owner.
- v0 AVR subset not widened: it lacks `debounce`, section 19 and 22, so no first program is written for AVR.
- No board stub, bootloader jump, AMP or SoftDevice form (owner item O7).
- `Q20302` not retired here (CODES is Wave C).
- Profile declaration heads in 2.4 are listed from the examples, not enumerated against the productions of
  16, 17, 18, 21.1, 24.1, 24.1a.

## 8. Open

1. `skip_release` leaves the rows below the handler unproved inside an overrun window (stated, counted). Owner
   may prefer no such reaction.
2. `OneShot` rule 2 forbids arm and fire in one release; a design that must fire within one control period of
   arming has no form.
3. `runtime_default` in a part profile is new text in 20.4 only; 16.1 does not list it among profile items.
4. The bringup third class makes a deadline default (`Q37209`) and lets a transcribed-number RTA miss build.
   Both relax 27.3a's "no timing refusal"; owner to confirm.
5. 14.5 work formulas are orders of magnitude, not audited counts; `banded` has no closure table yet.
6. `identity: level(..)`, `leaves clock.<node>: tol(..)`, `lin(..)`, `dma_write(..)` are named with one sentence
   each (v0.5); none has a grammar production.
7. First programs assume `lib.st.stm32g474ceu6` ships a `runtime_default` and that `board.pa9`, `board.vrefint`,
   `board.iwdg` resolve on `sensor_board` as they do on section 1's `monitor_board`; the two boards differ in name
   and the spec never says they are one.
8. The clause-word count (125) and the 2.4 tables are hand-made; `tools/grammar/check_keywords.py` was not run.
