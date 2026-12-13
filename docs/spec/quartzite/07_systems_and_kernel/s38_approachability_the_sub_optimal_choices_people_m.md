## 38. Approachability: the sub-optimal choices people make, and what replaces them

The expert corpus of "what firmware engineers choose because they do not know better" (Ganssle, Samek, Barr, Koopman, Regehr, Saks, Jones, Beningo, White, Grenning, Biffle; Appendix C; of these only Barr on Toyota, Ganssle's debounce measurements, Regehr's compiler studies and Biffle on Hubris are firsthand evidence, the rest expert opinion) converges on three observations: most bugs are concurrency and timing the author never modelled; the sub-optimal pattern is the first one that works on the bench; the better pattern is more structured and rarely longer. The compiler-error literature (Elm's "compiler errors for humans", Rust RFC 1644 and the rustc diagnostics guide) adds: name the concept, point at the code, print the fix, default to the safe pattern, make the safe thing the short thing, disclose progressively. Quartzite's mechanisms, one per row, with the row's source in Appendix C ([app_c](../08_appendices/app_c_external_references/00_appendix_c_external_references.md)):

| People choose | Because they do not know | Quartzite |
| --- | --- | --- |
| a blocking delay to debounce; an edge ISR per bounce | bounce is usually under 6.2 ms, multi-edge, and one measured switch bounced 157 ms | `debounce(20ms)` on a periodic task, checked against the switch part's `bounce`; the ISR form cannot be written (10.2, B10.2) |
| `for (i < N)` delay loops | the compiler may delete them; they block and burn power | `after d { }`, `sleep(d)`, `within d`; a bare loop with no bound is `Q34203 loop_unbounded_in_budgeted` |
| a superloop polling everything | latency is the sum of all handlers; it cannot sleep | `run .. every d`, `await`, `sleep_until`; priorities derived from deadlines (20) |
| blocking in threads everywhere; priority inversion by accident | SRP exists | `lock` is a ceiling; `hold` is ordered; inversion is bounded by theorem (21.2, B21.8) |
| flags as a state machine | combinations form illegal states | `enum State` + exhaustive `match (state, event)`; a missing arm is an error (35.2) |
| long work in an ISR; `printf` from an ISR | latency for others; hidden static state | effects: `waits`, `spins`, `allocs`, `sleeps` and unsaved `fpu` are refused in `inside interrupt` fn; `stateful` is not refused there, but a `stateful` function called from two contexts is `Q34103 stateful_fn_two_contexts` unless its state is `shared` and locked (15.1, B15.5) |
| `volatile` as a sync primitive, or omitted | it is neither atomic nor ordered; compilers miscompile it | no `volatile`; MMIO through register types; `shared` through `lock` (17.1, B20.1) |
| globals as the module interface | hidden coupling, untestable | rule 11: everything a context touches is a parameter; host tests fall out (28) |
| signed overflow, shifts, aliasing "that work here" | undefined behavior | no UB: exact arithmetic, store modes, no `as`, no bit-fields on registers (3, 4) |
| `float` by habit on an FPU-less part; `x * 0.5` promoting to double | cost; promotion | `budget { softfloat: 0 }`; untyped literals never promote (9, B9.5) |
| `==` on floats; float timers | drift, NaN | `R25506 float_equality`; `Instant`/`Ticks` are integers (9, 13) |
| arbitrary interrupt priority numbers | lower-is-higher, syscall ceilings | no numbers; deadline-monotonic plus `above/below` (20.1, B20.5) |
| the watchdog kicked from a timer ISR; or no watchdog | it proves nothing; fear of resets | `supervise root: Watchdog(..) { leaf t; .. }` (the kick is derived; the `watchdog .. check_in` block is `Q10347 watchdog_block_retired`); a manual kick is `Q34304 wdt_manual_kick`; `supervision.watchdog: required` policy (21.4) |
| ignoring the reset cause | it exists | `board.reset_cause` typed; `must_read` policy (16.2) |
| EEPROM written on every change | endurance | `budget { eeprom_writes }`; `Q32201 storage_write_rate_over_budget` from the period (25, B25.2) |
| flash writes with no power-loss thinking | torn records | transactional `store()` (a core that stops inside its rated range), `Retained<T>` validated (25, 19.1) |
| staying in run mode | sleep looks hard | `idle: sleep(m)` in `runtime { }`, with the sleep table checked (20.4, 21.1, 22.3) |
| I2C/SPI with no timeout; `while (!(SR & RDY));` | the bus can hang | every transaction bounded; `poll_until(..) within d`; `Q34203 loop_unbounded_in_budgeted` (12.3, B18.2) |
| ADC with a high-impedance source, Vcc as reference, oversampling for free bits | sampling cap, reference noise, dither | sampling time from the circuit model; `ref` required; `Q25607 sensor_oversample_no_dither` on oversampling without noise (12.2, B12.6) |
| PWM motor drive with no dead time | shoot-through | a complementary channel `.ch(n).pwm(out:, out_n:, dead_time:)` of a timer take; `out_n:` without `dead_time:` is `Q43015 dead_time_missing`; the solved dead time is the bridge's `t_dead_ctl` and is proved against the bridge's dead-time row (CANON K6b, refutation `C53703 dead_time_short`) (5.1, B5.5) |
| `printf` debugging | timing and stack | the black box, `trace(..)` instrumentation that cannot change behavior (23.3, 27.2) |
| magic numbers; mixed units across modules | nothing enforces units | quantities everywhere; `delay(1000)` is `R25301 kind_mismatch` (7, B7.2) |
| hand-tuning C for speed | folk beliefs | the report's size tree and WCET paths say where the cost is (27.3) |
| no static analysis; warnings off | "it compiles" | there are no warnings and no optional checks; one build (0.1, B29.1) |
| bit-fields for registers; `__packed` structs over buffers | implementation-defined layout, alignment | `layout` with LSB-first fields; `parse` (4, B4.3, B4.4) |
| stack size by guess | nothing measures it | `Q98001 stack_bound_exceeded` from the binary (24.3) |
| `malloc`/`free` in long-running firmware | fragmentation, nondeterminism | no heap; `pool.take() -> ?T` (24.2) |
| recursion | unknowable stack | `Q38001 recursion_in_firmware`; bounded with a variant in the systems profile (37) |
| not reading the errata | errata are published apart from the datasheet | `erratum` in the part profile; `handles(E)` or `Q07001 erratum_unhandled` (16.1) |
| the vendor HAL example as the architecture | demos block and drop errors | the profile is a datasheet, not a HAL; blocking is an effect; errors are values |
| copying a design's "tuned" constants (alpha, dead time, delays) to a new board | they encode the old board | every such constant is derived from a physical declaration (tau, Qg, R*C) and recomputed (10.2, 16.4) |

What makes these approachable rather than merely enforced: the error names the concept and prints the replacement (`Q34203 loop_unbounded_in_budgeted: unbounded loop in a budgeted context; write poll_until(..) within d or await`); the replacement is shorter than the mistake in every card where the mistake has a spelling; `lithos explain <code|slug>` is the long form; `..std.policy` is the starter kit with the safe opinions wired in, and the strict empty `policy { }` is there when a team wants to see every opinion written down.

---

