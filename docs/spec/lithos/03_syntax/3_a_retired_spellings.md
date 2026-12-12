Up: [3. One syntax](README.md) | Prev: [3.8 Decisions applied](3_8_decisions_applied.md) | Next: [Shared grammar](grammar.ebnf.md)

## 3.A Retired spellings

One row per construct whose spelling is retired. "retired" is a spelling no file may use; "use" is the only spelling any specification or source file uses. `lithos fmt` rewrites a retired spelling where the rewrite cannot change meaning (each such rewrite is a fix-it of a registered code, CANON K30 rule 8: a slug rename is a retired spelling with a fix-it for one edition); otherwise the retired spelling is refused with the code named. The handoff glossary carries the same list word by word. This appendix is not a migration guide from other tools: the product specifications carry those tables (galena 6.3 Verilog and SystemVerilog forms, quartzite From C rows; decision Q460).

### Family-wide

| Retired | Use | Rule |
|---|---|---|
| `[a, b]` as a quantity interval | `a..=b` (`R10317 bracket_as_interval`) | brackets are vectors (CANON K15) |
| `lo..hi` for a closed quantity interval, `..40pF`, `lo..` open ends | `lo..=hi`; `0pF..=40pF`; a one-sided bound is a comparison in a `require` | closed interval, no open ends |
| `75..80degC` distributed suffix | `75degC..=80degC` | units on every value |
| `enclosure [lo, hi]` in carry records | `enclosure lo..=hi` | one interval spelling |
| `100k`, `4.7u`, `4k7`, `220R`, `2k` | `100kohm`, `4.7uF`, `4.7kohm`, `220ohm`, `2_000` | no bare prefix |
| `100.mhz`, `4.kib`, `10.ns` | `100MHz`, `4KiB`, `10ns` | one quantity literal |
| `R` ohm alias, `1MEG` | `ohm`, `1Mohm` | case-sensitive units |
| `5K` as a temperature delta | `5ddegC` | delta units; inside a compound `K` and `degC` are both per degree of difference (3.2, Temperature) |
| `kPa_abs`, `scfm` | `kPa` absolute, `kPag` gauge, `kdPa` drop; volumetric flow with declared reference | pressure kinds |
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
| `valid_t:` (hematite), `state_box:` (fluorite) | `valid: { <axis>: a..=b, .. }` on any narrowed record; `R25901 outside_validity_domain` outside it | one validity box |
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
| one flat keyword list reserved everywhere | three word classes: the 18 reserved words everywhere (the 14 G words and `orelse try else within`, `R10102 reserved_word_as_name`), item heads at item start in their own product (`R10204 keyword_foreign`), clause words after their introducer (3.2) | lexical word classes |
| one word `profile` for the numeric setting, a quartzite language mode, a fact-layer package and a galena vendor package | regolith `numeric profile`; quartzite language profile `#![profile(bringup)]`; fact layers for packages; galena `target kit` (`vendor:<family>@<version>`) | one meaning per word |
| the straddle reason of `inconclusive(..)` named after quanta | `inconclusive(uncertainty)` | metrology word |
| the model-fit verb named after metrology | `lithos identify`; a fit outside its box is `R26326 fit_escapes_envelope` (`F52201 identify_valid_box` is retired, see the retired table of [CODES.md](../../CODES.md#retired-dropped-and-vacant-numbers)) | metrology keeps its own verb |
| `cal: none` as an instrument row | not legal; an on-target counter at PIL is `simulated(target(<mcu>), runs)` | CANON K16 |

### quartzite

| Retired | Use | Rule |
|---|---|---|
| a board file carrying `entry:` and unused-pin policy | `use cuprite:..board_netlist as board;`; the entry and unused-pin decisions in the program layer (quartzite 16, 20) | ownership |
| `const assert graph.noflow(a, b);`, any `graph.*` query | `require no_flow: (select a in arrows where a.from == x and a.to == y).empty();` | one query form (3.6) |
| `const K = derived ..` | `const k = derived ..` | snake_case values |
| `derived/<lang>/..<ext>` | `derived/quartzite/<path>.<name>.lart` | carry path |
| `checkpoint;` | `alive;` (`Q33107 alive_before_validation`) | the leaf reports alive |
| `edac` | `ecc` (`Q88004 ecc_unsupported`) | one word for error correction |
| `runtime { timing: measured assumed(timing_measured, ..) }` | `runtime { timing: measured }`; WCET is the A5 term of the release relation, not a waiver | quartzite 0.1 |
| `on_error { restart }` block handler | the run-line clause `on_error restart(max: n within d, then: reset_system \| safe_state)` (quartzite 20.1, 23.3); liveness is the `supervise` root (quartzite 21.4) | one place for a task's escaping error, one root for liveness |
| `watchdog w { kick every 250ms }`, a hand-placed `kick()` | `supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { .. }`; the kick is derived | the kick is a conclusion, never a call |
| `stream.on_full: ..` policy key | `transfer.on_full: ..` | the key belongs to the proto transfer |
| the test step `inject` with a bracketed fault list | `fault i2c: nack(transaction: 2);` (`T20105 fault_unlabelled`) | one fault step |
| the register-map conformance call | `diff_registers(board.regmaps)` | `conforms` keeps its word |
| one checking word for a layout field, a boot-slot step and a signature call | `verify` (layout field, quartzite 25), `verify_signature` (the update step and the signature call) | one word, one job |
| `hb` derived heartbeat context | `root.heartbeat` | a path under the root |
| unit ids `esc.ctl`, `esc.regen_handler`, `esc_f.sv`, `ctl.pwm`, `esc_f.ctl` | `esc.current`, `esc.regen`, `esc_f.root` / `esc_f.regen`, `esc.current.pwm`, `esc_f.bus` | example ids |

### galena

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
| `counter c: mod 16 up en`, `ring r: 0..N` | `state c: u4 wrap = 0; c +%= 1;`, `state r: int<0..=n-1> wrap = 0;` | store modes replace keywords |
| `rise(x)`, `fall(x)`, `sync(x)` | `x.rose()`, `x.fell()`, `ff_sync#(stages: n, dst: d)(x, init: .., reset: ..)` | methods; crossings are written |
| `x[i*8 +: 8]`, `x.bit(i)` | `x.chunk(8)[i]`, `x[i]`, `x[hi:lo]` | slice forms |
| `match op { Add => .., _ => dont_care }` | `match op { .add => .., _ => dont_care }` | `.variant` members |
| `test "fifo keeps order" { .. within 20 }` | `test fifo_keeps_order for q runs [sim] { drive w: seq(1, 2, 3); expect order: transfers(r) == seq(1, 2, 3) within 20cycles; }` | named test and expectation, unit on bound |
| `clock clk: 100.mhz` on a port, `pin clk = "E3"` in a board file | `fabric { clocks: { sys: board.osc at 100MHz via pll } }`; pins from `pin_map` | galena never authors board facts |
| `budget { lut: 2k, ff: 2k }` | `budget { lut: 2_000, ff: 2_000 }` | no bare prefix |
| `phase += 1` on a `wrap` state | `phase +%= 1` | explicit wrapping operator |
| `std.half_bridge#(dead: ..)` | `std.half_bridge#(dead_time: ..)` | one spelling with quartzite and cuprite |
| `uart.link -> .. -> uart.link` | `uart.link.recv -> .. -> uart.link.send` | the std.uart faces are `recv` and `send` (decision Q138) |

### cuprite

| Retired | Use | Rule |
|---|---|---|
| `ambient: -20degC..60degC;` | the board's ambient band with a source (cuprite 7.3), inlined into each `temp_assumed` row as `bounds.ambient` | CANON K61; closed interval |
| `part n: Demand { .. }` | `part n: Supply { .. }` | a power source with no part yet; `Demand` reads as a load (poll B074); fluorite keeps `demand` |
| `ladder { .. }`, `test ladder for board { .. }` (the bring-up plan) | `bringup { .. }`, `test bringup for board { .. }` | `ladder` is the fidelity ladder only (N14-S7) |
| `-> open because ".."` | `-> open(because: "..")` | `because:` is always a named argument |
| `rung v3v3;` | `step v3v3;` inside `bringup { }` | poll B027 |
| `setting x: T source strap(..)` | `setting x: T from strap(..)` | `source` after an entry is provenance only (the quartzite item head is a homonym, below) |
| `ambient { t: .. }`, `board.ambient.t` | `ambient { temp: .. }`, `board.ambient.temp` | `t` is thickness and translation elsewhere |
| `interface O [a, b];` | `interface O = [a, b];` | `=` binds a list |
| `external j1.p1: power_in { v: 3.0V..4.2V }`, `carry vbat_in: PowerIn role intent on j1.p1 { .. }` | `port j1: Power.dc.in { v_oc: 3.0Vdc..=4.2Vdc, .. };` | a connector promise is a port of a proto kind |
| `external j1.p2: ground;` | `ground gnd { j1.p2, .. }` | one ground spelling |
| `net imu_nrst { u2.pb7 as gpio output push_pull active_low }` | `net imu_nrst: push_pull { u2.pb7 as gpio.out active_low }` | a net type in type position |
| `parasitic sda1 { c: ..40pF }` | `parasitic sda1 { c: 15pF..=40pF ~ uniform source ".." }` | closed interval, a stated distribution and a source |
| `r: 2.2kohm +/- 1%` read by a yield claim | `r: 2.2kohm +/- 1% ~ norm(3sigma)` when a yield or `at rss` claim reads it; bound-only stays legal for wc | uncertainty |
| `exclusive { u3.normal, u2.stop1 }` | `require exclusive_imu: never_both(u3.normal, u2.stop1) proved_by quartzite:<prog>;` | an export is a `require` |
| `require budget: .. in every power_mode;` | `require budget: .. over power_mode;` | quantifier clause |
| `band: 10Hz..10MHz`, `31mA..78mA`, `slew: 100mA/us` | `band: 10Hz..=10MHz`, `31mA..=78mA`, `slew: 100[mA/us]` | closed interval, compound unit |
| `temp_rise: ..10K` | `temp_rise: 0ddegC..=10ddegC` | delta unit, closed interval |
| `t_assumed`, `thermal_load` carry, `TAssumed@1`, `DriveLimit@1` | `temp_assumed <part>: <limit> [ref .pad \| ref .junction] source "<text>"`, one `Obligation@1` row whose `bounds.heat` carries the dissipation per power mode; `drive_limit` rows are `Obligation@1` | CANON K8, K61 |
| `test contention_trips expects error E3 { }` | `test contention_trips expects driver_contention { }` | a test expects a registered slug |
| `derived(CU-B5)` | `derived(dead_time)` | name the row, not the spec item |
| `E25 strap_level_ambiguous` cited as a code | `C52501 strap_level_ambiguous` | CANON K13 |
| fence `cupr` | fence `cuprite` | fence rule |
| the bespoke ground-loop waiver call | `assume(reference_loop, because: "..", expires: "..");` | one Waiver record |
| the bespoke statement for a net no test reaches | `assumed(net_unreachable, because: "..", expires: "..")` on the net | one Waiver record |
| harness conductor marked with the pin-policy word | `spare c1.pair2;` | the pin policy keeps `unused u2: analog;` |

### hematite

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

### fluorite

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
| `check loop_dp: dp(pump_out -> pump_in) <= 180kPa forall states`, `dp_total`, `check die_temp` | `demand cool_board: Demand over boundary.states { dp: <= 180kdPa; cool: ..; }` and `flownet primary .. refines cool_board` | a demand row, not a check; delta unit, quantifier |
| `.as_kind` Cv/Kv conversion | `x.to(Kv)` on a `Cv` quantity | one conversion spelling |
| `fouling factor 0 because:` | `fouling: 0[m^2*K/W] assumed(fouling_zero, because: "..", expires: "..")` | clause waiver |
| `mixer m: Mixer { }` noun | `m: Mixer { }` element in the chain | elements are chain items |
| `fitting f: Elbow { path: a -> b }` noun | `fittings: [elbow90 x 4]` on the owning `Pipe` | a loss entry, not an element |
| `F50701 npsh_at_nominal` (NPSH checked at the nominal point) | `rule npsh:` in the flownet, a `wc`-only rule over every case; the code is retired and never reused | the rule is the claim |
| `F51101 thermal_assumption_exceeded` | `C53904 thermal_intent_refuted` on the cuprite row (emitter fluorite); the code is retired and never reused | CANON K13 |
| `states: [..]` as the only case dimension; transients in prose | `events: { name: from -> to { .. } }` in `boundary`, `over boundary.events` | events are cases |

### Homonyms: one word, two jobs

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
