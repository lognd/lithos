Up: [3. One syntax](README.md) | Prev: [Shared grammar](grammar.ebnf.md) | Next: [3. One syntax](README.md)

# Keyword registry

Status: current

One table per product: the kernel words every product shares, then quartzite, galena, cuprite, hematite and fluorite. Each row gives the word, its class (3.2: **G** global word, reserved in every file; **K** kernel form, registered by regolith and spelled the same in every product that admits it; **R** product item head, reserved at item start in that product's files; **P** product word with a fixed job in that product's files (item head, statement word, control word or terminal; only the 19 words of 3.2 are reserved in every position); **C** clause word, a keyword only after its introducer; **F** record key or field; **T** type or kind name), its meaning, and a guessability note: what a reader with no domain knowledge guesses from the word alone (NEWBIE), and whether the guess is right, misleading, or needs a glossary line; "collision" names another lithos meaning of the same word (the homonym table of [3.A](3_a_retired_spellings.md)). The authoritative lists are the keyword tables each product registers with `regolith-syntax` (decision U-D16); the product specifications define each word (quartzite 2.4, galena 6.3 to 6.8, cuprite 7.3, hematite 13.2, fluorite 5.2). `registry/keywords.tsv` (one row per product, word and position; columns in grammar.ebnf.md, Specification checks) is the source of truth: the product tables below are its bootstrap view (every word in them has a tsv row, `tools/grammar/gen_keywords_tsv.py --check`), and the last section, "Registered since the bootstrap", is generated from it by `tools/grammar/gen_keywords.py` and never edited by hand. A word that stands in a head, clause or qualifier position of any fenced example, or is a quoted terminal of a product grammar, and has no row fails `tools/grammar/check_keywords.py`. Reservation by class: **G** in every position of every file; **P** in the position of its job (quartzite 2.4); **R** at item start (a head word followed by `=`, `.`, `(`, `[`, `,`, `;`, `:` or an operator is a name, not a head); **K** only in the position its form gives it (item start, after its introducer, or as a callee) and an ordinary name elsewhere; **C** only after its introducer; **F** and **T** never reserved. The column "often guessed" lists the words blind readers wrote for this meaning; writing one where the registered word belongs is `R10212 word_misspelt`.

## Kernel (every product)

| Keyword | Class | Meaning | Guessability |
|---|---|---|---|
| `and`, `or`, `not` | G | boolean operators on `bool` only | guessable; no `&&`, `\|\|`, `!` |
| `in` | G | membership (`x in set`, `for i in 0..n`) | guessable |
| `before`, `after` | G | ordering of events or values | guessable |
| `implies` | G | property-layer implication (rules, `require`, galena property blocks) | guessable to a reader of logic; glossary line |
| `true`, `false`, `none` | G | boolean literals; the absent value of `?T` | guessable |
| `auto` | G | computed by the compiler and printed. Four positions: a quartzite bound `+/- auto` (final, no grade effect); a cuprite `Supply` field `i: auto` (the derived rail load); a quartzite budget number `auto` (grade `sketch` until `qz pin` writes it, quartzite s27.1); a hematite tolerance `+/- auto` (v0.5, a request to `feldspar.alloc`, grade `allocated`, hematite 4.11) | weak: reads as "automatic"; the printed value makes it right |
| `use` | G | import a module, facet, package row or carry | guessable |
| `let` | G | immutable binding | guessable to programmers |
| `void` | T | the unit type in every product: one value, no literal (`?void`, `Stream<void>`); `()` is never a type | guessable |
| `noreturn` | T | the empty type: an expression of this type never completes (quartzite 3.0) | guessable |
| `pub` | K | makes an item visible outside its module; `pub use` re-exports | guessable to programmers |
| `const` | G | compile-time value | guessable to programmers |
| `carry` | K | the one cross-product transfer item (`carry x: T role ..`) | misleading alone (the arithmetic carry bit); glossary line; collision: galena gutter `kind` value `carry` |
| `role` | K | `value \| intent \| proof` of a carry | guessable |
| `value`, `intent`, `proof` | K | the three roles: a datum; an authored statement others rely on (obligation rows, plants); the outcome of proving an obligation | `intent` weak (reads as "purpose"); glossary line |
| `require` | K | a named claim (`require name: expr;`); also the head of cuprite keyworded rows | guessable |
| `proved_by` | K | on the asking side: the product or block that must prove a claim (CANON K12) | guessable |
| `proves` | K | on the proving side: which exported claim this claim settles | guessable |
| `over` | K | the one quantifier: holds at every point of a set or interval | guessable |
| `at` | K | claim bound (`at wc`, `at rss(3sigma)`, `at q(p)`); also clock rate (`at 1kHz`), state point (`at full`) and domain (`at sys`) by position | weak: several jobs, each separated by position |
| `wc`, `rss`, `q` | K | worst case; root-sum-square at a confidence; quantile | fail alone (abbreviations); glossary lines; the printed band explains |
| `evidence` | K | names a carry on a `require`: the row's closing step where the row has no inline one, is not a hard-limit row and is not a hematite row; elsewhere review material that changes no outcome or grade (lithos 4.6) | guessable |
| `given` | K | proved under the named proto rules | guessable |
| `assume` | K | statement waiver `assume(slug, because:, expires:)` | guessable |
| `assumed` | K | clause waiver suffix; also the grade and posture `assumed` | guessable; collision listed in 3.A |
| `allow` | K | lint waiver directive `#[allow(slug, ..)]` | guessable |
| `because`, `expires` | K | the reason and expiry a waiver carries | guessable |
| `source` | K | provenance of an authored datum (`source ".."`, `source(..)`) | guessable; distinct from a tolerance "source" (3.4) |
| `derived` | K | producer call (`derived feldspar..(..)`); also the carry origin, a `band_expr` arm, `closed(derived)` and the eps `derived` | weak: several jobs; glossary line |
| `select`, `where`, `rank by`, `from`, `explain` | K | the one query form | guessable |
| `any_of` | K | a value meaning any member; read as what every member guarantees | guessable |
| `correlated` | K | sources whose statistical spread (`.stat`) is one fully correlated term; `.wc` is unchanged (4.4) | guessable to an engineer; glossary line |
| `drift`, `life` | K | ageing over the service-life axis (`drift(a ..= b over boundary.life)`) | guessable |
| `boundary` | K | the environment and case-axis record (hematite, fluorite) | guessable |
| `policy` | K | ceilings and language opinions (`policy { waivers: 0 }`) | guessable |
| `budget` | K | resource bounds (`budget { flash: .. }`); quartzite run-line CPU bound `budget 3ms` | guessable |
| `envelope` | K | the release envelope `envelope { max_hil_debt: p, min_serials: n }` | weak; glossary line; the retired hematite carry is `mech_intent` |
| `refines`, `encloses` | K | relation statements (CANON K34): implementation meets spec; plant model contains another within eps | `refines` guessable to engineers; `encloses` weak; glossary lines |
| `within` | K | eps of a relation `within(eps)`; wall-clock deadline `within d`; containment `x within a..=b` | guessable in each position ("inside a bound") |
| `variant` | K | a build variant (`variant release within(rel_eps)`) | guessable |
| `progress` | K | claim kind: an observable responds within a duration (CANON K34) | weak; glossary line |
| `unmodelled` | K | named set of terms a model widens instead of representing | guessable |
| `side`, `controller`, `plant` | K | the side clause of a spec-bearing unit | guessable to control engineers; glossary lines |
| `retire` | K | the level at which an unmodelled term closes (`retire: twin`) | weak: reads as "stop using"; glossary line |
| `band`, `expr`, `exact` | K | `band_expr` arms (CANON K34); `exact` only per the CANON K9 rule | `exact` collision with `.to(T, .exact)` (different position) |
| `delay`, `add_out`, `gain`, `param`, `dyn` | K | term kinds | `add_out`, `dyn` weak; glossary lines |
| `proof`, `sim`, `twin`, `bench`, `identify`, `premise`, `closed` | K | retire levels; `sim`, `twin`, `bench` are also the only test levels (CANON K12) | `twin` weak: glossary "a faithful stand-in"; `premise` guessable |
| `destructive`, `one_shot`, `unsafe_to_excite`, `unobservable` | K | the closed premise reasons (CANON K10) | guessable |
| `requires`, `tests`, `ladder`, `residuals_closed_except` | K | release premises beside a release variant | `ladder` weak; glossary line |
| `max_hil_debt`, `min_serials` | K | release envelope keys (CANON K17, K35) | weak; glossary lines |
| `fidelity`, `covers`, `fit` | K | derived fidelity of a run, its covered terms; the `Fit@1` and `#fit=` generation pin | `fit` collision with hematite ISO fit |
| `test`, `for`, `runs`, `forall`, `expects`, `skip` | K | the test container header | guessable |
| `expect`, `conforms`, `matches` | K | expectations inside a test | guessable |
| `fault` | K | a typed fault injection step | guessable |
| `drive`, `wave` | K | drive a value or wave in a test; a wave literal (3.6, Waves) | `drive` collision with galena `drive I` (output strength) |
| `world`, `bind`, `suite`, `cosim` | K | scenario-core items ([lithos 11](../11_testing/README.md)) | `bind` weak; glossary line |
| `proto`, `electrical`, `cycle`, `driver` | K | the one interface noun and its three layers | `proto` weak (protocol vs prototype); glossary line |
| `profile` | K | quartzite language profile directive `#![profile(..)]` | misleading: reads as performance profiling; in quartzite prose "profile" also means a `.qzp` hardware fact file; glossary line |
| `typ` | -- | not a word: a typical value is never written where a proof reads | -- |
| `interface` | K | the observables list of a plant (cuprite, hematite) (position: head; registered nov14, decision N14-S3) | guessable |
| `latent`, `probe`, `seed`, `duration`, `compare`, `bitexact` | K | test and scenario words (lithos 11): a latent fault, a probe point, the scenario seed, the run duration, a comparison mode, bit-exact comparison (position: clause; registered nov14, decision N14-S3) | guessable |

## quartzite

Reserved words (class P) are the 68 of quartzite 2.4; the rows below group them and add the principal clause words. Word operators and literals of the kernel table apply.

| Keyword | Class | Meaning | Guessability |
|---|---|---|---|
| `var`, `static`, `shared` | P | mutable binding; static storage; cross-context storage | `shared` collision with galena (single-writer register) |
| `fn`, `pure`, `anytime`, `interrupt`, `syscall`, `no_trap` | P | function kinds | `anytime` weak (interruptible solver); glossary line |
| `task`, `run` | P | a stackless coroutine body; its scheduling line | guessable |
| `layout`, `register`, `group`, `enum`, `flags`, `error`, `unit` | P | type declarations; register groups | guessable |
| `sequence` | P | protected and timed register sequences (quartzite 18) | collision with cuprite rail `sequence` |
| `sensor` | P | a typed measurement source bound to a board chain | guessable |
| `part` | P | a part instance in a profile or sensor header | collision with cuprite and hematite `part` |
| `event` | P | the one-bit edge latch: `event e;` declares it, `signal(e)` sets it, `await e` waits on it (quartzite 21.1, 22) | guessable |
| `runtime` | P | the hardware the generated code may consume | guessable |
| `watchdog` | P | the watchdog and the tasks it watches | guessable |
| `test`, `bringup` | P | tests and the bring-up plan (`bringup { step x; }`); `step` is class C inside `bringup { }` | renamed from `ladder`, `rung` (poll B026, B027); near-miss `ladder`, `rung`, `bring_up` |
| `if else match loop for while break continue return yield await try orelse catch defer errdefer exit unsafe` | P | control | guessable to programmers; `orelse`, `catch`, `errdefer` glossary lines; `yield` (anytime solver cut point), `exit` (`exit to(..)` image jump), `with` (record update) misleading to programmers; glossary lines |
| `lock`, `hold`, `atomic`, `with`, `within` | P | exclusion scopes, the record update, the wall-clock bound | `hold` collision with fluorite `hold:` and rate-contract `hold` |
| `undefined` | P | initializer of a plain-bit `var` written before read | guessable |
| `assert`, `assume`, `panic`, `on_panic` | P | runtime check (a panic site), waiver, panic | guessable |
| `every`, `deadline`, `frame`, `background` | C | run-line period, deadline, static frame size, background context | `frame` weak (static bytes for locals that live across an `await`, not a stack frame); glossary line; collision with hematite frame |
| `on_fault`, `on_error`, `on_init_error`, `restart`, `reset_system`, `reset_after`, `halt`, `safe_state`, `degrade` | C | fault policy on a run line or on the `watchdog` line | guessable; `safe_state` weak (it writes no actuator); glossary line |
| `watch`, `startup`, `window`, `early_warning`, `heartbeat` | C | clauses of the `watchdog` line | `startup` weak; glossary line |
| `adc`, `capture`, `pulse`, `count`, `per_rev`, `on`, `ref`, `rails`, `oversample`, `noise`, `bandwidth`, `dc`, `map`, `divider`, `calibrate`, `reset`, `via`, `echo`, `edge`, `through` | C | sensor header clauses | collision: `ref` is also the cuprite `temp_assumed` reference (`ref .pad`) and the fluorite reference node; `adc`, `ref`, `dc`, `rails`, `divider`, `bandwidth` are electronics words; glossary lines; `rails` weak (reserved end counts) |
| `sat`, `trap` | C | store-mode slot words | `sat` weak (saturate); glossary line |
| `reinit_on_fault`, `age` | C | declaration clauses | guessable |
| `lifecycle`, `init`, `reset_on`, `carry_over`, `on_nonfinite`, `track`, `mirrored`, `ecc` | C | `static` lifecycle and storage qualifiers | `ecc` fail alone; glossary line |
| `alive` | C | statement: the watched task reports alive (`Q33107 alive_before_validation`) | guessable |
| `commit` | C | `commit { .. } at e;` coherent multi-field write (CANON K25) | guessable |
| `relax` | C | a mode-scoped relaxation with a waiver | weak; glossary line |
| `model`, `impl`, `interface`, `invariant`, `valid`, `modes` | C | model form (v0.5) | guessable |
| `observe`, `when`, `envelope` | C | claim and release clauses | guessable |
| `tick`, `fine_tick`, `dispatch`, `budget_timer`, `measure_timer`, `stack`, `frames`, `init`, `vectors`, `idle`, `fpu`, `cache`, `split`, `panic`, `timing`, `zero`, `copy`, `from`, `measured`, `exact`, `bounded`, `periodic`, `armed`, `polled`, `busy`, `wfi`, `sleep`, `save_in_isr`, `blackbox`, `none`, `icache`, `dcache` | C | `runtime` keys and values (`timing: measured`) | `dispatch`, `vectors` fail alone (interrupt vectors the scheduler uses; where the vector table is placed); glossary lines |
| `checksum`, `expires`, `mode_exit`, `mutate`, `replay`, `against` | C | calibration, mutation and replay clauses | guessable |
| profile (`.qzp`) words: `board entry peripheral bus addrspace erratum fuses image net pin rail clock supply vector ..` | C | profile declarations (quartzite 2.4, 62 words) | domain words; quartzite 16 defines each |
| `spawn`, `cancel` | C | systems profile (v1) | guessable |
| kernel profile words: `extern export lockclass lockfree percpu rcu_read nmi deferred thread module class inside by effects` | C | kernel profile and memory model (v1) | domain words; quartzite 41 |
| `mode`, `entry`, `safe`, `power`, `stops`, `ignore` | C | program modes and their transitions | `safe` weak; glossary line |
| `speaks` | C | a driver's proto relation | weak; glossary line |
| `.to`, `.round`, `.sat`, `.wrap`, `.check`, `.exact`, `.zoh`, `.tustin` | std | conversion and discretization method words (std names, not keywords) | guessable to engineers |
| `param`, `source`, `derived`, `release`, `type`, `thread`, `plant` | P | item heads used in quartzite s19, s20, s22, s41 and lithos 4.9, 4.12, 14.5 (a parameter, an event source, a derived declaration, a release block, a type alias, a stream, a thread (v1), a plant model) (position: head; registered nov14, decision N14-S3) | guessable |
| `on`, `ready`, `via` | C | sensor header clauses: the part mode, the trigger, the part, the readiness condition, the path the reading takes (position: clause; registered nov14, decision N14-S3) | guessable |
| `angle`, `bound`, `domain`, `max_rate`, `steps` | C | clause words: an angle-domain axis, a bound, a domain, the maximum event rate, a step count (position: clause; registered nov14, decision N14-S3) | guessable |
| `extern`, `export`, `lib`, `ram`, `masks`, `reentrant` | C | foreign C in a firmware program (quartzite 41.10a, tier v0; decision N14-Q217) | `extern` guessable to C programmers; the rest domain words |
| `region` | C | a profile declaration: a named address range with its capabilities (quartzite 24.1a); not a near-miss for `addrspace` | guessable |

## galena

| Keyword | Class | Meaning | Guessability |
|---|---|---|---|
| `module` | R | a hardware unit with elaboration args `#( )`, ports `( )` and a domain `on d` | collision with cuprite circuit `module` |
| `crossing module` | R | a declared synchronizer module (vendor or custom) | guessable |
| `inst` | R | the only way to create hardware from a module | guessable to HDL readers |
| `state` | R | a register in the module domain | guessable; "a release is a clock cycle" |
| `let` | G | a named combinational value, bound once | guessable |
| `wire` | R | a combinational value assigned in several statements (a default and overrides); no storage | guessable to HDL readers; often guessed for the old spelling `var` |
| `shared` | R | a single-writer register written by `drop(count: ..)` or `orelse` | collision with quartzite `shared` |
| `mem` | R | a memory with `kind`, `read_latency`, `ports`, `read_during_write` | guessable |
| `read_during_write` | C | read-during-write result: `.old`, `.new`, `.refused` | fail alone; glossary line |
| `noreset`, `init` | C | register without reset and its power-up value | guessable |
| `layout`, `enum`, `const`, `fn` | R | types, constants, functions | guessable |
| `regmap` | R | a soft block's register map (offsets only) | weak; glossary line |
| `memmap` | R | addresses of regmaps on a bus | weak; glossary line |
| `rw`, `ro`, `wo`, `w1c` | F | regmap access words (quartzite's access kinds) | guessable to firmware readers |
| `commit at`, `group` | C | the only coherence word on a regmap field (CANON K25) | guessable |
| `reset_on` | C | a field reset by an event (`reset_on <wd>.trip`) | guessable |
| `fabric` | R | clocks, resets and target kit (`fabric { clocks, reset, target }`) | weak; glossary line |
| `via pll`, `buffer global \| regional(near: ..)` | C | fabric clock derivation and buffer | guessable to FPGA readers |
| `release_sync`, `stretch` | C | fabric reset release and stretch | guessable |
| `target` | F | the target kit `<vendor>.<family>@<version>`; its subject id is `galena:kit.<family>@<version>` (CANON K1) | guessable |
| `reset_group` | R | resets with one root source | guessable |
| `pipe` | R | a pipelined module (`latency`, `ii`, `depth`) | collision with fluorite `Pipe` |
| `latency`, `ii`, `depth` | C | pipe clauses | `ii` fail alone; glossary line |
| `on` | C | the module or inst domain (`on sys`) | guessable |
| `at` | C | domain of a type (`T at d`) | weak alone; position separates it |
| `event` | T | `out event<d>` port: a one-cycle strobe | guessable |
| `async` | C | an asynchronous source (`async(src)`) | guessable |
| `proto`, `faces`, `rules`, `transactions`, `transfer` | K/C | the cycle layer of a proto | guessable |
| `on_full`, `drop`, `block` | C | arrow full policy | guessable |
| `model`, `action`, `invariant`, `map` | C | the device model and its mapping (galena 6.4) | guessable |
| `impl` | C | the implementation body; `impl <cell>` or `impl vendor "<sv module>"` selects a vendor impl | guessable |
| `todo` | C | an unwritten body (`G70105 todo_at_release`) | guessable; collision with cuprite `todo` |
| `assert`, `cover`, `assume` | C | immediate properties; `assume` only in property blocks (`G20402 assume_in_impl`) | guessable |
| `always`, `never`, `eventually`, `next`, `until`, `stable` | C | temporal operators in property blocks | guessable |
| `relax` | C | a multicycle path claim (`relax 2cycles when g for path a -> b`) | weak; glossary line |
| `io_standard`, `drive`, `role` | F | `Interface` port fields: IO standard, output strength, port role | `drive` collision with the test step `drive` |
| `bits`, `u`, `i`, `gray`, `onehot`, `ecc`, `clock` | T | width and encoding types | guessable to HDL readers |
| `ff_sync`, `async_fifo`, `reset_sync` | std | crossing primitives (std modules) | guessable |
| `side controller \| plant` | K | side clause on a module with a model | guessable |
| `out` | C | port direction qualifier (`y: out bool`) (position: qualifier; registered nov14, decision N14-S3) | guessable |
| `pos`, `nat`, `domain`, `type` | C | elaboration parameter kinds: positive integer, natural number, clock domain, type (position: value after `:` in `#( )`; registered nov14, decision N14-S3) | guessable |
| `irq`, `level`, `pulse`, `clear`, `vendor`, `lower`, `encloses`, `read_latency`, `kind`, `ports`, `be`, `path`, `for`, `when`, `property`, `impl refines`, `within`, `computed_from` | C | clause words found by the grammar run (interrupt line, level or pulse event, clear input, vendor IP, plant lowering, enclosure relation, memory read latency, kind, port list, byte enables, path, iteration, guard, property block, refinement, bound, carry derivation) (position: clause; registered nov14, decision N14-S3) | guessable |

## cuprite

| Keyword | Class | Meaning | Guessability |
|---|---|---|---|
| `board`, `rev` | R/C | the board container and its revision | guessable |
| `harness`, `system` | R | cable assembly; multi-board container (`rev r`) | `system` collision with fluorite `system` |
| `module` | R | a parameterized subcircuit (a sheet) | collision with galena `module` |
| `part` | R | a placed component (`part ref: facet { values }`) | collision with hematite `part` |
| `net`, `rail`, `ground` | R | membership sets; `rail x from src` | guessable |
| `open_drain`, `push_pull`, `analog`, `strap` | T | net types | `strap` weak; glossary line |
| `as`, `active_low` | C | alternate function and polarity on a membership line | guessable |
| `no_connect`, `unused` | R | pins left unconnected; pin disposition | guessable |
| `port` | R | a board-edge proto instance with a face | guessable |
| `power_mode` | R | a named operating state (`power_mode run { u2: run(..) }`) | guessable |
| `never_both` | C | an exclusivity claim over power states | guessable |
| `parasitic` | R | a declared bus capacitance or trace inductance | guessable |
| `boot` | R | boot mode, debug port, reset pin | guessable |
| `derating` | F | the derating policy package (required) | guessable |
| `connector`, `testpoint` | R | test and connector parts | guessable |
| `bringup`, `step` | R | the bring-up plan and its steps (cuprite 7.15) | renamed from `ladder`, `rung` (poll B026, B027); near-miss `ladder`, `rung`, `bring_up` |
| `pcb_intent`, `net_class`, `length_group`, `hot_loop`, `stackup` | R/C | layout intent rows (v0.5 for most rows, cuprite 7.14) | guessable to board designers |
| `mech` | R | the board's mechanical block, exported as `board_mech` | guessable |
| `ref`, `bond`, `terminate`, `barrier`, `shield` | R | reference layer: grounding, shielding, isolation edges | `bond` weak; glossary line |
| `slot`, `cable`, `route`, `spare` | R | harness bundle, cable facet, conductor route, spare conductor | `route` collision with hematite `route` |
| `mate` | R | connector-to-connector edge in a `system` (`<->`) | collision with hematite `mate` (same concept) |
| `bridge`, `half_bridges`, `chopper` | R/T | a set of half-bridges with one gate driver; a brake chopper | guessable to power engineers |
| `setting` | R | a configurable driver or CSA setting and its source (`strap`, `register`, `fixed`) | guessable |
| `fault_recovery` | R | the recovery path of a latched driver fault | guessable |
| `sense_chain`, `stage`, `in_modes`, `cal` | R/C | a measurement chain exported as `SenseChain@1` | guessable |
| `plant` | R | the board's plant composing other products' dynamics by name (`side plant`) | guessable to control engineers |
| `hard_fault`, `heartbeat`, `duty_max`, `progress`, `drive_limit`, `part_temp`, `dead_time` | R/C | the seven cuprite `Obligation@1` row keywords (CANON K1); a bridge named with one is `C53107 reserved_name` | `temp_assumed` guessable; `drive_limit` weak; glossary lines |
| `phase_limit` | C | the reserved name of the phase-current export (`require phase_limit: i_phase(<bridge>) <= <limit>`, cuprite 7.3 CU-B6) | guessable |
| `facet`, `footprint`, `placement`, `document`, `reviewed`, `origin`, `class` | R/F | the facet item (the item head of a `.cupp` facet file) and its header fields (cuprite 7.3b) | `footprint` guessable; `facet` needs its glossary line |
| `layout` | R | where the board's layout is: `layout: kicad_pcb(..)` or `layout: none` | guessable |
| `safe` | C | trailing clause on a net whose load must hold its off level before firmware runs (`safe(off: low)`); a net cuprite makes a `safe` load by derivation (cuprite 7.3) is exported with `safe(off: <level>)`, none written; quartzite reads the level, written or derived, as the safe state of each actuator on the net (GLOSSARY `actuator`; quartzite 16.2 (d), 23.3); an actuator whose net has neither is `Q07103 fact_pin_safe_missing` under `std.policy` | guessable with the clause; collision with quartzite `safe` mode |
| `sequence` | R | authored rail order (`sequence a before b`) | guessable; collision with quartzite `sequence` |
| `connector`, `unused`, `inst` | R | board entries of 7.3a | guessable |
| `ambient`, `derating`, `supply_event`, `leak_allowed`, `firmware_absent`, `net_tie`, `option_bytes`, `during`, `yield`, `Probe`, `inject`, `spi_clear`, `enable_pulse`, `brake`, `coast`, `fault_safe`, `in_modes`, `cal`, `interface`, `input`, `compose`, `electrical`, `unmodelled`, `valid`, `retire` | R/C/F/T | words the 7.19 boards use that had no row here (class per 7.3a: item heads R, clause words C, record keys F, `Probe` T) | `leak_allowed` and `retire` weak: glossary lines; the rest guessable |
| `series`, `bus`, `for` (net families, written for .. in with the kernel word in) | R/C | v0.5 net-authoring forms that expand to named nets (cuprite 7.21) | guessable |
| `bridge_off`, `beats`, `hold_off` | C | row-text words of the hard-fault and heartbeat rows (CANON K37) | guessable |
| `margin` | C | the `dead_time margin` allowance | collision with K35 `margin(claim)` and hematite `margin` |
| `ref .pad \| ref .junction` | C/F | what a cuprite `part_temp` limit refers to | guessable |
| `arbitrated_by` | C | who may drive a shared net | guessable |
| `over mating`, `over silicon_rev` | C | connector-state and silicon-revision case axes | guessable |
| `proves`, `rule`, `per`, `why` | C | model and rule rows | `rule` collision with fluorite `rule` (parallel job) |
| `Supply` | T | a power source not yet chosen (`part n: Supply { v, i }`; an unpicked part of another class is `generic.<class> { }`, cuprite 7.3), grade `sketch` | guessable; renamed from `Demand` (poll B074); `Demand` in a cuprite file is `R10212 word_misspelt` |
| `todo` | C | a stub body graded `contract` | collision with galena `todo` |
| `v_oc`, `v_in`, `i`, `i_draw`, `i_pulse`, `inrush`, `surge`, `esd`, `transient`, `capacity`, `z_src`, `z_in`, `pins` | F | proto `electrical` fields (3.6, Protocols) | domain words; cuprite 7.6, 7.8 |
| `facing` | C | clause words of rails, events and rows (position: clause; registered nov14, decision N14-S3) | guessable |
| `side`, `receptacle`, `plug`, `keepouts`, `chassis`, `pe`, `thermal_pads`, `mounting_holes`, `connectors` | F | record keys of parts, connectors and the `mech { }` record (position: key; registered nov14, decision N14-S3) | guessable |

## hematite

| Keyword | Class | Meaning | Guessability |
|---|---|---|---|
| `assembly` | R | the hematite unit | guessable |
| `boundary`, `load_case` | R/F | environment record; a load case inside it | guessable |
| `temp_op`, `temp_ref` | F | operating temperature band; the reference temperature drawings hold at | guessable; `t_` means time only |
| `frame`, `drf`, `datums` | R/C | coordinate frames; a datum reference frame from datums | `frame` collision with quartzite run-line frame |
| `material`, `Alloy`, `Polymer`, `Elastomer` | R/T | a narrowed material record and its kind | guessable (`Alloy`: blind poll modal word is `Metal`; rename decided in the shared round) |
| `condition`, `product_form`, `thickness`, `orientation`, `valid` | F | material record keys | guessable |
| `basis` | C | allowable basis: `.a_basis`, `.b_basis`, `.s_basis`, `.min_spec` | weak; glossary line |
| `part`, `Solid`, `Instrument` | R/T | a solid part; a measuring part (v0.5) | `part` collision with cuprite |
| `tolerancing`, `tables`, `general_tolerance`, `process` | F | tolerancing standard, class tables, default class, capability rows | guessable |
| `datum`, `Plane`, `Axis`, `Point` | R/T | an authored reference | `datum` weak; glossary line |
| `perpendicular`, `parallel`, `coaxial`, `dist`, `angle`, `pos`, `pos_window`, `normal` | F | datum relations | guessable |
| `basic`, `position`, `rfs`, `mmc`, `lmc`, `flatness`, `perpendicularity` | F/C | GD&T terms | fail alone (standard words); glossary lines |
| `tapped`, `drill_depth`, `tap_chamfer`, `countersink`, `made_by`, `finish` | F | hole and surface facts | guessable, except `tap_chamfer`: weak (the tap's bottom lead, not the mouth chamfer) |
| `edge`, `Blend`, `Chamfer`, `Break`, `Bend` | R/T | edge claims | guessable |
| `body`, `on skeleton`, `bounding` | F/C | the part geometry bound to datums; an exact enclosure fragment | `body` collision with a declaration body; `bounding` renamed from `bracket:` (poll B144); glossary line |
| `block`, `plate`, `cylinder`, `tube`, `lug` | T | CSG primitives | guessable |
| `mate`, `Fixed`, `Fastened`, `Pinned`, `Sliding`, `Pressed`, `Rolling`, `Connector` | R/T | typed edges between datums; a binding of a cuprite system mate | guessable |
| `paths`, `stack`, `load`, `heat` | F | which analyses cross a mate | guessable |
| `fasteners`, `bearing`, `engagement_min`, `contact`, `area`, `roughness`, `pressure`, `interface` | F | mate fields | guessable |
| `.dry`, `.filler`, `h_contact`, `r_contact` | F | contact interface kinds and their fields | guessable |
| `fit`, `Clearance`, `Transition`, `Interference`, `hole`, `shaft` | R/T/F | an ISO hole-shaft fit | `fit` collision with `Fit@1`/`#fit=` |
| `stack`, `gap`, `along`, `through`, `chain` | R/C | a tolerance stack as a query over mates | guessable |
| `load_path`, `heat_path`, `conduct` | R/C | load and heat chains; conduction through a part's bulk | guessable |
| `keepout`, `keepin`, `route`, `waypoints` | R/F | volumes and cable paths | `route` collision with cuprite |
| `check` | R | a named obligation group of a registered kind | collision with `lithos check` |
| `static`, `buckling`, `fatigue`, `bearing_life`, `mass`, `cutout`, `access`, `disjoint`, `inspectable`, `floating_fastener`, `fixed_fastener`, `engagement`, `clearance`, `fit`, `stack`, `route`, `edge` | C | check kinds (CANON K47) | guessable |
| `method`, `net_section_tension`, `bearing_stress`, `shear_out`, `transverse`, `web_crippling`, `axial`, `bending`, `torsion`, `thin_wall_pressure`, `von_mises`, `tresca`, `max_principal`, `.euler`, `.johnson` | F/C | check method words | domain words; hematite 7.4 |
| `end_fixity`, `mean_stress`, `stress_concentration`, `surface`, `size`, `reliability`, `damage_limit`, `spectrum`, `a_iso`, `c_dyn`, `kind`, `load_factors`, `transverse_efficiency`, `crippling_coefficient`, `bearing_diameter` | F | check keys (hematite 7; `spectrum` is an argument written inside `fatigue(..)`, never in the check's braces; its registry position `key` is that `spectrum:` argument) | domain words; `end_fixity`, `a_iso`, `c_dyn` fail alone: hematite 7.4, 7.6 define them |
| `Box` | T | keepout and keepin volume kind (`Cylinder`, `Extrude` later) | guessable |
| `shape_tol`, `units`, `placed`, `pose`, `rot_x`, `rot_y`, `rot_z` | F/C | producer body request fields; frame poses | `shape_tol` weak; hematite 3.4 |
| `on`, `size`, `from`, `offset`, `between`, `span`, `toward`, `face`, `axis`, `w`, `t`, `e`, `l`, `d`, `d_in`, `d_out`, `len`, `source_area` | F | primitive and `conduct` arguments | single letters fail alone: hematite 3.3 table |
| `Ra`, `impedance`, `overlap`, `align`, `hole`, `growth`, `conductive`, `emissivity`, `bend_r`, `factor`, `f`, `m`, `at` | F | contact, mate, finish, route and load-case fields | guessable except `f`, `m` (force, moment) |
| `.asme_y14_5_2018`, `.iso_gps`, `.independency`, `.envelope`, `.tol`, `norm`, `uniform`, `sigma`, `basquin`, `sf` | C | tolerancing standards, tolerance and distribution forms, fatigue curve | standard words |
| `item`, `rev`, `drawing`, `cites`, `pull`, `characteristics`, `bom`, `waivers`, `measures`, `u`, `origin` | F/C | part identity, drawing citation, pull axis, views, policy and instrument fields | hematite part 2, 13.2 |
| `margin` | F | margin of safety | collision with K35 `margin(claim)` and cuprite `margin` |
| `dynamics` | R | a moving-mass plant model (`side plant`) | guessable |
| `inertia`, `stiffness`, `damping`, `friction`, `viscous`, `coulomb` | F | dynamics parameters | guessable |
| `part_temp` | R | a part-temperature `Obligation@1` row (CANON K45) | guessable |
| `mech_intent`, `conductances`, `mass_props` | F | exported carries | guessable |
| `view`, `section`, `limits`, `diff`, `explode`, `flat`, `inspect` | R/C | geometry views | guessable |
| `wear` | F | a drift over life on a datum | guessable |
| `typ` | C | accepted as a basis word only to be refused when read (`H50301 allowable_without_basis`) | misleading by design; the code names the fix |
| `Cylinder`, `Extrude` | T | keepout and keepin volume kinds (position: type; registered nov14, decision N14-S3) | guessable |
| `step`, `skeleton`, `path` | C | clause and argument words of bodies, primitives, routes and frames (hematite 3, 13.1) (position: clause or argument; registered nov14, decision N14-S3) | guessable |
| `k`, `r`, `a`, `b`, `tc` | F | one-letter primitive arguments; each fails alone: the hematite 3.3 table defines it (position: key (one letter); registered nov14, decision N14-S3) | fail alone; glossary line |
| `max`, `temp` | F | record keys of tolerances, distributions, fatigue curves, finishes and policy (position: key; registered nov14, decision N14-S3) | guessable |

## fluorite

| Keyword | Class | Meaning | Guessability |
|---|---|---|---|
| `system` | R | the fluorite unit | collision with cuprite `system` |
| `boundary`, `p_ref`, `temp_amb`, `life`, `states`, `events`, `holds_for` | R/F | environment, case axes, a tolerated no-flow duration | guessable |
| `medium`, `Medium`, `formulation`, `implementation`, `valid`, `composition` | R/T/F | the fluid as a narrowed record | `medium` weak; glossary line |
| `demand`, `Demand` | R/T | what the system must do (rows below) | guessable; the cuprite kind is `Supply` (decision N14-S7) |
| `cool` | F | keep obligation-set parts at or under their assumed temperature (proves cuprite `part_temp` rows) | guessable |
| `hold` | F | keep nodes inside a band (proves `part_temp` rows) | guessable; collision with quartzite `hold` |
| `sink` | F | the temperature that takes the heat | misleading alone (a heatsink); glossary line |
| `flow`, `dp`, `power`, `surge` | F | demand rows | `dp` weak; glossary line |
| `cases` | C | power-mode-to-state map | guessable |
| `flownet`, `Hydraulic`, `p_kind` | R/T/F | the hydraulic implementation and its pressure kind | guessable; `p_kind` weak (gauge or absolute; glossary line) |
| `Tank`, `Pipe`, `Valve`, `CheckValve`, `Pump`, `Exchanger`, `Exchanger2`, `Mixer`, `Meter`, `Join`, `Split` | T | element and junction kinds | `Exchanger2` weak (two fluid sides); `Pipe` collision with galena `pipe` |
| `passage`, `sizing`, `curve`, `speed`, `shaft`, `rise`, `fittings`, `rating`, `roughness`, `d_inner`, `length`, `wave_speed` | F | element fields | guessable |
| `cv`, `kv`, `fl`, `xt`, `characteristic`, `rangeability`, `positions` | F | valve fields | fail alone; glossary lines; kinds refuse a swap |
| `ua`, `area`, `fouling`, `heat`, `sides` | F | exchanger fields | `ua` fail alone; glossary line |
| `direction`, `regime` | F | admitted flow sign; friction branch policy | guessable / weak |
| `share`, `coupling`, `controlled_by`, `in_modes` | F | parallel pumps | guessable |
| `rule` | R | an implementation-side physics limit inside a flownet | collision with cuprite `rule` |
| `npsh_a`, `npsh_r`, `subcooling`, `velocity`, `cv_required`, `choked` | C | rule functions | fail alone (trade words); glossary lines |
| `thermal`, `node` | R | a heat net and its named nodes | `thermal` collision with cuprite facet field |
| `g`, `convect`, `radiate` | C | conductance, film and radiation edges | `g` weak; the `[W/K]` unit at the call disambiguates |
| `speed_sync` | F | the fluorite `Obligation@1` keyword (CANON K65) | guessable |
| `level`, `vented`, `p_gas`, `closure`, `measures`, `accuracy`, `kind`, `arrangement`, `rated`, `pos` | F | tank, check-valve, meter, exchanger and valve fields; `measures` takes `.flow`, `.pressure` or `.temp` | guessable |
| `c`, `q` | F | node capacitance and authored heat source | fail alone; glossary line |
| `emissivity`, `h`, `to`, `d_temp`, `airflow`, `via` | F/C | edge-call and row arguments | `h`, `d_temp` weak |
| `pump_dynamics`, `meters` | C | export builders | guessable |
| `sinks`, `absorbed_flux`, `sink_capacity`, `heat_gain`, `view`, `slope` | F | further sink temperatures; absorbed radiation per area; capacity rate of the sink stream; heat a cold element or cold net takes from ambient; view factor of a radiating surface; bound on a tabulated property's change per kelvin | `sink_capacity`, `view`, `slope` weak (glossary lines); the rest guessable |
| `fit_gen` | F | the generation a fitted element is pinned to (was `fit:`) (position: key; registered nov14, decision N14-S3) | guessable |


<!-- GENERATED by tools/grammar/gen_keywords.py from registry/keywords.tsv; do not edit by hand -->

## Registered since the bootstrap (generated)

Rows of `registry/keywords.tsv` whose word is not in the tables above, one per product and word; the tsv is the source of truth.

| Product | Keyword | Class | Position | Meaning | Guessability | Section |
|---|---|---|---|---|---|---|
| kernel | `case` | K | clause | binds a declaration to one point of a case axis (`case: <alias>.<point>`, `mode m case pm.x`); 3.6 Case axes (N14-L349) | weak | lithos 3.6 |
| kernel | `corrects` | K | clause | marks a K34 term that replaces the band a bench refuted (`.. retire: identify(s) corrects #fit=2 because "..";`) | guessable | lithos 4.4 |
| kernel | `inout` | K | qualifier | type qualifier: a parameter the callee both reads and writes | guessable | lithos 3 |
| kernel | `model` | K | head | a co-simulation model binding `model fw: renode(..);` (lithos 11.5) | guessable | lithos 11.2 |
| kernel | `on` | K | clause | names the target a declaration sits on: a port on a connector, a progress claim on an observable, a module on a domain | guessable | lithos 3.6 |
| kernel | `out` | K | qualifier | type qualifier: a parameter the callee writes and the caller reads back | guessable | lithos 3 |
| kernel | `reaches` | K | callee | test predicate: the run enters the named mode or exit (`expect launched: reaches(launch) within 3 resets;`, lithos 11.2) | guessable | lithos 11.2 |
| kernel | `secret` | K | qualifier | type qualifier: a value that must not reach an observable output and never comes from a source literal (quartzite 26) | guessable | lithos 3 |
| kernel | `when` | K | clause | the guard of a claim (`progress p: on o within d when g;`, CANON K34) | guessable | lithos 3.6 |
| kernel | `wrapping` | K | qualifier | type qualifier: integer arithmetic that wraps modulo the width instead of being checked (a plain-bit type) | guessable | lithos 3 |
| quartzite | `above` | C | clause | `above x` on a run line: this context is ordered above context `x` in the derived priority table, a constraint the deadlines do not state (21.3) | weak | quartzite 2.4 |
| quartzite | `access` | C | clause | `access(k)` on a register field, `access: k` on an address space: the access kind (read-only, read-write and the like) where it differs from the enclosing declaration (17.1) | weak | quartzite 2.4 |
| quartzite | `addrspace` | P | head | declares an address space of a Harvard or banked part: word size, pointer type, access | weak | quartzite 24.1 |
| quartzite | `alias_margin` | C | clause | the required margin between a sensor chain bandwidth and its Nyquist frequency (`alias_margin 20dB`) | guessable | quartzite 12.2 |
| quartzite | `align` | C | clause | `align(k)` on a stream arrow into a `ring`: the alignment `k` of its transfers (22) | weak | quartzite 2.4 |
| quartzite | `alive_on_error` | C | clause | `alive_on_error .yes \| .no` on the run line of a watched task whose errors are ignored or counted: whether an errored release still counts as alive for the watchdog (21.4) | weak | quartzite 2.4 |
| quartzite | `alongside` | C | clause | `alongside x` on a run line: the same level as context `x` (one dispatcher vector; first in, first out and non-preemptive among them) | weak | quartzite 2.4 |
| quartzite | `arms` | C | clause | `arms [<handle>, ..]` on a mode: the one-shot handles a context released in that mode may arm (N14-Q190) | weak | quartzite 19.4 |
| quartzite | `around` | C | clause | `effect around(<sequence>)` on a register: the sequence wraps every access, for a hazard a trailing barrier cannot fix (17.1) | weak | quartzite 2.4 |
| quartzite | `as` | C | clause | `as` gives what stands before it a name or a type: `as <name>` names an arrow or stream so claims and the report can refer to it (22.2), and `REG as T` in a channel is the type the register value is read as (12.3) | weak | quartzite 2.4 |
| quartzite | `asm` | C | clause | the target assembly text of a lowered bundle, one string (`lower avr asm "..";`) | guessable | quartzite 18 |
| quartzite | `bank` | C | clause | `bank via(R) entry unknown \| known(k)` on a part: register addresses are paged by the select register `R`; `bank k` after a register's type names its page (12.3) | weak | quartzite 2.4 |
| quartzite | `below` | C | clause | `below x` on a run line: this context is ordered below context `x` in the derived priority table (21.3) | weak | quartzite 2.4 |
| quartzite | `board` | C | clause | `for board` in `test bringup for board { .. }`: the plan is the bring-up plan of the program's board (28) | weak | quartzite 2.4 |
| quartzite | `bounce` | C | clause | `bounce ..=d` on a switch part: its longest contact bounce, the floor of any `debounce(d)` on its net (`Q25608 debounce_below_bounce`) | weak | quartzite 2.4 |
| quartzite | `burst` | C | clause | `burst` on a register of a part profile: its bytes are read in one transaction, always (12.3) | weak | quartzite 2.4 |
| quartzite | `bus` | C | clause, head | names the bus of a part or of a level-source member in a fault record and in a supervision line; the `.qzp` head `bus` declares one (12.3) | weak | quartzite 2.4 |
| quartzite | `cacheable` | std | value | region capability: behind a cache that `runtime { cache: }` turns on (24.1a) | guessable | quartzite 24.1a |
| quartzite | `calibration` | P | head | declares a calibration region: placement, version, checksum, switch and its fields | guessable | quartzite 25.1 |
| quartzite | `calls` | C | clause | the `export "C"` functions a foreign function may call back (41.10a) | guessable | quartzite 41.10a |
| quartzite | `cancelled` | C | clause | `on cancelled -> S` in a state bracket, the state left when a wait inside is stopped from outside | guessable | quartzite 19.1 |
| quartzite | `channel` | C | clause, head | `channel <name>: REG as T ..` in a part profile: one register mapped to one typed value the program reads (12.3) | weak | quartzite 2.4 |
| quartzite | `class` | C | clause | `class <lockclass>` after a `shared` type: the lock class of the object (`shared Dev class dev_lock`, 41.4) | weak | quartzite 2.4 |
| quartzite | `clear_on` | C | clause | `clear_on(start \| stop)` after `sticky`: the transaction point at which the generated prologue clears the field | weak | quartzite 2.4 |
| quartzite | `cleared_by_supply` | C | clause | `cleared_by_supply` on a status member: only supplying data clears it (transmit-empty, transfer-complete), so a path that leaves it set must clear its enable bit (20.2) | weak | quartzite 2.4 |
| quartzite | `clock` | C | clause | `clock`: clock: a signal that ticks at a fixed rate and paces logic; cycle: one tick of it; clock domain: all logic paced by one clock; a signal passing between two domains goes through a crossing primitive | weak | quartzite 2.4 |
| quartzite | `coalesce` | C | clause | an event declared to merge repeated signals into one pending edge (`event e coalesce;`) | guessable | quartzite 21.1 |
| quartzite | `compat` | C | clause | the compatibility rule of a stored layout or calibration region (`compat backward`) | guessable | quartzite 25.1 |
| quartzite | `condition` | C | clause | `condition` on a member of a level source: a flag that holds the line asserted; the generated tail masks and samples every enabled one to confirm a release (22.3) | weak | quartzite 2.4 |
| quartzite | `consecutive` | C | clause | after `max: n` in `count(..)`: the errored releases are counted in a row, so a release that succeeds starts the count again | weak | quartzite 2.4 |
| quartzite | `const` | P | head2 | a function evaluated at compile time | guessable | quartzite 15 |
| quartzite | `converges` | C | clause | `converges <contract>` on an `anytime fn`: the written convergence contract of the solver (`bits(k) per step`, `linear(rho)`, `quadratic from err <= e0`; 15.6); absent, none is claimed | weak | quartzite 2.4 |
| quartzite | `core` | C | clause | `core <name>` on a run line: the core the context runs on, for a part whose facet states more than one core (v1; 31.1.31) | weak | quartzite 2.4 |
| quartzite | `cores` | std | value | region capability: the cores that reach the region (24.1a) | guessable | quartzite 24.1a |
| quartzite | `debounce` | C | clause | store mode: debounce on a stored reading (quartzite 10.2) | guessable | quartzite 2.4 |
| quartzite | `deferred` | C | clause | `deferred fn` and `inside deferred`: the deferred-work context class (a softirq-like context that may not wait or sleep, 41.2) | weak | quartzite 2.4 |
| quartzite | `destroys` | C | clause | `destroys <fact>` in an `entry: via(..) { }` block: a fact the bootloader overwrites; reading it is `Q02101 entry_fact_destroyed` | weak | quartzite 2.4 |
| quartzite | `dma` | std | value | region capability: the DMA controllers that can address the region (24.1a) | guessable | quartzite 24.1a |
| quartzite | `during` | C | clause | the time window of an injected fault (`nack during 30s..=31s`) | guessable | quartzite 36.8 |
| quartzite | `during_settle` | C | clause | what an on e reader does while a part settles: .drop or .defer | weak | quartzite 12.3 |
| quartzite | `effect` | C | clause | `effect after(..)` and `effect around(<sequence>)` on a register: the barrier or sequence the lowering emits with every access (a read-back, `dsb`, `isb`, n cycles; 17.1) | weak | quartzite 2.4 |
| quartzite | `effects` | C | clause | `effects(..)` on a function-pointer type or a public driver signature: its written effect set (`effects(acquires(dev_l))`, 41.3) | weak | quartzite 2.4 |
| quartzite | `ema` | C | clause | store mode: exponential moving average of a stored reading (`ema(tau: 90ms)`) | guessable | quartzite 10.2 |
| quartzite | `enables` | C | clause | `enables or_of(F1, F2, ..)` on an interrupt-enable field: the status flags that enable bit lets raise the line; without it the field is `Q07106 fact_enables_set_missing` | weak | quartzite 2.4 |
| quartzite | `erratum` | C | clause, head | `erratum <id> { affects, summary, workaround, source }` in a part profile: a silicon erratum; the program states `handles(<id>)` or is refused (16.1) | weak | quartzite 2.4 |
| quartzite | `escalate` | C | clause | `.escalate` after `on_storm`: the storm is raised as a fault of the context the vector releases (a task's `on_fault`; a system fault for a handler) and the line stays masked until that response restarts the context, which releases that mask, the line re-enabled with its pending flag cleared first once no other mask holds it (21.3) | weak | quartzite 2.4 |
| quartzite | `exclusive` | C | clause | `exclusive` on a flags register: at most one member is set at a time, so a set-pattern `match` need not cover subsets (17.1) | weak | quartzite 2.4 |
| quartzite | `expose` | C | clause | `expose(x as T[State])` in an `entry: via(..) { }` block: a resource the bootloader hands over already in a known typestate (16.2) | weak | quartzite 2.4 |
| quartzite | `fast` | std | value | region capability: zero-wait, uncached, core-coupled memory a flash stall does not stop (24.1a) | guessable | quartzite 24.1a |
| quartzite | `fixed` | C | clause | `fixed <name> @ <off>: <Layout> = from link(<generator>)` in an `image`: a record the linker computes and the program never writes (a segment table, a length, a checksum; 16.1) | weak | quartzite 2.4 |
| quartzite | `fuses` | C | clause | `fuses { <key>: <value> }`: the fuse or option-byte settings the program requires of the part, checked against the profile (`fuses { bod: .. }`, 16.1: `bod` is the part's brown-out reset level, a fuse or option-byte level that holds the part in reset while the MCU's own supply is below the level's trip point, which lies anywhere in the datasheet band; `<v>` is the level's typical falling trip voltage, which names the row of the part's fuse table whose value, as the part profile prints it, equals `<v>`; no rule compares the level with a voltage, 12.1, 12.7) | weak | quartzite 2.4 |
| quartzite | `gated_by` | C | clause | `gated_by(<clock>)` on a register: it is accessible only while that clock is enabled, tracked as a typestate (17.1) | weak | quartzite 2.4 |
| quartzite | `handles` | C | clause | `handles(E)`: the written statement that this code handles erratum `E` of the part profile; an erratum nothing handles is `Q07001 erratum_unhandled` (16.1) | weak | quartzite 2.4 |
| quartzite | `hyst` | C | clause | store mode: hysteresis on a stored reading (quartzite 10.2) | guessable | quartzite 2.4 |
| quartzite | `identity` | C | clause, lead | `identity` of a part or board: the readable fact (an id register, strap pins, an OTP word) that startup compares with the `use` line under `startup.identity: check` (16.2) | weak | quartzite 2.4 |
| quartzite | `image` | C | clause | `image { app_a, app_b }` and `image <name> { .. }`: an application slot of a bootloader layout, with the `fixed` records the linker emits into it (25) | weak | quartzite 2.4 |
| quartzite | `incoherent` | C | clause | `incoherent` on a snapshot group: hardware may change the members between their reads, so a refinement across them is refused (`Q41201 snapshot_incoherent_refinement`); on a region: it needs a cache-maintenance operation before a DMA lend | weak | quartzite 2.4 |
| quartzite | `inside` | C | clause | `inside <classes>` after a function-pointer type: the context classes the pointer may be called from (`fn(&X) -> void inside deferred`, 41.3) | weak | quartzite 2.4 |
| quartzite | `isolation` | C | clause | (v0.5) isolation .mpu: the MPU fence of a restartable task; with no clause the task is unfenced | weak | quartzite 23.3 |
| quartzite | `kalman` | C | clause | store mode: a Kalman filter state (`kalman(plant, Q: .., R: ..)`) | guessable | quartzite 10.2 |
| quartzite | `keeps_data` | C | clause | `keeps_data` on an error flag: when the flag is set the byte in the data register is intact and a later one is lost (`ORE keeps_data`, 1.2) | weak | quartzite 2.4 |
| quartzite | `kill_min` | C | clause | `kill_min: p` in a `suite`: the least share of program mutants that a test or claim must kill (`kill_min: 100%`, 28) | weak | quartzite 2.4 |
| quartzite | `latched` | C | clause | `latched` on a snapshot group: the hardware latches the members together, so the group reads as one coherent value (17.2) | weak | quartzite 2.4 |
| quartzite | `latent` | P | head | declares a latent (unobserved) scenario input with its process model | weak | quartzite 36.8 |
| quartzite | `leaves` | C | clause | `leaves <fact>` in an `entry: via(..) { }` block: a state the bootloader leaves behind for the program (`leaves wdt armed(16ms)`, 16.2) | weak | quartzite 2.4 |
| quartzite | `legal` | C | clause | the closed list of values a part-profile mode register may take (`mode via(R) legal [..]`) | guessable | quartzite 12.3 |
| quartzite | `lockclass` | C | clause, head | `lockclass <name>;`: declares a lock class, the unit of the program's lock order (41.4); unused in firmware, where each `shared` object is its own class | weak | quartzite 2.4 |
| quartzite | `lockfree` | C | clause | `lockfree` on a `shared` object: it is accessed only by marked atomic operations with a written ordering word, never under a lock (41.5) | weak | quartzite 2.4 |
| quartzite | `lower` | C | clause, lead | `lower <arch> asm "..";` in a profile sequence: the assembly bundle a `window` or `no_other_store` sequence lowers to on that architecture (18) | weak | quartzite 2.4 |
| quartzite | `mapped` | std | value | region capability: unreachable until a named sequence has run (24.1a) | guessable | quartzite 24.1a |
| quartzite | `mask_for` | C | clause | `.mask_for(d)` after `on_storm`: the line, masked at the first arrival the arrival check refuses, is unmasked `d` later, once no other mask holds it; edges under the mask are dropped (21.3) | weak | quartzite 2.4 |
| quartzite | `mask_source` | C | clause | `on_fault mask_source`: the fault action that masks the event source at its peripheral or EXTI mask register, so it releases nothing until a reset re-arms it | weak | quartzite 2.4 |
| quartzite | `masked_by` | C | clause | `masked_by(<field>)` on a `condition` member: the bit that can deassert the line while the condition holds; without it the member is `Q07110 fact_condition_masked_by_missing` | weak | quartzite 2.4 |
| quartzite | `max` | C | clause | `max: n` in `restart(max: n within d, ..)` and `count(errs, max: n consecutive, ..)`: the number of restarts or errored releases at which the `then:` action runs | weak | quartzite 2.4 |
| quartzite | `module` | C | clause | in quartzite a file is a module, named by its dotted path (`drivers/imu.qz` is `drivers.imu`); the word is written only in the kernel-profile load and unload declarations `module init` and `module exit` (41.11, v1) | weak | quartzite 2.4 |
| quartzite | `mpu` | C | clause | program refinements of part regions on an MPU: `mpu: [name: region[..] { uncached }]` (24.1a) | guessable | quartzite 24.1a |
| quartzite | `needs` | C | clause | the bring-up steps a step depends on (`step blink .. needs [panic_path] { }`) | guessable | quartzite 28.4 |
| quartzite | `needs_interrupts_masked` | C | clause | a sequence variant: the steps run with interrupts masked (quartzite 18) | guessable | quartzite 18 |
| quartzite | `net` | C | clause | `net <name>: <drive> { <pins> }` in a board description: one electrical net with its drive kind and the pins on it (`net spi_sck: push_pull edge 0ns..=5ns { u2.pa5 as spi1.sck, u5.clk }`, 5) | weak | quartzite 2.4 |
| quartzite | `neutral` | C | clause | `neutral: <v>` on a `from measure(..)` calibration source: the value the field holds while its source step runs; always written and inside the field's range (25.1, lithos 11.6) | guessable | quartzite 25.1 |
| quartzite | `nmi` | C | clause | `nmi fn`: a function of the non-maskable context class; it touches only `lockfree` objects no wider than the core's atomic width (41.2) | weak | quartzite 2.4 |
| quartzite | `no_other_store` | C | clause | a timed sequence permits no other store inside its window | guessable | quartzite 18 |
| quartzite | `normalize` | C | clause | `normalize(..)` in an `entry: via(..) { }` block: the state startup puts back to a known value before `init` (16.2) | weak | quartzite 2.4 |
| quartzite | `objective` | C | clause | the ordered objective list of a profile search; the last entry is the total tie-break | guessable | quartzite 16.5 |
| quartzite | `of` | C | clause | the region an address-space alias maps (`alias of data[..]`) | guessable | quartzite 24.1 |
| quartzite | `off` | C | clause | `remask off assumed(..)`: the written choice that a masked `condition` member is never re-enabled (22.3) | weak | quartzite 2.4 |
| quartzite | `on_invalid` | C | clause | retired spelling (3.A, decision N14-Q189); write `on .invalid -> <mode>`: what a calibration block does when its stored copy fails its checksum | guessable | quartzite 25.1 |
| quartzite | `on_storm` | C | clause | `on_storm .mask_for(d) \| .count \| .escalate` on a `source`: what happens to an arrival ahead of the schedule its declared `max_rate` allows; the vector's entry refuses it and masks the line (the arrival check, 21.3); no default: an external-edge source without it is `Q34712 edge_spacing_missing` | weak | quartzite 2.4 |
| quartzite | `or_of` | C | clause | `or_of(F1, F2, ..)`: the set of status flags that one line or one enable bit combines (`enables or_of(..)`; a `level` output held asserted until every flag is read) | weak | quartzite 2.4 |
| quartzite | `order` | C | clause | `order [..]` on a flags register: the order in which `for x in <flags>` visits the members, never bit order (6.1) | weak | quartzite 2.4 |
| quartzite | `output` | C | clause | when a filter output is valid (`output(.end_of_release)`) | guessable | quartzite 34 |
| quartzite | `owner` | C | clause | `owner(r)` on a register or field: the peripheral resource whose handle a program must hold to touch it (17.1); `owner external("..")` on an `extern region` | weak | quartzite 2.4 |
| quartzite | `paced_by` | C | clause | `paced_by <gen>` on a stream arrow: the generator that paces a stream whose sink raises no request (22) | weak | quartzite 2.4 |
| quartzite | `page_flip` | C | clause | `page_flip` after `switch`: the calibration set is activated by switching to the newly written flash page (25) | weak | quartzite 2.4 |
| quartzite | `parity` | std | value | region capability: single-bit error detection (24.1a) | guessable | quartzite 24.1a |
| quartzite | `per` | C | clause | `per step` in a `converges` contract: the contract's gain is counted for each solver step (`converges bits(k) per step`, 15.6) | weak | quartzite 2.4 |
| quartzite | `percpu` | C | clause | `percpu`: a per-core declaration and the region that reads it; its body may not wait or sleep (41.2) | weak | quartzite 2.4 |
| quartzite | `peripheral` | P | head | declares an IP-block instance in a profile: base address, registers and groups | guessable | quartzite 17.2 |
| quartzite | `persist` | C | clause | `persist(eeprom)` on a config group: the part keeps the fields across power cycles, so a field read before it is written needs `assume(persisted, ..)` (12.3) | weak | quartzite 2.4 |
| quartzite | `pin` | C | clause | `pin`: to fix a version or hash so it cannot drift: the `[toolchain]` pin, a dependency pin, `lithos lock` | weak | quartzite 2.4 |
| quartzite | `producer` | P | head2 | a function whose result is a derived carry, called with `derived` | guessable | lithos 3.6 |
| quartzite | `program_stall` | C | clause | `program_stall { erase: d_e, write: d_w } ..` on a flash `addrspace`: how long execution from that space stalls while a page is erased or a word is written (21.3) | weak | quartzite 2.4 |
| quartzite | `protected` | C | clause | `protected(by: s)` on a field: it is written only through the unlock sequence `s`; a plain store is refused (17.1, 18) | weak | quartzite 2.4 |
| quartzite | `pull_down` | C | clause | the configuration of unused pins (`unused pins: input pull_down;`) | guessable | quartzite 16.2 |
| quartzite | `rail` | C | clause | `rail <name>: <enable> settle <d>;`: a switched supply rail, a linear resource with typestate `Rail[Off \| Rising \| On]` (16.2) | weak | quartzite 2.4 |
| quartzite | `range` | C | clause | the measuring range of a sensor (`range 0V..=60V`) | guessable | quartzite 12.2 |
| quartzite | `rate` | C | clause | `rate ..=f` on a channel: the highest rate at which the part produces new values, checked against the reader's `every` period (`Q34809 sensor_rate_below_reader`) | weak | quartzite 2.4 |
| quartzite | `rcu_read` | C | clause | `rcu_read { .. }`: a read-side region of an RCU-protected object; its body may not wait or sleep (41.7) | weak | quartzite 2.4 |
| quartzite | `readback` | C | clause, lead | `readback true` on a config group: every `rw` field is read back and compared after the init writes (12.3) | weak | quartzite 2.4 |
| quartzite | `readonly` | C | clause | a foreign data symbol the object reads but never writes (41.10a) | guessable | quartzite 41.10a |
| quartzite | `realization` | C | clause | the realization form of a discrete filter (`realization(.df2t)`) | guessable | quartzite 34 |
| quartzite | `recover` | C | clause | `recover:` on a bus: how a hung bus is cleared after a warm reset or a stuck transaction (0.2 rule 21) | weak | quartzite 2.4 |
| quartzite | `remask` | C | clause | `remask <d>` on a `condition` member of a level source: the delay after a masking at which the generated step re-enables the member (22.3) | weak | quartzite 2.4 |
| quartzite | `report` | C | clause | what a bring-up step reports and where (`step x report probe.blackbox { .. }`) | guessable | quartzite 28.4 |
| quartzite | `resets` | C | clause | `resets <what>` in a profile sequence or entry fact: the step puts the named part, peripheral or core back to its reset state, so startup treats what follows as unconfigured (16.2, 18) | weak | quartzite 2.4 |
| quartzite | `residual` | C | clause | `residual <lambda>` on an `anytime fn`: a pure function from the solver state to a non-negative quantity, required when there is no `converges` clause (15.6); in a `calibrate { }` block, the band left after calibration (12.1) | weak | quartzite 2.4 |
| quartzite | `resumes` | C | clause | `resumes(clock: c)` in a sleep-mode row: the clock the core runs from on wake; when it is not the run-time tree the generated wake path re-applies the clock solve (21.1) | weak | quartzite 2.4 |
| quartzite | `retained` | std | value | region capability: contents survive the named sleep modes, reset kinds and power states, optionally `when(s)` (24.1a) | guessable | quartzite 24.1a |
| quartzite | `ro` | C | clause | register field access after the field type: read-only (`CHIP_ID: u8 ro`) | guessable | quartzite 17 |
| quartzite | `rounding` | C | clause | the rounding mode of a fixed-point filter (`rounding(.trunc)`) | guessable | quartzite 34 |
| quartzite | `rw` | std | value, clause | register field or address-space access: read-write (`access: rw`, `bool rw`) | guessable | quartzite 17 |
| quartzite | `rwx` | std | value | region capability: read, write and execute (24.1a) | guessable | quartzite 24.1a |
| quartzite | `rx` | std | value | region capability: read and execute (24.1a) | guessable | quartzite 24.1a |
| quartzite | `same` | C | clause | `-> same` in a state bracket, the state the handle came in with | guessable | quartzite 19.1 |
| quartzite | `search` | P | head | declares a profile search (the clock-tree solve) and its objective order | guessable | quartzite 16.5 |
| quartzite | `sections` | C | clause | the second-order section count of a filter (`sections(derived)`) | guessable | quartzite 34 |
| quartzite | `settle` | C | clause | `settle <d>` on a rail, a part or a sequence step: the time that must pass before the next access; startup and the generated transactions insert it (16.2) | weak | quartzite 2.4 |
| quartzite | `spare` | C | clause | `board.spare(n)`: a vector the part does not use, which `runtime { dispatch: [..] }` may take as a dispatcher level (20.4) | weak | quartzite 2.4 |
| quartzite | `speed` | C | clause | `domain speed` on a `source`: an event source whose arrivals follow shaft speed; its inter-arrival band is derived from `max_rate` (20.1) | weak | quartzite 2.4 |
| quartzite | `spin` | C | clause | a spin lock bound (`lock (x) spin <= 40us { }`) | guessable | quartzite 21.1 |
| quartzite | `spurious_ok` | C | clause, lead | `spurious_ok` on a vector: an interrupt on it with no bound handler is accepted and dropped where the generated `panic(.unexpected_interrupt(..))` would stand; the report lists the acceptance | weak | quartzite 2.4 |
| quartzite | `stack_guard` | C | clause | `stack_guard: none assumed(..)`: declines the stack guard floor item with one counted waiver (24.3) | fail | quartzite 2.4 |
| quartzite | `state` | P | head | the retired quartzite storage keyword; write `static` (`Q20322 storage_keyword_state`); still read as a head so the refusal is a coded one | guessable | quartzite 2.4 |
| quartzite | `step` | C | head | one step of the bring-up plan: what it reports or observes, what it needs, its body | guessable | quartzite 28.4 |
| quartzite | `sticky` | C | clause | `sticky` on a status field: it may still hold the state of the previous transaction until it is cleared (`sticky clear_on(start)`) | weak | quartzite 2.4 |
| quartzite | `stoppable` | C | clause | `stoppable: true \| false` on a watchdog: whether software can stop it once started (`false` for an STM32 IWDG), which the supervision check of 21.4 reads | weak | quartzite 2.4 |
| quartzite | `store` | C | clause | the storage scheme of a persistent layout (`store two_slot`) | guessable | quartzite 25 |
| quartzite | `suite` | P | head | declares a test suite with its mutation or bit-exact settings | guessable | quartzite 28.1 |
| quartzite | `supply` | C | clause | `supply <name> = <band>` in a board description: a supply and its voltage band (`supply vcc = 3.0..3.6V`), the band ADC claims read (12.1) | weak | quartzite 2.4 |
| quartzite | `switch` | C | clause | `switch <how>` on a `calibration`: how a newly written calibration set becomes the active one (`switch page_flip`, 25) | weak | quartzite 2.4 |
| quartzite | `symbol` | C | clause | the C symbol a foreign function or data symbol links to when it differs from its snake_case name, or the C type a `#[layout(c)]` record mirrors (41.10a) | guessable | quartzite 41.10a |
| quartzite | `tail` | std | value | `dispatch: tail`: tasks run in the releasing handler's tail on a `task_level: tail` core (20.0) | weak | quartzite 20.0 |
| quartzite | `takes_effect` | C | clause | `takes_effect(.on_update via(R.F) \| .immediate)` on a timer field: when a written value starts to apply (13) | weak | quartzite 2.4 |
| quartzite | `then` | C | clause | `then: <action>` in `restart(..)` and `count(..)`: the escalation that runs when the `max:` count is reached (`then: panic`, `then: safe_state`) | weak | quartzite 2.4 |
| quartzite | `triggers` | C | clause | `triggers(on_read: R)` on a part register: reading `R` starts the next measurement, and the generated `read()` orders its accesses by it (17.1) | weak | quartzite 2.4 |
| quartzite | `ulp` | C | clause | the units-in-the-last-place tolerance of a bit-exact suite (`b2b within 4 ulp`) | guessable | quartzite 28.1 |
| quartzite | `unless` | C | clause | the exception condition of a profile fact (`program_stall { .. } unless(other_space \| other_bank)`) | guessable | quartzite 24.1 |
| quartzite | `until` | C | clause | the stopping condition of an anytime solver call (`until err <= 1e-4`) | guessable | quartzite 15.6 |
| quartzite | `unused` | P | head | states the configuration of every pin the program does not use | guessable | quartzite 16.2 |
| quartzite | `uses` | C | clause | the peripherals, DMA channels and core timers a foreign object touches; each is claimed by the program (41.10a) | guessable | quartzite 41.10a |
| quartzite | `vector` | C | clause | `vector`: one hardware interrupt entry; the vector table maps each to its handler; not `vec` (quartzite 20.2) | weak | quartzite 2.4 |
| quartzite | `version` | C | clause | the layout version of a stored region (`version 1`) | guessable | quartzite 25.1 |
| quartzite | `volatile` | C | clause | a part's configuration is lost on the part's own reset (`config volatile;`), so startup rewrites it (quartzite 12.3) | guessable | quartzite 12.3 |
| quartzite | `w1c` | C | clause | register field access: write 1 to clear (`bool w1c`) | guessable | quartzite 17 |
| quartzite | `wait` | C | lead | waits a stated time inside an init sequence (`wait d;`) | guessable | quartzite 20 |
| quartzite | `width` | std | value | region capability: the access widths the region accepts (24.1a) | guessable | quartzite 24.1a |
| quartzite | `wo` | C | clause | register field access after the field type: write-only (`SYS_TRIGGER: SysTrigger wo`) | guessable | quartzite 17 |
| quartzite | `write_order` | C | clause | `write_order [..]` on a config group: the order in which its registers are written (`Q51106 write_order_violated`, 12.3) | weak | quartzite 2.4 |
| quartzite | `zeroed_by` | std | value | region capability: `zeroed_by: hardware`, needs no `zero` (24.1a) | guessable | quartzite 24.1a |
| galena | `as` | C | clause | binds a lowered plant to the solver that realizes it (`lower plant(..) as solver#(..)`) | guessable | galena 6.4 |
| galena | `base` | C | clause | the base address of a `memmap` row (`uart0: Uart base 0x400;`) | guessable | galena 6.8 |
| galena | `debounce` | C | clause | store mode: debounce a stored input (`debounce(20ms)`) | guessable | galena 6.3 |
| galena | `open_drain` | F | key | `open_drain`: an open-drain output field of the `Interface` record (`false` drives the pin low, `true` releases it to the board pull-up); reserved, v1 | guessable | galena 6.10 |
| galena | `params` | C | clause | `params(<key>: <const expr>, ..)` after `impl vendor "<sv module>"` on a module or an `inst`: the wrapped SV module's elaboration parameters | guessable | galena 6.4 |
| galena | `sat` | C | clause | store mode: the stored value saturates at its range | guessable | galena 6.3 |
| galena | `w1s` | C | clause | register field access: write 1 to set | guessable | galena 6.8 |
| galena | `wave` | K | head | a named wave literal `wave w = "..";` in a proto cycle layer or a test | guessable | galena 6.5 |
| galena | `wrap` | C | clause | store mode: the stored value wraps on overflow | guessable | galena 6.3 |
| cuprite | `axis` | R | head | `axis <name>: [..] { <state>: [..] }`: a case axis that gangs facet states moving together (N14-C108) | weak | cuprite 7.4 |
| cuprite | `battery_life` | R/C/F/T | head, clause, key | `require battery_life: battery_life(<port>) >= <dur> proved_by ..;`: the battery-life export quartzite's energy ledger proves | weak | cuprite 7.3 |
| cuprite | `edge` | C | clause | the required edge-rate band of an output net (optional; documentation, read by no rule) | guessable | cuprite 7.3 |
| cuprite | `generated` | std | value | value of a facet header `document.sha256` in a conformance fixture package only (cuprite 7.3b, Header) | weak | cuprite 7.3b |
| cuprite | `hold` | C | clause | the settle time a calibration row holds before it samples (`hold 100us`) | guessable | cuprite 7.3 |
| cuprite | `identity` | F | key | board identity: `identity: strap([<pin>, ..], levels: [..]) \| otp(<part>, <field>, <value>) \| none(because: "..");` (cuprite 7.3, Board identity and net roles) | guessable | cuprite 7.3 |
| cuprite | `inherited` | T | type | net type inside a module: the net outside the port says the type (`net d: inherited { din.sig, c.i }`) | guessable | cuprite 7.3 |
| cuprite | `otp` | std | value | a one-time-programmable identity source, `otp(<part>, <field>, <value>)` (cuprite 7.3) | weak | cuprite 7.3 |
| cuprite | `pull` | C | clause | `as <row> pull(up\|down)`: a program-enabled internal pull on an input-capable `af` row of a membership line, counted and configured as `gpio.in_pu` / `gpio.in_pd`; on an output or `analog` row `C52201 pin_function_missing` (decision N14-C81) | guessable | cuprite 7.3 |
| cuprite | `samples` | C | clause | the count unit of a calibration window (`>= 64 samples`) | guessable | cuprite 7.3 |
| cuprite | `temp_assumed` | R/C | head, clause | retired spelling (3.A, decisions N14-C115, N14-L346) of the cuprite row `require part_temp <part>: <= <limit> [ref .pad \| ref .junction] source ".."`: the temperature at which cuprite computes a part's dissipation | weak | cuprite 7.3 |
| cuprite | `values` | C | clause | the closed list of values a register-sourced driver setting may take | guessable | cuprite 7.3 |
| cuprite | `window` | C | clause | the sample window of a zero-current calibration (`window >= 64 samples`) | guessable | cuprite 7.3 |
| hematite | `accuracy` | F | key | Instrument field: the reading accuracy band (N14-H61) | weak | hematite 13.1 |
| hematite | `angularity` | F | key | GD&T zone key outside the v0 set: parsed, transcribed and reported `unproved: zone_unsupported(angularity)` (N14-H66) | weak | hematite 13.1 |
| hematite | `as` | C | clause | types an alias mate read from a cuprite system (`mate m = sys.mates.m4 as Connector { .. }`) | guessable | lithos 3.6 |
| hematite | `body_unread` | std | value | waiver slug of `assumed(body_unread, ..)` on a STEP body that no v0 reader reads (N14-H73) | weak | hematite 13.1 |
| hematite | `circular_runout` | F | key | GD&T zone key outside the v0 set: parsed, transcribed and reported `unproved: zone_unsupported(circular_runout)` (N14-H66) | weak | hematite 13.1 |
| hematite | `circularity` | F | key | GD&T zone key outside the v0 set: parsed, transcribed and reported `unproved: zone_unsupported(circularity)` (N14-H66) | weak | hematite 13.1 |
| hematite | `cylindricity` | F | key | GD&T zone key outside the v0 set: parsed, transcribed and reported `unproved: zone_unsupported(cylindricity)` (N14-H66) | weak | hematite 13.1 |
| hematite | `parallelism` | F | key | GD&T zone key outside the v0 set: parsed, transcribed and reported `unproved: zone_unsupported(parallelism)` (N14-H66) | weak | hematite 13.1 |
| hematite | `profile_line` | F | key | GD&T zone key outside the v0 set: parsed, transcribed and reported `unproved: zone_unsupported(profile_line)` (N14-H66) | weak | hematite 13.1 |
| hematite | `profile_surface` | F | key | GD&T zone key outside the v0 set: parsed, transcribed and reported `unproved: zone_unsupported(profile_surface)` (N14-H66) | weak | hematite 13.1 |
| hematite | `self` | R/C | clause | `frame.self`: the root frame of a file-scope part definition, bound to an instance's `in frame.<f>` (hematite 2.1) | guessable | hematite 13.1 |
| hematite | `straightness` | F | key | GD&T zone key outside the v0 set: parsed, transcribed and reported `unproved: zone_unsupported(straightness)` (N14-H66) | weak | hematite 13.1 |
| hematite | `to` | C | clause | the far end of a conduction path (`conduct(..) to <part>`) | guessable | hematite heat paths |
| hematite | `total_runout` | F | key | GD&T zone key outside the v0 set: parsed, transcribed and reported `unproved: zone_unsupported(total_runout)` (N14-H66) | weak | hematite 13.1 |
| hematite | `x` | std | value | axis word `x` (with sign `+x`, `-x`) | guessable | hematite 13.1 |
| hematite | `y` | std | value | axis word `y` | guessable | hematite 13.1 |
| hematite | `z` | std | value | axis word `z` | guessable | hematite 13.1 |
| fluorite | `cold` | std | value | the cold side of a two-sided exchanger (`x.cold`) | guessable | fluorite 5.1 |
| fluorite | `coolprop` | F | callee | the pinned CoolProp property producer (medium implementation) | guessable | fluorite 2.6 |
| fluorite | `fd` | F | key | `fd`: valve style modifier (IEC 60534-2-1), read by the valve Reynolds-number check; see fluorite 3.2 | fail | fluorite 3.2 |
| fluorite | `head` | F | key | the head bound of a pump sizing record | guessable | fluorite 5.1 |
| fluorite | `hot` | std | value | the hot side of a two-sided exchanger (`x.hot`) | guessable | fluorite 5.1 |
| fluorite | `l` | F | key | `l:` argument of `natural(..)`: the characteristic length of the surface (N14-F77) | weak | fluorite 5.1 |
| fluorite | `natural` | C | clause | `h: natural(<row>, l: <length>)`: a natural-convection film coefficient from a `std.films` row (N14-F77) | weak | fluorite 5.1 |
| fluorite | `nodes` | F | key | the nodes a `thermally_isolated` waiver covers: it waives exactly the pairs of its listed nodes (`assumed(thermally_isolated, nodes: [..], ..)`) | guessable | fluorite 2.4 |
| fluorite | `of` | F/C | key, clause | `convect` and `radiate` argument: the surface binding, the hematite `MassProps@1.surface` entries (`<m>.<part>[.<datum>]` or a list) the `area` is bounded by (N14-F59) | weak | fluorite 2.4 |
| fluorite | `p` | F | key | the pressure band of a medium state box | guessable | fluorite 5.1 |
| fluorite | `r` | C | clause | edge call `r(<band> [K/W] source ..)`: a sourced resistance edge between nodes (N14-F70) | weak | fluorite 5.1 |
| fluorite | `rest` | F | key | the board's remaining heat: `bounds.board_heat[<mode>]` less the alias's rows (lower value 0, upper value `board_heat.hi` less the rows' `heat.hi`); a cuprite part named `rest` is written `<alias>[rest]` | weak | fluorite 2.4 |
| fluorite | `size` | F | key | `size`: nominal valve size, read by the valve Reynolds-number check; see fluorite 3.2 | weak | fluorite 3.2 |
| fluorite | `table` | F | callee | a supplier property table with slope bounds (medium implementation) | guessable | fluorite 2.6 |
| fluorite | `temp` | F | key | the temperature band of a medium state box (`valid: { temp: .., p: .. }`) | guessable | fluorite 5.1 |
| fluorite | `thermally_isolated` | std | value | waiver slug of `assume(thermally_isolated, nodes: [..], ..);`: the named nodes exchange no heat with the rest (N14-F65) | weak | fluorite 5.1 |
| fluorite | `wall` | std | value | the wall node of an exchanger heat direction (`heat: wall -> out`) | guessable | fluorite 5.1 |

## Words of the grouped rows (generated)

A row of the tables above that lists several words under one caption; here each word with its own meaning from `registry/keywords.tsv` (positions in brackets when one word has two meanings).

| Product | Keyword | Meaning |
|---|---|---|
| kernel | `and` | boolean conjunction on `bool` operands only (`a and b`); there is no `&&` |
| kernel | `or` | boolean disjunction on `bool` operands only (`a or b`); there is no `\|\|` |
| kernel | `not` | boolean negation of a `bool` (`not ready`); there is no prefix `!` on a `bool` |
| kernel | `before` | ordering: `a before b` holds when event or value `a` comes first (on a counter, correct within half its range) |
| kernel | `after` | ordering: `a after b` holds when event or value `a` comes later; the converse of `before` |
| kernel | `true` | the boolean literal true |
| kernel | `false` | the boolean literal false |
| kernel | `none` | the absent value of an optional `?T`, and the empty choice where a field takes `none` |
| kernel | `value` | the three roles: a datum |
| kernel | `intent` | an authored statement others rely on (obligation rows, plants) |
| kernel | `proof` | the outcome of proving an obligation |
| kernel | `wc` | worst case |
| kernel | `rss` | root-sum-square at a confidence |
| kernel | `q` | quantile |
| kernel | `because` | the stated reason of a waiver (`because: ".."`), beside its `expires:` |
| kernel | `expires` | the `expires:` a waiver carries beside its `because:`: a `"<yyyy-mm-dd>"` date, past which the waiver admits nothing, or `on mode_exit` where its language names it (lithos 3.6) |
| kernel | `select` | the one query declaration, `select <name> = <set> where <pred> [rank by <expr>] [from <carry>] [explain];`, binding the candidates that survive |
| kernel | `where` | the predicate clause of a `select`: the candidates it admits survive |
| kernel | `rank` | `rank by <expr>` in a `select`: orders the surviving candidates |
| kernel | `by` | the word after `rank` in a `select` (`rank by <expr>`), naming the ordering expression |
| kernel | `from` | `from <carry>` in a `select`: pins the source carry (`from vendor.lcsc@2026-10-01`); an unpinned source is not legal in a proof |
| kernel | `explain` | the `select` clause that prints, per candidate, which predicate term admitted or excluded it |
| kernel | `drift` | `drift(a ..= b over boundary.life)`: a band that moves with age along the service-life axis (3.6, Life and drift) |
| kernel | `life` | the service-life axis of a boundary (`life: 0h..=80_000h source ".."`); ageing is a case axis over it, not a hidden margin |
| kernel | `refines` | [clause] relation statements (CANON K34): implementation meets spec; [lead] starts a refinement statement (`refines d { }`) |
| kernel | `encloses` | plant model contains another within eps |
| kernel | `side` | `side controller` or `side plant`: which half of a controller/plant pair a spec-bearing unit is |
| kernel | `controller` | `side controller`: the unit is the controller half of a controller/plant pair |
| kernel | `plant` | `side plant`: the unit is the plant half, the model a controller acts on (`use .. as plant` composes one) |
| kernel | `band` | `band`: `Band<Q>`, a toleranced quantity with a worst-case interval `.wc` and a statistical view `.stat(k sigma)` |
| kernel | `expr` | the plain-expression arm of `band_expr` (CANON K34): a band computed from an expression over other bands |
| kernel | `exact` | the `band_expr` arm for a zero-width value; legal only under the single CANON K9 `exact` rule |
| kernel | `delay` | `unmodelled` term kind: an unmodelled time delay in a relation's `eps` (CANON K34); on a `cosim` wire, `delay 1step` holds the value one master tick and breaks an algebraic loop (lithos 11.5) |
| kernel | `add_out` | `unmodelled` term kind: an additive disturbance at the output |
| kernel | `gain` | `unmodelled` term kind: an unmodelled multiplicative gain error |
| kernel | `param` | `unmodelled` term kind: an uncertain model-parameter band |
| kernel | `dyn` | `unmodelled` term kind: unmodelled dynamics beyond the modelled transfer |
| kernel | `sim` | test and retire level `sim`: a simulation on the host or a host-side simulator (galena: the implementation; the galena model on the host is `twin(model)`, galena 6.9), one of the three test levels (`sim`, `twin`, `bench`); `proof` is a retire level, not a test level |
| kernel | `twin` | retire and test level: a run against the digital twin; bare `twin` means `twin(model)` (decision Q19); galena `twin(model)` runs the model actions on `host` and `twin(impl)` the emitted SV on Verilator (galena 6.9) |
| kernel | `bench` | test and retire level `bench`: the real hardware measured, one of the three test levels; `bench(<article>)` names the article |
| kernel | `identify` | `identify`: `lithos identify <subject>`: fits a model's coefficients to measured carries inside the row's declared valid box and writes the fit as a new carry (system identification); it is not a lookup, which is `lithos show <subject>` |
| kernel | `premise` | `retire: premise(<reason>)`: a term retired by a reason from the closed list (CANON K10), graded `assumed` |
| kernel | `closed` | `closed proof(<proof name>)`: a term retired by a non-stale `Proof@1` with outcome `proved` whose `proves` is its `term_hash` |
| kernel | `destructive` | premise reason: retiring the term by test would destroy the unit (CANON K10) |
| kernel | `one_shot` | premise reason: the event happens once per unit (a fuse, a one-time trip), so a test cannot repeat it (CANON K10) |
| kernel | `unsafe_to_excite` | premise reason: exciting the condition would pass a `hard_limit` field (CANON K10) |
| kernel | `unobservable` | premise reason: no probe can observe the quantity on the built unit (CANON K10) |
| kernel | `requires` | the release premises of a `variant`: `requires: tests [..]` or `requires: ladder [..] envelope { .. }` |
| kernel | `tests` | `requires: tests [<level>(<test>), ..]`: the tests a release variant needs passed |
| kernel | `ladder` | `requires: ladder [..]`: the fidelity ladder a release climbs, with its per-entry exceptions (N14-S7) |
| kernel | `residuals_closed_except` | `residuals_closed_except [<terms>]` on a ladder entry: the open terms that entry excepts, each one a counted waiver |
| kernel | `max_hil_debt` | release envelope key: the ceiling on `gating_debt` one release allows (CANON K35) |
| kernel | `min_serials` | release envelope key: the least number of fitted serials one release needs (CANON K17) |
| kernel | `fidelity` | the derived digest of a run's models and lowering manifest, printed `fidelity=<8 hex>` on each result group |
| kernel | `covers` | the terms a run's result covers (CANON K34); a `within(<eps>)` reads them closed |
| kernel | `fit` | the `Fit@1` generation pin: `#fit=<n>` names one fitted generation of a model carry |
| kernel | `test` | the test container head: `test <name> [for subject] [runs [levels]] [forall x: Domain] [expects slug] [skip assumed(..)] { .. }` |
| kernel | `for` | `test <name> for <subject>`: the design item the test exercises |
| kernel | `runs` | `runs [<levels>]`: the levels (`sim`, `twin`, `bench`) a test runs at; `proof` and `field` may not be written (`T50101 level_cannot_run`) |
| kernel | `forall` | `forall x: Domain` in a test header, or `forall x in d { }` in its body: the test runs for every value; a claim quantifies with `over` |
| kernel | `expects` | `expects <slug>`: the test is a fixture that expects the named diagnostic or fault |
| kernel | `skip` | `skip assumed(slug, because: "..", expires: "..")`: a counted waiver not to run the test; bare `skip` is `T10101 skip_without_waiver` |
| kernel | `expect` | [clause] `expect <name>: ..`: a named expectation inside a test; the name is the report row (unnamed is `T10102 expect_without_name`); [head] a test-body expectation `expect name: P within d;` (lithos 11.2) |
| kernel | `conforms` | relation in an expectation: the observed value lies inside the band a result's `predicts` line states |
| kernel | `matches` | relation in an expectation: a captured trace equals a declared wave (`bus.wave matches Bno055.init.wave`) |
| kernel | `drive` | [clause] drive a value or wave in a test; [head] a test-body entry `drive port: seq(..)` or `drive face: wave` (lithos 11.2); head so a test body parses and ends at `;` |
| kernel | `wave` | a wave literal (3.6, Waves) |
| kernel | `world` | [clause] the scenario item that generates every latent of a test (ambient, supply, faults) at `sim` and `twin`; [head] declares a scenario world: latent inputs before any transducer |
| kernel | `bind` | [clause] the scenario item that attaches models to a design's ports at `sim` and `twin`; not applied at `bench`; [head] binds world quantities to the transducers of a board for a scenario |
| kernel | `suite` | [clause] `suite`: a named group of scenarios run together with one world, binding, seed, run range and test levels (`suite nightly { .. }`); it reports each coverage entry `covered`, `waived` or `open`; [head] a test suite head `suite s { .. }` (lithos 11.1) |
| kernel | `cosim` | [clause] a co-simulation block wiring two or more models for one test (`cosim <name> for <test> { a.out -> b.in; }`); [head] declares a cosimulation loop for a test (`cosim name for test { }`) |
| kernel | `proto` | `proto`: one interface noun with electrical, cycle and driver layers, shared by cuprite, galena and quartzite |
| kernel | `electrical` | `electrical`: the one interface noun and its three layers |
| kernel | `cycle` | `cycle`: clock: a signal that ticks at a fixed rate and paces logic; cycle: one tick of it; clock domain: all logic paced by one clock; a signal passing between two domains goes through a crossing primitive |
| kernel | `driver` | the firmware layer of a `proto` (beside `electrical` and `cycle`): the register sequence quartzite owns |
| kernel | `latent` | [clause] a hidden world variable a test draws from a distribution (`latent vbat: V = uniform(3.0Vdc..=4.2Vdc);`); [head] a scenario latent input `latent v: T = <process>;` (lithos 11.4) |
| kernel | `probe` | [clause] a named point a test reads, on a board net or written by firmware; [head] a test-body probe `probe p: <observable>;` that records a signal |
| kernel | `seed` | [clause] the scenario random seed: a test's own `seed` wins over the suite's, then `--seed` (11.2); [head] the random seed line of a test body |
| kernel | `duration` | [clause] the run length of a test; a temporal expectation with no duration or other bound is `T10103 duration_missing`; [head] the simulated duration line of a test body |
| kernel | `compare` | a ladder print line, one per `compares[]` entry (`compare b2b bitexact <observable> ref <rung>`, lithos 11.10); no source clause spells it |
| kernel | `bitexact` | comparison mode: the two runs agree bit for bit (fixed-point back-to-back) |
| quartzite | `var` | mutable binding |
| quartzite | `static` | static storage; in a task or handle body `static x: T = init;` is cross-release storage kept from release to release (release 1 row B4) |
| quartzite | `shared` | [head] cross-context storage; [qualifier] type qualifier (grammar.ebnf.md <QUAL>) |
| quartzite | `fn` | [head] a function declaration (`fn name(params) -> T!E { .. }`); its kind word (`pure`, `anytime`, `interrupt`, `syscall`) goes before it; [head2] a function with no effect; [head2] a function evaluated at compile time; [head2] a function whose result is a derived carry, called with `derived`; [head2] a solver that returns its best answer when its budget ends; [head2] a function that runs as an interrupt handler; [head2] a function callable across the kernel boundary; [head2] a function that runs as a kernel thread; [head2] a function the compiler must show free of trap sites: it insists on the inferred absence of the `traps` effect |
| quartzite | `pure` | [head] `pure fn`: a function with the empty effect set, checked; `const fn` is pure with constant arguments; [head2] a function with no effect |
| quartzite | `anytime` | [head] `anytime fn`: an iterative function that may stop at any step with a usable result, its step bounded and counted (15.6); [head2] a solver that returns its best answer when its budget ends |
| quartzite | `interrupt` | [head] `interrupt fn`: a handler entered by a hardware vector; it handles every error in its body (no `on_error`); [head2] a function that runs as an interrupt handler |
| quartzite | `syscall` | [head] `syscall fn`: a supervisor call entry taking untrusted arguments from unprivileged code (26); [head2] a function callable across the kernel boundary |
| quartzite | `no_trap` | [head] `no_trap fn`: a function proved to contain no panic site (`on_panic` is one); [head2] a function the compiler must show free of trap sites: it insists on the inferred absence of the `traps` effect |
| quartzite | `task` | a stackless coroutine body |
| quartzite | `run` | [head] its scheduling line; [clause] after an arrow, the task the source releases (`e -> run t(..) budget c;`) |
| quartzite | `layout` | a packed bit-layout type, fields LSB first with explicit reserved `_` fields (`layout TempReg: u16 { _: u4, temp: i12 }`) |
| quartzite | `register` | a typed register declaration of a part or IP block (17), read and written through its fields |
| quartzite | `group` | a register group: a field spread over several registers, read and written as one (17) |
| quartzite | `enum` | `enum Name { a, b }`: a type with a fixed list of named cases |
| quartzite | `flags` | a flag-set type of named bits (`flags Irq: u8 { .. }`); never a `bool` in a condition (`Q25209 condition_not_bool`) |
| quartzite | `error` | an error-set declaration naming the members a fallible call can return (`error BusError { .. }`) |
| quartzite | `unit` | a unit declaration (`unit name = ..`), one of the five places a unit name is read (2.3) |
| quartzite | `test` | the shared test container (lithos 11) in a quartzite file: `test <name> runs [sim] { .. }` |
| quartzite | `bringup` | `bringup`: cuprite, quartzite: the bring-up plan, `bringup { step x; .. }`: the ordered first-power checks of a board (was `ladder`); `ladder` alone now means only the fidelity ladder |
| quartzite | `if` | conditional statement and expression; the condition is a `bool` (no truthiness); arms narrow locals |
| quartzite | `else` | the alternative arm of an `if`, and the fallback of `orelse` chains |
| quartzite | `match` | `match x { <case> => .. }`: picks code by case and must cover every case, which is how a state machine is written inside a task; on a `flags` value it takes set patterns (6) |
| quartzite | `loop` | `loop`: code that repeats; Blinky has none written, since its `run .. every` line repeats the task |
| quartzite | `for` | loop over an interval or an array, its bound derived from the typed domain |
| quartzite | `while` | loop while a `bool` holds; in a budgeted context over a monotone counter or written `while cond bound n` |
| quartzite | `break` | leaves the innermost loop; the interval after it is the engine's join over every exit |
| quartzite | `continue` | starts the next iteration of the innermost loop; outside a loop it is `Q34242 continue_outside_loop` |
| quartzite | `return` | leaves the function with a value (or `void`); also stands after `orelse` or `catch` |
| quartzite | `yield` | `yield`: starts a statement that hands control back to the scheduler, with an optional value (`yield;`, `yield y;`) |
| quartzite | `await` | [control] `await`: pause this task until a value arrives or time passes; other contexts run meanwhile; [lead] `await`: starts a statement that waits until its condition holds (`await not q.is_empty();`) |
| quartzite | `try` | propagates the error of the whole chain to its right to the caller (`try buf !> $.parse(Hdr)`); only in a function with an error set |
| quartzite | `orelse` | `orelse`: `e orelse x` runs `x` when `e` is absent (`?T`); `x` is a value, a block or a jump such as `return` |
| quartzite | `catch` | `catch`: `e catch x` runs `x` when `e` failed (`T!E`); `x` is a value, a block or a jump such as `return`; it binds no name, a `match` does |
| quartzite | `defer` | [control] `defer { .. }`: a cleanup body run on every exit from the scope; [lead] `defer`: starts a statement whose call runs when the enclosing block exits (`defer bus.release();`) |
| quartzite | `errdefer` | [control] `errdefer { .. }`: a cleanup body run on error return and on cancellation only; [lead] `errdefer`: starts a statement whose call runs only when the enclosing block exits by an error (`errdefer bus.reset();`) |
| quartzite | `exit` | `module exit(r: R) { }`: the unload declaration of a kernel module (41.11); `exit` is the fixed second word of that declaration and an ordinary name elsewhere |
| quartzite | `unsafe` | `unsafe { .. }`, `unsafe mmio(..)`, `unsafe transmute`: an operation outside the safe rules (raw pointer, `cpu.wfi()`), a counted waiver with no `because:` or `expires:` that waives no code (27.4) |
| quartzite | `lock` | `lock x { .. }`: an exclusion scope on a `shared` object, at its priority ceiling |
| quartzite | `hold` | `hold x { .. }`: holds an owned resource handle for the scope (released at its end); no release-and-wait |
| quartzite | `atomic` | `atomic { .. }`: an exclusion scope at the top ceiling (blocks handlers too), kept short and counted in `B_i` |
| quartzite | `with` | the record update `r with { field: v }` (15.4); not a word operator |
| quartzite | `within` | `within`: eps of a relation `within(eps)`; wall-clock deadline `within d`; containment `x within a..=b` |
| quartzite | `assert` | [control] `assert`: a check inside a program body; in quartzite it is never compiled out, and a bare `.nominal` in one is refused; [lead] `assert`: starts a statement that checks a condition at run time and panics when it is false (`assert x > 0;`) |
| quartzite | `assume` | `assume`: statement waiver `assume(slug, because:, expires:)` |
| quartzite | `panic` | [control] `panic(..)`: the program gives up on purpose and leaves through the panic region to the action `runtime { panic: }` names; [clause] `panic: <action>` in `runtime { }`: what the image does after a panic (`halt`, `reset_after(blackbox)`) |
| quartzite | `on_panic` | `on_panic`: runtime check (a panic site), waiver, panic |
| quartzite | `every` | `run t(..) every <period>`: the release period of a periodic task |
| quartzite | `deadline` | `deadline <dur>` on a run line: the latest finish after each release (`task.deadline: period` makes it the period) |
| quartzite | `frame` | `frame <n>` on a task: the static frame size it reserves (24.3); `Q88105 frame_exceeds_declared` when the link needs more |
| quartzite | `background` | `run t(..) background`: the task runs at the lowest dispatcher level, outside the response-time analysis |
| quartzite | `on_fault` | `on_fault <policy>` on a run line or the `watchdog` line: what a context's fault (panic, overrun) does |
| quartzite | `on_error` | `on_error <policy>` on a run line: what an error escaping the task body does (`count(errs, max: 5 consecutive, then: ..)`) |
| quartzite | `on_init_error` | `on_init_error <policy>`: what a failed init of a task's parts does (`degrade` leaves the task unstarted) |
| quartzite | `restart` | `restart(max: n within d, then: ..)`: re-runs the context's init and restarts it, escalating after `n` restarts in `d` |
| quartzite | `reset_system` | fault policy: reset the whole chip (the way to make every actuator safe on a fault the system survives) |
| quartzite | `reset_after` | `panic: reset_after(blackbox)`: record the black box, then reset the system (system-wide) |
| quartzite | `halt` | panic policy: run the panic prologue, then stop until a reset (system-wide; 23.3, 23.5) |
| quartzite | `safe_state` | escalation that stops the task for good: no longer watches it, takes the transition into the program's `safe` mode where one is declared (20.6), and writes no actuator (23.3) |
| quartzite | `degrade` | `on_init_error degrade`: leave the task unstarted and out of the live set, printed in the report |
| quartzite | `watch` | [clause] `watch <task>` in the `watchdog` line: a context whose liveness feeds the watchdog; [lead] a watched task and its deadline (`watch t within d;`) |
| quartzite | `startup` | `startup <dur>` on the `watchdog` line: the longer kick window during startup settles |
| quartzite | `window` | `window`: a bounded span inside which something must fall; the sentence names which: `window p%` on the `watchdog` line, the hardware window every kick must land in |
| quartzite | `early_warning` | `early_warning <handler>` on the `watchdog` line: the handler run on the watchdog's early-warning interrupt |
| quartzite | `heartbeat` | `heartbeat <board net> [every <dur>]` on the `watchdog` line: the heartbeat net of an RTL bridge that the supervision toggles (CU-B2 row 2, CANON K37) |
| quartzite | `adc` | sensor kind: an ADC channel reading (`sensor s: adc board.adc0.ch(4) ref R ..`) |
| quartzite | `capture` | sensor and event source: a timer input-capture channel (`event(board.tim2.capture)`) |
| quartzite | `pulse` | sensor kind: a timed echo pulse (`sensor rng: pulse board.pb4 echo(board.pb5) max 25ms`); `waits` |
| quartzite | `count` | sensor kind: a timer bound as a quadrature or pulse counter (`sensor enc: count board.tim3 per_rev 4096`); after `on_storm`, `.count`: the masked line is unmasked one `g_min` later, once no other mask holds it, and the refusal counted; every edge under that mask is dropped with it (21.3) |
| quartzite | `per_rev` | `per_rev <n>` on a `count` sensor: counts per revolution; the claim sets the reload to `per_rev - 1` |
| quartzite | `on` | [clause] `on <bus> @ <addr>` in a sensor header: the bus and address a part sensor is reached on; [lead] starts a mode's transition item (`on .ev -> next;`, 20.6) |
| quartzite | `ref` | `ref <source>` on an `adc` sensor: the reference the counts are measured against (`ref board.vrefint`) |
| quartzite | `rails` | `rails <k>` on an `adc` sensor: the number of reference rails in the bound |
| quartzite | `oversample` | `oversample <n> [via hw]` on an `adc` sensor: averages `n` conversions; no gain without dither (`Q25607 sensor_oversample_no_dither`) |
| quartzite | `noise` | `noise <n>count` on an `adc` sensor: the declared conversion noise, part of the reading's bound |
| quartzite | `bandwidth` | `bandwidth <f>` (or `dc`) on a sensor: the declared signal bandwidth the alias check reads |
| quartzite | `dc` | `bandwidth dc`: a quasi-static quantity, so the alias check is not run (a counted waiver) |
| quartzite | `map` | `map = \|counts\| ..`: the const-evaluable conversion from raw counts to the quantity |
| quartzite | `divider` | `divider = <ratio>`: the input divider ratio of an `adc` sensor, from the netlist (`board.batt_div.ratio`) |
| quartzite | `calibrate` | `calibrate`: the sensor-header clause that states how a reading is corrected (`calibrate { .. }`, s12.1); not the `calibration` storage region (s25.1), and there is no `calibrate` verb (model narrowing is `lithos identify`) |
| quartzite | `reset` | `reset via(..)` in a sensor header: how the part is reset (pin, register write) |
| quartzite | `via` | `via(<method>)`: the mechanism of a reset, an oversample (`via hw`) or an entry (`entry: via(standby_wake)`) |
| quartzite | `echo` | `echo(<pin>)` on a `pulse` sensor: the pin the returning pulse is timed on |
| quartzite | `edge` | `edge`: an input changing state (an edge) versus an input held in a state (a level) |
| quartzite | `through` | names the stream or chain a routed sensor reading is read through |
| quartzite | `sat` | `sat`: store-mode slot words |
| quartzite | `trap` | store mode `trap` in the slot after a binding's type: a store outside the type's range traps (the chip stops on the fault) where `sat` would clamp it |
| quartzite | `reinit_on_fault` | on a `shared` declaration: a reader sees the last whole value or the initializer after a writer's restart, never a torn one |
| quartzite | `age` | `age(x)`: the time since `x` was last written; `require fresh: age(x) <= 2s;` bounds data age (21.5) |
| quartzite | `lifecycle` | `lifecycle { init = ..; reset_on [..] to ..; }` on a `static`: its initial value and reset events across mode entries and faults |
| quartzite | `init` | the initial value of a `static` in its `lifecycle` (`init = .zero;`), and the `init:` startup steps of an entry |
| quartzite | `reset_on` | `reset_on [<events>] to <value>`: the events after which a `static` is reset |
| quartzite | `carry_over` | `carry_over [<events>]`: keeps a `static` across the listed mode changes; a counted waiver (27.4) |
| quartzite | `on_nonfinite` | [clause] `on_nonfinite to <value>`: what a `static` takes when a stored float becomes NaN or infinite; [lead] what a lifecycle state does on a non-finite value |
| quartzite | `track` | `reset_on [..] to track(e)`: sets the state so its output equals `e` at the reset (bumpless transfer) |
| quartzite | `mirrored` | `mirrored(complement)` after a state's type: the value is stored twice and checked on read |
| quartzite | `ecc` | `ecc`: an error-correcting code: galena's `ecc` encoding (v0.5) and quartzite's `ecc` storage placement, which reads data back through the code (`Q88004 ecc_unsupported` on a part without it; the older spelling `edac` is retired) |
| quartzite | `model` | `model <name> side controller { .. }`: the controller model form (v0.5) |
| quartzite | `impl` | [clause] `impl`: `impl_result`, the place-and-route result carry; [lead] starts an implementation block |
| quartzite | `interface` | the `interface` pin of a galena design bound to the same cuprite net as a quartzite pin (CANON K4) |
| quartzite | `invariant` | `invariant <expr>;` in a v0.5 controller `model`: a predicate every step must keep |
| quartzite | `valid` | `valid <box>;` in a model or plant: the operating envelope box the analysis intersects with (intent) |
| quartzite | `modes` | the `modes` of a program or a carried power-mode set (`entry`, `safe`, transitions; 20.6) |
| quartzite | `observe` | a bring-up step an operator observes and records (`step blink observe "LED blinks at 1 Hz" needs [..] { .. }`) |
| quartzite | `when` | `when <expr>` on a claim or release relation: the condition under which it is required |
| quartzite | `envelope` | `envelope { max_hil_debt: p, min_serials: n }` after a release ladder: the release ceilings (CANON K17, K35) |
| quartzite | `tick` | `tick: <timer> at <f> periodic \| armed`: the runtime time base and its tick policy |
| quartzite | `fine_tick` | `fine_tick: <timer> at <f>`: a second, finer runtime tick for short `within` and `after` delays |
| quartzite | `dispatch` | `dispatch: [<vectors>]`: the software-interrupt vectors the runtime uses for task levels |
| quartzite | `budget_timer` | `budget_timer: <timer>`: the execution-time monitor timer (20.4); `none assumed(..)` waives it |
| quartzite | `measure_timer` | `measure_timer`: the counter of the `timing: measured` steps on a core with no cycle counter; claimed in test builds only (20.4) |
| quartzite | `stack` | `stack: <region range>`: the system stack region the stack bound is checked against (24.3) |
| quartzite | `frames` | `frames: <region>`: where task frames and the 64-bit time count live |
| quartzite | `vectors` | `vectors: <image region>`: where a relocated vector table is placed |
| quartzite | `idle` | `idle: wfi \| loop \| sleep(<sleep-table mode>)`: what the core does when no context is ready (in `runtime { }`, 20.4) |
| quartzite | `fpu` | `fpu: save_in_isr(<bool>)`: the FPU context policy on an FPU core |
| quartzite | `cache` | `cache: [<caches>] \| none`: which caches the generated startup turns on (required on a part with a cache) |
| quartzite | `split` | [clause] `split: ..` in `runtime`: the use of a part's `region split` (24.1a); [head] second word of region split: a region whose banks the program divides among named uses; [head2] a memory region split into banks of other regions |
| quartzite | `timing` | `timing: measured \| ..`: the timing posture; under `measured` WCET is a release premise (0.5) |
| quartzite | `zero` | `init: zero(<section>)`: the startup step that zeroes a section (`.bss`); the only source of zeroed storage |
| quartzite | `copy` | `init: copy(<section> from <region>)`: the startup step that copies initialized data (`.data from flash`) |
| quartzite | `from` | the source region of an `init: copy(.data from flash)` step |
| quartzite | `measured` | `timing: measured`: the posture with no static WCET; execution times come from on-target counters |
| quartzite | `exact` | `.exact`: a conversion, rate or rounding that must hold with no loss; refused at compile time otherwise |
| quartzite | `bounded` | `timing: bounded`: execution times proved statically (static WCET), the alternative to `measured` |
| quartzite | `periodic` | `periodic`: quartzite tick policies: `periodic` enters the handler once per period; `armed` keeps a free-running count and arms one compare per pending deadline |
| quartzite | `armed` | tick policy `armed`: the timer is armed for the next deadline only, its count extended at each overflow |
| quartzite | `polled` | tick policy `polled`: a free-running counter read by each wait of a background context; no vector |
| quartzite | `busy` | tick policy `busy`: each wait of a background context runs the core's cycle-counted delay bundle; no timer, no vector |
| quartzite | `wfi` | `wfi`: wait for interrupt: the instruction that stops the core clock until an interrupt is pending; `idle: wfi` |
| quartzite | `sleep` | `idle: sleep(<sleep-table mode>)`: idle in that mode of the part's sleep table |
| quartzite | `save_in_isr` | `fpu: save_in_isr(true)`: interrupt handlers save FPU context and may use the FPU |
| quartzite | `blackbox` | `blackbox`: the panic record kept for reading after the reset, over the debug probe as `probe.blackbox`: a trap writes it into a retained section (RAM a warm reset does not clear, `#[place(retained)]` |
| quartzite | `none` | the empty choice of a runtime key (`cache: none`, `dma(none)`): the author looked and chose nothing |
| quartzite | `icache` | the instruction cache in `cache: [icache, ..]`, turned on by the generated startup |
| quartzite | `dcache` | the data cache in `cache: [.., dcache]`, turned on by the generated startup |
| quartzite | `checksum` | `checksum(body, len)` and the record `verify` field: the check stored with a raw-storage layout |
| quartzite | `expires` | `expires: on mode_exit` on a calibration `relax` (25.1): when the relaxation stops admitting |
| quartzite | `mode_exit` | `expires: on mode_exit`: a calibration relaxation ends when its mode is left (25.1) |
| quartzite | `mutate` | `suite s { mutate: [limits, comparisons, constants], kill_min: p }`: program mutation, each mutant killed by a test or claim |
| quartzite | `replay` | a recorded capture replayed in place of a bench test (28); a `retire` row counted against `retire_waivers` |
| quartzite | `against` | names the reference a run or check is compared against (an image, a model, a region) |
| quartzite | `spawn` | `spawn`: start a thread (systems profile only, v1) |
| quartzite | `cancel` | `t.cancel()`: stops a pending transfer or task and returns its linear parts |
| quartzite | `mode` | [clause] `mode <name> [entry] [safe] [power pm.<p>] { .. }`: a firmware operating mode; [head] declares a program mode: its entry, safe state, power mode and the contexts it stops; [head] in a part profile, one row of the sleep table: what a sleep mode keeps running and what wakes it (`mode stop2 { resumes(clock: msi), wake: 5us..=12us, .. }`, 21.1) |
| quartzite | `entry` | `mode <name> entry`: the mode entered at state S5; exactly one per program (`Q34425 mode_entry_count`) |
| quartzite | `safe` | `mode <name> safe`: the mode an escalation `then: safe_state` enters; at most one |
| quartzite | `power` | `power pm.<p>` on a mode: the board power mode it is checked against (needed for `budget.duty` and energy claims) |
| quartzite | `stops` | `stops`: in a program mode, the list of contexts (never a `background` task or a handler whose source has no `enables` field) not released in that mode, each keeping its handles at their last value: `stops [current];` (20.6) |
| quartzite | `ignore` | `ignore [<events>];` in a mode: events the mode declares it does not react to |
| quartzite | `to` | [value] `.to(..)`: the std conversion method (to a type, `to(z, .zoh, ts: ..)` a discretization); [clause] the value a reset restores (`reset_on [..] to init`) |
| quartzite | `round` | `.round`: round-to-nearest mode of `.div(.., .round, to: T)` |
| quartzite | `wrap` | the retired `wrap` store mode; wrapping is the type `wrapping uN` |
| quartzite | `check` | `startup.identity: check`: the program reads MCU and board revision first in state S1 (16.2) |
| quartzite | `zoh` | `.zoh`: zero-order-hold discretization (`tf.to(z, .zoh, ts: 1ms)`) |
| quartzite | `tustin` | `.tustin(prewarp: f)`: bilinear (Tustin) discretization, optional prewarp |
| quartzite | `param` | `param k: T from <task> commit at <event>;`: a parameter written by a slower context and committed at an event |
| quartzite | `source` | `source <name>: event(..) ..`: an event source, with its `max_rate` and `on_storm` clauses (20.1, 21.3) |
| quartzite | `derived` | `derived`: as a keyword, a value a producer computed, read from a carry; as a carry header value, `origin: derived`, a file a producer wrote |
| quartzite | `release` | a release block (`release { .. }`), the code run at each release of a context |
| quartzite | `type` | `type`: what kind of value a name holds (a whole number, a true-or-false, a voltage) and so which operations apply to it |
| quartzite | `thread` | [head] a `best_effort` thread context (systems profile, v1); [head2] a function that runs as a kernel thread |
| quartzite | `plant` | a plant model (`const plant = ss(..)` or `plant <name> { .. }`) a control claim is proved against |
| quartzite | `ready` | sensor header clauses: the part mode, the trigger, the part, the readiness condition, the path the reading takes (position: clause; registered nov14, decision N14-S3) |
| quartzite | `angle` | `domain angle(teeth: n)` on an event source: an angle-domain axis (crank teeth) |
| quartzite | `bound` | `while cond bound n` or `loop bound n`: the written iteration bound of a loop in a budgeted context |
| quartzite | `domain` | `domain angle(..)` or `domain speed(..)` on a `source`: the axis that paces the source; its inter-arrival band is derived from `max_rate` (20.1) |
| quartzite | `max_rate` | `max_rate <rate>` on a source or a parameter: the largest event rate or rate of change |
| quartzite | `steps` | `steps { .. }` in a profile: the register writes of a protected or timed sequence (18) |
| quartzite | `extern` | [clause] `extern "C" from "<header>" lib "<archive>" ram <n> ..`: a foreign C contract block (41.10a, v0); also `extern region`; [head] opens a foreign-C block under an authored contract, or an extern region owned outside the program; [head2] a memory region owned by code outside the image |
| quartzite | `export` | [clause] `export "C" fn ..`: a function C code may call, with its budget; [head] exports a quartzite function to linked C code under the 41.10a contract |
| quartzite | `lib` | `lib "<archive>"` on an `extern` block: the linked static library |
| quartzite | `ram` | `ram <n>` on an `extern` block: the RAM the foreign code uses |
| quartzite | `masks` | `masks <= <dur>` on a foreign function: the longest time it runs with interrupts masked (a `B_i` term) |
| quartzite | `reentrant` | `reentrant` on an `extern` block or function: it may be entered again while running |
| galena | `crossing` | [head] a declared synchronizer module (vendor or custom); [head2] a module that moves data between clock domains |
| galena | `module` | [head] a hardware unit with elaboration args `#( )`, ports `( )` and a domain `on d`; [head2] a module that moves data between clock domains |
| galena | `noreset` | `noreset`: register without reset and its power-up value |
| galena | `init` | `state x: T noreset init v;`: the power-up value of a register with no reset (`G90104 powerup_init_unsupported` on a kit without power-up init) |
| galena | `layout` | a packed bit-layout type, fields LSB first with explicit reserved `_` fields (`layout Flags: u32 { tripped: bool w1c, _: u31 }`); a regmap field's type |
| galena | `enum` | `enum`: an `enum` is a type with a fixed list of named cases; `match` picks code by case and must cover every case, which is how a state machine is written inside a task |
| galena | `const` | [head] `const`: compile-time value; [head2] an elaboration-time function |
| galena | `fn` | [head] a combinational function (`fn clarke(..) -> ..`), elaborated into logic at each call; no state; [head2] an elaboration-time function |
| galena | `rw` | regmap access word: the field is read and written by software (an input to logic) |
| galena | `ro` | regmap access word: the field is read-only to software and written by logic |
| galena | `wo` | regmap access word: the field is write-only to software (reads return nothing) |
| galena | `w1c` | [key] regmap access word: software clears a bit by writing 1 to it (interrupt and fault flags); [clause] write-one-to-clear access of a layout field (`tripped: bool w1c`) |
| galena | `commit` | `commit at <event>` on a regmap field: the written value takes effect at that event (a shadow register); a periodically consumed field without it is `T20202 commit_point_missing` (6.8) |
| galena | `at` | `at`: claim bound (`at wc`, `at rss(3sigma)`, `at q(p)`); also clock rate (`at 1kHz`), state point (`at full`) and domain (`at sys`) by position |
| galena | `group` | `group <name>` on regmap fields: the fields commit together and cross as one `handshake` payload, never as independent synchronizers (CANON K25) |
| galena | `via` | how a clock is derived from its source (`via pll`) |
| galena | `pll` | `via pll` on a fabric clock: the domain is derived through a PLL of the kit (counted in the `pll` budget); omitted, the domain is the oscillator itself |
| galena | `buffer` | `buffer global` (or another kit buffer) on a fabric clock: the clock network that distributes the domain |
| galena | `global` | the kit's global clock network, as `buffer global` on a fabric clock entry |
| galena | `release_sync` | `release_sync <domain>` on a fabric reset entry: the reset asserts asynchronously and releases synchronously to the named domain |
| galena | `stretch` | `stretch <n>cycles` on a fabric reset entry: reset is held `n` more cycles after its source releases |
| galena | `latency` | `latency <n>` on a `pipe`: the cycles from an input to its result |
| galena | `ii` | `ii <n>` on a `pipe`: the initiation interval, cycles between two accepted inputs |
| galena | `depth` | `depth <= <n>levels` on a `pipe` (the logic depth per stage), and `fifo#(depth: n)`, the entries of a buffer |
| galena | `proto` | `proto`: one interface noun with electrical, cycle and driver layers, shared by cuprite, galena and quartzite |
| galena | `faces` | the two directed faces of a proto's cycle layer (`faces { fwd: out { .. }, back: in { .. } }`) |
| galena | `rules` | the single-domain temporal properties of a proto's cycle layer (`rules { always .. implies stable(fwd); }`) |
| galena | `transactions` | the named cycle sequences of a proto's cycle layer (`transactions { transfer(x: T) when .. }`) |
| galena | `transfer` | the transaction a proto declares as its data handoff; arrows and the transfer methods work on a proto that declares it |
| galena | `on_full` | `on_full <policy>` on an arrow buffer: what a full buffer does, one of `drop(count: x)`, `block`, `overwrite_oldest` |
| galena | `drop` | `on_full drop(count: x)`: a full buffer discards the new entry and increments the counter `x` |
| galena | `block` | `on_full block`: a full buffer stalls the producer until space frees |
| galena | `model` | the cycle-level device model of a module (actions, guards, mapped state, 6.4); never synthesized |
| galena | `action` | [clause] `action`: the device model and its mapping (galena 6.4); [head] a model action `action a when g { .. }`; ends at its `}` (rule T1) |
| galena | `invariant` | [clause] `invariant <name>: <expr>;` in a model: a predicate every step of the refinement must keep; [head] a model invariant `invariant n: P;` |
| galena | `map` | `impl refines model map { <model obs> = <impl expr>, .. }`: the mapping from implementation signals to model observables |
| galena | `assert` | [clause] `assert cond;` in an impl body: an immediate check over the current cycle's committed values; simulation and formal evaluate it and synthesis strips it (6.5); [lead] starts a property assertion statement |
| galena | `cover` | [clause] `cover cond;` in an impl body: an immediate coverage point over the current cycle's committed values; it never reaches the bitstream (6.5); [lead] starts an immediate coverage statement over the current cycle (`cover hi and not lo;`) |
| galena | `assume` | `assume`: statement waiver `assume(slug, because:, expires:)` |
| galena | `always` | [clause] temporal operator in a property block: the property holds on every cycle of the domain; [lead] starts a property that holds at every cycle |
| galena | `never` | temporal operator: the property holds on no cycle (`never p` is `always not p`) |
| galena | `eventually` | temporal operator: the property holds on some later cycle |
| galena | `next` | temporal operator: the property holds on the next cycle of the domain (also `g.next()` on a gray count) |
| galena | `until` | `until`: the binary temporal operator of a property (`a until b`: `a` holds at every cycle before `b` first holds); in the `implies` group, so it neither chains nor mixes with `implies` (lithos 3.2) |
| galena | `stable` | `stable(x)`: `x` keeps its value from the previous cycle |
| galena | `io_standard` | the I/O standard of a pin-bound port in the `Interface` record (`io_standard lvcmos33`) |
| galena | `drive` | `drive <current>` on an `Interface` port field: the output drive strength (`drive 8mA`) |
| galena | `role` | `role`: `value \\| intent \\| proof` of a carry |
| galena | `bits` | `bits<w>`: an untyped `w`-bit vector (no arithmetic meaning) |
| galena | `u` | `u<w>`: an unsigned integer of `w` bits |
| galena | `i` | `i<w>`: a two's complement signed integer of `w` bits (`i<0>` is unrepresentable) |
| galena | `gray` | `gray<w>` type, or `enum E gray { .. }`: a Gray-coded value, one bit changes per step (`gcount(q: out gray<4>)`) |
| galena | `onehot` | `enum E onehot { .. }`: a one-hot state encoding of the extracted machine (v0.5) |
| galena | `ecc` | `ecc`: an error-correcting code: galena's `ecc` encoding (v0.5) and quartzite's `ecc` storage placement, which reads data back through the code (`Q88004 ecc_unsupported` on a part without it; the older spelling `edac` is retired) |
| galena | `clock` | `clock`: clock: a signal that ticks at a fixed rate and paces logic; cycle: one tick of it; clock domain: all logic paced by one clock; a signal passing between two domains goes through a crossing primitive |
| galena | `ff_sync` | std crossing primitive: a chain of flip-flop stages carrying a registered single-bit or quasi-static value into another domain |
| galena | `async_fifo` | std crossing primitive: a dual-clock FIFO carrying a stream of values between domains (`async_fifo#(T: u8, depth: 16, stages: 2, dst: b)`) |
| galena | `reset_sync` | std crossing primitive: synchronizes the release of a reset into a domain |
| galena | `side` | `side controller` or `side plant` on a module with a model: which half of a controller/plant pair it is (an inst takes its module's side) |
| galena | `controller` | `side controller`: the module is the controller half and claims `refines` against its model |
| galena | `plant` | `side plant`: the module models the plant (`plant: Plant<s>` read from regolith, pinned with `#fit=<n>`) and may claim `encloses` |
| galena | `pos` | elaboration parameter kind: a positive integer (at least 1), with a finite `where` domain |
| galena | `nat` | elaboration parameter kind: a natural number (zero allowed), with a finite `where` domain |
| galena | `domain` | elaboration parameter kind: a clock domain (generic domains, 6.7) |
| galena | `type` | `type`: what kind of value a name holds (a whole number, a true-or-false, a voltage) and so which operations apply to it |
| galena | `irq` | `irq level` or `irq pulse` on an output port: the port is an interrupt line (exported in the `irq_lines` carry) |
| galena | `level` | `irq level`: the interrupt stays asserted until cleared |
| galena | `pulse` | `irq pulse`: the interrupt is a one-cycle pulse per event |
| galena | `clear` | `clear <field>` on an irq port: the regmap field (usually `w1c`) whose write clears the interrupt |
| galena | `vendor` | `vendor.<flow>(..)` evidence (`vendor.pnr(top)`): a result from the kit's vendor tool flow, and `impl vendor "<sv module>"` on wrapped SV (galena 6.4) |
| galena | `lower` | [clause] `lower plant(<carry>#fit=<n>) as solver#(..)`: lowers a regolith discrete plant to a fabric solver; [lead] starts the lowering of a plant to a solver |
| galena | `encloses` | `encloses within(derived);`: the plant-side relation, the module's outputs enclose the plant model's (never on a controller) |
| galena | `read_latency` | `read_latency <n>cycles` on a `mem`: the cycles from address to data; the one latency written by hand |
| galena | `kind` | `kind .block` (or another kit memory kind) on a `mem`; and the kind of an elaboration parameter (`name: kind`) |
| galena | `ports` | `ports [rw, ..]` on a `mem`: its port list and their access |
| galena | `be` | `be <n>` on a `mem` port: the port has `n` byte enables and writes only the enabled byte lanes |
| galena | `path` | `path`: the address of a file, the folders from the top down to it, such as `derived/` and the files below it |
| galena | `for` | `for k in 0..n { .. }`: a bounded loop unrolled at elaboration |
| galena | `when` | `when <cond>` on a transaction or action: the guard, the cycle condition on which it completes or is enabled |
| galena | `property` | a `property` block holding `assert`, `assume` and `cover` (an `assume` outside one is `G20402 assume_in_impl`) |
| galena | `impl` | [clause] the implementation body; `impl <cell>` or `impl vendor "<sv module>"` selects a vendor impl; [lead] starts the implementation of a module with a model |
| galena | `refines` | `impl refines model ..`: the implementation is checked to refine the module's model (exact, existential on mapped observables) |
| galena | `within` | `within`: eps of a relation `within(eps)`; wall-clock deadline `within d`; containment `x within a..=b` |
| galena | `computed_from` | `computed_from`: the field of every `value` carry that lists the carries it was computed from, each as `<id>@<hash>`; an authored literal has `computed_from: []` |
| cuprite | `board` | the board container, `board <name> rev <r> { .. }`: one board revision's parts, nets, ports and rows |
| cuprite | `rev` | `rev <r>` in a board header: the revision; a new revision is a new `board .. rev ..` block |
| cuprite | `harness` | cable assembly |
| cuprite | `system` | multi-board container (`rev r`) |
| cuprite | `net` | `net`: one electrical connection, a wire on the schematic, with a declared set of member pins |
| cuprite | `rail` | `rail`: a supply-voltage net with exactly one source, such as 3V3 |
| cuprite | `ground` | `ground`: the return net every rail is measured against |
| cuprite | `open_drain` | net type: members only pull low and a pull-up sets the high level (`net sda1: open_drain { .. }`) |
| cuprite | `push_pull` | net type: one active driver sets both levels |
| cuprite | `analog` | net type: a net of passive or analog pins with no logic driver |
| cuprite | `strap` | net type: a net holding a pin at a fixed level by a pull resistor (boot pins, board identity) |
| cuprite | `as` | `<pin> as <function>` on a membership line: the pin's alternate function, a row of the part's pin-mux table (`C52201 pin_function_missing`) |
| cuprite | `active_low` | on a membership line: the signal is asserted low (`u2.pb7 as gpio.out active_low`) |
| cuprite | `no_connect` | pins left unconnected |
| cuprite | `unused` | pin disposition |
| cuprite | `connector` | a connector part (facet class `connector`): a port that brings power or signals onto the board sits on one |
| cuprite | `testpoint` | `testpoint <name>: Probe { net, class, side [, inject] }`: a probe point on a net (E15 needs one per rail and ground) |
| cuprite | `bringup` | the bring-up plan block, `bringup { step x; .. }`: the ordered first-power checks of a board |
| cuprite | `step` | one check of the bring-up plan, `step <name> observe .. needs [..]` |
| cuprite | `pcb_intent` | the `pcb_intent { .. }` block of layout intent rows (`net_class`, `length_group`, `hot_loop`, `return_path`), proved by `layout_check` (v0.5) |
| cuprite | `net_class` | layout intent row: a class of nets with trace width, via current and plane ampacity limits (v0.5) |
| cuprite | `length_group` | layout intent row: nets whose routed length stays under a bound (`length_group i2c1 { nets: [sda1, scl1], max: 100mm }`) |
| cuprite | `hot_loop` | layout intent row: a switching hot loop (converter input loop, bridge commutation loop) whose area is bounded (v0.5) |
| cuprite | `stackup` | `stackup { layers, copper, dielectric }`: the board's layer stack, transcribed by hand into the layout tool in v0 |
| cuprite | `ref` | [head] `ref <name>: <kind>;`: a reference node (signal ground, chassis); grounds join only by a declared `bond`; [clause] the reference point a thermal limit is stated at (`ref .pad`, `ref .junction`) |
| cuprite | `bond` | `bond <ref> -> <ref> at <point>;`: the one declared join between two reference nodes |
| cuprite | `terminate` | `terminate <shield> at <end> -> .. -> open(because: "..")`: states each end of a shield, bonded or open with a reason |
| cuprite | `barrier` | `barrier <name> { .. }`: an isolation edge between two references with its creepage and clearance |
| cuprite | `shield` | `shield <name> { .. }`: a cable or enclosure shield and the reference it bonds to |
| cuprite | `slot` | `slot <name> { <ports> }`: a named bundle of ports with one mate (a backplane slot); holds no parts |
| cuprite | `cable` | a cable part (facet class `cable`) whose conductors a `route` joins to port roles |
| cuprite | `route` | `route <cable>.<conductor>: <port>.<role> -> <port>.<role>;`: a harness wire joining conductors to port roles (not PCB routing) |
| cuprite | `spare` | `spare <cable>.<conductor>;`: a declared unrouted conductor of a cable |
| cuprite | `bridge` | `bridge`: boards and motors: an H-bridge, four switches around a motor (see H-bridge, motor driver) |
| cuprite | `half_bridges` | `bridge <name>: half_bridges(driver: .., high: [..], low: [..])`: a set of half-bridges driven by one gate driver |
| cuprite | `chopper` | `part <name>: chopper(r: .., fet: .., driver: ..)`: a brake chopper, one half-bridge into a braking resistor |
| cuprite | `sense_chain` | `sense_chain <name>: <Quantity> { stage .. }`: a measurement chain from the physical quantity to the ADC, exported as `SenseChain@1` |
| cuprite | `stage` | `stage`: a compiler stage: one step of the checking pipeline, whose digit a code carries ("stage 7" is this sense, never a tier, which is a release step) (`G<stage>..`, `Q<stage>..`) |
| cuprite | `in_modes` | `in_modes: [<modes>]` on a sense chain: the power modes it may be read in (default `drive` and `brake`) |
| cuprite | `cal` | `cal`: the driver calibration protocol of a sense chain (`cal { driver: auto at [boot] hold 100us; .. }`); not a quartzite `calibration` region and not an instrument's `cal` date (lithos 11.6) |
| cuprite | `hard_fault` | `Obligation@1` row: `require hard_fault: bridge_off within <t> ..`, the latest time every bridge turns off after a fault, on the routes CANON K37 reads |
| cuprite | `heartbeat` | `Obligation@1` row: `require heartbeat: beats(board.<net>, interval: .., hold_off: ..)`, the supervision beat on a heartbeat net (CANON K37) |
| cuprite | `duty_max` | `Obligation@1` row: the largest bridge duty the controller may command, bounded by the chain's `duty_max_allowed` |
| cuprite | `progress` | `progress`: claim kind: an observable responds within a duration (CANON K34) |
| cuprite | `drive_limit` | `Obligation@1` row: `drive_limit <port>: <power band>`: the largest shaft power a drive port delivers (CU-B3) |
| cuprite | `part_temp` | `Obligation@1` row kind (N14-L346, N14-C115): `require part_temp <part>: <= <limit> [ref .pad \| ref .junction] source ".."`: the temperature at which cuprite computes a part's dissipation, published with `bounds.heat` and `bounds.ambient` |
| cuprite | `dead_time` | `Obligation@1` row: the bridge dead time with its FET corner bounds, proved by the PWM owner |
| cuprite | `facet` | `facet`: the typed datasheet record of one part identity |
| cuprite | `footprint` | facet header field: the layout footprint id the KiCad export uses (`"LED_SMD:LED_0603_1608Metric"`) |
| cuprite | `placement` | facet header field: `.on_board` (default) or `.off_board` (a motor or fan on a lead: no pads, not exported) |
| cuprite | `document` | facet header field: `{ name, rev, sha256 }` of the datasheet the facet's `source datasheet(..)` locators point into |
| cuprite | `reviewed` | facet header field: `{ by, on }`, a review by someone other than the author; needed for a `sourced` row |
| cuprite | `origin` | facet header field: `.vendor`, `.handbook` or another origin; a row is `sourced` only from `.vendor` or `.handbook` |
| cuprite | `class` | facet header field: the part class (resistor, mcu, connector, ..) that sets the reference prefix and the field set |
| cuprite | `inst` | board entries of 7.3a |
| cuprite | `ambient` | retired spelling (3.A, decision N14-C117) of the board band `boundary { temp_amb: .. }`; other products read it as `bounds.ambient` of each `part_temp` row |
| cuprite | `derating` | [key] the derating policy package (required); [head, clause] `derating`: the derating policy package (required) |
| cuprite | `supply_event` | `supply_event` on a port: the set of supply transients (load dump, reverse, cranking) a case axis covers |
| cuprite | `leak_allowed` | `leak_allowed`: on a rail or net, the leakage current a part may draw through it while unpowered (back-powering through a protection diode); a row checks it |
| cuprite | `firmware_absent` | `firmware_absent`: the board state before any firmware runs (pins at reset, no PWM); the case in which `safe(off: ..)` nets must already hold their off level |
| cuprite | `net_tie` | a net-tie part joining two nets at one point (facet class `net_tie`) |
| cuprite | `option_bytes` | `boot { mode: option_bytes(..) -> .flash }`: boot selection by the MCU's option bytes |
| cuprite | `during` | `.during(<supply state>)` on a port quantity: its band during one supply state (`v.during(steady)`) |
| cuprite | `yield` | `yield`: the share of built units that meet a limit, as in semiconductor yield; not a scheduler yield; `yield(expr) >= p at rss(k sigma)`: evaluated on the first-order gaussian model, graded `estimated` (posture `statistical(k sigma)`) |
| cuprite | `Probe` | the testpoint type: `Probe { net, class: .pad \| .pogo, side, inject }` |
| cuprite | `inject` | `inject: [<faults>]` on a testpoint: the stimuli an injector at it can apply (E20) |
| cuprite | `spi_clear` | `fault_recovery <part>: spi_clear`: a latched driver fault clears by a register write |
| cuprite | `enable_pulse` | `fault_recovery <part>: enable_pulse(<low time>)`: a latched fault clears by pulsing enable low inside the facet `t_rst` band |
| cuprite | `brake` | power mode `brake`: the bridge brakes the motor (chopper or low-side braking) |
| cuprite | `coast` | power mode `coast`: gates low with the driver enabled; the motor spins freely |
| cuprite | `fault_safe` | power mode `fault_safe`: the state the board enters on a hard fault |
| cuprite | `interface` | the galena `interface` carry a board reads (port IO standards) and the `interface O = [..]` observables of a plant |
| cuprite | `input` | `input <name>: <kind> from <subject>`: a plant input bound to a controller port (a port binding, not a carry) |
| cuprite | `compose` | `compose <name> = <dynamics carry>#fit=<n>;`: pulls a pinned dynamics model into the plant (CANON K1) |
| cuprite | `electrical` | `electrical`: the one interface noun and its three layers |
| cuprite | `unmodelled` | `unmodelled`: an `unmodelled <eps> { .. }` set names the effects a model leaves out, each a term with a band and a `retire:` level (`sim`, `twin`, `bench(<scope>)`, `identify(..)`, `proof`, or `premise(<reason>)` when no level can close it) |
| cuprite | `valid` | `valid { .. }`: the box a plant claims to represent; leaving it ends a run `failed(outside_valid)` (`C53903 plant_valid_missing`) |
| cuprite | `retire` | `retire: <level>` on an `unmodelled` term: how the term's band is retired (CANON K10) |
| cuprite | `series` | `series <net> -> <part> -> .. -> <net>;`: a v0.5 line placing two-terminal parts in a chain, expanding to named nets |
| cuprite | `bus` | v0.5 net form: `bus <name>: <Proto> { controller: .., target: .. }`, one proto group deriving one net per proto signal |
| cuprite | `for` | `net <n>[i]: <type> for i in <range> { .. }`: a v0.5 indexed family of nets over a literal range |
| cuprite | `bridge_off` | row text of `hard_fault`: every bridge of the board turned off (all gates low) |
| cuprite | `beats` | row text of `heartbeat`: `beats(board.<net>, interval: <= t, hold_off: >= t)`, the beat a heartbeat net must keep |
| cuprite | `hold_off` | how long after power-up the heartbeat watcher stays silent (CANON K37) |
| cuprite | `pad` | `ref .pad`: a `temp_assumed` limit refers to the case or pad temperature (the default) |
| cuprite | `junction` | `ref .junction`: a `temp_assumed` limit refers to the die junction (needs the facet `theta_jp`) |
| cuprite | `over` | `over`: the quantifier clause of a claim (`over power_mode`): the claim must hold in every case of the axis |
| cuprite | `mating` | case axis per mate or port: `mated`, `absent` or `staged` (partly inserted) |
| cuprite | `over` | `over`: the quantifier clause of a claim (`over power_mode`): the claim must hold in every case of the axis |
| cuprite | `silicon_rev` | `silicon_rev: [<revs>]`: the MCU silicon revisions a board's case set covers (errata triggers checked for each) |
| cuprite | `proves` | `proves`: to settle a claim with evidence: a `proof` carry that makes its row `proved` or `refuted(..)` |
| cuprite | `rule` | [clause] `rule <name> { .. }` in a rule pack: an organisation or process rule in the obligation grammar (needs pass and fail fixtures); [head] a rule of a design-rule pack (`rule name per part(..) { }`) |
| cuprite | `per` | `per <scope>` in a rule: what the rule quantifies over (each part, net, ..) |
| cuprite | `why` | [clause] `why "<text>"` in a rule: the reason printed with its refusal; [lead] states the reason of a rule (`why "..";`) |
| cuprite | `v_oc` | port electrical field: the open-circuit voltage band of a source |
| cuprite | `v_in` | port electrical field: the input voltage band the board accepts at the port |
| cuprite | `i` | port electrical field: the continuous current band |
| cuprite | `i_draw` | derived, read-only port field: the current the board's parts add up to in a power mode |
| cuprite | `i_pulse` | port electrical field: the pulse current rating for a window (`0A..=40A for 10ms`) |
| cuprite | `inrush` | port electrical field: the inrush current band over its window; the port's voltage is then split into `.during(steady)` and `.during(inrush)` |
| cuprite | `surge` | port transient field: `{ level, duration, z_src }` of the surge the port must survive |
| cuprite | `esd` | port transient field: the ESD level the port must survive, or `none(because: "..")` |
| cuprite | `transient` | `transient: none(because: "..")`: the port declares no transient, with a reason (every external port declares one) |
| cuprite | `capacity` | port field: the cell capacity band (`capacity: 1900mAh..=2000mAh`) read by the battery-life proof |
| cuprite | `z_src` | port electrical field: the source impedance band |
| cuprite | `z_in` | port electrical field: the input impedance band over a frequency range (`z_in: 1.3ohm..=60ohm @ 0Hz..=1kHz`) |
| cuprite | `pins` | `pins { <role>: <position>, .. }` on a port: the map from proto roles to connector positions |
| cuprite | `side` | `side: .top \| .bottom` on a connector or part: the board face it is placed on |
| cuprite | `receptacle` | `<family>.receptacle(n)`: the receptacle half of a connector family with `n` positions |
| cuprite | `plug` | `<family>.plug(n)`: the plug half of a connector family with `n` positions |
| cuprite | `keepouts` | `mech_intent` field read from hematite: boxes no part or access may enter (CANON K44) |
| cuprite | `chassis` | reference kind `chassis`: the enclosure or frame reference; shields terminate here or at `pe` |
| cuprite | `pe` | reference kind `pe`: the protective earth conductor |
| cuprite | `thermal_pads` | `mech { }` key: per part, `{ area, side, k_z, pose, outline }` of a thermal pad hematite and fluorite read |
| cuprite | `mounting_holes` | `mech { }` key: per mounting-hole part, `{ pos, d, plated }` |
| cuprite | `connectors` | `mech { }` key: per connector, `{ pose, access_box }` |
| hematite | `boundary` | environment record |
| hematite | `load_case` | a load case inside it |
| hematite | `temp_op` | operating temperature band |
| hematite | `temp_ref` | the reference temperature drawings hold at |
| hematite | `frame` | `frame`: a coordinate frame (`frame.base`) |
| hematite | `drf` | `frame <part>.drf from datums(A, B, C);`: the datum reference frame built from up to three datums, the base of `position` zones |
| hematite | `datums` | `datums(a, b, c)` builds a datum reference frame from a primary, secondary and tertiary datum |
| hematite | `material` | `material <name>: Alloy \| Polymer \| Elastomer from <row> { .. }`: a narrowed material record (`Material@1`, CANON K39) |
| hematite | `Alloy` | material kind word: a metal record (read as linear elastic) |
| hematite | `Polymer` | material kind `Polymer`: the material record describes a plastic (the kinds are `Alloy`, `Polymer`, `Elastomer`) |
| hematite | `Elastomer` | material kind `Elastomer`: the material record describes a rubber-like seal or gasket material |
| hematite | `condition` | material record key: the temper or heat-treatment condition (`.t6`) |
| hematite | `product_form` | material record key: plate, bar or sheet; must be in the `stock` of every listed process |
| hematite | `thickness` | material record key: the thickness range the row's properties hold for |
| hematite | `orientation` | material record key: the build orientation of an additive part, in place of `thickness` |
| hematite | `valid` | material record key: `valid: { temp: a..=b }`, the temperature range the properties hold over (`R25901 temperature_not_covered`) |
| hematite | `part` | `part <name>: Solid { .. }` (or `: Instrument`): a part definition; `part <i> = <def> [in frame.<f>];` an instance |
| hematite | `Solid` | `Solid`: a solid part; a measuring part (v0.5) |
| hematite | `Instrument` | part kind word: a measuring instrument (v0.5) |
| hematite | `tolerancing` | part field: `tolerancing: <standard> [tables <package>]`, the tolerancing standard (absent is `H50201 tolerancing_missing`) |
| hematite | `tables` | [key] the class-table package a part's ISO class literals and general class resolve through; [clause] the tolerance tables package read after a tolerancing standard (`tolerancing: .asme_y14_5_2018 tables iso`) |
| hematite | `general_tolerance` | part field: the title-block tolerance for every size the part does not annotate (`+/- 0.25mm` or a class) |
| hematite | `process` | part field: `process: any_of(..)`, the manufacturing processes, each a capability row |
| hematite | `datum` | `datum <name>: Plane \| Axis \| Point [in frame.<f>] { .. }`: an authored reference feature of a part |
| hematite | `Plane` | datum kind: a plane with a material side |
| hematite | `Axis` | datum kind: an axis (bores, shafts, holes) |
| hematite | `Point` | `Point`: a point datum |
| hematite | `perpendicular` | datum relation: `perpendicular: <datum>` |
| hematite | `parallel` | datum relation: `parallel: <datum>` |
| hematite | `coaxial` | datum relation: `coaxial: <datum>` |
| hematite | `dist` | datum relation: `dist(<datum>): <toleranced quantity> [basic]`, signed along the axis of the datum |
| hematite | `angle` | datum relation: `angle(<datum>): <toleranced quantity>` |
| hematite | `pos` | datum relation: `pos: <axis> = <toleranced quantity> [basic]`, an absolute coordinate along a frame axis |
| hematite | `pos_window` | datum relation: `pos_window: <axis> = <interval>`, the coordinate window a datum may bind in |
| hematite | `normal` | datum relation: `normal: <axis>`, the frame axis a plane faces along |
| hematite | `basic` | GD&T: a theoretically exact dimension, its variation carried by a zone (`dist(a): 12mm basic`) |
| hematite | `position` | `position`: syntax: the place in an expression where a kind of value is expected (`delta position`, `type position`); not a GD&T position (hematite) or a valve position (fluorite) |
| hematite | `rfs` | GD&T modifier: regardless of feature size |
| hematite | `mmc` | GD&T modifier: at maximum material condition |
| hematite | `lmc` | GD&T modifier: at least material condition |
| hematite | `flatness` | GD&T zone: `flatness: <t>`, the form tolerance of a plane |
| hematite | `perpendicularity` | GD&T zone: `perpendicularity: <t>`, the orientation tolerance to a datum |
| hematite | `tapped` | hole fact: `tapped: <thread>`, a threaded hole (with `drill_depth` and `tap_chamfer`) |
| hematite | `drill_depth` | hole fact: the full-diameter depth of the tap drill, from the tapped face |
| hematite | `tap_chamfer` | hole fact: the length at the bottom of a tapped hole with no full thread (the tap lead; not the mouth chamfer, which is `countersink`) |
| hematite | `countersink` | hole fact: the axial depth of the countersink at the mouth of a tapped hole |
| hematite | `made_by` | datum or surface fact: `made_by: <process word>`, the process making the feature (sets its spread) |
| hematite | `finish` | surface fact: `finish: { process, t, growth, conductive }`, a coating and its dimensional growth |
| hematite | `edge` | [head] `edge <name>: Blend \| Chamfer \| Break \| Bend { between: [..], .. }`: an edge claim verified against the body; [clause] check kind `edge`: an edge claim (`Blend`, `Chamfer`, `Break`, `Bend`) checked against the bound body |
| hematite | `Blend` | edge kind: a fillet radius band between two faces (`H51901 blend_absent`) |
| hematite | `Chamfer` | edge kind: a chamfer leg length between two faces |
| hematite | `Break` | edge kind: a broken edge with a maximum size |
| hematite | `Bend` | edge kind: a sheet-metal bend between two faces (v0.5, `H52104 bend_below_min`) |
| hematite | `body` | `body`: a datum is the authored name of a plane, axis or point on a part, the identity of a feature |
| hematite | `on` | `on: <plane>` in a primitive: the datum plane the primitive's base face lies on |
| hematite | `skeleton` | the datums of one part and the relations between them; `on skeleton` places a body by those datums, not by free coordinates |
| hematite | `bounding` | `bounding`: an exact solid, written after `bounding` on a producer body (was `bracket:`), that must contain the real body; not a mounting bracket and not an interval |
| hematite | `block` | CSG primitive: `block(on: P, size: [sx, sy, sz] ..)`, a box on a datum plane |
| hematite | `plate` | CSG primitive: `plate(on: P, size: [sx, sy], t: ..)`, a block with thickness `t` (its wall) |
| hematite | `cylinder` | CSG primitive: `cylinder(axis: A, l: L [, d: D])` or between two planes |
| hematite | `tube` | CSG primitive: `tube(axis: A, between: [P1, P2], d_out, d_in)` |
| hematite | `lug` | `lug`: a flat tab with a hole near its end, loaded by a pin; in hematite also the CSG primitive `lug(face:, hole:, toward:, w:, t:, e:)` |
| hematite | `mate` | `mate <name>: <kind> { a: <datum>, b: <datum>, .. }`: a typed edge between datums of two parts |
| hematite | `Fixed` | mate kind: a rigid join; between planes an alignment that MUST carry `align:` |
| hematite | `Fastened` | mate kind: a join by fasteners through holes (float taken at worst case) |
| hematite | `Pinned` | mate kind: a pin or shaft in a hole, free to rotate |
| hematite | `Sliding` | mate kind: a sliding fit along an axis |
| hematite | `Pressed` | mate kind: an interference fit |
| hematite | `Rolling` | mate kind: a rolling-element bearing joint (v0.5) |
| hematite | `Connector` | `mate <m> = sys.mates.<m> as Connector { paths: [..] }`: binds a cuprite system mate |
| hematite | `paths` | `paths`: on a mate, which analyses (stack, load, heat) may cross it |
| hematite | `stack` | [key] `stack` in a mate's `paths`: tolerance stacks may cross the mate; [head] `stack <s> = gap(..) along <axis> in <frame> ..;`: a tolerance stack, a query over the mates between two datums; [clause] `check <c>: stack(<s>)`: the check kind evaluating a declared tolerance stack |
| hematite | `load` | `load` in a mate's `paths`: load paths may cross the mate |
| hematite | `heat` | `heat` in a mate's `paths`: heat paths may cross the mate |
| hematite | `fasteners` | mate field: the fastener rows that join a `Fastened` mate |
| hematite | `bearing` | mate field: `bearing: <row>`, the bearing row of a `Rolling` or `Pinned` mate |
| hematite | `engagement_min` | mate field: the least thread engagement; engagement `.wc.lo` must reach it |
| hematite | `contact` | [key] mate field: `contact: { area, roughness, pressure, interface }`, the thermal contact of a heat mate; [head] `contact <name> = { .. }`: a named contact record a mate reads (N14-H64) |
| hematite | `area` | contact field: the contact area band |
| hematite | `roughness` | contact field: `roughness: Ra(..)`, the surface roughness of the faces |
| hematite | `pressure` | contact field: the contact pressure band (`pressure: <band> on <datum>`) |
| hematite | `interface` | [key] contact field: `.dry(..)` or `.filler(..)`, the interface kind; [head] the plant observables list of a hematite dynamics model, `interface O = [theta, omega, torque];` (hematite 15.6) |
| hematite | `dry` | contact interface `.dry(h_contact: ..)`: bare metal-to-metal contact |
| hematite | `filler` | contact interface `.filler(k, t, r_contact \| impedance)`: a thermal interface material in the gap |
| hematite | `h_contact` | `.dry` field: the contact conductance band per area |
| hematite | `r_contact` | `.filler` field: the filler's contact resistance band |
| hematite | `fit` | [head, key] `fit <name>: Clearance \| Transition \| Interference [over <temps>] { hole, shaft }`: an ISO hole-shaft fit and its kind claim; also the `fit:` mate field naming one; [clause] check kind `fit`: the kind claim of a declared fit (clearance, transition or interference) over its temperatures |
| hematite | `Clearance` | fit kind: the shaft is never larger than the hole (`c_min >= 0mm` over the temperature set) |
| hematite | `Transition` | fit kind: the fit may clear or interfere (`c_min < 0mm` and `c_max > 0mm`) |
| hematite | `Interference` | fit kind: the shaft is always larger than the hole (`c_max <= 0mm`) |
| hematite | `hole` | `hole:` names a hole datum: the hole of a `fit`, the pin hole of `lug(..)`, the clearance hole of the `a` part on a `Fastened` mate (hematite 5.1) |
| hematite | `shaft` | the shaft datum of a fit; `hole` is the other |
| hematite | `gap` | `stack <s> = gap(<datum>, <datum>) along <axis> in <frame> ..`: the distance between two datums as a tolerance stack |
| hematite | `along` | `along <axis>` in a stack: the frame axis the gap is measured on |
| hematite | `through` | `through [<mates>]` in a stack: the mates the stack path must cross |
| hematite | `chain` | `chain`: four senses: the ledger store's hash chain, each index entry naming the previous one's hash (ledger row; lithos 10.1, The artifact store); a totally ordered lattice, in which every pair compares (lattice row, the grade chain) |
| hematite | `load_path` | `load_path`: load and heat chains; conduction through a part's bulk |
| hematite | `heat_path` | `heat_path`: the ordered list of mates and part sections heat crosses from a hot part to the cooling plate (`heat_path h = [m1, conduct(lug, len: .., area: .., source_area: ..), m2];`) |
| hematite | `conduct` | a conduction heat path through a part, `conduct(<part>, ..)` |
| hematite | `keepout` | `keepout <name>: Box { on, size, .. }`: a volume no part may enter (`keepin`: one parts must stay inside) |
| hematite | `keepin` | `keepin`: a keep-in volume on a skeleton (a part's authored set of datums, its named planes, axes and points |
| hematite | `route` | `route`: `route r: <cable> { through: [..] };`, a cable path through datums, keepins and keepouts |
| hematite | `waypoints` | `waypoints: [..]` on a `route`: the polyline points of a cable path, each bend at least the cable's `min_bend_r` |
| hematite | `static` | check kind (CANON K47): static strength of a part under a load case, by the `method` modes |
| hematite | `buckling` | check kind: buckling of a member (`.euler` or `.johnson`) |
| hematite | `fatigue` | check kind: fatigue damage under a spectrum (`constant(..)` in v0) |
| hematite | `bearing_life` | check kind: rolling-bearing L10 life at a load case and speed |
| hematite | `mass` | check kind: the part or assembly mass band |
| hematite | `cutout` | check kind: a cutout in one part admits a feature of another through the placement path |
| hematite | `access` | check kind: a tool or hand access box is free of parts |
| hematite | `disjoint` | check kind: two bodies do not intersect |
| hematite | `inspectable` | check kind: a characteristic can be measured on the built part (v0.5) |
| hematite | `floating_fastener` | check kind: a fastener passes through clearance holes in both parts (`holes`, `fastener`) |
| hematite | `fixed_fastener` | check kind: a fastener passes a clearance hole into a tapped hole (`hole`, `tapped`, `fastener`) |
| hematite | `engagement` | check kind: the thread engagement of a fastened joint, at worst case |
| hematite | `clearance` | check kind: the gap between two datums stays positive at the declared placement |
| hematite | `method` | check key: `method: <mode> + <mode> ..`, the closed-form failure modes the check evaluates |
| hematite | `net_section_tension` | static mode: tension on the net section of a lug, `F / ((w - d) * t)` |
| hematite | `bearing_stress` | static mode: bearing stress of a pin on its hole, `F / (d * t)` |
| hematite | `shear_out` | static mode: shear-out of a lug between its hole and edge |
| hematite | `transverse` | static mode: a transverse load on a lug, with its `transverse_efficiency` |
| hematite | `web_crippling` | static mode: local crippling of a web under a concentrated load |
| hematite | `axial` | static mode: axial stress `F / A` on a primitive section |
| hematite | `bending` | static mode: bending stress `M * c / I` at a primitive's root face |
| hematite | `torsion` | static mode: torsional shear `T * r / J` (round sections only in v0) |
| hematite | `thin_wall_pressure` | static mode: hoop stress of a thin-walled tube under pressure |
| hematite | `von_mises` | combined-stress criterion `sqrt(s^2 + 3 * tau^2)`, written as a mode beside its components |
| hematite | `tresca` | combined-stress criterion `sqrt(s^2 + 4 * tau^2)` |
| hematite | `max_principal` | combined-stress criterion: the largest principal stress |
| hematite | `euler` | buckling method `.euler`: `P_cr = pi^2 * E * I / (K * L)^2`, refused below the transition slenderness |
| hematite | `johnson` | buckling method `.johnson`: the inelastic (short-column) buckling form |
| hematite | `end_fixity` | buckling check key: the effective-length factor `K` band of the end conditions |
| hematite | `mean_stress` | fatigue check key: the mean-stress correction (`.goodman`, `.gerber`, `.swt`, `.walker(..)`) |
| hematite | `stress_concentration` | fatigue check key: the notch factor `k_f`; `1.0` must be written for an unnotched section |
| hematite | `surface` | fatigue check key: the surface-finish modifier band |
| hematite | `size` | fatigue check key: the size modifier band; also a primitive's or edge's size field |
| hematite | `reliability` | fatigue and bearing-life check key: the reliability modifier |
| hematite | `damage_limit` | fatigue check key: the largest accepted damage `D = n / N` of the row's one block (hematite 7.5) |
| hematite | `spectrum` | `fatigue` argument: `spectrum: constant(<cycles>, ratio: <r>)`, the load cycles of the row |
| hematite | `a_iso` | bearing-life check key: the ISO 281 life modification factor |
| hematite | `c_dyn` | bearing-life check key: the basic dynamic load rating |
| hematite | `kind` | bearing-life check key: the bearing kind (ball or roller); also a characteristic row's kind |
| hematite | `load_factors` | bearing-life check key: the radial and axial load factors |
| hematite | `transverse_efficiency` | static check key: the lug transverse-load efficiency coefficient |
| hematite | `crippling_coefficient` | static check key: the web-crippling coefficient `c_w` |
| hematite | `bearing_diameter` | `bearing_diameter`: the diameter that bears in a `bearing_stress` check when no `Pinned` mate gives it |
| hematite | `shape_tol` | producer body request field: the shape tolerance a STEP body is read at |
| hematite | `units` | `units`: the single table of unit names and prefixes (`regolith::units`, CANON K22) that every front end uses to read a literal such as `4700ohm` or `1kHz`; a number without a unit is refused |
| hematite | `placed` | producer body request field: whether the STEP body comes placed in the assembly frame |
| hematite | `pose` | `pose`: a rigid move (translation plus rotation) from one frame to another, `frame a from b by pose(t: .., r: ..)`; a toleranced pose feeds every stack that crosses it |
| hematite | `rot_x` | frame pose rotation about the x axis, `rot_x(<angle>)` |
| hematite | `rot_y` | frame pose rotation about the y axis, `rot_y(<angle>)` |
| hematite | `rot_z` | frame pose rotation about the z axis, `rot_z(<angle>)` |
| hematite | `from` | `from: [X, Y]` on a primitive (in-plane anchor datums), or `from <datum>` at the start of a heat path |
| hematite | `offset` | `offset: [ox, oy]` on a primitive: its in-plane offset from the anchor |
| hematite | `between` | `between: [<datum>, <datum>]`: the two planes a primitive spans, or the two faces of an edge claim |
| hematite | `span` | `span:` in `cylinder(..)`: the axial extent `start..=end` of the cylinder, measured from its `from:` plane; exact limits, not a tolerance band (3.3) |
| hematite | `toward` | `toward: <+-axis>` on a lug: the direction it extends |
| hematite | `face` | `face: <plane>` on a lug: the face it stands on |
| hematite | `axis` | `axis: <datum>` on a cylinder or tube: its axis datum |
| hematite | `w` | lug argument: the width |
| hematite | `t` | primitive argument: a thickness or wall (`plate`, `lug`), and the translation of a `pose` |
| hematite | `e` | lug argument: the edge distance from the hole axis to the tip |
| hematite | `l` | cylinder argument: the length along its axis |
| hematite | `d` | cylinder or datum size: the diameter |
| hematite | `d_in` | tube argument: the inner diameter |
| hematite | `d_out` | tube argument: the outer diameter |
| hematite | `len` | `conduct` argument: the conduction length (an upper bound for `bound: .lower`) |
| hematite | `source_area` | `conduct` argument: the area heat enters by, at most the contact `area` of the mate before it |
| hematite | `Ra` | `roughness: Ra(<quantity>)`: the arithmetic-mean surface roughness |
| hematite | `impedance` | `.filler` field: `impedance: <band> @ <pressure>`, the filler's thermal impedance at a pressure |
| hematite | `overlap` | `overlap`: in a contact record, the sourced lower bound of the area the two faces share; required for `bound: .lower` |
| hematite | `align` | `align`: on a flush `Fixed` mate, the tolerance of the flush alignment |
| hematite | `growth` | `growth`: dimensional growth per surface of a `finish` (counted twice on a diameter); `t` stays the coating thickness |
| hematite | `conductive` | finish field: whether the coating conducts electrically |
| hematite | `emissivity` | finish field: the surface emissivity band |
| hematite | `bend_r` | [key] route waypoint field: the bend radius band at an interior waypoint; [clause] the minimum bend radius of a cable route waypoint (`bend_r 20mm`, a clause without a colon) |
| hematite | `factor` | load-case field: the ultimate factor that scales every load (needs a source, else `H51301 factor_without_source`) |
| hematite | `f` | load-case field: the force vector (and, in a stack, the half-float at a fastener axis) |
| hematite | `m` | load-case field: the moment vector |
| hematite | `at` | `at`: claim bound (`at wc`, `at rss(3sigma)`, `at q(p)`); also clock rate (`at 1kHz`), state point (`at full`) and domain (`at sys`) by position |
| hematite | `asme_y14_5_2018` | tolerancing standard word `.asme_y14_5_2018`: zones and modifiers modelled after ASME Y14.5-2018 |
| hematite | `iso_gps` | tolerancing standard word `.iso_gps(..)`: zones modelled after ISO GPS, with `.independency` or `.envelope` |
| hematite | `independency` | `.iso_gps(.independency)`: size and form toleranced independently (ISO 8015) |
| hematite | `envelope` | `.iso_gps(.envelope)`: size limits also bound form (the envelope requirement) |
| hematite | `tol` | `.tol(<lo>, <hi>)`: an asymmetric tolerance written as its two limits |
| hematite | `norm` | distribution form `~ norm(<k>sigma)`: a centred normal clipped at the bound, `sigma = t / k` |
| hematite | `uniform` | distribution form `~ uniform`: flat over the bound, `sigma = t / sqrt(3)` |
| hematite | `sigma` | `sigma`: sigma is a standard deviation, the usual spread of a value; `3sigma` is three of them, and `norm(3sigma)` says the written tolerance spans three standard deviations |
| hematite | `basquin` | `basquin(sf: <band>, b: <band>)`: the fatigue S-N curve of a material row |
| hematite | `sf` | `basquin` argument: the fatigue strength coefficient band |
| hematite | `item` | part field: `item: "<number>" rev "<rev>"`, the part number and revision (needed at release) |
| hematite | `rev` | the revision string of an `item:` or `drawing:` field |
| hematite | `drawing` | `drawing`: the released drawing or MBD file a part names, `drawing: "<path>" rev "<rev>" cites "<hash>"` (a part head entry, or the same entry at assembly scope; both end with `,`); a release refuses a part whose drawing cites no or a stale characteristic-list hash (`H52501 characteristics_uncited`, `H52502 characteristics_stale`) |
| hematite | `cites` | `cites`: after `drawing:`, the hash of the characteristic list the released drawing was issued against |
| hematite | `pull` | `pull`: the pull (draw) axis of a cast or moulded part |
| hematite | `characteristics` | `characteristics`: `view characteristics(<part>)`, the hashed list of toleranced relations, sizes, zones, edges and finishes; the contract the shop is held to |
| hematite | `bom` | `bom`: the bill-of-materials view (tier v1) |
| hematite | `waivers` | `policy { waivers: n }`: the counted waiver ceiling of the assembly |
| hematite | `measures` | instrument field: `measures: <quantity path>`, what the instrument reads |
| hematite | `u` | instrument field: the measurement uncertainty, which widens every reading it closes |
| hematite | `origin` | row or instrument field: `.handbook`, `.vendor`, `.shop_measured(..)` or `.assumed`; sets the leaf class |
| hematite | `inertia` | dynamics parameter: the rotational inertia band, authored with `source` or a field of a named `MassProps` carry (`wheel_mass.inertia_zz`) |
| hematite | `stiffness` | dynamics parameter: the stiffness band |
| hematite | `damping` | dynamics parameter: the damping band |
| hematite | `friction` | dynamics parameter: `friction: viscous(..) + coulomb(..)`, each with a source |
| hematite | `viscous` | friction term `viscous(b: <band>)`: torque proportional to speed |
| hematite | `coulomb` | friction term `coulomb(tc: <band>)`: a constant opposing torque |
| hematite | `mech_intent` | what the enclosure needs from the board: outline, keep-outs, heights (the board side of the mechanical seam) |
| hematite | `conductances` | exported carry `Conductances@1`: the path conductances fluorite reads |
| hematite | `mass_props` | exported carry `MassProps@1`: mass, centroid, inertia and heat capacity of a body |
| hematite | `view` | `view <kind>(<subject>);`: asks for a derived geometry view (`section`, `limits`, `characteristics`, `diff`, ..) |
| hematite | `section` | view kind: a section through the assembly |
| hematite | `limits` | view kind: the tolerance limits of every characteristic (also a characteristic row's resolved limits) |
| hematite | `diff` | view kind: the difference between two revisions |
| hematite | `explode` | view kind: an exploded assembly (v0.5) |
| hematite | `flat` | view kind: the flat pattern of a sheet part (v0.5) |
| hematite | `inspect` | view kind: the inspection plan (v0.5) |
| hematite | `Cylinder` | `Cylinder`: a keepout or keepin volume kind (hematite 13.2) |
| hematite | `Extrude` | `Extrude`: a keepout or keepin volume kind, an extruded profile (hematite 13.2) |
| hematite | `step` | `feldspar.cad.step("<file>", units: .., shape_tol: ..)`: the producer call that reads a STEP file as a part body (hematite 3) |
| hematite | `path` | the ordered mates and part sections a load, heat or stack query crosses; a claim records its path and re-runs when an edit changes it |
| hematite | `k` | one-letter argument: the bulk conductivity of a `.filler` (never accepted alone) |
| hematite | `r` | one-letter argument: the rotation of a `pose` (`r: rot_y(90deg)`), or a radius |
| hematite | `a` | one-letter argument: the first datum of a mate (`a: <datum>`); placement reads `a` and `b` symmetrically |
| hematite | `b` | one-letter argument: the second datum of a mate, the `basquin` exponent, or the `viscous` coefficient |
| hematite | `tc` | `coulomb` argument: the Coulomb friction torque band |
| hematite | `max` | `max:` in a keep-out zone or an edge: the largest allowed extent (`zone { region: .., max: lid_gap.wc.lo, .. }`, `edge e: Break { max: .. }`) |
| hematite | `temp` | `temp:` in a material's `valid: { temp: .. }` box: the temperature band its property rows hold over |
| fluorite | `boundary` | `boundary`: the environment and case-axis record (hematite, fluorite) |
| fluorite | `p_ref` | `boundary` entry: the reference absolute pressure a gauge flownet's pressures are measured from |
| fluorite | `temp_amb` | `boundary` entry: the ambient temperature band, the corners every node is evaluated at |
| fluorite | `life` | `boundary` entry: the service-life band, the axis `drift(.. over boundary.life)` reads |
| fluorite | `states` | `boundary` entry: the steady operating states, a fluorite case axis (never a quartzite mode) |
| fluorite | `events` | `boundary` entry: the transient events (pump trip, valve closure) judged by surge rows |
| fluorite | `holds_for` | `holds_for`: a no-flow state's bounded dwell; the bound is heat over capacitance, valid only for the stated time; not a timed exit from the state, and not FPGA hold time |
| fluorite | `medium` | `medium`: the substance a loop carries and its pinned property formulation (`medium x: Medium from std.media.water`); media is the plural; not a storage or display medium |
| fluorite | `Medium` | the fluid type: `medium <m>: Medium from <alias> { formulation, implementation, valid [, composition] }`, a narrowed `std.media` row |
| fluorite | `formulation` | medium field: the property formulation, a `std.media` word (`.iapws95`, `.if97`, `.incomp(<name>)`) |
| fluorite | `implementation` | medium field: the pinned producer that evaluates the formulation |
| fluorite | `valid` | medium field: the `{ temp, p }` box the properties hold over; a fit leaving it is refused |
| fluorite | `composition` | medium field: the mixture composition band (glycol share) with its source |
| fluorite | `demand` | `demand <name>: Demand over <system> { .. }`: what a loop must do, a block of rows (`cool`, `hold`, `sink`, `flow`, `dp`, `power`, `surge`, `medium`) over the system's states |
| fluorite | `Demand` | the kind word after `demand x:`: the block of rows a loop must satisfy |
| fluorite | `flow` | demand row: `flow: <bound> at <element>`, the flow an element must pass |
| fluorite | `dp` | demand row: `dp: <bound> [via <path>]`, a pressure difference between two points; also an element's pressure drop field |
| fluorite | `power` | demand row: `power: <= <W> at <pump>`, the pump shaft power bound |
| fluorite | `surge` | `surge`: the pressure transient when a valve closes or a pump trips, a `surge` row of a `demand` over the event axis, proved inline only from a registry law marked `conservative` |
| fluorite | `flownet` | [head] `flownet <name> { .. }`: the element chain of one loop (pumps, pipes, valves, exchangers) on which the demand rows are judged; [key] `flownet:` in a system or a row: names the flownet the entry reads |
| fluorite | `Hydraulic` | the flownet kind: `flownet <n>: Hydraulic(medium: <m>, p_kind: .gauge \| .absolute)`, incompressible liquid flow |
| fluorite | `p_kind` | flownet field: whether pressures are `.gauge` (from `boundary.p_ref`) or `.absolute` |
| fluorite | `Tank` | element kind: a reservoir; its outlet is elevation zero (`level`, `vented` or `p_gas`) |
| fluorite | `Pipe` | element kind: a pipe run (`length`, `d_inner`, `roughness`, `rise`, `fittings`) |
| fluorite | `Valve` | element kind: a control valve (`cv` or `kv`, `characteristic`, `positions`) |
| fluorite | `CheckValve` | element kind: a one-way valve passing forward flow only (`dp` cracking band, `closure`) |
| fluorite | `Pump` | element kind: a pump (`curve`, `speed`, `shaft`, `inertia`) |
| fluorite | `Exchanger` | element kind: a single-stream heat exchanger or cold plate with a `wall` thermal port (`dp`, `ua`, `heat`) |
| fluorite | `Exchanger2` | a heat exchanger with two fluid sides, hot and cold (the one-sided kind is `Exchanger`) |
| fluorite | `Mixer` | element kind: a junction mixing two streams of one medium |
| fluorite | `Meter` | element kind: an instrument in the line (`measures`, `accuracy`, `kind`, `dp`) |
| fluorite | `Join` | junction kind: two or more branches merge into one node |
| fluorite | `Split` | junction kind: one node divides into two or more branches |
| fluorite | `passage` | `passage`: the wetted length and flow area of an element, `passage: { length: .., area: .. }`, read by the surge laws; the older word `column` is retired |
| fluorite | `sizing` | pump field: `sizing: { head, flow }`, a bounded duty point (a nominal curve alone is refused) |
| fluorite | `curve` | pump field: the head-flow curve band (`derived std.pumps.band("..", grade: ..)`) |
| fluorite | `speed` | pump field: the shaft speed, a literal or a driven port |
| fluorite | `shaft` | pump field: `shaft: <subject>.<port>`, the cuprite drive port turning the pump |
| fluorite | `rise` | pipe field: the elevation change from inlet to outlet; every loop's rises must sum to a band containing zero |
| fluorite | `fittings` | pipe field: the list of `std.fittings` rows (K band with source), `elbow90 * 4` repeats one |
| fluorite | `rating` | element field: the pressure rating every wetted element is checked against |
| fluorite | `roughness` | pipe field: the wall roughness band read by the friction correlation |
| fluorite | `d_inner` | pipe field: the inner diameter band |
| fluorite | `length` | pipe or passage field: the length band |
| fluorite | `wave_speed` | pipe or passage field: the pressure-wave speed band used by surge rows |
| fluorite | `cv` | valve field: the US flow coefficient (gal/min at 1 psi); a `kv` is converted only by `.to(Kv)` |
| fluorite | `kv` | `kv`: valve flow coefficient, cubic metres per hour at 1 bar on reference water; a kind distinct from `cv` |
| fluorite | `fl` | valve field: the liquid pressure-recovery factor (IEC 60534-2-1), read by the `choked` rule |
| fluorite | `xt` | valve field: the pressure-differential ratio factor (IEC 60534-2-1), read by the `choked` rule |
| fluorite | `characteristic` | valve field: the opening-to-coefficient law (`.linear`, `.equal_percentage`) |
| fluorite | `rangeability` | valve field: the ratio of the largest to the smallest controllable flow coefficient |
| fluorite | `positions` | valve field: `positions: { <state>: <fraction>, .. }`, the opening per state |
| fluorite | `ua` | exchanger field: `{ rated, valid: { flow } }`, the heat-transfer conductance and the flow range it holds over |
| fluorite | `area` | exchanger or edge field: the heat-transfer area band |
| fluorite | `fouling` | exchanger field: the fouling resistance, a band or `drift(..) over boundary.life` (`F51301 fouling_missing`) |
| fluorite | `heat` | exchanger field: `heat: wall -> out` or `out -> wall`, the direction heat crosses the wall port |
| fluorite | `sides` | `Exchanger2` field: `sides: { hot: <flownet>, cold: <flownet> }`, the two flownets it joins |
| fluorite | `direction` | admitted flow sign |
| fluorite | `regime` | friction branch policy |
| fluorite | `share` | `share .equal coupling .common_shaft \| controlled_by ..`: parallel pumps sharing the flow equally |
| fluorite | `coupling` | `coupling`: two senses: `coupling .common_shaft` in a `share` clause (parallel pumps on one shaft, fluorite 3.9), and the board-coupling rule of fluorite 2.4 (`F51408 coupling_undeclared`, waived by `assumed(thermally_isolated, nodes: [..], ..)`) |
| fluorite | `controlled_by` | `controlled_by <subject> in_modes [..]` on a `share`: one port drives every pump's speed input |
| fluorite | `in_modes` | `in_modes [<modes>]` after `controlled_by`: the modes in which one port drives the shared speed |
| fluorite | `npsh_a` | rule function: net positive suction head available at a pump inlet (vapour pressure at the node's upper temperature) |
| fluorite | `npsh_r` | rule function: net positive suction head the pump requires (`rule npsh: npsh_a(..) - p1.npsh_r >= 1.0m;`) |
| fluorite | `subcooling` | rule function: how far a node's temperature sits below boiling at its pressure |
| fluorite | `velocity` | rule function: the flow velocity in an element, bounded by a rule |
| fluorite | `cv_required` | rule function: `<valve>.cv_required`, the largest coefficient the valve uses at its stated openings over the flowing states (`Cv(x_state).hi`); an opening-margin check, not a sizing calculation |
| fluorite | `choked` | rule function: `<valve>.choked`, choked flow per IEC 60534-2-1 from `fl` and `xt` |
| fluorite | `thermal` | `thermal <name> [refines <demand>] { node ..; edges }`: a heat net of lumped nodes and edges |
| fluorite | `node` | `node <name> { c, q, heat_gain }` in a thermal net: a lumped temperature node with capacitance, heat source and, in a cold net, the net's gain from the air |
| fluorite | `g` | edge call `g(<band> source ".." [, valid: { d_temp }])`: a conductance edge between nodes |
| fluorite | `convect` | edge call `convect(area: .., h: .. , ..)`: a film (convection) edge to a fluid or ambient |
| fluorite | `radiate` | edge call `radiate(area, emissivity, view, to: boundary..)`: a radiation sink edge |
| fluorite | `level` | tank field: the liquid level band |
| fluorite | `vented` | tank field: `vented: true` puts the free surface at `boundary.p_ref` |
| fluorite | `p_gas` | tank field: the gas-cushion pressure band of a closed tank |
| fluorite | `closure` | check-valve field: the closing time band a trip trace reads to price the seat (fluorite 3.8) |
| fluorite | `measures` | meter field: what it reads, `.flow`, `.pressure` or `.temp` |
| fluorite | `accuracy` | meter field: the reading accuracy band |
| fluorite | `kind` | meter field: a `std.meters` word (`.magnetic`, `.orifice`, `.pressure_gauge`, `.thermocouple`) |
| fluorite | `arrangement` | `Exchanger2` field: the flow arrangement (`.counterflow`, ..) for epsilon-NTU |
| fluorite | `rated` | field of `dp` and `ua` records: the rated band at the `at` flow |
| fluorite | `pos` | state override `<valve>.pos`: a valve opening in one state |
| fluorite | `c` | node field: the heat capacitance band of the lump |
| fluorite | `q` | node field: the authored heat source band of the node |
| fluorite | `emissivity` | `radiate` argument: the surface emissivity band |
| fluorite | `h` | `convect` argument: the film coefficient band |
| fluorite | `to` | `radiate` argument: the sink the radiation goes to (`to: boundary.<sink>`) |
| fluorite | `d_temp` | validity axis of a `g` or `convect` band: the temperature difference it holds over |
| fluorite | `airflow` | validity axis of a forced-convection band: the `boundary` airflow axis |
| fluorite | `via` | `dp: <bound> via <path>`: names the path when two points are joined by two paths |
| fluorite | `pump_dynamics` | export builder: `pump_dynamics(<flownet>.<pump>)`, a pump's `Dynamics@1` carry |
| fluorite | `meters` | export builder: `<flownet>.meters()`, the `Instruments` carry of a flownet's meters |
| fluorite | `sinks` | further sink temperatures |
| fluorite | `absorbed_flux` | absorbed radiation per area |
| fluorite | `sink_capacity` | capacity rate of the sink stream |
| fluorite | `heat_gain` | heat an element, or all the nodes of a cold thermal net together, takes from warmer surroundings, in W |
| fluorite | `view` | view factor of a radiating surface |
| fluorite | `slope` | bound on a tabulated property's change per kelvin |

## Homonyms beside the 3.A table (generated)

Words registered in two or more products and not in the homonym table of [3.A](3_a_retired_spellings.md); the position separates the jobs. One row per word, each product's meaning.

| Keyword | Products and meanings |
|---|---|
| `access` | quartzite: `access(k)` on a register field, `access: k` on an address space: the access kind (read-only, read-write and the like) where it differs from the enclosing declaration (17.1); hematite: check kind: a tool or hand access box is free of parts |
| `accuracy` | hematite: Instrument field: the reading accuracy band (N14-H61); fluorite: meter field: the reading accuracy band |
| `align` | quartzite: `align(k)` on a stream arrow into a `ring`: the alignment `k` of its transfers (22); hematite: `align`: on a flush `Fixed` mate, the tolerance of the flush alignment |
| `angle` | quartzite: `domain angle(teeth: n)` on an event source: an angle-domain axis (crank teeth); hematite: datum relation: `angle(<datum>): <toleranced quantity>` |
| `area` | hematite: contact field: the contact area band; fluorite: exchanger or edge field: the heat-transfer area band |
| `as` | quartzite: `as` gives what stands before it a name or a type: `as <name>` names an arrow or stream so claims and the report can refer to it (22.2), and `REG as T` in a channel is the type the register value is read as (12.3); galena: binds a lowered plant to the solver that realizes it (`lower plant(..) as solver#(..)`); cuprite: `<pin> as <function>` on a membership line: the pin's alternate function, a row of the part's pin-mux table (`C52201 pin_function_missing`); hematite: types an alias mate read from a cuprite system (`mate m = sys.mates.m4 as Connector { .. }`) |
| `assert` | quartzite: `assert`: a check inside a program body; in quartzite it is never compiled out, and a bare `.nominal` in one is refused; galena: `assert cond;` in an impl body: an immediate check over the current cycle's committed values; simulation and formal evaluate it and synthesis strips it (6.5) |
| `axis` | cuprite: `axis <name>: [..] { <state>: [..] }`: a case axis that gangs facet states moving together (N14-C108); hematite: `axis: <datum>` on a cylinder or tube: its axis datum |
| `block` | galena: `on_full block`: a full buffer stalls the producer until space frees; hematite: CSG primitive: `block(on: P, size: [sx, sy, sz] ..)`, a box on a datum plane |
| `board` | quartzite: `for board` in `test bringup for board { .. }`: the plan is the bring-up plan of the program's board (28); cuprite: the board container, `board <name> rev <r> { .. }`: one board revision's parts, nets, ports and rows |
| `bringup` | quartzite: `bringup`: cuprite, quartzite: the bring-up plan, `bringup { step x; .. }`: the ordered first-power checks of a board (was `ladder`); `ladder` alone now means only the fidelity ladder; cuprite: the bring-up plan block, `bringup { step x; .. }`: the ordered first-power checks of a board |
| `bus` | quartzite: names the bus of a part or of a level-source member in a fault record and in a supervision line; the `.qzp` head `bus` declares one (12.3); cuprite: v0.5 net form: `bus <name>: <Proto> { controller: .., target: .. }`, one proto group deriving one net per proto signal |
| `class` | quartzite: `class <lockclass>` after a `shared` type: the lock class of the object (`shared Dev class dev_lock`, 41.4); cuprite: facet header field: the part class (resistor, mcu, connector, ..) that sets the reference prefix and the field set |
| `clock` | quartzite: `clock`: clock: a signal that ticks at a fixed rate and paces logic; cycle: one tick of it; clock domain: all logic paced by one clock; a signal passing between two domains goes through a crossing primitive; galena: `clock`: clock: a signal that ticks at a fixed rate and paces logic; cycle: one tick of it; clock domain: all logic paced by one clock; a signal passing between two domains goes through a crossing primitive |
| `commit` | quartzite: `commit { .. } at e;` coherent multi-field write (CANON K25); galena: `commit at <event>` on a regmap field: the written value takes effect at that event (a shadow register); a periodically consumed field without it is `T20202 commit_point_missing` (6.8) |
| `condition` | quartzite: `condition` on a member of a level source: a flag that holds the line asserted; the generated tail masks and samples every enabled one to confirm a release (22.3); hematite: material record key: the temper or heat-treatment condition (`.t6`) |
| `debounce` | quartzite: store mode: debounce on a stored reading (quartzite 10.2); galena: store mode: debounce a stored input (`debounce(20ms)`) |
| `domain` | quartzite: `domain angle(..)` or `domain speed(..)` on a `source`: the axis that paces the source; its inter-arrival band is derived from `max_rate` (20.1); galena: elaboration parameter kind: a clock domain (generic domains, 6.7) |
| `during` | quartzite: the time window of an injected fault (`nack during 30s..=31s`); cuprite: `.during(<supply state>)` on a port quantity: its band during one supply state (`v.during(steady)`) |
| `ecc` | quartzite: `ecc`: an error-correcting code: galena's `ecc` encoding (v0.5) and quartzite's `ecc` storage placement, which reads data back through the code (`Q88004 ecc_unsupported` on a part without it; the older spelling `edac` is retired); galena: `ecc`: an error-correcting code: galena's `ecc` encoding (v0.5) and quartzite's `ecc` storage placement, which reads data back through the code (`Q88004 ecc_unsupported` on a part without it; the older spelling `edac` is retired) |
| `edge` | quartzite: `edge`: an input changing state (an edge) versus an input held in a state (a level); cuprite: the required edge-rate band of an output net (optional; documentation, read by no rule); hematite: `edge <name>: Blend \| Chamfer \| Break \| Bend { between: [..], .. }`: an edge claim verified against the body |
| `emissivity` | hematite: finish field: the surface emissivity band; fluorite: `radiate` argument: the surface emissivity band |
| `enum` | quartzite: `enum Name { a, b }`: a type with a fixed list of named cases; galena: `enum`: an `enum` is a type with a fixed list of named cases; `match` picks code by case and must cover every case, which is how a state machine is written inside a task |
| `event` | quartzite: the one-bit edge latch: `event e;` declares it, `signal(e)` sets it, `await e` waits on it (quartzite 21.1, 22); `event(<event_path>)` in a `source` declaration names the board event or pin edge the source watches (20.1); galena: `out event<d>` port: a one-cycle strobe |
| `fn` | quartzite: a function declaration (`fn name(params) -> T!E { .. }`); its kind word (`pure`, `anytime`, `interrupt`, `syscall`) goes before it; galena: a combinational function (`fn clarke(..) -> ..`), elaborated into logic at each call; no state |
| `group` | quartzite: a register group: a field spread over several registers, read and written as one (17); galena: `group <name>` on regmap fields: the fields commit together and cross as one `handshake` payload, never as independent synchronizers (CANON K25) |
| `heartbeat` | quartzite: `heartbeat <board net> [every <dur>]` on the `watchdog` line: the heartbeat net of an RTL bridge that the supervision toggles (CU-B2 row 2, CANON K37); cuprite: `Obligation@1` row: `require heartbeat: beats(board.<net>, interval: .., hold_off: ..)`, the supervision beat on a heartbeat net (CANON K37) |
| `heat` | hematite: `heat` in a mate's `paths`: heat paths may cross the mate; fluorite: exchanger field: `heat: wall -> out` or `out -> wall`, the direction heat crosses the wall port |
| `i` | galena: `i<w>`: a two's complement signed integer of `w` bits (`i<0>` is unrepresentable); cuprite: port electrical field: the continuous current band |
| `identity` | quartzite: `identity` of a part or board: the readable fact (an id register, strap pins, an OTP word) that startup compares with the `use` line under `startup.identity: check` (16.2); cuprite: board identity: `identity: strap([<pin>, ..], levels: [..]) \| otp(<part>, <field>, <value>) \| none(because: "..");` (cuprite 7.3, Board identity and net roles) |
| `impl` | quartzite: `impl`: `impl_result`, the place-and-route result carry; galena: the implementation body; `impl <cell>` or `impl vendor "<sv module>"` selects a vendor impl |
| `in_modes` | cuprite: `in_modes: [<modes>]` on a sense chain: the power modes it may be read in (default `drive` and `brake`); fluorite: `in_modes [<modes>]` after `controlled_by`: the modes in which one port drives the shared speed |
| `init` | quartzite: the initial value of a `static` in its `lifecycle` (`init = .zero;`), and the `init:` startup steps of an entry; galena: `state x: T noreset init v;`: the power-up value of a register with no reset (`G90104 powerup_init_unsupported` on a kit without power-up init) |
| `inst` | galena: the only way to create hardware from a module; cuprite: board entries of 7.3a |
| `invariant` | quartzite: `invariant <expr>;` in a v0.5 controller `model`: a predicate every step must keep; galena: `invariant <name>: <expr>;` in a model: a predicate every step of the refinement must keep |
| `kind` | galena: `kind .block` (or another kit memory kind) on a `mem`; and the kind of an elaboration parameter (`name: kind`); hematite: bearing-life check key: the bearing kind (ball or roller); also a characteristic row's kind; fluorite: meter field: a `std.meters` word (`.magnetic`, `.orifice`, `.pressure_gauge`, `.thermocouple`) |
| `l` | hematite: cylinder argument: the length along its axis; fluorite: `l:` argument of `natural(..)`: the characteristic length of the surface (N14-F77) |
| `layout` | quartzite: a packed bit-layout type, fields LSB first with explicit reserved `_` fields (`layout TempReg: u16 { _: u4, temp: i12 }`); galena: a packed bit-layout type, fields LSB first with explicit reserved `_` fields (`layout Flags: u32 { tripped: bool w1c, _: u31 }`); a regmap field's type; cuprite: where the board's layout is: `layout: kicad_pcb(..)` or `layout: none` |
| `lower` | quartzite: `lower <arch> asm "..";` in a profile sequence: the assembly bundle a `window` or `no_other_store` sequence lowers to on that architecture (18); galena: `lower plant(<carry>#fit=<n>) as solver#(..)`: lowers a regolith discrete plant to a fabric solver |
| `map` | quartzite: `map = \|counts\| ..`: the const-evaluable conversion from raw counts to the quantity; galena: `impl refines model map { <model obs> = <impl expr>, .. }`: the mapping from implementation signals to model observables |
| `max` | quartzite: `max: n` in `restart(max: n within d, ..)` and `count(errs, max: n consecutive, ..)`: the number of restarts or errored releases at which the `then:` action runs; hematite: `max:` in a keep-out zone or an edge: the largest allowed extent (`zone { region: .., max: lid_gap.wc.lo, .. }`, `edge e: Break { max: .. }`) |
| `measures` | hematite: instrument field: `measures: <quantity path>`, what the instrument reads; fluorite: meter field: what it reads, `.flow`, `.pressure` or `.temp` |
| `net` | quartzite: `net <name>: <drive> { <pins> }` in a board description: one electrical net with its drive kind and the pins on it (`net spi_sck: push_pull edge 0ns..=5ns { u2.pa5 as spi1.sck, u5.clk }`, 5); cuprite: `net`: one electrical connection, a wire on the schematic, with a declared set of member pins |
| `of` | quartzite: the region an address-space alias maps (`alias of data[..]`); fluorite: `convect` and `radiate` argument: the surface binding, the hematite `MassProps@1.surface` entries (`<m>.<part>[.<datum>]` or a list) the `area` is bounded by (N14-F59) |
| `open_drain` | galena: `open_drain`: an open-drain output field of the `Interface` record (`false` drives the pin low, `true` releases it to the board pull-up); reserved, v1; cuprite: net type: members only pull low and a pull-up sets the high level (`net sda1: open_drain { .. }`) |
| `origin` | cuprite: facet header field: `.vendor`, `.handbook` or another origin; a row is `sourced` only from `.vendor` or `.handbook`; hematite: row or instrument field: `.handbook`, `.vendor`, `.shop_measured(..)` or `.assumed`; sets the leaf class |
| `part_temp` | cuprite: `Obligation@1` row kind (N14-L346, N14-C115): `require part_temp <part>: <= <limit> [ref .pad \| ref .junction] source ".."`: the temperature at which cuprite computes a part's dissipation, published with `bounds.heat` and `bounds.ambient`; hematite: a part-temperature `Obligation@1` row (CANON K45) |
| `path` | galena: `path`: the address of a file, the folders from the top down to it, such as `derived/` and the files below it; hematite: the ordered mates and part sections a load, heat or stack query crosses; a claim records its path and re-runs when an edit changes it |
| `per` | quartzite: `per step` in a `converges` contract: the contract's gain is counted for each solver step (`converges bits(k) per step`, 15.6); cuprite: `per <scope>` in a rule: what the rule quantifies over (each part, net, ..) |
| `pos` | galena: elaboration parameter kind: a positive integer (at least 1), with a finite `where` domain; hematite: datum relation: `pos: <axis> = <toleranced quantity> [basic]`, an absolute coordinate along a frame axis; fluorite: state override `<valve>.pos`: a valve opening in one state |
| `power` | quartzite: `power pm.<p>` on a mode: the board power mode it is checked against (needed for `budget.duty` and energy claims); fluorite: demand row: `power: <= <W> at <pump>`, the pump shaft power bound |
| `pull` | cuprite: `as <row> pull(up\|down)`: a program-enabled internal pull on an input-capable `af` row of a membership line, counted and configured as `gpio.in_pu` / `gpio.in_pd`; on an output or `analog` row `C52201 pin_function_missing` (decision N14-C81); hematite: `pull`: the pull (draw) axis of a cast or moulded part |
| `pulse` | quartzite: sensor kind: a timed echo pulse (`sensor rng: pulse board.pb4 echo(board.pb5) max 25ms`); `waits`; galena: `irq pulse`: the interrupt is a one-cycle pulse per event |
| `r` | hematite: one-letter argument: the rotation of a `pose` (`r: rot_y(90deg)`), or a radius; fluorite: edge call `r(<band> [K/W] source ..)`: a sourced resistance edge between nodes (N14-F70) |
| `rail` | quartzite: `rail <name>: <enable> settle <d>;`: a switched supply rail, a linear resource with typestate `Rail[Off \| Rising \| On]` (16.2); cuprite: `rail`: a supply-voltage net with exactly one source, such as 3V3 |
| `ref` | quartzite: `ref <source>` on an `adc` sensor: the reference the counts are measured against (`ref board.vrefint`); cuprite: `ref <name>: <kind>;`: a reference node (signal ground, chassis); grounds join only by a declared `bond` |
| `relax` | quartzite: a mode-scoped relaxation with a waiver; galena: a multicycle path claim (`relax 2cycles when g for path a -> b`) |
| `reset_on` | quartzite: `reset_on [<events>] to <value>`: the events after which a `static` is reset; galena: a field reset by an event (`reset_on <wd>.trip`) |
| `rev` | cuprite: `rev <r>` in a board header: the revision; a new revision is a new `board .. rev ..` block; hematite: the revision string of an `item:` or `drawing:` field |
| `ro` | quartzite: register field access after the field type: read-only (`CHIP_ID: u8 ro`); galena: regmap access word: the field is read-only to software and written by logic |
| `roughness` | hematite: contact field: `roughness: Ra(..)`, the surface roughness of the faces; fluorite: pipe field: the wall roughness band read by the friction correlation |
| `rw` | quartzite: register field or address-space access: read-write (`access: rw`, `bool rw`); galena: regmap access word: the field is read and written by software (an input to logic) |
| `safe` | quartzite: `mode <name> safe`: the mode an escalation `then: safe_state` enters; at most one; cuprite: trailing clause on a net whose load must hold its off level before firmware runs (`safe(off: low)`); a net cuprite makes a `safe` load by derivation (cuprite 7.3) is exported with `safe(off: <level>)`, none written; quartzite reads the level, written or derived, as the safe state of each actuator on the net (GLOSSARY `actuator`; quartzite 16.2 (d), 23.3); an actuator whose net has neither is `Q07103 fact_pin_safe_missing` under `std.policy` |
| `sat` | quartzite: `sat`: store-mode slot words; galena: store mode: the stored value saturates at its range |
| `shaft` | hematite: the shaft datum of a fit; `hole` is the other; fluorite: pump field: `shaft: <subject>.<port>`, the cuprite drive port turning the pump |
| `size` | hematite: fatigue check key: the size modifier band; also a primitive's or edge's size field; fluorite: `size`: nominal valve size, read by the valve Reynolds-number check; see fluorite 3.2 |
| `spare` | quartzite: `board.spare(n)`: a vector the part does not use, which `runtime { dispatch: [..] }` may take as a dispatcher level (20.4); cuprite: `spare <cable>.<conductor>;`: a declared unrouted conductor of a cable |
| `speed` | quartzite: `domain speed` on a `source`: an event source whose arrivals follow shaft speed; its inter-arrival band is derived from `max_rate` (20.1); fluorite: pump field: the shaft speed, a literal or a driven port |
| `stack` | quartzite: `stack: <region range>`: the system stack region the stack bound is checked against (24.3); hematite: `stack` in a mate's `paths`: tolerance stacks may cross the mate |
| `state` | quartzite: the retired quartzite storage keyword; write `static` (`Q20322 storage_keyword_state`); still read as a head so the refusal is a coded one; galena: a register in the module domain |
| `static` | quartzite: static storage; in a task or handle body `static x: T = init;` is cross-release storage kept from release to release (release 1 row B4); hematite: check kind (CANON K47): static strength of a part under a load case, by the `method` modes |
| `surge` | cuprite: port transient field: `{ level, duration, z_src }` of the surge the port must survive; fluorite: `surge`: the pressure transient when a valve closes or a pump trips, a `surge` row of a `demand` over the event axis, proved inline only from a registry law marked `conservative` |
| `temp` | hematite: `temp:` in a material's `valid: { temp: .. }` box: the temperature band its property rows hold over; fluorite: the temperature band of a medium state box (`valid: { temp: .., p: .. }`) |
| `through` | quartzite: names the stream or chain a routed sensor reading is read through; hematite: `through [<mates>]` in a stack: the mates the stack path must cross |
| `to` | quartzite: `.to(..)`: the std conversion method (to a type, `to(z, .zoh, ts: ..)` a discretization); hematite: the far end of a conduction path (`conduct(..) to <part>`); fluorite: `radiate` argument: the sink the radiation goes to (`to: boundary.<sink>`) |
| `type` | quartzite: `type`: what kind of value a name holds (a whole number, a true-or-false, a voltage) and so which operations apply to it; galena: `type`: what kind of value a name holds (a whole number, a true-or-false, a voltage) and so which operations apply to it |
| `u` | galena: `u<w>`: an unsigned integer of `w` bits; hematite: instrument field: the measurement uncertainty, which widens every reading it closes |
| `until` | quartzite: the stopping condition of an anytime solver call (`until err <= 1e-4`); galena: `until`: the binary temporal operator of a property (`a until b`: `a` holds at every cycle before `b` first holds); in the `implies` group, so it neither chains nor mixes with `implies` (lithos 3.2) |
| `unused` | quartzite: states the configuration of every pin the program does not use; cuprite: pin disposition |
| `valid` | quartzite: `valid <box>;` in a model or plant: the operating envelope box the analysis intersects with (intent); cuprite: `valid { .. }`: the box a plant claims to represent; leaving it ends a run `failed(outside_valid)` (`C53903 plant_valid_missing`); hematite: material record key: `valid: { temp: a..=b }`, the temperature range the properties hold over (`R25901 temperature_not_covered`); fluorite: medium field: the `{ temp, p }` box the properties hold over; a fit leaving it is refused |
| `via` | quartzite: `via(<method>)`: the mechanism of a reset, an oversample (`via hw`) or an entry (`entry: via(standby_wake)`); galena: how a clock is derived from its source (`via pll`); fluorite: `dp: <bound> via <path>`: names the path when two points are joined by two paths |
| `view` | hematite: `view <kind>(<subject>);`: asks for a derived geometry view (`section`, `limits`, `characteristics`, `diff`, ..); fluorite: view factor of a radiating surface |
| `w1c` | quartzite: register field access: write 1 to clear (`bool w1c`); galena: regmap access word: software clears a bit by writing 1 to it (interrupt and fault flags) |
| `window` | quartzite: `window`: a bounded span inside which something must fall; the sentence names which: `window p%` on the `watchdog` line, the hardware window every kick must land in; cuprite: the sample window of a zero-current calibration (`window >= 64 samples`) |
| `wo` | quartzite: register field access after the field type: write-only (`SYS_TRIGGER: SysTrigger wo`); galena: regmap access word: the field is write-only to software (reads return nothing) |
| `wrap` | quartzite: the retired `wrap` store mode; wrapping is the type `wrapping uN`; galena: store mode: the stored value wraps on overflow |
| `yield` | quartzite: `yield`: starts a statement that hands control back to the scheduler, with an optional value (`yield;`, `yield y;`); cuprite: `yield`: the share of built units that meet a limit, as in semiconductor yield; not a scheduler yield; `yield(expr) >= p at rss(k sigma)`: evaluated on the first-order gaussian model, graded `estimated` (posture `statistical(k sigma)`) |

<!-- END GENERATED -->

Up: [3. One syntax](README.md) | Prev: [Shared grammar](grammar.ebnf.md) | Next: [3. One syntax](README.md)
