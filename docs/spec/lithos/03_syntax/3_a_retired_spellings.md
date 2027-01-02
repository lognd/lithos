Up: [3. One syntax](README.md) | Prev: [3.8 Decisions applied](3_8_decisions_applied.md) | Next: [Shared grammar](grammar.ebnf.md)

# 3.A Retired spellings

Status: current

One row per construct whose spelling is retired. "retired" is a spelling no file may use; "use" is the only spelling any specification or source file uses. `lithos fmt` rewrites a retired spelling where the rewrite cannot change meaning (each such rewrite is a fix-it of a registered code, CANON K30 rule 8: a slug rename is a retired spelling with a fix-it for one edition); otherwise the retired spelling is refused with the code named. The handoff glossary carries the same list word by word. This appendix is not a migration guide from other tools: the product specifications carry those tables (galena 6.3 Verilog and SystemVerilog forms, quartzite From C rows; decision Q460). A row that names no code of its own is `R10214 other_language_word` with the row as its argument and the "use" cell as its fix-it (decision N14-L358); a front end with no edition switch reports it as an error at stage 1 and does not go on to read the retired form (decision N14-Q251).

## Family-wide

| Retired | Use | Rule |
|---|---|---|
| `[a, b]` as a quantity interval | `a..=b` (`R10317 bracket_as_interval`) | brackets are vectors (CANON K15) |
| `lo..hi` for a closed quantity interval, `..40pF`, `lo..` open ends | `lo..=hi`; `0pF..=40pF`; a one-sided bound is a comparison in a `require` | closed interval, no open ends |
| `75..80degC` distributed suffix | `75degC..=80degC` | units on every value |
| `enclosure [lo, hi]` in carry records | `enclosure lo..=hi` | one interval spelling |
| `100k`, `4.7u`, `4k7`, `220R`, `2k` | `100kohm`, `4.7uF`, `4.7kohm`, `220ohm`, `2_000` | no bare prefix |
| `100.mhz`, `4.kib`, `10.ns` | `100MHz`, `4KiB`, `10ns` | one quantity literal |
| `R` ohm alias, `1MEG` | `ohm`, `1Mohm` | case-sensitive units |
| `5ddegC`, `5K` as a free-standing temperature difference | `5K` in a difference slot; elsewhere an annotated binding (`let d: K<delta> = 5K;`) | the kind comes from the type, not the unit (N14-L365, N14-L371) |
| `kPa_abs`, `scfm` | `kPa` absolute, `kPag` gauge, `kPa` in a difference slot for a drop (N14-L365); volumetric flow with declared reference | pressure kinds |
| `()` as a type or value, `?()`, `push(())` | `void`, `?void`, `push()` | one unit spelling family-wide; `()` is only an empty list (`R10208 unit_type_parens`) |
| `#()` | omit the list | `#( )` is written only when it holds an entry (`R10209 elab_list_empty`) |
| `f(a: 1, x)`, `(port: e, ..bus)` | `f(x, a: 1)`, `(..bus, port: e)` | positional and spread first (`R10210 argument_positional_after_named`) |
| `source("..")` outside a CANON K34 term | `source ".."` | one canonical form; fmt rewrites |
| `key: value` as a clause (`ref: pad`, `dead_time margin: x`, `coupling: .common_shaft`) | `ref .pad`, `margin x`, `coupling .common_shaft` | a clause never takes a colon |
| a bare closed-set word as a value (`align: center`, `dielectric: x7r`, `bound: lower`) | `.center`, `.x7r`, `.lower` | a bare word in a value position is a reference |
| `\|x\|` magnitude | `abs(x)`, `norm(v)` | the bars are the lambda |
| `#fw=`, `#board=` subject keys | name the subject (`for quartzite:<program>`) | `#fit=` is the only key (CANON K1) |
| a bare `..` or `...` as a placeholder in an example | a `// ..` comment, or a `text` fence | `..` is the range, spread or rest token |
| `.hema`, `.fl`, `.gal` file extensions; fence tag `qz` | `.hem`, `.flu`, `.gln`; fence tag `quartzite` | one extension and one tag per language (lithos 10.1) |
| worst-case only; `Stat<Q>` as second-class `.rss`/`.sens` that cannot be proved | `Band<Q>` with `.wc`, `.stat(k sigma)`, `.sens`; sources `+/- d ~ norm(k sigma)`, `~ uniform`, `~ lognorm(k sigma)`, `~ trunc(..)`; claims `at wc` (default), `at rss(k sigma)` or `at q(p)` grade `estimated`, posture `statistical(..)` | 3.4 |
| `.rss` accessor | `.stat(3sigma)` (confidence always written) | 3.4 |
| `gauss(..)` for a normal source | `~ norm(k sigma)`; `lithos fmt` rewrites it (`R10318 retired_distribution_word`) | one distribution vocabulary |
| raw `f32`/`int` in a physical position, `as` casts, `from_native` | typed quantity with unit, kind, domain, frame; `.to(..)` with a method | type spine (3.5) |
| `tf<s>` on sampled data, `fft` result times a signal, vectors with no frame | named transform with method (`.to(z, ts, .tustin(..))`, `.fft(window: ..)`), `in frame.x` on every vector | type spine |
| `Hz` and `rad/s` interchangeable, `N*m` and `J` interchangeable, `dB` as a number | distinct kinds; `.tangential(r)`, `.to(J)` (explicit), `.db(ref:)`/`.linear()` | type spine |
| `tf<z, fs>`, `tf<z @ fs>` | `tf<z, ts: 1ms>` | sample interval parameter |
| `forall states`, `in every power_mode`, `in power_mode run` | `over boundary.states`, `over power_mode`, `over power_mode.run` | one quantifier clause |
| `const assert expr;`, unnamed `require margin >= 0.0`, `ensure` | `require name: expr;` | named obligation |
| `waive Gxxx because ".."`, `review:` on a waiver | `assume(slug, because: "..", expires: "2027-03-01");` or `assumed(slug, because: "..", expires: "..")`, the slug from the diagnostic registry | one Waiver record |
| `budget { .., waivers: 0, dep_waivers: 0 }` | `policy { .., waivers: 0, dep_waivers: 0, retire_waivers: 0 }`; `budget` holds resources only | ceilings are policy (CANON K10) |
| test results `scenario_result`, `test_result`, `ladder_result`; posture `tested(host)`; verdict `flaky`; `inputs_hash` | `TestResult@2` (bench results included); `simulated(<backend>[, runs])`; `fail(tool_defect)`; `request_hash` | one testing model ([lithos 11](../11_testing/README.md)) |
| `requires: bench [..], twin [..]` | `requires: tests [bench(a, b), twin(c)]` | one release test list |
| `requires: ladder [..]` as a test list | `requires: ladder [<claim>: residuals_closed_except [<term>..]] envelope { .. }`: the residual premises of a release, not tests | CANON K10, K35 |
| `test name over x: Domain { }` | `test name forall x: Domain { }` | `over` is the claim quantifier |
| L0-L4 test grades; the step word of the ladder used for test levels | levels `sim`, `twin`, `bench` (`level=`, `--level`; `T50101 level_cannot_run`, `T50102 unobservable_at_level`, `T50201 level_order`, `T50202 level_not_satisfied`); `rig` and `article` are bench scopes | CANON K12 |
| `retire: pil` | `retire: twin` | CANON K12 |
| `never` as a retire level | `retire: premise(<reason>)` (`R26327 widening_unretirable`) | CANON K10 |
| `fid`, `fid=`, `at fid covers [..]`, `open(fid)` | `fidelity`, `fidelity=`, `at fidelity covers [..]`, `open(fidelity)` | a printed key, spelled out |
| `#rung=`, `#env=`, `lowering=`, `#fidelity=` subject keys | `#fit=<n>` on `#fit` subjects only; `fidelity=` derived on results | CANON K1 |
| `gated_debt` | `gating_debt` | CANON K35 |
| `valid_t:` (hematite), `state_box:` (fluorite) | `valid: { <axis>: a..=b, .. }` on any narrowed record; `R25901 temperature_not_covered` outside it | one validity box |
| `from: a, to: b` or `path: a -> b` on a network element | element chain `a: K { .. } -> b: K { .. } -> ..;` in the net body | one edge spelling |
| `assume_access`, `assume_timing`, `assume_persisted` | `assume(access: k, because: "..", expires: "..")`, `assume(persisted, because: "..", expires: "..")` | waiver forms |
| `evidence: trace`, `evidence derived spice.transient(..)` | `evidence <binding>` (a named `derived` binding; `evidence derived <call>` only for a carry another verb writes, 3.6) | evidence clause |
| `discharged_by: quartzite:x` record key; `discharged_by` clause; `discharges` | `proved_by quartzite:x` clause on `require`; `require .. proves <ref>;` on the proving side | clause form; one word family (prove, proved, proves, prover) |
| `discharger`, `discharge` (prose) | `prover`, `prove`; "the proving stage" | one word family |
| `*_undischarged` slugs | `C53722 dead_time_unproved`, `C53808 panic_path_unproved`, `C53905 thermal_intent_unproved`, `C53723 regen_latency_unproved`, `C53724 settle_window_unproved`, `R26301 export_unproved` (numbers unchanged) | CANON K13 |
| artifact / `contract_digest` / `obligation_result` as three concepts and kinds | one `carry name: Type role value \| intent`; proofs `Proof@1`; one `.lart` file per carry; one `use` import | unified carry |
| `contract x: Kind { }`, `external ..`, galena `interface` keyword, hematite `envelope` kind | an authored `value` carry with `computed_from: []` (`Interface@1`, `MechIntent@1`) or an `Obligation@1` row | 3.6, Authored carries and intents |
| emitted artifact lists (`emits: board_netlist, pin_map ..`) as prose | `carry board_netlist: BoardNetlist role value = ..;` per emitted item | value carry |
| a proof written by a product by hand | `require .. proves <ref>;` (or a row the proving stage proves) emits the `Proof@1`; never hand-written (`R26204 proof_hand_written`) | proof carry |
| `pins:` (carry envelope field) | `computed_from:` (`R26337 computed_from_missing`) | CANON K36 |
| `Obligation@1.names` | `named_carries` | CANON K8 |
| `driver_config@1`, `lowering_manifest@1` | `DriverConfig@1`, `LoweringManifest@1` (row names `driver_config`, `lowering_manifest` unchanged) | CamelCase schema names |
| `body_hash` as the carry identity | `hash` (ledger identity), `request_hash`, `self_hash`; `body_hash` only as the K7 semantic hash on `Plant@1`, `Fit@1`, `TestResult.models[]` | CANON K7, K8 |
| `lithos-artifact N` header; `lock:` header field | `lart N`; none (lock state lives in `lithos.lock`) | carry file ([lithos 4](../04_regolith/README.md)) |
| `rebase` (verb), origin `rebased` | `rebind`, origin `rebound` | decision Q605 |
| `shadow` (coherence keyword) | derived, never authored; `commit at <event> [group g]` | CANON K25 |
| `centre`, `centre-aligned`, `align: centre` | `center`, `center-aligned`, `align: .center` | one spelling |
| `tPD`, `tPD_margin_ratio` | `t_pd`, `t_pd_margin_ratio` | snake_case |
| `source: authored because: ".."`, `source: mmpds_ref("..")` | `source "free text"`, `source mmpds("..")` (or the parenthesized `source(..)`) | provenance clause (3.6) |
| `typ` as a value | refused; write an interval or a based value; a typ-only datasheet row enters through the K9 typ-only term | CANON K9, K31 |
| `use board;` (a per-language board file) | `use cuprite:<board>@<rev>.board_netlist as board;` | carry import |
| `use cuprite:dev_board@c.board_netlist;` (no local name) | `use cuprite:dev_board@c.board_netlist as board;` | a carry `use` binds with `as` |
| `use std::pll`, `path::item` | `use std.pll;`, `use path.{a, b};` | `.` paths |
| `lock: optional;`, any source `lock` key, a `[lock]` manifest table | removed; `lithos.lock` entries written by `lithos lock <subject>` (re-issued with `lithos derive --relock <subject>`) | one lock home (CANON K21) |
| `#` comments, `/* */` | `//` only | one comment form |
| a run of `//` lines before an item as its documentation | `///` item doc, `//!` scope doc; dangling doc is an error | doc comments |
| `#[disabled]`, comment-out, `/* */` around dead code | `#[when(variant: ..)]`, or delete (version control keeps it) | no disabled code |
| free-form attributes, unknown names ignored | core directive set (3.2.2) plus namespaced per-language directives; unknown is an error | directives |
| `name = value` named arguments, `key = value` records | `name: value`, `key: value,` | named args |
| `warn` lint level | `off \| report \| error`; waivers counted | no warnings |
| `qz fmt`, `gal fmt`, `gln fmt` | `lithos fmt` (product binaries call it) | one formatter |
| `proved(formal, k)`, `proved(bmc, k)` | a formal result has posture `model_derived` and grades `estimated`; bounded model checking has posture `simulated(bmc, depth: k)` and grades `estimated`; a bounded proof carries the `proved(bound)` row marker | one grade lattice (3.6) |
| `pass`/`fail` as claim outcomes, `proved` without a certificate | `refuted(<witness>)`, `proved` (kernel-rechecked certificate), `unproved: <what>` | three outcomes |
| numeric priorities (`priority: 3`) | removed; order is declared by the construct that needs it (quartzite modes, supervision groups) | no magic numbers |
| `expect n: within d after ev: P;` | `expect n: eventually (P) within d after ev;` | one colon per expectation (lithos 11.2); refused `R10201 syntax_unexpected` |
| `2counts`, `0Nm` | `2count`, `0[N*m]` | units do not inflect and each table symbol has one spelling (3.2); `R25313 unit_unknown` |
| `route c1.red p1.vin -> p2.vin;` | `route c1.red: p1.vin -> p2.vin;` | a conductor and its path are a name and a value (cuprite 7.3a) |
| one flat keyword list reserved everywhere | three word classes: the 19 reserved words everywhere (the 14 G words and `orelse catch try else within`, `R10102 reserved_word_as_name`), item heads at item start in their own product (`R10204 keyword_foreign`), clause words after their introducer (3.2) | lexical word classes |
| one word `profile` for the numeric setting, a quartzite language mode, a fact-layer package and a galena vendor package | regolith `numeric profile`; quartzite language profile `#![profile(bringup)]`; fact layers for packages; galena `target kit` (`vendor:<family>@<version>`) | one meaning per word |
| the straddle reason of `inconclusive(..)` named after quanta | `inconclusive(uncertainty)` | metrology word |
| the model-fit verb named after metrology | `lithos identify`; a fit outside its box is `R26326 fit_escapes_envelope` (`F52201 identify_valid_box` is retired, see the retired table of [CODES.md](../../CODES.md#retired-dropped-and-vacant-numbers)) | metrology keeps its own verb |
| `cal: none` as an instrument row | not legal; an on-target counter at PIL is `simulated(target(<mcu>), runs)` | CANON K16 |
| `temp_assumed u1: 85degC ref .pad ..;` | `require part_temp u1: <= 85degC ref .pad ..;` | r3: N14-L346 |
| `part_temp lug: a..=b ..;` | `require part_temp lug: a..=b ..;` | r3: N14-L346 |
| `drive_limit p: 0W..=160W ..;` | `require drive_limit p: 0W..=160W ..;` | r3: N14-L346 |
| `require duty_max <= x ..;` | `require duty_max: <= x ..;` | r3: N14-L346 |
| `dead_time margin ..;` | `require dead_time: ..;` (claim text: B-C N14-C114) | r3: N14-L346 |
| `{ k: v, source "..", }` | `{ k: v } source ".."` | r3: N14-L347 |
| `valid { a: .. }`, `valid <box>;` | `valid: { a: .. }` | r3: N14-L348 |
| `mode m power pm.x` | `mode m case pm.x` | r3: N14-L349 |
| `cool: ta cases { run: full, sleep: idle }` | `cool: ta` and `states: [full: { case: ta.run }, idle: { case: ta.sleep }]` | r3: N14-L349 |
| `led0: out bool io_standard lvcmos33 drive 8mA` | `led0: out bool { io_standard: .lvcmos33, drive: 8mA }` | r3: N14-L350 |
| `register N @ off: T reset v ro` | `register N @ off: T ro = v` | r3: N14-L351 |
| `n: ro T @ off = v` | `n @ off: T ro = v` | r3: N14-L351 |
| `state x: u27 wrap = 0` | `static x: wrapping u27 = 0` | r3: N14-L352 |
| `state x: T = v;` (quartzite storage in a task or handle body) | `static x: T = v;`; the old keyword is `Q20322 storage_keyword_state` | release 1 row B4: N14-M252 |
| `e orelse h` where `e` is a `T!E` (quartzite, galena) | `e catch h`; the old word there is `Q20324 spelling_orelse_or_catch` | release 1 row B1, release 7 row R7-02: N14-M266 |
| `assumed(slug, ..);` as a statement | `assume(slug, ..);` | r3: N14-L353 |
| `delta(5K)`, `delta(360kPa)` | `5K`, `360kPa` where a type fixes the kind; else `let d: K<delta> = 5K;` | r3: N14-L371 |
| `fixed<i16, 4>` | `fixed<i16, frac: 4>`; where the 4 counted decimal places, `fixed<i16, dec: 4>` | N14-M240 |
| `sq<m, n>` | `fixed<iW, frac: n>` with `W = m + n` (`sq<3, 12>` is `fixed<i15, frac: 12>`) | N14-M240 |
| `uq<m, n>` | `fixed<uW, frac: n>` with `W = m + n` (`uq<0, 16>` is `fixed<u16, frac: 16>`) | N14-M240 |
| print form `proved [assumed: authored]` | `proved grade=assumed [authored]` | r3: N14-L370 (a print form, not source; cards and goldens change) |
| `360kdPa`, `10dbar`, `5dpsi`, `5ddegC`, `9ddegF` in a difference slot | `360kPa`, `10bar`, `5psi`, `5K` | r3: N14-L365; slot carries the kind |
| the same outside a difference slot | an annotated binding (`let d: K<delta> = 5K;`) where no slot or operand fixes the kind (N14-L371) | r3: N14-L365, N14-L371 |
| `use shop.example.materials as mat;` reading an `.assumed` row | `use shop.example.materials as mat assumed;` | r3: N14-L366 |
| `(y / y.nominal - 1)` in a claim | `y.rel` | r3: N14-L367 |
| `q<m, n>` | `fixed<iW, frac: n>` with `W = m + n` | r3: N14-L369, N14-M240 |
| `x^(p/q)`, `x^g`, `x^n` as a value power (never parsed as one: `^` is bitwise xor) | `pow(x, p/q)`, `pow(x, g)`, `pow(x, n)`; `sqrt(x)` for `pow(x, 1/2)` | r4: N14-L400 (amends N14-L386) |

## quartzite

| Retired | Use | Rule |
|---|---|---|
| a board file carrying `entry:` and unused-pin policy | `use cuprite:..board_netlist as board;`; the entry and unused-pin decisions in the program layer (quartzite 16, 20) | ownership |
| `const assert graph.noflow(a, b);`, any `graph.*` query | `require no_flow: (select a in arrows where a.from == x and a.to == y).empty();` | one query form (3.6) |
| `const K = derived ..` | `const k = derived ..` | snake_case values |
| `derived/<lang>/..<ext>` | `derived/quartzite/<path>.<name>.lart` | carry path |
| `checkpoint;` | `alive;` (`Q33107 alive_before_validation`) | the watched task reports alive |
| `edac` | `ecc` (`Q88004 ecc_unsupported`) | one word for error correction |
| `runtime { timing: measured assumed(timing_measured, ..) }` | `runtime { timing: measured }`; WCET is the A5 term of the release relation, not a waiver | quartzite 0.1 |
| `on_error { restart }` block handler | the run-line clause `on_error restart(max: n within d, then: panic \| safe_state)` (quartzite 20.1, 23.3); liveness is the `watchdog` line (quartzite 21.4) | one place for a task's escaping error, one line for liveness |
| `watchdog w { kick every 250ms }`, a hand-placed `kick()` | `watchdog board.iwdg every 250ms startup 1.5s window 50% { .. }`; the kick is derived | the kick is a conclusion, never a call |
| `stream.on_full: ..` policy key | `transfer.on_full: ..` | the key belongs to the proto transfer |
| the test step `inject` with a bracketed fault list | `fault i2c: nack(transaction: 2);` (`T20105 fault_unlabelled`) | one fault step |
| the register-map conformance call | `diff_registers(board.regmaps)` | `conforms` keeps its word |
| one checking word for a layout field, a boot-slot step and a signature call | `verify` (layout field, quartzite 25), `verify_signature` (the update step and the signature call) | one word, one job |
| `hb` derived heartbeat context | `watchdog.heartbeat` | a path under the `watchdog` line |
| `supervise root: Watchdog(board.iwdg) .. { leaf t; }` | `watchdog board.iwdg .. { watch t; }` | nov14: N14-M276; one line, no tree |
| `.take(..)` on a path of the board (`board.usart1.take(..)`) | `.claim(..)` | nov14: N14-M276; a second one is refused |
| the statement `fault(.name)` | `panic(.name)` | nov14: N14-M276; every task stops |
| `dormant [..]` in a mode | `stops [..]` | nov14: N14-M276 |
| `sample_time:` in the claim of a converter | `min_sample_time:` | nov14: N14-M276 |
| `reset_system` as the action of a reaction (`on .error -> ..`, `then: ..`) | `panic` | nov14: N14-M276; it stays in `runtime { panic: .. }` |
| unit ids `esc.ctl`, `esc.regen_handler`, `esc_f.sv`, `ctl.pwm`, `esc_f.ctl` | `esc.current`, `esc.regen`, `esc_f.watchdog` / `esc_f.regen`, `esc.current.pwm`, `esc_f.bus` | example ids |
| `sensor n: adc <ch> ref R rails k .. { divider = e; map = f; }` | `let n = <ch>.sense(ref: R, rails: k, .., divider: e, map: f);` | r3: N14-Q188 |
| `sensor n: adc <ch> from <chain> [oversample n via hw] ..;` | `let n = <ch>.sense(from: <chain>, oversample: n, via: .hw, ..);` | r3: N14-Q188 |
| `sensor n: part p on <bus> @ a reset via(..) mode .m ready via pin;` | `let n = <bus>.part(p, at: a, reset: via(..), mode: .m, ready: .pin);` | r3: N14-Q188 |
| `part p on <bus> cs(pin) sck f`, `.. on rail r` | `<bus>.part(p, cs: pin, sck: f, rail: r)` | r3: N14-Q188 |
| `sensor n: capture t on p edge .e {map}`, `pulse p echo(q) max d`, `count t per_rev n` | `t.capture(on: p, edge: .e, map: f)`, `p.pulse(echo: q, max: d)`, `t.count(per_rev: n)` | r3: N14-Q188 |
| `on_fault a`, `on_error a`, `on_init_error a` | `on .fault -> a`, `on .error -> a`, `on .init_error -> a` | r3: N14-Q189 |
| `restart(max: n within d, ..)`, `count(c, max: n consecutive, ..)` | `restart(max: n, within: d, ..)`, `count(c, consecutive: n, ..)` | r3: N14-Q189 |
| `alive_on_error .yes \| .no` | `alive: true \| false` in the `ignore` or `count` action | r3: N14-Q189 |
| `on_storm .mask_for(d) \| .count \| .escalate` | `on .storm -> mask_for(d) \| count \| escalate` | r3: N14-Q189 |
| `shared x: T = v reinit_on_fault;` | `shared x: T = v on .fault -> init;` | r3: N14-Q189 |
| `state x: T lifecycle { init = v; reset_on [e, ..] to t; on_nonfinite to u; }` | `static x: T = v on [.e, ..] -> t on .nonfinite -> u;` (bare event names gain `.`) | r3: N14-Q189 |
| `calibration .. on_invalid m { }` | `calibration .. on .invalid -> m { }` | r3: N14-Q189 |
| `interrupt fn f(..) { }` (and `syscall thread deferred nmi entry`) | `fn f(..) inside interrupt { }` | r3: N14-Q191 |
| `mode m power pm.x { }` | `mode m case pm.x { }` | r3: N14-Q192 |
| `domain angle(teeth: n - k)`, `max_rate r`, `at angle a before tdc`, `domain speed(..)` | `domain angle(marks: n, gap: k)`, `rate ..=r`, `at angle a before <source>`, `domain angle(marks: n)` | r3: N14-Q193 |
| `bound n benign(because: ..)` | `bound n assumed(benign, because: ..)` | r3: N14-Q194 |
| `unused pins: input pull_down;`, `unused parts: leave assumed(..);` | policy `pins.unused: pull_down`, `parts.unused: leave assumed(..)` | r3: N14-Q195 |
| `register N @ off: T reset v ro ..;`, field fact `reset v` | `register N @ off: T ro = v ..;`, `F: T rw = v` | r3: N14-Q196 |
| `tick: board.t at f periodic [in sleep(m)]`, `tick: board.cpu busy`, `tick: <arrow> periodic` | `tick: periodic(board.t, at: f [, sleep: m])`, `tick: busy(board.cpu)`, `tick: periodic(<arrow>)` | r3: N14-Q187 |
| `init: zero(.bss) copy(.data from flash)` | `init: [zero(.bss), copy(.data, from: flash)]` | r3: N14-Q187 |
| `..board.runtime_defaults` | `..board.runtime` | r3: N14-Q187 |
| `hyst(on_below: a, off_above: b)`, `hyst(on_above: a, off_below: b)` | `hyst(on: hi < a, off: lo > b)`, `hyst(on: lo > a, off: hi < b)` | r3: N14-Q201 |
| `x = sample;` into `hyst`, `kalman`, `madgwick`, `mahony` | `x.feed(sample);` (`Q25613`, not a 3.A row) | r3: N14-Q201 |
| `5ddegC` | `5K` in a difference slot, else an annotated binding `let d: K<delta> = 5K;` | r3: N14-L365, N14-L371 |

## galena

| Retired | Use | Rule |
|---|---|---|
| `uint#(8)`, `bits#(32)`, `Stream#(Req#(W))`, `stream<Req<W>>`, `valid#(T)` | `u8`, `bits<32>`, `Stream<Req<W>>` (a `std.ports` proto), `?T` | `<..>` in type position; one interface noun |
| `bundle Apb3 { req: out ..; rsp: in ..; }` | `proto Apb3 { cycle { faces { req: out { .. }, rsp: in { .. } } } }` | `proto` is the one interface noun (3.6) |
| `inst u: Core #(...) (clk, rst, ..bus)` | `inst u = core#(w: 32)(..bus);` on the fabric's single domain, or `on d` for another | a clock or reset is never a module port |
| `reg count: uint#(8) = 0 reset rst` | `state count: u8 = 0;` (reset from the module's domain) | `state` is the flip-flop |
| `var x: T = e;` | `wire x: T = e;` | a combinational value is not a variable; `var` stays quartzite's mutable binding (poll A265) |
| `rdw .old` | `read_during_write .old` | abbreviation unguessable (poll A268) |
| `io lvcmos33` on an `Interface` port | `io_standard lvcmos33` | reads as a pin role (poll A311) |
| `ports 1rw`, `ports 1w at a 1r at b` | `ports [rw]`, `ports [w at a, r at b]` | `1w` lexes as a quantity |
| `bits<1>(b)` | `b.as_bits()` | no generic-call syntax |
| `let u = std.carrier#(..)();` for a module with several outputs | `inst u = std.carrier#(..)();` | `inst` is the only way to create hardware from a module |
| `on clk { }` block | `module m(..) on sys { }` | domain on the header |
| `fsm Ctl { state Idle; Idle -> Busy(n) when go; }` | `enum` + `match` on a `state`; FSM table printed | no second state-machine syntax |
| `layout Ctrl: bits#(32) { enable: 0, mode: 1..3, _: 4..31 reserved }` | `layout Ctrl: u32 { enable: bool, mode: u3, _: u28 }` | LSB-first typed fields |
| `regmap Uart@0x4000 { ctrl: rw Ctrl; }`; field order `name: <type> rw` | `regmap Uart { ctrl: rw Ctrl, status: ro Status, data: wo u8, }` and `memmap soc on Apb3 { uart0: Uart base 0x400, }` | offsets in the regmap, addresses in the memmap; `name: access type` |
| `mem ram: uint#(32)[1024] kind block read_latency 1 ports 1rw` | `mem ram: mem<u32, 1024> kind block read_latency 1cycles ports 1rw rdw .old;` | type params, unit on latency, `rdw` written |
| `counter c: mod 16 up en`, `ring r: 0..N` | `static c: u4 wrap = 0; c +%= 1;`, `static r: int<0..=n-1> wrap = 0;` | store modes replace keywords |
| `rise(x)`, `fall(x)`, `sync(x)` | `x.rose()`, `x.fell()`, `ff_sync#(stages: n, dst: d)(x, init: .., reset: ..)` | methods; crossings are written |
| `x[i*8 +: 8]`, `x.bit(i)` | `x.chunk(8)[i]`, `x[i]`, `x[hi:lo]` | slice forms |
| `match op { Add => .., _ => dont_care }` | `match op { .add => .., _ => dont_care }` | `.variant` members |
| `test "fifo keeps order" { .. within 20 }` | `test fifo_keeps_order for q runs [sim] { drive w: seq(1, 2, 3); expect order: transfers(r) == seq(1, 2, 3) within 20cycles; }` | named test and expectation, unit on bound |
| `clock clk: 100.mhz` on a port, `pin clk = "E3"` in a board file | `fabric { clocks: { sys: board.osc at 100MHz via pll } }`; pins from `pin_map` | galena never authors board facts |
| `budget { lut: 2k, ff: 2k }` | `budget { lut: 2_000, ff: 2_000 }` | no bare prefix |
| `phase += 1` on a `wrap` state | `phase +%= 1` | explicit wrapping operator |
| `std.half_bridge#(dead: ..)` | `std.half_bridge#(dead_time: ..)` | one spelling with quartzite and cuprite |
| `uart.link -> .. -> uart.link` | `uart.link.recv -> .. -> uart.link.send` | the std.uart faces are `recv` and `send` (decision Q138) |
| `sys: board.osc at 100MHz via pll buffer global` | `sys: { from: board.osc, pll: 100MHz, buffer: .global }` | r3: GA-40 |
| `sys: board.osc buffer regional(near: s)` | `sys: { from: board.osc, buffer: .regional(near: s) }` | r3: GA-40 |
| `r: board.btn_rst release_sync sys stages 3 stretch 16cycles` | `r: { from: board.btn_rst, sync: sys, stages: 3, stretch: 16cycles }` | r3: GA-40 |
| `led: out bool io_standard lvcmos33 drive 8mA role heartbeat source ".."` | `led: out bool { io_standard: .lvcmos33, drive: 8mA, role: .heartbeat } source ".."` | r3: GA-40 |
| `source "..",` as the last entry of the literal | `} source "..";` | r3: GA-40 (N14-L347) |
| `<f>: out bool io_standard s open_drain` (v1) | `<f>: out bool { io_standard: .s, drive: .open_drain }` | r3: GA-40 |
| `mem m: mem<T, n> kind .block read_latency 1cycles ports [rw] read_during_write .old init: [..];` | `mem m: mem<T, n> { kind: .block, read_latency: 1cycles, ports: [rw], read_during_write: .old, init: [..] };` | r3: GA-40 |
| `ports [rw] be 4` | `ports: [rw], be: 4` | r3: GA-40 |
| `p: bool role heartbeat` | `p: bool { role: .heartbeat }` | r3: GA-40 |
| `p: T consumes periodic` | `p: T { consumes: .periodic }` | r3: GA-40 |
| `q: out bool irq level clear regs.f` | `q: out bool { irq: .level, clear: regs.f }` | r3: GA-40 |
| `pipe m(..) on d latency 2 ii 1 { }` | `module m(..) on d latency 2 ii 1 { }` | r3: GA-45 |
| `state x: T noreset init v;` | `state x: T = v noreset;` | r3: GA-46 |
| `relax 2cycles when en for path a -> b;` | `require multicycle(a -> b, 2cycles) when en;` | r3: GA-47 |
| `relax Ncycles when en;` | `require multicycle(Ncycles) when en;` | r3: GA-47 |
| `state x: u27 wrap = 0;` | `state x: wrapping u27 = 0;` (or plain `u27` with `+%=` when ordered) | r3: GA-48 |
| `ctrl: rw Ctrl;` | `ctrl: Ctrl rw;` | r3: GA-49 |
| `data: wo u8 @ 0x10;` | `data @ 0x10: u8 wo;` | r3: GA-49 |
| `f: rw T in a..=b = v commit at e;` | `f: T rw = v in a..=b commit at e;` | r3: GA-49 |
| `q<m, n>`, `sq<m, n>`, `uq<m, n>` (type; also `sq<m, n, Dim>`) | `fixed<i<m + n>, frac: n>`, `fixed<u<m + n>, frac: n>`; with a dimension `Dim<fixed<..>>` | N14-M240 |

## cuprite

| Retired | Use | Rule |
|---|---|---|
| `ambient: -20degC..60degC;` | the board's band `boundary { temp_amb: .. source ".." }` (cuprite 7.3), inlined into each `part_temp` row as `bounds.ambient` | CANON K61; closed interval |
| `part n: Demand { .. }` | `part n: Supply { .. }` | a power source with no part yet; `Demand` reads as a load (poll B074); fluorite keeps `demand` |
| `ladder { .. }`, `test ladder for board { .. }` (the bring-up plan) | `bringup { .. }`, `test bringup for board { .. }` | `ladder` is the fidelity ladder only (N14-S7) |
| `-> open because ".."` | `-> open(because: "..")` | `because:` is always a named argument |
| `rung v3v3;` | `step v3v3;` inside `bringup { }` | poll B027 |
| `setting x: T source strap(..)` | `setting x: T from strap(..)` | `source` after an entry is provenance only (the quartzite item head is a homonym, below) |
| `ambient { t: .. }`, `board.ambient.t` | `boundary { temp_amb: .. }`, `board.boundary.temp_amb` (N14-C117) | `t` is thickness and translation elsewhere |
| `interface O [a, b];` | `interface O = [a, b];` | `=` binds a list |
| `external j1.p1: power_in { v: 3.0V..4.2V }`, `carry vbat_in: PowerIn role intent on j1.p1 { .. }` | `port j1: Power.dc.in { v_oc: 3.0Vdc..=4.2Vdc, .. };` | a connector promise is a port of a proto kind |
| `external j1.p2: ground;` | `ground gnd { j1.p2, .. }` | one ground spelling |
| `net imu_nrst { u2.pb7 as gpio output push_pull active_low }` | `net imu_nrst: push_pull { u2.pb7 as gpio.out active_low }` | a net type in type position |
| `parasitic sda1 { c: ..40pF }` | `parasitic sda1 { c: 15pF..=40pF ~ uniform source ".." }` | closed interval, a stated distribution and a source |
| `r: 2.2kohm +/- 1%` read by a yield claim | `r: 2.2kohm +/- 1% ~ norm(3sigma)` when a yield or `at rss` claim reads it; bound-only stays legal for wc | uncertainty |
| `exclusive { u3.normal, u2.stop1 }` | `require exclusive_imu: never_both(u3.normal, u2.stop1) proved_by quartzite:<prog>;` | an export is a `require` |
| `require budget: .. in every power_mode;` | `require budget: .. over power_mode;` | quantifier clause |
| `band: 10Hz..10MHz`, `31mA..78mA`, `slew: 100mA/us` | `band: 10Hz..=10MHz`, `31mA..=78mA`, `slew: 100[mA/us]` | closed interval, compound unit |
| `temp_rise: ..10K` | `temp_rise: 0K..=10K` | difference slot (N14-L365), closed interval |
| `t_assumed`, `thermal_load` carry, `TAssumed@1`, `DriveLimit@1` | `temp_assumed <part>: <limit> [ref .pad \| ref .junction] source "<text>"`, one `Obligation@1` row whose `bounds.heat` carries the dissipation per power mode; `drive_limit` rows are `Obligation@1` | CANON K8, K61 |
| `test contention_trips expects error E3 { }` | `test contention_trips expects driver_contention { }` | a test expects a registered slug |
| `derived(CU-B5)` | `derived(dead_time)` | name the row, not the spec item |
| `E25 strap_level_ambiguous` cited as a code | `C52501 strap_level_ambiguous` | CANON K13 |
| fence `cupr` | fence `cuprite` | fence rule |
| the bespoke ground-loop waiver call | `assume(reference_loop, because: "..", expires: "..");` | one Waiver record |
| the bespoke statement for a net no test reaches | `assumed(net_unreachable, because: "..", expires: "..")` on the net | one Waiver record |
| harness conductor marked with the pin-policy word | `spare c1.pair2;` | the pin policy keeps `unused u2: analog;` |
| `ambient { temp: }` | `boundary { temp_amb: }` | r3: N14-C117 |
| `ground g { }` | `ref g: ground { }` | r3: N14-C119 |
| `no_connect { }` | `unused { }: nc;` | r3: N14-C118 |
| `boot { }` | `boot <part> { }` | r3: N14-C112 |
| `option_bytes(k: v) ->` | `register(k, .., reset: v) ->` | r3: N14-C111 |
| `fixed(.s)` | `fixed -> .s` | r3: N14-C111 |
| `debug: .swd on { .. }` | `debug: swd` (`on { .. }` stays as an override) | r3: N14-C113 |
| `identity: strap([..], levels:)` | `strap(.., levels:)` | r3: N14-C111 |
| `otp(part, field, v)` | `otp(part.field, v)` | r3: N14-C111 |
| `bridge b: half_bridges(..)` | `inst b = std.half_bridges(..)` | r3: N14-C116 |
| `part p: chopper(r:, fet:, driver:)` | two `part` lines and `inst p = std.chopper(..)` (not a pure respelling: `fmt` cannot invent the FET nets) | r3: N14-C116 |
| `fault_recovery d: x source ..` | `recovery: x` on the pattern line | r3: N14-C116 |
| `bridge_off` | `off(<bridges>)` | r3: N14-C114 |
| `require duty_max <= board.c.duty_max_allowed` | `require duty_max c: <= ..` | r3: N14-C114, N14-L346 |
| `drive_limit p: b` | `require drive_limit p: b` | r3: N14-C114, N14-L346 |
| `temp_assumed p: t` | `require part_temp p: <= t` | r3: N14-C115, N14-L346 |
| facet `elements: [(p1, p8), (p2, p7)]` | `elements: [p1 <-> p8, p2 <-> p7]` | r4: N14-C151 (no tuple value) |
| facet pair row `pins: (a, b)` | `pins: [a, b]` | r4: N14-C151 |
| `dead_time margin t` | `require dead_time: margin >= t` | r3: N14-C114 |
| `cal { .. }` | `cal: { .. };` | r3: N14-C121 |
| plant `valid { x in r; }` | `valid: { x: r };` | r3: N14-L348 |
| facet `internal_nodes: [[..]]` | `paths` `join` rows | r3: N14-C109 |
| facet `setting n: T from ..` | `settings: { n: { from: .. } }` | r3: N14-C109 |

## hematite

| Retired | Use | Rule |
|---|---|---|
| indentation blocks, `name:` headers, `# comment` | `keyword name: Kind { key: value, }`, `//` | braces |
| `bulk(part, len: ..)` | `conduct(part, len: ..)` | names the physics, parallel to fluorite `convect`, `radiate` (poll B187) |
| `bracket: <csg>` on a body | `bounding <csg>` | a bracket is a part; the solid bounds the body (poll B144) |
| `fit n: Clearance { .., over: boundary.temp_op }` | `fit n: Clearance over boundary.temp_op { .. }` | `over` is a clause |
| `};` after a declaration body | `}` | fmt drops it (U-D67) |
| `lithos bench dispose --retire "<text>"` | `lithos bench dispose --scrap "<text>"` | `retire` is the word for unmodelled terms only (lithos 11.6) |
| `material al_6061_t6_plate:` dictionary | `material al: Alloy from <record> { condition: .t6, .. }` | typed noun from a record |
| `grade: al_6061`, `condition: t6`, `product_form: plate` | `condition: .t6`, `product_form: .plate` (grade from the record) | `.variant` |
| `sigma_y: b_basis 241MPa source: mmpds_ref("..")`, `basis: b_basis` | `sigma_y: 241MPa basis .b_basis source mmpds(".."),` | basis word, provenance clause |
| `e_mod: 66GPa ..= 70GPa source: authored because: ".."`, `[66GPa, 70GPa]` | `e_mod: 66GPa..=70GPa source "..",` | closed interval, provenance |
| `load_factor: 1.5 source: authored because: ".."` | `factor: 1.5 source "FAR 25.303"` inside a `load_case` in `boundary` | environment lives in `boundary` |
| `boundary:` indented; `t_op`, `t_ref` | `boundary { temp_op: .., temp_ref: .., }` inside `assembly` | record block; `t_` means time only |
| `gdt: asme_y14_5_2018 \| iso_gps`, `general_class:` | `tolerancing: .asme_y14_5_2018`, `general_tolerance: .iso2768_m`; `H50201 tolerancing_missing` | spelled-out keys |
| `perp`, `coax` | `perpendicular`, `coaxial` | spelled out |
| `lead:` on a tapped datum | `tap_chamfer:` | the trade word |
| ISO fit `H7/g6` as a string | `d: 10mm +/- H7` on the hole, `+/- g6` on the shaft; `fit x: Clearance { hole, shaft, over }` | class as tolerance |
| `clearance(hole, shaft) at boundary.t_range` | `check pin_fit: fit(pin_in_lug) { require runs_free: c_min >= 0.005mm over boundary.temp_op; }` | check form |
| `ms` (margin of safety) | `margin` | spelled out |
| affine stack-up, Monte Carlo `stack_result` artifact for 1D stacks | `stack name = gap(a, b) along x in frame through [..];` with a `.wc` proof and `at rss(k sigma)` graded claim | uncertainty |
| hand-listed `stack` chain; `via [..]` | `stack .. through [..]` (a query over mates; `chain [..]` only as an assertion) | the chain is derived |
| `skin:` | `body: .. on skeleton` | the solid, not a coating |
| `cad.face("..")`, `cad.body("..")` handles; `feature f: Hole { .. }` as a reference | `datum a: Plane { .. };` and `body: .. on skeleton;` | references survive a CAD rebuild |
| bare `mate m { a, b }`; mate `carries:`; `Mated` | `mate m: Fixed \| Fastened \| Pinned \| Sliding \| Pressed \| Rolling { a: .., b: .., paths: [..] }`, `mate m = sys.mates.<m> as Connector { paths: [..] }`; `H52001 mate_paths_missing` | typed mate; `carries` is the kernel noun |
| `through(part, ..)` in a heat path | `conduct(part, len:, area:, source_area:)` | conduction through the part's bulk |
| `finish: Ra(..)` in a contact; `.tim(..)` interface | `roughness: Ra(..)`; `.filler(..)` | the surface word; a TIM is a filler |
| `process: .cnc_3axis` enum | `process: any_of(cnc_3axis, sheet_laser_brake);` over shop capability rows | capability rows, any-of intersection |
| `+/- auto` read as a free tolerance | `+/- auto` graded `allocated` (v0.5); `R26307 allocated_at_release` at release | grade lattice |
| `envelope` loose record; `carry envelope: Envelope role intent { .. }`; the `envelope` view | `carry mech_intent: MechIntent role value { .. }` (authored, `computed_from: []`); view `limits` | the kernel keeps `envelope { }` for the release envelope |
| `Gauge` | `Instrument`; `H52302 instrument_uncalibrated` | the measuring part |
| the one region head with a side key, and its plural; `void` | `keepout name: .. ;`, `keepin name: .. ;`; `H52204 route_through_keepout_missing` | the head names the side |
| the joint key `by` for fasteners and bearings; the static mode `bearing` | `fasteners:` on `Fastened`, `bearing:` on `Rolling`; the static mode `bearing_stress` | one key, one job |
| `heat_path h = [m1, conduct(..), m2];` | `heat_path h = m1 -> conduct(..) -> m2;` | r3: N14-H58 |
| `heat_path h = from d1 [..] to d2;` | `heat_path h = d1 -> .. -> d2;` | r3: N14-H58 |
| `part_temp lug: a..=b proved_by s [at g] source "..";` | `require part_temp lug: a..=b source ".." proved_by s [at g];` | r3: N14-H60 |
| `policy { .. }` inside `assembly` | the same block before the first `assembly` | r3: N14-H62 |
| `valid { .. }` in `dynamics` | `valid: { .. };` | r3: N14-H59 |
| `u: <q>` on `Instrument` | `accuracy: <q>` | r3: N14-H61 |
| `paths: []` | `paths: none` | r3: N14-H71 |
| `<n>ddegC` | `<n>K` in a difference slot, else an annotated binding | r3: N14-H72, N14-L371 |

## fluorite

| Retired | Use | Rule |
|---|---|---|
| indentation blocks, `name:` headers, `# comment` | braces, `//` | braces |
| `pump_share n: ..` | `speed_sync n: ..` | reads as load sharing (poll B313) |
| `flownet n: Hydraulic { .. } refines d { .. }` | `flownet n: Hydraulic(medium: cw, p_kind: .gauge) refines d { .. }` | no struct literals |
| `valid: { t: .. }`, `dT:` | `valid: { temp: .. }`, `d_temp:` | one temperature key; snake_case |
| `fit: <n>` on an element | `fit_gen: <n>` | `fit` is the hematite item |
| `elbow90 x 4` | `elbow90 * 4` | no letter operators |
| `duty`, `Duty`, `refines duty` | `demand`, `Demand`, `refines <demand>` | `duty` is PWM duty everywhere else |
| `remove:` | `cool:` | the heat-removal verb |
| `column:` | `passage:` | wetted length and flow area |
| `Hx`, `Hx2` | `Exchanger`, `Exchanger2` | spelled out |
| `t_amb`, `t_assumed` | `temp_amb`, `temp_assumed` | `t_` means time only |
| pump `demand:` (a pump with no part yet) | `sizing:` | `demand` is the intent noun |
| `.stagnant_ok` | `.zero_flow_ok` | guessable |
| `medium chilled_water:` with `formulation: iapws95 via coolprop "6.x"` | `medium cw: Medium from std.media.water { formulation: .iapws95, implementation: coolprop("6.6.0"), valid: { .. }, }` | narrowed record, pinned version |
| `state_box: t in [5degC, 40degC], p in [100kPa_abs, 600kPa_abs]` | `valid: { temp: 5degC..=40degC, p: 20kPa..=600kPa }` | record, intervals, pressure kinds |
| `properties: property_envelope("chilled_water@...")` | `const props = derived feldspar.media.envelope(cw);` | `derived` call |
| `boundary:` top-level, `p_ref: 101.3kPa_abs because: "site measured"` | `boundary { p_ref: 101.3kPa source "site survey", }` inside `system` | record, provenance |
| `pipe supply_1:` indented, `length: [11.9m, 12.1m]`, `friction: colebrook`, `path: a -> b` | `-> supply_1: Pipe { length: 12m +/- 0.1m ~ uniform source "..", .. }` in a `flownet` element chain | typed element, tolerance with distribution, chain edge |
| `check loop_dp: dp(pump_out -> pump_in) <= 180kPa forall states`, `dp_total`, `check die_temp` | `demand cool_board: Demand over boundary.states { dp: <= 180kPa; cool: ..; }` and `flownet primary .. refines cool_board` | a demand row, not a check; difference slot (N14-L365), quantifier |
| `.as_kind` Cv/Kv conversion | `x.to(Kv)` on a `Cv` quantity | one conversion spelling |
| `fouling factor 0 because:` | `fouling: 0[m^2*K/W] assumed(fouling_zero, because: "..", expires: "..")` | clause waiver |
| `mixer m: Mixer { }` noun | `m: Mixer { }` element in the chain | elements are chain items |
| `fitting f: Elbow { path: a -> b }` noun | `fittings: [elbow90 x 4]` on the owning `Pipe` | a loss entry, not an element |
| `F50701 npsh_at_nominal` (NPSH checked at the nominal point) | `rule npsh:` in the flownet, a `wc`-only rule over every case; the code is retired and never reused | the rule is the claim |
| `F51101 thermal_assumption_exceeded` | `C53904 thermal_intent_refuted` on the cuprite row (emitter fluorite); the code is retired and never reused | CANON K13 |
| `states: [..]` as the only case dimension; transients in prose | `events: { name: from -> to { .. } }` in `boundary`, `over boundary.events` | events are cases |
| `rule <n>: <e>;` | `require <n>: <e>;` | r3: N14-F64 |
| `cool: <a> cases { m: s } ..` | `case: <a>.<m>` on state `s` | r3: N14-F67 |
| state key `<alias>: <mode>` | `case: <alias>.<mode>` | r3: N14-F67 |
| statement `assumed(thermally_isolated, ..);` | `assume(thermally_isolated, ..);` | r3: N14-F65 |
| `use cuprite:<b>.temp_assumed` | `use cuprite:<b>.part_temp` | r3: N14-F72, N14-C115 |
| `delta(<q>)` | `<q>` in a difference slot, else an annotated binding | r3: N14-F75, N14-L371 |

## Homonyms: one word, two jobs

A word that names a different job in two places is a homonym; each is one row here, and the position (a different product's file, a different introducer, or an item head against a clause after an entry) always separates the readings. [keywords.md](keywords.md) marks each in its guessability column.

| Word | Jobs |
|---|---|
| `pipe` | galena pipeline module; fluorite `Pipe` element kind |
| `frame` | hematite coordinate frame; quartzite task frame (static, not a stack: `frame 256B` on a run line) |
| `mate` | hematite typed edge between datums; cuprite connector-to-connector edge in a `system` (same concept, two projections) |
| `route` | hematite cable path; cuprite harness conductor route |
| `void` | quartzite unit type; retired in hematite (now `keepout` / `keepin`) |
| `port` | quartzite GPIO port (`board.<port>.write(pin: ..)`, quartzite 5.1); cuprite connector promise; galena module port (all proto instances with a face) |
| `sequence` | quartzite item head (protected and timed sequences); cuprite power-rail ordering `sequence` |
| `todo` | cuprite stub body (graded `contract`); galena unfinished body (`G70105 todo_at_release`) |
| `thermal` | fluorite heat net `thermal name { .. }`; cuprite part-facet `thermal` field (`t_j_max`, `theta_jp`) |
| `source` | kernel clause after an entry, the provenance of an authored datum (`source ".."`); quartzite item head, an event source (`source <name>: event(..) ..`, quartzite 20.1) |
| `duty` | PWM duty (cuprite, quartzite, galena); quartzite mission-profile residency per firmware mode (`duty:` in `budget`) |
| `rule` | cuprite rule row; fluorite flownet hard-limit `rule` (parallel jobs) |
| `system` | cuprite multi-board container (`rev r`); fluorite system with `boundary` and nets |
| `boundary` | hematite environment record; fluorite site and case record (same everyday sense) |
| `module` | galena hardware module; cuprite circuit module with ports (one schematic sheet); quartzite kernel-profile `module` (v1) |
| `rung` | quartzite and cuprite bring-up ladder step; never a test level |
| `part` | hematite solid part; cuprite placed component |
| `inject` | cuprite testpoint stimulus capability `inject: [..]`; never a quartzite step |
| `level` | quartzite type; test level key `level=` and flag `--level` |
| `levels` | galena dimensionless unit of logic depth (`depth <= 6levels`); cuprite `electrical` field for logic levels; the test levels a `test` header lists after `runs` |
| `assumed` | the clause waiver `expr assumed(slug, because: .., expires: ..)`; the grade `assumed`; the posture `assumed`; quartzite's named premises A1a, A1b and A2 to A7 |
| `derived` | the keyword on a producer call; the carry origin `derived`; the `band_expr` arm `derived` and the retire level `closed(derived)` (CANON K34); the eps `derived` (CANON K11); never a grade |
| `shared` | quartzite cross-context variable; galena single-writer register |
| `hold` | fluorite demand row (keep nodes in a band); the `hold` of a quartzite and cuprite rate contract `(step, hold, edge_res)` |
| `sink` | fluorite demand row: the temperature that takes the heat; never a heatsink part |
| `envelope` | the release envelope `envelope { max_hil_debt: .., min_serials: .. }` (CANON K10, K17); hematite's former carry and view (retired) |
| `exact` | the conversion mode `.to(T, .exact)`; the band arm `exact` (CANON K9) |
| `check` | hematite named obligation group; the verb `lithos check` |
| `margin` | the cuprite `dead_time margin` allowance; `margin(claim)` of CANON K35; hematite margin of safety; `*_margin_ratio` facet fields |
| `fit` | hematite ISO hole-shaft fit and check kind; the `Fit@1` carry and the `#fit=` read-site pin (CANON K1) |
| `body` | hematite part geometry `body:` (`Body@1`); the `{ }` body of a declaration; `body_hash` (K7 semantic hash) |
| `node` | a fluorite thermal node; a node of the CANON K36 carry graph; a node of a dataflow chain |
| `step` | a rate contract step; a solver step; galena `step_dom` |
| `within` | a wall-clock deadline (`within 2ms`); containment of a band in an interval (`x within a..=b`); a relation's eps (`within(eps)`); a fluorite event duration |
| `profile` | a quartzite language profile only; the numeric profile and build profile are named in full (3.2.2) |
| `carry` | the family's transfer noun; galena gutter `kind` value `carry` (a counter on a carry chain) |

Up: [3. One syntax](README.md) | Prev: [3.8 Decisions applied](3_8_decisions_applied.md) | Next: [Shared grammar](grammar.ebnf.md)
