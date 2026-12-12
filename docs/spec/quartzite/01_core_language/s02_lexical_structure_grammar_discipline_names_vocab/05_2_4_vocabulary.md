### 2.4 Vocabulary

What a *function* can be: `fn` (effects inferred), `pure fn` (empty effect set, checked), `const fn` (pure, constant arguments, evaluated at compile time), `anytime fn` (interruptible solver, section 15.5), `interrupt fn` (handler body), `syscall fn` (untrusted parameters, `no_trap`), `no_trap fn` (asks the compiler to insist on the inferred absence of `traps`), and (kernel profile, v1, 41.2) `thread fn`, `deferred fn`, `nmi fn` and `entry fn` (context classes of the kernel profile). `task` is not a function: it is a stackless coroutine body instantiated by `run`.

The vocabulary has **three tiers**, and only the first is reserved everywhere. (1) **Reserved words** are the 18 words of lithos 3.2 (`and or not in before after implies true false none auto use let const orelse try else within`): a reserved word cannot name anything (`R10102 reserved_word_as_name`). The other words of the table below have a fixed job (an item head at item start, a statement word such as `assert`, `defer`, `await`, `yield`, `errdefer`, or a terminal of a control or expression form such as `if`, `loop`, `return`, `with`) and are ordinary names elsewhere (`const loop = ..`, `test bringup for ..`, `error.Timeout`, and `exit` in the declaration `module exit(r: R) -> ..` of 41.11, where it is the fixed second word). (2) **Clause words** are keywords only after their introducer (a run line, an arrow, a `supervise` root, a sensor header, a `state` lifecycle, a claim or `unmodelled` term, a `runtime` or `policy` or profile record key, a store-mode slot after a binding's type, a `.qzp` declaration), and identifiers everywhere else. (3) **Std names** are ordinary names that std declares (types, store modes, effects, rounding and discretization words, methods, intrinsics), resolved like any identifier; the compiler knows their interface, not their spelling. Position decides each case without name resolution (2.0 rule 2): type position, the store-mode slot, the clause positions and, by the rule of 2.1, a member position after `.`. So `let mode = ..`, `x.ready()`, `rot3.identity` and `cfg.order` are legal, and a new filter needs no keyword.

**Words with a fixed job (70)** (the words every program meets; the full list of item heads, two-word heads and statement words is the quartzite table of lithos [keywords.md](../../../lithos/03_syntax/keywords.md), generated from `registry/keywords.tsv`, and a word in neither is an identifier; only the 18 reserved words of rule (1) are refused as names):

| Group | Words |
| --- | --- |
| Declarations (32) | `let var const static shared fn pure anytime interrupt syscall no_trap task layout register group enum flags error unit sequence sensor part event run use runtime budget policy variant supervise test bringup` |
| Control (17) | `if else match loop for while break continue return yield await try orelse defer errdefer exit unsafe` |
| Contexts and bounds (5) | `lock hold atomic with within` |
| Word operators (7) | `and or not in implies before after` |
| Literals (5) | `true false none undefined auto` |
| Assertion, waiver, panic (4) | `assert assume panic on_panic` |

`const` is the `const fn` prefix and the constant declaration (a compile-time claim is `require <name>: <expr>;`, and `const assert` is a retired spelling, [lithos 3.A](../../../lithos/03_syntax/3_a_retired_spellings.md)); `with` is the record update (15.4), not a word operator (2.1); `within` is always wall clock (21.1); `auto` always means "computed by the compiler and printed" (`+/- auto`, `!auto`, `Sensor<auto>`, 15.5).

`yield` is a statement word (`yield;`, `yield y;`); `yield(e)` after a claim's `:` is the yield function of the claim language (lithos 3.4), read by position.

**Clause words** (contextual; 282, counted from the rows below; the 14 words of the kernel row, the 6 of the model row, the 11 of the foreign C row (except `extern` starting an `extern region`, 25.2, which is v0), `core` and `cores` are tier-gated (0.5), none of them reserved):

| Introducer | Clause words |
| --- | --- |
| Run line, arrow, `supervise` root (43) | `every deadline frame background above below alongside on_fault on_error on_init_error degrade restart reset_system reset_after halt safe_state mask_source remask off ignore count max consecutive then as paced_by align startup leaf window early_warning state bound step converges residual per assumed because handles heartbeat alive_on_error core` |
| Sensor header (21) | `adc capture pulse count per_rev on ref rails oversample noise bandwidth alias_margin dc map divider calibrate reset via echo edge through` |
| Store-mode slot (2) | `sat trap` (the other store modes are std names, below) |
| Declaration clauses (4) | `reinit_on_fault age at speaks` |
| `state` lifecycle and store qualifiers (10.2, 25) (8) | `lifecycle init reset_on carry_over on_nonfinite track mirrored ecc` |
| Item and statement starts (contextual only as the first word of a top-level item or of a statement, as `state` is) (15) | `plant unmodelled require requires progress calibration source suite commit relax alive model impl driver unused` |
| Write and event-source clauses (20.1, 21.3) (8) | `commit domain angle speed max_rate on_storm mask_for escalate` |
| Claims, terms and the release relation (35, 39; CANON K18, K34) (20) | `observe when residuals_closed_except envelope max_hil_debt min_serials retire band expr exact delay add_out gain param dyn covers fidelity fit ladder tests` |
| Calibration, mutation and replay (25, 27.4, 28) (10) | `checksum switch page_flip expires mode_exit mutate kill_min capture replay against` |
| Model form (35; v0.5) (6) | `interface invariant valid modes side controller` |
| `runtime` keys and values (33) | `tick fine_tick dispatch budget_timer measure_timer stack_guard stack frames init vectors idle fpu cache split mpu panic timing zero copy from measured exact bounded periodic armed tail wfi sleep save_in_isr blackbox none icache dcache` |
| Program mode (20.6) (6) | `mode entry safe power dormant ignore` |
| Profile (`.qzp`, `.qzf`) declarations and fields (open list: the normative set is the productions of 16, 17, 18, 21.1, 24.1 and 24.1a; the 63 most common) | `board entry leaves destroys normalize expose erratum requires settle burst ready rate channel identity recover persist readback access owner protected write_order latched incoherent spurious_ok expects program_stall effect gated_by sticky clear_on takes_effect triggers exclusive or_of bounce resumes resets stoppable bank enables order around mode spare peripheral addrspace steps lower cleared_by_supply keeps_data condition masked_by fuses image fixed net pin rail bus clock supply noreturn vector` |
| Systems profile (2) | `spawn cancel` |
| Foreign C (41.10a) (11; v0.5) | `extern export lib ram masks reentrant symbol effects uses calls readonly` |
| Region capabilities (24.1a; written in a part facet) (16) | `rx rw rwx fast cacheable retained when mapped requires dma bus width parity ecc zeroed_by cores` |
| Kernel profile and memory model (14; v1, 41) | `extern export lockclass lockfree percpu rcu_read nmi deferred thread module class inside by effects` |

**Std names** (not keywords; the 142 listed are the std items the grammar's positions refer to by name, not all of std (the other library types of 41, `Registration`, `Retired`, `Mapped`, `Stale`, `Frame`, `PageTable`, `Mmio`, `Errno` and `Module`, are ordinary library names even where 41.8 and 41.9 write them in type position, such as `Mmio<NvmeRegs>`; the list is a count of the names that the tables and productions of sections 2 to 40 spell, not a rule of meaning, and a name's being listed changes no behaviour); each is resolved like a user name):

| Kind | Std names |
| --- | --- |
| Types and qualifiers (66) | `int wrapping fixed float ieee be le bit level bool void noreturn vec rowvec mat diag sym spd tri_lo tri_up orth chol ldl lu qr rot2 rot3 pose2 pose3 so2 so3 se2 se3 sphere ring queue tf ss Transfer Measured Approx Untrusted Unverified secret hbool linear nonzero Side d_dt raw list Link Rcu RcuList Dep Work Ref User Dma Watchdog Saturating Pwm Pwm3 PidCfg PidState Latest` |
| Store modes (compiler-known interface: state size, period need, sample and stored type, the `hyst` collapse of 10.2) | `hyst debounce ema median mean kalman madgwick mahony filter` |
| Effects (inferred; written only on fn-pointer types and public driver signatures) | `waits spins traps allocs sleeps fpu softfloat mmio stateful syncs acquires user_access preempt_off` |
| Rounding and range words | `.floor .ceil .trunc .round .round_even .sat .wrap .trap .check .exact` |
| Discretization words (section 34) | `.zoh .foh .tustin .matched .backward_euler .forward_euler` |
| Structure and comparison methods | `.sym() .to_spd() .renormalize() .cmp() .divmod() .same_bits()` |
| Intrinsics and patterns | `norm rate poll_until sleep_until shutdown signal deadline software_event tick fault unreachable ok fence compiler_barrier subscribe publish call_rcu synchronize` |
| Model option words (section 40) | `.bisect .mean_value .taylor2 .equilibrium` |
| Ordering words (41.5) | `.once .acquire .release .full .read .write .before_rmw .after_rmw .after_lock .addr` |

A word may sit in two tiers when position separates them (`deadline d` on a run line, `deadline(d)` as an intrinsic; `tick` as a `runtime` key and as the awaited tick; `fpu` as a `runtime` key and as an effect; `reset_system` as a run-line action and as a call; `noreturn` as the std empty type and as the profile fact `noreturn assumed(because: ..)`), and the parser reads the position, not the word. A clause word is a keyword after any introducer whose grammar names it; the table shows its first introducer (`assumed` and `because` also follow `await c`, sensor clauses, `at: .now`, `leaf c within d`, `carry_over [..]`, `relax` and profile facts; `on` also starts an `on e` run line).

| Other | |
| --- | --- |
| Symbol operators (36 operator tokens; the assignment forms `= += -= +\|= +%= :=`, `@`, `?` and the bitwise operators of 2.0 are not counted) | `+ - * / /_ /^ /~ /! % +| -| *| /| +% -% +! -! *! .* ./ ++ == != < > <= >= ~ +/- .. ..= |> !> $ -> =>` (`~` is unary complement in an expression and the distribution mark after a tolerance, lithos 3.4; `&`, `&mut` and the bitwise `& | ^ << >>` as in 2.0) |
| Waivers (0.1 item 4, 27.4) | standalone: an `unsafe` site (27.4), `assume(access: k, ..)`, `assume(persisted, ..)`, `assume(ordering, ..)`, `assume(bound: n, ..)`, `assume(model_fidelity, ..)`, `assume(discontinuous, ..)`, `x.assume(T, ..)`, `#[allow(slug, ..)]`, `unreachable(because: .., expires: ..)`; the clause suffix `assumed(because: .., expires: ..)` (with the slug `cal_relaxation` and `expires: on mode_exit` on a `relax`, and `benign(because: .., expires: ..)` on a loop bound, CANON K29); operator-level sites counted by the report; the ladder waivers of CANON K10 (an excepted term whose retire names a level, a `retire` row) are counted against `waivers` and `retire_waivers`; in `assume(persisted, ..)` the word `persisted` (and, at the tiers of 0.5, `ordering`, `bound`, `model_fidelity`, `discontinuous`) is a keyword by position, not a `bool` operand |
| Attributes | `#![profile] #[place] #[allow] #[fast_math] #[align] #[section]` and `#[must_use]`, and (kernel profile, v1, 41) `#[errno] #[errptr] #[errptr_or_null] #[litmus] #[contract]`, and `#[layout(c)]` (v0.5, 41.10a); `#[place(..)]` arguments `noinit retained flash eeprom dma fast secret` |

`state` is contextual: a clause word only at the start of a statement in a task or handler body (never at top level, 19.1), an identifier everywhere else (`let state = ..` stays legal). The item and statement starts row works the same way: `alive;` is a statement in a task body (21.4), `commit { .. } at e;` a statement (20.1), `relax` a statement in a mode block (25.1), and the others start a top-level item; everywhere else each is an identifier (`let source = ..`, `x.plant` stay legal). The PWM and ADC take arguments (`at:`, `count:`, `repeat:`, `break:`, `out:`, `out_n:`, `dead_time:`, `trigger:`, `offset:`, `sample_time:`, `max:`) are argument labels and their values (`.center`, `.edge`, `.outputs_disabled`, `.idle_levels`) are enum members, so neither is a keyword (5.1a). Removed: `kind`, and `profile` as a declaration word (it survives only as the attribute `#![profile(..)]`), `watchdog` and `check_in` (the supervision root replaces the block, `Q10347 watchdog_block_retired`, 21.4), `period` (prose and a member name only), `route stream` (`Q10311 spelling_arrow_kind_word`, 22.2; `vector` survives only as the `.qzp` declaration `vector usart1 { sources: .. }`, 20.2, a profile clause word), `mux`, `vs`, `await_until`, `assume_access assume_timing assume_persisted`, `/%` and `==!`; `never` is no longer a token (the empty type is the std name `noreturn`, 3.0).

Retired forms: `priority` (derived, rule 18), `wire` (the bare arrow `a -> b` replaces it, 22.2; a wire is copper in the netlist), `unit<N,T>` (`sphere<N,T>` replaces it), the `x.with(k: v)` method (`x with { k: v }`, 15.4), directed-rounding symbol operators `+^ +_ +:` and the `- * /` family (words instead: `a.add(b, .toward_pos)`, `.toward_neg`, `.widen`), `@place/@allow/@fast_math` (`#[..]` instead), `it`.

