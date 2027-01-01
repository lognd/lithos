# Glossary

Status: current

Up: [lithos specification](lithos/00_README.md)

Every domain term and keyword a reader meets across the six specifications (quartzite, galena, cuprite, hematite, fluorite and the shared lithos layer with its regolith kernel). Each row gives a one-line plain definition, the products that use that sense of the word (column Product; `all` means every product and the kernel), and a link to the section that defines it. Words with different meanings in different products appear once per sense, each tagged with its own product. (A `facet` in this glossary is always the typed datasheet record of one part, never a product.) Diagnostic codes are indexed in [CODES](CODES.md).

Sources of the rows: the early-words table of [1.5](lithos/01_overview/1_5_words_met_early.md), the keyword registry of [3 keywords](lithos/03_syntax/keywords.md), and the supplementary entries at the end of each letter that name the concepts those tables use without a row of their own.

## 0-9

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `.bss`, `.data`, crt0 | the zero-initialised and copy-initialised RAM sections and the startup code that prepares them before the program runs (state S2 CRT0) | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| `0x7000` | a hexadecimal number (base 16, prefix `0x`); `0x7000` is 28672; addresses and register values are written this way | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |

## A

| assumed import | `use <path> [as <alias>] assumed;`: the mark a file writes when it reads a package row of origin `.assumed` (N14-L366) | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| Term | Definition | Product | Defined in |
|---|---|---|---|
| `a` | one-letter argument: the first datum of a mate (`a: <datum>`); placement reads `a` and `b` symmetrically | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `a..b`, `a..=b` | an interval: `a..b` is half-open (the upper end excluded), `a..=b` closed (both ends included); the runtime's `0x7000..0x8000` is 4 KiB of offsets; `[a, b]` is never an interval (`R10317 bracket_as_interval`, CANON K15) | all | [3_4_quantities.md](lithos/03_syntax/3_4_quantities.md) |
| `above` | `above x` on a run line: this context is ordered above context `x` in the derived priority table, a constraint the deadlines do not state (21.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| absence code | the code the ledger join prints for an obligation row that has no proof from the product it names (CANON K3 absence rule), for example `C53724 settle_window_unproved` | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| `absorbed_flux` | fluorite: radiation a surface absorbs from sun or a hotter neighbour, per unit area; a heat source at the radiating node | fluorite | [FLUORITE_SPEC_part3.md](fluorite/FLUORITE_SPEC_part3.md) |
| `access` | check kind: a tool or hand access box is free of parts | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `access` | `access(k)` on a register field, `access: k` on an address space: the access kind (read-only, read-write and the like) where it differs from the enclosing declaration (17.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `accuracy` | meter field: the reading accuracy band | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `accuracy` | Instrument field: the reading accuracy band (N14-H61) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `action` | the device model and its mapping (galena 6.4) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `active_low` | on a membership line: the signal is asserted low (`u2.pb7 as gpio.out active_low`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| active low | the polarity where the low level means active (a button to ground, a reset pin); written on a net's membership line | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| actuator | quartzite: every `Output` or PWM channel handle, taken to drive a load (an LED included; a netlist does not tell a load from a signal, so a reset or enable line the program holds as an `Output` counts alike; a pin a sensor's `reset via(..)` consumes is no handle, quartzite 12.3); its safe state is the `safe(off: ..)` clause of its pin's net (for a channel claim, each timer pin's net, quartzite s05 rule 4), written or derived (cuprite 7.3; how each reaches it: quartzite 23.3); an actuator whose net has neither is `Q07103 fact_pin_safe_missing` under `std.policy`; not the actuator model a test `bind` attaches (lithos 11.4) | quartzite | [03_23_3_policy.md](quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/03_23_3_policy.md) |
| adapter | a declared, hash-pinned wrapper around a tool lithos does not ship, whose report enters the ledger at posture `attested`; not a hardware part | all | [4_7_numeric_profile.md](lithos/04_regolith/4_7_numeric_profile.md) |
| `adc` | sensor kind: an ADC channel reading (`sensor s: adc board.adc0.ch(4) ref R ..`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| ADC, counts, reference | a converter that turns a voltage into a number (counts) by comparing it with a reference voltage | all | [README.md](lithos/04_regolith/README.md) |
| `add_out` | `unmodelled` term kind: an additive disturbance at the output | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| admit (release) | let an export pass closure without a fresh `proof` carry; the only admit rule is the `assumed` row of the grade table; not a grade, not a signature | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| adopt | `lithos adopt`: turn a machine carry or a fact-kind adapter output into an authored one (`origin: adopted`), no longer regenerated, with a signed custody record of who, why and until when | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `after` | ordering: `a after b` holds when event or value `a` comes later; the converse of `before` | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `against` | names the reference a run or check is compared against (an image, a model, a region) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `age` | `age(x)`: the time since `x` was last written; `require fresh: age(x) <= 2s;` bounds data age (21.5) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| agent | quartzite: one of the interleaved actors of the semantic model (the core, DMA, peripherals, parts, buses), each specified by its profile; rule 16 of the rules table requires every agent to have a declared entry state (decision Q393) | quartzite | [00_0_goal_rules_key_ideas.md](quartzite/00_front/s00_goal_rules_key_ideas/00_0_goal_rules_key_ideas.md) |
| `airflow` | validity axis of a forced-convection band: the `boundary` airflow axis | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `a_iso` | bearing-life check key: the ISO 281 life modification factor | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `alias_margin` | the required margin between a sensor chain bandwidth and its Nyquist frequency (`alias_margin 20dB`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `<alias>.rest` | the board's remainder heat: `bounds.board_heat[<mode>]` less the heats of the alias's rows, never below zero: lower value 0, upper value `board_heat[<mode>].hi` less the rows' `heat[<mode>].hi` (CANON K61), attached in a fluorite net like a part (`ta.rest -> plate.wall;`) | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md) |
| `align` | hematite: on a flush `Fixed` mate, the tolerance of the flush alignment | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `align` | `align(k)` on a stream arrow into a `ring`: the alignment `k` of its transfers (22) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| alive, alive bound | alive: the report a watched context makes implicitly at the end of each release of an `every` task, or at a written `alive;` statement in a free-running task (a liveness report, not a saved state | quartzite | [00_intro.md](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md) |
| `alive_on_error` | `alive_on_error .yes \| .no` on the run line of a watched task whose errors are ignored or counted: whether an errored release still counts as alive for the watchdog (21.4) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `allocated` | grade: a share handed down by a hematite `+/- auto` or an `Allocation@1` (both v0.5), not yet met by a design; a system-level split (mass, cost, power per board) is an ordinary `require` with an authored limit | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| `allow` | lint waiver directive `#[allow(slug, ..)]` | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `Alloy` | material kind word: a metal record (read as linear elastic) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `along` | `along <axis>` in a stack: the frame axis the gap is measured on | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `alongside` | `alongside x` on a run line: the same level as context `x` (one dispatcher vector; first in, first out and non-preemptive among them) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| alternate function (af) | one of the peripheral signals a chip pin can be switched to (`pb9` as `i2c1.sda`); a facet's `af` table lists them | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `always` | temporal operator in a property block: the property holds on every cycle of the domain | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| ambient | the conditions around the unit under test, chiefly its temperature; `inconclusive(ambient)` is the verdict reason when a bench entry's measured ambient lies outside the band of the claim it would close (cuprite's and fluorite's `boundary.temp_amb` are other senses, rows below) | all | [11_6_bench_flow.md](lithos/11_testing/11_6_bench_flow.md) |
| ambient | tests: the conditions around the unit under test, chiefly its temperature `temp_amb` (a `latent` of the `world`, measured at `bench`) | all | [11_4_scenarios_worlds_faults.md](lithos/11_testing/11_4_scenarios_worlds_faults.md) |
| ambient | cuprite: the board record `boundary { temp_amb: .. source ".." }` (decision N14-C117, was `ambient { temp: .. }`; an authored band, not a carry, CANON K61; other products see it only as `bounds.ambient` of each `part_temp` row), the air around the board as the author states it with `source` | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| ambient | fluorite: `boundary.temp_amb`, the sink temperature band of a system (the air a dry cooler rejects to); it must cover the `bounds.ambient` band each imported cuprite `part_temp` row carries (`F51103 ambient_uncovered`) | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| `analog` | net type: a net of passive or analog pins with no logic driver | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| anchor | tests: the event a window is measured from (`within d after anchor`) | all | [11_2_test_form.md](lithos/11_testing/11_2_test_form.md) |
| anchor | secure boot: the OTP slot that holds the root key (`anchor: board.otp.root_key`) | quartzite | [s25_persistent_storage.md](quartzite/04_execution_model/s25_persistent_storage.md) |
| anchor | hematite examples: `anchor_a` is only an authored datum name (`roof.anchor_a`, the datum the example load path ends at), not a term | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#5-mate-graph-and-projections) |
| `and` | boolean conjunction on `bool` operands only (`a and b`); there is no `&&` | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `angle` | datum relation: `angle(<datum>): <toleranced quantity>` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `angle` | `domain angle(teeth: n)` on an event source: an angle-domain axis (crank teeth) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `angularity` | GD&T zone key outside the v0 set: parsed and reported `unproved: zone_unsupported(angularity)` (N14-H66) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `any_of` | a value meaning any member; read as what every member guarantees | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `anytime` | an interruptible solver that returns its best result so far | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `arbitrated_by` | who may drive a shared net | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `area` | contact area | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `area` | exchanger or edge field: the heat-transfer area band | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `arms` | `arms [<handle>, ..]` on a mode: the one-shot handles a context released in that mode may arm (N14-Q190) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `around` | `effect around(<sequence>)` on a register: the sequence wraps every access, for a hazard a trailing barrier cannot fix (17.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `arrangement` | `Exchanger2` field: the flow arrangement (`.counterflow`, ..) for epsilon-NTU | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| arrival check | quartzite storm handling: one step of an external-edge vector's generated entry that compares each arrival's stamp (in v0 the one 64-bit count of 13.1, whose tick is `periodic` and above the vector, else `Q34713 storm_stamp_unavailable`) with the earliest stamp `max_rate` allows (`next`, advanced by `g_min` per admitted arrival), refuses and masks an arrival ahead of it and applies the `on_storm` clause; every generated re-enable of the line clears its pending flag first (the unmask rule, 21.3); the analysis charges `A(t)` bodies in any window `t` (decisions N14-Q61, N14-Q65, N14-Q66, N14-Q67) | quartzite | [21.3](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/03_21_3_budgets_and_schedulability_rule_15/01_loop_bounds_in_a_budgeted_context_every_loop_is_.md) |
| `as` | `<pin> as <function>` on a membership line: the pin's alternate function, a row of the part's pin-mux table (`C52201 af_illegal`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `as` | binds a lowered plant to the solver that realizes it (`lower plant(..) as solver#(..)`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `as` | types an alias mate read from a cuprite system (`mate m = sys.mates.m4 as Connector { .. }`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `as` | `as` gives what stands before it a name or a type: `as <name>` names an arrow or stream so claims and the report can refer to it (22.2), and `REG as T` in a channel is the type the register value is read as (12.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `asm` | the target assembly text of a lowered bundle, one string (`lower avr asm "..";`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `asme_y14_5_2018` | tolerancing standard word `.asme_y14_5_2018`: zones and modifiers modelled after ASME Y14.5-2018 | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `assembly` | the hematite unit | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| assert | a check inside a program body; in quartzite it is never compiled out, and a bare `.nominal` in one is refused | quartzite, galena | [00_0_goal_rules_key_ideas.md](quartzite/00_front/s00_goal_rules_key_ideas/00_0_goal_rules_key_ideas.md) |
| `assume` | statement waiver `assume(slug, because:, expires:)` | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| assumed | posture: a value taken as given, the last entry of the posture row | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| assumed | grade: a ledger row that rests on a waiver or assumption (see `grade`) | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| assumed | a waiver spelling: `assumed(..)` written after an expression (1.2); quartzite's `noreturn assumed(because: ..)` is an A1b fact, not a waiver (quartzite 39.1) | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| assumed | the `lithos check` summary line: a row graded `assumed` counts in `graded`, not on its own; the release record's `grades:` line counts each grade (decisions Q298, Q230) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `assumed_row` | waiver slug: a read of a package row of origin `.assumed` that supplies a leaf, counted as lithos 4.6, Grade and count, states | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| `async` | an asynchronous source (`async(src)`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `async_fifo` | std crossing primitive: a dual-clock FIFO carrying a stream of values between domains (`async_fifo#(T: u8, depth: 16, stages: 2, dst: b)`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `at` | claim bound (`at wc`, `at rss(3sigma)`, `at q(p)`); also clock rate (`at 1kHz`), state point (`at full`) and domain (`at sys`) by position | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `atomic` | `atomic { .. }`: an exclusion scope at the top ceiling (blocks handlers too), kept short and counted in `B_i` | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| attested | not a certification: `attested(tool, version)` is the posture of an outside tool's report that no kernel checker recomputes; it names who reported, not a responsible party vouching for the result | all | [4_7_numeric_profile.md](lithos/04_regolith/4_7_numeric_profile.md) |
| `authored` | posture: a human wrote it with `source` | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| `auto` | computed by the compiler and printed. Four positions: a quartzite bound `+/- auto` (final, no grade effect); a cuprite `Supply` field `i: auto` (the derived rail load); a quartzite budget number `auto` (grade `sketch` until `qz pin` writes it, quartzite s27.1); a hematite tolerance `+/- auto` (v0.5, a request to `feldspar.alloc`, grade `allocated`, hematite 4.11) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| await | pause this task until a value arrives or time passes; other contexts run meanwhile | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| AWG | American Wire Gauge: the wire-size number on a conductor (smaller number, thicker wire) | cuprite | [7_2_system_scope.md](cuprite/7_2_system_scope.md) |
| `axial` | static mode: axial stress `F / A` on a primitive section | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `Axis` | datum kind: an axis (bores, shafts, holes) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `axis` | `axis: <datum>` on a cylinder or tube: its axis datum | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `axis` | `axis <name>: [..] { <state>: [..] }`: a case axis that gangs facet states moving together (N14-C108) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |

## B

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `b` | one-letter argument: the second datum of a mate, the `basquin` exponent, or the `viscous` coefficient | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `background` | `run t(..) background`: the task runs at the lowest dispatcher level, outside the response-time analysis | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| band | `Band<Q>`, a toleranced quantity with a worst-case interval `.wc` and a statistical view `.stat(k sigma)` | all | [3_4_quantities.md](lithos/03_syntax/3_4_quantities.md) |
| `bandwidth` | `bandwidth <f>` (or `dc`) on a sensor: the declared signal bandwidth the alias check reads | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `bank` | `bank via(R) entry unknown \| known(k)` on a part: register addresses are paged by the select register `R`; `bank k` after a register's type names its page (12.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `barrier` | `barrier <name> { .. }`: an isolation edge between two references with its creepage and clearance | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| baseline image | quartzite: what a program with no task and no time-based construct builds to: vector table, crt0 for the non-empty sections, pin init, trap stub, panic region, the program's handlers and idle; no timer, no unbound vector, no priority level | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| `basic` | GD&T: a theoretically exact dimension, its variation carried by a zone (`dist(a): 12mm basic`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `basis` | allowable basis: `.a_basis`, `.b_basis`, `.s_basis`, `.min_spec` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `basquin` | `basquin(sf: <band>, b: <band>)`: the fatigue S-N curve of a material row | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `battery_life` | `require battery_life: battery_life(<port>) >= <dur> proved_by ..;`: the battery-life export quartzite's energy ledger proves | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `be` | `be <n>` on a `mem` port: the port has `n` byte enables and writes only the enabled byte lanes | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `bearing` | mate field: `bearing: <row>`, the bearing row of a `Rolling` or `Pinned` mate | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `bearing_diameter` | hematite: the diameter that bears in a `bearing_stress` check when no `Pinned` mate gives it | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `bearing_life` | check kind: rolling-bearing L10 life at a load case and speed | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `bearing_stress` | static mode: bearing stress of a pin on its hole, `F / (d * t)` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `beats` | row text of `heartbeat`: `beats(board.<net>, interval: <= t, hold_off: >= t)`, the beat a heartbeat net must keep | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `because` | the reason text of a waiver; `expires:` says when it ends | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `before` | ordering: `a before b` holds when event or value `a` comes first (on a counter, correct within half its range) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `below` | `below x` on a run line: this context is ordered below context `x` in the derived priority table (21.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `bench` | `bench`: the three test levels: `sim` (a simulation on the host or a host-side simulator; in galena the implementation, while the galena model on the host is `twin(model)`, galena 6.9), `twin` (the design run on a faithful stand-in), `bench` (the real hardware measured); `proof` is a retire level, not a test level | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `Bend` | edge kind: a sheet-metal bend between two faces (v0.5, `H52104 bend_below_min`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `bending` | static mode: bending stress `M * c / I` at a primitive's root face | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `bend_r` | route waypoint field: the bend radius band at an interior waypoint; the minimum bend radius of a cable route waypoint (`bend_r 20mm`, a clause without a colon) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `between` | `between: [<datum>, <datum>]`: the two planes a primitive spans, or the two faces of an edge claim | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| bind | syntax: a `let` binding names a value (the Binding row) | all | [3_3_declaration_grammar.md](lithos/03_syntax/3_3_declaration_grammar.md) |
| bind | tests: a scenario `bind name { }` attaches transducer and actuator models to design objects | all | [11_4_scenarios_worlds_faults.md](lithos/11_testing/11_4_scenarios_worlds_faults.md) |
| bind | to attach a design to a board by reading its pin map, as galena does in tour step 3 | all | [1_3_tour.md](lithos/01_overview/1_3_tour.md) |
| `bitexact` | comparison mode: the two runs agree bit for bit (fixed-point back-to-back) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `bits` | `bits<w>`: an untyped `w`-bit vector (no arithmetic meaning) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| bitstream | the file that configures an FPGA's logic; in the ECP5 flow the packer `ecppack` writes it during `gln build` | galena | [6_9_build_report_and_ledger.md](galena/6_9_build_report_and_ledger.md) |
| blackbox | the panic record kept for reading after the reset, over the debug probe as `probe.blackbox`: a trap writes it into a retained section (RAM a warm reset does not clear, `#[place(retained)]` | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `Blend` | edge kind: a fillet radius band between two faces (`H51901 blend_absent`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `block` | `on_full block`: a full buffer stalls the producer until space frees | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `block` | CSG primitive: `block(on: P, size: [sx, sy, sz] ..)`, a box on a datum plane | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `board` | the board container, `board <name> rev <r> { .. }`: one board revision's parts, nets, ports and rows | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `board entry peripheral bus addrspace erratum fuses image net pin rail clock supply vector ..` | the quartzite profile words of the 2.4 "Profile" row: the heads and entries of a part or board profile (`peripheral`, `addrspace`, `erratum`, `fuses`, `rail`, `vector`, ..); each word's meaning is its row in keywords.md | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| board fact | a fact about the board the program runs on (pins, nets, rails, the entry state), read from the cuprite board carry, never restated in the program (quartzite 16) | quartzite | [quartzite s16](quartzite/03_functions_and_profiles/) |
| `board_flat` | hematite waiver slug: the assembly flattens the board, so the `bow_twist` term is dropped from stacks ending on a board datum | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `board_mech` | the carry `cuprite:<board>@<rev>.board_mech` (`BoardMech@1`) the board writes for hematite from its authored `mech { }` block: outline, thickness band, expansion (`alpha_z`, `alpha_xy`), bow and twist, mount and far faces, mounting holes | cuprite, hematite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `body_unread` | waiver slug of `assumed(body_unread, ..)` on a STEP body no v0 reader reads (N14-H73) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `bom` | hematite: the bill-of-materials view (tier v1) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `bond` | `bond <ref> -> <ref> at <point>;`: the one declared join between two reference nodes | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `bool`, `u8`, `u16`, `u32`, `u64` | a true-or-false value; unsigned whole numbers of 8, 16, 32 or 64 bits (aliases of `int<lo..=hi>`) | quartzite, galena | [00_intro.md](quartzite/01_core_language/s03_basic_types_void_noreturn_integers/00_intro.md) |
| `boot` | boot mode, debug port, reset pin | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| boss | hematite: a raised cylindrical feature of a part, usually carrying a hole or a thread | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md) |
| `bounce` | `bounce ..=d` on a switch part: its longest contact bounce, the floor of any `debounce(d)` on its net (`Q25608 debounce_below_bounce`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `boundary` | the environment and case-axis record (hematite, fluorite) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `bounded` | timing proved statically | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `bounds.heat` | the dissipation map inside a cuprite `part_temp` row (spelled `temp_assumed` before N14-C115): one `Band<W>` per board `power_mode`, computed by cuprite at the row's limit; it is how a board's heat reaches fluorite, and no separate heat-load carry exists | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `bounding` | an exact solid, written after `bounding` on a producer body (was `bracket:`), that must contain the real body; not a mounting bracket and not an interval | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `Box` | keepout and keepin volume kind (`Cylinder`, `Extrude` later) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `brake` | power mode `brake`: the bridge brakes the motor (chopper or low-side braking) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `brake_sink`, `brake_bypass` | the derived roles `board_netlist` exports for the gate nets of a brake chopper: the gate of the low (sinking) switch, which the commit owner's main output drives, and the gate of the high switch (decision N14-C28) | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `Break` | edge kind: a broken edge with a maximum size | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| B-rep | boundary representation: a solid stored as its bounding faces, edges and vertices, the form a CAD kernel holds; never written inline in hematite | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#1-thesis-and-non-goals) |
| bridge | galena: a register bridge, a block that turns a UART link into register reads and writes (`std.uart_regbridge`) | galena | [6_11_complete_program.md](galena/6_11_complete_program.md) |
| bridge | boards and motors: an H-bridge, four switches around a motor (see H-bridge, motor driver) | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md) |
| `bridge_off` | the state with every gate off | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| bring-up | the first powering and checking of a new board, rail by rail and then function by function | quartzite, cuprite | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| `bringup` | cuprite, quartzite: the bring-up plan, `bringup { step x; .. }`: the ordered first-power checks of a board (was `ladder`); `ladder` alone now means only the fidelity ladder | cuprite, quartzite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `bringup` | quartzite: the name of the one profile, `#![profile(bringup)]` (27.3a), which builds with open decisions defaulted and listed as report lines; unrelated to the bring-up plan above (`test bringup for board { step .. }`, 28.4); this toolchain builds no profile (see profile (quartzite)); a release build refuses it (`Q10002 bringup_at_release`) | quartzite | [27.3a](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |
| brown-out reset level (`bod`) | the `fuses { bod: <v> }` key (AVR BODLEVEL, STM32 BOR_LEV), a level of the part's fuse or option-byte table that holds the part in reset while the MCU's own supply is below the level's trip point, which lies anywhere in the datasheet band; `<v>` is the level's typical falling trip voltage, which names the row of the part's fuse table whose value, as the part profile prints it, equals `<v>`; no rule compares the level with a voltage | quartzite | [12.1](quartzite/02_numerics_and_measurement/s12_sensors_and_measurement/01_12_1_what_a_sensor_is.md) |
| `buckling` | check kind: buckling of a member (`.euler` or `.johnson`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `burst` | `burst` on a register of a part profile: its bytes are read in one transaction, always (12.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `bus` | v0.5 net form: `bus <name>: <Proto> { controller: .., target: .. }`, one proto group deriving one net per proto signal | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| budget (on a `run` line) | the most processor time one run may use, enforced by a timer; going over is the fault `.overrun` (the run-time trip of 1.2: the budget timer raising `.overrun` when a run goes over) | all | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| budget (the `budget { }` block) | the quartzite block of resource ceilings checked on the build (quartzite s01: `flash`, `ram`, `stack`, `width`, `softfloat`), the sense a first reader needs; other senses share the word: the run budget above | all | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `budget_timer` | `budget_timer: <timer>`: the execution-time monitor timer (20.4); `none assumed(..)` waives it | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `fixed<i16, frac: 11>`, `fixed<i16, dec: 2>` | a number stored as an integer of the written type and read divided by `2^11`, or by `10^2`; the label says which; the sign is the integer's ("signed fixed", "unsigned fixed"); `fixed<i16, frac: 11>` is `-16..=16-2^-11`; `q15` is `fixed<i16, frac: 15>`, `q31` is `fixed<i32, frac: 31>` (decision N14-M240) | all | [3_5_type_spine.md](lithos/03_syntax/3_5_type_spine.md) |
| `stack_guard` | `stack_guard: none assumed(..)`: declines the stack guard floor item with one counted waiver (24.3, decision N14-Q59) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `buffer global \| regional(near: ..)` | fabric clock derivation and buffer | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |

## C

| case axis | a named set of points a board, plant or program exports (`axis`, a power mode, a `.program` axis); a declaration binds one point with `case:` (N14-L349) | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| case point | one value of a case axis (`pm.run`); a claim is checked once per point it reads (N14-L349) | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| Term | Definition | Product | Defined in |
|---|---|---|---|
| `c` | node field: the heat capacitance band of the lump | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `cable` | a cable part (facet class `cable`) whose conductors a `route` joins to port roles | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `cacheable` | quartzite region capability: the core caches accesses to the region; a DMA buffer there needs `coherent: sync` | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `cal` | cuprite: the driver calibration protocol of a sense chain (`cal { driver: auto at [boot] hold 100us; .. }`); not a quartzite `calibration` region and not an instrument's `cal` date (lithos 11.6) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| calcite | a reserved product name (civil works; letter A and extension `.cal` reserved; no specification in this edition) | all | [10_6_calcite.md](lithos/10_tools/10_6_calcite.md) |
| `calibrate` | quartzite: the sensor-header clause that states how a reading is corrected (`calibrate { .. }`, s12.1); not the `calibration` storage region (s25.1), and there is no `calibrate` verb (model narrowing is `lithos identify`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `calibration` | quartzite: a stored per-unit calibration region, `calibration <name> at <range> version n { <field>: T in <range>, .. }` (s25.1), every copy of the record kept inside the `at` range (s25); not the sensor `calibrate` clause and not the cuprite `cal` protocol | quartzite | [s25_persistent_storage.md](quartzite/04_execution_model/s25_persistent_storage.md) |
| `calls` | the `export "C"` functions a foreign function may call back (41.10a) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `cal_restored`, `interim` | bench entry fields of a program that declares `calibration` regions: the regions restored after a flash, and the fields that still hold an interim value; beside them `neutral` (the fields holding their neutral value), `cal_left: { <region>: invalid \| interim \| neutral }` (per region, what a run that ended before the region's last `calibrate` step left on the unit, whether or not the run wrote the region) (Calibration-conditioned band; decisions N14-L84, N14-L92, N14-L96) | all | [11_6_bench_flow.md](lithos/11_testing/11_6_bench_flow.md) |
| `cancel` | `t.cancel()`: stops a pending transfer or task and returns its linear parts | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| CANON | the shared rule registry, rows `K1` to `K48`, `K60` to `K72` and `K80`, binding on every product and cited `CANON Kn`, never restated | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md) |
| capacitor | a part that stores charge between two plates and smooths a rail's voltage; its value is in farads (`100nF`, `4.7uF`) | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `capacity` | port field: the cell capacity band (`capacity: 1900mAh..=2000mAh`) read by the battery-life proof | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `capture` | sensor and event source: a timer input-capture channel (`event(board.tim2.capture)`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| carries | plural of carry: the typed, hashed files that move facts between products; the carry graph is the set of all carries and their readers | all | [4_8_carries.md](lithos/04_regolith/4_8_carries.md) |
| carry | one typed, hashed file that moves a fact from the writer that owns it to a reader; the writer is usually a product, but `lithos check` also writes carries: the `ledger` carry and each release record, `ledger@release=<selector>`; a carry file has the extension `.lart` | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| `carry_over` | `carry_over [<events>]`: keeps a `static` across the listed mode changes; a counted waiver (27.4) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| case | a part's package case, its outer body: the "pad (package case) temperature" of a `require part_temp` row (was `temp_assumed`, N14-C115) | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| case | fluorite: the `case: <alias>.<mode>` key of a state, naming the cuprite `power_mode` that state runs (the `cases { }` clause of a `cool` row is retired, N14-F67) | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| case | the case space of a claim, every combination of conditions it must hold over (case space row) | cuprite | [7_4_case_space.md](cuprite/7_4_case_space.md) |
| `cases` | power-mode-to-state map | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| case space | every combination of conditions a claim must hold over (power mode, rail state, corner, mating, silicon revision, life); a corner is one extreme combination of the case axes, such as tolerance and temperature extremes | cuprite | [7_4_case_space.md](cuprite/7_4_case_space.md) |
| catch | `e catch x` runs `x` when `e` failed (`T!E`); `x` is a value, a block or a jump such as `return`, and no name is bound to the error | quartzite | [00_23_errors_optionals_cleanup_panics.md](quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/00_23_errors_optionals_cleanup_panics.md) |
| cause | the class of the leaf that set a row's grade, printed after the grade (`proved [assumed: premise]`); `lithos why <row>` lists the leaves | all | lithos 2.4.3, 4.6 |
| `c_dyn` | bearing-life check key: the basic dynamic load rating | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| ceiling | quartzite: a lock's priority ceiling, the highest priority of any context that names the lock, computed once by the Stack Resource Policy (the "computed ceilings" of quartzite s00) | quartzite | [00_19_resources_handles_typestate_and_dma.md](quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md) |
| ceiling | policy: the waiver ceiling, a count of waivers a release policy allows (`waivers:`, `dep_waivers:`, `retire_waivers:`, lithos 4.6), zero by default | quartzite | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| ceiling | quartzite: a resource ceiling, one limit of the `budget { }` block (flash, RAM, stack, mission time and the like), checked on the build; not a waiver count | quartzite | [00_27_budgets_variants_waivers_policy_the_build_rep.md](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |
| CFD | computational fluid dynamics: a numerical flow solver; not a claim source in fluorite v0 | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| chain | four senses: the ledger store's hash chain, each index entry naming the previous one's hash (ledger row; lithos 10.1, The artifact store); a totally ordered lattice, in which every pair compares (lattice row, the grade chain) | all | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| chain step | quartzite: the `\|>` and `!>` operators (`e \|> f` passes the value to `f`, `e !> h` the error to the handler `h`); not a hash chain, the grade chain or a fluorite chain (decision Q373 keeps the name) | quartzite | [00_23_errors_optionals_cleanup_panics.md](quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/00_23_errors_optionals_cleanup_panics.md) |
| `Chamfer` | edge kind: a chamfer leg length between two faces | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `channel` | `channel <name>: REG as T ..` in a part profile: one register mapped to one typed value the program reads (12.3); a measured channel of a part profile: `channel gyro: REG as T noise .. rate ..;` (profile files only) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `characteristic` | valve field: the opening-to-coefficient law (`.linear`, `.equal_percentage`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `chassis` | reference kind `chassis`: the enclosure or frame reference; shields terminate here or at `pe` | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `.check` | `startup.identity: check`: the program reads MCU and board revision first in state S1 (16.2) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `characteristics` | hematite: `view characteristics(<part>)`, the hashed list of toleranced relations, sizes, zones, edges and finishes; the contract the shop is held to | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `check` | a named obligation group of a registered kind | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| checker (kernel checker, inline checker) | kernel code that recomputes a value or rechecks a certificate a producer returned; a value a checker establishes can grade `proved` | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| `checksum` | `checksum(body, len)` and the record `verify` field: the check stored with a raw-storage layout | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `CheckValve` | element kind: a one-way valve passing forward flow only (`dp` cracking band, `closure`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `choked` | rule function: `<valve>.choked`, choked flow per IEC 60534-2-1 from `fl` and `xt` | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `chopper` | `part <name>: chopper(r: .., fet: .., driver: ..)`: a brake chopper, one half-bridge into a braking resistor | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `circular_runout` | GD&T zone key outside the v0 set: parsed and reported `unproved: zone_unsupported(circular_runout)` (N14-H66) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `circularity` | GD&T zone key outside the v0 set: parsed and reported `unproved: zone_unsupported(circularity)` (N14-H66) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `cites` | hematite: after `drawing:`, the hash of the characteristic list the released drawing was issued against | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| claim | on a board peripheral (`board.usart1.claim(..)`), move the peripheral and its pins into one handle, once per program; a claim, as a noun, is that form for one peripheral kind (the PWM and ADC claims are v0; SPI parts are quartzite v0.5) | quartzite | [00_19_resources_handles_typestate_and_dma.md](quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md) |
| claim | everywhere else: a sentence that is proved, tested or assumed (`require x <= y;`); where both meet, the text says "the claim of the port" for the first | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| `clear` | `clear <field>` on an irq port: the regmap field (usually `w1c`) whose write clears the interrupt | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `Clearance` | fit kind: the shaft is never larger than the hole (`c_min >= 0mm` over the temperature set) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `clearance` | check kind: the gap between two datums stays positive at the declared placement | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `cleared_by_supply` | `cleared_by_supply` on a status member: only supplying data clears it (transmit-empty, transfer-complete), so a path that leaves it set must clear its enable bit (20.2) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `clear_on` | `clear_on(start \| stop)` after `sticky`: the transaction point at which the generated prologue clears the field | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| CLI | the command-line interface: the `lithos` program and its verbs (`lithos check`, `lithos test`), plus the per-language binaries `qz`, `gln`, `cup`, `hem` and `flu` | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| clock, cycle, clock domain | clock: a signal that ticks at a fixed rate and paces logic; cycle: one tick of it; clock domain: all logic paced by one clock; a signal passing between two domains goes through a crossing primitive | all | [6_2_type_spine.md](galena/6_2_type_spine.md) |
| `closed` | `closed proof(<proof name>)`: a term retired by a non-stale `Proof@1` with outcome `proved` whose `proves` is its `term_hash` | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `closure` | check-valve field: the closing time band a trip trace reads to price the seat (fluorite 3.8) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| CMSIS, SVD | CMSIS: Arm's standard C interface for Cortex-M chips; SVD: a vendor's register-description file; neither is imported in v0 (decision Q76); part register maps are hand-authored, and SVD is an export of galena register maps | quartzite, galena | [00_17_registers_and_register_groups.md](quartzite/03_functions_and_profiles/s17_registers_and_register_groups/00_17_registers_and_register_groups.md) |
| `coalesce` | an event declared to merge repeated signals into one pending edge (`event e coalesce;`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `coast` | power mode `coast`: gates low with the driver enabled; the motor spins freely | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `coaxial` | datum relation: `coaxial: <datum>` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `cold` | the cold side of a two-sided exchanger (`x.cold`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| column | hematite: "one column" in a heat-path report, a heat path of constant area end to end, the property that sets `bound: .lower`; not a table column (decision Q510 keeps the phrase) | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#57-heat-paths-h-d39-h-d40-h-d41-h-d65) |
| `commit at` | the only coherence word on a regmap field (CANON K25) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `commit at` | quartzite: `l.duty(d) commit at l.update;` names the event at which a write from a slower context into a timer or PWM block takes effect (the timer's next update); without it the write is `T20202 commit_point_missing` (galena's `commit at` on a regmap field is the row above) | quartzite | [20.1](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| commit, PATH | version-control and shell words: to commit is to record files in git; PATH is the list of directories the shell searches for a program (a lithos or C compiler other than the pinned one found there is `M00113 toolchain_mismatch`) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `compare` | a ladder print line, one per `compares[]` entry (`compare b2b bitexact <observable> ref <rung>`, lithos 11.10); no source clause spells it | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `compat` | the compatibility rule of a stored layout or calibration region (`compat backward`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| compile, compiler | translate source text into a program the chip can run; `qz` is quartzite's compiler, and the cross compiler produces code for the MCU | quartzite | [00_29_compiler_pipeline_stages_what_each_ir_feels_l.md](quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/00_29_compiler_pipeline_stages_what_each_ir_feels_l.md) |
| compile versus run | compiling turns source text into a program once, on your computer; running executes that program, on the chip for firmware | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md#programming-words) |
| `compose` | `compose <name> = <dynamics carry>#fit=<n>;`: pulls a pinned dynamics model into the plant (CANON K1) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `composition` | medium field: the mixture composition band (glycol share) with its source | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `computed_from` | the field of every `value` carry that lists the carries it was computed from, each as `<id>@<hash>`; an authored literal has `computed_from: []` | all | [CANON.md](lithos/registry/CANON.md) |
| `condition` | material record key: the temper or heat-treatment condition (`.t6`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `condition` | `condition` on a member of a level source: a flag that holds the line asserted; the generated tail masks and samples every enabled one to confirm a release (22.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| conductance | a thermal conductance in `[W/K]`, the reciprocal of the `[K/W]` resistance a datasheet prints (`R_th = 2.5 K/W` is `0.4[W/K]`); every theta field and every edge of a fluorite `thermal` net is written this way | cuprite, fluorite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `conductances` | exported carry: thermal conductances between named faces | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `conductive` | finish field: whether the coating conducts electrically | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `conform` | the bring-up step that reads every register field's reset value back from silicon (`diff_registers(board.regmaps)`); a passing run is evidence for posture assumption A1a, and a register map it read becomes `conformed` | quartzite | [00_intro.md](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/00_intro.md) |
| conformance case | a minimal workspace plus the one diagnostic (or verdict) an implementation must emit, with the same workspace fixed to emit none; every registered code has one | all | [README.md](lithos/11_testing/README.md) |
| `conforms` | the real article lies inside the model's band | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `Connector` | a mate bound to a cuprite system mate | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `connector` | a connector part (facet class `connector`): a port that brings power or signals onto the board sits on one | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `connectors` | `mech { }` key: per connector, `{ pose, access_box }` | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `consecutive` | after `max: n` in `count(..)`: the errored releases are counted in a row, so a release that succeeds starts the count again | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `const` | compile-time value | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `contact` | mate field: `contact: { area, roughness, pressure, interface }`, the thermal contact of a heat mate | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| context | anything that runs code: the reset entry, a task, an interrupt handler | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `contract` | grade: a claim over declared ports of a `todo`-bodied galena module or a cuprite stub board (quartzite has no `todo` body) | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| `controlled_by` | `controlled_by <subject> in_modes [..]` on a `share`: one port drives every pump's speed input | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `controller` | `side controller`: the unit is the controller half of a controller/plant pair | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `convect` | edge call `convect(area: .., h: .. , ..)`: a film (convection) edge to a fluid or ambient | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `converges` | `converges <contract>` on an `anytime fn`: the written convergence contract of the solver (`bits(k) per step`, `linear(rho)`, `quadratic from err <= e0`; 15.6); absent, none is claimed | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `cool`, `hold`, `sink` | fluorite rows of a `demand`: `cool: <rows> cases { .. } at <node>` keeps the parts of the imported cuprite `part_temp` rows at or under their limits (the older word `remove` is retired); `hold: <rows> at [<nodes>]` keeps the named nodes inside the `part_temp` bands hematite designed to; `sink:` names the temperature that takes the heat, not a heatsink part | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| `coolprop` | the pinned CoolProp property producer (medium implementation) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `copy` | `init: copy(<section> from <region>)`: the startup step that copies initialized data (`.data from flash`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `core` | `core <name>` on a run line: the core the context runs on, for a part whose facet states more than one core (v1; 31.1.31) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `cores` | region capability: the cores that reach the region (24.1a) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| coroutine, stackless | a body that can pause at `await` and resume; its live locals are kept in a static frame, not on a stack (quartzite 20.1) | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| corrects | `corrects #fit=<n> because ".."` on a plant or model term: the author's correction of a band the bench refuted; publishes the next generation without the E1 enclosure test | all | lithos 4.4 |
| `correlated` | sources whose statistical spread (`.stat`) is one fully correlated term; `.wc` is unchanged (lithos 4.4) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| Cortex-M | the ARM processor core family; the STM32G474's core is a Cortex-M4F | quartzite | [00_intro.md](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/00_intro.md) |
| `cosim` | a co-simulation block wiring two or more models for one test (`cosim <name> for <test> { a.out -> b.in; }`) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `coulomb` | dry friction | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `count` | sensor kind: a timer bound as a quadrature or pulse counter (`sensor enc: count board.tim3 per_rev 4096`); after `on_storm`, `.count`: the masked line is unmasked one `g_min` later, once no other mask holds it, and the refusal counted; every edge under that mask is dropped with it (21.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `countersink` | hole fact: the axial depth of the countersink at the mouth of a tapped hole | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `coupling` | two senses: `coupling .common_shaft` in a `share` clause (parallel pumps on one shaft, fluorite 3.9), and the board-coupling rule of fluorite 2.4 (`F51408 coupling_undeclared`, waived by `assumed(thermally_isolated, nodes: [..], ..)`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `cover` | immediate properties; `assume` only in property blocks (`G20402 assume_in_impl`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| coverage | tests: an obligation list, each entry `covered(test, level)`, `waived(because)` or `open`, not a percentage (`sim_obligations`, the `coverage` carry, `lithos coverage`); line and branch percentages print and gate nothing | all | [11_1_principles.md](lithos/11_testing/11_1_principles.md) |
| coverage | quartzite: the first supervision rule, every context is watched, a group member or otherwise supervised; not test coverage | quartzite | [00_intro.md](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md) |
| coverage | cuprite: a cable shield's coverage fraction (`shield(coverage)`), a physical percentage | cuprite | [7_2_system_scope.md](cuprite/7_2_system_scope.md) |
| `covers` | the terms a run closes | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| cpk | process capability index: how well a shop's process centres inside a tolerance | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#0-conventions) |
| crate | a Rust package of the implementation (`regolith-syntax`, `regolith-query`, a product compiler); the unit the implementation plan builds and tests | all | [README.md](lithos/14_implementation_plan/README.md) |
| `crippling_coefficient` | static check key: the web-crippling coefficient `c_w` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| cross compiler | a compiler that runs on your PC and produces code for a different chip; `qz` is one: its own backend targets ARM Cortex-M and AVR, and a build installs no separate C compiler (see toolchain; decisions N14-Q221, N14-L402) | all | [10_2_magnetite.md](lithos/10_tools/10_2_magnetite.md) |
| crossing (CDC), synchronizer | a crossing (a clock-domain crossing, CDC) is a signal passing between parts of a design on different clocks; a synchronizer is the small circuit that makes it safe | galena | [6_7_clocks_resets_crossings.md](galena/6_7_clocks_resets_crossings.md) |
| `crossing module` | a declared synchronizer module (vendor or custom) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `crossing_shape` | galena kit fact: how the flow keeps the stages of a crossing primitive from being retimed, duplicated or absorbed; `kit.path_check` checks it on the placed netlist and a miss is `fail(tool_defect(crossing_shape))` (CANON K80 clause 13) | galena | [6_7_clocks_resets_crossings.md](galena/6_7_clocks_resets_crossings.md) |
| crystal, oscillator | the part that gives the chip its clock reference; its frequency band and tolerance enter timing and baud checks | quartzite, galena | [6_7_clocks_resets_crossings.md](galena/6_7_clocks_resets_crossings.md) |
| CST, AST | concrete syntax tree: the lossless parse, which prints back to the exact source bytes; abstract syntax tree: one node per declaration, lowered from the CST; compiler forms a user never writes | all | [13_2_pipeline_at_a_glance.md](lithos/13_compiler/13_2_pipeline_at_a_glance.md) |
| CTE | coefficient of thermal expansion: how much a material grows per degree; a fit, or a stack that crosses two materials, is checked `over` a temperature set | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#45-temperature-h-d32-h-d48-h-d64-h-d75) |
| CTI | comparative tracking index: the insulation surface rating that sets the material group for creepage | cuprite | [7_7_reference_layer.md](cuprite/7_7_reference_layer.md) |
| current (A) | the rate at which charge flows through a part or a net, in amperes (`mA` is 1/1000 A) | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| `curve` | pump field: the head-flow curve band (`derived std.pumps.band("..", grade: ..)`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| custody | chain of custody: the record a measured result carries of who took it and with what: the operator and the key that signed it, the board serial, each instrument with its calibration date (`cal`) and the tool version | all | [4_7_numeric_profile.md](lithos/04_regolith/4_7_numeric_profile.md) |
| `cutout` | check kind: a cutout in one part admits a feature of another through the placement path | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `cv` | valve field: the US flow coefficient (gal/min at 1 psi); a `kv` is converted only by `.to(Kv)` | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| Cv, Kv | fluorite: valve flow coefficients, Cv in US units and Kv in metric units; distinct kinds, converted only by `x.to(Kv)`, never silently | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| `cv_required` | rule function: `<valve>.cv_required`, the largest coefficient the valve uses at its stated openings over the flowing states (`Cv(x_state).hi`); an opening-margin check, not a sizing calculation | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `cylinder` | CSG primitive: `cylinder(axis: A, l: L [, d: D])` or between two planes | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `Cylinder` | `Cylinder`: a keepout or keepin volume kind (hematite 13.2) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `cylindricity` | GD&T zone key outside the v0 set: parsed and reported `unproved: zone_unsupported(cylindricity)` (N14-H66) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |

## D

| difference-typed position | a slot, field, parameter or operand whose type is a difference kind; a plain unit literal there is a difference (`dp: <= 360kPa`, `rise: 40K`) (N14-L365, N14-L371) | all | [3_4_quantities.md](lithos/03_syntax/3_4_quantities.md) |
| Term | Definition | Product | Defined in |
|---|---|---|---|
| `d` | cylinder or datum size: the diameter | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| DAG | a directed acyclic graph: every edge has a direction and no path returns to its start; the carry graph must be one, so a loop in it is an error (1.3, step 7) | all | [2_6_cross_product_flows.md](lithos/02_boundaries/2_6_cross_product_flows.md) |
| `damage_limit` | fatigue check key: the largest accepted damage `D = n / N` of the row's one block (hematite 7.5) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `damping` | dynamics parameter: the damping band | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| datasheet | the maker's document for one part: pins, limits, peripherals and the memory map | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| datum | hematite: the authored name of a plane, axis or point (see datum, body, mate) | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#2-object-model) |
| datum | fluorite: the `Tank` law, the element that fixes elevation zero and, when vented, the free-surface pressure | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| datum, body, mate | hematite: a datum is the authored name of a plane, axis or point on a part, the identity of a feature | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#3-identity-frames-skeleton-bodies) |
| `datums` | coordinate frames; a datum reference frame from datums | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `dbar`, `kdPa`, `ddegC` | retired difference units (decisions N14-L365, N14-L371): no unit token marks a difference; write the plain unit (`10bar`, `360kPa`, `5K`) in a difference-typed position, else an annotated binding `let d: K<delta> = 5K;` | all | [3_a_retired_spellings.md](lithos/03_syntax/3_a_retired_spellings.md) |
| `dc` | `bandwidth dc`: a quasi-static quantity, so the alias check is not run (a counted waiver) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `dcache` | the data cache in `cache: [.., dcache]`, turned on by the generated startup | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `debounce` | store mode: debounce a stored input (`debounce(20ms)`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `destroys` | `destroys <fact>` in an `entry: via(..) { }` block: a fact the bootloader overwrites; reading it is `Q02101 entry_fact_destroyed` | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `d_in` | tube argument: the inner diameter | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `document` | facet header field: `{ name, rev, sha256 }` of the datasheet the facet's `source datasheet(..)` locators point into | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `d_out` | tube argument: the outer diameter | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `drf` | `frame <part>.drf from datums(A, B, C);`: the datum reference frame built from up to three datums, the base of `position` zones | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `d_temp` | validity axis of a `g` or `convect` band: the temperature difference it holds over | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `duration` | the run length of a test; a temporal expectation with no duration or other bound is `T10103 test_unbounded`; the simulated duration line of a test body | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `during` | `.during(<supply state>)` on a port quantity: its band during one supply state (`v.during(steady)`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `during` | the time window of an injected fault (`nack during 30s..=31s`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `during_settle` | what an on e reader does while a part settles: .drop or .defer | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| deadline (on a `run` line) | how soon after its start one run must finish, written `deadline 200ms` on the line; when the line omits it, the policy supplies it (`policy { task.deadline: period }` makes a task's deadline its period) | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `dead_time` | `Obligation@1` row: the bridge dead time with its FET corner bounds, proved by the PWM owner | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| debounce | the store mode that ignores a switch's bounce: `debounce(20ms)` or `debounce(samples: 4)` on a `static` | quartzite | [00_intro.md](quartzite/02_numerics_and_measurement/s10_comparison_bands_and_stateful_store_modes/00_intro.md) |
| debug probe | the SWD (or JTAG, a debug port with more pins that also carries boundary scan) dongle (a J-Link, an ST-LINK) that `qz flash` writes the image through; lithos generates no boundary-scan description or programming sequence (decision Q555) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| decision id (`Q798`, `U-D38`, `K24`) | a row of the decision register `DECISIONS.md`: the decided rule and its one-line rationale; `Q<n>` and `U-D<n>` ids are register labels | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md) |
| `degrade` | `on_init_error degrade`: leave the task unstarted and out of the live set, printed in the report | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `delay` | `unmodelled` term kind: an unmodelled time delay in a relation's `eps` (CANON K34); on a `cosim` wire, `delay 1step` holds the value one master tick and breaks an algebraic loop (lithos 11.5) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `Demand` | fluorite: a typed statement of what is needed from something not yet designed, a `demand` block a `flownet` later refines (grade `unspecified` until then); the cuprite kind formerly spelled `Demand` is `Supply` (decision N14-S7) | fluorite | fluorite 3, lithos 1.7 |
| demand, flownet | fluorite: `demand` is what a loop must do, a block of rows (`cool`, `hold`, `sink`, `flow`, `dp`, `power`, `surge`, `medium`) over the system's states | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| `depth` | `depth <= <n>levels` on a `pipe` (the logic depth per stage), and `fifo#(depth: n)`, the entries of a buffer | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `derating` | the derating policy package (required) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| derived | as a keyword, a value a producer computed, read from a carry; as a carry header value, `origin: derived`, a file a producer wrote | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| `destructive` | premise reason: retiring the term by test would destroy the unit (CANON K10) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `diff` | view kind: the difference between two revisions | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| dimension, kind | dimension: what a quantity measures, as exponents over the base units (a voltage and a current differ in dimension) | all | [4_3_units_dimensions_and_kinds.md](lithos/04_regolith/4_3_units_dimensions_and_kinds.md) |
| `d_inner` | pipe field: the inner diameter band | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| diode | a part that lets current flow one way only; an LED is a diode that gives light | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `direction` | admitted flow sign | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| directive | a `#[name]` or `#[name(args)]` line on the next item, or `#![name(..)]` on the enclosing scope; each declares where it may stand, and one that changes what can be proved (a waiver, a variant gate) is counted in the build report | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| `disjoint` | check kind: two bodies do not intersect | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `dispatch` | `dispatch: [<vectors>]`: the software-interrupt vectors the runtime uses for task levels | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| dispatcher | quartzite: the generated code on a software-pended vector that runs the ready tasks of one task level (20.0, `dispatch:`) | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| display | an LCD or OLED screen; no display has a claim, an example or a part package in v0 (decision Q691) | quartzite | [01_12_1_what_a_sensor_is.md](quartzite/02_numerics_and_measurement/s12_sensors_and_measurement/01_12_1_what_a_sensor_is.md) |
| `dist` | datum relation: `dist(<datum>): <toleranced quantity> [basic]`, signed along the axis of the datum | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| dissipation | cuprite facet section: the loss of a part per power mode with the box (`valid`) it holds over | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| distribution | the shape assumed for a tolerance, written after it with `~`: `norm(k sigma)` (the normal, or gaussian, distribution, not a normalisation), `lognorm(k sigma)`, `uniform` or `trunc(..)`; the statistical view needs one | all | [4_4_affine_engine_and_two_bounds.md](lithos/04_regolith/4_4_affine_engine_and_two_bounds.md) |
| `divider` | `divider = <ratio>`: the input divider ratio of an `adc` sensor, from the netlist (`board.batt_div.ratio`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| DMA | direct memory access: a chip block that copies data between a peripheral and memory without the processor | quartzite | [00_19_resources_handles_typestate_and_dma.md](quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md) |
| `dma(controllers)` | quartzite region capability: which DMA controllers reach the region (`all`, `none` or a list); checked against the controller the arrow allocation chose | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| domain | galena: the clock domain, `d` in every node's type `T at d`; a crossing is a type error | galena | [6_2_type_spine.md](galena/6_2_type_spine.md) |
| domain | regolith: the transform domain, a phantom type parameter on `signal`, `sampled<ts>`, `tf`, `ss` and `spectrum`, changed only by named transforms | all | [4_5_type_spine.md](lithos/04_regolith/4_5_type_spine.md) |
| domain | cuprite: the reference ground and rails that set a net's levels; a net whose members reference different rails is a level crossing | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `dp` | demand row: `dp: <bound> [via <path>]`, a pressure difference between two points; also an element's pressure drop field | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `drawing` | hematite: the released drawing or MBD file a part names, `drawing: "<path>" rev "<rev>" cites "<hash>",` (a part head entry, or the same entry at assembly scope); a release refuses a part whose drawing cites no or a stale characteristic-list hash (`H52501 characteristics_uncited`, `H52502 characteristics_stale`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| DRF | datum reference frame: a frame built from one to three datums in precedence order (`frame lug.drf from datums(..)`); a position zone is measured in it | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#3-identity-frames-skeleton-bodies) |
| `drift` | `drift(a ..= b over boundary.life)`: a band that moves with age along the service-life axis (3.6, Life and drift) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `drill_depth` | hole fact: the full-diameter depth of the tap drill, from the tapped face | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| drive | galena: drive strength of an output pin, `drive 8mA` on an `Interface` port field | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| drive | tests: the stimulus clause `drive port: stimulus` | all | [11_2_test_form.md](lithos/11_testing/11_2_test_form.md) |
| drive | cuprite: a part facet's drive model, how strongly each output pin sources and sinks | all | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `drive_limit` | `Obligation@1` row: `drive_limit <port>: <power band>`: the largest shaft power a drive port delivers (CU-B3) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `driver` | the firmware layer of a `proto` (beside `electrical` and `cycle`): the register sequence quartzite owns | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `drop` | `on_full drop(count: x)`: a full buffer discards the new entry and increments the counter `x` | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `.dry` | contact interface `.dry(h_contact: ..)`: bare metal-to-metal contact | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| duty | quartzite: the `duty:` budget entry, the mission profile, the fraction of time spent in each firmware mode | quartzite | [00_27_budgets_variants_waivers_policy_the_build_rep.md](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |
| duty | PWM: the duty cycle, the fraction of each period the output is on (see PWM); set through the quartzite PWM claim or a galena `std.half_bridge` | quartzite, galena | [00_19_resources_handles_typestate_and_dma.md](quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md) |
| `Duty` | quartzite: the std alias of `pct<u16, 0%..=100%>`, the type to give a PWM pin; a plain `Pwm` takes a run-time duty only when its interval lies inside `0%..=max` (`Q25513 duty_out_of_range`); see `pct` | quartzite | [8.1](quartzite/02_numerics_and_measurement/s08_scaled_numbers.md) |
| `duty_max` | `Obligation@1` row: the largest bridge duty the controller may command, bounded by the chain's `duty_max_allowed` | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `dyn` | `unmodelled` term kind: unmodelled dynamics beyond the modelled transfer | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `dynamics` | a moving-mass plant model (`side plant`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |

## E

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `e` | lug argument: the edge distance from the hole axis to the tip | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `early_warning` | `early_warning <handler>` on a `watchdog` line: the handler run on the watchdog's early-warning interrupt | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `ecc` | an error-correcting code: galena's `ecc` encoding (v0.5) and quartzite's `ecc` storage placement, which reads data back through the code (`Q88004 ecc_unsupported` on a part without it; the older spelling `edac` is retired) | quartzite, galena | [s25_persistent_storage.md](quartzite/04_execution_model/s25_persistent_storage.md) |
| `echo` | `echo(<pin>)` on a `pulse` sensor: the pin the returning pulse is timed on | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `edge` | the required edge-rate band of an output net (optional; documentation, read by no rule) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `edge` | `edge <name>: Blend \| Chamfer \| Break \| Bend { between: [..], .. }`: an edge claim verified against the body; check kind `edge`: an edge claim (`Blend`, `Chamfer`, `Break`, `Bend`) checked against the bound body | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| edge, level | an input changing state (an edge) versus an input held in a state (a level) | quartzite | [s05_logic_levels_polarity_pins_and_ports.md](quartzite/01_core_language/s05_logic_levels_polarity_pins_and_ports.md) |
| edition | the version of this specification a workspace is written against, `edition = "0.1"` in `lithos.toml`; it bumps when a normative rule changes meaning, never for a toolchain release | all | [10_2_magnetite.md](lithos/10_tools/10_2_magnetite.md) |
| `effect` | `effect after(..)` and `effect around(<sequence>)` on a register: the barrier or sequence the lowering emits with every access (a read-back, `dsb`, `isb`, n cycles; 17.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| elaborate, elaboration | fix every parameter, count and width of a design and build its concrete instance tree and netlist (`board.elaborate()`, galena `#(..)` arguments; an elaboration-time integer is one known at that step); the HDL word, not "explain in detail" | galena | [3_3_declaration_grammar.md](lithos/03_syntax/3_3_declaration_grammar.md) |
| elaboration | galena: the compile-time step that fixes a module's `#( )` parameters and expands it into concrete hardware; an elaboration parameter is never a wire | galena | [6_3_module_inst_state_protocols.md](galena/6_3_module_inst_state_protocols.md) |
| `electrical` | the one interface noun and its three layers | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `ema` | store mode: exponential moving average of a stored reading (`ema(tau: 90ms)`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| embedded | programming the small computer built into a device (a microcontroller), not a PC; firmware (see firmware) is what it writes | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md#programming-words) |
| EMC | electromagnetic compatibility: emissions and immunity, closed on the bench as `test`-tagged rows | cuprite | [README.md](cuprite/README.md) |
| `emissivity` | `radiate` argument: the surface emissivity band | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `emissivity` | finish field: the surface emissivity band | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `enable_pulled_active` | note of the derived safe-load rule: a supervised wired-AND enable net passes at its pulled (enabled) level when every gate-driver input of that driver is proved off in `firmware_absent` (decision N14-C30) | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `enable_pulse` | `fault_recovery <part>: enable_pulse(<low time>)`: a latched fault clears by pulsing enable low inside the facet `t_rst` band | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `enables` | `enables or_of(F1, F2, ..)` on an interrupt-enable field: the status flags that enable bit lets raise the line; without it the field is `Q07106 fact_enables_set_missing` | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `encloses` | relation: this plant model's behaviour contains the other's within eps; not "wraps" | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| enclosure | not the box a product lives in: a computed range guaranteed to hold every value the sources allow, rounded outward | cuprite | [4_4_affine_engine_and_two_bounds.md](lithos/04_regolith/4_4_affine_engine_and_two_bounds.md) |
| `end_fixity` | buckling check key: the effective-length factor `K` band of the end conditions | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `engagement` | check kind: the thread engagement of a fastened joint, at worst case | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `engagement_min` | mate field: the least thread engagement; engagement `.wc.lo` must reach it | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `engine_hash` | the map, on each carry CANON K20 lists, from each engine that wrote it (a pinned engine id, an install backend name or `bench`) to that engine's hash; a `---values` field, never in a request | all | [CANON.md](lithos/registry/CANON.md) |
| entry | quartzite: the board-profile clause `entry: via(..) { .. }`, what the program may assume at its first instruction (reset kind, rails, clocks, pins) | quartzite | [00_intro.md](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/00_intro.md) |
| entry | the ledger store: an index entry `{seq, prev, appended_at, body}` (decision Q387 keeps the word); elsewhere the word is plain English, one item of a list, such as a coverage entry | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| enum, match | an `enum` is a type with a fixed list of named cases; `match` picks code by case and must cover every case, which is how a state machine is written inside a task | quartzite, galena | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| envelope | the kernel's release `envelope { max_hil_debt: p, min_serials: n }`: the ceilings one release sets on `gating_debt` and fit serials (CANON K17, K35); hematite's former `envelope` carry is now `mech_intent` | all | [CANON.md](lithos/registry/CANON.md) |
| envelope | hematite: the bodies of every toleranced datum at their least and most material conditions side by side is the `limits` view (the older view name `envelope` is retired) | all | [HEMATITE_SPEC_part3.md](hematite/HEMATITE_SPEC_part3.md#16-cut) |
| envelope | fluorite: a `property_envelope` carry, a medium's properties as intervals over a validity box | all | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| envelope | a producer package's declared request envelope: the range of requests the producer accepts (`P00101 producer_input_unsupported` outside it) | all | [10_5_feldspar.md](lithos/10_tools/10_5_feldspar.md) |
| envelope | prose, an operating envelope: the range of conditions (supply, load, temperature) over which a part's facts or a claim hold, as in a regulator's "envelope part" | all | [00_0_goal_rules_key_ideas.md](quartzite/00_front/s00_goal_rules_key_ideas/00_0_goal_rules_key_ideas.md) |
| envelope | not a carry kind: `envelope` names the release ceilings block (first envelope row); the hematite carry is `mech_intent` (`MechIntent@1`) | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| ERC | electrical rules check: the board checks cuprite runs over every net and pin (the E rows of cuprite 7.5) | cuprite | [7_5_erc_obligations.md](cuprite/7_5_erc_obligations.md) |
| `error` | an error-set declaration naming the members a fallible call can return (`error BusError { .. }`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `escalate` | `.escalate` after `on_storm`: the storm is raised as a fault of the context the vector releases (a task's `on_fault`; a system fault for a handler) and the line stays masked until that response restarts the context, which releases that mask, the line re-enabled with its pending flag cleared first once no other mask holds it (21.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `esd` | port transient field: the ESD level the port must survive, or `none(because: "..")` | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `estimated` | grade: a producer or model result not rechecked (posture `model_derived`, `simulated(..)`, `statistical(..)`, or `attested(tool, version)` from an external evidence adapter, 4.7); a term closed at `sim` or `twin` (CANON K9, K12) | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| `euler` | buckling method `.euler`: `P_cr = pi^2 * E * I / (K * L)^2`, refused below the transition slenderness | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `event` | the one-bit edge latch: `event e;` declares it, `signal(e)` sets it, `await e` waits on it (quartzite 21.1, 22); `event(<event_path>)` in a `source` declaration names the board event or pin edge the source watches (20.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `event` | `out event<d>` port: a one-cycle strobe | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `events` | `boundary` entry: the transient events (pump trip, valve closure) judged by surge rows | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `eventually` | temporal operator: the property holds on some later cycle | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `every` | the period of a run line | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `evidence` | names a carry on a `require`: the row's closing step where the row has no inline one, is not a hard-limit row and is not a hematite row; elsewhere review material that changes no outcome or grade (lithos 4.6) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `.exact` | `.exact`: a conversion, rate or rounding that must hold with no loss; refused at compile time otherwise | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `exact` | a band of width zero, only per CANON K9 | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `Exchanger` | element kind: a single-stream heat exchanger or cold plate with a `wall` thermal port (`dp`, `ua`, `heat`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `Exchanger2` | a heat exchanger with two fluid sides, hot and cold; `Exchanger` has one fluid side and a wall | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `exclusive` | `exclusive` on a flags register: at most one member is set at a time, so a set-pattern `match` need not cover subsets (17.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `exists`, `fitted`, `answering`, `ready` | quartzite presence questions (16.1a), cited by name: in the fact base of this build; mounted on this board revision; identifies at startup as what the image was built for; clocked, powered and configured on this path | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `expect` | `expect <name>: ..`: a named expectation inside a test; the name is the report row (unnamed is `T10102 unnamed_expect`) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `expects` | `expects <slug>`: the diagnostic the test must trigger | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `expires` | when a waiver ends: a date, past which it is refused, or `on mode_exit` where a language names it (lithos 3.6); `because:` is its reason | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `explain` | the `select` clause that prints, per candidate, which predicate term admitted or excluded it | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `explode` | view kind: an exploded assembly (v0.5) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| export | the term: a claim a product states for other products to rely on (`require .. proved_by <product>`); before release the named product must prove it with a `proof` carry (`proves`), or the row is `R26301 export_unproved` | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| export | the claim sense: a claim a product states for other products to rely on, proved before release (the main-table row) | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| export | a carry a product makes available: the `exports:` lists of the product sheets name carries, not claims | all | [2_3_product_sheets.md](lithos/02_boundaries/2_3_product_sheets.md) |
| export | plain prose: a file written for another tool, such as the KiCad netlist export; not a lithos term | cuprite | [7_20_interchange.md](cuprite/7_20_interchange.md) |
| `expose` | `expose(x as T[State])` in an `entry: via(..) { }` block: a resource the bootloader hands over already in a known typestate (16.2) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `expr` | the plain-expression arm of `band_expr` (CANON K34): a band computed from an expression over other bands | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| expression, statement, operator, argument | an expression computes a value (`a + b`); a statement is one step of a body and ends with `;`; an operator is a symbol such as `+` or `and` that combines values; an argument is a value passed into a call, written between its parentheses | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| `extern export lockclass lockfree percpu rcu_read nmi deferred thread module class inside by effects` | kernel profile and memory model (v1); `extern`, `export` and `effects` also head and fill the firmware foreign-C block (v0 by decision N14-Q217, quartzite 41.10a) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| EXTI | the chip block that turns a pin change into an interrupt; pins share its lines | quartzite | [s05_logic_levels_polarity_pins_and_ports.md](quartzite/01_core_language/s05_logic_levels_polarity_pins_and_ports.md) |
| `Extrude` | `Extrude`: a keepout or keepin volume kind, an extruded profile (hematite 13.2) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |

## F

| fact slot | the positional slot of a tabular row (`register`, regmap entry, `region`, profile `part`) whose words come from the pinned `std.facts@n` table, such as the access words `rw ro wo w1c` (N14-L354) | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| file policy | a file-level `policy { }` block (fluorite, hematite, quartzite); it may tighten the workspace `[policy]`, never loosen it (`M00128 policy_exceeds_workspace`, N14-L356) | all | [10_2_magnetite.md](lithos/10_tools/10_2_magnetite.md) |
| Term | Definition | Product | Defined in |
|---|---|---|---|
| `f` | load-case field: the force vector (and, in a stack, the half-float at a fastener axis) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `fabric` | clocks, resets and target kit (`fabric { clocks, reset, target }`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `face` | `face: <plane>` on a lug: the face it stands on | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `faces` | the two directed faces of a proto's cycle layer (`faces { fwd: out { .. }, back: in { .. } }`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| facet | the typed datasheet record of one part identity | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `facing` | clause words of rails, events and rows (position: clause; registered nov14, decision N14-S3) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| fact layer | a file of facts about one level of the chip, board or program (architecture, IP block, part, driver, board, power, bootloader, program): register maps, pin functions, rates; a fact a layer knows is never typed by the user | quartzite | [00_intro.md](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/00_intro.md) |
| `factor` | load-case field: the ultimate factor that scales every load (needs a source, else `H51301 factor_without_source`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| fake, strict fake | a stand-in for a bus part in a `sim` test, generated from the part's proto; a strict fake answers as the proto says the part would and fails on any transaction outside it | quartzite | [00_28_testing_and_the_bring_up_plan.md](quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md) |
| `false` | the boolean literal false | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `fast` | quartzite region capability: zero-wait, uncached, core-coupled memory that a flash-programming stall does not stop (TCM, CCM; was `tcm`); code there also needs `rx` or `rwx` | quartzite | [s24_placement_memory_spaces_startup_the_stack_bound.md](quartzite/04_execution_model/s24_placement_memory_spaces_startup_the_stack_bound.md) |
| `Fastened` | mate kind: a join by fasteners through holes (float taken at worst case) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `fasteners` | mate field: the fastener rows that join a `Fastened` mate | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `fatigue` | check kind: fatigue damage under a spectrum (`constant(..)` in v0) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| fault | in a test, a failure the test injects on purpose at a named site (`fault site: value activation;`) to see that the design survives it | all | [11_4_scenarios_worlds_faults.md](lithos/11_testing/11_4_scenarios_worlds_faults.md) |
| `fault_recovery` | the recovery path of a latched driver fault | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `fault_safe` | power mode `fault_safe`: the state the board enters on a hard fault | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `fd` | `fd`: valve style modifier (IEC 60534-2-1), read by the valve Reynolds-number check; see fluorite 3.2 | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| FEA | finite element analysis: a numerical stress or heat solver; its results enter hematite only as producer carries | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#0-conventions) |
| feldspar | the producer toolkit (`derived feldspar..(..)`): numerical search, fits and allocation that run outside the compilers; its results are carries graded `estimated` unless the kernel rechecks them | all | [10_5_feldspar.md](lithos/10_tools/10_5_feldspar.md) |
| `ff_sync` | std crossing primitive: a chain of flip-flop stages carrying a registered single-bit or quasi-static value into another domain | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `fidelity=` | a derived, unordered digest a test result prints of the models, fits and lowering manifest it ran on; never authored (the older spelling `fid` is retired) | all | [CANON.md](lithos/registry/CANON.md) |
| `fidelity` | the derived level of a run | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| fidelity ladder, sim, twin, bench | the three test levels: `sim` (a simulation on the host or a host-side simulator; in galena the implementation, while the galena model on the host is `twin(model)`, galena 6.9), `twin` (the design run on a faithful stand-in), `bench` (the real hardware measured); `proof` is a retire level, not a test level | all | [11_10_ladder_print.md](lithos/11_testing/11_10_ladder_print.md) |
| field | a named part of a record or a register, read with a dot (`r.lost`) | quartzite | [3_5_type_spine.md](lithos/03_syntax/3_5_type_spine.md) |
| `.filler` | contact interface `.filler(k, t, r_contact \| impedance)`: a thermal interface material in the gap | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `fine_tick` | `fine_tick: <timer> at <f>`: a second, finer runtime tick for short `within` and `after` delays | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `finish` | surface fact: `finish: { process, t, growth, conductive }`, a coating and its dimensional growth | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| firmware | the program stored in an MCU's flash that runs when the chip powers up; quartzite is the firmware language | quartzite | [00_0_goal_rules_key_ideas.md](quartzite/00_front/s00_goal_rules_key_ideas/00_0_goal_rules_key_ideas.md) |
| firmware result | any quartzite `TestResult@2`, a `sim` result on `host` included: its request holds `H_rel`, so it closes only on a host that links the same image bytes | quartzite | [13_10_determinism_and_caching.md](lithos/13_compiler/13_10_determinism_and_caching.md) |
| `#fit=`, fit pin, `Fit@1` | a fitted-model generation: a read site pins it literally (`cuprite:esc_a.drive_a#fit=2`) | all | [CANON.md](lithos/registry/CANON.md) |
| `firmware_absent` | cuprite: the board state before any firmware runs (pins at reset, no PWM); the case in which `safe(off: ..)` nets must already hold their off level | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `fit_gen` | the generation a fitted element is pinned to (was `fit:`) (position: key; registered nov14, decision N14-S3) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| fit (ISO hole-shaft) | a hole and shaft pairing named `Clearance`, `Transition` or `Interference` with tolerance classes; hematite checks it on the mating tolerance stack | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#77-fits) |
| fit (model) | a fitted-model generation `Fit@1` pinned by `#fit=n` at a read site; a newer fit narrows a band and never widens it | quartzite, cuprite, fluorite | [4_4_affine_engine_and_two_bounds.md](lithos/04_regolith/4_4_affine_engine_and_two_bounds.md) |
| `fittings` | pipe field: the list of `std.fittings` rows (K band with source), `elbow90 * 4` repeats one | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `Fixed` | mate kind: a rigid join; between planes an alignment that MUST carry `align:` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `fixed` | `fixed <name> @ <off>: <Layout> = from link(<generator>)` in an `image`: a record the linker computes and the program never writes (a segment table, a length, a checksum; 16.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `fixed_fastener` | a fastener threaded into one part | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| fix-it | the action a diagnostic prints with its code (`fix: write the unit: 4700ohm`); printed, never applied by the tool | all | [4_11_diagnostic_registry.md](lithos/04_regolith/4_11_diagnostic_registry.md) |
| fixture | tests: a refusal fixture, a negative test: an `expects slug` body the compiler must refuse | all | [11_2_test_form.md](lithos/11_testing/11_2_test_form.md) |
| fixture | tests: a rig's `fixture:` term, the physical test fixture (contact resistance, cable loss) that enters the uncertainty budget of every reading through the rig | all | [11_4_scenarios_worlds_faults.md](lithos/11_testing/11_4_scenarios_worlds_faults.md) |
| `fl` | valve field: the liquid pressure-recovery factor (IEC 60534-2-1), read by the `choked` rule | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `flags` | a flag-set type of named bits (`flags Irq: u8 { .. }`); never a `bool` in a condition (`Q25209 condition_not_bool`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| flash | the chip's program memory, kept at power-off | quartzite | [00_27_budgets_variants_waivers_policy_the_build_rep.md](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |
| `flat` | view kind: the flat pattern of a sheet part (v0.5) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `flatness` | GD&T zone: `flatness: <t>`, the form tolerance of a plane | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `floating_fastener` | check kind: a fastener passes through clearance holes in both parts (`holes`, `fastener`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `flow` | demand row: `flow: <bound> at <element>`, the flow an element must pass | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `fn` | quartzite: a function declaration (`fn name(params) -> T!E { .. }`); its kind word (`pure`, `anytime`, `interrupt`, `syscall`) goes before it; galena: a combinational function (`fn clarke(..) -> ..`), elaborated into logic at each call; no state | quartzite, galena | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| folder, directory | two names for one thing: a container of files and other folders | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md#programming-words) |
| footprint (facet field) | cuprite: the opaque KiCad footprint id a facet carries; `cup export kicad` writes it and `cup check` compares it with the layout | cuprite | [7_3b_facet_files.md](cuprite/7_3b_facet_files.md) |
| `for` | in a test header: the subject tested; `runs` says where it runs | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `forall` | `forall x: Domain` in a test header, or `forall x in d { }` in its body: the test runs for every value; a claim quantifies with `over` | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `formulation` | medium field: the property formulation, a `std.media` word (`.iapws95`, `.if97`, `.incomp(<name>)`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `fouling` | exchanger field: the fouling resistance, a band or `drift(..) over boundary.life` (`F51301 fouling_missing`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| FPGA, HDL | a chip whose logic is configured after manufacture; a hardware description language, in which galena designs for one are written | galena | [6_1_thesis.md](galena/6_1_thesis.md) |
| `fpu` | `fpu: save_in_isr(<bool>)`: the FPU context policy on an FPU core | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| frame | on a `run` line: the bytes that hold a task's local variables (`frame 128B`), fixed in size and static, not a stack | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| frame | hematite: a coordinate frame (`frame.base`) | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#3-identity-frames-skeleton-bodies) |
| frame | UART: the bit layout of one byte on the wire (`frame: .8n1`) | quartzite | [00_19_resources_handles_typestate_and_dma.md](quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md) |
| frame | a protocol frame, the unit a byte protocol delimits (hand-parsed over a `queue<u8, n>` in v0, with no std framing module; decision Q50); not the `frame` of a `run` line | quartzite | [01_12_1_what_a_sensor_is.md](quartzite/02_numerics_and_measurement/s12_sensors_and_measurement/01_12_1_what_a_sensor_is.md) |
| frame (on a `run` line) | the fixed memory, in bytes, that holds the task's local variables (`frame 128B`): what a C stack frame holds, but fixed in size and static, so the bytes persist between runs; not a stack and not a block of samples | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `frames` | `frames: <region>`: where task frames and the 64-bit time count live | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| fresh, stale | a value carry is fresh when its recomputed `request_hash` equals the stored one; stale otherwise (`R26005 carry_stale`) | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| `friction` | dynamics parameter: `friction: viscous(..) + coulomb(..)`, each with a source | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `from` | `from <carry>` in a `select`: pins the source carry (`from vendor.lcsc@2026-10-01`); an unpinned source is not legal in a proof | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| function | a named block of code that takes inputs and may return a value; quartzite spells one `fn`, and a `task` is a function the runtime calls | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md#programming-words) |

## G

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `g` | edge call `g(<band> source ".." [, valid: { d_temp }])`: a conductance edge between nodes | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `gain` | `unmodelled` term kind: an unmodelled multiplicative gain error | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `gap` | `stack <s> = gap(<datum>, <datum>) along <axis> in <frame> ..`: the distance between two datums as a tolerance stack | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| gate | CI and release: a check a release must pass (the CI bit-identity gate; the release record is the one gate edge of the carry graph, CANON K33) | all | [4_7_numeric_profile.md](lithos/04_regolith/4_7_numeric_profile.md) |
| gate | build variants: a directive that gates a build variant (`#[when(variant: ..)]`), counted in the build report | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| gate | electronics: a transistor's gate (gate driver, gate swap in layout) | cuprite | [README.md](cuprite/README.md) |
| `gated_by` | `gated_by(<clock>)` on a register: it is accessible only while that clock is enabled, tracked as a typestate (17.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| gauge | hematite: the older word for a measuring instrument entered as a part; the keyword is `Instrument` (v0.5) | hematite | [HEMATITE_SPEC_part3.md](hematite/HEMATITE_SPEC_part3.md#16-cut) |
| gauge | pressure: a pressure kind read against `boundary.p_ref` (`Pag`, `barg`, `psig`) | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| gauge | wire gauge: a `wire` conductor fact | cuprite | [7_2_system_scope.md](cuprite/7_2_system_scope.md) |
| GD&T | geometric dimensioning and tolerancing: the drawing standard (ASME Y14.5 or ISO GPS) for form, orientation and position tolerances; a part names the one it follows | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#2-object-model) |
| `general_tolerance` | part field: the title-block tolerance for every size the part does not annotate (`+/- 0.25mm` or a class) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `generated` | value of a facet header `document.sha256` in a conformance fixture package only (cuprite 7.3b, Header) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| generic.<class> | a part not yet chosen, written as bounds on its facet rows (`generic.fet { vds: >= 40V }`); every row over it grades `sketch` | cuprite | cuprite 7.3 |
| git, repository, clone | git records versions of files; a repository is a project under git; a clone is your own git copy of one | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md#programming-words) |
| `given` | proved under the named proto rules | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| golden | a stored reference trace a test compares an observable against (`expect .. golden "file.gld"`), a stored `Trace` carry, locked for a `sim` or `twin` golden and sealed for a bench golden, that only `lithos test --accept` changes | all | [11_4_scenarios_worlds_faults.md](lithos/11_testing/11_4_scenarios_worlds_faults.md) |
| GPIO | a general-purpose pin the program drives high or low, or reads | quartzite, cuprite | [00_intro.md](quartzite/01_core_language/s01_a_complete_program/00_intro.md) |
| grade | how much a ledger row is worth at release, lowest to highest: `unspecified` (a spec with no design behind it), `sketch` (a range or demand with no part behind it; not an Arduino sketch | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| `graded` | the `lithos check` summary count of rows whose outcome is `proved` at a grade below `proved` (`measured`, `estimated`, `assumed`); a row proved at grade `proved` counts in `proved` | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `gray` | `gray<w>` type, or `enum E gray { .. }`: a Gray-coded value, one bit changes per step (`gcount(q: out gray<4>)`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| ground | the return net every rail is measured against | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `group` | quartzite: a register group: a field spread over several registers, read and written as one (17); galena: `group <name>` on regmap fields: the fields commit together and cross as one `handshake` payload, never as independent synchronizers (CANON K25) | quartzite, galena | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| G word | one of the 14 words reserved everywhere (`and or not in before after implies true false none auto use let const`); one used as a name is `R10102 reserved_word_as_name`; item heads (R) and clause words (C) are reserved only in place | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| `growth` | hematite: dimensional growth per surface of a `finish` (counted twice on a diameter); `t` stays the coating thickness | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |

## H

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `h` | `convect` argument: the film coefficient band | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `handles` | `handles(E)`: the written statement that this code handles erratum `E` of the part profile; an erratum nothing handles is `Q07001 erratum_unhandled` (16.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| hard-limit row | a claim row whose expression reads a `hard_limit` field (`claim_row.hard_limit: true`, set by its compiler): worst-case only, refused at release when closed `simulated(..)`, `attested(..)` or `unproved`, otherwise judged by its minimum; a producer or adapter result attached as `evidence` (an FEA result, a signed `lab_report` result) is review evidence only and changes neither its outcome nor its grade, and one computed over a `simulated` input is `simulated(..)`, written by its compiler (decisions N14-L85, N14-L91, N14-L94) | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| `head` | the head bound of a pump sizing record | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `heat` | exchanger field: `heat: wall -> out` or `out -> wall`, the direction heat crosses the wall port | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `hot` | the hot side of a two-sided exchanger (`x.hot`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| H_phys | the hash of a board's physical content: parts, nets, pins by role, element nominal values, slot packages and facet `footprint` strings, without other facet rows or `source`; a change needs a new `rev`; bench steps that run no firmware are keyed on it | cuprite, testing | cuprite 7.12, lithos 11.6 |
| HAL | hardware abstraction layer: the C library of peripheral driver calls a chip maker ships; quartzite has no HAL, a program claims a peripheral of the board instead | quartzite | [00_19_resources_handles_typestate_and_dma.md](quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md) |
| `half_bridges` | `bridge <name>: half_bridges(driver: .., high: [..], low: [..])`: a set of half-bridges driven by one gate driver | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `halt` | panic policy: run the panic prologue, then stop until a reset (system-wide; 23.3, 23.5) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| handle | a value that stands for one pin, peripheral, channel or buffer; it is linear (a type word: exactly one owner at a time, moved, not copied, and consumed or returned, never dropped; not a straight line and not the `.linear()` dB conversion) | quartzite | [00_19_resources_handles_typestate_and_dma.md](quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md) |
| handler | an interrupt handler, the code an `interrupt fn` runs (an ISR) | quartzite | [02_20_2_interrupt_handlers_and_vectors.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/02_20_2_interrupt_handlers_and_vectors.md) |
| handler | supervision: in other languages, a function that reacts to an event; this specification says instead a node that `catches` a fault class (a supervision `group` or the `watchdog` line) | quartzite | [00_intro.md](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md) |
| `hard_fault` | `Obligation@1` row: `require hard_fault: bridge_off within <t> ..`, the latest time every bridge turns off after a fault, on the routes CANON K37 reads | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `hard_limit` | a schema flag on a field; the v0 list is closed (cuprite `abs_max` rows, hematite `Material@1` strength fields, lithos 4.4); a claim reading one is a hard-limit row: `wc`-only (`at rss` on it is `R25407 rss_on_hard_limit`, not waivable), refused at release when closed `simulated(..)`, `attested(..)` or `unproved`, otherwise judged by its minimum (lithos 2.4.3, decision N14-L85); also a column of a check kind (lithos 4.6, CANON K47): a kind so marked refuses `at rss` on all its rows (`R25407 rss_on_hard_limit`), and a row of it is a hard-limit row only when it reads a flagged field (decision N14-L77) | all | [4_4_affine_engine_and_two_bounds.md](lithos/04_regolith/4_4_affine_engine_and_two_bounds.md) |
| harness | cuprite: a wiring harness (`harness name rev r { }`) | cuprite | [7_2_system_scope.md](cuprite/7_2_system_scope.md) |
| harness | quartzite: the test harness the bench overlay installs (its root runs the bring-up steps) | quartzite | [00_28_testing_and_the_bring_up_plan.md](quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md) |
| hash, sha256 | a short fixed-length fingerprint computed from bytes; any change to the bytes changes it, so two equal hashes name the same content; sha256 is the hash lithos uses | all | [4_8_carries.md](lithos/04_regolith/4_8_carries.md) |
| H-bridge, motor driver | four switches around a motor that let PWM drive it in either direction; a motor driver is a part that holds them; complementary switch pairs need a dead time so both never conduct at once | all | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `h_contact` | `.dry` field: the contact conductance band per area | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `heartbeat` | quartzite: `heartbeat <board net> [every <dur>]` on a `watchdog` line: the heartbeat net of an RTL bridge that the supervision toggles (CU-B2 row 2, CANON K37); cuprite: `Obligation@1` row: `require heartbeat: beats(board.<net>, interval: .., hold_off: ..)`, the supervision beat on a heartbeat net (CANON K37) | quartzite, cuprite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `heat` | direction of heat through an exchanger wall (`heat: wall -> out`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `heat_gain` | fluorite: heat an element, or all the nodes of a cold thermal net together, takes from warmer surroundings, in W; required on every element of a loop that can run below ambient and in a `node` record of a cold net (fluorite 3.3) | fluorite | [FLUORITE_SPEC_part3.md](fluorite/FLUORITE_SPEC_part3.md) |
| `heat_path`, `conduct` | hematite: the ordered list of mates and part sections heat crosses from a hot part to the cooling plate (`heat_path h = [m1, conduct(lug, len: .., area: .., source_area: ..), m2];`) | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#57-heat-paths-h-d39-h-d40-h-d41-h-d65) |
| `hil_debt`, `gating_debt` | the ladder print's measure of what bench evidence still owes: the first-order sum of each open term's contribution to its claim's margin (`inf` when the margin is not positive) | all | [CANON.md](lithos/registry/CANON.md) |
| `H_img`, `H_bit` | release-record fields: `H_img` holds the `H_rel` of the MCU release image; `H_bit` holds the sha256 of an FPGA bitstream, a store blob named in galena's `impl_result` (decisions Q53, Q386) | galena | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| hold | fluorite: the `hold:` row of a `demand`: keep these nodes inside a temperature bound, authored (`hold: <= 85degC at chip;`) or the band of an imported hematite `part_temp` row | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| hold | quartzite: a time-bounded acquisition of a slow resource such as a bus (`hold m within d { }`), the span in which it issues one or more of the proto's transactions | quartzite | [00_intro.md](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md) |
| hold | quartzite: in the bootloader example, part of two names: the user-named `safe` mode `safe_hold` that writes no flash and waits for recovery (`mode safe_hold safe` | quartzite | [s25_persistent_storage.md](quartzite/04_execution_model/s25_persistent_storage.md) |
| hold | timing: the time a signal must stay stable after a clock edge (the I2C hold window of a test) | all | [11_2_test_form.md](lithos/11_testing/11_2_test_form.md) |
| hold | galena: `timing.hold_slack(d)`, the worst hold slack of a clock domain (`timing.slack(d)` is the setup slack) | galena | [6_9_build_report_and_ledger.md](galena/6_9_build_report_and_ledger.md) |
| hold | fluorite: the variable `t_hold` in the two `holds_for` bounds (`q.hi * t_hold / c.lo`), the state's `holds_for` duration; a number, not the `hold:` row of a `demand` | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| hold | a wave literal: the lane character `.`, which 3.2 calls "hold" (the lane keeps its level for that cycle); not the timing hold | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| `hold_off` | how long after power-up the heartbeat watcher stays silent | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `holds_for` | fluorite: a no-flow state's bounded dwell; the bound is heat over capacitance, valid only for the stated time; not a timed exit from the state, and not FPGA hold time | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| `hole` | `hole:` names a hole datum: the hole of a `fit`, the pin hole of `lug(..)`, the clearance hole of the `a` part on a `Fastened` mate (hematite 5.1) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| host | the desktop or laptop the tools run on: x86_64 Linux is the gated host and aarch64 macOS is supported but not a gate (Windows, WSL2 included, is not a host); not the chip; the simulator's `host` backend runs a program's `sim` build on it (`simulated(host, runs)`) | all | [10_2_magnetite.md](lithos/10_tools/10_2_magnetite.md) |
| `hot_loop` | layout intent row: a switching hot loop (converter input loop, bridge commutation loop) whose area is bounded (v0.5) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| H_rel | the sha256 of the bytes of the release image file `derived/quartzite/<program>/<variant>.bin`; the bench names it `H_rel` and the release record holds the same value in its field `H_img` | quartzite | [00_28_testing_and_the_bring_up_plan.md](quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md) |
| `Hydraulic` | the flownet kind: `flownet <n>: Hydraulic(medium: <m>, p_kind: .gauge \| .absolute)`, incompressible liquid flow | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `hyst` | store mode: hysteresis on a stored reading (quartzite 10.2) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| Hz, unit prefixes | Hz is cycles per second (`1kHz` is 1000 per second, so one tick every 1ms); prefixes: `p` = 1/1000000000000, `n` = 1/1000000000, `u` = 1/1000000 (micro, written `u` because ASCII has no mu), `m` = 1/1000, `k` = 1000, `M` = 1000000 | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |

## I

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `i` | `i<w>`: a two's complement signed integer of `w` bits (`i<0>` is unrepresentable) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `i` | port electrical field: the continuous current band | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| I2C, SPI | two board buses: I2C is two open-drain wires (`sda`, `scl`) shared by addressed parts; SPI is a clock, two data lines and a select per part | galena, cuprite | [7_19_complete_example.md](cuprite/7_19_complete_example.md) |
| IBIS | the I/O buffer model format used for signal-integrity analysis; IBIS-based checks are v1 | cuprite | [README.md](cuprite/README.md) |
| `icache` | the instruction cache in `cache: [icache, ..]`, turned on by the generated startup | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| ICD | interface control document: the agreed description of a board known only by its ports | cuprite | [7_2_system_scope.md](cuprite/7_2_system_scope.md) |
| `identify` | `lithos identify <subject>`: fits a model's coefficients to measured carries inside the row's declared valid box and writes the fit as a new carry (system identification); it is not a lookup, which is `lithos show <subject>` | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `identity` | board identity: `identity: strap([<pin>, ..], levels: [..]) \| otp(<part>, <field>, <value>) \| none(because: "..");` (cuprite 7.3, Board identity and net roles) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `identity` | `identity` of a part or board: the readable fact (an id register, strap pins, an OTP word) that startup compares with the `use` line under `startup.identity: check` (16.2); the identity check of a part profile (`identity CHIP_ID == 0xA0;`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `idle` | `idle: wfi \| loop \| sleep(<sleep-table mode>)`: what the core does when no context is ready (in `runtime { }`, 20.4) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `i_draw` | derived, read-only port field: the current the board's parts add up to in a power mode | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `if else match loop for while break continue return yield await try orelse catch defer errdefer exit unsafe` | control | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `ignore` | `ignore [<events>];` in a mode: events the mode declares it does not react to | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `ii` | initiation interval: cycles between accepted inputs; `latency` is input to output | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| image slot (also called a flash slot) | a region of flash that holds one firmware image (an image is the compiled program as bytes); not a connector slot (cuprite) and not an OTP key slot | quartzite | [s25_persistent_storage.md](quartzite/04_execution_model/s25_persistent_storage.md) |
| impact | `lithos impact`: list, without changing anything, the tests, rungs and ledger rows a change touches, and each `use` still bound to an older revision of its subject (decision Q195) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `impedance` | `.filler` field: `impedance: <band> @ <pressure>`, the filler's thermal impedance at a pressure | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| impl | galena: the hardware body that refines a `model` (refinement: lithos 3.6, Refinement) | galena | [6_4_model_and_impl.md](galena/6_4_model_and_impl.md) |
| impl | galena: the `impl <cell>` or `impl vendor "<sv module>"` clause on an `inst`, which selects one vendor impl | galena | [6_3_module_inst_state_protocols.md](galena/6_3_module_inst_state_protocols.md) |
| impl | galena: `impl vendor "<sv module>"`, which makes an existing SystemVerilog module the body, a counted assumption | galena | [6_4_model_and_impl.md](galena/6_4_model_and_impl.md) |
| impl | `impl_result`, the place-and-route result carry | all | [2_2_ownership_table.md](lithos/02_boundaries/2_2_ownership_table.md) |
| `implementation` | medium field: the pinned producer that evaluates the formulation | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `implies` | property-layer implication (rules, `require`, galena property blocks) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `in` | membership (`x in set`, `for i in 0..n`) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `incoherent` | `incoherent` on a snapshot group: hardware may change the members between their reads, so a refinement across them is refused (`Q41201 snapshot_incoherent_refinement`); on a region: it needs a cache-maintenance operation before a DMA lend | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `independency` | `.iso_gps(.independency)`: size and form toleranced independently (ISO 8015) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| inductor | a coil that stores energy in a magnetic field and resists a change of current; a switching regulator needs one; its value is in henries (`2.2uH`), and its saturation current (`i_sat`) is the current above which its inductance falls away | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `inertia` | dynamics parameter: the rotational inertia band, authored with `source` or a field of a named `MassProps` carry (`wheel_mass.inertia_zz`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `init` | power-up value of a `noreset` register; a `state` initializer is its reset value | quartzite, galena | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `inject` | `inject: [<faults>]` on a testpoint: the stimuli an injector at it can apply (E20) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `in_modes` | `in_modes: [<modes>]` on a sense chain: the power modes it may be read in (default `drive` and `brake`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `in_modes` | `in_modes [<modes>]` after `controlled_by`: the modes in which one port drives the shared speed | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `inout` | type qualifier: a parameter the callee both reads and writes | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `input` | `input <name>: <kind> from <subject>`: a plant input bound to a controller port (a port binding, not a carry) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `inrush` | port electrical field: the inrush current band over its window; the port's voltage is then split into `.during(steady)` and `.during(inrush)` | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `inspect` | view kind: the inspection plan (v0.5) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `inspectable` | check kind: a characteristic can be measured on the built part (v0.5) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `inst` | the only way to create hardware from a module | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `inst` | board entries of 7.3a | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| install backend | a backend inside the toolchain install (`host`, `target`; from v0.5 `galena`, `rig`): no `[engines]` line, its `engine_hash` the toolchain build hash | all | [10_2_magnetite.md](lithos/10_tools/10_2_magnetite.md) |
| `Instrument` | part kind word: a measuring instrument (v0.5) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| instrument, calibration row | hematite: an instrument is a measuring device entered as a part (`part g: Instrument { measures: .., u: .. }`, v0.5; the older word `Gauge` is retired); its calibration row records the calibration `source` and `expires:` | hematite | [HEMATITE_SPEC_part3.md](hematite/HEMATITE_SPEC_part3.md#16-cut) |
| intent, value, proof | the three roles of a carry: `intent`, an authored promise or obligation row (written by hand with a `source`, read by other products as given, and reading no `use`d carry | all | [2_1_model_in_one_page.md](lithos/02_boundaries/2_1_model_in_one_page.md) |
| `interface` | the `interface` pin of a galena design bound to the same cuprite net as a quartzite pin (CANON K4) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `interface` | the galena `interface` carry a board reads (port IO standards) and the `interface O = [..]` observables of a plant | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `interface` | contact field: `.dry(..)` or `.filler(..)`, the interface kind; the plant observables list of a hematite dynamics model, `interface O = [theta, omega, torque];` (hematite 15.6) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `interface` | the observables list of a plant (cuprite, hematite) (position: head; registered nov14, decision N14-S3) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `Interference` | fit kind: the shaft is always larger than the hole (`c_max <= 0mm`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| interrupt (ISR) | a hardware event that pauses the running code to run a short handler, the interrupt service routine | quartzite | [02_20_2_interrupt_handlers_and_vectors.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/02_20_2_interrupt_handlers_and_vectors.md) |
| `invariant` | quartzite: `invariant <expr>;` in a v0.5 controller `model`: a predicate every step must keep; galena: `invariant <name>: <expr>;` in a model: a predicate every step of the refinement must keep | quartzite, galena | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `io_standard` | `Interface` port fields: IO standard, output strength, port role | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `i_pulse` | port electrical field: the pulse current rating for a window (`0A..=40A for 10ms`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `irq` | `irq level` or `irq pulse` on an output port: the port is an interrupt line (exported in the `irq_lines` carry) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `iso_gps` | tolerancing standard word `.iso_gps(..)`: zones modelled after ISO GPS, with `.independency` or `.envelope` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `isolation` | (v0.5) isolation .mpu: the MPU fence of a restartable task; with no clause the task is unfenced | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| item | a declaration a keyword opens, such as a `fn`, a type, a port, a task or a `use`; the unit the grammar, documentation comments and directives attach to | all | [3_3_declaration_grammar.md](lithos/03_syntax/3_3_declaration_grammar.md) |
| IT grade | an ISO 286 tolerance grade (IT7 is tighter than IT10); a process row states the grade it holds | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#2-object-model) |
| `item` | hematite: the part number outside lithos (the PDM number of the part) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |

## J

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `johnson` | buckling method `.johnson`: the inelastic (short-column) buckling form | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| join | what `lithos check` does when it reads every product's carries and results and writes one `ledger`; not a database join or a thread join | all | [1_3_tour.md](lithos/01_overview/1_3_tour.md) |
| `Join` | junction kind: two or more branches merge into one node | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |

## K

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `kalman` | store mode: a Kalman filter state (`kalman(plant, Q: .., R: ..)`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| keepin | hematite: a keep-in volume on a skeleton (a part's authored set of datums, its named planes, axes and points | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#2-object-model) |
| `keepout` | `keepout <name>: Box { on, size, .. }`: a volume no part may enter (`keepin`: one parts must stay inside) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `keepouts` | `mech_intent` field read from hematite: boxes no part or access may enter (CANON K44) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `keeps_data` | `keeps_data` on an error flag: when the flag is set the byte in the data register is intact and a later one is lost (`ORE keeps_data`, 1.2) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| kelvin | cuprite pin role of the separate sense terminals of a four-terminal shunt; the Kelvin rule needs each CSA input path to end on such a pin or on a Kelvin tie | cuprite | [7_5_erc_obligations.md](cuprite/7_5_erc_obligations.md) |
| kernel | regolith, the shared base every language is built on (numbers, units, types, carries, obligations); not an operating-system kernel | all | [README.md](lithos/04_regolith/README.md) |
| kernel | regolith, the shared base every language is built on (the kernel `R` codes, the kernel `tir` module); not an operating-system or RTOS kernel: the task scheduler is quartzite's runtime (quartzite s20) | all | [README.md](lithos/04_regolith/README.md) |
| kernel | quartzite: the `kernel` language profile (v1), `#![profile(kernel)]`, which adds the C ABI `extern` with bindings and status conventions (firmware has the narrower contract form of quartzite 41.10a, v0 by decision N14-Q217) and replaces two port rules by its own, listing each as an `A`-assumption | quartzite | [00_27_budgets_variants_waivers_policy_the_build_rep.md](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |
| kernel | hematite: the CAD tool's geometry kernel, the producer that makes a part's `body`; hematite never runs one | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#13-geometry-kernel-stance-h-d2-h-d12) |
| keyword, reserved word | a keyword is a word the grammar gives a meaning, such as `task` or `fn`; a reserved word is one that can never be a name: the 14 global words (`and`, `or`, `not`, `in`, `before`, `after`, `implies`, `true`, `false`, `none`, `auto`, `use` | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| KiB | kibibyte, 1024 bytes; flash and SRAM sizes are given in KiB | quartzite | [00_27_budgets_variants_waivers_policy_the_build_rep.md](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |
| kicad_pcb | `layout: kicad_pcb(..)`: the KiCad board file the cuprite layout comparison reads, read-only | cuprite | [7_20_interchange.md](cuprite/7_20_interchange.md) |
| kick | to reload the watchdog's count to full before it reaches zero; a missed kick resets the chip | quartzite | [00_intro.md](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md) |
| kick carrier | quartzite: a watched task or handler whose every n-th release carries the watchdog kick when no tick exists (21.4) | quartzite | [04_21_4_watchdog.md](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/04_21_4_watchdog.md) |
| `kill_min` | `kill_min: p` in a `suite`: the least share of program mutants that a test or claim must kill (`kill_min: 100%`, 28) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| kind | a quantity kind, which tells apart quantities of one dimension (torque from energy); not the type-theory kind (the type of a type) | all | [4_3_units_dimensions_and_kinds.md](lithos/04_regolith/4_3_units_dimensions_and_kinds.md) |
| kind | a carry kind, a name listed in the carry registry | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| kind | the `kind` field of an `[adapters.<id>]` entry: `tool` (the default) or `lab_report` | all | [4_7_numeric_profile.md](lithos/04_regolith/4_7_numeric_profile.md) |
| `kv` | fluorite: valve flow coefficient, cubic metres per hour at 1 bar on reference water; a kind distinct from `cv` | fluorite | [FLUORITE_SPEC_part3.md](fluorite/FLUORITE_SPEC_part3.md) |

## L

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `l` | cylinder argument: the length along its axis | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `l` | `l:` argument of `natural(..)`: the characteristic length of the surface (N14-F77) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `ladder` | `requires: ladder [..]`: the fidelity ladder a release climbs, with its per-entry exceptions (N14-S7) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| lane | wave literals: one signal's row of cycle characters, the rows separated by `;` (3.2); galena also uses the word for the byte-enable lanes of a bus word (6.3) and for an instance index in the hierarchical name map, `lane[3].acc` (6.9) | galena | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| `latched` | `latched` on a snapshot group: the hardware latches the members together, so the group reads as one coherent value (17.2); in quartzite 20.6 also an event raised while a transition waits, held until it is taken | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `latency` | cycles from input to output; `ii` is the cycles between accepted inputs | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `latent` | a hidden world variable a test draws from a distribution (`latent vbat: V = uniform(3.0Vdc..=4.2Vdc);`); a scenario latent input `latent v: T = <process>;` (lithos 11.4) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `latent` | declares a latent (unobserved) scenario input with its process model | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `Latest<T>` | a port kind that holds the newest value only: a reader gets the last value written, and an `age` bound says how old it may be | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| lattice | an ordering in which some entries rank above others and some pairs may not compare | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| `layout` | quartzite: a packed bit-layout type, fields LSB first with explicit reserved `_` fields (`layout TempReg: u16 { _: u4, temp: i12 }`); galena: a packed bit-layout type, fields LSB first with explicit reserved `_` fields (`layout Flags: u32 { tripped: bool w1c, _: u31 }`); a regmap field's type | quartzite, galena | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `layout` | where the board's layout is: `layout: kicad_pcb(..)` or `layout: none` | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| leaf class | where a value under a proof comes from, decided by position and `origin`: `scope`, `spec`, `rechecked`, `sourced`, `measured`, `model`, `authored`, `waiver`, `premise`, `placeholder`; the input of the grade function | all | lithos 2.4.3 |
| `leak_allowed` | cuprite: on a rail or net, the leakage current a part may draw through it while unpowered (back-powering through a protection diode); a row checks it | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `leaves` | `leaves <fact>` in an `entry: via(..) { }` block: a state the bootloader leaves behind for the program (`leaves wdt armed(16ms)`, 16.2) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| LED | a light-emitting diode; the output of the classic first program; drops a roughly fixed forward voltage when lit, so a series resistor sets its current | quartzite | [00_intro.md](quartzite/01_core_language/s01_a_complete_program/00_intro.md) |
| ledger | the table `lithos check` computes of every claim with its outcome and grade; unsigned; rewritten by every check in the run cache; not the ledger store | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| ledger store (bench ledger) | the signed, append-only chain of bench results kept where `ledger_store` in `lithos.toml` names; read by `check`, written by the bench runner, advanced by `lithos sync` | testing | lithos 10.1, 11.6 |
| `legal` | the closed list of values a part-profile mode register may take (`mode via(R) legal [..]`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `len` | `conduct` argument: the conduction length (an upper bound for `bound: .lower`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `length` | pipe or passage field: the length band | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `length_group` | layout intent row: nets whose routed length stays under a bound (`length_group i2c1 { nets: [sda1, scl1], max: 100mm }`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `let` | immutable binding | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| level | test level: where a test runs, `sim`, `twin` or `bench` (see level (test)); always written "test level"; the `--level` flag keeps its name | all | [11_3_test_levels.md](lithos/11_testing/11_3_test_levels.md) |
| level | plain English elsewhere: a signal or voltage level, an interrupt trigger (`irq level`), logic depth (`levels`), a policy level (`off`, `report`, `error`), a liquid level, a debug lock level 1 or 2; none is the test sense | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md) |
| level (test) | where a test runs, one of `sim`, `twin`, `bench` (CANON K12); `proof` is not a test level: a compiler that closes a claim produces a proof, and `proof` appears as a retire level on a term; there is no field level | all | [11_3_test_levels.md](lithos/11_testing/11_3_test_levels.md) |
| `lib` | `lib "<archive>"` on an `extern` block: the linked static library | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `life` | the service-life axis of a boundary (`life: 0h..=80_000h source ".."`); ageing is a case axis over it, not a hidden margin | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `lifecycle` | `lifecycle { init = ..; reset_on [..] to ..; }` on a `static`: its initial value and reset events across mode entries and faults | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `limits` | worst-case extreme sizes in a view | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| linear | quartzite: a handle or `static` item with exactly one owner, moved, not copied, and consumed or returned, never dropped (a type word) | quartzite | [00_19_resources_handles_typestate_and_dma.md](quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md) |
| linear | the type spine: the `.linear()` conversion from a `dB` view to a ratio (`20dB.linear()`) | all | [3_5_type_spine.md](lithos/03_syntax/3_5_type_spine.md) |
| linear | the ordinary mathematical word: a fluorite `Valve` with `characteristic: .linear`, linear networks solved inline, and cuprite's inline linear and PWL DC analysis | cuprite, fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| literal | a value written directly in source, such as `0.5`, `3.3V`, `0x7000` or `"text"`; a decimal literal may not start with a leading zero (`007`) | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| `lithos`, `qz` | `lithos` is the workspace tool (`init`, `derive`, `check`, `test` need no hardware; `lithos bench` does); `qz` is the quartzite compiler that also builds and flashes (`qz build`, `qz flash`) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `lmc` | least material condition | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `load` | a mate path that carries force | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `load_case` | environment record; a load case inside it | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `load_factors` | bearing-life check key: the radial and axial load factors | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `load_path` | load and heat chains; conduction through a part's bulk | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| lock | the debug lock, `policy { debug: .locked }`: the chip refuses read-out through its debug port | quartzite | [s26_security.md](quartzite/04_execution_model/s26_security.md) |
| lock | the provisioning step `provision { lock: after bench }` that applies the debug lock (`Q08105 lock_step_missing` without it) | quartzite | [00_28_testing_and_the_bring_up_plan.md](quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md) |
| lock | `lithos.lock`, the lockfile that pins every input by hash, so a later build reads exactly the same inputs (like `uv.lock` or `package-lock.json`) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| lock | `lithos.lock.lck`, a lock file that keeps two `lithos` processes from writing at once | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| lock | the `lithos lock` verb, which pins a `derived` carry in `lithos.lock` (`M00109 lock_busy` when another process holds `lithos.lock.lck`) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| lock | `lock_hash:`, the release-record field holding the hash of the `locked` section of `lithos.lock` | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| lock | quartzite: the `lock x { }` statement, a critical section over `shared` state under the Stack Resource Policy; unrelated to `lithos.lock` | quartzite | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| lock | galena: a PLL is in lock when its output clock is stable at the set frequency; out of lock its clock is not usable, and no register of that domain resets while the clock is stopped | galena | [6_3_module_inst_state_protocols.md](galena/6_3_module_inst_state_protocols.md) |
| log | quartzite: in v0 a line a task prints with `tx.print` on a UART or SWO handle it owns; nothing is stored on the target and there are no levels (decision Q48); a ring log of records in flash has no form in v0 (decision Q659) | quartzite | [00_27_budgets_variants_waivers_policy_the_build_rep.md](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |
| loop | code that repeats; Blinky has none written, since its `run .. every` line repeats the task | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md#programming-words) |
| `lower` | `lower plant(<carry>#fit=<n>) as solver#(..)`: lowers a regolith discrete plant to a fabric solver; starts the lowering of a plant to a solver | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `lower` | `lower <arch> asm "..";` in a profile sequence: the assembly bundle a `window` or `no_other_store` sequence lowers to on that architecture (18); starts the lowering of a plant to a solver | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `lug` | a flat tab with a hole near its end, loaded by a pin; in hematite also the CSG primitive `lug(face:, hole:, toward:, w:, t:, e:)` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| lumped | fluorite: a network model in which each element is treated as one point with one value per quantity (one pressure and one temperature at each node), not a field along its length | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| `lumped` | fluorite: `lumped(<node>)`, the hypothesis that several parts attached at one node share one temperature; rows reading the node grade `assumed` | fluorite | [FLUORITE_SPEC_part3.md](fluorite/FLUORITE_SPEC_part3.md) |

## M

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `m` | load-case field: the moment vector | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `made_by` | datum or surface fact: `made_by: <process word>`, the process making the feature (sets its spread) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| magnetite | the package library inside the `lithos` CLI: package format, workspace manifest and hash pinning of data packages (material tables, part facets, policy packs) | all | [2_3_product_sheets.md](lithos/02_boundaries/2_3_product_sheets.md) |
| manifest | the root `lithos.toml` (`[workspace]` members and operator keys, `[dependencies]`), the workspace's list of packages that magnetite reads; a package directory has its own (`[package]`); not a shipping manifest | all | [10_2_magnetite.md](lithos/10_tools/10_2_magnetite.md) |
| mantissa | quartzite: the stored integer count of a scaled number, before its scale is applied; the value is the mantissa times the scale (a `pct<u16>` mantissa of 2500 is 25%) | quartzite | [8.1](quartzite/02_numerics_and_measurement/s08_scaled_numbers.md) |
| `map` | `map = \|counts\| ..`: the const-evaluable conversion from raw counts to the quantity | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `mapped(sequence)` | quartzite region capability: the region is readable only after the named startup sequence has run | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| margin | how far a value clears its limit; the unit differs by place: hematite's `margin` is a ratio, allowable / applied - 1, negative when the part fails (the older spelling `ms` is retired); the NPSH margin is a pressure (fluorite) | hematite, fluorite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#74-closed-forms-static-buckling-h-d68) |
| `margin` | the `dead_time margin` allowance | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `masked_by` | `masked_by(<field>)` on a `condition` member: the bit that can deassert the line while the condition holds; without it the member is `Q07110 fact_condition_masked_by_missing` | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| masked region | quartzite: a span of one function between a generated raise to a ceiling and the matching lower; opened by a `lock` body, a wide access, an `atomic` body, a `via(TEMP)` section or a generated critical section, and by nothing else; the raise masks what lies above the context's own level and at or below the ceiling and is absent where that is nothing (never in the two sections of a `hold`); the lower restores the state the raise found, except in the two sections of a `hold`, whose ceiling stays in force from its acquisition to its release while the holder waits inside its activation; a raise never unmasks (21.1) | quartzite | [21.1](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/01_21_1_locks/01_shared_x_is_touched_only_inside_lock_x_q34101_lo.md) |
| `mask_for` | `.mask_for(d)` after `on_storm`: the line, masked at the first arrival the arrival check refuses, is unmasked `d` later, once no other mask holds it; edges under the mask are dropped (21.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| masking | quartzite: the architecture fact naming how a lock ceiling is raised: `threshold` (a priority threshold register), `source_set` (enable bits of a set of sources) or `global` | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| `masks` | `masks <= <dur>` on a foreign function: the longest time it runs with interrupts masked (a `B_i` term) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `mask_source` | `on_fault mask_source`: the fault action that masks the event source at its peripheral or EXTI mask register, so it releases nothing until a reset re-arms it | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `mass` | check kind: the part or assembly mass band | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `mass_props` | exported carry: mass, centre and inertia | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `matches` | relation in an expectation: a captured trace equals a declared wave (`bus.wave matches Bno055.init.wave`) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| mate | hematite: a typed edge between one datum of each of two parts; both ends are datums, never faces (see datum, body, mate) | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#5-mate-graph-and-projections) |
| mate | cuprite: a connector-to-connector pairing, declared once in a `system`, whose pin correspondence is read from the connector family facets | cuprite | [7_2_system_scope.md](cuprite/7_2_system_scope.md) |
| `material` | `material <name>: Alloy \| Polymer \| Elastomer from <row> { .. }`: a narrowed material record (`Material@1`, CANON K39) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `max` | `max:` in a keep-out zone or an edge: the largest allowed extent (`zone { region: .., max: lid_gap.wc.lo, .. }`, `edge e: Break { max: .. }`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `max` | `max: n` in `restart(max: n within d, ..)` and `count(errs, max: n consecutive, ..)`: the number of restarts or errored releases at which the `then:` action runs | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `max_hil_debt` | the share of claims a release may leave at bench level | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| mate_frame | cuprite connector facet header field: the mating face's position and facing direction in footprint coordinates, used by the layout position check | cuprite | [7_3b_facet_files.md](cuprite/7_3b_facet_files.md) |
| `max_principal` | combined-stress criterion: the largest principal stress | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `max_rate` | `max_rate <rate>` on a source or a parameter: the largest event rate or rate of change | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| MCU | a microcontroller: one chip with a processor, flash, SRAM and peripherals; the part quartzite firmware runs on | quartzite | [00_0_goal_rules_key_ideas.md](quartzite/00_front/s00_goal_rules_key_ideas/00_0_goal_rules_key_ideas.md) |
| `mean_stress` | fatigue check key: the mean-stress correction (`.goodman`, `.gerber`, `.swt`, `.walker(..)`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `measured` | `timing: measured`: the posture with no static WCET; execution times come from on-target counters | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `measures` | meter field: what it reads, `.flow`, `.pressure` or `.temp` | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `measures` | instrument field: `measures: <quantity path>`, what the instrument reads | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `measure_timer` | quartzite: the counter of the `timing: measured` steps on a core with no cycle counter; claimed in test builds only (20.4) | quartzite | [01_tick_board_lptim1_at_1khz_in_sleep_stop2_states_.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/04_20_4_the_runtime_block_rule_14/01_tick_board_lptim1_at_1khz_in_sleep_stop2_states_.md) |
| `mech` | the board's mechanical block, exported as `board_mech` | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `mech_intent` | hematite: the carry (`MechIntent@1`, role value) stating what the mechanics asks of the board: outline, keep-outs, keep-ins, height zones, pollution degree, ingress class, altitude, mounts | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#5-mate-graph-and-projections) |
| mech_pads | cuprite connector facet header field: pad names that carry no net and are not compared with the layout | cuprite | [7_3b_facet_files.md](cuprite/7_3b_facet_files.md) |
| medium | fluorite: the substance a loop carries and its pinned property formulation (`medium x: Medium from std.media.water`); media is the plural; not a storage or display medium | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| `Medium` | the fluid type: `medium <m>: Medium from <alias> { formulation, implementation, valid [, composition] }`, a narrowed `std.media` row | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `mem` | a memory with `kind`, `read_latency`, `ports`, `read_during_write` | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `memmap` | addresses of regmaps on a bus | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| memory map | the datasheet table of address ranges, each naming the memory or peripheral at it | quartzite, galena | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `Meter` | element kind: an instrument in the line (`measures`, `accuracy`, `kind`, `dp`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `meters` | export builder: `<flownet>.meters()`, the `Instruments` carry of a flownet's meters | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `method` | check key: `method: <mode> + <mode> ..`, the closed-form failure modes the check evaluates | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| min_grade | the `[policy]` key naming the lowest grade a release admits for an inline claim row; default `assumed` | all | lithos 10.2, 4.6 |
| `min_serials` | release envelope key: the least number of fitted serials one release needs (CANON K17) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `mirrored` | `mirrored(complement)` after a state's type: the value is stored twice and checked on read | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `Mixer` | element kind: a junction mixing two streams of one medium | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| MMC | maximum material condition: a feature at the size where it holds the most material, the basis of a position bonus | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#0-conventions) |
| `mmc` | GD&T modifier: at maximum material condition | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| MNA | modified nodal analysis: the circuit-solving method behind cuprite's inline and SPICE checks | cuprite | [4_9_kernel_libraries.md](lithos/04_regolith/4_9_kernel_libraries.md) |
| mode | quartzite: a program mode, a named state of the whole program that says which tasks run (`mode main entry { }`) | quartzite | [20.6](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/06_20_6_program_modes.md#206-program-modes) |
| mode | quartzite: a store mode, a rule on a `static` binding that filters each write (`hyst(..)`, `debounce(..)`) | quartzite | [00_intro.md](quartzite/02_numerics_and_measurement/s10_comparison_bands_and_stateful_store_modes/00_intro.md) |
| mode | quartzite: a narrowing or arithmetic mode, `.sat`, `.round`, `.wrap`, `.check` or `.exact` in `x.to(u8, .sat)`, and `wrap` or `sat` as the mode of a `static` binding | quartzite | [00_intro.md](quartzite/01_core_language/s03_basic_types_void_noreturn_integers/00_intro.md) |
| mode | cuprite: a power mode (`power_mode`), a named operating state of the board that maps each part to a power state | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| mode, entry | quartzite: a mode is a named state of the whole program that says which tasks run in it (`mode <name> { .. }`); `entry` is what the program may assume at its first instruction, written in the board profile (`entry: via(..) { .. }`) | quartzite | [00_intro.md](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/00_intro.md) |
| `mode_exit` | `expires: on mode_exit`: a calibration relaxation ends when its mode is left (25.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `model` | quartzite: `model <name> side controller { .. }`: the controller model form (v0.5); galena: the cycle-level device model of a module (actions, guards, mapped state, 6.4); never synthesized | quartzite, galena | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `model` | a co-simulation model binding `model fw: renode(..);` (lithos 11.5) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `model_derived` | posture: a producer or compiler computed it; checkers re-run where they exist; includes every `identify` fit, every FEA result and every producer formal verdict without a rechecked certificate | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| `modes` | the `modes` of a program or a carried power-mode set (`entry`, `safe`, transitions; 20.6) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| modulation | the switching pattern of a cuprite `drive` power mode (`.svm`, `.spwm`, `.six_step`); a FET `dissipation` row lists the modulations its losses hold for | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| module | in quartzite, one source file: a file is a module, its name is its dotted path (`drivers/imu.qz` is `drivers.imu`), and there is no `module` keyword; in galena `module` is an item keyword for a hardware block | quartzite, galena, cuprite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `mounting_holes` | `mech { }` key: per mounting-hole part, `{ pos, d, plated }` | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| MPN | manufacturer part number: one orderable part | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| MPU | memory protection unit: hardware that limits which memory each context may touch; v0 runs every task at one privilege level with no MPU region model (decision Q46); MPU placements and mixed-criticality partitions are quartzite v0.5 | quartzite | [s26_security.md](quartzite/04_execution_model/s26_security.md) |
| `mpu` | program refinements of part regions on an MPU: `mpu: [name: region[..] { uncached }]` (24.1a) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `mutate` | `suite s { mutate: [limits, comparisons, constants], kill_min: p }`: program mutation, each mutant killed by a test or claim | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |

## N

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `.name` (leading dot) | one member of a fixed set of choices the context expects, such as `.disabled` among the values of a register field or `.round` among rounding modes; sets are declared `enum Name { .a, .b }` | all | [3_3_declaration_grammar.md](lithos/03_syntax/3_3_declaration_grammar.md) |
| `nat` | elaboration parameter kind: a natural number (zero allowed), with a finite `where` domain | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| near-miss word | a word blind readers wrote for a meaning that has another registered word; writing it where the registered word belongs is `R10212 keyword_near_miss`, whose message names the registered word | all | [keywords.md](lithos/03_syntax/keywords.md) |
| `natural` | `h: natural(<row>, l: <length>)`: a natural-convection film coefficient from a `std.films` row (N14-F77) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `needs` | the bring-up steps a step depends on (`step blink .. needs [panic_path] { }`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `needs_interrupts_masked` | a sequence variant: the steps run with interrupts masked (quartzite 18) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| net | one electrical connection, a wire on the schematic, with a declared set of member pins | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `net_class` | layout intent row: a class of nets with trace width, via current and plane ampacity limits (v0.5) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| net_tie | cuprite part class that joins two nets at one deliberate point: the `at` site of a `bond`, or a Kelvin tie of a shunt | cuprite | [7_7_reference_layer.md](cuprite/7_7_reference_layer.md) |
| netlist | the board's nets and which pins each connects, as the cuprite carry a program imports | cuprite | [7_17_carries.md](cuprite/7_17_carries.md) |
| `net_section_tension` | static mode: tension on the net section of a lug, `F / ((w - d) * t)` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| net type | how a net is driven: `push_pull` (driven high and low), `open_drain` (driven low only; needs a pull-up), `analog`, `strap`; inside a module also `inherited` (the net outside the port says it) | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `network_op` | the operating point of a fluorite flownet with a parallel list (`NetworkOp@1`): a carry the compiler requests with no source syntax and `lithos derive` writes; while it is absent the rows that read it are `unproved: missing_fact` (lithos 4.8; cuprite's `dc_op` is the same kind of carry) | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md) |
| `neutral` | `neutral: <v>` on a `from measure(..)` calibration source: the value the field holds while its source step runs; always written and inside the field's range, else `T50218 cal_plan_unsatisfiable` (notes `neutral_missing`, `neutral_out_of_range`) | quartzite | [s25_persistent_storage.md](quartzite/04_execution_model/s25_persistent_storage.md) |
| `never` | temporal operator: the property holds on no cycle (`never p` is `always not p`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `never_both` | an exclusivity claim over power states | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `next` | temporal operator: the property holds on the next cycle of the domain (also `g.next()` on a gray count) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `no_connect` | pins left unconnected | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `nodes` | the nodes a `thermally_isolated` waiver covers: it waives exactly the pairs of its listed nodes (`assumed(thermally_isolated, nodes: [..], ..)`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `no_other_store` | a timed sequence permits no other store inside its window | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| no_prover | the reason word of an obligation whose `proved_by` product or unit is not in the workspace and returned no proof: a report in plain `check`, refused at release unless `assume(no_prover, ..)` is sited on a row written `at assumed` (decision N14-L43) | all | lithos 4.6 |
| `node` | `node <name> { c, q, heat_gain }` in a thermal net: a lumped temperature node with capacitance, heat source and, in a cold net, the net's gain from the air | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| noise symbol | the name a `Band`'s affine form (the linear sum of named tolerance terms) gives one tolerance source (a toleranced dimension written `~ dist`), so a later rss or wc combination stays correlated with it | all | [4_4_affine_engine_and_two_bounds.md](lithos/04_regolith/4_4_affine_engine_and_two_bounds.md) |
| nominal | the point value of a toleranced quantity (`y.nominal`): `x0` with every source at nominal, the asymmetric shift included: the exact midpoint of the stated limits for a source written as limits (`.tol(lo, hi)`, an ISO class, an interval); `10mm +/- H7` is 10.0075mm, `10mm +/- h7` is 9.9925mm and `8mm.tol(-0.1mm, +0.0mm)` is 7.95mm; for a symmetric `+/-`, a percent and a plain constant it is the written value; a report value, never read by a proof (`R25413 nominal_in_proof`) | all | [3_4_quantities.md](lithos/03_syntax/3_4_quantities.md) |
| nonconformance | free text on a `bench_result` saying a serial does not meet its specification; the bench check then excludes that serial's evidence unless a counted `assume(..)` releases it | all | [11_6_bench_flow.md](lithos/11_testing/11_6_bench_flow.md) |
| `none` | the absent value of an optional `?T`, and the empty choice where a field takes `none` | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `noreset` | register without reset and its power-up value | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `noreturn` | the empty type: an expression of this type never completes (quartzite 3.0) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `norm` | distribution form `~ norm(<k>sigma)`: a centred normal clipped at the bound, `sigma = t / k` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `normal` | datum relation: `normal: <axis>`, the frame axis a plane faces along | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `normalize` | `normalize(..)` in an `entry: via(..) { }` block: the state startup puts back to a known value before `init` (16.2) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `not` | boolean negation of a `bool` (`not ready`); there is no prefix `!` on a `bool` | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `no_trap` | `no_trap fn`: a function proved to contain no panic site (`on_panic` is one) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `npsh_a` | rule function: net positive suction head available at a pump inlet (vapour pressure at the node's upper temperature) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| NPSH, cavitation | pump terms: the net positive suction head, the pressure margin at a pump inlet; the vapour bubbles that form and damage a pump when that margin is lost | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| `npsh_r` | rule function: net positive suction head the pump requires (`rule npsh: npsh_a(..) - p1.npsh_r >= 1.0m;`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |

## O

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `objective` | the ordered objective list of a profile search; the last entry is the total tie-break | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| obligation | a claim one product exports for another to prove (`proved_by`), or a registered check a compiler owes | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| `observe` | a bring-up step an operator observes and records (`step blink observe "LED blinks at 1 Hz" needs [..] { .. }`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `off` | `remask off assumed(..)`: the written choice that a masked `condition` member is never re-enabled (22.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| off-board part | cuprite: a part with `placement: .off_board` (a motor, a cable-mounted sensor): it has a facet and nets but no footprint on this board | cuprite | [7_3b_facet_files.md](cuprite/7_3b_facet_files.md) |
| `offset` | `offset: [ox, oy]` on a primitive: its in-plane offset from the anchor | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `on` | the module or inst domain (`on sys`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `on` | names the target a declaration sits on: a port on a connector, a progress claim on an observable, a module on a domain | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `on` | `on <bus> @ <addr>` in a sensor header: the bus and address a part sensor is reached on; starts a mode's transition item (`on .ev -> next;`, 20.6) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `onehot` | `enum E onehot { .. }`: a one-hot state encoding of the extracted machine (v0.5) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `on_error` | `on_error <policy>` on a run line: what an error escaping the task body does (`count(errs, max: 5 consecutive, then: ..)`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `one_shot` | premise reason: the event happens once per unit (a fuse, a one-time trip), so a test cannot repeat it (CANON K10) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `on_fault` | `on_fault <policy>` on a run line or the `watchdog` line: what a context's fault (panic, overrun) does | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `on_full` | `on_full <policy>` on an arrow buffer: what a full buffer does, one of `drop(count: x)`, `block`, `overwrite_oldest` | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `on_init_error` | `on_init_error <policy>`: what a failed init of a task's parts does (`degrade` leaves the task unstarted) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `on_invalid` | what a calibration block does when its stored copy fails its checksum | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `on_nonfinite` | `on_nonfinite to <value>`: what a `static` takes when a stored float becomes NaN or infinite | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `on_panic` | runtime check (a panic site), waiver, panic | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `on skeleton` | the part geometry bound to datums; an exact enclosure fragment | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `on_storm` | `on_storm .mask_for(d) \| .count \| .escalate` on a `source`: what happens to an arrival ahead of the schedule its declared `max_rate` allows; the vector's entry refuses it and masks the line (the arrival check, 21.3); no default: an external-edge source without it is `Q34712 storm_unhandled` | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `op` | the view-cell provenance tag, beside `est` and `meas`, for a value taken at a named operating point or state such as `at full`, not over the band (see provenance) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `open_drain` | `open_drain`: an open-drain output field of the `Interface` record (`false` drives the pin low, `true` releases it to the board pull-up); reserved, v1 | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| open obligation | an exported or keyworded row with no proof at level `report` in plain `check`: its prover is not in the workspace, or it returned `unproved: missing_evidence`; counted in `open_obligations` | all | lithos 10.1 |
| `open_drain` | net type: members only pull low and a pull-up sets the high level (`net sda1: open_drain { .. }`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `open_obligations` | the `lithos check` summary count of open obligations: exported or keyworded rows with no proof at level `report` in plain `check`: the prover is not in the workspace (`no_prover(..)`), or it returned `unproved: missing_evidence` for a test result not yet in the tree (lithos 10.1, Workspace check step 3) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| option bytes | chip configuration bits (boot source, read-out protection) set by a programmer and read at reset; a part whose fuses are an option word: cuprite 7.20a | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `option_bytes` | `boot { mode: option_bytes(..) -> .flash }`: boot selection by the MCU's option bytes | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `or` | boolean disjunction on `bool` operands only (`a or b`); there is no `\|\|` | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `order` | `order [..]` on a flags register: the order in which `for x in <flags>` visits the members, never bit order (6.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| orelse | `e orelse x` runs `x` when `e` is absent (`?T`); `x` is a value, a block or a jump such as `return` | quartzite | [00_23_errors_optionals_cleanup_panics.md](quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/00_23_errors_optionals_cleanup_panics.md) |
| `orientation` | material record key: the build orientation of an additive part, in place of `thickness` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| origin | `origin:` in a carry header: how the file came to exist (`derived`, `authored`, `measured`, `adopted`, `rebound`); not the posture of the value it holds | all | [4_8_carries.md](lithos/04_regolith/4_8_carries.md) |
| `or_of` | `or_of(F1, F2, ..)`: the set of status flags that one line or one enable bit combines (`enables or_of(..)`; a `level` output held asserted until every flag is read) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| OTP | one-time-programmable memory: a bit once written cannot be erased | quartzite | [s25_persistent_storage.md](quartzite/04_execution_model/s25_persistent_storage.md) |
| `otp` | a one-time-programmable identity source, `otp(<part>, <field>, <value>)` (cuprite 7.3) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `out` | port direction qualifier (`y: out bool`) (position: qualifier; registered nov14, decision N14-S3) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `out` | type qualifier: a parameter the callee writes and the caller reads back | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| outcome | what a check concludes of a claim, one of three: `proved`, `refuted(witness)` (shown false, with the counterexample) or `unproved: <what>`; each ledger row has one outcome and one grade | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| `output` | when a filter output is valid (`output(.end_of_release)`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| over | the quantifier clause of a claim (`over power_mode`): the claim must hold in every case of the axis | all | [3_4_quantities.md](lithos/03_syntax/3_4_quantities.md) |
| `overlap` | hematite: in a contact record, the sourced lower bound of the area the two faces share; required for `bound: .lower` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| overlay (test) | the bring-up plan's step bodies and test harness root, built and hashed on their own (`H_ovl`), loaded into RAM for a bench run and never part of the release image; `overlay: none` on a step means the release image ran alone | all | [00_28_testing_and_the_bring_up_plan.md](quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md) |
| `over mating` | `over`: the quantifier clause of a claim (`over power_mode`): the claim must hold in every case of the axis | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `.overrun` | the fault class a run raises when it uses more processor time than its `budget` (see `budget`); a run-time fault raised by the budget timer: under `timing: measured`, every target in v0, no build stage checks execution time | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `oversample` | samples averaged per reading | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `over silicon_rev` | `over`: the quantifier clause of a claim (`over power_mode`): the claim must hold in every case of the axis | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `owner` | `owner(r)` on a register or field: the peripheral resource whose handle a program must hold to touch it (17.1); `owner external("..")` on an `extern region` | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |

## P

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `p` | the pressure band of a medium state box | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `paced_by` | `paced_by <gen>` on a stream arrow: the generator that paces a stream whose sink raises no request (22) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `page_flip` | `page_flip` after `switch`: the calibration set is activated by switching to the newly written flash page (25) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `panic_sites` | quartzite: the `budget` key counting the runtime panic sites the image may keep (an `assert`, a `trap` store mode); `budget { panic_sites: 0 }` admits none, and a site over the count is `Q68201 panic_site_over_budget` (27) | quartzite | [00_27_budgets_variants_waivers_policy_the_build_rep.md](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |
| `parallel` | datum relation | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `parallelism` | GD&T zone key outside the v0 set: parsed and reported `unproved: zone_unsupported(parallelism)` (N14-H66) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `param` | `unmodelled` term kind: an uncertain model-parameter band | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `params` | galena: `params(<key>: <const expr>, ..)` after `impl vendor "<sv module>"` on a module or an `inst`: the wrapped SV module's elaboration parameters | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| parasitic | a resistance, capacitance or inductance that wires and pins have although nobody drew it; a check that needs one and lacks it is unproved, never given zero (`missing_parasitic`) | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `parity` | region capability: single-bit error detection (24.1a) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `part` | `part <name>: Solid { .. }` (or `: Instrument`): a part definition; `part <i> = <def> [in frame.<f>];` an instance | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| part package | the three files a bought I2C part needs before firmware can read it: the proto's cycle layer in a `.gln` file (galena syntax), the `.qzf` firmware facet and the `.cupp` electrical facet | quartzite, galena, cuprite | [01_12_1_what_a_sensor_is.md](quartzite/02_numerics_and_measurement/s12_sensors_and_measurement/01_12_1_what_a_sensor_is.md) |
| `part_temp` | cuprite: one obligation row per named part, `require part_temp <part>: <= <limit> [ref .pad \| ref .junction] source ".."` (spelled `temp_assumed` before decisions N14-C115 and N14-L346; 3.A): the temperature at which cuprite computes the part's dissipation per power mode (published as `bounds.heat`, with the board's `boundary.temp_amb` band as `bounds.ambient`); fluorite proves it with a `cool` row (`C53904 thermal_intent_refuted`) | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md#thermal-assumption) |
| `part_temp` | hematite: one obligation row per named part, `part_temp <part>: <lo>..=<hi> proved_by fluorite:<system> source ".."`: the temperature band the part was designed to | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#57-heat-paths-h-d39-h-d40-h-d41-h-d65) |
| passage | fluorite: the wetted length and flow area of an element, `passage: { length: .., area: .. }`, read by the surge laws; the older word `column` is retired | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| path | the address of a file, the folders from the top down to it, such as `derived/` and the files below it | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md#programming-words) |
| `paths` | hematite: on a mate, which analyses (stack, load, heat) may cross it | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `paths:` | hematite: the list on a mate naming which analyses cross the joint, any of `stack`, `load`, `heat` (the older key `carries:` is retired, `H52001 mate_paths_missing`) | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#52-paths-h-d34) |
| `pcb_intent` | the `pcb_intent { .. }` block of layout intent rows (`net_class`, `length_group`, `hot_loop`, `return_path`), proved by `layout_check` (v0.5) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `pct` | quartzite: the decimal percent alias family over scaled numbers; built widths are `pct<u8>` (one count is 1%, range 0%..=255%) and `pct<u16>` (one count is 0.01%, `100% = 10000`); an alias over the scaled-number family, not a second arithmetic, so a value of another scale beside it is `Q25505 fixed_scales_mixed` (write `.to`) and a bare number beside it is refused (`Q25512 pct_literal_unitless`) and a form not built is `Q25517 pct_form_not_built` | quartzite | [8.1](quartzite/02_numerics_and_measurement/s08_scaled_numbers.md) |
| `pe` | reference kind `pe`: the protective earth conductor | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `PendSV`, `spare(n)` | exception vectors only software raises; the dispatcher uses one per task level (`dispatch: [board.spare(0), ..]`) | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| `per` | `per <scope>` in a rule: what the rule quantifies over (each part, net, ..) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `per` | `per step` in a `converges` contract: the contract's gain is counted for each solver step (`converges bits(k) per step`, 15.6) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `periodic`, `armed` (tick) | quartzite tick policies: `periodic` enters the handler once per period; `armed` keeps a free-running count and arms one compare per pending deadline | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `polled`, `busy` (tick) | quartzite vectorless tick policies (v0.5): `polled` reads a free-running counter in each wait of a background context; `busy` runs the core's cycle-counted delay bundle; neither takes a vector or releases a task | quartzite | [20.4](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/04_20_4_the_runtime_block_rule_14/01_tick_board_lptim1_at_1khz_in_sleep_stop2_states_.md) |
| provisional record | a calibration region between a bench run's first write of it and its last `calibrate` step; the runner closes the run and then erases it (its whole `at` range, every copy, read back `invalid`) when the run ends, aborts or is submitted in that state, and a sheet that calibrates a region erases it in the `restore` step, wherever it is stored, and never restores it after the flash (decisions N14-L92, N14-L96) | all | [11_6_bench_flow.md](lithos/11_testing/11_6_bench_flow.md) |
| `profile_line` | GD&T zone key outside the v0 set: parsed and reported `unproved: zone_unsupported(profile_line)` (N14-H66) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `profile_surface` | GD&T zone key outside the v0 set: parsed and reported `unproved: zone_unsupported(profile_surface)` (N14-H66) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `pull` | a resistor or internal bias that holds a net at a level when nothing drives it (`pull: up`, `pull: down`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `time_source` | the part-facet statement that an object can be a time base, with its capabilities `counter(width: n)`, `period_irq`, `compare(k)`, `spin(resolution: r)`; a `tick:` entry is a linear claim of such an object | quartzite | [20.4](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/04_20_4_the_runtime_block_rule_14/01_tick_board_lptim1_at_1khz_in_sleep_stop2_states_.md) |
| floor (runtime ledger) | the items of the baseline image, each present only with a demander: vector table, trap, crt0, clock and pin steps, panic region, stack guard, reset-cause latch; printed in the ledger's `floor` row | quartzite | [20.0](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| peripheral | a block inside the chip, such as a timer or a UART, named by the datasheet (`tim6`, `usart1`) | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `perpendicular` | datum relation: `perpendicular: <datum>` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `perpendicularity` | GD&T zone: `perpendicularity: <t>`, the orientation tolerance to a datum | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `per_rev` | `per_rev <n>` on a `count` sensor: counts per revolution; the claim sets the reload to `per_rev - 1` | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `persist` | `persist(eeprom)` on a config group: the part keeps the fields across power cycles, so a field read before it is written needs `assume(persisted, ..)` (12.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| PFM | pulse-frequency modulation: a regulator's light-load burst mode | cuprite | [7_19_complete_example.md](cuprite/7_19_complete_example.md) |
| `p_gas` | tank field: the gas-cushion pressure band of a closed tank | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `phase_limit` | cuprite: the reserved name of the phase-current export, `require phase_limit: i_phase(<bridge>) <= <limit>`, the one source of phase current for the bridge rows and the motor port | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| pin | a chip leg | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| pin | to fix a version or hash so it cannot drift: the `[toolchain]` pin, a dependency pin, `lithos lock` | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| pin map | the cuprite carry `pin_map` (`PinMap`): which ball or pin each FPGA interface field and each MCU signal sits on, derived from the board's net memberships; galena generates its pin constraints from it and never takes a pin from anywhere else | quartzite, galena, cuprite | [7_6_interface_protos.md](cuprite/7_6_interface_protos.md) |
| `Pinned` | mate kind: a pin or shaft in a hole, free to rotate | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `pins` | the pin-number map of a port | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `Pipe` | element kind: a pipe run (`length`, `d_inner`, `roughness`, `rise`, `fittings`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `pipe` | a pipelined module (`latency`, `ii`, `depth`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `p_kind` | flownet field: whether pressures are `.gauge` (from `boundary.p_ref`) or `.absolute` | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `placed` | producer body request field: whether the STEP body comes placed in the assembly frame | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| placeholder | the waiver slug of a guessed value, `expr assumed(placeholder, because: "..", expires: "..")`: uncounted, needs no `source`, makes every reader grade `sketch`, refused at release | all | lithos 4.6, 1.7 |
| `placement` | facet header field: `.on_board` (default) or `.off_board` (a motor or fan on a lead: no pads, not exported) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| placement class | quartzite: what an item needs from the region it is placed in (`#[place(..)]`: retained, dma, fast, ..); the compiler picks a region that has it (24.1a) | quartzite | [s24_placement_memory_spaces_startup_the_stack_bound.md](quartzite/04_execution_model/s24_placement_memory_spaces_startup_the_stack_bound.md) |
| `Plane` | datum kind: a plane with a material side | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `plant` | the model of what the controller acts on | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `plate` | CSG primitive: `plate(on: P, size: [sx, sy], t: ..)`, a block with thickness `t` (its wall) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| PLL | a circuit that makes a faster clock from a slower one; its multiplier and divider are searched by galena, inline when the set of settings is finite and has a stated tie-break, else by a producer | galena | [6_7_clocks_resets_crossings.md](galena/6_7_clocks_resets_crossings.md) |
| `plug` | `<family>.plug(n)`: the plug half of a connector family with `n` positions | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `Point` | hematite: a point datum | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| polarity | which electrical level means active; a button wired to ground reads low when pressed (active low) | quartzite | [s05_logic_levels_polarity_pins_and_ports.md](quartzite/01_core_language/s05_logic_levels_polarity_pins_and_ports.md) |
| policy | a named set of checking rules a program or board takes (`std.policy`), changed one rule at a time; `..std.policy` (two dots, read as 'start from the standard set') copies the standard set, and the entries after it change one rule each | all | [00_27_budgets_variants_waivers_policy_the_build_rep.md](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |
| poll | read a pin on every run of a periodic task instead of waiting for an interrupt | quartzite | [00_intro.md](quartzite/01_core_language/s01_a_complete_program/00_intro.md) |
| `Polymer`, `Elastomer` | hematite material kinds beside `Alloy`: what the material record describes | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| port | in quartzite, a GPIO port: a group of pins read as `levels<N>` and written by named pin (5.1); state shared between contexts is a `shared` object, a `queue<T, N>`, an `event` or a `Latest<T>` view (12.5, 21.1); in cuprite, a connector's promise to what mates with it | quartzite, cuprite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `ports` | `ports [rw, ..]` on a `mem`: its port list and their access | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `pos` | datum relation: `pos: <axis> = <toleranced quantity> [basic]`, an absolute coordinate along a frame axis | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `pos` | state override `<valve>.pos`: a valve opening in one state | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `pos` | elaboration parameter kind: a positive integer (at least 1), with a finite `where` domain | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| pose | a rigid move (translation plus rotation) from one frame to another, `frame a from b by pose(t: .., r: ..)`; a toleranced pose feeds every stack that crosses it | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#3-identity-frames-skeleton-bodies) |
| position | syntax: the place in an expression where a kind of value is expected (`delta position`, `type position`); not a GD&T position (hematite) or a valve position (fluorite) | all | [3_4_quantities.md](lithos/03_syntax/3_4_quantities.md) |
| `positions` | valve field: `positions: { <state>: <fraction>, .. }`, the opening per state | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| posted (write) | a bus write the core considers done before the peripheral has applied it; a following read of the peripheral orders it | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| posture | not a security or safety posture: the kind of evidence behind a value (not its origin or provenance, next row): `proved`, `statistical(..)`, `simulated(..)`, `model_derived` (a model or formal engine computed it), `measured(..)` | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| posture | the kind of evidence behind a value | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| posture | in the compiler's AST listing, `posture wc` or `posture rss(3sigma)`: the evaluation a claim is written at (`at wc`, `at rss(3sigma)`; see wc, rss) | all | [3_4_quantities.md](lithos/03_syntax/3_4_quantities.md) |
| posture | cuprite: an ESD posture `{ contact, air }`, the plain-English ESD test condition a port is rated for; not an evidence kind | cuprite | [7_2_system_scope.md](cuprite/7_2_system_scope.md) |
| posture assumption, premise (A1a to A7) | a premise every firmware proof rests on (the fact layers, the hardware model, the toolchain, numeric equivalence, timing, the core count; quartzite s39) | all | [00_39_guarantees_and_assumptions.md](quartzite/07_systems_and_kernel/s39_guarantees_and_assumptions/00_39_guarantees_and_assumptions.md) |
| posture, origin, provenance, custody | four words, four things, each with its own row: posture is the evidence kind of a value and bounds its grade (see posture); origin says how a carry file came to exist; provenance is what a value cites | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| `pos_window` | datum relation: `pos_window: <axis> = <interval>`, the coordinate window a datum may bind in | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `pow` | the power call: `pow(x, n)` (integer literal), `pow(x, p/q)` (exact rational constant), `pow(x, g)` (band, run-time or pi-carrying exponent); `sqrt(x)` is `pow(x, 1/2)`, the odd root of a negative is `root(x, n)`; `^` is bitwise xor, never a power (decision N14-L400) | all | [4_3_units_dimensions_and_kinds.md](lithos/04_regolith/4_3_units_dimensions_and_kinds.md) |
| `power_mode` | a named operating state (`power_mode run { u2: run(..) }`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| power mode | a named operating state of the board (the 7.19 board has `run` and `sleep`) that maps each part to a power state; a claim written `over power_mode` must hold in every mode | quartzite, cuprite, fluorite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `p_ref` | `boundary` entry: the reference absolute pressure a gauge flownet's pressures are measured from | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `premise` | `retire: premise(<reason>)`: a term retired by a reason from the closed list (CANON K10), graded `assumed` | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| presence | quartzite: the four questions asked of a hardware thing, `exists`, `fitted`, `answering`, `ready`, cited by name (16.1a) | quartzite | [01_16_1_layers.md](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/01_16_1_layers.md) |
| `Pressed` | mate kind: an interference fit | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `pressure` | contact field: the contact pressure band (`pressure: <band> on <datum>`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| Probe | the proto of a cuprite `testpoint`: net, class, side | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| probe (test point) | a named point a test reads, on a board net or written by firmware | all | [00_28_testing_and_the_bring_up_plan.md](quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md) |
| `process` | part field: `process: any_of(..)`, the manufacturing processes, each a capability row | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| producer | a tool that computes a `derived` carry (a solver, a fitter, a vendor flow behind an adapter); first-party producers ship inside lithos | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| producer | a tool that computes a `derived` carry, never run by the compiler | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| product | one language of the family as the writer of carries (quartzite, galena, cuprite, hematite, fluorite): the `<product>` of a subject `product:subject` and of the paths `derived/<product>/..`, such as `derived/quartzite/blinky/default.bin` | all | [2_1_model_in_one_page.md](lithos/02_boundaries/2_1_model_in_one_page.md) |
| product | the ordinary sense: the thing a team builds and ships, as in "an existing product comes in one product at a time" (1.6) | all | [1_6_bringing_a_project_in.md](lithos/01_overview/1_6_bringing_a_project_in.md) |
| `product_form` | plate, bar or sheet | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| profile | a per-file strictness mode, `#![profile(bringup)]` | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| profile | the numeric profile, the regolith kernel's pinned numeric routines and their CI gate (the release-record field `numeric_profile:`) | all | [4_7_numeric_profile.md](lithos/04_regolith/4_7_numeric_profile.md) |
| profile (quartzite) | quartzite: the inner attribute `#![profile(bringup)]` at the head of a program, a named set of defaulted decisions (27.3a); this toolchain builds no profile and refuses the line as `qz: not built` (exit 3, no diagnostic code), so a program writes each decision itself, as `examples/blinky` does; a release build refuses a bringup program (`Q10002 bringup_at_release`) | quartzite | [27.3a](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |
| `program_stall` | `program_stall { erase: d_e, write: d_w } ..` on a flash `addrspace`: how long execution from that space stalls while a page is erased or a word is written (21.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `progress` | claim kind: an observable responds within a duration (CANON K34) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `Proof@1` | the carry kind of a proof: `proves` (the `expr_hash` of the obligation row or the `term_hash` of the term it answers), `inputs`, `outcome` (`proved`, `refuted(..)` or `unproved: <what>`), id `<prover>:<unit>.proof.<name>[.<keyword>.<arg>]` | all | [CANON.md](lithos/registry/CANON.md) |
| `property` | a `property` block holding `assert`, `assume` and `cover` (an `assume` outside one is `G20402 assume_in_impl`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `protected` | `protected(by: s)` on a field: it is written only through the unlock sequence `s`; a plain store is refused (17.1, 18) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| proto | one interface noun with electrical, cycle and driver layers, shared by cuprite, galena and quartzite | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| proved | posture: the kernel itself established this value (inline worst-case arithmetic or a certificate it rechecked) (lithos 2.4.3) | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| proved | outcome: the claim holds on the evidence the row lists; the outcome says nothing about how strong that evidence is (lithos 4.6) | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| proved | grade: the weakest thing under the row is kernel-established or a sourced guaranteed limit; no assumption, model, measurement or premise stands under it; the only grade that prints as bare `proved` (lithos 4.6) | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| proved | the `lithos check` summary count: rows whose outcome is `proved` and whose grade is `proved`; every other passing row counts under `graded` (decision Q678 keeps the label) (lithos 10.1) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| provenance | the `source` and `because` a value cites, and the `est` (estimated) and `meas` (from a pinned result carry: a bench entry, or for galena a place-and-route `impl_result`; the tag does not set the grade) tags of a view cell | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| prove, `proved_by`, `proves`, prover | to settle a claim with evidence: a `proof` carry that makes its row `proved` or `refuted(..)` | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| provisioning | writing a unit's boot bits, debug lock and boot-image protection; in v0 lithos locks no unit and boot bits are written by the vendor programmer, except those a `fixed` record taken `from fuses` holds, which are written with the image by `qz flash` and the bench `flash` step (quartzite 16.1); the provisioning tool is a v0.5 feature row (decision Q23); not CI runner provisioning | quartzite | [00_28_testing_and_the_bring_up_plan.md](quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md) |
| `pub` | makes an item visible outside its module; `pub use` re-exports | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `pull` | hematite: the pull (draw) axis of a cast or moulded part | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| pull-down | a resistor to ground that holds a net low while nothing drives it high | quartzite, cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `pull_down` | the configuration of unused pins (`unused pins: input pull_down;`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| pull-up | a resistor to a rail that holds a net high while nothing drives it low | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `pulse` | sensor kind: a timed echo pulse (`sensor rng: pulse board.pb4 echo(board.pb5) max 25ms`); `waits` | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `pulse` | `irq pulse`: the interrupt is a one-cycle pulse per event | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `Pump` | element kind: a pump (`curve`, `speed`, `shaft`, `inertia`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `pump_dynamics` | export builder: `pump_dynamics(<flownet>.<pump>)`, a pump's `Dynamics@1` carry | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `speed_sync` | the fluorite `Obligation@1` keyword (CANON K65): parallel pumps of one list driven from one port in the listed quartzite modes and by no other mode; one row per list, id `fluorite:<system>.speed_sync.<flownet>.<pump>`; pumps on one shaft write `coupling .common_shaft` and need no row | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `pure` | `pure fn`: a function with the empty effect set, checked; `const fn` is pure with constant arguments | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `push_pull` | net type: one active driver sets both levels | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| PWM, duty cycle | pulse-width modulation: a pin switched on and off at a fixed frequency; the duty cycle is the fraction of each period it is on, which sets the average power to a motor or LED | all | [00_19_resources_handles_typestate_and_dma.md](quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md) |

## Q

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `q` | quantile | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| quadrature encoder | a sensor on a shaft that gives two pulse trains a quarter period apart; their order gives the direction and their count the angle | quartzite, galena | [6_11_complete_program.md](galena/6_11_complete_program.md) |
| quantile | the value a stated share of outcomes falls below: `.q(99.87%)` is the level 99.87% of builds stay under | all | [4_4_affine_engine_and_two_bounds.md](lithos/04_regolith/4_4_affine_engine_and_two_bounds.md) |
| `.qzp` | the quartzite profile file (architecture and part profiles; fences tagged `qzp`): its profile-declaration words (quartzite 2.4) are heads registered with introducer `qzp` and stay names in `.qz` files | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |

## R

| row kind | one word of the closed `std.rows` set that heads an exported obligation (`require <row_kind> [<subject>]: ..`): `hard_fault`, `heartbeat`, `duty_max`, `phase_limit`, `progress`, `drive_limit`, `part_temp`, `dead_time`, `one_shot`, `loaded` (N14-L346) | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| Term | Definition | Product | Defined in |
|---|---|---|---|
| `r` | one-letter argument: the rotation of a `pose` (`r: rot_y(90deg)`), or a radius | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `r` | edge call `r(<band> [K/W] source ..)`: a sourced resistance edge between nodes (N14-F70) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `Ra` | `roughness: Ra(<quantity>)`: the arithmetic-mean surface roughness | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `radiate` | edge call `radiate(area, emissivity, view, to: boundary..)`: a radiation sink edge | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| rail | a supply-voltage net with exactly one source, such as 3V3 | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `rails` | how many counts at each end of the converter range are unusable; readings there are `Clipped` | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `ram` | `ram <n>` on an `extern` block: the RAM the foreign code uses | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `range` | the measuring range of a sensor (`range 0V..=60V`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `rangeability` | valve field: the ratio of the largest to the smallest controllable flow coefficient | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `rank by` | `rank by <expr>` in a `select`: orders the surviving candidates | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `rate` | `rate ..=f` on a channel: the highest rate at which the part produces new values, checked against the reader's `every` period (`Q34809 sensor_rate_below_reader`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `rated` | field of `dp` and `ua` records: the rated band at the `at` flow | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `rating` | element field: the pressure rating every wetted element is checked against | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `r_contact` | `.filler` field: the filler's contact resistance band | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `reaches` | test predicate: the run enters the named mode or exit (`expect launched: reaches(launch) within 3 resets;`, lithos 11.2) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `readback` | `readback true` on a config group: every `rw` field is read back and compared after the init writes (12.3); whether a part profile reads back what it writes (`readback true;`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `read_during_write` | read-during-write result: `.old`, `.new`, `.refused` | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `read_latency` | `read_latency <n>cycles` on a `mem`: the cycles from address to data; the one latency written by hand | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `readonly` | a foreign data symbol the object reads but never writes (41.10a) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `realization` | the realization form of a discrete filter (`realization(.df2t)`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| reason word | the word after `unproved:` naming what is missing, from the closed list of lithos 2.4.3; also the slug of the waiver that admits the row | all | lithos 2.4.3 |
| rebased | quartzite: an `Instant` carried across a tick rescale to the new tick epoch; every live `Instant` must be rebased (its `.rebase(..)` method) or dropped; unrelated to `lithos rebind` | quartzite | [00_13_time.md](quartzite/02_numerics_and_measurement/s13_time/00_13_time.md) |
| `rebind`, `rebound` | `lithos rebind`: keep a carry's values and re-check them against a recomputed request; the resulting carry's origin is `rebound` (the older verb `rebase` is retired; quartzite's `Instant.rebase(..)` method is unrelated) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| rebound | the origin of a carry whose request changed and whose old values were kept by `lithos rebind` (decision Q605; the quartzite sense of rebase is the next row) | all | [4_8_carries.md](lithos/04_regolith/4_8_carries.md) |
| `receptacle` | `<family>.receptacle(n)`: the receptacle half of a connector family with `n` positions | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| record body | a brace body of `key: value` entries, each ending with `,` (rule T2); the last entry of a one-line record may omit it | all | [3_1_principles.md](lithos/03_syntax/3_1_principles.md) |
| record, wire schema | the field layout of a carry kind as written to disk, versioned by its `@n` (`Proof@1`); a reader refuses a version it does not know | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| `recover` | `recover:` on a bus: how a hung bus is cleared after a warm reset or a stuck transaction (0.2 rule 21) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `reentrant` | `reentrant` on an `extern` block or function: it may be entered again while running | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `ref` | the converter's voltage reference | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `refines` | relation statements (CANON K34): implementation meets spec | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| reflectance sensor | a light emitter and a detector side by side; the detector's output changes with how much light the surface under it reflects, so a dark line reads differently from the floor; a line follower reads it as an ADC input | all | [3_7_per_language_idioms.md](lithos/03_syntax/3_7_per_language_idioms.md) |
| `ref .pad \| ref .junction` | what a cuprite `part_temp` limit refers to | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `refuted` | the outcome `refuted(witness)`: the claim was shown false, and the row carries the counterexample | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| `regime` | friction branch policy | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| region | quartzite: a named address range of a part with its capabilities (`fast`, `cacheable`, `retained(mode)`, `dma(controllers)`, `requires(c)`), declared in the part facts (24.1a) | quartzite | [s24_placement_memory_spaces_startup_the_stack_bound.md](quartzite/04_execution_model/s24_placement_memory_spaces_startup_the_stack_bound.md) |
| register | in a chip: a cell at a fixed address that controls or reports a peripheral | quartzite | [00_intro.md](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/00_intro.md) |
| register | galena: a storage element that holds one value between clock edges, what a `state` becomes | galena | [6_3_module_inst_state_protocols.md](galena/6_3_module_inst_state_protocols.md) |
| register | in a chip: a small memory cell at a fixed address that controls or reports a peripheral, read and written by firmware; in FPGA logic (galena): a storage element that holds one value from one clock edge to the next | quartzite, galena | [00_intro.md](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/00_intro.md) |
| registered | listed in a registry: a carry kind in the carry registry, or a code in the diagnostic registry; nothing to do with a hardware register | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| `regmap` | a soft block's register map (offsets only) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| regolith | the shared kernel under every lithos language: number model, unit table, type spine, obligation spine, carries and the diagnostic registry; it holds no domain data and ships no front end | all | [4_1_role_and_limits.md](lithos/04_regolith/4_1_role_and_limits.md) |
| regulator | a part that makes one rail from another; it is the rail's source | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `reinit_on_fault` | on a `shared` declaration: a reader sees the last whole value or the initializer after a writer's restart, never a torn one | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `relax` | a mode-scoped relaxation with a waiver | quartzite, galena | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| release | a release build or release record, what `lithos check --release` and `qz build --release` make (rows above) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| release | a task release: the moment a periodic task becomes ready to run, as in "release jitter" and "from release to finish"; in galena a release is a clock cycle (lithos 3.7); a context released in a mode is one that mode's `stops [..]` does not list (20.6) | quartzite | [00_intro.md](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md) |
| release | an output pin's inactive level: `p.release()` drives it, and `p.output(initial: false)` starts it there (quartzite 5.1) | quartzite | [s05_logic_levels_polarity_pins_and_ports.md](quartzite/01_core_language/s05_logic_levels_polarity_pins_and_ports.md) |
| release | a fault-edge event: `<site>.<value>.release`, the moment an injected fault ends, readable in a test's `expect` | all | [11_2_test_form.md](lithos/11_testing/11_2_test_form.md) |
| release build | a compiler build with `--release` (`qz build --release`, `gln build --release`): not an optimised build | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| release platform | the host platform whose `[engines]` lines carry the word `release` in `lithos.lock`, while none does the host the release job runs on; set and moved by `lithos update engine:<id> --release` | all | [CANON.md](lithos/registry/CANON.md) |
| release record | the record `lithos check --release` writes for one selector, as the carry `ledger@release=<selector>`: verdict `passed` or `refused(<lowest code>)`, plus the hashes and revisions it bound (`H_img` of the MCU image | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| release relation | quartzite: `variant release within(rel_eps)`: the release image refines the host build up to the named terms of `rel_eps`, the premises A1a to A7; the only authored relation in quartzite v0 (CANON K18) | quartzite | [s35_the_architecture_model_claims_over_the_context_g.md](quartzite/07_systems_and_kernel/s35_the_architecture_model_claims_over_the_context_g.md) |
| `release_sync` | reset release synchronized to a domain; `stretch n` holds reset n more cycles | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `reliability` | fatigue and bearing-life check key: the reliability modifier | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| relock | `lithos derive --relock <subject>` (re-pin): unlock, regenerate and re-pin a locked carry, printing the diff and asking for one confirmation per subject whose body changed; it never deletes | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `remask` | `remask <d>` on a `condition` member of a level source: the delay after a masking at which the generated step re-enables the member (22.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `replay` | a recorded capture replayed in place of a bench test (28); a `retire` row counted against `retire_waivers` | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| report (level) | a waivable diagnostic placed at level `report` (by `std.policy` or a policy line): printed and recorded in the build report, does not fail the build | all | [4_11_diagnostic_registry.md](lithos/04_regolith/4_11_diagnostic_registry.md) |
| request | the list of inputs (each a named carry with its digest) a producer was asked to compute a carry from, kept in the carry's `---request` section | all | [4_7_numeric_profile.md](lithos/04_regolith/4_7_numeric_profile.md) |
| require, claim | a named proposition (a statement that is either true or false; its condition is the predicate, such as `r.wc.hi <= 10.2kohm`, `.hi` the upper end of its worst-case band, lithos 3.4) the compiler must settle | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| `requires` | quartzite: the `requires:` key of a `variant`, the tests and steps a release needs (`requires: tests [..]`) | all | [00_27_budgets_variants_waivers_policy_the_build_rep.md](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |
| `requires` | cuprite: a sequencing requirement in a part facet (`requires vddio not_before vdd`) | all | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `requires` | fluorite: the `requires:` list of an element, the fields it must be given (`requires: [ua, area, fouling]`) | all | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| `requires` | not `require`, the proposition keyword | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| `reset_after` | `panic: reset_after(blackbox)`: record the black box, then reset the system (system-wide) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| reset (cold, warm) | cold reset: power was off, so SRAM holds garbage; warm reset: the chip restarts with power still on (a watchdog or software reset), so SRAM may still hold values | quartzite | [00_intro.md](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/00_intro.md) |
| `reset_group` | resets with one root source | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `reset_on` | quartzite: `reset_on [<events>] to <value>`: the events after which a `state` is reset; galena: a field reset by an event (`reset_on <wd>.trip`) | quartzite, galena | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `resets` | `resets <what>` in a profile sequence or entry fact: the step puts the named part, peripheral or core back to its reset state, so startup treats what follows as unconfigured (16.2, 18) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `reset_sync` | std crossing primitive: synchronizes the release of a reset into a domain | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `reset_system` | fault policy: reset the whole chip (the way to make every actuator safe on a fault the system survives) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `residual` | `residual <lambda>` on an `anytime fn`: a pure function from the solver state to a non-negative quantity, required when there is no `converges` clause (15.6); in a `calibrate { }` block, the band left after calibration (12.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `residuals_closed_except` | leftover terms a release accepts | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `residuals_open` | release record field `{bench: n, identify: n, twin: n, premises: n}`: the open `unmodelled` terms, by `retire:` level, of every release relation the selector reads | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| resistor, ohm | a part that resists current; by Ohm's law the voltage across it is its resistance times the current through it (V = I x R); resistance is in ohms | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| resolution | an obligation's outcome: every obligation resolves to exactly one of three outcomes: `proved`, `refuted(witness)` or `unproved: <what>` (see witness) | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| resolution | name resolution: every name a reference uses exists (check 3 of lithos 2.4.6; the kernel `tir` module) | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| `rest` | the board's remaining heat: `bounds.board_heat[<mode>]` less the alias's rows (lower value 0, upper value `board_heat.hi` less the rows' `heat.hi`); a cuprite part named `rest` is written `<alias>[rest]` | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `rest_at` | fluorite: `rest_at(<node>)`, the hypothesis that a board's unlisted heat (`<alias>.rest`) enters the net at a node none of its parts is attached at; rows of the alias grade `assumed` | fluorite | [FLUORITE_SPEC_part3.md](fluorite/FLUORITE_SPEC_part3.md) |
| restart | the watchdog: a chip reset by the watchdog is called a reset, and reloading the watchdog in time is called kicking it | quartzite | [00_intro.md](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md) |
| restart | supervision: `restart(max: ..)` re-runs a failed task from its start | quartzite | [00_intro.md](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md) |
| `restore` (bench step kind) | a bench step that returns the unit to factory state; it erases stored data (calibration, logs), so it is not an undo; the misreading "restore a backup" is wrong | all | [11_6_bench_flow.md](lithos/11_testing/11_6_bench_flow.md) |
| `resumes` | `resumes(clock: c)` in a sleep-mode row: the clock the core runs from on wake; when it is not the run-time tree the generated wake path re-applies the clock solve (21.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `retained(mode)` | quartzite region capability: the region keeps its contents in the named sleep mode | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `retire` | the level at which an unmodelled term closes (`retire: twin`) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `rev` | the board revision label | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `rev` | the revision string of an `item:` or `drawing:` field | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| reviewed edit | an edit another person reads before it is committed; review is the control for some edits (a `[toolchain]` change, a renewed waiver, a key's `valid` window, an operator signing key named in the manifest) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| revision | a board's rev letter, the subject's own revision (`@c` in `cuprite:sensor_board@c.pin_map`; rev b, rev c, rev d in tour steps 6 and 7; carry row) | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| revision | the version-control commit a build came from (VCS revision row) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `rfs` | GD&T modifier: regardless of feature size | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `rise` | pressure rise across a pump | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `rise_time` | on a net, the 30%-70% transition time of its pull-up supply (the I2C definition, 0.8473 RC, with R the pull-up resistance and C the bus capacitance) | cuprite | [7_5_erc_obligations.md](cuprite/7_5_erc_obligations.md) |
| `ro` | regmap access word: the field is read-only to software and written by logic | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `ro` | register field access after the field type: read-only (`CHIP_ID: u8 ro`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `role` | `value \| intent \| proof` of a carry | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `rollback` | the quartzite `Slots` key naming the anti-rollback counter in OTP or protected flash, advanced when an app image is confirmed; it prevents a rollback, and the revert itself is the mode `reverting` and the event `.revert_req` | quartzite | [s25_persistent_storage.md](quartzite/04_execution_model/s25_persistent_storage.md) |
| `Rolling` | mate kind: a rolling-element bearing joint (v0.5) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `rot_x` | frame pose rotation about the x axis, `rot_x(<angle>)` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `rot_y` | frame pose rotation about the y axis, `rot_y(<angle>)` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `rot_z` | frame pose rotation about the z axis, `rot_z(<angle>)` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `roughness` | Ra of a contact face | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `roughness` | pipe field: the wall roughness band read by the friction correlation | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `.round` | `.round`: round-to-nearest mode of `.div(.., .round, to: T)` | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `rounding` | the rounding mode of a fixed-point filter (`rounding(.trunc)`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| route | hematite: `route r: <cable> { through: [..] };`, a cable path through datums, keepins and keepouts | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#2-object-model) |
| route | cuprite: a `route` line in a `harness`, joining one cable conductor to a port role at each end | cuprite | [7_2_system_scope.md](cuprite/7_2_system_scope.md) |
| route | quartzite: hardware-wired flow (DMA, triggers, routes), such as `board.tim1.trgo -> board.adc1.trigger;`; a timer event used this way is a route source | quartzite | [00_0_goal_rules_key_ideas.md](quartzite/00_front/s00_goal_rules_key_ideas/00_0_goal_rules_key_ideas.md) |
| route | quartzite: fault routing, every fault class a context can raise going to the one place that handles it | quartzite | [00_intro.md](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md) |
| route | PCB trace routing: not planned; cuprite never places or routes | cuprite | [7_14_pcb_intent_layout.md](cuprite/7_14_pcb_intent_layout.md) |
| rows body | a brace body in which every `name: ..` line is a statement ending with `;`: galena `regmap` and `memmap`, fluorite `demand`, the hematite `body:` line (rule T3, `R10211 terminator_mismatch`) | all | [3_1_principles.md](lithos/03_syntax/3_1_principles.md) |
| RTA | response-time analysis: the worst-case time from a context's release to its end, computed from budgets, periods and blocking (quartzite 21.3) | quartzite | [quartzite s21](quartzite/04_execution_model/) |
| RTOS | real-time operating system: a C task scheduler with priorities, queues and mutexes; quartzite has none, its runtime schedules the tasks | quartzite | [00_19_resources_handles_typestate_and_dma.md](quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md) |
| `rule` | an implementation-side physics limit inside a flownet | fluorite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `rule` | `rule <name> { .. }` in a rule pack: an organisation or process rule in the obligation grammar (needs pass and fail fixtures); a rule of a design-rule pack (`rule name per part(..) { }`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `rules` | the single-domain temporal properties of a proto's cycle layer (`rules { always .. implies stable(fwd); }`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| Rule T | quartzite: the four conditions (named, present, exclusive, reported) under which generated code may use a hardware resource (20.0) | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| run | the line that declares a task and how it runs: `run monitor(batt, batt_mv, board.buzzer) every 1s budget 3ms frame 128B;` (the tour's line, 1.3) starts `monitor` once a second | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| run cache | `.lithos/run/`: where `lithos check` writes product-published carries, `request` records, proofs and the workspace ledger; rebuilt by every run in the staging directory `.lithos/run.next.<pid>/` and replaced whole when the rounds end; ignored by git; never an input of a `check`, and the input of the verbs that follow one (`<prod> build`, `lithos test`, `why`, `view`, `lock`, `identify`, `vary`, `diff --with`; absent or old is `M00126 run_cache_absent_or_old`) | all | lithos 10.1 |
| leaf_grades | the per-field grade and cause an inline-derived carry records, so a reader of one field counts it as one leaf | all | lithos 4.8, 2.4.3 |
| capture (bench step) | a bench step that records a trace for `lithos identify` or a calibration source and judges nothing | all | lithos 11.6 |
| rung | one position of the fidelity ladder: a (level, backend) pair (`sim/host`, `twin/target(<mcu>)`, `bench/<article>`; lithos 11.3; `lithos check --ladder`). "Across a rung" is the step between two adjacent positions, which a refinement relation covers (CANON K18; `R26322 progress_missing`, `R26325 claim_not_transferable`), and "the averaged rung" is the plant model a position runs (cuprite 7.13); a bring-up check is a `step` (was `rung`, lithos 3.A) and a runtime service is a service (quartzite 20.0) | all | [00_28_testing_and_the_bring_up_plan.md](quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md) |
| `runs` | in a test header: the levels a test runs at; `for` names the subject | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `runtime` | the hardware the generated code may consume | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| runtime services | quartzite: the price list of generated services (time base, task levels, monitor, supervision, restart, extras), numbered by usual order of need; each is entered only by a construct or a named policy entry, never changes the meaning of constructs that do not demand it, writes no statement of its own into a program-written function, where it can change only the raise and lower of a masked region, the lock of a register that holds an `enables` field a generated mask can hold (its body included) and (v0.5) the fence steps around a generated operation in a fenced body (20.0 rule 1; CANON K80 clause 3, decisions N14-L89, N14-L97, N14-L100), and adds rows and costs the response-time table charges (20.0); prose only, never a keyword (was "runtime ladder") | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| runtime ledger | quartzite: the build-report table of every hardware resource generated code uses, with its demander and its cost (27.4a); a resource outside it is `Q84420 runtime_ledger_escape` | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| `rw` | regmap access word: the field is read and written by software (an input to logic) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `rw` | register field or address-space access: read-write (`access: rw`, `bool rw`); register field access after the field type: read-write (`ENABLE: bool rw`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `rwx` | region capability: read, write and execute (24.1a) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `rx` | region capability: read and execute (24.1a) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |

## S

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `safe` | `mode <name> safe`: the mode an escalation `then: safe_state` enters; at most one | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `safe` | trailing clause on a net whose load must hold its off level before firmware runs (`safe(off: low)`); a net cuprite makes a `safe` load by derivation (cuprite 7.3) is exported with `safe(off: <level>)`, none written; quartzite reads the level, written or derived, as the safe state of each actuator on the net (GLOSSARY `actuator`; quartzite 16.2 (d), 23.3); an actuator whose net has neither is `Q07103 fact_pin_safe_missing` under `std.policy` | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `safe_state` | escalation that stops the task for good: no longer watches it, takes the transition into the program's `safe` mode where one is declared (20.6), and writes no actuator (23.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `samples` | the count unit of a calibration window (`>= 64 samples`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `.sat` | `sat`: store-mode slot words | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `sat` | store-mode slot words | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `sat` | store mode: the stored value saturates at its range | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `save_in_isr` | `fpu: save_in_isr(true)`: interrupt handlers save FPU context and may use the FPU | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| scale | quartzite: the factor a stored count (the mantissa) is multiplied by to give the value: 2^-f for `fixed<iN, frac: f>`, 10^-k for `fixed<.., dec: k>`, 10^-4 for `pct<u16>`; an intermediate may carry any exact positive rational scale and reaches a type only through `.to(T, <rounding>)` | quartzite | [8.1](quartzite/02_numerics_and_measurement/s08_scaled_numbers.md) |
| scope | the region of source where a name is visible: an item's module, its imports and the std prelude; a name that resolves in none of them is `R20201 name_unresolved` | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| scratch clone | a second, throwaway clone of the repository, so that a checkout, sync, relock or `[toolchain]` edit never touches the working tree; the inheriting procedure uses one for the checkout of a record's `vcs_revision` and one for a toolchain edit | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| seal | `lithos seal`: sign a custody record vouching for a hand-written or measured carry, naming its hash, who, why and an expiry; not encryption (a sealed carry is committed in plain text), not a review or an approval, not a lock | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `search` | declares a profile search (the clock-tree solve) and its objective order | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `secret` | type qualifier: a value that must not reach an observable output and never comes from a source literal (quartzite 26) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `section` | view kind: a section through the assembly | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `sections` | the second-order section count of a filter (`sections(derived)`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `seed` | the scenario random seed: a test's own `seed` wins over the suite's, then `--seed` (11.2); the random seed line of a test body | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `select` | the one query declaration, `select <name> = <set> where <pred> [rank by <expr>] [from <carry>] [explain];`, binding the candidates that survive | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| selector | the name a release record is filed under: a `release` variant name, or `<default>` for a program with none (decision Q466 keeps the word) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `self` | `frame.self`: the root frame of a file-scope part definition, bound to an instance's `in frame.<f>` (hematite 2.1) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `self_hash` | the hash a carry stores of its own content: the whole file except `notes`, with the field itself replaced by a fixed token; waivers bind to it | all | [4_8_carries.md](lithos/04_regolith/4_8_carries.md) |
| `sense_chain` | `sense_chain <name>: <Quantity> { stage .. }`: a measurement chain from the physical quantity to the ADC, exported as `SenseChain@1` | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| sensor | quartzite: a declaration that turns a hardware channel (an ADC channel, a part on a bus, a capture or a pulse) into a typed reading with its static error bound in its type (`sensor batt: adc board.adc1.ch(1) ref .. { divider; map }`) | quartzite | [01_12_1_what_a_sensor_is.md](quartzite/02_numerics_and_measurement/s12_sensors_and_measurement/01_12_1_what_a_sensor_is.md) |
| `sequence` | protected and timed register sequences (quartzite 18) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `sequence` | authored rail order (`sequence a before b`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| serial, lot, end of line (EOL) | a unit's identity on a bench result (a unit id, never the UART); a free grouping string; the bench sheet restricted to `eol` steps, run per serial at the end of the production line (EOL never means end of life in this specification | all | [11_6_bench_flow.md](lithos/11_testing/11_6_bench_flow.md) |
| `serials: unverified` | the release record field saying no per-unit provisioning record exists in v0: the record never claims that any built unit carries this release; it does not mean serial numbers failed a check | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `series` | `series <net> -> <part> -> .. -> <net>;`: a v0.5 line placing two-terminal parts in a chain, expanding to named nets | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `setting` | a configurable driver or CSA setting and its source (`strap`, `register`, `fixed`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `settle` | `settle <d>` on a rail, a part or a sequence step: the time that must pass before the next access; startup and the generated transactions insert it (16.2) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `sf` | `basquin` argument: the fatigue strength coefficient band | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `shaft` | the shaft datum of a fit; `hole` is the other | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `shaft` | pump field: `shaft: <subject>.<port>`, the cuprite drive port turning the pump | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| shape grammar | the shared closed PEG of grammar.ebnf.md: it fixes tokens, brackets, separators, operators and precedence; the words come from the keyword registry | all | [grammar.ebnf.md](lithos/03_syntax/grammar.ebnf.md) |
| `shape_tol` | producer body request field: the shape tolerance a STEP body is read at | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `share` | `share .equal coupling .common_shaft \| controlled_by ..`: parallel pumps sharing the flow equally | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `shared` | a top-level object several contexts may touch; every access is inside `lock x { }` or a one-call method (`x.read()`, `x.write(v)`), and a context reaches it only as a `shared T` parameter (19.1, 21.1); galena: a single-writer register | quartzite, galena | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `shear_out` | static mode: shear-out of a lug between its hole and edge | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `shield` | `shield <name> { .. }`: a cable or enclosure shield and the reference it bonds to | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| SI base units, rad | the bases a dimension is built from: m, kg, s, A, K, mol, cd, plus rad as the angle base, so `Hz` and `rad/s` differ by an angle exponent | all | [4_3_units_dimensions_and_kinds.md](lithos/04_regolith/4_3_units_dimensions_and_kinds.md) |
| `side` | which half of a controller/plant pair this unit is: `side controller` or `side plant`; not a clock domain | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| sidecar | a generated file beside each source file, the `.view` gutter: one line per value, `<path> \| <value> \| <est, meas or op> \| <row id>`, written only by `lithos view` | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| `side controller \| plant` | side clause on a module with a model | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `sides` | `Exchanger2` field: `sides: { hot: <flownet>, cold: <flownet> }`, the two flownets it joins | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| sigma, k sigma | sigma is a standard deviation, the usual spread of a value; `3sigma` is three of them, and `norm(3sigma)` says the written tolerance spans three standard deviations | all | [4_4_affine_engine_and_two_bounds.md](lithos/04_regolith/4_4_affine_engine_and_two_bounds.md) |
| `sim` | `sim`: the three test levels: `sim` (a simulation on the host or a host-side simulator; in galena the implementation, while the galena model on the host is `twin(model)`, galena 6.9), `twin` (the design run on a faithful stand-in), `bench` (the real hardware measured); `proof` is a retire level, not a test level | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `simulated(..)` | posture: simulator verdict over a bounded run set, a producer simulation, or bounded model checking to depth `k` | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| sink | fluorite: the `demand` row `sink:`, the `boundary` temperature that takes the removed heat; not a heatsink part | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| sink | cuprite: the power role of a USB-C port that takes power (`Usb.C.sink`) | cuprite | [7_2_system_scope.md](cuprite/7_2_system_scope.md) |
| `sink_capacity` | fluorite: the capacity rate (mass flow times specific heat, `[W/K]`) of the stream a rejecting exchanger gives its heat to; a small one limits the rejection whatever the `ua` | fluorite | [FLUORITE_SPEC_part3.md](fluorite/FLUORITE_SPEC_part3.md) |
| `sink_polarity` | note of `C53702 regen_latency`: the set branch of the brake clamp drives a channel whose main output is not the net of role `brake_sink` (decision N14-C28) | cuprite | [7_18_diagnostics.md](cuprite/7_18_diagnostics.md) |
| `sinks` | fluorite: further sink temperatures in `boundary` (facility water, a chiller outlet); `temp_amb` stays the air around the system | fluorite | [FLUORITE_SPEC_part3.md](fluorite/FLUORITE_SPEC_part3.md) |
| `size` | `size`: nominal valve size, read by the valve Reynolds-number check; see fluorite 3.2 | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `size` | fatigue check key: the size modifier band; also a primitive's or edge's size field | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `sizing` | pump field: `sizing: { head, flow }`, a bounded duty point (a nominal curve alone is refused) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| skeleton | hematite: the datums of one part and the relations between them; `on skeleton` places a body by those datums, not by free coordinates | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md) |
| `sketch` | grade: the grade of a design not finished yet: an interval written as a hematite datum relation (`dist(a): 8mm..=12mm`; a tolerance there is written `+/-` or `.tol(..)`, and an interval in any other position is an ordinary band, never a sketch), a `Supply` with no part behind it, a pump `sizing:`, a value written `assumed(placeholder, ..)` (Waivers, Placeholders); also a `generic.<class>` part with no facet or adopted `part_pick` ([cuprite 7.12](cuprite/7_12_netlist_demand_select.md)), an unresolved `select` and an `auto` budget number (quartzite s27) | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| `skip` | `skip assumed(..)`: a counted waiver not to run a test | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `sleep` | `idle: sleep(<sleep-table mode>)`: idle in that mode of the part's sleep table | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `Sliding` | mate kind: a sliding fit along an axis | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `slope` | fluorite: the largest change of a tabulated property per kelvin; what makes a `table(..)` medium usable | fluorite | [FLUORITE_SPEC_part3.md](fluorite/FLUORITE_SPEC_part3.md) |
| slot | cuprite: a named bundle of ports with one mate, a backplane or mezzanine slot (`slot s1 { j_pwr, j_can, j_id }`) | cuprite | [7_2_system_scope.md](cuprite/7_2_system_scope.md) |
| slot | a flash region that holds one firmware image (`board.image.app`) | quartzite | [s25_persistent_storage.md](quartzite/04_execution_model/s25_persistent_storage.md) |
| slot | a one-time-programmable key location (`anchor: board.otp.root_key`) | quartzite | [s25_persistent_storage.md](quartzite/04_execution_model/s25_persistent_storage.md) |
| slot | other uses, each settled by its sentence: `any_of(set)` places one package-compatible slot (cuprite 7.12); a slot machined in a part, the lug's `slot_r` and `slot_l` faces of the `slot_gap` stack (hematite 4.5) | cuprite, hematite | [4_4_affine_engine_and_two_bounds.md](lithos/04_regolith/4_4_affine_engine_and_two_bounds.md) |
| slug | a diagnostic code's unique `snake_case` name, printed after the number (`R25201 dimensionless_literal`); the stable name a waiver writes (`assumed(slug, ..)`), never the number | all | [4_11_diagnostic_registry.md](lithos/04_regolith/4_11_diagnostic_registry.md) |
| soft float | floating-point arithmetic done in software on a chip without a float unit; slow and large | quartzite | [00_27_budgets_variants_waivers_policy_the_build_rep.md](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |
| `softfloat` | quartzite: the `budget` key bounding calls to software floating-point routines; `softfloat: 0` admits none, checked at stage 3 on typed float operations and at stage 8 on the linked image (the `helpers` check restricted to the float routines, `Q88103 helper_call_unbudgeted`) (27) | quartzite | [00_27_budgets_variants_waivers_policy_the_build_rep.md](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |
| `Solid` | a solid part; a measuring part (v0.5) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| solver | a program that computes a result by search or numerical method (a Newton or transient iteration, a prover, an optimiser); the compiler never runs one on its own; a total inline method (lithos 1.2: linear elimination, bounded bisection, a finite setting search) is not a solver | all | [1_2_design_values.md](lithos/01_overview/1_2_design_values.md) |
| `source_area` | `conduct` argument: the area heat enters by, at most the contact `area` of the mate before it | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| source file | a plain-text file of code you write and edit, such as a `.qz` file | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md#programming-words) |
| span | the place in a source file a diagnostic points at, printed as `file:line:col` (`board/src/sensor.cup:41:12`) with carets under the offending text; it covers a range from start to end, as in `span 67:5..67:121` (lithos 13.9) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `spare` | `spare <cable>.<conductor>;`: a declared unrouted conductor of a cable | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `spare` (vector) | quartzite: a peripheral vector the program does not bind, pended by software as a task dispatch level, `board.spare(n)` (20.4) | quartzite | [01_tick_board_lptim1_at_1khz_in_sleep_stop2_states_.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/04_20_4_the_runtime_block_rule_14/01_tick_board_lptim1_at_1khz_in_sleep_stop2_states_.md) |
| `spawn` | `spawn`: start a thread (systems profile only, v1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `speaks` | `driver d speaks P.txn`: every transaction trace the driver or `fn` can issue must lie in the proto's `transactions` | quartzite | [01_rules.md](quartzite/02_numerics_and_measurement/s12_sensors_and_measurement/03_12_3_parts_on_a_bus/01_rules.md) |
| `spectrum` | `fatigue` argument: `spectrum: constant(<cycles>, ratio: <r>)`, the load cycles of the row | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `speed` | pump speed band | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `speed` | `domain speed` on a `source`: an event source whose arrivals follow shaft speed; its inter-arrival band is derived from `max_rate` (20.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `spi_clear` | `fault_recovery <part>: spi_clear`: a latched driver fault clears by a register write | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `spin` | a spin lock bound (`lock (x) spin <= 40us { }`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| spine | regolith's shared core, in two parts. Type spine: the representation, dimension, kind, domain, frame and band checks every front end applies. Obligation spine: the export, proof and ledger functions | all | [4_5_type_spine.md](lithos/04_regolith/4_5_type_spine.md) |
| `Split` | junction kind: one node divides into two or more branches | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `split` | `split: ..` in `runtime`: the use of a part's `region split` (24.1a); second word of region split: a region whose banks the program divides among named uses; a memory region split into banks of other regions | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `spurious_ok` | `spurious_ok` on a vector: an interrupt on it with no bound handler is accepted and dropped where the generated `panic(.unexpected_interrupt(..))` would stand; the report lists the acceptance; declares a source whose spurious events are accepted | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| SRAM | the chip's working memory, lost at power-off | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `stable` | `stable(x)`: `x` keeps its value from the previous cycle | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| stack | the call stack of running code; quartzite's `runtime { stack: .. }` range and `budget { stack: .. }` bound | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| stack | hematite: a tolerance stack, `stack s = gap(a, b) along x in f through [mates]`, a query over the mate graph whose result is a band; a mate joins it when its `paths:` list names `stack`; not cuprite's PCB `stackup` (cuprite 7.3) | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#44-stacks-are-queries) |
| stack | the Stack Resource Policy, the locking rule behind `lock x { }` (no deadlock, inversion bounded by one critical section) | quartzite | [00_19_resources_handles_typestate_and_dma.md](quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md) |
| stack | a software stack: a vendor's radio or USB library, which quartzite firmware calls only under the contract of quartzite 41.10a (v0, decision N14-Q217: no vectors of its own, no RTOS, no allocator; callbacks through `export "C"`); a stack that needs its own vectors or an RTOS stays outside lithos | all | [1_6_bringing_a_project_in.md](lithos/01_overview/1_6_bringing_a_project_in.md) |
| stack (call stack) | memory running code uses for function calls and their local values: it grows on each call and shrinks on return; a derived worst case past the bound is `Q98001 stack_bound_exceeded` | quartzite | [s24_placement_memory_spaces_startup_the_stack_bound.md](quartzite/04_execution_model/s24_placement_memory_spaces_startup_the_stack_bound.md) |
| `stackup` | `stackup { layers, copper, dielectric }`: the board's layer stack, transcribed by hand into the layout tool in v0 | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| stage | a compiler stage: one step of the checking pipeline, whose digit a code carries ("stage 7" is this sense, never a tier, which is a release step) (`G<stage>..`, `Q<stage>..`) | all | [13_2_pipeline_at_a_glance.md](lithos/13_compiler/13_2_pipeline_at_a_glance.md) |
| stage | galena: a pipe stage, one clock cycle of a `pipe` body, indexed `x @ k` | galena | [6_6_pipes.md](galena/6_6_pipes.md) |
| `startup` | grace before the first watchdog feed; `window` is the share of the period in which a feed is valid | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `startup.identity` | quartzite: the program policy deciding whether the image checks, first in state S1, that it runs on the MCU revision and board revision it was built for: `check` reads the MCU revision id and the board carry `identity` and parks on a mismatch; `unchecked assumed(..)` is a counted waiver; undecided is `Q07216 decision_startup_identity_missing` (16.2) | quartzite | [02_16_2_entry_state_and_rails.md](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/02_16_2_entry_state_and_rails.md) |
| `state` | a register in the module domain | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `state` | quartzite: the retired storage keyword; write `static` (`Q20322 storage_keyword_state`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| state box | fluorite: the declared `valid` box of temperature and pressure that a medium's property carry covers; a property used outside it is an error that prints the escaped state | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| `states` | `boundary` entry: the steady operating states, a fluorite case axis (never a quartzite mode) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `static` | mutable binding; static storage; in a task or handle body `static x: T = init;` is cross-release storage kept from release to release | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `static` | check kind (CANON K47): static strength of a part under a load case, by the `method` modes | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `statistical(..)` | posture: `at rss(k sigma)` or `at q(p)` claim over declared distributions | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| status (carry) | a carry's status: `ok`, `failed`, `model_invalid` or `superseded` (a newer serial, seed or completed partial run replaced it; readable, never evidence); any other value is refused when the carry is read | all | [4_8_carries.md](lithos/04_regolith/4_8_carries.md) |
| std, standard library | the packages that ship with the toolchain, named `std.<path>` (`std.policy`, `std.materials`, `std.control`); the std prelude is in scope in every module beside its own imports; a name that resolves nowhere is `R20201 name_unresolved` | quartzite | [00_intro.md](quartzite/01_core_language/s02_lexical_structure_grammar_discipline_names_vocab/00_intro.md) |
| STEP | the neutral 3D CAD exchange file format (ISO 10303); hematite reads one as a part's body, bound to authored datums | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#3-identity-frames-skeleton-bodies) |
| `step` | cuprite, quartzite: one check of the bring-up plan, `step <name> observe .. needs [..]` (was `rung`) | cuprite, quartzite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `step` | `feldspar.cad.step("<file>", units: .., shape_tol: ..)`: the producer call that reads a STEP file as a part body (hematite 3) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| step_key | the hash that says whether a stored bench step entry is still valid: the step's kind, probes, stimulus, thresholds, instrument classes, `needs` closure and the hash slice it runs on; an unchanged key means the reading is re-judged, not re-measured | testing | lithos 11.6 |
| `steps` | `steps { .. }` in a profile: the register writes of a protected or timed sequence (18) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `sticky` | `sticky` on a status field: it may still hold the state of the previous transaction until it is cleared (`sticky clear_on(start)`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `stiffness` | dynamics parameter: the stiffness band | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `stoppable` | `stoppable: true \| false` on a watchdog: whether software can stop it once started (`false` for an STM32 IWDG), which the supervision check of 21.4 reads | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `store_head` | the release-record and build-report field naming the ledger store head the release read, so a later checkout of the release revision can tell which head that was | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `stops` | in a program mode, the list of contexts (never a `background` task or a handler whose source has no `enables` field) not released in that mode, each keeping its handles at their last value: `stops [current];` (20.6) | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| store mode | a rule on a `state` binding that filters each write, such as `hyst(..)`, `debounce(..)` or `filter(..)`; the compiler generates its state machine | quartzite | [00_intro.md](quartzite/02_numerics_and_measurement/s10_comparison_bands_and_stateful_store_modes/00_intro.md) |
| strap pin | a pin whose level the chip samples at reset to choose a boot mode or an address | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `straightness` | GD&T zone key outside the v0 set: parsed and reported `unproved: zone_unsupported(straightness)` (N14-H66) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `stream` | the arrow kind of a buffer sink (22.2); not a keyword: a leading `stream` word on an arrow is `Q10311 spelling_arrow_kind_word` | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `stress_concentration` | fatigue check key: the notch factor `k_f`; `1.0` must be written for an unnotched section | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `stretch` | reset held n more cycles; `release_sync d` synchronizes its release | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| stub case | a generated conformance case directory with a card and no sources (`status = "stub"`); reported as `uncased` | all | lithos 11.11 |
| `subcooling` | rule function: how far a node's temperature sits below boiling at its pressure | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| subject | the thing a carry, claim or test is about, written `<product>:<qualified.path>[@rev]`, plus `#fit=<n>` on the fitted-model subjects only (CANON K1; no other `#key` exists) | all | [3_6_shared_forms.md](lithos/03_syntax/3_6_shared_forms.md) |
| suite | a named group of scenarios run together with one world, binding, seed, run range and test levels (`suite nightly { .. }`); it reports each coverage entry `covered`, `waived` or `open` | all | [11_4_scenarios_worlds_faults.md](lithos/11_testing/11_4_scenarios_worlds_faults.md) |
| `Supply` | cuprite: a power source not yet chosen, a typed statement of what is needed from it (`part s: Supply { v, i }`, grade `sketch`); a part of any other class not yet chosen is `generic.<class>`, never a `Supply`; writing `Demand` in a cuprite file is `R10212 keyword_near_miss` | cuprite | cuprite 7.12, lithos 1.7 |
| supervisor | cuprite facet section of a clock-loss or watchdog supervisor; discharges galena's `clock_present` premise | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `supply_event` | `supply_event` on a port: the set of supply transients (load dump, reverse, cranking) a case axis covers | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `surface` | fatigue check key: the surface-finish modifier band | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| surge | fluorite: the pressure transient when a valve closes or a pump trips, a `surge` row of a `demand` over the event axis, proved inline only from a registry law marked `conservative` | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| `surge` | port transient field: `{ level, duration, z_src }` of the surge the port must survive | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `surge_traced` | hematite note: a strength row's load case reads a fluorite `surge_cases` entry that a trace supplied (`marker: simulated`, fluorite 6.1); the row is `proved` with posture `simulated(..)` and does not release; next step: a fluorite design whose bound is proved (a valve event only: no v0 law proves a pump trip, fluorite 3.8), or a load case that reads no `simulated` entry, which for the traced event itself is an authored design pressure (hematite 14.4) | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md) |
| `surge_unbounded` | hematite note: the load case reads a fluorite `surge_cases` entry that fluorite could not bound (`marker: unbounded`, fluorite 6.1); fix it in fluorite by a design whose bound is proved (a valve event only) or by a trace that supplies the entry (fluorite 3.8; every pump trip needs one), which clears the note, but a strength row over a traced entry does not release (`surge_traced`; an authored design pressure does, hematite 14.4) | hematite | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md) |
| SWD | the two-wire debug port an ARM chip is flashed and inspected through | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `switch` | `switch <how>` on a `calibration`: how a newly written calibration set becomes the active one (`switch page_flip`, 25) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `syscall` | `syscall fn`: a supervisor call entry taking untrusted arguments from unprivileged code (26) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| system | cuprite: the `system` block, the boards, harnesses, mates and external ports of one product | cuprite | [7_2_system_scope.md](cuprite/7_2_system_scope.md) |
| system | fluorite: a `system` block, one thermal and hydraulic network (`system chiller_loop { }`); the release record's `system` field names this one, never a cuprite `system` | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md#0-conventions) |
| `systems` | quartzite: a language profile, `#![profile(systems)]`, which adds `spawn` and `cancel` | quartzite | [00_27_budgets_variants_waivers_policy_the_build_rep.md](quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md) |

## T

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `t` | primitive argument: a thickness or wall (`plate`, `lug`), and the translation of a `pose` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `tables` | the class tables read by the tolerancing standard | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `tail` | `dispatch: tail`: tasks run in the releasing handler's tail on a `task_level: tail` core (20.0) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `takes_effect` | `takes_effect(.on_update via(R.F) \| .immediate)` on a timer field: when a written value starts to apply (13) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `tc` | `coulomb` argument: the Coulomb friction torque band | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `temp` | the temperature band of a medium state box (`valid: { temp: .., p: .. }`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `temp` | `temp:` in a material's `valid: { temp: .. }` box: the temperature band its property rows hold over | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| t_en_off | cuprite gate-driver facet field: enable at its disable level to every gate output off | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `then` | `then: <action>` in `restart(..)` and `count(..)`: the escalation that runs when the `max:` count is reached (`then: panic`, `then: safe_state`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `thermal_pads` | `mech { }` key: per part, `{ area, side, k_z, pose, outline }` of a thermal pad hematite and fluorite read | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `thin_wall_pressure` | static mode: hoop stress of a thin-walled tube under pressure | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `through` | names the stream or chain a routed sensor reading is read through | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `to` | `radiate` argument: the sink the radiation goes to (`to: boundary.<sink>`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `to` | the far end of a conduction path (`conduct(..) to <part>`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `tol` | `.tol(<lo>, <hi>)`: an asymmetric tolerance written as its two limits | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `torsion` | static mode: torsional shear `T * r / J` (round sections only in v0) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `total_runout` | GD&T zone key outside the v0 set: parsed and reported `unproved: zone_unsupported(total_runout)` (N14-H66) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `toward` | `toward: <+-axis>` on a lug: the direction it extends | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| t_pad, t_j | the temperature axis of a cuprite FET `dissipation` row, at the pad or at the junction, matched to the reference of the part's `part_temp` row | cuprite | [7_3b_facet_files.md](cuprite/7_3b_facet_files.md) |
| tail-chaining | the core starting the next pending handler directly when one finishes, without restoring and re-saving the interrupted context | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| take | quartzite, on a receive register or port: `uart.rxd.take()` removes one item, absent when none is waiting | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| take | plain English elsewhere: a check takes arguments, `static` takes a case, a bridge takes a port; none is the term | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md) |
| `Tank` | element kind: a reservoir; its outlet is elevation zero (`level`, `vented` or `p_gas`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `tap_chamfer` | hole fact: the length at the bottom of a tapped hole with no full thread (the tap lead; not the mouth chamfer, which is `countersink`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `tapped` | hole fact: `tapped: <thread>`, a threaded hole (with `drill_depth` and `tap_chamfer`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `target` | the target kit `vendor.family@version` | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| task | a firmware function the runtime starts by itself, on a period or in the background; it can pause at `await` and resume later | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `temp_amb` | `boundary` entry: the ambient temperature band, the corners every node is evaluated at | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `temp_assumed` | retired spelling of the cuprite `part_temp` row (decisions N14-C115, N14-L346; 3.A): write `require part_temp <part>: <= <limit> [ref .pad \| ref .junction] source ".."` | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| template, registry | the registry is the one table of diagnostic codes, each with its number, slug, stage, template, fix-it, emitter and waivable flag (waivable: a written, attributed waiver record may accept the diagnostic | all | [4_11_diagnostic_registry.md](lithos/04_regolith/4_11_diagnostic_registry.md) |
| `temp_op` | operating temperature band | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `temp_ref` | the reference temperature drawings hold at | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| terminal, shell, command | the terminal is the window you type into; the shell is the program that reads each line; a command is one line it runs, such as `lithos check` | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md#programming-words) |
| `terminate` | `terminate <shield> at <end> -> .. -> open(because: "..")`: states each end of a shield, bonded or open with a reason | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| test coupon | a small piece a shop prints or machines only to measure what its process makes (a printed hole gauge, for one); measuring coupons with a calibrated instrument turns an `.assumed` capability row into `.shop_measured(..)` | all | [HEMATITE_SPEC.md](hematite/HEMATITE_SPEC.md#6-process-bound-and-made_by) |
| `testpoint` | `testpoint <name>: Probe { net, class, side [, inject] }`: a probe point on a net (E15 needs one per rail and ground) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `tests` | `requires: tests [..]`: the release premises | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| text editor | a program that edits plain text and saves it unchanged (not a word processor) | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md#programming-words) |
| `thermal` | `thermal <name> [refines <demand>] { node ..; edges }`: a heat net of lumped nodes and edges | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `thermally_isolated` | fluorite: the waiver slug, written with `nodes: [..]`, stating that no heat passes between the listed source nodes of one board | fluorite | [FLUORITE_SPEC_part3.md](fluorite/FLUORITE_SPEC_part3.md) |
| `theta_jp` | a part facet's junction-to-pad conductance in `[W/K]` (`bound: .lower`), read by E7 (cuprite v0.5) as `limit.hi + P.hi / theta_jp.lo <= t_j_max.lo` for a `part_temp` row with `ref .pad`; a row with `ref .junction` carries it in `bounds.theta_jp` and fluorite carries the rise | cuprite | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| `thickness` | material record key: the thickness range the row's properties hold for | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `through` | `through [<mates>]` in a stack: the mates the stack path must cross | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `tick` | quartzite: the runtime timer that drives time-based waits and periods (`runtime { tick: board.tim6 at 1kHz periodic, }`), `periodic` or `armed` (20.4) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| tier | a release step of one product (v0, v0.5, v1), not a rank and not a compiler stage (stage, below); a construct outside the current tier is a refusal, not a warning | quartzite | [1_4_tiers.md](lithos/01_overview/1_4_tiers.md) |
| timer, tick | a hardware counter that counts clock cycles and can raise an interrupt at a set count; the tick is the regular interrupt the runtime uses as its clock | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `timing` | `timing: measured \| ..`: the timing posture; under `measured` WCET is a release premise (0.5) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `timing: measured` | the v0 timing posture of every quartzite target: no static WCET; every `budget` is enforced at run time and enters the response-time analysis as the declared value | quartzite | [00_0_goal_rules_key_ideas.md](quartzite/00_front/s00_goal_rules_key_ideas/00_0_goal_rules_key_ideas.md) |
| `.to` | `.to(..)`: the std conversion method (to a type, `to(z, .zoh, ts: ..)` a discretization) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `todo` | an unwritten body (`G70105 todo_at_release`) | galena, cuprite | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| tolerance, `+/-` | the hard bound written around a nominal value, as in `10kohm +/- 1%`; a proof uses the bound, never the nominal | all | [3_4_quantities.md](lithos/03_syntax/3_4_quantities.md) |
| `tolerancing` | part field: `tolerancing: <standard> [tables <package>]`, the tolerancing standard (absent is `H50201 tolerancing_missing`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| tombstone floor | one version number in the boot record, raised and never lowered when a verified app image is rejected; a staged candidate at or below it is refused (reason `floor`) | quartzite | [s25_persistent_storage.md](quartzite/04_execution_model/s25_persistent_storage.md) |
| toolchain | the pinned set of lithos binaries a workspace builds with (`[toolchain]`); firmware is compiled, assembled and linked by the toolchain itself (assumption A3a, quartzite s39). An optional `cc` entry pins a C compiler for the 41.10a header check and the test-oracle backend only (A3b; decisions N14-L399, N14-L402) | all | [10_2_magnetite.md](lithos/10_tools/10_2_magnetite.md) |
| trace | a recorded series of values or of bus transactions: a `trace("file", sha256: "..")` stimulus or a stored `Trace@1` carry (lithos 11.2), or the transactions a driver can issue (quartzite s12); never a copper trace on a board | all | [11_2_test_form.md](lithos/11_testing/11_2_test_form.md) |
| `track` | `reset_on [..] to track(e)`: sets the state so its output equals `e` at the reset (bumpless transfer) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `transactions` | the named cycle sequences of a proto's cycle layer (`transactions { transfer(x: T) when .. }`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `transfer` | the transaction a proto declares as its data handoff; arrows and the transfer methods work on a proto that declares it | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| transform | a typed conversion that states its result type, such as `div(4096, to: mV<u16>, .round)` or `.to(z, ts, ..)` | all | [3_5_type_spine.md](lithos/03_syntax/3_5_type_spine.md) |
| `transient` | `transient: none(because: "..")`: the port declares no transient, with a reason (every external port declares one) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `Transition` | fit kind: the fit may clear or interfere (`c_min < 0mm` and `c_max > 0mm`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `transverse` | static mode: a transverse load on a lug, with its `transverse_efficiency` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `transverse_efficiency` | static check key: the lug transverse-load efficiency coefficient | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| trap, panic | a trap is the chip stopping on a fault (a bad address, a divide by zero); a panic is the program giving up on purpose | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| `tresca` | combined-stress criterion `sqrt(s^2 + 4 * tau^2)` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `triggers` | `triggers(on_read: R)` on a part register: reading `R` starts the next measurement, and the generated `read()` orders its accesses by it (17.1) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `trip_within` | quartzite: the `hyst` clause bounding the dead zone of a hysteresis that stores a bounded value: each solved true trip point must lie within `t` of its edge (`Q25611 hyst_trip_outside_tolerance`); a `hyst` without it is `Q27211 decision_hyst_trip_tolerance_missing` (10.2) | quartzite | [02_10_2_stateful_store_modes_rule_13.md](quartzite/02_numerics_and_measurement/s10_comparison_bands_and_stateful_store_modes/02_10_2_stateful_store_modes_rule_13.md) |
| `true` | the boolean literal true | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `tube` | CSG primitive: `tube(axis: A, between: [P1, P2], d_out, d_in)` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `.tustin` | `.tustin(prewarp: f)`: bilinear (Tustin) discretization, optional prewarp | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| twin | a test level: the design under test run on a faithful stand-in, never a model of a fielded unit and never hand-written (a hand-written stand-in is a fake for `sim`) | all | [11_3_test_levels.md](lithos/11_testing/11_3_test_levels.md) |
| twin element | fluorite: an element written as a spread of a sibling (`{ ..pump_a, .. }`), the same fields with their sources (N14-F66, N14-L347) | fluorite | [FLUORITE_SPEC.md](fluorite/FLUORITE_SPEC.md) |
| `typ` | the "typical" value in a datasheet; it never enters a proof, because a real part may be worse | all | [7_3_board_model.md](cuprite/7_3_board_model.md) |
| type | what kind of value a name holds (a whole number, a true-or-false, a voltage) and so which operations apply to it | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md#programming-words) |
| typestate | a type that records the state of a resource (`Rail[Off]`, `I2c[Ready]`, `Lent`), so using it in the wrong state is a type error | quartzite | [00_19_resources_handles_typestate_and_dma.md](quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md) |

## U

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `u` | `u<w>`: an unsigned integer of `w` bits | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `u` | instrument field: the measurement uncertainty, which widens every reading it closes | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `ua` | exchanger field: `{ rated, valid: { flow } }`, the heat-transfer conductance and the flow range it holds over | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| UART, baud | a two-wire serial port (`tx`, `rx`) that sends bytes without a clock line; its speed in symbols per second (`115_200`) | quartzite, galena | [6_8_register_map.md](galena/6_8_register_map.md) |
| `ulp` | the units-in-the-last-place tolerance of a bit-exact suite (`b2b within 4 ulp`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `unbounded` | `SurgeCases@1` marker: an element and event whose surge bound fluorite could not prove; the entry carries no pressure and no `leaf_grades`, and a hematite read of it is `unproved: missing_evidence`, note `surge_unbounded` (decision N14-F44) | fluorite | [FLUORITE_SPEC_part2.md](fluorite/FLUORITE_SPEC_part2.md) |
| `unconformed` | the status of a register map not yet read back by a passing `conform` step (the other status is `conformed(<bench_result hash>)`); not a nonconformance | quartzite | [00_intro.md](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/00_intro.md) |
| `undefined` | initializer of a plain-bit `var` written before read | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `uniform` | distribution form `~ uniform`: flat over the bound, `sigma = t / sqrt(3)` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `unit` | a unit declaration (`unit name = ..`), one of the five places a unit name is read (2.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| units, unit table | the single table of unit names and prefixes (`regolith::units`, CANON K22) that every front end uses to read a literal such as `4700ohm` or `1kHz`; a number without a unit is refused | all | [4_3_units_dimensions_and_kinds.md](lithos/04_regolith/4_3_units_dimensions_and_kinds.md) |
| `unless` | the exception condition of a profile fact (`program_stall { .. } unless(other_space \| other_bank)`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `unmodelled`, term, `retire:` | an `unmodelled <eps> { .. }` set names the effects a model leaves out, each a term with a band and a `retire:` level (`sim`, `twin`, `bench(<scope>)`, `identify(..)`, `proof`, or `premise(<reason>)` when no level can close it) | all | [CANON.md](lithos/registry/CANON.md) |
| `unobservable` | premise reason: no probe can observe the quantity on the built unit (CANON K10) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `unproved` | the third outcome of a claim, `unproved: <what>`: neither proved nor refuted, with a reason word naming what is missing (`missing_fact`, `missing_evidence`, ..); the row has no diagnostic code, and its reason word is its waiver slug | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| `unsafe_to_excite` | premise reason: exciting the condition would pass a `hard_limit` field (CANON K10) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `unspecified` | grade: a spec-bearing unit with no refining impl | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| `until` | `until`: the binary temporal operator of a property (`a until b`: `a` holds at every cycle before `b` first holds); in the `implies` group, so it neither chains nor mixes with `implies` (lithos 3.2) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `until` | the stopping condition of an anytime solver call (`until err <= 1e-4`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `unused` | pin disposition | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `unused` | states the configuration of every pin the program does not use | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| use | the import line `use product:subject@rev.name as alias;` that reads another product's carry, checked like a local binding; `use std.time.{..}` imports a library item the same way | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| `uses` | the peripherals, DMA channels and core timers a foreign object touches; each is claimed by the program (41.10a) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |

## V

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `valid` | `valid <box>;` in a model or plant: the operating envelope box the analysis intersects with (intent) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `valid` | `valid { .. }`: the box a plant claims to represent; leaving it ends a run `failed(outside_valid)` (`C53903 plant_valid_missing`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `valid` | medium field: the `{ temp, p }` box the properties hold over; a fit leaving it is refused | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `valid` | material record key: `valid: { temp: a..=b }`, the temperature range the properties hold over (`R25901 outside_validity_domain`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `values` | the closed list of values a register-sourced driver setting may take | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `Valve` | element kind: a control valve (`cv` or `kv`, `characteristic`, `positions`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `var` | quartzite: a mutable binding (a task's `var` lives in its static frame) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| variable | a named place that holds a value a program reads and changes; in quartzite a `let` names a value in a task's frame, and a `static` item keeps its value between runs of the task under a store mode (decision Q206) | all | [1_5_words_met_early.md](lithos/01_overview/1_5_words_met_early.md#programming-words) |
| variant | a named build of one program: an item under `#[when(variant: ..)]` exists only in that build, and a `variant` block such as `variant release { .. }` holds what only that build does | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| VCS revision | the version-control commit a build came from, `vcs_revision` in the release record (`dirty` when uncommitted edits existed: a statement about the source tree, so the record binds no revision; it says nothing about the verdict) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| vector | one hardware interrupt entry; the vector table maps each to its handler; not `vec` (quartzite 20.2) | quartzite | [02_20_2_interrupt_handlers_and_vectors.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/02_20_2_interrupt_handlers_and_vectors.md) |
| `vectors` | `vectors: <image region>`: where a relocated vector table is placed | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| vector table | the table in flash that tells the chip where to start after reset and where each interrupt handler is | quartzite | [02_20_2_interrupt_handlers_and_vectors.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/02_20_2_interrupt_handlers_and_vectors.md) |
| `velocity` | rule function: the flow velocity in an element, bounded by a rule | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `vendor` | `vendor.<flow>(..)` evidence (`vendor.pnr(top)`): a result from the kit's vendor tool flow, and `impl vendor "<sv module>"` on wrapped SV (galena 6.4) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `vented` | tank field: `vented: true` puts the free surface at `boundary.p_ref` | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| verb | a command of the `lithos` CLI or of a product front end (`check`, `derive`, `lock`, `bench run`, `qz build`) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| verdict | a test result: `pass`, `pass(noted)`, `fail(..)`, `inconclusive(..)`, `incomplete(..)` or `blocked(..)` (lithos 4.9); `pass(noted)` is a pass whose reading lies outside the statistical band but inside worst case, not a warning | all | [11_2_test_form.md](lithos/11_testing/11_2_test_form.md) |
| verdict | a release record: `passed`, or `refused(<lowest code>)` (any code refuses); what `passed` does and does not mean is in the release record row | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| verifier | the release-record field naming the lithos binary build that ran the check; a build, not a person (decision Q577 keeps the word) | all | [10_1_lithos_cli.md](lithos/10_tools/10_1_lithos_cli.md) |
| `version` | the layout version of a stored region (`version 1`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `via` | `dp: <bound> via <path>`: names the path when two points are joined by two paths | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `via` | `via(<method>)`: the mechanism of a reset, an oversample (`via hw`) or an entry (`entry: via(standby_wake)`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `via pll` | fabric clock derivation and buffer | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| view | graphite: a rendered reading of carries that no check reads; graphite is not in this edition, and the `.view` sidecar and view records are the whole view surface | all | [10_5_feldspar.md](lithos/10_tools/10_5_feldspar.md) |
| view | bands: the statistical view `.stat(k sigma)` of a `Band<Q>`, beside its worst-case interval `.wc` (see `band`) | all | [3_4_quantities.md](lithos/03_syntax/3_4_quantities.md) |
| view | hematite: the `view` form, source that declares a drawing (`view section(..)`, `view limits(..)`, `view explode(..)`, `view inspect(..)`); not a generated sidecar | hematite | [HEMATITE_SPEC_part3.md](hematite/HEMATITE_SPEC_part3.md#16-cut) |
| view | a restated quantity: `fs` is the view `1/ts`, `dB` is a view of a ratio | all | [4_3_units_dimensions_and_kinds.md](lithos/04_regolith/4_3_units_dimensions_and_kinds.md) |
| `v_in` | port electrical field: the input voltage band the board accepts at the port | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `view` | fluorite: the fraction of a surface's radiation that reaches surroundings at `temp_amb` (the view factor), 0 to 1 | fluorite | [FLUORITE_SPEC_part3.md](fluorite/FLUORITE_SPEC_part3.md) |
| virtual COM port | the serial port a dev board's USB connection presents to the host computer; any terminal program opened at the UART claim's baud and frame shows a program's output (decision Q562) | quartzite, cuprite | [00_intro.md](quartzite/01_core_language/s01_a_complete_program/00_intro.md) |
| `viscous` | friction term `viscous(b: <band>)`: torque proportional to speed | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `v_oc` | port electrical field: the open-circuit voltage band of a source | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `void` | the unit type in every product: one value, no literal (`?void`, `Stream<void>`); `()` is never a type | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `volatile` | a part's configuration is lost on the part's own reset (`config volatile;`), so startup rewrites it (quartzite 12.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| voltage (V) | the electrical pressure between two points, such as a rail and ground (3V3 is 3.3 volts) | all | [3_2_lexical_grammar.md](lithos/03_syntax/3_2_lexical_grammar.md) |
| `von_mises` | combined-stress criterion `sqrt(s^2 + 3 * tau^2)`, written as a mode beside its components | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |

## W

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `w` | lug argument: the width | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `w1c` | regmap access word: software clears a bit by writing 1 to it (interrupt and fault flags) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `w1c` | register field access: write 1 to clear (`bool w1c`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `w1s` | register field access: write 1 to set | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `wait` | waits a stated time inside an init sequence (`wait d;`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| waiver | a written exception with no approver role (decision Q97): `assume(..)`, `assumed(..)`, `#[allow(..)]` or a policy line that lowers a level (lithos 4.11), each with `because:` and `expires:`, a read of an `.assumed` package row, or a quartzite `unsafe` site (quartzite 27.4, with neither), each lowering to one `Waiver` record (lithos 4.6) | all | [4_6_obligation_spine.md](lithos/04_regolith/4_6_obligation_spine.md) |
| `waivers` | `policy { waivers: n }`: the counted waiver ceiling of the assembly | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `wall` | the wall node of an exchanger heat direction (`heat: wall -> out`) | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `watch` | quartzite: names a task or handler in the `watchdog` line: it must report alive within its bound or the watchdog resets (21.4) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| watched handler | quartzite: a vector whose handler releases or signals no watched task, named in the `watchdog` line by its arrow name (`watch <name> within d`) | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| watchdog | a hardware timer that resets the part unless software services ("kicks") it in time; quartzite derives the kick from the `watchdog` line (21.4) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| watchdog (IWDG) | a hardware timer that resets the chip unless the program kicks it in time | quartzite | [00_intro.md](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md) |
| watchdog, watch | the `watchdog` line names the watchdog and every task that has to report alive; each `watch` names one (an `every` or `on e` task) | quartzite | [00_intro.md](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md) |
| `wave` | drive a value or wave in a test; a wave literal (3.6, Waves) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `wave_speed` | pipe or passage field: the pressure-wave speed band used by surge rows | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |
| `waypoints` | `waypoints: [..]` on a `route`: the polyline points of a cable path, each bend at least the cable's `min_bend_r` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| WCET | worst-case execution time: the longest one run of a context can take | quartzite | [01_a_task_is_a_stackless_coroutine_body_with_a_para.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md) |
| wc, rss | worst case, the only evaluation that can grade `proved`; root-sum-square, a first-order statistical evaluation graded `estimated` | all | [3_4_quantities.md](lithos/03_syntax/3_4_quantities.md) |
| `wear` | a drift over life on a datum | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `web_crippling` | static mode: local crippling of a web under a concentrated load | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `wfi` | wait for interrupt: the instruction that stops the core clock until an interrupt is pending; `idle: wfi` | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| `when` | the trigger condition | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `when` | `when <cond>` on a transaction or action: the guard, the cycle condition on which it completes or is enabled | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `when` | the guard of a claim (`progress p: on o within d when g;`, CANON K34) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `where` | the predicate clause of a `select`: the candidates it admits survive | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `why` | `why "<text>"` in a rule: the reason printed with its refusal | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `width` | region capability: the access widths the region accepts (24.1a) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| window | a bounded span inside which something must fall; the sentence names which: the watchdog `window p%` on a `watchdog` line, the hardware window every kick must land in | quartzite, cuprite, fluorite | [00_intro.md](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/00_intro.md) |
| `wire` | galena: a combinational value assigned in several statements (a default and overrides); no storage (was `var`) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `with` | the record update `r with { field: v }` (15.4); not a word operator | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `within` | eps of a relation `within(eps)`; wall-clock deadline `within d`; containment `x within a..=b` | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| witness | the counterexample a checker prints with `refuted` or `fail`: the source vertex, time, path, corner or sample that violates (`refuted(witness: test disable_stops, cycle 3)`, galena 6.11) | all | [2_4_interface_catalogue.md](lithos/02_boundaries/2_4_interface_catalogue.md) |
| `wo` | regmap access word: the field is write-only to software (reads return nothing) | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `wo` | register field access after the field type: write-only (`SYS_TRIGGER: SysTrigger wo`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| workspace | the directory a root `lithos.toml` governs, with its members and one ledger | all | [10_2_magnetite.md](lithos/10_tools/10_2_magnetite.md) |
| `world` | the scenario item that generates every latent of a test (ambient, supply, faults) at `sim` and `twin` | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `.wrap` | the retired `wrap` store mode; wrapping is the type `wrapping uN` | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `wrap` | store mode: the stored value wraps on overflow | galena | [keywords.md](lithos/03_syntax/keywords.md#galena) |
| `wrapping` | type qualifier: integer arithmetic that wraps modulo the width instead of being checked (a plain-bit type) | all | [keywords.md](lithos/03_syntax/keywords.md#kernel-every-product) |
| `write_order` | `write_order [..]` on a config group: the order in which its registers are written (`Q51106 write_order_violated`, 12.3) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |

## X

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `x` | axis word `x` (with sign `+x`, `-x`) | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `xip` | execute in place: code run directly from external flash through a memory-mapped interface | quartzite | [00_intro.md](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md) |
| `xt` | valve field: the pressure-differential ratio factor (IEC 60534-2-1), read by the `choked` rule | fluorite | [keywords.md](lithos/03_syntax/keywords.md#fluorite) |

## Y

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `y` | axis word `y` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| yield | the share of built units that meet a limit, as in semiconductor yield; not a scheduler yield; `yield(expr) >= p at rss(k sigma)`: evaluated on the first-order gaussian model, graded `estimated` (posture `statistical(k sigma)`) | all | [4_4_affine_engine_and_two_bounds.md](lithos/04_regolith/4_4_affine_engine_and_two_bounds.md) |

## Z

| Term | Definition | Product | Defined in |
|---|---|---|---|
| `z` | axis word `z` | hematite | [keywords.md](lithos/03_syntax/keywords.md#hematite) |
| `zero` | `init: zero(<section>)`: the startup step that zeroes a section (`.bss`); the only source of zeroed storage | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `zeroed_by` | region capability: `zeroed_by: hardware`, needs no `zero` (24.1a) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `z_in` | port electrical field: the input impedance band over a frequency range (`z_in: 1.3ohm..=60ohm @ 0Hz..=1kHz`) | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
| `.zoh` | `.zoh`: zero-order-hold discretization (`tf.to(z, .zoh, ts: 1ms)`) | quartzite | [keywords.md](lithos/03_syntax/keywords.md#quartzite) |
| `z_src` | port electrical field: the source impedance band | cuprite | [keywords.md](lithos/03_syntax/keywords.md#cuprite) |
