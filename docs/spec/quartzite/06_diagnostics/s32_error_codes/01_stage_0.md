**Stage 0.** Layer: stage 0, the fact database (profile, board netlist, artifacts, routing, clocks, release gates). Columns and card letters: [00_intro_and_rules.md](00_intro_and_rules.md).

| Code | Message | Severity | Layer | Sec | Card |
|---|---|---|---|---|---|
| `Q00001 tier_profile_feature_not_in_tier` | profile construct outside tier | error | 0 fact DB | 0.5 | row |
| `Q00807 carry_missing` | `derived` call with no artifact at its path | error | 0 fact DB | 27.6 | row |
| `Q00808 producer_call_not_derived` | producer outside std.control and root finding called without `derived` | error | 0 fact DB | 27.6 | row |
| `Q00809 carry_claim_unverified_in_require` | require whose proof needs an unverified carry claim | error | 0 fact DB | 27.6 | row |
| `Q00811 search_not_total_unpinned` | stage-0 search with no total tie-break and no artifact pinning its result | error | 0 fact DB | 27.5, 27.6 | row |
| `Q00812 baseline_choice_changed` | inline search choice differs from the accepted report | error | 0 fact DB | 27.6 | row |
| `Q01201 channel_clear_by_read_same_transaction` | channel reads a clear_by(read R) field and R in one transaction | error | 0 fact DB | 12.3 | row |
| `Q01202 device_sticky_status_uncleared` | sticky status read as current without a dominating clear | error | 0 fact DB | 12.3 | row |
| `Q01203 device_bank_select_missing` | banked register accessed without a dominating bank select | error | 0 fact DB | 12.3 | row |
| `Q02101 entry_fact_destroyed` | fact destroyed by entry state relied on | error | 0 fact DB | 16.2 | row |
| `Q03301 route_none` | no route exists | error | 0 fact DB | 22.2 | row |
| `Q03302 exti_line_shared` | two pins share one EXTI line | error | 0 fact DB | 5.2 | row |
| `Q03303 exti_lines_exhausted` | EXTI lines exhausted | error | 0 fact DB | 5.2, 22.2 | row |
| `Q03304 event_channels_exhausted` | event channels exhausted | error | 0 fact DB | 22.2 | row |
| `Q03305 dma_streams_exhausted` | DMA streams exhausted | error | 0 fact DB | 22.2 | row |
| `Q03306 vector_unknown` | unknown source <s>; candidates: <list> | error | 0 fact DB | 20.2 | row |
| `Q03307 arrow_edge_on_level_source` | edge user on a net driven by a level output (the other direction is `Q03308 arrow_level_on_edge_source`) | error | 0 fact DB | 5.2, 22.2 | row |
| `Q03308 arrow_level_on_edge_source` | level user on a net driven by an edge-only generator (the other direction of `Q03307 arrow_edge_on_level_source`; netlist and part check) | error | 0 fact DB | 22.2 | row |
| `Q03309 level_irq_unacked` | level-triggered line whose clearing action the handler never performs | error | 0 fact DB | 22.3 | row |
| `Q03310 chain_type_mismatch` | arrow chain whose stages disagree on element type or rate | error | 0 fact DB | 22.1 | row |
| `Q03501 pin_role_unavailable` | pin cannot carry the signal | error | 0 fact DB | 16.1 | row |
| `Q03502 elec_push_pull_contention` | two push-pull drivers on one net | error | 0 fact DB | 16.3 | row |
| `Q03503 elec_open_drain_no_pull_up` | open-drain net with no pull-up | error | 0 fact DB | 16.3 | row |
| `Q03504 elec_pull_up_and_down` | pull-up and pull-down both enabled | error | 0 fact DB | 16.3 | row |
| `Q03505 elec_internal_pull_redundant` | internal pull on a net with an external pull | error | 0 fact DB | 16.3 | row |
| `Q03506 elec_net_over_pin_voltage` | net voltage above a pin's io_voltage max | error | 0 fact DB | 16.3 | row |
| `Q03507 elec_output_over_input_voltage` | MCU output into a part input with lower io_voltage | error | 0 fact DB | 16.3 | row |
| `Q03508 elec_led_pin_current_exceeded` | LED current above the pin source limit | error | 0 fact DB | 16.3 | row |
| `Q03509 elec_led_if_max_exceeded` | LED current above the LED's If max | error | 0 fact DB | 16.3 | row |
| `Q03510 elec_port_current_exceeded` | total port current above package limit | error | 0 fact DB | 16.3 | row |
| `Q03511 elec_spi_mode_unproducible` | SPI (idle, sample) pair the master cannot produce | error | 0 fact DB | 12.3, 16.3 | row |
| `Q03512 elec_spi_clock_above_max` | SPI clock above a slave's max | error | 0 fact DB | 16.3 | row |
| `Q03513 elec_spi_cs_polarity_mismatch` | SPI CS polarity disagrees with the pin's polarity | error | 0 fact DB | 16.3 | row |
| `Q03514 elec_setup_violation` | setup violated at the slave | error | 0 fact DB | 16.3, 16.4 | row |
| `Q03515 elec_i2c_address_collision` | I2C address collision on one bus | error | 0 fact DB | 16.3 | row |
| `Q03516 elec_i2c_speed_above_part_max` | I2C speed above a part's max | error | 0 fact DB | 16.3 | row |
| `Q03517 elec_bus_rise_time` | bus rise time above the mode limit | error | 0 fact DB | 16.4 | row |
| `Q03518 elec_analog_net_digital_output` | analog net also used as a digital output | error | 0 fact DB | 16.3 | row |
| `Q03519 elec_analog_net_digital_buffer_on` | digital input buffer left on for an analog net | error | 0 fact DB | 16.3 | row |
| `Q03520 elec_adc_input_overvoltage` | over-voltage into an ADC input | error | 0 fact DB | 16.3 | row |
| `Q03521 elec_gate_drive_below_rating` | gate drive below the FET's rds_on rating voltage | error | 0 fact DB | 16.3 | row |
| `Q03522 elec_gate_ringing` | gate net ringing (Q above limit) | error | 0 fact DB | 16.4 | row |
| `Q03524 elec_rail_droop` | rail droop out of limit on a load step | error | 0 fact DB | 16.4 | row |
| `Q03525 elec_ldo_stability` | LDO/ESR stability window violated | error | 0 fact DB | 16.4 | row |
| `Q03526 elec_hold_violation` | hold violated at the slave | error | 0 fact DB | 16.3, 16.4 | row |
| `Q03527 elec_rail_settle` | rail settle time out of limit on a load step | error | 0 fact DB | 16.4 | row |
| `Q03528 elec_digital_read_in_threshold_band` | digital read of a net whose interval reaches the Vil..Vih band with no .inside handling | error | 0 fact DB | 16.3, 31 | row |
| `Q03529 elec_output_on_undeclared_pin` | MCU pin configured as output that the board lists in `no_connect` or covers only by its `unused` line | error | 0 fact DB | 16.3 | row |
| `Q04201 sequence_await_unbounded` | await in a profile sequence without within | error | 0 fact DB | 18, 12.3 | row |
| `Q06101 clock_baud_unreachable` | baud rate unreachable within tolerance | error | 0 fact DB | 12.x, 16 | row |
| `Q06102 clock_pll_unreachable` | PLL configuration unreachable | error | 0 fact DB | 16 | row |
| `Q06103 clock_bus_limit_exceeded` | bus clock above its limit | error | 0 fact DB | 16 | row |
| `Q06104 clock_peripheral_limit_exceeded` | peripheral clock above its limit | error | 0 fact DB | 16 | row |
| `Q06105 clock_flash_wait_states` | flash wait states insufficient | error | 0 fact DB | 16 | row |
| `Q06106 can_bit_timing_unreachable` | CAN bit timing unreachable | error | 0 fact DB | 12.x | row |
| `Q06107 timer_period_unreachable` | timer period unreachable | error | 0 fact DB | 13.1 | row |
| `Q06108 adc_sampling_time_unreachable` | no legal ADC sampling time for the source impedance | error | 0 fact DB | 12.1, 16.4 | row |
| `Q06109 adc_alias_margin` | anti-alias margin not met | error | 0 fact DB | 12.1 | row |
| `Q06110 board_resource_requirement_unmet` | board resource requirement unmet | error | 0 fact DB | 12.1, 16.2 | row |
| `Q07001 erratum_unhandled` | erratum not handled | error | 0 fact DB | 16.1 | row |
| `Q07002 profile_source_disagreement` | profile sources disagree without a .qzpatch | error | 0 fact DB | 16.1 | row |
| `Q07003 fact_duplicated_across_layers` | fact duplicated across layers (board restates a part limit) | error | 0 fact DB | 16.1 | row |
| `Q07004 fuse_clock_disagreement` | fuse setting disagrees with the clock declaration | error | 0 fact DB | 16.1 | row |
| `Q07005 ip_version_mismatch` | IP version mismatch at startup (ladder) | error | 0 fact DB | 16.1, 28 | row |
| `Q07006 part_entry_state_unknown` | part entry state unknown | error | 0 fact DB | 12.3 | row |
| `Q07007 part_persist_field_unwritten` | persist field read without write or waiver | error | 0 fact DB | 12.3 | row |
| `Q07008 fuses_remove_debug_unacked` | the board binds its reset pin as a GPIO, leaving only high-voltage programming, without acknowledgement | error | 0 fact DB | 16.1 | row |
| `Q07009 hardware_absent` | `<name>: <layer> <owner> has no <thing> (source <file or carry>); present on <where, if known>; <spelling that works here>` | error | 0 fact DB | 16.1a | row |
| `Q07101 fact_pin_polarity_missing` | pin <pin> has no polarity; bind it `as gpio.<dir>` on its net member in the board netlist (cuprite), adding `active_low` where it is asserted low | error | 0 fact DB | 5.1 | row |
| `Q07102 fact_pin_initial_missing` | `Output` <pin> has no `initial`; take it with `.output(initial: ..)`, or write `safe(off: low \| high)` on its net in the board netlist with a pull that holds that level before firmware runs (cuprite 7.3) | error | 0 fact DB | 5.1 | row |
| `Q07103 fact_pin_safe_missing` | actuator pin <pin> (an `Output` or PWM channel handle's, 23.3) has no safe state: its net has no `safe` clause, written or derived; add `safe(off: low \| high)` after its net's `}` in the board netlist, with a pull that holds that level before firmware runs (cuprite 7.3) | error | 0 fact DB | 23.3 | row |
| `Q07104 fact_unused_pin_policy_missing` | board lists unused pins and the program states no policy; write `unused pins: input pull_down \| analog` beside `runtime { }` | error | 0 fact DB | 16.2 | row |
| `Q07105 fact_effect_latency_missing` | effect after missing on a posted bus | error | 0 fact DB | 17.1 | row |
| `Q07106 fact_enables_set_missing` | interrupt-enable field without an enables set | error | 0 fact DB | 20.2 | row |
| `Q07107 fact_fet_rds_on_rating_missing` | FET without an rds_on at rating | error | 0 fact DB | 16.3 | row |
| `Q07108 fact_sequence_bundle_missing` | windowed sequence without a bundle | error | 0 fact DB | 18 | row |
| `Q07109 fact_error_set_always_empty` | error set empty on every covered part | error | 0 fact DB | 23.1, 23.4 | row |
| `Q07110 fact_condition_masked_by_missing` | condition member of an or_of set without masked_by | error | 0 fact DB | 22.3 | row |
| `Q07111 fact_rx_timeout_source_missing` | threshold receive FIFO without a receiver-timeout source | error | 0 fact DB | 20.1 | row |
| `Q07112 fact_dma_abort_unbounded` | DMA block with no bounded abort sequence (profile) | error | 0 fact DB | 17.1 | row |
| `Q07113 fact_noreturn_assumption_missing` | noreturn primitive whose sequence has no noreturn assumed(because:) profile fact on the target | error | 0 fact DB | 3.0 | row |
| `Q07114 pin_netlist_mismatch` | `take` names a pin the `board_netlist` does not wire to that peripheral function (names the pin, the function and the net) | error | 0 fact DB | 5.1a | row |
| `Q07115 fact_cache_line_missing` | missing fact: cache line size of cache `<cache>` of `<part>` (needed to sync `<item>`); add `line: n` to `cache <cache> { .. }` in `<part>.qzf` | error | 0 fact DB | 24.1a | row |
| `Q07116 fact_cycle_counter_missing` | missing fact: `cycle_counter` of `<arch>`; add `cycle_counter: dwt` or `none` to `<arch>.qzp` | error | 0 fact DB | 28.4 | row |
| `Q07117 fact_wake_latency_missing` | missing fact: `wake` of mode `<m>` on `<part>`; add `wake: lo..=hi` to the mode row | error | 0 fact DB | 21.1 | row |
| `Q07118 nvm_program_unreachable` | programming site on `<space>` needs its sequence to run from `<from>`, which this image cannot reach (`<why>`); move the store to another space, or use a bootloader that exports the entry | error | 0 fact DB | 24.1 | row |
| `Q07119 fact_revision_id_missing` | missing fact: `<revision id register \| input_settle>` of `<part>` (needed by `startup.identity: check`); add `revision_id { register, field, map }`, `revision_id: unreadable(source: "..")` or `input_settle: <dur>` to `<part>.qzf`, or write `startup.identity: unchecked assumed(..)` | error | 0 fact DB | 16.2 | row |
| `Q07120 region_capability_unknown` | `<word>` is not a region capability; did you mean `<nearest>` | error | 0 fact DB | 24.1a | row |
| `Q07121 fact_clock_node_missing` | `<peripheral>` hangs off clock node `<node>`, which `<part>.qzf` does not declare; add it to the `clock` declaration | error | 0 fact DB | 16.1 | row |
| `Q07122 architecture_unsupported` | `<arch>` states `<fact>`; no quartzite tier supports it (31.2.`<n>`) | error | 0 fact DB | 31.2 | row |
| `Q07124 core_not_held` | `<part>` core `<core>` starts by itself from option `<key>` and this program runs on one core; write `fuses { <key>: off }` | error | 0 fact DB | 31.1.31 | row |
| `Q07125 security_state_not_fixed` | `<part>` has a security extension enabled by option `<key>` and its regions are stated for the disabled state; write `fuses { <key>: off }` | error | 0 fact DB | 31.2.32 | row |
| `Q07202 decision_adc_bandwidth_missing` | adc bandwidth undecided | error | 0 fact DB | 12.1 | row |
| `Q07203 decision_input_bounce_missing` | input bounce undecided | error | 0 fact DB | 10.2 | row |
| `Q07206 decision_uart_frame_missing` | USART take without frame: | error | 0 fact DB | 19.1 | row |
| `Q07207 decision_i2c_speed_missing` | I2C take without speed: | error | 0 fact DB | 19.1 | row |
| `Q07208 decision_spi_sck_missing` | SPI part line without sck frequency | error | 0 fact DB | 12.4, 19.1 | row |
| `Q07209 decision_spi_bit_order_missing` | SPI part with several legal bit orders and none written | error | 0 fact DB | 12.4, 19.1 | row |
| `Q07210 decision_spi_word_missing` | SPI part with several legal word sizes and none written | error | 0 fact DB | 12.4, 19.1 | row |
| `Q07211 decision_tx_queue_missing` | USART take without tx_queue: | error | 0 fact DB | 19.1 | row |
| `Q07212 decision_net_parasitics_missing` | net needed by a second-order check without l_trace or a waiver | error | 0 fact DB | 16.4 | row |
| `Q07214 decision_search_objective_missing` | profile search with several legal solutions and no stated objective | error | 0 fact DB | 29 | row |
| `Q07215 decision_adc_alias_margin_missing` | alias check with no alias_margin clause while policy.adc.alias_margin is unset | error | 0 fact DB | 12.2, 27.5 | row |
| `Q07216 decision_startup_identity_missing` | startup identity undecided, or `check` over a board with `identity: none` or no `identity:` line; write `policy { startup.identity: check }` where the board states a `strap` or `otp` identity, else `startup.identity: unchecked assumed(because: "..", expires: "..")` | error | 0 fact DB | 16.2 | row |
| `Q08101 release_ladder_signoff_missing` | release variant without required ladder sign-off | error | 0 fact DB | 27.2, 28 | row |
| `Q08102 release_debug_policy_missing` | release variant without a declared debug-protection policy | error | 0 fact DB | 26, 27.2 | row |
| `Q08103 release_panic_step_missing` | panic-injection step missing | error | 0 fact DB | 23.3, 28 | row |
| `Q08104 lock_level_invalid` | `.locked(level: n)` with `n` not 1 or 2 | error | 0 fact DB | 26 | row |
| `Q08105 lock_step_missing` | release variant with `debug: .locked` and no `provision { lock: after bench }` entry, or a `.locked` policy whose `--release` build resolves to the default build | error | 0 fact DB | 26 | row |
