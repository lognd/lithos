# Quartzite corpus defects, gap pass 2 (middle third, Q25805..Q34313)

Status: current

Ticket ~NF2WYRB. Spec problems met while writing the 239 cases of the middle third of the quartzite
missing list (66 full, 173 stubs). Each item needs a spec decision row; nothing here edits the spec.
Cards link here; the stub reasons in each `card.md` name the item.

## Items

1. **D1 `Q25810 try_none_into_optional_ok` has no reachable source.** 15.3 and 15.5 say a `try`
   widening can produce `?(?U)`, but a written `?(?U)` is `Q25808 outcome_optional_ok_with_none`
   and a `try` of none under a signature with no leading `?` is `Q25806 try_none_not_in_set`. Only a
   generic instantiation (`-> ?V!auto` with `V = ?u8`) seems to reach it; the spec should say so and
   give the source.
2. **D2 local modules are undefined.** `Q26701 module_cycle`, `Q26702 private_item_used`,
   `Q26703 import_shadowed`, `Q26704 init_order_cycle`, `Q26705 private_reexported` and
   `Q26706 variant_gated_name_used` cite 16.1, which mentions none of them and defines no local
   module, `pub`, `pub use`, local `use` or variant gating. `Q25811 error_set_inferred_at_boundary`
   ("public read_cfg") and `Q25817 error_member_bare_name_ambiguous` (two modules) depend on the
   same missing syntax.
3. **D3 `Q25813 error_set_undeclared` has no predicate.** 23.1 lets a member be introduced by being
   named (a member written only in a signature has no payload), so a set expression naming an
   unknown name declares a member, and no source names an "undeclared set".
4. **D4 `Q34123 error_dropped_on_return` contradicts accepted programs.** Defined only by its row:
   "bare `orelse return` or `orelse {}` over `T!E` or `?T!E` in a periodic or interrupt context".
   Section 1's `monitor` (`batt.read() within 2ms orelse return;`, `every 1s`) and the CARDS
   `Q26502 saturation_unobserved` accept source (`ia.read() orelse return`, `every 50us`) are that
   shape and are meant to build.
5. **D5 one failure path, two codes, no precedence.** 32 says one predicate, one code; these pairs
   both match one source and no order is stated:
   - `Q34002 effect_spins_in_interrupt` and `Q34203 loop_unbounded_in_budgeted` (a handler has a budget);
   - `Q34008 effect_spins_in_lock` and `Q34204 loop_unbounded_in_lock`;
   - `Q34011 effect_spins_in_atomic` and `Q34206 loop_unbounded_in_atomic`
     (15.1: a loop with no C6 trip bound is `spins`; 21.3: the loop rule applies inside every lock and
     atomic body);
   - `Q34015 effect_sleeps_in_budgeted_hold` and `Q34111 hold_untimed_suspension` (21.1: a
     `sleep_until` in any hold is untimed);
   - `Q34214 await_cond_reads_no_shared` and `Q34218 await_cond_source_not_shared` (a cond reading a
     local), and a constant cond also meets `Q29901 lint_decided_compare`.
   The stubs stay until a precedence is written (21.1 already states one for the hold codes).
6. **D6 wait-liveness codes (C1, 21.1).** `Q34211`, `Q34216`, `Q34217`, `Q34219`, `Q34221` to
   `Q34239` are path properties of the wait-for graph with no example source each; a minimal program
   for one reaches a neighbour (`Q34220 wait_no_wake_action` and the others) with no stated order
   beyond the hold codes. A card per code, or a precedence list like the hold one, is needed.
7. **D7 the 21.6 card for `Q34107 hold_await_writer_holds_same` is untimed.** The card writes
   `hold cfg { await flag.read(); }`; 21.1 says an untimed suspension in a hold body is
   `Q34111 hold_untimed_suspension` whatever its wakers, and (under `timing: measured`) a hold without
   `within d` is `Q34602 timing_hold_within_missing`. The full case here writes the timed form
   (`hold c within 2ms { await f.read() within 1ms orelse return; }`).
8. **D8 `sections([..])` has no shown element form.** 34.3 and the 34.6 card write `sections([..])`
   and `sections([(p1, z1), (p2, z2)])` without saying how a pole or zero value is written in v0
   (root isolation is v0.5); `sections(derived)` is v0.5. The `Q26404 filter_sections_missing`
   accept therefore switches the first-order filter to `realization(.df1)` instead of the card fix.
9. **D9 fixture gaps.** The CARDS prelude board `esc_a` lists chains, bridges, `adc1`, `adc2`,
   `tim1` and `iwdg` only; 42 stubs here need a part, bus, DMA stream, region, sleep table, clock or
   watchdog hardware fact the fixture does not give (each stub names it). A fuller `esc_a` carry, or
   board variants per family, would let them become full cases.
10. **D10 profile-only codes.** 32 stubs are systems or kernel profile codes (37, 41) and 16 are model or plant codes
    (40, 34.5); the case conventions define only the esc_a firmware prelude. A systems-profile and a model
    prelude are needed.

## Assumptions the full cases make (not defects, recorded for the first run)

- A source `source rx_edge: event(board.exti5) max_rate 9.6kHz on_storm .mask_for(1ms);` and an
  arrow `rx_edge -> h() budget 2us;` give a handler context, as in the `Q34712 storm_unhandled` case.
- `await` (an event or a cond) and `hold` are `waits`; `sleep_until` is `sleeps` (15.1, 21.1).
- `x.to(u8, .sat)`, `+|=` and `+%=` are the saturating and wrapping spellings (3.2 card).
- An `on e` task is `rx_edge -> run sample() deadline 1ms budget 5us;` (20.1 trigger arrow).
- The primary span of a `try`, `orelse` or `await` diagnostic starts at that expression; of a
  filter-binding code at the state name (as `Q26502 saturation_unobserved` does).
