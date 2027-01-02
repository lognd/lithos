# Cuprite conformance corpus: defects

Status: current

Cards that cannot be run as written. Source:
`docs/spec/cuprite/cards/CARDS.md`, transcribed without repair. No
toolchain has run this corpus; `at` positions and message substrings were
checked by reading them against the sources and the templates of 7.18.

## Every case

- D1. RESOLVED by N14-C32 and N14-L175 (lithos 11.11 Case manifest): the runner writes the
  case manifest (path `[dependencies]` for `lib.fx`, `lib.st`, `lib.ti`, `lib.example`,
  `lib.generic`) and merges the keys of a printed `lithos.toml`. Was: no case has a manifest that `lithos check` accepts. 13 cases carry the
  `lithos.toml` their card gives, which lacks keys required by
  `docs/spec/lithos/10_tools/10_2_magnetite.md` (missing key: `M00125
  project_invalid`); the rest carry none. 13 with a partial manifest:
  C10001 C50701 C50702 C50901 C51101 C51102 C51701 C51801 C53106 C53305
  C53401 C53404 C53602
- D2. `_fixtures/pkgs/lib.fx/` holds only the facet text of CARDS.md: no
  package manifest, `sha256: generated`, and `docs/fx.pdf` is not given.
  CARDS.md says it is copied into each case's `carries/`; 11.11 says a
  shared fixture is written once and copied by the runner. It is written
  once here. N14-C32 confirms the path `lib.fx/facets.cupp`.

## Missing fixtures

The spec names these and does not give their text (7.3b "What ships"). Since ticket RT0SAZS
D3, D4, D5 and the `drv8323rh` half of D6 are written as fixture-value facets (D17 below).

- D3. Facet `drv8323rs`, 38 cases:
  C52601 C53107 C53704 C53705 C53707 C53708 C53711 C53712 C53713 C53714
  C53715 C53716 C53717 C53718 C53719 C53722 C53723 C53724 C53725 C53726
  C53727 C53801 C53802 C53803 C53804 C53805 C53806 C53808 C53810 C53811
  C53812 C53813 C53814 C53815 C53901 C53903 C53905 C53906
- D4. Facet `fet_40v_2m5` (only an excerpt in 7.3b), 39 cases:
  C52501 C52601 C53107 C53704 C53705 C53707 C53708 C53711 C53712 C53713
  C53714 C53715 C53716 C53717 C53718 C53719 C53722 C53723 C53724 C53725
  C53726 C53727 C53801 C53802 C53803 C53804 C53805 C53806 C53808 C53810
  C53811 C53812 C53813 C53814 C53815 C53901 C53903 C53905 C53906
- D5. Facet `stm32g4`, 39 cases:
  C52501 C52601 C53107 C53704 C53705 C53707 C53708 C53711 C53712 C53713
  C53714 C53715 C53716 C53717 C53718 C53719 C53722 C53723 C53724 C53725
  C53726 C53727 C53801 C53802 C53803 C53804 C53805 C53806 C53808 C53810
  C53811 C53812 C53813 C53814 C53815 C53901 C53903 C53905 C53906
- D6. Facets `drv8323` (C53704), `drv8323rh` (C52501) and
  `fet_40v_onepoint` (C53726).
- D7. Packages `lib.generic.led_green_0603` and `lib.generic.hdr_2p`
  (C53603, C53604, C53605): 7.3b gives facet text but abbreviates the
  document hash and gives no package manifest.
- D8. Resolved by ticket EE2DJXD for C53603 and C53605 (`_fixtures/kicad/{8.0,9.0,10.0,unsupported}/`,
  written by a generator, not exported from KiCad: they are minimal, valid s-expressions of
  each file version). Open: C53604. KiCad files: `blink.kicad_pcb` and `blink_led_reversed.kicad_pcb`
  (C53603), `blink_edge_25mm.kicad_pcb` (C53604) and
  `unsupported/blink_v20261031.kicad_pcb` (C53605).
- D9. Partly resolved by N14-C31: there is no `esc_a_support`; the 7.19 listing is completed in
  place in `_fixtures/esc_a/`. `_fixtures/esc_a/esc_a.cup` holds the listing verbatim; the
  completion needs the facets of D3 to D5 and is not written. C53728, C53729, C53730: the cards edit the `esc_a` fixture
  workspace. Each now has `refuse/` (the fixture listing with the card's one edit) and `accept/`
  (unchanged) as `src/esc_a.cup`; both inherit the fixture's incompleteness above.

## Single cards

- D10. C50302 contradicts 7.5 E3. The card refuses two pull-ups and expects
  "pull paths" and "exactly one pull"; E3 requires at least one pull path,
  and the 7.18 template only says "has no pull path". The refuse case
  should not be refused under 7.5.
- D11. C53603, C53604, C53605 build the board from the 7.19 blink listing
  as the cards describe. Their `at = src/board.cup:1:1` falls on a `use`
  line, not the `board` block. C53604 does not state where the added
  `mech` line goes.

## Stubs

- D12. C53603 `__reference`, `__duplicate` and `__not_fitted` were stubs; they are full since
  ticket EE2DJXD (`refuse/` and `accept/` hold `src/board.cup` and `layout/blink.kicad_pcb`,
  built from `_fixtures/kicad/`).
  Still stubs after ticket AE2096H: C53113, C53114 (v0.5 `bus`, no spelling) and C53504
  (bench ledger store): see [AE2096H ROWS](../../docs/spec_review/AE2096H/ROWS.md) U6, U7, U9, U10.
  C53111 and C53112 are full since AE2096H (tier 0.5 by `lithos.toml`).

## Stanzas not built here

- D13. RESOLVED (ticket CB4ZWRM): the nine quartzite cases are built under
  `conformance/quartzite/` from these stanzas; C53904 was already under `conformance/fluorite/`.
  Was: ten CARDS.md stanzas name another product as emitter, so 11.11 puts
  them outside `conformance/cuprite/`: under `conformance/quartzite/`,
  C53701, C53702, C53703, C53706, C53807 (each `__cuprite`), C53709,
  C53710, C53720, C53721; under `conformance/fluorite/`, C53904.

## Applied from N14-C32, N14-C33 (ticket CB4ZWRM)

The cases follow CARDS.md as of N14-C33: wider `allow` lists on every bridge-family stanza,
C52601 in v0 pin names (`at` 13:27), C53810 and C53811 with a `push_pull` `hb` net and
`C51501` allowed, C53716, C53717 and C53718 with `drv.nfault` and `mcu.pa3 as gpio.in`, C53806
refusing on `load_dump_58v_unsourced`, and C53802 pinning tier 0.5 (`lithos.toml` in both
workspaces). The three-line `card.md` of each changed case was regenerated from its sources.

- D14. `tables.fx_events` is written as `_fixtures/pkgs/tables/fx_events.cupp`, its two rows as
  the cards print them. The file form of a `std.tables` pack is not given (7.4 names the pack
  schema, not its file), so the file name and the row syntax are corpus choices.
- D15. The generated `use` head (N14-C32) is the conformance runner's: the source files stay the
  verbatim fences, so every `at` counts from the fence. The runner in `crates/lithos/lithos-conformance`
  does not write the head yet (outside this corpus).

## Ticket AE2096H

- D16. New cases `C52201_pin_function_missing__pull_on_output` (N14-C81), `C50801_logic_level__series_fet`
  (N14-C80), `C50103_internal_node_split__exposed_pad_net` (N14-C89, N14-C98, fixture `fx_ep` added to
  `lib.fx`). The `unproved` branches of N14-C86, C88, C89 and C93 have no case: an `unproved`
  outcome has no code to expect (ROWS U1). Undetermined points:
  [docs/spec_review/AE2096H/ROWS.md](../../docs/spec_review/AE2096H/ROWS.md).

## Ticket RT0SAZS

- D17. Fixture facets written, every number a fixture value (no datasheet claim; `document` names a
  fixture file, `source datasheet(page: 1, table: "fixture")`): `lib.ti` `drv8323rs`, `drv8323rh`;
  `lib.st` `stm32g474ceu6` (the cases' `stm32g4`); `lib.example` `fet_40v_2m5` (the 7.3b excerpt
  completed) and `shunt_1m_2512`. Numbers the spec fixes are commented with their section (7.3
  Bring-up rows, 7.5 H1 `t_settle_1pct`, 7.19 H1 to H14 worked numbers, 14.5.5 dead-time budget,
  CARDS `facet_drv8323rs` dissipation); the rest are chosen so the cards and those numbers hold.
  Still not written: `drv8323` (family, C53704), `fet_40v_onepoint` (C53726), `gate_driver_hb_60v`,
  `cap_470u_35v`, the headers, `reverse_block_40v`, `res_2r2_50w`, `res_4r7_50w` of `esc_a`.
- D18. New cases: `C52501_strap_level_ambiguous__internal_pull` (N14-C93 (4)),
  `C53708_converter_source_weak__k_settle` (N14-C93 (6)), `C53705_csa_linear_range__bidirectional`
  (N14-C93 (7)). The fixture CSA margins are symmetric (`v_lin: [0.25V, 0.25V]`, 7.19), so no case
  separates the lower side of a bidirectional chain from the upper.
- D19. Spellings the spec names but never prints, chosen here: facet `settings: { <field>:
  register(<reg>.<field>, reset: <v>) values [..] | strap(<pin>, levels: [{ v: <band>, value: <v> },
  ..]) | fixed(<v>) }`; `faults: { <class>: { response: .., t_retry: .. } }`; the `vds_ocp` level
  tolerance `v_ds_trip_tol` (H11 reads `v_ds_trip.lo`, a band the table does not give); `plant_terms`
  as a list of names; facet-level `v_ref`; `adc.t_sample_options` in ADC clock cycles; a `Register@1`
  `t_sample` carry in `carries.toml` as `{ id, kind, writer, value }`; the parametrised MCU state
  `run(sysclk: ..)` of `esc_a` against a plain `run` power state.
- D20. Grammar defects met: a record key `cal` (the `driver_config` field of 7.3) fails CST R10211
  (read as a `cal` row), so the facets write `csa_cal`. RESOLVED by ~VTBBTGT (N14-C151, proposed):
  the tuple value `(a, b)` is gone; `elements` pairs are `a <-> b` and pair rows are `pins: [g, s]`
  in 7.3, 7.3b, the cards, `lib.fx` and `lib.example`.
- D21. Card defects found while fixturing (cards copied without edit): the BLDC card boards wire no
  rails, so `vref`, the strap supply and the ADC reference are unpowered; C53705 and C53707 have no
  motor, `phase_limit` or input port, so H2 and H3 have no `L`, `I_pk` or `V_bus`, and with a 5 mohm
  shunt 7.19 itself says H2 is refuted at G = 20 (C53705 accept); C53708 has no `t_sample` carry;
  C52501 leaves `r_gain.p2` unwired; C53107, C53705, C53713 and others write a literal `gain: 20`
  for a register-sourced setting, which 7.3 makes `C53710 driver_setting_restated`. C53814 states
  that a 1.88 V trip runs past `t_sc_withstand`, but H11 gives no relation from trip level to time;
  with the fixture `t_ocp_deg` 2.5 us < 3 us the deglitch clause passes at every level. C53719 needs a
  `ls_ref` reset of `.sn` (the reset value is in the reachable set), a fixture choice.

## Sensor board fixtures (~VTBBTGT)

- D22. The facets the 7.19 `sensor_board` reads are written as FIXTURE VALUES (7.3b What ships, N14-C152,
  proposed): `lib.ti.tps63001drcr`, `lib.bosch.bno055`, `lib.jst.ph`, `lib.tag_connect.tc2030`,
  `lib.generic.mounting_hole_m3`, `lib.generic.cable_2c_12awg`, the added pins and rows of
  `lib.st.stm32g474ceu6`, and the firmware facet `lib.st/stm32g474.qzf`. Settled since (~XHY40MB): the
  spellings `i2c`, `i2c_target`, `feature`, `d`, `conductive`, `regulator.eta` and `boot.word` are printed
  in 7.3b (N14-C154); `boot_rows` is retired, and a facet copy drops it with its last reader; the
  `leak_allowed` source of 7.19 names `i_inj_max`; quartzite 16.1b prints the fact forms for vectors,
  peripheral bodies, `reset_cause`, `runtime_default`, IP-block files and pins (N14-Q288 and earlier).
  Still unprinted: `board.vrefint`, the sleep table, `revision_id`. No `bno055.qzf` is written
  (quartzite 12 prints that part profile with the retired `fixed<i16, frac: 4>`).
- D23. `lib.st.stm32g474ceu6` gained pins (`vbat`, `pa5`, `pb3`, `pb7`, `pb9`) and its `power_states`
  currents changed (fixture values; the 7.11 worked band). No case states a number that read the old
  currents (searched: `10mA..=60mA`, `200uA`, `66mA`). The card boards wire no MCU rails (D21), so the
  new `vbat` pin adds one more unconnected supply pin to them, as `vdd` already is.
- D24. `_examples/valid/7_19_sensor_board.cup` is the v0 listing; `_examples/invalid/7_19_sensor_board.cup`
  is now the v0.5 additions fence (a fragment), no longer the pre-split combined listing. The layout file
  `layout/sensor_board.kicad_pcb` is not in the tree (as D8).
