# 32. Error codes -- stage 2 rows

Status: current

**Stage 2.** Layer: stage 2, THIR (types, units, numerics, stores, LTI, models, modules, ordering). Columns and card letters: [00_intro_and_rules.md](../00_intro_and_rules.md).

| Code | Message | Severity | Layer | Sec | Card |
|---|---|---|---|---|---|
| `Q20001 type_not_allowed_here` | `<type>` cannot stand <where>; <what to write instead> | error | 2 THIR | 0.5 | row |
| `Q20301 spelling_as_outcome_conversion` | .as_outcome() | error | 2 THIR | 2.6 | row |
| `Q20302 spelling_kelvin_as_delta` | retired (decision N14-L707): no trigger remains, plain `K` in a difference slot is the spelling (2.3, N14-L365) and a glued `ddegC` is `R10214 other_language_word`; the row leaves this page in the commit that moves the CODES row to the retired table | error | 2 THIR | 2.6, 7 | row |
| `Q20303 spelling_static_immutable` | immutable static | error | 2 THIR | 2.6, 19.1 | row |
| `Q20304 spelling_set_bits_update` | layout field update x.set_bits(k: v) | error | 2 THIR | 2.6, 15.4 | row |
| `Q20305 spelling_flag_has` | f.has(.a) on flags | error | 2 THIR | 2.6, 6.1 | row |
| `Q20306 spelling_from_bits` | from_bits(raw, .check) | error | 2 THIR | 2.6, 4.1 | row |
| `Q20307 spelling_sensor_shared_mux` | `mux N: shared T from S every d` instead of std.publish | error | 2 THIR | 2.6, 12.5 | row |
| `Q20308 spelling_ohm_r_alias` | R alias of ohm in .qz (220R); it takes the token before the kernel unit checks, which print nothing for it (decision N14-Q182) | error | 2 THIR | 2.3, 2.6 | row |
| `Q20309 spelling_round_half_up` | .round_half_up | error | 2 THIR | 2.6, 8.1 | row |
| `Q20310 spelling_as_option_conversion` | .as_option() | error | 2 THIR | 2.6 | row |
| `Q20311 state_in_angle_brackets` | the state of a handle written in angle brackets (`Flash<Locked>`, `Valve<Closed>`); states stand in [..] after the type (release decisions R2-01, R2-02, R2-06) | error | 2 THIR | 2.6, 19 | row |
| `Q20312 state_bracket_list` | states of a handle joined by a comma in one bracket (`Valve[Closed, Open]`); a bracket holds one state or a set of states (release decision R2-02) | error | 2 THIR | 2.6, 19 | row |
| `Q20313 state_bracket_repeated` | a second bracket after the state bracket of a handle (`Valve[Closed][Open]`) (release decision R2-02) | error | 2 THIR | 2.6, 19 | row |
| `Q20314 spelling_flag_set_bits` | f.set_bits(..) on flags | error | 2 THIR | 2.6, 6.1 | row |
| `Q20315 spelling_ohm_rkm_code` | RKM code with a radix letter (4k7, 2R2) in .qz; it takes the token before the kernel unit checks, which print nothing for it (decision N14-Q182) | error | 2 THIR | 2.3, 2.6 | row |
| `Q20316 spelling_tf_uppercase_type` | Tf<..> where Tf resolves to no user type; needs name resolution, stage 2 | error | 2 THIR | 2.6, 34 | row |
| `Q20318 fact_unknown` | a word in a fact slot, a record value or a reaction action that no row of `std.facts@1` admits for that declaration kind or key; prints the near-miss list | error | 2 THIR | 2.4, 17.1 | row |
| `Q20319 waiver_slug_unknown` | the leading slug of `assume(..)`, `assumed(..)` or `#[allow(..)]` is not in the waiver registry | error | 2 THIR | 2.4, 27.4 | row |
| `Q20320 array_index_spelling` | the C array habit `buf: u8[64]`, `Foo[3]`: any type name followed by an integer-literal index in a type position (release decision R2-02) | error | 2 THIR | 2.6, 19 | row |
| `Q20321 mode_type_state_bracket` | a mode type with a role in the state bracket (`Usart[Tx]`, `Dma[Coherent]`); a mode keeps its angle brackets (release decision R2-06) | error | 2 THIR | 2.6, 19 | row |
| `Q20322 storage_keyword_state` | the old quartzite storage keyword `state` in a task or handle body (`state on: bool = false;`); the word is `static` (release 1 row B4, N14-M252); to repair: replace `state` with `static` | error | 2 THIR | 10.2 | row |
| `Q20323 borrowed_state_set_undecided` | a borrowed handle (`&` or `&mut`) with a set of states and no arrow (`&mut Valve[..]`); what the header promises on the way out is not decided (release decision R2-02) | error | 2 THIR | 2.6, 19 | row |
| `Q20324 spelling_orelse_or_catch` | `orelse` on a `T!E`, or `catch` on a `?T`; the word for an absence is `orelse`, the word for an error is `catch` (decision N14-M266); to repair: write the other word | error | 2 THIR | 2.6, 15.5 | row |
| `Q20325 transition_not_on_mut` | `<f>` is no `&mut`, and nothing else can come back in another state | error | 2 THIR | [1.0, page 7](../../../1.0/07_handles.md) | row |
| `Q20326 store_into_let` | `<x>` is `<a let \| a parameter \| the name of a loop>` and keeps its value; write `var <x>: <T> = ..;` | error | 2 THIR | [1.0, page 6](../../../1.0/06_functions_and_outcomes.md) | row |
| `Q20327 arguments_mismatch` | `<f>` takes `<its parameters with their types>`; here stand `<the arguments>` | error | 2 THIR | [1.0, page 6](../../../1.0/06_functions_and_outcomes.md) | row |
| `Q20328 value_unused` | the value of `<e>` goes nowhere; write `_ = <e>;` if it is not needed | error | 2 THIR | [1.0, page 6](../../../1.0/06_functions_and_outcomes.md) | row |
| `Q20329 circular_definition` | `<name>` needs itself: <name> -> <name> -> <name> | error | 2 THIR | [1.0, page 5](../../../1.0/05_enums_layouts_arrays.md) | row |
| `Q20330 argument_not_constant` | `<argument>` is no constant, and `<parameter>` of `<fn>` asks for one: a number, a `const`, or what is computed from them | error | 2 THIR | [1.0, page 21](../../../1.0/21_library.md) | row |
| `Q20331 parameter_without_lender` | nobody lends `<x>` to `<task or handler>`: write its type without `&` | error | 2 THIR | [1.0, page 7](../../../1.0/07_handles.md) | row |
| `Q20332 type_argument_missing` | nothing here says which type `<x>` has: write it, `<let \| var> <name>: <type> = <value>;` | error | 2 THIR | [1.0, page 6](../../../1.0/06_functions_and_outcomes.md) | row |
| `Q21301 byte_order_missing` | `<field>: <T>` does not say which of its bytes comes first: `be<T>` or `le<T>` | error | 2 THIR | 4.2 | row |
| `Q21302 layout_width_differs` | <the fields have <n> bits, and `<uN>` has <m> \| `<field>: <T>` does not say how many bits it has> | error | 2 THIR | [1.0, page 5a](../../../1.0/05a_bits_and_bytes.md) | row |
| `Q21303 enum_value_invalid` | `<member>` has the number <n>, <which `<other>` has already \| which `<uN>` does not hold \| and `.zero` is the member with the number 0> | error | 2 THIR | [1.0, page 5](../../../1.0/05_enums_layouts_arrays.md) | row |
| `Q21304 type_without_bytes` | `<field>: <T>` has no fixed bytes; a number, an enum or a word of 8, 16, 24, 32 or 64 bits has | error | 2 THIR | [1.0, page 5a](../../../1.0/05a_bits_and_bytes.md) | row |
| `Q22201 storage_layout_migration_missing` | versioned layout without migration | error | 2 THIR | 25 | row |
| `Q22202 storage_non_transactional_store` | non-transactional store for a transactional layout | error, emitted from v1 | 2 THIR | 25 | row |
| `Q22203 storage_layout_changed_same_version` | layout `<n>` differs from the locked release at version `<v>`; bump `version` and add `migrate(from: <v>)` | error, emitted from v0 | 2 THIR | 25 | row |
| `Q22204 storage_version_regressed` | layout `<n>` version `<v>` is below the locked `<w>`; versions only rise | error, emitted from v0 | 2 THIR | 25 | row |
| `Q22205 storage_history_unlocked` | `storage_history` of `<program>` is not locked; run `lithos lock quartzite:<program>.storage_history` and commit before tagging the next release | error, emitted from v0 | 2 THIR | 25 | row |
| `Q23501 pin_drive_mode_unsupported` | drive mode unsupported by the pin's output type | error | 2 THIR | 5.1 | row |
| `Q24801 instant_narrow_stored` | narrow Instant stored in shared or static | error | 2 THIR | 13 | row |
| `Q25002 store_loop_carried_not_affine` | loop-carried store whose step is not affine | error | 2 THIR | 3.1 | row |
| `Q25003 store_trap_under_zero_panic_budget` | trap mode from a written int.compound_assign: trap under panic_sites: 0 | error | 2 THIR | 3.1, 27.1 | row |
| `Q25005 pattern_width_mismatch` | hex/binary pattern wider than the target | error | 2 THIR | 2.3 | row |
| `Q25007 transmute_to_restricted` | transmute to a restricted type | error | 2 THIR | 4.1 | row |
| `Q25008 literal_inexact_float_store` | decimal or const literal not exact in a float destination, no rounding written | error | 2 THIR | 2.3, 9 | row |
| `Q25102 const_not_fit_destination` | const does not fit its destination | error | 2 THIR | 3.1 | row |
| `Q25103 const_not_integer` | const is not an integer | error | 2 THIR | 2.3, 3.1 | row |
| `Q25203 instant_clock_mismatch` | Instants or ticks of different clocks combined | error | 2 THIR | 7, 13, 14.3 | row |
| `Q25205 quantity_type_mismatch` | `<x>` is a `<type>`, and here stands a `<type>`: <a handle fits no other \| behind `&` and `&mut` nothing is converted> | error | 2 THIR | 7 | row |
| `Q25207 logic_op_non_bool` | and/or/not on a non-bool | error | 2 THIR | 2.0, 4 | row |
| `Q25208 bitwise_op_on_bool` | bitwise operator on bool | error | 2 THIR | 2.0, 4 | row |
| `Q25209 condition_not_bool` | `<e>` is a `<T>`, and a condition is a `bool`; write `<e> <!= 0, or the comparison that fits>` | error | 2 THIR | 2.0 | row |
| `Q25212 adc_counts_arithmetic` | arithmetic on ADC counts with a bare integer | error | 2 THIR | 12.1 | row |
| `Q25213 deadline_from_wall_clock` | deadline computed from Wall | error | 2 THIR | 13 | row |
| `Q25215 wrapping_division` | division on a wrapping type | error | 2 THIR | 4.1 | row |
| `Q25216 wire_int_order` | order on a wire integer | error | 2 THIR | 4.1 | row |
| `Q25219 noreturn_on_task` | noreturn on a task, which has no return type | error | 2 THIR | 3.0 | row |
| `Q25251 horizon_short` | counter, timer or `Instant` width wraps inside `budget { mission: d }` | error | 2 THIR | 27.1 | row |
| `Q25303 sensor_map_rounding_missing` | sensor map without a rounding word | error | 2 THIR | 12.1 | row |
| `Q25304 int_runtime_slash` | runtime `/` on an integer or binary fixed dividend by a divisor that is not a compile-time constant; not for a decimal fixed or `pct` dividend, which is `Q25517 pct_form_not_built` | error | 2 THIR | 3.2 | row |
| `Q25305 duration_runtime_slash` | runtime / of a duration by a tick period or duration | error | 2 THIR | 3.1, 13.2 | row |
| `Q25306 calibrate_without_residual` | calibrate field `<f>` states no residual, so the reading's bound is unchanged; add `residual +/-<e> source ".."` | report | 2 THIR | 12.1 | row |
| `Q25402 interval_compare_indeterminate` | indeterminate interval comparison | error | 2 THIR | 11.1 | row |
| `Q25404 anytime_zero_steps` | anytime within d leaves zero steps | error | 2 THIR | 15.6 | row |
| `Q25405 anytime_target_unreachable` | anytime until-target unreachable within the budget | error | 2 THIR | 15.6 | row |
| `Q25409 clamp_bounds_unproved` | `clamp(x, lo, hi)` with `lo <= hi` not proved | error | 2 THIR | 9 | A |
| `Q25501 float_subnormal_in_budgeted_loop` | loop reaching subnormals under a budget without flush | error | 2 THIR | 9.1 | row |
| `Q25502 implicit_int_float_conversion` | `<a>` is an `f32` and `<b>` counts <step>: write `<b>.to(f32<, .round>)`, or `<a>.to(<T>, .round)` | error | 2 THIR | 9.1 | row |
| `Q25504 int_to_float_rounding_missing` | not every value of `<expression>` is an `f32`; write `.to(f32, .round)` | error | 2 THIR | 9.1 | row |
| `Q25505 fixed_scales_mixed` | mixed fixed scales in one operation, store, compare, `min` or `max`, including intermediates and stored values of a rational scale; a store never changes a scale, so a `pct` store of the other width is this code in either direction; the message names the `.to` that aligns, and omits it (saying to narrow the finer operand with a rounding word) when the aligning type would pass 64 bits (decisions N14-L762, N14-L763, N14-L788); a `Duty3` whose binary fields share one scale outside `2^-1..2^-30` is `Q25518 duty3_scale_out_of_range`, never this code; a pct intermediate or rational-scale intermediate at an unequal scale is this code, except that a pct-origin rational one beside or into a fixed is `Q25516 pct_beside_fixed` and an INT-origin one is judged as an INT | error | 2 THIR | 8.1 | row |
| `Q25508 nonfinite_into_state` | `ieee f32` from a port, bus or DMA reaches a `static` update without `.to(f32, .check)` | error | 2 THIR | 9 | A |
| `Q25509 nan_passes_range` | range check `not (x in lo..=hi)` on `f32 \| nan` (use `match` with a `nan` arm) | error | 2 THIR | 9 | A |
| `Q25510 b2b_ulp_on_recurrent_state` | `within n ulp` back-to-back compare on a recurrent observable | error | 2 THIR | 28 | B |
| `Q25511 pct_width_invalid` | `pct<T>` whose argument is not one of the standard integer types `u8 u16 u32 u64 i8 i16 i32 i64`: a width that cannot hold 100 percent, a zero or odd width (`pct<u7>`, `pct<i7>`), a non-integer, a float, a bool, a bare or empty argument (decision [N14-L660](../../../../DECISIONS.md#n14-l660)) | error | 2 THIR | 8.1 | row |
| `Q25512 percent_sign_missing` | a bare number beside a `pct` or stored into a `pct` place (write it with `%`; a lone bare number written to a port is `R25218 bare_int_to_port`); a non-integer constant or a non-constant bare number as a factor of a `pct`; an untyped `const` with a bare-number initializer; a `%` literal in a ratio position (`policy`, `window`, `kill_min`, `+/-`, the arguments of `.rise`) is not refused (decision N14-L761) | error | 2 THIR | 8.1 | row |
| `Q25513 duty_out_of_range` | a duty whose value or interval is not inside 0% to 100% (or the channel's `max:`): a constant duty, a run-time decimal or binary fixed duty on a plain `Pwm`, or a `Duty3` field of a plain `Pwm3`, whose interval is wider than `0%..=max`; a `Saturating` handle clamps and reports instead; an unranged `pct<u8>` is `0%..=255%`, so the refusal names that interval and the fix is `.to(Duty, .round, .sat)` | error | 2 THIR | 5.1a, 8.1 | row |
| `Q25514 range_invalid` | a ranged percent type whose interval is empty, is not a percent interval such as `0%..=100%`, has a bound that is not a whole count of its width (0.01% for `u16`, 1% for `u8`), or leaves the width's own interval; an off-step bound is this code only, never `R25009 fixed_precision_lost` | error | 2 THIR | 8.1 | row |
| `Q25515 sat_product_past_63_bits` | `a *\| b` or `x *\|= e` whose exact product has interval corners past 63 bits (narrow an operand with `.to` and a mode, or give it an interval) | error | 2 THIR | 3.1 | row |
| `Q25516 pct_beside_fixed` | `pct<uN>` and a `fixed` value in one operation or store with no `.to` (also at equal scale; write `.to(T)`); also `.to` between a `pct` and a binary fixed; `.to` between a `pct` and a decimal fixed is built and exact at equal scale | error | 2 THIR | 8.1 | row |
| `Q25517 pct_form_not_built` | a valid `pct` form the compiler does not build (`pct<u32>`, `pct<u64>`, signed `pct<iN>`, a `Duty3` of `pct` fields, `pid` over `pct`, division of a `pct` or decimal fixed by any non-constant divisor, division by a `pct`, `.wrap` on a decimal scale or target, `.wrap`, `.trap` or `.check` on a `pct`, `.trunc` of a possibly negative source, sqrt, sin, cos, quotient or remainder on a decimal scale, `.trap` or `.check` on a decimal target, a typed integer beside a `pct` in `+ - compare min max` or a run-time typed integer in `*` with a `pct`, a `%` literal of more than 4 written places or a bare `let` of 1, 3 or 4 places, a decimal-scale mantissa that fits neither `i32` nor `u32`, unary plus, minus or `abs` of a `pct`, a `.sum()` of `pct` values, a division word on a decimal fixed or `pct`, a `.to` of a `pct` to or from an integer, `f32`, quantity, `Band` or `bool`, a shift or bitwise operator on a `pct`, a rational-scale intermediate of pct origin in any form other than the exact ones, a `pct` intermediate at a scale other than 10^-2 and 10^-4 in an operator, compare, min or max, a `.trunc` of a possibly negative rational-scale source of pct or decimal origin (the decimal-scale mantissa case keeps this code and says decimal scale; decision N14-L789), and every form of the Decimal forms by code table of s08 in its first column); the message names the form; where a workaround exists it names it, and for a division by a non-constant divisor it says there is none in v0 and names a constant divisor or a binary fixed source | error | 2 THIR | 8.1 | row |
| `Q25518 duty3_scale_out_of_range` | a `Duty3` whose binary fields share one scale outside `2^-1..2^-30` (decisions N14-L648, N14-L780, N14-L791); the message names the allowed range and the scale found, and for an integer or binary field of a value already in `0..=1` the remedy `.to(uq<1, 15, 0..=1>, .round, .sat)` (the `.sat` is accepted and has no effect when the source interval is already inside `0..=1`); a scaled integer such as `raw * 10_000 / 4095` drops the factor first (8.1.1, B8.3); a `Duty3` of pct fields is `Q25517 pct_form_not_built`, never `Q25518 duty3_scale_out_of_range` (decisions N14-L648, N14-L780) | error | 2 THIR | 8.1 | row |
| `Q25519 fixed_sign_mixed` | a sign kind change: a signed fixed with an unsigned fixed (or an unsigned-origin signed interval) in one operation, compare, `min`, `max` or store with no `.to`, or unary minus or `abs` of an unsigned-origin value, or a signed-origin or unsigned-origin intermediate stored or compared with the other origin; never a code at a `.to`; write `.to(T)` (decisions N14-L762, N14-L788) | error | 2 THIR | 8.1 | row |
| `Q25520 pct_beside_quantity` | a `pct` value in one operation or store with a `Band`, a quantity, a ratio constant or a typed dimensionless band outside a ratio-literal position; beside an `f32` it is `Q25502 implicit_int_float_conversion`, beside a bare integer `Q25512 percent_sign_missing` (decision N14-L761) | error | 2 THIR | 8.1 | row |
| `Q25521 fixed_range_invalid` | a ranged binary fixed target whose interval is empty, leaves the width's range or has a bound off `2^-n` (decision N14-L764) | error | 2 THIR | 8.1 | row |
| `Q25523 fixed_form_not_built` | a binary fixed operator form that is not built: a shift, bitwise, wrapping or saturating operator or remainder, or a binary or decimal fixed beside a `Band` or a quantity, or a binary fixed beside a decimal `fixed`, or a decimal signed beside or stored into a decimal unsigned, or an integer, quantity or `Band` stored into a binary fixed or decimal fixed, or `.to` of a quantity, `Band` or `bool` into a binary fixed or decimal fixed, or `+ - compare min max` with an integer, or `*` by a run-time integer, or a ranged binary fixed as an operand (provisional), or `.trap` or `.check` on a binary fixed target, or a `Duty3` field that is decimal or not a fixed value, or unary plus, minus, `abs` or `~` of a decimal fixed or of a binary fixed (`~`), or `.to` between a decimal fixed and an integer or a binary fixed, or an integer beside a decimal fixed, or sqrt, sin or cos of a binary fixed, or a division word other than the built ones on a binary fixed or with a binary fixed, decimal, quantity or `Band` divisor, or a rational-scale intermediate times a non-constant or in any form other than the exact ones, or a `.trunc` of a possibly negative rational-scale source of binary origin, or `.trap` or `.check` on an integer target from a binary fixed, or a non-constant bare number times a binary fixed or decimal, or an INT-origin rational intermediate beside anything but an equal-scale INT-origin one (decisions N14-L788, N14-L789, N14-L790); `*` by a compile-time constant integer is exact and built; each remaining form re-opens only by a new numbered decision | error | 2 THIR | 8.1 | row |
| `Q25530 not_printable` | `<value>` has no text: <an `f32` wants its digits, `{x:.2}` \| <a layout, an array, a handle> is printed by its parts \| an angle that goes round as `{a.signed()}`> | error | 2 THIR | [1.0, page 4a](../../../1.0/04a_bounds_and_printing.md) | row |
| `Q25522 fields_mismatch` | `<layout>` has the fields <list>; `<field>` is <missing, unknown, there twice, or without its name> | error | 2 THIR | 5.1a | row |
| `Q25601 filter_unit_mismatch` | filter H units do not match the sample or binding | error | 2 THIR | 10.2, 34 | row |
| `Q25602 hyst_filter_on_bool` | hyst with filter (bool has no filter) | error | 2 THIR | 10.2, 34 | row |
| `Q25603 sensor_threshold_in_clipped_band` | threshold in a sensor's clipped band | error | 2 THIR | 12.2 | row |
| `Q25604 hyst_edges_crossed` | `<name>` becomes true at <a> and false at <b>: <b> has to lie <above or below> <a> | error | 2 THIR | 10.2 | row |
| `Q25605 hyst_edge_unreachable` | no value of `<T>` is surely <below or above> <x>, so `<edge>` never holds | error | 2 THIR | 10.2 | row |
| `Q25606 sensor_rails_below_noise` | rails(k) narrower than the declared noise | error | 2 THIR | 12.2 | row |
| `Q25607 sensor_oversample_no_dither` | oversampling without dither | error | 2 THIR | 12.2 | row |
| `Q25608 debounce_below_bounce` | `<net>` can bounce for <time>, and `debounce(<d>)` is shorter | error | 2 THIR | 10.2 | row |
| `Q25609 period_unknown` | `<task>` has no period, and `<fn or store mode>` counts in periods; give its run line an `every`, or start it from a timer | error | 2 THIR | 10.2, 34 | row |
| `Q25611 hyst_point_too_far` | `<edge>` is certain only <below or above> <point>, <distance> from its limit; `trip_within` allows <time or value> | error | 2 THIR | 10.2 | row |
| `Q25612 hyst_edge_not_certain` | `<edge>` can hold while the true value lies on the other side: write `hi < <x>` or `lo > <x>` | error | 2 THIR | 10.2 | row |
| `Q25613 hyst_is_fed` | `<name>` is a truth value and is fed with a number: `<name>.feed(<v>);` | error | 2 THIR | 10.2 | row |
| `Q25701 store_orthonormality_bound_exceeded` | store exceeds an orthonormality or error bound | error | 2 THIR | 14.3 | row |
| `Q25704 rotation_plus_non_tangent` | rotation + non-tangent (rot3 + mat) | error | 2 THIR | 14.3 | row |
| `Q25706 shape_broadcast` | broadcasting | error | 2 THIR | 14.1 | row |
| `Q25707 slice_notation_wrong` | bits are `<x>[7:4]`, two constants, the higher one first; elements are `<t>[4..8]` | error | 2 THIR | 4.1, 14 | row |
| `Q25708 matrix_structure_word_missing` | store into a structured matrix type without a structure word | error | 2 THIR | 14.2 | row |
| `Q25709 vec_entry_name_duplicate` | name used twice in one vec units list | error | 2 THIR | 40.1 | row |
| `Q25710 vec_row_literal_name_unknown` | row literal names an entry the target type lacks | error | 2 THIR | 40.1 | row |
| `Q25711 vec_row_literal_row_missing` | row literal omits an entry of the target type | error | 2 THIR | 40.1 | row |
| `Q25712 vec_row_literal_order` | row literal names out of the target type's order | error | 2 THIR | 40.1 | row |
| `Q25713 vec_entry_name_is_member` | vec units entry named like a member of vec | error | 2 THIR | 40.1 | row |
| `Q25714 kernel_approx_unbounded` | a profile-supplied kernel implementation that is not bit-equal to the reference states no error class | error | 2 THIR | 14.5 | row |
| `Q25715 element_type_not_first` | a `vec`, `mat`, `qr`, `banded`, `chol`, `spd` (or sibling) type has a size where the element type goes; the element type comes first, then the sizes | error | 2 THIR | 14.1 | row |
| `Q25801 pipe_head_fallible` | `<e>` can be `<none and the errors by name>`, and `\|>` hides that; write `!>` | error | 2 THIR | 15.3 | row |
| `Q25802 fallible_used_as_plain` | fallible value used as a plain value | error | 2 THIR | 15.3, 23.1 | row |
| `Q25803 chain_plain_mark_adds_member` | `<f>` can be `<none and the errors by name>`, and `\|>` hides that; write `!>` | error | 2 THIR | 15.3 | row |
| `Q25804 chain_error_mark_adds_nothing` | nothing can go wrong in this step; write `\|>` | error | 2 THIR | 15.3 | row |
| `Q25805 try_member_not_in_set` | `error.<X>` would leave `<f>`, whose header has `<its errors>`; add it there, or answer it here | error | 2 THIR | 15.5 | row |
| `Q25806 try_none_not_in_set` | `none` would leave `<f>`, whose header has no `?`; write `?<T>` there, or answer it here | error | 2 THIR | 15.5 | row |
| `Q25807 try_in_no_set_function` | `<f>` gives a plain `<T>`, so nothing can leave it by `try`; answer it here, or write `<T>!<E>` in the header | error | 2 THIR | 15.5 | row |
| `Q25830 optional_and_error_nested` | an optional and an error nested in a written type, `(?U)!E` or `?(U!E)`; write `?U!E` | error | 2 THIR | 15.3 | row |
| `Q25831 match_case_missing` | no arm takes `<up to three values or cases>` | error | 2 THIR | [1.0, page 6](../../../1.0/06_functions_and_outcomes.md) | row |
| `Q25832 match_arm_never_reached` | nothing gets to this arm: `<the arms above take it all \| error.X cannot come here>` | error | 2 THIR | [1.0, page 6](../../../1.0/06_functions_and_outcomes.md) | row |
| `Q25833 missing_return` | a way through `<f>` ends here without a value, by line `<l>`; write `return <a T>;` | error | 2 THIR | [1.0, page 6](../../../1.0/06_functions_and_outcomes.md) | row |
| `Q25834 function_without_body` | `<f>` is called in line `<l>` and has no body | error | 2 THIR | [1.0, page 6](../../../1.0/06_functions_and_outcomes.md) | row |
| `Q25808 outcome_optional_ok_with_none` | none variant written in an outcome with an optional ok type | error | 2 THIR | 15.3 | row |
| `Q25809 chain_step_none_into_optional_ok` | none variant produced by a chain step into an optional ok | error | 2 THIR | 15.3 | row |
| `Q25810 type_argument_is_outcome` | `<T>` would be `<?u8>`, an outcome; a type parameter stands for a plain type | error | 2 THIR | 15.3, 15.5 | row |
| `Q25811 error_set_inferred_at_boundary` | `<f>` is `pub`, so its header names the errors: `<T>!(<the list>)` | error | 2 THIR | 23.1 | row |
| `Q25812 error_set_name_clash` | error-set name clashes with a member or another set | error | 2 THIR | 23.1 | row |
| `Q25813 error_set_undeclared` | set expression names an undeclared set | error | 2 THIR | 23.1 | row |
| `Q25814 error_member_payload_restated` | error member payload stated differently from the owner module declaration | error | 2 THIR | 23.1 | row |
| `Q25815 outcome_op_on_non_outcome` | `<e>` is always there and cannot fail, so there is nothing for `<word>` to answer | error | 2 THIR | 15.5 | row |
| `Q25829 orelse_is_try` | `orelse return none` on a `?T` where a none may leave the body, or a `match` whose every arm hands its case on as it is; write `try` | error | 2 THIR | 15.5 | row |
| `Q25818 absent_and_failed_joined` | `orelse` or `catch` on a `?T!E`; write a `match`, or `try` | error | 2 THIR | 23.1 | row |
| `Q25817 error_member_bare_name_ambiguous` | bare member name that two modules members share, in a set or signature | error | 2 THIR | 23.1 | row |
| `Q25901 dispatch_else_if_chain` | else-if chain over a non-exclusive snapshot | error | 2 THIR | 6.1 | row |
| `Q25902 dispatch_single_member_match` | single-member match patterns on a set | error | 2 THIR | 6.1 | row |
| `Q26001 lti_domain_mixed` | s-domain and z-domain mixed | error | 2 THIR | 34.1 | row |
| `Q26002 lti_discretization_word_missing` | discretization without its word | error | 2 THIR | 34.2 | row |
| `Q26003 lti_foh_on_actuator` | foh discretization applied to an actuator path | error | 2 THIR | 34.2 | row |
| `Q26004 filter_quantized_unstable` | filter unstable after coefficient quantization | error | 2 THIR | 34.3 | row |
| `Q26005 filter_discretization_destabilizes` | discretization moves a stable pole outside the unit circle | error | 2 THIR | 34.2 | row |
| `Q26006 filter_direct_form_high_order` | direct form above order 2 in fixed point | error | 2 THIR | 34.3 | row |
| `Q26007 filter_state_wrap` | wrap on a recursive filter state | error | 2 THIR | 34.3 | row |
| `Q26008 filter_deadband_above_tolerance` | dead-band bound above the declared tolerance | error | 2 THIR | 34.3 | row |
| `Q26009 filter_overflow` | filter internal node can overflow | error | 2 THIR | 34.3 | row |
| `Q26010 filter_accumulator_width` | filter accumulator width bound exceeded | error | 2 THIR | 34.3 | row |
| `Q26101 timer_arm_below_minimum` | arm_in below the profile minimum | error | 2 THIR | 13.1 | row |
| `Q26201 require_refuted` | `<name>` does not hold for every value: `<left side>` is <band>, asked is <relation> <band> | error | 2 THIR | 27.4 | row |
| `Q26202 require_reads_running_value` | `<name>` asks for `<value>`, which only the running program knows; write it as an `expect` of a test | error | 2 THIR | 27.4 | row |
| `Q26203 const_fn_error` | const fn error at compile time | error | 2 THIR | 27.4 | row |
| `Q26204 kernel_certificate_refused` | kernel pack refuses to build a certificate | error | 2 THIR | 34.4, 36 | row |
| `Q26205 const_eval_fuel_exceeded` | compile-time evaluation exceeded policy.const_eval.fuel steps | error | 2 THIR | 15.1 | row |
| `Q26301 model_box_malformed` | box names a row twice, omits one, or gives an open or wrong-unit interval | error | 2 THIR | 40.2 | row |
| `Q26302 model_point_malformed` | at names a row twice, omits one, or lies outside the box, or at_tol names an unknown row or one twice | error | 2 THIR | 40.2 | row |
| `Q26303 model_not_equilibrium` | sup \|f(at)\| over the parameter box exceeds at_tol for a row | error | 2 THIR | 40.3 | row |
| `Q26304 model_not_differentiable_at_point` | kink or switching point of the model at the linearization point | error | 2 THIR | 40.3 | row |
| `Q26305 model_residual_unboundable` | the trusted check cannot bound the residual | error | 2 THIR | 40.3 | row |
| `Q26306 model_discontinuity_unwaived` | discontinuous primitive in the box without assume(discontinuous) | error | 2 THIR | 40.3 | row |
| `Q26307 model_closed_loop_gap` | closed-loop gap over its bound | error | 2 THIR | 40.4 | row |
| `Q26308 model_hand_residual_below_bound` | hand residual smaller than the proved bound | error | 2 THIR | 40.6 | row |
| `Q26309 model_hand_plant_unlinked` | hand ss feeding a certificate with no link or waiver under plant_must_be_derived | error | 2 THIR | 40.6 | row |
| `Q26310 model_algebraic_loop` | closed kinematic chain or DAE model | error | 2 THIR | 40.0 | row |
| `Q26311 model_deriv_element_not_real` | d_dt of a fixed or non-numeric element | error | 2 THIR | 40.2 | row |
| `Q26312 model_fidelity_waiver_missing` | certificate rests on a derived plant with no model_fidelity assumption | error | 2 THIR | 40.5 | row |
| `Q26313 model_option_out_of_range` | split below 1 or a negative at_tol in linearize | error | 2 THIR | 40.2 | row |
| `Q26314 model_function_not_pure` | f or h of a model not declared pure fn | error | 2 THIR | 40.2 | row |
| `Q26401 filter_realization_missing` | filter binding with no realization word and no program-named policy.filter.realization | error | 2 THIR | 34.3 | row |
| `Q26402 filter_rounding_missing` | fixed-point filter binding with no rounding word | error | 2 THIR | 34.3 | row |
| `Q26403 filter_state_sat_missing` | recursive filter state with no written sat | error | 2 THIR | 34.3 | row |
| `Q26404 filter_sections_missing` | sos realization with neither sections([..]) nor sections(derived) | error | 2 THIR | 34.3 | row |
| `Q26405 filter_output_timing_missing` | filter binding with no output(.end_of_release \| .next_release) | error | 2 THIR | 34.2, 34.3 | row |
| `Q26406 lti_tustin_prewarp_missing` | .tustin without prewarp: f or prewarp: none | error | 2 THIR | 34.2 | row |
| `Q26407 lti_matched_dc_correct_missing` | .matched without dc_correct: yes or no | error | 2 THIR | 34.2 | row |
| `Q26408 control_margin_bound_missing` | margin require with no written bound | error | 2 THIR | 34.5 | row |
| `Q26409 control_loop_without_net` | margin require on a loop with no net.tf factor and no loop_nets waiver | error | 2 THIR | 34.5 | row |
| `Q26410 dft_sample_interval_missing` | dft with no ts: | error | 2 THIR | 34.7 | row |
| `Q26411 lti_roots_inline` | .poles() or .zeros() used inline before the root isolator lands | error | 2 THIR | 34.1 | row |
| `Q26412 control_producer_inline` | producer (lqr, lqe, invariant_set) called as a const fn, not derived | error | 2 THIR | 34.0 | row |
| `Q26413 lti_frequency_above_nyquist` | z-domain response read at a frequency outside 0Hz..=fs/2 | error | 2 THIR | 34.7 | row |
| `Q26414 dft_window_missing` | dft with no window: | error | 2 THIR | 34.7 | row |
| `Q26415 dft_norm_missing` | `dft` or `idft` without `norm:` (write `.sum`, `.unitary`, `.mean` or `.ct_density`) | error | 2 THIR | 34.7 | row |
| `Q26416 filter_sections_mismatch` | the product of the `sections([..])` elements is not the bound transfer function `H`, or an element has order above 2 or another domain or `ts` (decision N14-Q180) | error | 2 THIR | 34.3 | row |
| `Q26501 state_lifecycle_incomplete` | filter, integrator or reference-model `static` in a task of a program with a `mode` block lists event `<e>` in neither a reaction (`on [..] -> ..`) nor `carry_over`, or a `limiter` or `rate_limit` call that is not the entire right-hand side of a plain `=` assignment to a whole `static` (10.2; assign the call alone to a `static` with `=`) | error | 2 THIR | 10.2 | A |
| `Q26502 saturation_unobserved` | integrating state downstream of a `Saturating` output consumes no saturation face | error | 2 THIR | 34 | A |
| `Q26701 package_cycle` | `<package>` uses `<package>`, and that uses `<package>` again | error | 2 THIR | 16.1 | row |
| `Q26702 private_item_used` | `<item>` is not `pub` in `<package>` | error | 2 THIR | 16.1 | row |
| `Q26703 import_shadowed` | local item with the name of an imported item | error | 2 THIR | 16.1 | row |
| `Q26704 init_order_cycle` | top-level `let` reads another through a cycle | error | 2 THIR | 16.1 | row |
| `Q26705 private_reexported` | `pub use` of an item that is not `pub` in its own module | error | 2 THIR | 16.1 | row |
| `Q26706 variant_gated_name_used` | reference to a name imported by a `use` gated to another variant (names the gating variant) | error | 2 THIR | 16.1 | row |
| `Q27001 pin_initial_restated` | program restates a pin initial its net's `safe` clause gives | error | 2 THIR | 5.1, 16.3 | row |
| `Q27002 pin_pull_cleared` | program reconfigures, or writes the pull or mode field of, a pin the board binds `as gpio.in_pu` or `as gpio.in_pd` | error | 2 THIR | 5.1, 16.1 | row |
| `Q27201 decision_adc_rails_missing` | adc rails undecided | error | 2 THIR | 12.2, 27.5 | row |
| `Q27202 decision_compound_assign_mode_missing` | x += e on a binding with no store mode while policy.int.compound_assign is unset | error | 2 THIR | 3.1, 27.5 | row |
| `Q27203 decision_rot3_err_bound_missing` | rot3 store checked while policy.rot3.err_bound is unset | error | 2 THIR | 14.3, 27.5 | row |
| `Q27205 decision_anytime_diverges_after_missing` | contract-free anytime fn without diverges_after while the policy entry is unset | error | 2 THIR | 15.6, 27.5 | row |
| `Q27206 debounce_not_whole_stores` | `<task>` stores every <T>, and <d> are <n> stores; write `<whole time>`, or `debounce(<d>, .ceil)` | error | 2 THIR | 10.2 | row |
| `Q27207 decision_oversample_path_missing` | oversample n on a part with a hardware oversampler and no via: .hw \| .mean | error | 2 THIR | 12.2 | row |
| `Q27208 decision_sensor_ready_path_missing` | part channel with both a ready pin and a ready status and no `ready:` | error | 2 THIR | 12.3 | row |
| `Q27209 part_mode_missing` | `<part>` has several modes; write `mode:` with one of <list> | error | 2 THIR | 12.3 | row |
| `Q27210 decision_store_strategy_missing` | persistent layout with two legal store strategies and none written | error | 2 THIR | 25 | row |
| `Q27211 trip_within_missing` | `<v>` has a bound, so `<name>` changes later than at <a> and <b>; say how much later is right: `trip_within: <value>` | error | 2 THIR | 10.2 | row |
| `Q27212 part_mode_unknown` | `<part>` has no mode `<mode>`; it has <list> | error | 2 THIR | 12.3 | row |
| `Q27213 decision_cal_invalid_missing` | calibration `<r>` states no `on .invalid`; write `on .invalid -> <mode>`, or `on .invalid -> defaults assumed(because: "..", expires: "..")` | error | 2 THIR | 25.1 | row |
| `Q27214 cal_field_unsourced` | calibration field `<f>` has no source; write `from measure(<step>, map: .., neutral: <v>)` or `from external("<who>")` | report (error under `--release`) | 2 THIR | 25.1 | row |
| `Q27215 decision_nvm_policy_missing` | claim of a part with `persist` configuration fields and no `nvm:` argument; write `nvm: verify` or `nvm: program(max: n)` | error | 2 THIR | 12.3 | row |
| `Q27302 setting_range_missing` | stored tunable field with no `where` range | error | 2 THIR | 25 | row |
| `Q27303 claim_cal_dependent` | claim `<c>` holds for only part of the declared interval of calibration field `<f>` | error | 2 THIR | 25 | B |
| `Q28001 pointer_cross_space_assign` | cross-space pointer assignment | error | 2 THIR | 24.1 | row |
| `Q28501 untrusted_used_unparsed` | untrusted value used unparsed | error | 2 THIR | 26 | row |
| `Q28502 hardened_if_on_bool` | hardened if on a plain bool | error | 2 THIR | 26 | row |
| `Q28503 secret_literal_in_source` | secret literal in source | error | 2 THIR | 26 | row |
| `Q29001 sys_asm_clobber_undeclared` | inline intrinsic with an undeclared clobber | error | 2 THIR | 37 | row |
| `Q29002 pool_exhaustion_unhandled` | pool or slab take whose none outcome is not handled | error | 2 THIR | 37 | row |
| `Q29101 ordering_unspecified` | operation on a lockfree object without an ordering word | error | 2 THIR | 41.5 | row |
| `Q29102 ordering_word_not_admitted` | ordering word the operation does not admit | error | 2 THIR | 41.5 | row |
| `Q29103 mixed_plain_marked_access` | plain access to a lockfree object | error | 2 THIR | 41.5 | row |
| `Q29104 rcu_domain_mismatch` | rcu_read region domain differs from the slot's domain | error | 2 THIR | 41.7 | row |
| `Q29105 ordering_no_hw_lowering` | fence or marked access of a lockfree object reachable from two cores, no ordering lowering fact in the profile | error | 2 THIR | 41.5 | row |
| `Q29106 ordering_table_row_unverified` | lowering would come from a fence-table row with no passing litmus evidence | error | 2 THIR | 41.5 | row |
| `Q29107 ordering_single_core_lowering_missing` | marked access, RMW or fence on a single-core profile without ordering_lowering: compiler_barrier | error | 2 THIR | 41.5 | row |
| `Q29201 extern_convention_missing` | extern wrapper with no errno or errptr convention | error | 2 THIR | 41.10 | row |
| `Q29202 provenance_from_integer` | raw pointer made from an integer outside region.at | error | 2 THIR | 41.8 | row |
| `Q29203 extern_contract_incomplete` | `<name>` does not say <how long a call runs \| how much stack it needs \| who answers for its numbers>; <how to find it>, then write `<budget 20us \| stack 64B \| assumed("..", expires: 2027-06)>` | error | 2 THIR | 41.10a | row |
| `Q29204 extern_export_unreached` | `export "C" fn <f>` is listed by no foreign function's `calls(..)`; add it to the function that calls it | error | 2 THIR | 41.10a | row |
| `Q29205 type_not_for_c` | a C function cannot take or give `<type>`: <why>; write `<the type that goes>` | error | 2 THIR | [1.0, page 19](../../../1.0/19_c_functions.md) | row |
| `Q29206 c_function_has_two_callers` | `<name>` remembers something between two calls, `<variable>` in `<file>`, and `<context>` and `<context>` both call it: one could come in the middle of a change; call it from one of them | error | 2 THIR | [1.0, page 19](../../../1.0/19_c_functions.md) | row |
| `Q29901 lint_decided_compare` | `<comparison>` is always <true or false>: `<name>: <T>` goes from <least> to <greatest> | error | 2 THIR | 4.2, 27.5 | row |
| `Q29902 lint_error_absorb` | an error set or none absorbed by a default arm | lint (std: report) | 2 THIR | 23.1 | row |
| `Q29903 error_set_gained_member_absorbed` | a member an error set gained is absorbed by an existing `catch`, `error(e)` arm or `_` arm | error | 2 THIR | 23.1 | row |
