# Spec review: cuprite (ticket ~NZBH8B4)

Status: current

Scope: `docs/spec/cuprite/` at r51, read against `docs/spec/lithos/14_implementation_plan/14_5_first_vertical_slice.md`
(slice 1) and `docs/spec/lithos/11_testing/11_11_conformance_suite.md` (the runner rule). Method: handoff section 3
(a finding needs a scenario from the text as written; prefer deletion or narrowing). Items of
`docs/notes/KNOWN_GAPS_r51.md` are not repeated, except F5 where the text makes a listed item worse.

Counts: S0 = 0, S1 = 8, S2 = 9. No tool exists, so every finding is a reading of the text, not a run.

## What was read, and what was not

Read in full: `README.md`, `7_3a_grammar.md`, `7_3b_facet_files.md`, `7_5_erc_obligations.md`, `7_6_interface_protos.md`,
`7_19_complete_example.md`, `7_21_v0_cut_and_tiers.md` (tier table and "Not checked in v0"), lithos 11.11, lithos 14.5.1 to
14.5.8 (first 428 lines), CARDS preamble, the fixture facet block, and cards C10001, C50101 to C50301, C52601, C53602 to
C53605, C53717, C53810, C53811, C53812, C53813.

Read by search only (targeted passages): `7_3_board_model.md` (Objects table, rails, `firmware_absent`, CU-B2, E26),
`7_10`, `7_12`, `7_18` (rows of the codes cited below), lithos 10.2 (Smallest manifest), lithos 3.6 (`use`).

Not read: `7_1`, `7_2`, `7_4`, `7_7`, `7_8`, `7_9`, `7_11`, `7_13` to `7_17`, `7_20`, `7_20a`, `7_22`, and about 150 of
the roughly 170 cards. Findings F2 to F4 are stated for the whole card set from its preamble and a sample; the per-card
consequences outside the sample are inferred, not checked.

## S1 findings

### F1. The slice board `esc_a` is not in the spec, and "listing plus module" cannot build it

Where: `7_19_complete_example.md` l.247, l.330-333, l.410; lithos 14.5.3 l.63.

Scenario: T43 builds `examples/bldc_esc/board/esc_a.cup` for out_1 (`lithos check` exit 0). 7.19 says the printed listing
"typed as printed" refuses with `C50101 unconnected_pin`, `C50402 power_in_unrailed` and `C51501 rail_unprobed`, and that
the complete board is "this listing plus the module `esc_a_support` holding the omitted parts". The module text appears
nowhere in `docs/spec/` (4 mentions, 0 definitions). It also cannot exist in that form:
- 7.3 Objects: "nets cross a sheet boundary only through a module port". The omitted items are pins of board parts
  (`mcu` supply pins, `drv` enable / nFAULT / SPI / charge-pump pins, `j_enc.3`) and one board-scope line
  (`unused mcu: analog;`, `boot { .. }`). A module can reach none of them unless the board's own nets name a module
  port, and the printed listing has no `inst` line and no such net.
- l.410 puts `connector j_mot` in the module and says the phase nets reach it; `ph_a`, `ph_b`, `ph_c` are printed as
  closed member sets with no module port.
So out_1 cannot be produced from the specification alone, which 14.5.1 defines as a spec defect. Every out_<n> depends
on it. This is the same class as known item Q49-04 (G.0 board) but on the slice's own board, which is not listed.

Minimal edit (narrowing; no new construct):
- `7_19` l.247 old: "The complete board is the conformance fixture `conformance/cuprite/_fixtures/esc_a/` (this listing plus the module `esc_a_support` holding the omitted parts, with the fixture facets of"
  new: "The complete board is the conformance fixture `conformance/cuprite/_fixtures/esc_a/` (this listing with the omitted parts, nets and members added in place as board entries, with the fixture facets of"
- `7_19` l.330 old: "// not in this excerpt (module esc_a_support of the fixture):" new: "// not in this excerpt (added in place in the fixture):"
- `7_19` l.410 old: "through terminals in module `esc_a_support` (`connector j_mot: ..`)" new: "through the fixture's `connector j_mot`, a member of each phase net"
- lithos 14.5.3 l.63 old: "listing plus module `esc_a_support`;" new: "listing completed in place;"
The fixture text itself still has to be written (corpus work, section 4.B); the edit only removes a form that cannot hold it.

### F2. No cuprite case names how its facets resolve or what its manifest is

Where: CARDS preamble l.5; every case source (sample: C50101, C50102, C50201, C52601, C53810 to C53813).

Scenario: the runner runs `lithos check` in `conformance/cuprite/C50102_dnc_connected/refuse/`. The source is
`part u: fx_dnc;` with no `use` line. 7.3a: a bare `part_kind` ident is "a facet alias bound by `use .. as`"; 7.3b: "a
board reads it with `use <package>.<identity> as <alias>;`"; lithos 10.2: a facet resolves only through `[dependencies]`.
The preamble says fixture facets are "copied into `carries/`", which is not a name-resolution rule (and contradicts
l.85, which puts them in `_fixtures/pkgs/lib.fx/facets.cupp`). `stm32g4` is "the `lib.st` STM32G4 identity the cases
name": no identity of that name is defined (7.19 uses `lib.st.stm32g474ceu6`). Separately, no case has a `lithos.toml`
except the tier cases, whose block (`edition`, `[cuprite] version`) lacks `[workspace] members`, `[toolchain]` and
`[policy]`: `M00125 manifest_incomplete` by lithos 10.2. Either way the refuse run's first diagnostic is not the case's
code, in all of the roughly 170 cuprite cases.

Minimal edit (one sentence in the preamble, copying the quartzite prelude precedent; no change to any `at`):
- CARDS l.5 old: "is a fixture facet of the block at the head of this part, copied into `carries/` of every case workspace, and carries only the pins and rows its cases read."
  new: "is a fixture facet of the block at the head of this part (package `lib.fx`), and carries only the pins and rows its cases read. Every case workspace is generated with `src/prelude.cup`, one `use` line per bare facet name its source writes (`use lib.fx.fx_out;`, `use lib.st.stm32g474ceu6 as stm32g4;`, `use lib.ti.drv8323rs;`, `use lib.example.fet_40v_2m5;`), and with the Smallest manifest of lithos 10.2 plus `[cuprite] version = "0"` and one path `[dependencies]` entry per fixture package; a `lithos.toml` block printed with a case replaces only the keys it writes."
Not verified: that a `use` in one `.cup` file of a member binds names in another (lithos 3 was not read for this). If
it does not, the alternative is a `use` block at the head of each source and a uniform shift of every `at` line.

### F3. About 48 bridge-family case boards fail their own accept run on ERC completeness rows

Where: every case whose board is `part mcu: stm32g4; part drv: drv8323rs; part q[6]: ..; part rs[3]: ..; bridge br: ..`
with zero or one net (`part mcu: stm32g4;` occurs 96 times = about 48 cases; 38 stanzas carry
`allow = ["C53722", "C53808"]`).

Scenario: accept run of `C53813_hard_fault_row_missing`. The board has four part kinds and no net. 7.5 E1: "every pin
connected, `no_connect`, or covered by an `unused` policy" -> `C50101 unconnected_pin` per pin (the C50101 card shows the
rule firing on a one-pin part with `allow = []`). E4 -> `C50402 power_in_unrailed` on every supply pin. E26 (1): "every
`high[i]` FET's `gate` pin is on a net whose only driver .. is a `gate_hi_out` pin" -> `C52601 bridge_netlist_mismatch`.
Lithos 11.11 runner rule: the accept run fails on any `error` code not in `accept.allow`, and the refuse run on any not
in `also_allow` or `accept.allow`. None of the three codes is allowed. The same boards write
`power_mode drive(..) brake coast fault_safe;`, which 7.3a reserves for boards whose parts each have one power state
(`unproved: missing_fact <part>.state(<mode>)` otherwise); that is an outcome, not a code, so it does not fail the run.

Minimal edit: no rule change. In each such stanza add the completeness codes to `allow` (applier data edit, one
pattern): old `allow = ["C53722", "C53808"` new `allow = ["C50101", "C50402", "C52601", "C53722", "C53808"` in every
stanza whose sources hold `part mcu: stm32g4;` (except `C52601` in the C52601 case, F4). The exact set cannot be
confirmed without the tool and the `lib.st` / `lib.ti` fixture facets; whoever converts these cases with the compiler
in hand should expect to adjust it. Rejected alternative: a runner mode that skips E1 / E4 / E26 (a new rule, and the
release tool would not have it).

### F4. Card C52601 uses a v0.5 member spelling in a v0 case, and its accept board still violates E26

Where: CARDS l.2507-2556; 7.21 tier table (net authoring, form 3); 7.5 E26.

Scenario: `net g_bl: analog { drv.gate_hi_out[1], q[3].gate }`. 7.21: "a member may name a pin by its `pin_roles` role,
`drv.gate_hi_out[i]`, in v0.5"; the case pins no tier, so v0 refuses the line (`C10001 construct_outside_tier`) or fails
to resolve the pin (the facet pins are `ghb`, `glb`, `g`, 7.19 and 7.3b) before E26 runs. In the accept board five of
six gates are on no net, so E26 clause (1) is false for them and the accept run emits the case's own code. The same role
spelling appears in C53717 (`drv.fault_out`).

Minimal edit:
- refuse l.2538 old `net g_bl: analog { drv.gate_hi_out[1], q[3].gate }` new `net g_bl: push_pull { drv.ghb, q[3].g }`
- accept l.2554 old `net g_bl: analog { drv.gate_lo_out[1], q[3].gate }` new `net g_bl: push_pull { drv.glb, q[3].g }`
- accept: after that line add the five other gate nets as 7.19 l.300-305 writes them (`g_ah`, `g_al`, `g_bh`, `g_ch`,
  `g_cl`). refuse: add `g_ah`, `g_al`, `g_ch`, `g_cl` the same way and `net g_bh: push_pull { drv.glb, q[2].g }` (the
  swapped pair; `drv.ghb` cannot sit on two nets).
- Open point this leaves: the runner wants exactly one `C52601 bridge_netlist_mismatch` in the refuse run, and a
  swapped pair breaks clause (1) for `q[2]` and for `q[3]`. E26 does not say whether that is one diagnostic per bridge
  or one per pin. Add to the E26 row of 7.5: "one diagnostic per bridge, its witness the first failing pin in channel
  order", which also fixes the witness the card pins.
- `at = "src/board.cup:11:24"` becomes `11:27` (`push_pull` is 3 characters longer than `analog`); the witness keeps the
  role rendering `drv.gate_hi_out[1]` (7.5 E26 typical refusal).
Net type `analog` on a gate-driver output is `C50303 net_type_mismatch` by 7.3 Objects ("the type is that of the net's
strongest driver"), hence `push_pull`.

### F5. C53810 / C53811 cannot run as written (worse than the KNOWN_GAPS entry)

KNOWN_GAPS says these boards "assume no extra ERC code". Read against the text they emit at least these, none allowed
(`allow = ["C53722", "C53808"]`), beyond F2 and F3:

| # | Line | Text that decides | Code |
|---|---|---|---|
| a | `ground gnd { r_hb.p2 }`, no testpoint | E15: "every rail and ground has a probe"; 7.19 first board: delete `tp_gnd` -> refusal | `C51501 rail_unprobed` |
| b | `part fpga: fx_fpga;` with `vccio0_a`, `vccio0_b`, `gnd` and one `b0_*` pin on no net | E1, E4 | `C50101 unconnected_pin`, `C50402 power_in_unrailed` |
| c | C53811 refuse: `use galena:foc.interface as fpga_if;` and `fpga_if.hb` in no net | 7.6: "A port that is a member of no net is an unconnected pin of the interface under E1" | `C50101 unconnected_pin` |
| d | `mcu.pb1` with no `as` | 7.3 `af`: a member with no `as` is "legal only for dedicated pins such as `nrst`, `swdio`, `swclk`" | `C52201 af_illegal` |
| e | `net hb: analog { mcu.pb1, .. }` | 7.3 Objects: net type is the strongest driver's; an MCU output is push-pull | `C50303 net_type_mismatch` once (d) is fixed |

Not decidable from the text: whether the derived `safe` load on `hb` (7.3 l.128, l.247) is proved through `r_hb` when the
only inputs on it (`fx_fpga.b0_1`: `kind: signal`, no `input`, no `vil_max`) state no threshold. If it is not, both
accept runs also print `C50201 undriven_input`, which no waiver admits.

Minimal edit (both cases, refuse and accept; no `at` moves because every added line follows the `at` line):
- old `net hb: analog { mcu.pb1, fpga_if.hb, fpga.b0_1, r_hb.p1 }` new `net hb: push_pull { mcu.pb1 as gpio.out, fpga_if.hb, fpga.b0_1, r_hb.p1 }`
- C53811 refuse old `net hb: analog { mcu.pb1, fpga.b0_2, r_hb.p1 }` new `net hb: push_pull { mcu.pb1 as gpio.out, fpga.b0_2, r_hb.p1 }`
- both stanzas old `allow = ["C53722", "C53808"]` new `allow = ["C50101", "C50402", "C51501", "C52601", "C53722", "C53808"]`
  (covers a, b, c and F3; smaller than adding a rail, a testpoint and five `no_connect` lines to four sources).
- fixture `fx_fpga` l.317 old `b0_1: { pads: [1], kind: signal, bank: bank0 }` new `b0_1: { pads: [1], kind: signal, input: true, vih_min: 2.0V, vil_max: 0.8V, bank: bank0 }` (gives the safe-load proof a threshold; same for `b0_2`).
C53810 `at` 15:5 and C53811 `at` 17:5 were counted by hand and are the `net hb` line and the `require heartbeat` line;
the column of neither changes.

### F6. `fet_40v_2m5` is specified two incompatible ways (slice fixture)

Where: lithos 14.5.5 first bullet; `7_19` l.252, l.422, l.469; `7_3b` FET excerpt.

Scenario: T43 writes `pkgs/lib.example/fet_40v_2m5`. 14.5.5: the facet "has `t_d_on`, `t_d_off` and `t_f` bands at every
`idrive_p` / `idrive_n` setting .. (so `C53726 switching_band_missing` passes)". 7.19: "no switching bands, so the
gate-charge bound of 7.3 applies", the expected-results row computes `t_d_off_max = qg.hi / idrive_n.lo`, and the edit
row "delete `qg` from the `fet_40v_2m5` facet -> `C53726 switching_band_missing`" only holds if there are no bands. One
facet cannot satisfy both; whichever is written, one of the two documents' expected results is wrong, and both feed the
`dead_time` rows of out_1.

Minimal edit (keep 7.19 and 7.3b, three places agree there; change the one bullet):
- 14.5.5 old: "`lib.example.fet_40v_2m5` has `t_d_on`, `t_d_off` and `t_f` bands at every `idrive_p` / `idrive_n` setting the `drv` register reaches and at every corner (so `C53726 switching_band_missing` passes), with `t_d_off.max + t_f.max - t_d_on.min + pd_skew.hi + margin` at most 95 ns"
  new: "`lib.example.fet_40v_2m5` has `qg` and no switching bands (cuprite 7.19; so `C53726 switching_band_missing` passes by the gate-charge bound), with `qg.hi / idrive_n.lo + pd_skew.hi + margin` at most 95 ns at every `idrive_n` the `drv` register and `drv_b` reach"

### F7. `esc_a` cannot release: four `generic.resistor` parts are `sketch`

Where: `7_19` l.271, l.272, l.279; `7_12` l.5, l.20; lithos 14.5.6 out_7, 14.5.7.

Scenario: slice 2 runs `lithos check --release` and expects `verdict: passed`. `r_vt`, `r_vb`, `r_id[0]`, `r_id[1]` are
`generic.resistor`. 7.12: an unpicked generic part grades the instance "and every claim that reads it `sketch`", and "a
release refuses any `sketch` row (`R26308 sketch_at_release`)". 14.5 never mentions `sketch`, `part_pick` or an
adoption (0 matches). So the passed verdict is unreachable, and in slice 1 the `v_bus` chain rows (H4, `C53728`,
`C53729`, the bus bound) and out_7's diagnostics carry a `sketch` cause 14.5.6 does not print. The tour board in 14.5.8
already avoids this by naming `px.r_*` facets.

Minimal edit: lithos 14.5.3 old "with four edits (IP-6):" new "with five edits (IP-6):" and add
"5. The parts `r_vt`, `r_vb` and `r_id[2]` name `lib.example` resistor facets with the values of their `generic.resistor`
specs, so no row of the slice grades `sketch`."

## S1, expressivity (real KiCad boards)

### F8. No v0 spelling for a supply pin behind a series passive

Where: `7_3` Objects, `rail` row; 7.5 E4; `7_18` rows `C50401`, `C50402`; card C53405 (l.4407-4408).

Scenario: an STM32 board with VDDA behind a ferrite bead (the vendor's reference circuit), or any board with an input
fuse, a polyfuse on USB VBUS, a series Schottky, a supply sense resistor, or a buck converter whose output is taken
after the inductor. `rail vdda from fb1.p2 { mcu.vdda }` is `C50401 rail_source` (the source must be "a `power_out` pin,
a port role or a `Supply`"; `fb1.p2` is `passive`). `net vdda: analog { fb1.p2, mcu.vdda, c1.p1 }` (the form card C53405
uses behind its fuse) is `C50402 power_in_unrailed`. Both spellings refuse and `C50402` has no waiver. This blocks most
STM32, nRF52 and buck boards in a board study. 7.21's "Not checked in v0" lists multi-source rails only.

The solver text already covers the case: 7.10 makes a rail with no sourced `from` "a node in its rail state .. joined to
the rails feeding its part only through the part's elements", and 7.3 l.118 gives its state "for a part with no
`models.pass` row, the lowest state of the rails feeding its part". Only the `from` whitelist excludes it.

Minimal edit: `7_3` Objects `rail` row old "the source: a `power_out` pin, a port role (`j1.vin`, `usb.vbus`) or a `Supply` source"
new "the source: a `power_out` pin, a port role (`j1.vin`, `usb.vbus`), a `Supply` source, or a `passive` pin of a two-terminal part whose other pin is on a rail (a series fuse, ferrite, resistor, inductor or diode: the rail is a node, 7.10)";
the same four words in the `C50401` fix-it of 7.18. A buck then writes `rail sw from u1.sw { l1.p1 }` and
`rail v5 from l1.p2 { .. }`. Not covered by this edit: a boost with an external diode (the regulated node is no pin of
the regulator), which stays blocked in v0 (S2).

## S2 (brief)

1. `7_19` and 14.5 place `stm32g474ceu6` (48-pin) and bind `mcu.pc5 as tim1.ch4n`. From memory of the ST pinout the
   48-pin package has PC4 but no PC5, and no other TIM1_CH4N pin; a facet "sourced" from the real datasheet would then
   refuse the brake net (`C52201 af_illegal` or unknown pin). Not checked against the datasheet.
2. 7.3a `part_kind` has no production for an alias path (`px.r_2k2_0402`, 14.5.8) distinct from `package_path`; an
   implementer must decide whether the first segment is tried as an alias first.
3. `facet_ref` requires `(digits)` after a variant; `on xt30.receptacle` (14.5.8 l.384) has none and parses only as a
   `package_path`.
4. 7.3a `compose` is `subject_ref "." ident` with `#fit` "carried by subject_ref", but every example writes
   `hematite:arm.rotor.dynamics#fit=2` (`#fit` after the final ident).
5. CARDS preamble says fixture facets are copied into `carries/`; l.85 says `_fixtures/pkgs/lib.fx/facets.cupp`; lithos
   11.11 says a `facet_<name>` key "is not a carry fixture". Three statements, one location needed (folded into F2).
6. Bridge cards write `power_mode drive(..) brake coast fault_safe;` on boards with an MCU and a gate driver, the case
   7.3a says must write one line per mode; harmless to the runner (an `unproved` outcome), misleading as examples.
7. Cards C53717 and others write `mcu.pa3` with no `as` (same rule as F5 d).
8. 14.5.6 out_1 pins the `unmated` note of `j_enc` (`floats when unmated: enc_b`), which depends on a reset pull of PB4
   in a facet the spec does not print; notes are ignored by the runner, so nothing fails.
9. Assembly variants and not-fitted footprints are v1 (7.21), and the layout comparison refuses a `dnp` footprint
   (card `C53603 .. __not_fitted`): a KiCad board with DNP parts cannot pass `layout:` in v0. Stated tier, listed here
   because most public boards have DNP parts.

## Expressivity summary (paper reading, no board written)

| Board class | v0 verdict | Decided by |
|---|---|---|
| STM32 + sensors over I2C / SPI / UART, LDO chain | expressible, except VDDA bead or input fuse (F8) | 7.19 sensor board; F8 |
| nRF52 with USB plus battery power path | blocked | E4 one source (stated, 7.21) and F8 |
| buck with a VOUT pin and fixed output (TPS63001 style) | expressible | 7.19 |
| buck with output after the inductor | blocked until F8 | F8 |
| boost with external diode | blocked | S2 note under F8 |
| BLDC, MCU-timer PWM | expressible; the worked example | 7.19 `esc_a` |
| BLDC, RTL PWM | checked and built, not released in v0 | 7.21 (stated) |
| crystal load capacitors, inductor sizing, passive power rating | placed, not checked | 7.21 (stated) |

## Not verified

- No case was run; no tool exists. All `at` positions quoted were counted by hand for C53810 and C53811 only.
- The proposed `allow` sets (F3, F5) are a lower bound from the rule text.
- F2's prelude form assumes cross-file `use` visibility in one member.
- S2.1 rests on recall of the ST pinout.
