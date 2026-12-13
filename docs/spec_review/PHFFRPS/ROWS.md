# Ticket ~PHFFRPS: r2 vet and newbie cuprite audits -- proposed rows for DECISIONS and CODES

Status: current

Sources: the r2 audits `vet_cuprite.md` and `newbie_cuprite.md` (session scratchpad, not in the repo; finding ids below are theirs).
Re-checked against the text after ~5E5KJS4 (N14-C77..C85): no finding was already fixed by those rows.
Edits are on branch `ticket/PHFFRPS` in `docs/spec/cuprite/` (README, 7.3, 7.3b, 7.4, 7.5, 7.6, 7.10, 7.11, 7.18, 7.19, 7.21,
7.22, CARDS), the fixture file `conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp` (18 facets added, 5 amended), the
examples index `conformance/cuprite/_examples/` (2 files added, 1 rewritten, 3 line ranges) and 9 new cases under
`conformance/cuprite/`. DECISIONS.md and CODES.md were not edited; N14-C86..C93 are provisional (next free after N14-C85,
which is itself provisional in ~5E5KJS4). No compiler exists; no case was run.

## Finding to decision

| Finding | Fix | Decision | Case (refuse and accept) |
|---|---|---|---|
| vet S1-1 FET full-on at `v_th.hi` | `rds_on` rows keyed by `vgs`; between `v_th` and the lowest row: `unproved` | N14-C86 | `C50501_pin_voltage__fet_vgs_row` |
| vet S1-2 (a), (b) rating reference | `v_ref` (ground pin), `{ lo, hi, lo_from, hi_from }` ends, pin `supply` | N14-C87 | `C50501_pin_voltage__ground_ref` |
| vet S1-2 (c) pin-pair limits | part-level pair rows `pins: (a, b)`; generic `fet` `vgs` | N14-C87 (spelling: needs Logan) | `C50501_pin_voltage__pin_pair` |
| vet S1-3 two-terminal voltage ratings, TVS stand-off, `v_clamp` without PWL; S3-2 | E5 reads `v` / `v_r` across parts; 7.4 `V_clamp.lo` for `I_pp`, `v_clamp.hi` for the pins | N14-C88 | `C50501_pin_voltage__cap_rated`, `C50501_pin_voltage__tvs_standoff` |
| vet S1-4 internal package nodes, exposed pad | facet `internal_nodes`, `exposed_pad` `joins`; E1 note `internal_node_split` / `exposed_pad_net` | N14-C89 | `C50101_unconnected_pin__internal_node` |
| vet S1-5 upstream load through regulators | 7.11: a regulator input pin carries the 7.10 input current of its output rail | N14-C90 (tier: needs Logan) | `C50601_current_rating__regulator_cascade` |
| vet S1-6 ramping rail band | one affine `ramp_<rail>` source per rail | N14-C91 | `C50501_pin_voltage__ramping_rail` |
| vet S2-4 analog contention | E3 counts `drive`-model members on `analog` nets | N14-C92 | `C50301_driver_contention__analog_net` |
| vet S2-1 E8 at load; "noise facts" | pin `ioh` / `iol`; PWL drive past them; noise phrase dropped | N14-C93 | none new (existing E8 cases unchanged: their facets state no test current) |
| vet S2-3 v0 parasitic readers | each reader returns `unproved: missing_fact <net>.parasitic` | N14-C93 | none (an `unproved`, no code) |
| vet S2-6 UVLO rise vs fall | running: `uvlo.fall.hi`; after the event and start-up: `uvlo.rise.hi` | N14-C93 | existing `C53805_uvlo_window` (card updated; outcome not re-derived, below) |
| vet S2-7 H4 factor 10 | `k_settle = max(10, (bits + 2) ln 2)` | N14-C93 | existing `C53708_adc_source_impedance` (card updated) |
| vet S2-8 E17 fastest edge | both directions; open-drain: driver `t_f` | N14-C93 | existing `C51701_probe_bandwidth` updated (fixture `t_f`, 145.8 MHz, accept 200 MHz) |
| vet S2-9 strap internal pull and leakage | E25 divider includes facet pull and `i_leak`, read with the supply `on` | N14-C93 | none new |
| vet S3-1 H2 sides, `l_phase` | both sides for a bidirectional chain; phase-to-neutral at `I_pk`; H2/H3 ripple terms explained | N14-C93 | none |
| vet S3-8 E10 pull lower bound sums pulls | 7.21 row text | none (v0.5 row) | none |
| vet S3-9 BST / CP / VCAP pin kind | kind `analog` | text in 7.3 facet row | none |
| vet S2-2, S2-5, S2-10, S2-11, S2-13, S2-15, S3-4, S3-5, S3-6, S3-7, S3-10 | listed in 7.21 "Not checked in v0" with an interim; rules proposed below | needs Logan | none |
| newbie 2, 3, 4 | 7.3b "A first MCU and a USB-C receptacle" (two complete facets, `origin: .assumed` first-try path, `sha256` explained) | none (examples) | examples index |
| newbie 4, 5, 6, 7 | 7.6 example fixed (`host` port, declared connectors, role vs signal), new "A USB-C sink" (Rd 5.1 kohm, SBU `no_connect`, ESD, `power_mode` map, output-capacitor `unproved` path) | none (examples) | examples index |
| newbie 9 | 7.3: `boot` optional for `check`, what is lost without it | none (states the existing C53110 list) | none |
| newbie 10, 12 | cuprite README "Know KiCad" path; 7.5 and 7.21: ERC requires no decoupling capacitor | none | none |
| newbie 13, 15 | 7.19 first board: `v_f` interpolation line; how to clear the two release refusals | none | none |

## Decision rows (append after N14-C85)

| id | decision | rationale | lives in |
|---|---|---|---|
| <a id="n14-c86"></a>N14-C86 | A FET `rds_on` row states the gate drive it holds at (`vgs`, the magnitude for a `.p` channel); `rds_on` may be a list of such rows. 7.10 reads a channel as open where `v_gs` lies wholly below `v_th.lo`, as the row with the highest `vgs` not above `v_gs.lo`, else `unproved: missing_fact <fet>.dc_op` (a channel past threshold but short of every row's drive, or a row with no `vgs`). Generic `fet` gains `rds_on_vgs`. | A 3.3 V GPIO into a FET rated at 10 V was read as fully on; E5, E6 and `bounds.heat` read the wrong channel | [cuprite 7.10](../../spec/cuprite/7_10_inline_versus_producer.md), [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#typed-part-facts) |
| <a id="n14-c87"></a>N14-C87 | A pin voltage row is read against the part's `v_ref` (default its one `ground` pin; a part with no ground pin against its nets' ground; several unjoined ground pins and no `v_ref`: `unproved`); an end may track a pin, `{ lo, hi, lo_from, hi_from }`; a signal pin's supply is its `hi_from` pin, else its `supply` field, else the one `power_in` pin; a part-level key with `pins: (a, b)` bounds `V(a) - V(b)`; E5 reads every row from one inline solve. | "relative to the pin's own rail" was undefined for supply pins and multi-supply parts, and no gate-source or differential limit could be written | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#typed-part-facts), [cuprite 7.5](../../spec/cuprite/7_5_erc_obligations.md) |
| <a id="n14-c88"></a>N14-C88 | E5 checks the voltage across every two-terminal part or element against its `v` (polar: signed `V(a) - V(k)`) or `v_r` (`diode`, `led`, `tvs` reverse; a `tvs` stand-off at every case point outside a supply event) times `derating.voltage`; a capacitor, diode, LED or TVS stating none is `unproved`. In 7.4, `I_pp` uses `V_clamp.lo`; a TVS without a PWL row enters an event point at `v_clamp.v.hi` while `I_pp.hi <= v_clamp.i`. | 6.3 V MLCCs on 12 V rails and 5 V TVS on 12 V rails passed | [cuprite 7.5](../../spec/cuprite/7_5_erc_obligations.md), [cuprite 7.4](../../spec/cuprite/7_4_case_space.md#rules), [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#quantities-and-tolerance) |
| <a id="n14-c89"></a>N14-C89 | Facet `internal_nodes: [[pins..], ..]` lists pins joined in the package; E1 refuses two pins of one set on different nets (`C50101 unconnected_pin`, note `internal_node_split`; a pin of the set may be `no_connect`); an `exposed_pad` takes `joins: <pin> \| none`, absent which a pad off the ground pin's net is `unproved` (note `exposed_pad_net` when `joins` names another net); the inline solve treats a set as one node. | SO-8 drains on two nets shorted them through the part unseen | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#typed-part-facts), [cuprite 7.5 E1](../../spec/cuprite/7_5_erc_obligations.md) |
| <a id="n14-c90"></a>N14-C90 | **needs Logan (tier).** The input `power_in` pin of a part with a `regulator` section (or a part sourcing a rail from a `power_out` pin with `v`, charged as `linear`) carries the 7.10 input current of the rail it sources at the same case point, in place of its `power_states` band; cascades resolve in the derived order. Amends N14-C76 ("cascaded `i_draw`" listed v0.5). Fallback if refused: keep v0.5, and add to 7.21 "Not checked in v0": "a regulator's input current on its input rail's budget (the downstream load); use instead a `require <in_rail>.i_load <= ..` with the downstream load added by hand". | A 3.3 V LDO behind a 5 V LDO left the 5 V budget passing while overloaded; 7.10 already defines the input current and 7.11 already carries it to the cell port | [cuprite 7.11](../../spec/cuprite/7_11_power_budget_by_mode.md), [cuprite 7.21](../../spec/cuprite/7_21_v0_cut_and_tiers.md) |
| <a id="n14-c91"></a>N14-C91 | A `ramping` rail enters the inline solve as one affine source `ramp_<rail>` in `0..=1` times `v_max`, the same symbol in every member pin, every PWL row or drive referenced to it and every limit end that tracks it; two ramping rails are independent symbols. | As uncorrelated bands, a driver and receiver on one ramping rail refuted E5 on nearly every net | [cuprite 7.10](../../spec/cuprite/7_10_inline_versus_producer.md), [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#rails-states-and-the-lattice) |
| <a id="n14-c92"></a>N14-C92 | E3 reads an `analog` net for contention only, counting members whose facet states an output `drive` model; transceiver bus pins with no `drive` model stay exempt; E2 and E8 still skip `analog` nets. | Tied op-amp, DAC or reference outputs passed | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#objects), [cuprite 7.5 E3](../../spec/cuprite/7_5_erc_obligations.md) |
| <a id="n14-c93"></a>N14-C93 | Soundness bundle: (1) E8 reads the PWL `drive` model where the load can exceed the facet's `ioh` / `iol`, `unproved` without one, and adds no noise margin; (2) in v0 every reader of a parasitic returns `unproved: missing_fact <net>.parasitic` itself; (3) E17 `t_r_min` is the fastest edge over both directions, an open-drain net's driven fall from the driver's `t_f`; (4) E25 includes the strap pin's internal pull and `i_leak`, read with the strap supply `on`; (5) `C53805 uvlo_window` reads `uvlo.fall.hi` for a running part and `uvlo.rise.hi` after the event and in start-up modes; (6) H4 factor `max(10, (bits + 2) ln 2)`; (7) H2 checks both sides of a bidirectional chain, `l_phase` phase-to-neutral at `I_pk`. | Each rule accepted a bad board or refused a good one (vet S2-1, S2-3, S2-6, S2-7, S2-8, S2-9, S3-1) | [cuprite 7.5](../../spec/cuprite/7_5_erc_obligations.md), [cuprite 7.4](../../spec/cuprite/7_4_case_space.md#rules), [cuprite 7.19](../../spec/cuprite/7_19_complete_example.md) |

## CODES rows (meaning cells; no new code)

1. `C50101 unconnected_pin`: append "; or (note `internal_node_split`) two pins of one `internal_nodes` set of `<part>` on two nets, or (note `exposed_pad_net`) an exposed pad off the net its `joins` names (N14-C89)".
2. `C50301 driver_contention`: append "(on an `analog` net, two members with a `drive` model; N14-C92)".
3. `C50501 pin_voltage`: "pin `<pin>` voltage (against `v_ref`), pair row `V(a) - V(b)`, or the voltage across a two-terminal part (`v`, `v_r`) leaves `<limit>` .. (N14-C87, N14-C88)".
4. `C53708 adc_source_impedance`: "`10 * (r_src + r_ain) * c_sh`" becomes "`k_settle * (r_src + r_ain) * c_sh`, `k_settle = max(10, (bits + 2) ln 2)`".
5. `C53805 uvlo_window`: "at or below `uvlo.rise.hi`" becomes "at or below `uvlo.fall.hi` (after the event or in a start-up mode, `uvlo.rise.hi`)".

The 7.18 template cells already carry these texts.

## Proposals (needs Logan; no spec text beyond the 7.21 "Not checked in v0" rows)

- New code `C50103 internal_node_split` (E1 second code) instead of the note on `C50101 unconnected_pin`: the slug `unconnected_pin` reads oddly for a short. Kept as a note so codes_lint stays green; splitting needs a CODES row and a case rename.
- N14-C87 (c) spelling: `vgs: { pins: (g, s), abs_max: .. }` is a new facet value form (a parenthesised pin pair). Alternatives: `v(g, s): { .. }` as the key. The rule does not depend on the spelling.
- vet S2-2 I2C mode: a facet field `i2c: { <periph>: { mode: .sm | .fm | .fm_plus } }` on the controller (the lib.fx fixtures already write `i2c: { i2c1: { mode: fast, rise_time_max: 300ns } }`, a spelling no spec text defines), absent `unproved: missing_fact <bus>.mode`.
- vet S2-5 `off` rail as a node with its loads' `off` currents; `v_por_reset` facet field; `leak_allowed` restated as a voltage.
- vet S2-10 a driver on a `ramping` rail with no facet `io_state_below_por` taken as driving the other level for `safe` nets (extends N14-C74).
- vet S2-11 hot-plug overshoot at `2 * v_oc.hi` for a `.in` port with a `mating` axis and inductive `z_src`, unless damped.
- vet S2-12 a v0 `C50602 power_rating` row (`|v|.hi * |i|.hi <= p(ambient.hi) * derating.power`) without `temp_assumed`; today v0.5 within E7 (Q339).
- vet S2-13 a current-share factor for paralleled conductors (N14-C60 sums position ratings: equal sharing).
- vet S2-14 add `i_regen.hi * c_bus.esr.hi` to the H14 bus bound and a true hysteresis condition; not edited because the esc_a worked numbers (7.19, 34.53 V of 35 V) need a sourced `c_bus` ESR. The omission is already disclosed in the 7.5 grade table.
- vet S2-15 decoupling and regulator `c_in` presence per `rail_groups` group.
- vet S2-16 battery-life ledger charging transition energy per mode change (quartzite 27.1 owns it).
- vet S2-7 second half: with a `filter` stage, the charge-sharing condition `c_f.lo >= 2^(bits+1) * c_sh.hi` instead of the RC settle.
- vet S3-3 E12 ground derivation for nets with no ground member; S3-4 `esd` level check; S3-5 restrict `unused <part>: analog`; S3-6 converter duty and headroom; S3-7 supervisor threshold; S3-10 `Cdv/dt` and reverse recovery.

## Out of scope (other owners)

- `docs/spec/lithos/registry/keywords.tsv` `pull` clause row (from ~5E5KJS4): skipped. It lives under `lithos/`, and ticket ~AP08JPE (in progress) holds the registry scope. The new facet keys of this ticket (`v_ref`, `hi_from`, `lo_from`, `supply`, `internal_nodes`, `joins`, `vgs`, `rds_on_vgs`, `ioh`, `iol`, `t_f`) are record keys, not keywords.
- newbie 8 (lithos 10.1 "First errors" rows for `C50101`, `C51501`, `C50201`, `C50401`, `C51601`, `C53117`), newbie 3 (lithos 1.7 starter files), newbie 14 (`docs/spec/README.md` says `handoff/`): lithos chapters, not edited.
- newbie 1 (a complete second board with expected `lithos check` output) and newbie 11 (splitting long table cells): not done; 7.6 "A USB-C sink" is a fragment.

## Not verified

- No case was parsed or run (no compiler); expected diagnostics, `at` positions and witnesses are read from the spec text. The `at` column positions were computed from the files.
- `C53805_uvlo_window`: the refusal now needs `v_supply_min(pulse_4_crank) <= uvlo.fall.hi` of the real `drv8323rs` facet; that comparison was not re-derived.
- `C50501_pin_voltage__ramping_rail` assumes a port-sourced rail reaches the `ramping` state in the case set (7.3 does not say so in as many words).
- Gates: see the ticket evidence (`tools/gates.py` on the worktree).
